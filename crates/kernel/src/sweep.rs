// sweep: a closed outline carried along a path (sweep_path.rs: the path and the frame that carries it). The body is a grid: pieces of the path
// times sides of the outline, one wall each.
//   - along lines and arcs of a flat path the walls are planes, cylinders, cones and tori, exactly;
//   - along everything else a wall is a spline of degree 5 both ways that follows the true one within FIT (`Cells`);
//   - where the path runs on smoothly, the section between two walls is the outline itself;
//   - in a sharp corner both walls of a side of the outline end where they meet. A point of the outline that stands `l` to the left moves
//     along the path moved by l; the paths of both sides cross in J(l). Between two lines that is a mitre plane; beside a curve it bends.
//     A path that climbs keeps its height by the same parameter for all l, so both sides come to the corner at one height.
// Every body is proved before it is given out: faces, edges on their faces, closed meshes, the volume against a mesh, no wall through another.

use crate::curved::{checked, holds, Kind, Part, Strand};
use crate::geom::{cross3, dist, dot3, sub3};
use crate::loft::crossing;
use crate::loft_match::{sweep_of, Ring};
use crate::model::*;
use crate::outline::{Outline, Side};
use crate::refusal::Refusal;
use crate::span::{meets, Span};
use crate::spline::SplineCurve;
use crate::spline_surface::{Patch, SplineSurface};
use crate::sweep_path::*;
use std::sync::Arc;

type P2 = [f64; 2];

/// how far a wall may lie beside the true one (mm)
#[allow(dead_code)] const FIT: f64 = crate::numbers::DEFAULT.iterate.residual.solids_fit_2;

/// what `sweep` made
pub struct Swept {
    pub body: Body,
    pub walls: usize,
    /// walls that follow the true ones within 2e-8 mm, not exactly
    pub fitted: usize,
    /// the path lies in a plane; else the section turns least, or stands upright
    pub flat: bool,
    pub closed: bool,
    pub corners: usize,
}

/// The outline (its first number to the right of the path, the second up; `holes` in it: a pipe) carried along the path. `up`: which side of a flat
/// path is up (else as far as it can be: +Z), or the direction an `Upright` section keeps (else +Z). A closed path runs counter-clockwise
/// seen from above, whatever way its pieces were given: right is outside
pub fn sweep(outline: &Outline, holes: &[Outline], pieces: &[PathPiece], closed: bool, up: Option<Vec3>, keep: Keep) -> Result<Swept, SweepStop> {
    let path = path(pieces, closed, up, keep)?;
    // seen along the path: left, up
    let of = |o: &Outline, hole: bool| {
        let ring = Ring::new(&laid(o, &|p| [-p[0], p[1]], true), [[0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]], false, true);
        ring.map_err(|why| SweepStop { why, at: None, text: format!("{} cannot be used: {}", if hole { "a hole of the profile" } else { "the profile" }, match why {
            Refusal::SelfCrossing => "it crosses or touches itself",
            Refusal::NotClosed => "it is not closed",
            _ => "it is no closed outline",
        }) })
    };
    let rings = std::iter::once(of(outline, false)).chain(holes.iter().map(|h| of(h, true))).collect::<Result<Vec<_>, _>>()?;
    apart(outline, holes)?;
    if closed && !holes.is_empty() {
        return stop(Refusal::Unsupported, None, "a closed path with a hole in the profile would be a body with a hollow nobody can reach: not built");
    }
    let sides = rings.iter().enumerate().flat_map(|(i, r)| sides_of(r, i > 0)).collect::<Vec<_>>();
    let mut m = Maker { path: &path, sides, b: Body::empty(), fitted: 0 };
    m.fits()?;
    m.build()?;
    let walls = m.path.walks.len() * m.sides.len();
    prove(m.b).map(|body| Swept { body, walls, fitted: m.fitted, flat: path.flat, closed, corners: path.sharp.iter().filter(|s| **s).count() })
}

fn apart(o: &Outline, holes: &[Outline]) -> Result<(), SweepStop> {
    let bad = |why: Refusal| SweepStop { why, at: None, text: String::from("a hole of the profile touches its outline or another hole, or lies outside") };
    let spans = |o: &Outline| checked(o).map(|v| v.concat()).map_err(bad);
    let all = std::iter::once(o).chain(holes).map(spans).collect::<Result<Vec<_>, _>>()?;
    for i in 1..all.len() {
        for j in 0..i {
            let clash = all[i].iter().any(|a| all[j].iter().any(|b| !meets(a, b, num!(length.contact.solids_apart)).is_empty()));
            let inside = holds(&all[j], all[i][0].start());
            if clash || inside != (j == 0) || (j > 0 && holds(&all[i], all[j][0].start())) {
                return Err(bad(Refusal::HoleOutside));
            }
        }
    }
    Ok(())
}

// ---------------------------------------------------------------- the profile

/// one side of the profile, seen along the path (left, up), the material on its left
struct ProfileSide {
    part: Part,
    /// the number of the next side round the same outline
    next: usize,
    ring: usize,
    walk: Box<dyn Fn(f64) -> P2>,
    /// inner places 0..1 where a derivative jumps
    knots: Vec<f64>,
}

// round an outline counter-clockwise, round a hole the other way
fn sides_of(r: &Ring, hole: bool) -> Vec<ProfileSide> {
    let mut at: Vec<f64> = r.joints.iter().map(|j| j.at).collect();
    // a circle, or a curve that closes smoothly: two halves
    if at.len() < 2 {
        let a = at.first().copied().unwrap_or(0.0);
        at = vec![a, (a + 0.5) % 1.0];
        at.sort_by(f64::total_cmp);
    }
    let n = at.len();
    let mut parts: Vec<Part> = (0..n)
        .map(|i| {
            let (a, b) = (at[i], at[(i + 1) % n]);
            r.cut(a, if b <= a { b + 1.0 } else { b }).remove(0)
        })
        .collect();
    if hole {
        parts.reverse();
        for p in parts.iter_mut() {
            let kind = match &p.kind {
                Kind::Line => Kind::Line,
                Kind::Arc(c, ccw) => Kind::Arc(*c, !*ccw),
                Kind::Curve(s) => Kind::Curve(Strand { spans: s.spans.iter().rev().map(|s| s.reversed()).collect() }),
            };
            *p = Part { from: p.to, to: p.from, kind };
        }
    }
    parts
        .into_iter()
        .enumerate()
        .map(|(i, part)| {
            let knots = match &part.kind {
                Kind::Curve(s) => s.curve().map_or_else(|_| (1..s.spans.len()).map(|k| k as f64 / s.spans.len() as f64).collect(), |c| { let (a, b) = c.domain(); c.knots.iter().map(|k| (k - a) / (b - a)).filter(|k| *k > num!(param.range_end.solids) && *k < 1.0 - num!(param.range_end.solids)).collect() }),
                _ => vec![],
            };
            ProfileSide { walk: walker(&part), part, next: (i + 1) % n, ring: 0, knots }
        })
        .collect()
}

// the points of a side by 0..1 of its length
fn walker(p: &Part) -> Box<dyn Fn(f64) -> P2> {
    let (from, to) = (p.from, p.to);
    let ends = move |x: f64| if x <= 0.0 { Some(from) } else if x >= 1.0 { Some(to) } else { None };
    match &p.kind {
        Kind::Line => Box::new(move |x| [from[0] + x * (to[0] - from[0]), from[1] + x * (to[1] - from[1])]),
        Kind::Arc(c, ccw) => {
            let (c, (s, _)) = (*c, sweep_of(p, *c, *ccw));
            let s = if *ccw { s } else { -s };
            Box::new(move |x| ends(x).unwrap_or_else(|| {
                let (sn, k) = (s * x).sin_cos();
                let d = [from[0] - c[0], from[1] - c[1]];
                [c[0] + d[0] * k - d[1] * sn, c[1] + d[0] * sn + d[1] * k]
            }))
        }
        Kind::Curve(s) => {
            // (by its own parameter: as smooth as by the length, and no search)
            let c = s.curve().ok();
            let spans = s.spans.clone();
            Box::new(move |x| ends(x).unwrap_or_else(|| match &c {
                Some(c) => { let (a, b) = c.domain(); let p = c.point(a + (b - a) * x); [p[0], p[1]] }
                None => { let t = x * spans.len() as f64; let i = (t as usize).min(spans.len() - 1); spans[i].at(t - i as f64) }
            }))
        }
    }
}

// a side as spans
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

// ---------------------------------------------------------------- cells of degree 5 from values alone

/// A function on a row of cells as a spline of degree 5 with an even slope at the breaks. Every cell takes its values at a few places: the slopes
/// at its ends by differences, and two points between. It is linear in the values, so a surface is made of rows, then of columns
struct Cells {
    breaks: Vec<f64>,
}

#[allow(dead_code)] const NEAR: f64 = crate::numbers::DEFAULT.march.step.solids_near;

impl Cells {
    fn mults(&self) -> Vec<usize> {
        let n = self.breaks.len();
        (0..n).map(|i| if i == 0 || i == n - 1 { 6 } else { 4 }).collect()
    }

    // twelve places a cell
    fn sites(&self) -> Vec<f64> {
        self.breaks.windows(2).flat_map(|w| {
            let h = w[1] - w[0];
            let e = num!(march.step.solids_near) * h;
            [w[0], w[0] + e, w[0] + 2.0 * e, w[0] + 3.0 * e, w[0] + 4.0 * e, w[0] + h / 3.0, w[0] + 2.0 * h / 3.0, w[1] - 4.0 * e, w[1] - 3.0 * e, w[1] - 2.0 * e, w[1] - e, w[1]]
        }).collect()
    }

    // the control values from the values at the sites
    fn control(&self, v: &[Vec3]) -> Vec<Vec3> {
        let n = self.breaks.len() - 1;
        let mix = |c: &[(f64, Vec3)]| -> Vec3 { std::array::from_fn(|i| c.iter().map(|(w, p)| w * p[i]).sum()) };
        let slope = |q: [Vec3; 5], e: f64| mix(&[(-25.0 / 12.0 / e, q[0]), (4.0 / e, q[1]), (-3.0 / e, q[2]), (4.0 / 3.0 / e, q[3]), (-0.25 / e, q[4])]);
        let h = |k: usize| self.breaks[k + 1] - self.breaks[k];
        // the slope at a break: from the cell before it (at the start from the one after)
        let d: Vec<Vec3> = (0..=n)
            .map(|k| {
                if k == 0 {
                    slope([v[0], v[1], v[2], v[3], v[4]], num!(march.step.solids_near) * h(0))
                } else {
                    let i = 12 * (k - 1);
                    slope([v[i + 11], v[i + 10], v[i + 9], v[i + 8], v[i + 7]], -num!(march.step.solids_near) * h(k - 1))
                }
            })
            .collect();
        let mut out = vec![v[0]];
        for k in 0..n {
            let q = &v[12 * k..12 * k + 12];
            let (b0, b5) = (q[0], q[11]);
            let (b1, b4) = (along(b0, d[k], h(k) / 5.0), along(b5, d[k + 1], -h(k) / 5.0));
            // values at a third and two thirds: 243 f = 32 b0 + 80 b1 + 80 b2 + 40 b3 + 10 b4 + b5, and the same from the other end
            let x = mix(&[(243.0, q[5]), (-32.0, b0), (-80.0, b1), (-10.0, b4), (-1.0, b5)]);
            let y = mix(&[(243.0, q[6]), (-1.0, b0), (-10.0, b1), (-80.0, b4), (-32.0, b5)]);
            // 80 b2 + 40 b3 = x, 40 b2 + 80 b3 = y
            out.extend([b1, mix(&[(2.0 / 120.0, x), (-1.0 / 120.0, y)]), mix(&[(-1.0 / 120.0, x), (2.0 / 120.0, y)]), b4]);
        }
        out.push(v[v.len() - 1]);
        out
    }

    fn curve(&self, f: &dyn Fn(f64) -> Vec3) -> SplineCurve {
        let v: Vec<Vec3> = self.sites().into_iter().map(f).collect();
        SplineCurve { degree: 5, points: self.control(&v), weights: None, knots: self.breaks.clone(), mults: self.mults(), closed: false }
    }

    /// breaks fine enough for all these functions; None: too many
    fn fine(mut breaks: Vec<f64>, f: &[&dyn Fn(f64) -> Vec3], tol: f64) -> Option<Cells> {
        for _ in 0..int!(steps.bisection.solids_fine) {
            let c = Cells { breaks };
            let made: Vec<SplineCurve> = f.iter().map(|f| c.curve(f)).collect();
            let mut out = vec![c.breaks[0]];
            for w in c.breaks.windows(2) {
                let bad = made.iter().zip(f).any(|(m, f)| [num!(samples.along.solids_fine), 0.5, num!(samples.along.solids_fine_2)].iter().any(|t| { let x = w[0] + t * (w[1] - w[0]); !(len(sub3(m.point(x), f(x))) <= tol) }));
                if bad {
                    out.push(0.5 * (w[0] + w[1]));
                }
                out.push(w[1]);
            }
            if out.len() == c.breaks.len() {
                return Some(c);
            }
            if out.len() > int!(limit.most.solids_fine) {
                return None;
            }
            breaks = out;
        }
        None
    }
}

// ---------------------------------------------------------------- walls

struct Maker<'a> {
    path: &'a Path,
    sides: Vec<ProfileSide>,
    b: Body,
    fitted: usize,
}

/// what is made in one corner for a point `l` to the left: how far the piece before goes on beyond its end, the one after begins before its start
/// (below 0: they are cut shorter), and the point where they meet
struct Meet {
    before: f64,
    after: f64,
    at: Vec3,
}

impl Maker<'_> {
    fn moved(&self, w: &Walk, l: f64, s: f64) -> Vec3 {
        let f = w.stand(s);
        along(f.p, f.left, l)
    }

    fn before(&self, i: usize) -> usize {
        (i + self.path.walks.len() - 1) % self.path.walks.len()
    }

    // the corner at the start of piece i
    fn meet(&self, i: usize, l: f64) -> Option<Meet> {
        let (a, b) = (&self.path.walks[self.before(i)], &self.path.walks[i]);
        let up = b.up()?;
        let (s, t) = (a.stand(a.l), b.stand(0.0));
        let turn = dot3(cross3(s.t, t.t), up).atan2(dot3(s.t, t.t));
        let level = |v: Vec3| along(v, up, -dot3(v, up));
        let first = -l * (0.5 * turn).tan();
        if first == 0.0 {
            return Some(Meet { before: 0.0, after: 0.0, at: t.p });
        }
        // (x beyond the end of a, y before the start of b)
        let (mut x, mut y) = (first, first);
        for _ in 0..int!(steps.newton.solids_crossings) {
            let (f, g) = (a.stand(a.l + x), b.stand(-y));
            let e = level(sub3(along(g.p, g.left, l), along(f.p, f.left, l)));
            if len(e) <= num!(length.zero_edge.solids_meet) {
                let at = along(f.p, f.left, l);
                // (a curve that turns far on its way beyond its end is no longer what was drawn)
                if dot3(f.t, s.t) < num!(angle.limit.solids_one_crossing) || dot3(g.t, t.t) < num!(angle.limit.solids_one_crossing) {
                    return None;
                }
                // the height of the corner itself
                return Some(Meet { before: x, after: y, at: along(at, up, dot3(sub3(t.p, at), up)) });
            }
            // how fast the moved points go: numerically, for the bend of the pieces counts
            let h = num!(param.difference_step.solids_meet);
            let u = level(sub3(self.moved(a, l, a.l + x + h), self.moved(a, l, a.l + x - h))).map(|v| v / (2.0 * h));
            let v = level(sub3(self.moved(b, l, -y + h), self.moved(b, l, -y - h))).map(|v| v / (2.0 * h));
            // e = dx u + dy v
            let det = dot3(cross3(u, v), up);
            if det.abs() < num!(angle.parallel.solids_path) {
                return None;
            }
            let (dx, dy) = (dot3(cross3(e, v), up) / det, dot3(cross3(u, e), up) / det);
            (x, y) = (x + dx, y + dy);
            if !(x > -a.l && y > -b.l && x.abs() + y.abs() < num!(march.reach.solids_meet) * (l.abs() + 1.0)) {
                return None;
            }
        }
        None
    }

    fn corner(&self, i: usize, p: P2) -> Option<Vec3> {
        let up = self.path.walks[i].up()?;
        Some(along(self.meet(i, p[0])?.at, up, p[1]))
    }

    // is the corner at the start of piece i one between two lines
    fn mitre(&self, i: usize) -> bool {
        self.path.flat && [self.before(i), i].iter().all(|k| matches!(self.path.walks[*k].piece, PathPiece::Line { .. }))
    }

    fn place(&self) -> impl Fn(&Stand, P2) -> Vec3 {
        |f: &Stand, p: P2| along(along(f.p, f.left, p[0]), f.up, p[1])
    }

    /// nothing folds: along every piece the profile stays nearer than the smallest radius on its side, and corners leave something of every piece
    fn fits(&self) -> Result<(), SweepStop> {
        let reach: Vec<P2> = self.sides.iter().flat_map(|s| (0..=int!(samples.along.solids_fits)).map(|k| (s.walk)(f64::from(k) / int!(samples.along.solids_fits, usize) as f64)).collect::<Vec<_>>()).collect();
        let (lo, hi) = reach.iter().fold((f64::MAX, f64::MIN), |(a, b), p| (a.min(p[0]), b.max(p[0])));
        let far = reach.iter().map(|p| p[0].hypot(p[1])).fold(0.0, f64::max);
        for w in &self.path.walks {
            if matches!(w.piece, PathPiece::Line { .. }) {
                continue;
            }
            let n = 64.max(int!(samples.along.solids_new, usize) * (w.knots.len() + 1));
            for k in 0..n {
                let (a, b) = (w.l * k as f64 / n as f64, w.l * (k + 1) as f64 / n as f64);
                let (f, g) = (w.stand(a), w.stand(b));
                let bend: Vec3 = sub3(g.t, f.t).map(|x| x / (b - a));
                // how far to the inside of the bend the profile reaches
                let bad = if w.up().is_some() {
                    let k = dot3(bend, f.left);
                    k * lo >= num!(angle.limit.solids_fits) || k * hi >= num!(angle.limit.solids_fits)
                } else {
                    reach.iter().any(|p| dot3(bend, f.left) * p[0] + dot3(bend, f.up) * p[1] >= num!(angle.limit.solids_fits))
                };
                if bad {
                    let r = 1.0 / len(bend);
                    return stop(Refusal::SelfOverlap, Some(f.p), format!("the path bends there with a radius of {r:.3} mm, and the profile reaches {far:.3} mm from it: on the inside of the bend it would fold"));
                }
            }
        }
        let n = self.path.walks.len();
        for i in 0..n {
            let w = &self.path.walks[i];
            let next = (i + 1) % n;
            let (s, e) = (self.path.sharp[i], self.path.sharp[next] && (self.path.closed || next > 0));
            for l in [lo, hi] {
                let lost = |c: usize, before: bool| -> Result<f64, SweepStop> {
                    let Some(m) = self.meet(c, l) else {
                        return stop(Refusal::SelfOverlap, Some(self.path.walks[c].at(0.0).0), "the profile does not find room in that corner of the path: the pieces beside it are too short or bend too much");
                    };
                    Ok(if before { m.before } else { m.after })
                };
                let gone = if s { lost(i, false)? } else { 0.0 } + if e { lost(next, true)? } else { 0.0 };
                if w.l + gone < num!(relative.result_check.solids_fits) * w.l.max(num!(relative.result_check.solids_fits)) {
                    return stop(Refusal::SelfOverlap, Some(w.at(0.5 * w.l).0), "the profile is wider than that piece of the path between two corners is long: on the inside the corners would cross");
                }
            }
        }
        Ok(())
    }

    fn build(&mut self) -> Result<(), SweepStop> {
        let (n, m) = (self.path.walks.len(), self.sides.len());
        // the rings: every side knows the next one round its own outline
        let mut start = 0;
        let mut next = vec![0; m];
        let mut ring = 0;
        for i in 0..m {
            next[i] = start + self.sides[i].next;
            self.sides[i].ring = ring;
            if self.sides[i].next == 0 {
                (start, ring) = (i + 1, ring + 1);
            }
        }
        // the sections: at the start of every piece, and at the end of an open path
        let count = if self.path.closed { n } else { n + 1 };
        let (mut corners, mut across): (Vec<Vec<VertexId>>, Vec<Vec<EdgeId>>) = (vec![], vec![]);
        for j in 0..count {
            let lost = |t: &str, at: Vec3| SweepStop { why: Refusal::Unsupported, at: Some(at), text: String::from(t) };
            let (w, s) = if j < n { (&self.path.walks[j], 0.0) } else { (&self.path.walks[n - 1], self.path.walks[n - 1].l) };
            let f = w.stand(s);
            let sharp = j < n && self.path.sharp[j];
            let put = self.place();
            let points = (0..m).map(|i| if sharp { self.corner(j, self.sides[i].part.from) } else { Some(put(&f, self.sides[i].part.from)) }).collect::<Option<Vec<_>>>().ok_or_else(|| lost("the walls do not meet in that corner", f.p))?;
            let v: Vec<VertexId> = points.into_iter().map(|p| self.b.push_vertex(p)).collect();
            let mut e = vec![];
            for i in 0..m {
                let (from, to) = (v[i], v[next[i]]);
                let edge = if !sharp {
                    self.section(&f, &self.sides[i].part, from, to, [1.0, 0.0])
                } else if self.mitre(j) {
                    // in the plane between two lines: the outline made wider to the side
                    let far = self.meet(j, 1.0).ok_or_else(|| lost("the walls do not meet in that corner", f.p))?;
                    let d = sub3(far.at, f.p);
                    let k = len(d);
                    let g = Stand { left: d.map(|x| x / k), ..f };
                    self.section(&g, &self.sides[i].part, from, to, [k, 0.0])
                } else {
                    let side = &self.sides[i];
                    let at = |x: f64| self.corner(j, (side.walk)(x)).unwrap_or([f64::NAN; 3]);
                    let c = Cells::fine(self.over(side), &[&at], num!(iterate.residual.solids_fit_2)).ok_or_else(|| lost("the walls do not meet cleanly in that corner", f.p))?;
                    let curve = c.curve(&at);
                    let range = [0.0, 1.0];
                    Some(Edge::Spline { from, to, curve: Box::new(curve), range, meet: None })
                };
                let edge = edge.ok_or_else(|| lost("a side of the profile could not be laid there", f.p))?;
                e.push(self.b.push_edge(edge));
            }
            corners.push(v);
            across.push(e);
        }
        for p in 0..n {
            let q = (p + 1) % count;
            let (sharp0, sharp1) = (self.path.sharp[p], self.path.sharp[(p + 1) % n] && (self.path.closed || p + 1 < n));
            let run = Run { sharp: [sharp0, sharp1], wide: self.wide(p, sharp0, sharp1) };
            let breaks = self.path_breaks(p, &run);
            // the edges along the path
            let mut rails = vec![];
            for i in 0..m {
                let (from, to) = (corners[p][i], corners[q][i]);
                let at = self.sides[i].part.from;
                rails.push(self.rail(p, &run, &breaks, at, from, to)?);
            }
            for i in 0..m {
                let outer = vec![(across[p][i], false), (rails[next[i]], false), (across[q][i], true), (rails[i], true)];
                let (surface, outward, fitted) = self.wall(p, i, &run, &breaks)?;
                self.fitted += usize::from(fitted);
                self.b.push_face(Face { surface, outward, outer, inner: vec![] });
            }
        }
        if !self.path.closed {
            let rings = self.sides.iter().map(|s| s.ring).max().unwrap_or(0) + 1;
            for (j, last) in [(0, false), (n, true)] {
                let f = if last { self.path.walks[n - 1].stand(self.path.walks[n - 1].l) } else { self.path.walks[0].stand(0.0) };
                // (seen along the path the section runs counter-clockwise)
                let t = cross3(f.left, f.up);
                let of = |r: usize| -> Loop {
                    let e = (0..m).filter(|i| self.sides[*i].ring == r).map(|i| across[j][i]);
                    if last { e.map(|e| (e, false)).collect() } else { let mut v: Loop = e.map(|e| (e, true)).collect(); v.reverse(); v }
                };
                let normal = if last { t } else { t.map(|x| -x) };
                let face = Face { surface: Surface::Plane { origin: f.p, normal }, outward: true, outer: of(0), inner: (1..rings).map(of).collect() };
                self.b.push_face(face);
            }
        }
        Ok(())
    }

    // a side of the outline laid into a plane by a frame, its first number stretched by k[0]: exactly
    fn section(&self, f: &Stand, p: &Part, from: VertexId, to: VertexId, k: P2) -> Option<Edge> {
        let put = self.place();
        let k = k[0];
        match &p.kind {
            Kind::Line => Some(Edge::Line { from, to }),
            Kind::Arc(c, ccw) if k == 1.0 => {
                let z = cross3(f.left, f.up);
                Some(Edge::Arc { from, to, center: put(f, *c), axis: if *ccw { z } else { z.map(|x| -x) }, radius: sweep_of(p, *c, *ccw).1 })
            }
            _ => {
                let s = Strand { spans: spans_of(p).iter().map(|s| s.mapped(|p| [k * p[0], p[1]])).collect() };
                let c = s.curve().ok()?;
                s.edge(&c, from, to, &|q| put(f, [q[0], q[1]])).ok()
            }
        }
    }

    // breaks along a side: where it has a knot, and where it goes over the path (there both sides of a corner change their law)
    fn over(&self, s: &ProfileSide) -> Vec<f64> {
        let mut out = vec![0.0, 1.0];
        out.extend(&s.knots);
        let n = 64;
        for k in 0..n {
            let (mut a, mut b) = (f64::from(k) / f64::from(n), f64::from(k + 1) / f64::from(n));
            let (x, y) = ((s.walk)(a)[0], (s.walk)(b)[0]);
            if x == 0.0 {
                out.push(a);
            }
            if x * y < 0.0 {
                for _ in 0..int!(steps.bisection.solids_back) {
                    let m = 0.5 * (a + b);
                    if (s.walk)(m)[0] * x > 0.0 { a = m } else { b = m }
                }
                out.push(0.5 * (a + b));
            }
        }
        out.sort_by(f64::total_cmp);
        out.dedup_by(|a, b| *a - *b < num!(param.range_end.solids_strips));
        let last = out.len() - 1;
        out[last] = 1.0;
        out
    }

    // over how much of the piece the ends are stretched to reach the corners
    fn wide(&self, p: usize, s0: bool, s1: bool) -> f64 {
        let n = self.path.walks.len();
        let l = self.path.walks[p].l;
        let reach = self.sides.iter().flat_map(|s| (0..=int!(samples.along.solids_new)).map(|k| (s.walk)(f64::from(k) / int!(samples.along.solids_new, usize) as f64)[0])).fold((0.0f64, 0.0f64), |(a, b), x| (a.min(x), b.max(x)));
        let mut most = 0.0f64;
        for l in [reach.0, reach.1] {
            if s0 {
                most = most.max(self.meet(p, l).map_or(0.0, |m| m.after.abs()));
            }
            if s1 {
                most = most.max(self.meet((p + 1) % n, l).map_or(0.0, |m| m.before.abs()));
            }
        }
        (8.0 * most).min(if s0 && s1 { 0.5 * l } else { l })
    }

    fn path_breaks(&self, p: usize, r: &Run) -> Vec<f64> {
        let w = &self.path.walks[p];
        let mut out = vec![0.0, w.l];
        out.extend(&w.knots);
        if r.sharp[0] {
            out.push(r.wide);
        }
        if r.sharp[1] {
            out.push(w.l - r.wide);
        }
        out.sort_by(f64::total_cmp);
        out.dedup_by(|a, b| *a - *b < num!(length.zero_edge.solids_path_breaks) * w.l);
        let last = out.len() - 1;
        out[last] = w.l;
        out
    }

    // the true wall: the point p of the profile at the length s of piece i
    fn truth(&self, i: usize, r: &Run, p: P2, meets: &[Option<Meet>; 2]) -> impl Fn(f64) -> Vec3 + '_ {
        let w = &self.path.walks[i];
        let (before, after) = (meets[0].as_ref().map(|m| (m.after, m.at)), meets[1].as_ref().map(|m| (m.before, m.at)));
        let wide = r.wide;
        move |s: f64| {
            let Some(up) = w.up() else {
                let f = w.stand(s);
                return along(along(f.p, f.left, p[0]), f.up, p[1]);
            };
            // the corners themselves, number for number
            if let (Some((_, at)), true) = (before, s <= 0.0) {
                return along(at, up, p[1]);
            }
            if let (Some((_, at)), true) = (after, s >= w.l) {
                return along(at, up, p[1]);
            }
            // the ends stretched: evenly up to the second derivative where that begins
            let mut to = s;
            if let Some((x, _)) = before.filter(|_| s < wide) {
                to -= x * ((wide - s) / wide).powi(3);
            }
            if let Some((x, _)) = after.filter(|_| s > w.l - wide) {
                to += x * ((s - w.l + wide) / wide).powi(3);
            }
            let (f, own) = (w.stand(to), w.stand(s.clamp(0.0, w.l)).p);
            // (the height of the path at s, wherever the point is seen from above)
            let q = along(f.p, f.left, p[0]);
            along(q, up, dot3(sub3(own, q), up) + p[1])
        }
    }

    fn meets(&self, i: usize, r: &Run, l: f64) -> [Option<Meet>; 2] {
        let n = self.path.walks.len();
        [if r.sharp[0] { self.meet(i, l) } else { None }, if r.sharp[1] { self.meet((i + 1) % n, l) } else { None }]
    }

    fn rail(&mut self, i: usize, r: &Run, breaks: &[f64], p: P2, from: VertexId, to: VertexId) -> Result<EdgeId, SweepStop> {
        let w = &self.path.walks[i];
        let edge = match &w.piece {
            PathPiece::Line { .. } if self.path.flat => Edge::Line { from, to },
            PathPiece::Arc { center, axis, .. } if self.path.flat => {
                let c = along(*center, w.up().unwrap_or(*axis), p[1]);
                Edge::Arc { from, to, center: c, axis: *axis, radius: len(sub3(self.b.pos(from), c)) }
            }
            _ => {
                let meets = self.meets(i, r, p[0]);
                let f = self.truth(i, r, p, &meets);
                let Some(c) = Cells::fine(breaks.to_vec(), &[&f], num!(iterate.residual.solids_fit_2)) else { return stop(Refusal::FilletTolerance, Some(w.at(0.5 * w.l).0), "no edge of a sensible size follows the path there") };
                let curve = c.curve(&f);
                let (a, b) = (self.b.pos(from), self.b.pos(to));
                let d = sub3(b, a);
                if curve.points.iter().all(|q| len(cross3(sub3(*q, a), d)) <= num!(length.lies_on.solids_rail) * len(d)) {
                    Edge::Line { from, to }
                } else {
                    Edge::Spline { from, to, curve: Box::new(curve), range: [0.0, w.l], meet: None }
                }
            }
        };
        Ok(self.b.push_edge(edge))
    }

    // the wall over one side along piece i, and whether it is fitted
    fn wall(&self, i: usize, side: usize, r: &Run, breaks: &[f64]) -> Result<(Surface, bool, bool), SweepStop> {
        let w = &self.path.walks[i];
        if let Some(s) = self.exact(i, side) {
            return Ok((s.0, s.1, false));
        }
        let s = &self.sides[side];
        let none = |t: &str| SweepStop { why: Refusal::FilletTolerance, at: Some(w.at(0.5 * w.l).0), text: String::from(t) };
        if !r.sharp[0] && !r.sharp[1] {
            // without a corner a wall is the outline exactly, carried by three curves: the path, left and up
            let far = self.sides.iter().flat_map(|s| (0..=int!(samples.along.solids_new)).map(|k| (s.walk)(f64::from(k) / int!(samples.along.solids_new, usize) as f64))).map(|p| p[0].hypot(p[1])).fold(num!(length.smallest_size.solids_wall), f64::max);
            let (c, x, y) = (|t: f64| w.stand(t).p, |t: f64| w.stand(t).left.map(|v| v * far), |t: f64| w.stand(t).up.map(|v| v * far));
            let long = Cells::fine(breaks.to_vec(), &[&c, &x, &y], num!(mesh.heuristic.solids_cost) * num!(iterate.residual.solids_fit_2)).ok_or_else(|| none("no wall of a sensible size follows the path there"))?;
            let pieces = if let Kind::Arc(c, ccw) = &s.part.kind { (sweep_of(&s.part, *c, *ccw).0 / 2.1).ceil().max(num!(mesh.heuristic.solids_wall_2)) as usize } else { 1 };
            let f = crate::loft::form(&s.part, pieces).ok_or_else(|| none("no wall of a sensible size follows the profile there"))?;
            let [c, x, y] = [long.curve(&c), long.curve(&x), long.curve(&y)].map(|c| c.points);
            let nv = c.len();
            let plain = f.q.iter().all(|q| q[2] == 1.0);
            let n = f.knots.len();
            let inner = if f.degree == 2 { 2 } else { 1 };
            let made = SplineSurface {
                degree: [f.degree, 5],
                nv,
                points: f.q.iter().flat_map(|q| (0..nv).map(|j| along(along(c[j], x[j], q[0] / q[2] / far), y[j], q[1] / q[2] / far)).collect::<Vec<_>>()).collect(),
                weights: (!plain).then(|| f.q.iter().flat_map(|q| vec![q[2]; nv]).collect()),
                knots: [f.knots.clone(), long.breaks.clone()],
                mults: [(0..n).map(|i| if i == 0 || i == n - 1 { f.degree + 1 } else { inner }).collect(), long.mults()],
                closed: [false; 2],
            };
            return Ok(flat_or(made));
        }
        // breaks along the path that serve several points of the side, and along the side at several places of the path
        let picks: Vec<f64> = { let o = self.over(s); let mut v = o.clone(); v.extend(o.windows(2).flat_map(|w| [w[0] + (w[1] - w[0]) / 3.0, w[0] + 2.0 * (w[1] - w[0]) / 3.0])); v };
        let at_side: Vec<(P2, [Option<Meet>; 2])> = picks.iter().map(|x| { let p = (s.walk)(*x); (p, self.meets(i, r, p[0])) }).collect();
        let ways: Vec<Box<dyn Fn(f64) -> Vec3 + '_>> = at_side.iter().map(|(p, m)| Box::new(self.truth(i, r, *p, m)) as Box<dyn Fn(f64) -> Vec3>).collect();
        let long = Cells::fine(breaks.to_vec(), &ways.iter().map(|f| f.as_ref()).collect::<Vec<_>>(), num!(mesh.heuristic.solids_wall) * num!(iterate.residual.solids_fit_2)).ok_or_else(|| none("no wall of a sensible size follows the path there"))?;
        let spots: Vec<f64> = { let b = &long.breaks; [b[0], b[b.len() - 1]].into_iter().chain((0..6).map(|k| b[0] + (b[b.len() - 1] - b[0]) * (f64::from(k) + 0.37) / 6.0)).collect() };
        let point = |x: f64, t: f64| { let p = (s.walk)(x); let m = self.meets(i, r, p[0]); self.truth(i, r, p, &m)(t) };
        let round: Vec<Box<dyn Fn(f64) -> Vec3 + '_>> = spots.iter().map(|t| { let t = *t; Box::new(move |x: f64| point(x, t)) as Box<dyn Fn(f64) -> Vec3> }).collect();
        let start = if r.sharp.iter().any(|x| *x) { self.over(s) } else { let mut v = vec![0.0, 1.0]; v.extend(&s.knots); v.sort_by(f64::total_cmp); v };
        let wide = Cells::fine(start, &round.iter().map(|f| f.as_ref()).collect::<Vec<_>>(), num!(mesh.heuristic.solids_wall) * num!(iterate.residual.solids_fit_2)).ok_or_else(|| none("no wall of a sensible size follows the profile there"))?;
        // all values, the rows along the path first
        let t = long.sites();
        let rows: Vec<Vec<Vec3>> = wide.sites().iter().map(|x| {
            let p = (s.walk)(*x);
            let m = self.meets(i, r, p[0]);
            let f = self.truth(i, r, p, &m);
            long.control(&t.iter().map(|t| f(*t)).collect::<Vec<_>>())
        }).collect();
        let nv = rows[0].len();
        let columns: Vec<Vec<Vec3>> = (0..nv).map(|j| wide.control(&rows.iter().map(|r| r[j]).collect::<Vec<_>>())).collect();
        let nu = columns[0].len();
        let made = SplineSurface { degree: [5, 5], nv, points: (0..nu).flat_map(|i| columns.iter().map(move |c| c[i])).collect(), weights: None, knots: [wide.breaks.clone(), long.breaks.clone()], mults: [wide.mults(), long.mults()], closed: [false; 2] };
        if made.fault().is_some() {
            return Err(none("the wall there has no size"));
        }
        // looked at between the places it was made from
        let patch = Patch::new(&made);
        let mut off = 0.0f64;
        for a in wide.breaks.windows(2) {
            for x in [num!(samples.along.solids_wall), num!(samples.along.solids_wall_3)] {
                let p = (s.walk)(a[0] + x * (a[1] - a[0]));
                let m = self.meets(i, r, p[0]);
                let f = self.truth(i, r, p, &m);
                for b in long.breaks.windows(2) {
                    for y in [num!(samples.along.solids_wall_2), num!(samples.along.solids_wall_4)] {
                        let (u, v) = (a[0] + x * (a[1] - a[0]), b[0] + y * (b[1] - b[0]));
                        off = off.max(len(sub3(patch.spot([u, v]), f(v))));
                    }
                }
            }
        }
        if !(off <= num!(relative.factor_on_tolerance.solids_wall) * num!(iterate.residual.solids_fit_2)) {
            return Err(none(&format!("the wall there could not be followed ({off:.1e} mm off)")));
        }
        Ok(flat_or(made))
    }

    // along a line or an arc of a flat path
    fn exact(&self, i: usize, side: usize) -> Option<(Surface, bool)> {
        if !self.path.flat {
            return None;
        }
        let w = &self.path.walks[i];
        let up = w.up()?;
        let f = w.stand(0.0);
        let put = self.place();
        let p = &self.sides[side].part;
        let d = [p.to[0] - p.from[0], p.to[1] - p.from[1]];
        let l = dist(p.from, p.to);
        match (&w.piece, &p.kind) {
            (PathPiece::Line { .. }, Kind::Line) => {
                // (seen along the path the material is on the left of the side)
                let normal = std::array::from_fn(|k| (d[1] * f.left[k] - d[0] * f.up[k]) / l);
                Some((Surface::Plane { origin: put(&f, p.from), normal }, true))
            }
            (PathPiece::Line { .. }, Kind::Arc(c, ccw)) => Some((Surface::Cylinder { origin: put(&f, *c), axis: f.t, radius: sweep_of(p, *c, *ccw).1 }, *ccw)),
            (PathPiece::Line { .. }, Kind::Curve(s)) => {
                // longer than the piece at both ends: corners may lie beyond them
                let n = self.path.walks.len();
                let reach = [i, (i + 1) % n].iter().filter(|k| self.path.sharp[**k]).flat_map(|k| self.sides.iter().flat_map(move |s| (0..=int!(samples.along.solids_new)).map(move |x| (k, (s.walk)(f64::from(x) / int!(samples.along.solids_new, usize) as f64)[0])))).map(|(k, x)| self.meet(*k, x).map_or(0.0, |m| m.before.abs().max(m.after.abs()))).fold(0.0, f64::max);
                let e = if reach > 0.0 { 1.5 * reach } else { 0.0 };
                let g = Stand { p: along(f.p, f.t, -e), ..f };
                let c = s.curve().ok()?.mapped(&|q| put(&g, [q[0], q[1]]));
                Some((Surface::Spline(Arc::new(crate::step_swept::extruded(&c, f.t.map(|x| x * (w.l + 2.0 * e))))), true))
            }
            (PathPiece::Arc { center, axis, .. }, _) => {
                // the outline by its distance from the axis of the arc: out > 0 away from it
                let left = dot3(*axis, up) > 0.0;
                let big = len(sub3(f.p, *center));
                let rho = |q: P2| if left { big - q[0] } else { big + q[0] };
                let c = |h: f64| along(*center, up, h);
                match &p.kind {
                    Kind::Line => {
                        let (r0, r1) = (rho(p.from), rho(p.to));
                        if d[1].abs() <= num!(length.same_geometry.solids_exact) * l {
                            // level: a ring in a plane; the material lies on the left of the side
                            let normal = if d[0] > 0.0 { up.map(|x| -x) } else { up };
                            return Some((Surface::Plane { origin: c(p.from[1]), normal }, true));
                        }
                        // does the outside look away from the axis: the normal of the side to its right, against `out`
                        let out = if left { d[1] < 0.0 } else { d[1] > 0.0 };
                        if (r1 - r0).abs() <= num!(length.same_geometry.solids_exact) * l {
                            return Some((Surface::Cylinder { origin: c(p.from[1]), axis: up, radius: r0 }, out));
                        }
                        let widens = (r1 - r0) * d[1] > 0.0;
                        Some((Surface::Cone { origin: c(p.from[1]), axis: if widens { up } else { up.map(|x| -x) }, radius: r0, half_angle: ((r1 - r0).abs() / d[1].abs()).atan() }, out))
                    }
                    Kind::Arc(k, ccw) => {
                        let (major, minor) = (rho(*k), sweep_of(p, *k, *ccw).1);
                        (major > num!(relative.result_check.solids_exact) * minor).then(|| (Surface::Torus { origin: c(k[1]), axis: up, major, minor }, *ccw))
                    }
                    Kind::Curve(_) => None,
                }
            }
            _ => None,
        }
    }
}

// a wall that lies in a plane is one
fn flat_or(s: SplineSurface) -> (Surface, bool, bool) {
    let (nu, nv) = (s.points.len() / s.nv, s.nv);
    let (o, c, d) = (s.points[0], s.points[(nu - 1) * nv], s.points[nu * nv - 1]);
    let z = cross3(sub3(d, o), sub3(s.points[nv - 1], c));
    if len(z) > num!(guard.direction.solids_plane_of) {
        let z = unit(z);
        if s.points.iter().all(|q| dot3(sub3(*q, o), z).abs() <= num!(length.lies_on.solids_rail)) {
            let patch = Patch::new(&s);
            let j = patch.first([0.5 * (patch.lo[0] + patch.hi[0]), 0.5 * (patch.lo[1] + patch.hi[1])]);
            let normal = if dot3(j.cross(), z) > 0.0 { z } else { z.map(|x| -x) };
            return (Surface::Plane { origin: o, normal }, true, false);
        }
    }
    (Surface::Spline(Arc::new(s)), true, true)
}

struct Run {
    sharp: [bool; 2],
    wide: f64,
}

// ---------------------------------------------------------------- the proof

fn prove(b: Body) -> Result<Body, SweepStop> {
    let why = |what: String| SweepStop { why: Refusal::Unsupported, at: None, text: format!("the body did not pass its proof ({what})") };
    b.check().map_err(|e| why(format!("its faces do not close: {e:?}")))?;
    let size = b.vertices.iter().flatten().fold(0.0f64, |s, x| s.max(x.abs()));
    let coarse = (num!(mesh.chord.solids_prove) * size).min(num!(mesh.chord.solids_helix_steps));
    let mesh = b.mesh_checked(coarse).map_err(|e| why(format!("a wall folds, or cannot be meshed: {e:?}")))?;
    if !mesh.is_closed() {
        return Err(why(String::from("its mesh is open")));
    }
    if let Some(p) = crossing(&mesh) {
        return stop(Refusal::SelfOverlap, Some(p), "the body would run through itself there: the profile is too wide for the path, or the path comes back to where it was");
    }
    crate::step_check::check_read(&b, num!(iterate.residual.solids)).map_err(|e| why(e.1))?;
    let v = b.volume_measured().map_err(|e| why(format!("volume: {e:?}")))?;
    let chord = num!(mesh.heuristic.solids_screw_mesh) * coarse;
    let fine = b.mesh_checked(chord).map_err(|e| why(format!("mesh: {e:?}")))?;
    let (mut six, mut skin) = (0.0, 0.0);
    let c = fine.points[0];
    for t in &fine.triangles {
        let [p, q, r] = t.map(|i| sub3(fine.points[i as usize], c));
        six += dot3(p, cross3(q, r));
        skin += 0.5 * len(cross3(sub3(q, p), sub3(r, p)));
    }
    if !(fine.is_closed() && v.value > 0.0 && (v.value - six / 6.0).abs() <= num!(relative.result_check.solids_prove_2) * chord * skin + v.error) {
        return Err(why(format!("the volume {} is not that of its mesh, {}", v.value, six / 6.0)));
    }
    Ok(b)
}

/// the profile as it was drawn on a plane, in the numbers `sweep` takes, when the path goes through that plane at `c`
pub fn profile_at(outline: &Outline, origin: Vec3, x: Vec3, y: Vec3, c: &PathCrossing) -> Outline {
    let f = |p: P2| -> P2 {
        let q = sub3(along(along(origin, x, p[0]), y, p[1]), c.point);
        [dot3(q, c.right), dot3(q, c.up)]
    };
    let turned = { let (a, b) = ([dot3(x, c.right), dot3(x, c.up)], [dot3(y, c.right), dot3(y, c.up)]); a[0] * b[1] - a[1] * b[0] < 0.0 };
    laid(outline, &f, turned)
}

// an outline moved by a motion of the plane; `turned`: it is a mirror
fn laid(outline: &Outline, f: &dyn Fn(P2) -> P2, turned: bool) -> Outline {
    match outline {
        Outline::Path(p) => Outline::Path(p.iter().map(|p| f(*p)).collect()),
        Outline::Circle { center, radius } => Outline::Circle { center: f(*center), radius: *radius },
        Outline::Bent { start, sides } => Outline::Bent {
            start: f(*start),
            sides: sides.iter().map(|s| match s {
                Side::Line(t) => Side::Line(f(*t)),
                Side::Arc { to, center, ccw } => Side::Arc { to: f(*to), center: f(*center), ccw: *ccw != turned },
                Side::Curve(c) => Side::Curve(c.mapped(|p| f(p))),
            }).collect(),
        },
    }
}
