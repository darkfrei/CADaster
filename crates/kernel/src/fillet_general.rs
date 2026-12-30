// the general fillet (docs/research-fillet-general.md): the edge between any two faces on planes,
// cylinders, cones, spheres, tori and spline surfaces, or a whole chain of edges that run smoothly into each
// other (fillet_chain.rs), rounded by a ball. The way of the ball's centre is followed numerically
// (fillet_general_path.rs), the face it leaves is fitted as a rational spline surface (fillet_general_fit.rs)
// or taken exactly where it is a cylinder or a torus, and laid into the body by changing the faces
// beside it (fillet_general_lay.rs), as fillet.rs does. The volume of the change is integrated apart
// from all that (fillet_general_room.rs) and must agree.

use crate::boolean_pool::{add3, len3, scale3, unit3};
use crate::fillet::{EdgeFaces, Filleted, Look};
use crate::fillet_chain::{leaves, Around, Chain, Knot};
use crate::fillet_general_lay::{lay, End, Seg};
use crate::fillet_general_path::{Carrier, Cut, Pair, Path};
use crate::fillet_general_room::{root, Lean, Section, Stop, Wall};
use crate::geom::{cross3, dot3, sub3};
use crate::model::*;
use crate::refusal::{trace, Refusal};
use std::cell::RefCell;
use std::collections::HashSet;
use std::rc::Rc;

/// the tolerance (mm) to use when there is no reason for another one
#[allow(dead_code)] pub const GENERAL_TOLERANCE: f64 = crate::numbers::DEFAULT.iterate.residual.fillet_general_tolerance;
/// sine of the smallest angle between the path and the end face (3 degrees)
#[allow(dead_code)] const MIN_END: f64 = crate::numbers::DEFAULT.angle.limit.fillet_min_end;
/// sine of the smallest angle between the two faces along the edge (1 degree)
#[allow(dead_code)] const MIN_ANGLE: f64 = crate::numbers::DEFAULT.angle.limit.fillet_min_angle;
/// largest angle (radians) between the normals of two faces that a fillet runs over without a corner
#[allow(dead_code)] const OVER: f64 = crate::numbers::DEFAULT.angle.parallel.fillet_over;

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
/// An edge is closed (it ends in its own start, with no other edge there but the seams of its faces), or each
/// of its ends runs into one face, flat or round, at a vertex of three edges. Edges that run on smoothly
/// into the next one are refused here (EdgeRunsOn): `fillet` takes them as a chain. `tolerance` (mm): the largest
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
    if radius < num!(length.smallest_size.fillet_gap) || tolerance <= 0.0 {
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
        let old = out.body.clone();
        let at = Around::new(&old);
        let chain = Chain::alone(&at, e).map_err(|x| x.0)?;
        fits.extend(round_chain(Look::Near, &mut out, &at, &chain, radius, tolerance).map_err(|x| x.0)?);
    }
    if !edges.is_empty() {
        out.body.caps.clear();
    }
    Ok((out, fits))
}

// debugging aid: with CADASTER_TIMES=1 the time a stage took
pub(crate) fn clock(t: &mut std::time::Instant, what: &str) {
    if std::env::var_os("CADASTER_TIMES").is_some() {
        eprintln!("general fillet: {what} {:?}", t.elapsed());
    }
    *t = std::time::Instant::now();
}

// what the edge e of the faces f runs into at its vertex v
fn end_at<'a>(at: &Around<'a>, e: EdgeId, v: VertexId, f: [FaceId; 2], on: &[Carrier; 2]) -> Result<End<'a>, Refusal> {
    let b = at.body;
    let mut side = [None; 2];
    let mut third: Vec<FaceId> = Vec::new();
    let mut count = 1;
    for &k in at.at[v.0 as usize].iter().filter(|k| **k != e) {
        let (x, y) = b.edge_ends(k, false);
        count += u32::from(x == v) + u32::from(y == v);
        for g in at.uses[k.0 as usize].into_iter().flatten() {
            match f.iter().position(|q| *q == g) {
                Some(i) => side[i] = Some(k),
                None => third.push(g),
            }
        }
    }
    let own = leaves(b, e, v).ok_or(Refusal::EdgeKind)?;
    let ([Some(s1), Some(s2)], 3, [t1, t2]) = (side, count, third.as_slice()) else { return Err(trace(Refusal::EdgeEndCrowded, file!(), line!())) };
    if t1 != t2 || s1 == s2 {
        return Err(trace(Refusal::EdgeEndCrowded, file!(), line!()));
    }
    // does another edge carry this one on without a corner
    if [s1, s2].iter().any(|k| leaves(b, *k, v).is_some_and(|t| dot3(t, own) < 0.0 && len3(cross3(t, own)) < num!(angle.limit.fillet_nearly))) {
        return Err(trace(Refusal::EdgeRunsOn, file!(), line!()));
    }
    let face = &b.faces[t1.0 as usize];
    // the normal of the end face at the vertex; `rise` above 0: the edge leaves the material through it
    let (n, round) = match &face.surface {
        Surface::Plane { normal, .. } => (unit3(*normal).ok_or(Refusal::BrokenModel)?, None),
        s => {
            let c = Carrier::with(s, face.outward, at.held(*t1)).ok_or_else(|| trace(Refusal::EdgeEndCurved, file!(), line!()))?;
            let (_, n) = c.level(b.pos(v)).ok_or_else(|| trace(Refusal::EdgeEndCurved, file!(), line!()))?;
            (n, Some(c))
        }
    };
    let rise = -dot3(own, n);
    if rise.abs() < num!(angle.limit.fillet_min_end) {
        // (at a corner that dies out the edge runs into the plane that both faces touch there)
        if let (Some((_, n0)), Some((_, n1))) = (on[0].level(b.pos(v)), on[1].level(b.pos(v))) {
            if len3(cross3(n0, n1)) < num!(angle.limit.fillet_min_angle) {
                return Err(trace(Refusal::EdgeAngle, file!(), line!()));
            }
        }
        return Err(trace(Refusal::EdgeEndSlanted, file!(), line!()));
    }
    let sign = rise.signum();
    let wall = match (&face.surface, round) {
        (_, Some(on)) => Wall::Round { on: Rc::new(on), sign },
        (Surface::Plane { origin, .. }, _) => Wall::Flat { o: *origin, n: scale3(n, sign) },
        _ => return Err(Refusal::EdgeEndCurved),
    };
    Ok(End { v, side: [s1, s2], face: *t1, wall })
}

// an outer edge (true) or an inner one, told at many places of it: everywhere the same, and nowhere smooth
fn outer_edge(b: &Body, e: EdgeId, back: bool, on: &[Carrier; 2]) -> Result<bool, Refusal> {
    let c = b.edge_curve(e).ok_or(Refusal::EdgeKind)?;
    let (mut up, mut down, mut smooth) = (0, 0, 0);
    for w in c.cuts.windows(2) {
        for k in 0..int!(samples.along.fillet_outer_edge) {
            // (not the ends: a spline surface may be drawn together there)
            let (p, t) = (c.at)(w[0] + (w[1] - w[0]) * (k as f64 + 0.5) / 12.0);
            let (Some((_, n0)), Some((_, n1)), Some(t)) = (on[0].level(p), on[1].level(p), unit3(t)) else { return Err(trace(Refusal::EdgeKind, file!(), line!())) };
            let s = dot3(cross3(n0, n1), t) * if back { -1.0 } else { 1.0 };
            if s.abs() < num!(angle.limit.fillet_min_angle) {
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

/// as `edge_faces`, for an edge of any form between any two faces but screw faces: what `fillet` can work on. The angle is
/// that at the middle of the edge. EdgeSmooth: the faces run into each other; EdgeTurns: outer here, inner there;
/// EdgeAngle: the corner dies out somewhere along the edge
pub fn edge_faces_any(body: &Body, edge: EdgeId) -> Result<EdgeFaces, Refusal> {
    if edge.0 as usize >= body.edges.len() {
        return Err(Refusal::NoSuchEdge);
    }
    faces_in(&Around::new(body), edge)
}

/// the point of an edge at `share` of its curve (0.5: the middle) and the body's own directions of its two faces there
/// (each square to its face, out of the body). Refused as `edge_faces_any`.
pub fn edge_normals(body: &Body, edge: EdgeId, share: f64) -> Result<(Vec3, [Vec3; 2]), Refusal> {
    edge_faces_any(body, edge)?;
    let at = Around::new(body);
    let link = at.link(edge, false).ok_or(Refusal::BrokenModel)?;
    let [Some(on0), Some(on1)] = link.faces.map(|i| at.carrier(i)) else { return Err(Refusal::EdgeKind) };
    let c = body.edge_curve(edge).ok_or(Refusal::EdgeKind)?;
    let (a, z) = (c.cuts[0], c.cuts[c.cuts.len() - 1]);
    let p = (c.at)(a + (z - a) * share).0;
    let (Some((_, m)), Some((_, n))) = (on0.level(p), on1.level(p)) else { return Err(Refusal::EdgeKind) };
    Ok((p, [m, n]))
}

/// `edge_faces_any` for every edge of a body in one pass: the body is mapped once, and a spline surface made ready once for all its
/// edges. Plain data: worth keeping with a body as long as that does not change
pub fn edge_faces_all(body: &Body) -> Vec<Result<EdgeFaces, Refusal>> {
    let at = Around::new(body);
    (0..body.edges.len() as u32).map(|e| faces_in(&at, EdgeId(e))).collect()
}

fn faces_in(at: &Around, edge: EdgeId) -> Result<EdgeFaces, Refusal> {
    let body = at.body;
    let link = at.link(edge, false).ok_or(Refusal::BrokenModel)?;
    if link.faces[0] == link.faces[1] {
        return Err(Refusal::EdgeSmooth);
    }
    let on = link.faces.map(|i| at.carrier(i));
    let [Some(on0), Some(on1)] = on else { return Err(Refusal::EdgeKind) };
    let on = [on0, on1];
    let convex = outer_edge(body, edge, false, &on)?;
    let (p, _, _) = place(body, edge, false, false)?;
    let (Some((_, m)), Some((_, n))) = (on[0].level(p), on[1].level(p)) else { return Err(Refusal::EdgeKind) };
    let between = len3(cross3(m, n)).atan2(dot3(m, n));
    let pi = std::f64::consts::PI;
    Ok(EdgeFaces { faces: link.faces, convex, angle: if convex { pi - between } else { pi + between } })
}

// where the edge starts to be followed: its middle (a closed one: its vertex), its direction (as the chain
// runs) and length
fn place(b: &Body, e: EdgeId, back: bool, closed: bool) -> Result<(Vec3, Vec3, f64), Refusal> {
    let c = b.edge_curve(e).ok_or(Refusal::EdgeKind)?;
    let ps = c.samples(64);
    let long = ps.windows(2).map(|w| len3(sub3(w[1], w[0]))).sum();
    let (a, z) = (c.cuts[0], c.cuts[c.cuts.len() - 1]);
    let (p, t) = (c.at)(if closed { a } else { (a + z) / 2.0 });
    let t = if back { scale3(t, -1.0) } else { t };
    Ok((p, unit3(t).ok_or_else(|| trace(Refusal::EdgeKind, file!(), line!()))?, long))
}

/// the ball at which a link goes over into the next one: its centre and the way it goes
#[derive(Clone, Copy)]
struct Ball {
    c: Vec3,
    t: Vec3,
}

// Where a face goes over into the next one, the ball stands in the joint when its foot lies on the edge between
// the two: a place of that edge from which the other face is as far as the radius. For the link before the
// joint and for the one after it, each with its own faces: as far as those are not quite smooth over the
// edge the two balls differ a little, but both feet lie on the edge
fn joint(b: &Body, knot: &Knot, a: &Pair, next: &Pair, t: Vec3) -> Result<[Ball; 2], Refusal> {
    let lost = || trace(Refusal::EdgeRunsOn, file!(), line!());
    let (x, y) = (joint_of(b, knot, a, t)?, joint_of(b, knot, next, t)?);
    if (0..2).any(|k| dot3(x.a[k], y.a[k]) < 0.0 || len3(cross3(x.a[k], y.a[k])) > num!(angle.parallel.fillet_over)) || dot3(x.t, y.t) < 0.0 || dot3(x.t, t) < 0.0 {
        return Err(lost());
    }
    Ok([x, y].map(|q| Ball { c: q.c, t: q.t }))
}

fn joint_of(b: &Body, knot: &Knot, a: &Pair, t: Vec3) -> Result<Cut, Refusal> {
    let lost = || trace(Refusal::EdgeRunsOn, file!(), line!());
    let mut found: Vec<Vec3> = Vec::new();
    for k in 0..2 {
        let Some(x) = knot.cross[k] else { continue };
        let curve = b.edge_curve(x).ok_or(Refusal::EdgeKind)?;
        let centre = |z: f64| -> Result<Vec3, Refusal> {
            let q = (curve.at)(z).0;
            let (_, n) = a.on[k].level(q).ok_or_else(lost)?;
            Ok(add3(q, scale3(n, a.d())))
        };
        let off = |z: f64| -> Result<f64, Refusal> { Ok(a.on[1 - k].level(centre(z)?).ok_or_else(lost)?.0 - a.d()) };
        let mut places: Vec<f64> = curve.cuts.windows(2).flat_map(|w| (0..int!(samples.along.fillet_crosses_face)).map(move |i| w[0] + (w[1] - w[0]) * f64::from(i) / 32.0)).collect();
        places.extend(curve.cuts.last());
        if b.edge_ends(x, false).0 != knot.v {
            places.reverse();
        }
        let first = off(places[0])?;
        let mut before = places[0];
        let mut hit = None;
        for z in places.into_iter().skip(1) {
            if off(z)? * first <= 0.0 {
                hit = Some(root(&off, before, z)?);
                break;
            }
            before = z;
        }
        found.push(centre(hit.ok_or_else(|| trace(Refusal::NeighbourTooShort, file!(), line!()))?)?);
    }
    let c = match found[..] {
        [] => a.blow_up(b.pos(knot.v), t).ok_or_else(|| trace(Refusal::RadiusTooLarge, file!(), line!()))?.c,
        [c] => c,
        // both faces change: only where the ball meets both edges at once
        [c, d, ..] if len3(sub3(c, d)) < num!(length.same_point.fillet) => c,
        _ => return Err(trace(Refusal::EdgeEndCrowded, file!(), line!())),
    };
    let cut = a.cut(c, t).ok_or_else(|| trace(Refusal::RadiusTooLarge, file!(), line!()))?;
    a.sound(&cut)?;
    Ok(cut)
}

/// how a link ends: in a face, or in the joint with the next link
enum Goal<'e, 'a> {
    Out(&'e End<'a>),
    Joint(Ball),
}

/// rounds a chain with one ball. `at`: the body in `out` as it is now, a copy that stays. An error names the edge of the chain that it was found at
pub(crate) fn round_chain(look: Look, out: &mut Filleted, at: &Around, chain: &Chain, r: f64, tolerance: f64) -> Result<Vec<FilletFit>, (Refusal, EdgeId)> {
    crate::fillet_chain::loosely(look, out, at, chain.links[0].e, |out| round_chain_once(look, out, at, chain, r, tolerance))
}

fn round_chain_once(look: Look, out: &mut Filleted, at: &Around, chain: &Chain, r: f64, tolerance: f64) -> Result<Vec<FilletFit>, (Refusal, EdgeId)> {
    let tol = tolerance.min(num!(relative.factor_on_tolerance.fillet_round_chain_once) * r);
    let old = at.body;
    let n = chain.links.len();
    let mut pairs = Vec::new();
    for l in &chain.links {
        let no = |x: Refusal| (x, l.e);
        if l.faces[0] == l.faces[1] {
            // the seam of a closed face
            return Err(no(Refusal::EdgeSmooth));
        }
        let on = l.faces.map(|i| at.carrier(i));
        let [Some(on0), Some(on1)] = on else { return Err(no(Refusal::EdgeKind)) };
        let on = [on0, on1];
        let convex = outer_edge(old, l.e, l.back, &on).map_err(no)?;
        pairs.push(Pair { on, r, convex });
    }
    if let Some(i) = (1..n).find(|&i| pairs[i].convex != pairs[0].convex) {
        return Err((Refusal::EdgeTurns, chain.links[i].e));
    }
    if !chain.closed && chain.vertex(old, 0) == chain.vertex(old, n) {
        // a smooth chain that comes back to its start in a corner (a drop): its two ends would both change that corner.
        return Err((trace(Refusal::EdgesShareVertex, file!(), line!()), chain.links[0].e));
    }
    let ends = if chain.closed {
        None
    } else {
        let end = |i: usize, k: usize| end_at(at, chain.links[i].e, chain.vertex(old, k), chain.links[i].faces, &pairs[i].on).map_err(|x| (x, chain.links[i].e));
        Some([end(0, 0)?, end(n - 1, n)?])
    };
    // the balls in the joints (a closed edge alone: where the seams of its faces end)
    let mut balls = Vec::new();
    for (i, k) in chain.knots.iter().enumerate() {
        let l = &chain.links[i];
        let own = leaves(old, l.e, k.v).ok_or((Refusal::EdgeKind, l.e))?;
        let t = if n == 1 { place(old, l.e, l.back, true).map_err(|x| (x, l.e))?.1 } else { scale3(own, -1.0) };
        balls.push(joint(old, k, &pairs[i], &pairs[(i + 1) % n], t).map_err(|x| (x, l.e))?);
    }
    let mut segs = Vec::new();
    for (i, pair) in pairs.into_iter().enumerate() {
        let l = chain.links[i];
        let goals = match &ends {
            _ if chain.closed && n == 1 => None,
            Some(e) => Some([if i == 0 { Goal::Out(&e[0]) } else { Goal::Joint(balls[i - 1][1]) }, if i == n - 1 { Goal::Out(&e[1]) } else { Goal::Joint(balls[i][0]) }]),
            None => Some([Goal::Joint(balls[(i + n - 1) % n][1]), Goal::Joint(balls[i][0])]),
        };
        let (path, stops) = follow(at, chain, i, pair, goals, balls.first().map(|x| &x[0])).map_err(|x| (x, l.e))?;
        segs.push(Seg { link: l, path, stops });
    }
    lay(look, out, at, chain, segs, ends, r, tol)
}

// the path of the ball along one link, from goal to goal (None: round, back to its start)
fn follow<'a>(at: &Around<'a>, chain: &Chain, i: usize, pair: Pair<'a>, goals: Option<[Goal<'_, 'a>; 2]>, ball: Option<&Ball>) -> Result<(Path<'a>, Option<[Stop<'a>; 2]>), Refusal> {
    let b = at.body;
    let mut time = std::time::Instant::now();
    let l = chain.links[i];
    let r = pair.r;
    let (p, t, long) = place(b, l.e, l.back, goals.is_none())?;
    let large = || trace(Refusal::RadiusTooLarge, file!(), line!());
    let mut most = pair.stride(long);
    let Some(goals) = goals else {
        let start = match ball {
            Some(q) if chain.knots[0].cross != [None; 2] => pair.cut(q.c, q.t),
            _ => pair.blow_up(p, t),
        };
        let path = pair.path_from(&start.ok_or_else(large)?, long, most, true, &|_, _, _| Ok(false))?;
        clock(&mut time, "path");
        follows(b, l.e, &path, None, long, [false; 2])?;
        return Ok((path, None));
    };
    // through a round wall in steps smaller than it is
    let mut reach = [f64::INFINITY; 2];
    for (g, reach) in goals.iter().zip(&mut reach) {
        if let Goal::Out(End { wall: Wall::Round { on, .. }, v, .. }) = g {
            let k = on.bend(b.pos(*v)).iter().fold(0.0f64, |m, k| m.max(k.abs())).max(num!(guard.division.mesh_bend));
            most = most.min(num!(march.step.fillet_follow_6) / k).max(long / num!(march.step.fillet_follow_12));
            *reach = 4.0 * r + 2.0 / k;
        }
    }
    let start = pair.blow_up(p, t).ok_or_else(large)?;
    for (k, g) in goals.iter().enumerate() {
        if let Goal::Joint(q) = g {
            // the link must be longer than what its neighbours take of it
            if dot3(sub3(q.c, start.c), q.t) * if k == 0 { -1.0 } else { 1.0 } <= 0.0 {
                return Err(large());
            }
        }
    }
    // An end in a face: where the whole section is behind it; that is asked from the place on where the edge
    // point itself goes through the face, at the vertex. An end in a joint: where the ball goes over it
    let walk = RefCell::new((true, p, false));
    let past = |pair: &Pair, c: &Cut, forward: bool| -> Result<bool, Refusal> {
        let end = match &goals[usize::from(forward)] {
            Goal::Joint(q) => {
                let ahead = dot3(sub3(c.c, q.c), q.t) * if forward { 1.0 } else { -1.0 };
                return Ok(ahead >= 0.0 && len3(sub3(c.c, q.c)) < num!(march.step.fillet_follow_10) * most);
            }
            Goal::Out(end) => end,
        };
        let at = pair.corner(c).ok_or_else(|| trace(Refusal::FilletPath, file!(), line!()))?;
        let mut w = walk.borrow_mut();
        if w.0 != forward {
            *w = (forward, p, false);
        }
        let v = b.pos(end.v);
        let (off, n) = end.wall.level(at)?;
        if !w.2 {
            let near = len3(sub3(at, v)) <= num!(march.step.fillet_follow_9) * len3(sub3(at, w.1)) + num!(march.step.fillet_follow_4) * r;
            (w.1, w.2) = (at, near && off >= 0.0);
            if !w.2 {
                return Ok(false);
            }
        }
        let sign = if forward { 1.0 } else { -1.0 };
        if len3(sub3(at, v)) > reach[usize::from(forward)] {
            // (the wall is too small for the fillet to end in it)
            return Err(trace(Refusal::EdgeEndCurved, file!(), line!()));
        }
        if sign * dot3(c.t, n) < num!(angle.limit.fillet_min_end) {
            return Err(trace(Refusal::EdgeEndSlanted, file!(), line!()));
        }
        let sec = Section::of_corner(c, at, r)?;
        for q in sec.outline(pair, fine(&end.wall))? {
            if end.wall.off(q)? <= num!(length.lies_on.chamfer) * r {
                return Ok(false);
            }
        }
        Ok(true)
    };
    let mut path = pair.path_from(&start, long, most, false, &past)?;
    let joints = [0, 1].map(|k| matches!(goals[k], Goal::Joint(_)));
    // first the joints, exactly
    for (k, g) in goals.iter().enumerate() {
        if let Goal::Joint(q) = g {
            let cut = path.pair.cut(q.c, q.t).ok_or_else(large)?;
            path.cut_off(&cut, k == 1)?;
        }
    }
    clock(&mut time, "path");
    let mut stops = Vec::new();
    for (k, g) in goals.iter().enumerate() {
        stops.push(match g {
            Goal::Joint(q) => Stop { wall: Wall::Flat { o: q.c, n: scale3(q.t, if k == 0 { -1.0 } else { 1.0 }) }, clear: if k == 0 { 0.0 } else { path.length() }, square: true, lean: lean(at, chain, i, &path, k == 1, q)? },
            Goal::Out(end) => stop(&path, end, k == 1)?,
        });
    }
    let stops: [Stop; 2] = stops.try_into().map_err(|_| Refusal::BrokenModel)?;
    if stops[1].clear - stops[0].clear < num!(length.margin.fillet_follow) * r {
        return Err(large());
    }
    follows(b, l.e, &path, Some(&stops), long, joints)?;
    clock(&mut time, "follows");
    Ok((path, Some(stops)))
}

// a joint in which the edge between the two faces of one side does not lie in the section: the stretch of the path
// before the joint whose sections go over that edge. None: it lies in it, or on the other side of the joint
fn lean<'a>(at: &Around<'a>, chain: &Chain, i: usize, path: &Path, last: bool, ball: &Ball) -> Result<Option<Lean<'a>>, Refusal> {
    let b = at.body;
    let n = chain.links.len();
    let knot = &chain.knots[if last { i } else { (i + n - 1) % n }];
    let next = &chain.links[if last { (i + 1) % n } else { (i + n - 1) % n }];
    let sign = if last { 1.0 } else { -1.0 };
    let v = b.pos(knot.v);
    // how far the old corner is before the joint
    if sign * dot3(sub3(v, ball.c), ball.t) >= -num!(length.margin.fillet_lean) * path.pair.r {
        return Ok(None);
    }
    let lost = || trace(Refusal::EdgeRunsOn, file!(), line!());
    let side = match knot.cross {
        [Some(_), None] => 0,
        [None, Some(_)] => 1,
        // (nothing leans where both faces go on; where both change it is left to the proof)
        _ => return Ok(None),
    };
    let x = knot.cross[side].ok_or_else(lost)?;
    let l = path.length();
    let off = |s: f64| -> Result<f64, Refusal> { let c = path.at(s)?; Ok(dot3(sub3(v, c.c), c.t)) };
    let (end, step) = if last { (l, -num!(march.step.fillet_lean) * path.pair.r) } else { (0.0, num!(march.step.fillet_lean) * path.pair.r) };
    let mut s = end;
    loop {
        let next = (s + step).clamp(0.0, l);
        if next == s {
            // the corner lies before the whole link
            return Err(lost());
        }
        if off(next)? * off(end)? <= 0.0 {
            s = root(&off, s, next)?;
            break;
        }
        s = next;
    }
    let edge = b.edge_curve(x).ok_or(Refusal::EdgeKind)?;
    let foot = path.at(end)?.p[side];
    let (_, _, _, t) = crate::fillet_general_lay::on_edge(b, x, knot.v, foot).ok_or_else(lost)?;
    // (on_edge gives the parameter of the spline itself, the curve runs with it or against it)
    let t = if edge.cuts[0] <= t && t <= edge.cuts[edge.cuts.len() - 1] { t } else { -t };
    let corner = if b.edge_ends(x, false).0 == knot.v { edge.cuts[0] } else { edge.cuts[edge.cuts.len() - 1] };
    let next = at.carrier(next.faces[side]).ok_or(Refusal::EdgeKind)?;
    Ok(Some(Lean { side, next, edge, span: [t, corner], from: s }))
}

// pieces of an outline that is held against a wall
fn fine(w: &Wall) -> usize {
    if matches!(w, Wall::Flat { .. }) { 4 } else { 12 }
}

// the length of the path from which on the whole section is before the wall
fn stop<'a>(path: &Path, end: &End<'a>, last: bool) -> Result<Stop<'a>, Refusal> {
    let inside = |s: f64| -> Result<bool, Refusal> {
        let sec = Section::of(path, path.at(s)?)?;
        for q in sec.outline(&path.pair, fine(&end.wall))? {
            if end.wall.off(q)? >= 0.0 {
                return Ok(false);
            }
        }
        Ok(true)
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
    for _ in 0..int!(steps.newton.fillet_stop) {
        let m = (out + clear) / 2.0;
        if inside(m)? {
            clear = m;
        } else {
            out = m;
        }
    }
    // (a little more: the outline was asked at some points only)
    let back = path.pair.r * if matches!(end.wall, Wall::Flat { .. }) { num!(param.difference_step.fillet_stop) } else { num!(param.difference_step.fillet_stop_2) };
    let clear = if last { (clear - back).max(0.0) } else { (clear + back).min(path.length()) };
    Ok(Stop { wall: end.wall.clone(), clear, square: false, lean: None })
}

// the sections of the path hold the edge all along: their corner points lie on it, and it is as long. (At a
// joint the section may lean: its corner may lie a little beyond the end of the edge.)
fn follows(b: &Body, e: EdgeId, path: &Path, stops: Option<&[Stop; 2]>, long: f64, joints: [bool; 2]) -> Result<(), Refusal> {
    // (a spline edge may have a thousand pieces)
    let c = b.edge_curve(e).ok_or(Refusal::EdgeKind)?;
    let ps = c.samples((1024 / (c.cuts.len() - 1)).clamp(2, 256));
    let bulge = |i: usize| len3(std::array::from_fn(|k| ps[i][k] - (ps[i - 1][k] + ps[i + 1][k]) / 2.0));
    let off = (1..ps.len() - 1).map(bulge).fold(0.0, f64::max);
    let pts = ps;
    let (lo, hi) = stops.map_or((0.0, path.length()), |s| (s[0].clear, s[1].clear));
    let n = path.nodes.len().clamp(int!(samples.along.fillet_crosses_face), 400);
    let (mut way, mut last) = (0.0, None);
    for i in 0..=n {
        let q = Section::of(path, path.at(lo + (hi - lo) * i as f64 / n as f64)?)?.e;
        let near = pts.windows(2).map(|w| crate::boolean_pool::seg_dist(q, w[0], w[1]).0).fold(f64::INFINITY, f64::min);
        if joints != [false; 2] && [pts[0], pts[pts.len() - 1]].iter().any(|e| len3(sub3(q, *e)) < near + num!(length.same_point.model) * (1.0 + near)) {
            last = None;
            continue;
        }
        if near > num!(march.reach.fillet_follows_2) * off + num!(march.reach.fillet_follows) + num!(march.reach.fillet_follows) * path.pair.r {
            return Err(trace(Refusal::FilletPath, file!(), line!()));
        }
        way += last.map_or(0.0, |l| len3(sub3(q, l)));
        last = Some(q);
    }
    if way > num!(relative.result_check.fillet_follows_2) * long || (path.closed && way < num!(relative.result_check.fillet_follows) * long) {
        return Err(trace(Refusal::FilletPath, file!(), line!()));
    }
    Ok(())
}

/// for the chamfers (chamfer_edges.rs): what an edge runs into and which way it bends are the same questions there
pub(crate) mod shared {
    use super::*;
    pub(crate) fn end_at<'a>(at: &Around<'a>, e: EdgeId, v: VertexId, f: [FaceId; 2], on: &[Carrier; 2]) -> Result<End<'a>, Refusal> {
        super::end_at(at, e, v, f, on)
    }
    pub(crate) fn outer_edge(b: &Body, e: EdgeId, back: bool, on: &[Carrier; 2]) -> Result<bool, Refusal> {
        super::outer_edge(b, e, back, on)
    }
}
