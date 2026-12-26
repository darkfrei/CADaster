// block 11, part 2: cut, common and fuse of bodies with cylinders and cones (and planes with
// round edges). The pipeline is that of the flat boolean (boolean.rs): one pool of vertices,
// contacts face by face, split, trace, classify the pieces, select, merge, assemble; only the
// geometry is different (round_geo, round_pair, round_arr).

use crate::boolean::Combine;
use crate::boolean_pool::{add3, len3, scale3, unit3, Loc, V3};
use crate::boxes::{apart, join, Box3, Tree, NOWHERE};
use crate::fillet::Look;
use crate::fillet_chain::Around;
use crate::geom::{cross3, dot3, sub3};
use crate::model::*;
use crate::refusal::Refusal;
use crate::round_arr::{arrange, faces_of_cycles, faces_of_cycles_tip, has_sample, split_segs, split_segs_near, Piece};
use crate::round_geo::*;
use crate::round_pair::{clip_same, relation, section, Rel};
use std::cell::OnceCell;
use std::collections::{HashMap, HashSet};

/// does a body need the round pipeline (a face that is not a plane, or an edge that is not
/// straight)
pub fn needs_round(b: &Body) -> bool {
    b.faces.iter().any(|f| !matches!(f.surface, Surface::Plane { .. })) || b.edges.iter().any(|e| !matches!(e, Edge::Line { .. }))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Class {
    In,
    Out,
    OnSame,
    OnOpp,
}

// the segment and direction of an edge: (segment, edge runs against the segment)
fn edge_seg(geo: &mut Geo, b: &Body, e: EdgeId, vmap: &HashMap<u32, u32>) -> Result<(Seg, bool), Refusal> {
    let v = |x: &VertexId| -> Result<u32, Refusal> { vmap.get(&x.0).copied().ok_or(Refusal::BrokenModel) };
    let conic = |geo: &mut Geo, c: V3, ex: V3, ey: V3| geo.intern(Curve::Conic { c, ex, ey });
    match &b.edges[e.0 as usize] {
        Edge::Line { from, to } => {
            let (pa, pb) = (b.pos(*from), b.pos(*to));
            let d = unit3(sub3(pb, pa)).ok_or(Refusal::Unsupported)?;
            let (k, _) = geo.intern(Curve::Line { p: pa, d });
            Ok(geo.line_seg(k, v(from)?, v(to)?))
        }
        Edge::Circle { center, axis, radius, vertex } => {
            let n = unit3(*axis).ok_or(Refusal::Unsupported)?;
            let ex = sub3(b.pos(*vertex), *center);
            if (len3(ex) - radius).abs() > num!(length.same_geometry.model) {
                return Err(crate::refusal::trace(Refusal::Unsupported, file!(), line!()));
            }
            let (k, flip) = conic(geo, *center, ex, cross3(n, ex));
            let w = v(vertex)?;
            Ok((Seg { curve: k, a: w, b: w }, flip))
        }
        Edge::Arc { from, to, center, axis, radius } => {
            let n = unit3(*axis).ok_or(Refusal::Unsupported)?;
            let ex = sub3(b.pos(*from), *center);
            if (len3(ex) - radius).abs() > num!(length.same_geometry.model) {
                return Err(crate::refusal::trace(Refusal::Unsupported, file!(), line!()));
            }
            let (k, flip) = conic(geo, *center, ex, cross3(n, ex));
            let (a, c) = (v(from)?, v(to)?);
            Ok(if flip { (Seg { curve: k, a: c, b: a }, true) } else { (Seg { curve: k, a, b: c }, false) })
        }
        Edge::Ellipse { center, major, minor, vertex } => {
            if dot3(*major, *minor).abs() > num!(angle.square.round_edge_seg) * len3(*major) * len3(*minor) {
                return Err(crate::refusal::trace(Refusal::Unsupported, file!(), line!()));
            }
            let (k, flip) = conic(geo, *center, *major, *minor);
            let w = v(vertex)?;
            Ok((Seg { curve: k, a: w, b: w }, flip))
        }
        Edge::EllipseArc { from, to, center, major, minor } => {
            if dot3(*major, *minor).abs() > num!(angle.square.round_edge_seg) * len3(*major) * len3(*minor) {
                return Err(crate::refusal::trace(Refusal::Unsupported, file!(), line!()));
            }
            let (k, flip) = conic(geo, *center, *major, *minor);
            let (a, c) = (v(from)?, v(to)?);
            Ok(if flip { (Seg { curve: k, a: c, b: a }, true) } else { (Seg { curve: k, a, b: c }, false) })
        }
        Edge::Hyperbola { .. } | Edge::Parabola { .. } | Edge::Spline { .. } | Edge::Helix { .. } => Err(crate::refusal::trace(Refusal::Unsupported, file!(), line!())),
    }
}

fn load(geo: &mut Geo, b: &Body) -> Result<Vec<RFace>, Refusal> {
    if b.vertices.iter().any(|p| !p.iter().all(|v| v.is_finite())) {
        return Err(Refusal::NotFinite);
    }
    b.check()?;
    // vertices in use, merged in the pool; two vertices of one body must stay two
    let mut vmap: HashMap<u32, u32> = HashMap::new();
    let mut taken: HashSet<u32> = HashSet::new();
    for f in &b.faces {
        for l in std::iter::once(&f.outer).chain(f.inner.iter()) {
            for &(e, r) in l {
                let (x, y) = b.edge_ends(e, r);
                for w in [x, y] {
                    if !vmap.contains_key(&w.0) {
                        let id = geo.pool.add(b.pos(w))?;
                        if !taken.insert(id) {
                            return Err(crate::refusal::trace(Refusal::Unsupported, file!(), line!()));
                        }
                        vmap.insert(w.0, id);
                    }
                }
            }
        }
    }
    let mut out = Vec::new();
    for f in &b.faces {
        let surf = Surf::from_face(&f.surface, f.outward)?;
        let mut loops: Vec<Vec<Use>> = Vec::new();
        let mut seen: HashSet<Seg> = HashSet::new();
        for l in std::iter::once(&f.outer).chain(f.inner.iter()) {
            let mut uses = Vec::new();
            for &(e, r) in l {
                let (seg, back) = edge_seg(geo, b, e, &vmap)?;
                if !seen.insert(seg) {
                    return Err(crate::refusal::trace(Refusal::Unsupported, file!(), line!()));
                }
                uses.push((seg, back != r));
            }
            loops.push(uses);
        }
        // every edge lies on the surface of its face
        for l in &loops {
            for &(s, _) in l {
                for p in geo.poly(s).iter().step_by(int!(samples.along.round_load)) {
                    if surf.g(*p).abs() > num!(length.lies_on.model) || !surf.on_sheet(*p) {
                        return Err(crate::refusal::trace(Refusal::Unsupported, file!(), line!()));
                    }
                }
            }
        }
        // the loops must make one region: outer ccw, holes cw (a cylinder band: two winding loops)
        let regions = faces_of_cycles(geo, &surf, loops.clone()).map_err(|_| {
            if std::env::var_os("CADASTER_TRACE").is_some() {
                eprintln!("load: face {:?} {:?} loops {}", surf.kind, surf.a, loops.len());
            }
            Refusal::Unsupported
        })?;
        if regions.len() != 1 || regions[0].len() != loops.len() {
            return Err(crate::refusal::trace(Refusal::Unsupported, file!(), line!()));
        }
        out.push(RFace::new(geo, surf, regions.into_iter().next().unwrap_or_default()));
    }
    Ok(out)
}

const DIRS: [[f64; 3]; 12] = [
    [0.371_572_4, 0.583_914_6, 0.721_863_1],
    [-0.612_345_7, 0.287_421_9, 0.735_982_3],
    [0.193_746_5, -0.842_619_3, 0.502_817_4],
    [-0.457_193_8, -0.395_281_7, -0.797_364_9],
    [0.814_276_5, -0.221_937_4, 0.536_481_2],
    [-0.139_582_6, 0.953_714_8, -0.265_391_7],
    [0.657_318_4, 0.612_749_3, -0.438_516_2],
    [-0.884_129_7, -0.161_238_5, 0.438_975_3],
    [0.248_163_9, 0.317_925_6, -0.915_472_8],
    [-0.329_817_4, 0.774_639_1, 0.541_286_3],
    [0.532_714_6, -0.714_826_3, -0.452_391_8],
    [-0.756_193_2, 0.512_873_4, -0.404_718_6],
];

/// is the point inside the closed skin: parity of the crossings of a ray; a ray that comes
/// near a boundary, grazes a surface or starts on one is replaced by another
fn inside(geo: &Geo, faces: &[RFace], p: V3) -> Result<bool, Refusal> {
    'dir: for raw in DIRS.iter() {
        let Some(dir) = unit3(*raw) else { continue };
        let mut count = 0u32;
        for f in faces {
            let Some((ts, disc)) = f.surf.ray(p, dir) else {
                if f.surf.kind == Kind::Plane {
                    if f.surf.g(p).abs() <= num!(length.lies_on.model_side_along) && f.in_box(p, num!(length.margin.round_inside)) {
                        continue 'dir;
                    }
                    continue;
                }
                // a ray along the generators of a quadric: a miss unless it lies in the surface
                if f.surf.g(p).abs() <= num!(length.lies_on.model_side_along) && f.in_box(p, num!(length.margin.round_inside)) {
                    continue 'dir;
                }
                continue;
            };
            let grazing = f.surf.kind != Kind::Plane && disc.abs() < num!(relative.grazing_ray.round);
            for t in ts {
                if t < -num!(param.range_end.sheet_app) {
                    continue;
                }
                let h = add3(p, scale3(dir, t.max(0.0)));
                if !f.in_box(h, num!(length.margin.round_inside_2)) {
                    continue;
                }
                match f.locate(geo, h) {
                    Err(_) => continue 'dir,
                    Ok(Loc::On) => continue 'dir,
                    Ok(Loc::Out) => {}
                    Ok(Loc::In) => {
                        if t <= num!(param.range_end.sheet_app) || grazing {
                            continue 'dir;
                        }
                        count += 1;
                    }
                }
            }
        }
        return Ok(count % 2 == 1);
    }
    Err(crate::refusal::trace(Refusal::Touching, file!(), line!()))
}

/// `inside` for faces with a tree over their boxes (each wider by 1e-3 than the face): a face that the ray does not meet there does nothing
/// in `inside` either
fn inside_by<'f>(geo: &Geo, face: &dyn Fn(usize) -> &'f RFace, tree: &Tree, p: V3) -> Result<bool, Refusal> {
    'dir: for raw in DIRS.iter() {
        let Some(dir) = unit3(*raw) else { continue };
        let mut met = Vec::new();
        tree.along(p, dir, |i| met.push(i));
        let mut count = 0u32;
        for f in met.into_iter().map(face) {
            let Some((ts, disc)) = f.surf.ray(p, dir) else {
                if f.surf.g(p).abs() <= num!(length.lies_on.model_side_along) && f.in_box(p, num!(length.margin.round_inside)) {
                    continue 'dir;
                }
                continue;
            };
            let grazing = f.surf.kind != Kind::Plane && disc.abs() < num!(relative.grazing_ray.round);
            for t in ts.into_iter().filter(|t| *t >= -num!(param.range_end.sheet_app)) {
                let h = add3(p, scale3(dir, t.max(0.0)));
                if !f.in_box(h, num!(length.margin.round_inside_2)) {
                    continue;
                }
                match f.locate(geo, h) {
                    Err(_) | Ok(Loc::On) => continue 'dir,
                    Ok(Loc::Out) => {}
                    Ok(Loc::In) if t <= num!(param.range_end.sheet_app) || grazing => continue 'dir,
                    Ok(Loc::In) => count += 1,
                }
            }
        }
        return Ok(count % 2 == 1);
    }
    Err(crate::refusal::trace(Refusal::Touching, file!(), line!()))
}

fn tree_of(boxes: impl Iterator<Item = Box3>) -> Tree {
    Tree::new(boxes.map(|(l, h)| (l.map(|x| x - num!(length.margin.round_tree_of)), h.map(|x| x + num!(length.margin.round_tree_of)))).collect())
}

fn box_of_loops(geo: &Geo, loops: &[Vec<Use>]) -> Box3 {
    loops.iter().flatten().map(|u| geo.bbox(u.0)).fold(NOWHERE, |a, b| join(&a, &b))
}

/// a face whose mesh closes at any chord: a flat one with straight edges, and with round holes (their polygons lie in the holes);
/// a band of a cylinder or a cone between two circles, or a patch of it between two lines and two arcs
fn plain(b: &Body, f: &Face) -> bool {
    let line = |e: &EdgeId| matches!(b.edges[e.0 as usize], Edge::Line { .. });
    let circle = |l: &Loop| l.len() == 1 && matches!(b.edges[l[0].0 .0 as usize], Edge::Circle { .. });
    match f.surface {
        Surface::Plane { .. } => f.outer.iter().all(|u| line(&u.0)) && f.inner.iter().all(|l| circle(l) || l.iter().all(|u| line(&u.0))),
        Surface::Cylinder { .. } | Surface::Cone { .. } if f.inner.is_empty() => {
            f.outer.len() == 4 && (0..4).all(|i| if line(&f.outer[0].0) == (i % 2 == 0) { line(&f.outer[i].0) } else { matches!(b.edges[f.outer[i].0 .0 as usize], Edge::Arc { .. }) })
        }
        Surface::Cylinder { .. } | Surface::Cone { .. } => circle(&f.outer) && f.inner.len() == 1 && circle(&f.inner[0]),
        _ => false,
    }
}

fn classify(geo: &Geo, sample: V3, co: &[(usize, bool)], other: &[RFace]) -> Result<Class, Refusal> {
    for &(g, same) in co {
        match other[g].locate_sample(geo, sample)? {
            Loc::In => return Ok(if same { Class::OnSame } else { Class::OnOpp }),
            Loc::On => return Err(crate::refusal::trace(Refusal::Touching, file!(), line!())),
            Loc::Out => {}
        }
    }
    Ok(if inside(geo, other, sample)? { Class::In } else { Class::Out })
}

pub(crate) struct OutFace {
    pub surf: Surf,
    pub loops: Vec<Vec<Use>>,
}

pub(crate) fn reverse_loop(l: &[Use]) -> Vec<Use> {
    l.iter().rev().map(|&(s, b)| (s, !b)).collect()
}

pub(crate) fn same_surf(a: &Surf, b: &Surf) -> bool {
    if a.kind != b.kind {
        return false;
    }
    match a.kind {
        Kind::Plane => dot3(a.a, b.a) > 1.0 - num!(angle.same_direction.boolean_stacked) && dot3(a.a, sub3(b.o, a.o)).abs() <= num!(relative.factor_on_tolerance.round_same_surf) * num!(length.same_geometry.boolean_snap),
        Kind::Cyl => {
            let off = sub3(b.o, a.o);
            a.eps == b.eps
                && len3(cross3(a.a, b.a)) < num!(angle.parallel.model)
                && len3(sub3(off, scale3(a.a, dot3(off, a.a)))) <= num!(relative.factor_on_tolerance.round_same_surf) * num!(length.same_geometry.boolean_snap)
                && (a.r - b.r).abs() <= num!(length.same_geometry.boolean_snap)
        }
        Kind::Cone => {
            a.eps == b.eps
                && dot3(a.a, b.a) > 1.0 - num!(angle.same_direction.boolean_stacked)
                && len3(sub3(a.o, b.o)) <= num!(relative.factor_on_tolerance.round_same_surf) * num!(length.same_geometry.boolean_snap)
                && (a.th - b.th).abs() < num!(angle.parallel.model)
        }
    }
}

pub(crate) fn pairing_ok(faces: &[OutFace]) -> bool {
    let mut cnt: HashMap<Use, u32> = HashMap::new();
    for f in faces {
        for l in &f.loops {
            for &u in l {
                *cnt.entry(u).or_default() += 1;
            }
        }
    }
    cnt.iter().all(|(&(s, b), &c)| c == 1 && cnt.get(&(s, !b)) == Some(&1))
}

fn start_of(u: Use) -> u32 {
    if !u.1 {
        u.0.a
    } else {
        u.0.b
    }
}

/// faces of one surface that share segments become one face
pub(crate) fn merge_same(geo: &Geo, faces: Vec<OutFace>, tip: bool) -> Result<Vec<OutFace>, Refusal> {
    let mut groups: Vec<Vec<usize>> = Vec::new();
    for (i, f) in faces.iter().enumerate() {
        match groups.iter_mut().find(|g| same_surf(&faces[g[0]].surf, &f.surf)) {
            Some(g) => g.push(i),
            None => groups.push(vec![i]),
        }
    }
    let mut out: Vec<OutFace> = Vec::new();
    for g in groups {
        let all: HashSet<Use> = g.iter().flat_map(|&i| faces[i].loops.iter().flatten().copied()).collect();
        let rest: Vec<Use> = all.iter().copied().filter(|&(s, b)| !all.contains(&(s, !b))).collect();
        let surf = faces[g[0]].surf.clone();
        if g.len() == 1 || rest.len() == all.len() {
            for &i in &g {
                out.push(OutFace { surf: faces[i].surf.clone(), loops: faces[i].loops.clone() });
            }
            continue;
        }
        let mut next: HashMap<u32, Use> = HashMap::new();
        for &u in &rest {
            if next.insert(start_of(u), u).is_some() {
                return Err(crate::refusal::trace(Refusal::Touching, file!(), line!()));
            }
        }
        let mut starts: Vec<u32> = next.keys().copied().collect();
        starts.sort();
        let mut done: HashSet<u32> = HashSet::new();
        let mut cycles: Vec<Vec<Use>> = Vec::new();
        for s in starts {
            if done.contains(&s) {
                continue;
            }
            let mut c: Vec<Use> = Vec::new();
            let mut v = s;
            loop {
                let Some(&u) = next.get(&v) else { return Err(crate::refusal::trace(Refusal::Touching, file!(), line!())) };
                if !done.insert(v) {
                    return Err(crate::refusal::trace(Refusal::Touching, file!(), line!()));
                }
                c.push(u);
                v = if !u.1 { u.0.b } else { u.0.a };
                if v == s {
                    break;
                }
            }
            cycles.push(c);
        }
        for loops in faces_of_cycles_tip(geo, &surf, cycles, tip)? {
            out.push(OutFace { surf: surf.clone(), loops });
        }
    }
    Ok(out)
}

/// a vertex with just two segments of one curve in a row: they become one segment (not at the
/// vertices of `keep`)
pub(crate) fn merge_through(geo: &Geo, faces: &mut [OutFace], keep: &HashSet<u32>) {
    for _round in 0..int!(steps.retries.round_merge_through) {
        let mut inc: HashMap<u32, Vec<Seg>> = HashMap::new();
        for f in faces.iter() {
            for &(s, _) in f.loops.iter().flatten() {
                for v in [s.a, s.b] {
                    let l = inc.entry(v).or_default();
                    if !l.contains(&s) {
                        l.push(s);
                    }
                }
            }
        }
        let mut keys: Vec<u32> = inc.keys().copied().collect();
        keys.sort();
        let mut target: Option<(Seg, Seg, Seg)> = None;
        for v in keys {
            let l = &inc[&v];
            if l.len() != 2 || l[0].curve != l[1].curve || keep.contains(&v) {
                continue;
            }
            let (x, y) = (l[0], l[1]);
            let (first, second) = if x.b == v && y.a == v {
                (x, y)
            } else if y.b == v && x.a == v {
                (y, x)
            } else {
                continue;
            };
            if first.a == first.b || second.a == second.b {
                continue;
            }
            // the joint of a closed spline stays
            if matches!(&geo.curves[first.curve as usize], Curve::Free(f) if f.period.is_some() && len3(sub3(f.eval(f.t0).0, geo.p(v))) < num!(length.same_point.model_find)) {
                continue;
            }
            let merged = Seg { curve: first.curve, a: first.a, b: second.b };
            // two arcs of one conic that together go once round must not be merged into a
            // different thing than a full conic; a line stays a line
            target = Some((first, second, merged));
            break;
        }
        let Some((first, second, merged)) = target else { return };
        for f in faces.iter_mut() {
            for l in f.loops.iter_mut() {
                loop {
                    let n = l.len();
                    let mut found: Option<(usize, usize, bool)> = None;
                    for i in 0..n {
                        let j = (i + 1) % n;
                        if n >= 2 && l[i] == (first, false) && l[j] == (second, false) {
                            found = Some((i, j, false));
                            break;
                        }
                        if n >= 2 && l[i] == (second, true) && l[j] == (first, true) {
                            found = Some((i, j, true));
                            break;
                        }
                    }
                    let Some((i, j, back)) = found else { break };
                    let mut nl: Vec<Use> = Vec::new();
                    if j > i {
                        nl.extend_from_slice(&l[..i]);
                        nl.push((merged, back));
                        nl.extend_from_slice(&l[j + 1..]);
                    } else {
                        nl.push((merged, back));
                        nl.extend_from_slice(&l[1..i]);
                    }
                    *l = nl;
                }
            }
        }
    }
}

// a closed ellipse whose vertex is not at the end of its major axis becomes two arcs
pub(crate) fn split_ellipses(geo: &mut Geo, faces: &mut [OutFace]) -> Result<(), Refusal> {
    let mut todo: Vec<Seg> = Vec::new();
    for f in faces.iter() {
        for &(s, _) in f.loops.iter().flatten() {
            if s.a == s.b && !todo.contains(&s) {
                if let Curve::Conic { c, ex, .. } = &geo.curves[s.curve as usize] {
                    if !geo.curves[s.curve as usize].is_circle() && len3(sub3(geo.p(s.a), add3(*c, *ex))) > num!(length.same_point.model) {
                        todo.push(s);
                    }
                }
            }
        }
    }
    for s in todo {
        let Curve::Conic { c, ex, .. } = geo.curves[s.curve as usize].clone() else { continue };
        let w = geo.pool.add(add3(c, ex))?;
        if w == s.a {
            continue;
        }
        let (s1, s2) = (Seg { curve: s.curve, a: s.a, b: w }, Seg { curve: s.curve, a: w, b: s.a });
        for f in faces.iter_mut() {
            for l in f.loops.iter_mut() {
                let mut nl: Vec<Use> = Vec::new();
                for &u in l.iter() {
                    if u == (s, false) {
                        nl.push((s1, false));
                        nl.push((s2, false));
                    } else if u == (s, true) {
                        nl.push((s2, true));
                        nl.push((s1, true));
                    } else {
                        nl.push(u);
                    }
                }
                *l = nl;
            }
        }
    }
    Ok(())
}

fn build_body(geo: &Geo, faces: &[OutFace]) -> Result<Body, Refusal> {
    let mut b = Body::empty();
    let mut vmap: HashMap<u32, VertexId> = HashMap::new();
    let mut emap: HashMap<Seg, EdgeId> = HashMap::new();
    let mut vid = |b: &mut Body, v: u32| -> VertexId {
        *vmap.entry(v).or_insert_with(|| b.push_vertex(geo.p(v)))
    };
    for f in faces {
        let mut loops: Vec<Loop> = Vec::new();
        for l in &f.loops {
            let mut lp: Loop = Vec::new();
            for &(s, back) in l {
                let id = match emap.get(&s) {
                    Some(&e) => e,
                    None => {
                        let (va, vb) = (vid(&mut b, s.a), vid(&mut b, s.b));
                        let e = match &geo.curves[s.curve as usize] {
                            Curve::Line { .. } => Edge::Line { from: va, to: vb },
                            // never made by this pipeline
                            Curve::Free(_) => return Err(Refusal::Unsupported),
                            Curve::Conic { c, ex, ey } => {
                                let n = unit3(cross3(*ex, *ey)).ok_or(Refusal::Unsupported)?;
                                let circle = geo.curves[s.curve as usize].is_circle();
                                match (circle, s.a == s.b) {
                                    (true, true) => Edge::Circle { center: *c, axis: n, radius: len3(*ex), vertex: va },
                                    (true, false) => Edge::Arc { from: va, to: vb, center: *c, axis: n, radius: len3(*ex) },
                                    (false, true) => Edge::Ellipse { center: *c, major: *ex, minor: *ey, vertex: va },
                                    (false, false) => Edge::EllipseArc { from: va, to: vb, center: *c, major: *ex, minor: *ey },
                                }
                            }
                        };
                        let id = b.push_edge(e);
                        emap.insert(s, id);
                        id
                    }
                };
                lp.push((id, back));
            }
            loops.push(lp);
        }
        let (surface, outward) = f.surf.to_model();
        // a cylinder wall between two round rims: the rim higher along the axis first
        if let (Surface::Cylinder { origin, axis, .. }, 2, true) = (&surface, loops.len(), loops.iter().all(|l| l.len() == 1)) {
            let h = |l: &Loop| -> f64 {
                match b.rim_plane(l[0].0) {
                    Some((_, c)) => dot3(sub3(c, *origin), *axis),
                    None => 0.0,
                }
            };
            if h(&loops[0]) < h(&loops[1]) {
                loops.swap(0, 1);
            }
        }
        let mut it = loops.into_iter();
        let outer = it.next().unwrap_or_default();
        b.push_face(Face { surface, outward, outer, inner: it.collect() });
    }
    Ok(b)
}

// Halton number
fn halton(mut i: u32, base: u32) -> f64 {
    let (mut f, mut r) = (1.0, 0.0);
    while i > 0 {
        f /= base as f64;
        r += f * (i % base) as f64;
        i /= base;
    }
    r
}

fn bbox_of(faces: &[RFace]) -> (V3, V3) {
    let mut lo = [f64::MAX; 3];
    let mut hi = [f64::MIN; 3];
    for f in faces {
        for k in 0..3 {
            lo[k] = lo[k].min(f.lo[k]);
            hi[k] = hi[k].max(f.hi[k]);
        }
    }
    (lo, hi)
}

/// a.cut(b), common or fuse; what the round pipeline refuses goes to the local boolean
pub fn combine_round(look: Look, a: &Body, b: &Body, how: Combine) -> Result<Body, Refusal> {
    match combine_known(look, a, b, how) {
        Err(r @ (Refusal::Unsupported | Refusal::Touching)) => match crate::local::change_by(look, a, b, how) {
            Ok(c) => Ok(c.body),
            Err(s) if matches!(s.refusal, Refusal::Pieces | Refusal::Empty) => Err(s.refusal),
            Err(_) => Err(r),
        },
        r => r,
    }
}

/// a.cut(b), common or fuse of two bodies with planes, cylinders and cones
///
/// `Look::Near`: a face of one body whose box is apart from the box of the other one is not cut: it stays outside as it is, and only
/// has to have a place inside (`has_sample`), as before. The points of the test at the end are told inside or outside by the faces that a
/// ray can meet. Meshed at the end are the faces that are not faces of `a` or `b` as they were, and of the others those that are not
/// `plain`; a mesh that does not close so is looked at as a whole
fn combine_known(look: Look, a: &Body, b: &Body, how: Combine) -> Result<Body, Refusal> {
    let mut geo = Geo::new();
    let fa = load(&mut geo, a)?;
    let fb = load(&mut geo, b)?;
    let mut sa: Vec<Vec<Seg>> = fa.iter().map(|f| f.segs().collect()).collect();
    let mut sb: Vec<Vec<Seg>> = fb.iter().map(|f| f.segs().collect()).collect();
    let mut co_a: Vec<Vec<(usize, bool)>> = vec![Vec::new(); fa.len()];
    let mut co_b: Vec<Vec<(usize, bool)>> = vec![Vec::new(); fb.len()];
    for i in 0..fa.len() {
        for j in 0..fb.len() {
            match relation(&geo, &fa[i], &fb[j])? {
                Rel::Apart => {}
                Rel::Curves(cs) => {
                    for s in section(&mut geo, &fa[i], &fb[j], cs)? {
                        sa[i].push(s);
                        sb[j].push(s);
                    }
                }
                Rel::Same(same) => {
                    co_a[i].push((j, same));
                    co_b[j].push((i, same));
                    for s in clip_same(&mut geo, &fb[j], &fa[i])? {
                        sa[i].push(s);
                    }
                    for s in clip_same(&mut geo, &fa[i], &fb[j])? {
                        sb[j].push(s);
                    }
                }
            }
        }
    }
    // (trees and maps pay from some hundred faces on; below, the first version is the faster one)
    let near = look == Look::Near && fa.len() + fb.len() > int!(limit.most.round_combine_known);
    let all = [bbox_of(&fa), bbox_of(&fb)];
    let pool = Tree::new(if near { geo.pool.pts.iter().map(|p| (*p, *p)).collect() } else { Vec::new() });
    // the pieces of a face, and whether it is one that the other body does not come near
    let cut = |f: &RFace, l: &[Seg], other: &Box3| -> Result<(Vec<Piece>, bool), Refusal> {
        let mut l = l.to_vec();
        l.sort();
        l.dedup();
        if !near {
            return Ok((arrange(&geo, f, &split_segs(&geo, &l)?)?, false));
        }
        let own = l.len();
        let same = l.clone();
        let l = split_segs_near(&geo, &pool, &l)?;
        if apart(&(f.lo, f.hi), other, num!(length.margin.round_combine_known)) && l.len() == own && l == same {
            if !has_sample(&f.polys.iter().collect::<Vec<_>>(), f.surf.period()) {
                return Err(crate::refusal::trace(Refusal::Touching, file!(), line!()));
            }
            return Ok((vec![Piece { loops: f.loops.clone(), sample: [f64::NAN; 3] }], true));
        }
        Ok((arrange(&geo, f, &l)?, false))
    };
    let pieces_a: Vec<(Vec<Piece>, bool)> = fa.iter().zip(&sa).map(|(f, l)| cut(f, l, &all[1])).collect::<Result<_, _>>()?;
    let pieces_b: Vec<(Vec<Piece>, bool)> = fb.iter().zip(&sb).map(|(f, l)| cut(f, l, &all[0])).collect::<Result<_, _>>()?;
    let trees = [&fa, &fb].map(|f| tree_of(if near { f.iter().map(|f| (f.lo, f.hi)).collect::<Vec<_>>() } else { Vec::new() }.into_iter()));
    let classify = |sample: V3, far: bool, co: &[(usize, bool)], other: usize| -> Result<Class, Refusal> {
        let faces = [&fa, &fb][other];
        if !near {
            return classify(&geo, sample, co, faces);
        }
        if far {
            return Ok(Class::Out);
        }
        for &(g, same) in co {
            match faces[g].locate_sample(&geo, sample)? {
                Loc::In => return Ok(if same { Class::OnSame } else { Class::OnOpp }),
                Loc::On => return Err(crate::refusal::trace(Refusal::Touching, file!(), line!())),
                Loc::Out => {}
            }
        }
        Ok(if inside_by(&geo, &|i| &faces[i], &trees[other], sample)? { Class::In } else { Class::Out })
    };
    let mut chosen: Vec<OutFace> = Vec::new();
    for (i, (ps, far)) in pieces_a.iter().enumerate() {
        for p in ps {
            let c = classify(p.sample, *far, &co_a[i], 1)?;
            let keep = match how {
                Combine::Cut => c == Class::Out || c == Class::OnOpp,
                Combine::Common => c == Class::In || c == Class::OnSame,
                Combine::Fuse => c == Class::Out || c == Class::OnSame,
            };
            if keep {
                chosen.push(OutFace { surf: fa[i].surf.clone(), loops: p.loops.clone() });
            }
        }
    }
    for (j, (ps, far)) in pieces_b.iter().enumerate() {
        for p in ps {
            let c = classify(p.sample, *far, &co_b[j], 0)?;
            match (how, c) {
                (Combine::Cut, Class::In) => {
                    chosen.push(OutFace { surf: fb[j].surf.flipped(), loops: p.loops.iter().map(|l| reverse_loop(l)).collect() });
                }
                (Combine::Common, Class::In) | (Combine::Fuse, Class::Out) => {
                    chosen.push(OutFace { surf: fb[j].surf.clone(), loops: p.loops.clone() });
                }
                _ => {}
            }
        }
    }
    if chosen.is_empty() {
        return Err(crate::refusal::trace(Refusal::Empty, file!(), line!()));
    }
    if !pairing_ok(&chosen) {
        return Err(crate::refusal::trace(Refusal::Touching, file!(), line!()));
    }
    let mut faces = merge_same(&geo, chosen, false)?;
    merge_through(&geo, &mut faces, &HashSet::new());
    split_ellipses(&mut geo, &mut faces)?;
    if !pairing_ok(&faces) {
        return Err(crate::refusal::trace(Refusal::Touching, file!(), line!()));
    }
    let body = build_body(&geo, &faces)?;
    look.check(&body).map_err(|_| Refusal::Touching)?;
    // shells: one outer shell with positive volume; hollows have negative volume
    let groups = body.shell_groups();
    let vols: Vec<f64> = groups.iter().map(|g| g.iter().map(|&i| body.face_volume(&body.faces[i])).sum()).collect();
    let big = vols.iter().fold(0.0f64, |m, v| m.max(v.abs()));
    let outer = vols.iter().filter(|&&v| v > num!(volume.zero.round_combine_known_2) * big.max(num!(volume.zero.round))).count();
    if outer > 1 {
        return Err(crate::refusal::trace(Refusal::Pieces, file!(), line!()));
    }
    if outer == 0 || vols.iter().any(|&v| v.abs() <= num!(volume.zero.round_combine_known) * big) {
        return Err(crate::refusal::trace(Refusal::Touching, file!(), line!()));
    }
    let (va, vb, vr) = (a.volume(), b.volume(), body.volume());
    let eps = num!(relative.factor_on_tolerance.round_mesh_cyl_general) * (va.abs() + vb.abs()) + crate::zero::layer(a, b);
    let fine = match how {
        Combine::Cut => vr <= va + eps && vr > 0.0,
        Combine::Common => vr <= va.min(vb) + eps && vr > 0.0,
        Combine::Fuse => vr >= va.max(vb) - eps && vr <= va + vb + eps,
    };
    if !fine || !vr.is_finite() {
        return Err(crate::refusal::trace(Refusal::Touching, file!(), line!()));
    }
    // an independent check: points of space are in the result exactly when the operation says
    let rf: Vec<OnceCell<RFace>> = faces.iter().map(|_| OnceCell::new()).collect();
    let made = |i: usize| rf[i].get_or_init(|| RFace::new(&geo, faces[i].surf.clone(), faces[i].loops.clone()));
    let whole: Vec<RFace> = if near { Vec::new() } else { (0..faces.len()).map(|i| made(i).clone()).collect() };
    let tree = tree_of(if near { faces.iter().map(|f| box_of_loops(&geo, &f.loops)).collect::<Vec<_>>() } else { Vec::new() }.into_iter());
    let [(la, ha), (lb, hb)] = all;
    let lo: V3 = std::array::from_fn(|k| la[k].min(lb[k]));
    let hi: V3 = std::array::from_fn(|k| ha[k].max(hb[k]));
    let mut checked = 0;
    for i in 1..=int!(samples.along.round_combine_known, u32) {
        let p: V3 = std::array::from_fn(|k| {
            let base = [2, 3, 5][k];
            lo[k] + (hi[k] - lo[k]) * halton(i, base)
        });
        let beside = |f: &RFace| f.surf.g(p).abs() < num!(length.lies_on.chamfer) && f.in_box(p, num!(length.margin.round_combine_known));
        let known = if near {
            if [&fa, &fb].into_iter().zip(&trees).any(|(f, t)| t.any(&(p, p), num!(length.margin.round_combine_known), |i| beside(&f[i]))) {
                continue;
            }
            [inside_by(&geo, &|i| &fa[i], &trees[0], p), inside_by(&geo, &|i| &fb[i], &trees[1], p), inside_by(&geo, &made, &tree, p)]
        } else {
            if fa.iter().chain(fb.iter()).any(beside) {
                continue;
            }
            [inside(&geo, &fa, p), inside(&geo, &fb, p), inside(&geo, &whole, p)]
        };
        let [Ok(ia), Ok(ib), Ok(ir)] = known else { continue };
        let want = match how {
            Combine::Cut => ia && !ib,
            Combine::Common => ia && ib,
            Combine::Fuse => ia || ib,
        };
        checked += 1;
        if want != ir {
            return Err(crate::refusal::trace(Refusal::Touching, file!(), line!()));
        }
    }
    let _ = (checked, num!(length.contact.boolean_band));
    // a body whose faces cannot be meshed into a closed surface is not handed out
    let part: Vec<FaceId> = if near {
        // (face k of the body is made of faces[k])
        let old: HashSet<&Vec<Vec<Use>>> = fa.iter().chain(&fb).map(|f| &f.loops).collect();
        (0..faces.len()).filter(|&k| !old.contains(&faces[k].loops) || !plain(&body, &body.faces[k])).map(|k| FaceId(k as u32)).collect()
    } else {
        Vec::new()
    };
    let map = Around::new(&body);
    // (where the cut faces have most of the edges, as a plate with many holes has, the whole body is as fast)
    let sides = |f: &Face| f.outer.len() + f.inner.iter().map(|l| l.len()).sum::<usize>();
    let near = near && 5 * part.iter().map(|f| sides(&body.faces[f.0 as usize])).sum::<usize>() < body.faces.iter().map(sides).sum::<usize>();
    for tol in [num!(mesh.chord.round_combine_known_2), num!(mesh.chord.round_combine_known)] {
        if near && (part.is_empty() || crate::clear::part_closes(&map, &part, tol)) {
            continue;
        }
        if !mesh_closed(&body, tol) && !body.mesh_checked(tol).is_ok_and(|m| crate::clear::closed(&m)) {
            return Err(crate::refusal::trace(Refusal::Unsupported, file!(), line!()));
        }
    }
    Ok(body)
}

/// every directed edge of the mesh once, and its reverse once
fn mesh_closed(body: &Body, tol: f64) -> bool {
    let m = body.mesh(tol);
    let mut dir: HashMap<(u32, u32), u32> = HashMap::new();
    for t in &m.triangles {
        for k in 0..3 {
            *dir.entry((t[k], t[(k + 1) % 3])).or_default() += 1;
        }
    }
    dir.iter().all(|(&(a, b), &c)| c == 1 && dir.get(&(b, a)) == Some(&1))
}
