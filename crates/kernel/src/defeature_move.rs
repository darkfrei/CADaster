// Moving faces, the sibling of deleting them (defeature.rs): the chosen faces go by a vector, the faces round them stay on their own surfaces and
// grow or shrink until all meet again. A flat face goes along its normal (an offset); the wall of a hole takes the hole along; all faces of a
// pocket, rib or pin: the whole thing travels.
//
// Method: the net of faces, edges and corners stays what it is, only the places are worked out anew. A corner is where the surfaces of its faces meet
// after the move; it is followed there from its old place in small steps, so that it never jumps to another place where the same surfaces meet.
// An edge between a moved and a resting face is carried along as it is where the resting surface runs along the way (a hole in a flat plate: the
// circle stays a circle, to the last digit), stays where it is when the moved surface runs along the way, and is worked out anew else. What would
// turn the net over (an edge that shrinks to nothing, a face that is overtaken) is refused, and every result is proved as in defeature.rs.

use crate::boolean_any::{cannot, touching};
use crate::boolean_any_trim::{with_ends, Skin};
use crate::boolean_pool::{add3, len3, scale3, unit3};
use crate::boxes::{box_of, join, Box3, NOWHERE};
use crate::clear::part_closes;
use crate::defeature::{crossing, loops_of, normal_at, place};
use crate::defeature_way::{cut_back, followed, grows, Way};
use crate::drill::point_in_mesh;
use crate::fillet_chain::Around;
use crate::fillet_general_path::solve3;
use crate::geom::{cross3, dot3, sub3};
use crate::local::{stop, words, Stop};
use crate::model::*;
use crate::refusal::Refusal;
use crate::spline::level;
use std::collections::BTreeSet;
use std::f64::consts::PI;

/// the body with the moved faces. Faces, edges and vertices keep their numbers
#[derive(Clone, Debug, PartialEq)]
pub struct Moved {
    pub body: Body,
    /// by how much the volume grew
    pub volume: f64,
    /// what was moved, in words ("the hole of diameter 6")
    pub what: String,
    /// the faces beside them that changed with it
    pub beside: Vec<FaceId>,
}

/// Moves the faces by the vector. Refused, with the reason and the place, when the faces round them cannot follow; the body is not touched.
/// `NotPositive`: nothing would change (a flat face moved within its own plane, a hole along its own axis)
pub fn move_faces(body: &Body, faces: &[FaceId], by: Vec3) -> Result<Moved, Stop> {
    let chosen: BTreeSet<usize> = faces.iter().map(|f| f.0 as usize).collect();
    if let Some(f) = chosen.iter().find(|f| **f >= body.faces.len()) {
        return Err(stop(Refusal::NoSuchFace, format!("the body has no face {f}")));
    }
    if chosen.is_empty() {
        return Err(stop(Refusal::NoSuchFace, "no face is named"));
    }
    if by.iter().any(|x| !x.is_finite()) {
        return Err(stop(Refusal::NotFinite, "the way is not a number"));
    }
    if chosen.len() == body.faces.len() {
        return Err(stop(Refusal::Unsupported, "these are all faces of the body: move the part itself"));
    }
    let at = Around::new(body);
    let list: Vec<usize> = chosen.iter().copied().collect();
    let what = crate::defeature_words::gone(&at, &list);
    let said = |e: Stop| Stop { refusal: e.refusal, text: format!("{what} cannot be moved: {}", e.text) };
    if list.iter().all(|f| slides(&body.faces[*f].surface, by)) {
        let why = match (&body.faces[list[0]].surface, list.len()) {
            (Surface::Plane { .. }, 1) => "a flat face that goes within its own plane stays the same face",
            (Surface::Cylinder { .. }, 1) => "a round wall that goes along its own axis stays the same wall (its floor is a face of its own)",
            _ => "these faces go along their own surfaces and stay the same",
        };
        return Err(stop(Refusal::NotPositive, format!("nothing would change: {why}")));
    }
    let (made, volume, beside) = Work::new(&at, &chosen, by).and_then(|w| w.done()).map_err(said)?;
    Ok(Moved { body: made, volume, what, beside })
}

/// does the surface stay the same when it goes by this vector
fn slides(s: &Surface, by: Vec3) -> bool {
    let l = len3(by);
    match s {
        Surface::Plane { normal, .. } => dot3(*normal, by).abs() <= num!(angle.parallel.solids) * (1.0 + l),
        Surface::Cylinder { axis, .. } => len3(cross3(*axis, by)) <= num!(angle.parallel.solids) * (1.0 + l),
        _ => l <= num!(length.smallest_size.defeature),
    }
}

fn surface_by(s: &Surface, v: Vec3) -> Option<Surface> {
    let mut s = s.clone();
    match &mut s {
        Surface::Plane { origin, .. } | Surface::Cylinder { origin, .. } | Surface::Cone { origin, .. } | Surface::Sphere { origin, .. } | Surface::Torus { origin, .. } => *origin = add3(*origin, v),
        Surface::Spline(p) => return Some(Surface::Spline(std::sync::Arc::new(p.mapped(&|q| add3(q, v))))),
        Surface::Screw { .. } => return None,
    }
    Some(s)
}

fn edge_by(e: &Edge, v: Vec3) -> Option<Edge> {
    let mut e = e.clone();
    match &mut e {
        Edge::Line { .. } => {}
        Edge::Circle { center, .. } | Edge::Hyperbola { center, .. } | Edge::Arc { center, .. } | Edge::Ellipse { center, .. } | Edge::EllipseArc { center, .. } => *center = add3(*center, v),
        Edge::Parabola { apex, .. } => *apex = add3(*apex, v),
        Edge::Spline { curve, meet, .. } => {
            **curve = curve.mapped(&|q| add3(q, v));
            // (it belongs to two surfaces of which one may have stayed)
            *meet = None;
        }
        Edge::Helix { .. } => return None,
    }
    Some(e)
}

struct Work<'a> {
    at: &'a Around<'a>,
    b: &'a Body,
    by: Vec3,
    moves: Vec<bool>,
    size: f64,
    /// the old body on the new surfaces: edges and corners are filled in one after the other
    now: Body,
}

impl<'a> Work<'a> {
    fn new(at: &'a Around<'a>, chosen: &BTreeSet<usize>, by: Vec3) -> Result<Work<'a>, Stop> {
        let b = at.body;
        let mut now = b.clone();
        now.caps.clear();
        let mut moves = vec![false; b.faces.len()];
        for &f in chosen {
            moves[f] = true;
            now.faces[f].surface = surface_by(&b.faces[f].surface, by).ok_or_else(|| cannot(format!("{} is a twisted wall", words(b, f))))?;
        }
        let whole = box_of(&b.vertices);
        Ok(Work { at, b, by, moves, size: len3(sub3(whole.1, whole.0)).max(num!(length.smallest_size.sheet_app)) + len3(by), now })
    }

    // the faces at a vertex
    fn round(&self, v: usize) -> Vec<usize> {
        let mut f: Vec<usize> = self.at.at[v].iter().flat_map(|e| self.at.uses[e.0 as usize]).flatten().map(|f| f.0 as usize).collect();
        f.sort_unstable();
        f.dedup();
        f
    }

    // the surface of a face after the part k of the way
    fn surface(&self, f: usize, k: f64) -> Surface {
        if !self.moves[f] || k == 0.0 {
            return self.b.faces[f].surface.clone();
        }
        surface_by(&self.b.faces[f].surface, scale3(self.by, k)).unwrap_or_else(|| self.b.faces[f].surface.clone())
    }

    fn corner(&self, v: usize) -> Result<Vec3, Stop> {
        let p = self.b.vertices[v];
        let round = self.round(v);
        let (go, rest): (Vec<usize>, Vec<usize>) = round.iter().partition(|f| self.moves[**f]);
        if go.is_empty() || go.iter().all(|f| slides(&self.b.faces[*f].surface, self.by)) {
            return Ok(p);
        }
        if rest.iter().all(|f| slides(&self.b.faces[*f].surface, self.by)) {
            return Ok(add3(p, self.by));
        }
        if let Some(f) = round.iter().find(|f| !grows(&self.b.faces[**f].surface)) {
            return Err(cannot(format!("{} is a free-form face, and a new edge would have to be found on it", words(self.b, *f))));
        }
        // a moved face that runs smoothly into a resting one cannot leave it
        let smooth = || go.iter().find_map(|f| {
            let n = normal_at(&self.b.faces[*f], p)?;
            rest.iter().find(|g| normal_at(&self.b.faces[**g], p).is_some_and(|m| len3(cross3(n, m)) < num!(angle.parallel.defeature) && dot3(n, m) > 0.0)).map(|g| (*f, *g))
        });
        let lost = |p: Vec3| if let Some((f, g)) = smooth() { self.apart(f, g, p) } else { touching(format!("the corner of {} at {} is lost: the faces do not meet there any more", self.named(&round), place(p))) };
        #[allow(dead_code)] const STEPS: usize = crate::numbers::DEFAULT.samples.along.defeature_steps as usize;
        let mut q = p;
        for k in 1..=int!(samples.along.defeature_steps, usize) {
            let part = k as f64 / int!(samples.along.defeature_steps, usize) as f64;
            let on: Vec<Surface> = round.iter().map(|f| self.surface(*f, part)).collect();
            q = self.meet(v, &round, &on, q, part).ok_or_else(|| lost(q))?;
        }
        // every face of the corner holds it
        let on: Vec<Surface> = round.iter().map(|f| self.surface(*f, 1.0)).collect();
        let old = round.iter().map(|f| crate::step_check::surface_gap(&self.b.faces[*f].surface, p)).fold(0.0, f64::max);
        if let Some(i) = on.iter().position(|s| crate::step_check::surface_gap(s, q) > num!(relative.factor_on_tolerance.defeature_band) * old + num!(length.lies_on.model_turn_round)) {
            return Err(touching(format!("{} would come away from the corner at {} (more than three faces meet there, or one runs smoothly into the next: select that one too)", words(self.b, round[i]), place(q))));
        }
        Ok(q)
    }

    fn apart(&self, go: usize, rest: usize, p: Vec3) -> Stop {
        touching(format!("{} runs smoothly into {}, which does not go along: the two would come apart at {}. Select {} too", words(self.b, go), words(self.b, rest), place(p), words(self.b, rest)))
    }

    fn named(&self, f: &[usize]) -> String {
        f.iter().take(4).map(|f| words(self.b, *f)).collect::<Vec<_>>().join(", ")
    }

    // the place near q where these surfaces meet
    fn meet(&self, v: usize, round: &[usize], on: &[Surface], q: Vec3, part: f64) -> Option<Vec3> {
        let n: Vec<Vec3> = on.iter().map(|s| level(s, q).map(|x| x.1)).collect::<Option<_>>()?;
        let mut best = (0.0, [0; 3]);
        for i in 0..n.len() {
            for j in i + 1..n.len() {
                for k in j + 1..n.len() {
                    let d = dot3(n[i], cross3(n[j], n[k])).abs();
                    if d > best.0 {
                        best = (d, [i, j, k]);
                    }
                }
            }
        }
        let step = len3(self.by) / 8.0 + num!(march.step.defeature_meet) * self.size;
        if best.0 > num!(iterate.residual.defeature) {
            let three = best.1.map(|i| &on[i]);
            let mut x = q;
            for _ in 0..int!(steps.newton.defeature_meet) {
                let l = [level(three[0], x)?, level(three[1], x)?, level(three[2], x)?];
                let d = solve3([l[0].1, l[1].1, l[2].1], [-l[0].0, -l[1].0, -l[2].0])?;
                x = add3(x, d);
                if len3(sub3(x, q)) > num!(march.reach.defeature_meet) * step || !x.iter().all(|c| c.is_finite()) {
                    return None;
                }
                if len3(d) < num!(iterate.residual.chamfer_along) * (1.0 + len3(x)) {
                    break;
                }
            }
            return (three.iter().all(|s| level(s, x).is_some_and(|l| l.0.abs() < num!(iterate.residual.boolean_meet) * (1.0 + len3(x))))).then_some(x);
        }
        // Two surfaces that run smoothly into each other: along their edge, which rests or goes as a whole, to the third
        for e in &self.at.at[v] {
            let [Some(f), Some(g)] = self.at.uses[e.0 as usize].map(|f| f.map(|f| f.0 as usize)) else { continue };
            if self.moves[f] != self.moves[g] || f == g {
                continue;
            }
            let shift = if self.moves[f] { scale3(self.by, part) } else { [0.0; 3] };
            let from_end = self.b.edge_ends(*e, false).1 .0 as usize == v;
            let Some(mut way) = Way::along(self.b, *e, from_end, [&self.b.faces[f].surface, &self.b.faces[g].surface], 2.0 * self.size) else { continue };
            // (hits of the way as it lies: the others are brought to it)
            way.range[0] = way.range[0].max(-2.0 * self.size);
            let back = scale3(shift, -1.0);
            for (i, _) in round.iter().enumerate().filter(|x| *x.1 != f && *x.1 != g) {
                let Some(s) = surface_by(&on[i], back) else { continue };
                let near = way.hits(&s).into_iter().map(|t| add3(way.at(t), shift)).min_by(|a, b| len3(sub3(*a, q)).total_cmp(&len3(sub3(*b, q))));
                if let Some(x) = near.filter(|x| len3(sub3(*x, q)) < num!(march.reach.defeature_meet) * step) {
                    return Some(x);
                }
            }
        }
        // A closed edge has its corner anywhere: the nearest place on both
        let (i, j) = match round {
            [_, _] => (0, 1),
            _ => return None,
        };
        let goes = usize::from(self.moves[round[1]]);
        let start = if part > 0.0 && self.moves[round[goes]] { add3(q, scale3(self.by, 1.0 / 24.0)) } else { q };
        Way::onto([&on[i], &on[j]], start).or_else(|| Way::onto([&on[i], &on[j]], q))
    }

    fn done(mut self) -> Result<(Body, f64, Vec<FaceId>), Stop> {
        let mut far = vec![false; self.b.vertices.len()];
        for v in 0..self.b.vertices.len() {
            if self.at.at[v].is_empty() {
                continue;
            }
            let p = self.corner(v)?;
            far[v] = p != self.b.vertices[v];
            self.now.vertices[v] = p;
        }
        for e in 0..self.b.edges.len() {
            if self.at.uses[e] == [None, None] {
                continue;
            }
            let made = self.edge(EdgeId(e as u32), &far)?;
            if let Some(made) = made {
                self.now.edges[e] = made;
            }
        }
        self.proved()
    }

    // the edge as it is after the move; None: as it was
    fn edge(&self, e: EdgeId, far: &[bool]) -> Result<Option<Edge>, Stop> {
        let old = &self.b.edges[e.0 as usize];
        let (from, to) = self.b.edge_ends(e, false);
        let ends = far[from.0 as usize] || far[to.0 as usize];
        let [Some(f), Some(g)] = self.at.uses[e.0 as usize].map(|f| f.map(|f| f.0 as usize)) else { return Err(cannot("an edge with one face")) };
        let still = |f: usize| slides(&self.b.faces[f].surface, self.by);
        let twisted = || cannot(format!("the edge between {} is a screw line", self.named(&[f, g])));
        // rests, goes as it is, or is worked out anew
        let carrier = match (self.moves[f], self.moves[g]) {
            (false, false) => Some(old.clone()),
            (true, true) if still(f) && still(g) => Some(old.clone()),
            (true, true) => Some(edge_by(old, self.by).ok_or_else(twisted)?),
            (a, _) => {
                let (go, rest) = if a { (f, g) } else { (g, f) };
                if still(go) { Some(old.clone()) } else if still(rest) { Some(edge_by(old, self.by).ok_or_else(twisted)?) } else { None }
            }
        };
        let gone = |p: Vec3| touching(format!("the edge between {} would shrink to nothing or turn over at {}: a face beside it is used up", self.named(&[f, g]), place(p)));
        let (p, q) = (self.now.pos(from), self.now.pos(to));
        let c = self.b.edge_curve(e).ok_or_else(twisted)?;
        let (a, z) = (c.cuts[0], c.cuts[c.cuts.len() - 1]);
        let (t0, t1) = ((c.at)(a), (c.at)(z));
        if let Some(x) = carrier {
            if !ends && x == *old {
                return Ok(None);
            }
            // both ends went as the edge itself did
            let shift = sub3(p, t0.0);
            let whole = len3(sub3(q, add3(t1.0, shift))) < num!(length.same_point.model) && (len3(sub3(shift, self.by)) < num!(length.same_point.model) || len3(shift) < num!(length.same_point.model));
            return match &x {
                Edge::Spline { .. } if !whole => self.spline(e, x, [f, g], &[far[from.0 as usize], far[to.0 as usize]]).map(Some),
                Edge::Line { .. } => {
                    // (a straight edge between resting faces, or carried along, keeps its direction)
                    if from != to && dot3(sub3(q, p), sub3(t1.0, t0.0)) <= 0.0 || len3(sub3(q, p)) < num!(length.same_point.defeature_spot) {
                        return Err(gone(p));
                    }
                    Ok(Some(Edge::Line { from, to }))
                }
                _ if whole => Ok(Some(with_ends(x, from, to))),
                x => {
                    let x = with_ends(x.clone(), from, to);
                    self.turned(e, &x, gone(p))?;
                    Ok(Some(x))
                }
            };
        }
        // where both surfaces meet now
        if let Some(h) = [f, g].into_iter().find(|h| !grows(&self.b.faces[*h].surface)) {
            return Err(cannot(format!("{} is a free-form face, and its edge would have to be found anew", words(self.b, h))));
        }
        let side = |b: &Body, p: Vec3| -> Option<Vec3> { Some(cross3(normal_at(&b.faces[f], p)?, normal_at(&b.faces[g], p)?)) };
        let was = side(self.b, t0.0).map_or(0.0, |x| dot3(x, unit3(t0.1).unwrap_or([0.0; 3])));
        if was.abs() < num!(length.lies_on.chamfer) {
            let (go, rest) = if self.moves[f] { (f, g) } else { (g, f) };
            return Err(self.apart(go, rest, t0.0));
        }
        let d = side(&self.now, p).and_then(unit3).map(|x| scale3(x, was.signum())).ok_or_else(|| gone(p))?;
        let on = [&self.now.faces[f].surface, &self.now.faces[g].surface];
        let way = Way::between(on, p, d, 3.0 * self.size).ok_or_else(|| gone(p))?;
        let made = match &way.exact {
            Some(x) => with_ends(x.clone(), from, to),
            None => followed(&self.now, [f, g], (from, p), (to, q), d, self.size)?,
        };
        if matches!(made, Edge::Line { .. }) && (dot3(sub3(q, p), d) <= 0.0 || len3(sub3(q, p)) < num!(length.same_point.defeature_spot)) {
            return Err(gone(p));
        }
        self.turned(e, &made, gone(p))?;
        Ok(Some(made))
    }

    // does an arc still go the way it went: not once round the other way, not backwards
    fn turned(&self, e: EdgeId, made: &Edge, gone: Stop) -> Result<(), Stop> {
        let mut b = Body::empty();
        b.vertices = self.now.vertices.clone();
        let id = b.push_edge(made.clone());
        let (Some(was), Some(now)) = (self.b.edge_curve(e), b.edge_curve(id)) else { return Err(gone) };
        let sweep = |c: &crate::sphere_torus::EdgeCurve| (c.cuts[c.cuts.len() - 1] - c.cuts[0]).abs();
        let round = matches!(made, Edge::Arc { .. } | Edge::EllipseArc { .. } | Edge::Circle { .. } | Edge::Ellipse { .. });
        let long: f64 = now.samples(8).windows(2).map(|w| len3(sub3(w[1], w[0]))).sum();
        if long < num!(length.zero_edge.defeature_spot) || (round && (sweep(&was) - sweep(&now)).abs() > PI) {
            return Err(gone);
        }
        Ok(())
    }

    // a free-form edge with new ends: cut back, or followed anew
    fn spline(&self, e: EdgeId, carrier: Edge, [f, g]: [usize; 2], far: &[bool; 2]) -> Result<Edge, Stop> {
        let (from, to) = self.b.edge_ends(e, false);
        let (p, q) = (self.now.pos(from), self.now.pos(to));
        let mut b = Body::empty();
        b.vertices = self.now.vertices.clone();
        let id = b.push_edge(carrier);
        // cut back at the ends that moved along it
        let mut ok = true;
        for (at_end, x) in [(false, p), (true, q)] {
            if !far[usize::from(at_end)] {
                continue;
            }
            match cut_back(&b, id, x, at_end) {
                Some(cut) => b.edges[id.0 as usize] = cut,
                None => ok = false,
            }
        }
        if ok {
            return Ok(with_ends(b.edges.swap_remove(id.0 as usize), from, to));
        }
        if let Some(h) = [f, g].into_iter().find(|h| !grows(&self.b.faces[*h].surface)) {
            return Err(cannot(format!("the free-form edge between {} and {} cannot be made longer", words(self.b, f), words(self.b, h))));
        }
        let c = self.b.edge_curve(e).ok_or_else(|| cannot("an edge that cannot be followed"))?;
        let d = unit3((c.at)(c.cuts[0]).1).ok_or_else(|| cannot("an edge without a direction"))?;
        followed(&self.now, [f, g], (from, p), (to, q), d, self.size)
    }

    // ---------------------------------------------------------------------------------------
    // the proof: as in defeature.rs, of the faces that changed

    fn proved(self) -> Result<(Body, f64, Vec<FaceId>), Stop> {
        let (b, r) = (self.b, &self.now);
        let bad = |t: &str| touching(format!("the faces do not close to a sound body ({t})"));
        r.check_quick().map_err(|_| bad("their edges do not pair"))?;
        let edge_new = |e: EdgeId| -> bool {
            let (x, y) = b.edge_ends(e, false);
            b.edges[e.0 as usize] != r.edges[e.0 as usize] || b.pos(x) != r.pos(x) || b.pos(y) != r.pos(y)
        };
        let news: Vec<FaceId> = (0..b.faces.len()).filter(|f| b.faces[*f].surface != r.faces[*f].surface || loops_of(&b.faces[*f]).flatten().any(|u| edge_new(u.0))).map(|f| FaceId(f as u32)).collect();
        if news.is_empty() {
            return Err(stop(Refusal::NotPositive, "nothing would change"));
        }
        let old: f64 = news.iter().filter_map(|f| crate::step_check::check_face(b, f.0 as usize, num!(length.contact.spline_far)).ok()).fold(0.0, f64::max);
        let tol = 1.5 * old + 20.0 * num!(length.lies_on.boolean_fit);
        for f in &news {
            let f = f.0 as usize;
            if !matches!(r.faces[f].surface, Surface::Screw { .. }) {
                crate::step_check::check_face(r, f, tol).map_err(|x| touching(format!("{} is turned over or torn ({})", words(b, f), x.1)))?;
            }
            self.outlines(f)?;
        }
        let near = Around::new(r);
        let chord = (num!(mesh.chord.defeature_proved) * self.size).clamp(num!(mesh.chord.defeature_proved_2), num!(mesh.chord.defeature_proved_4));
        let mut room: Box3 = news.iter().fold(NOWHERE, |x, f| join(&x, &near.boxes()[f.0 as usize]));
        // (an old place counts too: nothing may be left behind there)
        for f in news.iter().filter(|f| self.moves[f.0 as usize]) {
            room = join(&room, &self.at.boxes()[f.0 as usize]);
        }
        if let Some(first) = crossing(&near, &news, &room, chord) {
            // (round faces of coarse triangles may seem to cross: once more, finer)
            let (f, g, p) = match crossing(&near, &news, &room, chord / 8.0) {
                Some(x) => x,
                None if chord < num!(mesh.chord.defeature_proved_3) => first,
                None => return self.closed(&near, &news, chord),
            };
            return Err(touching(format!("{} would run into {} at {}", words(b, f), words(b, g), place(p))));
        }
        self.closed(&near, &news, chord)
    }

    fn closed(&self, near: &Around, news: &[FaceId], chord: f64) -> Result<(Body, f64, Vec<FaceId>), Stop> {
        let (b, r) = (self.b, &self.now);
        let bad = |t: &str| touching(format!("the faces do not close to a sound body ({t})"));
        if r.has_screw() {
            let m = r.mesh(chord);
            if m.triangles.is_empty() || !crate::clear::closed(&m) {
                return Err(bad("its triangles do not close"));
            }
        } else if !part_closes(near, news, chord) {
            return Err(bad("its triangles do not close"));
        }
        // the formulas against the triangles (each face seen from a place of its own: far from it a hair of a round border counts for much)
        let own = |f: u32| r.pos(r.edge_ends(r.faces[f as usize].outer[0].0, false).0);
        let from = r.pos(r.edge_ends(r.faces[news[0].0 as usize].outer[0].0, false).0);
        let flat = r.mesh_part(chord, news).map_err(|_| bad("a face cannot be meshed"))?;
        let mut flux = vec![(0.0, 0.0); r.faces.len()];
        for (t, f) in flat.triangles.iter().zip(&flat.face_of) {
            let c = own(*f);
            let [p, q, s] = t.map(|i| sub3(flat.points[i as usize], c));
            let x = cross3(sub3(q, p), sub3(s, p));
            let e: &mut (f64, f64) = &mut flux[*f as usize];
            *e = (e.0 + dot3(p, x) / 6.0, e.1 + 0.5 * len3(x));
        }
        for f in news {
            let Some((v, _)) = r.face_flux_at(f.0 as usize, own(f.0)) else { continue };
            let m = flux[f.0 as usize];
            if (v / 3.0 - m.0).abs() > num!(relative.result_check.defeature_proved_2) * chord * m.1 + num!(relative.result_check.defeature_proved) {
                return Err(bad(&format!("{} is not bounded as it should be", words(b, f.0 as usize))));
            }
        }
        // hollows inside: none may have come out of the material, or into it
        let groups = r.shell_groups();
        if groups.len() > 1 {
            let mesh = |body: &Body, g: &[usize]| body.mesh_part(chord, &g.iter().map(|f| FaceId(*f as u32)).collect::<Vec<_>>()).map_err(|_| bad("a face cannot be meshed"));
            let changed = |g: &Vec<usize>| g.iter().any(|f| news.contains(&FaceId(*f as u32)));
            for g in groups.iter().filter(|g| changed(g)) {
                let (now, was) = (mesh(r, g)?, mesh(b, g)?);
                for h in groups.iter().filter(|h| h[0] != g[0]) {
                    let first = |b: &Body, g: &[usize]| b.pos(b.edge_ends(b.faces[g[0]].outer[0].0, false).0);
                    let (p, q) = (first(r, h), first(b, h));
                    let (x, y) = (first(r, g), first(b, g));
                    let other = [mesh(r, h)?, mesh(b, h)?];
                    if point_in_mesh(&now, p) != point_in_mesh(&was, q) || point_in_mesh(&other[0], x) != point_in_mesh(&other[1], y) {
                        return Err(touching(format!("a hollow inside of the body would come out of the material at {}", place(p))));
                    }
                }
            }
        }
        let volume = if r.has_screw() {
            r.volume() - b.volume()
        } else {
            r.volume_change_of(b, &[news.to_vec(), news.to_vec()], from).map_err(|_| cannot("the change cannot be measured"))?.value
        };
        let whole = if r.has_screw() { r.volume() } else { r.volume_measured().map_err(|_| cannot("the result cannot be measured"))?.value };
        if !(whole > 0.0) || !volume.is_finite() {
            return Err(stop(Refusal::Empty, "nothing would be left of the body"));
        }
        Ok((r.clone(), volume, news.iter().copied().filter(|f| !self.moves[f.0 as usize]).collect()))
    }

    // the outlines of a face do not cross each other, and its holes lie inside of it (a hole that is carried over the rim, or into another one)
    fn outlines(&self, f: usize) -> Result<(), Stop> {
        let r = &self.now;
        if loops_of(&r.faces[f]).map(Vec::len).sum::<usize>() < 2 || !grows(&r.faces[f].surface) {
            return Ok(());
        }
        let skin = Skin::new(r, f, &[])?;
        // each outline as a chain of points without jumps
        let chains: Vec<Vec<[f64; 2]>> = skin.rims.iter().map(|l| {
            let mut ps: Vec<[f64; 2]> = Vec::new();
            for x in l {
                let mut uv = x.uv.clone();
                if x.rev {
                    uv.reverse();
                }
                for q in uv {
                    let q = ps.last().map_or(q, |o| skin.beside(q, *o));
                    if ps.last() != Some(&q) {
                        ps.push(q);
                    }
                }
            }
            ps
        }).collect();
        let side = |a: [f64; 2], b: [f64; 2], c: [f64; 2]| (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
        let cross = |a: [f64; 2], b: [f64; 2], c: [f64; 2], d: [f64; 2]| {
            if (0..2).any(|k| a[k].max(b[k]) < c[k].min(d[k]) || c[k].max(d[k]) < a[k].min(b[k])) {
                return false;
            }
            let hair = num!(relative.factor_on_tolerance.defeature_hits) * ((b[0] - a[0]).hypot(b[1] - a[1]) * (d[0] - c[0]).hypot(d[1] - c[1]));
            let (p, q, s, t) = (side(a, b, c), side(a, b, d), side(c, d, a), side(c, d, b));
            p.abs().min(q.abs()).min(s.abs()).min(t.abs()) > hair && (p > 0.0) != (q > 0.0) && (s > 0.0) != (t > 0.0)
        };
        let over = |p: Vec3| touching(format!("an outline of {} would run over another one at {}", words(self.b, f), place(p)));
        let spot = |i: usize| skin.rims[i][0].ps[0];
        for (i, x) in chains.iter().enumerate() {
            for (j, y) in chains.iter().enumerate().skip(i) {
                for (m, a) in x.windows(2).enumerate() {
                    for (n, c) in y.windows(2).enumerate() {
                        if i == j && n <= m + 1 {
                            continue;
                        }
                        // (the copy of the outline that lies beside, on a surface that closes)
                        let near = skin.beside(c[0], a[0]);
                        let c1 = [near[0] + c[1][0] - c[0][0], near[1] + c[1][1] - c[0][1]];
                        if cross(a[0], a[1], near, c1) {
                            return Err(over(spot(j)));
                        }
                    }
                }
            }
        }
        // holes in a flat face: inside the outer outline, not inside each other
        if matches!(r.faces[f].surface, Surface::Plane { .. }) {
            let holds = |poly: &[[f64; 2]], q: [f64; 2]| (0..poly.len()).filter(|&i| { let (a, b) = (poly[i], poly[(i + 1) % poly.len()]); (a[1] > q[1]) != (b[1] > q[1]) && q[0] < a[0] + (q[1] - a[1]) / (b[1] - a[1]) * (b[0] - a[0]) }).count() % 2 == 1;
            for (i, x) in chains.iter().enumerate().skip(1) {
                if !holds(&chains[0], x[0]) {
                    return Err(touching(format!("the hole in {} would leave it at {}", words(self.b, f), place(spot(i)))));
                }
                for (j, y) in chains.iter().enumerate().skip(1) {
                    if i != j && holds(y, x[0]) {
                        return Err(over(spot(i)));
                    }
                }
            }
        }
        Ok(())
    }
}
