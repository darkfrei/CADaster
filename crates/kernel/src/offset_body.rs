//! A body whose faces all go by a distance along their normals (outwards above 0, each its own), and the hollow body made with it.
//!
//! The net of faces, edges and corners stays what it is, as in defeature_move.rs; only the places are worked out anew. An edge between two
//! faces that meet at an angle is where the two moved surfaces meet; an edge where one face runs smoothly into the next (and the seam of a
//! round face) goes along the common normal. So the corners of the new body are sharp where those of the old one are; the distance between
//! the two bodies is nowhere smaller than asked.
//!
//! What gets too small vanishes: a round whose radius is used up, a narrow chamfer that would turn over. Such a face is taken out first
//! (defeature.rs), its neighbours grow together. What cannot be done so is refused with the place, and every result is proved.
use crate::boolean_any::{cannot, touching};
use crate::boolean_any_trim::with_ends;
use crate::boolean_pool::{add3, len3, scale3, unit3};
use crate::boxes::{box_of, join, Box3, NOWHERE};
use crate::defeature::{crossing, delete_faces, normal_at, place};
use crate::defeature_way::{followed, grows, Way};
use crate::fillet_chain::Around;
use crate::fillet_general_path::solve3;
use crate::geom::{cross3, dot3, sub3};
use crate::local::{stop, words, Source, Stop};
use crate::model::*;
use crate::net::Net;
use crate::net_tree::NetTree;
use crate::refusal::Refusal;
use crate::spline::level;
use std::f64::consts::PI;

/// a body with moved faces, and which face of the old one every face was
#[derive(Clone, Debug)]
pub struct Thickened {
    pub body: Body,
    pub faces: Vec<u32>,
    /// faces of the old body that vanished: they were too small for the distance
    pub gone: Vec<u32>,
}

// why it did not work, and the faces whose edges turned over
struct Fault {
    stop: Stop,
    over: Vec<usize>,
}

impl From<Stop> for Fault {
    fn from(stop: Stop) -> Fault {
        Fault { stop, over: vec![] }
    }
}

fn surface_off(f: &Face, d: f64) -> Option<Surface> {
    let s = if f.outward { d } else { -d };
    let some = |r: f64| (r > num!(length.smallest_size.solids_at_tip)).then_some(r);
    Some(match &f.surface {
        Surface::Plane { origin, normal } => Surface::Plane { origin: add3(*origin, scale3(*normal, s)), normal: *normal },
        Surface::Cylinder { origin, axis, radius } => Surface::Cylinder { origin: *origin, axis: *axis, radius: some(radius + s)? },
        // (a line that goes square to itself: the tip goes along the axis)
        Surface::Cone { origin, axis, radius, half_angle } => Surface::Cone { origin: add3(*origin, scale3(*axis, -s / half_angle.sin())), axis: *axis, radius: *radius, half_angle: *half_angle },
        Surface::Sphere { origin, axis, radius } => Surface::Sphere { origin: *origin, axis: *axis, radius: some(radius + s)? },
        Surface::Torus { origin, axis, major, minor } => Surface::Torus { origin: *origin, axis: *axis, major: *major, minor: some(minor + s)? },
        Surface::Spline(_) | Surface::Screw { .. } => return None,
    })
}

struct Work<'a> {
    at: &'a Around<'a>,
    b: &'a Body,
    by: &'a [f64],
    size: f64,
    /// where the two faces of an edge run into each other
    smooth: Vec<bool>,
    now: Body,
}

impl<'a> Work<'a> {
    fn new(at: &'a Around<'a>, by: &'a [f64]) -> Result<Work<'a>, Fault> {
        let b = at.body;
        let mut now = b.clone();
        now.caps.clear();
        for (f, d) in by.iter().enumerate().filter(|x| *x.1 != 0.0) {
            now.faces[f].surface = surface_off(&b.faces[f], *d).ok_or_else(|| match b.faces[f].surface {
                Surface::Spline(_) => cannot(format!("{} is a free-form face: a face beside it at the same distance has no exact form, and is not built yet", words(b, f))),
                Surface::Screw { .. } => cannot(format!("{} is a twisted wall", words(b, f))),
                _ => touching(format!("the radius of {} is used up by {} mm", words(b, f), d.abs())),
            })?;
        }
        let whole = box_of(&b.vertices);
        let size = len3(sub3(whole.1, whole.0)).max(num!(length.smallest_size.sheet_app)) + by.iter().fold(0.0, |m: f64, d| m.max(d.abs()));
        let mut w = Work { at, b, by, size, smooth: vec![false; b.edges.len()], now };
        for e in 0..b.edges.len() {
            let Some([f, g]) = w.sides(e) else { continue };
            w.smooth[e] = f == g || w.runs_on(e, f, g);
            if w.smooth[e] && by[f] != by[g] {
                let p = b.pos(b.edge_ends(EdgeId(e as u32), false).0);
                let (rests, goes) = if by[f] == 0.0 { (f, g) } else { (g, f) };
                return Err(touching(format!("{} runs smoothly into {}: the two cannot go by different distances, they would come apart at {}. Leave both open or neither, or make the round afterwards", words(b, rests), words(b, goes), place(p))).into());
            }
        }
        Ok(w)
    }

    fn sides(&self, e: usize) -> Option<[usize; 2]> {
        match self.at.uses[e] {
            [Some(f), Some(g)] => Some([f.0 as usize, g.0 as usize]),
            _ => None,
        }
    }

    fn runs_on(&self, e: usize, f: usize, g: usize) -> bool {
        let Some(c) = self.b.edge_curve(EdgeId(e as u32)) else { return false };
        c.samples(4).iter().all(|p| {
            let (Some(n), Some(m)) = (normal_at(&self.b.faces[f], *p), normal_at(&self.b.faces[g], *p)) else { return false };
            dot3(n, m) > 0.0 && len3(cross3(n, m)) < num!(angle.parallel.model_side_of_face)
        })
    }

    fn surface(&self, f: usize, k: f64) -> Option<Surface> {
        if self.by[f] == 0.0 || k == 0.0 { Some(self.b.faces[f].surface.clone()) } else { surface_off(&self.b.faces[f], self.by[f] * k) }
    }

    fn round(&self, v: usize) -> Vec<usize> {
        let mut f: Vec<usize> = self.at.at[v].iter().flat_map(|e| self.at.uses[e.0 as usize]).flatten().map(|f| f.0 as usize).collect();
        f.sort_unstable();
        f.dedup();
        f
    }

    // a smooth edge gone along the normal; its ends keep their numbers
    fn beside(&self, e: usize) -> Option<Edge> {
        let [f, _] = self.sides(e)?;
        let d = self.by[f];
        let old = &self.b.edges[e];
        if d == 0.0 {
            return Some(old.clone());
        }
        let moved = |center: Vec3, axis: Vec3, radius: f64| -> Option<(Vec3, f64)> {
            // the same height and the same way outwards all along it
            let c = self.b.edge_curve(EdgeId(e as u32))?;
            let all: Vec<(f64, f64)> = c.samples(6).iter().map(|p| { let n = normal_at(&self.b.faces[f], *p)?; Some((dot3(n, axis), dot3(n, scale3(sub3(*p, center), 1.0 / radius)))) }).collect::<Option<_>>()?;
            let (h, r) = all[0];
            let near = num!(angle.parallel.model_side_of_face);
            let r = radius + d * r;
            (all.iter().all(|x| (x.0 - h).abs() < near && (x.1 - all[0].1).abs() < near) && r > num!(length.smallest_size.solids_at_tip)).then(|| (add3(center, scale3(axis, d * h)), r))
        };
        match old {
            Edge::Line { .. } => Some(old.clone()),
            Edge::Circle { center, axis, radius, vertex } => moved(*center, *axis, *radius).map(|(center, radius)| Edge::Circle { center, axis: *axis, radius, vertex: *vertex }),
            Edge::Arc { from, to, center, axis, radius } => moved(*center, *axis, *radius).map(|(center, radius)| Edge::Arc { from: *from, to: *to, center, axis: *axis, radius }),
            _ => None,
        }
    }

    fn corner(&self, v: usize) -> Result<Vec3, Fault> {
        let p = self.b.vertices[v];
        let round = self.round(v);
        if round.iter().all(|f| self.by[*f] == 0.0) {
            return Ok(p);
        }
        let named = || round.iter().take(4).map(|f| words(self.b, *f)).collect::<Vec<_>>().join(", ");
        let lost = |q: Vec3| Fault::from(touching(format!("the corner of {} at {} is lost: the moved faces do not meet there any more", named(), place(q))));
        let n: Vec<Vec3> = round.iter().map(|f| normal_at(&self.b.faces[*f], p)).collect::<Option<_>>().ok_or_else(|| lost(p))?;
        let mut q = None;
        if n.iter().all(|m| len3(cross3(*m, n[0])) < num!(angle.parallel.model_side_of_face) && dot3(*m, n[0]) > 0.0) && round.iter().all(|f| self.by[*f] == self.by[round[0]]) {
            q = Some(add3(p, scale3(n[0], self.by[round[0]])));
        }
        // along an edge that goes with its faces, to where the others are now
        for e in self.at.at[v].iter().map(|e| e.0 as usize).filter(|e| self.smooth[*e]) {
            if q.is_some() {
                break;
            }
            let (Some([f, g]), Some(new)) = (self.sides(e), self.beside(e)) else { continue };
            let Some(m) = normal_at(&self.b.faces[f], p) else { continue };
            let from = add3(p, scale3(m, self.by[f]));
            let Some(d) = self.b.edge_curve(EdgeId(e as u32)).and_then(|c| { let t = if self.b.edge_ends(EdgeId(e as u32), false).0 .0 as usize == v { c.cuts[0] } else { c.cuts[c.cuts.len() - 1] }; unit3((c.at)(t).1) }) else { continue };
            let reach = 4.0 * self.size;
            for d in [d, scale3(d, -1.0)] {
                let Some(way) = Way::line(&new, from, d, reach) else { continue };
                for h in round.iter().filter(|h| **h != f && **h != g) {
                    let s = &self.now.faces[*h].surface;
                    let hit = way.hits(s).into_iter().map(|t| way.at(t)).chain(level(s, from).filter(|l| l.0.abs() < num!(iterate.residual.boolean)).map(|_| from)).min_by(|a, b| len3(sub3(*a, from)).total_cmp(&len3(sub3(*b, from))));
                    if let Some(x) = hit.filter(|x| q.is_none_or(|y| len3(sub3(*x, from)) < len3(sub3(y, from)))) {
                        q = Some(x);
                    }
                }
            }
        }
        let q = match q {
            Some(q) => q,
            None => {
                let steps = int!(samples.along.defeature_steps, usize);
                let mut q = p;
                for k in 1..=steps {
                    let on: Vec<Surface> = round.iter().map(|f| self.surface(*f, k as f64 / steps as f64)).collect::<Option<_>>().ok_or_else(|| lost(q))?;
                    q = self.meet(&on, q).ok_or_else(|| lost(q))?;
                }
                q
            }
        };
        if let Some(f) = round.iter().find(|f| crate::step_check::surface_gap(&self.now.faces[**f].surface, q) > num!(length.lies_on.model_side_along)) {
            return Err(touching(format!("{} would come away from the corner at {}: more than three faces meet there, and moved they do not go through one point any more", words(self.b, *f), place(q))).into());
        }
        Ok(q)
    }

    // where the surfaces meet near q: three of them that stand most squarely to each other, or two
    fn meet(&self, on: &[Surface], q: Vec3) -> Option<Vec3> {
        let n: Vec<Vec3> = on.iter().map(|s| level(s, q).map(|x| x.1)).collect::<Option<_>>()?;
        let mut best = (num!(iterate.residual.defeature), None);
        for i in 0..n.len() {
            for j in i + 1..n.len() {
                for k in j + 1..n.len() {
                    let d = dot3(n[i], cross3(n[j], n[k])).abs();
                    if d > best.0 {
                        best = (d, Some([i, j, k]));
                    }
                }
            }
        }
        let Some(three) = best.1 else {
            return if on.len() == 2 { Way::onto([&on[0], &on[1]], q) } else { None };
        };
        let mut x = q;
        for _ in 0..int!(steps.newton.defeature_meet) {
            let l = [level(&on[three[0]], x)?, level(&on[three[1]], x)?, level(&on[three[2]], x)?];
            let d = solve3([l[0].1, l[1].1, l[2].1], [-l[0].0, -l[1].0, -l[2].0])?;
            x = add3(x, d);
            if len3(sub3(x, q)) > self.size || !x.iter().all(|c| c.is_finite()) {
                return None;
            }
            if len3(d) < num!(iterate.residual.chamfer_along) * (1.0 + len3(x)) {
                break;
            }
        }
        three.iter().all(|i| level(&on[*i], x).is_some_and(|l| l.0.abs() < num!(iterate.residual.boolean_meet) * (1.0 + len3(x)))).then_some(x)
    }

    // the edge as it is now; Err: it cannot be found; Ok(None): it turned over or shrank to nothing
    fn edge(&self, e: usize) -> Result<Option<Edge>, Fault> {
        let id = EdgeId(e as u32);
        let [f, g] = self.sides(e).ok_or_else(|| cannot("an edge with one face"))?;
        let (from, to) = self.b.edge_ends(id, false);
        let (p, q) = (self.now.pos(from), self.now.pos(to));
        let c = self.b.edge_curve(id).ok_or_else(|| cannot("an edge that cannot be followed"))?;
        let (t0, t1) = ((c.at)(c.cuts[0]), (c.at)(c.cuts[c.cuts.len() - 1]));
        let made = if self.by[f] == 0.0 && self.by[g] == 0.0 {
            with_ends(self.b.edges[e].clone(), from, to)
        } else if self.smooth[e] {
            self.beside(e).ok_or_else(|| cannot(format!("the edge in which {} runs into {} has no exact form beside it", words(self.b, f), words(self.b, g))))?
        } else {
            let side = |b: &Body, p: Vec3| -> Option<Vec3> { Some(cross3(normal_at(&b.faces[f], p)?, normal_at(&b.faces[g], p)?)) };
            let was = side(self.b, t0.0).zip(unit3(t0.1)).map_or(0.0, |x| dot3(x.0, x.1));
            let d = side(&self.now, p).and_then(unit3).map(|x| scale3(x, was.signum())).ok_or_else(|| touching(format!("{} and {} do not cross any more at {}", words(self.b, f), words(self.b, g), place(p))))?;
            if let Some(h) = [f, g].into_iter().find(|h| !grows(&self.b.faces[*h].surface)) {
                return Err(cannot(format!("{} is a free-form face, and its edge would have to be found anew", words(self.b, h))).into());
            }
            let on = [&self.now.faces[f].surface, &self.now.faces[g].surface];
            let Some(way) = Way::between(on, p, d, 3.0 * self.size) else { return Ok(None) };
            match &way.exact {
                Some(x) => with_ends(x.clone(), from, to),
                None => followed(&self.now, [f, g], (from, p), (to, q), d, self.size)?,
            }
        };
        if from != to && matches!(made, Edge::Line { .. }) && (dot3(sub3(q, p), sub3(t1.0, t0.0)) <= 0.0 || len3(sub3(q, p)) < num!(length.same_point.defeature_spot)) {
            return Ok(None);
        }
        // an arc goes the way it went: not once round the other way
        let mut one = Body::empty();
        one.vertices = self.now.vertices.clone();
        let new = one.push_edge(made.clone());
        let Some(now) = one.edge_curve(new) else { return Ok(None) };
        let sweep = |c: &crate::sphere_torus::EdgeCurve| (c.cuts[c.cuts.len() - 1] - c.cuts[0]).abs();
        let long: f64 = now.samples(8).windows(2).map(|w| len3(sub3(w[1], w[0]))).sum();
        let bent = matches!(made, Edge::Arc { .. } | Edge::EllipseArc { .. });
        if long < num!(length.zero_edge.defeature_spot) || (bent && (sweep(&c) - sweep(&now)).abs() > PI) {
            return Ok(None);
        }
        Ok(Some(made))
    }

    fn done(mut self) -> Result<Body, Fault> {
        for v in 0..self.b.vertices.len() {
            if !self.at.at[v].is_empty() {
                self.now.vertices[v] = self.corner(v)?;
            }
        }
        let mut over = vec![0; self.b.faces.len()];
        let mut spot = None;
        for e in 0..self.b.edges.len() {
            let Some([f, g]) = self.sides(e) else { continue };
            match self.edge(e)? {
                Some(x) => self.now.edges[e] = x,
                None => {
                    (over[f], over[g]) = (over[f] + 1, over[g] + 1);
                    spot.get_or_insert((f, g, self.now.pos(self.b.edge_ends(EdgeId(e as u32), false).0)));
                }
            }
        }
        if let Some((f, g, p)) = spot {
            let most = over.iter().copied().max().unwrap_or(0);
            let faces = if most >= 2 { (0..over.len()).filter(|i| over[*i] == most).collect() } else { vec![] };
            return Err(Fault { stop: touching(format!("the edge between {} and {} would shrink to nothing or turn over at {}: there is no room for this distance", words(self.b, f), words(self.b, g), place(p))), over: faces });
        }
        self.proved()?;
        Ok(self.now)
    }

    fn proved(&self) -> Result<(), Fault> {
        let (b, r) = (self.b, &self.now);
        let bad = |t: String| Fault::from(touching(format!("the moved faces do not close to a sound body ({t})")));
        r.check_quick().map_err(|_| bad("their edges do not pair".into()))?;
        let news: Vec<FaceId> = (0..b.faces.len()).map(|f| FaceId(f as u32)).collect();
        for f in 0..b.faces.len() {
            crate::step_check::check_face(r, f, 20.0 * num!(length.lies_on.boolean_fit)).map_err(|x| bad(format!("{}: {}", words(b, f), x.1)))?;
        }
        let near = Around::new(r);
        let chord = (num!(mesh.chord.defeature_proved) * self.size).clamp(num!(mesh.chord.defeature_proved_2), num!(mesh.chord.defeature_proved_4));
        let room: Box3 = near.boxes().iter().fold(NOWHERE, |x, y| join(&x, y));
        if crossing(&near, &news, &room, chord).is_some() {
            // (round faces of coarse triangles may seem to cross: once more, finer)
            if let Some((f, g, p)) = crossing(&near, &news, &room, chord / 8.0) {
                return Err(touching(format!("{} would run into {} at {}", words(b, f), words(b, g), place(p))).into());
            }
        }
        crate::boolean_proof::proved_whole(r).map_err(|e| bad(e.text))?;
        Ok(())
    }
}

/// Every face goes by its distance along its normal, outwards above 0 (`by`: one for every face; 0: it rests). Refused, with the reason and
/// the place, where the faces do not close any more; the body is not touched.
pub fn thickened(body: &Body, by: &[f64]) -> Result<Thickened, Stop> {
    if by.len() != body.faces.len() || by.iter().any(|d| !d.is_finite()) {
        return Err(stop(Refusal::NotFinite, "every face needs a distance"));
    }
    if by.iter().all(|d| *d == 0.0) {
        return Err(stop(Refusal::NotPositive, "no face goes anywhere"));
    }
    let mut now = Thickened { body: body.clone(), faces: (0..body.faces.len() as u32).collect(), gone: vec![] };
    let of = |now: &Thickened| -> Vec<f64> { now.faces.iter().map(|f| by[*f as usize]).collect() };
    let without = |now: &Thickened, faces: &[usize]| -> Result<Thickened, Stop> {
        let c = delete_faces(&now.body, &faces.iter().map(|f| FaceId(*f as u32)).collect::<Vec<_>>())?.change;
        let mut gone = now.gone.clone();
        gone.extend(faces.iter().map(|f| now.faces[*f]));
        let faces = c.faces.iter().map(|s| if let Source::Old(i) = s { Ok(now.faces[*i as usize]) } else { Err(cannot("a face of no origin")) }).collect::<Result<_, _>>()?;
        Ok(Thickened { body: c.body, faces, gone })
    };
    // rounds whose radius is used up
    let d = of(&now);
    let at = Around::new(&now.body);
    let used: Vec<usize> = (0..d.len()).filter(|&f| {
        let face = &now.body.faces[f];
        let round = matches!(face.surface, Surface::Cylinder { .. } | Surface::Sphere { .. } | Surface::Torus { .. });
        // (a round, not a pin: it runs smoothly into another face)
        round && surface_off(face, d[f]).is_none() && at.uses.iter().enumerate().any(|(e, u)| match u {
            [Some(a), Some(b)] if a != b && (a.0 as usize == f || b.0 as usize == f) => now.body.edge_curve(EdgeId(e as u32)).is_some_and(|c| c.samples(2).iter().all(|p| {
                normal_at(&now.body.faces[a.0 as usize], *p).zip(normal_at(&now.body.faces[b.0 as usize], *p)).is_some_and(|(n, m)| dot3(n, m) > 0.0 && len3(cross3(n, m)) < num!(angle.parallel.model_side_of_face))
            })),
            _ => false,
        })
    }).collect();
    drop(at);
    if !used.is_empty() {
        now = without(&now, &used).map_err(|e| Stop { refusal: e.refusal, text: format!("the rounds smaller than the distance cannot be left out: {}", e.text) })?;
    }
    for _ in 0..int!(limit.most.offset_gone) {
        let d = of(&now);
        let at = Around::new(&now.body);
        match Work::new(&at, &d).and_then(Work::done) {
            Ok(b) => {
                now.body = b;
                return Ok(now);
            }
            Err(e) => {
                // a narrow face that turned over goes, when its neighbours can close the gap
                let next = e.over.iter().find_map(|f| without(&now, &[*f]).ok());
                match next {
                    Some(n) => now = n,
                    None => return Err(e.stop),
                }
            }
        }
    }
    Err(touching("too many faces vanish at this distance"))
}

/// The other skin of a hollow body: `open` faces are left out of the wall and rest, all others go by `thickness` inwards or outwards.
/// The wall between the two is measured: nowhere thinner than asked.
pub fn shell_skin(body: &Body, open: &[FaceId], thickness: f64, outwards: bool) -> Result<Thickened, Stop> {
    if !(thickness.is_finite() && thickness > num!(length.smallest_size.solids_wall)) {
        return Err(stop(Refusal::NotPositive, "the wall must be thicker than 0"));
    }
    if let Some(f) = open.iter().find(|f| f.0 as usize >= body.faces.len()) {
        return Err(stop(Refusal::NoSuchFace, format!("the body has no face {}", f.0)));
    }
    if body.shell_groups().len() > 1 {
        return Err(cannot("the body has a hollow inside already"));
    }
    let by: Vec<f64> = (0..body.faces.len()).map(|f| if open.contains(&FaceId(f as u32)) { 0.0 } else if outwards { thickness } else { -thickness }).collect();
    if by.iter().all(|d| *d == 0.0) {
        return Err(stop(Refusal::Empty, "all faces are open: no wall is left"));
    }
    let made = thickened(body, &by)?;
    // the new skin seen from the walls of the old one
    let chord = (num!(mesh.chord.offset_wall) * thickness).max(num!(mesh.chord.defeature_proved_2)).min(thickness);
    let net = |b: &Body, take: &dyn Fn(usize) -> bool| -> Result<NetTree, Stop> {
        let m = b.mesh_checked(chord).map_err(|_| cannot("a skin of the wall has no triangles"))?;
        let t = m.triangles.iter().zip(&m.face_of).filter(|x| take(*x.1 as usize)).map(|x| *x.0).collect();
        Ok(NetTree::new(Net { points: m.points, triangles: t, empty: 0 }))
    };
    let (new, old) = (net(&made.body, &|f| by[made.faces[f] as usize] != 0.0)?, net(body, &|f| by[f] != 0.0)?);
    // (beside an opening the wall ends: what is nearest to its rim says nothing)
    let rim = net(body, &|f| by[f] == 0.0)?;
    let ends = |p: Vec3| rim.nearest(p).is_some_and(|n| n.far <= chord);
    let corners = new.net.triangles.iter().flatten().map(|k| new.net.points[*k as usize]);
    let thin = new.spread(int!(samples.grid.offset_wall, usize)).into_iter().chain(corners).filter_map(|p| old.nearest(p).filter(|n| !ends(n.at)).map(|n| (n.far, p))).min_by(|a, b| a.0.total_cmp(&b.0));
    match thin {
        Some((far, p)) if far < thickness - 2.0 * chord - num!(length.contact.boolean_close) => Err(touching(format!("the wall would be only {far:.3} mm thick at {}", place(p)))),
        _ => Ok(made),
    }
}
