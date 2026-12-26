// loft: a solid through two or more closed outlines on planes. loft_match.rs says which point of a section goes to which point of the
// next; here every strip between two tracks that are corners becomes one wall:
// - along the sections (u) the wall is the sections themselves where every section has ONE curve in the strip (lines, splines, conics of
//   one piece): exactly, by the same degree, knots and weights for all (knot insertion, degree elevation). Else, where lines, arcs and
//   curves of different sections face each other, each section is written by its length as one smooth curve of degree 5, no
//   farther than FIT from it, so that a wall over a line that runs smoothly into an arc is one smooth wall;
// - from section to section (v): `Ruled`: straight lines, walls of their own between every two sections. `Smooth`: a curve of
//   degree 3 with even curvature through all sections (not-a-knot ends; two sections: straight, three: a parabola).
// Walls that are flat, or part of a cylinder or cone, are held as that. Every body is proved before it is given out: faces, edges on
// their faces, the volume against an integral of its own, two closed meshes, and no wall runs through another one.

use crate::curved::{area, Kind, Part};
use crate::geom::{cross3, dot3, sub3};
use crate::loft_match::{apart, boxes, sweep_of, tracks, Joint, Mark, Ring, Track};
use crate::model::*;
use crate::outline::Outline;
use crate::refusal::Refusal;
use crate::span::Span;
use crate::spline::{gauss, SplineCurve};
use crate::spline_surface::{Patch, SplineSurface};
use std::sync::Arc;

type P2 = [f64; 2];

/// how far a wall may lie beside a section that is not taken as it is (mm)
#[allow(dead_code)] const FIT: f64 = crate::numbers::DEFAULT.iterate.residual.solids_fit;
/// more sections than this are refused
#[allow(dead_code)] const MOST: usize = crate::numbers::DEFAULT.limit.most.solids_most as usize;

/// a closed outline on a plane in space: the point (a, b) of the outline is `origin + a x + b y` (x and y of length 1, square to each other)
#[derive(Clone, Debug)]
pub struct Section {
    pub outline: Outline,
    pub origin: Vec3,
    pub x: Vec3,
    pub y: Vec3,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Joining {
    Smooth,
    Ruled,
}

#[derive(Clone, Debug)]
pub struct LoftAsk {
    pub between: Joining,
    /// corners are not matched, only the length round the outline counts
    pub by_length: bool,
    /// places that belong together: every one has a point on each section, in the numbers of its outline
    pub ties: Vec<Vec<P2>>,
}

pub struct Loft {
    pub body: Body,
    /// walls that follow their sections within 1e-8 mm, not exactly
    pub fitted: usize,
    pub walls: usize,
    /// the lines from section to section where walls meet
    pub rails: Vec<Vec<Vec3>>,
}

#[derive(Debug, Clone)]
pub struct LoftStop {
    pub why: Refusal,
    /// the section it is about, from 0
    pub section: Option<usize>,
    pub text: String,
}

fn stop<T>(why: Refusal, section: Option<usize>, text: impl Into<String>) -> Result<T, LoftStop> {
    Err(LoftStop { why, section, text: text.into() })
}

fn len(v: Vec3) -> f64 {
    dot3(v, v).sqrt()
}
fn mix(a: Vec3, b: Vec3, t: f64) -> Vec3 {
    std::array::from_fn(|i| a[i] + t * (b[i] - a[i]))
}

/// a body through the sections, in their order
pub fn loft(sections: &[Section], ask: &LoftAsk) -> Result<Loft, LoftStop> {
    let rings = ready(sections, ask)?;
    let all: Vec<&Ring> = rings.iter().collect();
    let n = rings.len();
    let mut made = Made { b: Body::empty(), fitted: 0, walls: 0, rails: vec![], volume: 0.0 };
    if ask.between == Joining::Smooth {
        let strips = strips(&tracks(&all, ask.by_length), n, false)?;
        let low = rim(&mut made, &rings[0], 0, strips.iter().map(|s| s.a[0]).collect())?;
        let high = rim(&mut made, &rings[n - 1], n - 1, strips.iter().map(|s| s.a[n - 1]).collect())?;
        walls(&mut made, &all, &strips, &low, &high)?;
        close(&mut made, &rings, &low, &high);
    } else {
        let pairs = all.windows(2).map(|w| strips(&tracks(w, ask.by_length), 2, true)).collect::<Result<Vec<_>, _>>()?;
        // every section has the corners of the strips below and above it
        let mut at = vec![];
        for k in 0..n {
            let mut v: Vec<f64> = vec![];
            if k > 0 {
                v.extend(pairs[k - 1].iter().map(|s| s.a[1]));
            }
            if k + 1 < n {
                v.extend(pairs[k].iter().map(|s| s.a[0]));
            }
            at.push(rim(&mut made, &rings[k], k, v)?);
        }
        for k in 0..n - 1 {
            walls(&mut made, &[&rings[k], &rings[k + 1]], &pairs[k], &at[k], &at[k + 1])?;
        }
        close(&mut made, &rings, &at[0], &at[n - 1]);
    }
    prove(made)
}

// ---------------------------------------------------------------- the sections

fn ready(sections: &[Section], ask: &LoftAsk) -> Result<Vec<Ring>, LoftStop> {
    let n = sections.len();
    if n < 2 {
        return stop(Refusal::TooFewPoints, None, "a loft needs two sections or more");
    }
    if n > int!(limit.most.solids_most, usize) {
        return stop(Refusal::Unsupported, None, format!("{n} sections are too many: {MOST} at most"));
    }
    for (k, s) in sections.iter().enumerate() {
        let ok = [s.origin, s.x, s.y].iter().flatten().all(|v| v.is_finite()) && (len(s.x) - 1.0).abs() < num!(relative.result_check.solids_bore_direct) && (len(s.y) - 1.0).abs() < num!(relative.result_check.solids_bore_direct) && dot3(s.x, s.y).abs() < num!(relative.result_check.solids_bore_direct);
        if !ok {
            return stop(Refusal::NotFinite, Some(k), "the plane is not given by a point and two axes of length 1 square to each other");
        }
    }
    let ring = |k: usize, turned: bool| {
        let s = &sections[k];
        Ring::new(&s.outline, [s.origin, s.x, s.y], turned, ask.between == Joining::Ruled).map_err(|why| LoftStop {
            why,
            section: Some(k),
            text: String::from(match why {
                Refusal::SelfCrossing => "the outline crosses or touches itself",
                Refusal::NotClosed => "the outline is not closed",
                Refusal::BadArc => "an arc does not fit its centre",
                Refusal::ZeroLengthSide => "a side has no length",
                _ => "the outline cannot be used",
            }),
        })
    };
    // the way of the loft: every plane is seen so that it looks along it
    let plain = (0..n).map(|k| ring(k, false)).collect::<Result<Vec<_>, _>>()?;
    let mid: Vec<Vec3> = plain
        .iter()
        .map(|r| {
            let p: Vec<Vec3> = (0..int!(samples.along.solids_ready)).map(|k| r.point(k as f64 / 96.0)).collect();
            std::array::from_fn(|i| p.iter().map(|q| q[i]).sum::<f64>() / 96.0)
        })
        .collect();
    let mut rings = vec![];
    for (k, r) in plain.into_iter().enumerate() {
        let way = sub3(mid[(k + 1).min(n - 1)], mid[k.saturating_sub(1)]);
        let (l, d) = (len(way), dot3(way, r.n));
        if !(l > num!(length.smallest_size.solids_at_tip)) {
            return stop(Refusal::Touching, Some(k), "it lies in the same place as its neighbour");
        }
        if d.abs() < num!(relative.result_check.solids_ready) * l {
            return stop(Refusal::Unsupported, Some(k), "its plane runs along the way to the next section, not across it: turn the plane, or give the sections in another order");
        }
        rings.push(if d < 0.0 { ring(k, true)? } else { r });
    }
    for k in 1..n {
        // on both planes the neighbour lies on its side
        if dot3(sub3(mid[k], mid[k - 1]), rings[k - 1].n) <= 0.0 || dot3(sub3(mid[k], mid[k - 1]), rings[k].n) <= 0.0 {
            return stop(Refusal::Unsupported, Some(k), "the way from the section before runs back: give the sections in the order in which the body goes through them");
        }
    }
    for (t, tie) in ask.ties.iter().enumerate() {
        if tie.len() != n {
            return stop(Refusal::TooFewPoints, None, format!("a tie needs one point on each of the {n} sections, not {}", tie.len()));
        }
        for (k, q) in tie.iter().enumerate() {
            let turned = dot3(rings[k].y, sections[k].y) < 0.0;
            let (at, off) = rings[k].nearest(if turned { [q[0], -q[1]] } else { *q });
            if !(off <= num!(relative.result_check.solids_fits) * rings[k].whole().max(1.0)) {
                return stop(Refusal::BadProfile, Some(k), format!("the tie point {:.4} {:.4} lies {off:.4} mm beside the outline", q[0], q[1]));
            }
            // (a corner so near is meant)
            match rings[k].joints.iter_mut().find(|j| apart(j.at, at) < num!(length.same_point.solids_ready)) {
                Some(j) if j.tie.is_some() => return stop(Refusal::BadProfile, Some(k), "two ties go to the same corner"),
                Some(j) => j.tie = Some(t),
                None => {
                    let mark = if ask.between == Joining::Ruled { Mark::Hard(true) } else { Mark::Soft };
                    rings[k].joints.push(Joint { at, mark, tie: Some(t) });
                    rings[k].joints.sort_by(|a, b| a.at.total_cmp(&b.at));
                }
            }
        }
    }
    boxes(&mut rings);
    Ok(rings)
}

// ---------------------------------------------------------------- strips

// a growing function through given points with an even slope: pieces of degree 3 (Fritsch and Carlson)
#[derive(Clone, Debug)]
struct Mono {
    u: Vec<f64>,
    y: Vec<f64>,
    m: Vec<f64>,
}

impl Mono {
    fn new(u: Vec<f64>, y: Vec<f64>) -> Mono {
        let n = u.len();
        let d: Vec<f64> = (0..n - 1).map(|i| (y[i + 1] - y[i]) / (u[i + 1] - u[i])).collect();
        let m = (0..n)
            .map(|i| {
                if i == 0 {
                    d[0]
                } else if i == n - 1 {
                    d[n - 2]
                } else {
                    // the mean of the slopes beside it, weighted so that the function never turns back
                    let (h, k) = (u[i] - u[i - 1], u[i + 1] - u[i]);
                    let (a, b) = (2.0 * k + h, k + 2.0 * h);
                    (a + b) / (a / d[i - 1] + b / d[i])
                }
            })
            .collect();
        Mono { u, y, m }
    }

    // value, slope, second derivative; `near`: a place inside the piece that is meant
    fn at(&self, x: f64, near: f64) -> [f64; 3] {
        let i = self.u.partition_point(|u| *u <= near).clamp(1, self.u.len() - 1) - 1;
        let h = self.u[i + 1] - self.u[i];
        let t = (x - self.u[i]) / h;
        let d = (self.y[i + 1] - self.y[i]) / h;
        let (m0, m1) = (self.m[i], self.m[i + 1]);
        // y0 + h (m0 t + (3 d - 2 m0 - m1) t^2 + (m0 + m1 - 2 d) t^3)
        let (b, c) = (3.0 * d - 2.0 * m0 - m1, m0 + m1 - 2.0 * d);
        let y = if t == 0.0 { self.y[i] } else if t == 1.0 { self.y[i + 1] } else { self.y[i] + h * t * (m0 + t * (b + t * c)) };
        [y, m0 + t * (2.0 * b + 3.0 * c * t), (2.0 * b + 6.0 * c * t) / h]
    }

    fn back(&self, y: f64) -> f64 {
        let i = self.y.partition_point(|v| *v <= y).clamp(1, self.y.len() - 1) - 1;
        let (mut a, mut b) = (self.u[i], self.u[i + 1]);
        let near = 0.5 * (a + b);
        for _ in 0..int!(steps.bisection.solids_back) {
            let m = 0.5 * (a + b);
            if self.at(m, near)[0] < y { a = m } else { b = m }
        }
        0.5 * (a + b)
    }
}

/// what lies between two tracks: on section k the places a[k] to b[k] (b > a); `go[k]` leads there from u[0] .. u[1]
struct Strip {
    a: Vec<f64>,
    b: Vec<f64>,
    u: P2,
    go: Vec<Mono>,
    // nothing inside it is held in its place: by the length alone
    plain: bool,
}

type Post = (f64, Vec<f64>);

fn strips(all: &[Track], n: usize, ruled: bool) -> Result<Vec<Strip>, LoftStop> {
    let hard: Vec<usize> = (0..all.len()).filter(|&i| all[i].hard || ruled).collect();
    let up = |a: f64, b: f64| {
        let d = (b - a).rem_euclid(1.0);
        a + if d <= 0.0 { 1.0 } else { d }
    };
    // soft tracks, without those that crowd each other
    let thin = |list: Vec<Post>, ends: &[Post]| {
        let mut kept: Vec<Post> = vec![];
        for (u, y) in list {
            let near = |o: &Post| (o.0 - u).abs() < num!(param.range_end.solids_strips_2) || o.1.iter().zip(&y).any(|(p, q)| (p - q).abs() < num!(length.same_geometry.solids_strips));
            if !kept.iter().chain(ends).any(near) {
                kept.push((u, y));
            }
        }
        kept
    };
    // the inner tracks from track h on, up to `end`: the mean part of the way, and the places
    let inner = |h: usize, a: &[f64], b: &[f64], end: usize| -> Vec<Post> {
        (1..all.len())
            .map(|d| (h + d) % all.len())
            .take_while(|i| *i != end)
            .map(|i| {
                let y: Vec<f64> = (0..n).map(|k| up(a[k], all[i].at[k])).collect();
                ((0..n).map(|k| (y[k] - a[k]) / (b[k] - a[k])).sum::<f64>() / n as f64, y)
            })
            .filter(|t| (0..n).all(|k| t.1[k] < b[k]))
            .collect()
    };
    let mut out = vec![];
    if hard.len() >= 2 {
        for (i, &h) in hard.iter().enumerate() {
            let next = hard[(i + 1) % hard.len()];
            let a = all[h].at.clone();
            let b: Vec<f64> = (0..n).map(|k| up(a[k], all[next].at[k])).collect();
            if let Some(k) = (0..n).find(|&k| b[k] - a[k] < num!(param.range_end.solids_strips)) {
                return stop(Refusal::NearlySame, Some(k), "two corners of the other sections come together in one point of this one: tie the corners that belong together");
            }
            let ends = [(0.0, a.clone()), (1.0, b.clone())];
            let mut at = thin(inner(h, &a, &b, next), &ends);
            let plain = at.is_empty();
            at.extend(ends);
            at.sort_by(|p, q| p.0.total_cmp(&q.0));
            let go = (0..n).map(|k| Mono::new(at.iter().map(|t| t.0).collect(), at.iter().map(|t| t.1[k]).collect())).collect();
            out.push(Strip { a, b, u: [0.0, 1.0], go, plain });
        }
        return Ok(out);
    }
    // no corner, or one: once round the ring from a track, in two halves
    let h = hard.first().copied().unwrap_or(0);
    let a = all[h].at.clone();
    let whole: Vec<f64> = a.iter().map(|x| x + 1.0).collect();
    let mut at = thin(inner(h, &a, &whole, h), &[(0.0, a.clone()), (1.0, whole.clone())]);
    let plain = at.is_empty();
    at.push((0.0, a.clone()));
    at.sort_by(|p, q| p.0.total_cmp(&q.0));
    let go: Vec<Mono> = (0..n)
        .map(|k| {
            let turns = |f: &dyn Fn(&Post) -> f64| -> Vec<f64> { (-1..=2).flat_map(|r| at.iter().map(|t| r as f64 + f(t)).collect::<Vec<_>>()).collect() };
            Mono::new(turns(&|t| t.0), turns(&|t| t.1[k]))
        })
        .collect();
    let half: Vec<f64> = go.iter().map(|g| g.at(0.5, 0.5)[0]).collect();
    out.push(Strip { a, b: half.clone(), u: [0.0, 0.5], go: go.clone(), plain });
    out.push(Strip { a: half, b: whole, u: [0.5, 1.0], go, plain });
    Ok(out)
}

// ---------------------------------------------------------------- the rows of a wall: every section as a curve of the same form

struct Rows {
    degree: usize,
    knots: Vec<f64>,
    mults: Vec<usize>,
    p: Vec<Vec<P2>>,
    w: Vec<Vec<f64>>,
}

type P4 = [f64; 4];

// one curve: degree, knots, points times weight with the weight behind
pub(crate) struct Form {
    pub(crate) degree: usize,
    pub(crate) knots: Vec<f64>,
    pub(crate) q: Vec<[f64; 3]>,
}

fn flat(knots: &[f64], degree: usize, inner: usize) -> Vec<f64> {
    let n = knots.len();
    knots.iter().enumerate().flat_map(|(i, k)| std::iter::repeat(*k).take(if i == 0 || i == n - 1 { degree + 1 } else { inner })).collect()
}

fn chain(spans: &[Span]) -> Form {
    let n = spans.len();
    let d = spans[0].degree;
    let mut q = vec![];
    for (i, s) in spans.iter().enumerate() {
        // outer weights 1 (the same curve)
        let (a, c) = (s.w[0], (s.w[0] / s.w[d]).powf(1.0 / d as f64));
        for k in usize::from(i > 0)..=d {
            let w = if k == 0 || k == d { 1.0 } else { s.w[k] / a * c.powi(k as i32) };
            q.push([s.p[k][0] * w, s.p[k][1] * w, w]);
        }
    }
    Form { degree: d, knots: (0..=n).map(|k| k as f64 / n as f64).collect(), q }
}

pub(crate) fn form(p: &Part, pieces: usize) -> Option<Form> {
    Some(match &p.kind {
        Kind::Line => chain(&[Span::line(p.from, p.to)]),
        Kind::Arc(c, ccw) => {
            let (s, r) = sweep_of(p, *c, *ccw);
            let d = [p.from[0] - c[0], p.from[1] - c[1]];
            let sign = if *ccw { 1.0 } else { -1.0 };
            let at = |t: f64, k: f64| {
                let (sn, cs) = (sign * t).sin_cos();
                [c[0] + (d[0] * cs - d[1] * sn) * k, c[1] + (d[0] * sn + d[1] * cs) * k]
            };
            let h = s / pieces as f64;
            let w = (0.5 * h).cos();
            debug_assert!(r > 0.0);
            let one = |i: usize| {
                let a = if i == 0 { p.from } else { at(i as f64 * h, 1.0) };
                let b = if i + 1 == pieces { p.to } else { at((i + 1) as f64 * h, 1.0) };
                Span::conic(a, at((i as f64 + 0.5) * h, 1.0 / w), b, w)
            };
            chain(&(0..pieces).map(one).collect::<Vec<_>>())
        }
        Kind::Curve(s) => {
            let c = s.curve().ok()?;
            let k = c.knots.len();
            if c.degree == 2 {
                let q = c.points.iter().enumerate().map(|(i, p)| {
                    let w = c.weights.as_ref().map_or(1.0, |w| w[i]);
                    [p[0] * w, p[1] * w, w]
                });
                Form { degree: 2, knots: (0..k).map(|i| i as f64 / (k - 1) as f64).collect(), q: q.collect() }
            } else {
                let (a, b) = (c.knots[0], c.knots[k - 1]);
                Form { degree: c.degree, knots: c.knots.iter().map(|x| (x - a) / (b - a)).collect(), q: c.points.iter().map(|p| [p[0], p[1], 1.0]).collect() }
            }
        }
    })
}

impl Form {
    fn plain(&self) -> bool {
        self.q.iter().all(|q| q[2] == 1.0)
    }

    fn pieces(&self) -> usize {
        self.knots.len() - 1
    }

    // one piece, one degree higher
    fn raise(&mut self) {
        let (p, n) = (self.degree, self.degree + 1);
        self.q = (0..=n)
            .map(|i| {
                let t = i as f64 / n as f64;
                std::array::from_fn(|c| if i == 0 { self.q[0][c] } else if i == n { self.q[p][c] } else { t * self.q[i - 1][c] + (1.0 - t) * self.q[i][c] })
            })
            .collect();
        self.degree = n;
    }

    // a simple knot more (Boehm)
    fn insert(&mut self, x: f64) {
        let (p, t) = (self.degree, flat(&self.knots, self.degree, 1));
        let k = t[..self.q.len() + 1].partition_point(|v| *v <= x) - 1;
        self.q = (0..=self.q.len())
            .map(|i| {
                if i + p <= k {
                    self.q[i]
                } else if i > k {
                    self.q[i - 1]
                } else {
                    let a = (x - t[i]) / (t[i + p] - t[i]);
                    std::array::from_fn(|c| a * self.q[i][c] + (1.0 - a) * self.q[i - 1][c])
                }
            })
            .collect();
        let at = self.knots.partition_point(|v| *v < x);
        self.knots.insert(at, x);
    }
}

fn rows(f: Vec<Form>, inner: usize) -> Rows {
    let (d, knots) = (f[0].degree, f[0].knots.clone());
    let n = knots.len();
    Rows {
        degree: d,
        mults: (0..n).map(|i| if i == 0 || i == n - 1 { d + 1 } else { inner }).collect(),
        knots,
        p: f.iter().map(|f| f.q.iter().map(|q| [q[0] / q[2], q[1] / q[2]]).collect()).collect(),
        w: f.iter().map(|f| f.q.iter().map(|q| q[2]).collect()).collect(),
    }
}

// every section exactly, when each has one curve here and they can be brought to one form
fn exact(pieces: &[Vec<Part>]) -> Option<Rows> {
    if pieces.iter().any(|p| p.len() != 1) {
        return None;
    }
    // an arc in one piece up to a third of a turn, else in as many as the widest needs
    let need = |p: &Part| if let Kind::Arc(c, ccw) = &p.kind { (sweep_of(p, *c, *ccw).0 / 2.1).ceil() as usize } else { 1 };
    let most = pieces.iter().map(|p| need(&p[0])).max().unwrap_or(1).max(1);
    let mut f = pieces.iter().map(|p| form(&p[0], most)).collect::<Option<Vec<_>>>()?;
    let one = f.iter().all(|f| f.pieces() == 1);
    let splines = !one && f.iter().all(|f| f.plain() && (f.degree == 3 || f.pieces() == 1));
    if !one && !splines {
        // conics in several pieces with the same weights
        let same = f.iter().all(|g| g.degree == 2 && g.q.len() == f[0].q.len() && g.q.iter().zip(&f[0].q).all(|(a, b)| (a[2] - b[2]).abs() < num!(length.same_geometry.solids_exact)));
        return same.then(|| rows(f, 2));
    }
    let d = f.iter().map(|f| f.degree).max()?;
    f.iter_mut().for_each(|f| while f.degree < d { f.raise() });
    let mut all: Vec<f64> = f.iter().flat_map(|f| f.knots.clone()).collect();
    all.sort_by(f64::total_cmp);
    all.dedup_by(|a, b| (*a - *b).abs() < num!(param.range_end.solids_exact));
    // (knots that nearly fall together would make strips like needles)
    if all.windows(2).any(|w| w[1] - w[0] < num!(param.inside.solids_exact)) {
        return None;
    }
    for f in f.iter_mut() {
        for x in &all {
            if f.knots.iter().all(|k| (k - x).abs() >= num!(param.range_end.solids_exact)) {
                f.insert(*x);
            }
        }
    }
    Some(rows(f, 1))
}

// every section by its length as a chain of pieces of degree 5 that run on smoothly
fn fitted(rings: &[&Ring], s: &Strip) -> Option<Rows> {
    let n = rings.len();
    let mut cuts: Vec<f64> = s.go[0].u.iter().copied().filter(|u| *u > s.u[0] && *u < s.u[1]).collect();
    for k in 0..n {
        for j in rings[k].knots() {
            let y = s.a[k] + (j - s.a[k]).rem_euclid(1.0);
            if y > s.a[k] + num!(param.range_end.solids_fitted) && y < s.b[k] - num!(param.range_end.solids_fitted) {
                cuts.push(s.go[k].back(y));
            }
        }
    }
    cuts.extend(s.u);
    cuts.sort_by(f64::total_cmp);
    cuts.dedup_by(|a, b| (*a - *b).abs() < num!(param.range_end.solids_fitted));
    let m = cuts.len();
    (cuts[0], cuts[m - 1]) = (s.u[0], s.u[1]);
    let rule = gauss(12);
    let knots: Vec<Vec<f64>> = rings.iter().map(|r| r.knots()).collect();
    // point, first and second derivative by u of section k in the piece that holds `near`
    let jet = |k: usize, u: f64, near: f64, after: bool| -> [P2; 3] {
        let g = s.go[k].at(u, near);
        let mut h = rings[k].here_by(g[0], after, &rule);
        // (a joint of the section a hair beside this end: the bend is that of the side the piece lies on)
        if u != near {
            if let Some(j) = knots[k].iter().find(|j| apart(**j, g[0]) < num!(length.same_point.solids_fitted)) {
                h.k = rings[k].here_by(*j, after, &rule).k;
            }
        }
        let l = rings[k].whole();
        let (v, a) = (l * g[1], l * g[2]);
        [h.p, [v * h.t[0], v * h.t[1]], [a * h.t[0] - v * v * h.k * h.t[1], a * h.t[1] + v * v * h.k * h.t[0]]]
    };
    let bezier = |k: usize, a: f64, b: f64| -> [P2; 6] {
        let (h, mid) = (b - a, 0.5 * (a + b));
        let (s, e) = (jet(k, a, mid, true), jet(k, b, mid, false));
        let f = |f: &dyn Fn(usize) -> f64| [f(0), f(1)];
        [
            s[0],
            f(&|c| s[0][c] + h * s[1][c] / 5.0),
            f(&|c| s[0][c] + 0.4 * h * s[1][c] + h * h * s[2][c] / 20.0),
            f(&|c| e[0][c] - 0.4 * h * e[1][c] + h * h * e[2][c] / 20.0),
            f(&|c| e[0][c] - h * e[1][c] / 5.0),
            e[0],
        ]
    };
    let good = |k: usize, a: f64, b: f64, z: &[P2; 6]| {
        let tol = num!(relative.factor_on_tolerance.solids_fitted) * num!(iterate.residual.solids_fit).max(num!(iterate.residual.solids_fitted) * rings[k].whole());
        [num!(samples.along.solids_fitted_2), 0.5, num!(samples.along.solids_fitted_3)].iter().all(|t| {
            let mut q = *z;
            for r in 1..int!(samples.along.solids_fitted) {
                for i in 0..int!(samples.along.solids_fitted, usize) - r {
                    q[i] = [0, 1].map(|c| q[i][c] + t * (q[i + 1][c] - q[i][c]));
                }
            }
            let u = a + t * (b - a);
            crate::geom::dist(q[0], jet(k, u, u, true)[0]) <= tol
        })
    };
    let mut i = 0;
    let mut nets: Vec<Vec<[P2; 6]>> = vec![vec![]; n];
    while i + 1 < cuts.len() {
        let (a, b) = (cuts[i], cuts[i + 1]);
        let z: Vec<[P2; 6]> = (0..n).map(|k| bezier(k, a, b)).collect();
        if (0..n).all(|k| good(k, a, b, &z[k])) {
            z.into_iter().enumerate().for_each(|(k, z)| nets[k].push(z));
            i += 1;
        } else {
            if cuts.len() > int!(limit.most.solids_fitted) || b - a < num!(param.range_end.solids_strips) {
                if std::env::var_os("CADASTER_TRACE").is_some() {
                    let k = (0..n).find(|k| !good(*k, a, b, &z[*k])).unwrap_or(0);
                    eprintln!("loft: {} pieces, stuck at {a}..{b} of {:?} on section {k}: {:?} {:?} {:?}; knots {:?}; anchors {:?} {:?}", cuts.len(), s.u, jet(k, a, 0.5 * (a + b), true), jet(k, 0.5 * (a + b), 0.5 * (a + b), true), jet(k, b, 0.5 * (a + b), false), knots[k], s.go[k].u, s.go[k].y);
                }
                return None;
            }
            cuts.insert(i + 1, 0.5 * (a + b));
        }
    }
    let m = cuts.len() - 1;
    // (a joint of two pieces with the same slope is no control point: the knot stands there four times)
    let p: Vec<Vec<P2>> = nets.iter().map(|r| [r[0][0]].into_iter().chain(r.iter().flat_map(|z| z[1..5].to_vec())).chain([r[m - 1][5]]).collect()).collect();
    let w = p.iter().map(|p| vec![1.0; p.len()]).collect();
    Some(Rows { degree: 5, knots: cuts, mults: (0..=m).map(|i| if i == 0 || i == m { 6 } else { 4 }).collect(), p, w })
}

// ---------------------------------------------------------------- from section to section

/// how the sections are joined: degree, knots, and what turns the points on the sections into control points
struct Across {
    degree: usize,
    knots: Vec<f64>,
    mults: Vec<usize>,
    // the inverse of the matrix of the basis functions at the sections
    inv: Vec<Vec<f64>>,
}

impl Across {
    // t: the places of the sections, growing
    fn new(t: &[f64]) -> Option<Across> {
        let n = t.len();
        let p = (n - 1).min(3);
        // (not-a-knot: the second section and the last but one are no knots)
        let inner: &[f64] = if n > 4 { &t[2..n - 2] } else { &[] };
        let knots: Vec<f64> = [t[0]].into_iter().chain(inner.iter().copied()).chain([t[n - 1]]).collect();
        let m = knots.len();
        let u = flat(&knots, p, 1);
        // rows: section i, columns: basis function j
        let row = |x: &f64| {
            let k = (u[p..=n].partition_point(|v| *v <= *x) + p - 1).min(n - 1);
            let mut b = vec![0.0; p + 1];
            b[0] = 1.0;
            for d in 1..=p {
                let mut kept = 0.0;
                for r in 0..d {
                    let (hi, lo) = (u[k + r + 1], u[k + 1 + r - d]);
                    let q = b[r] / (hi - lo);
                    b[r] = kept + (hi - x) * q;
                    kept = (x - lo) * q;
                }
                b[d] = kept;
            }
            let mut row = vec![0.0; n];
            (0..=p).for_each(|j| row[k - p + j] = b[j]);
            row
        };
        let mut a: Vec<Vec<f64>> = t.iter().map(row).collect();
        // Gauss and Jordan with the largest pivot
        let mut inv: Vec<Vec<f64>> = (0..n).map(|i| (0..n).map(|j| (i == j) as u8 as f64).collect()).collect();
        for c in 0..n {
            let r = (c..n).max_by(|x, y| a[*x][c].abs().total_cmp(&a[*y][c].abs()))?;
            if !(a[r][c].abs() > num!(relative.degenerate.solids_new)) {
                return None;
            }
            a.swap(c, r);
            inv.swap(c, r);
            let d = a[c][c];
            for j in 0..n {
                a[c][j] /= d;
                inv[c][j] /= d;
            }
            for r in 0..n {
                let f = a[r][c];
                if r != c && f != 0.0 {
                    for j in 0..n {
                        a[r][j] -= f * a[c][j];
                        inv[r][j] -= f * inv[c][j];
                    }
                }
            }
        }
        Some(Across { degree: p, knots, mults: (0..m).map(|i| if i == 0 || i == m - 1 { p + 1 } else { 1 }).collect(), inv })
    }

    // the control points of the curve through `v` (one point on every section)
    fn points(&self, v: &[P4]) -> Vec<P4> {
        let n = v.len();
        let mut out: Vec<P4> = self.inv.iter().map(|r| std::array::from_fn(|c| r.iter().zip(v).map(|(a, p)| a * p[c]).sum())).collect();
        (out[0], out[n - 1]) = (v[0], v[n - 1]);
        out
    }
}

fn surface(rings: &[&Ring], r: &Rows, a: &Across) -> Option<SplineSurface> {
    let nv = rings.len();
    let plain = r.w.iter().flatten().all(|w| *w == 1.0);
    let (mut points, mut weights) = (vec![], vec![]);
    for i in 0..r.p[0].len() {
        let v: Vec<P4> = (0..nv)
            .map(|k| {
                let (p, w) = (rings[k].lift(r.p[k][i]), r.w[k][i]);
                [p[0] * w, p[1] * w, p[2] * w, w]
            })
            .collect();
        for q in a.points(&v) {
            if plain {
                points.push([q[0], q[1], q[2]]);
            } else {
                // a weight that the curve through the sections drives near to nothing would pull the wall anywhere
                if !(q[3] > num!(relative.result_check.solids_surface)) {
                    return None;
                }
                points.push([q[0] / q[3], q[1] / q[3], q[2] / q[3]]);
                weights.push(q[3]);
            }
        }
    }
    Some(SplineSurface { degree: [r.degree, a.degree], nv, points, weights: (!plain).then_some(weights), knots: [r.knots.clone(), a.knots.clone()], mults: [r.mults.clone(), a.mults.clone()], closed: [false; 2] })
}

// ---------------------------------------------------------------- the body

struct Made {
    b: Body,
    fitted: usize,
    walls: usize,
    rails: Vec<Vec<Vec3>>,
    volume: f64,
}

/// the edges of the body on one section: places, the vertices there, the edges from each to the next
struct Rim {
    at: Vec<f64>,
    v: Vec<VertexId>,
    e: Vec<EdgeId>,
}

impl Rim {
    fn corner(&self, at: f64) -> usize {
        (0..self.at.len()).min_by(|a, b| apart(self.at[*a], at).total_cmp(&apart(self.at[*b], at))).unwrap_or(0)
    }

    // the edges from one place to another
    fn run(&self, a: f64, b: f64) -> Vec<EdgeId> {
        let (i, j, n) = (self.corner(a), self.corner(b), self.at.len());
        (0..if i == j { n } else { (j + n - i) % n }).map(|k| self.e[(i + k) % n]).collect()
    }
}

fn rim(m: &mut Made, r: &Ring, k: usize, more: Vec<f64>) -> Result<Rim, LoftStop> {
    let mut at: Vec<f64> = r.joints.iter().filter(|j| j.tie.is_none() || j.mark != Mark::Soft).map(|j| j.at).chain(more).map(|x| x.rem_euclid(1.0)).collect();
    at.sort_by(f64::total_cmp);
    at.dedup_by(|a, b| apart(*a, *b) < num!(length.same_point.solids));
    if at.len() > 1 && apart(at[0], at[at.len() - 1]) < num!(length.same_point.solids) {
        at.pop();
    }
    let n = at.len();
    if let Some(i) = (0..n).find(|&i| apart(at[i], at[(i + 1) % n]) * r.whole() < num!(length.same_point.solids_rim)) {
        let p = r.point(at[i]);
        return stop(Refusal::NearlySame, Some(k), format!("two corners come within 0.0001 mm of each other at {:.4} {:.4} {:.4}", p[0], p[1], p[2]));
    }
    let v: Vec<VertexId> = at.iter().map(|a| m.b.push_vertex(r.point(*a))).collect();
    let mut e = vec![];
    for i in 0..n {
        let (from, to) = (v[i], v[(i + 1) % n]);
        let parts = r.cut(at[i], at[(i + 1) % n]);
        let no = || LoftStop { why: Refusal::Unsupported, section: Some(k), text: String::from("a side of the outline could not be followed") };
        let [p] = parts.as_slice() else { return Err(no()) };
        let edge = match &p.kind {
            Kind::Line => Edge::Line { from, to },
            Kind::Arc(c, ccw) => Edge::Arc { from, to, center: r.lift(*c), axis: if *ccw { r.n } else { r.n.map(|x| -x) }, radius: sweep_of(p, *c, *ccw).1 },
            Kind::Curve(s) => {
                let c = s.curve().map_err(|_| no())?;
                s.edge(&c, from, to, &|q| r.lift([q[0], q[1]])).map_err(|_| no())?
            }
        };
        e.push(m.b.push_edge(edge));
    }
    Ok(Rim { at, v, e })
}

// the mean way between sections that follow each other: where they stand along the wall
fn stations(rings: &[&Ring], strips: &[Strip]) -> Vec<f64> {
    let mut t = vec![0.0];
    for k in 1..rings.len() {
        let mut sum = 0.0;
        for s in strips {
            for i in 0..4 {
                let u = s.u[0] + (s.u[1] - s.u[0]) * i as f64 / 4.0;
                sum += len(sub3(rings[k].point(s.go[k].at(u, u)[0]), rings[k - 1].point(s.go[k - 1].at(u, u)[0])));
            }
        }
        t.push(t[k - 1] + sum / (4 * strips.len()) as f64);
    }
    t
}

fn walls(m: &mut Made, rings: &[&Ring], strips: &[Strip], low: &Rim, high: &Rim) -> Result<(), LoftStop> {
    let t = stations(rings, strips);
    let across = match Across::new(&t) {
        Some(a) if t.windows(2).all(|w| w[1] > w[0]) => a,
        _ => return stop(Refusal::Unsupported, None, "the sections stand so close or so unevenly that no smooth wall goes through them: use ruled, or leave one out"),
    };
    let last = rings.len() - 1;
    let size = m.b.vertices.iter().flatten().fold(1.0f64, |s, x| s.max(x.abs()));
    // the lines between the walls
    let mut rails: Vec<EdgeId> = vec![];
    for s in strips {
        let at: Vec<P4> = rings
            .iter()
            .zip(&s.a)
            .map(|(r, a)| {
                let p = r.point(*a);
                [p[0], p[1], p[2], 1.0]
            })
            .collect();
        let c: Vec<Vec3> = across.points(&at).iter().map(|p| [p[0], p[1], p[2]]).collect();
        let (from, to) = (low.v[low.corner(s.a[0])], high.v[high.corner(s.a[last])]);
        let (a, b) = (c[0], c[last]);
        let d = sub3(b, a);
        let straight = c.iter().all(|p| {
            let f = dot3(sub3(*p, a), d) / dot3(d, d);
            (-num!(param.range_end.solids)..=1.0 + num!(param.range_end.solids)).contains(&f) && len(sub3(*p, mix(a, b, f))) <= num!(guard.direction.solids_walls) * size
        });
        if straight {
            m.rails.push(vec![a, b]);
            rails.push(m.b.push_edge(Edge::Line { from, to }));
        } else {
            let curve = SplineCurve { degree: across.degree, points: c, weights: None, knots: across.knots.clone(), mults: across.mults.clone(), closed: false };
            m.rails.push((0..=int!(samples.along.solids_path)).map(|k| curve.point(t[last] * k as f64 / int!(samples.along.solids_path, usize) as f64)).collect());
            rails.push(m.b.push_edge(Edge::Spline { from, to, curve: Box::new(curve), range: [t[0], t[last]], meet: None }));
        }
    }
    for (i, s) in strips.iter().enumerate() {
        let pieces: Vec<Vec<Part>> = rings.iter().enumerate().map(|(k, r)| r.cut(s.a[k], s.b[k])).collect();
        let sound = |r: Rows| surface(rings, &r, &across).filter(|s| s.fault().is_none());
        let wall = match if s.plain { exact(&pieces).and_then(sound) } else { None } {
            Some(w) => w,
            None => {
                m.fitted += 1;
                match fitted(rings, s).and_then(sound) {
                    Some(w) => w,
                    None => return stop(Refusal::FilletTolerance, None, "no wall of a sensible size follows the sections within 0.00000001 mm"),
                }
            }
        };
        m.walls += 1;
        m.volume += flux(&wall);
        let mut outer: Loop = low.run(s.a[0], s.b[0]).into_iter().map(|e| (e, false)).collect();
        outer.push((rails[(i + 1) % strips.len()], false));
        outer.extend(high.run(s.a[last], s.b[last]).into_iter().rev().map(|e| (e, true)));
        outer.push((rails[i], true));
        let known = plane_of(&wall, size).map(|s| (s, true)).or_else(|| round_of(rings, &pieces));
        let (surface, outward) = known.unwrap_or_else(|| (Surface::Spline(Arc::new(wall)), true));
        m.b.push_face(Face { surface, outward, outer, inner: vec![] });
    }
    Ok(())
}

// the plane a wall lies in, if it does
fn plane_of(s: &SplineSurface, size: f64) -> Option<Surface> {
    let nu = s.points.len() / s.nv;
    let p = |i: usize, j: usize| s.points[i * s.nv + j];
    // round the four sides of the net: the way of the outline seen from outside
    let round: Vec<Vec3> = (0..nu).map(|i| p(i, 0)).chain((1..s.nv).map(|j| p(nu - 1, j))).chain((0..nu - 1).rev().map(|i| p(i, s.nv - 1))).chain((1..s.nv - 1).rev().map(|j| p(0, j))).collect();
    let o = round[0];
    let mut n = [0.0; 3];
    for w in round.windows(2) {
        let c = cross3(sub3(w[0], o), sub3(w[1], o));
        (0..3).for_each(|i| n[i] += c[i]);
    }
    let l = len(n);
    if !(l > num!(guard.direction.solids_plane_of)) {
        return None;
    }
    let n = n.map(|x| x / l);
    s.points.iter().all(|q| dot3(sub3(*q, o), n).abs() <= num!(length.lies_on.solids_plane_of) * size).then_some(Surface::Plane { origin: o, normal: n })
}

// arcs about one axis with the same sweep, joined by straight lines: a cylinder or a cone
fn round_of(rings: &[&Ring], pieces: &[Vec<Part>]) -> Option<(Surface, bool)> {
    let [a, b] = pieces else { return None };
    let ([a], [b]) = (a.as_slice(), b.as_slice()) else { return None };
    let (Kind::Arc(c0, w0), Kind::Arc(c1, w1)) = (&a.kind, &b.kind) else { return None };
    let ((s0, r0), (s1, r1)) = (sweep_of(a, *c0, *w0), sweep_of(b, *c1, *w1));
    let (o, q) = (rings[0].lift(*c0), rings[1].lift(*c1));
    let h = len(sub3(q, o));
    if w0 != w1 || (s0 - s1).abs() > num!(length.same_geometry.solids_round_of) || !(h > 0.0) {
        return None;
    }
    let z = sub3(q, o).map(|x| x / h);
    let arm = |r: &Ring, p: &Part, c: P2, l: f64| r.lift_way([p.from[0] - c[0], p.from[1] - c[1]]).map(|x| x / l);
    let (x0, x1) = (arm(rings[0], a, *c0, r0), arm(rings[1], b, *c1, r1));
    if len(sub3(x0, x1)) > num!(length.same_geometry.solids_round_of) || len(sub3(z, rings[0].n)) > num!(length.same_geometry.solids_round_of) || len(sub3(z, rings[1].n)) > num!(length.same_geometry.solids_round_of) {
        return None;
    }
    let d = r1 - r0;
    if d.abs() <= num!(length.same_geometry.solids_round_of) {
        return Some((Surface::Cylinder { origin: o, axis: z, radius: r0 }, *w0));
    }
    (d.abs() > num!(length.same_geometry.solids_round_of_2) * h).then(|| (Surface::Cone { origin: o, axis: if d > 0.0 { z } else { z.map(|x| -x) }, radius: r0, half_angle: (d.abs() / h).atan() }, *w0))
}

fn close(m: &mut Made, rings: &[Ring], low: &Rim, high: &Rim) {
    let last = rings.len() - 1;
    for (r, rim, up) in [(&rings[0], low, false), (&rings[last], high, true)] {
        let normal = if up { r.n } else { r.n.map(|x| -x) };
        let outer = if up { rim.e.iter().map(|e| (*e, false)).collect() } else { rim.e.iter().rev().map(|e| (*e, true)).collect() };
        m.b.push_face(Face { surface: Surface::Plane { origin: r.o, normal }, outward: true, outer, inner: vec![] });
        let spans: Vec<Span> = r.parts.iter().flat_map(spans_of).collect();
        m.volume += area(&spans) * dot3(r.o, normal) / 3.0;
    }
}

fn spans_of(p: &Part) -> Vec<Span> {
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

// a third of the integral of S . (dS/du x dS/dv): the share of a wall in the volume
fn flux(s: &SplineSurface) -> f64 {
    let patch = Patch::new(s);
    let rule = gauss(if s.weights.is_some() { 14 } else { 10 });
    let mut sum = 0.0;
    for u in s.knots[0].windows(2) {
        for v in s.knots[1].windows(2) {
            let (hu, hv) = (0.5 * (u[1] - u[0]), 0.5 * (v[1] - v[0]));
            for (x, a) in &rule {
                for (y, b) in &rule {
                    let j = patch.first([u[0] + hu * (1.0 + x), v[0] + hv * (1.0 + y)]);
                    sum += a * b * hu * hv * dot3(j.p, j.cross());
                }
            }
        }
    }
    sum / 3.0
}

// ---------------------------------------------------------------- the proof

fn prove(m: Made) -> Result<Loft, LoftStop> {
    let why = |what: String| LoftStop { why: Refusal::Unsupported, section: None, text: format!("the body did not pass its proof ({what})") };
    let b = m.b;
    b.check().map_err(|e| why(format!("its faces do not close: {e:?}")))?;
    let size = b.vertices.iter().flatten().fold(0.0f64, |s, x| s.max(x.abs()));
    // first whether the walls run through each other: the reason a person can do something about
    let mesh = b.mesh_checked(num!(mesh.chord.solids_prove) * size).map_err(|e| why(format!("a wall folds, or cannot be meshed: {e:?}")))?;
    if !mesh.is_closed() {
        return Err(why(String::from("its mesh is open")));
    }
    if let Some(p) = crossing(&mesh) {
        return stop(Refusal::SelfCrossing, None, format!("a wall runs through another one near {:.3} {:.3} {:.3}: the sections stand too close or turn too much there, or corners go to the wrong partners (tie them, or use ruled)", p[0], p[1], p[2]));
    }
    crate::step_check::check_read(&b, num!(iterate.residual.solids)).map_err(|e| why(e.1))?;
    let v = b.volume_measured().map_err(|e| why(format!("volume: {e:?}")))?;
    let a = b.area_measured().map_err(|e| why(format!("area: {e:?}")))?;
    if !(v.value > 0.0 && (v.value - m.volume).abs() <= num!(relative.result_check.solids_bore_direct) * v.value + v.error + 2.0 * num!(iterate.residual.solids_fit) * a.value) {
        return Err(why(format!("the volume {} is not {}", v.value, m.volume)));
    }
    if !b.mesh_checked(num!(mesh.chord.solids_prove_2) * size).map_err(|e| why(format!("mesh: {e:?}")))?.is_closed() {
        return Err(why(String::from("its fine mesh is open")));
    }
    Ok(Loft { body: b, fitted: m.fitted, walls: m.walls, rails: m.rails })
}

type Box3 = (Vec3, Vec3);

// is there a pair, one of `a` and one of `b` (none: both of a), whose boxes meet and for which f holds: halving the longest way
fn pairs(a: &mut [u32], b: Option<&mut [u32]>, bx: &[Box3], f: &mut dyn FnMut(u32, u32) -> bool) -> bool {
    let around = |ids: &[u32]| {
        ids.iter().fold(([f64::MAX; 3], [f64::MIN; 3]), |(l, h): Box3, i| {
            let b = &bx[*i as usize];
            (std::array::from_fn(|c| l[c].min(b.0[c])), std::array::from_fn(|c| h[c].max(b.1[c])))
        })
    };
    let halves = |ids: &mut [u32]| -> usize {
        let (l, h) = around(ids);
        let c = (0..3).max_by(|a, b| (h[*a] - l[*a]).total_cmp(&(h[*b] - l[*b]))).unwrap_or(0);
        let mid = |i: &u32| bx[*i as usize].0[c] + bx[*i as usize].1[c];
        let n = ids.len() / 2;
        ids.select_nth_unstable_by(n, |a, b| mid(a).total_cmp(&mid(b)));
        n
    };
    let Some(b) = b else {
        if a.len() <= int!(limit.most.solids_pairs) {
            return (0..a.len()).any(|i| (0..i).any(|j| f(a[i], a[j])));
        }
        let mid = halves(a);
        let (p, q) = a.split_at_mut(mid);
        return pairs(p, None, bx, f) || pairs(q, None, bx, f) || pairs(p, Some(q), bx, f);
    };
    let (p, q) = (around(a), around(b));
    if (0..3).any(|c| p.0[c] > q.1[c] || q.0[c] > p.1[c]) {
        return false;
    }
    if a.len() <= int!(limit.most.solids_pairs) && b.len() <= int!(limit.most.solids_pairs) {
        return a.iter().any(|i| b.iter().any(|j| f(*i, *j)));
    }
    let (long, short) = if a.len() >= b.len() { (a, b) } else { (b, a) };
    let mid = halves(long);
    let (p, q) = long.split_at_mut(mid);
    pairs(p, Some(&mut *short), bx, f) || pairs(q, Some(short), bx, f)
}

// where a side of one triangle goes through the inside of the other, by more than `eps` on both sides: a touch does not count
fn pierced(t: &[Vec3; 3], u: &[Vec3; 3], eps: f64) -> Option<Vec3> {
    let c = cross3(sub3(t[1], t[0]), sub3(t[2], t[0]));
    let l = len(c);
    if !(l > eps * eps) {
        return None;
    }
    let n = c.map(|x| x / l);
    let d = u.map(|p| dot3(sub3(p, t[0]), n));
    (0..3).find_map(|i| {
        let (a, b) = (d[i], d[(i + 1) % 3]);
        if a.abs() <= eps || b.abs() <= eps || a * b > 0.0 {
            return None;
        }
        let p = mix(u[i], u[(i + 1) % 3], a / (a - b));
        let inside = (0..3).all(|k| {
            let s = sub3(t[(k + 1) % 3], t[k]);
            dot3(cross3(s, sub3(p, t[k])), n) > eps * len(s)
        });
        inside.then_some(p)
    })
}

/// a place where two triangles of a mesh without a common corner cross
pub(crate) fn crossing(m: &crate::mesh::Mesh) -> Option<Vec3> {
    let t: Vec<[Vec3; 3]> = m.triangles.iter().map(|t| t.map(|i| m.points[i as usize])).collect();
    let ends = |t: &[Vec3; 3], f: fn(f64, f64) -> f64| -> Vec3 { std::array::from_fn(|c| f(f(t[0][c], t[1][c]), t[2][c])) };
    let bx: Vec<Box3> = t.iter().map(|t| (ends(t, f64::min), ends(t, f64::max))).collect();
    let size = m.points.iter().flatten().fold(0.0f64, |s, x| s.max(x.abs()));
    let mut found = None;
    pairs(&mut (0..t.len() as u32).collect::<Vec<_>>(), None, &bx, &mut |i, j| {
        let (a, b) = (m.triangles[i as usize], m.triangles[j as usize]);
        if a.iter().any(|x| b.contains(x)) {
            return false;
        }
        let (a, b) = (&t[i as usize], &t[j as usize]);
        found = pierced(a, b, num!(march.step.solids_crossing) * size).or_else(|| pierced(b, a, num!(march.step.solids_crossing) * size));
        found.is_some()
    });
    found
}
