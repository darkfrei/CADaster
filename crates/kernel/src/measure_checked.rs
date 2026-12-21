// measures that never hide a face they do not understand (stage 4b of the STEP reader).
// `volume_checked` and `area_checked` give the exact value or Refusal::Unsupported; the old
// `volume` and `area` now give NaN (not 0) for such a face, so every guard that compares
// volumes refuses instead of passing a wrong number.

use crate::geom::{cross3, dot3, sub3};
use crate::model::*;
use crate::refusal::Refusal;
use std::f64::consts::{PI, TAU};

fn unit(v: Vec3) -> Vec3 {
    let l = dot3(v, v).sqrt();
    [v[0] / l, v[1] / l, v[2] / l]
}

impl Body {
    /// the exact volume (mm^3), or Unsupported when a face is of a form the measure does not
    /// know (then no number is given at all). Faces: planes, cylinders and cones bounded by
    /// any lines, circles, ellipses, hyperbolas and parabolas that lie on them, screw faces.
    pub fn volume_checked(&self) -> Result<f64, Refusal> {
        let mut v = 0.0;
        for f in &self.faces {
            v += self.face_terms_checked(f).ok_or(Refusal::Unsupported)?.0 / 3.0;
        }
        if v.is_finite() {
            Ok(v)
        } else {
            Err(Refusal::Unsupported)
        }
    }

    /// the exact area (mm^2), or Unsupported as for `volume_checked`
    pub fn area_checked(&self) -> Result<f64, Refusal> {
        let mut a = 0.0;
        for f in &self.faces {
            a += self.face_terms_checked(f).ok_or(Refusal::Unsupported)?.1;
        }
        if a.is_finite() {
            Ok(a)
        } else {
            Err(Refusal::Unsupported)
        }
    }

    /// (flux of the position through the face, area) for any face the measure knows
    pub(crate) fn face_terms_checked(&self, f: &Face) -> Option<(f64, f64)> {
        let r = match &f.surface {
            Surface::Plane { origin, normal } => {
                let a = dot3(self.face_vector_area(f), *normal);
                if !(a > 0.0) {
                    return None;
                }
                (dot3(*origin, *normal) * a, a)
            }
            Surface::Cylinder { origin, axis, radius } => {
                let s = self.cyl_turn_integral(f, *origin, *axis, *radius)?;
                if s == 0.0 || (s > 0.0) != f.outward {
                    return None;
                }
                (dot3(*origin, self.face_vector_area(f)) + radius * radius * s, radius * s.abs())
            }
            Surface::Cone { origin, axis, radius, half_angle } => {
                let apex = crate::measure::cone_apex(*origin, *axis, *radius, *half_angle);
                let va = self.face_vector_area(f);
                let ax = dot3(va, unit(*axis));
                if ax == 0.0 || (ax < 0.0) != f.outward {
                    return None;
                }
                (dot3(apex, va), ax.abs() / half_angle.sin())
            }
            Surface::Screw { gen, angle, rise } => {
                let sign = if f.outward { 1.0 } else { -1.0 };
                (sign * crate::screw::screw_flux(gen, *angle, *rise), crate::screw::screw_area(gen, *angle, *rise))
            }
        };
        (r.0.is_finite() && r.1.is_finite()).then_some(r)
    }

    // the closed integral of -h dt along the loops of a cylinder face (t the angle about the
    // axis, h the height along it): the face's area over the radius, positive when the loops
    // run with the material on the left seen from radially outside. Every edge must lie in a
    // plane (a straight edge along the axis, a circle, an ellipse); else None.
    pub(crate) fn cyl_turn_integral(&self, f: &Face, o: Vec3, axis: Vec3, r: f64) -> Option<f64> {
        let z = unit(axis);
        let t = if z[0].abs() < 0.9 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] };
        let x = unit(cross3(t, z));
        let y = cross3(z, x);
        let theta = |p: Vec3| -> f64 {
            let v = sub3(p, o);
            dot3(v, y).atan2(dot3(v, x))
        };
        let mut s = 0.0;
        for l in std::iter::once(&f.outer).chain(f.inner.iter()) {
            for &(e, rev) in l {
                let (from, to) = self.edge_ends(e, false);
                let (n, c, dt) = match &self.edges[e.0 as usize] {
                    Edge::Line { .. } => {
                        let d = sub3(self.pos(to), self.pos(from));
                        let off = dot3(cross3(d, z), cross3(d, z)).sqrt();
                        if off > 1e-9 * dot3(d, d).sqrt().max(1.0) {
                            return None;
                        }
                        continue;
                    }
                    Edge::Circle { center, axis: ea, .. } => (*ea, *center, if dot3(*ea, z) > 0.0 { TAU } else { -TAU }),
                    Edge::Arc { center, axis: ea, .. } => {
                        let sw = self.arc_sweep(e);
                        (*ea, *center, if dot3(*ea, z) > 0.0 { sw } else { -sw })
                    }
                    Edge::Ellipse { center, major, minor, .. } => {
                        let n = cross3(*major, *minor);
                        (n, *center, if dot3(n, z) > 0.0 { TAU } else { -TAU })
                    }
                    Edge::EllipseArc { center, major, minor, .. } => {
                        let n = cross3(*major, *minor);
                        let sg = if dot3(n, z) > 0.0 { 1.0 } else { -1.0 };
                        let d = sg * (sg * (theta(self.pos(to)) - theta(self.pos(from)))).rem_euclid(TAU);
                        (n, *center, d)
                    }
                    _ => return None,
                };
                let nz = dot3(n, z);
                if nz.abs() < 1e-12 * dot3(n, n).sqrt() {
                    return None;
                }
                let (t0, d) = if rev { (theta(self.pos(to)), -dt) } else { (theta(self.pos(from)), dt) };
                let t1 = t0 + d;
                // on the plane n.(p - c) = 0: h(t) = -(n.(o - c) + r (n.x cos t + n.y sin t)) / n.z
                s += (dot3(n, sub3(o, c)) * d + r * (dot3(n, x) * (t1.sin() - t0.sin()) - dot3(n, y) * (t1.cos() - t0.cos()))) / nz;
            }
        }
        let _ = PI;
        Some(s)
    }
}
