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

/// the largest distance of a vertex from a face surface and the volume of the body, or why
/// the body is not sound
pub(crate) fn check_read(b: &Body, tol: f64) -> Result<(f64, f64), String> {
    let mut gap: f64 = 0.0;
    let mut flux = vec![0.0; b.faces.len()];
    for (i, f) in b.faces.iter().enumerate() {
        let loops: Vec<&Loop> = std::iter::once(&f.outer).chain(f.inner.iter()).collect();
        let bad = |t: String| Err(format!("face {} (kernel index): {}", i, t));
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
                let (ca, cb) = (dot3(*origin, x), dot3(*origin, y));
                let theta = |p: Vec3| -> f64 {
                    let v = sub3(p, *origin);
                    dot3(v, y).atan2(dot3(v, x))
                };
                let mut sum = 0.0;
                // the face's area in (angle, height): positive when its loops run with the
                // material on the left seen from radially outside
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
                        match &b.edges[e.0 as usize] {
                            Edge::Line { .. } => {
                                // a straight edge on a cylinder is a ruling: along the axis
                                let off = len(cross3(sub3(pt, ps), *axis));
                                if off > tol {
                                    return bad(format!("a straight edge is not along the cylinder axis (off by {:.3e} mm)", off));
                                }
                            }
                            Edge::Circle { center, axis: ea, radius: er, .. } | Edge::Arc { center, axis: ea, radius: er, .. } => {
                                let c = sub3(*center, *origin);
                                let h = dot3(c, *axis);
                                let off_axis = len(sub3(c, [h * axis[0], h * axis[1], h * axis[2]]));
                                let off = off_axis + (er - radius).abs() + len(cross3(*ea, *axis)) * er;
                                if off > tol {
                                    return bad(format!("a circle edge is not a section of the cylinder (off by {:.3e} mm)", off));
                                }
                                // its turn about the cylinder axis, signed, walked as the loop does
                                let sweep = match &b.edges[e.0 as usize] {
                                    Edge::Circle { .. } => TAU,
                                    _ => b.arc_sweep(e),
                                };
                                let mut d = if dot3(*ea, *axis) > 0.0 { sweep } else { -sweep };
                                if r {
                                    d = -d;
                                }
                                let t0 = theta(ps);
                                let t1 = t0 + d;
                                // flux of p through the wall: the closed integral of
                                // -h r (r + A cos t + B sin t) dt along the boundary
                                sum += -h * radius * (radius * d + ca * (t1.sin() - t0.sin()) - cb * (t1.cos() - t0.cos()));
                                param_area += -h * d;
                            }
                            _ => return bad("an edge kind the check does not know on a cylinder".to_string()),
                        }
                    }
                }
                if param_area == 0.0 || (param_area > 0.0) != f.outward {
                    return bad("its loops do not run the way its side (same_sense) says".to_string());
                }
                flux[i] = sum;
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
                                // a straight edge on a cone runs through its tip
                                let u = sub3(pt, ps);
                                let w = sub3(apex, ps);
                                let miss = len(cross3(u, w)) / len(u);
                                if miss > tol {
                                    return bad(format!("a straight edge on a cone misses its tip by {:.3e} mm", miss));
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
            _ => return bad("a surface kind the check does not know".to_string()),
        }
    }
    // the shell of face 0 is the outer one, every other shell a hollow
    let mut volume = 0.0;
    for g in b.shell_groups() {
        let v: f64 = g.iter().map(|&i| flux[i]).sum::<f64>() / 3.0;
        let outer = g.contains(&0);
        if outer && v <= 0.0 {
            return Err(format!("the outer shell encloses no positive volume ({:.6e}: faces turned inside out)", v));
        }
        if !outer && v >= 0.0 {
            return Err("a second shell is not a hollow (it is a separate solid, or turned inside out)".to_string());
        }
        volume += v;
    }
    Ok((gap, volume))
}

// two unit vectors square to the unit axis and to each other, (x, y, axis) right-handed
fn frame(z: Vec3) -> (Vec3, Vec3) {
    let t = if z[0].abs() < 0.9 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] };
    let x = cross3(t, z);
    let l = len(x);
    let x = [x[0] / l, x[1] / l, x[2] / l];
    (x, cross3(z, x))
}
