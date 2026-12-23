// measures that never hide a face they do not understand (stage 4b of the STEP reader).
// `volume_checked` and `area_checked` give the exact value or Refusal::Unsupported; the old
// `volume` and `area` now give NaN (not 0) for such a face, so every guard that compares
// volumes refuses instead of passing a wrong number.

use crate::geom::{cross3, dot3, sub3};
use crate::model::*;
use crate::refusal::Refusal;
use std::f64::consts::TAU;

fn unit(v: Vec3) -> Vec3 {
    let l = dot3(v, v).sqrt();
    [v[0] / l, v[1] / l, v[2] / l]
}

// the value alone, when its error estimate is small enough to leave it out
fn sharp(m: Measured) -> Result<f64, Refusal> {
    if m.error <= 1e-9 * m.value.abs() {
        Ok(m.value)
    } else {
        Err(Refusal::Unsupported)
    }
}

fn settled(m: Measured) -> Result<Measured, Refusal> {
    if m.value.is_finite() && m.error.is_finite() {
        Ok(m)
    } else {
        Err(Refusal::Unsupported)
    }
}

/// a measure with what is known about its error
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Measured {
    pub value: f64,
    /// error estimate of the numerical integration along spline edges (the sum of the
    /// differences between two Gauss rules, panel by panel); 0 for bodies without splines, where
    /// every term is a closed form
    pub error: f64,
    /// how much the value can depend on the way the body is closed: its spline edges and its
    /// vertices lie off the surfaces of their faces by up to the file's uncertainty, which
    /// leaves slits between the faces. First-order bound: the area of the slits (length of an
    /// edge x largest distance), for the volume times a third of the body's reach.
    pub closing: f64,
}

// one face: flux of (p - c) through it, area, integration error of the flux and of the area
struct Terms {
    flux: f64,
    area: f64,
    flux_err: f64,
    area_err: f64,
}

impl Body {
    /// the volume (mm^3), or Unsupported when a face is of a form the measure does not know
    /// (then no number is given at all). Faces: planes, cylinders and cones bounded by any
    /// lines, circles, ellipses, hyperbolas, parabolas and B-splines that lie on them, spheres
    /// and tori with any edges on them, screw faces. Exact (closed forms), but for spline edges
    /// on cylinders, spheres and tori, for rational splines, and for circles on a torus that run
    /// neither round its axis nor round its tube: these are integrated numerically, and the body is refused when the error estimate is over
    /// 1e-9 of the volume. `volume_measured` tells the estimate.
    pub fn volume_checked(&self) -> Result<f64, Refusal> {
        self.volume_measured().and_then(sharp)
    }

    /// the area (mm^2), exact or refused as for `volume_checked`
    pub fn area_checked(&self) -> Result<f64, Refusal> {
        self.area_measured().and_then(sharp)
    }

    /// the volume with its error estimate, however large that is; refused only when a face is of a form
    /// the measure does not know (`volume_checked` also refuses an error over 1e-9 of the value)
    pub fn volume_measured(&self) -> Result<Measured, Refusal> {
        let c = self.middle();
        let mut m = Measured { value: 0.0, error: 0.0, closing: 0.0 };
        for f in &self.faces {
            let t = self.face_terms(f, c, false).ok_or(Refusal::Unsupported)?;
            m.value += t.flux / 3.0;
            m.error += t.flux_err / 3.0;
        }
        let (slits, reach) = self.slits(c);
        m.closing = slits * reach / 3.0;
        settled(m)
    }

    /// the area with its error estimate, as `volume_measured`
    pub fn area_measured(&self) -> Result<Measured, Refusal> {
        let c = self.middle();
        let mut m = Measured { value: 0.0, error: 0.0, closing: self.slits(c).0 };
        for f in &self.faces {
            let t = self.face_terms(f, c, true).ok_or(Refusal::Unsupported)?;
            m.value += t.area;
            m.error += t.area_err;
        }
        settled(m)
    }

    /// the flux of p - c through face i and the error of its integration
    pub(crate) fn face_flux_from(&self, i: usize, c: Vec3) -> Option<(f64, f64)> {
        self.face_terms(&self.faces[i], c, false).map(|t| (t.flux, t.flux_err))
    }

    /// (flux of the position through the face, area) for any face the measure knows
    pub(crate) fn face_terms_checked(&self, f: &Face) -> Option<(f64, f64)> {
        self.face_terms(f, [0.0; 3], true).map(|t| (t.flux, t.area))
    }

    /// the flux alone (the area of a spline face costs more than the flux)
    pub(crate) fn face_flux_checked(&self, f: &Face) -> Option<f64> {
        self.face_terms(f, [0.0; 3], false).map(|t| t.flux)
    }

    // the point the volume is measured from: near the body, so that far coordinates cost no
    // digits (a screw face is tied to the origin)
    pub(crate) fn middle(&self) -> Vec3 {
        if self.vertices.is_empty() || self.has_screw() {
            return [0.0; 3];
        }
        std::array::from_fn(|i| {
            let (lo, hi) = self.vertices.iter().fold((f64::MAX, f64::MIN), |(l, h), p| (l.min(p[i]), h.max(p[i])));
            (lo + hi) / 2.0
        })
    }

    /// the faces of this body and of `old`, from which it was made by changing some faces in place, that are not the same in
    /// both with all their edges
    pub(crate) fn changed_faces<'a>(&'a self, old: &'a Body) -> [Vec<&'a Face>; 2] {
        let same = |i: usize| {
            let (Some(f), Some(g)) = (self.faces.get(i), old.faces.get(i)) else { return false };
            f == g
                && std::iter::once(&f.outer).chain(f.inner.iter()).flatten().all(|&(e, _)| {
                    let ((a, b), k) = (self.edge_ends(e, false), e.0 as usize);
                    self.edges[k] == old.edges[k] && self.pos(a) == old.pos(a) && self.pos(b) == old.pos(b)
                })
        };
        [self, old].map(|b| b.faces.iter().enumerate().filter(|(i, _)| !same(*i)).map(|x| x.1).collect())
    }

    /// by how much the volume of this body differs from that of `old`: only the changed faces are measured, the others
    /// cancel, and their errors and slits with them. (`closing` counts the slits of the changed faces of both bodies.) `c`: a
    /// point near the change, from which the slits seem small
    pub(crate) fn volume_change(&self, old: &Body, c: Vec3) -> Result<Measured, Refusal> {
        let [new_faces, old_faces] = self.changed_faces(old);
        let mut m = Measured { value: 0.0, error: 0.0, closing: 0.0 };
        for (body, part, sign) in [(self, new_faces, 1.0), (old, old_faces, -1.0)] {
            for f in &part {
                let t = body.face_terms(f, c, false).ok_or(Refusal::Unsupported)?;
                m.value += sign * t.flux / 3.0;
                m.error += t.flux_err / 3.0;
            }
            let (slits, reach) = body.slits_of(&part, c);
            m.closing += slits * reach / 3.0;
        }
        settled(m)
    }

    // the area of the slits between the faces (first order) and the reach of the body from c
    fn slits(&self, c: Vec3) -> (f64, f64) {
        self.slits_of(&self.faces.iter().collect::<Vec<_>>(), c)
    }

    fn slits_of(&self, faces: &[&Face], c: Vec3) -> (f64, f64) {
        let far = |p: Vec3| dot3(sub3(p, c), sub3(p, c)).sqrt();
        let (mut area, mut reach) = (0.0, 0.0f64);
        for f in faces.iter().copied() {
            if matches!(f.surface, Surface::Screw { .. }) {
                continue;
            }
            // a spline face: the distances found when its edges are followed
            if let Surface::Spline(s) = &f.surface {
                let Ok(t) = self.trimmed(f, s, crate::spline_face::FAR) else { continue };
                let (a, r) = t.slits(c);
                area += a;
                reach = reach.max(r);
                continue;
            }
            for &(e, _) in std::iter::once(&f.outer).chain(f.inner.iter()).flatten() {
                let (a, b) = self.edge_ends(e, false);
                let mut ps = crate::step_check::conic_samples(self, e);
                if ps.is_empty() {
                    ps = vec![self.pos(a), self.pos(b)];
                    // a circle on a sphere or a torus can leave it between its ends
                    if matches!(f.surface, Surface::Sphere { .. } | Surface::Torus { .. }) {
                        ps = self.edge_curve(e).map_or(ps, |c| c.samples(4));
                    }
                }
                let gap = ps.iter().map(|p| crate::step_check::surface_gap(&f.surface, *p)).fold(0.0, f64::max);
                let length: f64 = match &self.edges[e.0 as usize] {
                    Edge::Circle { radius, .. } => TAU * radius,
                    Edge::Arc { radius, .. } => radius * self.arc_sweep(e),
                    _ => ps.windows(2).map(|w| dot3(sub3(w[1], w[0]), sub3(w[1], w[0])).sqrt()).sum(),
                };
                reach = ps.iter().map(|p| far(*p)).fold(reach, f64::max);
                area += gap * length;
            }
        }
        (area, reach)
    }

    // `area`: false when only the flux is asked for (then a spline face gives the area 0)
    fn face_terms(&self, f: &Face, c: Vec3, area: bool) -> Option<Terms> {
        if let Surface::Spline(s) = &f.surface {
            let t = self.trimmed(f, s, crate::spline_face::FAR).ok()?;
            let t = t.terms(c, f.outward, area);
            let good = t.flux.is_finite() && t.area.is_finite() && (!area || t.area > 0.0);
            return good.then_some(Terms { flux: t.flux, area: t.area, flux_err: t.flux_err, area_err: t.area_err });
        }
        // the integration error of the vector area (half of that of p x dp)
        let mut va_err = 0.0;
        for &(e, _) in std::iter::once(&f.outer).chain(f.inner.iter()).flatten() {
            if let Edge::Spline { curve, .. } = &self.edges[e.0 as usize] {
                // a plain spline of degree 12 or less is integrated exactly
                if curve.weights.is_some() || curve.degree > 12 {
                    va_err += self.spline_cross(e, self.pos(self.edge_ends(e, false).0)).1 / 2.0;
                }
            }
        }
        let t = match &f.surface {
            Surface::Plane { origin, normal } => {
                let a = dot3(self.face_vector_area(f), *normal);
                if !(a > 0.0) {
                    return None;
                }
                let h = dot3(sub3(*origin, c), *normal);
                Terms { flux: h * a, area: a, flux_err: h.abs() * va_err, area_err: va_err }
            }
            Surface::Cylinder { origin, axis, radius } => {
                let (s, s_err) = self.cyl_turn_integral(f, *origin, *axis, *radius)?;
                if s == 0.0 || (s > 0.0) != f.outward {
                    return None;
                }
                let d = sub3(*origin, c);
                Terms {
                    flux: dot3(d, self.face_vector_area(f)) + radius * radius * s,
                    area: radius * s.abs(),
                    flux_err: dot3(d, d).sqrt() * va_err + radius * radius * s_err,
                    area_err: radius * s_err,
                }
            }
            Surface::Cone { origin, axis, radius, half_angle } => {
                let d = sub3(crate::measure::cone_apex(*origin, *axis, *radius, *half_angle), c);
                let va = self.face_vector_area(f);
                let ax = dot3(va, unit(*axis));
                if ax == 0.0 || (ax < 0.0) != f.outward {
                    return None;
                }
                Terms { flux: dot3(d, va), area: ax.abs() / half_angle.sin(), flux_err: dot3(d, d).sqrt() * va_err, area_err: va_err / half_angle.sin() }
            }
            Surface::Sphere { .. } | Surface::Torus { .. } => {
                let (flux, area, flux_err, area_err) = self.curved_terms(f, c, va_err)?;
                Terms { flux, area, flux_err, area_err }
            }
            // measured above
            Surface::Spline(_) => return None,
            Surface::Screw { gen, angle, rise } => {
                let sign = if f.outward { 1.0 } else { -1.0 };
                Terms {
                    flux: sign * crate::screw::screw_flux(gen, *angle, *rise),
                    area: crate::screw::screw_area(gen, *angle, *rise),
                    flux_err: 0.0,
                    area_err: 0.0,
                }
            }
        };
        (t.flux.is_finite() && t.area.is_finite()).then_some(t)
    }

    // the closed integral of -h dt along the loops of a cylinder face (t the angle about the
    // axis, h the height along it): the face's area over the radius, positive when the loops
    // run with the material on the left seen from radially outside. Every edge must lie in a
    // plane (a straight edge along the axis, a circle, an ellipse) or be a spline (integrated
    // numerically); else None. With it the error estimate.
    pub(crate) fn cyl_turn_integral(&self, f: &Face, o: Vec3, axis: Vec3, r: f64) -> Option<(f64, f64)> {
        let z = unit(axis);
        let t = if z[0].abs() < 0.9 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] };
        let x = unit(cross3(t, z));
        let y = cross3(z, x);
        let theta = |p: Vec3| -> f64 {
            let v = sub3(p, o);
            dot3(v, y).atan2(dot3(v, x))
        };
        let (mut s, mut err) = (0.0, 0.0);
        for l in std::iter::once(&f.outer).chain(f.inner.iter()) {
            for &(e, rev) in l {
                let (from, to) = self.edge_ends(e, false);
                let (n, c, dt) = match &self.edges[e.0 as usize] {
                    Edge::Spline { .. } => {
                        let (i, e1) = self.spline_turn(e, o, z);
                        s += if rev { -i } else { i };
                        err += e1;
                        continue;
                    }
                    Edge::Line { .. } => {
                        let d = sub3(self.pos(to), self.pos(from));
                        let off = dot3(cross3(d, z), cross3(d, z)).sqrt();
                        if off > 1e-9 * dot3(d, d).sqrt().max(1.0) {
                            // not quite along the axis (within a file's uncertainty): as it runs
                            if off > crate::spline_face::FAR {
                                return None;
                            }
                            let k = self.edge_curve(e)?;
                            let ([i], e1) = crate::spline::integrate(
                                &k.cuts,
                                &k.at,
                                &|p, dp| {
                                    let v = sub3(p, o);
                                    let h = dot3(v, z);
                                    let w: Vec3 = std::array::from_fn(|i| v[i] - h * z[i]);
                                    [-h * dot3(cross3(w, dp), z) / dot3(w, w)]
                                },
                                1e-15 * dot3(sub3(self.pos(from), o), sub3(self.pos(from), o)).sqrt(),
                            );
                            s += if rev { -i } else { i };
                            err += e1;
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
        Some((s, err))
    }
}
