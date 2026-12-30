//! The smallest distance between two things: points, edges, faces, whole bodies. A net of triangles says where the nearest places are;
//! from there both places walk over the exact surfaces and curves until they stand still: from a place on the one to the nearest place of
//! the other and back, every walk that settles down evenly carried on to its end at once.
use crate::boolean_any_trim::{samples_of, Loc, Skin};
use crate::boolean_pool::{len3, scale3};
use crate::geom::{dot3, sub3};
use crate::model::*;
use crate::net::Net;
use crate::net_tree::{NetPair, NetTree};
use crate::sphere_torus::EdgeCurve;

/// what a distance is measured between; all of it in the same coordinates
#[derive(Clone, Copy)]
pub enum Thing<'a> {
    Point(Vec3),
    Edge(&'a Body, EdgeId),
    Face(&'a Body, FaceId),
    /// the surface of a body
    Body(&'a Body),
    /// the triangles of a net (what they were made from is not known: the distance is that of the triangles)
    Net(&'a NetTree),
}

/// the smallest distance and its two places
#[derive(Clone, Copy, Debug)]
pub struct Apart {
    pub far: f64,
    pub at: [Vec3; 2],
    /// 0: right to the last digits of the computer; else the true distance is up to so much smaller or larger (a surface that can only
    /// be followed by its triangles)
    pub within: f64,
}

/// the triangles follow round things to this part of the size of what is measured
#[allow(dead_code)] const CHORD: f64 = crate::numbers::DEFAULT.mesh.chord.apart;
/// so many pairs of faces are walked over at most
const PAIRS: usize = 60;
/// so many times back and forth at most
const ROUNDS: usize = 200;

// an edge with places all along it
struct Line<'a> {
    curve: EdgeCurve<'a>,
    ts: Vec<f64>,
    ps: Vec<Vec3>,
}

// a face or an edge that the nearest place is looked for on
struct Ground<'a> {
    body: &'a Body,
    skin: Option<Skin<'a>>,
    rims: Vec<Line<'a>>,
}

fn sound(v: f64) -> bool {
    v.is_finite()
}

impl<'a> Line<'a> {
    fn new(b: &'a Body, e: EdgeId) -> Option<Line<'a>> {
        let (ts, curve) = samples_of(b, e, false)?;
        let ps = ts.iter().map(|t| (curve.at)(*t).0).collect();
        Some(Line { curve, ts, ps })
    }

    // the nearest point of the edge: from the three best places of those along it, by halving where the way towards p changes its sign
    fn foot(&self, p: Vec3) -> Vec3 {
        let far = |q: Vec3| { let d = sub3(p, q); dot3(d, d) };
        let d: Vec<f64> = self.ps.iter().map(|q| far(*q)).collect();
        let n = d.len();
        let mut low: Vec<usize> = (0..n).filter(|&i| (i == 0 || d[i] <= d[i - 1]) && (i + 1 == n || d[i] <= d[i + 1])).collect();
        low.sort_by(|a, b| d[*a].total_cmp(&d[*b]));
        let mut best = (f64::MAX, self.ps[0]);
        for i in low.into_iter().take(3) {
            let way = |t: f64| { let (q, v) = (self.curve.at)(t); dot3(sub3(p, q), v) };
            let (mut a, mut b) = (self.ts[i.saturating_sub(1)], self.ts[(i + 1).min(n - 1)]);
            let t = match (way(a), way(b)) {
                (x, _) if x <= 0.0 && i == 0 => a,
                (_, y) if y >= 0.0 && i + 1 == n => b,
                (mut fa, mut fb) if fa > 0.0 && fb < 0.0 => {
                    // regula falsi with the halves taken off (Illinois), so that a straight line needs one step
                    let mut t = a;
                    for _ in 0..100 {
                        t = (a * fb - b * fa) / (fb - fa);
                        if !(t > a && t < b) {
                            t = 0.5 * (a + b);
                        }
                        let f = way(t);
                        if f == 0.0 || (b - a) <= num!(iterate.param_still.boolean) * (a.abs() + b.abs()) {
                            break;
                        }
                        if f > 0.0 {
                            (a, fa, fb) = (t, f, fb * 0.5);
                        } else {
                            (b, fb, fa) = (t, f, fa * 0.5);
                        }
                    }
                    t
                }
                _ => self.ts[i],
            };
            let q = (self.curve.at)(t).0;
            if far(q) < best.0 {
                best = (far(q), q);
            }
        }
        best.1
    }
}

impl<'a> Ground<'a> {
    fn new(b: &'a Body, face: Option<usize>, edges: &[EdgeId]) -> Option<Ground<'a>> {
        let skin = match face {
            Some(f) => Some(Skin::new(b, f, &[]).ok()?),
            None => None,
        };
        let rims = edges.iter().map(|e| Line::new(b, *e)).collect::<Option<Vec<_>>>()?;
        Some(Ground { body: b, skin, rims })
    }

    // Is a point of the surface in the face. `locate` looks straight up from the place in the flat picture; exactly below the seam of a closed
    // rim, where its two ends differ in the last digit, it may look past that rim. So the place is asked for three times, a hair apart
    fn holds(&self, s: &Skin, q: Vec3, uv: [f64; 2]) -> bool {
        let hair = num!(param.range_end.solids);
        let mut votes = 0;
        for k in [0.0, 1.0, -1.0] {
            match s.locate(self.body, q, [uv[0] + k * hair, uv[1] + 0.7 * k * hair]) {
                Ok(Loc::On) => return true,
                Ok(Loc::In) => votes += 1,
                _ => votes -= 1,
            }
        }
        votes > 0
    }

    // the nearest place to p; `near`: a place of it that is not far away
    fn foot(&self, p: Vec3, near: Vec3) -> Option<Vec3> {
        let mut best: Option<(f64, Vec3)> = None;
        let mut take = |q: Vec3| {
            let d = len3(sub3(p, q));
            if sound(d) && best.is_none_or(|b| d < b.0) {
                best = Some((d, q));
            }
        };
        if let Some(s) = &self.skin {
            let there = s.level(near, None).map(|f| f.uv);
            for hint in [there, None] {
                let Some(f) = s.level(p, hint) else { continue };
                // the foot: on the surface, square below p (a spline surface that ends before that has its place on the rim)
                if s.patch.is_some() && f.far > f.d.abs() + num!(length.contact.boolean_near) {
                    continue;
                }
                let q = sub3(p, scale3(f.n, f.d));
                if self.holds(s, q, f.uv) {
                    take(q);
                }
                if s.patch.is_none() {
                    break;
                }
            }
        }
        self.rims.iter().for_each(|l| take(l.foot(p)));
        best.map(|b| b.1)
    }
}

enum Tree<'a> {
    Own(Box<NetTree>),
    Given(&'a NetTree),
}

// a thing: its triangles, the group (a face) of every one of them (none: they are one group)
struct Seen<'a> {
    thing: Thing<'a>,
    tree: Tree<'a>,
    face_of: Vec<u32>,
}

// what a place walks on
enum Way<'a> {
    Stays,
    On(Ground<'a>),
    Net(&'a NetTree),
}

impl Way<'_> {
    fn to(&self, from: Vec3, near: Vec3) -> Option<Vec3> {
        match self {
            Way::Stays => Some(near),
            Way::On(g) => g.foot(from, near),
            Way::Net(t) => t.nearest(from).map(|n| n.at),
        }
    }
}

fn size(t: &Thing) -> f64 {
    let b = match t {
        Thing::Point(_) | Thing::Net(_) => return 0.0,
        Thing::Edge(b, _) | Thing::Face(b, _) | Thing::Body(b) => b,
    };
    let mut l = [[f64::MAX; 3], [f64::MIN; 3]];
    for p in &b.vertices {
        (0..3).for_each(|k| (l[0][k], l[1][k]) = (l[0][k].min(p[k]), l[1][k].max(p[k])));
    }
    let round = b.edges.iter().map(|e| if let Edge::Circle { radius, .. } | Edge::Arc { radius, .. } = e { *radius } else { 0.0 }).fold(0.0, f64::max);
    len3(sub3(l[1], l[0])).max(2.0 * round)
}

fn seen(thing: Thing<'_>, chord: f64) -> Result<Seen<'_>, String> {
    let (net, face_of) = match thing {
        Thing::Net(t) => return Ok(Seen { thing, tree: Tree::Given(t), face_of: vec![] }),
        Thing::Point(p) => (Net { points: vec![p], triangles: vec![[0; 3]], empty: 0 }, vec![0]),
        Thing::Edge(b, e) => {
            let l = Line::new(b, e).ok_or("this edge cannot be followed")?;
            // (triangles without a width)
            let t = (1..l.ps.len() as u32).map(|k| [k - 1, k, k]).collect::<Vec<_>>();
            let n = t.len();
            (Net { points: l.ps, triangles: t, empty: 0 }, vec![0; n])
        }
        Thing::Face(b, _) | Thing::Body(b) => {
            let m = b.mesh_checked(chord).map_err(|r| format!("the body has no triangles: {r:?}"))?;
            let only = if let Thing::Face(_, f) = thing { Some(f.0) } else { None };
            let (t, f): (Vec<_>, Vec<_>) = m.triangles.iter().zip(&m.face_of).filter(|x| only.is_none_or(|o| o == *x.1)).map(|x| (*x.0, *x.1)).unzip();
            (Net { points: m.points, triangles: t, empty: 0 }, f)
        }
    };
    if net.triangles.is_empty() {
        return Err(String::from("there is nothing to measure from"));
    }
    Ok(Seen { thing, tree: Tree::Own(Box::new(NetTree::new(net))), face_of })
}

impl<'a> Seen<'a> {
    fn tree(&self) -> &NetTree {
        match &self.tree {
            Tree::Own(t) => t,
            Tree::Given(t) => t,
        }
    }

    fn group(&self, triangle: u32) -> u32 {
        self.face_of.get(triangle as usize).copied().unwrap_or(0)
    }

    // None: a face or an edge that cannot be followed
    fn way(&self, group: u32) -> Option<Way<'a>> {
        match self.thing {
            Thing::Point(_) => Some(Way::Stays),
            Thing::Net(t) => Some(Way::Net(t)),
            Thing::Edge(b, e) => Ground::new(b, None, &[e]).map(Way::On),
            Thing::Face(b, _) | Thing::Body(b) => {
                let f = &b.faces[group as usize];
                let mut edges: Vec<EdgeId> = f.outer.iter().chain(f.inner.iter().flatten()).map(|e| e.0).collect();
                edges.sort_by_key(|e| e.0);
                edges.dedup();
                Ground::new(b, Some(group as usize), &edges).map(Way::On)
            }
        }
    }
}

// from the places of the triangles to where both stand still; None: a surface that cannot be followed
fn walked(start: &NetPair, a: &Way, b: &Way) -> Option<(f64, [Vec3; 2])> {
    let [mut p, mut q] = start.at;
    let to = |w: &Way, from: Vec3, near: Vec3| w.to(from, near);
    p = to(a, p, p)?;
    q = to(b, p, q)?;
    let mut far = len3(sub3(p, q));
    for _ in 0..ROUNDS {
        let p1 = to(a, q, p)?;
        let q1 = to(b, p1, q)?;
        let p2 = to(a, q1, p1)?;
        let q2 = to(b, p2, q1)?;
        let mut next = (len3(sub3(p2, q2)), p2, q2);
        // the walk carried on: p1 - p and p2 - p1 as the first two of a row in which each is the same part of the one before
        let (s, t) = (sub3(p1, p), sub3(p2, p1));
        let (ss, tt) = (dot3(s, s), dot3(t, t));
        if tt > 0.0 && ss > 0.0 {
            let v = sub3(scale3(t, 1.0 / tt), scale3(s, 1.0 / ss));
            let vv = dot3(v, v);
            if vv > 0.0 {
                let on = [0, 1, 2].map(|k| p1[k] + v[k] / vv);
                if len3(sub3(on, p1)) < num!(relative.factor_on_tolerance.apart_leap) * tt.sqrt() {
                    if let Some(p3) = to(a, on, p2) {
                        let q3 = to(b, p3, q2)?;
                        let d = len3(sub3(p3, q3));
                        if d < next.0 {
                            next = (d, p3, q3);
                        }
                    }
                }
            }
        }
        let still = far - next.0 <= num!(iterate.param_still.boolean_through) * far && tt.sqrt() <= num!(iterate.residual.boolean);
        let worse = !(next.0 < far);
        if !worse {
            (far, p, q) = next;
        }
        if still || worse {
            break;
        }
    }
    Some((far, [p, q]))
}

/// The smallest distance between two things and where it is. 0: they touch or run through each other at `at`. A body lying in the hollow
/// or in the material of another one is measured to its surface.
pub fn apart(a: Thing, b: Thing) -> Result<Apart, String> {
    let chord = [&a, &b].map(|t| size(t) * num!(mesh.chord.apart)).map(|c| if c > 0.0 { c } else { num!(length.lies_on.geom_tol) });
    let (x, y) = (seen(a, chord[0])?, seen(b, chord[1])?);
    let first = x.tree().nearest_pair(y.tree()).ok_or("there is nothing to measure between")?;
    // (whatever is nearest in truth lies at most both chords off among the triangles)
    let slack = 2.0 * (chord[0] + chord[1]);
    let near = x.tree().near_pairs(y.tree(), first.far + slack, &|s, t| (x.group(s), y.group(t)));
    let mut best: Option<Apart> = None;
    for n in near.iter().take(PAIRS) {
        if best.is_some_and(|b| n.far > b.far + slack) {
            break;
        }
        let ways = x.way(x.group(n.triangles[0])).zip(y.way(y.group(n.triangles[1])));
        let made = match ways.and_then(|(a, b)| walked(n, &a, &b)) {
            // (a walk ends beside the triangles it came from; else it was led astray)
            Some((far, at)) if far <= n.far + slack => Apart { far, at, within: 0.0 },
            _ => Apart { far: n.far, at: n.at, within: slack },
        };
        if best.is_none_or(|b| made.far < b.far) {
            best = Some(made);
        }
    }
    best.ok_or_else(|| String::from("there is nothing to measure between"))
}

/// The box round a body along x, y and z, from its exact surfaces and curves: the farthest place of the triangles walks on over the
/// surface until its normal points along the axis (the nearest place to a point far out there). `within`: 0, or how far a side of the box
/// may be off because a surface could only be followed by its triangles
pub fn extent(b: &Body) -> Result<([Vec3; 2], f64), String> {
    let size = size(&Thing::Body(b)).max(num!(length.lies_on.geom_tol));
    let chord = size * num!(mesh.chord.apart);
    let x = seen(Thing::Body(b), chord)?;
    let net = &x.tree().net;
    let mut out = [[0.0; 3]; 2];
    let mut within = 0.0f64;
    for (side, sign) in [(0, -1.0), (1, 1.0)] {
        for k in 0..3 {
            let high = |p: Vec3| p[k] * sign;
            // of every face its farthest corner; those that may hold the farthest place
            let mut best: std::collections::HashMap<u32, Vec3> = std::collections::HashMap::new();
            for (t, c) in net.triangles.iter().enumerate() {
                for p in c.map(|i| net.points[i as usize]) {
                    best.entry(x.group(t as u32)).and_modify(|q| if high(p) > high(*q) { *q = p }).or_insert(p);
                }
            }
            let top = best.values().map(|p| high(*p)).fold(f64::MIN, f64::max);
            let mut all: Vec<(u32, Vec3)> = best.into_iter().filter(|x| high(x.1) >= top - 2.0 * chord).collect();
            all.sort_by(|a, b| high(b.1).total_cmp(&high(a.1)).then(a.0.cmp(&b.0)));
            let mut most = top;
            for (f, start) in all.into_iter().take(PAIRS) {
                // (a flat face has its farthest place on its edges, and they bound other faces too: a corner of the triangles already
                // when they are straight)
                let Some(w) = x.way(f) else {
                    within = within.max(2.0 * chord);
                    continue;
                };
                let mut p = start;
                for _ in 0..ROUNDS {
                    let mut far = p;
                    far[k] += sign * 20.0 * size;
                    let Some(q) = w.to(far, p) else { break };
                    // (no place lies farther out than both chords beyond the triangles: past the tip of a cone a foot may be found on
                    // the surface that is not on the face)
                    if high(q) > top + 2.0 * chord {
                        break;
                    }
                    let step = len3(sub3(p, q));
                    if high(q) > high(p) - num!(iterate.residual.boolean) {
                        p = q;
                    }
                    if step <= num!(iterate.residual.boolean) {
                        break;
                    }
                }
                most = most.max(high(p));
            }
            out[side][k] = most * sign;
        }
    }
    Ok((out, within))
}
