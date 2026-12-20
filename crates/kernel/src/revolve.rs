// revolve: a closed profile of points [r, z] turned a full turn around the Z axis

use crate::geom::*;
use crate::model::*;
use crate::outline::Outline;
use crate::refusal::Refusal;
use crate::validate::check_path;

/// a turned body, see the specification. Neighbouring sides on one line are refused
/// (`Unsupported`). A point on the axis is accepted only as an end of the one side that lies
/// on the axis.
pub fn revolve(profile: &[[f64; 2]]) -> Result<Body, Refusal> {
    if !profile.iter().all(|p| p[0].is_finite() && p[1].is_finite()) {
        return Err(Refusal::NotFinite);
    }
    if profile.len() < 3 {
        return Err(Refusal::TooFewPoints);
    }
    if profile.iter().any(|p| p[0] < -TOL) {
        return Err(Refusal::NotPositive);
    }
    // a point within TOL of the axis is on the axis
    let mut pts: Vec<[f64; 2]> = profile.iter().map(|p| [if p[0] <= TOL { 0.0 } else { p[0] }, p[1]]).collect();
    check_path(&Outline::Path(pts.clone()))?;
    let n = pts.len();
    let on_axis: Vec<usize> = (0..n).filter(|&i| pts[i][0] == 0.0).collect();
    let axis_ok = match on_axis.as_slice() {
        [] => true,
        [a, b] => b - a == 1 || (*a == 0 && *b == n - 1),
        _ => false,
    };
    if !axis_ok {
        return Err(Refusal::SelfCrossing);
    }
    for i in 0..n {
        let (a, b, c) = (pts[i], pts[(i + 1) % n], pts[(i + 2) % n]);
        let (d, e) = ([b[0] - a[0], b[1] - a[1]], [c[0] - b[0], c[1] - b[1]]);
        let cross = d[0] * e[1] - d[1] * e[0];
        if cross.abs() <= 1e-12 * (d[0].hypot(d[1]) * e[0].hypot(e[1])) && d[0] * e[0] + d[1] * e[1] > 0.0 {
            return Err(Refusal::Unsupported);
        }
    }
    // counter-clockwise in the (r, z) plane: the material is on the left of every side
    if signed_area(&pts) < 0.0 {
        pts.reverse();
    }
    let mut b = Body::empty();
    let axis = [0.0, 0.0, 1.0];
    let circles: Vec<Option<EdgeId>> = pts
        .iter()
        .map(|p| {
            (p[0] > 0.0).then(|| {
                let v = b.push_vertex([p[0], 0.0, p[1]]);
                b.push_edge(Edge::Circle { center: [0.0, 0.0, p[1]], axis, radius: p[0], vertex: v })
            })
        })
        .collect();
    for i in 0..n {
        let j = (i + 1) % n;
        let ((ri, zi), (rj, zj)) = ((pts[i][0], pts[i][1]), (pts[j][0], pts[j][1]));
        if ri == 0.0 && rj == 0.0 {
            continue;
        }
        // the start circle runs forward, the end circle backward (material on the left)
        let start = circles[i].map(|e| vec![(e, false)]);
        let end = circles[j].map(|e| vec![(e, true)]);
        let (dr, dz) = (rj - ri, zj - zi);
        let len = dr.hypot(dz);
        // loops, the first with the bigger radius (higher end for a cylinder)
        let by_radius = |first_start: bool| -> (Loop, Vec<Loop>) {
            let (a, c) = if first_start { (start.clone(), end.clone()) } else { (end.clone(), start.clone()) };
            match (a, c) {
                (Some(a), Some(c)) => (a, vec![c]),
                (Some(a), None) | (None, Some(a)) => (a, vec![]),
                (None, None) => unreachable!(),
            }
        };
        let face = if (zj - zi).abs() <= TOL {
            // flat disc or ring, normal up when the side runs inward
            let nz = if dr < 0.0 { 1.0 } else { -1.0 };
            let (outer, inner) = by_radius(ri > rj);
            Face { surface: Surface::Plane { origin: [0.0, 0.0, zi], normal: [0.0, 0.0, nz] }, outward: true, outer, inner }
        } else if dr.abs() <= TOL {
            let (outer, inner) = by_radius(zi > zj);
            let surface = Surface::Cylinder { origin: [0.0, 0.0, zi.min(zj)], axis, radius: ri };
            Face { surface, outward: dz > 0.0, outer, inner }
        } else {
            let big_is_start = ri > rj;
            let (rb, zb, zs) = if big_is_start { (ri, zi, zj) } else { (rj, zj, zi) };
            let dir = if zb > zs { 1.0 } else { -1.0 };
            let half_angle = (dr.abs() / dz.abs()).atan();
            let surface = Surface::Cone { origin: [0.0, 0.0, zb], axis: [0.0, 0.0, dir], radius: rb, half_angle };
            let (outer, inner) = by_radius(big_is_start);
            Face { surface, outward: dz / len > 0.0, outer, inner }
        };
        b.push_face(face);
    }
    Ok(b)
}
