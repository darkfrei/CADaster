// revolve: a closed profile [r, z] of points, or of lines and arcs, turned a full turn
// around the Z axis

use crate::arcs::Arc2;
use crate::bent::{area, reverse, segs, Seg};
use crate::geom::*;
use crate::model::*;
use crate::outline::{Outline, Side};
use crate::refusal::Refusal;
use crate::validate::{check_path, finite};
use std::f64::consts::PI;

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
    if profile.iter().any(|p| p[0] < -num!(length.lies_on.geom_tol)) {
        return Err(Refusal::NotPositive);
    }
    // a point within TOL of the axis is on the axis
    let mut pts: Vec<[f64; 2]> = profile.iter().map(|p| [if p[0] <= num!(length.lies_on.geom_tol) { 0.0 } else { p[0] }, p[1]]).collect();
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
        if cross.abs() <= num!(angle.parallel.solids) * (d[0].hypot(d[1]) * e[0].hypot(e[1])) && d[0] * e[0] + d[1] * e[1] > 0.0 {
            return Err(Refusal::Unsupported);
        }
    }
    // counter-clockwise in the (r, z) plane: the material is on the left of every side
    if signed_area(&pts) < 0.0 {
        pts.reverse();
    }
    let sides: Vec<Seg> = (0..n).map(|i| Seg { from: pts[i], to: pts[(i + 1) % n], arc: None }).collect();
    Ok(turned(&sides))
}

/// a turned body of an outline [r, z] of lines and arcs. An arc gives a torus face, or a
/// sphere face when its centre lies on the axis; a `Circle` beside the axis gives one whole
/// torus. An outline of lines alone is the same as `revolve`.
///
/// Refused: a point, an arc or a circle that reaches over the axis (`NotPositive`: this holds
/// for every arc whose torus would cut itself, a tube wider than its ring, as soon as the arc
/// reaches its inside); an outline that crosses or touches itself, or touches the axis
/// anywhere but at the two ends of its one straight side on the axis (`SelfCrossing`);
/// neighbouring sides on one line or one circle (`Unsupported`, two arcs that make a whole
/// circle are taken as the circle); an arc that runs out along the axis (`Unsupported`).
/// Otherwise as `revolve` and `prism` of a `Bent` outline.
pub fn revolve_outline(outline: &Outline) -> Result<Body, Refusal> {
    if crate::curved::has_curve(outline) {
        return crate::curved::turned(outline);
    }
    if !finite(outline) {
        return Err(Refusal::NotFinite);
    }
    let (start, sides) = match outline {
        Outline::Path(p) => return revolve(p),
        Outline::Circle { center, radius } => return ring(*center, *radius),
        Outline::Bent { start, sides } => (*start, sides),
    };
    if !sides.iter().any(|s| matches!(s, Side::Arc { .. })) {
        let mut p = vec![start];
        p.extend(sides.iter().map(|s| match s {
            Side::Line(t) | Side::Arc { to: t, .. } => *t,
            Side::Curve(c) => c.end(),
        }));
        if dist(start, p[p.len() - 1]) > num!(length.same_point.model) {
            return Err(Refusal::NotClosed);
        }
        p.pop();
        return revolve(&p);
    }
    // a circle given as two arcs is the circle
    if let [Side::Arc { to: a, center: c, ccw }, Side::Arc { to: b, center: k, ccw: w }] = &sides[..] {
        let r = [start, *a, *b].map(|p| dist(*c, p));
        if ccw == w && dist(*c, *k) <= num!(length.same_point.geom_tol) && dist(*b, start) <= num!(length.same_point.model) && dist(start, *a) > num!(length.same_point.geom_tol) && r.iter().all(|x| (x - r[0]).abs() <= num!(length.same_point.geom_tol)) {
            return ring(*c, r[0]);
        }
    }
    check_path(outline)?;
    let mut g = segs(start, sides);
    if g.iter().any(|s| s.from[0] < -num!(length.lies_on.geom_tol)) {
        return Err(Refusal::NotPositive);
    }
    // what lies within TOL of the axis is on the axis
    let snap = |p: [f64; 2]| [if p[0].abs() <= num!(length.lies_on.geom_tol) { 0.0 } else { p[0] }, p[1]];
    for s in g.iter_mut() {
        (s.from, s.to) = (snap(s.from), snap(s.to));
        s.arc = s.arc.map(|(c, ccw)| (snap(c), ccw));
    }
    let n = g.len();
    for s in &g {
        let Some((c, ccw)) = s.arc else { continue };
        let r = s.radius();
        let low = c[0] - r;
        let ends_on_axis = s.from[0] == 0.0 || s.to[0] == 0.0;
        // running out along the axis (a horn torus, or nearly one)
        if ends_on_axis && low.abs() <= num!(length.lies_on.model) * r.max(1.0) {
            return Err(Refusal::Unsupported);
        }
        // the point nearest to the axis lies at the angle pi. (The arc of a sphere or an apple
        // that ends on the axis stops before it.)
        let (a, b) = if ccw { (s.from, s.to) } else { (s.to, s.from) };
        if Arc2::new(a, b, c, true).on(PI) && low <= num!(length.lies_on.geom_tol) {
            return Err(if low < -num!(length.lies_on.geom_tol) { Refusal::NotPositive } else { Refusal::SelfCrossing });
        }
    }
    let on_axis: Vec<usize> = (0..n).filter(|&i| g[i].from[0] == 0.0).collect();
    let straight = |i: usize| g[i].arc.is_none() && g[i].from[0] == 0.0 && g[i].to[0] == 0.0;
    match on_axis.as_slice() {
        [] => {}
        [a, b] if straight(*a) || straight(*b) => {}
        _ => return Err(Refusal::SelfCrossing),
    }
    for i in 0..n {
        let (a, b) = (&g[i], &g[(i + 1) % n]);
        match (a.arc, b.arc) {
            (None, None) => {
                let (d, e) = ([a.to[0] - a.from[0], a.to[1] - a.from[1]], [b.to[0] - b.from[0], b.to[1] - b.from[1]]);
                let cross = d[0] * e[1] - d[1] * e[0];
                if cross.abs() <= num!(angle.parallel.solids) * (d[0].hypot(d[1]) * e[0].hypot(e[1])) && d[0] * e[0] + d[1] * e[1] > 0.0 {
                    return Err(Refusal::Unsupported);
                }
            }
            (Some((c, _)), Some((k, _))) if dist(c, k) <= num!(length.same_geometry.geom_tol) && (a.radius() - b.radius()).abs() <= num!(length.same_geometry.geom_tol) => {
                return Err(Refusal::Unsupported);
            }
            _ => {}
        }
    }
    if area(&g) < 0.0 {
        g = reverse(&g);
    }
    sound(turned(&g))
}

// the kernel's own checks: a face too thin to be measured is refused, not handed out
fn sound(b: Body) -> Result<Body, Refusal> {
    b.check().map_err(|_| Refusal::Unsupported)?;
    let good = |v: f64| v.is_finite() && v > 0.0;
    if good(b.volume()) && good(b.area()) {
        Ok(b)
    } else {
        Err(Refusal::Unsupported)
    }
}

// a circle beside the axis, turned: a whole torus, held with its two seams
fn ring(c: [f64; 2], radius: f64) -> Result<Body, Refusal> {
    if radius <= 0.0 || c[0] - radius < -num!(length.lies_on.geom_tol) {
        return Err(Refusal::NotPositive);
    }
    if radius <= num!(length.smallest_size.geom_tol) {
        return Err(Refusal::BadArc);
    }
    if c[0] - radius <= num!(length.lies_on.geom_tol) {
        return Err(Refusal::SelfCrossing);
    }
    let mut b = Body::empty();
    let axis = [0.0, 0.0, 1.0];
    let v = b.push_vertex([c[0] + radius, 0.0, c[1]]);
    let round = b.push_edge(Edge::Circle { center: [0.0, 0.0, c[1]], axis, radius: c[0] + radius, vertex: v });
    // from +x towards +z
    let tube = b.push_edge(Edge::Circle { center: [c[0], 0.0, c[1]], axis: [0.0, -1.0, 0.0], radius, vertex: v });
    let surface = Surface::Torus { origin: [0.0, 0.0, c[1]], axis, major: c[0], minor: radius };
    b.push_face(Face { surface, outward: true, outer: vec![(round, false), (tube, false), (round, true), (tube, true)], inner: vec![] });
    sound(b)
}

// the body of a checked profile, counter-clockwise in the (r, z) plane, with every point of
// the axis at exactly r = 0
pub(crate) fn turned(g: &[Seg]) -> Body {
    let n = g.len();
    let mut b = Body::empty();
    let axis = [0.0, 0.0, 1.0];
    let circles: Vec<Option<EdgeId>> = g
        .iter()
        .map(|s| {
            let p = s.from;
            (p[0] > 0.0).then(|| {
                let v = b.push_vertex([p[0], 0.0, p[1]]);
                b.push_edge(Edge::Circle { center: [0.0, 0.0, p[1]], axis, radius: p[0], vertex: v })
            })
        })
        .collect();
    for i in 0..n {
        let j = (i + 1) % n;
        let ([ri, zi], [rj, zj]) = (g[i].from, g[j].from);
        if ri == 0.0 && rj == 0.0 {
            // on the axis: nothing. An arc from pole to pole: a whole ball or lemon, held with
            // its seam
            if let Some((c, ccw)) = g[i].arc {
                let (from, to) = (b.push_vertex([0.0, 0.0, zi]), b.push_vertex([0.0, 0.0, zj]));
                let about = [0.0, if ccw { -1.0 } else { 1.0 }, 0.0];
                let e = b.push_edge(Edge::Arc { from, to, center: [c[0], 0.0, c[1]], axis: about, radius: g[i].radius() });
                b.push_face(Face { surface: round(c, g[i].radius()), outward: ccw, outer: vec![(e, false), (e, true)], inner: vec![] });
            }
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
        let face = if let Some((c, ccw)) = g[i].arc {
            // the material on the left of a counter-clockwise arc is inside its circle
            let (outer, inner) = by_radius(ri > rj);
            Face { surface: round(c, g[i].radius()), outward: ccw, outer, inner }
        } else if (zj - zi).abs() <= num!(length.zero_edge.geom_tol) {
            // flat disc or ring, normal up when the side runs inward
            let nz = if dr < 0.0 { 1.0 } else { -1.0 };
            let (outer, inner) = by_radius(ri > rj);
            Face { surface: Surface::Plane { origin: [0.0, 0.0, zi], normal: [0.0, 0.0, nz] }, outward: true, outer, inner }
        } else if dr.abs() <= num!(length.same_geometry.geom_tol) {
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
    b
}

// the surface of an arc with this centre [r, z]. A centre beyond the axis (r < 0) gives the
// inner sheet of a torus, the lemon
fn round(c: [f64; 2], radius: f64) -> Surface {
    let (origin, axis) = ([0.0, 0.0, c[1]], [0.0, 0.0, 1.0]);
    if c[0] == 0.0 {
        Surface::Sphere { origin, axis, radius }
    } else {
        Surface::Torus { origin, axis, major: c[0], minor: radius }
    }
}
