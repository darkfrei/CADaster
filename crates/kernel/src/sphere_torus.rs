// spheres and tori (stage 6 of the STEP reader): parameters, distances, and the measures of
// faces on them.
//
// Torus: S(u, v) = o + (R + r cos v) e(u) + r sin v z, e(u) = cos u x + sin u y. With R < r
// only the sheet with R + r cos v > 0 is meant: |v| < v* where cos v* = -R / r (the apple for
// R >= 0; a negative R gives the lemon). The normal is cos v e + sin v z, the area element
// r (R + r cos v) du dv, and (S - o) . n = R cos v + r. So area and flux are integrals of
//   f_A = r (R + r cos v),   f_V = f_A (R cos v + r)
// over the face's region in (u, v), and by Green's theorem - (closed integral of F(v) du) with
//   F_A = r (R v + r sin v),   F_V = r ((R^2 + r^2) sin v + R r sin(2 v) / 4 + 1.5 R r v).
// The parts in sin are periodic and need the loops alone; the parts in v are the area D of the
// region in (u, v). On a ring torus (R >= r) D is known up to a whole torus, 4 pi^2, from the
// loops, and lies between 0 and 4 pi^2: so it is known. On the sheet of an apple or a lemon v
// has no period; a face round a tip closes there (F at the tip times the turn).
//
// Sphere: the area of a region is R^2 times its solid angle, which is the closed integral of
// a.(d x dd) / (1 + a.d) along its loops (d the unit direction from the centre, a any fixed
// direction whose opposite is off the loops), up to the whole sphere, 4 pi: again known,
// because it lies between 0 and 4 pi. Along a circle the integral has a closed form.
//
// The flux of p - c is (o - c).(vector area) plus the flux of p - o.

use crate::geom::{cross3, dot3, sub3};
use crate::model::*;
use crate::spline::integrate;
use std::f64::consts::{PI, TAU};

pub(crate) fn unit(v: Vec3) -> Vec3 {
    let l = dot3(v, v).sqrt();
    [v[0] / l, v[1] / l, v[2] / l]
}

fn len(v: Vec3) -> f64 {
    dot3(v, v).sqrt()
}

pub(crate) fn frame(z: Vec3) -> (Vec3, Vec3) {
    let t = if z[0].abs() < 0.9 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] };
    let x = unit(cross3(t, z));
    (x, cross3(z, x))
}

pub(crate) fn wrap(a: f64) -> f64 {
    a - TAU * (a / TAU).round()
}

/// distance of p from a torus sheet with its sign (outside the tube > 0) and the normal there
pub(crate) fn torus_level(o: Vec3, z: Vec3, major: f64, minor: f64, p: Vec3) -> Option<(f64, Vec3)> {
    let d = sub3(p, o);
    let h = dot3(d, z);
    let w: Vec3 = std::array::from_fn(|i| d[i] - h * z[i]);
    let rho = len(w);
    let q = (rho - major).hypot(h);
    if q == 0.0 {
        return None;
    }
    let e = if rho > 0.0 { std::array::from_fn(|i| w[i] / rho) } else { [0.0; 3] };
    Some((q - minor, std::array::from_fn(|i| ((rho - major) * e[i] + h * z[i]) / q)))
}

/// the largest |v| of a torus sheet that ends in tips; None for a ring torus
pub(crate) fn tip_angle(major: f64, minor: f64) -> Option<f64> {
    (major < minor).then(|| (-major / minor).clamp(-1.0, 1.0).acos())
}

/// an edge as a curve: point and derivative over a rising parameter, walked forward, with the
/// parameters where its pieces join (first and last included)
pub(crate) struct EdgeCurve<'a> {
    pub cuts: Vec<f64>,
    pub at: Box<dyn Fn(f64) -> (Vec3, Vec3) + 'a>,
}

impl EdgeCurve<'_> {
    pub fn ends(&self) -> (Vec3, Vec3) {
        ((self.at)(self.cuts[0]).0, (self.at)(self.cuts[self.cuts.len() - 1]).0)
    }
    /// n + 1 points along each piece
    pub fn samples(&self, n: usize) -> Vec<Vec3> {
        let mut out = vec![(self.at)(self.cuts[0]).0];
        for w in self.cuts.windows(2) {
            out.extend((1..=n).map(|k| (self.at)(w[0] + (w[1] - w[0]) * k as f64 / n as f64).0));
        }
        out
    }
}

// one face's terms: flux of (p - c), area, and their integration errors
pub(crate) type FaceTerms = (f64, f64, f64, f64);

/// what an edge adds on a torus, walked forward: parameters at both ends (the second one
/// carried on from the first without jumps) and the integrals of v du, sin v du, sin 2v du,
/// u dv, with the error of the integration
#[derive(Clone, Copy, Debug)]
struct Run {
    from: [f64; 2],
    to: [f64; 2],
    s: [f64; 4],
    err: f64,
}

/// a loop of a torus face: its turns about the axis and about the tube and its integrals
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct TorusLoop {
    pub turns: [i64; 2],
    s: [f64; 4],
    err: f64,
}

impl TorusLoop {
    // a short straight step in (u, v)
    fn join(&mut self, a: [f64; 2], b: [f64; 2]) {
        let (du, dv, m) = (b[0] - a[0], b[1] - a[1], [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0]);
        for (s, x) in self.s.iter_mut().zip([m[1] * du, m[1].sin() * du, (2.0 * m[1]).sin() * du, m[0] * dv]) {
            *s += x;
        }
    }
}

struct Ring {
    o: Vec3,
    x: Vec3,
    y: Vec3,
    z: Vec3,
    major: f64,
    minor: f64,
}

impl Ring {
    fn of(o: Vec3, axis: Vec3, major: f64, minor: f64) -> Ring {
        let z = unit(axis);
        let (x, y) = frame(z);
        Ring { o, x, y, z, major, minor }
    }
    fn param(&self, p: Vec3) -> [f64; 2] {
        let d = sub3(p, self.o);
        let (a, b, h) = (dot3(d, self.x), dot3(d, self.y), dot3(d, self.z));
        [b.atan2(a), h.atan2(a.hypot(b) - self.major)]
    }
    fn at_tip(&self, p: Vec3) -> bool {
        let d = sub3(p, self.o);
        tip_angle(self.major, self.minor).is_some() && dot3(d, self.x).hypot(dot3(d, self.y)) <= num!(length.lies_on.model) * self.minor
    }
}

impl Body {
    /// the edge as a curve with derivative (None for a helix)
    pub(crate) fn edge_curve(&self, e: EdgeId) -> Option<EdgeCurve<'_>> {
        let round = |c: Vec3, u: Vec3, w: Vec3, t0: f64, sweep: f64| -> EdgeCurve<'_> {
            let n = ((sweep / (PI / 2.0)).ceil() as usize).max(1);
            EdgeCurve {
                cuts: (0..=n).map(|k| t0 + sweep * k as f64 / n as f64).collect(),
                at: Box::new(move |t| {
                    let (s, k) = t.sin_cos();
                    (std::array::from_fn(|i| c[i] + u[i] * k + w[i] * s), std::array::from_fn(|i| w[i] * k - u[i] * s))
                }),
            }
        };
        Some(match &self.edges[e.0 as usize] {
            Edge::Line { from, to } => {
                let (a, b) = (self.pos(*from), self.pos(*to));
                let d = sub3(b, a);
                EdgeCurve { cuts: vec![0.0, 1.0], at: Box::new(move |t| (std::array::from_fn(|i| a[i] + t * d[i]), d)) }
            }
            Edge::Circle { center, axis, vertex, .. } => {
                let u = sub3(self.pos(*vertex), *center);
                round(*center, u, cross3(*axis, u), 0.0, TAU)
            }
            Edge::Arc { from, center, axis, .. } => {
                let u = sub3(self.pos(*from), *center);
                round(*center, u, cross3(*axis, u), 0.0, self.arc_sweep(e))
            }
            Edge::Ellipse { center, major, minor, vertex } => {
                let d = sub3(self.pos(*vertex), *center);
                let t = (dot3(d, *minor) / dot3(*minor, *minor)).atan2(dot3(d, *major) / dot3(*major, *major));
                round(*center, *major, *minor, t, TAU)
            }
            Edge::EllipseArc { center, major, minor, .. } => {
                let (t0, sweep) = self.ellipse_arc_range(e)?;
                round(*center, *major, *minor, t0, sweep)
            }
            Edge::Hyperbola { center, axis, refdir, a, b, .. } => {
                let (t0, t1) = self.hyperbola_params(e);
                let (c, x, y, a, b) = (*center, *refdir, cross3(*axis, *refdir), *a, *b);
                EdgeCurve {
                    cuts: vec![t0, t1],
                    at: Box::new(move |t| {
                        let (s, k) = (t.sinh(), t.cosh());
                        (std::array::from_fn(|i| c[i] + a * k * x[i] + b * s * y[i]), std::array::from_fn(|i| a * s * x[i] + b * k * y[i]))
                    }),
                }
            }
            Edge::Parabola { apex, axis, refdir, focal, .. } => {
                let (t0, t1) = self.parabola_params(e);
                let (c, x, y, f) = (*apex, *refdir, cross3(*axis, *refdir), *focal);
                EdgeCurve {
                    cuts: vec![t0, t1],
                    at: Box::new(move |t| {
                        (std::array::from_fn(|i| c[i] + f * t * t * x[i] + 2.0 * f * t * y[i]), std::array::from_fn(|i| 2.0 * f * (t * x[i] + y[i])))
                    }),
                }
            }
            Edge::Spline { curve, range, .. } => {
                // against the curve: the parameter with its sign turned
                let k = if range[1] > range[0] { 1.0 } else { -1.0 };
                let cuts = curve.steps(range[0], range[1], 1).iter().map(|t| k * t).collect();
                let at = curve.ready();
                EdgeCurve {
                    cuts,
                    at: Box::new(move |t| {
                        let (p, d) = at(k * t);
                        (p, [k * d[0], k * d[1], k * d[2]])
                    }),
                }
            }
            Edge::Helix { .. } => return None,
        })
    }

    /// does the face use nothing but seams (every edge once each way): the whole surface
    pub(crate) fn only_seams(&self, f: &Face) -> bool {
        let mut uses: std::collections::HashMap<u32, [u32; 2]> = std::collections::HashMap::new();
        for &(e, r) in std::iter::once(&f.outer).chain(f.inner.iter()).flatten() {
            uses.entry(e.0).or_insert([0, 0])[r as usize] += 1;
        }
        !uses.is_empty() && uses.values().all(|u| *u == [1, 1])
    }

    /// does the face use an edge twice
    pub(crate) fn has_seam(&self, f: &Face) -> bool {
        let mut es: Vec<u32> = std::iter::once(&f.outer).chain(f.inner.iter()).flatten().map(|x| x.0 .0).collect();
        let n = es.len();
        es.sort_unstable();
        es.dedup();
        es.len() != n
    }

    // the sum over the joints of the loops of the jump from the end of one edge to the start of
    // the next, and the length of the loops: how sharp the loops are
    fn loose(&self, f: &Face) -> Option<f64> {
        let (mut jump, mut length) = (0.0f64, 0.0);
        for l in std::iter::once(&f.outer).chain(f.inner.iter()) {
            let mut ends = Vec::new();
            for &(e, r) in l {
                let c = self.edge_curve(e)?;
                let (a, b) = c.ends();
                ends.push(if r { (b, a) } else { (a, b) });
                length += c.samples(4).windows(2).map(|w| len(sub3(w[1], w[0]))).sum::<f64>();
            }
            for k in 0..ends.len() {
                jump = jump.max(len(sub3(ends[(k + 1) % ends.len()].0, ends[k].1)));
            }
        }
        Some(jump * length)
    }

    /// flux of (p - c), area and their errors for a face on a sphere or a torus; None when its
    /// loops do not bound a region there, or bound one so thin that it cannot be told from
    /// everything but it. `va_err`: the error of the face's vector area.
    pub(crate) fn curved_terms(&self, f: &Face, c: Vec3, va_err: f64) -> Option<FaceTerms> {
        let side = if f.outward { 1.0 } else { -1.0 };
        let (o, area, flux, area_err, flux_err) = self.curved_region(f, false)?;
        let d = sub3(o, c);
        Some((dot3(d, self.face_vector_area(f)) + side * flux, area, flux_err + len(d) * va_err, area_err))
    }

    /// the flux of p - (centre) through the region a face takes of its sphere or torus, with the
    /// side of the body, and its error. `joints`: the loops are closed by a straight piece where
    /// one edge ends beside the start of the next
    pub(crate) fn curved_flux(&self, f: &Face, joints: bool) -> Option<(f64, f64)> {
        let (_, _, flux, _, err) = self.curved_region(f, joints)?;
        Some((if f.outward { flux } else { -flux }, err))
    }

    // centre, area, flux of p - centre, errors of both
    fn curved_region(&self, f: &Face, joints: bool) -> Option<(Vec3, f64, f64, f64, f64)> {
        Some(match &f.surface {
            Surface::Sphere { origin, radius, .. } => {
                let (w, err) = self.solid_angle(f, *origin, *radius, joints)?;
                let a = radius * radius * w;
                (*origin, a, radius * a, radius * radius * err, radius.powi(3) * err)
            }
            Surface::Torus { origin, axis, major, minor } => {
                let (a, v, ea, ev) = self.torus_integrals(f, &Ring::of(*origin, *axis, *major, *minor), joints)?;
                (*origin, a, v, ea, ev)
            }
            _ => return None,
        })
    }

    // the solid angle of a sphere face seen from the centre, in (0, 4 pi], with its error
    fn solid_angle(&self, f: &Face, o: Vec3, r: f64, joints: bool) -> Option<(f64, f64)> {
        if self.only_seams(f) {
            return Some((4.0 * PI, 0.0));
        }
        let loops = || std::iter::once(&f.outer).chain(f.inner.iter()).flatten();
        // the direction q farthest from the loops (and from the circles that carry them)
        let mut dirs: Vec<Vec3> = Vec::new();
        let mut rings: Vec<(Vec3, f64)> = Vec::new();
        for &(e, _) in loops() {
            dirs.extend(self.edge_curve(e)?.samples(8).iter().map(|p| unit(sub3(*p, o))));
            if let Edge::Circle { center, axis, .. } | Edge::Arc { center, axis, .. } = &self.edges[e.0 as usize] {
                rings.push((*axis, dot3(sub3(*center, o), *axis) / r));
            }
        }
        let room = |q: Vec3| -> f64 {
            let near = dirs.iter().map(|d| len(sub3(*d, q))).fold(2.0, f64::min);
            // the distance from a carrying circle counts less: it only costs digits
            rings.iter().map(|(k, h)| 4.0 * (dot3(*k, q) - h).abs()).fold(near, f64::min)
        };
        let q = spread(300).into_iter().max_by(|a, b| room(*a).total_cmp(&room(*b)))?;
        let a = [-q[0], -q[1], -q[2]];
        let (mut sum, mut err) = (0.0, 0.0);
        for &(e, rev) in loops() {
            let (s, e1) = match &self.edges[e.0 as usize] {
                // a circle on the sphere: closed form. h: its height along its own axis k, over
                // the radius; the direction is h k + the circle, s = |a.k + h|
                Edge::Circle { center, axis: k, vertex: from, .. } | Edge::Arc { center, axis: k, from, .. } => {
                    let sweep = if let Edge::Circle { .. } = &self.edges[e.0 as usize] { TAU } else { self.arc_sweep(e) };
                    let v = sub3(*center, o);
                    let size = (dot3(v, v) + dot3(sub3(self.pos(*from), *center), sub3(self.pos(*from), *center))).sqrt();
                    let h = dot3(v, *k) / size;
                    let ck = dot3(a, *k);
                    let g = ck + h;
                    if g == 0.0 {
                        return None;
                    }
                    let u = sub3(self.pos(*from), *center);
                    let w = cross3(*k, u);
                    let (d0, d1, d2) = (1.0 + h * ck, dot3(a, u) / size, dot3(a, w) / size);
                    let b = d1.hypot(d2) / (d0 + g.abs());
                    let t0 = d2.atan2(d1);
                    let turn = |t: f64| t - 2.0 * (b * t.sin()).atan2(1.0 + b * t.cos());
                    (-h * sweep + g.signum() * (turn(sweep - t0) - turn(-t0)), 0.0)
                }
                _ => {
                    let c = self.edge_curve(e)?;
                    let ([s], e1) = integrate(&c.cuts, &c.at, &|p, dp| {
                        let v = sub3(p, o);
                        let l = len(v);
                        [dot3(a, cross3(v, dp)) / (l * (l + dot3(a, v)))]
                    }, num!(iterate.integral.solids_solid_angle));
                    (s, e1)
                }
            };
            sum += if rev { -s } else { s };
            err += e1;
        }
        if joints {
            for l in std::iter::once(&f.outer).chain(f.inner.iter()) {
                let ends: Vec<(Vec3, Vec3)> = l
                    .iter()
                    .map(|&(e, r)| self.edge_curve(e).map(|c| c.ends()).map(|(x, y)| if r { (y, x) } else { (x, y) }))
                    .collect::<Option<_>>()?;
                for k in 0..ends.len() {
                    let (x, y) = (unit(sub3(ends[k].1, o)), unit(sub3(ends[(k + 1) % ends.len()].0, o)));
                    sum += dot3(a, cross3(x, y)) / (1.0 + dot3(a, x));
                }
            }
        }
        if !f.outward {
            sum = -sum;
        }
        whole(sum, 4.0 * PI, self.loose(f)? / (r * r)).map(|w| (w, err))
    }

    // an edge's part of the integrals on a torus
    fn torus_run(&self, e: EdgeId, g: &Ring) -> Option<Run> {
        let c = self.edge_curve(e)?;
        let (p0, p1) = c.ends();
        let from = g.param(p0);
        if let Edge::Circle { center, axis, radius, .. } | Edge::Arc { center, axis, radius, .. } = &self.edges[e.0 as usize] {
            let sweep = if let Edge::Circle { .. } = &self.edges[e.0 as usize] { TAU } else { self.arc_sweep(e) };
            let small = num!(relative.factor_on_tolerance.solids_torus_run) * g.minor;
            let d = sub3(*center, g.o);
            let h = dot3(d, g.z);
            let off: Vec3 = std::array::from_fn(|i| d[i] - h * g.z[i]);
            // round the axis
            if len(off) <= small && len(cross3(*axis, g.z)) * radius <= small {
                let du = sweep * dot3(*axis, g.z).signum();
                let v = h.atan2(radius - g.major);
                let (s, s2) = (v.sin(), (2.0 * v).sin());
                return Some(Run { from: [from[0], v], to: [from[0] + du, v], s: [v * du, s * du, s2 * du, 0.0], err: 0.0 });
            }
            // round the tube: the direction e of its middle point from the axis
            let mid = sub3((c.at)((c.cuts[0] + c.cuts[c.cuts.len() - 1]) / 2.0).0, g.o);
            let mh = dot3(mid, g.z);
            let e1 = unit(std::array::from_fn(|i| mid[i] - mh * g.z[i]));
            let want: Vec3 = std::array::from_fn(|i| g.major * e1[i]);
            if len(sub3(d, want)) <= small && dot3(*axis, g.z).abs() + dot3(*axis, e1).abs() <= num!(relative.factor_on_tolerance.solids_torus_run) && (radius - g.minor).abs() <= small {
                let dv = sweep * dot3(*axis, cross3(e1, g.z)).signum();
                let u = dot3(e1, g.y).atan2(dot3(e1, g.x));
                return Some(Run { from: [u, from[1]], to: [u, from[1] + dv], s: [0.0, 0.0, 0.0, u * dv], err: 0.0 });
            }
        }
        // any other curve on the torus: numerically, in pieces along which u and v stay near
        // their values at the piece's start
        if g.at_tip(p0) || g.at_tip(p1) {
            return None;
        }
        let mut run = Run { from, to: from, s: [0.0; 4], err: 0.0 };
        let mut todo: Vec<(f64, f64, u32)> = c.cuts.windows(2).rev().map(|w| (w[0], w[1], 0)).collect();
        while let Some((a, b, depth)) = todo.pop() {
            let near = |p: Vec3, base: [f64; 2]| -> [f64; 2] {
                let q = g.param(p);
                [base[0] + wrap(q[0] - base[0]), base[1] + wrap(q[1] - base[1])]
            };
            let base = run.to;
            let mut wide = 0.0f64;
            let mut q = base;
            for k in 1..=8 {
                let n = near((c.at)(a + (b - a) * k as f64 / 8.0).0, q);
                q = n;
                wide = wide.max((q[0] - base[0]).abs()).max((q[1] - base[1]).abs());
            }
            if wide > num!(angle.limit.solids_ordered) {
                if depth > int!(limit.most.solids_torus_run) {
                    return None;
                }
                let m = (a + b) / 2.0;
                todo.push((m, b, depth + 1));
                todo.push((a, m, depth + 1));
                continue;
            }
            let (s, err) = integrate(&[a, b], &c.at, &|p, dp| {
                let d = sub3(p, g.o);
                let h = dot3(d, g.z);
                let w: Vec3 = std::array::from_fn(|i| d[i] - h * g.z[i]);
                let rho = len(w);
                let du = dot3(cross3(w, dp), g.z) / (rho * rho);
                let (dr, dh, q) = (dot3(w, dp) / rho, dot3(dp, g.z), rho - g.major);
                let dv = (q * dh - h * dr) / (q * q + h * h);
                let [u, v] = near(p, base);
                [v * du, v.sin() * du, (2.0 * v).sin() * du, u * dv]
            }, num!(iterate.integral.solids_torus_run));
            for i in 0..4 {
                run.s[i] += s[i];
            }
            run.err += err;
            run.to = q;
        }
        Some(run)
    }

    fn torus_loop(&self, l: &Loop, g: &Ring, outward: bool, joints: bool) -> Option<TorusLoop> {
        let mut out = TorusLoop::default();
        let runs: Vec<Run> = l
            .iter()
            .map(|&(e, rev)| {
                self.torus_run(e, g).map(|r| if rev { Run { from: r.to, to: r.from, s: r.s.map(|x| -x), err: r.err } } else { r })
            })
            .collect::<Option<_>>()?;
        let tips = tip_angle(g.major, g.minor);
        let mut at = runs[0].from;
        let start = at;
        for k in 0..runs.len() {
            let r = &runs[k];
            // whole turns that bring the start of this edge to the end of the one before
            let t = [((at[0] - r.from[0]) / TAU).round() * TAU, ((at[1] - r.from[1]) / TAU).round() * TAU];
            let (du, dv) = (r.to[0] - r.from[0], r.to[1] - r.from[1]);
            if joints && k > 0 {
                out.join(at, [r.from[0] + t[0], r.from[1] + t[1]]);
            }
            out.s[0] += r.s[0] + t[1] * du;
            out.s[1] += r.s[1];
            out.s[2] += r.s[2];
            out.s[3] += r.s[3] + t[0] * dv;
            out.err += r.err;
            at = [r.to[0] + t[0], r.to[1] + t[1]];
            // a tip between this edge and the next: the angle turns there without a way. The
            // region lies to the left, so it turns against u at the upper tip (seen from
            // outside the tube) and with u at the lower one
            let (e, rev) = l[k];
            if g.at_tip(self.pos(self.edge_ends(e, rev).1)) {
                let v = tips?;
                let top = r.to[1] > 0.0;
                let next = runs[(k + 1) % runs.len()].from[0];
                let back = top == outward;
                let mut du = (next - at[0]).rem_euclid(TAU);
                if back {
                    du = -(at[0] - next).rem_euclid(TAU);
                }
                if wrap(du).abs() < num!(angle.full_turn.solids) {
                    du = 0.0;
                }
                let v = if top { v } else { -v };
                out.s[0] += v * du;
                out.s[1] += v.sin() * du;
                out.s[2] += (2.0 * v).sin() * du;
                at = [at[0] + du, v];
            }
        }
        for i in 0..2 {
            let t = (at[i] - start[i]) / TAU;
            if (t - t.round()).abs() > num!(param.inside.solids_torus_loop) {
                return None;
            }
            out.turns[i] = t.round() as i64;
        }
        if joints {
            out.join(at, [start[0] + TAU * out.turns[0] as f64, start[1] + TAU * out.turns[1] as f64]);
        }
        Some(out)
    }

    /// the turns of a loop about the axis and about the tube of a torus
    pub(crate) fn torus_turns(&self, l: &Loop, s: &Surface) -> Option<[i64; 2]> {
        let Surface::Torus { origin, axis, major, minor } = s else { return None };
        self.torus_loop(l, &Ring::of(*origin, *axis, *major, *minor), true, false).map(|t| t.turns)
    }

    // the integrals of f_A and f_V over the face, and their errors
    fn torus_integrals(&self, f: &Face, g: &Ring, joints: bool) -> Option<(f64, f64, f64, f64)> {
        let (big, r) = (g.major, g.minor);
        let side = if f.outward { 1.0 } else { -1.0 };
        let loops: Vec<TorusLoop> =
            std::iter::once(&f.outer).chain(f.inner.iter()).map(|l| self.torus_loop(l, g, f.outward, joints)).collect::<Option<_>>()?;
        let sum = |i: usize| side * loops.iter().map(|l| l.s[i]).sum::<f64>();
        let err: f64 = loops.iter().map(|l| l.err).sum();
        // from the area d of the region in (u, v) and the integrals of sin v du, sin 2v du
        let terms = |d: f64, s1: f64, s2: f64| -> (f64, f64) {
            (r * (big * d - r * s1), r * (1.5 * big * r * d - (big * big + r * r) * s1 - big * r / 4.0 * s2))
        };
        let (ea, ev) = (r * (big.abs() + r) * err, r * (big.abs() + r) * (big.abs() + r) * 2.0 * err);
        let (a, v) = match tip_angle(big, r) {
            None => {
                let wound: Vec<[i64; 2]> = loops.iter().map(|l| [side as i64 * l.turns[0], side as i64 * l.turns[1]]).filter(|t| *t != [0, 0]).collect();
                let d = match wound.as_slice() {
                    [] => -sum(0),
                    [[a, 0], [b, 0]] if a + b == 0 && a.abs() == 1 => -sum(0),
                    [[0, a], [0, b]] if a + b == 0 && a.abs() == 1 => sum(3),
                    _ => return None,
                };
                let all = TAU * TAU;
                let d = if self.has_seam(f) {
                    // one cut-open region: its area as it is
                    if !(d > 0.0 && d <= all * (1.0 + num!(relative.result_check.solids_tip_near))) {
                        return None;
                    }
                    d
                } else {
                    whole(d, all, self.loose(f)? / (r * big))?
                };
                terms(d, sum(1), sum(2))
            }
            Some(t) => {
                // half of the whole sheet: the turn at one tip
                let half = |k: f64| terms(TAU * k * t, -TAU * k * t.sin(), -TAU * k * (2.0 * t).sin());
                let (a1, v1) = half(1.0);
                if self.only_seams(f) {
                    (2.0 * a1, 2.0 * v1)
                } else {
                    let (mut a, mut v) = terms(-sum(0), sum(1), sum(2));
                    let w: i64 = loops.iter().map(|l| l.turns[0]).sum();
                    if loops.iter().any(|l| l.turns[1] != 0) || w.abs() > 1 {
                        return None;
                    }
                    if w != 0 {
                        a += a1;
                        v += v1;
                    } else {
                        let b = whole(a, 2.0 * a1, self.loose(f)?)?;
                        if b != a {
                            v += 2.0 * v1;
                            a = b;
                        }
                    }
                    if !(a > 0.0 && a < num!(relative.result_check.solids_torus_integrals) * a1) {
                        return None;
                    }
                    (a, v)
                }
            }
        };
        Some((a, v, ea, ev))
    }
}

// a number known up to multiples of `all`, brought between 0 and `all`; None when it is so near
// to one of them (`loose`: how far the loops are from sharp) that nothing tells which it is
fn whole(x: f64, all: f64, loose: f64) -> Option<f64> {
    let y = x.rem_euclid(all);
    let edge = num!(relative.factor_on_tolerance.solids_whole) * all + loose;
    if !(y > edge && y < all - edge) {
        return None;
    }
    // the value itself when nothing was added (no digits lost)
    Some(if x > 0.0 && x < all { x } else { y })
}

/// n directions spread evenly over the sphere (golden-angle spiral)
pub(crate) fn spread(n: usize) -> Vec<Vec3> {
    let g = PI * (3.0 - 5f64.sqrt());
    (0..n)
        .map(|k| {
            let z = 1.0 - (2 * k + 1) as f64 / n as f64;
            let (s, c) = (g * k as f64).sin_cos();
            let r = (1.0 - z * z).sqrt();
            [r * c, r * s, z]
        })
        .collect()
}
