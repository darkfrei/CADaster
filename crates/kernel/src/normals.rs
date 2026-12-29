// the true normal of the surface at the corners of a mesh, for shading. The mean of the flat triangles round a point is wrong where
// they are long and thin (the walls of a twisted pull, a fillet on a spline, a gear flank): the picture gets streaks.
//
// Asked for the faces where that happens: spline surfaces, screw surfaces, spheres, tori. Planes, cylinders and cones are left to the
// caller (None): their triangles run along straight lines and say enough.

use crate::geom::*;
use crate::mesh::Mesh;
use crate::model::*;
use crate::spline_surface::Patch;
use std::collections::HashMap;

/// has the body a face `surface_normals` says something about
pub fn bends_both_ways(body: &Body) -> bool {
    body.faces.iter().any(|f| asked(&f.surface))
}

fn asked(s: &Surface) -> bool {
    matches!(s, Surface::Spline(_) | Surface::Screw { .. } | Surface::Sphere { .. } | Surface::Torus { .. })
}

/// For every triangle the unit normals out of the body at its corners, taken from the surface of its face; None: a face of another kind,
/// or a place where the surface has no clear normal. `mesh`: a mesh of the body, in its coordinates
pub fn surface_normals(body: &Body, mesh: &Mesh) -> Vec<Option<[Vec3; 3]>> {
    let mut out = vec![None; mesh.triangles.len()];
    let mut of: Vec<Vec<usize>> = vec![vec![]; body.faces.len()];
    for (i, f) in mesh.face_of.iter().enumerate() {
        if let Some(l) = of.get_mut(*f as usize) {
            l.push(i);
        }
    }
    for (f, list) in body.faces.iter().zip(&of).filter(|x| asked(&x.0.surface) && !x.1.is_empty()) {
        let at = |p: u32| mesh.points[p as usize];
        let mut found: HashMap<u32, Vec3> = HashMap::with_capacity(list.len());
        match &f.surface {
            Surface::Spline(s) => {
                // from one triangle to the next the foot is near the one before: only the first point is looked for on the whole surface
                let mut patch = Patch::new(s);
                let far = num!(march.derivative_step.solids_surface_normals) * patch.size().max(num!(length.smallest_size.round));
                let (mut q, mut before) = ([f64::NAN; 2], [f64::NAN; 3]);
                let mut feet: HashMap<u32, [f64; 2]> = HashMap::with_capacity(list.len());
                for &t in list {
                    let known = mesh.triangles[t].iter().find_map(|p| feet.get(p).map(|q| (*q, at(*p))));
                    if let Some((a, b)) = known {
                        (q, before) = (a, b);
                    }
                    for &p in &mesh.triangles[t] {
                        if feet.contains_key(&p) {
                            continue;
                        }
                        let mut foot = (q, f64::INFINITY);
                        if q[0].is_finite() {
                            let (a, _, d) = patch.foot(at(p), q, None);
                            foot = (a, d);
                        }
                        // (a step that ended on a far side of the surface)
                        let step = sub3(at(p), before);
                        if !(foot.1 <= far.min(num!(march.reach.solids_surface_normals_2) * dot3(step, step).sqrt()).max(num!(march.reach.solids_surface_normals))) {
                            let whole = patch.nearest(at(p));
                            if !(foot.1 <= whole.1) {
                                foot = whole;
                            }
                        }
                        (q, before) = (foot.0, at(p));
                        feet.insert(p, foot.0);
                        found.insert(p, patch.normal(foot.0));
                    }
                }
            }
            surface => {
                for &p in list.iter().flat_map(|t| &mesh.triangles[*t]) {
                    found.entry(p).or_insert_with(|| plain(surface, at(p)).unwrap_or([0.0; 3]));
                }
            }
        }
        for &t in list {
            let tri = mesh.triangles[t];
            let [a, b, c] = tri.map(at);
            let flat = cross3(sub3(b, a), sub3(c, a));
            let area = dot3(flat, flat).sqrt();
            let n = tri.map(|p| found.get(&p).copied().unwrap_or([0.0; 3]));
            // a triangle of a fine mesh looks nearly the way its corners do; a sliver may be turned by its own rounding
            let sum = [0, 1, 2].map(|k| n[0][k] + n[1][k] + n[2][k]);
            let side = if f.outward { 1.0 } else { -1.0 };
            let agrees = side * dot3(sum, flat) >= 0.0 || area < num!(area.zero.solids) * [(a, b), (b, c), (c, a)].iter().map(|(p, q)| { let d = sub3(*p, *q); dot3(d, d) }).fold(0.0, f64::max);
            if agrees && n.iter().all(|v| (dot3(*v, *v) - 1.0).abs() < num!(relative.result_check.solids_tip_near)) {
                out[t] = Some(n.map(|v| v.map(|x| side * x)));
            }
        }
    }
    out
}

// unlike space::unit: None unless the length is over guard.direction.solids (finiteness is not asked).
fn unit(v: Vec3) -> Option<Vec3> {
    let l = dot3(v, v).sqrt();
    (l > num!(guard.direction.solids)).then(|| v.map(|x| x / l))
}

// the normal of the surface itself (not of the body) near a point
fn plain(s: &Surface, p: Vec3) -> Option<Vec3> {
    match s {
        Surface::Sphere { origin, .. } => unit(sub3(p, *origin)),
        Surface::Torus { origin, axis, major, .. } => {
            let d = sub3(p, *origin);
            let h = dot3(d, *axis);
            let out = unit([0, 1, 2].map(|i| d[i] - h * axis[i]))?;
            // (a lemon: major is below 0, its circle lies on the other side of the axis)
            unit([0, 1, 2].map(|i| d[i] - major * out[i]))
        }
        Surface::Screw { gen, angle, rise } => {
            let turn = |v: Vec3, a: f64| { let (s, c) = a.sin_cos(); [c * v[0] - s * v[1], s * v[0] + c * v[1], v[2]] };
            let level = match gen {
                Generator::Arc { z, .. } => Some(*z),
                Generator::Line { from, to } => ((from[2] - to[2]).abs() < num!(length.same_geometry.solids_screw_mesh) && rise.abs() > num!(length.same_geometry.solids_screw_mesh)).then_some(from[2]),
            };
            // how far the generator is turned here, and the part of it
            let (a, u) = match level {
                Some(z) if rise.abs() > num!(length.same_geometry.solids_screw_mesh) => {
                    let a = angle * (p[2] - z) / rise;
                    let q = turn(p, -a);
                    let u = match gen {
                        Generator::Line { from, to } => {
                            let d = sub3(*to, *from);
                            dot3(sub3(q, *from), d) / dot3(d, d)
                        }
                        Generator::Arc { center, start, sweep, .. } => {
                            let on = (q[1] - center[1]).atan2(q[0] - center[0]) - start;
                            // the turn that is nearest to the middle of the arc
                            let full = std::f64::consts::TAU;
                            (on - ((on - 0.5 * sweep) / full).round() * full) / sweep
                        }
                    };
                    (a, u)
                }
                Some(_) => return None,
                None => {
                    // a profile that climbs: found by its distance from the axis (it lies in a half plane through the axis)
                    let Generator::Line { from, to } = gen else { return None };
                    let r = |v: &Vec3| v[0].hypot(v[1]);
                    let (r0, r1) = (r(from), r(to));
                    let u = if (r1 - r0).abs() > num!(length.zero_edge.solids) { (r(&p) - r0) / (r1 - r0) } else { 0.5 };
                    let g = gen.at(u.clamp(0.0, 1.0));
                    (p[1].atan2(p[0]) - g[1].atan2(g[0]), u)
                }
            };
            let u = u.clamp(0.0, 1.0);
            let along = turn(gen.d(u), a);
            let g = turn(gen.at(u), a);
            unit(cross3(along, [-angle * g[1], angle * g[0], *rise]))
        }
        _ => None,
    }
}
