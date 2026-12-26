// STEP reader: the geometric check of a body read from a file, beside the topological
// `Body::check`. Every vertex must lie on the surfaces of its faces and every edge curve in
// them (within the length uncertainty the file states), the loops of a flat face must run
// the right way about its normal, and every shell must enclose a positive volume (a hollow:
// a negative one), measured exactly from the faces (planes, cylinders) by the divergence
// theorem.

use crate::geom::{cross3, dot3, sub3};
use crate::model::*;
use std::f64::consts::TAU;

fn len(v: Vec3) -> f64 {
    dot3(v, v).sqrt()
}

/// what a refusal of the check names
pub(crate) enum Where {
    Solid,
    Edge(usize),
    Face(usize),
}

/// the largest distance of a vertex from a face surface and the volume of the body, or why
/// the body is not sound
pub(crate) fn check_read(b: &Body, tol: f64) -> Result<(f64, f64), (Where, String)> {
    let mut gap: f64 = 0.0;
    let mut flux = vec![0.0; b.faces.len()];
    for (i, f) in b.faces.iter().enumerate() {
        let loops: Vec<&Loop> = std::iter::once(&f.outer).chain(f.inner.iter()).collect();
        let bad = |t: String| Err((Where::Solid, format!("face {} (kernel index): {}", i, t)));
        match &f.surface {
            Surface::Plane { origin, normal } => {
                for l in &loops {
                    for &(e, r) in l.iter() {
                        let v = b.edge_ends(e, r).0;
                        let d = dot3(sub3(b.vertices[v.0 as usize], *origin), *normal).abs();
                        gap = gap.max(d);
                        if d > tol {
                            return bad(format!("a vertex is {:.3e} mm off its plane, the file allows {:.1e}", d, tol));
                        }
                        match &b.edges[e.0 as usize] {
                            Edge::Line { .. } => {}
                            Edge::Circle { center, axis, radius, .. } | Edge::Arc { center, axis, radius, .. } => {
                                let off = dot3(sub3(*center, *origin), *normal).abs() + len(cross3(*axis, *normal)) * radius;
                                if off > tol {
                                    return bad(format!("a circle edge leaves its plane by up to {:.3e} mm", off));
                                }
                            }
                            Edge::Ellipse { .. } | Edge::EllipseArc { .. } | Edge::Hyperbola { .. } | Edge::Parabola { .. } | Edge::Spline { .. } => {}
                            _ => return bad("an edge kind the check does not know on a plane".to_string()),
                        }
                    }
                }
                let a = dot3(b.loop_vector_area(&f.outer), *normal);
                if a <= 0.0 {
                    return bad("its outer loop does not run counter-clockwise about the face normal".to_string());
                }
                let mut total = a;
                for l in &f.inner {
                    let ai = dot3(b.loop_vector_area(l), *normal);
                    if ai >= 0.0 {
                        return bad("an inner loop does not run clockwise about the face normal".to_string());
                    }
                    total += ai;
                }
                flux[i] = dot3(*origin, *normal) * total;
            }
            Surface::Cylinder { origin, axis, radius } => {
                let (x, y) = frame(*axis);
                let theta = |p: Vec3| -> f64 {
                    let v = sub3(p, *origin);
                    dot3(v, y).atan2(dot3(v, x))
                };
                // the closed integral of -h dt (h height along the axis, t the angle about it)
                // along the loops: the face's area in (angle, height) over the radius, positive
                // when the loops run with the material on the left seen from radially outside
                let mut param_area = 0.0;
                for l in &loops {
                    for &(e, r) in l.iter() {
                        let (s, t) = b.edge_ends(e, r);
                        let (ps, pt) = (b.pos(s), b.pos(t));
                        for p in [ps, pt] {
                            let v = sub3(p, *origin);
                            let h = dot3(v, *axis);
                            let rho = (dot3(v, v) - h * h).max(0.0).sqrt();
                            let d = (rho - radius).abs();
                            gap = gap.max(d);
                            if d > tol {
                                return bad(format!("a vertex is {:.3e} mm off its cylinder, the file allows {:.1e}", d, tol));
                            }
                        }
                        // the edge's plane (normal, point) and its signed turn about the axis
                        let (n, c, dt) = match &b.edges[e.0 as usize] {
                            Edge::Spline { .. } => {
                                let s = b.spline_turn(e, *origin, *axis).0;
                                param_area += if r { -s } else { s };
                                continue;
                            }
                            Edge::Line { .. } => {
                                // a straight edge on a cylinder is a ruling: along the axis
                                let off = len(cross3(sub3(pt, ps), *axis));
                                if off > tol {
                                    return bad(format!("a straight edge is not along the cylinder axis (off by {:.3e} mm)", off));
                                }
                                continue;
                            }
                            Edge::Circle { center, axis: ea, radius: er, .. } | Edge::Arc { center, axis: ea, radius: er, .. } => {
                                let c = sub3(*center, *origin);
                                let h = dot3(c, *axis);
                                let off_axis = len(sub3(c, [h * axis[0], h * axis[1], h * axis[2]]));
                                let off = off_axis + (er - radius).abs() + len(cross3(*ea, *axis)) * er;
                                if off > tol {
                                    return bad(format!("a circle edge is not a section of the cylinder (off by {:.3e} mm)", off));
                                }
                                let sweep = match &b.edges[e.0 as usize] {
                                    Edge::Circle { .. } => TAU,
                                    _ => b.arc_sweep(e),
                                };
                                let d = if dot3(*ea, *axis) > 0.0 { sweep } else { -sweep };
                                (*ea, *center, d)
                            }
                            Edge::Ellipse { center, major, minor, .. } | Edge::EllipseArc { center, major, minor, .. } => {
                                let n = cross3(*major, *minor);
                                let sgn = if dot3(n, *axis) > 0.0 { 1.0 } else { -1.0 };
                                let d = match &b.edges[e.0 as usize] {
                                    Edge::Ellipse { .. } => sgn * TAU,
                                    _ => {
                                        let (from, to) = b.edge_ends(e, false);
                                        sgn * (sgn * (theta(b.pos(to)) - theta(b.pos(from)))).rem_euclid(TAU)
                                    }
                                };
                                (n, *center, d)
                            }
                            _ => return bad("an edge kind that cannot lie on a cylinder".to_string()),
                        };
                        let dt = if r { -dt } else { dt };
                        let nz = dot3(n, *axis);
                        if nz.abs() < num!(angle.parallel.solids) * len(n) {
                            return bad("a curved edge in a plane along the cylinder axis".to_string());
                        }
                        let (t0, t1) = (theta(ps), theta(ps) + dt);
                        // on the plane n.(p - c) = 0: h(t) = -(n.(o - c) + r (n.x cos t + n.y sin t)) / n.z
                        param_area += (dot3(n, sub3(*origin, c)) * dt
                            + radius * (dot3(n, x) * (t1.sin() - t0.sin()) - dot3(n, y) * (t1.cos() - t0.cos())))
                            / nz;
                    }
                }
                if param_area == 0.0 || (param_area > 0.0) != f.outward {
                    return bad("its loops do not run the way its side (same_sense) says".to_string());
                }
                // p . n = o . u + r on the wall: flux = o . (vector area) + r * area
                flux[i] = dot3(*origin, b.face_vector_area(f)) + radius * radius * param_area;
            }
            Surface::Cone { origin, axis, radius, half_angle } => {
                let apex = crate::measure::cone_apex(*origin, *axis, *radius, *half_angle);
                let (tn, cs) = (half_angle.tan(), half_angle.cos());
                // distance of a point from the cone (its own nappe, the side the radius grows)
                let off = |p: Vec3| -> f64 {
                    let v = sub3(p, *origin);
                    let h = dot3(v, *axis);
                    let rho = (dot3(v, v) - h * h).max(0.0).sqrt();
                    let want = radius + h * tn;
                    if want < -tol {
                        f64::INFINITY
                    } else {
                        ((rho - want) * cs).abs()
                    }
                };
                for l in &loops {
                    for &(e, r) in l.iter() {
                        let (s, t) = b.edge_ends(e, r);
                        let (ps, pt) = (b.pos(s), b.pos(t));
                        let d = off(ps);
                        gap = gap.max(d);
                        if d > tol {
                            return bad(format!("a vertex is {:.3e} mm off its cone, the file allows {:.1e}", d, tol));
                        }
                        match &b.edges[e.0 as usize] {
                            Edge::Line { .. } => {
                                // a straight edge on a cone runs towards its tip: then all of it is on
                                // the cone (a short edge far from the tip may miss it by a lot and still be)
                                let u = sub3(pt, ps);
                                let miss = (1..int!(samples.along.step_check_read)).map(|k| off(std::array::from_fn(|i| ps[i] + u[i] * k as f64 / 8.0))).fold(0.0, f64::max);
                                gap = gap.max(miss);
                                if miss > tol {
                                    return bad(format!("a straight edge leaves its cone by {:.3e} mm, the file allows {:.1e}", miss, tol));
                                }
                            }
                            Edge::Circle { center, axis: ea, radius: er, .. } | Edge::Arc { center, axis: ea, radius: er, .. } => {
                                let c = sub3(*center, *origin);
                                let h = dot3(c, *axis);
                                let off_axis = len(sub3(c, [h * axis[0], h * axis[1], h * axis[2]]));
                                let miss = off_axis + (er - (radius + h * tn)).abs() + len(cross3(*ea, *axis)) * er;
                                if miss > tol {
                                    return bad(format!("a circle edge is not a section of the cone (off by {:.3e} mm)", miss));
                                }
                            }
                            Edge::Ellipse { .. } | Edge::EllipseArc { .. } | Edge::Hyperbola { .. } | Edge::Parabola { .. } | Edge::Spline { .. } => {}
                            _ => return bad("an edge kind the check does not know on a cone".to_string()),
                        }
                    }
                }
                // the loops run the way the side says: the body normal of a cone face points
                // against the axis when it is the surface normal (outward)
                let va = b.face_vector_area(f);
                let ax = dot3(va, *axis);
                if ax == 0.0 || (ax < 0.0) != f.outward {
                    return bad("its loops do not run the way its side (same_sense) says".to_string());
                }
                // p . n is apex . n on a cone: the flux is apex . (vector area)
                flux[i] = dot3(apex, va);
            }
            Surface::Sphere { .. } | Surface::Torus { .. } => {
                // every edge on the surface, by points along it: a circle or another conic that
                // shares more than eight points with a sphere or a torus lies in it
                for l in &loops {
                    for &(e, _) in l.iter() {
                        if let Edge::Line { .. } = &b.edges[e.0 as usize] {
                            return bad("a straight edge cannot lie on a sphere or a torus".to_string());
                        }
                        let Some(c) = b.edge_curve(e) else { return bad("an edge kind the check does not know on a sphere or a torus".to_string()) };
                        // splines are sampled more densely below
                        let n = if let Edge::Spline { .. } = &b.edges[e.0 as usize] { 1 } else { 6 };
                        for p in c.samples(n).into_iter().chain([b.pos(b.edge_ends(e, false).0), b.pos(b.edge_ends(e, false).1)]) {
                            let d = surface_gap(&f.surface, p);
                            gap = gap.max(d);
                            if d > tol {
                                let t = format!("leaves the surface of face {} (kernel index) by {:.3e} mm, the file allows {:.1e}", i, d, tol);
                                return Err((Where::Edge(e.0 as usize), t));
                            }
                        }
                    }
                }
                match b.face_terms_checked(f) {
                    Some(t) => flux[i] = t.0,
                    None => return bad("its loops do not bound a part of its sphere or torus, or one too thin to tell from the rest".to_string()),
                }
            }
            Surface::Spline(s) => {
                let named = |x: crate::spline_face::Fault| match x.edge {
                    Some(e) => (Where::Edge(e.0 as usize), format!("on face {} (kernel index), a spline surface: {}", i, x.text)),
                    None => (Where::Face(i), x.text),
                };
                // (the answer for a face that was checked before is kept: face_kept.rs)
                let (widest, through) = b.spline_checked_kept(f, s, tol).map_err(named)?;
                gap = gap.max(widest);
                flux[i] = through;
                // its edges are on it: followed already
                continue;
            }
            _ => return bad("a surface kind the check does not know".to_string()),
        }
        // conic edges: points along them on the face's surface (a conic and a section of
        // a plane, cylinder or cone that share five points are one curve)
        for l in &loops {
            for &(e, _) in l.iter() {
                for p in conic_samples(b, e) {
                    let d = surface_gap(&f.surface, p);
                    gap = gap.max(d);
                    if d > tol {
                        return Err((Where::Edge(e.0 as usize), format!("leaves the surface of face {} (kernel index) by {:.3e} mm, the file allows {:.1e}", i, d, tol)));
                    }
                }
            }
        }
    }
    // the shell of face 0 is the outer one, every other shell a hollow
    let mut volume = 0.0;
    for g in b.shell_groups() {
        let v: f64 = g.iter().map(|&i| flux[i]).sum::<f64>() / 3.0;
        let outer = g.contains(&0);
        if outer && v <= 0.0 {
            return Err((Where::Solid, format!("the outer shell encloses no positive volume ({:.6e}: faces turned inside out)", v)));
        }
        if !outer && v >= 0.0 {
            return Err((Where::Solid, "a second shell is not a hollow (it is a separate solid, or turned inside out)".to_string()));
        }
        volume += v;
    }
    Ok((gap, volume))
}

/// what `check_read` asks of face i alone: its vertices and edges on its surface within `tol`, its loops the right way
/// round. The largest distance found. (Not its flux: the shells are the matter of the whole body. A face that is the same in
/// two bodies, edges and vertices with it, passes in both or in none.)
pub(crate) fn check_face(b: &Body, i: usize, tol: f64) -> Result<f64, (Where, String)> {
    let f = &b.faces[i];
    let mut gap: f64 = 0.0;
    let loops: Vec<&Loop> = std::iter::once(&f.outer).chain(f.inner.iter()).collect();
    let bad = |t: String| Err((Where::Solid, format!("face {} (kernel index): {}", i, t)));
    match &f.surface {
        Surface::Plane { origin, normal } => {
            for l in &loops {
                for &(e, r) in l.iter() {
                    let v = b.edge_ends(e, r).0;
                    let d = dot3(sub3(b.vertices[v.0 as usize], *origin), *normal).abs();
                    gap = gap.max(d);
                    if d > tol {
                        return bad(format!("a vertex is {:.3e} mm off its plane, the file allows {:.1e}", d, tol));
                    }
                    match &b.edges[e.0 as usize] {
                        Edge::Line { .. } => {}
                        Edge::Circle { center, axis, radius, .. } | Edge::Arc { center, axis, radius, .. } => {
                            let off = dot3(sub3(*center, *origin), *normal).abs() + len(cross3(*axis, *normal)) * radius;
                            if off > tol {
                                return bad(format!("a circle edge leaves its plane by up to {:.3e} mm", off));
                            }
                        }
                        Edge::Ellipse { .. } | Edge::EllipseArc { .. } | Edge::Hyperbola { .. } | Edge::Parabola { .. } | Edge::Spline { .. } => {}
                        _ => return bad("an edge kind the check does not know on a plane".to_string()),
                    }
                }
            }
            let a = dot3(b.loop_vector_area(&f.outer), *normal);
            if a <= 0.0 {
                return bad("its outer loop does not run counter-clockwise about the face normal".to_string());
            }
            if f.inner.iter().any(|l| dot3(b.loop_vector_area(l), *normal) >= 0.0) {
                return bad("an inner loop does not run clockwise about the face normal".to_string());
            }
        }
        Surface::Cylinder { origin, axis, radius } => {
            let (x, y) = frame(*axis);
            let theta = |p: Vec3| -> f64 {
                let v = sub3(p, *origin);
                dot3(v, y).atan2(dot3(v, x))
            };
            // the closed integral of -h dt (h height along the axis, t the angle about it)
            // along the loops: the face's area in (angle, height) over the radius, positive
            // when the loops run with the material on the left seen from radially outside
            let mut param_area = 0.0;
            for l in &loops {
                for &(e, r) in l.iter() {
                    let (s, t) = b.edge_ends(e, r);
                    let (ps, pt) = (b.pos(s), b.pos(t));
                    for p in [ps, pt] {
                        let v = sub3(p, *origin);
                        let h = dot3(v, *axis);
                        let rho = (dot3(v, v) - h * h).max(0.0).sqrt();
                        let d = (rho - radius).abs();
                        gap = gap.max(d);
                        if d > tol {
                            return bad(format!("a vertex is {:.3e} mm off its cylinder, the file allows {:.1e}", d, tol));
                        }
                    }
                    // the edge's plane (normal, point) and its signed turn about the axis
                    let (n, c, dt) = match &b.edges[e.0 as usize] {
                        Edge::Spline { .. } => {
                            let s = b.spline_turn(e, *origin, *axis).0;
                            param_area += if r { -s } else { s };
                            continue;
                        }
                        Edge::Line { .. } => {
                            // a straight edge on a cylinder is a ruling: along the axis
                            let off = len(cross3(sub3(pt, ps), *axis));
                            if off > tol {
                                return bad(format!("a straight edge is not along the cylinder axis (off by {:.3e} mm)", off));
                            }
                            continue;
                        }
                        Edge::Circle { center, axis: ea, radius: er, .. } | Edge::Arc { center, axis: ea, radius: er, .. } => {
                            let c = sub3(*center, *origin);
                            let h = dot3(c, *axis);
                            let off_axis = len(sub3(c, [h * axis[0], h * axis[1], h * axis[2]]));
                            let off = off_axis + (er - radius).abs() + len(cross3(*ea, *axis)) * er;
                            if off > tol {
                                return bad(format!("a circle edge is not a section of the cylinder (off by {:.3e} mm)", off));
                            }
                            let sweep = match &b.edges[e.0 as usize] {
                                Edge::Circle { .. } => TAU,
                                _ => b.arc_sweep(e),
                            };
                            let d = if dot3(*ea, *axis) > 0.0 { sweep } else { -sweep };
                            (*ea, *center, d)
                        }
                        Edge::Ellipse { center, major, minor, .. } | Edge::EllipseArc { center, major, minor, .. } => {
                            let n = cross3(*major, *minor);
                            let sgn = if dot3(n, *axis) > 0.0 { 1.0 } else { -1.0 };
                            let d = match &b.edges[e.0 as usize] {
                                Edge::Ellipse { .. } => sgn * TAU,
                                _ => {
                                    let (from, to) = b.edge_ends(e, false);
                                    sgn * (sgn * (theta(b.pos(to)) - theta(b.pos(from)))).rem_euclid(TAU)
                                }
                            };
                            (n, *center, d)
                        }
                        _ => return bad("an edge kind that cannot lie on a cylinder".to_string()),
                    };
                    let dt = if r { -dt } else { dt };
                    let nz = dot3(n, *axis);
                    if nz.abs() < num!(angle.parallel.solids) * len(n) {
                        return bad("a curved edge in a plane along the cylinder axis".to_string());
                    }
                    let (t0, t1) = (theta(ps), theta(ps) + dt);
                    // on the plane n.(p - c) = 0: h(t) = -(n.(o - c) + r (n.x cos t + n.y sin t)) / n.z
                    param_area += (dot3(n, sub3(*origin, c)) * dt
                        + radius * (dot3(n, x) * (t1.sin() - t0.sin()) - dot3(n, y) * (t1.cos() - t0.cos())))
                        / nz;
                }
            }
            if param_area == 0.0 || (param_area > 0.0) != f.outward {
                return bad("its loops do not run the way its side (same_sense) says".to_string());
            }
        }
        Surface::Cone { origin, axis, radius, half_angle } => {
            let (tn, cs) = (half_angle.tan(), half_angle.cos());
            // distance of a point from the cone (its own nappe, the side the radius grows)
            let off = |p: Vec3| -> f64 {
                let v = sub3(p, *origin);
                let h = dot3(v, *axis);
                let rho = (dot3(v, v) - h * h).max(0.0).sqrt();
                let want = radius + h * tn;
                if want < -tol {
                    f64::INFINITY
                } else {
                    ((rho - want) * cs).abs()
                }
            };
            for l in &loops {
                for &(e, r) in l.iter() {
                    let (s, t) = b.edge_ends(e, r);
                    let (ps, pt) = (b.pos(s), b.pos(t));
                    let d = off(ps);
                    gap = gap.max(d);
                    if d > tol {
                        return bad(format!("a vertex is {:.3e} mm off its cone, the file allows {:.1e}", d, tol));
                    }
                    match &b.edges[e.0 as usize] {
                        Edge::Line { .. } => {
                            // a straight edge on a cone runs towards its tip: then all of it is on
                            // the cone (a short edge far from the tip may miss it by a lot and still be)
                            let u = sub3(pt, ps);
                            let miss = (1..int!(samples.along.step_check_read)).map(|k| off(std::array::from_fn(|i| ps[i] + u[i] * k as f64 / 8.0))).fold(0.0, f64::max);
                            gap = gap.max(miss);
                            if miss > tol {
                                return bad(format!("a straight edge leaves its cone by {:.3e} mm, the file allows {:.1e}", miss, tol));
                            }
                        }
                        Edge::Circle { center, axis: ea, radius: er, .. } | Edge::Arc { center, axis: ea, radius: er, .. } => {
                            let c = sub3(*center, *origin);
                            let h = dot3(c, *axis);
                            let off_axis = len(sub3(c, [h * axis[0], h * axis[1], h * axis[2]]));
                            let miss = off_axis + (er - (radius + h * tn)).abs() + len(cross3(*ea, *axis)) * er;
                            if miss > tol {
                                return bad(format!("a circle edge is not a section of the cone (off by {:.3e} mm)", miss));
                            }
                        }
                        Edge::Ellipse { .. } | Edge::EllipseArc { .. } | Edge::Hyperbola { .. } | Edge::Parabola { .. } | Edge::Spline { .. } => {}
                        _ => return bad("an edge kind the check does not know on a cone".to_string()),
                    }
                }
            }
            // the loops run the way the side says: the body normal of a cone face points
            // against the axis when it is the surface normal (outward)
            let va = b.face_vector_area(f);
            let ax = dot3(va, *axis);
            if ax == 0.0 || (ax < 0.0) != f.outward {
                return bad("its loops do not run the way its side (same_sense) says".to_string());
            }
        }
        Surface::Sphere { .. } | Surface::Torus { .. } => {
            // every edge on the surface, by points along it: a circle or another conic that
            // shares more than eight points with a sphere or a torus lies in it
            for l in &loops {
                for &(e, _) in l.iter() {
                    if let Edge::Line { .. } = &b.edges[e.0 as usize] {
                        return bad("a straight edge cannot lie on a sphere or a torus".to_string());
                    }
                    let Some(c) = b.edge_curve(e) else { return bad("an edge kind the check does not know on a sphere or a torus".to_string()) };
                    // splines are sampled more densely below
                    let n = if let Edge::Spline { .. } = &b.edges[e.0 as usize] { 1 } else { 6 };
                    for p in c.samples(n).into_iter().chain([b.pos(b.edge_ends(e, false).0), b.pos(b.edge_ends(e, false).1)]) {
                        let d = surface_gap(&f.surface, p);
                        gap = gap.max(d);
                        if d > tol {
                            let t = format!("leaves the surface of face {} (kernel index) by {:.3e} mm, the file allows {:.1e}", i, d, tol);
                            return Err((Where::Edge(e.0 as usize), t));
                        }
                    }
                }
            }
            if b.face_terms_checked(f).is_none() {
                return bad("its loops do not bound a part of its sphere or torus, or one too thin to tell from the rest".to_string());
            }
        }
        Surface::Spline(s) => {
            let named = |x: crate::spline_face::Fault| match x.edge {
                Some(e) => (Where::Edge(e.0 as usize), format!("on face {} (kernel index), a spline surface: {}", i, x.text)),
                None => (Where::Face(i), x.text),
            };
            let t = b.trimmed_kept(f, s, tol).map_err(named)?;
            t.check(f.outward).map_err(named)?;
            // its edges are on it: followed already
            return Ok(t.widest().0);
        }
        _ => return bad("a surface kind the check does not know".to_string()),
    }
    // conic edges: points along them on the face's surface (a conic and a section of
    // a plane, cylinder or cone that share five points are one curve)
    for l in &loops {
        for &(e, _) in l.iter() {
            for p in conic_samples(b, e) {
                let d = surface_gap(&f.surface, p);
                gap = gap.max(d);
                if d > tol {
                    return Err((Where::Edge(e.0 as usize), format!("leaves the surface of face {} (kernel index) by {:.3e} mm, the file allows {:.1e}", i, d, tol)));
                }
            }
        }
    }
    Ok(gap)
}

/// `check_face` for some faces: the largest distance, or the first fault. As `check_read` it knows no body with a screw face
pub(crate) fn check_faces(b: &Body, faces: &[FaceId], tol: f64) -> Result<f64, (Where, String)> {
    if b.has_screw() {
        return Err((Where::Solid, "a surface kind the check does not know".to_string()));
    }
    faces.iter().try_fold(0.0, |gap, f| check_face(b, f.0 as usize, tol).map(|g| f64::max(gap, g)))
}

// two unit vectors square to the unit axis and to each other, (x, y, axis) right-handed
fn frame(z: Vec3) -> (Vec3, Vec3) {
    let t = if z[0].abs() < 0.9 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] };
    let x = cross3(t, z);
    let l = len(x);
    let x = [x[0] / l, x[1] / l, x[2] / l];
    (x, cross3(z, x))
}

// points along a conic edge (none for other kinds)
pub(crate) fn conic_samples(b: &Body, e: EdgeId) -> Vec<Vec3> {
    #[allow(dead_code)] const N: usize = crate::numbers::DEFAULT.samples.along.step_n as usize;
    let at = |c: Vec3, u: Vec3, v: Vec3, cu: f64, sv: f64| -> Vec3 { std::array::from_fn(|i| c[i] + u[i] * cu + v[i] * sv) };
    match &b.edges[e.0 as usize] {
        Edge::Ellipse { center, major, minor, .. } => (0..int!(samples.along.step_n, usize)).map(|k| {
            let t = TAU * k as f64 / int!(samples.along.step_n, usize) as f64;
            at(*center, *major, *minor, t.cos(), t.sin())
        }).collect(),
        Edge::EllipseArc { center, major, minor, .. } => {
            let Some((t0, sw)) = b.ellipse_arc_range(e) else { return Vec::new() };
            (0..=int!(samples.along.step_n, usize)).map(|k| {
                let t = t0 + sw * k as f64 / int!(samples.along.step_n, usize) as f64;
                at(*center, *major, *minor, t.cos(), t.sin())
            }).collect()
        }
        Edge::Hyperbola { center, axis, refdir, a, b: bb, .. } => {
            let (t0, t1) = b.hyperbola_params(e);
            let w = cross3(*axis, *refdir);
            (0..=int!(samples.along.step_n, usize)).map(|k| {
                let t = t0 + (t1 - t0) * k as f64 / int!(samples.along.step_n, usize) as f64;
                at(*center, *refdir, w, a * t.cosh(), bb * t.sinh())
            }).collect()
        }
        Edge::Parabola { apex, axis, refdir, focal, .. } => {
            let (t0, t1) = b.parabola_params(e);
            let w = cross3(*axis, *refdir);
            (0..=int!(samples.along.step_n, usize)).map(|k| {
                let t = t0 + (t1 - t0) * k as f64 / int!(samples.along.step_n, usize) as f64;
                at(*apex, *refdir, w, focal * t * t, 2.0 * focal * t)
            }).collect()
        }
        Edge::Spline { curve, range, .. } => {
            let at = curve.ready();
            curve.steps(range[0], range[1], curve.dense()).into_iter().map(|t| at(t).0).collect()
        },
        _ => Vec::new(),
    }
}

// distance of a point from a surface (plane, cylinder, cone: the cone's own nappe)
pub(crate) fn surface_gap(s: &Surface, p: Vec3) -> f64 {
    match s {
        Surface::Plane { origin, normal } => dot3(sub3(p, *origin), *normal).abs(),
        Surface::Cylinder { origin, axis, radius } => {
            let v = sub3(p, *origin);
            let h = dot3(v, *axis);
            ((dot3(v, v) - h * h).max(0.0).sqrt() - radius).abs()
        }
        Surface::Cone { origin, axis, radius, half_angle } => {
            let v = sub3(p, *origin);
            let h = dot3(v, *axis);
            let rho = (dot3(v, v) - h * h).max(0.0).sqrt();
            let want = radius + h * half_angle.tan();
            if want < 0.0 {
                // beyond the tip: the distance to it
                len(sub3(p, crate::measure::cone_apex(*origin, *axis, *radius, *half_angle)))
            } else {
                ((rho - want) * half_angle.cos()).abs()
            }
        }
        Surface::Sphere { origin, radius, .. } => (len(sub3(p, *origin)) - radius).abs(),
        // the sheet that is meant: the distance in the half plane through p and the axis
        Surface::Torus { origin, axis, major, minor } => {
            crate::sphere_torus::torus_level(*origin, *axis, *major, *minor, p).map_or(*minor, |x| x.0.abs())
        }
        Surface::Spline(s) => s.nearest(p).1,
        Surface::Screw { .. } => f64::INFINITY,
    }
}
