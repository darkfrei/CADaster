// lays the faces of a general fillet, or of a chain of them, into the body (docs/research-fillet-general.md, 3,
// 5, 6 and 11): the form of every face, its edges, the faces beside it, and the proof of the whole.

use crate::boolean_pool::{add3, len3, scale3, unit3};
use crate::clear::part_closes;
use crate::fillet::{bulk, FilletWarning, Filleted, Look};
use crate::fillet_chain::{Around, Chain, Link};
use crate::fillet_clear::{free_on_plane, free_on_plane_near, Fine};
use crate::fillet_general::{clock, FilletFit};
use crate::fillet_general_fit::{canal, curve, sites, Canal};
use crate::fillet_general_path::{Carrier, Cut, Path};
use crate::fillet_general_room::{apart, free, free_near, root, skin, volume, wall_free, Section, Stop, Wall};
use crate::geom::{cross3, dot3, sub3};
use crate::model::*;
use crate::refusal::{trace, Refusal};
use crate::spline::SplineCurve;
use crate::spline_surface::Patch;
use std::collections::HashMap;

/// largest angle (radians) allowed between the fillet and a face along their touch curve (0.05 degrees)
#[allow(dead_code)] const KINK: f64 = crate::numbers::DEFAULT.angle.same_direction.fillet_kink;

/// one end of an open edge
pub(crate) struct End<'a> {
    pub v: VertexId,
    /// the edges that leave the vertex in the left and in the right face
    pub side: [EdgeId; 2],
    pub face: FaceId,
    pub wall: Wall<'a>,
}

/// one edge with the path of its ball
pub(crate) struct Seg<'a> {
    pub link: Link,
    pub path: Path<'a>,
    pub stops: Option<[Stop<'a>; 2]>,
}

/// the form of the fillet face
enum Shape {
    Line,
    /// a circle about this axis (unit, the path runs counter-clockwise about it) through this centre
    Ring { center: Vec3, axis: Vec3, major: f64 },
    Canal(Canal),
}

// a point of an edge near q: distance, length of the edge from its end at `v` to it, whole length, the
// parameter (of a spline edge: of its curve)
pub(crate) fn on_edge(b: &Body, e: EdgeId, v: VertexId, q: Vec3) -> Option<(f64, f64, f64, f64)> {
    let c = b.edge_curve(e)?;
    let (from, _) = b.edge_ends(e, false);
    let (z0, z1) = (c.cuts[0], c.cuts[c.cuts.len() - 1]);
    if let Edge::Line { .. } = &b.edges[e.0 as usize] {
        let (a, z) = c.ends();
        let d = sub3(z, a);
        let l = len3(d);
        let x = dot3(sub3(q, a), d) / l;
        let off = len3(sub3(sub3(q, a), scale3(d, x / l)));
        return Some((off, if from == v { x } else { l - x }, l, x / l));
    }
    let mut ts = Vec::new();
    for w in c.cuts.windows(2) {
        ts.extend((0..int!(samples.along.fillet_on_edge)).map(|k| w[0] + (w[1] - w[0]) * k as f64 / 64.0));
    }
    ts.push(z1);
    // a conic goes on beyond its vertex: for half a turn of a circle at most, and as far as it is long
    let more = match &b.edges[e.0 as usize] {
        Edge::Spline { .. } | Edge::Circle { .. } | Edge::Ellipse { .. } | Edge::Helix { .. } => 0.0,
        Edge::Arc { .. } | Edge::EllipseArc { .. } => ((std::f64::consts::TAU - (z1 - z0)) / 2.0).min(num!(march.step.fillet_follow)),
        _ => z1 - z0,
    };
    let (z0, z1) = if from == v { (z0 - more, z1) } else { (z0, z1 + more) };
    let ps: Vec<Vec3> = ts.iter().map(|t| (c.at)(*t).0).collect();
    let i = (0..ps.len()).min_by(|&i, &j| len3(sub3(ps[i], q)).total_cmp(&len3(sub3(ps[j], q))))?;
    let mut t = ts[i];
    for _ in 0..int!(steps.newton.fillet_stop) {
        let (p, d) = (c.at)(t);
        let step = dot3(sub3(q, p), d) / dot3(d, d).max(num!(guard.division.mesh));
        let next = (t + step).clamp(z0, z1);
        if (next - t).abs() <= num!(iterate.param_still.boolean) * (z1 - z0) {
            break;
        }
        t = next;
    }
    let long: Vec<f64> = ps.windows(2).map(|w| len3(sub3(w[1], w[0]))).collect();
    let all: f64 = long.iter().sum();
    let k = ts.partition_point(|x| *x <= t).clamp(1, ts.len() - 1);
    let beyond = |a: f64| (0..int!(samples.along.fillet_crosses_face)).map(|i| len3(sub3((c.at)(a + (t - a) * f64::from(i + 1) / 32.0).0, (c.at)(a + (t - a) * f64::from(i) / 32.0).0))).sum::<f64>();
    let run = if t < ts[0] {
        -beyond(ts[0])
    } else if t > ts[ts.len() - 1] {
        all + beyond(ts[ts.len() - 1])
    } else {
        long[..k - 1].iter().sum::<f64>() + len3(sub3((c.at)(t).0, ps[k - 1]))
    };
    let t = if let Edge::Spline { range, .. } = &b.edges[e.0 as usize] { if range[1] > range[0] { t } else { -t } } else { t };
    let p = (c.at)(if let Edge::Spline { range, .. } = &b.edges[e.0 as usize] { if range[1] > range[0] { t } else { -t } } else { t }).0;
    Some((len3(sub3(p, q)), if from == v { run } else { all - run }, all, t))
}

// the vertex of an edge replaced, a spline edge cut at the parameter t
fn moved(edge: &mut Edge, old: VertexId, new: VertexId, t: f64) {
    match edge {
        Edge::Spline { from, to, range, .. } => {
            if *from == old {
                (*from, range[0]) = (new, t);
            } else {
                (*to, range[1]) = (new, t);
            }
        }
        Edge::Line { from, to }
        | Edge::Arc { from, to, .. }
        | Edge::EllipseArc { from, to, .. }
        | Edge::Hyperbola { from, to, .. }
        | Edge::Parabola { from, to, .. }
        | Edge::Helix { from, to, .. } => {
            if *from == old {
                *from = new;
            } else {
                *to = new;
            }
        }
        Edge::Circle { .. } | Edge::Ellipse { .. } => {}
    }
}

// puts a use behind the use of `after` in the loop that has it, where `next` follows
fn insert_use(f: &mut Face, after: EdgeId, next: EdgeId, new: (EdgeId, bool)) -> Result<(), Refusal> {
    for l in std::iter::once(&mut f.outer).chain(f.inner.iter_mut()) {
        let n = l.len();
        if let Some(i) = (0..n).find(|&i| l[i].0 == after && l[(i + 1) % n].0 == next) {
            l.insert(i + 1, new);
            return Ok(());
        }
    }
    Err(Refusal::BrokenModel)
}

/// where the fillet ends at an end face: the length of the path there (for lines and rings), the
/// places of both touch curves and their parameters
struct Tip {
    s: f64,
    p: [Vec3; 2],
    v: [f64; 2],
}

impl Seg<'_> {
    // is the path a line or a circle, with feet that run along in the same way
    fn shape(&self, tol: f64) -> Result<Shape, Refusal> {
        let path = &self.path;
        let n = &path.nodes;
        let l = path.length();
        let cuts: Vec<Cut> = (0..=int!(samples.along.fillet_shape)).map(|k| path.at(l * k as f64 / int!(samples.along.fillet_shape, usize) as f64)).collect::<Result<_, _>>()?;
        let c0 = cuts[0];
        let size = num!(relative.factor_on_tolerance.fillet_shape) * (1.0 + l + self.path.pair.r);
        if !path.closed && cuts.iter().all(|c| (0..2).all(|k| len3(sub3(c.a[k], c0.a[k])) < num!(length.same_point.model) && len3(cross3(sub3(c.p[k], c0.p[k]), c0.t)) < size)) {
            return Ok(Shape::Line);
        }
        let ring = || -> Result<Option<Shape>, Refusal> {
            // the circle through three places a third of the way (or of the turn) apart
            let (x, y, z) = (path.at(0.0)?.c, path.at(l / 3.0)?.c, path.at(2.0 * l / 3.0)?.c);
            let (u, w) = (sub3(y, x), sub3(z, x));
            let nn = cross3(u, w);
            let n2 = dot3(nn, nn);
            if n2 < num!(relative.degenerate.round) * dot3(u, u) * dot3(w, w) {
                return Ok(None);
            }
            let k = add3(scale3(cross3(nn, u), dot3(w, w)), scale3(cross3(w, nn), dot3(u, u)));
            let center = add3(x, scale3(k, 0.5 / n2));
            let mut axis = scale3(nn, 1.0 / n2.sqrt());
            if dot3(cross3(sub3(c0.c, center), c0.t), axis) < 0.0 {
                axis = scale3(axis, -1.0);
            }
            let flat = |p: Vec3| -> (f64, Vec3) { let v = sub3(p, center); let h = dot3(v, axis); (h, sub3(v, scale3(axis, h))) };
            let major = len3(sub3(c0.c, center));
            let small = num!(relative.factor_on_tolerance.fillet_lay_of) * (1.0 + major);
            let foot = [flat(c0.p[0]), flat(c0.p[1])].map(|(h, v)| (h, dot3(v, sub3(c0.c, center)) / major));
            let same = cuts.iter().all(|c| {
                let (h, v) = flat(c.c);
                let e = scale3(v, 1.0 / len3(v));
                h.abs() < small && (len3(v) - major).abs() < small && len3(cross3(axis, e)) > 0.0 && len3(sub3(cross3(axis, e), c.t)) < num!(angle.same_direction.fillet) && (0..2).all(|k| {
                    let (h, v) = flat(c.p[k]);
                    (h - foot[k].0).abs() < small && len3(sub3(v, scale3(e, foot[k].1))) < small
                })
            });
            if !same || major < num!(length.smallest_size.round) {
                return Ok(None);
            }
            // the whole arc on its own side of the axis
            let sec = Section::of(path, c0)?;
            let e = scale3(sub3(c0.c, center), 1.0 / major);
            if (0..=int!(samples.along.fillet_crosses_face)).any(|k| dot3(sub3(add3(c0.c, scale3(sec.dir(sec.full * k as f64 / int!(samples.along.fillet_crosses_face, usize) as f64), self.path.pair.r)), center), e) < num!(length.contact.fillet_gap)) {
                return Err(trace(Refusal::RadiusTooLarge, file!(), line!()));
            }
            Ok(Some(Shape::Ring { center, axis, major }))
        };
        if n.len() > 4 {
            if let Some(x) = ring()? {
                // an open one must end in planes through the axis: else its ends are no arcs
                let square = match &self.stops {
                    None => true,
                    Some(st) => st.iter().all(|s| {
                        let (Shape::Ring { center, axis, .. }, Wall::Flat { o, n }) = (&x, &s.wall) else { return false };
                        dot3(*n, *axis).abs() < num!(angle.parallel.model) && dot3(sub3(*center, *o), *n).abs() < num!(angle.parallel.model) * (1.0 + l)
                    }),
                };
                if square {
                    return Ok(x);
                }
            }
        }
        canal(path, tol).map(Shape::Canal)
    }

    // where the line through p (a point of the section at the clear end of a straight path) meets the wall
    fn reach(&self, st: &Stop, rim: f64, p: Vec3, t: Vec3) -> Result<Vec3, Refusal> {
        if let Wall::Flat { o, n } = &st.wall {
            return Ok(sub3(p, scale3(t, dot3(sub3(p, *o), *n) / dot3(t, *n))));
        }
        let way = root(&|x| st.wall.off(add3(p, scale3(t, x))), 0.0, rim - st.clear)?;
        Ok(add3(p, scale3(t, way)))
    }

    fn tips(&self, shape: &Shape) -> Result<Vec<Tip>, Refusal> {
        let Some(stops) = &self.stops else {
            let c = self.path.at(0.0)?;
            return Ok(vec![Tip { s: 0.0, p: c.p, v: [0.0; 2] }]);
        };
        let mut out = Vec::new();
        for (i, st) in stops.iter().enumerate() {
            let rim = if i == 0 { 0.0 } else { self.path.length() };
            if st.square {
                out.push(Tip { s: st.clear, p: self.path.at(st.clear)?.p, v: [st.clear; 2] });
                continue;
            }
            let off = |p: Vec3| st.wall.off(p);
            let mut tip = Tip { s: 0.0, p: [[0.0; 3]; 2], v: [0.0; 2] };
            match shape {
                Shape::Canal(c) => {
                    for k in 0..2 {
                        let at = c.touch[k].ready();
                        tip.v[k] = root(&|v| off(at(v).0), st.clear, rim)?;
                        tip.p[k] = at(tip.v[k]).0;
                    }
                }
                Shape::Line => {
                    let c = self.path.at(st.clear)?;
                    tip.p = [self.reach(st, rim, c.p[0], c.t)?, self.reach(st, rim, c.p[1], c.t)?];
                    tip.s = st.clear;
                }
                Shape::Ring { .. } => {
                    tip.s = root(&|s| off(self.path.at(s)?.c), st.clear, rim)?;
                    tip.p = self.path.at(tip.s)?.p;
                }
            }
            out.push(tip);
        }
        Ok(out)
    }

    fn touch_edge(&self, shape: &Shape, k: usize, from: VertexId, to: VertexId, tips: &[Tip]) -> Edge {
        match shape {
            Shape::Line => Edge::Line { from, to },
            Shape::Ring { center, axis, .. } => {
                let p = tips[0].p[k];
                let c = add3(*center, scale3(*axis, dot3(sub3(p, *center), *axis)));
                let radius = len3(sub3(p, c));
                if self.path.closed {
                    Edge::Circle { center: c, axis: *axis, radius, vertex: from }
                } else {
                    Edge::Arc { from, to, center: c, axis: *axis, radius }
                }
            }
            Shape::Canal(c) => {
                let range = if self.path.closed { [0.0, self.path.length()] } else { [tips[0].v[k], tips[1].v[k]] };
                Edge::Spline { from, to, curve: Box::new(c.touch[k].clone()), range, meet: None }
            }
        }
    }

    // the edge of the fillet in the plane of an end, from the first to the second touch curve
    fn end_edge(&self, shape: &Shape, i: usize, from: VertexId, to: VertexId, tip: &Tip, tol: f64) -> Result<Edge, Refusal> {
        let st = &self.stops.as_ref().ok_or(Refusal::BrokenModel)?[i];
        let arc = |c: &Cut| -> Result<Edge, Refusal> {
            let axis = unit3(cross3(c.a[0], c.a[1])).ok_or(Refusal::EdgeAngle)?;
            Ok(Edge::Arc { from, to, center: c.c, axis, radius: self.path.pair.r })
        };
        let rim = if i == 0 { 0.0 } else { self.path.length() };
        if st.square {
            return arc(&self.path.at(st.clear)?);
        }
        // points of the end by the part x of the arc's angle, and how far a point is off the fillet
        let halves = if let Shape::Canal(c) = shape { c.surface.knots[0].len() - 1 } else { 1 };
        let near = self.path.at(if let Shape::Canal(_) = shape { (tip.v[0] + tip.v[1]) / 2.0 } else { tip.s })?;
        let half = near.cos().acos() / halves as f64 / 2.0;
        let place = |x: f64| -> f64 {
            let k = ((x * halves as f64).floor()).min(halves as f64 - 1.0);
            let y = x * halves as f64 - k;
            let (a, b) = ((y * half).sin(), ((1.0 - y) * half).sin());
            (k + a / (a + b)) / halves as f64
        };
        match (shape, &st.wall) {
            (Shape::Ring { .. }, _) => arc(&self.path.at(tip.s)?),
            (Shape::Line, Wall::Flat { o, n }) => {
                let c = near;
                let center = sub3(c.c, scale3(c.t, dot3(sub3(c.c, *o), *n) / dot3(c.t, *n)));
                let axis = unit3(cross3(c.a[0], c.a[1])).ok_or(Refusal::EdgeAngle)?;
                let slant = cross3(axis, *n);
                if len3(slant) < num!(length.zero_edge.solids) {
                    return arc(&Cut { c: center, ..c });
                }
                let m = unit3(slant).ok_or(Refusal::EdgeEndSlanted)?;
                let major = scale3(cross3(m, *n), self.path.pair.r / dot3(axis, *n).abs());
                let mut minor = scale3(m, self.path.pair.r);
                if dot3(cross3(major, minor), axis) < 0.0 {
                    minor = scale3(minor, -1.0);
                }
                Ok(Edge::EllipseArc { from, to, center, major, minor })
            }
            (Shape::Line, wall) => {
                // a cylinder through a round wall
                let sec = Section::of(&self.path, near)?;
                let r = self.path.pair.r;
                let at = |x: f64| -> Result<Vec3, Refusal> {
                    if x <= 0.0 || x >= 1.0 {
                        return Ok(tip.p[usize::from(x >= 1.0)]);
                    }
                    self.reach(st, rim, add3(near.c, scale3(sec.dir(sec.full * x), r)), near.t)
                };
                let off = |p: Vec3, _: f64| -> Result<f64, Refusal> {
                    let v = sub3(p, near.c);
                    Ok((len3(sub3(v, scale3(near.t, dot3(v, near.t)))) - r).abs().max(wall.off(p)?.abs()))
                };
                fitted_end(from, to, &at, &off, tol)
            }
            (Shape::Canal(canal), wall) => {
                // square to the plane there: an arc
                if let Wall::Flat { n, .. } = wall {
                    if len3(cross3(near.t, *n)) < num!(angle.parallel.model) && (tip.v[0] - tip.v[1]).abs() < num!(length.same_geometry.solids) * self.path.pair.r {
                        return arc(&near);
                    }
                }
                // else a spline through points of the surface in the wall
                let patch = Patch::new(&canal.surface);
                let at = |x: f64| -> Result<Vec3, Refusal> {
                    if x <= 0.0 || x >= 1.0 {
                        return Ok(tip.p[usize::from(x >= 1.0)]);
                    }
                    let u = place(x);
                    let v = root(&|v| wall.off(patch.spot([u, v])), st.clear, rim)?;
                    Ok(patch.spot([u, v]))
                };
                let off = |p: Vec3, x: f64| -> Result<f64, Refusal> {
                    let start = [place(x), (tip.v[0] + tip.v[1]) / 2.0];
                    Ok(patch.foot(p, start, None).2.max(wall.off(p)?.abs()))
                };
                fitted_end(from, to, &at, &off, tol)
            }
        }
    }
}

// a spline through the points at(x), x from 0 to 1, that `off` tells to be within the tolerance
fn fitted_end(from: VertexId, to: VertexId, at: &dyn Fn(f64) -> Result<Vec3, Refusal>, off: &dyn Fn(Vec3, f64) -> Result<f64, Refusal>, tol: f64) -> Result<Edge, Refusal> {
    let mut n = 2;
    loop {
        let breaks: Vec<f64> = (0..=n).map(|k| k as f64 / n as f64).collect();
        let pts: Vec<Vec3> = sites(&breaks, int!(samples.along.fillet_along, usize)).into_iter().map(at).collect::<Result<_, _>>()?;
        let c: SplineCurve = curve(&breaks, &pts, false).ok_or(Refusal::FilletTolerance)?;
        let mut worst = 0.0f64;
        for k in 0..int!(samples.along.fillet_fitted_end, usize) * n {
            let x = (k as f64 + 0.5) / (5 * n) as f64;
            worst = worst.max(off(c.point(x), x)?);
        }
        if worst <= tol {
            return Ok(Edge::Spline { from, to, curve: Box::new(c), range: [0.0, 1.0], meet: None });
        }
        n *= 2;
        if n > int!(limit.most.fillet_fitted_end) {
            return Err(trace(Refusal::FilletTolerance, file!(), line!()));
        }
    }
}

// the same edge run the other way
fn turned(e: Edge) -> Edge {
    let minus = |v: Vec3| scale3(v, -1.0);
    match e {
        Edge::Line { from, to } => Edge::Line { from: to, to: from },
        Edge::Arc { from, to, center, axis, radius } => Edge::Arc { from: to, to: from, center, axis: minus(axis), radius },
        Edge::Circle { center, axis, radius, vertex } => Edge::Circle { center, axis: minus(axis), radius, vertex },
        Edge::Spline { from, to, curve, range, meet } => Edge::Spline { from: to, to: from, curve, range: [range[1], range[0]], meet },
        e => e,
    }
}

// how far a point is from a surface
fn gap_to(s: &Surface, p: Vec3) -> f64 {
    match s {
        Surface::Spline(_) => Carrier::new(s, true).and_then(|c| c.level(p)).map_or(f64::INFINITY, |x| x.0.abs()),
        _ => crate::step_check::surface_gap(s, p),
    }
}

/// `gap_to` for a face of a mapped body, whose map keeps the seeds of its surface
fn gap_in(at: &Around, f: FaceId, p: Vec3) -> f64 {
    at.carrier(f).and_then(|c| c.level(p)).map_or(f64::INFINITY, |x| x.0.abs())
}

/// a place between two links, or an end of the chain: the old vertex (it goes to the left touch curve), the
/// new one on the right, where they are, the edge across the fillet, and the old edges that are cut there
struct Station {
    v: VertexId,
    w: VertexId,
    p: [Vec3; 2],
    cut: [Option<EdgeId>; 2],
    /// in a joint: how far apart the feet of the two links are (0 where the old faces are smooth over the joint)
    split: f64,
}

/// changes the body: in every link the edge itself becomes the touch curve in its left face. New are, in this
/// order: the right vertex of every station; the right touch curve of every link; the edge across at every
/// station; the faces
#[allow(clippy::too_many_arguments)]
pub(crate) fn lay(look: Look, out: &mut Filleted, at: &Around, chain: &Chain, segs: Vec<Seg>, ends: Option<[End; 2]>, r: f64, tol: f64) -> Result<Vec<FilletFit>, (Refusal, EdgeId)> {
    let old = at.body;
    let mut time = std::time::Instant::now();
    let n = segs.len();
    let first = chain.links[0].e;
    let mut shapes = Vec::new();
    let mut tips = Vec::new();
    for s in &segs {
        let shape = s.shape(tol).map_err(|x| (x, s.link.e))?;
        tips.push(s.tips(&shape).map_err(|x| (x, s.link.e))?);
        shapes.push(shape);
    }
    clock(&mut time, "fit");
    let old_gap = match look {
        Look::Whole => crate::step_check::check_read(old, num!(length.contact.spline_far)).map(|x| x.0),
        // of the faces that the fillet lies on and ends in: what the others are like is no matter of the fillet
        Look::Near => crate::step_check::check_faces(old, &faces_of(chain, ends.as_ref()), num!(length.contact.spline_far)),
    }
    .map_err(|x| {
        if std::env::var_os("CADASTER_TRACE").is_some() {
            eprintln!("old body: {}", x.1);
        }
        (trace(Refusal::Unsupported, file!(), line!()), first)
    })?;
    let old_gap = at.gap(old_gap);
    clock(&mut time, "old check");
    let slack = at.slack(2.0 * old_gap + num!(relative.factor_on_tolerance.fillet_lay_3) * tol + num!(relative.factor_on_tolerance.fillet_lay));
    // (in a joint each link goes half the way to the other)
    let apart_by = at.slack(2.0 * old_gap.max(num!(relative.factor_on_tolerance.fillet_lay_2) * tol).max(num!(relative.factor_on_tolerance.fillet_lay)));
    let round = chain.closed && n == 1;
    let b = &mut out.body;
    let count = if chain.closed { n } else { n + 1 };
    let mut stations: Vec<Station> = Vec::new();
    for j in 0..count {
        let here = segs[j.min(n - 1)].link.e;
        let after = (j < n).then(|| tips[j][0].p);
        let before = if round {
            None
        } else if j > 0 {
            Some(tips[j - 1][1].p)
        } else {
            chain.closed.then(|| tips[n - 1][1].p)
        };
        let mut split = 0.0;
        let p = match (before, after) {
            (Some(x), Some(y)) => {
                split = len3(sub3(x[0], y[0])).max(len3(sub3(x[1], y[1])));
                if apart_by.over(split) {
                    // the faces do not go over into each other as closely as a fillet needs
                    if std::env::var_os("CADASTER_TRACE").is_some() {
                        eprintln!("joint {j}: feet {x:?} and {y:?}, allowed {:e}", apart_by.by);
                    }
                    return Err((trace(Refusal::EdgeRunsOn, file!(), line!()), here));
                }
                [0, 1].map(|k| std::array::from_fn(|i| (x[k][i] + y[k][i]) / 2.0))
            }
            (x, y) => x.or(y).ok_or((Refusal::BrokenModel, here))?,
        };
        let cut = match &ends {
            Some(e) if j == 0 => e[0].side.map(Some),
            Some(e) if j == n => e[1].side.map(Some),
            _ => chain.knots[(j + chain.knots.len() - usize::from(chain.closed || j > 0)) % chain.knots.len()].cross,
        };
        let v = chain.vertex(old, j);
        b.vertices[v.0 as usize] = p[0];
        let w = b.push_vertex(p[1]);
        stations.push(Station { v, w, p, cut, split });
    }
    let mut warnings = Vec::new();
    // the edges that end in the stations are cut back
    let mut taken: HashMap<EdgeId, f64> = HashMap::new();
    for (j, st) in stations.iter().enumerate() {
        let e = segs[j.min(n - 1)].link.e;
        for k in 0..2 {
            let Some(x) = st.cut[k] else { continue };
            let (off, run, long, t) = on_edge(old, x, st.v, st.p[k]).ok_or((Refusal::Unsupported, e))?;
            let short = |line: u32| {
                if std::env::var_os("CADASTER_TRACE").is_some() {
                    eprintln!("edge {} at {:?}: cut back by {run} of {long}, off by {off:.1e}, for {:?}", x.0, old.pos(st.v), st.p[k]);
                }
                (trace(Refusal::NeighbourTooShort, file!(), line), e)
            };
            let line = !matches!(old.edges[x.0 as usize], Edge::Spline { .. });
            let used = taken.entry(x).or_insert(0.0);
            *used += run.max(0.0);
            // the far end of the edge beside, or a place off it (a spline ends at its vertex, the others go on)
            if long - *used < num!(length.smallest_size.fillet_gap) || (!line && run < num!(length.smallest_size.fillet_gap)) {
                return Err(short(line!()));
            }
            if slack.over(off) {
                return Err(short(line!()));
            }
            if let Some(face) = ends.as_ref().filter(|_| run < 0.0).map(|e| e[usize::from(j > 0)].face) {
                if !warnings.contains(&FilletWarning::FlatEnd { edge: e, face }) {
                    warnings.push(FilletWarning::FlatEnd { edge: e, face });
                }
            }
            moved(&mut b.edges[x.0 as usize], st.v, if k == 0 { st.v } else { st.w }, t);
        }
    }
    // the touch curves
    let mut lines = Vec::new();
    for (i, s) in segs.iter().enumerate() {
        let (a, z) = (&stations[i], &stations[(i + 1) % count]);
        let left = s.touch_edge(&shapes[i], 0, a.v, z.v, &tips[i]);
        b.edges[s.link.e.0 as usize] = if s.link.back { turned(left) } else { left };
        // (the new one runs the same way as the edge it comes from)
        let right = s.touch_edge(&shapes[i], 1, a.w, z.w, &tips[i]);
        lines.push(b.push_edge(if s.link.back { turned(right) } else { right }));
    }
    // the edges across
    let mut across = Vec::new();
    for (j, st) in stations.iter().enumerate() {
        let i = if j < n { j } else { n - 1 };
        let no = |x: Refusal| (x, segs[i].link.e);
        if round {
            if let Shape::Canal(_) = shapes[0] {
                // the seam: the arc of the start
                let c = segs[0].path.at(0.0).map_err(no)?;
                let axis = unit3(cross3(c.a[0], c.a[1])).ok_or(no(Refusal::EdgeAngle))?;
                across.push(b.push_edge(Edge::Arc { from: st.v, to: st.w, center: c.c, axis, radius: r }));
            }
            continue;
        }
        let which = usize::from(j == n);
        across.push(b.push_edge(segs[i].end_edge(&shapes[i], which, st.v, st.w, &tips[i][which], tol).map_err(no)?));
    }
    // the faces
    let mut made = Vec::new();
    for (i, s) in segs.iter().enumerate() {
        let no = |x: Refusal| (x, s.link.e);
        let convex = s.path.pair.convex;
        let (surface, outward) = match &shapes[i] {
            Shape::Line => {
                let c = s.path.at(0.0).map_err(no)?;
                (Surface::Cylinder { origin: c.c, axis: c.t, radius: r }, convex)
            }
            Shape::Ring { center, axis, major } => (Surface::Torus { origin: *center, axis: *axis, major: *major, minor: r }, convex),
            Shape::Canal(c) => {
                let l = s.path.length();
                let patch = Patch::new(&c.surface);
                let cut = s.path.at(l / 2.0).map_err(no)?;
                let q = [0.5, l / 2.0];
                let away = dot3(patch.normal(q), sub3(patch.spot(q), cut.c)) > 0.0;
                (Surface::Spline(std::sync::Arc::new(c.surface.clone())), away == convex)
            }
        };
        let (own, line) = ((s.link.e, !s.link.back), (lines[i], s.link.back));
        let face = match &shapes[i] {
            Shape::Ring { center, axis, .. } if round => {
                let rho = |p: Vec3| len3(cross3(sub3(p, *center), *axis));
                let (outer, inner) = if rho(stations[0].p[0]) > rho(stations[0].p[1]) { (own, line) } else { (line, own) };
                Face { surface, outward, outer: vec![outer], inner: vec![vec![inner]] }
            }
            _ => Face { surface, outward, outer: vec![own, (across[i], false), line, (across[(i + 1) % count], true)], inner: vec![] },
        };
        made.push(b.push_face(face));
        // the right face walks the new touch curve
        let g = &mut b.faces[s.link.faces[1].0 as usize];
        let use_of = std::iter::once(&mut g.outer).chain(g.inner.iter_mut()).flatten().find(|u| u.0 == s.link.e).ok_or(no(Refusal::BrokenModel))?;
        use_of.0 = lines[i];
    }
    if let Some(ends) = &ends {
        let last = segs[n - 1].link.e;
        insert_use(&mut b.faces[ends[0].face.0 as usize], ends[0].side[1], ends[0].side[0], (across[0], true)).map_err(|x| (x, first))?;
        insert_use(&mut b.faces[ends[1].face.0 as usize], ends[1].side[0], ends[1].side[1], (across[n], false)).map_err(|x| (x, last))?;
        for (i, end) in ends.iter().enumerate() {
            let k = i * (n - 1);
            let st = &stations[i * n];
            end_free(look, old, b, end, st, across[i * n], &segs[k], i == 1).map_err(|x| (x, segs[k].link.e))?;
        }
    }
    b.caps.clear();
    out.faces.extend(&made);
    out.warnings.extend(warnings);
    prove(look, at, &out.body, chain, &segs, &shapes, ends.as_ref(), &stations, &made, old_gap, tol)
}

/// the faces that a chain lies on and ends in
pub(crate) fn faces_of(chain: &Chain, ends: Option<&[End; 2]>) -> Vec<FaceId> {
    let mut f: Vec<FaceId> = chain.links.iter().flat_map(|l| l.faces).chain(ends.into_iter().flatten().map(|e| e.face)).collect();
    f.sort();
    f.dedup();
    f
}

// the piece of the end face between its old outline and the new edge is free
#[allow(clippy::too_many_arguments)]
fn end_free(look: Look, old: &Body, b: &Body, end: &End, st: &Station, arc: EdgeId, seg: &Seg, last: bool) -> Result<(), Refusal> {
    let Wall::Flat { n, .. } = &end.wall else {
        let stop = &seg.stops.as_ref().ok_or(Refusal::BrokenModel)?[usize::from(last)];
        return wall_free(look, old, end.face, &seg.path, stop, last, &[end.side[0], end.side[1], seg.link.e]);
    };
    let piece = |b: &Body, e: EdgeId, back: bool| -> Result<Vec<Vec3>, Refusal> {
        let mut p = b.edge_curve(e).ok_or(Refusal::Unsupported)?.samples(24);
        if back {
            p.reverse();
        }
        Ok(p)
    };
    // the old edges beside, from the vertex to the touch points
    let beside = |k: usize| -> Result<Vec<Vec3>, Refusal> {
        let (from, _) = old.edge_ends(end.side[k], false);
        let full = piece(old, end.side[k], from != end.v)?;
        let (_, run, _, t) = on_edge(old, end.side[k], end.v, st.p[k]).ok_or(Refusal::Unsupported)?;
        let mut out = vec![full[0]];
        if run < 0.0 {
            // (the outline grows here)
            let c = old.edge_curve(end.side[k]).ok_or(Refusal::Unsupported)?;
            let a = if from == end.v { c.cuts[0] } else { c.cuts[c.cuts.len() - 1] };
            out.extend((1..int!(samples.along.fillet_end_free)).map(|i| (c.at)(a + (t - a) * f64::from(i) / 24.0).0));
        }
        let mut way = 0.0;
        for w in full.windows(2) {
            way += len3(sub3(w[1], w[0]));
            if way >= run {
                break;
            }
            out.push(w[1]);
        }
        Ok(out)
    };
    let mut poly = beside(0)?;
    poly.extend(piece(b, arc, false)?);
    let mut rest = beside(1)?;
    rest.reverse();
    rest.pop();
    poly.extend(rest);
    let free = if look == Look::Whole { free_on_plane } else { free_on_plane_near };
    if !free(old, end.face, *n, &poly, &end.side) {
        return Err(trace(Refusal::FilletBlocked, file!(), line!()));
    }
    Ok(())
}

// nothing in the way, a body that holds together, the volume changed by the rooms, closed meshes
#[allow(clippy::too_many_arguments)]
fn prove(look: Look, at_old: &Around, new: &Body, chain: &Chain, segs: &[Seg], shapes: &[Shape], ends: Option<&[End; 2]>, stations: &[Station], made: &[FaceId], old_gap: f64, tol: f64) -> Result<Vec<FilletFit>, (Refusal, EdgeId)> {
    let old = at_old.body;
    let n = segs.len();
    let first = chain.links[0].e;
    let r = segs[0].path.pair.r;
    let no = |what: &str, line: u32| {
        if std::env::var_os("CADASTER_TRACE").is_some() {
            eprintln!("general fillet not proven: {what}");
        }
        (trace(Refusal::FilletUnproven, file!(), line), first)
    };
    let whole = |x: Refusal| (x, first);
    let mut time = std::time::Instant::now();
    // the rooms
    let chord = (num!(mesh.chord.fillet_lay_all_3) * r).clamp(num!(mesh.chord.fillet_lay_all_2), num!(mesh.chord.fillet_lay_all_4));
    let mesh = if look == Look::Whole { Some(old.mesh_checked(chord).map_err(whole)?) } else { None };
    let fine = Fine::new(at_old, &[chord]);
    if look == Look::Near && !crate::clear::splines_mesh(old, chord) {
        return Err(whole(trace(Refusal::Unsupported, file!(), line!())));
    }
    clock(&mut time, "old mesh");
    let mut fits = Vec::new();
    let mut skins = Vec::new();
    let (mut room, mut room_err) = (0.0, 0.0);
    // the old edges that change
    let mut cut: Vec<EdgeId> = segs.iter().map(|s| s.link.e).collect();
    cut.extend(stations.iter().flat_map(|s| s.cut).flatten());
    for (i, s) in segs.iter().enumerate() {
        let at = |x: Refusal| (x, s.link.e);
        let (error, kink, pieces) = match &shapes[i] {
            Shape::Canal(c) => (c.error, c.kink, c.surface.knots[1].len() - 1),
            _ => (0.0, 0.0, 0),
        };
        if kink > num!(angle.same_direction.fillet_kink) {
            return Err(at(trace(Refusal::FilletTolerance, file!(), line!())));
        }
        // the links before and after touch this one in the joints
        let next: Vec<&Link> = (0..n).filter(|&j| j != i && beside(n, chain.closed, i, j)).map(|j| &segs[j].link).collect();
        let near_by: Vec<FaceId> = next.iter().flat_map(|l| l.faces).filter(|f| !s.link.faces.contains(f)).collect();
        let mut skip = vec![s.link.e];
        skip.extend(next.iter().map(|l| l.e));
        for st in [i, (i + 1) % stations.len()] {
            skip.extend(stations[st].cut.iter().flatten());
        }
        let mut touching = s.link.faces.to_vec();
        touching.extend(&near_by);
        if let Some(e) = ends {
            touching.extend((0..2).filter(|k| i == k * (n - 1)).map(|k| e[k].face));
        }
        let span = s.stops.as_ref().map_or([0.0, s.path.length()], |x| [x[0].clear, x[1].clear]);
        let sk = skin(&s.path, s.stops.as_ref(), span, touching).map_err(at)?;
        match &mesh {
            Some(mesh) => free(old, mesh, chord, &sk, s.link.faces, &near_by, r, &skip),
            None => free_near(&fine, chord, &sk, s.link.faces, &near_by, r, &skip, old_gap <= chord),
        }
        .map_err(at)?;
        if skins.iter().enumerate().any(|(j, o)| !beside(n, chain.closed, i, j) && !apart(o, &sk)) {
            return Err(at(trace(Refusal::RadiusTooLarge, file!(), line!())));
        }
        skins.push(sk);
        clock(&mut time, "room free");
        let (v, e) = volume(&s.path, s.stops.as_ref()).map_err(at)?;
        (room, room_err) = (room + v, room_err + e);
        clock(&mut time, "room volume");
        fits.push(FilletFit { error, kink: kink.to_degrees(), pieces, grown: if s.path.pair.convex { -v } else { v }, volume_gap: 0.0 });
    }
    // the body. (Near: a face that is the same in both bodies, with its edges and their ends, is as good in the new one
    // as it was in the old one; `check_quick` sees that all close.)
    look.check(new).map_err(|_| no("check", line!()))?;
    let changed = if look == Look::Near { new.changed_ids(old) } else { Default::default() };
    // (no better than the old body was: a file may write a circle that is not quite a section of its cylinder)
    let mut loose = old_gap.max(num!(relative.factor_on_tolerance.fillet_lay_2) * tol).max(num!(relative.factor_on_tolerance.fillet_lay)) * num!(relative.factor_on_tolerance.fillet_free_on_plane_near);
    let holds = |b: &Body, faces: &[FaceId], loose: f64| match look {
        Look::Whole => crate::step_check::check_read(b, loose).map(|x| x.0),
        Look::Near => crate::step_check::check_faces(b, faces, loose),
    };
    while loose < num!(relative.factor_on_tolerance.fillet_prove) && holds(old, &changed[1], loose).is_err() {
        loose *= 2.0;
    }
    holds(new, &changed[0], loose).map_err(|x| { at_old.slack(0.0).over(loose); no(&x.1, line!()) })?;
    // (the check of single faces has asked this already)
    for face in made.iter().filter(|_| look == Look::Whole) {
        let f = &new.faces[face.0 as usize];
        if let Surface::Spline(s) = &f.surface {
            let t = new.trimmed(f, s, loose).map_err(|x| no(&x.text, line!()))?;
            t.check(f.outward).map_err(|x| no(&x.text, line!()))?;
        }
    }
    clock(&mut time, "checks");
    // the volume
    let grown = if segs[0].path.pair.convex { -room } else { room };
    // (closed volumes: a read body has slits along its edges, and they are the same in both but for the
    // cut edges, where an edge off its faces by g moves the volume by about its length times g^2)
    // Where the slits do not matter at all the plain measure is much faster; the faces that did not change leave
    // no error in the difference
    let near = stations.iter().fold([0.0; 3], |m, s| add3(m, scale3(add3(s.p[0], s.p[1]), 0.5 / stations.len() as f64)));
    // (a screw face can only be measured from the origin)
    let near = if old.has_screw() { [0.0; 3] } else { near };
    // (the volume of a body is the sum over its faces: those that did not change cancel)
    let plain = if look == Look::Whole { new.volume_change(old, near) } else { new.volume_change_of(old, &changed, near) }.map_err(whole)?;
    let (mut change, mut err, mut slack) = (plain.value, plain.error, plain.closing);
    if (change - grown).abs() <= room_err + num!(relative.result_check.fillet_prove) * room + err {
        // (the slits did not show at all)
        slack = 0.0;
    }
    let tight = slack <= num!(relative.result_check.fillet_prove_2) * room;
    clock(&mut time, "plain measures");
    if !tight {
        (change, err) = if look == Look::Whole { new.closed_change(old, near) } else { new.closed_change_of(old, &changed, near) }.map_err(whole)?;
        slack = 0.0;
    }
    let now = std::cell::OnceCell::new();
    for (b, k) in [(old, 1), (new, 0)].into_iter().filter(|_| !tight) {
        // (these edges changed, so the faces that use them did)
        let some: Vec<&Face> = if look == Look::Whole { b.faces.iter().collect() } else { changed[k].iter().map(|f| &b.faces[f.0 as usize]).collect() };
        for e in &cut {
            let ps = b.edge_curve(*e).ok_or((Refusal::EdgeKind, *e))?.samples(16);
            let long: f64 = ps.windows(2).map(|w| len3(sub3(w[1], w[0]))).sum();
            let of = some.iter().filter(|f| std::iter::once(&f.outer).chain(f.inner.iter()).flatten().any(|u| u.0 == *e));
            // (near: the seeds of a spline surface are worked out once, not for every point)
            let gap = |f: &Face, p: Vec3| match (look, &f.surface) {
                (Look::Near, Surface::Spline(_)) => {
                    let i = (0..b.faces.len()).find(|i| std::ptr::eq(&b.faces[*i], f)).map(|i| FaceId(i as u32));
                    let own = |i| if std::ptr::eq(b, old) { gap_in(at_old, i, p) } else { gap_in(now.get_or_init(|| Around::new(new)), i, p) };
                    i.map_or(f64::INFINITY, own)
                }
                _ => gap_to(&f.surface, p),
            };
            let g = of.flat_map(|f| ps.iter().map(|p| gap(f, *p)).collect::<Vec<_>>()).fold(0.0, f64::max);
            slack += 10.0 * g * g * long;
        }
    }
    // (in a joint of faces that are not quite smooth the sections of the two links stand a little apart)
    slack += stations.iter().map(|s| 2.0 * s.split * r * r).sum::<f64>();
    // a fitted face lies off the true one by up to its error, all over its area
    let mut fitted = 0.0;
    for (fit, face) in fits.iter().zip(made).filter(|x| x.0.error > 0.0) {
        fitted += fit.error * new.face_terms_checked(&new.faces[face.0 as usize]).ok_or((Refusal::Unsupported, first))?.1;
    }
    // (the rounding of the measure goes with the size of the whole body)
    let allowed = room_err + num!(relative.result_check.fillet_prove) * room + num!(relative.result_check.fillet_proven_near) * bulk(old) + err + slack + fitted;
    let gap = change - grown;
    let told = || format!("volume: change {change} room {grown} gap {gap:.3e} allowed {allowed:.3e} (room {room_err:.1e} measure {err:.1e} slits {slack:.1e} fit {fitted:.1e})");
    if slack > num!(relative.result_check.fillet_proven) * room {
        no(&told(), line!());
        return Err(whole(trace(Refusal::EdgeLoose, file!(), line!())));
    }
    if !(gap.abs() <= allowed) || !(allowed <= num!(relative.result_check.fillet_prove_3) * room) {
        if std::env::var_os("CADASTER_TRACE").is_some() {
            for (s, f) in segs.iter().zip(&fits) {
                let from = s.stops.as_ref().map(|x| [0, 1].map(|k| (x[k].clear, x[k].lean.as_ref().map(|l| l.from))));
                eprintln!("  link {}: path {:.6}, stops {from:?}, room {:.9}", s.link.e.0, s.path.length(), f.grown);
            }
        }
        return Err(no(&told(), line!()));
    }
    clock(&mut time, "body volumes");
    // (near: an edge is cut into the same pieces for both its faces, so the triangles of a face that did not change are those of the
    // mesh of the old body, and only the changed ones must be seen to close with them)
    let chords = [num!(mesh.chord.fillet_lay_all), num!(mesh.chord.fillet_proven).max(num!(mesh.chord.fillet_prove) * r)];
    if look == Look::Near {
        if chords.iter().any(|c| !part_closes(now.get_or_init(|| Around::new(new)), &changed[0], *c)) {
            return Err(no("mesh open", line!()));
        }
    }
    for chord in chords.into_iter().filter(|_| look == Look::Whole) {
        let m = new.mesh_checked(chord).map_err(|_| no("mesh", line!()))?;
        if !crate::clear::closed(&m) {
            return Err(no("mesh open", line!()));
        }
    }
    clock(&mut time, "new meshes");
    fits.iter_mut().for_each(|f| f.volume_gap = gap);
    Ok(fits)
}

// do the links i and j of a chain of n follow each other
fn beside(n: usize, closed: bool, i: usize, j: usize) -> bool {
    i.abs_diff(j) == 1 || (closed && i.abs_diff(j) == n - 1)
}

/// for the chamfers (chamfer_edges.rs), which are laid into the body in the same way
pub(crate) mod shared {
    use super::*;
    pub(crate) fn moved(edge: &mut Edge, old: VertexId, new: VertexId, t: f64) {
        super::moved(edge, old, new, t)
    }
    pub(crate) fn insert_use(f: &mut Face, after: EdgeId, next: EdgeId, new: (EdgeId, bool)) -> Result<(), Refusal> {
        super::insert_use(f, after, next, new)
    }
    pub(crate) fn fitted_end(from: VertexId, to: VertexId, at: &dyn Fn(f64) -> Result<Vec3, Refusal>, off: &dyn Fn(Vec3, f64) -> Result<f64, Refusal>, tol: f64) -> Result<Edge, Refusal> {
        super::fitted_end(from, to, at, off, tol)
    }
    pub(crate) fn turned(e: Edge) -> Edge {
        super::turned(e)
    }
    pub(crate) fn gap_to(s: &Surface, p: Vec3) -> f64 {
        super::gap_to(s, p)
    }
    pub(crate) fn gap_in(at: &Around, f: FaceId, p: Vec3) -> f64 {
        super::gap_in(at, f, p)
    }
    pub(crate) fn beside(n: usize, closed: bool, i: usize, j: usize) -> bool {
        super::beside(n, closed, i, j)
    }
}
