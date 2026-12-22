// the local boolean, second part: from the chosen faces and pieces to a body, where everything in
// it comes from, and the tests every result must pass before it is given out

use crate::boolean::Combine;
use crate::boolean_pool::{len3, V3};
use crate::clear::{closed, mesh_volume};
use crate::geom::{cross3, dot3, sub3};
use crate::local::{stop, why, Change, Side, Source, Stop};
use crate::mesh::Mesh;
use crate::mesh_any::MESH_REL;
use crate::model::*;
use crate::refusal::Refusal;
use crate::round::{merge_same, merge_through, same_surf, OutFace};
use crate::round_geo::*;
use std::collections::{HashMap, HashSet};

/// a face of the result: a whole face that nothing touched (`surf` None), or a piece
pub(crate) struct Item {
    pub who: usize,
    pub face: usize,
    pub surf: Option<Surf>,
    pub tip: bool,
    pub loops: Vec<Vec<Use>>,
    pub flip: bool,
}

/// pieces of one face, and faces of the tool that go on a face of the part, become one face
fn merge(geo: &Geo, mut items: Vec<Item>) -> Result<Vec<Item>, Stop> {
    'again: loop {
        for x in 0..items.len() {
            for y in x + 1..items.len() {
                let (p, q) = (&items[x], &items[y]);
                let (Some(s), Some(t)) = (&p.surf, &q.surf) else { continue };
                if !(p.who != q.who || p.face == q.face) || !same_surf(s, t) {
                    continue;
                }
                let have: HashSet<Use> = p.loops.iter().flatten().copied().collect();
                if !q.loops.iter().flatten().any(|&(s, b)| have.contains(&(s, !b))) {
                    continue;
                }
                let pair = [p, q].map(|i| OutFace { surf: s.clone(), loops: i.loops.clone() });
                let one = merge_same(geo, pair.into(), p.tip || q.tip).map_err(why)?;
                let (who, face, tip, flip) = (p.who, p.face, p.tip || q.tip, p.flip);
                items.remove(y);
                items.remove(x);
                for o in one {
                    items.insert(x, Item { who, face, surf: Some(o.surf), tip, loops: o.loops, flip });
                }
                continue 'again;
            }
        }
        return Ok(items);
    }
}

// the vertices that stay even where only two edges of one curve meet: those of the part, and
// those of the tool where it had such a place itself
fn kept_vertices(sides: &[Side; 2]) -> HashSet<u32> {
    let mut keep: HashSet<u32> = sides[0].vmap.values().copied().collect();
    let mut uses: HashMap<u32, u32> = HashMap::new();
    for e in 0..sides[1].body.edges.len() {
        let (x, y) = sides[1].body.edge_ends(EdgeId(e as u32), false);
        *uses.entry(x.0).or_default() += 1;
        if x != y {
            *uses.entry(y.0).or_default() += 1;
        }
    }
    keep.extend(sides[1].vmap.iter().filter(|(v, _)| uses.get(v) == Some(&2)).map(|(_, id)| *id));
    keep
}

// a vertex or edge of the result before it has a number
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Debug)]
enum Key {
    Of(usize, u32),
    Pool(u32),
    Piece(Seg),
}

struct Table<'a> {
    geo: &'a Geo,
    sides: &'a [Side<'a>; 2],
    // pool id -> the vertex that stands for it
    at: HashMap<u32, Key>,
    // segment -> the edge that is it, and whether that edge runs against it
    whole: HashMap<Seg, (Key, bool)>,
}

impl Table<'_> {
    fn new<'a>(geo: &'a Geo, sides: &'a [Side<'a>; 2]) -> Table<'a> {
        let mut t = Table { geo, sides, at: HashMap::new(), whole: HashMap::new() };
        for who in [0, 1] {
            for (&v, &id) in &sides[who].vmap {
                t.at.entry(id).or_insert(Key::Of(who, v));
            }
            for (&e, &(s, back)) in &sides[who].edge_of {
                t.whole.entry(s).or_insert((Key::Of(who, e), back));
            }
        }
        t
    }
    fn vertex(&self, id: u32) -> Key {
        self.at.get(&id).copied().unwrap_or(Key::Pool(id))
    }
    fn vertex_of(&self, who: usize, v: u32) -> Key {
        self.sides[who].vmap.get(&v).map_or(Key::Of(who, v), |&id| self.vertex(id))
    }
    fn piece(&self, (s, back): Use) -> (Key, bool) {
        match self.whole.get(&s) {
            Some(&(k, against)) => (k, against != back),
            None => (Key::Piece(s), back),
        }
    }
    fn edge_of(&self, who: usize, e: u32, back: bool) -> (Key, bool) {
        match self.sides[who].edge_of.get(&e) {
            Some(&(s, against)) => self.piece((s, against != back)),
            None => (Key::Of(who, e), back),
        }
    }
    fn ends(&self, k: Key) -> [Key; 2] {
        match k {
            Key::Of(who, e) => {
                let (a, b) = self.sides[who].body.edge_ends(EdgeId(e), false);
                [self.vertex_of(who, a.0), self.vertex_of(who, b.0)]
            }
            Key::Piece(s) => [self.vertex(s.a), self.vertex(s.b)],
            Key::Pool(_) => [k, k],
        }
    }
    // the old edge a new segment is a piece of
    fn piece_of(&self, s: Seg) -> Option<Source> {
        let c = &self.geo.curves[s.curve as usize];
        let (t0, t1) = self.geo.range(s);
        let mid = 0.5 * (t0 + t1);
        for who in [0, 1] {
            let mut l: Vec<u32> = Vec::new();
            for (&e, &(w, _)) in &self.sides[who].edge_of {
                let (a, b) = self.geo.range(w);
                if w.curve == s.curve && c.beyond(mid, a) >= 0.0 && c.beyond(mid, a) <= b - a {
                    l.push(e);
                }
            }
            if let Some(&e) = l.iter().min() {
                return Some(if who == 0 { Source::Old(e) } else { Source::Tool(e) });
            }
        }
        None
    }
}

fn model_edge(geo: &Geo, s: Seg, from: VertexId, to: VertexId) -> Option<Edge> {
    let c = &geo.curves[s.curve as usize];
    let whole = s.a == s.b;
    Some(match c {
        Curve::Line { .. } => Edge::Line { from, to },
        Curve::Conic { c: center, ex, ey } => {
            let (center, major, minor) = (*center, *ex, *ey);
            let l = len3(cross3(major, minor));
            let axis = cross3(major, minor).map(|x| x / l);
            match (c.is_circle(), whole) {
                (true, true) => Edge::Circle { center, axis, radius: len3(*ex), vertex: from },
                (true, false) => Edge::Arc { from, to, center, axis, radius: len3(*ex) },
                (false, true) => Edge::Ellipse { center, major, minor, vertex: from },
                (false, false) => Edge::EllipseArc { from, to, center, major, minor },
            }
        }
        Curve::Free(f) => {
            let (t0, t1) = geo.range(s);
            return f.edge(from, to, t0, t1);
        }
    })
}

fn set_ends(e: &mut Edge, a: VertexId, b: VertexId) {
    match e {
        Edge::Circle { vertex, .. } | Edge::Ellipse { vertex, .. } => *vertex = a,
        Edge::Line { from, to }
        | Edge::Hyperbola { from, to, .. }
        | Edge::Arc { from, to, .. }
        | Edge::Helix { from, to, .. }
        | Edge::EllipseArc { from, to, .. }
        | Edge::Parabola { from, to, .. }
        | Edge::Spline { from, to, .. } => (*from, *to) = (a, b),
    }
}

pub(crate) fn finish(geo: &Geo, sides: &[Side; 2], items: Vec<Item>, how: Combine, chord: f64) -> Result<Change, Stop> {
    if items.is_empty() {
        return Err(stop(Refusal::Empty, "nothing is left"));
    }
    let mut items = merge(geo, items)?;
    // edges that were split where nothing meets them any more
    let mut cut: Vec<OutFace> = items.iter().filter_map(|i| i.surf.clone().map(|surf| OutFace { surf, loops: i.loops.clone() })).collect();
    merge_through(geo, &mut cut, &kept_vertices(sides));
    for (i, c) in items.iter_mut().filter(|i| i.surf.is_some()).zip(cut) {
        i.loops = c.loops;
    }
    items.sort_by_key(|i| (i.who, i.face));

    // the loops of every face by keys
    let table = Table::new(geo, sides);
    let mut faces: Vec<Vec<Vec<(Key, bool)>>> = Vec::new();
    for i in &items {
        faces.push(if i.surf.is_some() {
            i.loops.iter().map(|l| l.iter().map(|&u| table.piece(u)).collect()).collect()
        } else {
            let f = &sides[i.who].body.faces[i.face];
            std::iter::once(&f.outer)
                .chain(f.inner.iter())
                .map(|l| {
                    let mut l: Vec<(Key, bool)> = l.iter().map(|&(e, r)| table.edge_of(i.who, e.0, r)).collect();
                    if i.flip {
                        l.reverse();
                        l.iter_mut().for_each(|x| x.1 = !x.1);
                    }
                    l
                })
                .collect()
        });
    }
    // numbers: what the part had keeps its order and comes first
    let edges: Vec<Key> = {
        let mut seen = HashSet::new();
        let mut l: Vec<Key> = faces.iter().flatten().flatten().map(|x| x.0).filter(|k| seen.insert(*k)).collect();
        // (a piece of an edge stands where the edge stood)
        l.sort_by_cached_key(|k| match k {
            Key::Of(who, e) => (*who, *e),
            Key::Piece(s) => match table.piece_of(*s) {
                Some(Source::Old(e)) => (0, e),
                Some(Source::Tool(e)) => (1, e),
                _ => (2, 0),
            },
            Key::Pool(_) => (2, 0),
        });
        l
    };
    let verts: Vec<Key> = {
        let mut seen = HashSet::new();
        let mut l: Vec<Key> = edges.iter().flat_map(|&k| table.ends(k)).filter(|k| seen.insert(*k)).collect();
        l.sort_by_key(|k| match k {
            Key::Of(who, e) => (*who, *e),
            _ => (2, 0),
        });
        l
    };
    let vid: HashMap<Key, VertexId> = verts.iter().enumerate().map(|(i, k)| (*k, VertexId(i as u32))).collect();
    let eid: HashMap<Key, EdgeId> = edges.iter().enumerate().map(|(i, k)| (*k, EdgeId(i as u32))).collect();
    let mut body = Body::empty();
    body.vertices = verts
        .iter()
        .map(|k| match k {
            Key::Of(who, v) => sides[*who].body.vertices[*v as usize],
            Key::Pool(id) => geo.p(*id),
            Key::Piece(_) => [f64::NAN; 3],
        })
        .collect();
    for &k in &edges {
        let [a, b] = table.ends(k).map(|v| vid[&v]);
        let e = match k {
            Key::Of(who, e) => {
                let mut x = sides[who].body.edges[e as usize].clone();
                set_ends(&mut x, a, b);
                Some(x)
            }
            Key::Piece(s) => model_edge(geo, s, a, b),
            Key::Pool(_) => None,
        };
        body.edges.push(e.ok_or_else(|| why(Refusal::Unsupported))?);
    }
    for (i, l) in items.iter().zip(&faces) {
        let from = &sides[i.who].body.faces[i.face];
        let mut loops: Vec<Loop> = l.iter().map(|l| l.iter().map(|(k, r)| (eid[k], *r)).collect()).collect();
        let (surface, outward) = match (&i.surf, i.flip) {
            (_, false) => (from.surface.clone(), from.outward),
            (Some(s), true) => s.to_model(),
            (None, true) => match &from.surface {
                Surface::Plane { origin, normal } => (Surface::Plane { origin: *origin, normal: normal.map(|x| -x) }, from.outward),
                s => (s.clone(), !from.outward),
            },
        };
        // a cylinder wall between two rims: the rim higher along the axis first
        if let (Surface::Cylinder { origin, axis, .. }, 2, true) = (&surface, loops.len(), loops.iter().all(|l| l.len() == 1)) {
            let h = |l: &Loop| body.rim_plane(l[0].0).map_or(0.0, |(_, c)| dot3(sub3(c, *origin), *axis));
            if h(&loops[0]) < h(&loops[1]) {
                loops.swap(0, 1);
            }
        }
        let outer = loops.remove(0);
        body.faces.push(Face { surface, outward, outer, inner: loops });
    }
    let sources = origins(&table, &items, &faces, &edges, &verts);
    sound(&body, sides, how, chord)?;
    Ok(Change { body, faces: sources.0, edges: sources.1, vertices: sources.2 })
}

fn origins(table: &Table, items: &[Item], faces: &[Vec<Vec<(Key, bool)>>], edges: &[Key], verts: &[Key]) -> (Vec<Source>, Vec<Source>, Vec<Source>) {
    let own = |who: usize, k: u32| if who == 0 { Source::Old(k) } else { Source::Tool(k) };
    let fs: Vec<Source> = items.iter().map(|i| own(i.who, i.face as u32)).collect();
    // the faces beside every edge
    let mut beside: HashMap<Key, [Option<u32>; 2]> = HashMap::new();
    for (i, l) in items.iter().zip(faces) {
        for (k, _) in l.iter().flatten() {
            let b = beside.entry(*k).or_default();
            b[i.who] = Some(b[i.who].map_or(i.face as u32, |x| x.min(i.face as u32)));
        }
    }
    let es: Vec<Source> = edges
        .iter()
        .map(|k| match k {
            Key::Of(who, e) => own(*who, *e),
            Key::Piece(s) => table.piece_of(*s).unwrap_or_else(|| match beside[k] {
                [Some(old), Some(tool)] => Source::Meet { old, tool },
                [Some(old), None] => Source::Old(old),
                [None, tool] => Source::Tool(tool.unwrap_or(0)),
            }),
            Key::Pool(_) => Source::Tool(0),
        })
        .collect();
    let mut around: HashMap<Key, Vec<Source>> = HashMap::new();
    for (k, s) in edges.iter().zip(&es) {
        for v in table.ends(*k) {
            around.entry(v).or_default().push(*s);
        }
    }
    let vs = verts
        .iter()
        .map(|k| {
            if let Key::Of(who, v) = k {
                return own(*who, *v);
            }
            let l = &around[k];
            let meet = l.iter().filter_map(|s| if let Source::Meet { old, tool } = s { Some((*old, *tool)) } else { None }).min();
            let old = l.iter().filter_map(|s| if let Source::Old(e) = s { Some(*e) } else { None }).min();
            let tool = l.iter().filter_map(|s| if let Source::Tool(e) = s { Some(*e) } else { None }).min();
            match (meet, old, tool) {
                (Some((_, face)), Some(edge), _) => Source::Pierce { edge, face },
                (Some((face, _)), None, Some(edge)) => Source::Pierced { face, edge },
                (Some((old, tool)), None, None) => Source::Meet { old, tool },
                (None, Some(edge), t) => Source::Pierce { edge, face: t.unwrap_or(0) },
                (None, None, t) => Source::Tool(t.unwrap_or(0)),
            }
        })
        .collect();
    (fs, es, vs)
}

// round every vertex the faces must form one fan: two parts of a body must not hang together by
// a point
fn fans(b: &Body) -> bool {
    let n = b.vertices.len();
    // corners of faces at each vertex, joined where they share an edge end
    let mut corners: Vec<Vec<[(u32, bool); 2]>> = vec![Vec::new(); n];
    for f in &b.faces {
        for l in std::iter::once(&f.outer).chain(f.inner.iter()) {
            for (i, &(e, r)) in l.iter().enumerate() {
                let (e2, r2) = l[(i + 1) % l.len()];
                // (edge, is it the edge's start that lies here)
                corners[b.edge_ends(e, r).1 .0 as usize].push([(e.0, r), (e2.0, !r2)]);
            }
        }
    }
    corners.iter().all(|c| {
        if c.is_empty() {
            return false;
        }
        let mut group: Vec<usize> = (0..c.len()).collect();
        loop {
            let mut moved = false;
            for i in 0..c.len() {
                for j in 0..c.len() {
                    if c[i].iter().any(|x| c[j].contains(x)) && group[i] > group[j] {
                        group[i] = group[j];
                        moved = true;
                    }
                }
            }
            if !moved {
                break;
            }
        }
        group.iter().all(|&g| g == 0)
    })
}

// everything a result must pass
fn sound(b: &Body, sides: &[Side; 2], how: Combine, chord: f64) -> Result<(), Stop> {
    let odd = |t: &str| stop(Refusal::Touching, format!("the result does not close ({t}): the bodies meet too closely"));
    if let Err(e) = b.check() {
        if std::env::var_os("CADASTER_TRACE").is_some() {
            eprintln!("vertices {:?}", b.vertices);
            b.edges.iter().enumerate().for_each(|(i, e)| eprintln!("edge {i} {:.90}", format!("{e:?}")));
            b.faces.iter().enumerate().for_each(|(i, f)| eprintln!("face {i} {:.30} {:?} {:?}", format!("{:?}", f.surface), f.outer, f.inner));
        }
        let _ = e;
        return Err(odd("edges"));
    }
    if !fans(b) {
        return Err(odd("a point joins two parts"));
    }
    if std::env::var_os("CADASTER_TRACE").is_some() && b.volume_checked().is_err() {
        for (i, f) in b.faces.iter().enumerate() {
            eprintln!("measure face {i} {:.60} terms {:?} loops {:?} {:?}", format!("{:?}", f.surface), b.face_terms_checked(f), f.outer, f.inner);
            if b.face_terms_checked(f).is_none() {
                for &(e, r) in f.outer.iter().chain(f.inner.iter().flatten()) {
                    let (x, y) = b.edge_ends(e, r);
                    eprintln!("   edge {:.150} {:?} {:?}", format!("{:?}", b.edges[e.0 as usize]), b.pos(x), b.pos(y));
                }
            }
        }
    }
    let mut solids = 0;
    let mut sum = 0.0f64;
    for g in b.shell_groups() {
        let mut v = 0.0;
        for i in g {
            v += b.face_terms_checked(&b.faces[i]).ok_or_else(|| stop(Refusal::Unsupported, "the result cannot be measured"))?.0 / 3.0;
        }
        solids += (v > 0.0) as u32;
        sum += v;
    }
    if solids == 0 || !(sum > 0.0) {
        return Err(odd("inside out"));
    }
    if solids > 1 {
        return Err(stop(Refusal::Pieces, "the result falls into separate pieces"));
    }
    let v = b.volume_checked().map_err(|_| stop(Refusal::Unsupported, "the result cannot be measured"))?;
    let m = b.mesh_checked_rel(chord, MESH_REL).map_err(|_| stop(Refusal::Unsupported, "the result cannot be meshed"))?;
    if !closed(&m) || (mesh_volume(&m) / v - 1.0).abs() > 0.01 {
        return Err(odd("mesh"));
    }
    if !lines_agree(sides, &m, how, chord) {
        return Err(odd("along lines"));
    }
    Ok(())
}

/// The independent test: many lines through the place of the cut, and on each the stretches inside
/// the result against what the operation says about those inside the two bodies. A difference
/// counts when its middle lies clear of all three skins by more than the meshes may be off.
fn lines_agree(sides: &[Side; 2], m: &Mesh, how: Combine, chord: f64) -> bool {
    let (a, b) = (&sides[0], &sides[1]);
    let (lo, hi): (V3, V3) = match how {
        Combine::Fuse => b.all,
        _ => (std::array::from_fn(|k| a.all.0[k].max(b.all.0[k])), std::array::from_fn(|k| a.all.1[k].min(b.all.1[k]))),
    };
    if (0..3).any(|k| lo[k] > hi[k]) {
        return true;
    }
    let mid: V3 = std::array::from_fn(|k| 0.5 * (lo[k] + hi[k]));
    let half: V3 = std::array::from_fn(|k| 0.5 * (hi[k] - lo[k]) + 4.0 * chord);
    const N: usize = 25;
    for axis in 0..3 {
        // a direction near the axis, and lines spread over the box square to it
        let (x, y) = ((axis + 1) % 3, (axis + 2) % 3);
        let mut d = [0.0; 3];
        d[axis] = 1.0;
        d[x] = 0.0137;
        d[y] = -0.0091;
        let flat = |p: V3| {
            let t = p[axis] - mid[axis];
            [p[x] - mid[x] - t * d[x], p[y] - mid[y] - t * d[y]]
        };
        let place = |i: usize, h: f64| h * (2.0 * (i as f64 + 0.5 + 0.21 * ((i * 7 + 3) % 5) as f64 / 5.0) / (N as f64 + 0.3) - 1.0);
        let hits = |m: &Mesh| -> Vec<Vec<f64>> {
            let mut out = vec![Vec::new(); N * N];
            for t in &m.triangles {
                let p = t.map(|i| m.points[i as usize]);
                let q = p.map(flat);
                let range = |k: usize, h: f64| {
                    let (l, u) = (q.iter().map(|q| q[k]).fold(f64::MAX, f64::min), q.iter().map(|q| q[k]).fold(f64::MIN, f64::max));
                    let from = (((l / h + 1.0) * 0.5 * (N as f64 + 0.3) - 1.0).floor().max(0.0)) as usize;
                    let to = ((u / h + 1.0) * 0.5 * (N as f64 + 0.3) + 1.0).ceil().clamp(0.0, N as f64) as usize;
                    from.min(N)..to
                };
                for i in range(0, half[x]) {
                    for j in range(1, half[y]) {
                        let c = [place(i, half[x]), place(j, half[y])];
                        let side = |a: [f64; 2], b: [f64; 2]| {
                            // the same value for both triangles beside the edge
                            let turn = a > b;
                            let (a, b) = if turn { (b, a) } else { (a, b) };
                            let s = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
                            if turn { -s } else { s }
                        };
                        let (u, v, w) = (side(q[1], q[2]), side(q[2], q[0]), side(q[0], q[1]));
                        let k = u + v + w;
                        if ((u > 0.0 && v > 0.0 && w > 0.0) || (u < 0.0 && v < 0.0 && w < 0.0)) && k != 0.0 {
                            out[i * N + j].push((u * p[0][axis] + v * p[1][axis] + w * p[2][axis]) / k);
                        }
                    }
                }
            }
            out.iter_mut().for_each(|l| l.sort_by(f64::total_cmp));
            out
        };
        let (ha, hb, hr) = (hits(&a.mesh), hits(&b.mesh), hits(m));
        for i in 0..N * N {
            if [&ha[i], &hb[i], &hr[i]].iter().any(|l| l.len() % 2 == 1) {
                continue;
            }
            let mut ts: Vec<f64> = [&ha[i], &hb[i], &hr[i]].iter().flat_map(|l| l.iter().copied()).collect();
            ts.sort_by(f64::total_cmp);
            for w in ts.windows(2) {
                if w[1] - w[0] < 8.0 * chord {
                    continue;
                }
                let t = 0.5 * (w[0] + w[1]);
                let is = |l: &[f64]| l.iter().filter(|x| **x < t).count() % 2 == 1;
                let (ia, ib) = (is(&ha[i]), is(&hb[i]));
                let want = match how {
                    Combine::Cut => ia && !ib,
                    Combine::Common => ia && ib,
                    Combine::Fuse => ia || ib,
                };
                if want == is(&hr[i]) {
                    continue;
                }
                let c = [place(i / N, half[x]), place(i % N, half[y])];
                let mut p = [0.0; 3];
                p[axis] = t;
                p[x] = mid[x] + c[0] + (t - mid[axis]) * d[x];
                p[y] = mid[y] + c[1] + (t - mid[axis]) * d[y];
                let off = |m: &Mesh| m.triangles.iter().all(|t| crate::drill::point_tri_dist(p, &t.map(|i| m.points[i as usize])) > 3.0 * chord);
                if a.clear_of(p, 3.0 * chord) && b.clear_of(p, 3.0 * chord) && off(m) {
                    return false;
                }
            }
        }
    }
    true
}
