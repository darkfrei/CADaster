// loft, first half: which point of one section goes to which point of the next. Every section is a ring of parts (lines, arcs,
// curves) measured by its length; a place on it is a fraction of that length. Corners of sections that follow each other are
// matched where they lie alike (each section seen in its own box), in order round the ring and at the least cost (dynamic programming);
// a corner without a partner goes to the place that lies between its neighbours in the same proportion. So sections may have different
// numbers of sides. What comes out are tracks: one place on every section.

use crate::curved::{parts, Kind, Part, Strand};
use crate::geom::{cross3, dist, dot3, sub3};
use crate::model::Vec3;
use crate::outline::{Outline, Side};
use crate::refusal::Refusal;
use crate::span::Span;
use crate::spline::gauss;
use crate::{plane, space};

type P2 = [f64; 2];

/// tangents that differ by less (radians) run on smoothly
#[allow(dead_code)] pub(crate) const SMOOTH: f64 = crate::numbers::DEFAULT.angle.same_direction.solids_smooth;

/// what two parts of a ring do where they meet
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Mark {
    /// a corner; the sign: outwards or inwards
    Hard(bool),
    /// one curve ends, another one goes on smoothly
    Soft,
    /// nothing of the section itself: a place that only another section has
    Through,
}

/// a place where something changes
#[derive(Clone, Debug)]
pub(crate) struct Joint {
    pub at: f64,
    pub mark: Mark,
    /// a tie given by the user, by its number
    pub tie: Option<usize>,
}

// the lengths along a curve: (span, parameter, length up to there)
#[derive(Clone, Debug)]
struct Meter {
    steps: Vec<(usize, f64, f64)>,
}

/// one section, ready to be walked by its length
pub(crate) struct Ring {
    pub parts: Vec<Part>,
    // the length before every part, and in the end the whole
    from: Vec<f64>,
    meters: Vec<Option<Meter>>,
    // does part i only go on with the curve of the one before
    same: Vec<bool>,
    pub joints: Vec<Joint>,
    /// into space: a point, its two axes; the normal looks along the way of the loft
    pub o: Vec3,
    pub x: Vec3,
    pub y: Vec3,
    pub n: Vec3,
    // the box it is seen in: middle, axes in the plane that turn as little as they can from section to section, half sizes
    mid: Vec3,
    e: [Vec3; 2],
    half: [f64; 2],
}

/// point, unit tangent, curvature (to the left above 0)
#[derive(Clone, Copy)]
pub(crate) struct Here {
    pub p: P2,
    pub t: P2,
    pub k: f64,
}

// unlike plane::unit: the length (hypot) is taken as at least guard.division.solids_at, so zero gives zero.
fn unit2(v: P2) -> P2 {
    let l = plane::len(v).max(num!(guard.division.solids_at));
    [v[0] / l, v[1] / l]
}

fn speed(s: &Span, t: f64) -> f64 {
    let d = s.jet(t)[1];
    plane::len(d)
}

fn stretch(s: &Span, a: f64, b: f64, rule: &[(f64, f64)]) -> f64 {
    let (m, h) = (0.5 * (a + b), 0.5 * (b - a));
    rule.iter().map(|(x, w)| w * speed(s, m + h * x)).sum::<f64>() * h
}

impl Meter {
    fn new(c: &Strand) -> Meter {
        let rule = gauss(12);
        let mut steps = vec![(0, 0.0, 0.0)];
        let mut l = 0.0;
        for (i, s) in c.spans.iter().enumerate() {
            for k in 0..int!(samples.along.solids_new) {
                let (a, b) = (k as f64 / 8.0, (k + 1) as f64 / 8.0);
                l += stretch(s, a, b, &rule);
                steps.push((i, b, l));
            }
        }
        Meter { steps }
    }

    fn len(&self) -> f64 {
        self.steps[self.steps.len() - 1].2
    }

    // where the length l is reached
    fn find(&self, c: &Strand, l: f64, rule: &[(f64, f64)]) -> (usize, f64) {
        let k = self.steps.partition_point(|s| s.2 < l).clamp(1, self.steps.len() - 1);
        let (hi, lo) = (self.steps[k], self.steps[k - 1]);
        let (a, b) = (if lo.0 == hi.0 { lo.1 } else { 0.0 }, hi.1);
        let (i, want) = (hi.0, l - lo.2);
        let mut t = a + (b - a) * (want / (hi.2 - lo.2).max(num!(guard.division.solids_at))).clamp(0.0, 1.0);
        for _ in 0..int!(steps.newton.solids_find) {
            let d = (want - stretch(&c.spans[i], a, t, rule)) / speed(&c.spans[i], t).max(num!(guard.division.solids_at));
            t = (t + d).clamp(a, b);
            if d.abs() < num!(iterate.param_still.solids_at) {
                break;
            }
        }
        (i, t)
    }
}

/// a side as spans
pub(crate) fn spans_of(p: &Part) -> Vec<Span> {
    match &p.kind {
        Kind::Line => vec![Span::line(p.from, p.to)],
        Kind::Curve(s) => s.spans.clone(),
        Kind::Arc(c, ccw) => {
            let (s, r) = sweep_of(p, *c, *ccw);
            let t = (p.from[1] - c[1]).atan2(p.from[0] - c[0]);
            if *ccw { Span::ellipse(*c, [r, 0.0], [0.0, r], t, t + s) } else { Span::ellipse(*c, [r, 0.0], [0.0, -r], -t, -t + s) }
        }
    }
}

/// the sweep of an arc, above 0, and its radius
pub(crate) fn sweep_of(p: &Part, c: P2, ccw: bool) -> (f64, f64) {
    (crate::arcs::Arc2::new(p.from, p.to, c, ccw).dth.abs(), 0.5 * (dist(c, p.from) + dist(c, p.to)))
}

fn long(p: &Part, m: &Option<Meter>) -> f64 {
    match &p.kind {
        Kind::Line => dist(p.from, p.to),
        Kind::Arc(c, ccw) => {
            let (s, r) = sweep_of(p, *c, *ccw);
            s * r
        }
        Kind::Curve(_) => m.as_ref().map_or(0.0, Meter::len),
    }
}

// the direction in which an arc leaves the point q
fn round(c: P2, q: P2, ccw: bool) -> P2 {
    let d = unit2([q[0] - c[0], q[1] - c[1]]);
    if ccw { [-d[1], d[0]] } else { [d[1], -d[0]] }
}

// the tangent, also at an end where the speed is nothing
fn way_at(s: &Span, t: f64) -> P2 {
    if t <= 0.0 { s.way(false) } else if t >= 1.0 { s.way(true) } else { s.jet(t)[1] }
}

fn here(p: &Part, m: &Option<Meter>, f: f64, rule: &[(f64, f64)]) -> Here {
    match &p.kind {
        Kind::Line => Here { p: plane::mix(p.from, p.to, f), t: unit2([p.to[0] - p.from[0], p.to[1] - p.from[1]]), k: 0.0 },
        Kind::Arc(c, ccw) => {
            let (s, r) = sweep_of(p, *c, *ccw);
            let sign = if *ccw { 1.0 } else { -1.0 };
            let (sn, cs) = (sign * s * f).sin_cos();
            let d = [p.from[0] - c[0], p.from[1] - c[1]];
            let q = if f == 0.0 { p.from } else if f == 1.0 { p.to } else { [c[0] + d[0] * cs - d[1] * sn, c[1] + d[0] * sn + d[1] * cs] };
            Here { p: q, t: round(*c, q, *ccw), k: sign / r }
        }
        Kind::Curve(c) => {
            let (i, t) = m.as_ref().map_or((0, 0.0), |m| if f <= 0.0 { (0, 0.0) } else if f >= 1.0 { (c.spans.len() - 1, 1.0) } else { m.find(c, f * m.len(), rule) });
            let s = &c.spans[i];
            Here { p: if f == 0.0 { p.from } else if f == 1.0 { p.to } else { s.at(t) }, t: unit2(way_at(s, t)), k: s.curvature(t) }
        }
    }
}

// a piece of a part between two fractions of its length
fn piece(p: &Part, m: &Option<Meter>, a: f64, b: f64, rule: &[(f64, f64)]) -> Part {
    if a <= 0.0 && b >= 1.0 {
        return p.clone();
    }
    let (from, to) = (here(p, m, a, rule).p, here(p, m, b, rule).p);
    let kind = match (&p.kind, m) {
        (Kind::Curve(c), Some(m)) => {
            let (i, s) = if a <= 0.0 { (0, 0.0) } else { m.find(c, a * m.len(), rule) };
            let (j, t) = if b >= 1.0 { (c.spans.len() - 1, 1.0) } else { m.find(c, b * m.len(), rule) };
            let mut spans: Vec<Span> = (i..=j)
                .filter_map(|k| {
                    let (u, v) = (if k == i { s } else { 0.0 }, if k == j { t } else { 1.0 });
                    (v - u > num!(param.range_end.solids)).then(|| if u == 0.0 && v == 1.0 { c.spans[k] } else { c.spans[k].part(u, v) })
                })
                .collect();
            if spans.is_empty() {
                spans.push(c.spans[i].part(s, t.max(s + num!(param.range_end.solids))));
            }
            let n = spans.len();
            spans[0] = spans[0].with_ends(from, spans[0].end());
            spans[n - 1] = spans[n - 1].with_ends(spans[n - 1].start(), to);
            Kind::Curve(Strand { spans })
        }
        (k, _) => k.clone(),
    };
    Part { from, to, kind }
}

// two parts of which the second goes on with the curve of the first, as one
fn joined(a: &Part, b: &Part) -> Part {
    let kind = match (&a.kind, &b.kind) {
        (Kind::Curve(s), Kind::Curve(t)) => Kind::Curve(Strand { spans: s.spans.iter().chain(&t.spans).copied().collect() }),
        (k, _) => k.clone(),
    };
    Part { from: a.from, to: b.to, kind }
}

fn mirrored(o: &Outline) -> Outline {
    let f = |p: P2| [p[0], -p[1]];
    match o {
        Outline::Path(p) => Outline::Path(p.iter().map(|p| f(*p)).collect()),
        Outline::Circle { center, radius } => Outline::Circle { center: f(*center), radius: *radius },
        Outline::Bent { start, sides } => Outline::Bent {
            start: f(*start),
            sides: sides
                .iter()
                .map(|s| match s {
                    Side::Line(t) => Side::Line(f(*t)),
                    Side::Arc { to, center, ccw } => Side::Arc { to: f(*to), center: f(*center), ccw: !*ccw },
                    Side::Curve(c) => Side::Curve(c.mapped(f)),
                })
                .collect(),
        },
    }
}

impl Ring {
    /// `turned`: the plane is seen from its other side. `every`: a place where one curve goes on smoothly in another one counts as a corner
    pub fn new(o: &Outline, at: [Vec3; 3], turned: bool, every: bool) -> Result<Ring, Refusal> {
        let (o2, y) = if turned { (mirrored(o), at[2].map(|v| -v)) } else { (o.clone(), at[2]) };
        let parts = parts(&o2, true)?;
        let n = parts.len();
        let rule = gauss(12);
        let meters: Vec<Option<Meter>> = parts.iter().map(|p| if let Kind::Curve(c) = &p.kind { Some(Meter::new(c)) } else { None }).collect();
        let mut from = vec![0.0];
        for (p, m) in parts.iter().zip(&meters) {
            from.push(from[from.len() - 1] + long(p, m));
        }
        let whole = from[n];
        let (mut joints, mut same) = (vec![], vec![]);
        for i in 0..n {
            let (a, b) = (&parts[(i + n - 1) % n], &parts[i]);
            let (s, t) = (here(a, &meters[(i + n - 1) % n], 1.0, &rule).t, here(b, &meters[i], 0.0, &rule).t);
            let turn = (plane::cross(s, t)).atan2(plane::dot(s, t));
            let one = turn.abs() <= num!(angle.same_direction.solids_smooth)
                && match (&a.kind, &b.kind) {
                    (Kind::Line, Kind::Line) => true,
                    (Kind::Arc(c, w), Kind::Arc(d, v)) => w == v && dist(*c, *d) <= num!(length.same_geometry.solids) && (dist(*c, a.to) - dist(*d, b.to)).abs() <= num!(length.same_geometry.solids),
                    (Kind::Curve(c), Kind::Curve(d)) => c.goes_on(&d.spans[0]),
                    _ => false,
                };
            same.push(one);
            if !one {
                let mark = if turn.abs() > num!(angle.same_direction.solids_smooth) || every { Mark::Hard(turn >= 0.0) } else { Mark::Soft };
                joints.push(Joint { at: from[i] / whole, mark, tie: None });
            }
        }
        Ok(Ring { parts, from, meters, same, joints, o: at[0], x: at[1], y, n: cross3(at[1], y), mid: [0.0; 3], e: [at[1], y], half: [1.0; 2] })
    }

    pub fn whole(&self) -> f64 {
        self.from[self.parts.len()]
    }

    pub fn lift(&self, p: P2) -> Vec3 {
        std::array::from_fn(|i| self.o[i] + p[0] * self.x[i] + p[1] * self.y[i])
    }

    pub fn lift_way(&self, p: P2) -> Vec3 {
        std::array::from_fn(|i| p[0] * self.x[i] + p[1] * self.y[i])
    }

    // the part a place lies in, and where in it
    fn spot(&self, at: f64, near: f64) -> (usize, f64) {
        let l = at.rem_euclid(1.0) * self.whole();
        let n = self.parts.len();
        let i = self.from.partition_point(|x| *x <= l + near * self.whole()).clamp(1, n) - 1;
        let f = ((l - self.from[i]) / (self.from[i + 1] - self.from[i])).clamp(0.0, 1.0);
        // (a place that is a corner but for rounding is that corner)
        let hair = near * self.whole() / (self.from[i + 1] - self.from[i]);
        if f > 1.0 - hair && i + 1 == n { (0, 0.0) } else if f < hair { (i, 0.0) } else { (i, f) }
    }

    /// `after`: at a joint the part that begins there (else the one that ends)
    pub fn here(&self, at: f64, after: bool) -> Here {
        self.here_by(at, after, &gauss(12))
    }

    /// `here` for a caller that asks many times: `rule` = gauss(12)
    pub fn here_by(&self, at: f64, after: bool, rule: &[(f64, f64)]) -> Here {
        let (i, f) = self.spot(at, num!(param.range_end.solids_exact));
        if f == 0.0 && !after {
            let k = (i + self.parts.len() - 1) % self.parts.len();
            return here(&self.parts[k], &self.meters[k], 1.0, rule);
        }
        here(&self.parts[i], &self.meters[i], f, rule)
    }

    pub fn point(&self, at: f64) -> Vec3 {
        self.lift(self.here(at, true).p)
    }

    /// what lies between two places (b > a), as few parts as there are curves
    pub fn cut(&self, a: f64, b: f64) -> Vec<Part> {
        let n = self.parts.len();
        let rule = gauss(12);
        let (mut i, mut f) = self.spot(a, num!(param.range_end.solids));
        let (j, g) = self.spot(b, num!(param.range_end.solids));
        let mut out: Vec<Part> = vec![];
        for _ in 0..=n {
            let last = i == j && g > f;
            let end = if last { g } else { 1.0 };
            let p = piece(&self.parts[i], &self.meters[i], f, end, &rule);
            match out.last_mut() {
                Some(q) if self.same[i] => *q = joined(q, &p),
                _ => out.push(p),
            }
            if last {
                break;
            }
            (i, f) = ((i + 1) % n, 0.0);
            if i == j && g == 0.0 {
                break;
            }
        }
        out
    }

    /// the joints of the parts and the inner knots of its splines: where some derivative jumps
    pub fn knots(&self) -> Vec<f64> {
        let mut out = vec![];
        for i in 0..self.parts.len() {
            if !self.same[i] {
                out.push(self.from[i] / self.whole());
            }
            if let (Kind::Curve(c), Some(m)) = (&self.parts[i].kind, &self.meters[i]) {
                if c.spans[0].degree == 3 {
                    out.extend((1..c.spans.len()).map(|k| (self.from[i] + m.steps[8 * k].2) / self.whole()));
                }
            }
        }
        out
    }

    /// the nearest place on the ring to a point of its plane, and how far it is
    pub fn nearest(&self, q: P2) -> (f64, f64) {
        self.least(&|h| dist(h, q))
    }

    // the place where `f` is least
    fn least(&self, f: &dyn Fn(P2) -> f64) -> (f64, f64) {
        let n = 24 * self.parts.len().max(int!(samples.grid.solids_least));
        let rule = gauss(12);
        let at = |a: f64| f(self.here_by(a, true, &rule).p);
        let best = (0..n).map(|k| k as f64 / n as f64).chain(self.joints.iter().map(|j| j.at)).map(|a| (a, at(a))).min_by(|a, b| a.1.total_cmp(&b.1)).unwrap_or((0.0, f64::INFINITY));
        let (mut lo, mut hi) = (best.0 - 1.0 / n as f64, best.0 + 1.0 / n as f64);
        for _ in 0..int!(steps.bisection.solids_plan_ellipse_dist) {
            let (a, b) = (lo + 0.382 * (hi - lo), lo + 0.618 * (hi - lo));
            if at(a) <= at(b) { hi = b } else { lo = a }
        }
        let a = 0.5 * (lo + hi);
        if at(a) < best.1 - num!(iterate.param_still.solids_least) { (a.rem_euclid(1.0), at(a)) } else { best }
    }

    // where a point lies in the box of its section: -1 .. 1
    fn seen(&self, p: P2) -> P2 {
        let d = sub3(self.lift(p), self.mid);
        [0, 1].map(|k| dot3(d, self.e[k]) / self.half[k])
    }

    fn alike(&self, q: P2) -> f64 {
        self.least(&|h| dist(self.seen(h), q)).0
    }
}

/// gives every section its box; the axes of the boxes turn as little as they can from one plane to the next
pub(crate) fn boxes(r: &mut [Ring]) {
    let mut e = r[0].x;
    for s in r.iter_mut() {
        // (the axis before, laid into this plane; where it stands square to it, the axis of the plane)
        let d = dot3(e, s.n);
        let v: Vec3 = std::array::from_fn(|i| e[i] - d * s.n[i]);
        let l = space::len(v);
        e = if l > num!(guard.direction.solids_boxes) { v.map(|x| x / l) } else { s.x };
        s.e = [e, cross3(s.n, e)];
        let n = 24 * s.parts.len().max(int!(samples.grid.solids_least));
        let at: Vec<Vec3> = (0..n).map(|k| k as f64 / n as f64).chain(s.joints.iter().map(|j| j.at)).map(|a| s.point(a)).collect();
        let (mut lo, mut hi) = ([f64::MAX; 2], [f64::MIN; 2]);
        for p in &at {
            for k in 0..2 {
                let x = dot3(sub3(*p, s.o), s.e[k]);
                (lo[k], hi[k]) = (lo[k].min(x), hi[k].max(x));
            }
        }
        s.half = [0, 1].map(|k| 0.5 * (hi[k] - lo[k]).max(num!(guard.division.defeature)));
        s.mid = std::array::from_fn(|i| s.o[i] + 0.5 * (lo[0] + hi[0]) * s.e[0][i] + 0.5 * (lo[1] + hi[1]) * s.e[1][i]);
    }
}

// ---------------------------------------------------------------- two sections

/// places of one ring and of the next that belong together, in order round the ring: between them by proportion
#[derive(Clone, Debug)]
pub(crate) struct Way {
    pairs: Vec<P2>,
}

impl Way {
    fn new(mut pairs: Vec<P2>) -> Way {
        pairs.sort_by(|a, b| a[0].total_cmp(&b[0]));
        Way { pairs }
    }

    fn back(&self) -> Way {
        Way::new(self.pairs.iter().map(|p| [p[1], p[0]]).collect())
    }

    /// the place on the next ring
    fn on(&self, a: f64) -> f64 {
        let n = self.pairs.len();
        let k = self.pairs.partition_point(|p| p[0] <= a);
        let (p, q) = (self.pairs[(k + n - 1) % n], self.pairs[k % n]);
        let gap = |x: f64, y: f64| {
            let d = (y - x).rem_euclid(1.0);
            if n == 1 || d == 0.0 { 1.0 } else { d }
        };
        let f = (a - p[0]).rem_euclid(1.0) / gap(p[0], q[0]);
        (p[1] + f * gap(p[1], q[1])).rem_euclid(1.0)
    }
}

// in order round the ring on both sides, and not on one spot
fn ordered(pairs: &[P2]) -> bool {
    let n = pairs.len();
    if n < 2 {
        return true;
    }
    let mut v = pairs.to_vec();
    v.sort_by(|a, b| a[0].total_cmp(&b[0]));
    let gap = |i: usize, k: usize| (v[(i + 1) % n][k] - v[i][k]).rem_euclid(1.0);
    (0..n).map(|i| gap(i, 1)).sum::<f64>() < num!(angle.limit.solids_ordered) && (0..n).all(|i| (0..2).all(|k| gap(i, k) > num!(length.contact.solids_ordered) && gap(i, k) < 1.0 - num!(relative.factor_on_tolerance.solids_torus_run)))
}

struct Seen {
    q: P2,
    mark: Mark,
    tie: Option<usize>,
}

fn cost(a: &Seen, b: &Seen) -> f64 {
    match (a.tie, b.tie) {
        (Some(x), Some(y)) if x == y => return -num!(mesh.heuristic.solids_cost_3),
        (None, None) => {}
        _ => return f64::INFINITY,
    }
    let kind = match (a.mark, b.mark) {
        (Mark::Hard(x), Mark::Hard(y)) => if x == y { 0.0 } else { num!(mesh.heuristic.solids_cost) },
        (Mark::Soft, Mark::Soft) => 0.0,
        _ => num!(mesh.heuristic.solids_cost_2),
    };
    let d = dist(a.q, b.q);
    d * d + kind
}

fn alone(a: &Seen) -> f64 {
    if a.mark == Mark::Through { num!(mesh.heuristic.solids_alone) } else { num!(mesh.heuristic.solids_alone_2) }
}

/// `paired` without the pairs that are a toss-up: where two corners of one section are as near to one of the other (a flat keel that runs
/// out into a sharp one), taking either would make a lopsided body. Both go by proportion then, and the lone corner between them
fn matched(a: &[Seen], b: &[Seen]) -> Vec<(usize, usize)> {
    let p = paired(a, b);
    let (left, right): (Vec<usize>, Vec<usize>) = p.iter().copied().unzip();
    p.iter()
        .copied()
        .filter(|&(i, j)| {
            let c = 2.0 * cost(&a[i], &b[j]).max(0.0) + num!(mesh.heuristic.solids_matched);
            let rival = (0..a.len()).any(|k| !left.contains(&k) && cost(&a[k], &b[j]) <= c) || (0..b.len()).any(|k| !right.contains(&k) && cost(&a[i], &b[k]) <= c);
            a[i].tie.is_some() || !rival
        })
        .collect()
}

// which places of a go to which of b: pairs of numbers, in order round the ring, at the least cost
fn paired(a: &[Seen], b: &[Seen]) -> Vec<(usize, usize)> {
    let (n, m) = (a.len(), b.len());
    let mut best = (a.iter().chain(b).map(alone).sum::<f64>(), vec![]);
    if n == 0 || m == 0 {
        return best.1;
    }
    // the first pair is tried everywhere (with many corners: from a few of them)
    let firsts: Vec<usize> = if n <= int!(limit.most.solids_paired_2) { (0..n).collect() } else { (0..int!(limit.most.solids_paired)).map(|k| k * n / 12).collect() };
    for i0 in firsts {
        for j0 in 0..m {
            let c0 = cost(&a[i0], &b[j0]);
            if !(c0 < alone(&a[i0]) + alone(&b[j0])) {
                continue;
            }
            // the rest in order: what the first i of a and the first j of b cost
            let (x, y) = (|i: usize| &a[(i0 + 1 + i) % n], |j: usize| &b[(j0 + 1 + j) % m]);
            let mut t = vec![0.0f64; n * m];
            let mut how = vec![0u8; n * m];
            for i in 0..n {
                for j in 0..m {
                    let (mut c, mut h) = (if i + j == 0 { 0.0 } else { f64::INFINITY }, 0);
                    if i > 0 && t[(i - 1) * m + j] + alone(x(i - 1)) < c {
                        (c, h) = (t[(i - 1) * m + j] + alone(x(i - 1)), 1);
                    }
                    if j > 0 && t[i * m + j - 1] + alone(y(j - 1)) < c {
                        (c, h) = (t[i * m + j - 1] + alone(y(j - 1)), 2);
                    }
                    if i > 0 && j > 0 && t[(i - 1) * m + j - 1] + cost(x(i - 1), y(j - 1)) < c {
                        (c, h) = (t[(i - 1) * m + j - 1] + cost(x(i - 1), y(j - 1)), 3);
                    }
                    (t[i * m + j], how[i * m + j]) = (c, h);
                }
            }
            let all = c0 + t[n * m - 1];
            if all < best.0 - num!(iterate.param_still.solids_least) {
                let mut pairs = vec![(i0, j0)];
                let (mut i, mut j) = (n - 1, m - 1);
                while i + j > 0 {
                    match how[i * m + j] {
                        1 => i -= 1,
                        2 => j -= 1,
                        _ => {
                            pairs.push(((i0 + i) % n, (j0 + j) % m));
                            (i, j) = (i - 1, j - 1);
                        }
                    }
                }
                best = (all, pairs);
            }
        }
    }
    best.1
}

/// one place on every section
#[derive(Clone, Debug)]
pub(crate) struct Track {
    pub at: Vec<f64>,
    /// a corner in one section at least: an edge of the body
    pub hard: bool,
    ties: Option<usize>,
}

/// the tracks through sections that follow each other: every corner of every section lies on one. `by_length`: corners are not looked
/// for, only one pair (or the ties) and the length from there count
pub(crate) fn tracks(r: &[&Ring], by_length: bool) -> Vec<Track> {
    let track = |j: &Joint| Track { at: vec![j.at], hard: matches!(j.mark, Mark::Hard(_)), ties: j.tie };
    let mut all: Vec<Track> = r[0].joints.iter().map(track).collect();
    let mut ways: Vec<Way> = vec![];
    for k in 1..r.len() {
        let (a, b) = (r[k - 1], r[k]);
        // (the matching goes round the ring in order)
        all.sort_by(|s, t| s.at[k - 1].total_cmp(&t.at[k - 1]));
        // what section k - 1 has at the places of the tracks
        let left: Vec<Seen> = all
            .iter()
            .map(|t| {
                let at = t.at[k - 1];
                let own = a.joints.iter().find(|j| apart(j.at, at) < num!(length.same_point.solids));
                Seen { q: a.seen(a.here(at, true).p), mark: own.map_or(Mark::Through, |j| j.mark), tie: t.ties }
            })
            .collect();
        let right: Vec<Seen> = b.joints.iter().map(|j| Seen { q: b.seen(b.here(j.at, true).p), mark: j.mark, tie: j.tie }).collect();
        let mut found = matched(&left, &right);
        if by_length {
            // ties, or else the pair that lies most alike
            let tied: Vec<_> = found.iter().copied().filter(|p| left[p.0].tie.is_some()).collect();
            found.sort_by(|p, q| cost(&left[p.0], &right[p.1]).total_cmp(&cost(&left[q.0], &right[q.1])));
            found.truncate(1);
            if !tied.is_empty() {
                found = tied;
            }
        }
        let mut pairs: Vec<P2> = found.iter().map(|p| [all[p.0].at[k - 1], b.joints[p.1].at]).collect();
        if pairs.is_empty() {
            // one section has no corner that lies like one of the other: every corner goes to the place that lies most alike
            let on_b: Vec<P2> = all.iter().map(|t| [t.at[k - 1], b.alike(a.seen(a.here(t.at[k - 1], true).p))]).collect();
            let on_a: Vec<P2> = b.joints.iter().map(|j| [a.alike(b.seen(b.here(j.at, true).p)), j.at]).collect();
            pairs = if !on_b.is_empty() && !by_length && ordered(&on_b) {
                on_b
            } else if on_b.is_empty() && !on_a.is_empty() && !by_length && ordered(&on_a) {
                on_a
            } else if !on_b.is_empty() || !on_a.is_empty() {
                [on_b, on_a].concat()[..1].to_vec()
            } else {
                vec![[a.alike([1.0, 0.0]), b.alike([1.0, 0.0])]]
            };
        }
        let way = Way::new(pairs);
        for (i, t) in all.iter_mut().enumerate() {
            let at = match found.iter().find(|p| p.0 == i) {
                Some(p) => {
                    let j = &b.joints[p.1];
                    t.hard |= matches!(j.mark, Mark::Hard(_));
                    t.ties = t.ties.or(j.tie);
                    j.at
                }
                None => way.on(t.at[k - 1]),
            };
            t.at.push(at);
        }
        ways.push(way);
        for (j, b) in b.joints.iter().enumerate() {
            if found.iter().any(|p| p.1 == j) {
                continue;
            }
            // (a track that came to this very corner without having been sent there)
            if let Some(t) = all.iter_mut().find(|t| apart(t.at[k], b.at) < num!(length.same_point.solids)) {
                t.at[k] = b.at;
                t.hard |= matches!(b.mark, Mark::Hard(_));
                continue;
            }
            let mut t = track(b);
            for w in ways.iter().rev() {
                let before = w.back().on(t.at[0]);
                t.at.insert(0, before);
            }
            all.push(t);
        }
    }
    if all.is_empty() {
        // no corner anywhere: one place, sent through all sections
        let mut t = Track { at: vec![r[0].alike([1.0, 0.0])], hard: false, ties: None };
        for w in &ways {
            let last = t.at[t.at.len() - 1];
            t.at.push(w.on(last));
        }
        all.push(t);
    }
    all.sort_by(|a, b| a.at[0].total_cmp(&b.at[0]));
    all
}

/// how far two places of a ring are apart
pub(crate) fn apart(a: f64, b: f64) -> f64 {
    let d = (a - b).rem_euclid(1.0);
    d.min(1.0 - d)
}
