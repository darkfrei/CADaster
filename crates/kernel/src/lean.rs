// a pull whose sides lean each by its own angle: every line of the outline carries a plane, every arc a cone (upright: a
// cylinder). The outline at a height is where NEIGHBOURING sides meet there; a side is gone where its two neighbours meet,
// and the pull goes on without it, up to the height or to the ridge or the point where nothing is left

use crate::arcs::ang;
use crate::bent::{self, Seg};
use crate::boolean_any_trim::fitted;
use crate::geom::dist;
use crate::model::*;
use crate::outline::{Outline, Side};
use crate::refusal::Refusal;
use crate::spline::{level, Meet};
use crate::taper::{check_draft, plane_face, tapered};
use crate::validate::{check_path, finite, positive};
use std::f64::consts::TAU;
use crate::space::lift as up;
use crate::space;

type P2 = [f64; 2];

/// how one side of an outline leans while it is pulled
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Lean {
    /// the angle between the wall and the direction of the pull in degrees: + inwards (as the draft of `tapered`), - outwards
    Degrees(f64),
    /// how far (mm) the side has gone inwards when the pull has its full height; below 0: outwards
    Reach(f64),
}

/// what stands in the way of such a pull. Sides are numbered as in the outline that was given: side i of a `Path` runs from
/// point i to the next one
#[derive(Clone, Debug, PartialEq)]
pub enum LeanFault {
    /// the outline or the height is not good by itself
    Input(Refusal),
    /// not one lean for every side: this many sides
    Count(usize),
    /// 89 degrees or more: the wall would lie in the plane of the outline or turn over
    TooFlat { side: usize },
    /// the two neighbours lie in one line (or on one circle) or run smoothly into each other, but lean differently
    NoCorner { sides: [usize; 2] },
    /// a line and an arc, or two arcs, that do not reach each other any more from this height on
    Apart { sides: [usize; 2] },
    /// the radius of an arc is used up: its cone would pass its tip
    Tip { side: usize },
    /// two sides that are no neighbours run into each other: the outline would fall into two (not built)
    Meet { sides: [usize; 2] },
    /// the outline crosses itself where sides are gone (not built)
    Folds,
    /// a body was made, but its proof (check, volume) did not hold
    Unproven,
}

/// why a pull with its own leans was refused, and where
#[derive(Clone, Debug, PartialEq)]
pub struct LeanRefusal {
    pub fault: LeanFault,
    /// the height above the outline where it happens
    pub z: Option<f64>,
    /// the place there, in the coordinates of the outline
    pub at: Option<P2>,
}

impl LeanRefusal {
    fn new(fault: LeanFault) -> LeanRefusal {
        LeanRefusal { fault, z: None, at: None }
    }

    fn here(fault: LeanFault, z: f64, at: P2) -> LeanRefusal {
        LeanRefusal { fault, z: Some(z), at: Some(at) }
    }

    /// in words; `name` gives the name of a side (its number in the drawing)
    pub fn text(&self, name: &dyn Fn(usize) -> String) -> String {
        let r = |v: f64| {
            let s = format!("{v:.3}");
            let s = s.trim_end_matches('0').trim_end_matches('.');
            String::from(if s == "-0" { "0" } else { s })
        };
        let place = match (self.z, self.at) {
            (Some(z), Some(p)) => format!(" at height {}, near {} {}", r(z), r(p[0]), r(p[1])),
            (Some(z), None) => format!(" at height {}", r(z)),
            _ => String::new(),
        };
        match &self.fault {
            LeanFault::Input(e) => format!("the outline cannot be pulled ({e})"),
            LeanFault::Count(n) => format!("the outline has {n} sides: one lean for each is needed"),
            LeanFault::TooFlat { side } => format!("{} would lean by 89 degrees or more: the wall would lie in the plane of the sketch or turn over, and the body with it", name(*side)),
            LeanFault::NoCorner { sides: [a, b] } => format!("{} and {} run into each other without a corner (one straight line, or a line that touches an arc) and lean differently: they would come apart. Give both the same lean", name(*a), name(*b)),
            LeanFault::Apart { sides: [a, b] } => format!("{} and {} do not reach each other any more{place}: the outline would open", name(*a), name(*b)),
            LeanFault::Tip { side } => format!("the radius of {} is used up{place}: its cone would pass its tip inside the body. Lean it less, or pull less high", name(*side)),
            LeanFault::Meet { sides: [a, b] } => format!("{} runs into {}, which is not its neighbour,{place}: the outline would fall into two there. That case is not built; pull less high, or lean them less", name(*a), name(*b)),
            LeanFault::Folds => format!("the outline crosses itself{place}, where sides of it are gone. That case is not built; pull less high, or lean them less"),
            LeanFault::Unproven => String::from("a body was made, but its volume is not that of its sections: it is not handed out"),
        }
    }
}

impl std::fmt::Display for LeanRefusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.text(&|i| format!("side {i}")))
    }
}

impl std::error::Error for LeanRefusal {}

/// a pull with its own leans, standing on z = 0
#[derive(Clone, Debug, PartialEq)]
pub struct Leaned {
    pub body: Body,
    /// the wall over every side of the outline, in its order
    pub walls: Vec<FaceId>,
    pub bottom: FaceId,
    /// None: the sides meet in a ridge or a point
    pub top: Option<FaceId>,
    /// the height of the body: that of the pull, or less where the sides meet before it
    pub height: f64,
    /// the sides that are gone, and the height where each of them ends
    pub gone: Vec<(usize, f64)>,
}

// nearer than this (mm) things are the same
#[allow(dead_code)] const NEAR: f64 = crate::numbers::DEFAULT.length.lies_on.lean_near;
// two sides that meet under a smaller angle (its sine) run smoothly into each other
#[allow(dead_code)] const SMOOTH: f64 = crate::numbers::DEFAULT.angle.tangent.lean_smooth;

use crate::plane::{dot, cross, sub, along};

// one side as it moves: at height z it has gone k z inwards
#[derive(Clone, Debug)]
struct Moving {
    // direction of a line and its normal to the inside, with n . p = c on it at z = 0
    d: P2,
    n: P2,
    c: f64,
    k: f64,
    // centre, radius at z = 0, +1 counter-clockwise (the inside is where the centre is), -1 clockwise
    arc: Option<(P2, f64, f64)>,
}

impl Moving {
    fn new(g: &Seg, k: f64) -> Moving {
        match g.arc {
            None => {
                let l = dist(g.from, g.to);
                let d = [(g.to[0] - g.from[0]) / l, (g.to[1] - g.from[1]) / l];
                let n = [-d[1], d[0]];
                Moving { d, n, c: 0.5 * (dot(n, g.from) + dot(n, g.to)), k, arc: None }
            }
            Some((c, ccw)) => Moving { d: [0.0; 2], n: [0.0; 2], c: 0.0, k, arc: Some((c, g.radius(), if ccw { 1.0 } else { -1.0 })) },
        }
    }

    fn radius(&self, z: f64) -> f64 {
        self.arc.map_or(0.0, |(_, r, s)| r - s * self.k * z)
    }

    // how far p lies on the inner side of the wall at height z
    fn off(&self, p: P2, z: f64) -> f64 {
        match self.arc {
            None => dot(self.n, p) - self.c - self.k * z,
            Some((c, _, s)) => s * (self.radius(z) - dist(p, c)),
        }
    }

    // the direction of travel and the normal to the inside at a point on it
    fn frame(&self, p: P2) -> (P2, P2) {
        match self.arc {
            None => (self.d, self.n),
            Some((c, _, s)) => {
                let r = dist(p, c);
                let n = [s * (c[0] - p[0]) / r, s * (c[1] - p[1]) / r];
                ([n[1], -n[0]], n)
            }
        }
    }

    fn surface(&self) -> (Surface, bool) {
        match self.arc {
            None => {
                let l = (1.0 + self.k * self.k).sqrt();
                let o = [self.n[0] * self.c, self.n[1] * self.c, 0.0];
                (Surface::Plane { origin: o, normal: [-self.n[0] / l, -self.n[1] / l, self.k / l] }, true)
            }
            Some((c, r, s)) if self.k == 0.0 => (Surface::Cylinder { origin: up(c, 0.0), axis: [0.0, 0.0, 1.0], radius: r }, s > 0.0),
            Some((c, r, s)) => {
                let axis = [0.0, 0.0, if s * self.k > 0.0 { -1.0 } else { 1.0 }];
                (Surface::Cone { origin: up(c, 0.0), axis, radius: r, half_angle: self.k.abs().atan() }, s > 0.0)
            }
        }
    }
}

// how the corner between two neighbours moves with the height
#[derive(Clone, Copy, Debug)]
enum Way {
    // along a straight line, so much per mm of height
    Straight(P2),
    // the line (first or second of the two) cuts the circle ahead of (+1) or behind (-1) the foot of its centre
    LineArc { first: bool, side: f64 },
    // left (+1) or right (-1) of the way from the first centre to the second
    Arcs { side: f64 },
}

#[derive(Clone, Copy, Debug)]
struct Corner {
    a: usize,
    b: usize,
    way: Way,
    // where it starts
    z: f64,
    p: P2,
    v: VertexId,
    // from here on the two do not meet any more
    apart: f64,
}

// the corner between the sides a and b that lies in p at height z
// (`on`: as `leaning_on` has it, a line may leave the arc it touches)
fn corner(sides: &[Moving], (a, b): (usize, usize), z: f64, p: P2, v: VertexId, on: bool) -> Result<Corner, LeanRefusal> {
    let (x, y) = (&sides[a], &sides[b]);
    let ((da, na), (db, nb)) = (x.frame(p), y.frame(p));
    let turn = cross(da, db);
    let same = (x.k - y.k).abs() <= num!(relative.result_check.lean_corner) * (1.0 + x.k.abs());
    let ahead = dot(da, db) > 0.0;
    let made = |way: Way, apart: f64| Ok(Corner { a, b, way, z, p, v, apart });
    let none = || Err(LeanRefusal::here(LeanFault::NoCorner { sides: [a, b] }, z, p));
    let one_circle = match (x.arc, y.arc) {
        (None, None) => turn.abs() < num!(angle.tangent.lean_corner),
        (Some((c, ..)), Some((e, ..))) => dist(c, e) < num!(length.same_geometry.lean_near),
        _ => false,
    };
    // the line of the two leaves the arc it touches here, and cuts it from here on
    let mut leaves = false;
    if one_circle || (x.arc.is_some() || y.arc.is_some()) && turn.abs() < num!(angle.tangent.lean_smooth) {
        leaves = on && !same && ahead && cuts_in(x, y);
        if !ahead || !same && !leaves {
            return none();
        }
        if !leaves && (one_circle || turn.abs() < num!(angle.tangent.lean_corner_2)) {
            return made(Way::Straight([na[0] * x.k, na[1] * x.k]), f64::INFINITY);
        }
    }
    // the first height after z where one of these is 0: values (at z = 0, change per mm)
    let first = |f: &[(f64, f64)]| f.iter().filter(|f| f.1.abs() > num!(guard.division.window)).map(|f| -f.0 / f.1).filter(|t| *t > z + num!(guard.division.mesh_bend)).fold(f64::INFINITY, f64::min);
    match (x.arc, y.arc) {
        (None, None) => {
            // na . w = ka, nb . w = kb
            let det = cross(na, nb);
            made(Way::Straight([(x.k * nb[1] - y.k * na[1]) / det, (na[0] * y.k - nb[0] * x.k) / det]), f64::INFINITY)
        }
        (Some((c, r, s)), Some((e, q, t))) => {
            let side = if cross(sub(e, c), sub(p, c)) >= 0.0 { 1.0 } else { -1.0 };
            let (d, i, j) = (dist(c, e), -s * x.k, -t * y.k);
            made(Way::Arcs { side }, first(&[(r + q - d, i + j), (r - q - d, i - j), (q - r - d, j - i)]))
        }
        _ => {
            let (l, o, one) = if x.arc.is_none() { (x, y, true) } else { (y, x, false) };
            let (c, r, s) = o.arc.unwrap_or(([0.0; 2], 0.0, 1.0));
            let far = dot(l.n, c) - l.c;
            // (from the place where they touch: a convex arc is cut on its own side of it, a concave one on that of the line)
            let side = if leaves { if one { s } else { -s } } else if dot(sub(p, c), l.d) >= 0.0 { 1.0 } else { -1.0 };
            let ends = [(far - r, s * o.k - l.k), (-far - r, s * o.k + l.k)];
            // (where they touch now is not where they part)
            made(Way::LineArc { first: one, side }, first(if !leaves { &ends[..] } else if s > 0.0 { &ends[1..] } else { &ends[..1] }))
        }
    }
}

// a line and an arc that touch, with different leans: do they cut each other a little higher, or come apart
fn cuts_in(x: &Moving, y: &Moving) -> bool {
    match (x.arc, y.arc) {
        (Some((_, _, s)), None) => s * (y.k - x.k) > 0.0,
        (None, Some((_, _, s))) => s * (x.k - y.k) > 0.0,
        _ => false,
    }
}

impl Corner {
    fn at(&self, sides: &[Moving], z: f64) -> P2 {
        let (x, y) = (&sides[self.a], &sides[self.b]);
        match self.way {
            Way::Straight(w) => along(self.p, w, z - self.z),
            Way::LineArc { first, side } => {
                let (l, o) = if first { (x, y) } else { (y, x) };
                let c = o.arc.map_or([0.0; 2], |a| a.0);
                let (far, r) = (dot(l.n, c) - l.c - l.k * z, o.radius(z));
                let h = ((r - far) * (r + far)).max(0.0).sqrt();
                along(along(c, l.n, -far), l.d, side * h)
            }
            Way::Arcs { side } => {
                let (c, e) = (x.arc.map_or([0.0; 2], |a| a.0), y.arc.map_or([0.0; 2], |a| a.0));
                let (d, r, q) = (dist(c, e), x.radius(z), y.radius(z));
                let u = [(e[0] - c[0]) / d, (e[1] - c[1]) / d];
                let a = (d * d + (r - q) * (r + q)) / (2.0 * d);
                let h = ((r - a) * (r + a)).max(0.0).sqrt();
                along(along(c, u, a), [-u[1], u[0]], side * h)
            }
        }
    }

    fn straight(&self) -> bool {
        matches!(self.way, Way::Straight(_))
    }
}

// the outline that is left between two events: `on` the sides, `at` the corner where each of them starts
struct Stage {
    on: Vec<usize>,
    at: Vec<Corner>,
}

impl Stage {
    // the length of side i of the stage at height z, below 0 when its ends have changed places; `near`: the sweep of an
    // arc a little below
    fn length(&self, sides: &[Moving], i: usize, z: f64, near: Option<f64>) -> (f64, f64) {
        let (p, q) = (self.at[i].at(sides, z), self.at[(i + 1) % self.at.len()].at(sides, z));
        let m = &sides[self.on[i]];
        match m.arc {
            None => (dot(sub(q, p), m.d), 0.0),
            Some((c, _, s)) => {
                let raw = (s * (ang(c, q) - ang(c, p))).rem_euclid(TAU);
                let sweep = match near {
                    Some(n) => [raw - TAU, raw, raw + TAU].into_iter().min_by(|a, b| (a - n).abs().total_cmp(&(b - n).abs())).unwrap_or(raw),
                    None => raw,
                };
                (sweep * m.radius(z), sweep)
            }
        }
    }

    // the outline at height z
    fn segs(&self, sides: &[Moving], z: f64) -> Vec<Seg> {
        let p: Vec<P2> = self.at.iter().map(|c| c.at(sides, z)).collect();
        (0..p.len()).map(|i| Seg { from: p[i], to: p[(i + 1) % p.len()], arc: sides[self.on[i]].arc.map(|a| (a.0, a.2 > 0.0)) }).collect()
    }

    // the first height between z0 and z1 where side i has no length left
    fn end_of(&self, sides: &[Moving], i: usize, z0: f64, z1: f64) -> Option<f64> {
        let j = (i + 1) % self.at.len();
        let (mut was, mut sweep) = self.length(sides, i, z0, None);
        if sides[self.on[i]].arc.is_none() && self.at[i].straight() && self.at[j].straight() {
            let now = self.length(sides, i, z1, None).0;
            return (now <= num!(length.lies_on.lean_near) && now < was).then(|| z0 + (z1 - z0) * (was / (was - now)).min(1.0));
        }
        #[allow(dead_code)] const STEPS: usize = crate::numbers::DEFAULT.samples.along.lean_steps as usize;
        let mut low = z0;
        for m in 1..=int!(samples.along.lean_steps, usize) {
            let z = if m == int!(samples.along.lean_steps, usize) { z1 } else { z0 + (z1 - z0) * m as f64 / int!(samples.along.lean_steps, usize) as f64 };
            let (now, turned) = self.length(sides, i, z, Some(sweep));
            if now <= 0.0 {
                let (mut lo, mut hi) = (low, z);
                for _ in 0..int!(steps.bisection.lean_end_of) {
                    let mid = 0.5 * (lo + hi);
                    if self.length(sides, i, mid, Some(sweep)).0 > 0.0 { lo = mid } else { hi = mid }
                }
                return Some(0.5 * (lo + hi));
            }
            (low, sweep, was) = (z, turned, now);
        }
        (was <= num!(length.lies_on.lean_near)).then_some(z1)
    }

    // is p, which lies on side j at height z, between its ends
    fn between(&self, sides: &[Moving], j: usize, p: P2, z: f64) -> bool {
        let (a, b) = (self.at[j].at(sides, z), self.at[(j + 1) % self.at.len()].at(sides, z));
        let m = &sides[self.on[j]];
        match m.arc {
            None => {
                let t = dot(sub(p, a), m.d);
                t > -num!(length.lies_on.lean_near) && t < dot(sub(b, a), m.d) + num!(length.lies_on.lean_near)
            }
            Some((c, r, s)) => {
                let turn = |q: P2| (s * (ang(c, q) - ang(c, a))).rem_euclid(TAU);
                let t = turn(p);
                t <= turn(b) + num!(length.lies_on.lean_near) / r || t >= TAU - num!(length.lies_on.lean_near) / r
            }
        }
    }

    // the first place between z0 and z1 where sides meet that are no neighbours
    fn clash(&self, sides: &[Moving], z0: f64, z1: f64) -> Option<LeanRefusal> {
        let n = self.on.len();
        let mut best: Option<(f64, [usize; 2], P2)> = None;
        let mut take = |z: f64, s: [usize; 2], p: P2| {
            if best.as_ref().is_none_or(|b| z < b.0) {
                best = Some((z, s, p));
            }
        };
        let inside = |z: f64| z > z0 + num!(param.range_end.boolean) && z < z1 - num!(length.lies_on.lean_near);
        // a corner on a side that is not its own
        for c in 0..n {
            for j in (0..n).filter(|&j| j != c && j != (c + n - 1) % n) {
                let m = &sides[self.on[j]];
                let mine = self.on[if (j + 1) % n == (c + n - 1) % n { c } else { (c + n - 1) % n }];
                // (a corner on an arc and the line that touches this arc: they come together where the arc ends, not before)
                let touches = |arc: usize, k: usize| sides[self.on[arc]].arc.is_some() && m.arc.is_none() && self.at[k].straight();
                if j == (c + 1) % n && touches(c, j) || j == (c + n - 2) % n && touches((c + n - 1) % n, (c + n - 1) % n) {
                    continue;
                }
                let far = |z: f64| m.off(self.at[c].at(sides, z), z);
                let mut hits = vec![];
                if self.at[c].straight() && m.arc.is_none() {
                    let (a, b) = (far(z0), far(z1));
                    if a.abs() > num!(length.contact.solids) && a * b < 0.0 {
                        hits.push(z0 + (z1 - z0) * a / (a - b));
                    }
                } else {
                    let (mut low, mut was) = (z0, far(z0));
                    for i in 1..=int!(samples.along.lean_clash) {
                        let z = z0 + (z1 - z0) * f64::from(i) / int!(samples.along.lean_clash, usize) as f64;
                        let now = far(z);
                        if was.abs() > num!(length.contact.solids) && was * now < 0.0 {
                            let (mut lo, mut hi) = (low, z);
                            for _ in 0..int!(steps.bisection.lean_clash) {
                                let mid = 0.5 * (lo + hi);
                                if far(mid) * was > 0.0 { lo = mid } else { hi = mid }
                            }
                            hits.push(0.5 * (lo + hi));
                        }
                        if now.abs() > num!(length.contact.solids) {
                            (low, was) = (z, now);
                        }
                    }
                }
                for z in hits.into_iter().filter(|z| inside(*z)) {
                    let p = self.at[c].at(sides, z);
                    if self.between(sides, j, p, z) {
                        take(z, [mine, self.on[j]], p);
                    }
                }
            }
        }
        // two sides that touch in the middle of both: an arc and a line, or two arcs
        for i in 0..n {
            for j in i + 2..n {
                if i == 0 && j == n - 1 {
                    continue;
                }
                let (x, y) = (&sides[self.on[i]], &sides[self.on[j]]);
                // when the values (at z = 0, change per mm) are 0, and the direction from the centre of the first arc then
                let (c, r, k, ways): (P2, f64, f64, Vec<(f64, f64, P2)>) = match (x.arc, y.arc) {
                    (None, None) => continue,
                    (Some((c, r, s)), Some((e, q, t))) => {
                        let d = dist(c, e);
                        if d < num!(length.lies_on.lean_near) {
                            // around one centre they meet all along: an end of one lies on the other then, see above
                            continue;
                        }
                        let u = [(e[0] - c[0]) / d, (e[1] - c[1]) / d];
                        let (g, h) = (-s * x.k, -t * y.k);
                        (c, r, g, vec![(r + q - d, g + h, u), (r - q - d, g - h, u), (q - r - d, h - g, [-u[0], -u[1]])])
                    }
                    _ => {
                        let (l, o) = if x.arc.is_none() { (x, y) } else { (y, x) };
                        let (c, r, s) = o.arc.unwrap_or(([0.0; 2], 0.0, 1.0));
                        let far = dot(l.n, c) - l.c;
                        (c, r, -s * o.k, vec![(far - r, s * o.k - l.k, [-l.n[0], -l.n[1]]), (-far - r, s * o.k + l.k, l.n)])
                    }
                };
                for (f, g, u) in ways {
                    if g.abs() <= num!(guard.division.window) || f.abs() < num!(length.contact.solids) || !inside(-f / g) {
                        continue;
                    }
                    let z = -f / g;
                    let p = along(c, u, r + k * z);
                    if self.between(sides, i, p, z) && self.between(sides, j, p, z) {
                        take(z, [self.on[i], self.on[j]], p);
                    }
                }
            }
        }
        best.map(|(z, sides, p)| LeanRefusal::here(LeanFault::Meet { sides }, z, p))
    }
}

// the edges of the walls while they grow: every wall has a chain up its start and one up its end
struct Work<'a> {
    sides: &'a [Moving],
    b: Body,
    // the edges from the bottom up along the start and along the end of every side
    left: Vec<Loop>,
    right: Vec<Loop>,
}

impl Work<'_> {
    // the corner ends at height z in the vertex v
    fn close(&mut self, c: &Corner, z: f64, v: VertexId) -> Result<(), LeanRefusal> {
        let e = self.track(c, z, v)?;
        let e = self.b.push_edge(e);
        self.right[c.a].push((e, false));
        self.left[c.b].push((e, false));
        Ok(())
    }

    // the way of a corner as an edge of the model: a line, a conic, or (two cones) a spline
    fn track(&self, c: &Corner, z1: f64, to: VertexId) -> Result<Edge, LeanRefusal> {
        let (x, y) = (&self.sides[c.a], &self.sides[c.b]);
        let (from, z0) = (c.v, c.z);
        let (p0, p1) = (self.b.pos(from), self.b.pos(to));
        let on = [x.surface().0, y.surface().0];
        let gap = |p: Vec3| on.iter().map(|s| level(s, p).map_or(f64::MAX, |l| l.0.abs())).fold(0.0, f64::max);
        let size = 1.0 + p0.iter().chain(&p1).fold(0.0f64, |m, v| m.max(v.abs()));
        let chord = |t: f64| -> Vec3 { space::mix(p0, p1, t) };
        if c.straight() || (1..int!(samples.along.lean_track)).all(|i| gap(chord(f64::from(i) / 8.0)) < num!(length.lies_on.boolean) * size) {
            return Ok(Edge::Line { from, to });
        }
        // (a corner that ends where its two sides part runs level there: its height is no measure of its way)
        let ends_flat = z1 > c.apart - num!(length.contact.sheet_app);
        let at = |t: f64| -> Vec3 {
            let z = if ends_flat { z1 - (z1 - z0) * (1.0 - t) * (1.0 - t) } else { z0 + (z1 - z0) * t };
            up(c.at(self.sides, z), z)
        };
        let some: Vec<Vec3> = (1..int!(samples.along.lean_track_2)).map(|i| at(f64::from(i) / 16.0)).collect();
        if let (Some(a), Some(b)) = (cone_or_plane(&on[0]), cone_or_plane(&on[1])) {
            let made = match (a, b) {
                (Flat(o, n), Round(tip, axis, k)) | (Round(tip, axis, k), Flat(o, n)) => conic(o, n, tip, axis, k, [p0, p1], &some),
                _ => None,
            };
            if let Some(e) = made {
                return Ok(crate::boolean_any_trim::with_ends(e, from, to));
            }
        }
        let point = |t: f64| Ok(if t <= 0.0 { p0 } else if t >= 1.0 { p1 } else { at(t) });
        let lost = |_: Refusal| LeanRefusal::here(LeanFault::Unproven, z0, c.p);
        let curve = fitted(&point, &|p, _| Ok(gap(p)), 4).map_err(lost)?;
        let [a, b] = on;
        Ok(Edge::Spline { from, to, curve: Box::new(curve), range: [0.0, 1.0], meet: Some(Box::new(Meet { a, b })) })
    }
}

// what a wall is for the curve of a corner: a plane, or a cone by its tip, its axis and the tangent of its half angle; a
// cylinder (tangent 0) by a point of its axis
enum Wall3 {
    Flat(Vec3, Vec3),
    Round(Vec3, Vec3, (f64, f64)),
}
use Wall3::{Flat, Round};

fn cone_or_plane(s: &Surface) -> Option<Wall3> {
    Some(match s {
        Surface::Plane { origin, normal } => Flat(*origin, *normal),
        Surface::Cylinder { origin, axis, radius } => Round(*origin, *axis, (0.0, *radius)),
        Surface::Cone { origin, axis, radius, half_angle } => {
            let k = half_angle.tan();
            Round(std::array::from_fn(|i| origin[i] - radius / k * axis[i]), *axis, (k, 0.0))
        }
        _ => return None,
    })
}

// the curve in which a plane cuts an upright cone (or cylinder), between the points `ends`; `some`: points of it in
// between, which it must go through. None where the numbers do not hold it (a parabola but for the last digits)
pub(crate) fn conic(o: Vec3, n: Vec3, tip: Vec3, axis: Vec3, (k, radius): (f64, f64), ends: [Vec3; 2], some: &[Vec3]) -> Option<Edge> {
    use crate::geom::{cross3, dot3};
    let v = VertexId(0);
    let add = |a: Vec3, b: Vec3, t: f64| -> Vec3 { space::along(a, b, t) };
    let d3 = |a: Vec3, b: Vec3| add(a, b, -1.0);
    let c = dot3(n, axis);
    let lie = add(axis, n, -c);
    let s = space::len(lie);
    if s < num!(angle.parallel.round) {
        return None;
    }
    let m = std::array::from_fn(|i| lie[i] / s);
    let w = cross3(n, m);
    let near = |f: &dyn Fn(Vec3) -> (f64, f64)| {
        // every point: how far it is off the curve, and its parameter
        let size = 1.0 + ends.iter().flatten().fold(0.0f64, |m, v| m.max(v.abs()));
        let (t0, t1) = (f(ends[0]).1, f(ends[1]).1);
        let good = some.iter().chain(&ends).all(|p| f(*p).0 < num!(length.lies_on.model_turn_round) * size);
        good.then_some((t0, t1))
    };
    // an ellipse around `mid`, half as long as rx along m and ry along w
    let ellipse = |mid: Vec3, rx: f64, ry: f64| -> Option<Edge> {
        let (ex, ey): (Vec3, Vec3) = (m.map(|v| v * rx), w.map(|v| v * ry));
        let (a, b) = if rx >= ry { (ex, ey) } else { (ey, ex.map(|v| -v)) };
        let turn = |b: Vec3, p: Vec3| (dot3(d3(p, mid), b) / dot3(b, b)).atan2(dot3(d3(p, mid), a) / dot3(a, a));
        let off = |p: Vec3| {
            let t = turn(b, p);
            let q = add(add(mid, a, t.cos()), b, t.sin());
            (space::len(d3(p, q)), t)
        };
        near(&off)?;
        // the way round on which the points between come between
        for b in [b, b.map(|v| -v)] {
            let (t0, t1) = (turn(b, ends[0]), (turn(b, ends[1]) - turn(b, ends[0])).rem_euclid(TAU));
            let ts: Vec<f64> = some.iter().map(|p| (turn(b, *p) - t0).rem_euclid(TAU)).collect();
            if ts.iter().all(|t| *t < t1) && ts.windows(2).all(|x| x[0] < x[1]) {
                return Some(Edge::EllipseArc { from: v, to: v, center: mid, major: a, minor: b });
            }
        }
        None
    };
    if k == 0.0 {
        // the axis meets the plane in the middle
        if c.abs() < num!(relative.conic_coefficient.local) {
            return None;
        }
        let mid = add(tip, axis, dot3(d3(o, tip), n) / c);
        return ellipse(mid, radius / c.abs(), radius);
    }
    // the cone |q|^2 C = (q . axis)^2 with q = h n + x m + y w from the tip (as `plane_cone` of local.rs has it)
    let (h, big) = (dot3(n, d3(o, tip)), 1.0 / (1.0 + k * k));
    let (foot, d) = (add(tip, n, h), big - s * s);
    if h.abs() < num!(relative.conic_coefficient.lean) {
        return None;
    }
    if d.abs() < num!(relative.conic_coefficient.lean_conic) {
        let focal = h * c * s / (2.0 * big);
        let x: Vec3 = m.map(|v| v * focal.signum());
        let focal = focal.abs();
        let apex = add(foot, m, h * (big - c * c) / (2.0 * c * s));
        let off = |p: Vec3| {
            let t = dot3(d3(p, apex), w) / (2.0 * focal);
            let q = add(add(apex, x, focal * t * t), w, 2.0 * focal * t);
            (space::len(d3(p, q)), t)
        };
        let (t0, t1) = near(&off)?;
        // axis x refdir = +-w, so that the parameter grows
        let y: Vec3 = if t1 > t0 { w } else { w.map(|v| -v) };
        return Some(Edge::Parabola { from: v, to: v, apex, axis: cross3(x, y), refdir: x, focal });
    }
    if d.abs() < num!(relative.conic_coefficient.lean) {
        return None;
    }
    let mid = add(foot, m, h * c * s / d);
    if d > 0.0 {
        return ellipse(mid, h.abs() * (big * (1.0 - big)).sqrt() / d, h.abs() * ((1.0 - big) / d).sqrt());
    }
    let (a, b) = (h.abs() * (big * (1.0 - big)).sqrt() / -d, h.abs() * ((1.0 - big) / -d).sqrt());
    let x: Vec3 = if dot3(d3(ends[0], mid), m) >= 0.0 { m } else { m.map(|v| -v) };
    let off = |p: Vec3| {
        let t = (dot3(d3(p, mid), w) / b).asinh();
        let q = add(add(mid, x, a * t.cosh()), w, b * t.sinh());
        (space::len(d3(p, q)), t)
    };
    let (t0, t1) = near(&off)?;
    let y: Vec3 = if t1 > t0 { w } else { w.map(|v| -v) };
    Some(Edge::Hyperbola { from: v, to: v, center: mid, axis: cross3(x, y), refdir: x, a, b })
}

// where a side of the outline that is left starts: at a corner that goes on, or in a vertex made at this height
#[derive(Clone, Copy)]
enum Node {
    Keep(Corner),
    New(VertexId, P2),
}

/// A body from an outline of lines and arcs, pulled from z = 0 to `height` along z, whose sides lean each by its own angle
/// (`leans`: one for every side of the outline, in its order). A line gives a plane, an arc a cone or a cylinder. Where a
/// side gets no length any more its neighbours meet and go on together; where nothing is left the body ends in a ridge or a
/// point, at the height or before it (`Leaned::height`). A circle leans as a whole (`tapered`).
/// Refused: sides that meet though they are no neighbours (the outline would fall into two; not built); and what `leaning_on`
/// /// does: an arc whose radius is used up; two sides that run smoothly into each other with different leans.
pub fn leaning(outline: &Outline, height: f64, leans: &[Lean]) -> Result<Leaned, LeanRefusal> {
    pulled(outline, height, leans, None).map(|l| l.0)
}

/// what `leaning_on` made
#[derive(Clone, Debug, PartialEq)]
pub struct LeanedOn {
    pub made: Leaned,
    /// the arcs that took the lean of the line they touch, and that lean in degrees (+ inwards)
    pub taken: Vec<(usize, f64)>,
}

/// As `leaning`, and it goes on where an arc is in the way, as the offset of the outline does:
/// - an arc whose radius is used up ends there in the tip of its cone; its two neighbours meet in a sharp corner from there on.
///   A whole circle ends in a point (`walls` names one half of its cone, the other is a face of its own);
/// - a line may lean otherwise than an arc it touches when it cuts into that arc: a line that leans more than a convex arc (an
///   upright round corner cut by a roof), or less than a concave one. The other way round they come apart: refused.
///
/// `free`: for every side, whether its lean was not asked for by name. Such an arc, if it would come apart from a line it touches,
/// takes the lean of that line (`taken`).
pub fn leaning_on(outline: &Outline, height: f64, leans: &[Lean], free: &[bool]) -> Result<LeanedOn, LeanRefusal> {
    pulled(outline, height, leans, Some(free)).map(|(made, taken)| LeanedOn { made, taken })
}

fn pulled(outline: &Outline, height: f64, leans: &[Lean], free: Option<&[bool]>) -> Result<(Leaned, Vec<(usize, f64)>), LeanRefusal> {
    let input = |e: Refusal| LeanRefusal::new(LeanFault::Input(e));
    let value = |l: &Lean| match l { Lean::Degrees(v) | Lean::Reach(v) => *v };
    if !height.is_finite() || !finite(outline) || leans.iter().any(|l| !value(l).is_finite()) {
        return Err(input(Refusal::NotFinite));
    }
    if height <= 0.0 || !positive(outline) {
        return Err(input(Refusal::NotPositive));
    }
    check_path(outline).map_err(input)?;
    let rate = |i: usize| -> Result<f64, LeanRefusal> {
        let flat = LeanRefusal::new(LeanFault::TooFlat { side: i });
        let k = match leans[i] {
            Lean::Degrees(d) => {
                check_draft(d).map_err(|_| flat.clone())?;
                d.to_radians().tan()
            }
            Lean::Reach(r) => r / height,
        };
        // (what `tapered` calls no draft is none here)
        if k.abs() >= num!(angle.limit.lean_leaning).to_radians().tan() { Err(flat) } else { Ok(if (k * height).abs() < num!(length.smallest_size.solids) { 0.0 } else { k }) }
    };
    let g: Vec<Seg> = match outline {
        Outline::Circle { center, radius } => {
            if leans.len() != 1 {
                return Err(LeanRefusal::new(LeanFault::Count(1)));
            }
            let k = rate(0)?;
            if radius - k * height <= num!(length.smallest_size.lean_near) {
                if free.is_some() {
                    let ([x, y], r) = (*center, *radius);
                    let half = |from: P2, to: P2| Seg { from, to, arc: Some((*center, true)) };
                    let mut l = grow(&[half([x + r, y], [x - r, y]), half([x - r, y], [x + r, y])], &[k; 2], height, true)?;
                    l.walls.truncate(1);
                    l.gone.truncate(1);
                    return Ok((l, vec![]));
                }
                return Err(LeanRefusal::here(LeanFault::Tip { side: 0 }, radius / k, *center));
            }
            let body = tapered(outline, height, k.atan().to_degrees()).map_err(input)?;
            return Ok((Leaned { walls: vec![FaceId(2)], bottom: FaceId(1), top: Some(FaceId(0)), height, gone: vec![], body }, vec![]));
        }
        Outline::Path(p) => (0..p.len()).map(|i| Seg { from: p[i], to: p[(i + 1) % p.len()], arc: None }).collect(),
        Outline::Bent { start, sides } => bent::segs(*start, sides),
    };
    let n = g.len();
    if leans.len() != n {
        return Err(LeanRefusal::new(LeanFault::Count(n)));
    }
    let mut k = (0..n).map(rate).collect::<Result<Vec<f64>, _>>()?;
    // counter-clockwise from here on; the numbers of the sides are turned back at the end
    let back = bent::area(&g) < 0.0;
    let g = if back { k.reverse(); bent::reverse(&g) } else { g };
    let own = |i: usize| if back { n - 1 - i } else { i };
    let taken = free.map_or(vec![], |f| follow(&g, &mut k, &|i| f.get(own(i)).copied().unwrap_or(false)));
    grow(&g, &k, height, free.is_some()).map(|mut l| {
        l.walls = (0..n).map(|i| l.walls[own(i)]).collect();
        l.gone.iter_mut().for_each(|s| s.0 = own(s.0));
        (l, taken.iter().map(|&i| (own(i), k[i].atan().to_degrees())).collect())
    }).map_err(|mut e| {
        match &mut e.fault {
            LeanFault::NoCorner { sides } | LeanFault::Apart { sides } | LeanFault::Meet { sides } => *sides = sides.map(own),
            LeanFault::Tip { side } | LeanFault::TooFlat { side } => *side = own(*side),
            _ => {}
        }
        e
    })
}

// the arcs `free` that would come apart from a line they touch lean as that line does; answers them
fn follow(g: &[Seg], k: &mut [f64], free: &dyn Fn(usize) -> bool) -> Vec<usize> {
    let n = g.len();
    let was = k.to_vec();
    (0..n).filter(|&i| {
        let Some((_, ccw)) = g[i].arc.filter(|_| free(i)) else { return false };
        for (j, p) in [((i + n - 1) % n, g[i].from), ((i + 1) % n, g[i].to)] {
            let (a, l) = (Moving::new(&g[i], was[i]).frame(p).0, &g[j]);
            let d = Moving::new(l, was[j]).frame(p).0;
            if l.arc.is_none() && cross(a, d).abs() < num!(angle.tangent.lean_smooth) && dot(a, d) > 0.0 {
                k[i] = if ccw { k[i].min(was[j]) } else { k[i].max(was[j]) };
            }
        }
        k[i] != was[i]
    }).collect()
}

// the body over a counter-clockwise outline; on: past the end of an arc, see `leaning_on`; k: how far every side goes inwards per mm
fn grow(g: &[Seg], k: &[f64], height: f64, on: bool) -> Result<Leaned, LeanRefusal> {
    let n = g.len();
    let sides: Vec<Moving> = (0..n).map(|i| Moving::new(&g[i], k[i])).collect();
    let mut b = Body::empty();
    let feet: Vec<VertexId> = g.iter().map(|s| b.push_vertex(up(s.from, 0.0))).collect();
    // an edge along side i at height z
    let level_edge = |b: &mut Body, i: usize, from: VertexId, to: VertexId, z: f64| {
        let e = match sides[i].arc {
            None => Edge::Line { from, to },
            Some((c, _, s)) => Edge::Arc { from, to, center: up(c, z), axis: [0.0, 0.0, s], radius: sides[i].radius(z) },
        };
        b.push_edge(e)
    };
    let foot: Vec<EdgeId> = (0..n).map(|i| level_edge(&mut b, i, feet[i], feet[(i + 1) % n], 0.0)).collect();
    let mut w = Work { sides: &sides, b, left: vec![vec![]; n], right: vec![vec![]; n] };
    let mut lid: Vec<Option<EdgeId>> = vec![None; n];
    let mut gone: Vec<(usize, f64)> = vec![];
    // the area of the sections, summed up over the height: the proof of the body
    let mut sum = 0.0;
    let mut stage = Stage { on: (0..n).collect(), at: (0..n).map(|i| corner(&sides, ((i + n - 1) % n, i), 0.0, g[i].from, feet[i], on)).collect::<Result<_, _>>()? };
    let mut z0 = 0.0;
    let end = loop {
        let m = stage.on.len();
        let part = stage.at.iter().map(|c| c.apart).fold(f64::INFINITY, f64::min);
        // two sides alone end together where they part
        let pair = m == 2 && sides[stage.on[0]].arc.is_some() | sides[stage.on[1]].arc.is_some();
        let top = height.min(part);
        // the height where the radius of side i is used up
        let tip = |i: usize| sides[i].arc.filter(|_| on).map(|(_, r, s)| r / (s * sides[i].k)).filter(|t| *t > z0 && *t <= top + num!(length.lies_on.lean_near));
        let ends: Vec<Option<f64>> = (0..m).map(|i| match tip(stage.on[i]) {
            // (it has no length left there, whatever its corners do)
            Some(t) => Some(stage.end_of(&sides, i, z0, t.min(top)).unwrap_or(t.min(top))),
            None => stage.end_of(&sides, i, z0, top),
        }).collect();
        let mut z1 = ends.iter().flatten().fold(height, |a, b| a.min(*b));
        let mut all = false;
        if part < z1 - num!(length.contact.solids) || pair && part <= z1 + num!(length.contact.sheet_app) {
            let c = stage.at.iter().min_by(|a, b| a.apart.total_cmp(&b.apart)).unwrap_or(&stage.at[0]);
            let late = z0 + (part - z0) * (1.0 - num!(param.range_end.solids));
            let small = |i: usize| stage.length(&sides, i, late, None).1 < std::f64::consts::PI;
            if !(pair && small(0) && small(1)) {
                return Err(LeanRefusal::here(LeanFault::Apart { sides: [c.a, c.b] }, part, c.at(&sides, part)));
            }
            (z1, all) = (part.min(height), true);
        }
        for &i in &stage.on {
            if let Some((c, r, s)) = sides[i].arc.filter(|_| !on) {
                let tip = r / (s * sides[i].k);
                if tip > z0 && tip <= z1 + num!(length.lies_on.lean_near) {
                    return Err(LeanRefusal::here(LeanFault::Tip { side: i }, tip, c));
                }
            }
        }
        if let Some(e) = stage.clash(&sides, z0, z1) {
            return Err(e);
        }
        let near = |z: f64| height - z <= num!(length.lies_on.lean_near);
        let mut out: Vec<bool> = (0..m).map(|i| all || ends[i].is_some_and(|z| z <= z1 + num!(length.lies_on.lean_near)) || stage.length(&sides, i, z1, None).0.min(1.0) <= num!(length.lies_on.lean_near)).collect();
        if near(z1) {
            z1 = height;
        }
        sum += section_sum(&stage, &sides, z0, z1);
        // arcs measured without a hint: one without length may show a whole turn; it is among those that ended
        for (i, o) in out.iter_mut().enumerate() {
            *o |= ends[i].is_some_and(|z| near(z) && z1 == height);
        }
        gone.extend((0..m).filter(|&i| out[i]).map(|i| (stage.on[i], z1)));
        // ---- the corners at this height: those that come together make one vertex
        let mut rest: Vec<(usize, Node)> = vec![];
        if out.iter().all(|o| *o) {
            let p: Vec<P2> = stage.at.iter().map(|c| c.at(&sides, z1)).collect();
            let v = w.b.push_vertex(up(middle(&p), z1));
            for c in &stage.at {
                w.close(c, z1, v)?;
            }
        } else {
            let first = (0..m).find(|&i| !out[(i + m - 1) % m]).unwrap_or(0);
            let mut i = 0;
            while i < m {
                let from = (first + i) % m;
                // the sides from here on that are gone, and the one after them
                let count = (0..m).take_while(|&j| out[(from + j) % m]).count();
                let node = if count == 0 {
                    Node::Keep(stage.at[from])
                } else {
                    let of: Vec<Corner> = (0..=count).map(|j| stage.at[(from + j) % m]).collect();
                    let p = middle(&of.iter().map(|c| c.at(&sides, z1)).collect::<Vec<_>>());
                    let v = w.b.push_vertex(up(p, z1));
                    for c in &of {
                        w.close(c, z1, v)?;
                    }
                    Node::New(v, p)
                };
                rest.push((stage.on[(from + count) % m], node));
                i += count + 1;
            }
        }
        // ---- two neighbours now that lie on each other: a ridge, as long as the shorter of them
        let place = |x: &Node| match x {
            Node::Keep(c) => c.at(&sides, z1),
            Node::New(_, p) => *p,
        };
        'ridge: while rest.len() >= 2 {
            let m = rest.len();
            for i in 0..m {
                let (j, l) = ((i + 1) % m, (i + 2) % m);
                let (Node::New(peak, p), (a, b)) = (rest[j].1, (rest[i].0, rest[j].0)) else { continue };
                let (from, to) = (place(&rest[i].1), place(&rest[l].1));
                let (x, y) = (&sides[a], &sides[b]);
                let same = match (x.arc, y.arc) {
                    (None, None) => dot(x.d, y.d) < 0.0,
                    (Some((c, _, s)), Some((e, _, t))) => dist(c, e) < num!(length.same_geometry.lean_near) && s != t && (x.radius(z1) - y.radius(z1)).abs() < num!(length.same_geometry.model),
                    _ => false,
                };
                if !same || y.off(from, z1).abs() > num!(length.same_point.model_find) || x.off(to, z1).abs() > num!(length.same_point.model_find) {
                    continue;
                }
                let way = |m: &Moving, p: P2, q: P2| match m.arc {
                    None => dist(p, q),
                    Some((c, _, s)) => (s * (ang(c, q) - ang(c, p))).rem_euclid(TAU) * m.radius(z1),
                };
                let (long, back) = (way(x, from, p), way(y, p, to));
                let even = (long - back).abs() <= num!(length.same_point.model_find);
                // where the ridge ends: at the far end of the shorter one
                let (keep, at) = if long < back + num!(length.same_point.model_find) { (i, from) } else { (l, to) };
                let mut stop = |w: &mut Work, k: usize| -> Result<VertexId, LeanRefusal> {
                    match rest[k].1 {
                        Node::New(v, _) => Ok(v),
                        Node::Keep(c) => {
                            let v = w.b.push_vertex(up(at, z1));
                            w.close(&c, z1, v)?;
                            rest[k].1 = Node::New(v, at);
                            Ok(v)
                        }
                    }
                };
                let q = stop(&mut w, keep)?;
                if even && i != l {
                    // both end there: the other end must come into the same vertex
                    match rest[l].1 {
                        Node::New(v, _) if v != q => return Err(LeanRefusal::here(LeanFault::Folds, z1, at)),
                        Node::New(..) => {}
                        Node::Keep(c) => {
                            w.close(&c, z1, q)?;
                            rest[l].1 = Node::New(q, at);
                        }
                    }
                }
                let e = match x.arc {
                    None => Edge::Line { from: peak, to: q },
                    Some((c, _, s)) => Edge::Arc { from: peak, to: q, center: up(c, z1), axis: [0.0, 0.0, -s], radius: x.radius(z1) },
                };
                let e = w.b.push_edge(e);
                w.right[a].push((e, false));
                w.left[b].push((e, false));
                if long <= back + num!(length.same_point.model_find) {
                    gone.push((a, z1));
                }
                if back <= long + num!(length.same_point.model_find) {
                    gone.push((b, z1));
                }
                let corner_now = Node::New(q, at);
                rest = if even {
                    rest[l].1 = corner_now;
                    (0..m).filter(|t| *t != i && *t != j).map(|t| rest[t]).collect()
                } else if long < back {
                    rest[j].1 = corner_now;
                    (0..m).filter(|t| *t != i).map(|t| rest[t]).collect()
                } else {
                    rest[l].1 = corner_now;
                    (0..m).filter(|t| *t != j).map(|t| rest[t]).collect()
                };
                continue 'ridge;
            }
            break;
        }
        if rest.is_empty() {
            break z1;
        }
        // ---- what is left must still be an outline
        let at: Vec<P2> = rest.iter().map(|r| place(&r.1)).collect();
        let r = rest.len();
        let left: Vec<Seg> = (0..r).map(|i| Seg { from: at[i], to: at[(i + 1) % r], arc: sides[rest[i].0].arc.map(|a| (a.0, a.2 > 0.0)) }).collect();
        if let Err(e) = closed_well(&left) {
            let _ = crate::refusal::trace(e, file!(), line!());
            return Err(LeanRefusal::here(LeanFault::Folds, z1, middle(&at)));
        }
        if z1 >= height {
            let mut v = vec![];
            for (i, (_, node)) in rest.iter().enumerate() {
                v.push(match node {
                    Node::New(v, _) => *v,
                    Node::Keep(c) => {
                        let v = w.b.push_vertex(up(at[i], z1));
                        w.close(c, z1, v)?;
                        v
                    }
                });
            }
            for (i, (s, _)) in rest.iter().enumerate() {
                lid[*s] = Some(level_edge(&mut w.b, *s, v[i], v[(i + 1) % r], z1));
            }
            stage.on = rest.iter().map(|x| x.0).collect();
            break z1;
        }
        let mut next = Stage { on: rest.iter().map(|x| x.0).collect(), at: vec![] };
        for (i, (s, node)) in rest.iter().enumerate() {
            next.at.push(match node {
                Node::Keep(c) => *c,
                Node::New(v, p) => corner(&sides, (rest[(i + r - 1) % r].0, *s), z1, *p, *v, on)?,
            });
        }
        // (a side that would grow backwards from here: the sides that are left cross each other)
        let step = num!(march.step.lean_grow);
        // (a round corner may end a hair above another one: then a shorter step tells)
        let steps = [step, step * step.sqrt()].map(|s| z1 + s * (height - z1).min(1.0));
        let runs = |z: f64| next.at.iter().all(|c| c.apart >= z) && left_to_right(&next, &sides, &left, z);
        if !(runs(steps[0]) || on && runs(steps[1])) {
            return Err(LeanRefusal::here(LeanFault::Folds, z1, middle(&at)));
        }
        (stage, z0) = (next, z1);
    };
    // ---- the faces
    let Work { mut b, left, right, .. } = w;
    let top = lid.iter().any(|e| e.is_some()).then(|| {
        let mut f = plane_face([0.0, 0.0, end], [0.0, 0.0, 1.0]);
        f.outer = stage.on.iter().filter_map(|&i| lid[i].map(|e| (e, false))).collect();
        b.push_face(f)
    });
    let mut f = plane_face([0.0; 3], [0.0, 0.0, -1.0]);
    f.outer = foot.iter().rev().map(|&e| (e, true)).collect();
    let bottom = b.push_face(f);
    let walls = (0..n)
        .map(|i| {
            let (surface, outward) = sides[i].surface();
            let mut outer: Loop = vec![(foot[i], false)];
            outer.extend(&right[i]);
            outer.extend(lid[i].map(|e| (e, true)));
            outer.extend(left[i].iter().rev().map(|&(e, r)| (e, !r)));
            b.push_face(Face { surface, outward, outer, inner: vec![] })
        })
        .collect();
    let bad = || LeanRefusal::new(LeanFault::Unproven);
    b.check().map_err(|_| bad())?;
    let v = b.volume_checked().map_err(|_| bad())?;
    if !((v - sum).abs() <= num!(relative.result_check.lean_grow) * (1.0 + sum.abs())) {
        return Err(bad());
    }
    gone.sort_by(|a, b| a.1.total_cmp(&b.1).then(a.0.cmp(&b.0)));
    Ok(Leaned { body: b, walls, bottom, top, height: end, gone })
}

fn middle(p: &[P2]) -> P2 {
    let n = p.len() as f64;
    [p.iter().map(|q| q[0]).sum::<f64>() / n, p.iter().map(|q| q[1]).sum::<f64>() / n]
}

// the outline as it is left is closed, counter-clockwise and does not touch itself
fn closed_well(g: &[Seg]) -> Result<(), Refusal> {
    let sides: Vec<Side> = g.iter().map(|s| s.arc.map_or(Side::Line(s.to), |(c, ccw)| Side::Arc { to: s.to, center: c, ccw })).collect();
    // (lines alone are looked at with the wider tolerance of paths)
    match g.iter().all(|s| s.arc.is_none()) {
        true => check_path(&Outline::Path(g.iter().map(|s| s.from).collect()))?,
        false => bent::check(g[0].from, &sides)?,
    }
    if bent::area(g) > 0.0 { Ok(()) } else { Err(Refusal::SelfCrossing) }
}

// a little higher every side still runs forward
fn left_to_right(s: &Stage, sides: &[Moving], now: &[Seg], z: f64) -> bool {
    (0..s.on.len()).all(|i| s.length(sides, i, z, Some(now[i].sweep().abs())).0 > 0.0)
}

// the area of the outline summed up from z0 to z1
fn section_sum(s: &Stage, sides: &[Moving], z0: f64, z1: f64) -> f64 {
    let area = |z: f64| bent::area(&s.segs(sides, z));
    if s.at.iter().all(|c| c.straight()) && s.on.iter().all(|&i| sides[i].arc.is_none()) {
        // (the corners run straight: the area is a polynomial of degree 2)
        return (z1 - z0) / 6.0 * (area(z0) + 4.0 * area(0.5 * (z0 + z1)) + area(z1));
    }
    // finer towards the upper end, where two sides may part
    let gauss = crate::spline::gauss(12);
    let cuts: Vec<f64> = (0..=int!(samples.along.lean_section_sum)).map(|i| z1 - (z1 - z0) * (1.0 - f64::from(i) / int!(samples.along.lean_section_sum, usize) as f64).powi(3)).collect();
    cuts.windows(2).map(|c| gauss.iter().map(|(x, w)| w * area(0.5 * (c[0] + c[1]) + 0.5 * (c[1] - c[0]) * x)).sum::<f64>() * 0.5 * (c[1] - c[0])).sum()
}
