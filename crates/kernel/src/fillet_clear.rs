// what a fillet needs to know before it changes a body: is the stretch of a flat face that it
// covers free of other edges, and is the room between the edge and the fillet free of other faces.
// Everything is conservative: a curve or a round face counts as a little thicker than it is.

use crate::boolean_pool::{frame, len3};
use crate::drill::{point_in_mesh, seg_tri_dist};
use crate::geom::{dot3, point_in_poly, seg_seg_dist};
use crate::mesh::Mesh;
use crate::model::*;

/// what is nearer than this (mm) counts as touching
pub const GAP: f64 = 1e-3;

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
        let m = GAP + off;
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

/// the room that a fillet fills or empties, as a closed skin of triangles that holds it, with the
/// faces of the body that bound it
pub(crate) struct Room {
    pub skin: Mesh,
    /// how far the room may reach out of the skin (0 but for a room that goes round)
    pub slack: f64,
    pub beside: Vec<FaceId>,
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
        Room { skin, slack: 0.0, beside }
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
            let m = r.slack + if flat[f as usize] { GAP } else { GAP + 2.0 * chord };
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
                && skins[i].iter().all(|s| skins[j].iter().all(|t| !near(s, t, GAP + rooms[i].slack + rooms[j].slack)))
        })
    })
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
    m.iter().zip(&n).all(|(m, n)| len3(crate::geom::cross3(*m, *n)).atan2(dot3(*m, *n)) < crate::fillet::SMOOTH)
}
