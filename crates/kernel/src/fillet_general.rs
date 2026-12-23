// the general fillet (docs/research-fillet-general.md): the edge between any two faces on planes,
// cylinders, cones, spheres, tori and spline surfaces, rounded by a ball. The way of the ball's centre is
// followed numerically (fillet_general_path.rs), the face it leaves is fitted as a rational spline surface
// (fillet_general_fit.rs) or taken exactly where it is a cylinder or a torus, and laid into the body by
// changing the faces beside it, as fillet.rs does. The volume of the change is integrated apart from
// all that (fillet_general_room.rs) and must agree.

use crate::boolean_pool::{add3, len3, scale3, unit3};
use crate::fillet::{FilletWarning, Filleted};
use crate::fillet_clear::{free_on_plane, GAP};
use crate::fillet_general_fit::{canal, curve, sites, Canal, ALONG};
use crate::fillet_general_path::{Carrier, Cut, Pair, Path};
use crate::fillet_general_room::{free, root, skin, volume, Section, Stop};
use crate::geom::{cross3, dot3, sub3};
use crate::model::*;
use crate::refusal::{trace, Refusal};
use crate::spline::SplineCurve;
use crate::spline_surface::Patch;
use std::cell::RefCell;
use std::collections::HashSet;

/// the tolerance (mm) to use when there is no reason for another one
pub const GENERAL_TOLERANCE: f64 = 1e-6;
/// sine of the smallest angle between the path and the end face (3 degrees)
const MIN_END: f64 = 0.0523;
/// sine of the smallest angle between the two faces along the edge (1 degree)
const MIN_ANGLE: f64 = 0.01745;
/// largest angle (radians) allowed between the fillet and a face along their touch curve (0.05 degrees)
const KINK: f64 = 8.7e-4;

/// what is known about one general fillet
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FilletFit {
    /// largest measured distance (mm) of the fillet face from the surface the ball sweeps, and of its
    /// touch curves from the true ones; 0 for a cylinder or a torus face
    pub error: f64,
    /// largest measured angle (degrees) between the fillet and a face where they touch
    pub kink: f64,
    /// pieces of the spline along the edge; 0 for a cylinder or a torus face
    pub pieces: usize,
    /// volume added (taken away: below 0), integrated from the true surfaces, and the difference
    /// from the change of the body's volume
    pub grown: f64,
    pub volume_gap: f64,
}

/// Rounds edges between any two faces (not screw faces) with a ball of one radius. Outer edges lose
/// material, inner edges gain it.
///
/// An edge is closed (an edge that ends in its own start, with no other edge there), or each of its
/// ends runs into one flat face at a vertex of three edges. `tolerance` (mm): the largest
/// distance of the fillet face from the true one (`GENERAL_TOLERANCE`). A STEP file with the body must
/// state at least this uncertainty. An error names the first reason found, the body is untouched.
pub fn fillet_edges_general(body: &Body, edges: &[EdgeId], radius: f64, tolerance: f64) -> Result<Filleted, Refusal> {
    fillet_edges_general_fit(body, edges, radius, tolerance).map(|x| x.0)
}

/// as `fillet_edges_general`, with what was measured on every fillet
pub fn fillet_edges_general_fit(body: &Body, edges: &[EdgeId], radius: f64, tolerance: f64) -> Result<(Filleted, Vec<FilletFit>), Refusal> {
    if !radius.is_finite() || !tolerance.is_finite() || body.vertices.iter().flatten().any(|v| !v.is_finite()) {
        return Err(Refusal::NotFinite);
    }
    if radius < GAP || tolerance <= 0.0 {
        return Err(Refusal::NotPositive);
    }
    body.check()?;
    let (mut named, mut ends) = (HashSet::new(), HashSet::new());
    for &e in edges {
        if e.0 as usize >= body.edges.len() {
            return Err(Refusal::NoSuchEdge);
        }
        if !named.insert(e) {
            return Err(Refusal::EdgeRepeated);
        }
        let (a, b) = body.edge_ends(e, false);
        if !ends.insert(a) || (a != b && !ends.insert(b)) {
            return Err(Refusal::EdgesShareVertex);
        }
    }
    let mut out = Filleted { body: body.clone(), faces: Vec::new(), warnings: Vec::new() };
    let mut fits = Vec::new();
    for &e in edges {
        // one after the other: each is proved against the body before it
        fits.push(round_one(&mut out, e, radius, tolerance.min(1e-3 * radius))?);
    }
    if !edges.is_empty() {
        out.body.caps.clear();
    }
    Ok((out, fits))
}

// debugging aid: with CADASTER_TIMES=1 the time a stage took
fn clock(t: &mut std::time::Instant, what: &str) {
    if std::env::var_os("CADASTER_TIMES").is_some() {
        eprintln!("general fillet: {what} {:?}", t.elapsed());
    }
    *t = std::time::Instant::now();
}

type Uses = Vec<[Option<FaceId>; 2]>;

// for every edge the face that walks it forward and the one that walks it backward
fn uses_of(b: &Body) -> Uses {
    let mut u: Uses = vec![[None; 2]; b.edges.len()];
    for (i, f) in b.faces.iter().enumerate() {
        for &(e, back) in std::iter::once(&f.outer).chain(f.inner.iter()).flatten() {
            u[e.0 as usize][back as usize] = Some(FaceId(i as u32));
        }
    }
    u
}

/// one end of an open edge
struct End {
    v: VertexId,
    /// the edges that leave the vertex in the first and in the second face
    side: [EdgeId; 2],
    face: FaceId,
    /// the plane of the end face; its normal turned so that the edge runs through it along n (it is the
    /// inward normal where the edge comes down on a floor)
    o: Vec3,
    n: Vec3,
}

// the unit direction in which an edge leaves its vertex v
fn leaves(b: &Body, e: EdgeId, v: VertexId) -> Option<Vec3> {
    let c = b.edge_curve(e)?;
    let (from, _) = b.edge_ends(e, false);
    let (_, t) = (c.at)(if from == v { c.cuts[0] } else { c.cuts[c.cuts.len() - 1] });
    unit3(if from == v { t } else { scale3(t, -1.0) })
}

fn end_at(b: &Body, uses: &Uses, e: EdgeId, v: VertexId, f: [FaceId; 2], on: &[Carrier; 2]) -> Result<End, Refusal> {
    let mut side = [None; 2];
    let mut third: Vec<FaceId> = Vec::new();
    let mut count = 0;
    for k in (0..b.edges.len() as u32).map(EdgeId) {
        let (x, y) = b.edge_ends(k, false);
        count += u32::from(x == v) + u32::from(y == v);
        if (x == v || y == v) && k != e {
            for g in uses[k.0 as usize].into_iter().flatten() {
                match f.iter().position(|q| *q == g) {
                    Some(i) => side[i] = Some(k),
                    None => third.push(g),
                }
            }
        }
    }
    let ([Some(s1), Some(s2)], 3, [t1, t2]) = (side, count, third.as_slice()) else { return Err(Refusal::EdgeEndCrowded) };
    if t1 != t2 || s1 == s2 {
        return Err(Refusal::EdgeEndCrowded);
    }
    let own = leaves(b, e, v).ok_or(Refusal::EdgeKind)?;
    // does another edge carry this one on without a corner
    if [s1, s2].iter().any(|k| leaves(b, *k, v).is_some_and(|t| dot3(t, own) < 0.0 && len3(cross3(t, own)) < MIN_END)) {
        return Err(trace(Refusal::EdgeRunsOn, file!(), line!()));
    }
    let Surface::Plane { origin, normal } = &b.faces[t1.0 as usize].surface else { return Err(Refusal::EdgeEndCurved) };
    let mut n = unit3(*normal).ok_or(Refusal::BrokenModel)?;
    let rise = -dot3(own, n);
    if rise.abs() < MIN_END {
        // (at a corner that dies out the edge runs into the plane that both faces touch there)
        if let (Some((_, n0)), Some((_, n1))) = (on[0].level(b.pos(v)), on[1].level(b.pos(v))) {
            if len3(cross3(n0, n1)) < MIN_ANGLE {
                return Err(trace(Refusal::EdgeAngle, file!(), line!()));
            }
        }
        return Err(trace(Refusal::EdgeEndSlanted, file!(), line!()));
    }
    if rise < 0.0 {
        n = scale3(n, -1.0);
    }
    Ok(End { v, side: [s1, s2], face: *t1, o: *origin, n })
}

// an outer edge (true) or an inner one, told at many places of it: everywhere the same, and nowhere smooth
fn outer_edge(b: &Body, e: EdgeId, on: &[Carrier; 2]) -> Result<bool, Refusal> {
    let c = b.edge_curve(e).ok_or(Refusal::EdgeKind)?;
    let (mut up, mut down, mut smooth) = (0, 0, 0);
    for w in c.cuts.windows(2) {
        for k in 0..12 {
            // (not the ends: a spline surface may be drawn together there)
            let (p, t) = (c.at)(w[0] + (w[1] - w[0]) * (k as f64 + 0.5) / 12.0);
            let (Some((_, n0)), Some((_, n1)), Some(t)) = (on[0].level(p), on[1].level(p), unit3(t)) else { return Err(trace(Refusal::EdgeKind, file!(), line!())) };
            let s = dot3(cross3(n0, n1), t);
            if s.abs() < MIN_ANGLE {
                smooth += 1;
            } else if s > 0.0 {
                up += 1;
            } else {
                down += 1;
            }
        }
    }
    match (up, down, smooth) {
        (_, 0, 0) => Ok(true),
        (0, _, 0) => Ok(false),
        (0, 0, _) => Err(Refusal::EdgeSmooth),
        (a, b, _) if a > 0 && b > 0 => Err(Refusal::EdgeTurns),
        _ => Err(Refusal::EdgeAngle),
    }
}

// where the edge starts to be followed: its middle (a closed one: its vertex), its direction and length
fn place(b: &Body, e: EdgeId, closed: bool) -> Result<(Vec3, Vec3, f64), Refusal> {
    let c = b.edge_curve(e).ok_or(Refusal::EdgeKind)?;
    let ps = c.samples(64);
    let long = ps.windows(2).map(|w| len3(sub3(w[1], w[0]))).sum();
    let (a, z) = (c.cuts[0], c.cuts[c.cuts.len() - 1]);
    let (p, t) = (c.at)(if closed { a } else { (a + z) / 2.0 });
    Ok((p, unit3(t).ok_or_else(|| trace(Refusal::EdgeKind, file!(), line!()))?, long))
}

fn round_one(out: &mut Filleted, e: EdgeId, r: f64, tol: f64) -> Result<FilletFit, Refusal> {
    let old = out.body.clone();
    let uses = uses_of(&old);
    let [Some(f), Some(g)] = uses[e.0 as usize] else { return Err(Refusal::BrokenModel) };
    if f == g {
        // the seam of a closed face
        return Err(Refusal::EdgeSmooth);
    }
    let on = [f, g].map(|i| Carrier::new(&old.faces[i.0 as usize].surface, old.faces[i.0 as usize].outward));
    let [Some(on0), Some(on1)] = on else { return Err(Refusal::EdgeKind) };
    let on = [on0, on1];
    let convex = outer_edge(&old, e, &on)?;
    let (va, vb) = old.edge_ends(e, false);
    let closed = va == vb;
    let ends = if closed {
        // (a seam of a face that ends in the vertex of the edge)
        let users = (0..old.edges.len() as u32).map(EdgeId).filter(|k| { let (x, y) = old.edge_ends(*k, false); x == va || y == va }).count();
        if users != 1 {
            return Err(Refusal::EdgeEndCrowded);
        }
        None
    } else {
        Some([end_at(&old, &uses, e, va, [f, g], &on)?, end_at(&old, &uses, e, vb, [f, g], &on)?])
    };
    let (p, t, long) = place(&old, e, closed)?;
    let pair = Pair { on, r, convex };

    // the path. An open one ends where the whole section is behind the end face; that is asked from the
    // place on where the edge point itself goes through the plane of the end, at the vertex
    let walk = RefCell::new((true, p, false));
    let past = |pair: &Pair, c: &Cut, forward: bool| -> Result<bool, Refusal> {
        let Some(ends) = &ends else { return Ok(false) };
        let end = &ends[usize::from(forward)];
        let at = pair.corner(c).ok_or_else(|| trace(Refusal::FilletPath, file!(), line!()))?;
        let mut w = walk.borrow_mut();
        if w.0 != forward {
            *w = (forward, p, false);
        }
        if !w.2 {
            let v = old.pos(end.v);
            let near = len3(sub3(at, v)) <= 1.2 * len3(sub3(at, w.1)) + 2e-3 * r;
            (w.1, w.2) = (at, near && dot3(sub3(at, end.o), end.n) >= 0.0);
            if !w.2 {
                return Ok(false);
            }
        }
        let sign = if forward { 1.0 } else { -1.0 };
        if sign * dot3(c.t, end.n) < MIN_END {
            return Err(Refusal::EdgeEndSlanted);
        }
        let sec = Section::of_corner(c, at, r)?;
        Ok(sec.outline(pair, 4)?.iter().all(|q| dot3(sub3(*q, end.o), end.n) > 1e-3 * r))
    };
    let mut time = std::time::Instant::now();
    let path = pair.path(p, t, long, closed, &past)?;
    clock(&mut time, "path");
    let stops = match &ends {
        None => None,
        Some([a, b]) => {
            let s = [stop(&path, a, false)?, stop(&path, b, true)?];
            if s[1].clear - s[0].clear < 1e-3 * r {
                return Err(trace(Refusal::RadiusTooLarge, file!(), line!()));
            }
            Some(s)
        }
    };
    follows(&old, e, &path, stops, long)?;
    clock(&mut time, "follows");
    Plan { old: &old, e, faces: [f, g], ends, stops, path, r, convex }.lay(out, tol)
}

// the length of the path from which on the whole section is before the end plane
fn stop(path: &Path, end: &End, last: bool) -> Result<Stop, Refusal> {
    let inside = |s: f64| -> Result<bool, Refusal> {
        let sec = Section::of(path, path.at(s)?)?;
        Ok(sec.outline(&path.pair, 4)?.iter().all(|q| dot3(sub3(*q, end.o), end.n) < 0.0))
    };
    let (mut out, mut clear) = (if last { path.length() } else { 0.0 }, None);
    let nodes: Vec<f64> = if last { path.nodes.iter().rev().map(|n| n.s).collect() } else { path.nodes.iter().map(|n| n.s).collect() };
    for s in nodes {
        if inside(s)? {
            clear = Some(s);
            break;
        }
        out = s;
    }
    let mut clear = clear.ok_or_else(|| trace(Refusal::RadiusTooLarge, file!(), line!()))?;
    for _ in 0..30 {
        let m = (out + clear) / 2.0;
        if inside(m)? {
            clear = m;
        } else {
            out = m;
        }
    }
    // (a little more: the outline was asked at some points only)
    Ok(Stop { o: end.o, n: end.n, clear: clear + if last { -1e-3 } else { 1e-3 } * path.pair.r })
}

// the sections of the path hold the edge all along: their corner points lie on it, and it is as long
fn follows(b: &Body, e: EdgeId, path: &Path, stops: Option<[Stop; 2]>, long: f64) -> Result<(), Refusal> {
    // (a spline edge may have a thousand pieces)
    let c = b.edge_curve(e).ok_or(Refusal::EdgeKind)?;
    let ps = c.samples((1024 / (c.cuts.len() - 1)).clamp(2, 256));
    let bulge = |i: usize| len3(std::array::from_fn(|k| ps[i][k] - (ps[i - 1][k] + ps[i + 1][k]) / 2.0));
    let off = (1..ps.len() - 1).map(bulge).fold(0.0, f64::max);
    let pts = ps;
    let (lo, hi) = stops.map_or((0.0, path.length()), |s| (s[0].clear, s[1].clear));
    let n = path.nodes.len().clamp(32, 400);
    let (mut way, mut last) = (0.0, None);
    for i in 0..=n {
        let q = Section::of(path, path.at(lo + (hi - lo) * i as f64 / n as f64)?)?.e;
        let near = pts.windows(2).map(|w| crate::boolean_pool::seg_dist(q, w[0], w[1]).0).fold(f64::INFINITY, f64::min);
        if near > 1.5 * off + 1e-3 + 1e-3 * path.pair.r {
            return Err(trace(Refusal::FilletPath, file!(), line!()));
        }
        way += last.map_or(0.0, |l| len3(sub3(q, l)));
        last = Some(q);
    }
    if way > 1.02 * long || (path.closed && way < 0.98 * long) {
        return Err(trace(Refusal::FilletPath, file!(), line!()));
    }
    Ok(())
}

/// the form of the fillet face
enum Shape {
    Line,
    /// a circle about this axis (unit, the path runs counter-clockwise about it) through this centre
    Ring { center: Vec3, axis: Vec3, major: f64 },
    Canal(Canal),
}

struct Plan<'a> {
    old: &'a Body,
    e: EdgeId,
    faces: [FaceId; 2],
    ends: Option<[End; 2]>,
    stops: Option<[Stop; 2]>,
    path: Path<'a>,
    r: f64,
    convex: bool,
}

// a point of an edge near q: distance, length of the edge from its end at `v` to it, whole length, the
// parameter (of a spline edge: of its curve)
fn on_edge(b: &Body, e: EdgeId, v: VertexId, q: Vec3) -> Option<(f64, f64, f64, f64)> {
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
        ts.extend((0..64).map(|k| w[0] + (w[1] - w[0]) * k as f64 / 64.0));
    }
    ts.push(z1);
    let ps: Vec<Vec3> = ts.iter().map(|t| (c.at)(*t).0).collect();
    let i = (0..ps.len()).min_by(|&i, &j| len3(sub3(ps[i], q)).total_cmp(&len3(sub3(ps[j], q))))?;
    let mut t = ts[i];
    for _ in 0..30 {
        let (p, d) = (c.at)(t);
        let step = dot3(sub3(q, p), d) / dot3(d, d).max(1e-300);
        let next = (t + step).clamp(z0, z1);
        if (next - t).abs() <= 1e-15 * (z1 - z0) {
            break;
        }
        t = next;
    }
    let long: Vec<f64> = ps.windows(2).map(|w| len3(sub3(w[1], w[0]))).collect();
    let all: f64 = long.iter().sum();
    let k = ts.partition_point(|x| *x <= t).clamp(1, ts.len() - 1);
    let run = long[..k - 1].iter().sum::<f64>() + len3(sub3((c.at)(t).0, ps[k - 1]));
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

impl Plan<'_> {
    // is the path a line or a circle, with feet that run along in the same way
    fn shape(&self, tol: f64) -> Result<Shape, Refusal> {
        let path = &self.path;
        let n = &path.nodes;
        let l = path.length();
        let cuts: Vec<Cut> = (0..=16).map(|k| path.at(l * k as f64 / 16.0)).collect::<Result<_, _>>()?;
        let c0 = cuts[0];
        let size = 1e-10 * (1.0 + l + self.r);
        if !path.closed && cuts.iter().all(|c| (0..2).all(|k| len3(sub3(c.a[k], c0.a[k])) < 1e-9 && len3(cross3(sub3(c.p[k], c0.p[k]), c0.t)) < size)) {
            return Ok(Shape::Line);
        }
        let ring = || -> Result<Option<Shape>, Refusal> {
            // the circle through three places a third of the way (or of the turn) apart
            let (x, y, z) = (path.at(0.0)?.c, path.at(l / 3.0)?.c, path.at(2.0 * l / 3.0)?.c);
            let (u, w) = (sub3(y, x), sub3(z, x));
            let nn = cross3(u, w);
            let n2 = dot3(nn, nn);
            if n2 < 1e-12 * dot3(u, u) * dot3(w, w) {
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
            let small = 1e-9 * (1.0 + major);
            let foot = [flat(c0.p[0]), flat(c0.p[1])].map(|(h, v)| (h, dot3(v, sub3(c0.c, center)) / major));
            let same = cuts.iter().all(|c| {
                let (h, v) = flat(c.c);
                let e = scale3(v, 1.0 / len3(v));
                h.abs() < small && (len3(v) - major).abs() < small && len3(cross3(axis, e)) > 0.0 && len3(sub3(cross3(axis, e), c.t)) < 1e-8 && (0..2).all(|k| {
                    let (h, v) = flat(c.p[k]);
                    (h - foot[k].0).abs() < small && len3(sub3(v, scale3(e, foot[k].1))) < small
                })
            });
            if !same || major < 1e-6 {
                return Ok(None);
            }
            // the whole arc on its own side of the axis
            let sec = Section::of(path, c0)?;
            let e = scale3(sub3(c0.c, center), 1.0 / major);
            if (0..=32).any(|k| dot3(sub3(add3(c0.c, scale3(sec.dir(sec.full * k as f64 / 32.0), self.r)), center), e) < GAP) {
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
                        let Shape::Ring { center, axis, .. } = &x else { return false };
                        dot3(s.n, *axis).abs() < 1e-9 && dot3(sub3(*center, s.o), s.n).abs() < 1e-9 * (1.0 + l)
                    }),
                };
                if square {
                    return Ok(x);
                }
            }
        }
        canal(path, tol).map(Shape::Canal)
    }

    fn tips(&self, shape: &Shape) -> Result<Vec<Tip>, Refusal> {
        let Some(stops) = &self.stops else {
            let c = self.path.at(0.0)?;
            return Ok(vec![Tip { s: 0.0, p: c.p, v: [0.0; 2] }]);
        };
        let mut out = Vec::new();
        for (i, st) in stops.iter().enumerate() {
            let rim = if i == 0 { 0.0 } else { self.path.length() };
            let off = |p: Vec3| dot3(sub3(p, st.o), st.n);
            let mut tip = Tip { s: 0.0, p: [[0.0; 3]; 2], v: [0.0; 2] };
            match shape {
                Shape::Canal(c) => {
                    for k in 0..2 {
                        let at = c.touch[k].ready();
                        tip.v[k] = root(&|v| Ok(off(at(v).0)), st.clear, rim)?;
                        tip.p[k] = at(tip.v[k]).0;
                    }
                }
                Shape::Line => {
                    let c = self.path.at(st.clear)?;
                    tip.p = c.p.map(|p| sub3(p, scale3(c.t, off(p) / dot3(c.t, st.n))));
                    tip.s = st.clear;
                }
                Shape::Ring { .. } => {
                    tip.s = root(&|s| Ok(off(self.path.at(s)?.c)), st.clear, rim)?;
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
            Ok(Edge::Arc { from, to, center: c.c, axis, radius: self.r })
        };
        let canal = match shape {
            Shape::Ring { .. } => return arc(&self.path.at(tip.s)?),
            Shape::Line => {
                let c = self.path.at(tip.s)?;
                let center = sub3(c.c, scale3(c.t, dot3(sub3(c.c, st.o), st.n) / dot3(c.t, st.n)));
                let axis = unit3(cross3(c.a[0], c.a[1])).ok_or(Refusal::EdgeAngle)?;
                let slant = cross3(axis, st.n);
                if len3(slant) < 1e-9 {
                    return arc(&Cut { c: center, ..c });
                }
                let m = unit3(slant).ok_or(Refusal::EdgeEndSlanted)?;
                let major = scale3(cross3(m, st.n), self.r / dot3(axis, st.n).abs());
                let mut minor = scale3(m, self.r);
                if dot3(cross3(major, minor), axis) < 0.0 {
                    minor = scale3(minor, -1.0);
                }
                return Ok(Edge::EllipseArc { from, to, center, major, minor });
            }
            Shape::Canal(c) => c,
        };
        let rim = if i == 0 { 0.0 } else { self.path.length() };
        let near = self.path.at((tip.v[0] + tip.v[1]) / 2.0)?;
        // square to the plane there: an arc
        if len3(cross3(near.t, st.n)) < 1e-9 && (tip.v[0] - tip.v[1]).abs() < 1e-9 * self.r {
            return arc(&near);
        }
        // else a spline through points of the surface in the plane, by the part x of the arc's angle
        let patch = Patch::new(&canal.surface);
        let halves = canal.surface.knots[0].len() - 1;
        let half = near.cos().acos() / halves as f64 / 2.0;
        let place = |x: f64| -> f64 {
            let k = ((x * halves as f64).floor()).min(halves as f64 - 1.0);
            let y = x * halves as f64 - k;
            let (a, b) = ((y * half).sin(), ((1.0 - y) * half).sin());
            (k + a / (a + b)) / halves as f64
        };
        let at = |x: f64| -> Result<Vec3, Refusal> {
            if x <= 0.0 || x >= 1.0 {
                return Ok(tip.p[usize::from(x >= 1.0)]);
            }
            let u = place(x);
            let v = root(&|v| Ok(dot3(sub3(patch.at([u, v]).p, st.o), st.n)), st.clear, rim)?;
            Ok(patch.at([u, v]).p)
        };
        let mut n = 2;
        loop {
            let breaks: Vec<f64> = (0..=n).map(|k| k as f64 / n as f64).collect();
            let pts: Vec<Vec3> = sites(&breaks, ALONG).into_iter().map(&at).collect::<Result<_, _>>()?;
            let c: SplineCurve = curve(&breaks, &pts, false).ok_or(Refusal::FilletTolerance)?;
            let mut off = 0.0f64;
            for k in 0..5 * n {
                let x = (k as f64 + 0.5) / (5 * n) as f64;
                let p = c.point(x);
                let start = [place(x), (tip.v[0] + tip.v[1]) / 2.0];
                off = off.max(patch.foot(p, start, None).2).max(dot3(sub3(p, st.o), st.n).abs());
            }
            if off <= tol {
                return Ok(Edge::Spline { from, to, curve: Box::new(c), range: [0.0, 1.0], meet: None });
            }
            n *= 2;
            if n > 64 {
                return Err(trace(Refusal::FilletTolerance, file!(), line!()));
            }
        }
    }

    fn lay(self, out: &mut Filleted, tol: f64) -> Result<FilletFit, Refusal> {
        let mut time = std::time::Instant::now();
        let shape = self.shape(tol)?;
        clock(&mut time, "fit");
        let tips = self.tips(&shape)?;
        let old = self.old;
        let (old_gap, _) = crate::step_check::check_read(old, crate::spline_face::FAR).map_err(|x| {
            if std::env::var_os("CADASTER_TRACE").is_some() {
                eprintln!("old body: {}", x.1);
            }
            trace(Refusal::Unsupported, file!(), line!())
        })?;
        clock(&mut time, "old check");
        let b = &mut out.body;
        let mut warnings = Vec::new();
        let new_face;
        let (va, vb) = old.edge_ends(self.e, false);
        let (surface, outward) = match &shape {
            Shape::Line => {
                let c = self.path.at(0.0)?;
                (Surface::Cylinder { origin: c.c, axis: c.t, radius: self.r }, self.convex)
            }
            Shape::Ring { center, axis, major } => (Surface::Torus { origin: *center, axis: *axis, major: *major, minor: self.r }, self.convex),
            Shape::Canal(c) => {
                let l = self.path.length();
                let patch = Patch::new(&c.surface);
                let cut = self.path.at(l / 2.0)?;
                let q = [0.5, l / 2.0];
                let away = dot3(patch.normal(q), sub3(patch.at(q).p, cut.c)) > 0.0;
                (Surface::Spline(std::sync::Arc::new(c.surface.clone())), away == self.convex)
            }
        };
        // the edge itself becomes the touch curve in the first face
        b.vertices[va.0 as usize] = tips[0].p[0];
        let wa = b.push_vertex(tips[0].p[1]);
        let line;
        if self.path.closed {
            b.edges[self.e.0 as usize] = self.touch_edge(&shape, 0, va, va, &tips);
            line = b.push_edge(self.touch_edge(&shape, 1, wa, wa, &tips));
            let (first, second) = (vec![(self.e, true)], vec![(line, false)]);
            let face = if let Shape::Ring { center, axis, .. } = &shape {
                let rho = |p: Vec3| len3(cross3(sub3(p, *center), *axis));
                let (outer, inner) = if rho(tips[0].p[0]) > rho(tips[0].p[1]) { (first, second) } else { (second, first) };
                Face { surface, outward, outer, inner: vec![inner] }
            } else {
                // the seam: the arc of the start
                let c = self.path.at(0.0)?;
                let axis = unit3(cross3(c.a[0], c.a[1])).ok_or(Refusal::EdgeAngle)?;
                let seam = b.push_edge(Edge::Arc { from: va, to: wa, center: c.c, axis, radius: self.r });
                Face { surface, outward, outer: vec![(self.e, true), (seam, false), (line, false), (seam, true)], inner: vec![] }
            };
            new_face = b.push_face(face);
        } else {
            let ends = self.ends.as_ref().ok_or(Refusal::BrokenModel)?;
            b.vertices[vb.0 as usize] = tips[1].p[0];
            let wb = b.push_vertex(tips[1].p[1]);
            b.edges[self.e.0 as usize] = self.touch_edge(&shape, 0, va, vb, &tips);
            line = b.push_edge(self.touch_edge(&shape, 1, wa, wb, &tips));
            let mut arcs = [line; 2];
            for i in 0..2 {
                let (end, tip, keep, new) = (&ends[i], &tips[i], [va, vb][i], [wa, wb][i]);
                arcs[i] = b.push_edge(self.end_edge(&shape, i, keep, new, tip, tol)?);
                for k in 0..2 {
                    let (off, run, long, t) = on_edge(old, end.side[k], end.v, tip.p[k]).ok_or(Refusal::Unsupported)?;
                    let line = matches!(old.edges[end.side[k].0 as usize], Edge::Line { .. });
                    // the far end of the edge beside, or a place off it
                    if long - run < GAP || (!line && run < GAP) {
                        return Err(trace(Refusal::NeighbourTooShort, file!(), line!()));
                    }
                    if off > 2.0 * old_gap + 10.0 * tol + 1e-7 {
                        return Err(trace(Refusal::NeighbourTooShort, file!(), line!()));
                    }
                    if run < 0.0 && !warnings.contains(&FilletWarning::FlatEnd { edge: self.e, face: end.face }) {
                        warnings.push(FilletWarning::FlatEnd { edge: self.e, face: end.face });
                    }
                    moved(&mut b.edges[end.side[k].0 as usize], end.v, if k == 0 { keep } else { new }, t);
                }
            }
            insert_use(&mut b.faces[ends[0].face.0 as usize], ends[0].side[1], ends[0].side[0], (arcs[0], true))?;
            insert_use(&mut b.faces[ends[1].face.0 as usize], ends[1].side[0], ends[1].side[1], (arcs[1], false))?;
            new_face = b.push_face(Face { surface, outward, outer: vec![(self.e, true), (arcs[0], false), (line, false), (arcs[1], true)], inner: vec![] });
            // the piece of the end face between its old outline and the new edge is free
            for (i, end) in ends.iter().enumerate() {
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
                    let (_, run, ..) = on_edge(old, end.side[k], end.v, tips[i].p[k]).ok_or(Refusal::Unsupported)?;
                    let mut out = vec![full[0]];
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
                poly.extend(piece(b, arcs[i], false)?);
                let mut rest = beside(1)?;
                rest.reverse();
                rest.pop();
                poly.extend(rest);
                if !free_on_plane(old, end.face, end.n, &poly, &end.side) {
                    return Err(trace(Refusal::FilletBlocked, file!(), line!()));
                }
            }
        }
        let g = &mut b.faces[self.faces[1].0 as usize];
        let use_of = std::iter::once(&mut g.outer).chain(g.inner.iter_mut()).flatten().find(|u| u.0 == self.e).ok_or(Refusal::BrokenModel)?;
        *use_of = (line, true);
        b.caps.clear();
        out.faces.push(new_face);
        out.warnings.extend(warnings);
        self.prove(&out.body, &shape, new_face, old_gap, tol)
    }

    // how far a point is from a surface
    fn gap_to(&self, s: &Surface, p: Vec3) -> f64 {
        match s {
            Surface::Spline(_) => Carrier::new(s, true).and_then(|c| c.level(p)).map_or(f64::INFINITY, |x| x.0.abs()),
            _ => crate::step_check::surface_gap(s, p),
        }
    }

    // nothing in the way, a body that holds together, the volume changed by the room, closed meshes
    fn prove(&self, new: &Body, shape: &Shape, face: FaceId, old_gap: f64, tol: f64) -> Result<FilletFit, Refusal> {
        let (old, r) = (self.old, self.r);
        let no = |what: &str, line: u32| {
            if std::env::var_os("CADASTER_TRACE").is_some() {
                eprintln!("general fillet not proven: {what}");
            }
            trace(Refusal::FilletUnproven, file!(), line)
        };
        let (error, kink, pieces) = match shape {
            Shape::Canal(c) => (c.error, c.kink, c.surface.knots[1].len() - 1),
            _ => (0.0, 0.0, 0),
        };
        if kink > KINK {
            return Err(trace(Refusal::FilletTolerance, file!(), line!()));
        }
        let mut time = std::time::Instant::now();
        // the room
        let chord = (5e-4 * r).clamp(1e-4, 5e-3);
        let mesh = old.mesh_checked(chord)?;
        let mut beside = self.faces.to_vec();
        let mut skip = vec![self.e];
        let mut span = [0.0, self.path.length()];
        if let (Some(ends), Some(stops)) = (&self.ends, &self.stops) {
            for (i, end) in ends.iter().enumerate() {
                beside.push(end.face);
                skip.extend(end.side);
                span[i] = stops[i].clear;
            }
        }
        clock(&mut time, "old mesh");
        let sk = skin(&self.path, self.stops, span, beside)?;
        free(old, &mesh, chord, &sk, self.faces, r, &skip)?;
        clock(&mut time, "room free");
        // the body
        new.check().map_err(|_| no("check", line!()))?;
        let loose = old_gap.max(20.0 * tol).max(1e-7) * 1.01;
        crate::step_check::check_read(new, loose).map_err(|x| no(&x.1, line!()))?;
        if let Surface::Spline(s) = &new.faces[face.0 as usize].surface {
            let f = &new.faces[face.0 as usize];
            let t = new.trimmed(f, s, loose).map_err(|x| no(&x.text, line!()))?;
            t.check(f.outward).map_err(|x| no(&x.text, line!()))?;
        }
        clock(&mut time, "checks");
        // the volume
        let (room, room_err) = volume(&self.path, self.stops)?;
        let grown = if self.convex { -room } else { room };
        clock(&mut time, "room volume");
        // (closed volumes: a read body has slits along its edges, and they are the same in both but for the
        // cut edges, where an edge off its faces by g moves the volume by about its length times g^2)
        // Where the slits do not matter at all the plain measure is much faster
        let (v, w) = (old.volume_measured()?, new.volume_measured()?);
        let mut slack = v.closing + w.closing;
        let (mut v, mut w) = ((v.value, v.error), (w.value, w.error));
        let near = ((w.0 - v.0) - grown).abs() <= room_err + 1e-6 * room + v.1 + w.1;
        if near {
            // (the slits did not show at all)
            slack = 0.0;
        }
        let tight = slack <= 1e-5 * room;
        clock(&mut time, "plain measures");
        if !tight {
            let (a, b) = (old.volume_closed()?, new.volume_closed()?);
            (v, w, slack) = ((a.value, a.error), (b.value, b.error), 0.0);
        }
        let mut cut = vec![self.e];
        cut.extend(self.ends.iter().flatten().flat_map(|x| x.side));
        for b in [old, new].into_iter().filter(|_| !tight) {
            for e in &cut {
                let ps = b.edge_curve(*e).ok_or(Refusal::EdgeKind)?.samples(16);
                let long: f64 = ps.windows(2).map(|w| len3(sub3(w[1], w[0]))).sum();
                let of = b.faces.iter().filter(|f| std::iter::once(&f.outer).chain(f.inner.iter()).flatten().any(|u| u.0 == *e));
                let g = of.flat_map(|f| ps.iter().map(|p| self.gap_to(&f.surface, *p))).fold(0.0, f64::max);
                slack += 10.0 * g * g * long;
            }
        }
        // the fitted face lies off the true one by up to its error, all over its area
        let fitted = if error > 0.0 { error * new.face_terms_checked(&new.faces[face.0 as usize]).ok_or(Refusal::Unsupported)?.1 } else { 0.0 };
        let allowed = room_err + 1e-6 * room + 1e-12 * v.0.abs() + v.1 + w.1 + slack + fitted;
        let gap = (w.0 - v.0) - grown;
        let told = || format!("volume: old {} new {} room {grown} gap {gap:.3e} allowed {allowed:.3e} (room {room_err:.1e} measure {:.1e} {:.1e} slits {slack:.1e} fit {fitted:.1e})", v.0, w.0, v.1, w.1);
        if slack > 0.01 * room {
            no(&told(), line!());
            return Err(trace(Refusal::EdgeLoose, file!(), line!()));
        }
        if !(gap.abs() <= allowed) || !(allowed <= 0.02 * room) {
            return Err(no(&told(), line!()));
        }
        clock(&mut time, "body volumes");
        for chord in [0.05, 0.004f64.max(1e-3 * r)] {
            let m = new.mesh_checked(chord).map_err(|_| no("mesh", line!()))?;
            if !crate::clear::closed(&m) {
                return Err(no("mesh open", line!()));
            }
        }
        clock(&mut time, "new meshes");
        Ok(FilletFit { error, kink: kink.to_degrees(), pieces, grown, volume_gap: gap })
    }
}
