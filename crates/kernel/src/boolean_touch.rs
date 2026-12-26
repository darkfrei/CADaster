// the boolean of bodies that touch: cut, fuse and common where faces lie in each other, edges in faces, corners on edges, or
// round faces only touch. The other booleans refuse all that (`Touching`); this one is asked after them.
//
// The way (docs/research-boolean-occ.md, in our own words): everything that the two skins have in common is found once, the
// lowest dimension first: corner on corner, corner on edge, edge on edge, corner in face, edge through face; every such
// place is one SPOT, whoever finds it. The edges are cut at the spots into PIECES; two pieces that lie on each other are one
// piece. Then the curves in which two faces cross, from spot to spot, except where a piece lies there already. Every face is
// split along the pieces in it into PARTS, each part is inside, outside, or ON the other body (in a face of it, looking the same
// way or the other way), and which parts stay follows from the operation. Parts of one surface that meet along what the two bodies had
// in common become ONE face again (the rule of the kernel, as in `combine`), and the edge pieces beside them one edge.
//
// One tolerance decides what is the same: SAME. Between SAME and CLOSE nothing is guessed: refused, `NearlySame`.
// Where two skins only touch, along a line or in a point, the result may not hang together there: refused, `LineContact`.

use crate::boolean::Combine;
use crate::boolean_any::*;
use crate::boolean_any_trim::*;
use crate::boolean_pool::{add3, len3, scale3, seg_dist, unit3};
use crate::boxes::{apart, box_of as box3_of, Box3};
use crate::drill::point_tri_dist;
use crate::geom::{cross3, dot3, sub3};
use crate::local::{stop, words, Change, Source, Stop};
use crate::model::*;
use crate::refusal::Refusal;
use crate::sphere_torus::{frame, EdgeCurve};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::f64::consts::TAU;

/// Points, edges and surfaces nearer together than this (mm) are the same. The largest error that the kernel's own edges have
/// (a fitted fillet 1e-6, a fitted cut 2e-7) and the usual uncertainty of a STEP file (1e-6) lie within it; a thing somebody
/// drew never does
#[allow(dead_code)] pub const SAME: f64 = crate::numbers::DEFAULT.length.same_geometry.boolean_touch_same;
/// Farther apart than this (mm) they are two different things. What lies between is refused (`Refusal::NearlySame`): snapping
/// it would change the bodies, leaving it would make walls and slits thinner than the kernel can tell points apart
#[allow(dead_code)] pub const CLOSE: f64 = crate::numbers::DEFAULT.length.contact.boolean_close;

/// sine of the smallest angle at which two surfaces are followed (that of the general boolean, FLAT, is 0.01): a round face that
/// reaches 0.0001 mm through a flat one crosses it at such angles
#[allow(dead_code)] const SHALLOW: f64 = crate::numbers::DEFAULT.length.margin.boolean_shallow;

/// a piece of an edge, and whether it is walked against its direction
type Use = (u32, bool);

fn nearly(what: String, d: f64) -> Stop {
    let (same, close) = (num!(length.lies_on.boolean_touch_same), num!(length.contact.boolean_close));
    if same < close {
        return stop(Refusal::NearlySame, format!("{what} are {d:.1e} mm apart, more than what counts as the same ({same:.0e} mm) and less than what counts as apart ({close:.0e} mm): move one onto the other, or farther away"));
    }
    // (nothing lies between the two lengths: here one thing is the same for one face and another one for the next)
    stop(Refusal::NearlySame, format!("{what} are {d:.1e} mm apart, and something as thin as the precision of zero of the model ({close:.0e} mm) would be left there: move one onto the other or farther away, or give the model another precision"))
}

fn by_a_line(how: Combine, p: Vec3) -> Stop {
    let at = format!("({:.4}, {:.4}, {:.4})", p[0], p[1], p[2]);
    let text = match how {
        Combine::Fuse => format!("the bodies touch only along a line or at a point near {at}: joined there they would not be a solid; let them overlap a little"),
        _ => format!("near {at} a wall of no thickness would be left, along a line or at a point: make the cut a little smaller or larger"),
    };
    stop(Refusal::LineContact, text)
}

// ---------------------------------------------------------------------------------------
// an edge as a curve with points along it

struct Track<'a> {
    c: EdgeCurve<'a>,
    ts: Vec<f64>,
    ps: Vec<Vec3>,
    bx: Box3,
    /// the straight pieces between the points are no farther off the curve
    sag: f64,
}

impl<'a> Track<'a> {
    fn new(b: &'a Body, e: u32) -> Result<Track<'a>, Stop> {
        let (ts, c) = samples_of(b, EdgeId(e), false).ok_or_else(|| cannot("an edge that cannot be followed"))?;
        let ps: Vec<Vec3> = ts.iter().map(|t| (c.at)(*t).0).collect();
        let sag = if ps.len() < 3 { 0.0 } else { ps.windows(3).map(|w| len3(sub3(w[1], scale3(add3(w[0], w[2]), 0.5)))).fold(0.0, f64::max) };
        let mut bx = box3_of(&ps);
        (bx.0, bx.1) = (bx.0.map(|x| x - sag), bx.1.map(|x| x + sag));
        Ok(Track { c, ts, ps, bx, sag })
    }

    fn at(&self, t: f64) -> Vec3 {
        (self.c.at)(t).0
    }

    fn span(&self) -> [f64; 2] {
        [self.ts[0], self.ts[self.ts.len() - 1]]
    }

    /// the place at a share of the way
    fn share(&self, k: f64) -> Vec3 {
        let [a, b] = self.span();
        self.at(a + k * (b - a))
    }

    /// the nearest place to p: parameter and distance
    fn foot(&self, p: Vec3) -> (f64, f64) {
        let [lo, hi] = self.span();
        let i = (1..self.ps.len()).min_by(|&i, &j| seg_dist(p, self.ps[i - 1], self.ps[i]).0.total_cmp(&seg_dist(p, self.ps[j - 1], self.ps[j]).0)).unwrap_or(1);
        let mut t = self.ts[i - 1] + seg_dist(p, self.ps[i - 1], self.ps[i]).1.clamp(0.0, 1.0) * (self.ts[i] - self.ts[i - 1]);
        for _ in 0..int!(steps.newton.boolean_meet) {
            let (q, dq) = (self.c.at)(t);
            let go = (t + dot3(sub3(p, q), dq) / dot3(dq, dq).max(num!(guard.division.mesh))).clamp(lo, hi);
            let done = (go - t).abs() < num!(iterate.param_still.boolean) * (1.0 + (hi - lo).abs());
            t = go;
            if done {
                break;
            }
        }
        (t, len3(sub3(p, self.at(t))))
    }

    /// the point of the curve that is r away from its first (end 0) or last (end 1) point
    fn off_end(&self, end: usize, r: f64) -> Vec3 {
        let n = self.ps.len();
        let k = |i: usize| if end == 0 { i } else { n - 1 - i };
        let p = self.ps[k(0)];
        let i = (1..n).find(|&i| len3(sub3(self.ps[k(i)], p)) >= r).unwrap_or(n - 1);
        let (mut a, mut b) = (self.ts[k(i - 1)], self.ts[k(i)]);
        for _ in 0..int!(steps.newton.boolean_off_end) {
            let m = 0.5 * (a + b);
            if len3(sub3(self.at(m), p)) < r { a = m } else { b = m }
        }
        self.at(0.5 * (a + b))
    }

    /// how far the curve goes away from one of its ends before it is through
    fn room(&self) -> f64 {
        let (a, z) = (self.ps[0], self.ps[self.ps.len() - 1]);
        self.ps.iter().map(|p| len3(sub3(*p, a)).min(len3(sub3(*p, z)))).fold(0.5 * len3(sub3(a, z)), f64::max)
    }
}

/// an edge near the other body with the spots on it
struct Ed<'a> {
    way: Track<'a>,
    ends: [usize; 2],
    marks: Vec<(f64, usize)>,
}

impl Ed<'_> {
    fn all(&self) -> Vec<(f64, usize)> {
        let [a, b] = self.way.span();
        let mut l = vec![(a, self.ends[0]), (b, self.ends[1])];
        l.extend(&self.marks);
        l.sort_by(|x, y| x.0.total_cmp(&y.0));
        l
    }

    fn has(&self, spot: usize) -> bool {
        self.ends.contains(&spot) || self.marks.iter().any(|m| m.1 == spot)
    }

    fn mark(&mut self, t: f64, spot: usize) {
        if !self.has(spot) {
            self.marks.push((t, spot));
        }
    }
}

/// a place where two skins touch without crossing: in a face of each, or (`edge`) an edge of body `who` in a face of the other one
struct Contact {
    faces: [Option<usize>; 2],
    edge: Option<(usize, u32, f64)>,
    p: Vec3,
    /// a place beside it in the face of each (another one where the face has its tip there)
    beside: [Vec3; 2],
}

/// the tips of a face that are no corners of the body, each with a place of the face beside it
fn tips(b: &Body, f: usize, skin: &Skin) -> Result<Vec<(Vec3, Vec3)>, Stop> {
    // the tip, the way into the surface from there
    let mut all: Vec<(Vec3, Vec3)> = Vec::new();
    match &b.faces[f].surface {
        Surface::Cone { origin, axis, radius, half_angle } => {
            let (x, _) = frame(*axis);
            all.push((crate::measure::cone_apex(*origin, *axis, *radius, *half_angle), add3(scale3(*axis, half_angle.cos()), scale3(x, half_angle.sin()))));
        }
        Surface::Torus { origin, axis, major, minor } if major < minor => {
            let (x, h) = (frame(*axis).0, (minor * minor - major * major).max(0.0).sqrt());
            // (across the way from the middle of the circle, in the plane of the axis; away from the axis)
            for s in [1.0, -1.0] {
                let way = add3(scale3(x, h), scale3(*axis, s * major));
                all.push((add3(*origin, scale3(*axis, s * h)), scale3(way, 1.0 / minor)));
            }
        }
        _ => {}
    }
    let mut out = Vec::new();
    for (p, way) in all {
        if face_edges(&b.faces[f]).any(|u| { let v = b.edge_ends(u.0, false); len3(sub3(b.pos(v.0), p)).min(len3(sub3(b.pos(v.1), p))) <= num!(length.same_point.boolean_touch_same) }) {
            continue;
        }
        let q = add3(p, scale3(way, num!(march.nudge.boolean_tips)));
        let Some(l) = skin.level(q, None) else { continue };
        if within(skin, b, sub3(q, scale3(l.n, l.d)), l.uv)? == Loc::In {
            out.push((p, sub3(q, scale3(l.n, l.d))));
        }
    }
    Ok(out)
}

/// is a point of the surface in the face: as `Skin::locate`, but the ways to the outline are slanted, so that none runs along a side
/// or through a corner (in bodies that touch, points lie in line with corners all the time), and five of them vote
fn within(skin: &Skin, b: &Body, p: Vec3, uv: P2) -> Result<Loc, Stop> {
    // near the outline: from the edge itself
    let mut best: (f64, Option<(&Rim, usize)>) = (f64::MAX, None);
    for r in skin.rims.iter().flatten() {
        for i in 1..r.ps.len() {
            let d = seg_dist(p, r.ps[i - 1], r.ps[i]).0;
            if d < best.0 {
                best = (d, Some((r, i)));
            }
        }
    }
    if let (d, Some((r, i))) = best {
        if d <= num!(relative.factor_on_tolerance.boolean_curves) * skin.sag + 2.0 * num!(length.contact.boolean_near) {
            let c = b.edge_curve(EdgeId(r.edge)).ok_or_else(|| cannot("an edge that cannot be followed"))?;
            let (lo, hi) = (r.ts[0], r.ts[r.ts.len() - 1]);
            let mut t = r.ts[i - 1] + seg_dist(p, r.ps[i - 1], r.ps[i]).1.clamp(0.0, 1.0) * (r.ts[i] - r.ts[i - 1]);
            for _ in 0..int!(steps.newton.boolean_locate) {
                let (q, dq) = (c.at)(t);
                t = (t + dot3(sub3(p, q), dq) / dot3(dq, dq).max(num!(guard.division.mesh))).clamp(lo, hi);
            }
            let (q, dq) = (c.at)(t);
            let away = sub3(p, q);
            if len3(away) <= num!(length.contact.boolean_near) {
                return Ok(Loc::On);
            }
            let side = num!(param.inside.boolean_within) * (hi - lo);
            if t > lo + side && t < hi - side && skin.rims.iter().flatten().filter(|x| x.edge == r.edge).count() == 1 {
                let n = skin.level(p, Some(uv)).ok_or_else(|| cannot("a point off its surface"))?.n;
                let left = dot3(cross3(n, dq), away) * if r.rev { -1.0 } else { 1.0 };
                return Ok(if left > 0.0 { Loc::In } else { Loc::Out });
            }
        }
    }
    // the outline about the point, with its copies a turn away
    let mut steps: Vec<[P2; 2]> = Vec::new();
    for s in &skin.steps() {
        let a = skin.beside(s.a, uv);
        for (i, j) in (0..9).map(|k| (f64::from(k % 3 - 1), f64::from(k / 3 - 1))) {
            if (i != 0.0 && skin.span[0] == 0.0) || (j != 0.0 && skin.span[1] == 0.0) {
                continue;
            }
            let a = [a[0] + i * skin.span[0] - uv[0], a[1] + j * skin.span[1] - uv[1]];
            steps.push([a, [a[0] + s.b[0] - s.a[0], a[1] + s.b[1] - s.a[1]]]);
        }
    }
    let (mut yes, mut no) = (0, 0);
    let mut look = |d: P2| {
        // the nearest step that the way along d meets, and whether its inner side looks back
        let mut near: Option<(f64, bool)> = None;
        for [a, c] in &steps {
            let (x, y) = (a[0] * d[1] - a[1] * d[0], c[0] * d[1] - c[1] * d[0]);
            if (x >= 0.0) == (y >= 0.0) {
                continue;
            }
            let k = x / (x - y);
            let up = [a[0] + k * (c[0] - a[0]), a[1] + k * (c[1] - a[1])];
            let up = (up[0] * d[0] + up[1] * d[1]) / (d[0] * d[0] + d[1] * d[1]);
            // (a seam is met twice at once: inside lies on both sides of it)
            if up > 0.0 && near.map_or(true, |n| up < n.0 * (1.0 - num!(relative.result_check.boolean_prove)) || (up <= n.0 * (1.0 + num!(relative.result_check.boolean_prove)) && x > y)) {
                near = Some((up, x > y));
            }
        }
        match near {
            Some((_, true)) => yes += 1,
            Some(_) => no += 1,
            None => {}
        }
        yes + no >= 5
    };
    // towards places all over the room that the outline takes
    let own: Vec<P2> = steps.iter().filter(|s| s[0][0].abs() <= 0.5 * skin.span[0] || skin.span[0] == 0.0).flatten().copied().collect();
    let room = [0, 1].map(|k| (own.iter().map(|p| p[k]).fold(f64::MAX, f64::min), own.iter().map(|p| p[k]).fold(f64::MIN, f64::max)));
    for k in 1..int!(samples.along.boolean_within) {
        // (the shares of the golden and the silver mean spread evenly)
        let d = [0, 1].map(|c| room[c].0 + (k as f64 * [0.754_877_666_246_693, 0.569_840_290_998_053][c]).fract() * (room[c].1 - room[c].0));
        if d[0].hypot(d[1]) > 0.0 && look(d) {
            break;
        }
    }
    if yes == no {
        return Err(cannot("a point that sees no outline"));
    }
    Ok(if yes > no { Loc::In } else { Loc::Out })
}

// ---------------------------------------------------------------------------------------
// what the two skins have in common

struct Work<'a> {
    a: [&'a Body; 2],
    solids: [Solid; 2],
    skins: [BTreeMap<usize, Skin<'a>>; 2],
    pairs: Vec<(usize, usize, Vec<Vec3>)>,
    eds: [BTreeMap<u32, Ed<'a>>; 2],
    spots: Vec<Spot>,
    /// the spot of every vertex
    at: [Vec<usize>; 2],
    /// spots in the middle of a face
    inn: [BTreeMap<usize, BTreeSet<usize>>; 2],
    contacts: Vec<Contact>,
    margin: f64,
}

fn face_edges(f: &Face) -> impl Iterator<Item = &(EdgeId, bool)> {
    std::iter::once(&f.outer).chain(f.inner.iter()).flatten()
}

impl<'a> Work<'a> {
    fn whose(who: usize) -> &'static str {
        ["of the part", "of the tool"][who]
    }

    fn face_name(&self, who: usize, f: usize) -> String {
        format!("{} {}", words(self.a[who], f), Self::whose(who))
    }

    fn edge_name(&self, who: usize, e: u32) -> String {
        format!("edge {e} {}", Self::whose(who))
    }

    fn both(&self, f: usize, g: usize) -> String {
        format!("{} and {}", self.face_name(0, f), self.face_name(1, g))
    }

    /// the spot here: one that a crossing made before, or a new one
    fn spot(&mut self, p: Vec3, source: Source, first: usize) -> Result<usize, Stop> {
        for i in first..self.spots.len() {
            let d = len3(sub3(self.spots[i].p, p));
            if d <= num!(relative.factor_on_tolerance.boolean_assembled) * num!(length.lies_on.boolean_touch_same) {
                crate::zero::join_fitted(d);
                return Ok(i);
            }
            if d < num!(length.contact.boolean_close) {
                return Err(nearly("two places where the bodies cross".into(), d));
            }
        }
        self.spots.push(Spot { p, source });
        Ok(self.spots.len() - 1)
    }

    /// is a spot on the outline of the face or in it
    fn on_face(&self, who: usize, f: usize, spot: usize) -> bool {
        self.inn[who].get(&f).is_some_and(|l| l.contains(&spot)) || face_edges(&self.a[who].faces[f]).any(|u| self.eds[who][&u.0 .0].has(spot))
    }

    // corners on corners and on edges, edges on edges
    fn meet_edges(&mut self) -> Result<(), Stop> {
        // a corner of one is a corner of the other: one spot
        let near: [BTreeSet<u32>; 2] = [0, 1].map(|w| self.eds[w].keys().flat_map(|e| { let v = self.a[w].edge_ends(EdgeId(*e), false); [v.0 .0, v.1 .0] }).collect());
        for (who, b) in self.a.iter().enumerate() {
            for (v, p) in b.vertices.iter().enumerate() {
                self.spots.push(Spot { p: *p, source: if who == 0 { Source::Old(v as u32) } else { Source::Tool(v as u32) } });
                self.at[who].push(self.spots.len() - 1);
            }
        }
        for &v in &near[1] {
            for &w in &near[0] {
                let d = len3(sub3(self.a[1].vertices[v as usize], self.a[0].vertices[w as usize]));
                if d <= num!(length.lies_on.boolean_touch_same) {
                    crate::zero::join_fitted(d);
                    self.at[1][v as usize] = self.at[0][w as usize];
                } else if d < num!(length.contact.boolean_close) {
                    return Err(nearly(format!("a corner of the part and a corner of the tool near {:.4?}", self.a[0].vertices[w as usize]), d));
                }
            }
        }
        for who in [0, 1] {
            for (e, ed) in &mut self.eds[who] {
                let v = self.a[who].edge_ends(EdgeId(*e), false);
                ed.ends = [self.at[who][v.0 .0 as usize], self.at[who][v.1 .0 as usize]];
            }
        }
        for who in [0, 1] {
            let corners: BTreeSet<usize> = near[1 - who].iter().map(|v| self.at[1 - who][*v as usize]).collect();
            let mut found = Vec::new();
            for (e, ed) in &self.eds[who] {
                for &s in &corners {
                    let p = self.spots[s].p;
                    if ed.ends.contains(&s) || apart(&(p, p), &ed.way.bx, num!(length.margin.boolean_close)) {
                        continue;
                    }
                    let (t, d) = ed.way.foot(p);
                    if d <= num!(length.lies_on.boolean_touch_same) {
                        crate::zero::join_fitted(d);
                        found.push((*e, t, s));
                    } else if d < num!(length.contact.boolean_close) {
                        return Err(nearly(format!("a corner {} and {}", Self::whose(1 - who), self.edge_name(who, *e)), d));
                    }
                }
            }
            for (e, t, s) in found {
                if let Some(ed) = self.eds[who].get_mut(&e) {
                    ed.mark(t, s);
                }
            }
        }
        let first = self.spots.len();
        let mut done: HashSet<(u32, u32)> = HashSet::new();
        for k in 0..self.pairs.len() {
            let (f, g) = (self.pairs[k].0, self.pairs[k].1);
            for x in face_edges(&self.a[0].faces[f]) {
                for y in face_edges(&self.a[1].faces[g]) {
                    if !done.insert((x.0 .0, y.0 .0)) {
                        continue;
                    }
                    for (s, t, p) in self.edge_on_edge(x.0 .0, y.0 .0)? {
                        let i = self.spot(p, Source::Pierce { edge: x.0 .0, face: g as u32 }, first)?;
                        for (who, e, t) in [(0, x.0 .0, s), (1, y.0 .0, t)] {
                            if let Some(ed) = self.eds[who].get_mut(&e) {
                                ed.mark(t, i);
                            }
                        }
                    }
                }
            }
        }
        Ok(())
    }

    // where two edges cross or touch, but for the places that a common spot explains
    fn edge_on_edge(&self, ea: u32, eb: u32) -> Result<Vec<(f64, f64, Vec3)>, Stop> {
        let (x, y) = (&self.eds[0][&ea], &self.eds[1][&eb]);
        let (a, b) = (&x.way, &y.way);
        let mut out: Vec<(f64, f64, Vec3)> = Vec::new();
        if apart(&a.bx, &b.bx, num!(length.margin.boolean_close)) {
            return Ok(out);
        }
        let common: Vec<f64> = x.all().iter().filter(|m| y.has(m.1)).map(|m| m.0).collect();
        // from here to a common spot the two run together
        let explained = |s: f64| common.iter().any(|&c| (0..=int!(samples.along.boolean_curves)).all(|k| b.foot(a.at(s + (c - s) * f64::from(k) / int!(samples.along.boolean_curves, usize) as f64)).1 <= num!(relative.factor_on_tolerance.boolean_edge_on_edge) * num!(length.lies_on.boolean_touch_same)));
        let reach = a.sag + b.sag + 2.0 * num!(length.margin.boolean_close);
        let boxes: Vec<Box3> = b.ps.windows(2).map(box3_of).collect();
        let named = || format!("{} and {}", self.edge_name(0, ea), self.edge_name(1, eb));
        for i in 1..a.ps.len() {
            let own = box3_of(&a.ps[i - 1..=i]);
            if apart(&own, &b.bx, reach) || explained(0.5 * (a.ts[i - 1] + a.ts[i])) && explained(a.ts[i - 1]) && explained(a.ts[i]) {
                continue;
            }
            for j in (1..b.ps.len()).filter(|&j| !apart(&own, &boxes[j - 1], reach)) {
                let (p, q) = segs_near(a.ps[i - 1], a.ps[i], b.ps[j - 1], b.ps[j]);
                if len3(sub3(p, q)) > reach {
                    continue;
                }
                let part = |t: &Track, i: usize, p: Vec3| t.ts[i - 1] + seg_dist(p, t.ps[i - 1], t.ps[i]).1.clamp(0.0, 1.0) * (t.ts[i] - t.ts[i - 1]);
                let (mut s, mut t) = (part(a, i, p), part(b, j, q));
                let ([a0, a1], [b0, b1]) = (a.span(), b.span());
                for _ in 0..int!(steps.newton.boolean_fall) {
                    let ((p, dp), (q, dq)) = ((a.c.at)(s), (b.c.at)(t));
                    let r = sub3(p, q);
                    let (e, f, g) = (dot3(dp, dp), dot3(dq, dq), dot3(dp, dq));
                    let (u, v) = (-dot3(r, dp), dot3(r, dq));
                    let det = e * f - g * g;
                    if det <= num!(relative.degenerate.boolean) * e * f {
                        break;
                    }
                    let (s1, t1) = ((s + (f * u + g * v) / det).clamp(a0, a1), (t + (g * u + e * v) / det).clamp(b0, b1));
                    let done = (s1 - s).abs() + (t1 - t).abs() < num!(iterate.param_still.boolean) * (1.0 + s.abs() + t.abs());
                    (s, t) = (s1, t1);
                    if done {
                        break;
                    }
                }
                let turn = |s: f64| -> (f64, f64, Vec3) {
                    let (t, _) = b.foot(a.at(s));
                    let (dp, dq) = (unit3((a.c.at)(s).1).unwrap_or([0.0; 3]), unit3((b.c.at)(t).1).unwrap_or([0.0; 3]));
                    (t, len3(cross3(dp, dq)), cross3(dp, dq))
                };
                let mut d = len3(sub3(a.at(s), b.at(t)));
                if turn(s).1 < num!(param.inside.boolean_edge_on_edge) {
                    if d <= num!(length.lies_on.boolean_touch_same) && explained(s) {
                        continue;
                    }
                    // nearly along each other: the place where they are quite, when there is one nearby
                    let mut near = (s, b.foot(a.at(s)).1);
                    let (mut lo, mut hi) = (a.ts[i.saturating_sub(2)], a.ts[(i + 1).min(a.ts.len() - 1)]);
                    let ends = (lo, hi);
                    for _ in 0..int!(steps.bisection.boolean_pierces) {
                        let (m, n) = (lo + 0.382 * (hi - lo), lo + 0.618 * (hi - lo));
                        let (dm, dn) = (b.foot(a.at(m)).1, b.foot(a.at(n)).1);
                        for z in [(m, dm), (n, dn)] {
                            if z.1 < near.1 {
                                near = z;
                            }
                        }
                        if dm < dn { hi = n } else { lo = m }
                    }
                    // (at an end of this stretch: the one beside it finds it)
                    let edge = num!(param.inside.boolean_edge_on_edge) * (ends.1 - ends.0);
                    if near.1 > num!(length.contact.boolean_close) || (near.0 < ends.0 + edge && ends.0 > a0) || (near.0 > ends.1 - edge && ends.1 < a1) {
                        continue;
                    }
                    if explained(near.0) {
                        continue;
                    }
                    let mut quiet = None;
                    let wide = |k: i32| { let w = num!(param.inside.boolean_edge_on_edge_2) * (ends.1 - ends.0) * 2f64.powi(k); ((near.0 - w).max(ends.0), (near.0 + w).min(ends.1)) };
                    if let Some((mut l, mut r)) = (0..int!(steps.retries.boolean_edge_on_edge)).map(wide).find(|w| dot3(turn(w.0).2, turn(w.1).2) < 0.0) {
                        let hl = turn(l).2;
                        for _ in 0..int!(steps.bisection.boolean_pierces_2) {
                            let m = 0.5 * (l + r);
                            if dot3(turn(m).2, hl) > 0.0 { l = m } else { r = m }
                        }
                        let m = 0.5 * (l + r);
                        quiet = Some((m, b.foot(a.at(m))));
                    }
                    match quiet {
                        Some((m, (u, off))) if off <= num!(length.lies_on.boolean_touch_same) => (s, t, d) = (m, u, off),
                        Some((_, (_, off))) if off < num!(length.contact.boolean_close) => return Err(nearly(named(), off)),
                        // two crossings beside the place where they are along each other
                        Some(_) if d < num!(iterate.residual.boolean) && turn(s).1 > num!(relative.degenerate.boolean_fall) => {}
                        None if d < num!(iterate.residual.boolean) && turn(s).1 > num!(relative.degenerate.boolean_edge_on_edge) => {}
                        _ if near.1 > num!(length.lies_on.boolean_touch_same) => return Err(nearly(named(), near.1)),
                        _ => return Err(touching(format!("{} run along each other for a while", named()))),
                    }
                }
                if d > num!(length.contact.boolean_close) || explained(s) {
                    continue;
                }
                if d > num!(length.lies_on.boolean_touch_same) {
                    return Err(nearly(named(), d));
                }
                let p = a.at(s);
                if !out.iter().any(|o| len3(sub3(o.2, p)) <= num!(relative.factor_on_tolerance.boolean_assembled) * num!(length.same_point.boolean_touch_same)) {
                    crate::zero::join_fitted(d);
                    out.push((s, t, p));
                }
            }
        }
        Ok(out)
    }

    // corners in faces, edges through faces
    fn meet_faces(&mut self) -> Result<(), Stop> {
        let first = self.a[0].vertices.len() + self.a[1].vertices.len();
        let mut done: HashSet<(usize, usize, usize)> = HashSet::new();
        for k in 0..self.pairs.len() {
            for who in [0, 1] {
                let (f, g) = if who == 0 { (self.pairs[k].0, self.pairs[k].1) } else { (self.pairs[k].1, self.pairs[k].0) };
                let corners: Vec<usize> = face_edges(&self.a[who].faces[f]).flat_map(|u| self.eds[who][&u.0 .0].ends).collect();
                for s in corners {
                    if !done.insert((who, g, s)) || self.on_face(1 - who, g, s) {
                        continue;
                    }
                    let p = self.spots[s].p;
                    let o = &self.solids[1 - who];
                    if boxes_apart((&p, &p), (&o.lo[g], &o.hi[g]), self.margin) {
                        continue;
                    }
                    let skin = &self.skins[1 - who][&g];
                    let Some(l) = skin.level(p, None).filter(|l| l.far < num!(length.contact.boolean_close)) else { continue };
                    if within(skin, self.a[1 - who], p, l.uv)? == Loc::Out {
                        continue;
                    }
                    if l.far > num!(length.lies_on.boolean_touch_same) {
                        return Err(nearly(format!("a corner {} and {}", Self::whose(who), self.face_name(1 - who, g)), l.far));
                    }
                    crate::zero::join_fitted(l.far);
                    self.inn[1 - who].entry(g).or_default().insert(s);
                }
            }
        }
        // the tips of cones and lemons
        let mut seen: Vec<Contact> = Vec::new();
        for (f, g, _) in &self.pairs {
            let of = [tips(self.a[0], *f, &self.skins[0][f])?, tips(self.a[1], *g, &self.skins[1][g])?];
            for who in [0, 1] {
                let (own, other) = if who == 0 { (*f, *g) } else { (*g, *f) };
                let skin = &self.skins[1 - who][&other];
                for (p, q) in &of[who] {
                    let mut c = Contact { faces: [Some(*f), Some(*g)], edge: None, p: *p, beside: [*q; 2] };
                    // tip against tip, else tip in face
                    let d = match of[1 - who].iter().find(|x| len3(sub3(x.0, *p)) < num!(length.contact.boolean_close)) {
                        Some(x) => {
                            c.beside[1 - who] = x.1;
                            len3(sub3(x.0, *p))
                        }
                        None => {
                            let Some(l) = skin.level(*p, None).filter(|l| l.far < num!(length.contact.boolean_close)) else { continue };
                            c.beside[1 - who] = sub3(*p, scale3(l.n, l.d));
                            if within(skin, self.a[1 - who], c.beside[1 - who], l.uv)? == Loc::Out {
                                continue;
                            }
                            l.far
                        }
                    };
                    if d > num!(length.lies_on.boolean_touch_same) {
                        return Err(nearly(format!("the tip of {} and {}", self.face_name(who, own), self.face_name(1 - who, other)), d));
                    }
                    crate::zero::join_fitted(d);
                    seen.push(c);
                }
            }
        }
        self.contacts.extend(seen);
        let mut done: HashSet<(usize, usize, u32)> = HashSet::new();
        for k in 0..self.pairs.len() {
            for who in [0, 1] {
                let (f, g) = if who == 0 { (self.pairs[k].0, self.pairs[k].1) } else { (self.pairs[k].1, self.pairs[k].0) };
                for u in face_edges(&self.a[who].faces[f]) {
                    let e = u.0 .0;
                    if !done.insert((who, g, e)) {
                        continue;
                    }
                    for (t, p, touch) in self.edge_through(who, e, g)? {
                        if touch {
                            let mut faces = [None; 2];
                            faces[1 - who] = Some(g);
                            self.contacts.push(Contact { faces, edge: Some((who, e, t)), p, beside: [p; 2] });
                            continue;
                        }
                        let source = if who == 0 { Source::Pierce { edge: e, face: g as u32 } } else { Source::Pierced { face: g as u32, edge: e } };
                        let i = self.spot(p, source, first)?;
                        if let Some(ed) = self.eds[who].get_mut(&e) {
                            ed.mark(t, i);
                        }
                        if !self.on_face(1 - who, g, i) {
                            self.inn[1 - who].entry(g).or_default().insert(i);
                        }
                    }
                }
            }
        }
        Ok(())
    }

    // where an edge goes through a face (false) or touches it (true), but for what the spots explain
    fn edge_through(&self, who: usize, e: u32, g: usize) -> Result<Vec<(f64, Vec3, bool)>, Stop> {
        let ed = &self.eds[who][&e];
        let skin = &self.skins[1 - who][&g];
        let other = self.a[1 - who];
        let (lo, hi) = (self.solids[1 - who].lo[g].map(|x| x - self.margin), self.solids[1 - who].hi[g].map(|x| x + self.margin));
        let mut out: Vec<(f64, Vec3, bool)> = Vec::new();
        if apart(&ed.way.bx, &(lo, hi), 0.0) {
            return Ok(out);
        }
        let size = len3(sub3(hi, lo));
        let named = || format!("{} and {}", self.edge_name(who, e), self.face_name(1 - who, g));
        let known: Vec<f64> = ed.all().iter().filter(|m| self.on_face(1 - who, g, m.1)).map(|m| m.0).collect();
        let level = |t: f64, h: Option<P2>| -> Option<Foot> { skin.level(ed.way.at(t), h).filter(|f| f.far <= f.d.abs() + num!(length.contact.boolean_near)) };
        let explained = |t: f64| known.iter().any(|&c| (0..=int!(samples.along.boolean_curves)).all(|k| level(t + (c - t) * f64::from(k) / int!(samples.along.boolean_curves, usize) as f64, None).is_some_and(|f| f.d.abs() <= num!(relative.factor_on_tolerance.boolean_edge_on_edge) * num!(length.lies_on.boolean_touch_same))));
        let mut runs: Vec<Vec<f64>> = vec![Vec::new()];
        for i in 1..ed.way.ts.len() {
            let (p, q, t0, t1) = (ed.way.ps[i - 1], ed.way.ps[i], ed.way.ts[i - 1], ed.way.ts[i]);
            let long = len3(sub3(q, p));
            let n = ((long / (size / 24.0)).ceil() as usize).clamp(1, 4000);
            for k in 0..n {
                let (a, b) = (t0 + (t1 - t0) * k as f64 / n as f64, if k + 1 == n { t1 } else { t0 + (t1 - t0) * (k + 1) as f64 / n as f64 });
                let run = runs.len() - 1;
                if apart(&box3_of(&[ed.way.at(a), ed.way.at(b)]), &(lo, hi), ed.way.sag + num!(length.margin.boolean_pierces) * long / n as f64) {
                    if !runs[run].is_empty() {
                        runs.push(Vec::new());
                    }
                    continue;
                }
                if runs[run].is_empty() {
                    runs[run].push(a);
                }
                runs[run].push(b);
            }
        }
        for run in runs.iter().filter(|r| r.len() > 1) {
            let at: Vec<Option<Foot>> = run.iter().map(|t| level(*t, None)).collect();
            let d = |i: usize| at.get(i).and_then(|f| f.as_ref()).map(|f| f.d);
            for i in 0..run.len() {
                let Some(y) = d(i) else { continue };
                // sides change here
                if let Some(z) = d(i + 1).filter(|z| y * z < 0.0) {
                    let (mut l, mut r, mut fl, mut fr) = (run[i], run[i + 1], y, z);
                    let mut h = at[i].as_ref().map(|f| f.uv);
                    for k in 0..int!(samples.along.boolean_edge_through) {
                        let m = if k % 3 == 2 { 0.5 * (l + r) } else { (fr * l - fl * r) / (fr - fl) };
                        let Some(f) = level(m, h) else { break };
                        h = Some(f.uv);
                        if f.d == 0.0 {
                            (l, r) = (m, m);
                            break;
                        }
                        if f.d * fl > 0.0 { (l, fl) = (m, f.d) } else { (r, fr) = (m, f.d) }
                        if (r - l).abs() < num!(iterate.param_still.boolean) * (1.0 + l.abs()) {
                            break;
                        }
                    }
                    let t = if fl.abs() < fr.abs() { l } else { r };
                    let Some(f) = level(t, h).filter(|f| f.d.abs() < num!(iterate.residual.boolean_edge_through_2)) else { continue };
                    self.through(ed, skin, other, t, &f, &explained, &named, false, &mut out)?;
                    continue;
                }
                // a place of the list right on the face
                if y.abs() < num!(iterate.residual.fillet) * (1.0 + len3(ed.way.at(run[i]))) {
                    let sides = (d(i.wrapping_sub(1)), d(i + 1));
                    if matches!(sides, (Some(x), Some(z)) if x * z < 0.0) {
                        if let Some(f) = &at[i] {
                            self.through(ed, skin, other, run[i], f, &explained, &named, false, &mut out)?;
                        }
                        continue;
                    }
                }
                // nearest between its neighbours
                let (x, z) = (if i > 0 { d(i - 1) } else { None }.unwrap_or(f64::MAX * y.signum()), d(i + 1).unwrap_or(f64::MAX * y.signum()));
                let inner = i > 0 && i + 1 < run.len();
                if x * y < 0.0 || y * z < 0.0 || y.abs() > x.abs() || y.abs() > z.abs() || !inner && y.abs() > num!(length.contact.boolean_close) {
                    continue;
                }
                let mut low = (run[i], y.abs());
                if inner && y != 0.0 {
                    let (mut l, mut r) = (run[i - 1], run[i + 1]);
                    let h = at[i].as_ref().map(|f| f.uv);
                    let mut crossed = None;
                    for _ in 0..int!(steps.bisection.boolean_edge_through) {
                        let (m, n) = (l + 0.382 * (r - l), l + 0.618 * (r - l));
                        let (Some(p), Some(q)) = (level(m, h), level(n, h)) else { break };
                        for (t, v) in [(m, p.d), (n, q.d)] {
                            if v * y < 0.0 && v.abs() > num!(iterate.residual.boolean_edge_through) {
                                crossed = Some((t, v));
                            }
                            if v.abs() < low.1 {
                                low = (t, v.abs());
                            }
                        }
                        if crossed.is_some() {
                            break;
                        }
                        if p.d.abs() < q.d.abs() { r = n } else { l = m }
                    }
                    if let Some((t, v)) = crossed.filter(|c| c.1.abs() > num!(length.lies_on.boolean_touch_same)) {
                        // through and back again
                        for (mut l, mut r, fl) in [(run[i - 1], t, x), (t, run[i + 1], v)] {
                            for _ in 0..int!(steps.bisection.boolean_edge_through_2) {
                                let m = 0.5 * (l + r);
                                let Some(f) = level(m, h) else { break };
                                if f.d * fl > 0.0 { l = m } else { r = m }
                            }
                            let Some(f) = level(l, h).filter(|f| f.d.abs() < num!(iterate.residual.boolean_edge_through_2)) else { continue };
                            self.through(ed, skin, other, l, &f, &explained, &named, false, &mut out)?;
                        }
                        if v.abs() < num!(length.contact.boolean_close) && !explained(t) {
                            return Err(nearly(named(), v.abs()));
                        }
                        continue;
                    }
                }
                if low.1 < num!(length.contact.boolean_close) {
                    let Some(f) = level(low.0, None) else { continue };
                    self.through(ed, skin, other, low.0, &f, &explained, &named, true, &mut out)?;
                }
            }
        }
        Ok(out)
    }

    // how deep the edge goes to the other side beside a place where it goes through a face, before it comes back
    // (0: it does not come back, it only touches)
    fn dip(&self, ed: &Ed, skin: &Skin, t: f64, uv: P2) -> f64 {
        let [a, b] = ed.way.span();
        [-1.0, 1.0].iter().map(|s| {
            let (mut first, mut deep) = (0.0f64, 0.0f64);
            for k in 0..int!(samples.along.boolean_dip) {
                let t = (t + s * (b - a) * num!(param.difference_step.boolean_dip) * 1.2f64.powi(k)).clamp(a, b);
                let Some(d) = skin.level(ed.way.at(t), Some(uv)).map(|l| l.d) else { break };
                if first == 0.0 && d.abs() > num!(iterate.residual.boolean_edge_through) {
                    first = d.signum();
                }
                if d * first < 0.0 {
                    return deep;
                }
                deep = deep.max(d.abs());
            }
            f64::MAX
        }).min_by(f64::total_cmp).filter(|d| *d < f64::MAX).unwrap_or(0.0)
    }

    #[allow(clippy::too_many_arguments)]
    fn through(&self, ed: &Ed, skin: &Skin, other: &Body, t: f64, f: &Foot, explained: &dyn Fn(f64) -> bool, named: &dyn Fn() -> String, touch: bool, out: &mut Vec<(f64, Vec3, bool)>) -> Result<(), Stop> {
        let p = ed.way.at(t);
        if out.iter().any(|o| len3(sub3(o.1, p)) < num!(length.same_point.boolean_touch_same)) || within(skin, other, p, f.uv)? == Loc::Out || explained(t) {
            return Ok(());
        }
        if f.d.abs() > num!(length.lies_on.boolean_touch_same) {
            return Err(nearly(named(), f.d.abs()));
        }
        if within(skin, other, p, f.uv)? == Loc::On {
            // near an edge of the face, but not on it (that would be a spot)
            let off = skin.rims.iter().flatten().map(|r| r.edge).collect::<BTreeSet<_>>().into_iter().map(|e| Track::new(other, e).map_or(f64::MAX, |w| w.foot(p).1)).fold(f64::MAX, f64::min);
            // (the place where an edge touches a face comes from a flat minimum: it is known less well)
            return if touch && off < num!(length.contact.boolean_close) { Ok(()) } else { Err(nearly(format!("{}, beside another edge,", named()), off)) };
        }
        if !touch {
            let sin = unit3((ed.way.c.at)(t).1).map_or(0.0, |d| dot3(d, f.n).abs());
            if sin < num!(angle.tangent.boolean_flat) {
                // does it come back to the side it came from without having gone deep: then it only touches the face
                let [a, b] = ed.way.span();
                let leave = |s: f64| {
                    (0..int!(steps.retries.boolean_through)).map(|k| (t + s * (b - a) * num!(param.difference_step.boolean_dip) * 1.4f64.powi(k)).clamp(a, b)).find_map(|t| skin.level(ed.way.at(t), Some(f.uv)).map(|l| l.d).filter(|d| d.abs() >= num!(length.contact.boolean_close)))
                };
                if matches!((leave(-1.0), leave(1.0)), (Some(x), Some(y)) if x * y > 0.0) {
                    let deep = self.dip(ed, skin, t, f.uv);
                    if deep > num!(length.lies_on.boolean_touch_same) {
                        return Err(nearly(named(), deep));
                    }
                    out.push((t, p, true));
                    return Ok(());
                }
                if sin < num!(relative.degenerate.boolean_through) * num!(length.margin.boolean_shallow) {
                    return Err(touching(format!("{} cross at too small an angle", named())));
                }
            }
            if ed.all().iter().any(|m| (len3(sub3(self.spots[m.1].p, p))) < num!(length.contact.boolean_close)) {
                return Err(nearly(format!("{}, beside a corner,", named()), ed.all().iter().map(|m| len3(sub3(self.spots[m.1].p, p))).fold(f64::MAX, f64::min)));
            }
        }
        out.push((t, p, touch));
        Ok(())
    }
}

// ---------------------------------------------------------------------------------------
// two faces on one surface

/// how far (mm) two surfaces are apart at most within `size` about `c`; None: they are not of one kind. With it whether their normals
/// look the same way
fn between_surfaces(a: &Surface, b: &Surface, c: Vec3, size: f64) -> Option<(f64, bool)> {
    let size = size.max(num!(length.smallest_size.boolean));
    // the distance of two axes at the two ends of the place
    let axes = |o: Vec3, z: Vec3, q: Vec3, w: Vec3| -> f64 {
        [-0.5, 0.5].iter().map(|k| {
            let m = add3(o, scale3(z, dot3(sub3(c, o), z) + k * size));
            let r = sub3(m, q);
            len3(sub3(r, scale3(w, dot3(r, w))))
        }).fold(0.0, f64::max)
    };
    Some(match (a, b) {
        (Surface::Plane { origin: o, normal: n }, Surface::Plane { origin: q, normal: m }) => {
            let foot = sub3(c, scale3(*n, dot3(sub3(c, *o), *n)));
            (dot3(sub3(foot, *q), *m).abs() + 0.5 * size * len3(cross3(*n, *m)), dot3(*n, *m) > 0.0)
        }
        (Surface::Cylinder { origin: o, axis: z, radius: r }, Surface::Cylinder { origin: q, axis: w, radius: s }) => (axes(*o, *z, *q, *w) + (r - s).abs(), true),
        (Surface::Cone { origin: o, axis: z, radius: r, half_angle: h }, Surface::Cone { origin: q, axis: w, radius: s, half_angle: k }) => {
            if dot3(*z, *w) < 0.0 {
                return Some((f64::MAX, true));
            }
            let wide = |x: f64| {
                let m = add3(c, scale3(*z, x * size));
                (r + dot3(sub3(m, *o), *z) * h.tan() - s - dot3(sub3(m, *q), *w) * k.tan()).abs()
            };
            (axes(*o, *z, *q, *w) + wide(-0.5).max(wide(0.5)), true)
        }
        (Surface::Sphere { origin: o, radius: r, .. }, Surface::Sphere { origin: q, radius: s, .. }) => (len3(sub3(*o, *q)) + (r - s).abs(), true),
        (Surface::Torus { origin: o, axis: z, major, minor }, Surface::Torus { origin: q, axis: w, major: m2, minor: n2 }) => {
            (len3(sub3(*o, *q)) + (major.abs() + minor) * len3(cross3(*z, *w)) + (major - m2).abs() + (minor - n2).abs(), true)
        }
        (Surface::Spline(s), Surface::Spline(t)) => {
            // the same net of control points
            if s.degree != t.degree || s.nv != t.nv || s.points.len() != t.points.len() || s.mults != t.mults || s.closed != t.closed || s.weights.is_some() != t.weights.is_some() {
                return None;
            }
            let near = |x: &[f64], y: &[f64]| x.len() == y.len() && x.iter().zip(y).all(|(p, q)| (p - q).abs() <= num!(param.range_end.boolean) * (1.0 + p.abs()));
            let weights = match (&s.weights, &t.weights) { (Some(x), Some(y)) => near(x, y), _ => true };
            if !weights || (0..2).any(|k| !near(&s.knots[k], &t.knots[k])) {
                return None;
            }
            (s.points.iter().zip(&t.points).map(|(p, q)| len3(sub3(*p, *q))).fold(0.0, f64::max), true)
        }
        _ => return None,
    })
}

// ---------------------------------------------------------------------------------------
// the curves in which two faces cross

// `known` and a few more: the circle in which a plane through its axis cuts a torus, the line in which a plane through its tip cuts a
// cone, the line in which two parallel cylinders cross
pub(crate) fn known_more(a: &Surface, b: &Surface, p: Vec3, t: Vec3) -> Option<Edge> {
    let v = VertexId(0);
    match (a, b) {
        (Surface::Plane { origin, normal }, Surface::Torus { origin: o, axis, major, .. }) | (Surface::Torus { origin: o, axis, major, .. }, Surface::Plane { origin, normal })
            if dot3(*normal, *axis).abs() < num!(angle.square.round) && dot3(sub3(*o, *origin), *normal).abs() < num!(length.same_geometry.boolean_touch_same) =>
        {
            let d = sub3(p, *o);
            let out = unit3(sub3(d, scale3(*axis, dot3(d, *axis))))?;
            let c = add3(*o, scale3(out, *major));
            let r = sub3(p, c);
            Some(Edge::Circle { center: c, axis: if dot3(cross3(*normal, r), t) >= 0.0 { *normal } else { scale3(*normal, -1.0) }, radius: len3(r), vertex: v })
        }
        (Surface::Plane { origin, normal }, Surface::Cone { origin: o, axis, radius, half_angle }) | (Surface::Cone { origin: o, axis, radius, half_angle }, Surface::Plane { origin, normal })
            if dot3(sub3(crate::measure::cone_apex(*o, *axis, *radius, *half_angle), *origin), *normal).abs() < num!(length.same_geometry.boolean_touch_same) =>
        {
            Some(Edge::Line { from: v, to: v })
        }
        (Surface::Cylinder { axis: z, .. }, Surface::Cylinder { axis: w, .. }) if len3(cross3(*z, *w)) < num!(angle.parallel.solids) => Some(Edge::Line { from: v, to: v }),
        _ => known(a, b, p, t),
    }
}

// the edge for a followed curve whose ends may stand SAME off it
fn edge_near(c: &Cut, on: [&Skin; 2], p: [Vec3; 2], named: &dyn Fn() -> String) -> Result<Edge, Stop> {
    let a = &c.nodes[0];
    if let Some(e) = known_more(on[0].surface, on[1].surface, a.p, a.t) {
        let mut b = Body::empty();
        let from = b.push_vertex(p[0]);
        let to = if c.from == c.to { from } else { b.push_vertex(p[1]) };
        let id = b.push_edge(with_ends(e, from, to));
        let gap = |s: &Surface, q: Vec3| crate::fillet_general_lay::shared::gap_to(s, q);
        let fits = Track::new(&b, id.0).is_ok_and(|w| {
            let long: f64 = w.ps.windows(2).map(|x| len3(sub3(x[1], x[0]))).sum();
            let all = c.s[c.s.len() - 1];
            (long / all - 1.0).abs() < num!(relative.result_check.boolean_lines_agree)
                && len3(sub3(w.ps[w.ps.len() - 1], p[1])) < num!(relative.factor_on_tolerance.boolean_edge_near) * crate::zero::slack()
                && c.nodes.iter().all(|n| w.foot(n.p).1 < num!(relative.factor_on_tolerance.boolean_edge_near) * crate::zero::slack())
                && w.ps.iter().all(|q| gap(on[0].surface, *q).max(gap(on[1].surface, *q)) < num!(relative.factor_on_tolerance.boolean_edge_near) * crate::zero::slack() + num!(relative.factor_on_tolerance.boolean_edge_near_2) * len3(*q))
        });
        if fits {
            return Ok(b.edges.swap_remove(id.0 as usize));
        }
    }
    edge_for(c, on, p, named)
}

// `follow` that may be left: `leave` is asked at every new place. None: left
fn follow_until(on: [&Skin; 2], start: Node, goals: &[Vec3], size: f64, leave: &mut dyn FnMut(&Node) -> Result<bool, Stop>, named: &dyn Fn() -> String) -> Result<Option<(Vec<Node>, usize)>, Stop> {
    let astray = |why: &str| touching(format!("{}: the curve of their meeting is lost ({why})", named()));
    let mut nodes = vec![start];
    let mut h = num!(march.step.boolean_nearest) * size;
    let mut way = 0.0;
    loop {
        let at = nodes[nodes.len() - 1];
        if at.sin < num!(length.margin.boolean_shallow) {
            return Err(touching(format!("{} meet at too small an angle", named())));
        }
        let ahead = add3(at.p, scale3(at.t, h));
        let hint = if nodes.len() > 1 {
            let was = nodes[nodes.len() - 2];
            let k = h / len3(sub3(at.p, was.p)).max(num!(guard.division.mesh));
            [0, 1].map(|i| Some([0, 1].map(|c| at.uv[i][c] + k.min(2.0) * (at.uv[i][c] - was.uv[i][c]))))
        } else {
            at.uv.map(Some)
        };
        let good = |n: &Node| dot3(n.t, at.t) > 0.0 && between(n.t, at.t) <= num!(angle.limit.boolean_turn) && (0..2).all(|k| between(n.n[k], at.n[k]) <= num!(angle.limit.boolean_turn)) && len3(sub3(sub3(n.p, at.p), scale3(at.t, h))) <= num!(relative.result_check.boolean_follow) * h;
        let next = [hint, at.uv.map(Some), [None; 2]].into_iter().find_map(|x| meet(on, ahead, at.t, x, h).filter(|n| good(n)));
        let mut found: Option<(f64, usize, Node)> = None;
        for (i, q) in goals.iter().enumerate() {
            let w = sub3(*q, at.p);
            let s = dot3(w, at.t);
            if s <= num!(relative.factor_on_tolerance.boolean_assembled) * num!(length.contact.boolean_close).min(num!(relative.result_check.boolean_follow_until) * h) || s > h * num!(relative.factor_on_tolerance.boolean_follow) || len3(sub3(w, scale3(at.t, s))) > num!(relative.result_check.boolean_follow) * s + 3.0 * crate::zero::slack() {
                continue;
            }
            if let Some(n) = meet(on, *q, at.t, [None; 2], h) {
                if len3(sub3(n.p, *q)) <= num!(relative.factor_on_tolerance.boolean_edge_near) * crate::zero::slack() / n.sin.max(num!(guard.division.drawing)) && dot3(n.t, at.t) > num!(angle.same_direction.boolean) && found.as_ref().map_or(true, |f| s < f.0) {
                    found = Some((s, i, n));
                }
            }
        }
        if let Some((_, i, mut n)) = found {
            n.uv = [0, 1].map(|k| arrive(on[k], &nodes, n, k));
            nodes.push(n);
            return Ok(Some((nodes, i)));
        }
        let Some(next) = next else {
            h /= 2.0;
            if h < num!(march.step.boolean_follow) * size {
                return Err(astray("steps too small"));
            }
            continue;
        };
        if leave(&next)? {
            return Ok(None);
        }
        way += len3(sub3(next.p, at.p));
        nodes.push(next);
        if way > num!(limit.largest_size.boolean_follow_until) * size || nodes.len() > int!(limit.most.boolean_follow) {
            return Err(astray("no end"));
        }
        h = (1.5 * h).min(num!(march.step.boolean_follow_2) * size);
    }
}

/// all pieces of edges and curves as the edges of one body whose corners are the spots
struct Pieces {
    body: Body,
    src: Vec<Source>,
    /// of every edge of the two bodies its pieces, in its own direction
    of: [Vec<Vec<Use>>; 2],
    /// the pieces that lie on the skins of both bodies
    shared: HashSet<u32>,
    /// pieces of the other body that lie in a face, and the curves in it
    lie: [BTreeMap<usize, BTreeSet<u32>>; 2],
}

impl<'a> Work<'a> {
    // cuts the edges at their spots; pieces of the two bodies that lie on each other become one
    fn pieces(&mut self) -> Result<Pieces, Stop> {
        let mut out = Pieces { body: Body::empty(), src: Vec::new(), of: Default::default(), shared: HashSet::new(), lie: Default::default() };
        out.body.vertices = self.spots.iter().map(|s| s.p).collect();
        let mut by_ends: HashMap<(usize, usize), Vec<u32>> = HashMap::new();
        for who in [0, 1] {
            for (k, edge) in self.a[who].edges.iter().enumerate() {
                let source = if who == 0 { Source::Old(k as u32) } else { Source::Tool(k as u32) };
                let mut own = Vec::new();
                let id = |x: usize| VertexId(x as u32);
                match self.eds[who].get(&(k as u32)) {
                    None => {
                        let v = self.a[who].edge_ends(EdgeId(k as u32), false);
                        let [p, q] = [v.0, v.1].map(|v| id(self.at[who][v.0 as usize]));
                        own.push((out.body.push_edge(with_ends(edge.clone(), p, q)).0, false));
                        out.src.push(source);
                    }
                    Some(ed) => {
                        let all = ed.all();
                        for w in all.windows(2) {
                            let ((t0, p), (t1, q)) = (w[0], w[1]);
                            let (a, z) = (ed.way.at(t0), ed.way.at(t1));
                            if all.len() > 2 && len3(sub3(a, z)) < num!(length.contact.boolean_close) && len3(sub3(ed.way.at(0.5 * (t0 + t1)), a)) < num!(length.contact.boolean_close) {
                                return Err(nearly(format!("two spots on {}", self.edge_name(who, k as u32)), len3(sub3(a, z))));
                            }
                            // a piece of the part that lies here
                            let twin = by_ends.get(&(p.min(q), p.max(q))).into_iter().flatten().copied().filter(|_| who == 1).find_map(|x| {
                                let w = Track::new(&out.body, x).ok()?;
                                let off = [0.3, 0.5, 0.7].iter().map(|k| w.foot(ed.way.at(t0 + k * (t1 - t0))).1).fold(0.0, f64::max);
                                let back = if p == q { w.foot(ed.way.at(t0 + 0.01 * (t1 - t0))).0 > 0.5 * (w.span()[0] + w.span()[1]) } else { out.body.edge_ends(EdgeId(x), false).0 .0 as usize != p };
                                (off < num!(length.contact.boolean_close)).then_some((x, off, back))
                            });
                            if let Some((x, off, back)) = twin {
                                if off > num!(length.lies_on.boolean_touch_same) {
                                    return Err(nearly(format!("{} and an edge of the part", self.edge_name(who, k as u32)), off));
                                }
                                crate::zero::wide(off);
                                out.shared.insert(x);
                                own.push((x, back));
                                continue;
                            }
                            let e = if all.len() == 2 { edge.clone() } else { piece_of(edge, t0, t1) };
                            let x = out.body.push_edge(with_ends(e, id(p), id(q))).0;
                            out.src.push(source);
                            own.push((x, false));
                            if who == 0 {
                                by_ends.entry((p.min(q), p.max(q))).or_default().push(x);
                            }
                        }
                    }
                }
                out.of[who].push(own);
            }
        }
        Ok(out)
    }

    fn outline(&self, ps: &Pieces, who: usize, f: usize) -> Vec<Vec<Use>> {
        let f = &self.a[who].faces[f];
        std::iter::once(&f.outer).chain(f.inner.iter()).map(|l| l.iter().flat_map(|&(e, r)| {
            let mut own: Vec<Use> = ps.of[who][e.0 as usize].iter().map(|u| (u.0, u.1 != r)).collect();
            if r {
                own.reverse();
            }
            own
        }).collect()).collect()
    }

    // which pieces of one body lie in a face of the other
    fn lying(&self, ps: &mut Pieces) -> Result<(), Stop> {
        let mut done: HashSet<(usize, usize, u32)> = HashSet::new();
        for (f, g, _) in &self.pairs {
            for who in [0, 1] {
                let (own, other) = if who == 0 { (*f, *g) } else { (*g, *f) };
                let border: HashSet<u32> = self.outline(ps, 1 - who, other).iter().flatten().map(|u| u.0).collect();
                let skin = &self.skins[1 - who][&other];
                let solid = &self.solids[1 - who];
                let mut new = Vec::new();
                for (x, _) in self.outline(ps, who, own).into_iter().flatten() {
                    if border.contains(&x) || !done.insert((who, other, x)) {
                        continue;
                    }
                    let w = Track::new(&ps.body, x)?;
                    let v = ps.body.edge_ends(EdgeId(x), false);
                    if apart(&w.bx, &(solid.lo[other], solid.hi[other]), self.margin) || ![v.0, v.1].iter().all(|v| self.on_face(1 - who, other, v.0 as usize)) {
                        continue;
                    }
                    let mut seen = [0; 3];
                    let along = [0.31, 0.5, 0.77].map(|k| w.share(k));
                    for p in along {
                        let Some(l) = skin.level(p, None).filter(|l| l.far <= num!(relative.factor_on_tolerance.boolean_edge_on_edge) * num!(length.lies_on.boolean_touch_same)) else { continue };
                        seen[match within(skin, self.a[1 - who], p, l.uv)? { Loc::In => 0, Loc::On => 1, Loc::Out => 2 }] += 1;
                    }
                    match seen {
                        [3, 0, 0] => new.push(x),
                        [_, n, _] if n > 0 => {
                            // (here within the precision of zero of an outline and there not: how far it goes off)
                            let rims: BTreeSet<u32> = skin.rims.iter().flatten().map(|r| r.edge).collect();
                            let ways = rims.into_iter().map(|e| Track::new(self.a[1 - who], e)).collect::<Result<Vec<_>, _>>()?;
                            let off = along.iter().map(|p| ways.iter().map(|x| x.foot(*p).1).fold(f64::MAX, f64::min)).fold(0.0, f64::max);
                            return Err(nearly(format!("an edge {} runs beside an edge of {}; in places they", Self::whose(who), self.face_name(1 - who, other)), off));
                        }
                        _ => {}
                    }
                }
                ps.shared.extend(&new);
                ps.lie[1 - who].entry(other).or_default().extend(new);
            }
        }
        Ok(())
    }

    // the curves in which faces cross, as new pieces; the pairs of faces that lie in each other
    fn sections(&mut self, ps: &mut Pieces) -> Result<HashMap<(usize, usize), bool>, Stop> {
        let mut same: HashMap<(usize, usize), bool> = HashMap::new();
        let pairs = std::mem::take(&mut self.pairs);
        let mut fresh: Vec<(usize, usize, Edge, usize, usize)> = Vec::new();
        let (mut starts, mut contacts): (Vec<Spot>, Vec<Contact>) = Default::default();
        for (f, g, places) in &pairs {
            let on = [&self.skins[0][f], &self.skins[1][g]];
            let named = || self.both(*f, *g);
            let size = [(self.solids[0].lo[*f], self.solids[0].hi[*f]), (self.solids[1].lo[*g], self.solids[1].hi[*g])];
            let bx: Box3 = (std::array::from_fn(|k| size[0].0[k].max(size[1].0[k])), std::array::from_fn(|k| size[0].1[k].min(size[1].1[k])));
            let size = size.iter().map(|b| len3(sub3(b.1, b.0))).fold(f64::MAX, f64::min) + self.margin;
            let state = |q: Vec3, uv: [Option<P2>; 2]| -> Result<[Loc; 2], Stop> {
                let mut out = [Loc::Out; 2];
                for k in [0, 1] {
                    if let Some(l) = on[k].level(q, uv[k]).filter(|l| l.far <= l.d.abs() + num!(length.contact.boolean_near)) {
                        out[k] = within(on[k], self.a[k], sub3(q, scale3(l.n, l.d)), l.uv)?;
                    }
                }
                Ok(out)
            };
            // one surface
            let (mid, wide) = (scale3(add3(bx.0, bx.1), 0.5), len3(sub3(bx.1, bx.0)));
            if let Some((d, way)) = between_surfaces(on[0].surface, on[1].surface, mid, wide) {
                if d < num!(length.contact.boolean_close) {
                    if d > num!(length.lies_on.boolean_touch_same) && places.iter().any(|p| state(*p, [None; 2]).is_ok_and(|s| !s.contains(&Loc::Out))) {
                        return Err(nearly(named(), d));
                    }
                    same.insert((*f, *g), way == (on[0].side * on[1].side > 0.0));
                    continue;
                }
            }
            // what lies in both already
            let all = |who: usize, f: usize| -> BTreeSet<u32> { self.outline(ps, who, f).iter().flatten().map(|u| u.0).chain(ps.lie[who].get(&f).into_iter().flatten().copied()).collect() };
            let there: Vec<u32> = all(0, *f).intersection(&all(1, *g)).copied().collect();
            let tracks: Vec<(u32, Track)> = there.iter().map(|x| Track::new(&ps.body, *x).map(|t| (*x, t))).collect::<Result<_, _>>()?;
            let spots: Vec<usize> = self.common_spots(ps, *f, *g);
            let goals: Vec<Vec3> = spots.iter().map(|s| self.spots[*s].p).collect();
            let mut here: Vec<Cut> = Vec::new();
            for (i, &s) in spots.iter().enumerate() {
                let p = goals[i];
                let (Some(x), Some(y)) = (on[0].level(p, None), on[1].level(p, None)) else { continue };
                let c = cross3(x.n, y.n);
                // (tangent there, or as good as: if they touch only, the places tell)
                if len3(c) < num!(length.margin.boolean_shallow) || len3(c) < num!(angle.tangent.boolean_flat) && depth(on, p, size) < num!(length.contact.boolean_close) {
                    continue;
                }
                let t = scale3(c, 1.0 / len3(c));
                // a piece that lies there starts this way
                let covered = tracks.iter().any(|(x, w)| {
                    let v = ps.body.edge_ends(EdgeId(*x), false);
                    let [t0, t1] = w.span();
                    (v.0 .0 as usize == s && unit3((w.c.at)(t0).1).is_some_and(|d| dot3(d, t) > num!(angle.same_direction.boolean))) || (v.1 .0 as usize == s && unit3((w.c.at)(t1).1).is_some_and(|d| dot3(d, t) < -num!(angle.same_direction.boolean)))
                });
                if covered {
                    continue;
                }
                let n = meet(on, p, t, [None; 2], num!(march.reach.boolean_curves) * size).filter(|n| len3(sub3(n.p, p)) < num!(march.reach.boolean_sections) * crate::zero::slack() / n.sin).ok_or_else(|| touching(format!("{} meet too flatly at a corner", named())))?;
                let mut inside = false;
                let mut leave = |n: &Node| -> Result<bool, Stop> {
                    let l = state(n.p, n.uv.map(Some))?;
                    if std::env::var_os("CADASTER_TRACE").is_some() {
                        eprintln!("curve of {f} {g} from spot {s}: {:?} {l:?}", n.p);
                    }
                    if l.contains(&Loc::Out) {
                        return if inside { Err(touching(format!("{}: their curve leaves the faces", named()))) } else { Ok(true) };
                    }
                    inside |= l == [Loc::In; 2];
                    Ok(false)
                };
                let Some((nodes, goal)) = follow_until(on, n, &goals, size, &mut leave, &named)? else { continue };
                let c = self.curve(*f, *g, nodes, (s, spots[goal]), [p, goals[goal]], on, &named)?;
                // (a short one may have no place between its ends)
                let l = [0.21, 0.5, 0.83].iter().map(|k| c.at(on, k * c.s[c.s.len() - 1]).map_or(Ok([Loc::Out; 2]), |n| state(n.p, n.uv.map(Some)))).collect::<Result<Vec<_>, _>>()?;
                if std::env::var_os("CADASTER_TRACE").is_some() {
                    eprintln!("curve of {f} {g} from spot {s} {p:?} to {} {:?}: {l:?} {inside} {:?}", spots[goal], goals[goal], c.edge);
                }
                // (it may touch an outline on its way)
                if !l.iter().any(|l| l.contains(&Loc::Out)) && l.contains(&[Loc::In; 2]) {
                    here.push(c);
                } else if !l.iter().any(|l| l.contains(&Loc::Out)) || inside {
                    return Err(touching(format!("{}: their curve runs along an edge", named())));
                }
            }
            // closed curves, and nothing left unexplained
            let mut flat = false;
            for p in places {
                let explained = |q: Vec3, m: f64| here.iter().any(|c| c.off(on, q) < m) || tracks.iter().any(|t| t.1.foot(q).1 < m) || goals.iter().any(|x| len3(sub3(*x, q)) < m);
                let low = |n: &Node| n.sin < num!(length.margin.boolean_shallow) || n.sin < num!(angle.tangent.boolean_flat) && depth(on, n.p, size) < num!(length.contact.boolean_close);
                if let Some(mut n) = fall(on, *p, num!(relative.factor_on_tolerance.boolean_curves) * self.margin).filter(|n| !low(n)) {
                    if explained(n.p, 2.0 * num!(length.contact.boolean_near)) {
                        continue;
                    }
                    let mut l = state(n.p, n.uv.map(Some))?;
                    if l.contains(&Loc::On) && !l.contains(&Loc::Out) {
                        // the curve touches an outline here: a little farther on it is in the faces or not
                        let mut at = n;
                        let arrived = follow_until(on, n, &goals, size, &mut |x| {
                            l = state(x.p, x.uv.map(Some))?;
                            at = *x;
                            Ok(!l.contains(&Loc::On) || l.contains(&Loc::Out))
                        }, &named)?;
                        n = at;
                        // (along an outline to a corner: what leaves the corner was looked at there)
                        if arrived.is_some() || explained(n.p, 2.0 * num!(length.contact.boolean_near)) {
                            continue;
                        }
                    }
                    if l.contains(&Loc::Out) {
                        continue;
                    }
                    if l.contains(&Loc::On) {
                        return Err(touching(format!("{} meet too closely to decide near {:.4?}", named(), n.p)));
                    }
                    let mut goals = goals.clone();
                    goals.push(n.p);
                    let (nodes, i) = follow_until(on, n, &goals, size, &mut |_| Ok(false), &named)?.ok_or_else(|| touching("a curve left"))?;
                    if i + 1 != goals.len() {
                        return Err(touching(format!("{}: a curve that starts at a corner was not found: it goes through {:.4?} and comes to {:.4?}", named(), n.p, goals[i])));
                    }
                    let x = self.spots.len() + starts.len();
                    let c = self.curve(*f, *g, nodes, (x, x), [n.p; 2], on, &named)?;
                    starts.push(Spot { p: n.p, source: Source::Meet { old: *f as u32, tool: *g as u32 } });
                    here.push(c);
                    continue;
                }
                if flat {
                    continue;
                }
                let Some((d, q, uv)) = nearest(on, *p, num!(relative.factor_on_tolerance.boolean_curves) * self.margin) else { continue };
                if d >= num!(length.contact.boolean_close) || explained(q, 100.0 * num!(length.contact.boolean_near)) || state(q, uv.map(Some))? != [Loc::In; 2] {
                    continue;
                }
                if d > num!(length.lies_on.boolean_touch_same) {
                    return Err(nearly(named(), d));
                }
                if !one_sided(on, q, uv, num!(march.nudge.boolean_sections) * self.margin, size) {
                    return Err(touching(format!("{} lie nearly in each other near {:.4?}", named(), q)));
                }
                flat = true;
                contacts.push(Contact { faces: [Some(*f), Some(*g)], edge: None, p: q, beside: [q; 2] });
            }
            fresh.extend(here.into_iter().map(|c| (*f, *g, c.edge, c.from, c.to)));
        }
        self.pairs = pairs;
        self.spots.extend(starts);
        self.contacts.extend(contacts);
        ps.body.vertices = self.spots.iter().map(|s| s.p).collect();
        for (f, g, e, from, to) in fresh {
            let x = ps.body.push_edge(with_ends(e, VertexId(from as u32), VertexId(to as u32))).0;
            ps.src.push(Source::Meet { old: f as u32, tool: g as u32 });
            ps.shared.insert(x);
            ps.lie[0].entry(f).or_default().insert(x);
            ps.lie[1].entry(g).or_default().insert(x);
        }
        Ok(same)
    }

    fn common_spots(&self, ps: &Pieces, f: usize, g: usize) -> Vec<usize> {
        let of = |who: usize, f: usize| -> BTreeSet<usize> {
            let mut l: BTreeSet<usize> = self.inn[who].get(&f).cloned().unwrap_or_default();
            for (x, _) in self.outline(ps, who, f).into_iter().flatten() {
                let v = ps.body.edge_ends(EdgeId(x), false);
                l.extend([v.0 .0 as usize, v.1 .0 as usize]);
            }
            l
        };
        of(0, f).intersection(&of(1, g)).copied().collect()
    }

    #[allow(clippy::too_many_arguments)]
    fn curve(&self, f: usize, g: usize, nodes: Vec<Node>, (from, to): (usize, usize), p: [Vec3; 2], on: [&Skin; 2], named: &dyn Fn() -> String) -> Result<Cut, Stop> {
        let mut s = vec![0.0];
        for w in nodes.windows(2) {
            s.push(s[s.len() - 1] + len3(sub3(w[1].p, w[0].p)) * arc_over_chord(w[0].t, w[1].t));
        }
        if s[s.len() - 1] < num!(length.contact.boolean_close) {
            return Err(nearly(format!("the ends of the curve in which {} meet", named()), s[s.len() - 1]));
        }
        let mut c = Cut { f, g, nodes, s, from, to, edge: Edge::Line { from: VertexId(0), to: VertexId(0) } };
        c.edge = edge_near(&c, on, p, named)?;
        Ok(c)
    }
}

// Two surfaces that cross at p at a very small angle: how far one goes through the other beside p before it comes back; no number below
// `CLOSE` means that they cross in earnest
fn depth(on: [&Skin; 2], p: Vec3, size: f64) -> f64 {
    let (Some(x), Some(y)) = (on[0].level(p, None), on[1].level(p, None)) else { return 0.0 };
    let Some(m) = unit3(cross3(x.n, cross3(x.n, y.n))) else { return 0.0 };
    [-1.0, 1.0].iter().map(|side| {
        let (mut first, mut deep) = (0.0f64, 0.0f64);
        let mut s = num!(march.nudge.boolean_depth);
        while s < size {
            let mut q = add3(p, scale3(m, side * s));
            for _ in 0..int!(steps.retries.boolean_depth) {
                let Some(l) = on[0].level(q, None) else { return f64::MAX };
                q = sub3(q, scale3(l.n, l.d));
            }
            let Some(d) = on[1].level(q, None).map(|l| l.d) else { return f64::MAX };
            if first == 0.0 && d.abs() > num!(iterate.residual.boolean_edge_through) {
                first = d.signum();
            }
            if d.abs() >= num!(length.contact.boolean_close) {
                return f64::MAX;
            }
            if d * first < 0.0 {
                return deep;
            }
            deep = deep.max(d.abs());
            s *= 1.2;
        }
        deep
    }).fold(f64::MAX, f64::min)
}

// two surfaces that touch at q: does one stay on one side of the other round about
fn one_sided(on: [&Skin; 2], q: Vec3, uv: [P2; 2], r: f64, size: f64) -> bool {
    let Some(n) = on[0].level(q, Some(uv[0])).map(|l| l.n) else { return false };
    let (x, y) = frame(n);
    let mut r = r;
    loop {
        let (mut lo, mut hi) = (0.0f64, 0.0f64);
        for k in 0..int!(samples.along.boolean_outside) {
            let a = TAU * f64::from(k) / 16.0;
            let mut s = add3(q, add3(scale3(x, r * a.cos()), scale3(y, r * a.sin())));
            for _ in 0..int!(steps.retries.boolean_one_sided) {
                let Some(l) = on[0].level(s, None) else { return false };
                s = sub3(s, scale3(l.n, l.d));
            }
            let Some(l) = on[1].level(s, None) else { return false };
            (lo, hi) = (lo.min(l.d), hi.max(l.d));
        }
        if lo.min(-hi) < -num!(relative.factor_on_tolerance.boolean_curves) * num!(length.contact.boolean_touch_same) {
            return lo.max(-hi) >= -num!(relative.factor_on_tolerance.boolean_edge_on_edge) * num!(length.contact.boolean_touch_same);
        }
        r *= 2.0;
        if r > num!(march.nudge.boolean_one_sided) * size {
            return false;
        }
    }
}

// ---------------------------------------------------------------------------------------
// the faces in parts

/// the closed ways that these uses make, the face on their left. `next`: where the outline of the face goes on by itself
fn cycles(ps: &Body, uses: &[Use], next: &[Option<usize>], normal: &dyn Fn(Vec3) -> Option<Vec3>) -> Result<Vec<Vec<usize>>, Stop> {
    let lost = |t: &str| touching(format!("the outline of a cut face does not close ({t})"));
    let end = |u: Use, last: bool| -> u32 { let v = ps.edge_ends(EdgeId(u.0), u.1); if last { v.1 .0 } else { v.0 .0 } };
    let mut leave: HashMap<u32, Vec<usize>> = HashMap::new();
    for (i, u) in uses.iter().enumerate() {
        leave.entry(end(*u, false)).or_default().push(i);
    }
    let mut turn: HashMap<u32, HashMap<usize, usize>> = HashMap::new();
    let mut follow = Vec::with_capacity(uses.len());
    for (i, u) in uses.iter().enumerate() {
        let v = end(*u, true);
        let l = leave.get(&v).ok_or_else(|| lost("an end"))?;
        follow.push(match (next[i], l.as_slice()) {
            (Some(n), _) => n,
            (None, [n]) => *n,
            _ => {
                if let std::collections::hash_map::Entry::Vacant(x) = turn.entry(v) {
                    x.insert(around(ps, uses, v, normal)?);
                }
                *turn[&v].get(&i).ok_or_else(|| lost("a branch"))?
            }
        });
    }
    let mut seen = vec![false; uses.len()];
    let mut out = Vec::new();
    for s in 0..uses.len() {
        if seen[s] {
            continue;
        }
        let (mut c, mut h) = (Vec::new(), s);
        while !seen[h] {
            seen[h] = true;
            c.push(h);
            h = follow[h];
        }
        if h != s {
            return Err(lost("two ways into one"));
        }
        out.push(c);
    }
    Ok(out)
}

// at one spot: for every use that arrives the one that leaves next to it, clockwise
fn around(ps: &Body, uses: &[Use], v: u32, normal: &dyn Fn(Vec3) -> Option<Vec3>) -> Result<HashMap<usize, usize>, Stop> {
    let p = ps.pos(VertexId(v));
    let close = || touching(format!("two edges leave the corner {p:.4?} too nearly the same way"));
    let n = normal(p).ok_or_else(|| touching("a cut goes through the tip of a face"))?;
    let (x, y) = frame(n);
    struct Ray<'b> {
        way: Track<'b>,
        end: usize,
        angle: f64,
        leaves: Option<usize>,
        arrives: Option<usize>,
    }
    let mut rays: Vec<Ray> = Vec::new();
    let mut known: HashMap<(u32, usize), usize> = HashMap::new();
    let angle = |q: Vec3| { let d = sub3(q, p); dot3(d, y).atan2(dot3(d, x)) };
    for (i, u) in uses.iter().enumerate() {
        let ends = ps.edge_ends(EdgeId(u.0), u.1);
        for (at, leaves) in [(ends.0, true), (ends.1, false)] {
            if at.0 != v {
                continue;
            }
            // the end of the piece itself, whichever way it is walked
            let end = usize::from(leaves == u.1);
            let k = match known.get(&(u.0, end)) {
                Some(k) => *k,
                None => {
                    let way = Track::new(ps, u.0)?;
                    let (_, d) = (way.c.at)(way.span()[end]);
                    let d = if end == 0 { d } else { scale3(d, -1.0) };
                    let a = dot3(d, y).atan2(dot3(d, x));
                    rays.push(Ray { way, end, angle: a, leaves: None, arrives: None });
                    known.insert((u.0, end), rays.len() - 1);
                    rays.len() - 1
                }
            };
            let slot = if leaves { &mut rays[k].leaves } else { &mut rays[k].arrives };
            if slot.replace(i).is_some() {
                return Err(touching("an edge is walked twice the same way"));
            }
        }
    }
    rays.sort_by(|a, b| a.angle.total_cmp(&b.angle));
    // begin behind the widest gap, so that no bundle of nearly equal ways lies over the end of the list
    let k = rays.len();
    let gap = |i: usize| (rays[i].angle - rays[(i + k - 1) % k].angle).rem_euclid(TAU);
    let first = (0..k).max_by(|&i, &j| gap(i).total_cmp(&gap(j))).unwrap_or(0);
    rays.rotate_left(first);
    let base = rays[0].angle;
    let wrap = |a: f64| (a + 0.5 * TAU).rem_euclid(TAU) - 0.5 * TAU;
    // b lies counter-clockwise of a
    let after = |a: &Ray, b: &Ray| -> Option<bool> {
        let d = wrap(b.angle - a.angle);
        if d.abs() > num!(angle.limit.boolean_around) {
            return Some(d > 0.0);
        }
        let mut r = 0.5 * a.way.room().min(b.way.room());
        let mut said = None;
        while r > num!(march.nudge.boolean_around) * crate::zero::slack() {
            let d = wrap(angle(b.way.off_end(b.end, r)) - angle(a.way.off_end(a.end, r)));
            if d.abs() * r < num!(relative.factor_on_tolerance.boolean_edge_near) * crate::zero::slack() {
                break;
            }
            said = Some(d > 0.0);
            r *= 0.6;
        }
        said
    };
    for i in 1..k {
        let mut j = i;
        while j > 0 && (wrap(rays[j].angle - rays[j - 1].angle).abs() <= num!(angle.limit.boolean_around) || (rays[j].angle - base).rem_euclid(TAU) < (rays[j - 1].angle - base).rem_euclid(TAU)) {
            if after(&rays[j - 1], &rays[j]).ok_or_else(close)? {
                break;
            }
            rays.swap(j, j - 1);
            j -= 1;
        }
    }
    let mut out = HashMap::new();
    for i in 0..k {
        if let Some(h) = rays[i].arrives {
            let n = rays[(i + k - 1) % k].leaves.ok_or_else(|| touching(format!("the edges round the corner {p:.4?} do not bound a face")))?;
            out.insert(h, n);
        }
    }
    Ok(out)
}

/// a part of a face, or several that became one
struct Part {
    who: usize,
    face: usize,
    loops: Vec<Vec<Use>>,
    whole: bool,
    class: Option<Class>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Class {
    In,
    Out,
    /// in a face of the other body whose outside is on the same side
    OnSame,
    OnOther,
}

// `together` of the general boolean, but the way from a hole to what lies round it is slanted and starts on any side of the
// hole: straight up from its highest point it often runs through a corner or along a side, in bodies that touch
fn bundled(skin: &Skin, cycles: &[Vec<Vec<P2>>]) -> Option<Vec<Vec<usize>>> {
    let mut chains: Vec<Vec<P2>> = Vec::new();
    let mut turns: Vec<[i64; 2]> = Vec::new();
    for c in cycles {
        let mut out: Vec<P2> = Vec::new();
        for w in c {
            let to = out.last().map_or(w[0], |l| skin.beside(w[0], *l));
            let d = [to[0] - w[0][0], to[1] - w[0][1]];
            out.extend(w.iter().map(|p| [p[0] + d[0], p[1] + d[1]]));
        }
        let end = *out.last()?;
        let back = skin.beside(out[0], end);
        turns.push(std::array::from_fn(|k| if skin.span[k] > 0.0 { ((back[k] - out[0][k]) / skin.span[k]).round() as i64 } else { 0 }));
        out.push(back);
        chains.push(out);
    }
    let (u, v) = (turns.iter().any(|t| t[0] != 0), turns.iter().any(|t| t[1] != 0));
    if u && v {
        return None;
    }
    let n = cycles.len();
    let open = match (skin.flat, skin.surface) {
        (Flat::Ball { .. }, _) => true,
        (_, Surface::Torus { major, minor, .. }) => crate::sphere_torus::tip_angle(*major, *minor).is_some(),
        _ => false,
    };
    // the picture in even units: a turn is as long as the picture is high
    let all: Vec<P2> = chains.iter().flatten().copied().collect();
    let wide = [0, 1].map(|k| (all.iter().map(|p| p[k]).fold(f64::MIN, f64::max) - all.iter().map(|p| p[k]).fold(f64::MAX, f64::min)).max(num!(guard.division.window)));
    let boxes: Vec<[P2; 2]> = chains.iter().map(|c| [[0, 1].map(|k| c.iter().map(|p| p[k]).fold(f64::MAX, f64::min)), [0, 1].map(|k| c.iter().map(|p| p[k]).fold(f64::MIN, f64::max))]).collect();
    // (in a picture that is not closed: an outline all to one side of the way is not met)
    let beside = |b: &[P2; 2], from: P2, d: P2| {
        let x = [0, 1, 2, 3].map(|k| (b[k & 1][0] - from[0]) * d[1] - (b[k >> 1][1] - from[1]) * d[0]);
        skin.span == [0.0; 2] && (x.iter().all(|x| *x > 0.0) || x.iter().all(|x| *x < 0.0))
    };
    let near = |from: P2, d: P2| -> Option<(usize, bool)> {
        let mut best: Option<(f64, usize, bool)> = None;
        for (j, c) in chains.iter().enumerate().filter(|x| !beside(&boxes[x.0], from, d)) {
            for w in c.windows(2) {
                let a = skin.beside(w[0], from);
                for (s, t) in (0..25).map(|k| (f64::from(k % 5 - 2), f64::from(k / 5 - 2))) {
                    if (s != 0.0 && skin.span[0] == 0.0) || (t != 0.0 && skin.span[1] == 0.0) {
                        continue;
                    }
                    let a = [a[0] + s * skin.span[0] - from[0], a[1] + t * skin.span[1] - from[1]];
                    let c = [a[0] + w[1][0] - w[0][0], a[1] + w[1][1] - w[0][1]];
                    let (x, y) = (a[0] * d[1] - a[1] * d[0], c[0] * d[1] - c[1] * d[0]);
                    if (x >= 0.0) == (y >= 0.0) {
                        continue;
                    }
                    let k = x / (x - y);
                    let up = [a[0] + k * (c[0] - a[0]), a[1] + k * (c[1] - a[1])];
                    let up = (up[0] * d[0] + up[1] * d[1]) / (d[0] * d[0] + d[1] * d[1]);
                    if up > num!(length.contact.spline) && best.map_or(true, |n| up < n.0 * (1.0 - num!(relative.result_check.boolean_prove)) || (up <= n.0 * (1.0 + num!(relative.result_check.boolean_prove)) && x > y)) {
                        best = Some((up, j, x > y));
                    }
                }
            }
        }
        best.map(|b| (b.1, b.2))
    };
    let mut parent: Vec<usize> = (0..=n).collect();
    fn root(p: &mut [usize], mut x: usize) -> usize {
        while p[x] != x {
            x = p[x];
        }
        x
    }
    if std::env::var_os("CADASTER_TRACE").is_some() {
        eprintln!("bundled: turns {turns:?}, span {:?}", skin.span);
        for c in &chains {
            eprintln!("  way {:?}", c.iter().step_by(1 + c.len() / 12).chain(c.last()).map(|p| p.map(|x| (x * num!(output.rounding.boolean_bundled)).round() / num!(output.rounding.boolean_bundled))).collect::<Vec<_>>());
        }
    }
    let mut outer = vec![false; n];
    for (i, c) in chains.iter().enumerate() {
        let round = if v { turns[i][1] } else { turns[i][0] };
        if round.abs() > 1 {
            return None;
        }
        let area: f64 = c.windows(2).map(|w| w[0][0] * w[1][1] - w[1][0] * w[0][1]).sum::<f64>() / 2.0;
        let long: f64 = c.windows(2).map(|w| (w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1])).sum();
        outer[i] = if round == 0 { area > num!(area.zero.boolean) * long * long } else { round < 0 };
    }
    for i in (0..n).filter(|i| !outer[*i]) {
        // from its sides into the face, until another outline is met
        let steps: Vec<[P2; 2]> = chains[i].windows(2).map(|w| [w[0], w[1]]).filter(|w| w[0] != w[1]).collect();
        let mut free = false;
        for k in 0..if steps.is_empty() { 0 } else { 90 } {
            let [a, b] = steps[(k * 7919) % steps.len()];
            let m = [0.5 * (a[0] + b[0]), 0.5 * (a[1] + b[1])];
            // left of the side, seen in even units, and leaning by any angle
            let (dx, dy) = ((b[0] - a[0]) / wide[0], (b[1] - a[1]) / wide[1]);
            let lean = (1.45 * (k as f64 * 2.3 + 0.7).sin()).tan();
            let d = [(-dy + lean * dx) * wide[0], (dx + lean * dy) * wide[1]];
            let l = (d[0] / wide[0]).hypot(d[1] / wide[1]);
            match near(m, d.map(|x| x / l)) {
                // (another hole first: on, until the outer outline is met too)
                Some((j, true)) if j != i => {
                    let (a, b) = (root(&mut parent, i), root(&mut parent, j));
                    parent[a] = b;
                    if (0..n).any(|x| outer[x] && root(&mut parent, x) == b) {
                        break;
                    }
                }
                None => free = true,
                _ => {}
            }
        }
        let own = root(&mut parent, i);
        if !(0..n).any(|x| outer[x] && root(&mut parent, x) == own) {
            // only a face with a pole or a tip in it may do without
            if !open || !free {
                return None;
            }
            let to = root(&mut parent, n);
            parent[own] = to;
        }
    }
    let mut groups: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by_key(|&i| !outer[i]);
    for i in order {
        groups.entry(root(&mut parent, i)).or_default().push(i);
    }
    let mut out: Vec<Vec<usize>> = groups.into_values().collect();
    if out.iter().any(|g| { let o = g.iter().filter(|&&i| outer[i]).count(); o > 1 || (o == 0 && !open) }) {
        return None;
    }
    out.sort_by_key(|g| g.iter().min().copied());
    Some(out)
}

// which closed ways bound one part: the outer one first
fn grouped(b: &mut Body, surface: &Surface, outward: bool, ways: &[Vec<Use>]) -> Result<Vec<Vec<usize>>, Stop> {
    let as_loop = |l: &Vec<Use>| -> Loop { l.iter().map(|u| (EdgeId(u.0), u.1)).collect() };
    if ways.len() == 1 {
        return Ok(vec![vec![0]]);
    }
    b.faces.push(Face { surface: surface.clone(), outward, outer: as_loop(&ways[0]), inner: ways[1..].iter().map(as_loop).collect() });
    let made = Skin::new(b, b.faces.len() - 1, &[]).and_then(|skin| {
        let flat: Vec<Vec<Vec<P2>>> = skin.rims.iter().map(|l| l.iter().map(|r| if r.rev { r.uv.iter().rev().copied().collect() } else { r.uv.clone() }).collect()).collect();
        bundled(&skin, &flat).ok_or_else(|| {
            if std::env::var_os("CADASTER_TRACE").is_some() {
                eprintln!("ways {ways:?}");
            }
            touching(format!("which holes of {} belong to which part", words(b, b.faces.len() - 1)))
        })
    });
    b.faces.pop();
    made
}

fn face_of(surface: &Surface, outward: bool, loops: &[Vec<Use>]) -> Face {
    let mut l: Vec<Loop> = loops.iter().map(|l| l.iter().map(|u| (EdgeId(u.0), u.1)).collect()).collect();
    let outer = l.remove(0);
    Face { surface: surface.clone(), outward, outer, inner: l }
}

impl<'a> Work<'a> {
    fn parts(&self, ps: &mut Pieces) -> Result<Vec<Part>, Stop> {
        let mut out = Vec::new();
        for who in [0, 1] {
            for f in 0..self.a[who].faces.len() {
                let own = self.outline(ps, who, f);
                let new: Vec<u32> = ps.lie[who].get(&f).into_iter().flatten().copied().collect();
                if new.is_empty() {
                    out.push(Part { who, face: f, loops: own, whole: true, class: None });
                    continue;
                }
                let mut uses: Vec<Use> = Vec::new();
                let mut next: Vec<Option<usize>> = Vec::new();
                for l in &own {
                    let s = uses.len();
                    uses.extend(l);
                    next.extend((0..l.len()).map(|i| Some(s + (i + 1) % l.len())));
                }
                let busy: HashSet<u32> = new.iter().flat_map(|x| { let v = ps.body.edge_ends(EdgeId(*x), false); [v.0 .0, v.1 .0] }).collect();
                for (u, n) in uses.iter().zip(&mut next) {
                    if busy.contains(&ps.body.edge_ends(EdgeId(u.0), u.1).1 .0) {
                        *n = None;
                    }
                }
                for x in new {
                    uses.extend([(x, false), (x, true)]);
                    next.extend([None, None]);
                }
                let skin = &self.skins[who][&f];
                let ways: Vec<Vec<Use>> = cycles(&ps.body, &uses, &next, &|p| skin.level(p, None).map(|l| l.n))?.into_iter().map(|c| c.into_iter().map(|h| uses[h]).collect()).collect();
                let face = &self.a[who].faces[f];
                let groups = grouped(&mut ps.body, &face.surface, face.outward, &ways)?;
                let first = out.len();
                out.extend(groups.into_iter().map(|g| Part { who, face: f, loops: g.into_iter().map(|c| ways[c].clone()).collect(), whole: false, class: None }));
                // together they are the face
                let area = |b: &Body, f: &Face| b.face_terms_checked(f).map(|t| t.1);
                let was = area(self.a[who], face);
                let is = out[first..].iter().map(|p| area(&ps.body, &face_of(&face.surface, face.outward, &p.loops))).sum::<Option<f64>>();
                if let (Some(x), Some(y)) = (was, is) {
                    let long: f64 = skin.rims.iter().flatten().flat_map(|r| r.ps.windows(2)).map(|w| len3(sub3(w[1], w[0]))).sum();
                    if (x - y).abs() > num!(relative.result_check.boolean_prove_2) * x + 10.0 * num!(length.same_geometry.boolean_touch_same) * long {
                        return Err(touching(format!("the parts of {} do not add up ({y:.6} of {x:.6} mm2)", self.face_name(who, f))));
                    }
                }
            }
        }
        Ok(out)
    }

    // points in the middle of a part, the freest first
    fn inner(&self, b: &Body, part: &Part, i: usize) -> Result<Vec<Vec3>, Stop> {
        let skin = Skin::new(b, i, &[])?;
        let mut out: Vec<(f64, Vec3)> = Vec::new();
        let mut take = |p: Vec3| -> Result<bool, Stop> {
            let Some(l) = skin.level(p, None).filter(|l| l.far <= l.d.abs() + num!(length.contact.boolean_near)) else { return Ok(false) };
            let q = sub3(p, scale3(l.n, l.d));
            if within(&skin, b, q, l.uv)? != Loc::In {
                return Ok(false);
            }
            let room = skin.rims.iter().flatten().flat_map(|r| r.ps.windows(2)).map(|w| seg_dist(q, w[0], w[1]).0).fold(f64::MAX, f64::min);
            out.push((room, q));
            Ok(true)
        };
        let tris = &self.solids[part.who].tris[part.face];
        for t in tris.iter().step_by(1 + tris.len() / 24) {
            take(scale3(add3(add3(t[0], t[1]), t[2]), 1.0 / 3.0))?;
        }
        let rims: Vec<&Rim> = skin.rims.iter().flatten().collect();
        for r in rims.iter().step_by(1 + rims.len() / 12) {
            let k = r.ps.len() / 2;
            let (p, d) = (scale3(add3(r.ps[k - 1], r.ps[k]), 0.5), sub3(r.ps[k], r.ps[k - 1]));
            let (Some(l), Some(d)) = (skin.level(p, None), unit3(d)) else { continue };
            let left = scale3(cross3(l.n, d), if r.rev { -1.0 } else { 1.0 });
            let mut h = num!(march.step.boolean_inner) * len3(sub3(r.ps[r.ps.len() - 1], r.ps[0])).max(num!(march.step.boolean_hollowed));
            while h > num!(length.contact.boolean_close) {
                if take(add3(p, scale3(left, h)))? {
                    break;
                }
                h *= 0.4;
            }
        }
        out.sort_by(|a, b| b.0.total_cmp(&a.0));
        out.truncate(12);
        Ok(out.into_iter().map(|x| x.1).collect())
    }

    // is a point in the other body: None when that is not certain
    fn side(&self, other: usize, p: Vec3) -> Result<Option<bool>, Stop> {
        let s = &self.solids[other];
        if let Some(x) = s.holds(p, self.margin) {
            return Ok(Some(x));
        }
        // near its skin: from the nearest face itself
        let mut best: Option<(f64, f64)> = None;
        let mut edge = f64::MAX;
        for f in 0..s.tris.len() {
            if boxes_apart((&p, &p), (&s.lo[f], &s.hi[f]), self.margin) || !s.tris[f].iter().any(|t| point_tri_dist(p, t) <= num!(relative.factor_on_tolerance.boolean_assembled) * self.margin) {
                continue;
            }
            let Some(skin) = self.skins[other].get(&f) else { return Ok(None) };
            edge = skin.rims.iter().flatten().flat_map(|r| r.ps.windows(2)).map(|w| seg_dist(p, w[0], w[1]).0).fold(edge, f64::min);
            let Some(l) = skin.level(p, None).filter(|l| l.far <= l.d.abs() + num!(length.contact.boolean_near)) else { continue };
            if within(skin, self.a[other], sub3(p, scale3(l.n, l.d)), l.uv)? == Loc::In && best.map_or(true, |b| l.d.abs() < b.0) {
                best = Some((l.d.abs(), l.d));
            }
        }
        Ok(best.filter(|b| b.0 > num!(length.contact.boolean_close) && b.0 < num!(length.contact.boolean_side) * edge).map(|b| b.1 < 0.0))
    }

    // inside, outside or on the other body, for every part
    fn classes(&self, ps: &Pieces, parts: &mut [Part], same: &HashMap<(usize, usize), bool>) -> Result<(), Stop> {
        let mut group: Vec<usize> = (0..parts.len()).collect();
        fn root(p: &mut [usize], mut x: usize) -> usize {
            while p[x] != x {
                p[x] = p[p[x]];
                x = p[x];
            }
            x
        }
        let mut owner: HashMap<(usize, u32), usize> = HashMap::new();
        for (i, p) in parts.iter().enumerate() {
            for u in p.loops.iter().flatten().filter(|u| !ps.shared.contains(&u.0)) {
                let j = *owner.entry((p.who, u.0)).or_insert(i);
                let (x, y) = (root(&mut group, i), root(&mut group, j));
                group[x] = y;
            }
        }
        let mut of: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
        for i in 0..parts.len() {
            of.entry(root(&mut group, i)).or_default().push(i);
        }
        for l in of.values() {
            let (who, f) = (parts[l[0]].who, parts[l[0]].face);
            let mut said: Option<Class> = None;
            let mut votes = 0;
            // (a part with nothing but shared pieces round it may lie on the other body)
            let faces: Vec<(usize, bool)> = same.iter().filter(|(k, _)| [k.0, k.1][who] == f).map(|(k, s)| ([k.0, k.1][1 - who], *s)).collect();
            if l.len() == 1 && !faces.is_empty() && parts[l[0]].loops.iter().flatten().all(|u| ps.shared.contains(&u.0)) {
                'at: for p in self.inner(&ps.body, &parts[l[0]], l[0])? {
                    for (g, s) in &faces {
                        let skin = &self.skins[1 - who][g];
                        let Some(x) = skin.level(p, None).filter(|x| x.far <= num!(relative.factor_on_tolerance.boolean_assembled) * num!(length.lies_on.boolean_touch_same)) else { continue };
                        match within(skin, self.a[1 - who], p, x.uv)? {
                            Loc::In => {
                                said = Some(if *s { Class::OnSame } else { Class::OnOther });
                                votes = 9;
                                break 'at;
                            }
                            Loc::On => continue 'at,
                            Loc::Out => {}
                        }
                    }
                    break;
                }
            }
            for &i in l {
                if votes >= 3 {
                    break;
                }
                let touched = !parts[i].whole || self.skins[who].contains_key(&parts[i].face);
                let at = if touched { self.inner(&ps.body, &parts[i], i)? } else {
                    let t = &self.solids[who].tris[parts[i].face];
                    t.iter().step_by(1 + t.len() / 8).map(|t| scale3(add3(add3(t[0], t[1]), t[2]), 1.0 / 3.0)).collect()
                };
                for p in at {
                    let Some(x) = self.side(1 - who, p)? else { continue };
                    let c = if x { Class::In } else { Class::Out };
                    if std::env::var_os("CADASTER_TRACE").is_some() {
                        eprintln!("part {i} {} {:?} at {p:?}: {c:?}", self.face_name(who, parts[i].face), parts[i].loops);
                    }
                    if said.is_some_and(|s| s != c) {
                        return Err(touching(format!("{} lies inside and outside at once", self.face_name(who, parts[i].face))));
                    }
                    said = Some(c);
                    votes += 1;
                    break;
                }
            }
            let c = said.ok_or_else(|| touching(format!("whether {} lies inside or outside", self.face_name(who, f))))?;
            l.iter().for_each(|&i| parts[i].class = Some(c));
        }
        Ok(())
    }
}

// ---------------------------------------------------------------------------------------
// the result

/// Combines two bodies that touch: faces that lie in each other, edges in faces, corners on edges, round faces that only touch; and
/// any other two bodies too. What `combine` and `combine_any` refuse as `Touching` is asked here. Lists as `combine_any`.
/// Things nearer together than `SAME` are the same; between `SAME` and `CLOSE` it refuses (`NearlySame`). Faces of the two bodies that go on in
/// one surface become one face. A body that would hang together only along a line or at a point is refused (`LineContact`);
/// a cut that does not take anything gives the body back, a common of two bodies that only touch is `Empty`.
pub fn combine_touching(a: &Body, b: &Body, how: Combine) -> Result<Change, Stop> {
    for x in [a, b] {
        if x.vertices.iter().flatten().any(|v| !v.is_finite()) {
            return Err(stop(Refusal::NotFinite, "a coordinate is not a number"));
        }
        x.check().map_err(|r| stop(r, "the faces of a body do not close"))?;
    }
    let (a, b) = (without_screws(a), without_screws(b));
    let reach = |b: &Body| -> Result<(Vec3, Vec3), Stop> {
        let l: Vec<Vec3> = (0..b.edges.len() as u32).map(|e| Track::new(b, e).map(|t| t.bx)).collect::<Result<Vec<_>, _>>()?.into_iter().flat_map(|b| [b.0, b.1]).collect();
        Ok(box_of(&l))
    };
    let boxes = [reach(&a)?, reach(&b)?];
    if boxes.iter().flat_map(|b| [b.0, b.1]).flatten().any(|v| !(v.abs() <= num!(limit.largest_size.boolean_combined))) {
        return Err(cannot("a body reaches farther than a kilometre"));
    }
    let small = boxes.iter().map(|b| len3(sub3(b.1, b.0))).fold(f64::MAX, f64::min);
    let chord = (num!(mesh.chord.boolean_combined_2) * small).clamp(num!(mesh.chord.boolean_combined), num!(mesh.chord.boolean_stacked_2));
    match attempt(&a, &b, how, chord) {
        Err(s) if s.refusal == Refusal::Touching && chord > num!(mesh.chord.boolean_combined_3) => attempt(&a, &b, how, chord / 4.0).map_err(|t| if t.refusal == Refusal::Touching { s } else { t }),
        r => r,
    }
}

// one try, with the list of what it joined
fn attempt(a: &Body, b: &Body, how: Combine, chord: f64) -> Result<Change, Stop> {
    let trial = crate::zero::Trial::begin();
    let made = attempted(a, b, how, chord)?;
    trial.went();
    Ok(made)
}

fn unchanged(b: &Body, tool: bool) -> Change {
    let of = |n: usize| -> Vec<Source> { (0..n as u32).map(|i| if tool { Source::Tool(i) } else { Source::Old(i) }).collect() };
    Change { faces: of(b.faces.len()), edges: of(b.edges.len()), vertices: of(b.vertices.len()), body: Body { caps: Vec::new(), ..b.clone() } }
}

fn attempted(a: &Body, b: &Body, how: Combine, chord: f64) -> Result<Change, Stop> {
    let mut time = std::time::Instant::now();
    let solids = [Solid::new(a, chord)?, Solid::new(b, chord)?];
    let margin = num!(mesh.heuristic.boolean_attempt) * chord + num!(length.margin.boolean_close);
    clock(&mut time, "touch: meshes");
    let mut w = Work { a: [a, b], solids, skins: Default::default(), pairs: Vec::new(), eds: Default::default(), spots: Vec::new(), at: Default::default(), inn: Default::default(), contacts: Vec::new(), margin };
    if !boxes_apart((&w.solids[0].all.0, &w.solids[0].all.1), (&w.solids[1].all.0, &w.solids[1].all.1), margin) {
        for i in 0..a.faces.len() {
            for j in 0..b.faces.len() {
                let l = near_places(&w.solids[0], i, &w.solids[1], j, margin, num!(mesh.heuristic.boolean_attempt_2) * margin);
                if !l.is_empty() {
                    w.pairs.push((i, j, l));
                }
            }
        }
    }
    for (who, body) in [(0, a), (1, b)] {
        let near: BTreeSet<usize> = w.pairs.iter().map(|p| [p.0, p.1][who]).collect();
        for f in near {
            let avoid: Vec<Vec3> = w.pairs.iter().filter(|p| [p.0, p.1][who] == f).flat_map(|p| p.2.iter().step_by(1 + p.2.len() / 50).copied()).collect();
            w.skins[who].insert(f, Skin::new(body, f, &avoid)?);
            for u in face_edges(&body.faces[f]) {
                if !w.eds[who].contains_key(&u.0 .0) {
                    w.eds[who].insert(u.0 .0, Ed { way: Track::new(body, u.0 .0)?, ends: [0; 2], marks: Vec::new() });
                }
            }
        }
    }
    clock(&mut time, "touch: faces near each other");
    w.meet_edges()?;
    clock(&mut time, "touch: edges");
    w.meet_faces()?;
    clock(&mut time, "touch: edges and faces");
    let mut ps = w.pieces()?;
    w.lying(&mut ps)?;
    let same = w.sections(&mut ps)?;
    clock(&mut time, "touch: curves");
    let mut parts = w.parts(&mut ps)?;
    // the parts as faces of the body of all pieces
    let faces: Vec<Face> = parts.iter().map(|p| { let f = &w.a[p.who].faces[p.face]; face_of(&f.surface, f.outward, &p.loops) }).collect();
    ps.body.faces = faces;
    w.classes(&ps, &mut parts, &same)?;
    clock(&mut time, "touch: parts");
    let stays = |p: &Part| match (how, p.who, p.class) {
        (Combine::Cut, 0, c) => matches!(c, Some(Class::Out | Class::OnOther)),
        (Combine::Cut, _, c) => c == Some(Class::In),
        (Combine::Common, 0, c) => matches!(c, Some(Class::In | Class::OnSame)),
        (Combine::Common, _, c) => c == Some(Class::In),
        (Combine::Fuse, 0, c) => matches!(c, Some(Class::Out | Class::OnSame)),
        (Combine::Fuse, _, c) => c == Some(Class::Out),
    };
    let kept: Vec<usize> = (0..parts.len()).filter(|&i| stays(&parts[i])).collect();
    if std::env::var_os("CADASTER_TRACE").is_some() {
        for (i, p) in parts.iter().enumerate() {
            eprintln!("part {i}: {} {:?} {} {:?}", w.face_name(p.who, p.face), p.class, if stays(p) { "stays" } else { "goes" }, p.loops);
        }
    }
    if kept.is_empty() {
        return Err(stop(Refusal::Empty, "nothing is left"));
    }
    w.no_contact(&ps, &parts, &kept, how)?;
    // one of the two as it was
    for who in [0, 1] {
        if (who == 0 || how != Combine::Cut) && parts.iter().enumerate().all(|(i, p)| (p.who == who || p.class == Some(Class::OnSame) && who == 1) == (kept.binary_search(&i).is_ok() || p.who == who && p.class == Some(Class::OnSame))) {
            return Ok(unchanged(w.a[who], who == 1));
        }
    }
    let (made, whole) = w.assembled(&mut ps, &parts, &kept, how)?;
    clock(&mut time, "touch: assembly");
    let tools = vec![0..b.faces.len()];
    let Work { a, solids, .. } = w;
    let en = Engine { a, solids, skins: Default::default(), spots: Vec::new(), split: Default::default(), cuts: Vec::new(), ties: Vec::new(), margin };
    prove(&en, &made, &whole, &tools, how, chord)?;
    clock(&mut time, "touch: proof");
    Ok(made)
}

impl<'a> Work<'a> {
    // the places where the skins only touch: not both of them may be left
    fn no_contact(&self, ps: &Pieces, parts: &[Part], kept: &[usize], how: Combine) -> Result<(), Stop> {
        let holds = |who: usize, f: usize, p: Vec3| -> Result<bool, Stop> {
            for &i in kept.iter().filter(|&&i| parts[i].who == who && parts[i].face == f) {
                let skin = Skin::new(&ps.body, i, &[])?;
                if skin.level(p, None).map_or(Ok(false), |l| within(&skin, &ps.body, p, l.uv).map(|x| x != Loc::Out))? {
                    return Ok(true);
                }
            }
            Ok(false)
        };
        for c in &self.contacts {
            let mut stays = true;
            for who in [0, 1] {
                stays &= match (c.faces[who], c.edge) {
                    (Some(f), _) => holds(who, f, c.beside[who])?,
                    (None, Some((_, e, t))) => {
                        let all = self.eds[who][&e].all();
                        let k = all.windows(2).position(|w| w[0].0 <= t && t <= w[1].0).unwrap_or(0);
                        let x = ps.of[who][e as usize][k].0;
                        kept.iter().any(|&i| parts[i].loops.iter().flatten().any(|u| u.0 == x))
                    }
                    _ => false,
                };
            }
            if stays {
                return Err(by_a_line(how, c.p));
            }
        }
        // corners in the middle of a face
        for who in [0, 1] {
            for (f, l) in &self.inn[who] {
                for &s in l {
                    let used = |own: bool| kept.iter().any(|&i| (parts[i].who == who && parts[i].face == *f) == own && parts[i].loops.iter().flatten().any(|u| { let v = ps.body.edge_ends(EdgeId(u.0), false); v.0 .0 as usize == s || v.1 .0 as usize == s }));
                    if used(false) && !used(true) && holds(who, *f, self.spots[s].p)? {
                        return Err(by_a_line(how, self.spots[s].p));
                    }
                }
            }
        }
        Ok(())
    }

    // the kept parts as one body; with it the faces of the part that went through as they were
    fn assembled(&self, ps: &mut Pieces, parts: &[Part], kept: &[usize], how: Combine) -> Result<(Change, HashSet<usize>), Stop> {
        let middle = |b: &Body, x: u32| Track::new(b, x).map_or([0.0; 3], |t| t.share(0.5));
        let over = |p: &Part| p.who == 1 && how == Combine::Cut;
        // every part as it stands in the result
        let mut faces: Vec<(Part, Face)> = Vec::new();
        for &i in kept {
            let p = &parts[i];
            let f = &self.a[p.who].faces[p.face];
            let mut loops = p.loops.clone();
            let (mut surface, mut outward) = (f.surface.clone(), f.outward);
            if over(p) {
                for l in &mut loops {
                    l.reverse();
                    l.iter_mut().for_each(|u| u.1 = !u.1);
                }
                if let Surface::Plane { normal, .. } = &mut surface { *normal = scale3(*normal, -1.0) } else { outward = !outward }
            }
            let face = face_of(&surface, outward, &loops);
            faces.push((Part { who: p.who, face: p.face, loops, whole: p.whole, class: p.class }, face));
        }
        // every piece once each way
        let mut uses: HashMap<u32, Vec<(usize, bool)>> = HashMap::new();
        for (i, f) in faces.iter().enumerate() {
            for u in f.0.loops.iter().flatten() {
                uses.entry(u.0).or_default().push((i, u.1));
            }
        }
        for (x, l) in &uses {
            if l.len() > 2 {
                return Err(by_a_line(how, middle(&ps.body, *x)));
            }
            if l.len() != 2 || l[0].1 == l[1].1 {
                return Err(touching(format!("the parts do not close near {:.4?}", middle(&ps.body, *x))));
            }
        }
        self.umbrellas(ps, &faces, how)?;
        // what goes on in one surface becomes one face
        let mut group: Vec<usize> = (0..faces.len()).collect();
        let normal = |f: &Face, p: Vec3| -> Option<Vec3> {
            let n = match &f.surface { Surface::Spline(_) => return None, s => crate::spline::level(s, p)?.1 };
            Some(scale3(n, if f.outward { 1.0 } else { -1.0 }))
        };
        let mut order: Vec<u32> = uses.keys().copied().filter(|x| ps.shared.contains(x)).collect();
        order.sort_unstable();
        for x in order {
            let (i, j) = (uses[&x][0].0, uses[&x][1].0);
            if i == j {
                continue;
            }
            let ((p, f), (q, g)) = (&faces[i], &faces[j]);
            let one = if p.who == q.who { p.face == q.face } else {
                let way = Track::new(&ps.body, x)?;
                let size = f64::max(num!(relative.factor_on_tolerance.boolean_assembled) * way.room(), 1.0);
                between_surfaces(&f.surface, &g.surface, way.share(0.5), size).is_some_and(|d| d.0 <= num!(relative.factor_on_tolerance.boolean_assembled) * num!(length.lies_on.boolean_touch_same))
                    && match (normal(f, way.share(0.5)), normal(g, way.share(0.5))) { (Some(n), Some(m)) => dot3(n, m) > 0.0, _ => f.outward == g.outward }
            };
            if one {
                let (x, y) = (group[i].min(group[j]), group[i].max(group[j]));
                group.iter_mut().filter(|g| **g == y).for_each(|g| *g = x);
            }
        }
        let source = |p: &Part| if p.who == 0 { Source::Old(p.face as u32) } else { Source::Tool(p.face as u32) };
        let mut out: Vec<(Source, Face)> = Vec::new();
        let mut whole: HashSet<usize> = HashSet::new();
        for i in 0..faces.len() {
            let of: Vec<usize> = (0..faces.len()).filter(|&k| group[k] == i).collect();
            if of.is_empty() {
                continue;
            }
            match self.one_face(ps, &faces, &of)? {
                Some(l) => out.extend(l.into_iter().map(|f| (source(&faces[of[0]].0), f))),
                None => {
                    for &k in &of {
                        let p = &faces[k].0;
                        if p.who == 0 && p.whole {
                            whole.insert(p.face);
                        }
                        out.push((source(p), faces[k].1.clone()));
                    }
                }
            }
        }
        out.sort_by_key(|x| match x.0 { Source::Old(k) => (0, k), Source::Tool(k) => (1, k), _ => (2, 0) });
        ps.body.faces = out.iter().map(|x| x.1.clone()).collect();
        let vertices = self.spots.iter().map(|s| s.source).collect();
        let mut made = Change { body: ps.body.clone(), faces: out.iter().map(|x| x.0).collect(), edges: ps.src.clone(), vertices };
        // corners at which the other body has something
        let mut loose: HashSet<u32> = (0..self.spots.len()).filter(|&s| !matches!(self.spots[s].source, Source::Old(_) | Source::Tool(_))).map(|s| s as u32).collect();
        loose.extend(self.inn.iter().flat_map(|l| l.values()).flatten().map(|s| *s as u32));
        loose.extend(ps.shared.iter().flat_map(|x| { let v = ps.body.edge_ends(EdgeId(*x), false); [v.0 .0, v.1 .0] }));
        straight(&mut made, &loose);
        unseam(&mut made);
        prune(&mut made);
        Ok((made, whole))
    }

    // the faces round every corner make one fan
    fn umbrellas(&self, ps: &Pieces, faces: &[(Part, Face)], how: Combine) -> Result<(), Stop> {
        let mut met: HashSet<usize> = (self.a[0].vertices.len() + self.a[1].vertices.len()..self.spots.len()).collect();
        met.extend(self.at[1].iter().filter(|s| **s < self.a[0].vertices.len()));
        met.extend(self.eds.iter().flat_map(|l| l.values()).flat_map(|e| e.marks.iter().map(|m| m.1)));
        met.extend(self.inn.iter().flat_map(|l| l.values()).flatten());
        // the ends of pieces at a corner, joined by the faces between them
        let mut ends: BTreeMap<u32, Vec<[(u32, bool); 2]>> = BTreeMap::new();
        for l in faces.iter().flat_map(|f| &f.0.loops) {
            for (i, u) in l.iter().enumerate() {
                let n = l[(i + 1) % l.len()];
                // (the end of the piece itself: its last is `true`)
                ends.entry(ps.body.edge_ends(EdgeId(u.0), u.1).1 .0).or_default().push([(u.0, !u.1), (n.0, n.1)]);
            }
        }
        for (v, l) in ends {
            let mut one: HashSet<(u32, bool)> = l[0].into_iter().collect();
            loop {
                let had = one.len();
                for x in &l {
                    if x.iter().any(|y| one.contains(y)) {
                        one.extend(x);
                    }
                }
                if one.len() == had {
                    break;
                }
            }
            if l.iter().any(|x| !one.contains(&x[0])) {
                // (a corner that the other body does not come to is as it was)
                if met.contains(&(v as usize)) {
                    return Err(by_a_line(how, ps.body.pos(VertexId(v))));
                }
            }
        }
        Ok(())
    }

    // several parts of one surface as one face, or as several where they come apart; None: they stay as they are
    fn one_face(&self, ps: &mut Pieces, faces: &[(Part, Face)], of: &[usize]) -> Result<Option<Vec<Face>>, Stop> {
        let all: HashSet<Use> = of.iter().flat_map(|&i| faces[i].0.loops.iter().flatten().copied()).collect();
        // the seams of the old faces stay
        let mut seams: HashSet<u32> = HashSet::new();
        for &i in of {
            let p = &faces[i].0;
            let mut seen = HashSet::new();
            for (x, _) in self.outline(ps, p.who, p.face).into_iter().flatten() {
                if !seen.insert(x) {
                    seams.insert(x);
                }
            }
        }
        let rest: Vec<Use> = of.iter().flat_map(|&i| faces[i].0.loops.iter().flatten().copied()).filter(|u| seams.contains(&u.0) || !all.contains(&(u.0, !u.1))).collect();
        if rest.len() == all.len() || rest.is_empty() {
            return Ok(None);
        }
        let f = &faces[of[0]].1;
        let skin_of = &faces[of[0]].0;
        let skin = self.skins[skin_of.who].get(&skin_of.face).ok_or_else(|| touching("a face that was not laid flat"))?;
        let side = if (skin.side > 0.0) == f.outward && !matches!(f.surface, Surface::Plane { .. }) || matches!((&f.surface, skin.surface), (Surface::Plane { normal: n, .. }, Surface::Plane { normal: m, .. }) if dot3(*n, *m) > 0.0) { 1.0 } else { -1.0 };
        let ways: Vec<Vec<Use>> = cycles(&ps.body, &rest, &vec![None; rest.len()], &|p| skin.level(p, None).map(|l| scale3(l.n, side)))?.into_iter().map(|c| c.into_iter().map(|h| rest[h]).collect()).collect();
        let area = |b: &Body, f: &Face| b.face_terms_checked(f).map(|t| t.1);
        let was = of.iter().map(|&i| area(&ps.body, &faces[i].1)).sum::<Option<f64>>();
        let made: Vec<Face> = grouped(&mut ps.body, &f.surface, f.outward, &ways)?.into_iter().map(|g| face_of(&f.surface, f.outward, &g.into_iter().map(|c| ways[c].clone()).collect::<Vec<_>>())).collect();
        // (a ball or a ring that is whole again cannot be held without a seam: its parts stay)
        let is = made.iter().map(|f| area(&ps.body, f)).sum::<Option<f64>>();
        let fits = matches!((was, is), (Some(x), Some(y)) if (x - y).abs() <= num!(relative.result_check.boolean_prove_2) * x + num!(relative.result_check.boolean_prove_2));
        // (a spline face alone is an open mesh, which is refused as such: the proof meshes it with the rest)
        let meshed = matches!(f.surface, Surface::Plane { .. } | Surface::Spline(_)) || made.iter().all(|f| {
            let alone = Body { vertices: ps.body.vertices.clone(), edges: ps.body.edges.clone(), faces: vec![f.clone()], caps: Vec::new() };
            alone.mesh_checked(num!(mesh.chord.boolean_stacked)).is_ok()
        });
        Ok((fits && meshed).then_some(made))
    }
}

// corners with nothing but two edges of one curve: the two become one edge
fn straight(c: &mut Change, loose: &HashSet<u32>) {
    let mut at: BTreeMap<u32, BTreeSet<u32>> = BTreeMap::new();
    for u in c.body.faces.iter().flat_map(face_edges) {
        let v = c.body.edge_ends(u.0, false);
        for v in [v.0 .0, v.1 .0] {
            at.entry(v).or_default().insert(u.0 .0);
        }
    }
    let corners: Vec<u32> = at.keys().copied().collect();
    for v in corners {
        let [x, y] = at[&v].iter().copied().collect::<Vec<_>>()[..] else { continue };
        if !loose.contains(&v) && c.edges[x as usize] != c.edges[y as usize] {
            continue;
        }
        let Some((e, turned)) = joined(&c.body, x, y, VertexId(v)) else { continue };
        // x takes the place of both, y goes: in every loop they stand behind each other
        c.body.edges[x as usize] = e;
        for l in c.body.faces.iter_mut().flat_map(|f| std::iter::once(&mut f.outer).chain(f.inner.iter_mut())) {
            l.retain(|u| u.0 .0 != y);
            l.iter_mut().filter(|u| u.0 .0 == x).for_each(|u| u.1 = u.1 != turned);
        }
        c.edges[x as usize] = c.edges[x as usize].min(c.edges[y as usize]);
        for l in at.values_mut() {
            if l.remove(&y) {
                l.insert(x);
            }
        }
    }
}

// one edge for two that meet in v, and whether it runs against the first
fn joined(b: &Body, x: u32, y: u32, v: VertexId) -> Option<(Edge, bool)> {
    let (ex, ey) = (b.edge_ends(EdgeId(x), false), b.edge_ends(EdgeId(y), false));
    if ex.0 == ex.1 || ey.0 == ey.1 {
        return None;
    }
    let (from, to) = (if ex.0 == v { ex.1 } else { ex.0 }, if ey.0 == v { ey.1 } else { ey.0 });
    // the new edge runs from the far end of x over v to the far end of y
    let (rx, ry) = (ex.0 == v, ey.1 == v);
    let (p, m, q) = (b.pos(from), b.pos(v), b.pos(to));
    let near = |a: Vec3, b: Vec3| len3(sub3(a, b)) <= num!(relative.factor_on_tolerance.boolean_assembled) * num!(length.same_point.boolean_touch_same);
    let sweep = |e: u32| b.edge_curve(EdgeId(e)).map(|c| (c.cuts[c.cuts.len() - 1] - c.cuts[0]).abs());
    match (&b.edges[x as usize], &b.edges[y as usize]) {
        (Edge::Line { .. }, Edge::Line { .. }) => {
            let (d, k) = seg_dist(m, p, q);
            (from != to && d <= num!(length.lies_on.boolean_touch_same) && k > 0.0 && k < 1.0).then_some((Edge::Line { from, to }, rx))
        }
        (Edge::Arc { center: c, axis: z, radius: r, .. }, Edge::Arc { center: o, axis: w, radius: s, .. }) => {
            if !near(*c, *o) || (r - s).abs() > num!(relative.factor_on_tolerance.boolean_assembled) * num!(length.same_geometry.boolean_touch_same) || len3(cross3(*z, *w)) > num!(angle.parallel.boolean) || (dot3(*z, *w) > 0.0) != (rx == ry) || sweep(x)? + sweep(y)? > TAU + num!(angle.parallel.boolean) {
                return None;
            }
            let axis = if rx { scale3(*z, -1.0) } else { *z };
            if from == to {
                return Some((Edge::Circle { center: *c, axis, radius: *r, vertex: from }, rx));
            }
            (sweep(x)? + sweep(y)? < TAU - num!(angle.full_turn.boolean)).then_some((Edge::Arc { from, to, center: *c, axis, radius: *r }, rx))
        }
        (Edge::EllipseArc { center: c, major: a, minor: i, .. }, Edge::EllipseArc { center: o, major: d, minor: j, .. }) => {
            let (z, w) = (cross3(*a, *i), cross3(*d, *j));
            let shape = |u: Vec3, t: Vec3| near(u, t) || near(u, scale3(t, -1.0));
            if !near(*c, *o) || !shape(*a, *d) || !shape(*i, *j) || (dot3(z, w) > 0.0) != (rx == ry) || from == to || sweep(x)? + sweep(y)? > TAU - num!(angle.full_turn.boolean) {
                return None;
            }
            Some((Edge::EllipseArc { from, to, center: *c, major: *a, minor: if rx { scale3(*i, -1.0) } else { *i } }, rx))
        }
        (Edge::Spline { curve: c, range: r, meet, .. }, Edge::Spline { curve: d, range: s, .. }) if c == d && from != to => {
            let (r, s) = (if rx { [r[1], r[0]] } else { *r }, if ry { [s[1], s[0]] } else { *s });
            let on = (r[1] - s[0]).abs() <= num!(param.range_end.boolean) * (1.0 + r[1].abs()) && (r[1] - r[0]) * (s[1] - s[0]) > 0.0;
            on.then(|| (Edge::Spline { from, to, curve: c.clone(), range: [r[0], s[1]], meet: meet.clone() }, rx))
        }
        _ => None,
    }
}

/// `stacked`, but refused where faces of the two bodies go on in one surface beside the joint: there `combine_touching` makes one
/// face of them, as the kernel does everywhere
pub fn stacked_apart(a: &Body, b: &Body) -> Result<Body, Stop> {
    let made = stacked(a, b)?;
    // (the faces of a come first, but for the one that is gone)
    let first = a.faces.len() - 1;
    let mut owner: HashMap<u32, usize> = HashMap::new();
    for (i, f) in made.faces.iter().enumerate() {
        for u in face_edges(f) {
            let Some(j) = owner.insert(u.0 .0, i).filter(|j| (*j < first) != (i < first)) else { continue };
            let (g, way) = (&made.faces[j], Track::new(&made, u.0 .0)?);
            let m = way.share(0.5);
            if between_surfaces(&f.surface, &g.surface, m, f64::max(num!(relative.factor_on_tolerance.boolean_assembled) * way.room(), 1.0)).is_some_and(|d| d.0 <= num!(relative.factor_on_tolerance.boolean_assembled) * num!(length.lies_on.boolean_touch_same) && d.1 == (f.outward == g.outward)) {
                return Err(cannot("faces of the two bodies go on in one surface"));
            }
        }
    }
    Ok(made)
}

/// walls that are tangent to each other in a place and cross there: a body with its mirror image
#[path = "boolean_saddle.rs"]
mod saddle;
pub use saddle::{combine_crossing, combine_crossing_unless};
