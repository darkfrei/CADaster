//! Rounds and chamfers that go over what stops the ordinary ones: short edges at the end of an edge, chains whose edges meet at small or
//! clear corners, narrow facets that the round swallows.
//!
//! What a round takes from the body beside an outer edge is a bar: its section is the corner between the two faces and the arc that touches
//! both. Edges with a common face are one bar whose pieces meet in mitres (`sweep`); a short edge between two outer corners that the round
//! would swallow is left out, its neighbours go on until they meet. Past a free end the bar goes on into the air. Where the faces at a corner
//! stand at different angles the bars are apart: along a straight edge a bar may go on past an outer corner, for nothing is cut there that
//! the next bar does not cut too. The bars are exact (planes, cylinders, tori) and are cut out of the body, whatever faces lie at their ends.
//!
//! Asked for before anything is cut: both touching lines must lie on the faces, or outside the body (then the round leaves through the
//! next face, with a small bend). A round that would leave a step behind is refused.
use crate::boolean_any::{cannot, touching};
use crate::boolean_many::cut_all;
use crate::boolean_pool::{add3, len3, scale3, unit3};
use crate::boolean_proof::Proof;
use crate::boolean_touch::combine_touching;
use crate::boxes::box_of;
use crate::defeature::{edge_convex, normal_at, place};
use crate::drill::point_in_mesh;
use crate::fillet_chain::Around;
use crate::geom::{cross3, dot3, sub3};
use crate::local::{stop, words, Stop};
use crate::mesh::Mesh;
use crate::model::*;
use crate::outline::{Outline, Side};
use crate::refusal::Refusal;
use crate::spline::level;
use crate::sweep::sweep;
use crate::sweep_path::{Keep, PathPiece};
use crate::Combine;
use std::collections::{BTreeMap, BTreeSet};

/// what goes over the edges
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Over {
    Round(f64),
    /// a flat cut, so far from the edge on both faces
    Chamfer(f64),
}

/// what was made
#[derive(Clone, Debug)]
pub struct RolledOver {
    pub body: Body,
    /// the faces of the rounds
    pub faces: Vec<FaceId>,
    /// how much it took away
    pub volume: f64,
    /// bars that were cut out one after the other
    pub bars: usize,
    /// corners between the edges
    pub mitres: usize,
}

// one chosen edge as the bars see it
struct Leg {
    e: usize,
    /// the common face first when there is one
    faces: [usize; 2],
    pieces: Vec<PathPiece>,
    /// its ends: corner of the body, place, direction outwards
    ends: [(u32, Vec3, Vec3); 2],
    /// the angle between the normals
    turn: f64,
}

struct Rim<'a> {
    at: &'a Around<'a>,
    b: &'a Body,
    over: Over,
    legs: Vec<Leg>,
    mesh: Mesh,
    size: f64,
}

fn unswept(e: crate::sweep_path::SweepStop) -> Stop {
    touching(match e.at {
        Some(p) => format!("{} at {}", e.text, place(p)),
        None => e.text,
    })
}

impl<'a> Rim<'a> {
    // how far from the edge the round touches the faces
    fn reach(&self, turn: f64) -> f64 {
        match self.over {
            Over::Round(r) => r * (turn / 2.0).tan(),
            Over::Chamfer(s) => s,
        }
    }

    fn new(at: &'a Around<'a>, edges: &[EdgeId], over: Over) -> Result<Rim<'a>, Stop> {
        let b = at.body;
        let whole = box_of(&b.vertices);
        let size = len3(sub3(whole.1, whole.0));
        let chord = (num!(mesh.chord.defeature_proved) * size).clamp(num!(mesh.chord.defeature_proved_2), num!(mesh.chord.defeature_proved_4));
        let mut legs: Vec<Leg> = vec![];
        // the face that most of the edges have in common comes first
        let mut count: BTreeMap<u32, usize> = BTreeMap::new();
        edges.iter().flat_map(|e| at.uses[e.0 as usize]).flatten().for_each(|f| *count.entry(f.0).or_insert(0) += 1);
        for id in edges {
            let e = id.0 as usize;
            let [Some(f), Some(g)] = at.uses[e] else { return Err(cannot(format!("edge {e} has only one face"))) };
            if edge_convex(at, *id) != Some(true) {
                return Err(cannot(format!("edge {e} is an inner edge, or its faces run into each other: only outer edges are rolled over")));
            }
            let first = (count[&g.0], f.0) <= (count[&f.0], g.0);
            let faces = if first { [f.0 as usize, g.0 as usize] } else { [g.0 as usize, f.0 as usize] };
            let pieces = b.path_pieces(*id).ok_or_else(|| cannot(format!("edge {e} is a screw line")))?;
            if pieces.iter().any(|p| matches!(p, PathPiece::Curve { .. })) {
                return Err(cannot(format!("edge {e} is a free curve: only straight and round edges are rolled over")));
            }
            let c = b.edge_curve(*id).ok_or_else(|| cannot(format!("edge {e} cannot be followed")))?;
            let (x, y) = b.edge_ends(*id, false);
            let ways = [(c.at)(c.cuts[0]), (c.at)(c.cuts[c.cuts.len() - 1])];
            let out = [unit3(scale3(ways[0].1, -1.0)), unit3(ways[1].1)].map(|d| d.ok_or_else(|| cannot(format!("edge {e} has no direction"))));
            let [d0, d1] = out;
            // the angle between the faces, the same all along; and the faces straight across the edge as far as the round goes
            let mut turn: Option<f64> = None;
            for p in c.samples(6) {
                let (Some(n), Some(m)) = (normal_at(&b.faces[faces[0]], p), normal_at(&b.faces[faces[1]], p)) else { return Err(cannot(format!("the faces of edge {e} have no direction at {}", place(p)))) };
                let t = len3(cross3(n, m)).atan2(dot3(n, m));
                if turn.is_some_and(|o| (o - t).abs() > num!(angle.parallel.model_side_of_face)) {
                    return Err(cannot(format!("the angle between {} and {} changes along edge {e}", words(b, faces[0]), words(b, faces[1]))));
                }
                turn = Some(t);
                let k = match over { Over::Round(r) => r * (t / 2.0).tan(), Over::Chamfer(s) => s };
                for (i, (a, o)) in [(n, m), (m, n)].into_iter().enumerate() {
                    let into = unit3(sub3(scale3(a, dot3(a, o)), o)).ok_or_else(|| cannot("two faces in one plane"))?;
                    let q = add3(p, scale3(into, k));
                    if level(&b.faces[faces[i]].surface, q).is_none_or(|l| l.0.abs() > num!(length.lies_on.model)) {
                        return Err(cannot(format!("{} is not straight across edge {e}", words(b, faces[i]))));
                    }
                }
            }
            legs.push(Leg { e, faces, pieces, ends: [(x.0, ways[0].0, d0?), (y.0, ways[1].0, d1?)], turn: turn.unwrap_or(0.0) });
        }
        let mesh = b.mesh_checked(chord.min(num!(mesh.chord.fillet_over) * legs.iter().map(|l| match over { Over::Round(r) => r, Over::Chamfer(s) => s }.min(l.turn * size)).fold(size, f64::min))).map_err(|_| cannot("the body has no triangles"))?;
        Ok(Rim { at, b, over, legs, mesh, size })
    }

    // the next chosen edge at an end of a leg
    fn next(&self, l: usize, end: usize) -> Option<(usize, usize)> {
        let v = self.legs[l].ends[end].0;
        (0..self.legs.len()).filter(|m| *m != l).find_map(|m| (0..2).find(|k| self.legs[m].ends[*k].0 == v).map(|k| (m, k)))
    }

    // how the way turns at this end into the next leg, seen in the common face: above 0 away from the bar (an outer corner), 0: smoothly on
    fn bend(&self, l: usize, end: usize, (m, k): (usize, usize)) -> Option<f64> {
        let (a, b) = (&self.legs[l], &self.legs[m]);
        if a.faces[0] != b.faces[0] {
            return None;
        }
        let (_, p, d) = a.ends[end];
        let n = normal_at(&self.b.faces[a.faces[0]], p)?;
        let wall = normal_at(&self.b.faces[a.faces[1]], p)?;
        let go = scale3(b.ends[k].2, -1.0);
        // (outwards in the common face, square to the way)
        let out = unit3(sub3(wall, scale3(n, dot3(wall, n))))?;
        Some((-dot3(go, out)).atan2(dot3(go, d)))
    }

    // the section of the bar at an edge, as numbers to the right of the way and up; `right`: the common face lies to the left of the way
    fn section(&self, turn: f64, margin: f64) -> Outline {
        // in the plane across: the common face is level (its normal up), the body to the left of 0 and below 0; the other face goes down
        // from 0 0 with its normal turned by `turn` from up to the right
        let k = self.reach(turn);
        let (s, c) = turn.sin_cos();
        let (a, wall) = ([-k, 0.0], [c * k, -s * k]);
        let far = [a[0], margin];
        let (b1, tip) = ([wall[0] + s * margin, wall[1] + c * margin], {
            // where both outer sides meet
            let t = (margin - (wall[1] + c * margin)) / s;
            [wall[0] + s * margin - c * t, margin]
        });
        let mut sides = vec![Side::Line(b1), Side::Line(tip), Side::Line(far), Side::Line(a)];
        match self.over {
            Over::Round(r) => sides.push(Side::Arc { to: wall, center: [a[0], -r], ccw: false }),
            Over::Chamfer(_) => sides.push(Side::Line(wall)),
        }
        Outline::Bent { start: wall, sides }
    }

    fn inside(&self, p: Vec3) -> bool {
        point_in_mesh(&self.mesh, p)
    }

    // places of the section that lie in or on the body beside the edge at p
    fn corners(&self, l: usize, p: Vec3) -> Option<[Vec3; 3]> {
        let leg = &self.legs[l];
        let (n, m) = (normal_at(&self.b.faces[leg.faces[0]], p)?, normal_at(&self.b.faces[leg.faces[1]], p)?);
        let k = self.reach(leg.turn);
        let into = |a: Vec3, o: Vec3| unit3(sub3(scale3(a, dot3(a, o)), o)).map(|x| scale3(x, k));
        let (a, b) = (add3(p, into(n, m)?), add3(p, into(m, n)?));
        Some([a, b, scale3(add3(a, b), 0.5)])
    }

    // how far the bar goes on past a free end of a leg: until its whole section has left the body
    fn free(&self, l: usize, end: usize) -> Result<f64, Stop> {
        let (_, p, d) = self.legs[l].ends[end];
        let named = || cannot(format!("edge {} has no section at {}", self.legs[l].e, place(p)));
        let corners = self.corners(l, p).ok_or_else(named)?;
        let k = self.reach(self.legs[l].turn).max(num!(length.contact.fillet_over));
        // (a hair inside of the section: its corners lie on the faces)
        let mid = corners[2];
        let probe: Vec<Vec3> = corners.iter().chain([&p]).map(|q| add3(scale3(*q, 1.0 - num!(relative.factor_on_tolerance.fillet_over_hair)), scale3(mid, num!(relative.factor_on_tolerance.fillet_over_hair)))).collect();
        let step = k * num!(march.step.fillet_over);
        let mut last = 0.0;
        for i in 1..=int!(steps.retries.fillet_over) {
            let s = step * f64::from(i);
            if probe.iter().any(|q| self.inside(add3(*q, scale3(d, s)))) {
                last = s;
            } else if s - last > k {
                break;
            }
            if i == int!(steps.retries.fillet_over) {
                return Err(touching(format!("edge {} runs into the body at {}: something stands there that the round would cut into", self.legs[l].e, place(p))));
            }
        }
        // straight ahead of the edge itself there must be air at once
        if self.inside(add3(add3(p, scale3(d, step)), scale3(sub3(mid, p), num!(relative.factor_on_tolerance.fillet_over_hair)))) && last > num!(relative.factor_on_tolerance.fillet_over_wall) * k {
            return Err(touching(format!("edge {} runs into a face that stands across it at {}: the round cannot go on past it", self.legs[l].e, place(p))));
        }
        Ok(last + k)
    }

    // Edges between two outer corners that are too short for the round go: the lines beside them go on until they meet
    fn without_short(&self, mut p: Vec<PathPiece>, closed: bool, up: Vec3, turn: f64) -> Result<Vec<PathPiece>, Stop> {
        let k = self.reach(turn);
        loop {
            let n = p.len();
            if n < 3 {
                return Ok(p);
            }
            let way = |x: &PathPiece, end: usize| -> Option<Vec3> {
                match x {
                    PathPiece::Line { from, to } => unit3(sub3(*to, *from)),
                    PathPiece::Arc { from, to, center, axis } => unit3(cross3(*axis, sub3(if end == 0 { *from } else { *to }, *center))),
                    PathPiece::Curve { .. } => None,
                }
            };
            // (to the left of the way lies the body: a turn to the left is an outer corner)
            let bend = |a: &PathPiece, b: &PathPiece| way(a, 1).zip(way(b, 0)).map_or(0.0, |(u, v)| dot3(cross3(u, v), up).atan2(dot3(u, v)));
            let mut worst: Option<(f64, usize)> = None;
            for i in 0..n {
                let PathPiece::Line { from, to } = &p[i] else { continue };
                if !closed && (i == 0 || i == n - 1) {
                    continue;
                }
                let (a, b) = (bend(&p[(i + n - 1) % n], &p[i]), bend(&p[i], &p[(i + 1) % n]));
                let left = len3(sub3(*to, *from)) - k * ((a / 2.0).tan() + (b / 2.0).tan());
                if a > 0.0 && b > 0.0 && left < num!(relative.factor_on_tolerance.fillet_over_hair) * num!(relative.factor_on_tolerance.fillet_over_hair) * k && worst.is_none_or(|w| left < w.0) {
                    worst = Some((left, i));
                }
            }
            let Some((_, i)) = worst else { return Ok(p) };
            let (h, j) = ((i + n - 1) % n, (i + 1) % n);
            let (PathPiece::Line { from: a, to: b }, PathPiece::Line { from: c, to: d }) = (p[h].clone(), p[j].clone()) else {
                return Err(touching("a short edge beside an arc is too short for the round: round the arc and its neighbours first, or make the radius smaller"));
            };
            // where both lines meet in their plane
            let (u, v) = (sub3(b, a), sub3(d, c));
            let x = dot3(cross3(u, v), up);
            if x <= num!(angle.parallel.solids) * len3(u) * len3(v) {
                return Err(touching(format!("the edges beside the short one at {} do not meet when they go on", place(b))));
            }
            let m = add3(a, scale3(u, dot3(cross3(sub3(c, a), v), up) / x));
            p[h] = PathPiece::Line { from: a, to: m };
            p[j] = PathPiece::Line { from: m, to: d };
            p.remove(i);
        }
    }

    // the bars: chains of legs with one common face and one angle are one, everything else is a bar of its own
    fn bars(&self) -> Result<(Vec<Body>, usize), Stop> {
        let smooth = num!(angle.parallel.model_side_of_face);
        let mut done = BTreeSet::new();
        let (mut out, mut mitres) = (vec![], 0);
        for first in 0..self.legs.len() {
            if done.contains(&first) {
                continue;
            }
            // back to where the chain begins
            let joined = |l: usize, end: usize| -> Option<(usize, usize, f64)> {
                let (m, k) = self.next(l, end)?;
                let bend = self.bend(l, end, (m, k))?;
                ((self.legs[l].turn - self.legs[m].turn).abs() < smooth && m != l).then_some((m, k, bend))
            };
            let (mut l, mut end) = (first, 0);
            let mut round = false;
            while let Some((m, k, _)) = joined(l, end) {
                (l, end) = (m, 1 - k);
                if l == first {
                    round = true;
                    break;
                }
            }
            // and along it
            let start = (l, end);
            let mut chain = vec![(l, 1 - end)];
            done.insert(l);
            while let Some((m, k, bend)) = joined(chain[chain.len() - 1].0, chain[chain.len() - 1].1) {
                if (m, k) == start {
                    round = true;
                    mitres += usize::from(bend.abs() > smooth);
                    break;
                }
                mitres += usize::from(bend.abs() > smooth);
                done.insert(m);
                chain.push((m, 1 - k));
            }
            let mut pieces: Vec<PathPiece> = vec![];
            for (l, end) in &chain {
                let p = &self.legs[*l].pieces;
                if *end == 1 { pieces.extend(p.iter().cloned()) } else { pieces.extend(p.iter().rev().map(PathPiece::reversed)) }
            }
            let l0 = chain[0].0;
            let whole = self.legs[l0].ends[0].0 == self.legs[l0].ends[1].0;
            let closed = round || whole;
            if !closed {
                // past the ends
                for (l, end, front) in [(start.0, start.1, true), (chain[chain.len() - 1].0, chain[chain.len() - 1].1, false)] {
                    let (_, p, d) = self.legs[l].ends[end];
                    let long = match self.next(l, end) {
                        Some(n) => {
                            let Some(bend) = self.bend(l, end, n) else { return Err(cannot(format!("edges {} and {} have no face in common that the round could follow round the corner at {}", self.legs[l].e, self.legs[n.0].e, place(p)))) };
                            if bend <= smooth {
                                return Err(cannot(format!("at the inner corner {} the faces beside the edges {} and {} stand at different angles", place(p), self.legs[l].e, self.legs[n.0].e)));
                            }
                            mitres += usize::from(front);
                            self.past(l, end, n, bend)
                        }
                        None => self.free(l, end)?,
                    };
                    let far = add3(p, scale3(d, long));
                    if front { pieces.insert(0, PathPiece::Line { from: far, to: p }) } else { pieces.push(PathPiece::Line { from: p, to: far }) }
                }
            }
            // the frame: the common face up, its material to the left
            let (_, p, d) = self.legs[l0].ends[chain[0].1];
            let q = self.legs[l0].ends[1 - chain[0].1];
            let up = normal_at(&self.b.faces[self.legs[l0].faces[0]], q.1).ok_or_else(|| cannot("a face without a direction"))?;
            let wall = normal_at(&self.b.faces[self.legs[l0].faces[1]], q.1).ok_or_else(|| cannot("a face without a direction"))?;
            let ahead = scale3(q.2, -1.0);
            let right = dot3(cross3(ahead, up), wall) > 0.0;
            if !right {
                pieces = pieces.iter().rev().map(PathPiece::reversed).collect();
            }
            let _ = (p, d);
            let turn = self.legs[l0].turn;
            let margin = self.reach(turn) * num!(relative.factor_on_tolerance.fillet_over_margin);
            let section = self.section(turn, margin);
            // (one straight piece from end to end: lines that go on in one line are joined)
            let pieces = self.without_short(straightened(pieces), closed, up, turn)?;
            let made = sweep(&section, &[], &pieces, closed, Some(up), Keep::Square).map_err(unswept)?;
            out.push(made.body);
        }
        Ok((out, mitres))
    }

    // how far a bar must go on past an outer corner: to where the round of the next edge has taken over, short edges between left out
    fn past(&self, l: usize, end: usize, mut n: (usize, usize), bend: f64) -> f64 {
        let (_, p, d) = self.legs[l].ends[end];
        let k = self.reach(self.legs[l].turn);
        let (mut long, mut all, mut walked) = (0.0f64, bend, 0.0f64);
        for _ in 0..self.legs.len() {
            let (m, i) = n;
            let far = self.legs[m].ends[1 - i];
            long = long.max(dot3(sub3(far.1, p), d));
            walked += len3(sub3(far.1, self.legs[m].ends[i].1));
            // the inner line of this neighbour is long enough to meet ours
            if walked > 2.0 * k * (all / 2.0).tan().abs() + k {
                break;
            }
            match self.next(m, 1 - i).and_then(|o| self.bend(m, 1 - i, o).map(|b| (o, b))) {
                Some((o, b)) if b > 0.0 && o.0 != l => (n, all) = (o, all + b),
                _ => break,
            }
        }
        long.clamp(0.0, 2.0 * k) + k * num!(relative.factor_on_tolerance.fillet_over_margin)
    }

    // the touching lines: on the faces, or outside of the body where the face ends before them; never inside of it (a step would stay)
    // Beside a narrow facet the line may lie a little off the next one that runs on nearly flat; where the face simply ends before it the
    // round would run out over nothing, in a ridge: refused
    fn touches(&self) -> Result<(), Stop> {
        let net = crate::net_tree::NetTree::new(crate::net::Net { points: self.mesh.points.clone(), triangles: self.mesh.triangles.clone(), empty: 0 });
        for (i, l) in self.legs.iter().enumerate() {
            let c = self.b.edge_curve(EdgeId(l.e as u32)).ok_or_else(|| cannot("an edge that cannot be followed"))?;
            let ps = c.samples(int!(samples.along.fillet_over, usize));
            for p in &ps[1..ps.len() - 1] {
                let Some(q) = self.corners(i, *p) else { continue };
                for (k, q) in q[..2].iter().enumerate() {
                    let n = normal_at(&self.b.faces[l.faces[k]], *q).unwrap_or([0.0; 3]);
                    let hair = self.reach(l.turn) * num!(relative.factor_on_tolerance.fillet_over_hair);
                    let (over, under) = (self.inside(add3(*q, scale3(n, hair))), self.inside(add3(*q, scale3(n, -hair))));
                    if over {
                        return Err(touching(format!("beside edge {} the material rises at {} before the round touches {}: it would leave a step there", l.e, place(*q), words(self.b, l.faces[k]))));
                    }
                    // (the common face is narrower at its corners: the neighbour's round lies there)
                    let far = l.ends.iter().map(|e| len3(sub3(e.1, *p))).fold(f64::MAX, f64::min);
                    let off = !under && net.nearest(*q).is_none_or(|n| n.far > self.reach(l.turn) * num!(relative.factor_on_tolerance.fillet_over_off));
                    if off && (k == 1 || far > 2.0 * self.reach(l.turn)) {
                        return Err(touching(format!("{} ends at {} before the round of edge {} touches it", words(self.b, l.faces[k]), place(*q), l.e)));
                    }
                }
            }
        }
        Ok(())
    }
}

fn straightened(pieces: Vec<PathPiece>) -> Vec<PathPiece> {
    let mut out: Vec<PathPiece> = vec![];
    for p in pieces {
        if let (Some(PathPiece::Line { from, to }), PathPiece::Line { from: a, to: b }) = (out.last().cloned(), &p) {
            let (u, v) = (sub3(to, from), sub3(*b, *a));
            if len3(cross3(u, v)) <= num!(angle.parallel.solids) * len3(u) * len3(v) && dot3(u, v) > 0.0 {
                let n = out.len() - 1;
                out[n] = PathPiece::Line { from, to: *b };
                continue;
            }
        }
        out.push(p);
    }
    out
}

/// Rounds (or chamfers) outer edges together, over short edges and corners between them. The edges are straight or arcs between faces that
/// are straight across them; where several meet at a corner they have a face in common. Refused with the reason and the place; the body is
/// not touched.
pub fn roll_over(body: &Body, edges: &[EdgeId], over: Over) -> Result<RolledOver, Stop> {
    let size = match over { Over::Round(r) => r, Over::Chamfer(s) => s };
    if !(size.is_finite() && size > num!(length.smallest_size.solids_wall)) {
        return Err(stop(Refusal::NotPositive, "the size must be above 0"));
    }
    if let Some(e) = edges.iter().find(|e| e.0 as usize >= body.edges.len()) {
        return Err(stop(Refusal::NoSuchEdge, format!("the body has no edge {}", e.0)));
    }
    let mut list = edges.to_vec();
    list.sort_by_key(|e| e.0);
    list.dedup();
    if list.is_empty() {
        return Err(stop(Refusal::NoSuchEdge, "no edge is named"));
    }
    let at = Around::new(body);
    let rim = Rim::new(&at, &list, over)?;
    if size > rim.size {
        return Err(touching("the size is larger than the body"));
    }
    rim.touches()?;
    let (bars, mitres) = rim.bars()?;
    // all at once; what that way refuses one after the other
    let made = match cut_all(body, &bars, Proof::Near) {
        Ok(c) if c.left.is_empty() => c.change.body,
        _ => {
            let mut now = body.clone();
            for b in &bars {
                now = combine_touching(&now, b, Combine::Cut)?.body;
            }
            now
        }
    };
    let whole = crate::boolean_proof::proved_whole(&made)?;
    let was = body.volume_measured().map_err(|_| cannot("the body cannot be measured"))?.value;
    let volume = was - whole;
    // no more than the bars between the ends of the edges and what they need past them
    let most: f64 = rim.legs.iter().map(|l| {
        let long: f64 = body.edge_curve(EdgeId(l.e as u32)).map_or(0.0, |c| c.samples(16).windows(2).map(|w| len3(sub3(w[1], w[0]))).sum());
        let k = rim.reach(l.turn);
        let corner = 0.5 * k * k * l.turn.sin();
        let area = match over {
            Over::Round(r) => k * r - 0.5 * r * r * l.turn,
            Over::Chamfer(_) => corner,
        };
        area * (long + 4.0 * k)
    }).sum();
    if !(volume > 0.0) || volume > most * num!(relative.result_check.fillet_over) {
        return Err(touching(format!("the round would take away {volume:.3} mm3, more than lies beside these edges ({most:.3})")));
    }
    let faces = (0..made.faces.len()).filter(|f| !body.faces.iter().any(|g| crate::defeature_way::one_surface(&made.faces[*f], g, rim.size))).map(|f| FaceId(f as u32)).collect();
    Ok(RolledOver { body: made, faces, volume, bars: bars.len(), mitres })
}

/// The edges and those they run on into with a corner smaller than `limit` (radians), beside the same face and outer edges like them: what a
/// person means who names one piece of a line that was drawn in short straight ones
pub fn along_small_corners(body: &Body, edges: &[EdgeId], limit: f64) -> Vec<EdgeId> {
    let at = Around::new(body);
    let mut out = edges.to_vec();
    let mut open = edges.to_vec();
    while let Some(e) = open.pop() {
        let Some([Some(f), Some(g)]) = at.uses.get(e.0 as usize) else { continue };
        let Some(c) = body.edge_curve(e) else { continue };
        let (x, y) = body.edge_ends(e, false);
        for (v, t, sign) in [(x, c.cuts[0], -1.0), (y, c.cuts[c.cuts.len() - 1], 1.0)] {
            let Some(d) = unit3(scale3((c.at)(t).1, sign)) else { continue };
            for h in &at.at[v.0 as usize] {
                let [Some(p), Some(q)] = at.uses[h.0 as usize] else { continue };
                if out.contains(h) || ![*f, *g].iter().any(|k| *k == p || *k == q) || edge_convex(&at, *h) != Some(true) {
                    continue;
                }
                let Some(o) = body.edge_curve(*h) else { continue };
                let starts = body.edge_ends(*h, false).0 == v;
                let (t, sign) = if starts { (o.cuts[0], 1.0) } else { (o.cuts[o.cuts.len() - 1], -1.0) };
                let Some(w) = unit3(scale3((o.at)(t).1, sign)) else { continue };
                if len3(cross3(d, w)).atan2(dot3(d, w)) <= limit {
                    out.push(*h);
                    open.push(*h);
                }
            }
        }
    }
    out
}
