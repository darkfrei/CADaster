// the general boolean (docs/research-boolean-any.md): cut, fuse and common between bodies whose faces lie on
// any surfaces of the kernel. The ends of the intersection curves are found first, as the points where an edge
// of one body goes through a face of the other; the curves are followed from end to end (closed ones from places
// that the meshes show); the faces are split along them; which side a part lies on follows from the direction of
// its curves; and every result is proved along lines against the meshes of the two bodies before it is given out.

use crate::boolean::Combine;
use crate::boolean_pool::{add3, len3, scale3, unit3};
use crate::clear::{closed, mesh_volume};
use crate::drill::{point_in_mesh, point_tri_dist, ray_tri};
use crate::geom::{cross3, dot3, sub3};
use crate::local::{change, stop, words, Change, Source, Stop};
use crate::mesh::Mesh;
use crate::model::*;
use crate::refusal::Refusal;
use crate::screw::{arc_nurbs, chain_knots, helix_ctrl, DEG};
use crate::sphere_torus::tip_angle;
use crate::spline::SplineCurve;
use crate::spline_surface::SplineSurface;
use crate::boolean_any_trim::*;
use std::collections::{BTreeMap, HashMap, HashSet};

pub(crate) type P2 = [f64; 2];

/// how far a new spline edge may lie off its two surfaces (mm)
#[allow(dead_code)] pub(crate) const FIT: f64 = crate::numbers::DEFAULT.length.lies_on.boolean_fit;
/// nothing is decided about points nearer together than this (mm)
#[allow(dead_code)] pub(crate) const NEAR: f64 = crate::numbers::DEFAULT.length.contact.boolean_near;
/// surfaces farther apart than this do not touch (mm)
#[allow(dead_code)] pub(crate) const APART: f64 = crate::numbers::DEFAULT.length.contact.boolean_apart;
/// a direction or a normal turns by no more than this in one step along a curve (radians)
#[allow(dead_code)] pub(crate) const TURN: f64 = crate::numbers::DEFAULT.angle.limit.boolean_turn;
/// sine of the smallest angle at which two surfaces cross
#[allow(dead_code)] pub(crate) const FLAT: f64 = crate::numbers::DEFAULT.angle.tangent.boolean_flat;

pub(crate) fn touching(text: impl Into<String>) -> Stop {
    stop(Refusal::Touching, text)
}

pub(crate) fn cannot(text: impl Into<String>) -> Stop {
    stop(Refusal::Unsupported, text)
}

// debugging aid: with CADASTER_TIMES=1 the time a stage took
pub(crate) fn clock(t: &mut std::time::Instant, what: &str) {
    if std::env::var_os("CADASTER_TIMES").is_some() {
        eprintln!("boolean any: {what} {:?}", t.elapsed());
    }
    *t = std::time::Instant::now();
}

// ---------------------------------------------------------------------------------------
// twisted bodies as spline bodies

/// the body with every screw face as the spline surface that STEP gets for it (an exact cylinder where the screw is
/// one) and every helix as the spline beside it; faces, edges and vertices keep their numbers
pub(crate) fn without_screws(b: &Body) -> Body {
    if !b.has_screw() {
        return b.clone();
    }
    let n = b.spline_pieces();
    let (knots, mults) = chain_knots(n, DEG);
    let mut out = b.clone();
    out.caps.clear();
    for e in &mut out.edges {
        if let Edge::Helix { from, to, angle, rise } = *e {
            let points = helix_ctrl(b.vertices[from.0 as usize], angle, rise, n);
            let curve = SplineCurve { degree: DEG, points, weights: None, knots: knots.clone(), mults: mults.clone(), closed: false };
            *e = Edge::Spline { from, to, curve: Box::new(curve), range: [0.0, 1.0], meet: None };
        }
    }
    for f in &mut out.faces {
        let Surface::Screw { gen, angle, rise } = &f.surface else { continue };
        let (angle, rise) = (*angle, *rise);
        let axis = [0.0, 0.0, 1.0];
        let wall = match gen {
            Generator::Line { from, to } if (from[0] - to[0]).hypot(from[1] - to[1]) < num!(length.same_point.boolean) && from[0].hypot(from[1]) > num!(length.zero_edge.solids) => Some((from[0].hypot(from[1]), to[2] < from[2])),
            Generator::Arc { center, radius, sweep, .. } if center[0].hypot(center[1]) < num!(length.same_point.boolean) => Some((*radius, *sweep > 0.0)),
            _ => None,
        };
        if let Some((radius, out_way)) = wall {
            f.outward = out_way == f.outward;
            f.surface = Surface::Cylinder { origin: [0.0; 3], axis, radius };
            continue;
        }
        let (rows, weights, ku, mu): (Vec<Vec3>, Option<Vec<f64>>, Vec<f64>, Vec<usize>) = match gen {
            Generator::Line { from, to } => (vec![*from, *to], None, vec![0.0, 1.0], vec![2, 2]),
            Generator::Arc { center, z, radius, start, sweep } => {
                let (p, w, k, m) = arc_nurbs(*center, *radius, *start, *sweep);
                (p.iter().map(|q| [q[0], q[1], *z]).collect(), Some(w), k, m)
            }
        };
        let nv = DEG * n + 1;
        let s = SplineSurface {
            degree: [mu[0] - 1, DEG],
            nv,
            points: rows.iter().flat_map(|p| helix_ctrl(*p, angle, rise, n)).collect(),
            weights: weights.map(|w| w.iter().flat_map(|x| std::iter::repeat(*x).take(nv)).collect()),
            knots: [ku, knots.clone()],
            mults: [mu, mults.clone()],
            closed: [false; 2],
        };
        f.surface = Surface::Spline(std::sync::Arc::new(s));
    }
    out
}

// ---------------------------------------------------------------------------------------
// a body with its mesh, and places where two faces come near each other

pub(crate) struct Solid {
    pub mesh: Mesh,
    pub tris: Vec<Vec<[Vec3; 3]>>,
    pub lo: Vec<Vec3>,
    pub hi: Vec<Vec3>,
    pub all: (Vec3, Vec3),
}

pub(crate) fn box_of(p: &[Vec3]) -> (Vec3, Vec3) {
    (std::array::from_fn(|k| p.iter().map(|q| q[k]).fold(f64::MAX, f64::min)), std::array::from_fn(|k| p.iter().map(|q| q[k]).fold(f64::MIN, f64::max)))
}

pub(crate) fn boxes_apart(a: (&Vec3, &Vec3), b: (&Vec3, &Vec3), m: f64) -> bool {
    (0..3).any(|k| a.0[k] > b.1[k] + m || b.0[k] > a.1[k] + m)
}

impl Solid {
    pub fn new(body: &Body, chord: f64) -> Result<Solid, Stop> {
        let mesh = body.mesh_checked(chord).map_err(|_| cannot("a face of the body cannot be meshed"))?;
        let n = body.faces.len();
        let mut tris = vec![Vec::new(); n];
        for (t, f) in mesh.triangles.iter().zip(&mesh.face_of) {
            tris[*f as usize].push(t.map(|i| mesh.points[i as usize]));
        }
        let boxes: Vec<(Vec3, Vec3)> = tris.iter().map(|t| box_of(t.as_flattened())).collect();
        let all = box_of(&boxes.iter().flat_map(|b| [b.0, b.1]).collect::<Vec<_>>());
        Ok(Solid { mesh, tris, lo: boxes.iter().map(|b| b.0).collect(), hi: boxes.iter().map(|b| b.1).collect(), all })
    }

    // does the body hold this point: None when it is within m of the skin
    pub fn holds(&self, p: Vec3, m: f64) -> Option<bool> {
        if boxes_apart((&p, &p), (&self.all.0, &self.all.1), 0.0) {
            return (0..3).any(|k| p[k] < self.all.0[k] - m || p[k] > self.all.1[k] + m).then_some(false);
        }
        for f in 0..self.tris.len() {
            if !boxes_apart((&p, &p), (&self.lo[f], &self.hi[f]), m) && self.tris[f].iter().any(|t| point_tri_dist(p, t) <= m) {
                return None;
            }
        }
        Some(point_in_mesh(&self.mesh, p))
    }
}

// the points nearest to each other on two segments
pub(crate) fn segs_near(p: Vec3, q: Vec3, a: Vec3, b: Vec3) -> (Vec3, Vec3) {
    let (d1, d2, r) = (sub3(q, p), sub3(b, a), sub3(p, a));
    let (e, f, g, h, c) = (dot3(d1, d1), dot3(d2, d2), dot3(d1, d2), dot3(d1, r), dot3(d2, r));
    let den = e * f - g * g;
    let mut s = if den > num!(relative.degenerate.boolean) * e * f { ((g * c - h * f) / den).clamp(0.0, 1.0) } else { 0.5 };
    let t = if f > 0.0 { ((g * s + c) / f).clamp(0.0, 1.0) } else { 0.0 };
    if e > 0.0 {
        s = ((g * t - h) / e).clamp(0.0, 1.0);
    }
    (add3(p, scale3(d1, s)), add3(a, scale3(d2, t)))
}

// points where two triangles cross; when they do not, the place where they come within m of each other
pub(crate) fn tris_meet(t: &[Vec3; 3], u: &[Vec3; 3], m: f64, out: &mut Vec<Vec3>) {
    let (a, b) = (box_of(t), box_of(u));
    if boxes_apart((&a.0, &a.1), (&b.0, &b.1), m) {
        return;
    }
    // (planes apart: the usual case)
    for (x, y) in [(t, u), (u, t)] {
        if let Some(n) = unit3(cross3(sub3(x[1], x[0]), sub3(x[2], x[0]))) {
            let d = y.map(|p| dot3(sub3(p, x[0]), n));
            if d.iter().all(|v| *v > m) || d.iter().all(|v| *v < -m) {
                return;
            }
        }
    }
    let had = out.len();
    for (x, y) in [(t, u), (u, t)] {
        for k in 0..3 {
            let d = sub3(x[(k + 1) % 3], x[k]);
            if let Some(s) = ray_tri(x[k], d, y).filter(|s| (0.0..=1.0).contains(s)) {
                out.push(add3(x[k], scale3(d, s)));
            }
        }
    }
    if out.len() > had {
        return;
    }
    let mut best = (m, None);
    for i in 0..3 {
        for j in 0..3 {
            let (p, q) = segs_near(t[i], t[(i + 1) % 3], u[j], u[(j + 1) % 3]);
            let d = len3(sub3(p, q));
            if d <= best.0 {
                best = (d, Some(scale3(add3(p, q), 0.5)));
            }
        }
        for (p, y) in [(t[i], u), (u[i], t)] {
            let d = point_tri_dist(p, y);
            if d < best.0 {
                best = (d, Some(p));
            }
        }
    }
    out.extend(best.1);
}

// the places where face i of a and face j of b come within m of each other, no two nearer than `grain`
pub(crate) fn near_places(a: &Solid, i: usize, b: &Solid, j: usize, m: f64, grain: f64) -> Vec<Vec3> {
    if boxes_apart((&a.lo[i], &a.hi[i]), (&b.lo[j], &b.hi[j]), m) {
        return Vec::new();
    }
    let pick = |s: &Solid, f: usize, lo: &Vec3, hi: &Vec3| -> Vec<[Vec3; 3]> {
        s.tris[f].iter().filter(|t| { let x = box_of(*t); !boxes_apart((&x.0, &x.1), (lo, hi), m) }).copied().collect()
    };
    let ta = pick(a, i, &b.lo[j], &b.hi[j]);
    let tb = pick(b, j, &a.lo[i], &a.hi[i]);
    let mut out = Vec::new();
    for t in &ta {
        for u in &tb {
            tris_meet(t, u, m, &mut out);
        }
    }
    let mut seen = HashSet::new();
    out.retain(|p| seen.insert(p.map(|x| (x / grain).round() as i64)));
    out
}

// ---------------------------------------------------------------------------------------
// the faces split along the curves

/// a new vertex and where it comes from
pub(crate) struct Spot {
    pub p: Vec3,
    pub source: Source,
}

// one end of a curve in a face: its point, and where the curve ends on the face's own outline: the use of the edge
pub(crate) type Tie = (usize, Option<(usize, usize)>);

/// an edge of the result before it has a number
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Debug)]
enum Key {
    /// piece k of an edge of body `who`
    Old(usize, u32, u32),
    Cut(usize),
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Debug)]
enum Point {
    Old(usize, u32),
    New(usize),
}

type Half = (Key, bool);

/// a part of a face
struct Part {
    who: usize,
    face: usize,
    loops: Vec<Vec<Half>>,
    /// true: inside the other body
    inside: Option<bool>,
}

pub(crate) struct Engine<'a> {
    pub a: [&'a Body; 2],
    pub solids: [Solid; 2],
    pub skins: [BTreeMap<usize, Skin<'a>>; 2],
    pub spots: Vec<Spot>,
    /// per edge: the new points on it, in order (parameter, spot)
    pub split: [BTreeMap<u32, Vec<(f64, usize)>>; 2],
    pub cuts: Vec<Cut>,
    /// per curve: its two ends in the first and in the second face
    pub ties: Vec<[[Tie; 2]; 2]>,
    pub margin: f64,
}

impl<'a> Engine<'a> {
    fn named(&self, f: usize, g: usize) -> String {
        format!("{} of the part and {} of the tool", words(self.a[0], f), words(self.a[1], g))
    }

    // the pieces of an old edge, in its own direction
    fn pieces(&self, who: usize, e: u32) -> u32 {
        self.split[who].get(&e).map_or(1, |l| l.len() as u32 + 1)
    }

    fn ends(&self, k: Key) -> [Point; 2] {
        match k {
            Key::Cut(c) => [Point::New(self.cuts[c].from), Point::New(self.cuts[c].to)],
            Key::Old(who, e, i) => {
                let (a, b) = self.a[who].edge_ends(EdgeId(e), false);
                let l = self.split[who].get(&e);
                let new = |i: usize| Point::New(l.map_or(0, |l| l[i].1));
                [if i == 0 { Point::Old(who, a.0) } else { new(i as usize - 1) }, if i + 1 == self.pieces(who, e) { Point::Old(who, b.0) } else { new(i as usize) }]
            }
        }
    }

    // finds the curves
    pub(crate) fn curves(&mut self, pairs: &[(usize, usize, Vec<Vec3>)]) -> Result<(), Stop> {
        // the edges of each body through the faces of the other: every edge and face once
        let mut found: [HashMap<(u32, usize), Vec<usize>>; 2] = [HashMap::new(), HashMap::new()];
        for (f, g, _) in pairs {
            for who in [0, 1] {
                let (own, other) = if who == 0 { (*f, *g) } else { (*g, *f) };
                let mut edges: Vec<u32> = self.skins[who][&own].rims.iter().flatten().map(|r| r.edge).collect();
                edges.sort_unstable();
                edges.dedup();
                for e in edges {
                    if found[who].contains_key(&(e, other)) {
                        continue;
                    }
                    let s = &self.solids[1 - who];
                    let m = self.margin;
                    let (lo, hi) = (s.lo[other].map(|x| x - m), s.hi[other].map(|x| x + m));
                    let l = pierces(self.a[who], EdgeId(e), self.a[1 - who], &self.skins[1 - who][&other], &lo, &hi, &|| self.named(*f, *g))?;
                    let mut ids = Vec::new();
                    for x in l {
                        let source = if who == 0 { Source::Pierce { edge: e, face: other as u32 } } else { Source::Pierced { face: other as u32, edge: e } };
                        self.spots.push(Spot { p: x.p, source });
                        self.split[who].entry(e).or_default().push((x.t, self.spots.len() - 1));
                        ids.push(self.spots.len() - 1);
                    }
                    found[who].insert((e, other), ids);
                }
            }
        }
        for who in [0, 1] {
            for l in self.split[who].values_mut() {
                l.sort_by(|a, b| a.0.total_cmp(&b.0));
                if l.windows(2).any(|w| len3(sub3(self.spots[w[0].1].p, self.spots[w[1].1].p)) < num!(length.same_point.boolean_near)) {
                    return Err(touching("an edge meets another edge"));
                }
            }
        }
        let mut made: Vec<(Cut, [[Tie; 2]; 2])> = Vec::new();
        for (f, g, places) in pairs {
            let on = [&self.skins[0][f], &self.skins[1][g]];
            let named = || self.named(*f, *g);
            let box_ = [(self.solids[0].lo[*f], self.solids[0].hi[*f]), (self.solids[1].lo[*g], self.solids[1].hi[*g])];
            let size = box_.iter().map(|b| len3(sub3(b.1, b.0))).fold(f64::MAX, f64::min) + self.margin;
            // the ends: (spot, its ties in both faces, does the curve start there, the curve's point there)
            let mut starts: Vec<(usize, [Tie; 2], Node)> = Vec::new();
            let mut goals: Vec<(usize, [Tie; 2])> = Vec::new();
            for who in [0, 1] {
                let own = on[who];
                let other = if who == 0 { *g } else { *f };
                for (l, rims) in own.rims.iter().enumerate() {
                    for (k, r) in rims.iter().enumerate() {
                        for &x in found[who].get(&(r.edge, other)).into_iter().flatten() {
                            let p = self.spots[x].p;
                            let t = self.split[who][&r.edge].iter().find(|y| y.1 == x).map_or(0.0, |y| y.0);
                            // the place on this use of the edge
                            let i = r.ts.partition_point(|y| *y <= t).clamp(1, r.ts.len() - 1);
                            let w = (t - r.ts[i - 1]) / (r.ts[i] - r.ts[i - 1]);
                            let q: P2 = [0, 1].map(|c| r.uv[i - 1][c] + w * (r.uv[i][c] - r.uv[i - 1][c]));
                            let lost = || touching(format!("{} meet too flatly at an edge", named()));
                            let mine = own.level(p, Some(q)).ok_or_else(lost)?;
                            let his = on[1 - who].level(p, None).ok_or_else(lost)?;
                            let d = (self.a[who].edge_curve(EdgeId(r.edge)).ok_or_else(lost)?.at)(t).1;
                            let d = unit3(scale3(d, if r.rev { -1.0 } else { 1.0 })).ok_or_else(lost)?;
                            let c = if who == 0 { cross3(mine.n, his.n) } else { cross3(his.n, mine.n) };
                            if len3(c) < num!(angle.tangent.boolean_flat) {
                                return Err(lost());
                            }
                            let c = scale3(c, 1.0 / len3(c));
                            // into the face: to the left of its outline
                            let inward = dot3(c, cross3(mine.n, d));
                            if inward.abs() < num!(angle.tangent.boolean_curves) * num!(angle.tangent.boolean_flat) {
                                return Err(lost());
                            }
                            let ties: [Tie; 2] = if who == 0 { [(x, Some((l, k))), (x, None)] } else { [(x, None), (x, Some((l, k)))] };
                            if inward > 0.0 {
                                let hint = if who == 0 { [Some(mine.uv), Some(his.uv)] } else { [Some(his.uv), Some(mine.uv)] };
                                let mut n = meet(on, p, c, hint, num!(march.reach.boolean_curves) * size).ok_or_else(lost)?;
                                n.uv[who] = q;
                                if len3(sub3(n.p, p)) > num!(march.reach.boolean_follow) {
                                    return Err(lost());
                                }
                                starts.push((x, ties, n));
                            } else {
                                goals.push((x, ties));
                            }
                        }
                    }
                }
            }
            if std::env::var_os("CADASTER_TRACE").is_some() {
                eprintln!("curves of {f} {g}: from {:?} to {:?}", starts.iter().map(|x| (x.0, x.2.p)).collect::<Vec<_>>(), goals.iter().map(|x| (x.0, self.spots[x.0].p)).collect::<Vec<_>>());
            }
            if starts.len() != goals.len() {
                return Err(touching(format!("{}: {} curves start and {} end", named(), starts.len(), goals.len())));
            }
            let mut here: Vec<(Cut, [[Tie; 2]; 2])> = Vec::new();
            let mut fresh: Vec<Spot> = Vec::new();
            let mut taken = vec![false; goals.len()];
            for (x, ties, n) in starts {
                let ps: Vec<Vec3> = goals.iter().map(|y| self.spots[y.0].p).collect();
                let (nodes, i) = follow(on, n, &ps, size, &named)?;
                // (on a seam two ends stand at one place: any free one, they differ in nothing but the side it is seen from)
                let i = (0..goals.len()).filter(|&j| !taken[j] && goals[j].0 == goals[i].0).min_by_key(|&j| usize::from(!self.same_side(on, &goals[j].1, &nodes[nodes.len() - 1]))).ok_or_else(|| touching(format!("{}: two curves end at one point", named())))?;
                taken[i] = true;
                let (y, back) = goals[i];
                here.push((self.cut(*f, *g, nodes, (x, y), [self.spots[x].p, self.spots[y].p], on, &named)?, [[ties[0], back[0]], [ties[1], back[1]]]));
            }
            // closed curves, and nothing left unexplained
            for p in places {
                let lost = || touching(format!("{} only touch, or meet too closely to decide, near ({:.4}, {:.4}, {:.4})", named(), p[0], p[1], p[2]));
                let known = |q: Vec3, m: f64| here.iter().any(|c| c.0.off(on, q) < m);
                let out_of = |q: Vec3, uv: [P2; 2]| -> Result<bool, Stop> { Ok(on[0].beyond(q, uv[0]) || on[1].beyond(q, uv[1]) || on[0].locate(self.a[0], q, uv[0])? == Loc::Out || on[1].locate(self.a[1], q, uv[1])? == Loc::Out) };
                let Some(n) = fall(on, *p, num!(relative.factor_on_tolerance.boolean_curves) * self.margin).filter(|n| n.sin >= num!(angle.tangent.boolean_flat)) else {
                    let Some((d, q, uv)) = nearest(on, *p, num!(relative.factor_on_tolerance.boolean_curves) * self.margin) else { continue };
                    if d > num!(length.contact.boolean_apart) || known(q, 100.0 * num!(length.contact.boolean_near)) || out_of(q, uv)? {
                        continue;
                    }
                    return Err(lost());
                };
                if known(n.p, 2.0 * num!(length.contact.boolean_near)) || out_of(n.p, n.uv)? {
                    continue;
                }
                if on[0].locate(self.a[0], n.p, n.uv[0])? == Loc::On || on[1].locate(self.a[1], n.p, n.uv[1])? == Loc::On {
                    return Err(lost());
                }
                let (nodes, _) = follow(on, n, &[n.p], size, &named)?;
                let x = self.spots.len() + fresh.len();
                fresh.push(Spot { p: n.p, source: Source::Meet { old: *f as u32, tool: *g as u32 } });
                let c = self.cut(*f, *g, nodes, (x, x), [n.p; 2], on, &named)?;
                here.push((c, [[(x, None); 2]; 2]));
            }
            // what was followed lies in both faces
            for (c, _) in &here {
                for k in 0..int!(samples.along.boolean_curves) {
                    let n = c.at(on, c.s[c.s.len() - 1] * (k as f64 + 0.5) / 8.0).ok_or_else(|| touching(format!("{}: a curve that is lost", named())))?;
                    if on[0].locate(self.a[0], n.p, n.uv[0])? != Loc::In || on[1].locate(self.a[1], n.p, n.uv[1])? != Loc::In {
                        if std::env::var_os("CADASTER_TRACE").is_some() {
                            eprintln!("curve {f} {g} at {:?} {:?}: {:?} {:?}, length {} of {}, {} nodes", n.p, n.uv, on[0].locate(self.a[0], n.p, n.uv[0])?, on[1].locate(self.a[1], n.p, n.uv[1])?, k, c.s[c.s.len() - 1], c.nodes.len());
                        }
                        return Err(touching(format!("{}: their curve leaves the faces", named())));
                    }
                }
            }
            made.extend(here);
            self.spots.extend(fresh);
        }
        for (c, t) in made {
            self.cuts.push(c);
            self.ties.push(t);
        }
        Ok(())
    }

    // does the end of a curve (its last node) lie at the side of a seam that this use of the edge is
    fn same_side(&self, on: [&Skin; 2], ties: &[Tie; 2], n: &Node) -> bool {
        (0..2).all(|k| {
            let Some((l, i)) = ties[k].1 else { return true };
            let r = &on[k].rims[l][i];
            if on[k].patch.is_none() {
                return true;
            }
            let near = r.ps.iter().zip(&r.uv).min_by(|a, b| len3(sub3(*a.0, n.p)).total_cmp(&len3(sub3(*b.0, n.p)))).map_or([0.0; 2], |x| *x.1);
            let p = on[k].patch.as_ref().map_or([1.0; 2], |p| [p.hi[0] - p.lo[0], p.hi[1] - p.lo[1]]);
            (0..2).all(|c| (near[c] - n.uv[k][c]).abs() < num!(param.inside.boolean_same_side) * p[c])
        })
    }

    pub(crate) fn cut(&self, f: usize, g: usize, nodes: Vec<Node>, (from, to): (usize, usize), p: [Vec3; 2], on: [&Skin; 2], named: &dyn Fn() -> String) -> Result<Cut, Stop> {
        let mut s = vec![0.0];
        for w in nodes.windows(2) {
            s.push(s[s.len() - 1] + len3(sub3(w[1].p, w[0].p)) * arc_over_chord(w[0].t, w[1].t));
        }
        if s[s.len() - 1] < num!(relative.factor_on_tolerance.boolean_pieces_of) * num!(length.same_point.boolean_near) {
            return Err(touching(format!("{} meet in a curve too short to decide", named())));
        }
        let mut c = Cut { f, g, nodes, s, from, to, edge: Edge::Line { from: VertexId(0), to: VertexId(0) } };
        c.edge = edge_for(&c, on, p, named)?;
        Ok(c)
    }

    // the places in the picture of a face that a half edge runs along
    fn way(&self, who: usize, skin: &Skin, h: Half, at: Option<(usize, usize)>) -> Vec<P2> {
        let mut out: Vec<P2> = match h.0 {
            Key::Cut(c) => {
                // (finer than it was followed: a part may be a sliver between a curve and the old outline)
                let c = &self.cuts[c];
                let on = [&self.skins[0][&c.f], &self.skins[1][&c.g]];
                let mut v = vec![c.nodes[0].uv[who]];
                for i in 1..c.nodes.len() {
                    v.extend([0.25, 0.5, 0.75].iter().filter_map(|k| c.at(on, c.s[i - 1] + k * (c.s[i] - c.s[i - 1]))).map(|n| n.uv[who]));
                    v.push(c.nodes[i].uv[who]);
                }
                v
            }
            Key::Old(_, e, i) => {
                let Some((l, k)) = at else { return Vec::new() };
                let r = &skin.rims[l][k];
                let cut = self.split[who].get(&e);
                let from = if i == 0 { r.ts[0] } else { cut.map_or(0.0, |c| c[i as usize - 1].0) };
                let to = if i + 1 == self.pieces(who, e) { r.ts[r.ts.len() - 1] } else { cut.map_or(0.0, |c| c[i as usize].0) };
                let place = |t: f64| -> P2 {
                    let i = r.ts.partition_point(|y| *y <= t).clamp(1, r.ts.len() - 1);
                    let w = (t - r.ts[i - 1]) / (r.ts[i] - r.ts[i - 1]);
                    [0, 1].map(|c| r.uv[i - 1][c] + w * (r.uv[i][c] - r.uv[i - 1][c]))
                };
                let mut v = vec![place(from)];
                match self.a[who].edge_curve(EdgeId(e)).filter(|_| cut.is_some()) {
                    // a piece of a cut edge: finely, for the same reason
                    Some(c) => {
                        let mut ts: Vec<f64> = (1..int!(samples.along.boolean_way)).map(|k| from + (to - from) * f64::from(k) / 32.0).chain(r.ts.iter().copied().filter(|t| *t > from && *t < to)).collect();
                        ts.sort_by(f64::total_cmp);
                        v.extend(ts.iter().filter_map(|t| skin.level((c.at)(*t).0, Some(place(*t)))).map(|f| f.uv));
                    }
                    None => v.extend(r.ts.iter().zip(&r.uv).filter(|(t, _)| **t > from && **t < to).map(|x| *x.1)),
                }
                v.push(place(to));
                v
            }
        };
        if h.1 {
            out.reverse();
        }
        out
    }

    // the parts of a face that has curves in it
    fn parts(&self, who: usize, face: usize) -> Result<Vec<Part>, Stop> {
        let skin = &self.skins[who][&face];
        let body = self.a[who];
        let lost = |t: &str| touching(format!("the outline of the cut in {} does not close ({t})", words(body, face)));
        // the halves: those of the outline in order, then every curve both ways
        let mut halves: Vec<(Half, Option<(usize, usize)>)> = Vec::new();
        let mut follow_on: Vec<usize> = Vec::new();
        // the half that arrives at a new point along a use of an edge
        let mut arrives: HashMap<(usize, usize, usize), usize> = HashMap::new();
        for (l, rims) in skin.rims.iter().enumerate() {
            let first = halves.len();
            for (k, r) in rims.iter().enumerate() {
                let n = self.pieces(who, r.edge);
                for i in 0..n {
                    let i = if r.rev { n - 1 - i } else { i };
                    let h = (Key::Old(who, r.edge, i), r.rev);
                    let end = self.ends(h.0)[usize::from(!r.rev)];
                    if let Point::New(x) = end {
                        arrives.insert((x, l, k), halves.len());
                    }
                    halves.push((h, Some((l, k))));
                    follow_on.push(halves.len());
                }
            }
            if let Some(x) = follow_on.last_mut() {
                *x = first;
            }
        }
        // the curves: 2 c runs along its direction, 2 c + 1 against it
        let base = halves.len();
        let mine: Vec<usize> = (0..self.cuts.len()).filter(|&c| [self.cuts[c].f, self.cuts[c].g][who] == face).collect();
        let mut inner: HashMap<usize, Vec<(usize, usize)>> = HashMap::new();
        for (i, &c) in mine.iter().enumerate() {
            halves.push(((Key::Cut(c), false), None));
            halves.push(((Key::Cut(c), true), None));
            let (go, back) = (base + 2 * i, base + 2 * i + 1);
            follow_on.extend([go, back]);
            if self.cuts[c].from == self.cuts[c].to && self.ties[c][who][0].1.is_none() && self.ties[c][1 - who][0].1.is_none() {
                continue;
            }
            // at each end: the half that leaves the point there, and the one that arrives
            for (end, leave, arrive) in [(0, go, back), (1, back, go)] {
                let (x, at) = self.ties[c][who][end];
                match at {
                    Some((l, k)) => {
                        let a = *arrives.get(&(x, l, k)).ok_or_else(|| lost("no such point"))?;
                        // the outline turns left into the curve; the curve goes on along the outline
                        if follow_on[a] >= base {
                            return Err(lost("two curves at one point"));
                        }
                        follow_on[arrive] = follow_on[a];
                        follow_on[a] = leave;
                    }
                    None => inner.entry(x).or_default().push((leave, arrive)),
                }
            }
        }
        for l in inner.values() {
            let [a, b] = l.as_slice() else { return Err(lost("a curve ends inside the face")) };
            follow_on[a.1] = b.0;
            follow_on[b.1] = a.0;
        }
        // the outlines
        let mut cycles: Vec<Vec<usize>> = Vec::new();
        let mut seen = vec![false; halves.len()];
        for s in 0..halves.len() {
            if seen[s] {
                continue;
            }
            let mut c = Vec::new();
            let mut h = s;
            while !seen[h] {
                seen[h] = true;
                c.push(h);
                h = follow_on[h];
            }
            if h != s {
                return Err(lost("a branch"));
            }
            cycles.push(c);
        }
        for c in &cycles {
            for (i, &h) in c.iter().enumerate() {
                let n = halves[c[(i + 1) % c.len()]].0;
                let h = halves[h].0;
                if self.ends(h.0)[usize::from(!h.1)] != self.ends(n.0)[usize::from(n.1)] {
                    return Err(lost("a jump"));
                }
            }
        }
        let ways: Vec<Vec<P2>> = halves.iter().map(|h| self.way(who, skin, h.0, h.1)).collect();
        let groups = together(skin, &cycles.iter().map(|c| c.iter().map(|&h| ways[h].as_slice()).collect()).collect::<Vec<_>>()).ok_or_else(|| lost("which holes belong to which part"))?;
        let mut out = Vec::new();
        for g in groups {
            let mut vote: Option<bool> = None;
            for &h in g.iter().flat_map(|&c| &cycles[c]) {
                if let (Key::Cut(_), back) = halves[h].0 {
                    // to the left of (normal of f) x (normal of g): on f inside the tool, on g outside the part
                    let inside = (who == 0) != back;
                    if vote.is_some_and(|v| v != inside) {
                        return Err(lost("inside and outside at once"));
                    }
                    vote = Some(inside);
                }
            }
            out.push(Part { who, face, loops: g.iter().map(|&c| cycles[c].iter().map(|&h| halves[h].0).collect()).collect(), inside: vote });
        }
        Ok(out)
    }
}

// which outlines bound one part of a face: the outer one first
pub(crate) fn together(skin: &Skin, cycles: &[Vec<&[P2]>]) -> Option<Vec<Vec<usize>>> {
    // every outline as one chain of places, its turns, and where the picture is seen from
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
    let k = usize::from(v);
    let steps: Vec<Step> = chains.iter().enumerate().flat_map(|(i, c)| c.windows(2).map(move |w| Step { a: w[0], b: w[1], of: i })).collect();
    let n = cycles.len();
    let mut parent: Vec<usize> = (0..=n).collect();
    fn root(p: &mut [usize], mut x: usize) -> usize {
        while p[x] != x {
            x = p[x];
        }
        x
    }
    let open = match (skin.flat, skin.surface) {
        (Flat::Ball { .. }, _) => true,
        (_, Surface::Torus { major, minor, .. }) => tip_angle(*major, *minor).is_some(),
        _ => false,
    };
    let mut outer = vec![false; n];
    for (i, c) in chains.iter().enumerate() {
        // (the turn round the picture after it was turned)
        let round = if k == 0 { turns[i][0] } else { turns[i][1] };
        if round.abs() > 1 {
            return None;
        }
        let area: f64 = c.windows(2).map(|w| w[0][0] * w[1][1] - w[1][0] * w[0][1]).sum::<f64>() / 2.0;
        let long: f64 = c.windows(2).map(|w| (w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1])).sum();
        outer[i] = if round == 0 { area > num!(area.zero.boolean) * long * long } else { round < 0 };
        if outer[i] {
            continue;
        }
        let top = *c.iter().max_by(|a, b| turned(**a, k)[1].total_cmp(&turned(**b, k)[1]))?;
        match look_up(&steps, top, skin.span, k) {
            Some((_, j, true)) if j != i => {
                let (a, b) = (root(&mut parent, i), root(&mut parent, j));
                parent[a] = b;
            }
            None if open => {
                let (a, b) = (root(&mut parent, i), root(&mut parent, n));
                parent[a] = b;
            }
            _ => return None,
        }
    }
    let mut groups: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by_key(|&i| !outer[i]);
    for i in order {
        groups.entry(root(&mut parent, i)).or_default().push(i);
    }
    let mut out: Vec<Vec<usize>> = groups.into_values().collect();
    // one outer outline in each (a part of a ball may do without)
    if out.iter().any(|g| { let o = g.iter().filter(|&&i| outer[i]).count(); o > 1 || (o == 0 && !open) }) {
        return None;
    }
    out.sort_by_key(|g| g.iter().min().copied());
    Some(out)
}

// ---------------------------------------------------------------------------------------
// the whole

// a kind of surface that the older booleans can cut
fn plain(b: &Body, f: usize) -> bool {
    matches!(b.faces[f].surface, Surface::Plane { .. } | Surface::Cylinder { .. } | Surface::Cone { .. })
}

/// Combines two bodies with any faces, twisted walls and free-form faces included, and tells where every face, edge
/// and vertex of the result comes from (`Source`). `a` is the body that is changed, `b` the tool. The faces of `a` come first, in
/// their old order (the parts of one face behind each other), then what `b` made; edges and vertices in the same way,
/// new ones last. A body with twisted walls comes back with spline walls in their place (within `Body::spline_error`).
/// What `change` can do (nothing but planes, cylinders and cones touched) is left to it.
pub fn combine_any(a: &Body, b: &Body, how: Combine) -> Result<Change, Stop> {
    for x in [a, b] {
        if x.vertices.iter().flatten().any(|v| !v.is_finite()) {
            return Err(stop(Refusal::NotFinite, "a coordinate is not a number"));
        }
        x.check().map_err(|r| stop(r, "the faces of a body do not close"))?;
    }
    let (a, b) = (without_screws(a), without_screws(b));
    let tools = vec![0..b.faces.len()];
    combined(&a, &b, &tools, how)
}

/// `combine_any` for a caller who has asked `combine` about the same two bodies and got `Unsupported` or `Touching`: where that went to the
/// local boolean (`change`: a round face or a curved edge in one of them) its answer is known, and it is not asked again, neither
/// here nor with the finer mesh. Else the same as `combine_any`
pub fn combine_any_after(a: &Body, b: &Body, how: Combine) -> Result<Change, Stop> {
    let known = !a.has_screw() && !b.has_screw() && (crate::round::needs_round(a) || crate::round::needs_round(b));
    ASKED.with(|x| x.set(known));
    let made = combine_any(a, b, how);
    ASKED.with(|x| x.set(false));
    made
}
thread_local! {
    /// the answer of the local boolean is known: it refuses
    static ASKED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Cuts many tools out of a body in one go: the result of cutting them one after the other, but the body is meshed, split and
/// proved once for every batch of tools whose boxes are apart. In the lists `Source` counts the faces, edges and
/// vertices of the tools through, one tool behind the other. An error names the first tool that could not be cut; nothing
/// is cut then.
pub fn cut_many(a: &Body, tools: &[Body]) -> Result<Change, Stop> {
    a.check().map_err(|r| stop(r, "the faces of the body do not close"))?;
    let plain_tools: Vec<Body> = tools.iter().map(without_screws).collect();
    let mut boxes = Vec::new();
    for (i, t) in plain_tools.iter().enumerate() {
        t.check().map_err(|r| stop(r, format!("tool {i}: its faces do not close")))?;
        boxes.push(reach(t));
    }
    // batches of tools whose boxes are apart, each in the first batch where it fits behind the ones it meets
    let mut batch: Vec<usize> = Vec::new();
    for i in 0..tools.len() {
        let k = (0..i).filter(|&j| !boxes_apart((&boxes[i].0, &boxes[i].1), (&boxes[j].0, &boxes[j].1), num!(length.contact.boolean))).map(|j| batch[j] + 1).max().unwrap_or(0);
        batch.push(k);
    }
    let count = |f: &dyn Fn(&Body) -> usize| -> Vec<u32> { plain_tools.iter().scan(0u32, |s, t| { let was = *s; *s += f(t) as u32; Some(was) }).collect() };
    let first = [count(&|t| t.faces.len()), count(&|t| t.edges.len()), count(&|t| t.vertices.len())];
    let start = without_screws(a);
    let mut now = Change {
        faces: (0..start.faces.len() as u32).map(Source::Old).collect(),
        edges: (0..start.edges.len() as u32).map(Source::Old).collect(),
        vertices: (0..start.vertices.len() as u32).map(Source::Old).collect(),
        body: Body { caps: Vec::new(), ..start },
    };
    for k in 0..batch.iter().max().map_or(0, |m| m + 1) {
        let of: Vec<usize> = (0..tools.len()).filter(|&i| batch[i] == k).collect();
        cut_batch(&mut now, &plain_tools, &of, &first)?;
    }
    Ok(now)
}

/// `Body::placed` for every body: one with twisted walls, which `placed` can only turn about Z and lift, goes to any other
/// place with those walls as splines (within `Body::spline_error`). x, y, z as there.
pub fn placed_any(b: &Body, origin: Vec3, x: Vec3, y: Vec3, z: Vec3) -> Result<Body, Refusal> {
    match b.placed(origin, x, y, z) {
        Err(Refusal::Unsupported) if b.has_screw() => without_screws(b).placed(origin, x, y, z),
        r => r,
    }
}

/// The separate solids of a body that holds several which do not touch; the body itself when it is one solid. (A body with
/// a hollow in it stays whole: which solid a hollow belongs to is not asked.)
pub fn separate(b: &Body) -> Vec<Body> {
    let groups = b.shell_groups();
    let flux = |g: &Vec<usize>| g.iter().map(|&i| b.face_flux_at(i, b.middle()).map_or(f64::NAN, |f| f.0)).sum::<f64>();
    if groups.len() < 2 || !groups.iter().all(|g| flux(g) > 0.0) {
        return vec![b.clone()];
    }
    groups.iter().map(|g| only(b, g)).collect()
}

// a body of these faces of b alone
pub(crate) fn only(b: &Body, faces: &[usize]) -> Body {
    let mut out = Body::empty();
    let (mut vs, mut es): (HashMap<u32, VertexId>, HashMap<u32, EdgeId>) = Default::default();
    for &i in faces {
        let f = &b.faces[i];
        let mut moved = |l: &Loop| -> Loop {
            l.iter().map(|&(e, r)| {
                let to = *es.entry(e.0).or_insert_with(|| {
                    let (p, q) = b.edge_ends(e, false);
                    let [p, q] = [p, q].map(|v| *vs.entry(v.0).or_insert_with(|| out.push_vertex(b.pos(v))));
                    out.push_edge(with_ends(b.edges[e.0 as usize].clone(), p, q))
                });
                (to, r)
            }).collect()
        };
        let (outer, inner) = (moved(&f.outer), f.inner.iter().map(&mut moved).collect());
        out.push_face(Face { surface: f.surface.clone(), outward: f.outward, outer, inner });
    }
    out
}

/// Fuses two bodies that stand on each other with one whole flat face each: the two faces have the same outline (and the
/// same holes in it), and the bodies lie on the two sides of that plane. Then nothing has to be cut: the two faces go and
/// the bodies share the edges there (the two halves of an arrow gear). Any other faces may be of any kind. Refused
/// (`Unsupported`) when the bodies do not stand like that: `combine_any` is for all the rest.
pub fn stacked(a: &Body, b: &Body) -> Result<Body, Stop> {
    // how far things that are the same may be apart (mm): more than the splines of twisted walls are off
    #[allow(dead_code)] const SAME: f64 = crate::numbers::DEFAULT.length.same_geometry.boolean_any_same;
    let (a, b) = (without_screws(a), without_screws(b));
    let near = |p: Vec3, q: Vec3| len3(sub3(p, q)) < num!(length.same_geometry.boolean_any_same);
    let uses = |f: &Face| -> Vec<EdgeId> { std::iter::once(&f.outer).chain(&f.inner).flatten().map(|u| u.0).collect() };
    let line = |x: &Body, e: EdgeId| x.edge_curve(e).map(|c| c.samples(4)).unwrap_or_default();
    // the edge of a that an edge of b lies on, and whether it runs the other way
    let twin = |e: EdgeId, of: &[EdgeId]| -> Option<(EdgeId, bool)> {
        let p = line(&b, e);
        of.iter().find_map(|&g| {
            // two whole circles may begin in different points
            if let (Edge::Circle { center, axis, radius, .. }, Edge::Circle { center: c, axis: x, radius: r, .. }) = (&b.edges[e.0 as usize], &a.edges[g.0 as usize]) {
                return (near(*center, *c) && (radius - r).abs() < num!(length.same_geometry.boolean_any_same) && dot3(*axis, *x).abs() > 1.0 - num!(angle.same_direction.boolean_stacked)).then_some((g, dot3(*axis, *x) < 0.0));
            }
            let q = line(&a, g);
            if p.is_empty() || p.len() != q.len() {
                return None;
            }
            let along = p.iter().zip(&q).all(|(x, y)| near(*x, *y));
            let back = p.iter().zip(q.iter().rev()).all(|(x, y)| near(*x, *y));
            (along || back).then_some((g, !along))
        })
    };
    let mut found = None;
    for (i, f) in a.faces.iter().enumerate() {
        let Surface::Plane { origin, normal } = f.surface else { continue };
        for (j, g) in b.faces.iter().enumerate() {
            let Surface::Plane { origin: o, normal: n } = g.surface else { continue };
            if dot3(normal, n) > -1.0 + num!(angle.same_direction.boolean_stacked) || dot3(sub3(o, origin), normal).abs() > num!(length.same_geometry.boolean_any_same) {
                continue;
            }
            let (ea, eb) = (uses(f), uses(g));
            let pairs: Option<Vec<(EdgeId, (EdgeId, bool))>> = eb.iter().map(|&e| Some((e, twin(e, &ea)?))).collect();
            if let Some(p) = pairs.filter(|_| ea.len() == eb.len()) {
                found = Some((i, j, origin, normal, p));
            }
        }
    }
    let (i, j, origin, normal, pairs) = found.ok_or_else(|| cannot("the bodies do not stand on each other with a whole face each"))?;
    // the two sides of the plane
    for (x, side) in [(&a, 1.0), (&b, -1.0)] {
        let m = x.mesh_checked(num!(mesh.chord.boolean_stacked_2)).map_err(|_| cannot("a face of a body cannot be meshed"))?;
        if m.points.iter().any(|p| side * dot3(sub3(*p, origin), normal) > num!(length.same_geometry.boolean_any_same)) {
            return Err(touching("the bodies share a face, and one reaches past it into the other"));
        }
        if x.faces.iter().enumerate().any(|(k, f)| k != [i, j][usize::from(side < 0.0)] && matches!(f.surface, Surface::Plane { origin: o, normal: n } if dot3(n, normal).abs() > 1.0 - num!(angle.same_direction.boolean_stacked_2) && dot3(sub3(o, origin), normal).abs() <= num!(length.same_geometry.boolean_any_same))) {
            return Err(touching("the bodies share more than one face"));
        }
    }
    let edges: HashMap<u32, (EdgeId, bool)> = pairs.iter().map(|p| (p.0 .0, p.1)).collect();
    let mut points: HashMap<u32, VertexId> = HashMap::new();
    for (e, (g, back)) in &pairs {
        let (p, q) = (b.edge_ends(*e, false), a.edge_ends(*g, *back));
        // (the start of a circle that no other edge ends in may go to the start of the other circle)
        let free = matches!(b.edges[e.0 as usize], Edge::Circle { .. }) && (0..b.edges.len() as u32).filter(|k| *k != e.0).all(|k| { let (x, y) = b.edge_ends(EdgeId(k), false); x != p.0 && y != p.0 });
        for (v, w) in [(p.0, q.0), (p.1, q.1)] {
            if points.insert(v.0, w).is_some_and(|was| was != w) || !(free || near(b.pos(v), a.pos(w))) {
                return Err(touching("the edges of the shared face do not meet in the same corners"));
            }
        }
    }
    let mut out = a.clone();
    let vs: Vec<VertexId> = (0..b.vertices.len() as u32).map(|v| points.get(&v).copied().unwrap_or_else(|| out.push_vertex(b.pos(VertexId(v))))).collect();
    let es: Vec<(EdgeId, bool)> = (0..b.edges.len() as u32).map(|e| edges.get(&e).copied().unwrap_or_else(|| {
        let (p, q) = b.edge_ends(EdgeId(e), false);
        (out.push_edge(with_ends(b.edges[e as usize].clone(), vs[p.0 as usize], vs[q.0 as usize])), false)
    })).collect();
    let moved = |l: &Loop| -> Loop { l.iter().map(|&(e, r)| { let (g, back) = es[e.0 as usize]; (g, r != back) }).collect() };
    let more: Vec<Face> = b.faces.iter().enumerate().filter(|(k, _)| *k != j).map(|(_, f)| Face { surface: f.surface.clone(), outward: f.outward, outer: moved(&f.outer), inner: f.inner.iter().map(moved).collect() }).collect();
    out.faces.remove(i);
    out.faces.extend(more);
    // the corners of the face of b are not used any more: only what the faces use stays
    let out = only(&out, &(0..out.faces.len()).collect::<Vec<_>>());
    // the proof: it closes, and holds the two volumes
    out.check().map_err(|r| stop(r, "the faces of the two bodies together do not close"))?;
    let of = |x: &Body| x.volume_measured().map(|m| m.value).map_err(|_| cannot("a face cannot be measured"));
    let (v, sum) = (of(&out)?, of(&a)? + of(&b)?);
    if (v - sum).abs() > num!(relative.result_check.boolean_stacked) * sum {
        return Err(unproven(format!("it holds {v:.6} and not {sum:.6}")));
    }
    let m = out.mesh_checked(num!(mesh.chord.boolean_stacked)).map_err(|_| cannot("the result cannot be meshed"))?;
    if !closed(&m) {
        return Err(unproven("its mesh is open".into()));
    }
    Ok(out)
}

fn cut_batch(now: &mut Change, tools: &[Body], of: &[usize], first: &[Vec<u32>; 3]) -> Result<(), Stop> {
    let mut all = Body::empty();
    let mut ranges = Vec::new();
    // numbers in the batch -> numbers in the list of all tools
    let mut back: [Vec<u32>; 3] = Default::default();
    for &i in of {
        let t = &tools[i];
        let (v0, e0, f0) = (all.vertices.len() as u32, all.edges.len() as u32, all.faces.len());
        all.vertices.extend(&t.vertices);
        for (k, e) in t.edges.iter().enumerate() {
            let (x, y) = t.edge_ends(EdgeId(k as u32), false);
            all.edges.push(with_ends(e.clone(), VertexId(x.0 + v0), VertexId(y.0 + v0)));
        }
        let moved = |l: &Loop| -> Loop { l.iter().map(|&(e, r)| (EdgeId(e.0 + e0), r)).collect() };
        all.faces.extend(t.faces.iter().map(|f| Face { surface: f.surface.clone(), outward: f.outward, outer: moved(&f.outer), inner: f.inner.iter().map(moved).collect() }));
        ranges.push(f0..all.faces.len());
        for (b, (f, n)) in back.iter_mut().zip(first.iter().zip([t.faces.len(), t.edges.len(), t.vertices.len()])) {
            b.extend((0..n as u32).map(|k| f[i] + k));
        }
    }
    match combined(&now.body, &all, &ranges, Combine::Cut) {
        Ok(c) => {
            let old = std::mem::replace(now, Change { body: c.body, faces: Vec::new(), edges: Vec::new(), vertices: Vec::new() });
            let face = |k: u32| old.faces[k as usize];
            let old_face = |k: u32| if let Source::Old(x) = face(k) { Some(x) } else { None };
            let there = |s: Source, list: &[Source], which: usize| -> Source {
                match s {
                    Source::Old(k) => list[k as usize],
                    Source::Tool(k) => Source::Tool(back[which][k as usize]),
                    // (a wall that an earlier tool left: what is new there belongs to the tools)
                    Source::Meet { old, tool } => old_face(old).map_or(Source::Tool(back[0][tool as usize]), |old| Source::Meet { old, tool: back[0][tool as usize] }),
                    Source::Pierce { edge, face } => match old.edges[edge as usize] {
                        Source::Old(edge) => Source::Pierce { edge, face: back[0][face as usize] },
                        _ => Source::Tool(back[0][face as usize]),
                    },
                    Source::Pierced { face, edge } => old_face(face).map_or(Source::Tool(back[1][edge as usize]), |face| Source::Pierced { face, edge: back[1][edge as usize] }),
                }
            };
            now.faces = c.faces.iter().map(|s| there(*s, &old.faces, 0)).collect();
            now.edges = c.edges.iter().map(|s| there(*s, &old.edges, 1)).collect();
            now.vertices = c.vertices.iter().map(|s| there(*s, &old.vertices, 2)).collect();
            Ok(())
        }
        Err(s) if of.len() == 1 => Err(Stop { refusal: s.refusal, text: format!("tool {}: {}", of[0], s.text) }),
        // one of them is refused: halves, so that it is found
        Err(_) => {
            let (x, y) = of.split_at(of.len() / 2);
            cut_batch(now, tools, x, first)?;
            cut_batch(now, tools, y, first)
        }
    }
}

// a box that holds the body, from its edges and surfaces
fn reach(b: &Body) -> (Vec3, Vec3) {
    let m = b.mesh_checked(num!(mesh.chord.boolean_stacked)).ok().filter(|m| !m.points.is_empty());
    let (lo, hi) = m.map_or_else(|| box_of(&b.vertices), |m| box_of(&m.points));
    (lo.map(|x| x - num!(length.margin.boolean_reach)), hi.map(|x| x + num!(length.margin.boolean_reach)))
}

// `tools`: the faces of every solid of b; their boxes are apart
fn combined(a: &Body, b: &Body, tools: &[std::ops::Range<usize>], how: Combine) -> Result<Change, Stop> {
    let mut time = std::time::Instant::now();
    let size = |v: &[Vec3]| { let x = box_of(v); len3(sub3(x.1, x.0)) };
    let Ok(rb) = b.mesh_checked(num!(mesh.chord.boolean_stacked)) else { return Err(cannot("a face of a body cannot be meshed")) };
    let of_a: Vec<Vec3> = (0..a.edges.len() as u32).filter_map(|e| a.edge_curve(EdgeId(e))).flat_map(|c| c.samples(4)).collect();
    if of_a.iter().chain(&rb.points).flatten().any(|v| !(v.abs() <= num!(limit.largest_size.boolean_combined))) {
        return Err(cannot("a body reaches farther than a kilometre"));
    }
    let small = tools
        .iter()
        .map(|r| {
            let p: Vec<Vec3> = rb.triangles.iter().zip(&rb.face_of).filter(|x| r.contains(&(*x.1 as usize))).flat_map(|x| x.0.map(|i| rb.points[i as usize])).collect();
            size(&p)
        })
        .fold(size(&of_a), f64::min);
    let chord = (num!(mesh.chord.boolean_combined_2) * small).clamp(num!(mesh.chord.boolean_combined), num!(mesh.chord.boolean_stacked_2));
    clock(&mut time, "rough meshes");
    let first = attempt(a, b, tools, how, chord);
    match first {
        // a finer mesh may tell more
        Err(s) if s.refusal == Refusal::Touching && chord > num!(mesh.chord.boolean_combined_3) => attempt(a, b, tools, how, chord / 4.0).map_err(|_| s),
        r => r,
    }
}

fn attempt(a: &Body, b: &Body, tools: &[std::ops::Range<usize>], how: Combine, chord: f64) -> Result<Change, Stop> {
    let mut time = std::time::Instant::now();
    let solids = [Solid::new(a, chord)?, Solid::new(b, chord)?];
    clock(&mut time, "meshes");
    if boxes_apart((&solids[0].all.0, &solids[0].all.1), (&solids[1].all.0, &solids[1].all.1), num!(mesh.heuristic.boolean_lines_agree) * chord) {
        return change(a, b, how);
    }
    let margin = num!(mesh.heuristic.boolean_attempt) * chord + num!(length.margin.boolean_attempt);
    let mut pairs: Vec<(usize, usize, Vec<Vec3>)> = Vec::new();
    for i in 0..a.faces.len() {
        for j in 0..b.faces.len() {
            let l = near_places(&solids[0], i, &solids[1], j, margin, num!(mesh.heuristic.boolean_attempt_2) * margin);
            if !l.is_empty() {
                pairs.push((i, j, l));
            }
        }
    }
    clock(&mut time, "pairs");
    // nothing but planes, cylinders and cones: the older one, exact where it can be
    if tools.len() == 1 && !ASKED.with(|x| x.get()) && pairs.iter().all(|p| plain(a, p.0) && plain(b, p.1)) {
        match change(a, b, how) {
            Err(s) if matches!(s.refusal, Refusal::Touching | Refusal::Unsupported) => {}
            r => return r,
        }
        clock(&mut time, "the older one, in vain");
    }
    let mut skins: [BTreeMap<usize, Skin>; 2] = [BTreeMap::new(), BTreeMap::new()];
    for (i, j, _) in &pairs {
        for (who, f, body) in [(0, *i, a), (1, *j, b)] {
            if !skins[who].contains_key(&f) {
                let avoid: Vec<Vec3> = pairs.iter().filter(|p| [p.0, p.1][who] == f).flat_map(|p| p.2.iter().copied()).collect();
                skins[who].insert(f, Skin::new(body, f, &avoid)?);
            }
        }
    }
    clock(&mut time, "faces laid flat");
    let mut en = Engine { a: [a, b], solids, skins, spots: Vec::new(), split: Default::default(), cuts: Vec::new(), ties: Vec::new(), margin };
    en.curves(&pairs)?;
    clock(&mut time, "curves");
    // the parts of all faces
    let mut parts: Vec<Part> = Vec::new();
    for who in [0, 1] {
        let touched: HashSet<usize> = en.cuts.iter().map(|c| [c.f, c.g][who]).collect();
        for (i, f) in en.a[who].faces.iter().enumerate() {
            if touched.contains(&i) {
                parts.extend(en.parts(who, i)?);
            } else {
                if std::iter::once(&f.outer).chain(f.inner.iter()).flatten().any(|u| en.split[who].contains_key(&u.0 .0)) {
                    return Err(touching(format!("an edge of {} is cut, but not the face", words(en.a[who], i))));
                }
                let loops = std::iter::once(&f.outer).chain(f.inner.iter()).map(|l| l.iter().map(|&(e, r)| (Key::Old(who, e.0, 0), r)).collect()).collect();
                parts.push(Part { who, face: i, loops, inside: None });
            }
        }
    }
    sides(&en, &mut parts)?;
    clock(&mut time, "parts");
    let made = assemble(&en, &parts, how)?;
    clock(&mut time, "assembly");
    let same: HashSet<usize> = parts.iter().filter(|p| p.who == 0 && p.inside != Some(true) && !en.cuts.iter().any(|c| c.f == p.face)).map(|p| p.face).collect();
    prove(&en, &made, &same, tools, how, chord)?;
    clock(&mut time, "proof");
    Ok(made)
}

// inside or outside for every part: from its own curves, from the neighbours over old edges, else by a point
fn sides(en: &Engine, parts: &mut [Part]) -> Result<(), Stop> {
    let mut parent: Vec<usize> = (0..parts.len()).collect();
    fn root(p: &mut [usize], mut x: usize) -> usize {
        while p[x] != x {
            p[x] = p[p[x]];
            x = p[x];
        }
        x
    }
    let mut owner: HashMap<Key, usize> = HashMap::new();
    for (i, p) in parts.iter().enumerate() {
        for (k, _) in p.loops.iter().flatten().filter(|h| matches!(h.0, Key::Old(..))) {
            if let Some(&j) = owner.get(k) {
                let (x, y) = (root(&mut parent, i), root(&mut parent, j));
                parent[x] = y;
            } else {
                owner.insert(*k, i);
            }
        }
    }
    let mut said: HashMap<usize, bool> = HashMap::new();
    for (i, p) in parts.iter().enumerate() {
        let r = root(&mut parent, i);
        if let Some(v) = p.inside {
            if said.insert(r, v).is_some_and(|w| w != v) {
                return Err(touching(format!("{} lies inside and outside at once", words(en.a[p.who], p.face))));
            }
        }
    }
    for i in 0..parts.len() {
        let r = root(&mut parent, i);
        if said.contains_key(&r) {
            continue;
        }
        // a whole skin that nothing touches: a point of it clear of the other body
        let mut all: Vec<Vec3> = Vec::new();
        for (j, p) in parts.iter().enumerate() {
            if root(&mut parent, j) == r {
                all.extend(en.solids[p.who].tris[p.face].iter().step_by(1 + en.solids[p.who].tris[p.face].len() / 20).map(|t| scale3(add3(add3(t[0], t[1]), t[2]), 1.0 / 3.0)));
            }
        }
        let other = &en.solids[1 - parts[i].who];
        let v = all.iter().find_map(|p| other.holds(*p, en.margin)).ok_or_else(|| touching("a whole skin lies on the other body"))?;
        said.insert(r, v);
    }
    for i in 0..parts.len() {
        parts[i].inside = said.get(&root(&mut parent, i)).copied();
    }
    Ok(())
}

fn assemble(en: &Engine, parts: &[Part], how: Combine) -> Result<Change, Stop> {
    let keep = |p: &Part| match (how, p.who, p.inside == Some(true)) {
        (Combine::Cut, 0, i) => !i,
        (Combine::Cut, _, i) => i,
        (Combine::Common, _, i) => i,
        (Combine::Fuse, _, i) => !i,
    };
    let kept: Vec<&Part> = parts.iter().filter(|p| keep(p)).collect();
    if kept.is_empty() {
        return Err(stop(Refusal::Empty, "nothing is left"));
    }
    // edges in use: those of the part in their order, those of the tool, the new ones
    let mut keys: Vec<Key> = kept.iter().flat_map(|p| p.loops.iter().flatten().map(|h| h.0)).collect();
    keys.sort_unstable();
    keys.dedup();
    let mut points: Vec<Point> = keys.iter().flat_map(|k| en.ends(*k)).collect();
    points.sort_unstable();
    points.dedup();
    let vid: HashMap<Point, VertexId> = points.iter().enumerate().map(|(i, p)| (*p, VertexId(i as u32))).collect();
    let eid: HashMap<Key, EdgeId> = keys.iter().enumerate().map(|(i, k)| (*k, EdgeId(i as u32))).collect();
    let own = |who: usize, k: u32| if who == 0 { Source::Old(k) } else { Source::Tool(k) };
    let mut out = Change { body: Body::empty(), faces: Vec::new(), edges: Vec::new(), vertices: Vec::new() };
    for p in &points {
        let (at, s) = match *p {
            Point::Old(who, v) => (en.a[who].vertices[v as usize], own(who, v)),
            Point::New(x) => (en.spots[x].p, en.spots[x].source),
        };
        out.body.vertices.push(at);
        out.vertices.push(s);
    }
    for k in &keys {
        let [from, to] = en.ends(*k).map(|p| vid[&p]);
        let (e, s) = match *k {
            Key::Cut(c) => (en.cuts[c].edge.clone(), Source::Meet { old: en.cuts[c].f as u32, tool: en.cuts[c].g as u32 }),
            Key::Old(who, e, i) => {
                let edge = &en.a[who].edges[e as usize];
                let e2 = match en.split[who].get(&e) {
                    Some(l) => {
                        let c = en.a[who].edge_curve(EdgeId(e)).ok_or_else(|| cannot("an edge that cannot be followed"))?;
                        let from = if i == 0 { c.cuts[0] } else { l[i as usize - 1].0 };
                        let to = if i as usize == l.len() { c.cuts[c.cuts.len() - 1] } else { l[i as usize].0 };
                        piece_of(edge, from, to)
                    }
                    None => edge.clone(),
                };
                (e2, own(who, e))
            }
        };
        out.body.edges.push(with_ends(e, from, to));
        out.edges.push(s);
    }
    for p in kept {
        let f = &en.a[p.who].faces[p.face];
        let over = p.who == 1 && how == Combine::Cut;
        let mut loops: Vec<Loop> = p.loops.iter().map(|l| l.iter().map(|h| (eid[&h.0], h.1)).collect()).collect();
        let (mut surface, mut outward) = (f.surface.clone(), f.outward);
        if over {
            for l in &mut loops {
                l.reverse();
                l.iter_mut().for_each(|u| u.1 = !u.1);
            }
            if let Surface::Plane { normal, .. } = &mut surface {
                *normal = scale3(*normal, -1.0);
            } else {
                outward = !outward;
            }
        }
        let outer = loops.remove(0);
        out.body.faces.push(Face { surface, outward, outer, inner: loops });
        out.faces.push(own(p.who, p.face as u32));
    }
    unseam(&mut out);
    prune(&mut out);
    Ok(out)
}

// A ball or ring that was cut open needs its seams no more, and its parts on both sides of a seam are one: the seams are
// taken out where the face can be held, measured and meshed without them
pub(crate) fn unseam(c: &mut Change) {
    let n = c.body.faces.len();
    let mut group: Vec<usize> = (0..n).collect();
    let round = |i: usize| matches!(c.body.faces[i].surface, Surface::Sphere { .. } | Surface::Torus { .. });
    let edges = |i: usize| -> HashSet<EdgeId> { let f = &c.body.faces[i]; std::iter::once(&f.outer).chain(f.inner.iter()).flatten().map(|u| u.0).collect() };
    let mut i = 0;
    while i < n {
        // (the parts of a face stand behind each other)
        let mut end = i + 1;
        while end < n && c.faces[end] == c.faces[i] {
            end += 1;
        }
        if round(i) {
            let used: Vec<HashSet<EdgeId>> = (i..end).map(edges).collect();
            for x in i..end {
                for y in x + 1..end {
                    if !used[x - i].is_disjoint(&used[y - i]) {
                        let (a, b) = (group[x], group[y]);
                        group.iter_mut().filter(|g| **g == b).for_each(|g| *g = a);
                    }
                }
            }
        }
        i = end;
    }
    let mut faces = Vec::new();
    let mut from = Vec::new();
    for i in 0..n {
        let of: Vec<usize> = (0..n).filter(|&k| group[k] == group[i]).collect();
        let whole = round(i).then(|| joined(&c.body, &of)).flatten();
        match whole {
            Some(_) if of[0] != i => {}
            Some(f) => {
                faces.push(f);
                from.push(c.faces[i]);
            }
            None => {
                faces.push(c.body.faces[i].clone());
                from.push(c.faces[i]);
            }
        }
    }
    (c.body.faces, c.faces) = (faces, from);
}

fn joined(b: &Body, of: &[usize]) -> Option<Face> {
    let f = &b.faces[of[0]];
    let loops: Vec<Loop> = of.iter().map(|&i| &b.faces[i]).flat_map(|f| std::iter::once(&f.outer).chain(f.inner.iter())).cloned().collect();
    let (mut pieces, _) = crate::step_build::join_seams(b, &loops)?;
    let outer = pieces.remove(0);
    let g = Face { surface: f.surface.clone(), outward: f.outward, outer, inner: pieces };
    let area = of.iter().map(|&i| b.face_terms_checked(&b.faces[i]).map(|t| t.1)).sum::<Option<f64>>()?;
    if (b.face_terms_checked(&g)?.1 - area).abs() > num!(relative.result_check.boolean_prove_2) * area {
        return None;
    }
    // (a ring with nothing but a hole in it cannot do without)
    let alone = Body { vertices: b.vertices.clone(), edges: b.edges.clone(), faces: vec![g], caps: Vec::new() };
    let m = alone.mesh_checked(num!(mesh.chord.boolean_stacked)).ok()?;
    ((area_of(&m) / area - 1.0).abs() < num!(relative.result_check.boolean_follow)).then(|| alone.faces[0].clone())
}

fn area_of(m: &Mesh) -> f64 {
    m.triangles.iter().map(|t| { let [p, q, s] = t.map(|i| m.points[i as usize]); 0.5 * len3(cross3(sub3(q, p), sub3(s, p))) }).sum()
}

// drops edges and vertices that no face uses
pub(crate) fn prune(c: &mut Change) {
    let b = &mut c.body;
    let mut used = vec![false; b.edges.len()];
    for u in b.faces.iter().flat_map(|f| std::iter::once(&f.outer).chain(f.inner.iter()).flatten()) {
        used[u.0 .0 as usize] = true;
    }
    let mut seen = vec![false; b.vertices.len()];
    for e in (0..b.edges.len()).filter(|e| used[*e]) {
        let (x, y) = b.edge_ends(EdgeId(e as u32), false);
        (seen[x.0 as usize], seen[y.0 as usize]) = (true, true);
    }
    let number = |l: &[bool]| -> Vec<u32> { l.iter().scan(0u32, |n, u| { let was = *n; *n += u32::from(*u); Some(was) }).collect() };
    let (en, vn) = (number(&used), number(&seen));
    let mut edges = Vec::new();
    for (i, e) in b.edges.iter().enumerate().filter(|x| used[x.0]) {
        let (x, y) = b.edge_ends(EdgeId(i as u32), false);
        edges.push(with_ends(e.clone(), VertexId(vn[x.0 as usize]), VertexId(vn[y.0 as usize])));
    }
    b.edges = edges;
    for u in b.faces.iter_mut().flat_map(|f| std::iter::once(&mut f.outer).chain(f.inner.iter_mut()).flatten()) {
        u.0 = EdgeId(en[u.0 .0 as usize]);
    }
    let sift = |l: &mut Vec<Source>, u: &[bool]| { let mut i = 0; l.retain(|_| { i += 1; u[i - 1] }) };
    let mut i = 0;
    b.vertices.retain(|_| { i += 1; seen[i - 1] });
    sift(&mut c.edges, &used);
    sift(&mut c.vertices, &seen);
}

// ---------------------------------------------------------------------------------------
// the proof

pub(crate) fn unproven(text: String) -> Stop {
    touching(format!("the result could not be proved ({text})"))
}

// `same`: the faces of the first body that went through as they were (not asked for a common)
pub(crate) fn prove(en: &Engine, made: &Change, same: &HashSet<usize>, tools: &[std::ops::Range<usize>], how: Combine, chord: f64) -> Result<(), Stop> {
    let mut time = std::time::Instant::now();
    let r = &made.body;
    r.check().map_err(|_| unproven("its edges do not pair".into()))?;
    // in pieces
    let groups = r.shell_groups();
    let middle = r.middle();
    let part = |b: &Body, l: &mut dyn Iterator<Item = usize>, c: Vec3| -> Result<(f64, f64), Stop> {
        let mut s = (0.0, 0.0);
        for i in l {
            let (f, e) = b.face_flux_at(i, c).ok_or_else(|| cannot("a face cannot be measured"))?;
            s = (s.0 + f / 3.0, s.1 + e / 3.0);
        }
        Ok(s)
    };
    if groups.len() > 1 {
        let v = groups.iter().map(|g| part(r, &mut g.iter().copied(), middle).map(|x| x.0)).collect::<Result<Vec<_>, _>>()?;
        if v.iter().filter(|x| **x > 0.0).count() > 1 {
            return Err(stop(Refusal::Pieces, "the result falls into separate pieces"));
        }
    }
    // the gaps: no larger than those of the two bodies and the fit
    let (_, value) = match crate::step_check::check_read(r, 20.0 * num!(length.lies_on.boolean_fit)) {
        Ok(x) => x,
        Err(_) => {
            let old = en.a.iter().map(|b| crate::step_check::check_read(b, num!(length.contact.spline_far)).map_or(0.0, |g| g.0)).fold(0.0, f64::max);
            // (a file may write a circle that is not quite a section of its cylinder: no better than the bodies were)
            // (and what was joined may stand off by the gap that it closed: zero.rs)
            let mut loose = num!(relative.factor_on_tolerance.boolean_prove) * (old + crate::zero::gap()) + 20.0 * num!(length.lies_on.boolean_fit);
            while loose < num!(length.contact.spline_far) && en.a.iter().any(|b| crate::step_check::check_read(b, loose).is_err()) {
                loose *= 2.0;
            }
            crate::step_check::check_read(r, loose).map_err(|x| unproven(x.1))?
        }
    };
    if !(value > 0.0) {
        return Err(unproven("it is inside out".into()));
    }
    clock(&mut time, "  gaps and measure");
    // the meshes
    let coarse = r.mesh_checked(num!(mesh.chord.boolean_stacked)).map_err(|_| cannot("the result cannot be meshed"))?;
    let m = r.mesh_checked(chord).map_err(|_| cannot("the result cannot be meshed"))?;
    if !closed(&coarse) || !closed(&m) {
        return Err(unproven("its mesh is open".into()));
    }
    let off = (mesh_volume(&m) - value).abs();
    if off > chord * area_of(&m) + num!(relative.result_check.boolean_prove_2) * value {
        return Err(unproven(format!("its mesh holds {:.6}, its faces {value:.6}", mesh_volume(&m))));
    }
    clock(&mut time, "  result meshed");
    // along lines
    let (a, b) = (&en.solids[0], &en.solids[1]);
    let lots = [&a.mesh, &b.mesh, &m].map(Lot::new);
    let mut common = 0.0;
    let mut slack = 0.0;
    for t in tools {
        let of = |f: usize| t.contains(&f);
        let (lo, hi) = box_of(&t.clone().flat_map(|f| [b.lo[f], b.hi[f]]).collect::<Vec<_>>());
        let grow = num!(mesh.heuristic.boolean_attempt) * chord;
        let (lo, hi): (Vec3, Vec3) = match how {
            Combine::Fuse => (lo.map(|x| x - grow), hi.map(|x| x + grow)),
            _ => (std::array::from_fn(|k| lo[k].max(a.all.0[k]) - grow), std::array::from_fn(|k| hi[k].min(a.all.1[k]) + grow)),
        };
        if (0..3).any(|k| lo[k] >= hi[k]) {
            continue;
        }
        let (both, area) = lines_agree([&lots[0], &lots[1], &lots[2]], &of, (lo, hi), how, chord).ok_or_else(|| unproven("along lines it is not what the two bodies say".into()))?;
        common += both;
        slack += chord * area;
    }
    clock(&mut time, "  lines");
    // (what went through unchanged cancels; seen from a place of the change)
    let vb = part(en.a[1], &mut (0..en.a[1].faces.len()), scale3(add3(b.all.0, b.all.1), 0.5))?.0;
    let (both, err) = if how == Combine::Common {
        (value, num!(relative.result_check.boolean_prove) * value)
    } else {
        let c = scale3(add3(b.all.0, b.all.1), 0.5);
        let (was, now) = changed(en.a[0], made, same);
        let x = part(&was, &mut (0..was.faces.len()), c)?;
        let y = part(&now, &mut (0..now.faces.len()), c)?;
        (x.0 - y.0 + if how == Combine::Fuse { vb } else { 0.0 }, x.1 + y.1)
    };
    // (a file's faces may stand a little apart along their edges)
    let slack = slack + crate::zero::gap() * area_of(&b.mesh) + err + num!(relative.result_check.boolean_prove) * value;
    if (both - common).abs() > num!(relative.result_check.boolean_prove_3) * common + slack || both < -slack || both > vb + slack {
        return Err(unproven(format!("the bodies share {common:.5} along lines, {both:.5} by the faces")));
    }
    clock(&mut time, "  volumes");
    Ok(())
}

// The faces of the first body that did not go through as they were, and those of the result in their place, as two bodies
// for the measure alone. The flux through a spline face is a sum over its loops: a loop that is in both is left out of both (a
// wall with fifty holes is not measured fifty times over)
pub(crate) fn changed(a: &Body, made: &Change, same: &HashSet<usize>) -> (Body, Body) {
    let r = &made.body;
    let only = |b: &Body| Body { vertices: b.vertices.clone(), edges: b.edges.clone(), faces: Vec::new(), caps: Vec::new() };
    let (mut was, mut now) = (only(a), only(r));
    let loops = |f: &Face| -> Vec<Loop> { std::iter::once(&f.outer).chain(f.inner.iter()).cloned().collect() };
    let of = |f: &Face, mut l: Vec<Loop>| -> Option<Face> {
        if l.is_empty() {
            return None;
        }
        let outer = l.remove(0);
        Some(Face { surface: f.surface.clone(), outward: f.outward, outer, inner: l })
    };
    let mut parts: Vec<Vec<&Face>> = vec![Vec::new(); a.faces.len()];
    for (f, s) in r.faces.iter().zip(&made.faces) {
        match s {
            Source::Old(k) => parts[*k as usize].push(f),
            _ => now.faces.push(f.clone()),
        }
    }
    for (k, f) in a.faces.iter().enumerate().filter(|x| !same.contains(&x.0)) {
        if !matches!(f.surface, Surface::Spline(_)) {
            was.faces.push(f.clone());
            now.faces.extend(parts[k].iter().map(|f| (*f).clone()));
            continue;
        }
        let old = loops(f);
        let new: Vec<Loop> = parts[k].iter().flat_map(|f| loops(f)).collect();
        // the loops of the result in the numbers of the old edges; None: something new in it
        let named: Vec<Option<Loop>> = new.iter().map(|l| l.iter().map(|&(e, back)| if let Source::Old(o) = made.edges[e.0 as usize] { Some((EdgeId(o), back)) } else { None }).collect()).collect();
        let kept: HashSet<&Loop> = named.iter().flatten().filter(|l| old.contains(l)).collect();
        was.faces.extend(of(f, old.iter().filter(|l| !kept.contains(l)).cloned().collect()));
        now.faces.extend(of(f, new.iter().zip(&named).filter(|(_, n)| n.as_ref().map_or(true, |n| !kept.contains(n))).map(|x| x.0.clone()).collect()));
    }
    (was, now)
}

/// the triangles of a mesh with their boxes and faces
struct Lot(Vec<([Vec3; 3], (Vec3, Vec3), u32)>);

impl Lot {
    fn new(m: &Mesh) -> Lot {
        Lot(m.triangles.iter().zip(&m.face_of).map(|(t, f)| { let p = t.map(|i| m.points[i as usize]); (p, box_of(&p), *f) }).collect())
    }
}

/// Lines in three directions through a box: on each the stretches inside the result `m[2]` against what `how` says
/// about those inside the two bodies `m[0]`, `m[1]` (of the second only the faces `of`). None: they differ. Else the volume the
/// two bodies share, and the area of the skins in the box.
fn lines_agree(m: [&Lot; 3], of: &dyn Fn(usize) -> bool, room: (Vec3, Vec3), how: Combine, chord: f64) -> Option<(f64, f64)> {
    const N: usize = 48;
    let (lo, hi) = room;
    let mid: Vec3 = std::array::from_fn(|k| 0.5 * (lo[k] + hi[k]));
    let mut shared = 0.0;
    let mut skin = 0.0;
    let mut strips = 0.0;
    // all triangles whose column may reach the box, by direction
    let list: Vec<Vec<[Vec3; 3]>> = (0..3)
        .map(|i| {
            let mut out = Vec::new();
            for (p, x, f) in &m[i].0 {
                if i == 1 && !of(*f as usize) {
                    continue;
                }
                // (outside the box in two directions: in no column of it, though the columns lean a little)
                let lean = num!(length.margin.boolean_lines_agree) * (0..3).map(|k| (x.1[k] - mid[k]).abs().max((x.0[k] - mid[k]).abs())).sum::<f64>();
                let away = (0..3).filter(|&k| x.0[k] > hi[k] + num!(length.margin.boolean_reach) * (hi[k] - lo[k]) + lean || x.1[k] < lo[k] - num!(length.margin.boolean_reach) * (hi[k] - lo[k]) - lean).count();
                if away >= 2 {
                    continue;
                }
                if away == 0 && i < 2 {
                    skin += 0.5 * len3(cross3(sub3(p[1], p[0]), sub3(p[2], p[0])));
                }
                out.push(*p);
            }
            out
        })
        .collect();
    let mut clear: Vec<(Vec3, f64)> = Vec::new();
    for axis in 0..3 {
        let (x, y) = ((axis + 1) % 3, (axis + 2) % 3);
        // near the axis, but along nothing
        let tilt = [0.0137, -0.0091];
        let half = [0.5 * (hi[x] - lo[x]), 0.5 * (hi[y] - lo[y])];
        let flat = |p: Vec3| -> P2 { let t = p[axis] - mid[axis]; [p[x] - mid[x] - t * tilt[0], p[y] - mid[y] - t * tilt[1]] };
        // lines at the middles of the cells of a grid, moved a little
        let cell = [2.0 * half[0] / N as f64, 2.0 * half[1] / N as f64];
        let place = |i: usize, k: usize| -half[k] + (i as f64 + 0.5 + 0.013) * cell[k];
        let hits: Vec<Vec<Vec<f64>>> = list
            .iter()
            .map(|l| {
                let mut out = vec![Vec::new(); N * N];
                for p in l {
                    let q = p.map(flat);
                    let range = |k: usize| {
                        let (l, u) = (q.iter().map(|q| q[k]).fold(f64::MAX, f64::min), q.iter().map(|q| q[k]).fold(f64::MIN, f64::max));
                        let from = ((l + half[k]) / cell[k] - 1.0).floor().clamp(0.0, N as f64) as usize;
                        from..((u + half[k]) / cell[k] + 1.0).ceil().clamp(0.0, N as f64) as usize
                    };
                    let (ri, rj) = (range(0), range(1));
                    for i in ri {
                        for j in rj.clone() {
                            let c = [place(i, 0), place(j, 1)];
                            // the same value for both triangles beside a side
                            let side = |a: P2, b: P2| {
                                let turn = a > b;
                                let (a, b) = if turn { (b, a) } else { (a, b) };
                                let s = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
                                if turn { -s } else { s }
                            };
                            let (u, v, w) = (side(q[1], q[2]), side(q[2], q[0]), side(q[0], q[1]));
                            if (u > 0.0 && v > 0.0 && w > 0.0) || (u < 0.0 && v < 0.0 && w < 0.0) {
                                out[i * N + j].push((u * p[0][axis] + v * p[1][axis] + w * p[2][axis]) / (u + v + w));
                            }
                        }
                    }
                }
                out.iter_mut().for_each(|l| l.sort_by(f64::total_cmp));
                out
            })
            .collect();
        let mut counted = 0usize;
        let (mut both, mut differ) = (0.0, 0.0);
        for i in 0..N * N {
            let h = [0, 1, 2].map(|k| &hits[k][i]);
            if h.iter().any(|l| l.len() % 2 == 1) {
                continue;
            }
            counted += 1;
            let mut ts: Vec<f64> = h.iter().flat_map(|l| l.iter().copied()).filter(|t| *t > lo[axis] && *t < hi[axis]).collect();
            ts.extend([lo[axis], hi[axis]]);
            ts.sort_by(f64::total_cmp);
            for w in ts.windows(2) {
                let t = 0.5 * (w[0] + w[1]);
                let is = |k: usize| h[k].iter().filter(|x| **x < t).count() % 2 == 1;
                let (a, b) = (is(0), is(1));
                if a && b {
                    both += w[1] - w[0];
                }
                let want = match how {
                    Combine::Cut => a && !b,
                    Combine::Common => a && b,
                    Combine::Fuse => a || b,
                };
                if want != is(2) {
                    differ += w[1] - w[0];
                    if w[1] - w[0] > num!(mesh.heuristic.boolean_lines_agree_3) * chord {
                        let mut p = [0.0; 3];
                        p[axis] = t;
                        p[x] = mid[x] + place(i / N, 0) + (t - mid[axis]) * tilt[0];
                        p[y] = mid[y] + place(i % N, 1) + (t - mid[axis]) * tilt[1];
                        clear.push((p, w[1] - w[0]));
                    }
                }
            }
        }
        if counted < N * N * 9 / 10 {
            return None;
        }
        let one = 4.0 * half[0] * half[1] / counted as f64;
        shared += both * one / 3.0;
        strips += differ * one / 3.0;
    }
    // a place that lies in the wrong body and clear of all skins
    for (p, _) in &clear {
        if list.iter().flatten().all(|t| { let x = box_of(t); boxes_apart((p, p), (&x.0, &x.1), num!(mesh.heuristic.boolean_lines_agree) * chord) || point_tri_dist(*p, t) > num!(mesh.heuristic.boolean_lines_agree) * chord }) {
            return None;
        }
    }
    if strips > num!(relative.result_check.boolean_lines_agree) * shared + num!(mesh.heuristic.boolean_lines_agree_2) * chord * skin {
        return None;
    }
    Some((shared, skin))
}
