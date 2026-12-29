// chamfers on edges (docs/spec-fillets.md, stage 5; docs/research-fillet-general.md, 12). From every place of
// the edge a leg is measured off ALONG each of its two faces, square to the edge; the ends of the legs run
// along two border curves, and the chamfer face is what the straight line between them sweeps: a plane at a
// straight edge between flat faces, a cone (or a plane, a cylinder) at a circle between faces of revolution about
// its axis, else a ruled spline surface within the tolerance.
//
// Built on the machinery of the general fillet: the same chains (fillet_chain.rs), ends (End, Wall), rule for ids,
// look at the room (`free`, `apart`) and proofs. Different is the path: a fillet follows the centre of its ball, a
// chamfer the edge itself, where both faces have the distance 0 (`Rim`).
//
// The file: 1 what is asked for, 2 the rim and its sections, 3 the ends of a link, 4 the form of the face, 5 the volume
// and the skin of the room, 6 laying it into the body, 7 the proof, 8 the entry points.

use crate::boolean_pool::{add3, len3, scale3, seg_dist, unit3};
use crate::drill::seg_tri_dist;
use crate::clear::part_closes;
use crate::fillet::{bulk, FilletWarning, Filleted, Look};
use crate::fillet_all::FilletRefusal;
use crate::fillet_chain::{loosely, Around, Chain, Knot, Link, Slack};
use crate::fillet_clear::{chain as points_of, edges_clear, Fine, Room};
use crate::fillet_general::shared::{end_at, outer_edge};
use crate::fillet_general::{clock, FilletFit};
use crate::fillet_general_fit::{curve, interpolate, sites};
use crate::fillet_general_lay::shared::{beside, fitted_end, gap_in, gap_to, insert_use, moved, turned};
use crate::fillet_general_lay::{faces_of, on_edge, End};
use crate::fillet_general_path::shared::{angle, arc_over_chord, guess};
use crate::fillet_general_path::{Node, Pair, Path};
use crate::fillet_general_room::{apart, free, free_near, root, Skin, Wall};
use crate::geom::{cross3, dot3, sub3};
use crate::model::*;
use crate::refusal::{trace, Refusal};
use crate::spline::{gauss, SplineCurve};
use crate::spline_surface::{Patch, SplineSurface};
use std::collections::{HashMap, HashSet};
use std::f64::consts::PI;
use crate::space;

// ---------------------------------------------------------------- 1 what is asked for

/// how large a chamfer is. The FIRST face of an edge is `edge_faces_any(body, edge)?.faces[0]`, the face that walks the
/// edge forward. In a chain the first edge NAMED tells which side is the first one; the others follow it on that side
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ChamferSize {
    /// the same distance (mm) from the edge along both faces
    Equal(f64),
    /// a distance along the first face, another along the second one
    Two(f64, f64),
    /// a distance along the first face, and the angle (radians) between that face and the chamfer, inside the triangle that is
    /// cut off (at a square corner pi / 4 is the same as Equal)
    Angle(f64, f64),
}

/// what a chamfer made
#[derive(Clone, Debug, PartialEq)]
pub struct ChamferMade {
    /// the body, the chamfer faces and the warnings, as for a fillet. `faces[i]` is the chamfer of `edges[i]`
    pub chamfered: Filleted,
    /// the edges that were chamfered: first those given, in the order given, then those that were taken with
    /// them because a chain can only be chamfered as a whole
    pub edges: Vec<EdgeId>,
    /// what was measured on the chamfer of `edges[i]`: `error` and `pieces` are 0 for a plane, a cone or a cylinder (a
    /// spline face else); `kink` is always 0 (a chamfer has corners at its borders)
    pub fits: Vec<FilletFit>,
}

/// one leg of the section: its length along the face, or the angle at the end of the other leg
#[derive(Clone, Copy, Debug)]
enum Leg {
    Long(f64),
    Lean(f64),
}

impl ChamferSize {
    fn legs(&self) -> [Leg; 2] {
        match *self {
            ChamferSize::Equal(a) => [Leg::Long(a), Leg::Long(a)],
            ChamferSize::Two(a, b) => [Leg::Long(a), Leg::Long(b)],
            ChamferSize::Angle(a, w) => [Leg::Long(a), Leg::Lean(w)],
        }
    }

    fn fault(&self) -> Option<Refusal> {
        let (a, b) = match *self {
            ChamferSize::Equal(a) => (a, a),
            ChamferSize::Two(a, b) | ChamferSize::Angle(a, b) => (a, b),
        };
        if !a.is_finite() || !b.is_finite() {
            return Some(Refusal::NotFinite);
        }
        match self {
            _ if a < num!(length.smallest_size.fillet_gap) || b <= 0.0 => Some(Refusal::NotPositive),
            ChamferSize::Two(..) if b < num!(length.smallest_size.fillet_gap) => Some(Refusal::NotPositive),
            ChamferSize::Angle(..) if !((PI / num!(angle.limit.chamfer_min_lean))..=PI - (PI / num!(angle.limit.chamfer_min_lean))).contains(&b) => Some(Refusal::EdgeAngle),
            _ => None,
        }
    }
}

/// smallest angle (radians) of the triangle that is cut off, at the ends of its legs (half a degree)
#[allow(dead_code)] const MIN_LEAN: f64 = PI / crate::numbers::DEFAULT.angle.limit.chamfer_min_lean;
/// a direction or a normal may turn by this much (radians) from one node of the rim to the next
#[allow(dead_code)] const TURN: f64 = crate::numbers::DEFAULT.angle.limit.chamfer_turn;
/// sine of the smallest angle between the edge and its end face (3 degrees)
#[allow(dead_code)] const MIN_END: f64 = crate::numbers::DEFAULT.angle.limit.chamfer_min_end;
/// steps along a round face to the end of a leg
#[allow(dead_code)] const STRIDES: f64 = crate::numbers::DEFAULT.samples.along.chamfer_strides;
/// most pieces of a spline face along the edge
#[allow(dead_code)] const MOST: usize = crate::numbers::DEFAULT.samples.along.chamfer_most as usize;

macro_rules! no {
    ($kind:ident) => {
        trace(Refusal::$kind, file!(), line!())
    };
}

type Failed = (Refusal, EdgeId);

// ---------------------------------------------------------------- 2 the rim and its sections

/// a place of the edge: the point on both faces, the direction (as the first face walks it), both normals
#[derive(Clone, Copy, Debug)]
struct Place {
    e: Vec3,
    t: Vec3,
    n: [Vec3; 2],
}

impl Place {
    /// in the plane through x square to t
    fn near(pair: &Pair, x: Vec3, t: Vec3) -> Option<Place> {
        let (e, n) = pair.meet(x, t, 0.0)?;
        let own = scale3(unit3(cross3(n[0], n[1]))?, if pair.convex { 1.0 } else { -1.0 });
        (dot3(own, t) > 0.0).then_some(Place { e, t: own, n })
    }

    fn turn(&self, o: &Place) -> f64 {
        angle(self.t, o.t).max(angle(self.n[0], o.n[0])).max(angle(self.n[1], o.n[1]))
    }
}

/// a section square to the edge: from the edge point a leg along each face, and the chamfer between their ends
#[derive(Clone, Copy, Debug)]
struct Section {
    at: Place,
    /// the ends of the legs, the directions of the faces there (on from the edge), the lengths of the legs
    p: [Vec3; 2],
    tau: [Vec3; 2],
    long: [f64; 2],
}

impl Section {
    fn shifted(&self, by: f64) -> Section {
        let v = scale3(self.at.t, by);
        Section { at: Place { e: add3(self.at.e, v), ..self.at }, p: self.p.map(|p| add3(p, v)), ..*self }
    }

    fn on(&self, x: f64) -> Vec3 {
        space::mix(self.p[0], self.p[1], x)
    }

    /// unit, square to the chamfer in the section, towards the old edge
    fn up(&self) -> Option<Vec3> {
        let c = unit3(sub3(self.p[1], self.p[0]))?;
        let v = sub3(self.at.e, self.p[0]);
        unit3(sub3(v, scale3(c, dot3(v, c))))
    }
}

// the direction in which face k leaves the edge, in the plane square to t
fn into(k: usize, n: Vec3, t: Vec3) -> Option<Vec3> {
    unit3(if k == 0 { cross3(n, t) } else { cross3(t, n) })
}

/// the edge as a path on both faces, also a little beyond its ends, with the chamfer's sections on it
struct Rim<'a> {
    /// `pair.r` is only a size here: the path keeps the distance 0 from both faces
    path: Path<'a>,
    legs: [Leg; 2],
    /// is the face a plane
    flat: [bool; 2],
    /// the longer leg
    size: f64,
    /// all sections are the first one (at the length 0) moved along
    same: Option<Section>,
}

impl Rim<'_> {
    fn length(&self) -> f64 {
        self.path.length()
    }

    /// points of face k in the section, at rising lengths `xs` from the edge measured along the face, and the directions there
    fn along(&self, at: &Place, k: usize, xs: &[f64]) -> Result<Vec<(Vec3, Vec3)>, Refusal> {
        let lost = || no!(FilletFolds);
        let mut tau = into(k, at.n[k], at.t).ok_or_else(lost)?;
        if self.flat[k] {
            return Ok(xs.iter().map(|x| (add3(at.e, scale3(tau, *x)), tau)).collect());
        }
        let on = &self.path.pair.on[k];
        let size = 1.0 + at.e.iter().fold(0.0f64, |m, x| m.max(x.abs()));
        let (mut q, mut done) = (at.e, 0.0);
        let mut out = Vec::with_capacity(xs.len());
        for x in xs {
            let n = ((x - done) * num!(samples.along.chamfer_strides) / self.size - num!(relative.factor_on_tolerance.chamfer_along)).ceil().max(num!(relative.factor_on_tolerance.chamfer_along_2));
            let h = (x - done) / n;
            for _ in 0..n as usize {
                // the place on the face whose arc from q (as a piece of a circle) has the length h
                let mut y = add3(q, scale3(tau, h));
                let (mut own, mut last) = (tau, f64::INFINITY);
                for i in 0..int!(steps.newton.chamfer_along) {
                    let (l, m) = on.level(y).ok_or_else(lost)?;
                    let flat = sub3(m, scale3(at.t, dot3(m, at.t)));
                    let w = dot3(flat, flat);
                    if w < num!(length.lies_on.model_turn_round_2) {
                        // the face turns along the edge there
                        return Err(lost());
                    }
                    own = into(k, m, at.t).ok_or_else(lost)?;
                    y = sub3(y, scale3(flat, l / w));
                    let c = sub3(y, q);
                    let more = h - len3(c) * arc_over_chord(angle(tau, own)) * dot3(c, tau).signum();
                    y = add3(y, scale3(own, more));
                    y = sub3(y, scale3(at.t, dot3(sub3(y, at.e), at.t)));
                    let off = l.abs().max(more.abs());
                    if off <= num!(iterate.residual.chamfer_along) * size || (i > int!(relative.factor_on_tolerance.chamfer_along_3) && off <= num!(iterate.residual.chamfer) * size && off > 0.5 * last) {
                        last = off;
                        break;
                    }
                    last = off;
                }
                if !(last <= num!(iterate.residual.chamfer) * size) || angle(tau, own) > num!(angle.limit.chamfer_along) {
                    return Err(lost());
                }
                (q, tau) = (y, own);
            }
            done = *x;
            out.push((q, tau));
        }
        Ok(out)
    }

    fn section(&self, at: Place) -> Result<Section, Refusal> {
        let mut out = Section { at, p: [at.e; 2], tau: [[0.0; 3]; 2], long: [0.0; 2] };
        let mut leaning = None;
        for k in 0..2 {
            match self.legs[k] {
                Leg::Long(x) => {
                    out.long[k] = x;
                    (out.p[k], out.tau[k]) = self.along(&at, k, &[x])?[0];
                }
                Leg::Lean(w) => leaning = Some((k, w)),
            }
        }
        let Some((k, w)) = leaning else { return Ok(out) };
        // the side of the triangle opposite the angle w; on round faces put right by the line that leaves the known end
        let (j, lost) = (1 - k, || no!(FilletFolds));
        let (dj, dk) = (into(j, at.n[j], at.t).ok_or_else(lost)?, into(k, at.n[k], at.t).ok_or_else(lost)?);
        let phi = angle(dj, dk);
        if phi + w > PI - (PI / num!(angle.limit.chamfer_min_lean)) {
            // the chamfer never comes to the other face
            return Err(no!(EdgeAngle));
        }
        let mut x = out.long[j] * w.sin() / (phi + w).sin();
        if !(self.flat[0] && self.flat[1]) {
            let tj = out.tau[j];
            let side = unit3(sub3(dk, scale3(tj, dot3(dk, tj)))).ok_or_else(lost)?;
            let ray: Vec3 = std::array::from_fn(|i| w.sin() * side[i] - w.cos() * tj[i]);
            let square = cross3(at.t, ray);
            let off = |x: f64| -> Result<f64, Refusal> { Ok(dot3(sub3(self.along(&at, k, &[x])?[0].0, out.p[j]), square)) };
            let mut a = 0.99 * x;
            let (mut fa, mut fx) = (off(a)?, off(x)?);
            for _ in 0..int!(steps.newton.chamfer_section) {
                if fx.abs() < num!(iterate.residual.fillet) * (1.0 + self.size) || fx == fa {
                    break;
                }
                let next = (x - fx * (x - a) / (fx - fa)).clamp(0.2 * x, 5.0 * x);
                (a, fa) = (x, fx);
                x = next;
                fx = off(x)?;
            }
            if fx.abs() > num!(iterate.residual.boolean) * (1.0 + self.size) {
                return Err(lost());
            }
        }
        out.long[k] = x;
        (out.p[k], out.tau[k]) = self.along(&at, k, &[x])?[0];
        Ok(out)
    }

    fn place(&self, s: f64) -> Result<Place, Refusal> {
        if let Some(x) = &self.same {
            return Ok(x.shifted(s).at);
        }
        let (c, t) = guess(&self.path, s);
        Place::near(&self.path.pair, c, t).ok_or_else(|| no!(FilletPath))
    }

    /// the section at the length s of the rim
    fn at(&self, s: f64) -> Result<Section, Refusal> {
        match &self.same {
            Some(x) => Ok(x.shifted(s)),
            None => self.section(self.place(s)?),
        }
    }

    /// how the direction of the edge changes with its true length at s, and how fast that length runs with s
    fn curl(&self, s: f64) -> Result<(Vec3, f64), Refusal> {
        if self.same.is_some() {
            return Ok(([0.0; 3], 1.0));
        }
        let l = self.length();
        let h = (num!(param.difference_step.chamfer_curl_2) * self.size).min(num!(param.difference_step.chamfer_curl) * l);
        let s = if self.path.closed { s } else { s.clamp(2.0 * h, l - 2.0 * h) };
        let m = self.place(s)?;
        let q: Vec<Place> = [-2.0, -1.0, 1.0, 2.0].iter().map(|k| self.place(s + k * h)).collect::<Result<_, _>>()?;
        let slope = |f: &dyn Fn(&Place) -> f64| (f(&q[0]) - 8.0 * f(&q[1]) + 8.0 * f(&q[2]) - f(&q[3])) / (12.0 * h);
        let speed = slope(&|x| dot3(sub3(x.e, m.e), m.t));
        Ok((std::array::from_fn(|i| slope(&|x| x.t[i] - m.t[i]) / speed), speed))
    }

    /// are the sections all alike, moved along a straight line: to within `far` (mm) between a and z. Then the largest
    /// distance found
    fn straight(&self, a: f64, z: f64, far: f64) -> Result<Option<(Section, f64)>, Refusal> {
        let first = self.at(0.0)?;
        let mut off = 0.0f64;
        for k in 0..=int!(samples.along.chamfer_straight) {
            let s = a + (z - a) * f64::from(k) / int!(samples.along.chamfer_straight, usize) as f64;
            let x = self.at(s)?;
            let by = dot3(sub3(x.at.e, first.at.e), first.at.t);
            let same = first.shifted(by);
            off = off.max((by - s).abs()).max((0..2).map(|k| len3(sub3(same.p[k], x.p[k]))).fold(len3(sub3(same.at.e, x.at.e)), f64::max));
            if off > far {
                return Ok(None);
            }
        }
        Ok(Some((first, off)))
    }
}

/// follows the edge of a link from its first vertex to its last one, by the curve of the edge itself: nodes on both faces, near
/// enough to each other. An open edge ends exactly in the planes square to it through its two vertices
fn walk<'a>(b: &Body, l: &Link, pair: Pair<'a>, size: f64) -> Result<Path<'a>, Refusal> {
    let c = b.edge_curve(l.e).ok_or_else(|| no!(EdgeKind))?;
    let place = |z: f64| -> Result<Place, Refusal> {
        let (p, t) = (c.at)(z);
        let t = unit3(if l.back { scale3(t, -1.0) } else { t }).ok_or_else(|| no!(EdgeKind))?;
        let x = Place::near(&pair, p, t).ok_or_else(|| no!(FilletPath))?;
        if len3(sub3(x.e, p)) > num!(march.reach.chamfer_walk) * (1.0 + size) {
            // the edge does not lie on its faces
            return Err(no!(EdgeLoose));
        }
        Ok(x)
    };
    let mut cuts = c.cuts.clone();
    if l.back {
        cuts.reverse();
    }
    let rough: f64 = c.samples(32).windows(2).map(|w| len3(sub3(w[1], w[0]))).sum();
    let most = pair.stride(rough);
    let parts = (16 / (cuts.len() - 1)).max(1);
    let mut all = vec![(cuts[0], place(cuts[0])?)];
    for w in cuts.windows(2) {
        for i in 1..=parts {
            let z = w[0] + (w[1] - w[0]) * i as f64 / parts as f64;
            // halved until neighbours are near enough
            let mut wait = vec![(z, place(z)?)];
            while let Some(&(z1, y)) = wait.last() {
                let (z0, x) = all[all.len() - 1];
                if x.turn(&y) <= num!(angle.limit.chamfer_turn) && len3(sub3(y.e, x.e)) <= num!(relative.result_check.chamfer_walk) * most {
                    all.push((z1, y));
                    wait.pop();
                } else {
                    let m = (z0 + z1) / 2.0;
                    if wait.len() > int!(limit.most.chamfer_walk) || all.len() > int!(limit.most.chamfer_walk_2) {
                        return Err(no!(FilletPath));
                    }
                    wait.push((m, place(m)?));
                }
            }
        }
    }
    // (a spline edge may have a thousand pieces: only as many nodes as are needed)
    let mut kept = vec![all[0].1];
    for i in 1..all.len() {
        let last = kept[kept.len() - 1];
        let far = |x: &Place| last.turn(x) > num!(angle.limit.chamfer_turn) || len3(sub3(x.e, last.e)) > num!(relative.result_check.chamfer_walk) * most;
        if i + 1 == all.len() || far(&all[i + 1].1) {
            kept.push(all[i].1);
        }
    }
    let closed = b.edge_ends(l.e, false).0 == b.edge_ends(l.e, false).1;
    if closed {
        let n = kept.len();
        kept[n - 1] = kept[0];
    }
    Ok(Path { nodes: nodes(&kept), pair, closed })
}

fn nodes(p: &[Place]) -> Vec<Node> {
    let mut out: Vec<Node> = Vec::with_capacity(p.len());
    for x in p {
        let s = out.last().map_or(0.0, |a| a.s + len3(sub3(x.e, a.c)) * arc_over_chord(angle(a.t, x.t)));
        out.push(Node { s, c: x.e, t: x.t });
    }
    out
}

// ---------------------------------------------------------------- 3 the ends of a link

/// an end of the piece of the rim that is worked on
struct Tip<'e, 'a> {
    /// the wall it runs through; None: the section at `rim` itself, where the chamfer goes on in the next link
    end: Option<&'e End<'a>>,
    /// the length of the rim there: with a wall the first place where the whole section is beyond it
    rim: f64,
    /// from here on the whole section is before the wall
    clear: f64,
}

// goes on over an end of the rim, step by step until `done`
fn beyond(rim: &mut Rim, last: bool, most: f64, done: &dyn Fn(&Rim, &Place) -> Result<bool, Refusal>) -> Result<(), Refusal> {
    let sign = if last { 1.0 } else { -1.0 };
    let node = |p: &Path| if last { p.nodes[p.nodes.len() - 1] } else { p.nodes[0] };
    let first = node(&rim.path);
    let mut at = Place::near(&rim.path.pair, first.c, first.t).ok_or_else(|| no!(FilletPath))?;
    let mut h = most;
    for _ in 0..int!(steps.retries.chamfer_beyond) {
        let next = Place::near(&rim.path.pair, add3(at.e, scale3(at.t, sign * h)), at.t).filter(|x| x.turn(&at) <= num!(angle.limit.chamfer_turn) && len3(sub3(x.e, at.e)) < 1.5 * h);
        let Some(x) = next else {
            h /= 2.0;
            if h < num!(march.step.chamfer_beyond) * rim.size {
                return Err(no!(FilletPath));
            }
            continue;
        };
        let step = len3(sub3(x.e, at.e)) * arc_over_chord(angle(x.t, at.t));
        let n = &mut rim.path.nodes;
        if last {
            n.push(Node { s: n[n.len() - 1].s + step, c: x.e, t: x.t });
        } else {
            n.iter_mut().for_each(|a| a.s += step);
            n.insert(0, Node { s: 0.0, c: x.e, t: x.t });
        }
        at = x;
        if done(rim, &x)? {
            return Ok(());
        }
        h = (1.5 * h).min(most);
    }
    Err(no!(FilletPath))
}

// goes on until the whole section is behind the wall
fn through(rim: &mut Rim, b: &Body, end: &End, last: bool) -> Result<(), Refusal> {
    let sign = if last { 1.0 } else { -1.0 };
    let v = b.pos(end.v);
    let reach = match &end.wall {
        Wall::Flat { .. } => 60.0 * rim.size,
        Wall::Round { on, .. } => 1.0 / on.bend(v).iter().fold(0.0f64, |m, k| m.max(k.abs())).max(num!(guard.division.mesh_bend)),
    };
    let round = matches!(end.wall, Wall::Round { .. });
    let most = if round { (num!(march.step.chamfer_through) * rim.size).min(num!(march.step.chamfer_through) * reach) } else { 0.5 * rim.size };
    beyond(rim, last, most, &|rim, x| {
        if len3(sub3(x.e, v)) > num!(march.reach.chamfer_through) * rim.size + 2.0 * reach {
            // the wall is too small for the chamfer to end in it
            return Err(if round { no!(EdgeEndCurved) } else { no!(EdgeEndSlanted) });
        }
        let (_, n) = end.wall.level(x.e)?;
        if sign * dot3(x.t, n) < num!(angle.limit.chamfer_min_end) {
            return Err(no!(EdgeEndSlanted));
        }
        let sec = rim.section(*x)?;
        for q in rim.outline(&sec, 4, fine(&end.wall))? {
            if end.wall.off(q)? <= num!(length.lies_on.chamfer) * rim.size {
                return Ok(false);
            }
        }
        Ok(true)
    })
}

// pieces of the chamfer's line when it is held against a wall
fn fine(w: &Wall) -> usize {
    if matches!(w, Wall::Flat { .. }) { 1 } else { 12 }
}

// the place from which on the whole section is before the wall
fn stop<'e, 'a>(rim: &Rim, end: &'e End<'a>, last: bool) -> Result<Tip<'e, 'a>, Refusal> {
    let inside = |s: f64| -> Result<bool, Refusal> {
        for q in rim.outline(&rim.at(s)?, 6, fine(&end.wall))? {
            if end.wall.off(q)? >= 0.0 {
                return Ok(false);
            }
        }
        Ok(true)
    };
    let l = rim.length();
    let edge = if last { l } else { 0.0 };
    let mut places: Vec<f64> = rim.path.nodes.iter().map(|n| n.s).collect();
    if last {
        places.reverse();
    }
    let (mut out, mut clear) = (edge, None);
    for s in places {
        if inside(s)? {
            clear = Some(s);
            break;
        }
        out = s;
    }
    let mut clear = clear.ok_or_else(|| no!(RadiusTooLarge))?;
    for _ in 0..int!(steps.newton.chamfer_section) {
        let m = (out + clear) / 2.0;
        if inside(m)? {
            clear = m;
        } else {
            out = m;
        }
    }
    // (a little more: a round wall was asked at some points only)
    let back = rim.size * if fine(&end.wall) == 1 { num!(param.difference_step.chamfer_curl) } else { num!(param.difference_step.chamfer_stop) };
    let clear = if last { (clear - back).max(0.0) } else { (clear + back).min(l) };
    Ok(Tip { end: Some(end), rim: edge, clear })
}

/// how far the end p of a leg is before the edge x (above 0: x lies on along t), and how far from it at all
fn before(b: &Body, x: EdgeId, v: VertexId, p: Vec3, t: Vec3) -> Result<(f64, f64), Refusal> {
    let lost = || no!(EdgeRunsOn);
    let (off, _, _, z) = on_edge(b, x, v, p).ok_or_else(lost)?;
    let z = if let Edge::Spline { range, .. } = &b.edges[x.0 as usize] { if range[1] > range[0] { z } else { -z } } else { z };
    let q = (b.edge_curve(x).ok_or_else(lost)?.at)(z).0;
    Ok((dot3(sub3(q, p), t), off))
}

/// The joint of a link with the next one (`last`) or the one before: the section through the vertex; where the edge between
/// the two faces of one side leans, the section whose leg ends on that edge
fn joint(rim: &mut Rim, b: &Body, knot: &Knot, last: bool, slack: &Slack) -> Result<f64, Refusal> {
    let v = b.pos(knot.v);
    let edge = |rim: &Rim| if last { rim.length() } else { 0.0 };
    let sec = rim.at(edge(rim))?;
    let mut lean: Option<(usize, EdgeId, f64)> = None;
    for k in 0..2 {
        let Some(x) = knot.cross[k] else { continue };
        let (by, off) = before(b, x, knot.v, sec.p[k], sec.at.t)?;
        if on_edge(b, x, knot.v, sec.p[k]).is_some_and(|q| q.2 - q.1 < num!(length.smallest_size.fillet_gap)) {
            // the edge between the two faces is used up
            return Err(no!(NeighbourTooShort));
        }
        if slack.over(off) && by.abs() > slack.by && lean.map_or(true, |l| by.abs() > l.2.abs()) {
            lean = Some((k, x, by));
        }
    }
    let Some((k, x, by)) = lean else { return Ok(edge(rim)) };
    let room = 2.0 * by.abs() + num!(march.step.chamfer_joint) * rim.size;
    if !rim.path.closed {
        beyond(rim, last, num!(march.step.chamfer_through) * rim.size, &|_, p| Ok(len3(sub3(p.e, v)) > room))?;
    }
    // (the vertex now lies inside the rim)
    let here = if rim.path.closed { 0.0 } else if last { rim.length() - room } else { room };
    let off = |s: f64| -> Result<f64, Refusal> {
        let q = rim.at(s)?;
        Ok(before(b, x, knot.v, q.p[k], q.at.t)?.0)
    };
    let (lo, hi) = if rim.path.closed { (-room, room) } else { ((here - 2.0 * room).max(0.0), (here + 2.0 * room).min(rim.length())) };
    root(&off, lo, hi).map_err(|_| no!(EdgeRunsOn))
}

// ---------------------------------------------------------------- 4 the form of the face

/// the form of a chamfer face between the lengths a and z of its rim
enum Shape {
    Line,
    /// both borders are circles about this axis (unit; the rim runs counter-clockwise about it) through this centre:
    /// heights and radii of the borders
    Ring { center: Vec3, axis: Vec3, h: [f64; 2], r: [f64; 2] },
    Ruled(Box<Ruled>),
}

struct Ruled {
    surface: SplineSurface,
    /// the borders, parameter: the length of the rim
    touch: [SplineCurve; 2],
}

// the axes that a ring may have here: that of the edge, those of its faces
fn axes(b: &Body, l: &Link) -> Vec<(Vec3, Vec3)> {
    let mut out = Vec::new();
    if let Edge::Circle { center, axis, .. } | Edge::Arc { center, axis, .. } = &b.edges[l.e.0 as usize] {
        out.push((*center, *axis));
    }
    for f in l.faces {
        if let Surface::Cylinder { origin, axis, .. } | Surface::Cone { origin, axis, .. } | Surface::Torus { origin, axis, .. } = &b.faces[f.0 as usize].surface {
            out.push((*origin, *axis));
        }
    }
    out
}

/// the form, and how far (mm) the true face may lie off it
fn shape(b: &Body, l: &Link, rim: &mut Rim, a: f64, z: f64, tol: f64) -> Result<(Shape, f64), Refusal> {
    let exact = num!(relative.factor_on_tolerance.chamfer_shape) * tol;
    if !rim.path.closed {
        if let Some((first, off)) = rim.straight(a, z, exact)? {
            rim.same = Some(first);
            return Ok((Shape::Line, off));
        }
    }
    let cuts: Vec<Section> = (0..=int!(samples.along.chamfer_shape)).map(|k| rim.at(a + (z - a) * f64::from(k) / int!(samples.along.chamfer_shape, usize) as f64)).collect::<Result<_, _>>()?;
    for (o, axis) in axes(b, l) {
        let Some(axis) = unit3(axis) else { continue };
        let split = |p: Vec3| -> (f64, Vec3) { let v = sub3(p, o); let h = dot3(v, axis); (h, sub3(v, scale3(axis, h))) };
        let c0 = &cuts[0];
        let foot = c0.p.map(split);
        let r = foot.map(|x| len3(x.1));
        let mut off = 0.0f64;
        for c in &cuts {
            let e = split(c.at.e).1;
            let l = len3(e);
            // (the legs lie in the half plane through the axis and the edge point)
            for k in 0..2 {
                let (h, w) = split(c.p[k]);
                off = off.max((h - foot[k].0).abs()).max(len3(sub3(w, scale3(e, r[k] / l))));
            }
            off = if off.is_finite() { off } else { f64::INFINITY };
        }
        if off > exact {
            continue;
        }
        if r.iter().any(|r| *r < num!(length.smallest_size.fillet_gap)) {
            return Err(no!(RadiusTooLarge));
        }
        // the axis turned so that the rim runs counter-clockwise about it
        let turn = dot3(cross3(axis, split(c0.at.e).1), c0.at.t).signum();
        let h = foot.map(|x| turn * x.0);
        return Ok((Shape::Ring { center: o, axis: scale3(axis, turn), h, r }, off));
    }
    let (r, error) = ruled(rim, a, z, tol)?;
    Ok((Shape::Ruled(Box::new(r)), error))
}

/// the two borders as splines of degree ALONG in the length of the rim, and the ruled surface between them: at every length
/// within the tolerance of the true borders, so the straight lines between them are, too
fn ruled(rim: &Rim, a: f64, z: f64, tol: f64) -> Result<(Ruled, f64), Refusal> {
    let mut turn = 0.0;
    let mut last: Option<Section> = None;
    for s in std::iter::once(a).chain(rim.path.nodes.iter().map(|n| n.s).filter(|s| *s > a && *s < z)).chain([z]) {
        let c = rim.at(s)?;
        if let Some(l) = last {
            turn += c.at.turn(&l.at).max(angle(c.tau[0], l.tau[0])).max(angle(c.tau[1], l.tau[1]));
        }
        last = Some(c);
    }
    let n = ((turn / num!(angle.limit.chamfer_ruled)).ceil() as usize).clamp(2, int!(samples.along.chamfer_most, usize) / 2);
    let mut breaks: Vec<f64> = (0..=n).map(|k| a + (z - a) * k as f64 / n as f64).collect();
    let closed = rim.path.closed;
    loop {
        let rows: Vec<Vec<f64>> = sites(&breaks, int!(samples.along.fillet_along, usize)).iter().map(|s| rim.at(*s).map(|c| c.p.concat())).collect::<Result<_, _>>()?;
        let net = interpolate(&breaks, int!(samples.along.fillet_along, usize), &rows).ok_or_else(|| no!(FilletTolerance))?;
        let side = |k: usize| net.iter().map(|r| [r[3 * k], r[3 * k + 1], r[3 * k + 2]]).collect::<Vec<Vec3>>();
        let points = |k: usize| rows.iter().map(|r| [r[3 * k], r[3 * k + 1], r[3 * k + 2]]).collect::<Vec<Vec3>>();
        let (Some(t0), Some(t1)) = (curve(&breaks, &points(0), closed), curve(&breaks, &points(1), closed)) else { return Err(no!(FilletTolerance)) };
        let mut error = 0.0f64;
        let mut finer = vec![breaks[0]];
        for w in breaks.windows(2) {
            let mut bad = 0.0f64;
            for k in [0.1, 0.3, 0.5, 0.7, 0.9] {
                let s = w[0] + k * (w[1] - w[0]);
                let c = rim.at(s)?;
                bad = bad.max(len3(sub3(t0.point(s), c.p[0]))).max(len3(sub3(t1.point(s), c.p[1])));
            }
            error = error.max(bad);
            if bad > tol {
                let parts = if bad > num!(relative.factor_on_tolerance.chamfer_ruled) * tol { 3 } else { 2 };
                finer.extend((1..parts).map(|i| w[0] + (w[1] - w[0]) * i as f64 / parts as f64));
            }
            finer.push(w[1]);
        }
        if error <= tol {
            let surface = SplineSurface {
                degree: [1, int!(samples.along.fillet_along, usize)],
                nv: net.len(),
                points: [side(0), side(1)].concat(),
                weights: None,
                knots: [vec![0.0, 1.0], breaks.clone()],
                mults: [vec![2, 2], t0.mults.clone()],
                closed: [false, closed],
            };
            if surface.fault().is_some() {
                return Err(no!(FilletTolerance));
            }
            return Ok((Ruled { surface, touch: [t0, t1] }, error));
        }
        if finer.len() > int!(samples.along.chamfer_most, usize) {
            return Err(no!(FilletTolerance));
        }
        breaks = finer;
    }
}

/// one link with everything that is known before the body is changed
struct Piece<'e, 'a> {
    link: Link,
    rim: Rim<'a>,
    /// None: a closed edge
    tips: Option<[Tip<'e, 'a>; 2]>,
    shape: Shape,
    error: f64,
    /// where the borders end: the points, and the length of the rim there
    feet: [[(Vec3, f64); 2]; 2],
}

impl Piece<'_, '_> {
    /// the lengths between which whole sections lie in the body
    fn span(&self) -> [f64; 2] {
        self.tips.as_ref().map_or([0.0, self.rim.length()], |t| [t[0].clear, t[1].clear])
    }

    /// a point of the border k (0, 1), or between them, of the face as it is made
    fn face_point(&self, s: f64, x: f64) -> Result<Vec3, Refusal> {
        if let Shape::Ruled(r) = &self.shape {
            let (p, q) = (r.touch[0].point(s), r.touch[1].point(s));
            return Ok(space::mix(p, q, x));
        }
        Ok(self.rim.at(s)?.on(x))
    }

    fn find_feet(&mut self) -> Result<(), Refusal> {
        let Some(tips) = &self.tips else {
            let c = [self.face_point(0.0, 0.0)?, self.face_point(0.0, 1.0)?].map(|p| (p, 0.0));
            self.feet = [c, c];
            return Ok(());
        };
        let mut out = self.feet;
        for (i, t) in tips.iter().enumerate() {
            for k in 0..2 {
                let s = match t.end {
                    None => t.rim,
                    Some(e) => root(&|s| e.wall.off(self.face_point(s, k as f64)?), t.clear, t.rim)?,
                };
                out[i][k] = (self.face_point(s, k as f64)?, s);
            }
        }
        self.feet = out;
        Ok(())
    }

    /// border k as an edge
    fn border(&self, k: usize, from: VertexId, to: VertexId) -> Edge {
        match &self.shape {
            Shape::Line => Edge::Line { from, to },
            Shape::Ring { center, axis, h, r } => {
                let center = add3(*center, scale3(*axis, h[k]));
                if self.rim.path.closed {
                    Edge::Circle { center, axis: *axis, radius: r[k], vertex: from }
                } else {
                    Edge::Arc { from, to, center, axis: *axis, radius: r[k] }
                }
            }
            Shape::Ruled(x) => {
                let range = if self.rim.path.closed { [0.0, self.rim.length()] } else { [self.feet[0][k].1, self.feet[1][k].1] };
                Edge::Spline { from, to, curve: Box::new(x.touch[k].clone()), range, meet: None }
            }
        }
    }

    /// the edge of the chamfer in the wall at its end i, from the first border to the second
    fn across(&self, b: &Body, i: usize, from: VertexId, to: VertexId, surface: &Surface, tol: f64) -> Result<Edge, Refusal> {
        let Some((t, end)) = self.tips.as_ref().and_then(|t| t[i].end.map(|e| (&t[i], e))) else { return Ok(Edge::Line { from, to }) };
        let at = |x: f64| -> Result<Vec3, Refusal> {
            if x <= 0.0 || x >= 1.0 {
                return Ok(self.feet[i][usize::from(x >= 1.0)].0);
            }
            let s = root(&|s| end.wall.off(self.face_point(s, x)?), t.clear, t.rim)?;
            self.face_point(s, x)
        };
        let (p, q) = (at(0.0)?, at(1.0)?);
        let some: Vec<Vec3> = [0.2, 0.45, 0.7].iter().map(|x| at(*x)).collect::<Result<_, _>>()?;
        let near = num!(relative.factor_on_tolerance.chamfer_across) * tol;
        if some.iter().all(|m| seg_dist(*m, p, q).0 < near) {
            return Ok(Edge::Line { from, to });
        }
        // a flat chamfer through a ball or a cylinder: a conic
        if let Surface::Plane { normal, .. } = surface {
            let holds = |e: Edge| -> Option<Edge> {
                // (the piece of it that holds the middle)
                let mut own = Body { vertices: vec![p, q], ..Body::default() };
                let mut plain = e.clone();
                for old in [from, to] {
                    moved(&mut plain, old, VertexId(u32::from(old == to)), 0.0);
                }
                own.edges.push(plain);
                let c = own.edge_curve(EdgeId(0))?;
                let ps = c.samples(200);
                some.iter().all(|m| ps.iter().map(|x| len3(sub3(*x, *m))).fold(f64::INFINITY, f64::min) < num!(march.reach.chamfer_across) * len3(sub3(p, q))).then_some(e)
            };
            let conic = |axis: Vec3| match &b.faces[end.face.0 as usize].surface {
                Surface::Sphere { origin, radius, .. } => {
                    let d = dot3(sub3(p, *origin), *normal);
                    let center = add3(*origin, scale3(*normal, d));
                    Some(Edge::Arc { from, to, center, axis, radius: (radius * radius - d * d).max(0.0).sqrt() })
                }
                Surface::Cylinder { origin, axis: a, radius } => {
                    let lean = dot3(*a, *normal);
                    if lean.abs() < num!(angle.parallel.boolean) {
                        return None;
                    }
                    let center = add3(*origin, scale3(*a, dot3(sub3(p, *origin), *normal) / lean));
                    let m = cross3(*a, *normal);
                    if len3(m) < num!(length.zero_edge.solids) {
                        return Some(Edge::Arc { from, to, center, axis, radius: *radius });
                    }
                    let minor = scale3(m, radius / len3(m));
                    let major = scale3(cross3(unit3(m)?, *normal), radius / lean.abs());
                    let turn = dot3(cross3(major, minor), axis).signum();
                    Some(Edge::EllipseArc { from, to, center, major, minor: scale3(minor, turn) })
                }
                _ => None,
            };
            for axis in [*normal, scale3(*normal, -1.0)] {
                if let Some(e) = conic(axis).and_then(holds) {
                    return Ok(e);
                }
            }
        }
        let patch = if let Shape::Ruled(r) = &self.shape { Some(Patch::new(&r.surface)) } else { None };
        let off = |p: Vec3, x: f64| -> Result<f64, Refusal> {
            let own = match &patch {
                Some(s) => s.foot(p, [x, self.feet[i][0].1 * (1.0 - x) + self.feet[i][1].1 * x], None).2,
                None => gap_to(surface, p),
            };
            Ok(own.max(end.wall.off(p)?.abs()))
        };
        fitted_end(from, to, &at, &off, tol)
    }

    /// the surface, and does its normal point out of the body
    fn surface(&self) -> Result<(Surface, bool), Refusal> {
        let l = self.span();
        let mid = (l[0] + l[1]) / 2.0;
        let c = self.rim.at(mid)?;
        let up = c.up().ok_or_else(|| no!(EdgeAngle))?;
        // the room lies on the side of the old edge: outside at an outer edge, inside at an inner one
        let out = scale3(up, if self.rim.path.pair.convex { 1.0 } else { -1.0 });
        Ok(match &self.shape {
            Shape::Line => {
                let n = unit3(cross3(sub3(c.p[1], c.p[0]), c.at.t)).ok_or_else(|| no!(EdgeAngle))?;
                (Surface::Plane { origin: c.p[0], normal: scale3(n, dot3(n, out).signum()) }, true)
            }
            Shape::Ring { center, axis, h, r } => {
                let (dh, dr) = (h[1] - h[0], r[1] - r[0]);
                let long = dh.hypot(dr);
                if dh.abs() < num!(relative.result_check.chamfer_surface) * long {
                    (Surface::Plane { origin: add3(*center, scale3(*axis, h[0])), normal: scale3(*axis, dot3(*axis, out).signum()) }, true)
                } else {
                    let v = sub3(c.p[0], *center);
                    let away = dot3(sub3(v, scale3(*axis, dot3(v, *axis))), out) > 0.0;
                    if dr.abs() < num!(relative.result_check.chamfer_surface) * long {
                        (Surface::Cylinder { origin: add3(*center, scale3(*axis, h[0])), axis: *axis, radius: r[0] }, away)
                    } else {
                        // the cone's radius grows along its own axis; the reference circle is the larger one
                        let big = usize::from(dr > 0.0);
                        let grow = (dr / dh).signum();
                        (Surface::Cone { origin: add3(*center, scale3(*axis, h[big])), axis: scale3(*axis, grow), radius: r[big], half_angle: (dr / dh).abs().atan() }, away)
                    }
                }
            }
            Shape::Ruled(x) => {
                let n = Patch::new(&x.surface).normal([0.5, mid]);
                (Surface::Spline(std::sync::Arc::new(x.surface.clone())), dot3(n, out) > 0.0)
            }
        })
    }
}

// ---------------------------------------------------------------- 5 the volume and the skin of the room

impl Rim<'_> {
    /// the section as a chain of points: the edge point, along the first face, the chamfer, back along the second face.
    /// `side`, `front`: pieces of a round face and of the chamfer's line
    fn outline(&self, sec: &Section, side: usize, front: usize) -> Result<Vec<Vec3>, Refusal> {
        let line = |k: usize| -> Result<Vec<Vec3>, Refusal> {
            if self.flat[k] {
                return Ok(Vec::new());
            }
            let xs: Vec<f64> = (1..side).map(|i| sec.long[k] * i as f64 / side as f64).collect();
            Ok(self.along(&sec.at, k, &xs)?.iter().map(|x| x.0).collect())
        };
        let mut out = vec![sec.at.e];
        out.extend(line(0)?);
        out.extend((0..=front).map(|i| sec.on(i as f64 / front as f64)));
        out.extend(line(1)?.iter().rev());
        Ok(out)
    }

    /// the point of the room at the part x of leg k and the part y of the way from the face to the chamfer, the size of
    /// the piece of the section there (dx dy)
    fn inner(&self, sec: &Section, k: usize, x: f64, y: f64) -> Result<(Vec3, f64), Refusal> {
        let f = self.along(&sec.at, k, &[x * sec.long[k]])?[0];
        self.inner_of(sec, k, x, y, f)
    }

    fn inner_of(&self, sec: &Section, k: usize, x: f64, y: f64, (f, tau): (Vec3, Vec3)) -> Result<(Vec3, f64), Refusal> {
        // the lines go from the leg to the half of the chamfer's line on its side, evenly
        let half = |i: usize| (sec.p[1][i] - sec.p[0][i]) / 2.0 * if k == 0 { -1.0 } else { 1.0 };
        let c: Vec3 = std::array::from_fn(|i| (sec.p[0][i] + sec.p[1][i]) / 2.0 + x * half(i));
        let d = sub3(c, f);
        let dx: Vec3 = std::array::from_fn(|i| (1.0 - y) * sec.long[k] * tau[i] + y * half(i));
        let turn = if (k == 0) == self.path.pair.convex { 1.0 } else { -1.0 };
        let size = turn * dot3(cross3(d, dx), sec.at.t);
        if size < -num!(area.zero.boolean) * self.size * self.size {
            // the chamfer's line and the face cross: the face bulges over it
            return Err(no!(FilletFolds));
        }
        Ok((add3(f, scale3(d, y)), size))
    }

    /// the area of the section, stretched by the bend of the edge: volume per length
    fn area(&self, sec: &Section, curl: Vec3, rule: &[(f64, f64)]) -> Result<f64, Refusal> {
        let bend = len3(curl);
        let mut sum = 0.0;
        for k in 0..2 {
            let xs: Vec<f64> = rule.iter().map(|r| r.0 * sec.long[k]).collect();
            for (f, (x, w)) in self.along(&sec.at, k, &xs)?.into_iter().zip(rule) {
                // (across, two places are exact: the size and the stretch are both even in y)
                for y in [0.5 - 0.5 / 3f64.sqrt(), 0.5 + 0.5 / 3f64.sqrt()] {
                    let (p, size) = self.inner_of(sec, k, *x, y, f)?;
                    sum += w / 2.0 * size * (1.0 - dot3(sub3(p, sec.at.e), curl));
                }
            }
            // the room must keep clear of the axis about which the edge bends
            if bend > 0.0 && 1.0 - dot3(sub3(sec.p[k], sec.at.e), curl) < num!(length.contact.fillet_gap) * bend {
                return Err(no!(RadiusTooLarge));
            }
        }
        Ok(sum)
    }
}

// places from 0 to 1, rising, with their weights
fn rule(n: usize) -> Vec<(f64, f64)> {
    let mut r: Vec<(f64, f64)> = gauss(n).into_iter().map(|(x, w)| ((x + 1.0) / 2.0, w / 2.0)).collect();
    r.sort_by(|a, b| a.0.total_cmp(&b.0));
    r
}

/// the volume of the room (above 0) from the true faces alone, without the form of the chamfer face or its splines, and an
/// error estimate. Whole sections between the clear places; at a wall every line of the room is followed to it
fn volume(p: &Piece) -> Result<(f64, f64), Refusal> {
    let rim = &p.rim;
    let [lo, hi] = p.span();
    let mut cuts = vec![lo];
    if rim.same.is_none() {
        cuts.extend(rim.path.nodes.iter().map(|n| n.s).filter(|s| *s > lo && *s < hi));
    }
    cuts.push(hi);
    let whole = |order: usize, over: usize| -> Result<f64, Refusal> {
        let (along, over) = (rule(order), rule(over));
        let mut sum = 0.0;
        for c in cuts.windows(2) {
            for (x, w) in &along {
                let s = c[0] + (c[1] - c[0]) * x;
                let (curl, speed) = rim.curl(s)?;
                sum += w * (c[1] - c[0]) * speed * rim.area(&rim.at(s)?, curl, &over)?;
            }
        }
        Ok(sum)
    };
    let mut over = 6;
    let mut size = whole(2, over)?;
    let mut across = (whole(2, 4)? - size).abs();
    while across > num!(relative.result_check.chamfer_surface) * size && over < int!(steps.retries.chamfer_volume) {
        over *= 2;
        let next = whole(2, over)?;
        across = (next - size).abs();
        size = next;
    }
    let mut one = whole(4, over)?;
    let mut err = (whole(3, over)? - one).abs() + across;
    for t in p.tips.iter().flatten() {
        let Some(end) = t.end else { continue };
        if (t.rim - t.clear).abs() < num!(relative.result_check.chamfer_volume) * rim.size {
            continue;
        }
        let tail = |order: usize| -> Result<f64, Refusal> {
            let rule = rule(order);
            let mut sum = 0.0;
            for k in 0..2 {
                for (x, wx) in &rule {
                    for (y, wy) in &rule {
                        let s = root(&|s| end.wall.off(rim.inner(&rim.at(s)?, k, *x, *y)?.0), t.clear, t.rim)?;
                        for (z, wz) in &rule {
                            let at = t.clear + (s - t.clear) * z;
                            let (sec, (curl, speed)) = (rim.at(at)?, rim.curl(at)?);
                            let (q, size) = rim.inner(&sec, k, *x, *y)?;
                            sum += wx * wy * wz * speed * (s - t.clear).abs() * size * (1.0 - dot3(sub3(q, sec.at.e), curl));
                        }
                    }
                }
            }
            Ok(sum)
        };
        let mut a = tail(3)?;
        for order in [5, 8, 12, 18] {
            let b = tail(order)?;
            let gap = (a - b).abs();
            a = b;
            if gap <= num!(relative.degenerate.chamfer) * one.max(num!(guard.division.mesh)) || order == int!(limit.most.chamfer_volume) {
                err += gap;
                break;
            }
        }
        one += a;
    }
    Ok((one, err))
}

/// the skin of the room, drawn into the walls at its ends
fn skin(p: &Piece, beside: Vec<FaceId>) -> Result<Skin, Refusal> {
    let rim = &p.rim;
    let [lo, hi] = p.span();
    let closed = rim.path.closed;
    let m = if rim.same.is_some() { 1 } else { rim.path.nodes.len().clamp(int!(samples.along.chamfer_skin), 96) };
    let steps = if closed { m } else { m + 1 };
    let mut rings: Vec<Vec<Vec3>> = Vec::new();
    for i in 0..steps {
        rings.push(rim.outline(&rim.at(lo + (hi - lo) * i as f64 / m as f64)?, 5, 1)?);
    }
    for (t, ring, s) in p.tips.iter().flat_map(|t| [(&t[0], 0, lo), (&t[1], steps - 1, hi)]) {
        let Some(end) = t.end else { continue };
        let way = rim.at(s)?.at.t;
        for q in rings[ring].iter_mut() {
            for _ in 0..if fine(&end.wall) == 1 { 1 } else { 8 } {
                let (off, n) = end.wall.level(*q)?;
                let lean = dot3(way, n);
                if lean.abs() < num!(angle.limit.chamfer_skin) {
                    return Err(no!(EdgeEndSlanted));
                }
                *q = sub3(*q, scale3(way, off / lean));
            }
        }
    }
    // how far the true skin may lie off: a quarter of the way of a point from the middle of its neighbours
    let mut off = 0.0f64;
    let bow = |a: Vec3, b: Vec3, c: Vec3| -> f64 {
        let (d, w): (Vec3, Vec3) = (std::array::from_fn(|k| b[k] - (a[k] + c[k]) / 2.0), sub3(c, a));
        len3(sub3(d, scale3(w, dot3(d, w) / dot3(w, w).max(num!(guard.division.mesh))))) / 2.0
    };
    for w in rings.windows(3) {
        off = (0..w[0].len()).map(|j| bow(w[0][j], w[1][j], w[2][j])).fold(off, f64::max);
    }
    for r in &rings {
        // (not at the ends of the legs, where the outline has corners)
        let side = if rim.flat[0] { 0 } else { 5 };
        off = r.windows(3).enumerate().filter(|(i, _)| i + 1 != side.max(1) && i + 1 != side.max(1) + 1).map(|(_, w)| bow(w[0], w[1], w[2])).fold(off, f64::max);
    }
    Ok(Skin { room: Room::new(&rings, closed, beside), off: off.min(num!(march.step.chamfer_skin) * rim.size), centres: Vec::new() })
}

/// the piece of the end face that the room meets is free of the other edges of that face
fn wall_free(look: Look, b: &Body, p: &Piece, last: bool) -> Result<(), Refusal> {
    let t = &p.tips.as_ref().ok_or(Refusal::BrokenModel)?[usize::from(last)];
    let Some(end) = t.end else { return Ok(()) };
    let rim = &p.rim;
    // (a plane needs no more than the outline of the room)
    let n = if rim.flat == [true; 2] && rim.same.is_some() && fine(&end.wall) == 1 { 1 } else { 8 };
    let mut tris: Vec<[Vec3; 3]> = Vec::new();
    let mut off = 0.0f64;
    for k in 0..2 {
        let mut grid: Vec<Vec<Vec3>> = Vec::new();
        for i in 0..=n {
            let x = i as f64 / n as f64;
            let line = (0..=n).map(|j| {
                let at = |s: f64| -> Result<Vec3, Refusal> { Ok(rim.inner(&rim.at(s)?, k, x, j as f64 / n as f64)?.0) };
                at(root(&|s| end.wall.off(at(s)?), t.clear, t.rim)?)
            });
            grid.push(line.collect::<Result<_, _>>()?);
        }
        for w in grid.windows(2) {
            for j in 0..n {
                let (a, b, c, d) = (w[0][j], w[1][j], w[1][j + 1], w[0][j + 1]);
                for (x, y) in [(a, c), (b, d), (a, b), (c, d), (a, d), (b, c)] {
                    off = off.max(end.wall.off(std::array::from_fn(|i| (x[i] + y[i]) / 2.0))?.abs());
                }
                tris.extend([[a, b, c], [a, c, d]]);
            }
        }
    }
    let skip = [end.side[0], end.side[1], p.link.e];
    if look == Look::Near {
        return if edges_clear(b, end.face, &tris, 2.0 * off, &skip)? { Ok(()) } else { Err(no!(FilletBlocked)) };
    }
    let f = &b.faces[end.face.0 as usize];
    for &(e, _) in std::iter::once(&f.outer).chain(f.inner.iter()).flatten().filter(|u| !skip.contains(&u.0)) {
        let (pts, bulge) = points_of(b, e).ok_or(Refusal::Unsupported)?;
        let m = num!(length.margin.fillet_gap) + bulge + 2.0 * off;
        if pts.windows(2).any(|w| tris.iter().any(|t| seg_tri_dist(w[0], w[1], t) <= m)) {
            return Err(no!(FilletBlocked));
        }
    }
    Ok(())
}

// ---------------------------------------------------------------- 6 laying it into the body

/// a place between two links, or an end of the chain: the old vertex (it goes to the left border), the new one on the
/// right, where they are, the old edges that are cut there, and how far apart the two links stand
struct Station {
    v: VertexId,
    w: VertexId,
    p: [Vec3; 2],
    cut: [Option<EdgeId>; 2],
    split: f64,
}

/// chamfers one chain. `at`: the body in `out` as it is now, a copy that stays; `legs`: on its left and on its right side. An error
/// names the edge of the chain that it was found at
fn cut_chain(look: Look, out: &mut Filleted, at: &Around, chain: &Chain, legs: [Leg; 2], tolerance: f64) -> Result<Vec<FilletFit>, Failed> {
    loosely(look, out, at, chain.links[0].e, |out| cut_chain_once(look, out, at, chain, legs, tolerance))
}

fn cut_chain_once(look: Look, out: &mut Filleted, at: &Around, chain: &Chain, legs: [Leg; 2], tolerance: f64) -> Result<Vec<FilletFit>, Failed> {
    let mut time = std::time::Instant::now();
    let old = at.body;
    let n = chain.links.len();
    let first = chain.links[0].e;
    let size = legs.iter().fold(0.0f64, |m, l| if let Leg::Long(x) = l { m.max(*x) } else { m });
    let tol = tolerance.min(num!(relative.factor_on_tolerance.chamfer_across) * size);
    let faulty = |x: (crate::step_check::Where, String)| {
        if std::env::var_os("CADASTER_TRACE").is_some() {
            eprintln!("old body: {}", x.1);
        }
        (no!(Unsupported), first)
    };
    // (near: of the faces that the chamfer lies on; those it ends in follow below)
    let mut old_gap = match look {
        Look::Whole => crate::step_check::check_read(old, num!(length.contact.spline_far)).map_err(faulty)?.0,
        Look::Near => crate::step_check::check_faces(old, &faces_of(chain, None), num!(length.contact.spline_far)).map_err(faulty)?,
    };
    clock(&mut time, "chamfer: old check");
    let mut pairs = Vec::new();
    for l in &chain.links {
        let bad = |x: Refusal| (x, l.e);
        if l.faces[0] == l.faces[1] {
            return Err(bad(no!(EdgeSmooth)));
        }
        let on = l.faces.map(|i| at.carrier(i));
        let [Some(on0), Some(on1)] = on else { return Err(bad(no!(EdgeKind))) };
        let on = [on0, on1];
        let convex = outer_edge(old, l.e, l.back, &on).map_err(bad)?;
        pairs.push(Pair { on, r: size, convex });
    }
    if let Some(i) = (1..n).find(|&i| pairs[i].convex != pairs[0].convex) {
        return Err((no!(EdgeTurns), chain.links[i].e));
    }
    if !chain.closed && chain.vertex(old, 0) == chain.vertex(old, n) {
        // (a drop: both ends would change its one corner)
        return Err((no!(EdgesShareVertex), first));
    }
    let ends = if chain.closed {
        None
    } else {
        let end = |i: usize, k: usize| end_at(at, chain.links[i].e, chain.vertex(old, k), chain.links[i].faces, &pairs[i].on).map_err(|x| (x, chain.links[i].e));
        Some([end(0, 0)?, end(n - 1, n)?])
    };
    if let (Some(e), Look::Near) = (&ends, look) {
        old_gap = old_gap.max(crate::step_check::check_faces(old, &[e[0].face, e[1].face], num!(length.contact.spline_far)).map_err(faulty)?);
    }
    let old_gap = at.gap(old_gap);
    let slack = at.slack(2.0 * old_gap + num!(relative.factor_on_tolerance.chamfer_cut_chain_once) * tol + num!(iterate.residual.spline));
    let mut pieces = Vec::new();
    for (i, pair) in pairs.into_iter().enumerate() {
        let l = chain.links[i];
        pieces.push(piece(old, chain, i, pair, legs, size, ends.as_ref(), &slack, tol).map_err(|x| (x, l.e))?);
    }
    clock(&mut time, "chamfer: faces");
    lay(look, out, at, chain, pieces, ends.as_ref(), old_gap, tol)
}

#[allow(clippy::too_many_arguments)]
fn piece<'e, 'a>(b: &Body, chain: &Chain, i: usize, pair: Pair<'a>, legs: [Leg; 2], size: f64, ends: Option<&'e [End<'a>; 2]>, slack: &Slack, tol: f64) -> Result<Piece<'e, 'a>, Refusal> {
    let l = chain.links[i];
    let n = chain.links.len();
    let flat = l.faces.map(|f| matches!(b.faces[f.0 as usize].surface, Surface::Plane { .. }));
    let path = walk(b, &l, pair, size)?;
    let mut rim = Rim { path, legs, flat, size, same: None };
    let tips = if chain.closed && n == 1 {
        let s = joint(&mut rim, b, &chain.knots[0], true, slack)?;
        if s != 0.0 && s != rim.length() {
            // it starts where the seam of a face is met: the rim turned on
            let l = rim.length();
            let start = rim.place(s)?;
            let mut p = vec![start];
            let mut on: Vec<f64> = rim.path.nodes[1..].iter().map(|n| (n.s - s).rem_euclid(l)).filter(|x| *x > num!(param.inside.chamfer_piece) * l && *x < (1.0 - num!(param.inside.chamfer_piece)) * l).collect();
            on.sort_by(f64::total_cmp);
            for x in on {
                p.push(rim.place(s + x)?);
            }
            p.push(start);
            rim.path.nodes = nodes(&p);
        }
        None
    } else {
        let wall = |k: usize| ends.filter(|_| i == k * (n - 1)).map(|e| &e[k]);
        let mut at = [0.0, 0.0];
        // (the far end first: what is added before the start moves all lengths)
        for k in [1, 0] {
            let long = rim.length();
            let s = match wall(k) {
                Some(e) => {
                    through(&mut rim, b, e, k == 1)?;
                    if k == 1 { rim.length() } else { 0.0 }
                }
                None => joint(&mut rim, b, &chain.knots[if k == 1 { i } else { (i + n - 1) % n }], k == 1, slack)?,
            };
            if k == 0 {
                at[1] += rim.length() - long;
            }
            at[k] = s;
        }
        let mut out = Vec::new();
        for k in 0..2 {
            out.push(match wall(k) {
                Some(e) => stop(&rim, e, k == 1)?,
                None => Tip { end: None, rim: at[k], clear: at[k] },
            });
        }
        let out: [Tip; 2] = out.try_into().map_err(|_| Refusal::BrokenModel)?;
        if out[1].clear - out[0].clear < num!(relative.result_check.chamfer_piece) * size {
            return Err(no!(RadiusTooLarge));
        }
        Some(out)
    };
    let (a, z) = tips.as_ref().map_or((0.0, rim.length()), |t| (t[0].rim, t[1].rim));
    let (shape, error) = shape(b, &l, &mut rim, a, z, tol)?;
    let mut p = Piece { link: l, rim, tips, shape, error, feet: [[([0.0; 3], 0.0); 2]; 2] };
    p.find_feet()?;
    Ok(p)
}

/// changes the body: in every link the edge itself becomes the border in its left face. New are, in this order: the right vertex
/// of every station; the right border of every link; the edge across at every station; the faces
#[allow(clippy::too_many_arguments)]
fn lay(look: Look, out: &mut Filleted, at: &Around, chain: &Chain, pieces: Vec<Piece>, ends: Option<&[End; 2]>, old_gap: f64, tol: f64) -> Result<Vec<FilletFit>, Failed> {
    let old = at.body;
    let n = pieces.len();
    let slack = at.slack(2.0 * old_gap + num!(relative.factor_on_tolerance.chamfer_cut_chain_once) * tol + num!(relative.factor_on_tolerance.chamfer_lay));
    let apart_by = at.slack(2.0 * old_gap.max(num!(relative.factor_on_tolerance.chamfer_lay_2) * tol).max(num!(relative.factor_on_tolerance.chamfer_lay)));
    let round = chain.closed && n == 1;
    let b = &mut out.body;
    let count = if chain.closed { n } else { n + 1 };
    let mut stations: Vec<Station> = Vec::new();
    for j in 0..count {
        let here = pieces[j.min(n - 1)].link.e;
        let after = (j < n).then(|| pieces[j].feet[0].map(|x| x.0));
        let prev = if round { None } else if j > 0 { Some(j - 1) } else { chain.closed.then_some(n - 1) };
        let mut split = 0.0;
        let p = match (prev.map(|i| pieces[i].feet[1].map(|x| x.0)), after) {
            (Some(x), Some(y)) => {
                split = len3(sub3(x[0], y[0])).max(len3(sub3(x[1], y[1])));
                if apart_by.over(split) {
                    // the legs of the two links do not end in one place: the faces do not go over into each other smoothly, or
                    // the edge between them leans against the section
                    if std::env::var_os("CADASTER_TRACE").is_some() {
                        eprintln!("joint {j} at edge {}: ends {x:?} and {y:?}, allowed {:e}", here.0, apart_by.by);
                    }
                    return Err((no!(EdgeRunsOn), here));
                }
                [0, 1].map(|k| std::array::from_fn(|i| (x[k][i] + y[k][i]) / 2.0))
            }
            (x, y) => x.or(y).ok_or((Refusal::BrokenModel, here))?,
        };
        let cut = match ends {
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
    let mut taken: HashMap<EdgeId, f64> = HashMap::new();
    for (j, st) in stations.iter().enumerate() {
        let e = pieces[j.min(n - 1)].link.e;
        let wall = ends.filter(|_| j == 0 || j == n).map(|e| e[usize::from(j > 0)].face);
        for k in 0..2 {
            let Some(x) = st.cut[k] else { continue };
            let (off, run, long, t) = on_edge(old, x, st.v, st.p[k]).ok_or((Refusal::Unsupported, e))?;
            let used = taken.entry(x).or_insert(0.0);
            *used += run.max(0.0);
            // the far end of the edge beside, or a place off it (a spline ends at its vertex, the others go on)
            let spline = matches!(old.edges[x.0 as usize], Edge::Spline { .. });
            if long - *used < num!(length.smallest_size.fillet_gap) || (spline && run < num!(length.smallest_size.fillet_gap)) {
                return Err((no!(NeighbourTooShort), e));
            }
            if slack.over(off) {
                return Err((if wall.is_some() { no!(NeighbourTooShort) } else { no!(EdgeRunsOn) }, e));
            }
            if let Some(face) = wall.filter(|_| run < 0.0) {
                let w = FilletWarning::FlatEnd { edge: e, face };
                if !warnings.contains(&w) {
                    warnings.push(w);
                }
            }
            moved(&mut b.edges[x.0 as usize], st.v, if k == 0 { st.v } else { st.w }, t);
        }
    }
    // the borders
    let mut lines = Vec::new();
    for (i, s) in pieces.iter().enumerate() {
        let (a, z) = (&stations[i], &stations[(i + 1) % count]);
        let left = s.border(0, a.v, z.v);
        b.edges[s.link.e.0 as usize] = if s.link.back { turned(left) } else { left };
        // (the new one runs the same way as the edge it comes from)
        let right = s.border(1, a.w, z.w);
        lines.push(b.push_edge(if s.link.back { turned(right) } else { right }));
    }
    let surfaces: Vec<(Surface, bool)> = pieces.iter().map(|s| s.surface().map_err(|x| (x, s.link.e))).collect::<Result<_, _>>()?;
    // the edges across; a ring that goes round needs none
    let mut across = Vec::new();
    let ring = round && matches!(pieces[0].shape, Shape::Ring { .. });
    for (j, st) in stations.iter().enumerate().filter(|_| !ring) {
        let i = j.min(n - 1);
        let e = pieces[i].across(old, usize::from(j == n), st.v, st.w, &surfaces[i].0, tol).map_err(|x| (x, pieces[i].link.e))?;
        across.push(b.push_edge(e));
    }
    let mut made = Vec::new();
    for (i, (s, (surface, outward))) in pieces.iter().zip(surfaces).enumerate() {
        let bad = (Refusal::BrokenModel, s.link.e);
        let (own, line) = ((s.link.e, !s.link.back), (lines[i], s.link.back));
        let face = match &s.shape {
            Shape::Ring { h, r, .. } if ring => {
                // the outer loop: the larger circle; of two equal ones the upper one
                let left = if (r[0] - r[1]).abs() < num!(relative.result_check.chamfer_surface) * (r[0] + r[1]) { h[0] > h[1] } else { r[0] > r[1] };
                let (outer, inner) = if left { (own, line) } else { (line, own) };
                Face { surface, outward, outer: vec![outer], inner: vec![vec![inner]] }
            }
            _ => Face { surface, outward, outer: vec![own, (across[i], false), line, (across[(i + 1) % count], true)], inner: vec![] },
        };
        made.push(b.push_face(face));
        // the right face walks the new border
        let g = &mut b.faces[s.link.faces[1].0 as usize];
        std::iter::once(&mut g.outer).chain(g.inner.iter_mut()).flatten().find(|u| u.0 == s.link.e).ok_or(bad)?.0 = lines[i];
    }
    if let Some(ends) = ends {
        let last = pieces[n - 1].link.e;
        let first = pieces[0].link.e;
        insert_use(&mut b.faces[ends[0].face.0 as usize], ends[0].side[1], ends[0].side[0], (across[0], true)).map_err(|x| (x, first))?;
        insert_use(&mut b.faces[ends[1].face.0 as usize], ends[1].side[0], ends[1].side[1], (across[n], false)).map_err(|x| (x, last))?;
        wall_free(look, old, &pieces[0], false).map_err(|x| (x, first))?;
        wall_free(look, old, &pieces[n - 1], true).map_err(|x| (x, last))?;
    }
    b.caps.clear();
    out.faces.extend(&made);
    out.warnings.extend(warnings);
    prove(look, at, &out.body, chain, &pieces, ends, &stations, &made, old_gap, tol)
}

// ---------------------------------------------------------------- 7 the proof

// nothing in the way, a body that holds together, the volume changed by exactly the rooms, closed meshes
#[allow(clippy::too_many_arguments)]
fn prove(look: Look, at_old: &Around, new: &Body, chain: &Chain, pieces: &[Piece], ends: Option<&[End; 2]>, stations: &[Station], made: &[FaceId], old_gap: f64, tol: f64) -> Result<Vec<FilletFit>, Failed> {
    let old = at_old.body;
    let n = pieces.len();
    let first = chain.links[0].e;
    let size = pieces[0].rim.size;
    let traced = std::env::var_os("CADASTER_TRACE").is_some();
    let bad = |what: &str, line: u32| {
        if traced {
            eprintln!("chamfer not proven: {what}");
        }
        (trace(Refusal::FilletUnproven, file!(), line), first)
    };
    let whole = |x: Refusal| (x, first);
    let mut time = std::time::Instant::now();
    // the rooms (a rough file may only close at a coarser chord: then they are held that much farther off)
    let chords = [(num!(mesh.chord.chamfer_prove_4) * size).clamp(num!(mesh.chord.chamfer_prove_2), num!(mesh.chord.chamfer_prove_6)), num!(mesh.chord.chamfer_prove_7), num!(mesh.chord.chamfer_prove)];
    let mesh = match look {
        Look::Whole => Some(chords.into_iter().find_map(|c| old.mesh_checked(c).ok().map(|m| (m, c))).ok_or_else(|| whole(no!(Unsupported)))?),
        Look::Near => None,
    };
    let fine = Fine::new(at_old, &chords);
    clock(&mut time, "chamfer: old mesh");
    let mut fits = Vec::new();
    let mut skins: Vec<Skin> = Vec::new();
    let (mut room, mut room_err) = (0.0, 0.0);
    for (i, s) in pieces.iter().enumerate() {
        let at = |x: Refusal| (x, s.link.e);
        // the links before and after touch this one in the joints
        let next: Vec<&Link> = (0..n).filter(|&j| j != i && beside(n, chain.closed, i, j)).map(|j| &pieces[j].link).collect();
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
        // (the volume first: it finds out where the sections fold)
        let (v, e) = volume(s).map_err(at)?;
        (room, room_err) = (room + v, room_err + e);
        clock(&mut time, "chamfer: room volume");
        let sk = skin(s, touching).map_err(at)?;
        match &mesh {
            Some((mesh, chord)) => free(old, mesh, *chord, &sk, s.link.faces, &[], 0.0, &skip),
            // (the faces of the edge are not asked for a ball)
            None => free_near(&fine, 0.0, &sk, s.link.faces, &[], 0.0, &skip, true),
        }
        .map_err(at)?;
        if skins.iter().enumerate().any(|(j, o)| !beside(n, chain.closed, i, j) && !apart(o, &sk)) {
            return Err(at(no!(RadiusTooLarge)));
        }
        skins.push(sk);
        clock(&mut time, "chamfer: room free");
        let pieces = if let Shape::Ruled(r) = &s.shape { r.surface.knots[1].len() - 1 } else { 0 };
        fits.push(FilletFit { error: if pieces > 0 { s.error } else { 0.0 }, kink: 0.0, pieces, grown: if s.rim.path.pair.convex { -v } else { v }, volume_gap: 0.0 });
    }
    // the body (near: as for a fillet, see `prove` in fillet_general_lay.rs)
    look.check(new).map_err(|_| bad("check", line!()))?;
    let changed = if look == Look::Near { new.changed_ids(old) } else { Default::default() };
    let mut loose = old_gap.max(num!(relative.factor_on_tolerance.chamfer_lay_2) * tol).max(num!(relative.factor_on_tolerance.chamfer_lay)) * num!(relative.factor_on_tolerance.chamfer_prove_2);
    let holds = |b: &Body, faces: &[FaceId], loose: f64| match look {
        Look::Whole => crate::step_check::check_read(b, loose).map(|x| x.0),
        Look::Near => crate::step_check::check_faces(b, faces, loose),
    };
    while loose < num!(relative.factor_on_tolerance.chamfer_prove) && holds(old, &changed[1], loose).is_err() {
        loose *= 2.0;
    }
    holds(new, &changed[0], loose).map_err(|x| { at_old.slack(0.0).over(loose); bad(&x.1, line!()) })?;
    for face in made.iter().filter(|_| look == Look::Whole) {
        let f = &new.faces[face.0 as usize];
        if let Surface::Spline(s) = &f.surface {
            let t = new.trimmed(f, s, loose).map_err(|x| bad(&x.text, line!()))?;
            t.check(f.outward).map_err(|x| bad(&x.text, line!()))?;
        }
    }
    let now = std::cell::OnceCell::new();
    clock(&mut time, "chamfer: checks");
    // the volume, as for a fillet: the changed faces measured from a place near by, with closed slits where they show
    let grown = if pieces[0].rim.path.pair.convex { -room } else { room };
    let near = if old.has_screw() { [0.0; 3] } else { stations.iter().fold([0.0; 3], |m, s| add3(m, scale3(add3(s.p[0], s.p[1]), 0.5 / stations.len() as f64))) };
    let plain = if look == Look::Whole { new.volume_change(old, near) } else { new.volume_change_of(old, &changed, near) }.map_err(whole)?;
    let (mut change, mut err, mut slack) = (plain.value, plain.error, plain.closing);
    if (change - grown).abs() <= room_err + num!(relative.result_check.chamfer_prove) * room + err {
        slack = 0.0;
    }
    if slack > num!(relative.result_check.chamfer_prove_2) * room {
        (change, err) = if look == Look::Whole { new.closed_change(old, near) } else { new.closed_change_of(old, &changed, near) }.map_err(whole)?;
        slack = 0.0;
        // (a cut edge that lies off its faces by g moves the volume by about its length times g^2)
        let cut = pieces.iter().map(|s| s.link.e).chain(stations.iter().flat_map(|s| s.cut).flatten());
        // (these edges changed, so the faces that use them did)
        let some: [Vec<&Face>; 2] = [(old, 1), (new, 0)].map(|(b, k)| if look == Look::Whole { b.faces.iter().collect() } else { changed[k].iter().map(|f| &b.faces[f.0 as usize]).collect() });
        for (b, some, e) in cut.flat_map(|e| [(old, &some[0], e), (new, &some[1], e)]) {
            let ps = b.edge_curve(e).ok_or((Refusal::EdgeKind, e))?.samples(16);
            let long: f64 = ps.windows(2).map(|w| len3(sub3(w[1], w[0]))).sum();
            let of = some.iter().filter(|f| std::iter::once(&f.outer).chain(f.inner.iter()).flatten().any(|u| u.0 == e));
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
    slack += stations.iter().map(|s| 2.0 * s.split * size * size).sum::<f64>();
    // the face as it is made may lie off the true one by its error, all over its area
    let mut fitted = 0.0;
    for (s, face) in pieces.iter().zip(made).filter(|x| x.0.error > 0.0) {
        fitted += s.error * new.face_terms_checked(&new.faces[face.0 as usize]).ok_or((Refusal::Unsupported, first))?.1.abs();
    }
    let allowed = room_err + num!(relative.result_check.chamfer_prove) * room + num!(relative.result_check.chamfer_volume) * bulk(old) + err + slack + fitted;
    let gap = change - grown;
    let told = || format!("volume: change {change} room {grown} gap {gap:.3e} allowed {allowed:.3e} (room {room_err:.1e} measure {err:.1e} slits {slack:.1e} fit {fitted:.1e})");
    if slack > num!(relative.result_check.chamfer_prove_3) * room {
        bad(&told(), line!());
        return Err(whole(no!(EdgeLoose)));
    }
    if !(gap.abs() <= allowed) || !(allowed <= num!(relative.result_check.chamfer_prove_4) * room) {
        return Err(bad(&told(), line!()));
    }
    clock(&mut time, "chamfer: body volumes");
    // (what the old body could not do at this chord is not asked of the new one, but one of the two must close)
    let closes = |b: &Body, chord: f64| match look {
        Look::Whole => b.mesh_checked(chord).is_ok_and(|m| crate::clear::closed(&m)),
        Look::Near if std::ptr::eq(b, old) => part_closes(at_old, &changed[1], chord),
        Look::Near => part_closes(now.get_or_init(|| Around::new(new)), &changed[0], chord),
    };
    let (rough, fine) = (num!(mesh.chord.chamfer_prove), num!(mesh.chord.chamfer_prove_5).max(num!(mesh.chord.chamfer_prove_3) * size));
    let (r, f) = (closes(new, rough), closes(new, fine));
    if !((r || f) && (r || !closes(old, rough)) && (f || !closes(old, fine))) {
        return Err(bad("mesh open", line!()));
    }
    clock(&mut time, "chamfer: new meshes");
    fits.iter_mut().for_each(|f| f.volume_gap = gap);
    Ok(fits)
}

// ---------------------------------------------------------------- 8 the entry points

/// Chamfers edges by the same distance `size` (mm) on both sides, measured along each face square to the edge: straight,
/// round and free-form edges between any faces but screw faces, outer ones (they lose material) and inner ones (they
/// gain it). An edge that runs on smoothly into others is chamfered with all of them (`tangent_chain`).
/// Tolerance of spline faces: GENERAL_TOLERANCE; planes, cones and cylinders are exact.
///
/// Ids, the same rule as for `fillet`: every face, edge and vertex of the old body keeps its id, new ones stand behind
/// them. A chamfered edge becomes the border in one of its two faces: an open edge in its first face
/// (`edge_faces_any(..).faces[0]`), a closed one, or an edge of a closed chain, in the flat one if only one side is flat; the
/// edges of a chain all on the same side, the one of the first face of its lowest edge. Its vertices go to the ends of
/// that border. New, in this order: the vertices of the other border; its edges (they run the same way as the edges
/// they come from); the edges across (ends, joints, seam); the chamfer faces, one for each edge.
pub fn chamfer(body: &Body, edges: &[EdgeId], size: f64) -> Result<Filleted, Refusal> {
    chamfer_with(body, edges, size, true, num!(iterate.residual.fillet_general_tolerance)).map(|m| m.chamfered).map_err(|x| x.why)
}

/// as `chamfer`, telling which edges were chamfered, or which edge it failed at. `chain`: take the edges along that
/// the given ones run on into; false: a chain must be named as a whole (else EdgeRunsOn). `tolerance` (mm): the largest
/// distance of a spline face from the true one
pub fn chamfer_with(body: &Body, edges: &[EdgeId], size: f64, chain: bool, tolerance: f64) -> Result<ChamferMade, FilletRefusal> {
    chamfer_sized(body, edges, ChamferSize::Equal(size), chain, tolerance)
}

/// as `chamfer_with`, also with two distances, or a distance and an angle (`ChamferSize`, there: which face is the first)
pub fn chamfer_sized(body: &Body, edges: &[EdgeId], size: ChamferSize, chain: bool, tolerance: f64) -> Result<ChamferMade, FilletRefusal> {
    chamfer_sized_by(Look::Near, body, edges, size, chain, tolerance)
}

pub(crate) fn chamfer_sized_by(look: Look, body: &Body, edges: &[EdgeId], size: ChamferSize, chain: bool, tolerance: f64) -> Result<ChamferMade, FilletRefusal> {
    let all = |why: Refusal| FilletRefusal { why, edge: None };
    let one = |(why, e): Failed| FilletRefusal { why, edge: Some(e) };
    if !tolerance.is_finite() || body.vertices.iter().flatten().any(|v| !v.is_finite()) {
        return Err(all(Refusal::NotFinite));
    }
    if let Some(why) = size.fault().or((tolerance <= 0.0).then_some(Refusal::NotPositive)) {
        return Err(all(why));
    }
    look.check(body).map_err(all)?;
    let mut named = HashSet::new();
    for &e in edges {
        if e.0 as usize >= body.edges.len() {
            return Err(one((Refusal::NoSuchEdge, e)));
        }
        if !named.insert(e) {
            return Err(one((Refusal::EdgeRepeated, e)));
        }
    }
    let around = Around::new(body);
    let mut chains: Vec<(Chain, [Leg; 2])> = Vec::new();
    let mut held: HashSet<EdgeId> = HashSet::new();
    let mut ends: HashSet<VertexId> = HashSet::new();
    for &e in edges {
        if held.contains(&e) {
            continue;
        }
        if let [Some(f), Some(g)] = around.uses[e.0 as usize] {
            if f == g || around.smooth(e, [f, g]) {
                return Err(one((Refusal::EdgeSmooth, e)));
            }
        }
        let c = around.chain(e, if chain { None } else { Some(&named) }).map_err(one)?;
        held.extend(c.links.iter().map(|l| l.e));
        // chains that meet in a corner
        let mut own: Vec<(VertexId, EdgeId)> = c.links.iter().flat_map(|l| { let (a, b) = body.edge_ends(l.e, false); [(a, l.e), (b, l.e)] }).collect();
        own.sort();
        own.dedup_by_key(|x| x.0);
        if let Some(x) = own.iter().find(|x| !ends.insert(x.0)) {
            return Err(one((Refusal::EdgesShareVertex, x.1)));
        }
        // the first face is the one that walks the named edge forward: the left one where the chain does so, too
        let mut legs = size.legs();
        if c.links.iter().any(|l| l.e == e && l.back) {
            legs.reverse();
        }
        chains.push((c, legs));
    }
    // one after the other, each proved against the body before it
    let mut done = Filleted { body: body.clone(), faces: Vec::new(), warnings: Vec::new() };
    let mut fits = Vec::new();
    let mut order: Vec<EdgeId> = Vec::new();
    for (i, (c, legs)) in chains.iter().enumerate() {
        let made = if i == 0 {
            cut_chain(look, &mut done, &around, c, *legs, tolerance)
        } else {
            let old = done.body.clone();
            cut_chain(look, &mut done, &Around::new(&old), c, *legs, tolerance)
        };
        fits.extend(made.map_err(|(why, e)| one((if why == Refusal::BrokenModel { Refusal::FilletUnproven } else { why }, e)))?);
        order.extend(c.links.iter().map(|l| l.e));
    }
    // in the order of the edges given, the others behind them
    let mut sorted: Vec<EdgeId> = edges.to_vec();
    sorted.extend(order.iter().filter(|e| !named.contains(e)));
    let at: Vec<usize> = sorted.iter().map(|e| order.iter().position(|x| x == e).ok_or(all(Refusal::BrokenModel))).collect::<Result<_, _>>()?;
    done.faces = at.iter().map(|&i| done.faces[i]).collect();
    Ok(ChamferMade { chamfered: done, edges: sorted, fits: at.iter().map(|&i| fits[i]).collect() })
}
