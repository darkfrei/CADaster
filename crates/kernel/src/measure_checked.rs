// measures that never hide a face they do not understand (stage 4b of the STEP reader).
// `volume_checked` and `area_checked` give the exact value or Refusal::Unsupported; the old
// `volume` and `area` now give NaN (not 0) for such a face, so every guard that compares
// volumes refuses instead of passing a wrong number.

use crate::geom::{cross3, dot3, sub3};
use crate::model::*;
use crate::refusal::Refusal;
use crate::spline_face::Trimmed;
use std::cell::RefCell;
use std::collections::HashMap;
use std::f64::consts::TAU;

fn unit(v: Vec3) -> Vec3 {
    let l = dot3(v, v).sqrt();
    [v[0] / l, v[1] / l, v[2] / l]
}

// the value alone, when its error estimate is small enough to leave it out
fn sharp(m: Measured) -> Result<f64, Refusal> {
    if m.error <= num!(relative.result_check.measure_sharp) * m.value.abs() {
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
#[derive(Clone, Copy)]
struct Terms {
    flux: f64,
    area: f64,
    flux_err: f64,
    area_err: f64,
}

fn spline_terms(t: &Trimmed, f: &Face, c: Vec3, area: bool) -> Option<Terms> {
    let t = t.terms(c, f.outward, area);
    let good = t.flux.is_finite() && t.area.is_finite() && (!area || t.area > 0.0);
    good.then_some(Terms { flux: t.flux, area: t.area, flux_err: t.flux_err, area_err: t.area_err })
}

/// what the measures ask of a spline face
#[derive(Clone, Copy)]
struct Note {
    volume: Option<Terms>,
    area: Option<Terms>,
    slits: (f64, f64),
}

/// The measures of the spline faces of a body, noted while their edges are followed on the surface, which costs more than the
/// integrals after it: the mesher leaves them here for the volume (`Body::mesh_and_measures`). They belong to one state of one body
pub(crate) struct Notes {
    /// the point the volume is measured from
    c: Vec3,
    /// is the area asked for
    area: bool,
    /// is anything asked for
    on: bool,
    /// by the number of the face; None: its edges cannot be followed
    of: RefCell<HashMap<usize, Option<Note>>>,
}

impl Notes {
    pub fn new(b: &Body, area: bool) -> Notes {
        Notes { c: b.middle(), area, on: true, of: Default::default() }
    }
    pub fn none() -> Notes {
        Notes { c: [0.0; 3], area: false, on: false, of: Default::default() }
    }
    /// face i of the body with its edges on its surface
    pub fn take(&self, i: usize, f: &Face, t: &Trimmed) {
        if self.on && !self.of.borrow().contains_key(&i) {
            let n = Note { volume: spline_terms(t, f, self.c, false), area: if self.area { spline_terms(t, f, self.c, true) } else { None }, slits: t.slits(self.c) };
            self.of.borrow_mut().insert(i, Some(n));
        }
    }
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
        self.volume_noted(&Notes::new(self, false))
    }

    /// `volume_measured` with what is known of the spline faces; what is not there is worked out and kept
    pub(crate) fn volume_noted(&self, notes: &Notes) -> Result<Measured, Refusal> {
        let mut m = Measured { value: 0.0, error: 0.0, closing: 0.0 };
        for (i, f) in self.faces.iter().enumerate() {
            let t = if matches!(f.surface, Surface::Spline(_)) { self.note_kept(notes, i).and_then(|n| n.volume) } else { self.face_terms(f, notes.c, false) }.ok_or(Refusal::Unsupported)?;
            m.value += t.flux / 3.0;
            m.error += t.flux_err / 3.0;
        }
        let (slits, reach) = self.slits_noted(notes);
        m.closing = slits * reach / 3.0;
        settled(m)
    }

    /// `area_measured` so
    pub(crate) fn area_noted(&self, notes: &Notes) -> Result<Measured, Refusal> {
        let mut m = Measured { value: 0.0, error: 0.0, closing: self.slits_noted(notes).0 };
        for (i, f) in self.faces.iter().enumerate() {
            let t = if matches!(f.surface, Surface::Spline(_)) { self.note_kept(notes, i).and_then(|n| n.area) } else { self.face_terms(f, notes.c, true) }.ok_or(Refusal::Unsupported)?;
            m.value += t.area;
            m.error += t.area_err;
        }
        settled(m)
    }

    fn slits_noted(&self, notes: &Notes) -> (f64, f64) {
        let mut out = (0.0, 0.0f64);
        for (i, f) in self.faces.iter().enumerate() {
            if let Surface::Spline(_) = &f.surface {
                if let Some(n) = self.note_kept(notes, i) {
                    out = (out.0 + n.slits.0, out.1.max(n.slits.1));
                }
            } else {
                self.slits_into(f, notes.c, &mut out);
            }
        }
        out
    }

    // the note of a spline face (the first version, which keeps nothing: the reference for `note_kept`)
    #[cfg_attr(not(test), allow(dead_code))]
    fn note(&self, notes: &Notes, i: usize) -> Option<Note> {
        if !notes.of.borrow().contains_key(&i) {
            let f = &self.faces[i];
            let Surface::Spline(s) = &f.surface else { return None };
            match self.trimmed(f, s, num!(length.contact.spline_far)) {
                Ok(t) => notes.take(i, f, &t),
                Err(_) => { notes.of.borrow_mut().insert(i, None); }
            }
        }
        notes.of.borrow().get(&i).copied().flatten()
    }

    // `note` out of what is kept of the face (face_kept.rs): the same numbers, a face that was asked before costs nothing
    fn note_kept(&self, notes: &Notes, i: usize) -> Option<Note> {
        if !notes.of.borrow().contains_key(&i) {
            let f = &self.faces[i];
            let Surface::Spline(s) = &f.surface else { return None };
            let note = self.spline_slits_kept(f, s, notes.c).map(|slits| Note { volume: self.terms_of_spline(f, s, notes.c, false), area: if notes.area { self.terms_of_spline(f, s, notes.c, true) } else { None }, slits });
            notes.of.borrow_mut().insert(i, note);
        }
        notes.of.borrow().get(&i).copied().flatten()
    }

    // `spline_terms` of a face, out of what is kept of it
    fn terms_of_spline(&self, f: &Face, s: &crate::spline_surface::SplineSurface, c: Vec3, area: bool) -> Option<Terms> {
        let [flux, a, flux_err, area_err] = self.spline_terms_kept(f, s, c, area)?;
        let good = flux.is_finite() && a.is_finite() && (!area || a > 0.0);
        good.then_some(Terms { flux, area: a, flux_err, area_err })
    }

    /// the first version of `volume_measured`, which follows the edges of every spline face twice
    #[cfg(test)]
    pub(crate) fn volume_by_faces(&self) -> Result<Measured, Refusal> {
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
        self.area_noted(&Notes::new(self, true))
    }

    /// the first version of `area_measured`
    #[cfg(test)]
    pub(crate) fn area_by_faces(&self) -> Result<Measured, Refusal> {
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
    pub(crate) fn face_flux_at(&self, i: usize, c: Vec3) -> Option<(f64, f64)> {
        self.face_terms(&self.faces[i], c, false).map(|t| (t.flux, t.flux_err))
    }

    /// (flux of the position through the face, area) for any face the measure knows
    pub(crate) fn face_terms_checked(&self, f: &Face) -> Option<(f64, f64)> {
        self.face_terms(f, [0.0; 3], true).map(|t| (t.flux, t.area))
    }

    /// the flux of p - c through the face, and its integration error
    pub(crate) fn face_flux_from(&self, f: &Face, c: Vec3) -> Option<(f64, f64)> {
        self.face_terms(f, c, false).map(|t| (t.flux, t.flux_err))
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

    /// `changed_faces` by their numbers: those of this body, those of `old`
    pub(crate) fn changed_ids(&self, old: &Body) -> [Vec<FaceId>; 2] {
        let same_surface = |a: &Surface, b: &Surface| match (a, b) {
            // (one surface held by both: no need to compare its points)
            (Surface::Spline(s), Surface::Spline(t)) => std::sync::Arc::ptr_eq(s, t) || s == t,
            _ => a == b,
        };
        let still = |a: &[Vec3], b: &[Vec3], v: VertexId| a[v.0 as usize] == b[v.0 as usize];
        let same = |i: usize| {
            let (Some(f), Some(g)) = (self.faces.get(i), old.faces.get(i)) else { return false };
            f.outward == g.outward && f.outer == g.outer && f.inner == g.inner && same_surface(&f.surface, &g.surface)
                && std::iter::once(&f.outer).chain(f.inner.iter()).flatten().all(|&(e, _)| {
                    let ((a, z), k) = (self.edge_ends(e, false), e.0 as usize);
                    self.edges[k] == old.edges[k] && still(&self.vertices, &old.vertices, a) && still(&self.vertices, &old.vertices, z)
                })
        };
        let changed: Vec<usize> = (0..self.faces.len().max(old.faces.len())).filter(|i| !same(*i)).collect();
        [self, old].map(|b| changed.iter().filter(|i| **i < b.faces.len()).map(|i| FaceId(*i as u32)).collect())
    }

    /// `volume_change` when the changed faces are known (`changed_ids`)
    pub(crate) fn volume_change_of(&self, old: &Body, [now, was]: &[Vec<FaceId>; 2], c: Vec3) -> Result<Measured, Refusal> {
        let mut m = Measured { value: 0.0, error: 0.0, closing: 0.0 };
        for (body, ids, sign) in [(self, now, 1.0), (old, was, -1.0)] {
            // (a spline face is followed once for both)
            let notes = Notes { c, area: false, on: true, of: Default::default() };
            let mut slits = (0.0, 0.0f64);
            for id in ids {
                let f = &body.faces[id.0 as usize];
                let spline = matches!(f.surface, Surface::Spline(_));
                let note = if spline { body.note_kept(&notes, id.0 as usize) } else { None };
                let t = if spline { note.and_then(|n| n.volume) } else { body.face_terms(f, c, false) }.ok_or(Refusal::Unsupported)?;
                m.value += sign * t.flux / 3.0;
                m.error += t.flux_err / 3.0;
                match note {
                    Some(n) => slits = (slits.0 + n.slits.0, slits.1.max(n.slits.1)),
                    None => body.slits_into(f, c, &mut slits),
                }
            }
            m.closing += slits.0 * slits.1 / 3.0;
        }
        settled(m)
    }

    // the area of the slits between the faces (first order) and the reach of the body from c
    #[cfg(test)]
    fn slits(&self, c: Vec3) -> (f64, f64) {
        self.slits_of(&self.faces.iter().collect::<Vec<_>>(), c)
    }

    pub(crate) fn slits_of(&self, faces: &[&Face], c: Vec3) -> (f64, f64) {
        let mut out = (0.0, 0.0f64);
        faces.iter().for_each(|f| self.slits_into(f, c, &mut out));
        out
    }

    // those of one face, added to `area` and `reach`
    fn slits_into(&self, f: &Face, c: Vec3, (area, reach): &mut (f64, f64)) {
        let far = |p: Vec3| dot3(sub3(p, c), sub3(p, c)).sqrt();
        if matches!(f.surface, Surface::Screw { .. }) {
            return;
        }
        // a spline face: the distances found when its edges are followed
        if let Surface::Spline(s) = &f.surface {
            let Some((a, r)) = self.spline_slits_kept(f, s, c) else { return };
            *area += a;
            *reach = reach.max(r);
            return;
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
            *reach = ps.iter().map(|p| far(*p)).fold(*reach, f64::max);
            *area += gap * length;
        }
    }

    // `area`: false when only the flux is asked for (then a spline face gives the area 0)
    fn face_terms(&self, f: &Face, c: Vec3, area: bool) -> Option<Terms> {
        if let Surface::Spline(s) = &f.surface {
            return self.terms_of_spline(f, s, c, area);
        }
        // the integration error of the vector area (half of that of p x dp)
        let mut va_err = 0.0;
        for &(e, _) in std::iter::once(&f.outer).chain(f.inner.iter()).flatten() {
            if let Edge::Spline { curve, .. } = &self.edges[e.0 as usize] {
                // a plain spline of degree 12 or less is integrated exactly
                if curve.weights.is_some() || curve.degree > int!(limit.most.measure_face_terms) {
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
            Surface::Screw { .. } if self.screw_part(f).is_some() => {
                let (flux, area) = self.screw_part(f)?;
                Terms { flux: if f.outward { flux } else { -flux }, area, flux_err: num!(relative.result_check.measure_face_terms) * flux.abs(), area_err: num!(relative.result_check.measure_face_terms) * area }
            }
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
                        if off > num!(length.lies_on.sheet_app) * dot3(d, d).sqrt().max(1.0) {
                            // not quite along the axis (within a file's uncertainty): as it runs
                            if off > num!(length.contact.spline_far) {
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
                                num!(relative.result_check.measure_closed_part) * dot3(sub3(self.pos(from), o), sub3(self.pos(from), o)).sqrt(),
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
                if nz.abs() < num!(angle.parallel.solids) * dot3(n, n).sqrt() {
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

#[cfg(test)]
mod kept_note {
    use super::*;

    // `note_kept` against the first version `note`, face by face: with nothing kept, then with everything kept
    #[test]
    fn a_kept_note_is_the_note_of_the_first_version() {
        let section = crate::star(5, 34.0, 28.0, 4.0).expect("section");
        let laws = crate::Vase { height: 60.0, radius: vec![[0.0, 1.0], [30.0, 1.25], [60.0, 0.9]], twist: vec![[0.0, 0.0], [60.0, 40.0]], between: crate::Between::Smooth, wall: Some(crate::VaseWall { thickness: 2.0, floor: 2.0 }), tolerance: crate::GENERAL_TOLERANCE };
        let body = crate::vase(&section, &laws).expect("vase").body;
        let terms = |t: Terms| [t.flux, t.area, t.flux_err, t.area_err].map(f64::to_bits);
        let bits = |n: Option<Note>| n.map(|n| (n.volume.map(terms), n.area.map(terms), [n.slits.0, n.slits.1].map(f64::to_bits)));
        crate::forget_faces();
        for round in ["nothing kept", "all kept"] {
            let (first, kept) = (Notes::new(&body, true), Notes::new(&body, true));
            for i in 0..body.faces.len() {
                assert_eq!(bits(body.note_kept(&kept, i)), bits(body.note(&first, i)), "face {i}, {round}");
            }
        }
    }
}
