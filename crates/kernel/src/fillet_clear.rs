// what a fillet needs to know before it changes a body: is the stretch of a flat face that it
// covers free of other edges, and is the room between the edge and the fillet free of other faces.
// Everything is conservative: a curve or a round face counts as a little thicker than it is.

use crate::boolean_pool::{frame, len3};
use crate::boxes::{apart, box_of, edge_box, Box3, Cover, Tree};
use crate::drill::{hits_in_tree, point_in_mesh, seg_hits_tri, seg_tri_dist, RAYS};
use crate::fillet_chain::Around;
use crate::geom::{dot3, point_in_poly, seg_seg_dist};
use crate::mesh::Mesh;
use crate::model::*;
use crate::refusal::{trace, Refusal};
use std::cell::{OnceCell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

/// what is nearer than this (mm) counts as touching
#[allow(dead_code)] pub const GAP: f64 = crate::numbers::DEFAULT.length.contact.fillet_gap;

/// an edge as a chain of points, and how far the curve may lie off the chain (0 for a line)
pub(crate) fn chain(b: &Body, e: EdgeId) -> Option<(Vec<Vec3>, f64)> {
    let c = b.edge_curve(e)?;
    if matches!(b.edges[e.0 as usize], Edge::Line { .. }) {
        return Some((c.samples(1), 0.0));
    }
    let p = c.samples(256);
    // the bulge between every second point: four times that between neighbours
    let off = p.chunks(2).zip(p.iter().skip(2).step_by(2)).filter(|(w, _)| w.len() == 2);
    let off = off.map(|(w, z)| len3(std::array::from_fn(|i| w[1][i] - (w[0][i] + z[i]) / 2.0))).fold(0.0, f64::max);
    Some((p, off))
}

/// is a polygon in the plane of face `f` farther than GAP from every edge of the face but `skip`,
/// with no such edge inside it
pub(crate) fn free_on_plane(b: &Body, f: FaceId, n: Vec3, poly: &[Vec3], skip: &[EdgeId]) -> bool {
    let (x, y) = frame(n);
    let flat = |p: &Vec3| [dot3(*p, x), dot3(*p, y)];
    let poly: Vec<[f64; 2]> = poly.iter().map(flat).collect();
    let bounds = |l: &[[f64; 2]]| l.iter().fold([f64::MAX, f64::MAX, f64::MIN, f64::MIN], |a, p| [a[0].min(p[0]), a[1].min(p[1]), a[2].max(p[0]), a[3].max(p[1])]);
    let far = |a: [f64; 4], c: [f64; 4], m: f64| a[0] > c[2] + m || c[0] > a[2] + m || a[1] > c[3] + m || c[1] > a[3] + m;
    let box_p = bounds(&poly);
    let face = &b.faces[f.0 as usize];
    std::iter::once(&face.outer).chain(face.inner.iter()).flatten().filter(|u| !skip.contains(&u.0)).all(|&(e, _)| {
        let Some((pts, off)) = chain(b, e) else { return false };
        let m = num!(length.margin.fillet_gap) + off;
        let pts: Vec<[f64; 2]> = pts.iter().map(flat).collect();
        if far(bounds(&pts), box_p, m) {
            return true;
        }
        !point_in_poly(&poly, pts[0])
            && pts.windows(2).all(|w| {
                far(bounds(w), box_p, m) || (0..poly.len()).all(|i| seg_seg_dist(w[0], w[1], poly[i], poly[(i + 1) % poly.len()]) > m)
            })
    })
}

/// at most as far as `chain` may find the curve of an edge off its points
pub(crate) fn bulge(b: &Body, e: EdgeId, of: &Box3) -> f64 {
    match &b.edges[e.0 as usize] {
        Edge::Line { .. } => 0.0,
        // (256 pieces of a quarter turn: 2e-5 of the radius)
        Edge::Circle { radius, .. } | Edge::Arc { radius, .. } => num!(march.nudge.fillet_bulge) * radius,
        Edge::Ellipse { major, .. } | Edge::EllipseArc { major, .. } => num!(march.nudge.fillet_bulge) * len3(*major),
        _ => len3(crate::geom::sub3(of.1, of.0)),
    }
}

/// `free_on_plane` for a face with many edges: an edge whose box is apart from that of the polygon by more than that test
/// asks for is free of it, and is not cut into points
pub(crate) fn free_on_plane_near(b: &Body, f: FaceId, n: Vec3, poly: &[Vec3], skip: &[EdgeId]) -> bool {
    let (face, own) = (&b.faces[f.0 as usize], box_of(poly));
    let mut skip = skip.to_vec();
    for &(e, _) in std::iter::once(&face.outer).chain(face.inner.iter()).flatten() {
        let of = edge_box(b, e);
        if apart(&of, &own, num!(relative.factor_on_tolerance.fillet_free_on_plane_near) * num!(length.contact.fillet_gap) + bulge(b, e, &of)) {
            skip.push(e);
        }
    }
    free_on_plane(b, f, n, poly, &skip)
}

/// Does every edge of a face, but for those of `skip`, stay farther from some triangles than GAP, its own bulge and `more`? The first version
/// (at the end of `wall_free`) measures from each of the 256 pieces of each edge to each triangle; here a tree finds the triangles near a piece, and
/// only the cheap half of that measure, whether the piece goes through the triangle, is asked of all pairs: for a piece in the plane of the
/// triangle its answer hangs on the rounding and may be yes from afar, and then the first version refuses, too
pub(crate) fn edges_clear(b: &Body, f: FaceId, tris: &[Tri], more: f64, skip: &[EdgeId]) -> Result<bool, Refusal> {
    let (face, flock) = (&b.faces[f.0 as usize], Flock::of(tris));
    for &(e, _) in std::iter::once(&face.outer).chain(face.inner.iter()).flatten().filter(|u| !skip.contains(&u.0)) {
        let (pts, off) = chain(b, e).ok_or(Refusal::Unsupported)?;
        if pts.windows(2).any(|w| flock.meets_line(w[0], w[1], num!(length.contact.fillet_gap) + off + more) || tris.iter().any(|t| seg_hits_tri(w[0], w[1], t))) {
            return Ok(false);
        }
    }
    Ok(true)
}

/// the room that a fillet fills or empties, as a closed skin of triangles that holds it, with the
/// faces of the body that bound it
pub(crate) struct Room {
    pub skin: Mesh,
    /// how far the room may reach out of the skin (0 but for a room that goes round)
    pub slack: f64,
    pub beside: Vec<FaceId>,
    /// no point inside the skin is farther from it than this: a point between two rings lies as far from the line that
    /// joins two corners of them as the points it is mixed from lie from these corners, and that is at most across one ring
    pub wide: f64,
}

impl Room {
    /// rings[k] is the k-th copy of one section polygon. `round`: the last ring joins the first;
    /// else the two end rings are closed by fans from their first point (the edge's own corner,
    /// from which the whole section is seen)
    pub fn new(rings: &[Vec<Vec3>], round: bool, beside: Vec<FaceId>) -> Room {
        let n = rings[0].len() as u32;
        let m = rings.len() as u32;
        let mut t: Vec<[u32; 3]> = Vec::new();
        for k in 0..if round { m } else { m - 1 } {
            let (a, b) = (k * n, (k + 1) % m * n);
            for i in 0..n {
                let j = (i + 1) % n;
                t.push([a + i, a + j, b + j]);
                t.push([a + i, b + j, b + i]);
            }
        }
        if !round {
            for i in 1..n - 1 {
                t.push([0, i + 1, i]);
                t.push([(m - 1) * n, (m - 1) * n + i, (m - 1) * n + i + 1]);
            }
        }
        let skin = Mesh { points: rings.concat(), face_of: vec![0; t.len()], triangles: t, edges: Vec::new() };
        let across = |r: &Vec<Vec3>| { let b = box_of(r); len3(crate::geom::sub3(b.1, b.0)) };
        Room { skin, slack: 0.0, beside, wide: rings.iter().map(across).fold(0.0, f64::max) }
    }
}

type Tri = [Vec3; 3];

fn tris(m: &Mesh) -> Vec<(Tri, Vec3, Vec3)> {
    m.triangles
        .iter()
        .map(|t| {
            let t = t.map(|i| m.points[i as usize]);
            let side = |f: fn(f64, f64) -> f64| std::array::from_fn(|k| f(f(t[0][k], t[1][k]), t[2][k]));
            (t, side(f64::min), side(f64::max))
        })
        .collect()
}

fn near(a: &(Tri, Vec3, Vec3), b: &(Tri, Vec3, Vec3), m: f64) -> bool {
    if (0..3).any(|k| a.1[k] > b.2[k] + m || b.1[k] > a.2[k] + m) {
        return false;
    }
    (0..3).any(|k| seg_tri_dist(a.0[k], a.0[(k + 1) % 3], &b.0) <= m || seg_tri_dist(b.0[k], b.0[(k + 1) % 3], &a.0) <= m)
}

/// are all rooms clear of each other and of every face of the body that is not beside them?
/// `mesh`: the body's mesh with the chord `chord`
pub(crate) fn rooms_free(body: &Body, mesh: &Mesh, chord: f64, rooms: &[Room]) -> bool {
    let flat: Vec<bool> = body
        .faces
        .iter()
        .map(|f| {
            matches!(f.surface, Surface::Plane { .. })
                && std::iter::once(&f.outer).chain(f.inner.iter()).flatten().all(|u| matches!(body.edges[u.0 .0 as usize], Edge::Line { .. }))
        })
        .collect();
    let all = tris(mesh);
    let skins: Vec<_> = rooms.iter().map(|r| tris(&r.skin)).collect();
    for (r, skin) in rooms.iter().zip(&skins) {
        let lo: Vec3 = std::array::from_fn(|k| skin.iter().map(|t| t.1[k]).fold(f64::MAX, f64::min));
        let hi: Vec3 = std::array::from_fn(|k| skin.iter().map(|t| t.2[k]).fold(f64::MIN, f64::max));
        let mut seen = std::collections::HashSet::new();
        for (t, &f) in all.iter().zip(&mesh.face_of) {
            let m = r.slack + if flat[f as usize] { num!(length.margin.fillet_gap) } else { num!(length.margin.fillet_gap) + num!(mesh.heuristic.fillet_free_near) * chord };
            if (0..3).any(|k| t.1[k] > hi[k] + m || t.2[k] < lo[k] - m) || r.beside.contains(&FaceId(f)) {
                continue;
            }
            // a face that crosses no triangle of the skin may still lie wholly inside: one point tells
            if (seen.insert(f) && point_in_mesh(&r.skin, t.0[0])) || skin.iter().any(|s| near(s, t, m)) {
                return false;
            }
        }
    }
    (0..skins.len()).all(|i| {
        (0..i).all(|j| {
            !point_in_mesh(&rooms[i].skin, rooms[j].skin.points[0])
                && !point_in_mesh(&rooms[j].skin, rooms[i].skin.points[0])
                && skins[i].iter().all(|s| skins[j].iter().all(|t| !near(s, t, num!(length.contact.fillet_gap) + rooms[i].slack + rooms[j].slack)))
        })
    })
}

/// triangles, and a tree over them for many questions
pub(crate) struct Flock {
    tris: Vec<(Tri, Vec3, Vec3)>,
    tree: OnceCell<Tree>,
}

impl Flock {
    pub fn new(m: &Mesh) -> Flock {
        Flock { tris: tris(m), tree: OnceCell::new() }
    }
    pub fn of(t: &[Tri]) -> Flock {
        Flock { tris: t.iter().map(|t| { let b = box_of(t); (*t, b.0, b.1) }).collect(), tree: OnceCell::new() }
    }
    fn tree(&self) -> &Tree {
        self.tree.get_or_init(|| Tree::new(self.tris.iter().map(|t| (t.1, t.2)).collect()))
    }
    /// is the point inside (of a closed skin)
    fn holds(&self, p: Vec3) -> bool {
        RAYS.iter().filter(|d| self.hits(p, **d) % 2 == 1).count() >= 2
    }
    /// how often a ray goes through them
    pub(crate) fn hits(&self, p: Vec3, d: Vec3) -> usize {
        hits_in_tree(self.tree(), |i| self.tris[i].0, p, d)
    }
    pub fn triangles(&self) -> impl Iterator<Item = &Tri> {
        self.tris.iter().map(|t| &t.0)
    }
    /// does one of them come within m of the triangle
    fn meets(&self, t: &(Tri, Vec3, Vec3), m: f64) -> bool {
        self.tree().any(&(t.1, t.2), m, |i| near(&self.tris[i], t, m))
    }
    /// does one of them come within m of the segment
    pub fn meets_line(&self, a: Vec3, b: Vec3, m: f64) -> bool {
        self.tree().any(&box_of(&[a, b]), m, |i| seg_tri_dist(a, b, &self.tris[i].0) <= m)
    }
    /// is one of them nearer than r to the point
    pub fn nearer(&self, p: Vec3, r: f64) -> bool {
        self.tree().any(&(p, p), r, |i| crate::drill::point_tri_dist(p, &self.tris[i].0) < r)
    }
    pub fn all(&self) -> Box3 {
        self.tree().all()
    }
}

/// a face with its triangles, and the chord they were made with
type Meshed = Option<(Rc<Flock>, f64)>;

/// the fine meshes of single faces of a body, each made when it is asked for
pub(crate) struct Fine<'m, 'a> {
    pub at: &'m Around<'a>,
    /// the chords to try, the finest first
    chords: Vec<f64>,
    held: RefCell<HashMap<FaceId, Meshed>>,
    covers: RefCell<HashMap<FaceId, Rc<Cover<'a>>>>,
}

impl<'m, 'a> Fine<'m, 'a> {
    pub fn new(at: &'m Around<'a>, chords: &[f64]) -> Fine<'m, 'a> {
        Fine { at, chords: chords.to_vec(), held: Default::default(), covers: Default::default() }
    }
    /// the surface of a spline face covered by hulls (None: a face of another form)
    pub fn cover(&self, f: FaceId) -> Option<Rc<Cover<'a>>> {
        let Surface::Spline(s) = &self.at.body.faces[f.0 as usize].surface else { return None };
        Some(self.covers.borrow_mut().entry(f).or_insert_with(|| Rc::new(Cover::new(s))).clone())
    }
    pub fn face(&self, f: FaceId) -> Result<(Rc<Flock>, f64), Refusal> {
        let make = || self.chords.iter().find_map(|c| self.at.body.mesh_part(*c, &[f]).ok().map(|m| (Rc::new(Flock::new(&m)), *c)));
        self.held.borrow_mut().entry(f).or_insert_with(make).clone().ok_or_else(|| trace(Refusal::Unsupported, file!(), line!()))
    }
}

/// `point_in_mesh` for the mesh of the whole body, where only the faces are meshed whose boxes the three rays meet
pub(crate) fn point_in_body(fine: &Fine, p: Vec3) -> Result<bool, Refusal> {
    let around = Tree::new(fine.at.boxes().to_vec());
    let mut votes = 0;
    for d in RAYS {
        let mut met = Vec::new();
        around.along(p, d, |f| met.push(FaceId(f as u32)));
        votes += met.into_iter().try_fold(0, |n, f| fine.face(f).map(|m| n + m.0.hits(p, d)))? % 2;
    }
    Ok(votes >= 2)
}

/// The question of `rooms_free`, asked only of what is near: the faces are found by their boxes (boxes.rs), and only those that
/// come near a room, or may lie inside it, are meshed. A face left out has its box farther from every triangle of the
/// skin than the test asks for and than the room is wide: no triangle of it touches the skin, and none lies within. A spline face is
/// not meshed where its whole surface surely stays clear of the skin by as much as its triangles may lie off it and more, and one
/// of its vertices is outside: then the face is, too.
/// `rough`: the faces count as at least this rough (else as rough as they are meshed)
pub(crate) fn rooms_free_near(fine: &Fine, rough: f64, rooms: &[Room]) -> Result<bool, Refusal> {
    let body = fine.at.body;
    let worst = fine.chords.iter().fold(rough, |m, c| m.max(*c));
    let bounds: Vec<Box3> = rooms.iter().map(|r| box_of(&r.skin.points)).collect();
    let mut skins: Vec<Option<Flock>> = rooms.iter().map(|_| None).collect();
    let boxes = fine.at.boxes();
    for (i, r) in rooms.iter().enumerate() {
        let m = r.slack + num!(length.margin.fillet_gap) + 2.0 * worst;
        for f in (0..boxes.len()).filter(|f| !apart(&boxes[*f], &bounds[i], m)).map(|f| FaceId(f as u32)).filter(|f| !r.beside.contains(f)) {
            let skin = skins[i].get_or_insert_with(|| Flock::new(&r.skin));
            if !skin.tree().any(&boxes[f.0 as usize], m + r.wide, |_| true) {
                continue;
            }
            let corner = body.faces[f.0 as usize].outer.first().map(|u| body.pos(body.edge_ends(u.0, false).0));
            if let (Some(cover), Some(p)) = (fine.cover(f), corner) {
                if !skin.holds(p) && cover.clear_of(&bounds[i], m + worst + num!(length.margin.solids_loose), |p, d| skin.nearer(p, d)) {
                    continue;
                }
            }
            let (own, chord) = fine.face(f)?;
            let face = &body.faces[f.0 as usize];
            let flat = matches!(face.surface, Surface::Plane { .. }) && std::iter::once(&face.outer).chain(face.inner.iter()).flatten().all(|u| matches!(body.edges[u.0 .0 as usize], Edge::Line { .. }));
            let m = r.slack + if flat { num!(length.margin.fillet_gap) } else { num!(length.margin.fillet_gap) + num!(mesh.heuristic.fillet_free_near) * chord.max(rough) };
            let mut first = true;
            for t in own.tris.iter().filter(|t| !apart(&(t.1, t.2), &bounds[i], m)) {
                // a face that crosses no triangle of the skin may still lie wholly inside: one point tells
                if (std::mem::take(&mut first) && skin.holds(t.0[0])) || skin.meets(t, m) {
                    return Ok(false);
                }
            }
        }
    }
    // the rooms among each other: only those whose boxes meet
    let around = Tree::new(bounds.clone());
    for i in 0..rooms.len() {
        let mut others = Vec::new();
        around.any(&bounds[i], num!(length.contact.fillet_gap) + rooms[i].slack + rooms.iter().fold(0.0, |m, r| f64::max(m, r.slack)), |j| {
            if j < i {
                others.push(j);
            }
            false
        });
        for j in others {
            let m = num!(length.margin.fillet_gap) + rooms[i].slack + rooms[j].slack;
            if apart(&bounds[i], &bounds[j], m) {
                continue;
            }
            for k in [i, j] {
                skins[k].get_or_insert_with(|| Flock::new(&rooms[k].skin));
            }
            let (Some(a), Some(b)) = (&skins[i], &skins[j]) else { continue };
            if a.holds(rooms[j].skin.points[0]) || b.holds(rooms[i].skin.points[0]) || b.tris.iter().any(|t| !apart(&(t.1, t.2), &bounds[i], m) && a.meets(t, m)) {
                return Ok(false);
            }
        }
    }
    Ok(true)
}

// the outward normals of a face at some points of it (None: a form without one)
fn normals(b: &Body, f: FaceId, points: &[Vec3]) -> Option<Vec<Vec3>> {
    let face = &b.faces[f.0 as usize];
    let n: Vec<Vec3> = match &face.surface {
        Surface::Spline(s) => {
            let mut patch = crate::spline_surface::Patch::seeded(s);
            points.iter().map(|p| { let q = patch.nearest(*p).0; patch.normal(q) }).collect()
        }
        s => points.iter().map(|p| crate::spline::level(s, *p).map(|l| l.1)).collect::<Option<_>>()?,
    };
    let sign = if face.outward { 1.0 } else { -1.0 };
    Some(n.into_iter().map(|n| n.map(|x| sign * x)).collect())
}

/// `smooth`, with the spline surfaces that the map of the body holds ready
pub(crate) fn smooth_in(at: &Around, e: EdgeId, f: FaceId, g: FaceId) -> bool {
    let Some(c) = at.body.edge_curve(e) else { return false };
    let mut p = c.samples(4);
    // (a seam may end in a tip or a pole, where there is no normal)
    if p.len() > 4 {
        p.pop();
        p.remove(0);
    }
    let normals = |f: FaceId| match at.held(f) {
        Some(h) => {
            let sign = if at.body.faces[f.0 as usize].outward { 1.0 } else { -1.0 };
            Some(p.iter().map(|p| h.patch.normal(h.patch.feet_soon(*p, 0.0).first().map_or(h.patch.lo, |x| x.0)).map(|x| sign * x)).collect())
        }
        None => normals(at.body, f, &p),
    };
    let (Some(m), Some(n)) = (normals(f), normals(g)) else { return false };
    m.iter().zip(&n).all(|(m, n)| len3(crate::geom::cross3(*m, *n)).atan2(dot3(*m, *n)) < num!(angle.same_direction.fillet_smooth))
}

/// do two faces run into each other along the whole edge, without a corner?
pub(crate) fn smooth(b: &Body, e: EdgeId, f: FaceId, g: FaceId) -> bool {
    let Some(c) = b.edge_curve(e) else { return false };
    let mut p = c.samples(4);
    // (a seam may end in a tip or a pole, where there is no normal)
    if p.len() > 4 {
        p.pop();
        p.remove(0);
    }
    let (Some(m), Some(n)) = (normals(b, f, &p), normals(b, g, &p)) else { return false };
    m.iter().zip(&n).all(|(m, n)| len3(crate::geom::cross3(*m, *n)).atan2(dot3(*m, *n)) < num!(angle.same_direction.fillet_smooth))
}
