// the volume of a body closed to the last gap (decision after stage 6 of the STEP reader).
//
// The edges and vertices of a read body lie off its surfaces by up to the file's uncertainty. The
// measure of measure_checked.rs takes the faces as given and leaves the slits between them open.
// Here every face is a piece of its surface, bounded by the feet q(t) of its edges p(t), plus the
// narrow strip from q to p. Two faces of an edge then end on the same curve and the body is
// closed. Where one edge ends beside the start of the next, a straight piece joins them.
//
// With p = q + e n (e the signed distance, n the normal at the foot) the strip's flux of x - o is
//   - integral of (q - o) . (e p' x n - e^2 / 2 n' x n) dt,
// and the flux of x - c through the whole patch is (o - c) . (vector area of the loop p) plus the
// flux of x - o, which on the surface itself is 0 for a plane and for a cone (o its tip), r^2 times
// the integral of -h dt for a cylinder, and as in sphere_torus.rs for spheres and tori.

use crate::geom::{cross3, dot3, sub3};
use crate::model::*;
use crate::refusal::Refusal;
use crate::spline::{integrate, level};

/// the volume of a body whose slits are closed by strips
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ClosedVolume {
    pub value: f64,
    /// error estimate of the integration, and what the joints of the edges leave open
    pub error: f64,
    /// area of the strips that were added (mm^2) and the width of the widest one (mm)
    pub strip_area: f64,
    pub strip_width: f64,
}

pub(crate) fn len(v: Vec3) -> f64 {
    dot3(v, v).sqrt()
}

// what a face adds: flux, its error, strip area, strip width
type Part = (f64, f64, f64, f64);

impl Body {
    /// the volume with the slits between the faces closed: each edge is joined to the surfaces of
    /// both its faces by narrow strips, so faces and strips bound one closed body. `volume_measured` leaves the slits out; the two differ by
    /// about its `closing` at most. (A mesh closes them a third way: its last triangles slope from
    /// the edge to the surface.) Refused as `volume_measured`: read `error`.
    pub fn volume_closed(&self) -> Result<ClosedVolume, Refusal> {
        let c = self.middle();
        let mut out = ClosedVolume { value: 0.0, error: 0.0, strip_area: 0.0, strip_width: 0.0 };
        for f in &self.faces {
            let (v, e, a, w) = self.closed_part(f, c).ok_or(Refusal::Unsupported)?;
            out.value += v / 3.0;
            out.error += e / 3.0;
            out.strip_area += a;
            out.strip_width = out.strip_width.max(w);
        }
        if out.value.is_finite() && out.error.is_finite() {
            Ok(out)
        } else {
            Err(Refusal::Unsupported)
        }
    }

    /// as `volume_change`, with the slits closed: the change and its error
    pub(crate) fn closed_change(&self, old: &Body, c: Vec3) -> Result<(f64, f64), Refusal> {
        let [new_faces, old_faces] = self.changed_faces(old);
        let (mut value, mut error) = (0.0, 0.0);
        for (body, part, sign) in [(self, new_faces, 1.0), (old, old_faces, -1.0)] {
            for f in part {
                let (v, e, ..) = body.closed_part(f, c).ok_or(Refusal::Unsupported)?;
                value += sign * v / 3.0;
                error += e / 3.0;
            }
        }
        if value.is_finite() && error.is_finite() {
            Ok((value, error))
        } else {
            Err(Refusal::Unsupported)
        }
    }

    /// `closed_change` when the changed faces are known (`changed_ids`)
    pub(crate) fn closed_change_of(&self, old: &Body, [now, was]: &[Vec<FaceId>; 2], c: Vec3) -> Result<(f64, f64), Refusal> {
        let (mut value, mut error) = (0.0, 0.0);
        for (body, ids, sign) in [(self, now, 1.0), (old, was, -1.0)] {
            for f in ids {
                let (v, e, ..) = body.closed_part(&body.faces[f.0 as usize], c).ok_or(Refusal::Unsupported)?;
                value += sign * v / 3.0;
                error += e / 3.0;
            }
        }
        if value.is_finite() && error.is_finite() { Ok((value, error)) } else { Err(Refusal::Unsupported) }
    }

    fn closed_part(&self, f: &Face, c: Vec3) -> Option<Part> {
        let (o, mut flux, mut err) = match &f.surface {
            Surface::Plane { origin, .. } | Surface::Cylinder { origin, .. } => (*origin, 0.0, 0.0),
            Surface::Cone { origin, axis, radius, half_angle } => (crate::measure::cone_apex(*origin, *axis, *radius, *half_angle), 0.0, 0.0),
            Surface::Sphere { origin, .. } | Surface::Torus { origin, .. } => {
                let (v, e) = self.curved_flux(f, true)?;
                (*origin, v, e)
            }
            Surface::Spline(s) => {
                let t = self.trimmed_kept(f, s, num!(length.contact.spline_far)).ok()?;
                let (m, (v, e, a, w)) = (t.terms(c, f.outward, false), t.strips(c));
                return Some((m.flux + v, m.flux_err + e, a, w));
            }
            // measured from the origin, which `middle` gives for such bodies
            Surface::Screw { .. } => return self.face_terms_checked(f).map(|t| (t.0, 0.0, 0.0, 0.0)),
        };
        let wall = if let Surface::Cylinder { axis, radius, .. } = &f.surface { Some((*axis, radius * radius)) } else { None };
        let d = sub3(o, c);
        let (mut va, mut area, mut width) = ([0.0; 3], 0.0, 0.0f64);
        for l in std::iter::once(&f.outer).chain(f.inner.iter()) {
            let mut ends: Vec<(Vec3, Vec3)> = Vec::with_capacity(l.len());
            let base = self.pos(self.edge_ends(l.first()?.0, false).0);
            for &(e, rev) in l {
                let k = self.edge_curve(e)?;
                let (a, b) = k.ends();
                let far = a.iter().chain(&b).chain(&o).fold(0.0f64, |m, x| m.max(x.abs()));
                let long = k.samples(4).windows(2).map(|w| len(sub3(w[1], w[0]))).sum::<f64>();
                let (v, e1) = integrate(&k.cuts, &k.at, &|p, dp| cross3(sub3(p, base), dp), num!(relative.result_check.measure_closed_part) * far * long);
                let (s, e2) = integrate(
                    &k.cuts,
                    &k.at,
                    &|p, dp| {
                        let q = sub3(p, o);
                        let turn = wall.map_or(0.0, |(z, r2)| {
                            let h = dot3(q, z);
                            let v: Vec3 = std::array::from_fn(|i| q[i] - h * z[i]);
                            -h * r2 * dot3(cross3(v, dp), z) / dot3(v, v)
                        });
                        let Some((gap, n)) = level(&f.surface, p) else { return [turn] };
                        let foot: Vec3 = std::array::from_fn(|i| q[i] - gap * n[i]);
                        // the change of the normal along the edge: only its square with the gap counts
                        let speed = len(dp);
                        let mut bend = 0.0;
                        if gap.abs() > num!(length.zero_edge.solids) && speed > 0.0 {
                            let h = num!(param.difference_step.measure_closed_part) / speed;
                            let at = |k: f64| level(&f.surface, std::array::from_fn(|i| p[i] + k * h * dp[i])).map(|x| x.1);
                            if let (Some(a), Some(b)) = (at(-1.0), at(1.0)) {
                                let dn: Vec3 = std::array::from_fn(|i| (b[i] - a[i]) / (2.0 * h));
                                bend = gap * gap / 2.0 * dot3(foot, cross3(dn, n));
                            }
                        }
                        [turn - gap * dot3(foot, cross3(dp, n)) + bend]
                    },
                    num!(relative.result_check.measure_closed_part) * far * far * long,
                );
                let sign = if rev { -1.0 } else { 1.0 };
                for i in 0..3 {
                    va[i] += sign * v[i] / 2.0;
                }
                flux += sign * s[0];
                err += e2 + e1 * len(d) / 2.0;
                let gaps: Vec<f64> = k.samples(8).iter().map(|p| level(&f.surface, *p).map_or(0.0, |x| x.0.abs())).collect();
                area += long * gaps.iter().sum::<f64>() / gaps.len() as f64;
                width = gaps.into_iter().fold(width, f64::max);
                ends.push(if rev { (b, a) } else { (a, b) });
            }
            // the straight pieces from the end of an edge to the start of the next
            for k in 0..ends.len() {
                let (b, a) = (ends[k].1, ends[(k + 1) % ends.len()].0);
                let jump = len(sub3(a, b));
                if jump == 0.0 {
                    continue;
                }
                let x = cross3(sub3(b, base), sub3(a, base));
                for i in 0..3 {
                    va[i] += x[i] / 2.0;
                }
                if let Some((z, r2)) = wall {
                    let split = |p: Vec3| {
                        let q = sub3(p, o);
                        let h = dot3(q, z);
                        (h, std::array::from_fn::<f64, 3, _>(|i| q[i] - h * z[i]))
                    };
                    let ((h0, v0), (h1, v1)) = (split(b), split(a));
                    flux -= (h0 + h1) / 2.0 * r2 * dot3(cross3(v0, v1), z).atan2(dot3(v0, v1));
                }
                // its own strip is as narrow as it is short
                err += jump * (jump + width) * (len(sub3(a, o)) + len(d));
            }
        }
        flux += dot3(d, va);
        flux.is_finite().then_some((flux, err, area, width))
    }

    /// the edges that one face uses twice (indices into `edges` and `Mesh::edges`): the seams of a
    /// whole ball, apple, lemon or ring and any other seam that a face kept. They are lines of the
    /// model, not of the shape; a picture may leave them out.
    pub fn seam_edges(&self) -> Vec<usize> {
        let mut last = vec![usize::MAX; self.edges.len()];
        let mut out = Vec::new();
        for (i, f) in self.faces.iter().enumerate() {
            for &(e, _) in std::iter::once(&f.outer).chain(f.inner.iter()).flatten() {
                let e = e.0 as usize;
                if last.get(e) == Some(&i) {
                    out.push(e);
                } else if e < last.len() {
                    last[e] = i;
                }
            }
        }
        out.sort_unstable();
        out
    }
}
