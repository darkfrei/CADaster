// bodies of outlines with curves (`Side::Curve`: spans of splines, ellipses, parabolas, hyperbolas): pulled (`prism`) and
// turned (`revolve_outline`), which hand such outlines over to here. Nothing is cut into arcs:
// - spans that follow each other as one curve become ONE wall: cubic spans that run on with the same curvature one spline,
//   spans of one conic one arc of it. A curve that closes smoothly in itself is held as two halves;
// - its edges are `Edge::EllipseArc`, `Parabola`, `Hyperbola` or `Spline`, the wall is a `Surface::Spline`, exactly: the
//   curve times a straight line (pulled), or a rational circle times the curve (turned, with a seam; a curve that ends on
//   the axis closes the wall in a pole there);
// - every body is proved before it is given out: faces closed, edges on their faces, the volume against that of the plane
//   outline, two closed meshes.

use crate::geom::dist;
use crate::model::*;
use crate::outline::{Outline, Side};
use crate::refusal::Refusal;
use crate::span::{meets, Span};
use crate::spline::{gauss, SplineCurve};
use crate::step_conic::{conic_of_piece, Conic};
use std::f64::consts::{PI, TAU};

type P2 = [f64; 2];

/// where the seam of a turned wall stands: this angle about the axis (radians). No round part of a turn, so that seams of patterns miss it
const SEAM: f64 = 2.399963229728653;

/// two spans that end this near to each other end in one point (mm)
#[allow(dead_code)] const JOINT: f64 = crate::numbers::DEFAULT.length.same_point.solids_joint;

/// has the outline a side that is a curve (not a line or an arc of a circle)
pub(crate) fn has_curve(o: &Outline) -> bool {
    matches!(o, Outline::Bent { sides, .. } if sides.iter().any(|s| matches!(s, Side::Curve(_))))
}

/// a stretch of an outline that becomes one wall
#[derive(Clone, Debug)]
pub(crate) enum Kind {
    Line,
    Arc(P2, bool),
    Curve(Strand),
}

#[derive(Clone, Debug)]
pub(crate) struct Part {
    pub(crate) from: P2,
    pub(crate) to: P2,
    pub(crate) kind: Kind,
}

/// spans that are one smooth curve
#[derive(Clone, Debug)]
pub(crate) struct Strand {
    pub(crate) spans: Vec<Span>,
}

// ---------------------------------------------------------------- the checked outline

// a side as spans (an arc of a circle: quarter turns at most)
fn spans_of(from: P2, s: &Side) -> Vec<Span> {
    match s {
        Side::Line(t) => vec![Span::line(from, *t)],
        Side::Curve(c) => vec![*c],
        Side::Arc { to, center, ccw } => {
            let a = crate::arcs::Arc2::new(from, *to, *center, *ccw);
            let r = 0.5 * (dist(*center, from) + dist(*center, *to));
            let (t0, t1) = if *ccw { (a.th0, a.th0 + a.dth) } else { (a.th0 + a.dth, a.th0) };
            let mut v = Span::ellipse(*center, [r, 0.0], [0.0, r], t0, t1);
            let n = v.len();
            v[0].p[0] = from;
            v[n - 1].p[2] = *to;
            v
        }
    }
}

// every kind of outline as its start and sides
fn sides_of(o: &Outline) -> (P2, Vec<Side>) {
    match o {
        Outline::Bent { start, sides } => (*start, sides.clone()),
        Outline::Path(p) => (p.first().copied().unwrap_or([0.0; 2]), (1..=p.len()).map(|i| Side::Line(p[i % p.len()])).collect()),
        Outline::Circle { center: c, radius: r } => {
            let (a, b) = ([c[0] + r, c[1]], [c[0] - r, c[1]]);
            (a, vec![Side::Arc { to: b, center: *c, ccw: true }, Side::Arc { to: a, center: *c, ccw: true }])
        }
    }
}

fn end_of(s: &Side) -> P2 {
    match s {
        Side::Line(t) | Side::Arc { to: t, .. } => *t,
        Side::Curve(c) => c.end(),
    }
}

/// the checks of an outline with curves; its sides as spans
pub(crate) fn checked(o: &Outline) -> Result<Vec<Vec<Span>>, Refusal> {
    if !crate::validate::finite(o) {
        return Err(Refusal::NotFinite);
    }
    if !crate::validate::positive(o) {
        return Err(Refusal::NotPositive);
    }
    let (start, sides) = sides_of(o);
    if sides.is_empty() || (sides.len() < 3 && sides.iter().all(|s| matches!(s, Side::Line(_)))) {
        return Err(Refusal::TooFewPoints);
    }
    let mut at = start;
    let mut all: Vec<Vec<Span>> = vec![];
    for s in &sides {
        let to = end_of(s);
        match s {
            Side::Line(_) if dist(at, to) <= num!(length.same_point.solids_joint) => return Err(Refusal::ZeroLengthSide),
            Side::Line(_) => {}
            Side::Arc { center, .. } => {
                let (a, b) = (dist(*center, at), dist(*center, to));
                if (a - b).abs() > num!(length.same_geometry.geom_tol) || a <= num!(length.same_point.solids_joint) || dist(at, to) <= num!(length.same_point.solids_joint) {
                    return Err(Refusal::BadArc);
                }
            }
            Side::Curve(c) => {
                if !c.sound() {
                    return Err(Refusal::NotFinite);
                }
                if dist(c.start(), at) > num!(length.same_point.solids_joint) {
                    return Err(Refusal::NotClosed);
                }
                if c.looped() {
                    return Err(Refusal::SelfCrossing);
                }
            }
        }
        all.push(spans_of(at, s));
        at = to;
    }
    if dist(at, start) > num!(length.same_point.solids_joint) {
        return Err(Refusal::NotClosed);
    }
    let flat: Vec<Span> = all.iter().flatten().copied().collect();
    let n = flat.len();
    for i in 0..n {
        // a side that turns straight back on the one before
        let (a, b) = (flat[i].way(true), flat[(i + 1) % n].way(false));
        let l = (a[0].hypot(a[1]) * b[0].hypot(b[1])).max(num!(guard.division.mesh));
        if (a[0] * b[1] - a[1] * b[0]).abs() < num!(angle.parallel.model) * l && a[0] * b[0] + a[1] * b[1] < 0.0 {
            return Err(Refusal::SelfCrossing);
        }
        for j in i + 1..n {
            let joint = |p: P2| (j == i + 1 && dist(p, flat[i].end()) <= num!(relative.factor_on_tolerance.solids_checked) * num!(length.same_point.geom_tol)) || (i == 0 && j == n - 1 && dist(p, flat[0].start()) <= num!(relative.factor_on_tolerance.solids_checked) * num!(length.same_point.geom_tol));
            if meets(&flat[i], &flat[j], num!(length.contact.geom_tol)).iter().any(|m| !joint(flat[i].at(m[0]))) {
                return Err(Refusal::SelfCrossing);
            }
        }
    }
    if area(&flat).abs() <= num!(area.zero.geom_tol) * num!(area.zero.geom_tol) {
        return Err(Refusal::SelfCrossing);
    }
    Ok(all)
}

pub(crate) fn area(s: &[Span]) -> f64 {
    let c = s[0].start();
    s.iter().map(|s| s.area(c)).sum()
}

pub(crate) fn holds(s: &[Span], q: P2) -> bool {
    (s.iter().map(|s| s.angle_from(q)).sum::<f64>() / TAU).round() != 0.0
}

// the outline running counter-clockwise (or the other way), as parts
pub(crate) fn parts(o: &Outline, ccw: bool) -> Result<Vec<Part>, Refusal> {
    let flat: Vec<Span> = checked(o)?.concat();
    let (start, mut sides) = sides_of(o);
    let mut points = vec![start];
    points.extend(sides.iter().map(end_of));
    // (the last end is the start)
    let n = sides.len();
    points[n] = start;
    if (area(&flat) > 0.0) != ccw {
        points.reverse();
        sides.reverse();
        for s in sides.iter_mut() {
            *s = match s {
                Side::Line(t) => Side::Line(*t),
                Side::Arc { to, center, ccw } => Side::Arc { to: *to, center: *center, ccw: !*ccw },
                Side::Curve(c) => Side::Curve(c.reversed()),
            };
        }
    }
    let mut out: Vec<Part> = vec![];
    for (i, s) in sides.iter().enumerate() {
        let (from, to) = (points[i], points[i + 1]);
        let kind = match s {
            Side::Line(_) => Kind::Line,
            Side::Arc { center, ccw, .. } => Kind::Arc(*center, *ccw),
            Side::Curve(c) => {
                let c = c.with_ends(from, to);
                if let Some(Part { to: end, kind: Kind::Curve(l), .. }) = out.last_mut() {
                    if l.goes_on(&c) {
                        l.spans.push(c);
                        *end = to;
                        continue;
                    }
                }
                Kind::Curve(Strand { spans: vec![c] })
            }
        };
        out.push(Part { from, to, kind });
    }
    // the last one runs on into the first
    if out.len() > 1 {
        let whole = match (&out[out.len() - 1].kind, &out[0].kind) {
            (Kind::Curve(a), Kind::Curve(b)) => a.with(b),
            _ => None,
        };
        if let Some(s) = whole {
            out[0] = Part { from: out[out.len() - 1].from, to: out[0].to, kind: Kind::Curve(s) };
            out.pop();
        }
    }
    // one curve closed in itself: two halves
    if out.len() == 1 {
        let Kind::Curve(s) = &out[0].kind else { return Err(Refusal::TooFewPoints) };
        let mut v = s.spans.clone();
        if v.len() == 1 {
            let (a, b) = v[0].split(0.5);
            v = vec![a, b];
        }
        let back = v.split_off(v.len() / 2);
        out = [v, back].map(|spans| Part { from: spans[0].start(), to: spans[spans.len() - 1].end(), kind: Kind::Curve(Strand { spans }) }).to_vec();
    }
    Ok(out)
}

// ---------------------------------------------------------------- one smooth curve

fn up(p: P2) -> Vec3 {
    [p[0], p[1], 0.0]
}

fn conic_of(s: &Span) -> Option<Conic> {
    (s.degree == 2).then(|| conic_of_piece([up(s.p[0]), up(s.p[1]), up(s.p[2])], [s.w[0], s.w[1], s.w[2]])).flatten()
}

fn size_of(s: &Span) -> f64 {
    s.ctrl().iter().map(|q| dist(*q, s.p[0])).fold(0.0, f64::max)
}

impl Strand {
    /// does the curve run on in `c` as the same curve: a cubic with the same curvature, a conic as the same conic
    pub(crate) fn goes_on(&self, c: &Span) -> bool {
        let a = &self.spans[self.spans.len() - 1];
        if a.degree != c.degree || dist(a.end(), c.start()) > num!(length.same_point.solids_joint) {
            return false;
        }
        let size = size_of(a).max(size_of(c));
        if a.degree == 2 {
            let Some(k) = self.conic() else { return false };
            let on = [0.0, 0.2, 0.4, 0.6, 0.8, 1.0].iter().all(|t| k.gap(up(c.at(*t))) <= num!(length.same_geometry.solids) * size.max(1.0));
            // the same way round, and never more than a whole turn
            let sweep = |s: &Span| k.param(up(s.end())) - k.param(up(s.start()));
            return on
                && match k {
                    Conic::Ellipse { .. } => sweep(c).rem_euclid(TAU) < PI + num!(angle.full_turn.solids) && self.spans.iter().chain([c]).map(|s| sweep(s).rem_euclid(TAU)).sum::<f64>() <= TAU + num!(angle.full_turn.boolean),
                    _ => sweep(c) > 0.0,
                };
        }
        if a.degree != 3 || !a.plain() || !c.plain() {
            return false;
        }
        let ([_, d0, e0], [_, d1, e1]) = (a.jet(1.0), c.jet(0.0));
        let (l0, l1) = (d0[0].hypot(d0[1]), d1[0].hypot(d1[1]));
        if l0 <= num!(length.zero_edge.solids) * size || l1 <= num!(length.zero_edge.solids) * size {
            return false;
        }
        // parameters stretched so that the speeds are the same
        let k = l1 / l0;
        (0..2).all(|i| (d0[i] * k - d1[i]).abs() <= num!(relative.result_check.solids_bore_direct) * l1 && (e0[i] * k * k - e1[i]).abs() <= num!(length.same_geometry.round) * size)
    }

    /// this strand and the next one as one, when that is allowed
    fn with(&self, next: &Strand) -> Option<Strand> {
        let mut s = self.clone();
        for c in &next.spans {
            if !s.goes_on(c) {
                return None;
            }
            s.spans.push(*c);
        }
        Some(s)
    }

    pub(crate) fn conic(&self) -> Option<Conic> {
        conic_of(self.spans.iter().max_by(|a, b| size_of(a).total_cmp(&size_of(b)))?)
    }

    /// the whole curve: a conic made anew from its numbers in as few pieces as it takes, a spline with its own knots
    pub(crate) fn curve(&self) -> Result<SplineCurve, Refusal> {
        let (first, last) = (&self.spans[0], &self.spans[self.spans.len() - 1]);
        let mut c = if first.degree == 3 {
            self.spline()
        } else {
            let k = self.conic().ok_or(Refusal::Unsupported)?;
            let (t0, mut t1) = (k.param(up(first.start())), k.param(up(last.end())));
            let spans = match k {
                Conic::Ellipse { center, major, minor } => {
                    if t1 <= t0 {
                        t1 += TAU;
                    }
                    let f = |v: Vec3| [v[0], v[1]];
                    Span::ellipse(f(center), f(major), f(minor), t0, t1)
                }
                _ if self.spans.len() == 1 => vec![*first],
                // one piece: its ends, and the point where their tangents meet
                _ => {
                    let (a, b) = (first.way(false), last.way(true));
                    let (p, q) = (first.start(), last.end());
                    let s = ((q[0] - p[0]) * b[1] - (q[1] - p[1]) * b[0]) / (a[0] * b[1] - a[1] * b[0]);
                    let w = if matches!(k, Conic::Hyperbola { .. }) { ((t1 - t0) / 2.0).cosh() } else { 1.0 };
                    vec![Span::conic(p, [p[0] + s * a[0], p[1] + s * a[1]], q, w)]
                }
            };
            let n = spans.len();
            // (a piece whose outer weights differ is the same curve with outer weights 1)
            let weights: Vec<f64> = (0..=2 * n).map(|i| if i % 2 == 1 { let s = &spans[i / 2]; s.w[1] / (s.w[0] * s.w[2]).sqrt() } else { 1.0 }).collect();
            let mut points: Vec<Vec3> = vec![up(spans[0].p[0])];
            points.extend(spans.iter().flat_map(|s| [up(s.p[1]), up(s.p[2])]));
            let plain = weights.iter().all(|w| (w - 1.0).abs() <= num!(relative.result_check.solids_curve));
            let mults = (0..=n).map(|i| if i == 0 || i == n { 3 } else { 2 }).collect();
            SplineCurve { degree: 2, points, weights: (!plain).then_some(weights), knots: (0..=n).map(|i| i as f64).collect(), mults, closed: false }
        };
        // the ends are the corners of the outline
        let n = c.points.len();
        (c.points[0], c.points[n - 1]) = (up(first.start()), up(last.end()));
        if c.fault().is_some() {
            return Err(Refusal::Unsupported);
        }
        // the same curve: every span lies on it
        let far = self.spans.iter().map(size_of).fold(1.0, f64::max);
        let off = self.spans.iter().flat_map(|s| [0.0, 0.17, 0.5, 0.83].map(|t| c.nearest(up(s.at(t))).1)).fold(0.0, f64::max);
        if !(off <= num!(length.lies_on.solids_curve) * far) {
            return Err(Refusal::Unsupported);
        }
        Ok(c)
    }

    // cubic spans with the same curvature in every joint: one spline with simple knots. Its control points are the values of
    // the polar form (the "blossom") of a span at three knots that follow each other
    fn spline(&self) -> SplineCurve {
        let n = self.spans.len();
        let mut knots = vec![0.0, 1.0];
        for w in self.spans.windows(2) {
            // equal speed on both sides of the joint
            let k = dist(w[1].p[0], w[1].p[1]) / dist(w[0].p[2], w[0].p[3]);
            let m = knots.len();
            knots.push(knots[m - 1] + (knots[m - 1] - knots[m - 2]) * k);
        }
        let flat: Vec<f64> = [knots[0]; 3].into_iter().chain(knots.iter().copied()).chain([knots[n]; 3]).collect();
        let points = (0..n + 3)
            .map(|j| {
                let args = [flat[j + 1], flat[j + 2], flat[j + 3]];
                // a span that the middle knot belongs to
                let i = knots[..n].partition_point(|k| *k <= args[1]).clamp(1, n) - 1;
                let (a, h) = (knots[i], knots[i + 1] - knots[i]);
                let mut b = self.spans[i].p;
                for (r, x) in args.iter().enumerate() {
                    let t = (x - a) / h;
                    for q in 0..3 - r {
                        b[q] = [0, 1].map(|c| b[q][c] + (b[q + 1][c] - b[q][c]) * t);
                    }
                }
                up(b[0])
            })
            .collect();
        let mults = (0..=n).map(|i| if i == 0 || i == n { 4 } else { 1 }).collect();
        SplineCurve { degree: 3, points, weights: None, knots, mults, closed: false }
    }

    /// the edge along the curve, laid into space by `f` (which keeps lengths)
    pub(crate) fn edge(&self, c: &SplineCurve, from: VertexId, to: VertexId, f: &dyn Fn(Vec3) -> Vec3) -> Result<Edge, Refusal> {
        if self.spans[0].degree == 2 {
            let o = f([0.0; 3]);
            let turned = |v: Vec3| crate::geom::sub3(f(v), o);
            // (the normal of the plane: `f` may turn it over)
            let normal = |z: Vec3, x: Vec3| crate::geom::cross3(turned(x), turned(crate::geom::cross3(z, x)));
            let k = match self.conic().ok_or(Refusal::Unsupported)? {
                Conic::Ellipse { center, major, minor } => Conic::Ellipse { center: f(center), major: turned(major), minor: turned(minor) },
                Conic::Parabola { apex, axis, refdir, focal } => Conic::Parabola { apex: f(apex), axis: normal(axis, refdir), refdir: turned(refdir), focal },
                Conic::Hyperbola { center, axis, refdir, a, b } => Conic::Hyperbola { center: f(center), axis: normal(axis, refdir), refdir: turned(refdir), a, b },
            };
            return k.edge(from, to).ok_or(Refusal::Unsupported);
        }
        let (a, b) = c.domain();
        Ok(Edge::Spline { from, to, curve: Box::new(c.mapped(f)), range: [a, b], meet: None })
    }
}

// ---------------------------------------------------------------- pulled

/// `prism` for outlines of which one at least has a curve
pub(crate) fn pulled(outer: &Outline, holes: &[Outline], height: f64) -> Result<Body, Refusal> {
    if !height.is_finite() {
        return Err(Refusal::NotFinite);
    }
    if height <= 0.0 {
        return Err(Refusal::NotPositive);
    }
    let out = checked(outer)?.concat();
    let ins = holes.iter().map(|h| checked(h).map(|v| v.concat())).collect::<Result<Vec<_>, _>>()?;
    let clash = |a: &[Span], b: &[Span]| a.iter().any(|x| b.iter().any(|y| !meets(x, y, num!(length.contact.geom_tol)).is_empty()));
    for (i, h) in ins.iter().enumerate() {
        if clash(&out, h) || !holds(&out, h[0].start()) {
            return Err(Refusal::HoleOutside);
        }
        for k in &ins[..i] {
            if clash(k, h) || holds(k, h[0].start()) || holds(h, k[0].start()) {
                return Err(Refusal::HolesTouch);
            }
        }
    }
    let mut b = Body::empty();
    let flat = |z: f64, n: f64| Face { surface: Surface::Plane { origin: [0.0, 0.0, z], normal: [0.0, 0.0, n] }, outward: true, outer: vec![], inner: vec![] };
    let (top, bottom) = (b.push_face(flat(height, 1.0)), b.push_face(flat(0.0, -1.0)));
    let (over, under) = walls(&mut b, &parts(outer, true)?, height)?;
    b.faces[top.0 as usize].outer = over;
    b.faces[bottom.0 as usize].outer = under;
    for h in holes {
        let (over, under) = match h {
            Outline::Circle { center, radius } => {
                let (et, eb, _) = b.add_circle_wall(*center, *radius, 0.0, height, true);
                (vec![(et, true)], vec![(eb, false)])
            }
            _ => walls(&mut b, &parts(h, false)?, height)?,
        };
        b.faces[top.0 as usize].inner.push(over);
        b.faces[bottom.0 as usize].inner.push(under);
    }
    // (no pair of caps for `through_hole`: it sees the edges of the caps as chords)
    let plan = area(&out).abs() - ins.iter().map(|h| area(h).abs()).sum::<f64>();
    proved(b, plan * height)
}

// the walls over an outline between z = 0 and z = h, the material on its left; the loops of the upper and the lower face
fn walls(b: &mut Body, g: &[Part], h: f64) -> Result<(Loop, Loop), Refusal> {
    let n = g.len();
    let low: Vec<VertexId> = g.iter().map(|s| b.push_vertex([s.from[0], s.from[1], 0.0])).collect();
    let high: Vec<VertexId> = g.iter().map(|s| b.push_vertex([s.from[0], s.from[1], h])).collect();
    let curves = g.iter().map(|s| if let Kind::Curve(c) = &s.kind { c.curve().map(Some) } else { Ok(None) }).collect::<Result<Vec<_>, _>>()?;
    let mut rims = vec![];
    for (v, z) in [(&low, 0.0), (&high, h)] {
        let mut rim = vec![];
        for (i, s) in g.iter().enumerate() {
            let (from, to) = (v[i], v[(i + 1) % n]);
            let e = match (&s.kind, &curves[i]) {
                (Kind::Curve(k), Some(c)) => k.edge(c, from, to, &|p| [p[0], p[1], p[2] + z])?,
                (Kind::Arc(c, ccw), _) => Edge::Arc { from, to, center: [c[0], c[1], z], axis: [0.0, 0.0, if *ccw { 1.0 } else { -1.0 }], radius: 0.5 * (dist(*c, s.from) + dist(*c, s.to)) },
                _ => Edge::Line { from, to },
            };
            rim.push(b.push_edge(e));
        }
        rims.push(rim);
    }
    let risers: Vec<EdgeId> = (0..n).map(|i| b.push_edge(Edge::Line { from: low[i], to: high[i] })).collect();
    for (i, s) in g.iter().enumerate() {
        let (surface, outward) = match (&s.kind, &curves[i]) {
            (_, Some(c)) => {
                (Surface::Spline(std::sync::Arc::new(crate::step_swept::extruded(c, [0.0, 0.0, h]))), true)
            }
            (Kind::Arc(c, ccw), _) => (Surface::Cylinder { origin: [c[0], c[1], 0.0], axis: [0.0, 0.0, 1.0], radius: 0.5 * (dist(*c, s.from) + dist(*c, s.to)) }, *ccw),
            _ => {
                let (d, l) = ([s.to[0] - s.from[0], s.to[1] - s.from[1]], dist(s.from, s.to));
                (Surface::Plane { origin: [s.from[0], s.from[1], 0.0], normal: [d[1] / l, -d[0] / l, 0.0] }, true)
            }
        };
        let outer = vec![(rims[0][i], false), (risers[(i + 1) % n], false), (rims[1][i], true), (risers[i], true)];
        b.push_face(Face { surface, outward, outer, inner: vec![] });
    }
    Ok((rims[1].iter().map(|e| (*e, false)).collect(), rims[0].iter().rev().map(|e| (*e, true)).collect()))
}

// ---------------------------------------------------------------- turned

/// `revolve_outline` for an outline [r, z] with a curve
pub(crate) fn turned(outline: &Outline) -> Result<Body, Refusal> {
    let flat = checked(outline)?.concat();
    // nothing reaches over the axis, and nothing touches it but ends
    let mut near = 1.0f64;
    for s in &flat {
        if s.start()[0] < -num!(length.lies_on.geom_tol) {
            return Err(Refusal::NotPositive);
        }
        for t in s.turns(0) {
            // (a turning point that is an end of the span is judged with the ends)
            let q = s.at(t);
            if dist(s.start(), q) > num!(length.same_point.model_find) && dist(s.end(), q) > num!(length.same_point.model_find) {
                near = near.min(q[0]);
            }
        }
    }
    if near <= num!(length.contact.geom_tol) {
        return Err(if near < -num!(length.contact.geom_tol) { Refusal::NotPositive } else { Refusal::SelfCrossing });
    }
    let mut g = parts(outline, true)?;
    let n = g.len();
    // what lies within TOL of the axis is on the axis
    for s in g.iter_mut() {
        for p in [&mut s.from, &mut s.to] {
            if p[0].abs() <= num!(length.lies_on.geom_tol) {
                p[0] = 0.0;
            }
        }
        match &mut s.kind {
            Kind::Curve(c) => {
                c.spans[0].p[0] = s.from;
                let last = c.spans.len() - 1;
                let d = c.spans[last].degree;
                c.spans[last].p[d] = s.to;
            }
            Kind::Arc(c, _) if c[0].abs() <= num!(length.lies_on.geom_tol) => c[0] = 0.0,
            _ => {}
        }
    }
    for s in &g {
        // running out along the axis: the wall would end in a needle or in a hollow point
        let along = |d: P2| d[0].abs() <= num!(angle.parallel.solids_turned) * d[0].hypot(d[1]);
        let (a, z) = (s.from[0] == 0.0, s.to[0] == 0.0);
        let bad = match &s.kind {
            Kind::Curve(c) => a && along(c.spans[0].way(false)) || z && along(c.spans[c.spans.len() - 1].way(true)),
            Kind::Arc(c, _) => (a || z) && (c[0] - 0.5 * (dist(*c, s.from) + dist(*c, s.to))).abs() <= num!(length.same_geometry.model) * dist(*c, s.from).max(1.0),
            Kind::Line => false,
        };
        if bad {
            return Err(Refusal::Unsupported);
        }
    }
    let straight = |i: usize| matches!(g[i].kind, Kind::Line) && g[i].from[0] == 0.0 && g[i].to[0] == 0.0;
    match (0..n).filter(|&i| g[i].from[0] == 0.0).collect::<Vec<_>>().as_slice() {
        [] => {}
        [a, b] if straight(*a) || straight(*b) => {}
        _ => return Err(Refusal::SelfCrossing),
    }
    for i in 0..n {
        let (a, b) = (&g[i], &g[(i + 1) % n]);
        match (&a.kind, &b.kind) {
            (Kind::Line, Kind::Line) => {
                let (d, e) = ([a.to[0] - a.from[0], a.to[1] - a.from[1]], [b.to[0] - b.from[0], b.to[1] - b.from[1]]);
                if (d[0] * e[1] - d[1] * e[0]).abs() <= num!(angle.parallel.solids) * d[0].hypot(d[1]) * e[0].hypot(e[1]) {
                    return Err(Refusal::Unsupported);
                }
            }
            (Kind::Arc(c, _), Kind::Arc(k, _)) if dist(*c, *k) <= num!(length.same_geometry.geom_tol) && (dist(*c, a.to) - dist(*k, b.to)).abs() <= num!(length.same_geometry.geom_tol) => return Err(Refusal::Unsupported),
            _ => {}
        }
    }
    // lines and arcs as ever; a curve first as its chord, then its own wall in that place
    let seg = |s: &Part| crate::bent::Seg { from: s.from, to: s.to, arc: if let Kind::Arc(c, ccw) = s.kind { Some((c, ccw)) } else { None } };
    let mut b = crate::revolve::turned(&g.iter().map(seg).collect::<Vec<_>>());
    // the circle in which each part begins (`revolve::turned` makes them first, one after the other)
    let mut k = 0u32;
    let circle: Vec<Option<(EdgeId, VertexId)>> = g
        .iter()
        .map(|s| {
            (s.from[0] > 0.0).then(|| {
                k += 1;
                (EdgeId(k - 1), VertexId(k - 1))
            })
        })
        .collect();
    let mut at = 0;
    for i in 0..n {
        let s = &g[i];
        // (a line on the axis has no wall, a curve from pole to pole has none yet)
        let there = !(s.from[0] == 0.0 && s.to[0] == 0.0) || matches!(s.kind, Kind::Arc(..));
        let Kind::Curve(c) = &s.kind else {
            at += there as usize;
            continue;
        };
        let curve = c.curve()?;
        let (first, last) = (circle[i], circle[(i + 1) % n]);
        let mut end = |c: Option<(EdgeId, VertexId)>, p: P2| c.map(|c| c.1).unwrap_or_else(|| b.push_vertex([0.0, 0.0, p[1]]));
        let (from, to) = (end(first, s.from), end(last, s.to));
        let seam = c.edge(&curve, from, to, &|p| [p[0], p[2], p[1]])?;
        let seam = b.push_edge(seam);
        let mut outer: Loop = vec![];
        outer.extend(first.map(|c| (c.0, false)));
        outer.push((seam, false));
        outer.extend(last.map(|c| (c.0, true)));
        outer.push((seam, true));
        let face = Face { surface: Surface::Spline(std::sync::Arc::new(crate::step_swept::revolved(&curve.mapped(&|p| [p[0], p[2], p[1]]), [0.0; 3], [0.0, 0.0, 1.0]))), outward: true, outer, inner: vec![] };
        if there {
            b.faces[at] = face;
        } else {
            b.faces.insert(at, face);
        }
        at += 1;
    }
    // the seams away from the planes of the axes: there the seam of another turned body lies, or the side of a block, and two edges that
    // meet cannot be cut
    let (s, k) = SEAM.sin_cos();
    let b = b.placed([0.0; 3], [k, s, 0.0], [-s, k, 0.0], [0.0, 0.0, 1.0])?;
    let volume = PI * flat.iter().map(turned_term).sum::<f64>().abs();
    proved(b, volume)
}

// the integral of r^2 dz along a span: turned round the axis it is the volume over pi
fn turned_term(s: &Span) -> f64 {
    let n = if s.plain() { 1 } else { 16 };
    let rule = gauss(12);
    let at = |t: f64| {
        let [p, d, _] = s.jet(t);
        p[0] * p[0] * d[1]
    };
    (0..n).map(|k| rule.iter().map(|(x, w)| w * at((k as f64 + 0.5 + 0.5 * x) / n as f64)).sum::<f64>() / (2 * n) as f64).sum()
}

// ---------------------------------------------------------------- the proof

fn proved(b: Body, volume: f64) -> Result<Body, Refusal> {
    let no = |what: String| {
        if std::env::var_os("CADASTER_TRACE").is_some() {
            eprintln!("curved: {what}");
        }
        Refusal::Unsupported
    };
    b.check().map_err(|e| no(format!("check: {e:?}")))?;
    crate::step_check::check_read(&b, num!(length.lies_on.model_turn_round)).map_err(|e| no(e.1))?;
    let v = b.volume_measured().map_err(|e| no(format!("volume: {e:?}")))?;
    if !((v.value - volume).abs() <= num!(relative.result_check.solids_bore_direct) * volume + v.error) {
        return Err(no(format!("the volume {} is not that of the outline, {volume}", v.value)));
    }
    let size = b.vertices.iter().flatten().fold(0.0f64, |s, x| s.max(x.abs()));
    for chord in [num!(mesh.chord.solids_prove) * size, num!(mesh.chord.solids_prove_2) * size] {
        let m = b.mesh_checked(chord).map_err(|e| no(format!("mesh at {chord}: {e:?}")))?;
        if !m.is_closed() {
            return Err(no(format!("the mesh at {chord} is open")));
        }
    }
    Ok(b)
}

// ---------------------------------------------------------------- an edge of a body as spans

impl Body {
    /// an edge that lies in a plane as spans in the numbers of that plane, in the way it is walked; `flat` gives them (it must keep
    /// lines straight). None: an edge of a kind that is no row of spans up to degree 3 (a helix, a spline of a higher degree or of
    /// weights in cubic pieces)
    pub fn edge_spans(&self, e: EdgeId, reversed: bool, flat: &dyn Fn(Vec3) -> P2) -> Option<Vec<Span>> {
        let (a, b) = self.edge_ends(e, false);
        let (a, b) = (self.pos(a), self.pos(b));
        let round = |c: Vec3, x: Vec3, y: Vec3, t0: f64, t1: f64| {
            let o = flat(c);
            let lay = |v: Vec3| {
                let q = flat(std::array::from_fn(|i| c[i] + v[i]));
                [q[0] - o[0], q[1] - o[1]]
            };
            Span::ellipse(o, lay(x), lay(y), t0, t1)
        };
        let conic = |k: Conic| {
            let (t0, t1) = (k.param(a), k.param(b));
            let mid = |t: f64, h: f64| -> Option<Vec3> {
                // the point where the tangents of the ends meet: h times the way from the centre, or for a parabola from its formula
                match k {
                    Conic::Hyperbola { center, .. } => Some(std::array::from_fn(|i| center[i] + (k.point(t)[i] - center[i]) / h)),
                    Conic::Parabola { apex, axis, refdir, focal } => {
                        let y = crate::geom::cross3(axis, refdir);
                        Some(std::array::from_fn(|i| apex[i] + focal * t0 * t1 * refdir[i] + focal * (t0 + t1) * y[i]))
                    }
                    _ => None,
                }
            };
            let h = if matches!(k, Conic::Hyperbola { .. }) { (0.5 * (t1 - t0)).cosh() } else { 1.0 };
            Some(vec![Span::conic(flat(a), flat(mid(0.5 * (t0 + t1), h)?), flat(b), h)])
        };
        let mut v = match &self.edges[e.0 as usize] {
            Edge::Line { .. } => vec![Span::line(flat(a), flat(b))],
            Edge::Circle { center, axis, .. } => {
                let x = crate::geom::sub3(a, *center);
                round(*center, x, crate::geom::cross3(*axis, x), 0.0, TAU)
            }
            Edge::Arc { center, axis, .. } => {
                let x = crate::geom::sub3(a, *center);
                round(*center, x, crate::geom::cross3(*axis, x), 0.0, self.arc_sweep(e))
            }
            Edge::Ellipse { center, major, minor, .. } => {
                let t = Conic::Ellipse { center: *center, major: *major, minor: *minor }.param(a);
                round(*center, *major, *minor, t, t + TAU)
            }
            Edge::EllipseArc { center, major, minor, .. } => {
                let (t, sweep) = self.ellipse_arc_range(e)?;
                round(*center, *major, *minor, t, t + sweep)
            }
            Edge::Hyperbola { center, axis, refdir, a, b, .. } => conic(Conic::Hyperbola { center: *center, axis: *axis, refdir: *refdir, a: *a, b: *b })?,
            Edge::Parabola { apex, axis, refdir, focal, .. } => conic(Conic::Parabola { apex: *apex, axis: *axis, refdir: *refdir, focal: *focal })?,
            Edge::Spline { curve, range, .. } => {
                let mut v = bezier_pieces(curve, range[0].min(range[1]), range[0].max(range[1]), flat)?;
                if range[1] < range[0] {
                    v = v.iter().rev().map(|s| s.reversed()).collect();
                }
                v
            }
            Edge::Helix { .. } => return None,
        };
        let n = v.len();
        v[0].p[0] = flat(a);
        let d = v[n - 1].degree;
        v[n - 1].p[d] = flat(b);
        if reversed {
            v = v.iter().rev().map(|s| s.reversed()).collect();
        }
        Some(v)
    }
}

// the pieces of a plain spline up to degree 3 (or a rational one up to 2) between two parameters. Every control point of a piece is the
// polar form of the spline at the two ends of the piece (de Boor's scheme with a number of its own in every row)
fn bezier_pieces(c: &SplineCurve, lo: f64, hi: f64, flat: &dyn Fn(Vec3) -> P2) -> Option<Vec<Span>> {
    let p = c.degree;
    if !(1..=3).contains(&p) || (p == 3 && c.weights.is_some()) {
        return None;
    }
    let u = c.flat_knots();
    let w = |i: usize| c.weights.as_ref().map_or(1.0, |w| w[i]);
    let cuts = c.steps(lo, hi, 1);
    let mut out = vec![];
    for q in cuts.windows(2) {
        let m = 0.5 * (q[0] + q[1]);
        let k = u[..c.points.len()].iter().rposition(|x| *x <= m)?;
        let polar = |args: &[f64]| -> [f64; 4] {
            let mut d: Vec<[f64; 4]> = (k - p..=k).map(|i| { let (x, w) = (c.points[i], w(i)); [x[0] * w, x[1] * w, x[2] * w, w] }).collect();
            for (r, t) in args.iter().enumerate() {
                for j in 0..p - r {
                    let i = k - p + r + 1 + j;
                    let s = (t - u[i]) / (u[i + p - r] - u[i]);
                    d[j] = std::array::from_fn(|x| d[j][x] * (1.0 - s) + d[j + 1][x] * s);
                }
            }
            d[0]
        };
        let mut s = Span { degree: p, p: [[0.0; 2]; 4], w: [1.0; 4] };
        for i in 0..=p {
            let args: Vec<f64> = (0..p).map(|r| if r < p - i { q[0] } else { q[1] }).collect();
            let x = polar(&args);
            (s.p[i], s.w[i]) = (flat([x[0] / x[3], x[1] / x[3], x[2] / x[3]]), x[3]);
        }
        out.push(s);
    }
    Some(out)
}
