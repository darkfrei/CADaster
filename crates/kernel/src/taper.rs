// draft angles: the far end of a leaning wall is the outline moved inward

use crate::geom::*;
use crate::model::*;
use crate::outline::Outline;
use crate::prism::prism;
use crate::refusal::Refusal;
use crate::validate::{check_path, validate};

/// the draft test shared by all tapered functions: finite, below 89 degrees
pub(crate) fn check_draft(draft_deg: f64) -> Result<(), Refusal> {
    if !draft_deg.is_finite() {
        return Err(Refusal::NotFinite);
    }
    if draft_deg.abs() >= num!(angle.limit.solids_check_draft) {
        return Err(Refusal::NotPositive);
    }
    Ok(())
}

/// how far the far end moves inward; a draft that moves it by under 1e-9 counts as none
pub(crate) fn shift(len: f64, draft_deg: f64) -> f64 {
    let d = len * draft_deg.to_radians().tan();
    if d.abs() < num!(length.smallest_size.solids) {
        0.0
    } else {
        d
    }
}

/// the outline moved inward by `delta` (outward when negative); TooSteep when it vanishes
/// or folds. Paths keep their point order.
pub(crate) fn far_outline(o: &Outline, delta: f64) -> Result<Outline, Refusal> {
    match o {
        Outline::Circle { center, radius } => {
            let r = radius - delta;
            if r <= num!(length.smallest_size.geom_tol) {
                return Err(Refusal::TooSteep);
            }
            Ok(Outline::Circle { center: *center, radius: r })
        }
        // the outline moved sideways would need new arc radii and arcs that can vanish: refuse
        Outline::Bent { .. } => Err(Refusal::Unsupported),
        Outline::Path(p) => {
            let mut pts = p.clone();
            let flip = signed_area(&pts) < 0.0;
            if flip {
                pts.reverse();
            }
            let mut q = offset_ccw(&pts, delta)?;
            if flip {
                q.reverse();
            }
            Ok(Outline::Path(q))
        }
    }
}

/// a counter-clockwise path with every side moved to its left by `delta`; corners where the
/// moved sides cross. TooSteep when a side flips or shrinks to nothing or the result crosses.
pub(crate) fn offset_ccw(pts: &[[f64; 2]], delta: f64) -> Result<Vec<[f64; 2]>, Refusal> {
    let n = pts.len();
    let unit = |a: [f64; 2], b: [f64; 2]| {
        let l = dist(a, b);
        [(b[0] - a[0]) / l, (b[1] - a[1]) / l]
    };
    let dirs: Vec<[f64; 2]> = (0..n).map(|i| unit(pts[i], pts[(i + 1) % n])).collect();
    let mut q = Vec::with_capacity(n);
    for i in 0..n {
        let d0 = dirs[(i + n - 1) % n];
        let d1 = dirs[i];
        // left normals of the two sides at the corner; the miter vector is their sum over
        // (1 + n0 . n1)
        let (n0, n1) = ([-d0[1], d0[0]], [-d1[1], d1[0]]);
        let k = 1.0 + n0[0] * n1[0] + n0[1] * n1[1];
        if k < num!(guard.division.mesh_bend) {
            return Err(Refusal::TooSteep);
        }
        q.push([pts[i][0] + delta * (n0[0] + n1[0]) / k, pts[i][1] + delta * (n0[1] + n1[1]) / k]);
    }
    for i in 0..n {
        let j = (i + 1) % n;
        let along = (q[j][0] - q[i][0]) * dirs[i][0] + (q[j][1] - q[i][1]) * dirs[i][1];
        if along <= num!(length.zero_edge.geom_tol) {
            return Err(Refusal::TooSteep);
        }
    }
    check_path(&Outline::Path(q.clone())).map_err(|_| Refusal::TooSteep)?;
    Ok(q)
}

/// a first body with a draft angle, see the specification
pub fn tapered(outline: &Outline, height: f64, draft_deg: f64) -> Result<Body, Refusal> {
    if !draft_deg.is_finite() {
        return Err(Refusal::NotFinite);
    }
    validate(outline, &[], height)?;
    check_draft(draft_deg)?;
    let delta = shift(height, draft_deg);
    if delta == 0.0 {
        return prism(outline, &[], height);
    }
    let far = far_outline(outline, delta)?;
    let mut b = Body::empty();
    let top = b.push_face(plane_face([0.0, 0.0, height], [0.0, 0.0, 1.0]));
    let bot = b.push_face(plane_face([0.0, 0.0, 0.0], [0.0, 0.0, -1.0]));
    match (outline, &far) {
        (Outline::Circle { center, radius }, Outline::Circle { radius: r1, .. }) => {
            let (et, eb, _) = b.add_cone_wall(*center, (*radius, *r1), (0.0, height), false);
            b.faces[top.0 as usize].outer = vec![(et, false)];
            b.faces[bot.0 as usize].outer = vec![(eb, true)];
        }
        (Outline::Path(p), Outline::Path(q)) => {
            // both lists have the order of the input; make them counter-clockwise
            let (mut p, mut q) = (p.clone(), q.clone());
            if signed_area(&p) < 0.0 {
                p.reverse();
                q.reverse();
            }
            let (t, bt) = leaning_walls(&mut b, &p, &q, (0.0, height), 1.0, true);
            b.faces[top.0 as usize].outer = t;
            b.faces[bot.0 as usize].outer = bt;
        }
        _ => return Err(Refusal::Unsupported),
    }
    Ok(b)
}

pub(crate) fn plane_face(origin: Vec3, normal: Vec3) -> Face {
    Face { surface: Surface::Plane { origin, normal }, outward: true, outer: Vec::new(), inner: Vec::new() }
}

/// one flat leaning wall per side between the path `p` at height z.0 and the path `q` at
/// height z.1 (same point order, both counter-clockwise about the normal sign `s`). Wall
/// normals point out of a boss (`add`) and into a pocket. Returns the loop of the far path
/// (forward) and of the base path (reversed, in the order that a face on the base side
/// holds it): (far loop walking forward, base edges reversed order with `true`).
pub(crate) fn leaning_walls(
    b: &mut Body,
    p: &[[f64; 2]],
    q: &[[f64; 2]],
    z: (f64, f64),
    s: f64,
    add: bool,
) -> (Loop, Loop) {
    let n = p.len();
    let vb: Vec<VertexId> = p.iter().map(|c| b.push_vertex([c[0], c[1], z.0])).collect();
    let vt: Vec<VertexId> = q.iter().map(|c| b.push_vertex([c[0], c[1], z.1])).collect();
    let line = |b: &mut Body, x: VertexId, y: VertexId| b.push_edge(Edge::Line { from: x, to: y });
    let eb: Vec<EdgeId> = (0..n).map(|i| line(b, vb[i], vb[(i + 1) % n])).collect();
    let et: Vec<EdgeId> = (0..n).map(|i| line(b, vt[i], vt[(i + 1) % n])).collect();
    let ev: Vec<EdgeId> = (0..n).map(|i| line(b, vb[i], vt[i])).collect();
    let k = if add { s } else { -s };
    for i in 0..n {
        let j = (i + 1) % n;
        let d = [p[j][0] - p[i][0], p[j][1] - p[i][1]];
        let len = (d[0] * d[0] + d[1] * d[1]).sqrt();
        let flat = [k * d[1] / len, -k * d[0] / len, 0.0];
        let normal = if p == q {
            flat
        } else {
            // the plane holds the base side and the far point; keep the side of the flat normal
            let t = [d[0], d[1], 0.0];
            let up = [q[i][0] - p[i][0], q[i][1] - p[i][1], z.1 - z.0];
            let c = cross3(t, up);
            let l = dot3(c, c).sqrt();
            let sg = if dot3(c, flat) < 0.0 { -1.0 } else { 1.0 };
            [sg * c[0] / l, sg * c[1] / l, sg * c[2] / l]
        };
        let mut f = plane_face([p[i][0], p[i][1], z.0], normal);
        f.outer = vec![(eb[i], false), (ev[j], false), (et[i], true), (ev[i], true)];
        b.push_face(f);
    }
    (et.iter().map(|&e| (e, false)).collect(), eb.iter().rev().map(|&e| (e, true)).collect())
}
