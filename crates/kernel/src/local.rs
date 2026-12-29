// the local boolean: cut, common and fuse where only the faces that meet are understood. Every
// face of one body that the other body provably does not touch (distance of the two triangle
// meshes) goes through as it is, whatever its form, with its edges and vertices. Faces that are
// touched must be planes, cylinders or cones; their edges may be of any kind. The tools of the
// round boolean do the geometry (round_geo, round_pair, round_arr); local_out.rs puts the
// result together and tests it.
//
// Two ways to look (`Look`): the first version meshes, measures and tests both bodies and the result as a whole; the other one
// only the faces that the place of the cut, or a line through it that the tests ask about, can meet (docs/research-speed.md).

use crate::boolean::Combine;
use crate::boolean_pool::{add3, len3, scale3, unit3, Loc, V3};
use crate::boxes::{apart, join, Box3, NOWHERE};
use crate::drill::{point_in_mesh, point_tri_dist, seg_tri_dist};
use crate::fillet::Look;
use crate::fillet_chain::Around;
use crate::fillet_clear::{point_in_body, Fine};
use crate::geom::{cross3, dot3, sub3};
use crate::local_curve::{free_of, Form, Free};
use crate::local_out::{finish, Item};
use crate::local_trace::crossing;
use crate::mesh::Mesh;
use crate::model::*;
use crate::refusal::{trace, Refusal};
use crate::round::reverse_loop;
use crate::round_arr::{arrange, faces_of_cycles_tip, split_segs_at};
use crate::round_geo::*;
use crate::round_pair::{clip_same, relation, section, Rel};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use crate::space;

/// where a face, edge or vertex of a changed body comes from. `old` counts in the body that was
/// changed, `tool` in the other one. Several with the same `Old` (or `Tool`) are the pieces of one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Source {
    /// the thing with this index in the old body, or a piece of it
    Old(u32),
    /// made by this face, edge or vertex of the tool, or a piece of it
    Tool(u32),
    /// an edge where these two faces meet (or the start point of such an edge when it is closed)
    Meet { old: u32, tool: u32 },
    /// a vertex where an edge of the old body goes through a face of the tool
    Pierce { edge: u32, face: u32 },
    /// a vertex where an edge of the tool goes through a face of the old body
    Pierced { face: u32, edge: u32 },
}

/// a changed body and where each of its faces, edges and vertices comes from
#[derive(Clone, Debug, PartialEq)]
pub struct Change {
    pub body: Body,
    pub faces: Vec<Source>,
    pub edges: Vec<Source>,
    pub vertices: Vec<Source>,
}

/// what became of a thing of the old body
#[derive(Clone, Debug, PartialEq)]
pub enum Became {
    /// one thing, with its new index (an edge or face may have lost a part)
    One(u32),
    Gone,
    /// it was cut into these
    Pieces(Vec<u32>),
}

/// for each of `n` old things what became of it, from one of the lists of a `Change`
pub fn became(now: &[Source], n: usize) -> Vec<Became> {
    let mut all: Vec<Vec<u32>> = vec![Vec::new(); n];
    for (i, s) in now.iter().enumerate() {
        if let Source::Old(k) = s {
            if let Some(l) = all.get_mut(*k as usize) {
                l.push(i as u32);
            }
        }
    }
    all.into_iter()
        .map(|l| match l.len() {
            0 => Became::Gone,
            1 => Became::One(l[0]),
            _ => Became::Pieces(l),
        })
        .collect()
}

/// why a change was refused: the kind, and in words what stood in the way
#[derive(Clone, Debug, PartialEq)]
pub struct Stop {
    pub refusal: Refusal,
    pub text: String,
}

impl std::fmt::Display for Stop {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.text)
    }
}

impl std::error::Error for Stop {}

pub(crate) fn stop(refusal: Refusal, text: impl Into<String>) -> Stop {
    let s = Stop { refusal, text: text.into() };
    if std::env::var_os("CADASTER_TRACE").is_some() {
        eprintln!("local: {:?} {}", s.refusal, s.text);
    }
    s
}

pub(crate) fn why(r: Refusal) -> Stop {
    stop(
        r,
        match r {
            Refusal::Touching => "the two bodies only touch somewhere, or meet too closely to decide",
            Refusal::NotFinite => "a coordinate is not a number",
            Refusal::BrokenModel => "the faces of a body do not close",
            _ => "a face or an edge at the cut has a form that cannot be cut yet",
        },
    )
}

/// Combines two bodies like `combine`, and tells where every face, edge and vertex of the result
/// comes from. `a` is the body that is changed, `b` the tool. Faces of either body that the other
/// one does not touch may have any form that `mesh_checked` knows and pass unchanged; faces that
/// are touched must be planes, cylinders or cones (else refused by name). The faces of `a` come
/// first, in their old order, then what `b` made.
pub fn change(a: &Body, b: &Body, how: Combine) -> Result<Change, Stop> {
    change_by(Look::Near, a, b, how)
}

pub(crate) fn change_by(look: Look, a: &Body, b: &Body, how: Combine) -> Result<Change, Stop> {
    for x in [a, b] {
        if x.vertices.iter().flatten().any(|v| !v.is_finite()) {
            return Err(why(Refusal::NotFinite));
        }
        look.check(x).map_err(why)?;
        if x.has_screw() {
            return Err(stop(Refusal::Unsupported, "a body with a thread or a twist cannot be cut yet"));
        }
    }
    let ((la, ha), (lb, hb)) = (reach(a), reach(b));
    if [la, ha, lb, hb].iter().flatten().any(|v| v.abs() > num!(limit.largest_size.local_change_by)) {
        return Err(stop(Refusal::Unsupported, "a body reaches farther than a kilometre"));
    }
    let size = |lo: V3, hi: V3| (0..3).map(|i| (hi[i] - lo[i]).powi(2)).sum::<f64>().sqrt();
    let (sa, sb) = (size(la, ha), size(lb, hb));
    if (0..3).any(|k| la[k] > hb[k] + num!(length.margin.local_change_by) || lb[k] > ha[k] + num!(length.margin.local_change_by)) {
        // the boxes are apart: nothing meets
        return match how {
            Combine::Cut => Ok(Change {
                body: Body { caps: Vec::new(), ..a.clone() },
                faces: (0..a.faces.len() as u32).map(Source::Old).collect(),
                edges: (0..a.edges.len() as u32).map(Source::Old).collect(),
                vertices: (0..a.vertices.len() as u32).map(Source::Old).collect(),
            }),
            Combine::Common => Err(stop(Refusal::Empty, "the two bodies do not meet")),
            Combine::Fuse => Err(stop(Refusal::Pieces, "the two bodies do not meet")),
        };
    }
    let chord = (num!(mesh.chord.local_change_by) * sa.max(sb)).min(num!(mesh.chord.local_change_by_3) * sa.min(sb)).clamp(num!(mesh.chord.local_change_by_2), num!(mesh.chord.local_change_by_4));
    match attempt(look, a, b, how, chord) {
        Err((_, true)) => attempt(look, a, b, how, chord / 8.0).map_err(|e| e.0),
        r => r.map_err(|e| e.0),
    }
}

// a box that surely holds the body
fn reach(b: &Body) -> (V3, V3) {
    let (mut lo, mut hi) = ([f64::MAX; 3], [f64::MIN; 3]);
    let mut take = |p: V3, r: f64| {
        for i in 0..3 {
            lo[i] = lo[i].min(p[i] - r);
            hi[i] = hi[i].max(p[i] + r);
        }
    };
    for k in 0..b.edges.len() {
        let ps = b.edge_curve(EdgeId(k as u32)).map_or_else(Vec::new, |c| c.samples(4));
        let step = ps.windows(2).map(|w| len3(sub3(w[1], w[0]))).fold(0.0, f64::max);
        let r = if matches!(b.edges[k], Edge::Line { .. }) { 0.0 } else { step };
        ps.into_iter().for_each(|p| take(p, r));
    }
    for f in &b.faces {
        match &f.surface {
            Surface::Sphere { origin, radius, .. } => take(*origin, *radius),
            Surface::Torus { origin, major, minor, .. } => take(*origin, major.abs() + minor),
            // (only a face that ends in the tip reaches it; the others get a box too large)
            Surface::Cone { origin, axis, radius, half_angle } if f.inner.is_empty() => take(crate::measure::cone_apex(*origin, *axis, *radius, *half_angle), 0.0),
            // the surface never leaves the hull of its control points
            Surface::Spline(s) => s.points.iter().for_each(|p| take(*p, 0.0)),
            _ => {}
        }
    }
    (lo, hi)
}

/// one of the two bodies while they are combined
pub(crate) struct Side<'a> {
    pub body: &'a Body,
    pub mesh: Mesh,
    // the triangles of every face and its box
    tris: Vec<Vec<u32>>,
    lo: Vec<V3>,
    hi: Vec<V3>,
    pub all: (V3, V3),
    /// the faces that are touched, as the round boolean holds them
    pub faces: Vec<Option<RFace>>,
    segs: Vec<Vec<Seg>>,
    // faces of the other body on the same surface; true: they look the same way
    co: Vec<Vec<(usize, bool)>>,
    // curves on which a face of the other body goes through this one
    cuts: Vec<Vec<(u32, usize)>>,
    pub vmap: HashMap<u32, u32>,
    /// the segment of an edge of a touched face, and whether the edge runs against it
    pub edge_of: HashMap<u32, (Seg, bool)>,
    /// where only the faces near the cut are meshed: tells whether a point that is clear of the skin is inside
    ask: Option<&'a dyn Fn(V3) -> Result<bool, Refusal>>,
}

/// Where a face can matter to the cut: three beams through the place where the bodies meet (for `Fuse`: through the whole tool),
/// one along each axis, wide enough for all the lines of `lines_agree` and for `margin` on every side. Every question of `attempt` and of the tests
/// is asked at a point of a face of one body that lies within the margin of the box of the other one, or on one of those
/// lines; and a face whose box is apart from the beams is farther than the margin from all of these
pub(crate) fn beams(all: [&Box3; 2], how: Combine, margin: f64) -> [Box3; 3] {
    let (lo, hi) = if how == Combine::Fuse { *all[1] } else { (std::array::from_fn(|k| all[0].0[k].max(all[1].0[k])), std::array::from_fn(|k| all[0].1[k].min(all[1].1[k]))) };
    let far = join(all[0], all[1]);
    std::array::from_fn(|axis| {
        // (the lines lean by less than 0.014 against the axis)
        let lean = num!(length.margin.local_beams) * (far.1[axis] - far.0[axis]) + num!(length.margin.local_beams_2) * margin;
        (std::array::from_fn(|k| if k == axis { far.0[k] } else { lo[k].min(hi[k]) - lean }), std::array::from_fn(|k| if k == axis { far.1[k] } else { hi[k].max(lo[k]) + lean }))
    })
}

/// the faces that come near one of the beams
pub(crate) fn in_beams(at: &Around, beams: &[Box3; 3], margin: f64) -> Vec<FaceId> {
    (0..at.boxes().len()).filter(|f| beams.iter().any(|b| !apart(b, &at.boxes()[*f], margin))).map(|f| FaceId(f as u32)).collect()
}

impl<'a> Side<'a> {
    fn new(body: &'a Body, chord: f64) -> Result<Side<'a>, Stop> {
        let mesh = body.mesh_checked_rel(chord, num!(mesh.heuristic.mesh_mesh_rel)).map_err(|_| stop(Refusal::Unsupported, "a face of the body cannot be meshed"))?;
        Ok(Side::with(body, mesh))
    }

    /// `new` with only the faces in the beams meshed
    fn near(at: &Around<'a>, chord: f64, beams: &[Box3; 3], margin: f64, ask: &'a dyn Fn(V3) -> Result<bool, Refusal>) -> Result<Side<'a>, Stop> {
        let some = in_beams(at, beams, margin);
        let mesh = at.body.mesh_part_rel(at, chord, num!(mesh.heuristic.mesh_mesh_rel), &some).map_err(|_| stop(Refusal::Unsupported, "a face of the body cannot be meshed"))?;
        Ok(Side::part(at, mesh, ask))
    }

    /// a body of which `mesh` has some faces, and of the others the boxes of boxes.rs, which hold them
    pub fn part(at: &Around<'a>, mesh: Mesh, ask: &'a dyn Fn(V3) -> Result<bool, Refusal>) -> Side<'a> {
        let mut s = Side::with(at.body, mesh);
        for (f, b) in at.boxes().iter().enumerate().filter(|(f, _)| s.tris[*f].is_empty()) {
            (s.lo[f], s.hi[f]) = *b;
        }
        s.all = at.boxes().iter().fold(NOWHERE, |a, b| join(&a, b));
        s.ask = Some(ask);
        s
    }

    /// `clear_of`, where a face that is not meshed counts as near when its box is
    pub fn surely_clear_of(&self, p: V3, m: f64) -> bool {
        self.clear_of(p, m) && (0..self.tris.len()).all(|f| !self.tris[f].is_empty() || (0..3).any(|k| p[k] < self.lo[f][k] - m || p[k] > self.hi[f][k] + m))
    }

    fn with(body: &'a Body, mesh: Mesh) -> Side<'a> {
        let n = body.faces.len();
        let mut s = Side {
            body,
            tris: vec![Vec::new(); n],
            lo: vec![[f64::MAX; 3]; n],
            hi: vec![[f64::MIN; 3]; n],
            all: ([f64::MAX; 3], [f64::MIN; 3]),
            faces: vec![None; n],
            segs: vec![Vec::new(); n],
            co: vec![Vec::new(); n],
            cuts: vec![Vec::new(); n],
            vmap: HashMap::new(),
            edge_of: HashMap::new(),
            ask: None,
            mesh,
        };
        for (t, &f) in s.mesh.face_of.iter().enumerate() {
            let f = f as usize;
            s.tris[f].push(t as u32);
            for p in s.mesh.triangles[t].map(|i| s.mesh.points[i as usize]) {
                for k in 0..3 {
                    s.lo[f][k] = s.lo[f][k].min(p[k]);
                    s.hi[f][k] = s.hi[f][k].max(p[k]);
                    s.all.0[k] = s.all.0[k].min(p[k]);
                    s.all.1[k] = s.all.1[k].max(p[k]);
                }
            }
        }
        s
    }

    pub fn tri(&self, t: u32) -> [V3; 3] {
        self.mesh.triangles[t as usize].map(|i| self.mesh.points[i as usize])
    }

    // the triangles of face f that come within m of a box
    fn near_box(&self, f: usize, lo: &V3, hi: &V3, m: f64) -> Vec<[V3; 3]> {
        self.tris[f].iter().map(|&t| self.tri(t)).filter(|t| !off_box(t, lo, hi, m)).collect()
    }

    /// is a point farther than m from the skin of the body
    pub fn clear_of(&self, p: V3, m: f64) -> bool {
        (0..self.tris.len()).all(|f| {
            (0..3).any(|k| p[k] < self.lo[f][k] - m || p[k] > self.hi[f][k] + m)
                || self.tris[f].iter().all(|&t| {
                    let t = self.tri(t);
                    off_box(&t, &p, &p, m) || point_tri_dist(p, &t) > m
                })
        })
    }

    /// is a point that is clear of the skin inside
    pub fn holds(&self, p: V3) -> bool {
        (0..3).all(|k| p[k] >= self.all.0[k] && p[k] <= self.all.1[k]) && point_in_mesh(&self.mesh, p)
    }

    /// `holds`; where only a part of the body is meshed, by the faces that the rays meet
    pub fn inside(&self, p: V3) -> Result<bool, Stop> {
        match self.ask {
            None => Ok(self.holds(p)),
            Some(ask) => Ok((0..3).all(|k| p[k] >= self.all.0[k] && p[k] <= self.all.1[k]) && ask(p).map_err(|_| stop(Refusal::Unsupported, "a face of the body cannot be meshed"))?),
        }
    }

    /// the directions out of the material at the places of `points_of`
    pub fn ways_of(&self, f: usize) -> Vec<V3> {
        let mut l: Vec<(f64, V3)> = self.tris[f]
            .iter()
            .map(|&t| {
                let [a, b, c] = self.tri(t);
                let n = space::tri_normal(a, b, c);
                (len3(n), unit3(n).unwrap_or([0.0; 3]))
            })
            .collect();
        l.sort_by(|a, b| b.0.total_cmp(&a.0));
        l.truncate(60);
        l.into_iter().map(|x| x.1).collect()
    }

    // some points of a face, the middle of its largest triangle first
    pub fn points_of(&self, f: usize) -> Vec<V3> {
        let mut l: Vec<(f64, V3)> = self.tris[f]
            .iter()
            .map(|&t| {
                let [a, b, c] = self.tri(t);
                (len3(space::tri_normal(a, b, c)), scale3(add3(add3(a, b), c), 1.0 / 3.0))
            })
            .collect();
        l.sort_by(|a, b| b.0.total_cmp(&a.0));
        l.truncate(60);
        l.into_iter().map(|x| x.1).collect()
    }
}

fn off_box(t: &[V3; 3], lo: &V3, hi: &V3, m: f64) -> bool {
    (0..3).any(|k| t.iter().all(|p| p[k] < lo[k] - m) || t.iter().all(|p| p[k] > hi[k] + m))
}

// do the meshes of two faces come within m of each other
fn close(a: &Side, i: usize, b: &Side, j: usize, m: f64) -> bool {
    if (0..3).any(|k| a.lo[i][k] > b.hi[j][k] + m || b.lo[j][k] > a.hi[i][k] + m) {
        return false;
    }
    let ta = a.near_box(i, &b.lo[j], &b.hi[j], m);
    let tb = b.near_box(j, &a.lo[i], &a.hi[i], m);
    ta.iter().any(|t| {
        let lo: V3 = std::array::from_fn(|k| t.iter().map(|p| p[k]).fold(f64::MAX, f64::min));
        let hi: V3 = std::array::from_fn(|k| t.iter().map(|p| p[k]).fold(f64::MIN, f64::max));
        tb.iter().any(|u| {
            !off_box(u, &lo, &hi, m) && (0..3).any(|k| seg_tri_dist(t[k], t[(k + 1) % 3], u) <= m || seg_tri_dist(u[k], u[(k + 1) % 3], t) <= m)
        })
    })
}

pub(crate) fn words(b: &Body, i: usize) -> String {
    let kind = match &b.faces[i].surface {
        Surface::Plane { .. } => "flat",
        Surface::Cylinder { .. } => "cylinder",
        Surface::Cone { .. } => "cone",
        Surface::Sphere { .. } => "sphere",
        Surface::Torus { .. } => "torus",
        _ => "free-form",
    };
    format!("face {i} ({kind})")
}

// the surface as the round boolean holds it; `far`: the largest radius of the face
fn surf_of(f: &Face, far: f64) -> Result<Surf, Refusal> {
    let mut s = f.surface.clone();
    if let Surface::Cone { origin, axis, radius, half_angle } = &mut s {
        if *radius <= num!(length.smallest_size.solids) {
            // held by its tip: any other cross-section does as well
            *origin = std::array::from_fn(|i| origin[i] + axis[i] * (far - *radius) / half_angle.tan());
            *radius = far;
        }
    }
    let mut out = Surf::from_face(&s, f.outward)?;
    out.src = f.surface.clone();
    Ok(out)
}

fn load_edge(geo: &mut Geo, s: &mut Side, e: EdgeId) -> Result<(Seg, bool), Stop> {
    if let Some(x) = s.edge_of.get(&e.0) {
        return Ok(*x);
    }
    let b = s.body;
    let (from, to) = b.edge_ends(e, false);
    for v in [from, to] {
        if !s.vmap.contains_key(&v.0) {
            let id = geo.pool.add(b.pos(v)).map_err(why)?;
            if s.vmap.values().any(|&x| x == id) {
                return Err(stop(Refusal::Unsupported, "two vertices of a body lie at the same place"));
            }
            s.vmap.insert(v.0, id);
        }
    }
    let (va, vb) = (s.vmap[&from.0], s.vmap[&to.0]);
    let bad = || why(Refusal::Unsupported);
    let turned = |flip: bool, k: u32| if flip { (Seg { curve: k, a: vb, b: va }, true) } else { (Seg { curve: k, a: va, b: vb }, false) };
    let out = match &b.edges[e.0 as usize] {
        Edge::Line { .. } => {
            let (p, q) = (b.pos(from), b.pos(to));
            let d = unit3(sub3(q, p)).ok_or_else(bad)?;
            let (k, _) = geo.intern(Curve::Line { p, d });
            geo.line_seg(k, va, vb)
        }
        Edge::Circle { center, axis, radius, .. } | Edge::Arc { center, axis, radius, .. } => {
            let n = unit3(*axis).ok_or_else(bad)?;
            let d = sub3(b.pos(from), *center);
            let ex = scale3(unit3(sub3(d, scale3(n, dot3(d, n)))).ok_or_else(bad)?, *radius);
            let (k, flip) = geo.intern(Curve::Conic { c: *center, ex, ey: cross3(n, ex) });
            turned(flip, k)
        }
        Edge::Ellipse { center, major, minor, .. } | Edge::EllipseArc { center, major, minor, .. } => {
            let (k, flip) = geo.intern(Curve::Conic { c: *center, ex: *major, ey: *minor });
            turned(flip, k)
        }
        edge => {
            let (f, against, t0, t1) = free_of(edge, (b.pos(from), b.pos(to))).ok_or_else(bad)?;
            let spline = matches!(f.form, Form::Spline { .. });
            let (k, flip) = geo.intern(Curve::Free(Rc::new(f)));
            let r = turned(flip != against, k);
            if spline {
                geo.pin(k, r.0.a, t0);
                if r.0.b != r.0.a {
                    geo.pin(k, r.0.b, t1);
                }
            }
            r
        }
    };
    s.edge_of.insert(e.0, out);
    Ok(out)
}

fn load_face(geo: &mut Geo, s: &mut Side, i: usize) -> Result<(), Stop> {
    if s.faces[i].is_some() {
        return Ok(());
    }
    let b = s.body;
    let f = &b.faces[i];
    let mut far = num!(march.reach.local_load_face_3);
    let mut loose = 0.0f64;
    let mut seen: HashSet<u32> = HashSet::new();
    let mut loops: Vec<Vec<Use>> = Vec::new();
    for l in std::iter::once(&f.outer).chain(f.inner.iter()) {
        let mut uses = Vec::new();
        for &(e, r) in l {
            if !seen.insert(e.0) {
                return Err(stop(Refusal::Unsupported, format!("{} has a seam: it cannot be cut yet", words(b, i))));
            }
            let (seg, back) = load_edge(geo, s, e)?;
            uses.push((seg, back != r));
            let (x, y) = b.edge_ends(e, false);
            let mut ps = b.edge_curve(e).map_or_else(Vec::new, |c| c.samples(6));
            ps.extend([b.pos(x), b.pos(y)]);
            for p in ps {
                loose = loose.max(crate::step_check::surface_gap(&f.surface, p));
                if let Surface::Cone { origin, axis, .. } = &f.surface {
                    let d = sub3(p, *origin);
                    far = far.max(len3(sub3(d, scale3(*axis, dot3(d, *axis)))));
                }
            }
        }
        loops.push(uses);
    }
    if loose > num!(march.reach.local_load_face_2) {
        return Err(stop(Refusal::Unsupported, format!("the edges of {} lie too far off it", words(b, i))));
    }
    let surf = surf_of(f, far).map_err(why)?;
    if surf.kind == Kind::Cone {
        // a loop through the tip has no picture in the unrolled face
        if s.vmap.iter().any(|(&v, _)| len3(sub3(b.vertices[v as usize], surf.o)) < num!(length.lies_on.model_side_along) && loops.iter().flatten().any(|u| s.vmap[&v] == u.0.a || s.vmap[&v] == u.0.b)) {
            return Err(stop(Refusal::Unsupported, format!("{} is cut at its tip", words(b, i))));
        }
    }
    let turns: i32 = loops.iter().map(|l| loop_poly(geo, &surf, l).nu).sum();
    let tip = surf.kind == Kind::Cone && turns == -1;
    let form = || stop(Refusal::Unsupported, format!("the outline of {} is not understood", words(b, i)));
    let mut regions = faces_of_cycles_tip(geo, &surf, loops.clone(), tip).map_err(|_| form())?;
    if regions.len() != 1 || regions[0].len() != loops.len() {
        return Err(form());
    }
    let mut r = RFace::new(geo, surf, regions.remove(0));
    if tip {
        for k in 0..3 {
            r.lo[k] = r.lo[k].min(r.surf.o[k]);
            r.hi[k] = r.hi[k].max(r.surf.o[k]);
        }
    }
    r.tip = tip;
    r.eased = true;
    r.loose = if loose > num!(march.reach.local_load_face) { loose } else { 0.0 };
    geo.tol = geo.tol.max(num!(relative.factor_on_tolerance.local_load_face) * r.loose);
    s.segs[i] = r.segs().collect();
    s.faces[i] = Some(r);
    Ok(())
}

// how the surfaces of two faces meet: `relation`, and besides planes that cut cones in any way
fn meet(geo: &Geo, f: &RFace, g: &RFace) -> Result<Rel, Refusal> {
    match (f.surf.kind, g.surf.kind) {
        (Kind::Plane, Kind::Cone) => plane_cone(&f.surf, &g.surf),
        (Kind::Cone, Kind::Plane) => plane_cone(&g.surf, &f.surf),
        (Kind::Cyl | Kind::Cone, Kind::Cyl | Kind::Cone) => match relation(geo, f, g) {
            Err(Refusal::Unsupported) => crossing(f, g).map(Rel::Curves),
            r => r,
        },
        _ => relation(geo, f, g),
    }
}

// With q = p - tip = h n + x m + y w (n the plane's normal, m the axis laid into the plane, w
// square to both, h the distance of the plane) the cone |q|^2 C = (q . axis)^2, C = cos^2 of the
// half angle, gives (C - s^2) x^2 - 2 h c s x + C y^2 + h^2 (C - c^2) = 0, c and s the parts of
// the axis along n and m: an ellipse, a parabola or a hyperbola by the sign of C - s^2.
fn plane_cone(p: &Surf, k: &Surf) -> Result<Rel, Refusal> {
    let n = p.a;
    let h = dot3(n, sub3(p.o, k.o));
    let c = dot3(n, k.a);
    let big = 1.0 / (1.0 + k.th * k.th);
    let along = sub3(k.a, scale3(n, c));
    let s = len3(along);
    let foot = add3(k.o, scale3(n, h));
    if s < num!(angle.parallel.round) {
        // square to the axis
        let z = h / c;
        return if z.abs() <= num!(relative.conic_coefficient.local_plane_cone) {
            Err(Refusal::Touching)
        } else if z < 0.0 {
            Ok(Rel::Apart)
        } else {
            let r = z * k.th;
            Ok(Rel::Curves(vec![Curve::Conic { c: add3(k.o, scale3(k.a, z)), ex: scale3(k.u0, r), ey: scale3(cross3(k.a, k.u0), r) }]))
        };
    }
    let m = scale3(along, 1.0 / s);
    let w = cross3(n, m);
    let d = big - s * s;
    if h.abs() <= num!(relative.conic_coefficient.lean) {
        // through the tip: two straight lines, or the tip alone
        if d > num!(relative.conic_coefficient.local) {
            return Ok(Rel::Apart);
        }
        if d > -num!(relative.conic_coefficient.local) {
            return Err(Refusal::Touching);
        }
        let t = (-d / big).sqrt();
        let line = |t: f64| unit3(add3(m, scale3(w, t))).map(|d| Curve::Line { p: k.o, d }).ok_or(Refusal::Unsupported);
        return Ok(Rel::Curves(vec![line(t)?, line(-t)?]));
    }
    let free = |form: Form| Curve::Free(Rc::new(Free::new(form, None, f64::NEG_INFINITY, f64::INFINITY)));
    if d.abs() < num!(relative.conic_coefficient.lean_conic) {
        if h * c <= 0.0 {
            return Ok(Rel::Apart);
        }
        let x0 = h * (big - c * c) / (2.0 * c * s);
        return Ok(Rel::Curves(vec![free(Form::Parabola { c: add3(foot, scale3(m, x0)), x: m, y: w, f: h * c * s / (2.0 * big) })]));
    }
    if d.abs() < num!(relative.conic_coefficient.lean) {
        return Err(Refusal::Unsupported);
    }
    let mid = add3(foot, scale3(m, h * c * s / d));
    if d > 0.0 {
        if h * c <= 0.0 {
            return Ok(Rel::Apart);
        }
        let rx = h.abs() * (big * (1.0 - big)).sqrt() / d;
        let ry = h.abs() * ((1.0 - big) / d).sqrt();
        let (ex, ey) = if rx >= ry { (scale3(m, rx), scale3(w, ry)) } else { (scale3(w, ry), scale3(m, -rx)) };
        Ok(Rel::Curves(vec![Curve::Conic { c: mid, ex, ey }]))
    } else {
        let a = h.abs() * (big * (1.0 - big)).sqrt() / -d;
        let b = h.abs() * ((1.0 - big) / -d).sqrt();
        Ok(Rel::Curves(vec![free(Form::Hyperbola { c: mid, x: m, y: w, a, b })]))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Class {
    In,
    Out,
    OnSame,
    OnOpp,
}

// on the shared surface of faces of the other body? None: not decided at this point
fn on_other(geo: &Geo, co: &[(usize, bool)], other: &Side, p: V3) -> Option<Option<Class>> {
    for &(g, same) in co {
        match other.faces[g].as_ref()?.locate(geo, p) {
            Ok(Loc::In) => return Some(Some(if same { Class::OnSame } else { Class::OnOpp })),
            Ok(Loc::Out) => {}
            _ => return None,
        }
    }
    Some(None)
}

// a whole face of `own` that no face of `other` goes through
fn place_whole(geo: &Geo, own: &Side, i: usize, other: &Side, margin: f64) -> Result<Class, Stop> {
    let near = (0..3).all(|k| own.lo[i][k] <= other.all.1[k] + margin && own.hi[i][k] >= other.all.0[k] - margin);
    if !near {
        return Ok(Class::Out);
    }
    for p in own.points_of(i) {
        if !own.co[i].is_empty() {
            let on = own.faces[i].as_ref().map_or(p, |f| f.surf.unchart(f.surf.chart(p)));
            match on_other(geo, &own.co[i], other, on) {
                None => continue,
                Some(Some(c)) => return Ok(c),
                Some(None) => {}
            }
        }
        if other.clear_of(p, margin) {
            return Ok(if other.inside(p)? { Class::In } else { Class::Out });
        }
    }
    Err(why(trace(Refusal::Touching, file!(), line!())))
}

// a piece of a cut face: on which side of the faces that cut it does it lie
fn place_piece(geo: &Geo, own: &Side, i: usize, loops: &[Vec<Use>], sample: V3, other: &Side, margin: f64) -> Result<Class, Stop> {
    if !own.co[i].is_empty() {
        match on_other(geo, &own.co[i], other, sample) {
            None => return Err(why(trace(Refusal::Touching, file!(), line!()))),
            Some(Some(c)) => return Ok(c),
            Some(None) => {}
        }
    }
    let Some(f) = own.faces[i].as_ref() else { return Err(why(Refusal::Unsupported)) };
    let mine: HashSet<u32> = f.segs().map(|s| s.curve).collect();
    let mut vote: Option<Class> = None;
    for &(s, back) in loops.iter().flatten() {
        if mine.contains(&s.curve) {
            continue;
        }
        let (t0, t1) = geo.range(s);
        let t = 0.5 * (t0 + t1);
        let p = geo.at(s, t);
        let Some(mut d) = unit3(geo.curves[s.curve as usize].deriv(t)) else { continue };
        if back {
            d = scale3(d, -1.0);
        }
        // the piece lies to the left of its outline, seen from outside
        let left = cross3(f.surf.normal_at(p), d);
        for &(k, g) in &own.cuts[i] {
            let Some(o) = other.faces[g].as_ref().filter(|_| k == s.curve) else { continue };
            if !matches!(o.locate(geo, p), Ok(Loc::In)) {
                continue;
            }
            let x = dot3(left, o.surf.normal_at(p));
            if x.abs() < num!(length.lies_on.model_side_along) {
                continue;
            }
            let c = if x > 0.0 { Class::Out } else { Class::In };
            if vote.is_some_and(|v| v != c) {
                return Err(why(trace(Refusal::Touching, file!(), line!())));
            }
            vote = Some(c);
        }
    }
    if other.clear_of(sample, margin) {
        let c = if other.inside(sample)? { Class::In } else { Class::Out };
        if vote.is_some_and(|v| v != c) {
            return Err(why(trace(Refusal::Touching, file!(), line!())));
        }
        vote = Some(c);
    }
    vote.ok_or_else(|| why(trace(Refusal::Touching, file!(), line!())))
}

// true with the refusal: a finer mesh may tell more
fn attempt(look: Look, a: &Body, b: &Body, how: Combine, chord: f64) -> Result<Change, (Stop, bool)> {
    let hard = |s: Stop| (s, false);
    let margin = num!(mesh.heuristic.local_attempt) * chord + num!(length.margin.local_attempt);
    let maps = [Around::new(a), Around::new(b)];
    let fine = [Fine::new(&maps[0], &[chord, chord / 4.0]), Fine::new(&maps[1], &[chord, chord / 4.0])];
    let (ask_a, ask_b) = (|p: V3| point_in_body(&fine[0], p), |p: V3| point_in_body(&fine[1], p));
    let mut sides = match look {
        Look::Whole => [Side::new(a, chord).map_err(hard)?, Side::new(b, chord).map_err(hard)?],
        Look::Near => {
            let all = [0, 1].map(|k| maps[k].boxes().iter().fold(NOWHERE, |a, b| join(&a, b)));
            let beams = beams([&all[0], &all[1]], how, margin);
            [Side::near(&maps[0], chord, &beams, margin, &ask_a).map_err(hard)?, Side::near(&maps[1], chord, &beams, margin, &ask_b).map_err(hard)?]
        }
    };
    // The pairs that may meet. In which order curves are met, and so where the loops of the cut faces begin, hangs on this list, and the mesh
    // of the whole body may be finer than these parts of it (its volume is held to 0.2 %): where a finer mesh could tell
    // otherwise of a pair, the first version decides
    if look == Look::Near {
        let bent = |b: &Body, f: usize| {
            let f = &b.faces[f];
            !matches!(f.surface, Surface::Plane { .. }) || std::iter::once(&f.outer).chain(f.inner.iter()).flatten().any(|u| !matches!(b.edges[u.0 .0 as usize], Edge::Line { .. }))
        };
        for i in 0..a.faces.len() {
            for j in 0..b.faces.len() {
                let at = |m: f64| close(&sides[0], i, &sides[1], j, m);
                if at(margin + num!(mesh.heuristic.local_attempt_2) * chord) && (bent(a, i) || bent(b, j)) && !at(margin - num!(mesh.heuristic.local_attempt_2) * chord) {
                    return attempt(Look::Whole, a, b, how, chord);
                }
            }
        }
    }
    let mut pairs = Vec::new();
    for i in 0..a.faces.len() {
        for j in 0..b.faces.len() {
            if close(&sides[0], i, &sides[1], j, margin) {
                for (s, k) in [(&sides[0], i), (&sides[1], j)] {
                    if !matches!(s.body.faces[k].surface, Surface::Plane { .. } | Surface::Cylinder { .. } | Surface::Cone { .. }) {
                        return Err((stop(Refusal::Unsupported, format!("the cut meets {}: such a face cannot be cut yet", words(s.body, k))), true));
                    }
                }
                pairs.push((i, j));
            }
        }
    }
    let mut geo = Geo::new();
    for &(i, j) in &pairs {
        load_face(&mut geo, &mut sides[0], i).map_err(hard)?;
        load_face(&mut geo, &mut sides[1], j).map_err(hard)?;
    }
    for &(i, j) in &pairs {
        let (Some(f), Some(g)) = (sides[0].faces[i].clone(), sides[1].faces[j].clone()) else { continue };
        let named = |r: Refusal| {
            let s = format!("{} of the part and {} of the tool", words(a, i), words(b, j));
            match r {
                Refusal::Touching => (stop(r, format!("{s} only touch, or meet too closely to decide")), false),
                _ => (stop(r, format!("{s} meet in a curve that is not supported yet")), false),
            }
        };
        match meet(&geo, &f, &g).map_err(named)? {
            Rel::Apart => {}
            Rel::Curves(cs) => {
                for s in section(&mut geo, &f, &g, cs).map_err(named)? {
                    sides[0].segs[i].push(s);
                    sides[1].segs[j].push(s);
                    sides[0].cuts[i].push((s.curve, j));
                    sides[1].cuts[j].push((s.curve, i));
                }
            }
            Rel::Same(same) => {
                sides[0].co[i].push((j, same));
                sides[1].co[j].push((i, same));
                let s = clip_same(&mut geo, &g, &f).map_err(named)?;
                sides[0].segs[i].extend(s);
                let s = clip_same(&mut geo, &f, &g).map_err(named)?;
                sides[1].segs[j].extend(s);
            }
        }
    }
    let used: HashSet<u32> = sides.iter().flat_map(|s| s.segs.iter().flatten()).flat_map(|s| [s.a, s.b]).collect();
    let mut items: Vec<Item> = Vec::new();
    for who in 0..2 {
        let (own, other) = (&sides[who], &sides[1 - who]);
        for i in 0..own.body.faces.len() {
            let keep = |c: Class| match (how, who) {
                (Combine::Cut, 0) => c == Class::Out || c == Class::OnOpp,
                (Combine::Cut, _) => c == Class::In,
                (Combine::Common, 0) => c == Class::In || c == Class::OnSame,
                (Combine::Common, _) => c == Class::In,
                (Combine::Fuse, 0) => c == Class::Out || c == Class::OnSame,
                (Combine::Fuse, _) => c == Class::Out,
            };
            let flip = who == 1 && how == Combine::Cut;
            let Some(f) = &own.faces[i] else {
                if keep(place_whole(&geo, own, i, other, margin).map_err(hard)?) {
                    items.push(Item { who, face: i, surf: None, tip: false, loops: Vec::new(), flip });
                }
                continue;
            };
            let mut l = own.segs[i].clone();
            l.sort();
            l.dedup();
            let l = split_segs_at(&geo, &l, Some(&used)).map_err(why).map_err(hard)?;
            let old: HashSet<Seg> = f.segs().collect();
            let pieces: Vec<Vec<Vec<Use>>> = if l.len() == old.len() && l.iter().all(|s| old.contains(s)) {
                if keep(place_whole(&geo, own, i, other, margin).map_err(hard)?) { vec![f.loops.clone()] } else { vec![] }
            } else {
                let mut kept = Vec::new();
                for p in arrange(&geo, f, &l).map_err(why).map_err(hard)? {
                    if keep(place_piece(&geo, own, i, &p.loops, p.sample, other, margin).map_err(hard)?) {
                        kept.push(p.loops);
                    }
                }
                kept
            };
            for loops in pieces {
                let (surf, loops) = if flip { (f.surf.flipped(), loops.iter().map(|l| reverse_loop(l)).collect()) } else { (f.surf.clone(), loops) };
                items.push(Item { who, face: i, surf: Some(surf), tip: f.tip, loops, flip });
            }
        }
    }
    finish(look, &geo, &sides, items, how, chord).map_err(hard)
}
