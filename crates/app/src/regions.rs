// regions of a sketch: the faces of the planar arrangement of its lines and circles, and ids
// for them that stay when the sketch changes elsewhere. Pure 2D mathematics: no kernel, no
// window. See docs/commands.md ("Regions") for the rules as the person reads them.
//
// How the arrangement is made:
// 1. lines of no length are left out (reported); a line or circle given twice is one;
// 2. every crossing and touch of two lines, a line and a circle, two circles is a point;
//    points nearer than eps are one point (eps: 1e-6 mm, more for sketches over 1 m);
// 3. every point that lies on a line or circle (within eps) splits it there: the pieces are
//    the edges (a circle without any point is one edge from its rightmost point round);
// 4. edges that bound the same face on both sides (loose ends, a line between two shapes)
//    bound nothing: they are taken out (reported);
// 5. the faces are walked with the face on the left; a walk round a positive area is the
//    outer boundary of a region, a negative one the outside of a connected group of edges,
//    which is a hole of the smallest region around it (or of none).
// A tangent is a touch: one point, the curves are not cut into a crossing there.

use cadaster_kernel::{meets, Span};
use std::f64::consts::{FRAC_PI_2, PI, TAU};

/// a line or a circle of the sketch, by its number
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Src {
    Line(usize),
    Circle(usize),
    /// a piece of the border of the face the sketch lies on (arrange_on_face)
    Face(usize),
}

impl Src {
    pub fn name(&self) -> String {
        match self {
            Src::Line(i) => format!("line {i}"),
            Src::Circle(i) => format!("circle {i}"),
            Src::Face(_) => String::from("the border of the face"),
        }
    }
}

/// one piece of a boundary as it is walked
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Piece {
    Seg([f64; 2], [f64; 2]),
    /// an arc from `from` to `to` around `c`; `ccw`: it runs counter-clockwise; `sweep` in
    /// (0, 2 pi]; a full circle has from == to and sweep 2 pi
    Arc { from: [f64; 2], to: [f64; 2], c: [f64; 2], r: f64, ccw: bool, sweep: f64 },
    /// a piece of a spline, an ellipse, a parabola or a hyperbola, as it runs (curves.rs)
    Curve(Span),
}

impl Piece {
    /// the arc from a to b with this bulge: the tangent of a quarter of its sweep, above 0
    /// when it runs counter-clockwise; 0 is the straight line
    pub fn bulged(a: [f64; 2], b: [f64; 2], bulge: f64) -> Piece {
        let (d, m) = ([b[0] - a[0], b[1] - a[1]], [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0]);
        if bulge == 0.0 {
            return Piece::Seg(a, b);
        }
        // the centre lies on the middle perpendicular of the chord
        let k = (1.0 - bulge * bulge) / (4.0 * bulge);
        let c = [m[0] - d[1] * k, m[1] + d[0] * k];
        let r = d[0].hypot(d[1]) * (1.0 + bulge * bulge) / (4.0 * bulge.abs());
        Piece::Arc { from: a, to: b, c, r, ccw: bulge > 0.0, sweep: 4.0 * bulge.abs().atan() }
    }
    pub fn start(&self) -> [f64; 2] {
        match self {
            Piece::Seg(a, _) => *a,
            Piece::Arc { from, .. } => *from,
            Piece::Curve(s) => s.start(),
        }
    }
    pub fn end(&self) -> [f64; 2] {
        match self {
            Piece::Seg(_, b) => *b,
            Piece::Arc { to, .. } => *to,
            Piece::Curve(s) => s.end(),
        }
    }
    /// the angle where the arc starts when it is read counter-clockwise
    fn ccw_start(c: [f64; 2], from: [f64; 2], to: [f64; 2], ccw: bool) -> f64 {
        let p = if ccw { from } else { to };
        (p[1] - c[1]).atan2(p[0] - c[0])
    }
    /// the point in the middle of the piece
    pub fn middle(&self) -> [f64; 2] {
        match *self {
            Piece::Seg(a, b) => [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0],
            Piece::Arc { from, to, c, r, ccw, sweep } => {
                let t = Piece::ccw_start(c, from, to, ccw) + sweep / 2.0;
                [c[0] + r * t.cos(), c[1] + r * t.sin()]
            }
            Piece::Curve(s) => s.at(0.5),
        }
    }
    /// the direction it runs in, at its start or at its end (not of length 1)
    pub fn way(&self, at_end: bool) -> [f64; 2] {
        match *self {
            Piece::Seg(a, b) => [b[0] - a[0], b[1] - a[1]],
            Piece::Arc { from, to, c, ccw, .. } => {
                let p = if at_end { to } else { from };
                let k = if ccw { 1.0 } else { -1.0 };
                [k * (c[1] - p[1]), k * (p[0] - c[0])]
            }
            Piece::Curve(s) => s.way(at_end),
        }
    }
    /// the point at the share s (0..1) of the way, and the derivative there. A line and an arc are walked evenly
    pub(crate) fn walk(&self, s: f64) -> ([f64; 2], [f64; 2]) {
        match *self {
            Piece::Seg(a, b) => ([a[0] + (b[0] - a[0]) * s, a[1] + (b[1] - a[1]) * s], [b[0] - a[0], b[1] - a[1]]),
            Piece::Arc { from, c, ccw, sweep, .. } => {
                let turn = if ccw { sweep } else { -sweep };
                let ((sin, cos), r) = ((turn * s).sin_cos(), [from[0] - c[0], from[1] - c[1]]);
                let q = [r[0] * cos - r[1] * sin, r[0] * sin + r[1] * cos];
                ([c[0] + q[0], c[1] + q[1]], [-q[1] * turn, q[0] * turn])
            }
            Piece::Curve(c) => {
                let [p, d, _] = c.jet(s);
                (p, d)
            }
        }
    }
    /// the signed area between the piece and the origin (the shoelace term)
    fn area(&self) -> f64 {
        let chord = |a: [f64; 2], b: [f64; 2]| (a[0] * b[1] - b[0] * a[1]) / 2.0;
        match *self {
            Piece::Seg(a, b) => chord(a, b),
            Piece::Arc { from, to, r, ccw, sweep, .. } => {
                let seg = r * r / 2.0 * (sweep - sweep.sin());
                chord(from, to) + if ccw { seg } else { -seg }
            }
            Piece::Curve(s) => s.area([0.0; 2]),
        }
    }
    /// the angle the piece sweeps seen from q (q not on it)
    fn angle_from(&self, q: [f64; 2]) -> f64 {
        let sub = |a: [f64; 2], b: [f64; 2]| {
            let (u, v) = ([a[0] - q[0], a[1] - q[1]], [b[0] - q[0], b[1] - q[1]]);
            (u[0] * v[1] - u[1] * v[0]).atan2(u[0] * v[0] + u[1] * v[1])
        };
        match *self {
            Piece::Seg(a, b) => sub(a, b),
            Piece::Curve(s) => s.angle_from(q),
            Piece::Arc { from, to, c, r, ccw, sweep } => {
                // pieces of at most a quarter turn: the chord, plus a whole turn when q lies
                // between the chord and the arc
                let n = ((sweep / FRAC_PI_2).ceil() as usize).max(1);
                let start = (from[1] - c[1]).atan2(from[0] - c[0]);
                let dir = if ccw { 1.0 } else { -1.0 };
                let at = |k: usize| match k {
                    0 => from,
                    k if k == n => to,
                    k => {
                        let t = start + dir * sweep * k as f64 / n as f64;
                        [c[0] + r * t.cos(), c[1] + r * t.sin()]
                    }
                };
                let inside = (q[0] - c[0]).hypot(q[1] - c[1]) < r;
                let mut sum = 0.0;
                for k in 0..n {
                    let (a, b) = (at(k), at(k + 1));
                    sum += sub(a, b);
                    if inside {
                        // q and the centre on different sides of the chord: q is in the cap
                        let side = |p: [f64; 2]| (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0]);
                        if side(q) * side(c) < 0.0 {
                            sum += dir * TAU;
                        }
                    }
                }
                sum
            }
        }
    }
    /// x where the piece crosses the line y (no crossing at a point exactly on an end is
    /// counted twice: the half open rule of the ray test)
    fn cross_y(&self, y: f64, out: &mut Vec<f64>) {
        match *self {
            Piece::Seg(a, b) => {
                if (a[1] > y) != (b[1] > y) {
                    out.push(a[0] + (y - a[1]) / (b[1] - a[1]) * (b[0] - a[0]));
                }
            }
            Piece::Curve(s) => out.extend(s.cross_y(y).into_iter().map(|t| s.at(t)[0])),
            Piece::Arc { from, to, c, r, ccw, sweep } => {
                let dy = y - c[1];
                if dy.abs() >= r {
                    return;
                }
                let dx = (r * r - dy * dy).sqrt();
                let s0 = Piece::ccw_start(c, from, to, ccw);
                for x in [c[0] - dx, c[0] + dx] {
                    let a = (dy.atan2(x - c[0]) - s0).rem_euclid(TAU);
                    // the ends: half open, as for a segment (an end exactly on y is rare: the
                    // lines are chosen at odd heights)
                    if a < sweep || sweep >= TAU {
                        out.push(x);
                    }
                }
            }
        }
    }
    /// the distance of q from the piece
    pub fn dist(&self, q: [f64; 2]) -> f64 {
        match *self {
            Piece::Seg(a, b) => seg_dist(a, b, q).0,
            Piece::Curve(s) => s.nearest(q).1,
            Piece::Arc { from, to, c, r, ccw, sweep } => {
                let d = dist(q, c);
                let a = ((q[1] - c[1]).atan2(q[0] - c[0]) - Piece::ccw_start(c, from, to, ccw)).rem_euclid(TAU);
                if d > 0.0 && a <= sweep {
                    (d - r).abs()
                } else {
                    dist(q, from).min(dist(q, to))
                }
            }
        }
    }
    /// [min x, min y, max x, max y]
    pub(crate) fn bbox(&self) -> [f64; 4] {
        if let Piece::Curve(s) = self {
            return s.bbox();
        }
        let (a, b) = (self.start(), self.end());
        let mut bb = [a[0].min(b[0]), a[1].min(b[1]), a[0].max(b[0]), a[1].max(b[1])];
        if let Piece::Arc { from, to, c, r, ccw, sweep } = *self {
            let s0 = Piece::ccw_start(c, from, to, ccw);
            for k in 0..4 {
                let t = FRAC_PI_2 * k as f64;
                if (t - s0).rem_euclid(TAU) <= sweep {
                    let p = [c[0] + r * t.cos(), c[1] + r * t.sin()];
                    bb = [bb[0].min(p[0]), bb[1].min(p[1]), bb[2].max(p[0]), bb[3].max(p[1])];
                }
            }
        }
        bb
    }
    /// points along the piece for drawing (at most `step` radians per point on an arc)
    pub fn points(&self, step: f64) -> Vec<[f64; 2]> {
        match *self {
            Piece::Seg(a, b) => vec![a, b],
            Piece::Curve(s) => s.places(step.max(num!(guard.division.drawing))).into_iter().map(|t| s.at(t)).collect(),
            Piece::Arc { from, to, c, r, ccw, sweep } => {
                let n = ((sweep / step.max(num!(guard.division.drawing))).ceil() as usize).clamp(2, 720);
                let start = (from[1] - c[1]).atan2(from[0] - c[0]);
                let dir = if ccw { 1.0 } else { -1.0 };
                let mut v: Vec<[f64; 2]> = (0..n).map(|k| start + dir * sweep * k as f64 / n as f64).map(|t| [c[0] + r * t.cos(), c[1] + r * t.sin()]).collect();
                v.push(to);
                v
            }
        }
    }
}

/// signed area of a closed walk (counter-clockwise: above 0)
pub fn walk_area(w: &[Piece]) -> f64 {
    w.iter().map(|p| p.area()).sum()
}

/// how often the closed walk goes round q
pub fn winding(w: &[Piece], q: [f64; 2]) -> i32 {
    (w.iter().map(|p| p.angle_from(q)).sum::<f64>() / TAU).round() as i32
}

/// is q inside the region given by its outer walk and its holes
pub fn inside(outer: &[Piece], holes: &[Vec<Piece>], q: [f64; 2]) -> bool {
    winding(outer, q) != 0 && holes.iter().all(|h| winding(h, q) == 0)
}

/// the stretches of the line y that lie inside the region (by the even-odd rule over all
/// its walks), as [x0, x1] pairs from left to right
pub fn spans(walks: &[&[Piece]], y: f64) -> Vec<[f64; 2]> {
    let mut xs = vec![];
    for w in walks {
        for p in w.iter() {
            p.cross_y(y, &mut xs);
        }
    }
    xs.sort_by(f64::total_cmp);
    xs.chunks(2).filter(|c| c.len() == 2).map(|c| [c[0], c[1]]).collect()
}

pub fn walk_bbox(w: &[Piece]) -> [f64; 4] {
    w.iter().map(|p| p.bbox()).fold([f64::MAX, f64::MAX, f64::MIN, f64::MIN], |a, b| [a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])])
}

/// a point well inside the region: the middle of the widest stretch on a few lines across it
pub fn inner_point(outer: &[Piece], holes: &[Vec<Piece>]) -> [f64; 2] {
    let bb = walk_bbox(outer);
    let mut walks: Vec<&[Piece]> = vec![outer];
    walks.extend(holes.iter().map(|h| h.as_slice()));
    // the candidate furthest from every boundary wins (not the widest: that one may lie
    // right beside a cut)
    let clear = |q: [f64; 2]| walks.iter().flat_map(|w| w.iter()).map(|p| p.dist(q)).fold(f64::MAX, f64::min);
    let mut best: Option<(f64, [f64; 2])> = None;
    for k in 1..int!(samples.along.drawing_inner_point) {
        let y = bb[1] + (bb[3] - bb[1]) * (k as f64 / 16.0 + 1.234567e-4);
        for s in spans(&walks, y) {
            let q = [(s[0] + s[1]) / 2.0, y];
            let c = clear(q);
            if c > best.map_or(0.0, |b| b.0) && inside(outer, holes, q) {
                best = Some((c, q));
            }
        }
    }
    best.map_or([(bb[0] + bb[2]) / 2.0, (bb[1] + bb[3]) / 2.0], |b| b.1)
}

/// lines and arcs that follow each other on one line or one circle become one piece
pub fn simplify(w: &[Piece], eps: f64) -> Vec<Piece> {
    let join = |a: &Piece, b: &Piece| -> Option<Piece> {
        match (*a, *b) {
            (Piece::Seg(p, q), Piece::Seg(_, s)) => {
                let (d1, d2) = ([q[0] - p[0], q[1] - p[1]], [s[0] - q[0], s[1] - q[1]]);
                let (l1, l2) = (d1[0].hypot(d1[1]), d2[0].hypot(d2[1]));
                let cross = (d1[0] * d2[1] - d1[1] * d2[0]).abs();
                let dot = d1[0] * d2[0] + d1[1] * d2[1];
                (cross <= eps * (l1 + l2) && dot > 0.0).then_some(Piece::Seg(p, s))
            }
            (Piece::Arc { from, c, r, ccw, sweep, .. }, Piece::Arc { to: t2, c: c2, r: r2, ccw: w2, sweep: s2, .. }) => {
                let same = (c[0] - c2[0]).hypot(c[1] - c2[1]) <= eps && (r - r2).abs() <= eps && ccw == w2;
                (same && sweep + s2 <= TAU + num!(angle.full_turn.solids)).then_some(Piece::Arc { from, to: t2, c, r, ccw, sweep: (sweep + s2).min(TAU) })
            }
            _ => None,
        }
    };
    let mut v: Vec<Piece> = vec![];
    for p in w {
        match v.last().and_then(|l| join(l, p)) {
            Some(j) => *v.last_mut().unwrap() = j,
            None => v.push(*p),
        }
    }
    // the end joins the start
    while v.len() > 1 {
        match join(&v[v.len() - 1], &v[0]) {
            Some(j) => {
                v[0] = j;
                v.pop();
            }
            None => break,
        }
    }
    // a whole circle made of arcs
    if let [Piece::Arc { c, r, ccw, sweep, .. }] = v[..] {
        if sweep >= TAU - num!(angle.full_turn.solids) {
            let p = [c[0] + r, c[1]];
            return vec![Piece::Arc { from: p, to: p, c, r, ccw, sweep: TAU }];
        }
    }
    v
}

#[derive(Clone, Debug)]
enum Geo {
    Seg,
    /// runs counter-clockwise from u (angle th0) by sweep to v
    Arc { c: [f64; 2], r: f64, sweep: f64 },
    /// runs from u to v
    Curve(Span),
}

#[derive(Clone, Debug)]
struct Edge {
    u: usize,
    v: usize,
    geo: Geo,
    srcs: Vec<Src>,
}

/// one region: a face of the arrangement
#[derive(Clone, Debug)]
pub struct Region {
    /// half edges of the outer boundary, counter-clockwise
    outer: Vec<usize>,
    /// half edges of every hole (each clockwise)
    holes: Vec<Vec<usize>>,
    pub area: f64,
    /// the lines and circles of the outer boundary, sorted
    pub key: Vec<Src>,
    /// a point well inside it
    pub inside: [f64; 2],
    pub bbox: [f64; 4],
}

#[derive(Clone, Debug, Default)]
pub struct Arrangement {
    pub pts: Vec<[f64; 2]>,
    edges: Vec<Edge>,
    /// per half edge (2e: u to v, 2e+1: v to u): the region on its left
    face: Vec<Option<usize>>,
    /// per half edge: it is part of the graph (not taken out as a loose end)
    alive: Vec<bool>,
    /// the outgoing half edges of every point, counter-clockwise
    around: Vec<Vec<usize>>,
    pub regions: Vec<Region>,
    /// lines and circles that bound no region
    pub unused: Vec<Src>,
    /// lines of no length
    pub zero: Vec<Src>,
    pub eps: f64,
}

fn dist(a: [f64; 2], b: [f64; 2]) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

fn seg_dist(a: [f64; 2], b: [f64; 2], q: [f64; 2]) -> (f64, f64) {
    let d = [b[0] - a[0], b[1] - a[1]];
    let l2 = d[0] * d[0] + d[1] * d[1];
    let t = if l2 > 0.0 { (((q[0] - a[0]) * d[0] + (q[1] - a[1]) * d[1]) / l2).clamp(0.0, 1.0) } else { 0.0 };
    (dist(q, [a[0] + t * d[0], a[1] + t * d[1]]), t)
}

// an edge as a piece of a boundary, forward or back
fn edge_piece(pts: &[[f64; 2]], e: &Edge, fwd: bool) -> Piece {
    let (a, b) = (pts[e.u], pts[e.v]);
    match e.geo {
        Geo::Seg if fwd => Piece::Seg(a, b),
        Geo::Seg => Piece::Seg(b, a),
        Geo::Arc { c, r, sweep } => {
            let (from, to) = if fwd { (a, b) } else { (b, a) };
            Piece::Arc { from, to, c, r, ccw: fwd, sweep }
        }
        Geo::Curve(s) => Piece::Curve(if fwd { s } else { s.reversed() }),
    }
}

impl Arrangement {
    fn tail(&self, h: usize) -> usize {
        let e = &self.edges[h / 2];
        if h % 2 == 0 { e.u } else { e.v }
    }
    fn head(&self, h: usize) -> usize {
        let e = &self.edges[h / 2];
        if h % 2 == 0 { e.v } else { e.u }
    }

    /// the half edge as a piece of a boundary
    pub fn piece(&self, h: usize) -> Piece {
        edge_piece(&self.pts, &self.edges[h / 2], h % 2 == 0)
    }

    fn walk(&self, hs: &[usize]) -> Vec<Piece> {
        hs.iter().map(|&h| self.piece(h)).collect()
    }

    /// the outer walk and the holes of a region, as pieces (not simplified)
    pub fn region_walks(&self, i: usize) -> (Vec<Piece>, Vec<Vec<Piece>>) {
        let r = &self.regions[i];
        (self.walk(&r.outer), r.holes.iter().map(|h| self.walk(h)).collect())
    }

    pub fn contains(&self, i: usize, q: [f64; 2]) -> bool {
        let (o, h) = self.region_walks(i);
        inside(&o, &h, q)
    }

    /// the region under a point (the smallest one when regions are nested: they never are,
    /// a region holds the others as holes)
    pub fn region_at(&self, q: [f64; 2]) -> Option<usize> {
        (0..self.regions.len()).find(|&i| {
            let b = self.regions[i].bbox;
            q[0] >= b[0] && q[0] <= b[2] && q[1] >= b[1] && q[1] <= b[3] && self.contains(i, q)
        })
    }

    /// the boundary of the union of the regions taken: every connected piece of it as its
    /// outer walk with its holes (simplified). Regions that share an edge melt into one.
    pub fn union(&self, take: &[usize]) -> Vec<(Vec<Piece>, Vec<Vec<Piece>>)> {
        let mut sel = vec![false; self.regions.len()];
        for &t in take {
            if t < sel.len() {
                sel[t] = true;
            }
        }
        let on = |f: Option<usize>| f.is_some_and(|f| sel[f]);
        let n = self.face.len();
        let kept: Vec<bool> = (0..n).map(|h| self.alive[h] && on(self.face[h]) && !on(self.face[h ^ 1])).collect();
        let mut pos = vec![0usize; n];
        for list in &self.around {
            for (k, &h) in list.iter().enumerate() {
                pos[h] = k;
            }
        }
        let mut seen = vec![false; n];
        let (mut outers, mut holes): (Vec<Vec<Piece>>, Vec<Vec<Piece>>) = (vec![], vec![]);
        for h0 in 0..n {
            if !kept[h0] || seen[h0] {
                continue;
            }
            let mut walk = vec![];
            let mut h = h0;
            loop {
                seen[h] = true;
                walk.push(h);
                // at the head: turn clockwise from the way back to the next kept half edge
                let v = self.head(h);
                let list = &self.around[v];
                let mut k = pos[h ^ 1];
                let mut next = None;
                for _ in 0..list.len() {
                    k = (k + list.len() - 1) % list.len();
                    if kept[list[k]] {
                        next = Some(list[k]);
                        break;
                    }
                }
                match next {
                    Some(x) if !seen[x] => h = x,
                    _ => break,
                }
            }
            let w = self.walk(&walk);
            if walk_area(&w) > 0.0 {
                outers.push(w);
            } else {
                holes.push(w);
            }
        }
        let mut out: Vec<(Vec<Piece>, Vec<Vec<Piece>>)> = outers.into_iter().map(|o| (o, vec![])).collect();
        for h in holes {
            let q = h[0].middle();
            let best = (0..out.len()).filter(|&i| winding(&out[i].0, q) != 0).min_by(|&a, &b| walk_area(&out[a].0).total_cmp(&walk_area(&out[b].0)));
            if let Some(b) = best {
                out[b].1.push(h);
            }
        }
        out.into_iter().map(|(o, h)| (simplify(&o, self.eps), h.iter().map(|x| simplify(x, self.eps)).collect())).collect()
    }
}

/// a circle of the arrangement, or only the part of it that a side of an outline takes
struct Round {
    srcs: Vec<Src>,
    c: [f64; 2],
    r: f64,
    /// where the part starts and ends, counter-clockwise, and its sweep
    part: Option<([f64; 2], [f64; 2], f64)>,
}

impl Round {
    /// the angle from the start of the part to p (p on the circle), a hair before it below 0
    fn along(&self, p: [f64; 2], eps: f64) -> f64 {
        let ang = |q: [f64; 2]| (q[1] - self.c[1]).atan2(q[0] - self.c[0]);
        match self.part {
            None => ang(p),
            Some((a, _, _)) if dist(a, p) <= eps => 0.0,
            Some((_, b, sweep)) if dist(b, p) <= eps => sweep,
            Some((a, _, _)) => (ang(p) - ang(a)).rem_euclid(TAU),
        }
    }
    /// the part (or the whole circle) as spans
    fn spans(&self) -> Vec<Span> {
        let r = self.r;
        let (t0, sweep) = self.part.map_or((0.0, TAU), |(a, _, sweep)| ((a[1] - self.c[1]).atan2(a[0] - self.c[0]), sweep));
        let mut v = Span::ellipse(self.c, [r, 0.0], [0.0, r], t0, t0 + sweep);
        if let Some((a, b, _)) = self.part {
            let n = v.len();
            v[0].p[0] = a;
            v[n - 1].p[2] = b;
        }
        v
    }
    /// does the point of the circle lie on the part
    fn holds(&self, p: [f64; 2], eps: f64) -> bool {
        self.part.is_none_or(|(_, _, sweep)| self.along(p, eps) <= sweep)
    }
}

/// the arrangement of the lines (number, from, to) and circles (number, centre, radius)
#[cfg(test)]
pub fn arrange(lines: &[(usize, [f64; 2], [f64; 2])], circles: &[(usize, [f64; 2], f64)]) -> Arrangement {
    arrange_arcs(lines, circles, &[])
}

/// the same with sides that are arcs (the number of the line, the arc)
pub fn arrange_arcs(lines: &[(usize, [f64; 2], [f64; 2])], circles: &[(usize, [f64; 2], f64)], arcs: &[(usize, Piece)]) -> Arrangement {
    let mut scale: f64 = 1.0;
    for (_, a, b) in lines {
        scale = scale.max(a[0].abs()).max(a[1].abs()).max(b[0].abs()).max(b[1].abs());
    }
    for (_, c, r) in circles {
        scale = scale.max(c[0].abs() + r).max(c[1].abs() + r);
    }
    for (_, p) in arcs {
        scale = p.bbox().iter().fold(scale, |s, x| s.max(x.abs()));
    }
    if !scale.is_finite() {
        scale = 1.0;
    }
    let eps = num!(length.same_geometry.model) * (scale / num!(relative.factor_on_tolerance.drawing_arrange_arcs)).max(1.0);
    let mut out = Arrangement { eps, ..Default::default() };
    // the input, cleaned: no zero lines, nothing twice
    let mut segs: Vec<(Vec<Src>, [f64; 2], [f64; 2])> = vec![];
    for &(i, a, b) in lines {
        if !(a[0].is_finite() && a[1].is_finite() && b[0].is_finite() && b[1].is_finite()) {
            out.zero.push(Src::Line(i));
            continue;
        }
        if dist(a, b) <= eps {
            out.zero.push(Src::Line(i));
            continue;
        }
        match segs.iter_mut().find(|s| (dist(s.1, a) <= eps && dist(s.2, b) <= eps) || (dist(s.1, b) <= eps && dist(s.2, a) <= eps)) {
            Some(s) => s.0.push(Src::Line(i)),
            None => segs.push((vec![Src::Line(i)], a, b)),
        }
    }
    let mut circs: Vec<Round> = vec![];
    for &(i, c, r) in circles {
        if !(c[0].is_finite() && c[1].is_finite() && r.is_finite()) || r <= eps {
            out.zero.push(Src::Circle(i));
            continue;
        }
        match circs.iter_mut().find(|s| dist(s.c, c) <= eps && (s.r - r).abs() <= eps) {
            Some(s) => s.srcs.push(Src::Circle(i)),
            None => circs.push(Round { srcs: vec![Src::Circle(i)], c, r, part: None }),
        }
    }
    let mut curves: Vec<(Vec<Src>, Span)> = vec![];
    for &(i, p) in arcs {
        if let Piece::Curve(s) = p {
            if !s.sound() || dist(s.start(), s.end()) <= eps {
                out.zero.push(Src::Line(i));
                continue;
            }
            let same = |t: &Span| (dist(t.start(), s.start()) <= eps && dist(t.end(), s.end()) <= eps || dist(t.start(), s.end()) <= eps && dist(t.end(), s.start()) <= eps) && [0.25, 0.5, 0.75].iter().all(|k| t.nearest(s.at(*k)).1 <= eps);
            match curves.iter_mut().find(|c| same(&c.1)) {
                Some(c) => c.0.push(Src::Line(i)),
                None => curves.push((vec![Src::Line(i)], s)),
            }
            continue;
        }
        let Piece::Arc { from, to, c, r, ccw, sweep } = p else { continue };
        if !(c[0].is_finite() && c[1].is_finite() && r.is_finite()) || dist(from, to) <= eps {
            out.zero.push(Src::Line(i));
            continue;
        }
        let (a, b) = if ccw { (from, to) } else { (to, from) };
        let same = |s: &Round| dist(s.c, c) <= eps && s.part.is_some_and(|(x, y, _)| dist(x, a) <= eps && dist(y, b) <= eps);
        match circs.iter_mut().find(|s| same(s)) {
            Some(s) => s.srcs.push(Src::Line(i)),
            None => circs.push(Round { srcs: vec![Src::Line(i)], c, r, part: Some((a, b, sweep)) }),
        }
    }
    // the points: ends of lines and every crossing or touch
    let mut raw: Vec<[f64; 2]> = vec![];
    for s in &segs {
        raw.push(s.1);
        raw.push(s.2);
    }
    for i in 0..segs.len() {
        let (a, b) = (segs[i].1, segs[i].2);
        for j in i + 1..segs.len() {
            let (c, d) = (segs[j].1, segs[j].2);
            let r = [b[0] - a[0], b[1] - a[1]];
            let s = [d[0] - c[0], d[1] - c[1]];
            let den = r[0] * s[1] - r[1] * s[0];
            if den.abs() <= num!(angle.parallel.solids) * (r[0].hypot(r[1]) * s[0].hypot(s[1])) {
                continue; // parallel: the ends that lie on the other line are found below
            }
            let w = [c[0] - a[0], c[1] - a[1]];
            let t = (w[0] * s[1] - w[1] * s[0]) / den;
            let u = (w[0] * r[1] - w[1] * r[0]) / den;
            let (lt, lu) = (eps / r[0].hypot(r[1]), eps / s[0].hypot(s[1]));
            if t >= -lt && t <= 1.0 + lt && u >= -lu && u <= 1.0 + lu {
                raw.push([a[0] + t * r[0], a[1] + t * r[1]]);
            }
        }
        for c in &circs {
            raw.extend(seg_circle(a, b, c.c, c.r, eps).into_iter().filter(|p| c.holds(*p, eps)));
        }
    }
    for i in 0..circs.len() {
        if let Some((a, b, _)) = circs[i].part {
            raw.extend([a, b]);
        }
        for j in i + 1..circs.len() {
            let (x, y) = (&circs[i], &circs[j]);
            raw.extend(circle_circle(x.c, x.r, y.c, y.r, eps).into_iter().filter(|p| x.holds(*p, eps) && y.holds(*p, eps)));
        }
    }
    // curves with everything
    let mut others: Vec<Vec<Span>> = segs.iter().map(|s| vec![Span::line(s.1, s.2)]).collect();
    others.extend(circs.iter().map(|r| r.spans()));
    for (i, (_, s)) in curves.iter().enumerate() {
        raw.extend([s.start(), s.end()]);
        for o in others.iter().flatten().chain(curves[..i].iter().map(|c| &c.1)) {
            raw.extend(meets(s, o, eps).into_iter().map(|m| s.at(m[0])));
        }
    }
    // one point for every place (the first one found stands for the others)
    let mut pts: Vec<[f64; 2]> = vec![];
    for p in raw {
        if !pts.iter().any(|q| dist(*q, p) <= eps) {
            pts.push(p);
        }
    }
    // every line and circle is cut at the points that lie on it
    let mut edges: Vec<Edge> = vec![];
    for (srcs, a, b) in &segs {
        let mut on: Vec<(f64, usize)> = pts.iter().enumerate().filter_map(|(k, p)| {
            let (d, t) = seg_dist(*a, *b, *p);
            (d <= eps).then_some((t, k))
        }).collect();
        on.sort_by(|x, y| x.0.total_cmp(&y.0));
        on.dedup_by(|x, y| x.1 == y.1);
        for w in on.windows(2) {
            let (u, v) = (w[0].1, w[1].1);
            if u == v {
                continue;
            }
            // a piece of a line that another line covers too is one edge
            match edges.iter_mut().find(|e| matches!(e.geo, Geo::Seg) && ((e.u == u && e.v == v) || (e.u == v && e.v == u))) {
                Some(e) => e.srcs.extend(srcs.iter().copied()),
                None => edges.push(Edge { u, v, geo: Geo::Seg, srcs: srcs.clone() }),
            }
        }
    }
    for round in &circs {
        let Round { srcs, c, r, part } = round;
        let mut on: Vec<(f64, usize)> = pts.iter().enumerate().filter_map(|(k, p)| ((dist(*p, *c) - r).abs() <= eps && round.holds(*p, eps)).then(|| (round.along(*p, eps), k))).collect();
        if on.is_empty() {
            pts.push([c[0] + r, c[1]]);
            on.push((0.0, pts.len() - 1));
        }
        on.sort_by(|x, y| x.0.total_cmp(&y.0));
        on.dedup_by(|x, y| x.1 == y.1);
        let n = on.len();
        // a part does not go round: no piece from its end to its start
        for k in 0..n - part.is_some() as usize {
            let (a0, u) = on[k];
            let (a1, v) = on[(k + 1) % n];
            let sweep = if n == 1 { TAU } else { (a1 - a0).rem_euclid(TAU) };
            if sweep <= 0.0 {
                continue;
            }
            // a piece of a circle that another one covers too is one edge
            let same = |e: &Edge| e.u == u && e.v == v && matches!(e.geo, Geo::Arc { c: k, r: q, sweep: s } if dist(k, *c) <= eps && (q - r).abs() <= eps && (s - sweep).abs() <= num!(length.same_geometry.drawing));
            match edges.iter_mut().find(|e| same(e)) {
                Some(e) => e.srcs.extend(srcs.iter().copied()),
                None => edges.push(Edge { u, v, geo: Geo::Arc { c: *c, r: *r, sweep }, srcs: srcs.clone() }),
            }
        }
    }
    for (srcs, s) in &curves {
        let mut on: Vec<(f64, usize)> = pts.iter().enumerate().filter_map(|(k, p)| {
            let (t, d) = s.nearest(*p);
            let t = if dist(*p, s.start()) <= eps { 0.0 } else if dist(*p, s.end()) <= eps { 1.0 } else { t };
            (d <= eps).then_some((t, k))
        }).collect();
        on.sort_by(|x, y| x.0.total_cmp(&y.0));
        on.dedup_by(|x, y| x.1 == y.1);
        for w in on.windows(2) {
            let ((t0, u), (t1, v)) = (w[0], w[1]);
            if u == v || t1 - t0 <= num!(param.inside.drawing_arrange_arcs) {
                continue;
            }
            let part = s.part(t0, t1).with_ends(pts[u], pts[v]);
            // a piece that another thing covers too is one edge
            let along = |e: &Edge| ((e.u == u && e.v == v) || (e.u == v && e.v == u)) && [0.25, 0.5, 0.75].iter().all(|k| edge_piece(&pts, e, true).dist(part.at(*k)) <= eps);
            match edges.iter_mut().find(|e| along(e)) {
                Some(e) => e.srcs.extend(srcs.iter().copied()),
                None => edges.push(Edge { u, v, geo: Geo::Curve(part), srcs: srcs.clone() }),
            }
        }
    }
    out.pts = pts;
    // edges with the same face on both sides (bridges of the graph) bound nothing
    let bridge = bridges(out.pts.len(), &edges);
    let all: Vec<Src> = segs.iter().flat_map(|s| s.0.clone()).chain(circs.iter().flat_map(|c| c.srcs.clone())).chain(curves.iter().flat_map(|c| c.0.clone())).collect();
    out.alive = (0..2 * edges.len()).map(|h| !bridge[h / 2]).collect();
    out.edges = edges;
    // the half edges round every point, counter-clockwise; one direction: by the angle of
    // the tangent, then by how much the curve turns left
    let n = out.pts.len();
    let mut around: Vec<Vec<(f64, f64, usize)>> = vec![vec![]; n];
    for h in 0..2 * out.edges.len() {
        if !out.alive[h] {
            continue;
        }
        let (t, k) = tangent(&out, h);
        let mut a = t[1].atan2(t[0]);
        if a > PI - num!(angle.full_turn.solids) {
            a -= TAU;
        }
        around[out.tail(h)].push((a, k, h));
    }
    for list in around.iter_mut() {
        list.sort_by(|x, y| if (x.0 - y.0).abs() > num!(angle.parallel.model) {
            x.0.total_cmp(&y.0)
        } else if (x.1 - y.1).abs() > num!(angle.parallel.model) || ![x, y].iter().any(|h| matches!(out.edges[h.2 / 2].geo, Geo::Curve(_))) {
            x.1.total_cmp(&y.1)
        } else {
            // side by side with one curvature: who turns left first
            left_of(&out, x.2, y.2)
        });
    }
    out.around = around.into_iter().map(|l| l.into_iter().map(|x| x.2).collect()).collect();
    let nh = 2 * out.edges.len();
    let mut pos = vec![0usize; nh];
    for list in &out.around {
        for (k, &h) in list.iter().enumerate() {
            pos[h] = k;
        }
    }
    // the walks: the face on the left
    let mut seen = vec![false; nh];
    let mut walks: Vec<Vec<usize>> = vec![];
    for h0 in 0..nh {
        if !out.alive[h0] || seen[h0] {
            continue;
        }
        let mut w = vec![];
        let mut h = h0;
        while !seen[h] {
            seen[h] = true;
            w.push(h);
            let list = &out.around[out.head(h)];
            h = list[(pos[h ^ 1] + list.len() - 1) % list.len()];
        }
        walks.push(w);
    }
    // groups of points joined by edges
    let mut up: Vec<usize> = (0..n).collect();
    fn top(up: &mut Vec<usize>, mut i: usize) -> usize {
        while up[i] != i {
            up[i] = up[up[i]];
            i = up[i];
        }
        i
    }
    for (e, ed) in out.edges.iter().enumerate() {
        if out.alive[2 * e] {
            let (a, b) = (top(&mut up, ed.u), top(&mut up, ed.v));
            up[a] = b;
        }
    }
    let areas: Vec<f64> = walks.iter().map(|w| walk_area(&out.walk(w))).collect();
    let tiny = num!(relative.factor_on_tolerance.drawing_face_pieces) * eps * eps;
    out.face = vec![None; nh];
    for (wi, w) in walks.iter().enumerate() {
        if areas[wi] > tiny {
            let ri = out.regions.len();
            for &h in w {
                out.face[h] = Some(ri);
            }
            let mut key: Vec<Src> = w.iter().flat_map(|&h| out.edges[h / 2].srcs.clone()).collect();
            key.sort();
            key.dedup();
            out.regions.push(Region { outer: w.clone(), holes: vec![], area: areas[wi], key, inside: [0.0; 2], bbox: walk_bbox(&out.walk(w)) });
        }
    }
    // the outside of every group is a hole of the smallest region around it
    for (wi, w) in walks.iter().enumerate() {
        if areas[wi] >= -tiny {
            continue;
        }
        let g = top(&mut up, out.tail(w[0]));
        let q = out.piece(w[0]).middle();
        let mut best: Option<usize> = None;
        for ri in 0..out.regions.len() {
            let r = &out.regions[ri];
            if top(&mut up, out.tail(r.outer[0])) == g || q[0] < r.bbox[0] || q[0] > r.bbox[2] || q[1] < r.bbox[1] || q[1] > r.bbox[3] {
                continue;
            }
            if winding(&out.walk(&r.outer), q) != 0 && best.map_or(true, |b| r.area < out.regions[b].area) {
                best = Some(ri);
            }
        }
        if let Some(b) = best {
            for &h in w {
                out.face[h] = Some(b);
            }
            out.regions[b].holes.push(w.clone());
        }
    }
    for i in 0..out.regions.len() {
        let (o, h) = out.region_walks(i);
        let holes: f64 = h.iter().map(|x| walk_area(x)).sum();
        out.regions[i].area += holes;
        out.regions[i].inside = inner_point(&o, &h);
    }
    // what bounds nothing
    let mut used: Vec<Src> = vec![];
    for (e, ed) in out.edges.iter().enumerate() {
        if out.face[2 * e].is_some() || out.face[2 * e + 1].is_some() {
            used.extend(ed.srcs.iter().copied());
        }
    }
    used.sort();
    used.dedup();
    out.unused = all.into_iter().filter(|s| used.binary_search(s).is_err()).collect();
    out.unused.sort();
    out.unused.dedup();
    out
}

// the direction a half edge leaves its tail, and how much it turns left (1 / r, 0 for a line)
fn tangent(a: &Arrangement, h: usize) -> ([f64; 2], f64) {
    let e = &a.edges[h / 2];
    let fwd = h % 2 == 0;
    let p = a.pts[a.tail(h)];
    match e.geo {
        Geo::Seg => {
            let q = a.pts[a.head(h)];
            ([q[0] - p[0], q[1] - p[1]], 0.0)
        }
        Geo::Arc { c, r, .. } => {
            let d = [p[0] - c[0], p[1] - c[1]];
            if fwd { ([-d[1], d[0]], 1.0 / r) } else { ([d[1], -d[0]], -1.0 / r) }
        }
        Geo::Curve(s) => {
            let s = if fwd { s } else { s.reversed() };
            (s.way(false), s.curvature(0.0))
        }
    }
}

// two half edges that leave a point the same way with the same curvature: where each of them is at one distance from the point, the first
// distance at which that differs
fn left_of(a: &Arrangement, g: usize, h: usize) -> std::cmp::Ordering {
    let (p, q) = (a.piece(g), a.piece(h));
    let o = p.start();
    let far = dist(o, p.end()).min(dist(o, q.end()));
    let at = |x: &Piece, d: f64| {
        let l = x.points(num!(mesh.chord.drawing_left_of));
        l.windows(2).find(|w| dist(o, w[1]) >= d).map_or(x.end(), |w| {
            let (r, s) = (dist(o, w[0]), dist(o, w[1]));
            let t = (d - r) / (s - r).max(num!(guard.division.mesh));
            [w[0][0] + t * (w[1][0] - w[0][0]), w[0][1] + t * (w[1][1] - w[0][1])]
        })
    };
    for k in [0.1, 0.3, 0.6, 0.9] {
        let (x, y) = (at(&p, k * far), at(&q, k * far));
        let c = (x[0] - o[0]) * (y[1] - o[1]) - (x[1] - o[1]) * (y[0] - o[0]);
        if c.abs() > a.eps * far * k {
            // y lies to the left of x: x comes first
            return 0.0f64.total_cmp(&c);
        }
    }
    g.cmp(&h)
}

// the edges whose removal splits their group (iterative search of the lowest reachable point)
fn bridges(n: usize, edges: &[Edge]) -> Vec<bool> {
    let mut adj: Vec<Vec<(usize, usize)>> = vec![vec![]; n];
    for (i, e) in edges.iter().enumerate() {
        adj[e.u].push((e.v, i));
        if e.u != e.v {
            adj[e.v].push((e.u, i));
        }
    }
    let mut disc = vec![usize::MAX; n];
    let mut low = vec![0usize; n];
    let mut out = vec![false; edges.len()];
    let mut time = 0;
    for s in 0..n {
        if disc[s] != usize::MAX || adj[s].is_empty() {
            continue;
        }
        disc[s] = time;
        low[s] = time;
        time += 1;
        let mut stack: Vec<(usize, usize, usize)> = vec![(s, usize::MAX, 0)];
        while let Some(&(v, pe, i)) = stack.last() {
            if i < adj[v].len() {
                stack.last_mut().unwrap().2 += 1;
                let (w, e) = adj[v][i];
                if e == pe {
                    continue;
                }
                if disc[w] == usize::MAX {
                    disc[w] = time;
                    low[w] = time;
                    time += 1;
                    stack.push((w, e, 0));
                } else {
                    low[v] = low[v].min(disc[w]);
                }
            } else {
                stack.pop();
                if let Some(&(p, _, _)) = stack.last() {
                    low[p] = low[p].min(low[v]);
                    if low[v] > disc[p] {
                        out[pe] = true;
                    }
                }
            }
        }
    }
    out
}

fn seg_circle(a: [f64; 2], b: [f64; 2], c: [f64; 2], r: f64, eps: f64) -> Vec<[f64; 2]> {
    let d = [b[0] - a[0], b[1] - a[1]];
    let l = d[0].hypot(d[1]);
    let u = [d[0] / l, d[1] / l];
    // the foot of the centre on the line, and the distance of the centre from the line
    let t0 = (c[0] - a[0]) * u[0] + (c[1] - a[1]) * u[1];
    let foot = [a[0] + t0 * u[0], a[1] + t0 * u[1]];
    let h = dist(foot, c);
    let mut out = vec![];
    let within = |t: f64| t >= -eps && t <= l + eps;
    if (h - r).abs() <= eps {
        // a tangent: one point
        if within(t0) {
            out.push(foot);
        }
    } else if h < r {
        let s = (r * r - h * h).sqrt();
        for t in [t0 - s, t0 + s] {
            if within(t) {
                out.push([a[0] + t * u[0], a[1] + t * u[1]]);
            }
        }
    }
    out
}

fn circle_circle(c1: [f64; 2], r1: f64, c2: [f64; 2], r2: f64, eps: f64) -> Vec<[f64; 2]> {
    let d = dist(c1, c2);
    if d <= eps {
        return vec![]; // one centre: no crossing (the same circle was taken out before)
    }
    let u = [(c2[0] - c1[0]) / d, (c2[1] - c1[1]) / d];
    if (d - (r1 + r2)).abs() <= eps {
        return vec![[c1[0] + u[0] * r1, c1[1] + u[1] * r1]];
    }
    if (d - (r1 - r2).abs()).abs() <= eps {
        // touching inside: the point lies on the far side of the smaller one
        let s = if r1 >= r2 { 1.0 } else { -1.0 };
        return vec![[c1[0] + u[0] * r1 * s, c1[1] + u[1] * r1 * s]];
    }
    if d > r1 + r2 || d < (r1 - r2).abs() {
        return vec![];
    }
    let a = (d * d + r1 * r1 - r2 * r2) / (2.0 * d);
    let h = (r1 * r1 - a * a).max(0.0).sqrt();
    let m = [c1[0] + a * u[0], c1[1] + a * u[1]];
    vec![[m[0] - h * u[1], m[1] + h * u[0]], [m[0] + h * u[1], m[1] - h * u[0]]]
}

// ------------------------------------------------------------------------ ids

/// the ids of the regions of one sketch. The rule (docs/commands.md, "Region ids"):
/// 1. a region keeps the id of the region before the change that had the same KEY (the set
///    of lines and circles of its outer boundary); when several had that key, the one whose
///    old inner point lies in it;
/// 2. a region without such a match that lies over ONE old region that lost its match takes
///    that id; when several new regions lie over it (it was cut), they get its id with
///    sub-numbers `3.1`, `3.2`, ... from left to right (by their inner points);
/// 3. any other region gets the next new number. A number is never given twice: the
///    counters only grow, also when regions vanish.
#[derive(Clone, Debug, Default)]
pub struct Ids {
    pub arr: Arrangement,
    /// the id of every region of `arr`
    pub ids: Vec<String>,
    next: u32,
    /// the next sub-number of a cut region
    subs: Vec<(String, u32)>,
}

impl Ids {
    /// the regions of the new arrangement get their ids from the old ones
    pub fn update(&mut self, arr: Arrangement) {
        if self.next == 0 {
            self.next = 1;
        }
        let old = std::mem::take(&mut self.arr);
        let old_ids = std::mem::take(&mut self.ids);
        let mut new_ids: Vec<Option<String>> = vec![None; arr.regions.len()];
        let mut old_used = vec![false; old.regions.len()];
        // 1. the same key
        let mut keys: Vec<&Vec<Src>> = arr.regions.iter().map(|r| &r.key).collect();
        keys.sort();
        keys.dedup();
        for key in keys {
            let news: Vec<usize> = (0..arr.regions.len()).filter(|&i| &arr.regions[i].key == key).collect();
            let olds: Vec<usize> = (0..old.regions.len()).filter(|&j| &old.regions[j].key == key).collect();
            if news.len() == 1 && olds.len() == 1 {
                new_ids[news[0]] = Some(old_ids[olds[0]].clone());
                old_used[olds[0]] = true;
                continue;
            }
            for &i in &news {
                if let Some(&j) = olds.iter().find(|&&j| !old_used[j] && arr.contains(i, old.regions[j].inside)) {
                    new_ids[i] = Some(old_ids[j].clone());
                    old_used[j] = true;
                }
            }
        }
        // 2. what lies over an old region that lost its match
        let mut children: Vec<(usize, Vec<usize>)> = vec![];
        for i in 0..arr.regions.len() {
            if new_ids[i].is_some() {
                continue;
            }
            let q = arr.regions[i].inside;
            if let Some(j) = (0..old.regions.len()).find(|&j| !old_used[j] && old.contains(j, q)) {
                match children.iter_mut().find(|c| c.0 == j) {
                    Some(c) => c.1.push(i),
                    None => children.push((j, vec![i])),
                }
            }
        }
        for (j, mut kids) in children {
            if kids.len() == 1 {
                new_ids[kids[0]] = Some(old_ids[j].clone());
                continue;
            }
            kids.sort_by(|&a, &b| {
                let (p, q) = (arr.regions[a].inside, arr.regions[b].inside);
                p[0].total_cmp(&q[0]).then(p[1].total_cmp(&q[1]))
            });
            let parent = old_ids[j].clone();
            for k in kids {
                let n = match self.subs.iter_mut().find(|s| s.0 == parent) {
                    Some(s) => {
                        s.1 += 1;
                        s.1
                    }
                    None => {
                        self.subs.push((parent.clone(), 1));
                        1
                    }
                };
                new_ids[k] = Some(format!("{parent}.{n}"));
            }
        }
        // 3. the rest: new numbers
        for id in new_ids.iter_mut() {
            if id.is_none() {
                *id = Some(self.next.to_string());
                self.next += 1;
            }
        }
        self.ids = new_ids.into_iter().map(|x| x.unwrap_or_default()).collect();
        self.arr = arr;
    }

    /// the regions an id names: the region with that id, or when it was cut, its pieces
    pub fn find(&self, id: &str) -> Vec<usize> {
        if let Some(i) = self.ids.iter().position(|x| x == id) {
            return vec![i];
        }
        let pre = format!("{id}.");
        (0..self.ids.len()).filter(|&i| self.ids[i].starts_with(&pre)).collect()
    }
}

// ------------------------------------------------------------------------ on a face

/// the numbers the border of a face gets while it is cut together with the drawing
const BORDER: usize = 1 << 40;

impl Arrangement {
    /// only these regions stay; what the others covered counts as outside
    pub fn keep(&mut self, stays: &[bool]) {
        let mut to = vec![None; self.regions.len()];
        let mut n = 0;
        for i in 0..to.len() {
            if stays[i] {
                to[i] = Some(n);
                n += 1;
            }
        }
        let mut i = 0;
        self.regions.retain(|_| {
            i += 1;
            stays[i - 1]
        });
        for f in self.face.iter_mut() {
            *f = f.and_then(|r| to[r]);
        }
    }

    /// does the boundary of region i meet one of these walks (a border): runs along it, ends on it or touches it
    pub fn meets(&self, i: usize, walks: &[Vec<Piece>]) -> bool {
        let r = &self.regions[i];
        r.outer.iter().chain(r.holes.iter().flatten()).any(|&h| {
            let p = self.pts[self.tail(h)];
            walks.iter().flatten().any(|b| b.dist(p) <= self.eps)
        })
    }
}

/// is q in the material the border walks of faces enclose (their holes are walks too)
pub fn in_border(border: &[Vec<Piece>], q: [f64; 2]) -> bool {
    border.iter().filter(|w| winding(w, q) != 0).count() % 2 == 1
}

/// the arrangement of a sketch that lies on a face: the border of the face (closed walks: its outside and
/// its holes) cuts the plane like the lines of the drawing. Answers per region whether it is a piece of the
/// REST: of the face, but in no closed cell of the drawing. What is neither drawn nor of the face is no region.
#[allow(clippy::type_complexity)]
pub fn arrange_on_face(lines: &[(usize, [f64; 2], [f64; 2])], circles: &[(usize, [f64; 2], f64)], arcs: &[(usize, Piece)], border: &[Vec<Piece>]) -> (Arrangement, Vec<bool>) {
    let drawn = arrange_arcs(lines, circles, arcs);
    if border.is_empty() {
        let n = drawn.regions.len();
        return (drawn, vec![false; n]);
    }
    let (mut l, mut c, mut a) = (lines.to_vec(), circles.to_vec(), arcs.to_vec());
    for (k, p) in border.iter().flatten().enumerate() {
        match *p {
            Piece::Seg(x, y) => l.push((BORDER + k, x, y)),
            Piece::Arc { c: m, r, sweep, .. } if sweep >= TAU - num!(angle.full_turn.solids) => c.push((BORDER + k, m, r)),
            arc => a.push((BORDER + k, arc)),
        }
    }
    let mut out = arrange_arcs(&l, &c, &a);
    let named = |s: &mut Src| {
        if let Src::Line(i) | Src::Circle(i) = *s {
            if i >= BORDER {
                *s = Src::Face(i - BORDER);
            }
        }
    };
    out.edges.iter_mut().flat_map(|e| e.srcs.iter_mut()).for_each(named);
    for r in &mut out.regions {
        r.key.iter_mut().for_each(named);
        r.key.sort();
    }
    for list in [&mut out.unused, &mut out.zero] {
        list.iter_mut().for_each(named);
        list.retain(|s| !matches!(s, Src::Face(_)));
    }
    let cell: Vec<bool> = out.regions.iter().map(|r| drawn.region_at(r.inside).is_some()).collect();
    let stays: Vec<bool> = out.regions.iter().zip(&cell).map(|(r, c)| *c || in_border(border, r.inside)).collect();
    out.keep(&stays);
    let rest = cell.iter().zip(&stays).filter(|(_, s)| **s).map(|(c, _)| !c).collect();
    (out, rest)
}

/// the id of the rest of the face; in several pieces: rest.1, rest.2 from left to right
pub const REST: &str = "rest";

impl Ids {
    /// `update` for a sketch on a face: the pieces of the rest are called `rest`, all other regions keep the
    /// rule of `update` as if the rest was not there (a drawing has the same numbers on a face and beside it)
    pub fn update_on_face(&mut self, arr: Arrangement, rest: &[bool]) {
        let old: Vec<bool> = self.ids.iter().map(|x| !x.starts_with(REST)).collect();
        self.arr.keep(&old);
        self.ids.retain(|x| !x.starts_with(REST));
        let mut cells = arr.clone();
        cells.keep(&rest.iter().map(|r| !r).collect::<Vec<_>>());
        self.update(cells);
        let mut order: Vec<usize> = (0..rest.len()).filter(|&i| rest[i]).collect();
        order.sort_by(|&a, &b| {
            let (p, q) = (arr.regions[a].inside, arr.regions[b].inside);
            p[0].total_cmp(&q[0]).then(p[1].total_cmp(&q[1]))
        });
        let mut cell = std::mem::take(&mut self.ids).into_iter();
        self.ids = (0..rest.len())
            .map(|i| match order.iter().position(|&x| x == i) {
                Some(_) if order.len() == 1 => String::from(REST),
                Some(k) => format!("{REST}.{}", k + 1),
                None => cell.next().unwrap_or_default(),
            })
            .collect();
        self.arr = arr;
    }
}

// ------------------------------------------------------------------------ runs

/// the lines of a sketch (arcs are lines too) as a net: its corners are the END POINTS of the lines, ends nearer than
/// eps are one corner. Where two lines only cross there is no corner. A line drawn twice counts once.
pub struct Net {
    /// number of the line, its two corners, the piece from the first to the second
    lines: Vec<(usize, [usize; 2], Piece)>,
    /// the numbers of lines drawn over another one, and that one
    twins: Vec<(usize, usize)>,
    corners: Vec<[f64; 2]>,
}

/// lines that follow each other from corner to corner; `closed`: the last one ends where the first began
#[derive(Clone, Debug, PartialEq)]
pub struct Run {
    /// the numbers of the lines in their order
    pub lines: Vec<usize>,
    /// the corners it goes through: one more than lines while it is open, as many when it is closed
    corners: Vec<usize>,
    pub closed: bool,
}

fn listed(v: &[usize]) -> String {
    v.iter().map(|i| i.to_string()).collect::<Vec<_>>().join(", ")
}

impl Net {
    /// real lines (number, from, to) and arcs (number, piece)
    pub fn new(lines: &[(usize, [f64; 2], [f64; 2])], arcs: &[(usize, Piece)]) -> Net {
        let all: Vec<(usize, Piece)> = lines.iter().map(|&(i, a, b)| (i, Piece::Seg(a, b))).chain(arcs.iter().copied()).collect();
        let far = all.iter().flat_map(|p| p.1.bbox()).fold(1.0f64, |m, x| m.max(x.abs()));
        let eps = num!(length.same_geometry.model) * (far / num!(relative.factor_on_tolerance.drawing_arrange_arcs)).max(1.0);
        let mut net = Net { lines: vec![], twins: vec![], corners: vec![] };
        for (i, p) in all {
            if dist(p.start(), p.end()) <= eps {
                continue;
            }
            let ends = [p.start(), p.end()].map(|q| net.corners.iter().position(|c| dist(*c, q) <= eps).unwrap_or_else(|| {
                net.corners.push(q);
                net.corners.len() - 1
            }));
            let same = |l: &&(usize, [usize; 2], Piece)| (l.1 == ends || l.1 == [ends[1], ends[0]]) && dist(l.2.middle(), p.middle()) <= eps;
            match net.lines.iter().find(same) {
                Some(l) => net.twins.push((i, l.0)),
                None => net.lines.push((i, ends, p)),
            }
        }
        net.lines.sort_by_key(|l| l.0);
        net
    }

    /// the number a line goes by here (the first one drawn in its place); None: no such line
    pub fn known(&self, line: usize) -> Option<usize> {
        let i = self.twins.iter().find(|t| t.0 == line).map_or(line, |t| t.1);
        self.lines.iter().any(|l| l.0 == i).then_some(i)
    }

    fn ends(&self, line: usize) -> [usize; 2] {
        self.lines.iter().find(|l| l.0 == line).map_or([usize::MAX; 2], |l| l.1)
    }

    fn place(&self, corner: usize) -> String {
        self.corners.get(corner).map_or(String::new(), |c| format!("{:.3} {:.3}", c[0], c[1]))
    }

    /// the other corner of a line
    fn over(&self, line: usize, from: usize) -> usize {
        let e = self.ends(line);
        if e[0] == from { e[1] } else { e[0] }
    }

    fn leaving(&self, corner: usize, run: &Run) -> Vec<usize> {
        self.lines.iter().filter(|l| l.1.contains(&corner) && !run.lines.contains(&l.0)).map(|l| l.0).collect()
    }

    /// the lines that can come next: those at the head (where it goes on), then those at its beginning
    pub fn ways(&self, run: &Run) -> Vec<usize> {
        let (Some(&tail), Some(&head), false) = (run.corners.first(), run.corners.last(), run.closed) else { return vec![] };
        let mut v = self.leaving(head, run);
        // (a line may lead from one end to the other: it is one way)
        v.extend(self.leaving(tail, run).into_iter().filter(|l| !self.ends(*l).contains(&head)));
        v
    }

    /// one line more, at the head or at the beginning
    fn push(&self, run: &mut Run, line: usize, head: bool) -> Result<(), String> {
        let (at, other) = if head { (run.corners[run.corners.len() - 1], run.corners[0]) } else { (run.corners[0], run.corners[run.corners.len() - 1]) };
        let to = self.over(line, at);
        if to != other && run.corners.contains(&to) {
            return Err(format!("a run may not cross itself: with line {line} it would come back to the corner {} it went through before", self.place(to)));
        }
        run.closed = to == other;
        match (head, run.closed) {
            (true, true) => run.lines.push(line),
            (true, false) => {
                run.lines.push(line);
                run.corners.push(to);
            }
            // (closed from its beginning: the line stands first, and so does the corner it comes from)
            (false, true) => {
                run.lines.insert(0, line);
                run.corners.pop();
                run.corners.insert(0, to);
            }
            (false, false) => {
                run.lines.insert(0, line);
                run.corners.insert(0, to);
            }
        }
        Ok(())
    }

    /// as far as there is only one way, at both of its ends
    fn along(&self, run: &mut Run) {
        for head in [true, false] {
            while !run.closed {
                let at = if head { run.corners[run.corners.len() - 1] } else { run.corners[0] };
                let [one] = self.leaving(at, run)[..] else { break };
                if self.push(run, one, head).is_err() {
                    break;
                }
            }
        }
    }

    /// a run from this line, taken along as far as the way is plain
    pub fn start(&self, line: usize) -> Option<Run> {
        let line = self.known(line)?;
        let mut run = Run { lines: vec![line], corners: self.ends(line).to_vec(), closed: false };
        self.along(&mut run);
        Some(run)
    }

    /// the run goes on with this line and as far as the way is plain after it
    pub fn go_on(&self, run: &Run, line: usize) -> Result<Run, String> {
        let ways = self.ways(run);
        let Some(line) = self.known(line).filter(|l| ways.contains(l)) else {
            return Err(match ways.is_empty() {
                true => String::from("no line goes on from the ends of the run (Backspace takes its last piece back)"),
                false => format!("line {line} does not go on from an end of the run: lines {} do", listed(&ways)),
            });
        };
        let mut next = run.clone();
        let head = self.ends(line).contains(&run.corners[run.corners.len() - 1]);
        self.push(&mut next, line, head)?;
        self.along(&mut next);
        Ok(next)
    }

    /// closes the run when exactly one of the ways leads back without a further choice
    pub fn close(&self, run: &Run) -> Result<Run, String> {
        if run.closed {
            return Ok(run.clone());
        }
        let mut found: Vec<Run> = vec![];
        for way in self.ways(run) {
            if let Ok(r) = self.go_on(run, way) {
                let same = |x: &Run| x.lines.len() == r.lines.len() && x.lines.iter().all(|l| r.lines.contains(l));
                if r.closed && !found.iter().any(same) {
                    found.push(r);
                }
            }
        }
        match found.len() {
            1 => Ok(found.remove(0)),
            0 => Err(format!("the run cannot close yet{}", self.goes_on(run))),
            n => Err(format!("{n} ways lead back to its beginning: click the line it takes{}", self.goes_on(run))),
        }
    }

    /// where an open run stands, in words
    pub fn goes_on(&self, run: &Run) -> String {
        match self.ways(run)[..] {
            [] => format!(": it ends at {} and at {}, where no other line begins (lines that only cross there do not count)", self.place(run.corners[0]), self.place(run.corners[run.corners.len() - 1])),
            ref w => format!(": it goes on with line {}", listed(w).replace(", ", " or ")),
        }
    }

    /// the closed run a command names: the lines in their order; where there is only one way the lines between
    /// may be left out, also those that close it
    pub fn read(&self, names: &[usize]) -> Result<Run, String> {
        let mut lines = vec![];
        for &n in names {
            lines.push(self.known(n).ok_or(format!("run: there is no real line {n} in this sketch (`regions` lists the outlines with their lines)"))?);
        }
        let &first = lines.first().ok_or("run needs the numbers of lines in their order: run 0 5 6")?;
        let ends = self.ends(first);
        // the first line is walked one way or the other; what gets further says why it stopped
        let mut stopped = (0, String::new());
        for corners in [ends.to_vec(), vec![ends[1], ends[0]]] {
            let mut run = Run { lines: vec![first], corners, closed: false };
            let mut far = 1;
            let done = (|| {
                for &next in &lines[1..] {
                    loop {
                        if run.lines.contains(&next) {
                            return Err(format!("run: line {next} comes twice, or in another order than the lines follow each other"));
                        }
                        if run.closed {
                            return Err(format!("run: it is closed before line {next}"));
                        }
                        let ways = self.leaving(run.corners[run.corners.len() - 1], &run);
                        match ways[..] {
                            _ if ways.contains(&next) => {
                                self.push(&mut run, next, true).map_err(|e| format!("run: {e}"))?;
                                break;
                            }
                            [one] => self.push(&mut run, one, true).map_err(|e| format!("run: {e}"))?,
                            [] => return Err(format!("run: it ends at {} before line {next}: no line begins there", self.place(run.corners[run.corners.len() - 1]))),
                            _ => return Err(format!("run: at {} it can go on with line {}, but line {next} does not begin there", self.place(run.corners[run.corners.len() - 1]), listed(&ways).replace(", ", " or "))),
                        }
                    }
                    far += 1;
                }
                self.along(&mut run);
                match run.closed {
                    true => Ok(()),
                    false => Err(format!("run: it does not close{}", self.goes_on(&run))),
                }
            })();
            match done {
                Ok(()) => return Ok(run),
                Err(e) if far > stopped.0 => stopped = (far, e),
                Err(_) => {}
            }
        }
        Err(stopped.1)
    }

    /// the lines of a run (open or closed) as pieces, one after the other
    pub fn walk(&self, run: &Run) -> Vec<Piece> {
        let mut out = vec![];
        for (k, &line) in run.lines.iter().enumerate() {
            let Some(l) = self.lines.iter().find(|l| l.0 == line) else { continue };
            out.push(match (l.1[0] == run.corners[k], l.2) {
                (true, p) => p,
                (_, Piece::Seg(a, b)) => Piece::Seg(b, a),
                (_, Piece::Arc { from, to, c, r, ccw, sweep }) => Piece::Arc { from: to, to: from, c, r, ccw: !ccw, sweep },
                (_, Piece::Curve(s)) => Piece::Curve(s.reversed()),
            });
        }
        out
    }

    /// a closed run must bound ONE area: why it does not
    pub fn simple(&self, run: &Run) -> Result<(), String> {
        let walk = self.walk(run);
        let (mut l, mut a) = (vec![], vec![]);
        for (k, p) in walk.iter().enumerate() {
            match *p {
                Piece::Seg(x, y) => l.push((k, x, y)),
                arc => a.push((k, arc)),
            }
        }
        let arr = arrange_arcs(&l, &[], &a);
        if arr.edges.len() == walk.len() && arr.regions.len() == 1 {
            return Ok(());
        }
        let spot = arr.pts.iter().find(|p| walk.iter().filter(|w| w.dist(**p) <= arr.eps).count() > 2 || !walk.iter().any(|w| dist(w.start(), **p) <= arr.eps));
        Err(format!("the run crosses or touches itself{}: it bounds more than one area, take them one by one (cells)", spot.map_or(String::new(), |p| format!(" at {:.3} {:.3}", p[0], p[1]))))
    }
}

// the inner form (inner.rs)
inner_enum!(Geo { 0 Seg, 1 Arc { c, r, sweep }, 2 Curve(s) });
inner_fields!(Edge { u, v, geo, srcs });
inner_fields!(Region { outer, holes, area, key, inside, bbox });
inner_fields!(Arrangement { pts, edges, face, alive, around, regions, unused, zero, eps });
inner_fields!(Ids { arr, ids, next, subs });
