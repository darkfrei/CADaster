// sweep, first half: the path. Pieces in space (lines, arcs, splines), from the edges of a body or the sides of a sketch, are put in order and
// walked by their length; and the frame that carries the profile along it: `left` and `up`, square to each other.
//   flat      the path lies in a plane: `up` is its normal, the section stands square to the path
//   upright   `up` keeps its direction; the path is walked as it is seen from above, its height is carried along
//   square    the section stands square to the path in space and turns about it as little as it can; what is left over when a closed
//             path comes round is spread evenly along it

use crate::curved::Strand;
use crate::geom::{cross3, dot3, sub3};
use crate::model::*;
use crate::outline::Side;
use crate::refusal::Refusal;
use crate::span::Span;
use crate::spline::{gauss, SplineCurve};

use std::cell::RefCell;
use std::collections::HashMap;

type P2 = [f64; 2];

/// a piece of a path; `Curve`: walked from range[0] to range[1] (falling: against the curve)
#[derive(Clone, Debug)]
pub enum PathPiece {
    Line { from: Vec3, to: Vec3 },
    /// less than a whole turn, counter-clockwise about the unit `axis`
    Arc { from: Vec3, to: Vec3, center: Vec3, axis: Vec3 },
    Curve { curve: SplineCurve, range: P2 },
}

#[derive(Debug, Clone)]
pub struct SweepStop {
    pub why: Refusal,
    pub at: Option<Vec3>,
    pub text: String,
}

pub(crate) fn stop<T>(why: Refusal, at: Option<Vec3>, text: impl Into<String>) -> Result<T, SweepStop> {
    Err(SweepStop { why, at, text: text.into() })
}

pub(crate) fn len(v: Vec3) -> f64 {
    dot3(v, v).sqrt()
}
pub(crate) fn along(o: Vec3, v: Vec3, t: f64) -> Vec3 {
    std::array::from_fn(|i| o[i] + t * v[i])
}
pub(crate) fn unit(v: Vec3) -> Vec3 {
    let l = len(v).max(num!(guard.division.solids_at));
    v.map(|x| x / l)
}
// v turned about the unit z by the angle
fn turned(v: Vec3, z: Vec3, a: f64) -> Vec3 {
    let (s, c) = a.sin_cos();
    let (w, k) = (cross3(z, v), dot3(z, v) * (1.0 - c));
    std::array::from_fn(|i| c * v[i] + s * w[i] + k * z[i])
}

/// ends nearer than this are one point (mm)
#[allow(dead_code)] pub(crate) const JOINT: f64 = crate::numbers::DEFAULT.length.same_point.solids_joint_2;
/// tangents that differ by less (radians) run on smoothly
#[allow(dead_code)] pub(crate) const SMOOTH: f64 = crate::numbers::DEFAULT.angle.same_direction.solids_smooth_2;

fn sweep_angle(from: Vec3, to: Vec3, c: Vec3, z: Vec3) -> f64 {
    let (a, b) = (sub3(from, c), sub3(to, c));
    let s = dot3(cross3(a, b), z).atan2(dot3(a, b));
    if s <= num!(angle.full_turn.solids_sweep_angle) { s + std::f64::consts::TAU } else { s }
}

// spans that lie in a plane as one spline in space
fn spline_of(spans: &[Span], lift: &dyn Fn(P2) -> Vec3) -> SplineCurve {
    let (d, n) = (spans[0].degree, spans.len());
    let (mut points, mut weights) = (vec![], vec![]);
    for (i, s) in spans.iter().enumerate() {
        let c = (s.w[0] / s.w[d]).powf(1.0 / d as f64);
        for k in usize::from(i > 0)..=d {
            points.push(lift(s.p[k]));
            weights.push(if k == 0 || k == d { 1.0 } else { s.w[k] / s.w[0] * c.powi(k as i32) });
        }
    }
    let plain = weights.iter().all(|w| *w == 1.0);
    SplineCurve { degree: d, points, weights: (!plain).then_some(weights), knots: (0..=n).map(|k| k as f64).collect(), mults: (0..=n).map(|k| if k == 0 || k == n { d + 1 } else { d }).collect(), closed: false }
}

impl PathPiece {
    pub fn reversed(&self) -> PathPiece {
        match self {
            PathPiece::Line { from, to } => PathPiece::Line { from: *to, to: *from },
            PathPiece::Arc { from, to, center, axis } => PathPiece::Arc { from: *to, to: *from, center: *center, axis: axis.map(|x| -x) },
            PathPiece::Curve { curve, range } => PathPiece::Curve { curve: curve.clone(), range: [range[1], range[0]] },
        }
    }

    pub fn ends(&self) -> [Vec3; 2] {
        match self {
            PathPiece::Line { from, to } | PathPiece::Arc { from, to, .. } => [*from, *to],
            PathPiece::Curve { curve, range } => range.map(|t| curve.point(t)),
        }
    }

    // an arc as a curve
    fn as_curve(&self) -> PathPiece {
        let PathPiece::Arc { from, to, center, axis } = self else { return self.clone() };
        let x = sub3(*from, *center);
        let (r, a) = (len(x), sweep_angle(*from, *to, *center, *axis));
        let (x, y) = (unit(x), unit(cross3(*axis, x)));
        let mut curve = spline_of(&Span::ellipse([0.0; 2], [r, 0.0], [0.0, r], 0.0, a), &|p| along(along(*center, x, p[0]), y, p[1]));
        let n = curve.points.len();
        (curve.points[0], curve.points[n - 1]) = (*from, *to);
        let range = [0.0, curve.knots[curve.knots.len() - 1]];
        PathPiece::Curve { curve, range }
    }
}

impl Body {
    /// an edge as pieces of a path (a whole circle or ellipse: two halves); None: a helix
    pub fn path_pieces(&self, e: EdgeId) -> Option<Vec<PathPiece>> {
        let (a, b) = self.edge_ends(e, false);
        let (from, to) = (self.pos(a), self.pos(b));
        let in_plane = |o: Vec3, z: Vec3, x: Vec3| -> Option<Vec<PathPiece>> {
            let (x, y) = (unit(x), unit(cross3(z, x)));
            let spans = self.edge_spans(e, false, &|p| { let d = sub3(p, o); [dot3(d, x), dot3(d, y)] })?;
            let lift = |p: P2| along(along(o, x, p[0]), y, p[1]);
            let whole = |s: &[Span]| { let curve = spline_of(s, &lift); let range = [0.0, curve.knots[curve.knots.len() - 1]]; PathPiece::Curve { curve, range } };
            Some(if a == b { let (p, q) = spans.split_at(spans.len() / 2); vec![whole(p), whole(q)] } else { vec![whole(&spans)] })
        };
        Some(match &self.edges[e.0 as usize] {
            Edge::Line { .. } => vec![PathPiece::Line { from, to }],
            Edge::Circle { center, axis, .. } => {
                let far: Vec3 = std::array::from_fn(|i| 2.0 * center[i] - from[i]);
                vec![PathPiece::Arc { from, to: far, center: *center, axis: *axis }, PathPiece::Arc { from: far, to, center: *center, axis: *axis }]
            }
            Edge::Arc { center, axis, .. } => vec![PathPiece::Arc { from, to, center: *center, axis: *axis }],
            Edge::Ellipse { center, major, minor, .. } | Edge::EllipseArc { center, major, minor, .. } => in_plane(*center, unit(cross3(*major, *minor)), *major)?,
            Edge::Parabola { apex, axis, refdir, .. } => in_plane(*apex, *axis, *refdir)?,
            Edge::Hyperbola { center, axis, refdir, .. } => in_plane(*center, *axis, *refdir)?,
            Edge::Spline { curve, range, .. } if a == b => {
                let m = 0.5 * (range[0] + range[1]);
                vec![PathPiece::Curve { curve: (**curve).clone(), range: [range[0], m] }, PathPiece::Curve { curve: (**curve).clone(), range: [m, range[1]] }]
            }
            Edge::Spline { curve, range, .. } => vec![PathPiece::Curve { curve: (**curve).clone(), range: *range }],
            Edge::Helix { .. } => return None,
        })
    }

    /// edges in any order as one path; is it closed
    pub fn path_along(&self, edges: &[EdgeId]) -> Result<(Vec<PathPiece>, bool), SweepStop> {
        let mut left = vec![];
        for (i, e) in edges.iter().enumerate() {
            if e.0 as usize >= self.edges.len() {
                return stop(Refusal::NoSuchEdge, None, format!("there is no edge {}", e.0));
            }
            if edges[..i].contains(e) {
                return stop(Refusal::EdgeRepeated, None, format!("edge {} is named twice", e.0));
            }
            let Some(p) = self.path_pieces(*e) else { return stop(Refusal::Unsupported, None, format!("edge {} is a screw line: no path yet", e.0)) };
            left.push(p);
        }
        in_order(left)
    }
}

/// chains of pieces in any order and way round, laid end to end
pub fn in_order(mut left: Vec<Vec<PathPiece>>) -> Result<(Vec<PathPiece>, bool), SweepStop> {
    if left.is_empty() {
        return stop(Refusal::TooFewPoints, None, "the path is empty");
    }
    let near = |a: Vec3, b: Vec3| len(sub3(a, b)) <= num!(length.same_point.solids_joint_2);
    let ends = |p: &[PathPiece]| [p[0].ends()[0], p[p.len() - 1].ends()[1]];
    let back = |p: Vec<PathPiece>| -> Vec<PathPiece> { p.iter().rev().map(PathPiece::reversed).collect() };
    let mut out = left.remove(0);
    while !left.is_empty() {
        let [a, b] = ends(&out);
        let meets = |x: Vec3| left.iter().filter(|p| ends(p).iter().any(|e| near(*e, x))).count();
        if near(a, b) || meets(b) > 1 || meets(a) > 1 {
            let at = if near(a, b) || meets(b) > 1 { b } else { a };
            return stop(Refusal::Pieces, Some(at), "the path branches there, or closes before all of it is used: it must be one line from end to end");
        }
        if let Some(i) = left.iter().position(|p| ends(p).iter().any(|e| near(*e, b))) {
            let p = left.remove(i);
            out.extend(if near(ends(&p)[0], b) { p } else { back(p) });
        } else if let Some(i) = left.iter().position(|p| ends(p).iter().any(|e| near(*e, a))) {
            let p = left.remove(i);
            let p = if near(ends(&p)[1], a) { p } else { back(p) };
            out.splice(0..0, p);
        } else {
            return stop(Refusal::Pieces, Some(ends(&left[0])[0]), "the pieces of the path do not hang together: one begins there, and no other ends there");
        }
    }
    let [a, b] = ends(&out);
    Ok((out, near(a, b)))
}

/// the sides of a drawing (as in `Outline::Bent`) on a plane, from `start` on, as pieces of a path. Curves that run on smoothly are one piece
pub fn path_of_sides(start: P2, sides: &[Side], origin: Vec3, x: Vec3, y: Vec3) -> Vec<PathPiece> {
    let lift = |p: P2| along(along(origin, x, p[0]), y, p[1]);
    let z = cross3(x, y);
    let (mut at, mut out) = (start, vec![]);
    let mut run: Vec<Span> = vec![];
    let flush = |run: &mut Vec<Span>, out: &mut Vec<PathPiece>| {
        if run.is_empty() {
            return;
        }
        let s = Strand { spans: std::mem::take(run) };
        let curve = s.curve().map_or_else(|_| spline_of(&s.spans, &lift), |c| c.mapped(&|p| lift([p[0], p[1]])));
        let range = [curve.knots[0], curve.knots[curve.knots.len() - 1]];
        out.push(PathPiece::Curve { curve, range });
    };
    for s in sides {
        match s {
            Side::Curve(c) => {
                let c = c.with_ends(at, c.end());
                if !run.is_empty() && !(Strand { spans: run.clone() }).goes_on(&c) {
                    flush(&mut run, &mut out);
                }
                run.push(c);
                at = c.end();
            }
            Side::Line(to) => {
                flush(&mut run, &mut out);
                out.push(PathPiece::Line { from: lift(at), to: lift(*to) });
                at = *to;
            }
            Side::Arc { to, center, ccw } => {
                flush(&mut run, &mut out);
                out.push(PathPiece::Arc { from: lift(at), to: lift(*to), center: lift(*center), axis: if *ccw { z } else { z.map(|v| -v) } });
                at = *to;
            }
        }
    }
    flush(&mut run, &mut out);
    out
}

/// how the profile is kept along the path
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Keep {
    /// square where the path is flat, or smooth in space
    #[default]
    Square,
    Upright,
}

// ---------------------------------------------------------------- a piece, walked by its length

pub(crate) struct Walk {
    pub piece: PathPiece,
    /// the length: in space, or as seen along `up`
    pub l: f64,
    // (parameter, length up to there)
    table: Vec<P2>,
    // seen along this direction
    up: Option<Vec3>,
    rule: Vec<P2>,
    /// where some derivative jumps, by the length (without the ends)
    pub knots: Vec<f64>,
    // square in space: frames at even steps
    frames: Vec<Vec3>,
    // angle by which a closed path is made to fit, at the start and per mm
    roll: P2,
    // places that were asked for: walls that stand side by side ask for the same ones
    known: RefCell<HashMap<u64, Stand>>,
}

// point and derivative of a spline, beyond the ends of its range on the curve of its first or last span
fn flow(c: &SplineCurve, t: f64) -> (Vec3, Vec3) {
    let u = c.flat_knots();
    let (p, n) = (c.degree, c.points.len());
    if t >= u[p] && t <= u[n] {
        return c.quick(&u, t);
    }
    let mut k = if t < u[p] { p } else { n - 1 };
    while k > p && u[k] == u[k + 1] {
        k -= 1;
    }
    while u[k] == u[k + 1] {
        k += 1;
    }
    let mut q: Vec<[f64; 4]> = (k - p..=k).map(|i| { let w = c.weights.as_ref().map_or(1.0, |w| w[i]); let x = c.points[i]; [x[0] * w, x[1] * w, x[2] * w, w] }).collect();
    let mut d = [0.0; 4];
    for r in 1..=p {
        for j in (r..=p).rev() {
            let (lo, hi) = (u[k - p + j], u[k + 1 + j - r]);
            if r == p {
                d = std::array::from_fn(|i| p as f64 * (q[j][i] - q[j - 1][i]) / (hi - lo));
            }
            let a = (t - lo) / (hi - lo);
            q[j] = std::array::from_fn(|i| (1.0 - a) * q[j - 1][i] + a * q[j][i]);
        }
    }
    let x = q[p];
    let at: Vec3 = std::array::from_fn(|i| x[i] / x[3]);
    (at, std::array::from_fn(|i| (d[i] - d[3] * at[i]) / x[3]))
}

/// a place of the path: the point, the direction, and left and up of the profile
#[derive(Clone, Copy, Debug)]
pub(crate) struct Stand {
    pub p: Vec3,
    pub t: Vec3,
    pub left: Vec3,
    pub up: Vec3,
}

impl Walk {
    fn new(piece: &PathPiece, up: Option<Vec3>) -> Walk {
        let rule: Vec<P2> = gauss(12).iter().map(|g| [g.0, g.1]).collect();
        let mut w = Walk { piece: piece.clone(), l: 0.0, table: vec![], up, rule, knots: vec![], frames: vec![], roll: [0.0; 2], known: RefCell::default() };
        if let PathPiece::Curve { curve, range } = piece {
            let mut cuts: Vec<f64> = curve.breaks().into_iter().filter(|k| *k > range[0].min(range[1]) && *k < range[0].max(range[1])).collect();
            cuts.extend(range);
            cuts.sort_by(f64::total_cmp);
            cuts.dedup_by(|a, b| *a - *b < num!(param.range_end.solids_exact));
            if range[1] < range[0] {
                cuts.reverse();
            }
            w.table.push([cuts[0], 0.0]);
            for (i, c) in cuts.windows(2).enumerate() {
                if i > 0 {
                    w.knots.push(w.table[w.table.len() - 1][1]);
                }
                for k in 0..int!(samples.along.solids_new) {
                    let (a, b) = (c[0] + (c[1] - c[0]) * k as f64 / 8.0, if k == 7 { c[1] } else { c[0] + (c[1] - c[0]) * (k + 1) as f64 / 8.0 });
                    let l = w.table[w.table.len() - 1][1] + w.stretch(a, b);
                    w.table.push([b, l]);
                }
            }
            w.l = w.table[w.table.len() - 1][1];
        } else {
            w.l = match piece {
                PathPiece::Arc { from, to, center, axis } => len(sub3(*from, *center)) * sweep_angle(*from, *to, *center, *axis),
                p => { let [a, b] = p.ends(); len(w.seen(sub3(b, a))) }
            };
        }
        w
    }

    pub fn up(&self) -> Option<Vec3> {
        self.up
    }

    // a direction without its part along `up`
    fn seen(&self, v: Vec3) -> Vec3 {
        self.up.map_or(v, |u| along(v, u, -dot3(u, v)))
    }

    fn stretch(&self, a: f64, b: f64) -> f64 {
        let PathPiece::Curve { curve, .. } = &self.piece else { return 0.0 };
        let (m, h) = (0.5 * (a + b), 0.5 * (b - a));
        self.rule.iter().map(|[x, w]| w * len(self.seen(flow(curve, m + h * x).1))).sum::<f64>() * h.abs()
    }

    /// the point at the length s and the direction there (both in space). Beyond its ends the piece goes on as what it is: a line, an arc,
    /// the curve of its last span
    pub fn at(&self, s: f64) -> (Vec3, Vec3) {
        match &self.piece {
            PathPiece::Line { from, to } => (if s == self.l { *to } else { along(*from, sub3(*to, *from), s / self.l) }, unit(sub3(*to, *from))),
            PathPiece::Arc { from, to, center, axis } => {
                let x = sub3(*from, *center);
                let v = turned(x, *axis, s / len(x));
                (if s == 0.0 { *from } else if s == self.l { *to } else { along(*center, v, 1.0) }, unit(cross3(*axis, v)))
            }
            PathPiece::Curve { curve, range } => {
                let way = if range[1] < range[0] { -1.0 } else { 1.0 };
                let k = self.table.partition_point(|t| t[1] < s).clamp(1, self.table.len() - 1);
                let ([a, la], [b, lb]) = (self.table[k - 1], self.table[k]);
                let mut t = a + (b - a) * ((s - la) / (lb - la)).clamp(0.0, 1.0);
                if s == 0.0 {
                    t = range[0];
                } else if s == self.l {
                    t = range[1];
                } else if s < 0.0 || s > self.l {
                    let (from, gone) = if s < 0.0 { (range[0], s) } else { (range[1], s - self.l) };
                    t = from + way * gone / len(self.seen(flow(curve, from).1)).max(num!(guard.division.solids_at));
                    for _ in 0..int!(steps.newton.solids_at) {
                        let d = way * gone - self.stretch(from, t) * (t - from).signum();
                        t += d / len(self.seen(flow(curve, t).1)).max(num!(guard.division.solids_at));
                        if d.abs() < num!(iterate.param_still.solids_at) {
                            break;
                        }
                    }
                } else {
                    for _ in 0..int!(steps.newton.solids_at) {
                        let d = (s - la - self.stretch(a, t)) / len(self.seen(flow(curve, t).1)).max(num!(guard.division.solids_at));
                        t = if way > 0.0 { (t + d).clamp(a, b) } else { (t - d).clamp(b, a) };
                        if d.abs() < num!(iterate.param_still.solids_at) * (1.0 + t.abs()) {
                            break;
                        }
                    }
                }
                let (p, d) = flow(curve, t);
                (p, unit(d.map(|x| way * x)))
            }
        }
    }

    /// point and frame at the length s
    pub fn stand(&self, s: f64) -> Stand {
        if matches!(self.piece, PathPiece::Line { .. }) && self.up.is_some() {
            return self.stand_new(s);
        }
        if let Some(f) = self.known.borrow().get(&s.to_bits()) {
            return *f;
        }
        let f = self.stand_new(s);
        let mut k = self.known.borrow_mut();
        if k.len() > int!(limit.most.solids_stand) {
            k.clear();
        }
        k.insert(s.to_bits(), f);
        f
    }

    fn stand_new(&self, s: f64) -> Stand {
        let (p, t) = self.at(s);
        let Some(up) = self.up else {
            let (left, up) = self.square(s, t);
            return Stand { p, t, left, up };
        };
        let t = unit(self.seen(t));
        Stand { p, t, left: cross3(up, t), up }
    }

    // the frame that turns least: from the nearest step before one step of a double reflection
    fn square(&self, s: f64, t: Vec3) -> (Vec3, Vec3) {
        let n = self.frames.len() - 1;
        let k = ((s / self.l * n as f64).max(0.0) as usize).min(n - 1);
        let from = self.l * k as f64 / n as f64;
        let left = if (s - from).abs() <= num!(length.same_point.solids_square) * self.l { self.frames[k] } else { carried(self.at(from), self.at(s), self.frames[k]) };
        let left = turned(left, t, self.roll[0] + self.roll[1] * s);
        (left, cross3(t, left))
    }
}

// a direction square to the path at one place, carried to another near it (Wang and others: double reflection)
fn carried((p, t): (Vec3, Vec3), (q, u): (Vec3, Vec3), r: Vec3) -> Vec3 {
    let v = sub3(q, p);
    let c = dot3(v, v);
    if c < num!(square.zero.solids) {
        return unit(along(r, u, -dot3(r, u)));
    }
    let (r1, t1) = (along(r, v, -2.0 / c * dot3(v, r)), along(t, v, -2.0 / c * dot3(v, t)));
    let w = sub3(u, t1);
    let d = dot3(w, w);
    let r2 = if d < num!(square.zero.solids) { r1 } else { along(r1, w, -2.0 / d * dot3(w, r1)) };
    unit(along(r2, u, -dot3(r2, u)))
}

// ---------------------------------------------------------------- the whole path

pub(crate) struct Path {
    pub walks: Vec<Walk>,
    pub closed: bool,
    pub flat: bool,
    /// is there a corner at the start of piece i (0: the seam of a closed path)
    pub sharp: Vec<bool>,
}

/// frames of the path as `sweep` lays them. Closed paths run counter-clockwise seen against `up`, so that left is inside
pub(crate) fn path(pieces: &[PathPiece], closed: bool, up: Option<Vec3>, keep: Keep) -> Result<Path, SweepStop> {
    let n = pieces.len();
    if n == 0 {
        return stop(Refusal::TooFewPoints, None, "the path is empty");
    }
    for (i, p) in pieces.iter().enumerate() {
        let [a, b] = p.ends();
        let next = pieces[(i + 1) % n].ends()[0];
        if (closed || i + 1 < n) && !(len(sub3(b, next)) <= num!(length.same_point.solids_joint_2)) {
            return stop(Refusal::NotClosed, Some(b), "the path is broken there");
        }
        if matches!(p, PathPiece::Line { .. }) && !(len(sub3(a, b)) > num!(length.same_point.solids_joint_2)) {
            return stop(Refusal::ZeroLengthSide, Some(a), "a piece of the path has no length");
        }
    }
    let plain: Vec<Walk> = pieces.iter().map(|p| Walk::new(p, None)).collect();
    let dots: Vec<Vec3> = plain.iter().flat_map(|w| (0..int!(samples.along.solids_path)).map(|k| w.at(w.l * f64::from(k) / 32.0).0)).chain([plain[n - 1].at(plain[n - 1].l).0]).collect();
    let mid: Vec3 = std::array::from_fn(|i| dots.iter().map(|p| p[i]).sum::<f64>() / dots.len() as f64);
    let size = dots.iter().map(|p| len(sub3(*p, mid))).fold(0.0, f64::max);
    // the plane: by the triangle of three points of it that is largest
    let far = dots.iter().copied().max_by(|a, b| len(sub3(*a, mid)).total_cmp(&len(sub3(*b, mid)))).unwrap_or(mid);
    let side = dots.iter().map(|p| cross3(sub3(far, mid), sub3(*p, mid))).max_by(|a, b| len(*a).total_cmp(&len(*b))).unwrap_or([0.0; 3]);
    let straight = len(side) <= num!(length.zero_edge.solids_path_breaks) * size * size.max(1.0);
    let wish = up.map(unit);
    let normal = unit(side);
    let plane = !straight && dots.iter().all(|p| dot3(sub3(*p, mid), normal).abs() <= num!(length.lies_on.solids_path));
    let toward = |z: Vec3| -> Vec3 {
        // the side of the plane that looks along the wish, else upwards, else to the back, else to the right
        let w = wish.map(|w| dot3(w, z)).filter(|d| d.abs() > num!(angle.parallel.solids_path)).or_else(|| [2, 1, 0].iter().map(|i| z[*i]).find(|d| d.abs() > num!(angle.parallel.solids_path))).unwrap_or(1.0);
        if w < 0.0 { z.map(|x| -x) } else { z }
    };
    let t0 = plain[0].at(0.0).1;
    // a line has no plane: up as near to the wish (or Z) as it can
    let beside = || {
        let w = wish.unwrap_or([0.0, 0.0, 1.0]);
        let v = along(w, t0, -dot3(w, t0));
        if len(v) > num!(guard.direction.solids_boxes) { unit(v) } else { let v: Vec3 = if t0[1].abs() < num!(angle.limit.solids_path) { [0.0, 1.0, 0.0] } else { [1.0, 0.0, 0.0] }; unit(along(v, t0, -dot3(v, t0))) }
    };
    let flat_up = if straight { Some(beside()) } else if plane { Some(toward(normal)) } else { None };
    let up = match (keep, flat_up) {
        (Keep::Upright, _) => {
            let w = wish.unwrap_or([0.0, 0.0, 1.0]);
            match flat_up {
                Some(f) if len(cross3(f, w)) < num!(angle.parallel.solids_path) => (Some(f), true),
                _ => (Some(w), false),
            }
        }
        (_, Some(f)) => (Some(f), true),
        _ => (None, false),
    };
    let (up, flat) = up;
    // closed: counter-clockwise about up; a curve that closes by itself in two halves
    let mut pieces = pieces.to_vec();
    if let ([PathPiece::Curve { curve, range }], true) = (&pieces[..], closed) {
        let half = 0.5 * (range[0] + range[1]);
        let m = curve.breaks().into_iter().min_by(|a, b| (a - half).abs().total_cmp(&(b - half).abs())).filter(|m| (m - half).abs() < num!(param.inside.solids_path) * (range[1] - range[0]).abs()).unwrap_or(half);
        pieces = vec![PathPiece::Curve { curve: curve.clone(), range: [range[0], m] }, PathPiece::Curve { curve: curve.clone(), range: [m, range[1]] }];
    }
    let n = pieces.len();
    if closed {
        let z = up.unwrap_or_else(|| toward(normal));
        let turn: f64 = dots.windows(2).map(|w| dot3(cross3(sub3(w[0], mid), sub3(w[1], mid)), z)).sum();
        if turn < 0.0 {
            pieces = pieces.iter().rev().map(PathPiece::reversed).collect();
        }
    }
    let mut walks: Vec<Walk> = pieces.iter().map(|p| if flat { Walk::new(p, up) } else { Walk::new(&p.as_curve(), up) }).collect();
    if up.is_some() && !flat {
        for w in &walks {
            for k in 0..=int!(samples.along.solids_path) {
                let (p, t) = w.at(w.l * f64::from(k) / int!(samples.along.solids_path, usize) as f64);
                if len(w.seen(t)) < num!(guard.direction.solids_path) {
                    return stop(Refusal::Unsupported, Some(p), "the path climbs so steeply there that an upright section would be squeezed flat: without upright it stands square to the path");
                }
            }
        }
    }
    let mut sharp = vec![false; n];
    for i in 0..n {
        if i == 0 && !closed {
            continue;
        }
        let (a, b) = (&walks[(i + n - 1) % n], &walks[i]);
        let (p, s) = a.at(a.l);
        let (s, t) = (unit(a.seen(s)), unit(b.seen(b.at(0.0).1)));
        let turn = len(cross3(s, t)).atan2(dot3(s, t));
        sharp[i] = turn > num!(angle.same_direction.solids_smooth_2);
        if turn > num!(angle.limit.solids_path_2) {
            return stop(Refusal::SelfOverlap, Some(p), "the path turns back on itself there");
        }
        if sharp[i] && up.is_none() {
            return stop(Refusal::Unsupported, Some(p), "the path has a sharp corner there and does not lie in one plane: round it, or keep the section upright (then corners are joined)");
        }
    }
    if up.is_none() {
        // the frame from piece to piece
        let mut left = unit(cross3(beside(), t0));
        let first = left;
        for w in walks.iter_mut() {
            let m = 64.max(int!(samples.along.solids_path, usize) * (w.knots.len() + 1));
            left = unit(along(left, w.at(0.0).1, -dot3(left, w.at(0.0).1)));
            let mut frames = vec![left];
            let mut a = w.at(0.0);
            for k in 1..=m {
                let b = w.at(w.l * k as f64 / m as f64);
                left = carried(a, b, left);
                frames.push(left);
                a = b;
            }
            w.frames = frames;
        }
        if closed {
            let t = walks[0].at(0.0).1;
            let off = dot3(cross3(left, first), t).atan2(dot3(left, first));
            let whole: f64 = walks.iter().map(|w| w.l).sum();
            let mut gone = 0.0;
            for w in walks.iter_mut() {
                w.roll = [off * gone / whole, off / whole];
                gone += w.l;
            }
        }
    }
    Ok(Path { walks, closed, flat, sharp })
}

/// where a path goes through a plane squarely: the point, and the directions to the right of the path and up there
#[derive(Clone, Copy, Debug)]
pub struct PathCrossing {
    pub point: Vec3,
    pub right: Vec3,
    pub up: Vec3,
}

/// the place where the path goes through the plane squarely (within half a degree), the one nearest to `near`; None: nowhere
pub fn path_crossing(pieces: &[PathPiece], closed: bool, up: Option<Vec3>, keep: Keep, origin: Vec3, normal: Vec3, near: Vec3) -> Result<Option<PathCrossing>, SweepStop> {
    let p = path(pieces, closed, up, keep)?;
    let z = unit(normal);
    let mut best: Option<(f64, PathCrossing)> = None;
    for w in &p.walks {
        let height = |s: f64| dot3(sub3(w.at(s).0, origin), z);
        let mut roots = vec![];
        for k in 0..int!(samples.grid.solids_path_crossing) {
            let (a, b) = (w.l * f64::from(k) / 256.0, w.l * f64::from(k + 1) / 256.0);
            let (ha, hb) = (height(a), height(b));
            if ha.abs() <= num!(iterate.residual.solids) {
                roots.push(a);
            }
            if hb.abs() <= num!(iterate.residual.solids) {
                roots.push(b);
            }
            if ha * hb < 0.0 {
                let (mut a, mut b) = (a, b);
                for _ in 0..int!(steps.bisection.solids_back) {
                    let m = 0.5 * (a + b);
                    if height(m) * ha > 0.0 { a = m } else { b = m }
                }
                roots.push(0.5 * (a + b));
            }
        }
        for s in roots {
            let f = w.stand(s);
            if len(cross3(f.t, z)) > num!(angle.parallel.solids_path_crossing) {
                continue;
            }
            let d = len(sub3(f.p, near));
            if best.as_ref().is_none_or(|b| d < b.0) {
                best = Some((d, PathCrossing { point: f.p, right: f.left.map(|x| -x), up: f.up }));
            }
        }
    }
    Ok(best.map(|b| b.1))
}

/// the corners between two lines made round with the radius `r` (a bent pipe); corners beside arcs and curves stay as they are
pub fn round_corners(pieces: &[PathPiece], closed: bool, r: f64) -> Result<Vec<PathPiece>, SweepStop> {
    if !(r > 0.0 && r.is_finite()) {
        return stop(Refusal::NotPositive, None, "the radius must be over 0");
    }
    let n = pieces.len();
    let mut cut = vec![[0.0f64; 2]; n];
    let mut arcs: Vec<Option<PathPiece>> = vec![None; n];
    for i in 0..n {
        let j = (i + 1) % n;
        let ((PathPiece::Line { from: a, to: p }, PathPiece::Line { to: b, .. }), true) = ((&pieces[i], &pieces[j]), i != j && (closed || j > 0)) else { continue };
        let (s, t) = (unit(sub3(*p, *a)), unit(sub3(*b, *p)));
        let z = cross3(s, t);
        let turn = len(z).atan2(dot3(s, t));
        if turn <= num!(angle.same_direction.solids_smooth_2) {
            continue;
        }
        let d = r * (0.5 * turn).tan();
        let (z, from, to) = (unit(z), along(*p, s, -d), along(*p, t, d));
        (cut[i][1], cut[j][0]) = (d, d);
        arcs[i] = Some(PathPiece::Arc { from, to, center: along(from, cross3(z, s), r), axis: z });
    }
    let mut out = vec![];
    for i in 0..n {
        let PathPiece::Line { from, to } = &pieces[i] else { out.push(pieces[i].clone()); continue };
        let l = len(sub3(*to, *from));
        let left = l - cut[i][0] - cut[i][1];
        if left < -num!(length.same_point.solids_joint_2) {
            return stop(Refusal::RoundTooLarge, Some(*from), format!("corners round with {r} mm do not fit on that line of the path: it is {l:.3} mm long, and they take {:.3}", l - left));
        }
        let d = unit(sub3(*to, *from));
        if left > num!(length.same_point.solids_joint_2) {
            let (a, b) = (if cut[i][0] > 0.0 { along(*from, d, cut[i][0]) } else { *from }, if cut[i][1] > 0.0 { along(*to, d, -cut[i][1]) } else { *to });
            out.push(PathPiece::Line { from: a, to: b });
        }
        out.extend(arcs[i].take());
    }
    Ok(out)
}

/// the lines, arcs and curves of a drawing in any order as one path on a plane, each given by its start and its side; is it closed
pub fn path_of_lines(mut left: Vec<(P2, Side)>, origin: Vec3, x: Vec3, y: Vec3) -> Result<(Vec<PathPiece>, bool), SweepStop> {
    let end = |s: &(P2, Side)| match &s.1 {
        Side::Line(t) | Side::Arc { to: t, .. } => *t,
        Side::Curve(c) => c.end(),
    };
    let back = |s: (P2, Side)| -> (P2, Side) {
        let e = end(&s);
        (e, match s.1 {
            Side::Line(_) => Side::Line(s.0),
            Side::Arc { center, ccw, .. } => Side::Arc { to: s.0, center, ccw: !ccw },
            Side::Curve(c) => Side::Curve(c.reversed()),
        })
    };
    let near = |a: P2, b: P2| crate::geom::dist(a, b) <= num!(length.same_point.solids_joint_2);
    let lift = |p: P2| along(along(origin, x, p[0]), y, p[1]);
    if left.is_empty() {
        return stop(Refusal::TooFewPoints, None, "the path is empty");
    }
    let mut out = vec![left.remove(0)];
    while !left.is_empty() {
        let (a, b) = (out[0].0, end(&out[out.len() - 1]));
        let meets = |p: P2| left.iter().filter(|s| near(s.0, p) || near(end(s), p)).count();
        if near(a, b) || meets(a) > 1 || meets(b) > 1 {
            return stop(Refusal::Pieces, Some(lift(if near(a, b) || meets(b) > 1 { b } else { a })), "the path branches there, or closes before all of it is used: it must be one line from end to end");
        }
        if let Some(i) = left.iter().position(|s| near(s.0, b) || near(end(s), b)) {
            let s = left.remove(i);
            out.push(if near(s.0, b) { s } else { back(s) });
        } else if let Some(i) = left.iter().position(|s| near(s.0, a) || near(end(s), a)) {
            let s = left.remove(i);
            out.insert(0, if near(end(&s), a) { s } else { back(s) });
        } else {
            return stop(Refusal::Pieces, Some(lift(left[0].0)), "the lines of the path do not hang together: one begins there, and no other ends there");
        }
    }
    let closed = near(out[0].0, end(&out[out.len() - 1]));
    // (a curve is not begun in its middle: from a joint where it does not run on, if there is one)
    if closed {
        let goes = |i: usize| match (&out[(i + out.len() - 1) % out.len()].1, &out[i].1) {
            (Side::Curve(a), Side::Curve(b)) => Strand { spans: vec![*a] }.goes_on(b),
            _ => false,
        };
        if let Some(i) = (0..out.len()).find(|i| !goes(*i)) {
            out.rotate_left(i);
        }
    }
    let start = out[0].0;
    Ok((path_of_sides(start, &out.into_iter().map(|s| s.1).collect::<Vec<_>>(), origin, x, y), closed))
}
