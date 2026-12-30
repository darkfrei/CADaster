// deleting faces, second part (defeature.rs): the curves along which the faces round a gap grow. A `Way` is the curve in which two surfaces
// meet, seen from one of its points, as far as it can matter here; it tells where it goes through a third surface.

use crate::boolean_any_trim::{edge_for, follow, meet, piece_of, Cut, Node, Skin};
use crate::boolean_pool::{add3, len3, scale3, unit3};
use crate::boolean_touch::known_more;
use crate::geom::{cross3, dot3, sub3};
use crate::local::Stop;
use crate::model::*;
use crate::spline::level;
use std::f64::consts::TAU;
use crate::space;

/// nearer than this is the same place (mm)
#[allow(dead_code)] pub(crate) const SPOT: f64 = crate::numbers::DEFAULT.length.same_point.defeature_spot;

#[derive(Clone, Debug)]
enum Form {
    Line { d: Vec3 },
    /// c + u cos + w sin (`hyper`: cosh and sinh)
    Round { c: Vec3, u: Vec3, w: Vec3, t0: f64, hyper: bool },
    /// c + f t t u + 2 f t w
    Parabola { c: Vec3, u: Vec3, w: Vec3, f: f64, t0: f64 },
    /// followed by steps: the points with their lengths, and the two surfaces
    Free { p: Vec<Vec3>, s: Vec<f64>, on: Box<[Surface; 2]> },
}

/// a curve from `start` on, t growing outwards; below 0 it goes back over what there was
#[derive(Clone, Debug)]
pub(crate) struct Way {
    form: Form,
    /// which way the parameter of the form runs
    sign: f64,
    pub start: Vec3,
    /// how far it is looked along: back (0 or less) and on
    pub range: [f64; 2],
    /// a whole turn, for closed curves
    pub turn: Option<f64>,
    /// the exact edge kind, running outwards, where there is one
    pub exact: Option<Edge>,
}

impl Way {
    fn of_edge(e: &Edge, start: Vec3, d: Vec3, long: f64) -> Option<Way> {
        let conic = |c: Vec3, u: Vec3, w: Vec3| -> (Form, bool) {
            let r = sub3(start, c);
            let t0 = (dot3(r, w) / dot3(w, w)).atan2(dot3(r, u) / dot3(u, u));
            (Form::Round { c, u, w, t0, hyper: false }, true)
        };
        let (form, closed) = match e {
            Edge::Line { .. } => (Form::Line { d: unit3(d)? }, false),
            Edge::Circle { center, axis, .. } | Edge::Arc { center, axis, .. } => {
                let u = sub3(start, *center);
                conic(*center, u, cross3(*axis, u))
            }
            Edge::Ellipse { center, major, minor, .. } | Edge::EllipseArc { center, major, minor, .. } => conic(*center, *major, *minor),
            Edge::Hyperbola { center, axis, refdir, a, b, .. } => {
                let w = cross3(*axis, *refdir);
                let t0 = (dot3(sub3(start, *center), w) / b).asinh();
                (Form::Round { c: *center, u: scale3(*refdir, *a), w: scale3(w, *b), t0, hyper: true }, false)
            }
            Edge::Parabola { apex, axis, refdir, focal, .. } => {
                let w = cross3(*axis, *refdir);
                (Form::Parabola { c: *apex, u: *refdir, w, f: *focal, t0: dot3(sub3(start, *apex), w) / (2.0 * focal) }, false)
            }
            _ => return None,
        };
        let mut way = Way { form, sign: 1.0, start, range: [0.0, long], turn: closed.then_some(TAU), exact: None };
        let v = way.slope(0.0);
        if dot3(v, d) < 0.0 {
            way.sign = -1.0;
        }
        way.range[1] = match &way.form {
            Form::Line { .. } => long,
            Form::Round { hyper: false, .. } => TAU,
            // as far as the bodies reach
            _ => {
                let mut t = 0.0;
                while t < num!(steps.retries.defeature_of_edge) && len3(sub3(way.at(t), start)) < long {
                    t += num!(march.step.defeature_of_edge) * long / (len3(way.slope(t)) + num!(guard.division.mesh_bend)).max(num!(march.step.defeature_of_edge) * long);
                }
                t
            }
        };
        way.exact = Some(turned_to(e.clone(), way.sign < 0.0));
        Some(way)
    }

    /// a straight way
    pub fn line(e: &Edge, p: Vec3, d: Vec3, long: f64) -> Option<Way> {
        Way::of_edge(e, p, d, long)
    }

    /// a point of both surfaces near p
    pub fn onto(on: [&Surface; 2], p: Vec3) -> Option<Vec3> {
        settle(on, p).map(|x| x.0)
    }

    /// the way of an edge that is there, out of its end at `v`
    pub fn along(b: &Body, e: EdgeId, from_end: bool, on: [&Surface; 2], long: f64) -> Option<Way> {
        let c = b.edge_curve(e)?;
        let (a, z) = (c.cuts[0], c.cuts[c.cuts.len() - 1]);
        let t = if from_end { z } else { a };
        let (_, slope) = (c.at)(t);
        let d = if from_end { slope } else { scale3(slope, -1.0) };
        let (x, y) = b.edge_ends(e, false);
        let p = b.pos(if from_end { y } else { x });
        let other = b.pos(if from_end { x } else { y });
        if matches!(b.edges[e.0 as usize], Edge::Spline { .. } | Edge::Helix { .. }) {
            // the points of the edge itself backwards, new steps outwards
            let mut back: Vec<Vec3> = c.samples(16);
            if !from_end {
                back.reverse();
            }
            back.pop();
            back.push(p);
            let mut way = Way::free(on, p, unit3(d)?, long)?;
            let Form::Free { p: q, s, .. } = &mut way.form else { return None };
            let mut l = 0.0;
            let mut old = Vec::new();
            for w in back.windows(2).rev() {
                l -= len3(sub3(w[1], w[0]));
                old.push((w[0], l));
            }
            old.reverse();
            *q = old.iter().map(|x| x.0).chain(q.iter().copied()).collect();
            *s = old.iter().map(|x| x.1).chain(s.iter().copied()).collect();
            way.range[0] = l;
            return Some(way);
        }
        let mut way = Way::of_edge(&b.edges[e.0 as usize], p, d, long)?;
        way.range[0] = match &way.form {
            Form::Line { .. } => -len3(sub3(other, p)),
            Form::Round { hyper: false, .. } => -(z - a).abs(),
            _ => way.foot(other, [-(z - a).abs() - num!(length.margin.defeature_along), 0.0]).0,
        };
        Some(way)
    }

    /// the curve in which the two surfaces meet through p, running along d
    pub fn between(on: [&Surface; 2], p: Vec3, d: Vec3, long: f64) -> Option<Way> {
        if let Some(e) = known_more(on[0], on[1], p, d) {
            let way = Way::of_edge(&e, p, d, long)?;
            // (a form that does not fit is not taken)
            let off = |q: Vec3| on.iter().map(|s| crate::step_check::surface_gap(s, q)).fold(0.0, f64::max);
            let span = way.range[1].min(TAU);
            let leaves = unit3(way.slope(0.0)).is_some_and(|x| dot3(x, d) > num!(angle.same_direction.defeature_free));
            if leaves && (0..int!(samples.along.defeature_between)).all(|k| off(way.at(span * f64::from(k) / 9.0)) < num!(length.lies_on.defeature_spot)) {
                return Some(way);
            }
        }
        Way::free(on, p, d, long)
    }

    fn free(on: [&Surface; 2], start: Vec3, d: Vec3, long: f64) -> Option<Way> {
        let (mut p, mut s) = (vec![start], vec![0.0]);
        let mut t = d;
        let mut h = num!(march.step.defeature_free) * long;
        let mut turn = None;
        while s[s.len() - 1] < long && p.len() < int!(limit.most.defeature_free) {
            let at = p[p.len() - 1];
            let next = settle(on, add3(at, scale3(t, h))).filter(|q| {
                let w = sub3(q.0, at);
                let u = if dot3(q.1, t) < 0.0 { scale3(q.1, -1.0) } else { q.1 };
                len3(w) > num!(angle.same_direction.defeature) * h && len3(w) < num!(relative.factor_on_tolerance.defeature_free) * h && dot3(u, t) > num!(angle.same_direction.defeature_free)
            });
            let Some((q, u)) = next else {
                h /= 2.0;
                if h < num!(march.step.defeature_free_2) * long {
                    break;
                }
                continue;
            };
            t = if dot3(u, t) < 0.0 { scale3(u, -1.0) } else { u };
            let l = s[s.len() - 1] + len3(sub3(q, at));
            // come round to the start
            if p.len() > 6 && crate::boolean_pool::seg_dist(start, at, q).0 < num!(march.reach.defeature_free) * h && dot3(t, d) > num!(angle.same_direction.boolean) {
                p.push(start);
                let l = s[s.len() - 1] + len3(sub3(start, at));
                s.push(l);
                turn = Some(l);
                break;
            }
            p.push(q);
            s.push(l);
            h = (num!(march.step.defeature_free_3) * h).min(num!(march.step.defeature_meet) * long);
        }
        if p.len() < 2 {
            return None;
        }
        let end = s[s.len() - 1];
        Some(Way { form: Form::Free { p, s, on: Box::new([on[0].clone(), on[1].clone()]) }, sign: 1.0, start, range: [0.0, end], turn, exact: None })
    }

    pub fn at(&self, t: f64) -> Vec3 {
        let x = self.sign * t;
        match &self.form {
            Form::Line { d } => add3(self.start, scale3(*d, x)),
            Form::Round { c, u, w, t0, hyper } => {
                let (a, b) = if *hyper { ((t0 + x).cosh(), (t0 + x).sinh()) } else { ((t0 + x).cos(), (t0 + x).sin()) };
                std::array::from_fn(|i| c[i] + a * u[i] + b * w[i])
            }
            Form::Parabola { c, u, w, f, t0 } => std::array::from_fn(|i| c[i] + f * (t0 + x) * (t0 + x) * u[i] + 2.0 * f * (t0 + x) * w[i]),
            Form::Free { p, s, on } => {
                let i = s.partition_point(|v| *v <= t).clamp(1, s.len() - 1);
                let k = ((t - s[i - 1]) / (s[i] - s[i - 1])).clamp(0.0, 1.0);
                let q = space::mix(p[i - 1], p[i], k);
                settle([&on[0], &on[1]], q).map_or(q, |x| x.0)
            }
        }
    }

    /// the direction outwards (not unit)
    pub fn slope(&self, t: f64) -> Vec3 {
        let x = self.sign * t;
        let v = match &self.form {
            Form::Line { d } => *d,
            Form::Round { u, w, t0, hyper, .. } => {
                let (a, b) = if *hyper { ((t0 + x).sinh(), (t0 + x).cosh()) } else { (-(t0 + x).sin(), (t0 + x).cos()) };
                std::array::from_fn(|i| a * u[i] + b * w[i])
            }
            Form::Parabola { u, w, f, t0, .. } => std::array::from_fn(|i| 2.0 * f * (t0 + x) * u[i] + 2.0 * f * w[i]),
            Form::Free { s, .. } => {
                let h = num!(param.difference_step.defeature_slope) * (s[s.len() - 1] - s[0]);
                let (a, b) = ((t - h).max(s[0]), (t + h).min(s[s.len() - 1]));
                scale3(sub3(self.at(b), self.at(a)), 1.0 / (b - a))
            }
        };
        scale3(v, self.sign)
    }

    /// parameters all along, close enough to see every crossing that matters
    fn stops(&self) -> Vec<f64> {
        if let Form::Free { s, .. } = &self.form {
            return s.clone();
        }
        let [a, z] = self.range;
        let n = if matches!(self.form, Form::Line { .. }) { 2000 } else { 720 };
        let mut out: Vec<f64> = (0..=n).map(|k| a + (z - a) * f64::from(k) / f64::from(n)).collect();
        out.push(0.0);
        out.sort_by(f64::total_cmp);
        out.dedup();
        out
    }

    /// where the way goes through a surface
    pub fn hits(&self, s: &Surface) -> Vec<f64> {
        let f = |t: f64| level(s, self.at(t)).map(|x| x.0);
        let mut out = Vec::new();
        let mut last: Option<(f64, f64)> = None;
        for t in self.stops() {
            let Some(y) = f(t) else {
                last = None;
                continue;
            };
            if y.abs() < num!(length.lies_on.sheet_app) {
                out.push(t);
                last = None;
                continue;
            }
            if let Some((t0, y0)) = last.filter(|l| (l.1 > 0.0) != (y > 0.0)) {
                let (mut a, mut b, up) = (t0, t, y0 < 0.0);
                for _ in 0..int!(steps.bisection.defeature_hits) {
                    let m = 0.5 * (a + b);
                    if m <= a || m >= b {
                        break;
                    }
                    match f(m) {
                        Some(v) if (v < 0.0) == up => a = m,
                        _ => b = m,
                    }
                }
                let t = 0.5 * (a + b);
                // (a jump is no crossing)
                if f(t).is_some_and(|v| v.abs() < num!(length.lies_on.defeature_spot)) {
                    out.push(t);
                }
            }
            last = Some((t, y));
        }
        // (a stop on the surface and the crossing beside it are one)
        let near = |a: f64, b: f64| len3(sub3(self.at(a), self.at(b))) < num!(length.same_point.defeature_spot) && (a - b).abs() < num!(relative.factor_on_tolerance.defeature_too_far) * (self.range[1] - self.range[0]);
        out.dedup_by(|a, b| near(*a, *b));
        // a way that lies in the surface does not go through it
        if out.len() > int!(limit.most.defeature_hits) { Vec::new() } else { out }
    }

    /// `hits`, for a straight way and a plane by the formula instead of 2000 steps (a body of some thousand faces asks this a million times)
    pub fn meets(&self, s: &Surface) -> Vec<f64> {
        let (Form::Line { d }, Surface::Plane { origin, normal }) = (&self.form, s) else { return self.hits(s) };
        let v = self.sign * dot3(*d, *normal);
        if v.abs() < num!(iterate.residual.defeature_meets) {
            return Vec::new();
        }
        let t = dot3(sub3(*origin, self.start), *normal) / v;
        if t >= self.range[0] && t <= self.range[1] { vec![t] } else { Vec::new() }
    }

    /// the nearest place to p within the range: its parameter and distance
    pub fn foot(&self, p: Vec3, [a, z]: [f64; 2]) -> (f64, f64) {
        let d = |t: f64| len3(sub3(self.at(t), p));
        if let Form::Line { d: v } = &self.form {
            let t = (self.sign * dot3(sub3(p, self.start), *v)).clamp(a, z);
            return (t, d(t));
        }
        if let Form::Round { c, u, w, t0, hyper: false } = &self.form {
            if (len3(*u) - len3(*w)).abs() < num!(length.same_geometry.solids_screw_mesh) * len3(*u) {
                // a circle: the angle, a whole turn up or down where that lies in the range
                let v = sub3(p, *c);
                let t = self.sign * (dot3(v, *w).atan2(dot3(v, *u)) - t0);
                let t = t - TAU * (t / TAU).round();
                return [t - TAU, t, t + TAU].into_iter().map(|t| t.clamp(a, z)).chain([a, z]).map(|t| (t, d(t))).min_by(|x, y| x.1.total_cmp(&y.1)).unwrap_or((a, d(a)));
            }
        }
        let stops: Vec<f64> = self.stops().into_iter().filter(|t| *t >= a && *t <= z).chain([a, z]).collect();
        let t = stops.iter().copied().min_by(|x, y| d(*x).total_cmp(&d(*y))).unwrap_or(a);
        let mut t = t;
        for _ in 0..int!(steps.newton.defeature_foot) {
            let v = self.slope(t);
            let go = (t + dot3(sub3(p, self.at(t)), v) / dot3(v, v).max(num!(guard.division.mesh))).clamp(a, z);
            if (go - t).abs() < num!(iterate.param_still.boolean) * (1.0 + t.abs()) {
                break;
            }
            t = go;
        }
        (t, d(t))
    }

    /// The piece of a followed way from its start to `to` as a spline edge through its own places. For an end where the two surfaces only touch: there
    /// `followed` finds no direction to go
    pub fn laid(&self, b: &Body, from: VertexId, to: VertexId) -> Option<Edge> {
        let Form::Free { on, .. } = &self.form else { return None };
        let (p, q) = (b.pos(from), b.pos(to));
        let (end, far) = self.foot(q, [0.0, self.range[1]]);
        if far > num!(length.contact.boolean_near) || end <= 0.0 {
            return None;
        }
        let at = |x: f64| -> Result<Vec3, crate::refusal::Refusal> { Ok(if x <= 0.0 { p } else if x >= 1.0 { q } else { self.at(x * end) }) };
        let off = |q: Vec3, _: f64| -> Result<f64, crate::refusal::Refusal> {
            let d = |s: &Surface| level(s, q).map(|l| l.0.abs()).ok_or(crate::refusal::Refusal::FilletPath);
            Ok(d(&on[0])?.max(d(&on[1])?))
        };
        let curve = crate::boolean_any_trim::fitted(&at, &off, int!(samples.along.defeature_length, usize) / 3).ok()?;
        Some(Edge::Spline { from, to, curve: Box::new(curve), range: [0.0, 1.0], meet: None })
    }

    /// about how long it is between two parameters
    pub fn length(&self, a: f64, z: f64) -> f64 {
        let p: Vec<Vec3> = (0..=int!(samples.along.defeature_length)).map(|k| self.at(a + (z - a) * f64::from(k) / 24.0)).collect();
        p.windows(2).map(|w| len3(sub3(w[1], w[0]))).sum()
    }
}

// Newton steps to the curve of both surfaces near q, and its direction there
fn settle(on: [&Surface; 2], p: Vec3) -> Option<(Vec3, Vec3)> {
    let mut q = p;
    for _ in 0..int!(steps.newton.defeature_foot) {
        let ((f, n), (g, m)) = (level(on[0], q)?, level(on[1], q)?);
        let x = cross3(n, m);
        let (c, det) = (dot3(n, m), dot3(x, x));
        if det < num!(angle.tangent.boolean_flat) * num!(angle.tangent.boolean_flat) {
            return None;
        }
        if f.abs().max(g.abs()) < num!(iterate.residual.fillet) * (1.0 + len3(q)) {
            return Some((q, scale3(x, 1.0 / det.sqrt())));
        }
        let (a, b) = ((f - c * g) / det, (g - c * f) / det);
        q = std::array::from_fn(|i| q[i] - a * n[i] - b * m[i]);
    }
    let ((f, n), (g, m)) = (level(on[0], q)?, level(on[1], q)?);
    let x = unit3(cross3(n, m))?;
    (f.abs().max(g.abs()) < num!(iterate.residual.boolean)).then_some((q, x))
}

// the same curve run the other way
fn turned_to(e: Edge, back: bool) -> Edge {
    if !back {
        return e;
    }
    match e {
        Edge::Circle { center, axis, radius, vertex } => Edge::Circle { center, axis: scale3(axis, -1.0), radius, vertex },
        Edge::Arc { center, axis, radius, from, .. } => Edge::Circle { center, axis: scale3(axis, -1.0), radius, vertex: from },
        Edge::Ellipse { center, major, minor, vertex } => Edge::Ellipse { center, major, minor: scale3(minor, -1.0), vertex },
        Edge::EllipseArc { center, major, minor, from, .. } => Edge::Ellipse { center, major, minor: scale3(minor, -1.0), vertex: from },
        e => crate::fillet_general_lay::shared::turned(e),
    }
}

/// a surface that a face can be followed on past its outline
pub(crate) fn grows(s: &Surface) -> bool {
    !matches!(s, Surface::Spline(_) | Surface::Screw { .. })
}

/// do both hold the same surface, with the body on the same side
pub(crate) fn one_surface(a: &Face, b: &Face, size: f64) -> bool {
    let near = |p: Vec3, q: Vec3| len3(sub3(p, q)) < num!(length.same_point.defeature_spot);
    let square = |a: Vec3, b: Vec3| len3(cross3(a, b)) * size < num!(length.same_geometry.defeature_spot);
    let on_axis = |o: Vec3, z: Vec3, p: Vec3| len3(cross3(sub3(p, o), z)) < num!(length.same_geometry.defeature_spot);
    let same = |r: f64, s: f64| (r - s).abs() < num!(length.same_geometry.defeature_spot);
    let alike = a.outward == b.outward;
    match (&a.surface, &b.surface) {
        (Surface::Plane { origin: o, normal: n }, Surface::Plane { origin: p, normal: m }) => (dot3(*n, *m) > 0.0) == alike && square(*n, *m) && dot3(sub3(*p, *o), *n).abs() < num!(length.lies_on.defeature_spot),
        (Surface::Cylinder { origin: o, axis: z, radius: r }, Surface::Cylinder { origin: p, axis: w, radius: s }) => alike && square(*z, *w) && on_axis(*o, *z, *p) && same(*r, *s),
        (Surface::Cone { origin: o, axis: z, radius: r, half_angle: h }, Surface::Cone { origin: p, axis: w, radius: s, half_angle: k }) => {
            alike && square(*z, *w) && dot3(*z, *w) > 0.0 && (h - k).abs() * size < num!(length.same_geometry.defeature_spot) && on_axis(*o, *z, *p) && same(r + dot3(sub3(*p, *o), *z) * h.tan(), *s)
        }
        (Surface::Sphere { origin: o, radius: r, .. }, Surface::Sphere { origin: p, radius: s, .. }) => alike && near(*o, *p) && same(*r, *s),
        (Surface::Torus { origin: o, axis: z, major: r, minor: k }, Surface::Torus { origin: p, axis: w, major: s, minor: l }) => alike && near(*o, *p) && square(*z, *w) && same(*r, *s) && same(*k, *l),
        _ => false,
    }
}

/// The edge from `from` to `to` (points with their numbers) along a curve without an exact form, followed over faces f and g of the body, which
/// must run along `d` at its start. The same point twice: the whole closed curve
pub(crate) fn followed(b: &Body, faces: [usize; 2], from: (VertexId, Vec3), to: (VertexId, Vec3), d: Vec3, size: f64) -> Result<Edge, Stop> {
    let named = || format!("{} and {}", crate::local::words(b, faces[0]), crate::local::words(b, faces[1]));
    let skins = [Skin::new(b, faces[0], &[from.1, to.1])?, Skin::new(b, faces[1], &[from.1, to.1])?];
    let lost = || crate::boolean_any::cannot(format!("the curve in which {} meet cannot be followed", named()));
    let find = |on: [&Skin; 2]| -> Option<Node> { meet(on, from.1, d, [None; 2], num!(march.step.defeature_free) * size) };
    let first = find([&skins[0], &skins[1]]).ok_or_else(lost)?;
    // (the curve is followed along the first normal x the second one)
    let back = dot3(first.t, d) < 0.0;
    let on = if back { [&skins[1], &skins[0]] } else { [&skins[0], &skins[1]] };
    let start = find(on).ok_or_else(lost)?;
    let (nodes, _) = follow(on, start, &[to.1], size, &named)?;
    let mut s = vec![0.0];
    for w in nodes.windows(2) {
        let l = s[s.len() - 1] + len3(sub3(w[1].p, w[0].p)) * crate::boolean_any_trim::arc_over_chord(w[0].t, w[1].t);
        s.push(l);
    }
    let closed = from.0 == to.0;
    let cut = Cut { f: faces[0], g: faces[1], nodes, s, from: 0, to: usize::from(!closed), edge: Edge::Line { from: VertexId(0), to: VertexId(0) } };
    let e = edge_for(&cut, on, [from.1, to.1], &named)?;
    Ok(crate::boolean_any_trim::with_ends(e, from.0, to.0))
}

/// a spline edge cut back to the point p on it: `at_end`, its end goes there, else its start
pub(crate) fn cut_back(b: &Body, e: EdgeId, p: Vec3, at_end: bool) -> Option<Edge> {
    let c = b.edge_curve(e)?;
    let (a, z) = (c.cuts[0], c.cuts[c.cuts.len() - 1]);
    let n = 400;
    let far = |t: f64| len3(sub3((c.at)(t).0, p));
    let mut t = (0..=n).map(|k| a + (z - a) * f64::from(k) / f64::from(n)).min_by(|x, y| far(*x).total_cmp(&far(*y)))?;
    for _ in 0..int!(steps.newton.defeature_foot) {
        let (q, v) = (c.at)(t);
        t = (t + dot3(sub3(p, q), v) / dot3(v, v).max(num!(guard.division.mesh))).clamp(a, z);
    }
    (far(t) < num!(length.contact.mesh)).then(|| if at_end { piece_of(&b.edges[e.0 as usize], a, t) } else { piece_of(&b.edges[e.0 as usize], t, z) })
}
