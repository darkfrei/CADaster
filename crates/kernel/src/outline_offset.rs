//! The offset of drawn lines: everything that lies nearer than a distance to them, or the line that runs beside them at that distance.
//! Beside a segment runs a segment, beside an arc an arc about the same centre; round a point outwards an arc about that point; on the
//! inner side of a corner the neighbours are cut where they meet. An arc that is too small for the distance on its inner side has no
//! line beside it there: its neighbours are cut in the same way.
//!
//! Method: the pieces beside every element, the arcs round corners and ends are laid down whole, cut wherever two of them meet, and a cut
//! piece stays when nothing that was drawn is nearer to its middle than the distance. What stays closes to the outlines. So strokes that
//! cross, touch or run along each other become one outline without any rule for such cases.
use crate::outline::{Outline, Side};
use std::f64::consts::{PI, TAU};

type P2 = [f64; 2];

/// a drawn line: sides that follow each other, open or closed (the last one ends in `start`). Without sides it is a dot
#[derive(Clone, Debug, PartialEq)]
pub struct Drawn2 {
    pub start: P2,
    pub sides: Vec<Side>,
    pub closed: bool,
}

/// which lines are wanted: round everything (the outline of a stroke), or only the line to the left or right of the way it was drawn
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Beside {
    Around,
    Left,
    Right,
}

/// what becomes of an outer corner: an arc about it, or its two neighbours going on until they meet
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OuterCorner {
    Round,
    Sharp,
}

/// a closed line of an offset. It runs counter-clockwise; `inner`: what lies near is outside of it (the hole of an O)
#[derive(Clone, Debug, PartialEq)]
pub struct Loop2 {
    pub outline: Outline,
    pub inner: bool,
}

/// the lines of an offset
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Offset2 {
    pub closed: Vec<Loop2>,
    /// beside an open line on one side only
    pub open: Vec<Drawn2>,
}

/// why there is no offset, and where
#[derive(Clone, Debug, PartialEq)]
pub struct Offset2Stop {
    pub at: Option<P2>,
    pub text: String,
}

fn stop<T>(at: Option<P2>, text: &str) -> Result<T, Offset2Stop> {
    Err(Offset2Stop { at, text: text.to_string() })
}
fn sub(a: P2, b: P2) -> P2 {
    [a[0] - b[0], a[1] - b[1]]
}
fn on(a: P2, d: P2, k: f64) -> P2 {
    [a[0] + d[0] * k, a[1] + d[1] * k]
}
fn dot(a: P2, b: P2) -> f64 {
    a[0] * b[0] + a[1] * b[1]
}
fn cross(a: P2, b: P2) -> f64 {
    a[0] * b[1] - a[1] * b[0]
}
fn len(a: P2) -> f64 {
    a[0].hypot(a[1])
}
fn dir(a: f64) -> P2 {
    [a.cos(), a.sin()]
}

/// a straight piece, or an arc: centre, radius, the angle where it begins, how far it turns (left above 0)
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Piece {
    Seg(P2, P2),
    Arc { c: P2, r: f64, a: f64, turn: f64 },
}

impl Piece {
    pub(crate) fn at(&self, t: f64) -> P2 {
        match self {
            Piece::Seg(a, b) => on(*a, sub(*b, *a), t),
            Piece::Arc { c, r, a, turn } => on(*c, dir(a + turn * t), *r),
        }
    }
    pub(crate) fn way(&self, t: f64) -> P2 {
        match self {
            Piece::Seg(a, b) => { let d = sub(*b, *a); let l = len(d); [d[0] / l, d[1] / l] }
            Piece::Arc { a, turn, .. } => { let d = dir(a + turn * t); [-d[1] * turn.signum(), d[0] * turn.signum()] }
        }
    }
    pub(crate) fn long(&self) -> f64 {
        match self {
            Piece::Seg(a, b) => len(sub(*b, *a)),
            Piece::Arc { r, turn, .. } => r * turn.abs(),
        }
    }
    pub(crate) fn part(&self, t: f64, u: f64) -> Piece {
        match self {
            Piece::Seg(..) => Piece::Seg(self.at(t), self.at(u)),
            Piece::Arc { c, r, a, turn } => Piece::Arc { c: *c, r: *r, a: a + turn * t, turn: turn * (u - t) },
        }
    }
    pub(crate) fn back(&self) -> Piece {
        match self {
            Piece::Seg(a, b) => Piece::Seg(*b, *a),
            Piece::Arc { c, r, a, turn } => Piece::Arc { c: *c, r: *r, a: a + turn, turn: -turn },
        }
    }
    /// the parameter of a place that lies on the piece (within `near` of it), if it does
    pub(crate) fn param(&self, p: P2, near: f64) -> Option<f64> {
        let t = match self {
            Piece::Seg(a, b) => { let d = sub(*b, *a); dot(sub(p, *a), d) / dot(d, d) }
            Piece::Arc { c, r, a, turn } => {
                let v = sub(p, *c);
                let mut x = (v[1].atan2(v[0]) - a) * turn.signum();
                x = x.rem_euclid(TAU);
                // (just before its beginning is its beginning)
                if (TAU - x) * r <= near { 0.0 } else { x / turn.abs() }
            }
        };
        let slack = near / self.long();
        if !(-slack..=1.0 + slack).contains(&t) {
            return None;
        }
        let t = t.clamp(0.0, 1.0);
        (len(sub(self.at(t), p)) <= near).then_some(t)
    }
    /// how far p lies off the piece
    pub(crate) fn off(&self, p: P2) -> f64 {
        match self {
            Piece::Seg(a, b) => { let d = sub(*b, *a); let t = (dot(sub(p, *a), d) / dot(d, d)).clamp(0.0, 1.0); len(sub(p, on(*a, d, t))) }
            Piece::Arc { c, r, a, turn } => {
                let v = sub(p, *c);
                let x = ((v[1].atan2(v[0]) - a) * turn.signum()).rem_euclid(TAU);
                if x <= turn.abs() { (len(v) - r).abs() } else { len(sub(p, self.at(0.0))).min(len(sub(p, self.at(1.0)))) }
            }
        }
    }
    pub(crate) fn bounds(&self) -> [f64; 4] {
        match self {
            Piece::Seg(a, b) => [a[0].min(b[0]), a[1].min(b[1]), a[0].max(b[0]), a[1].max(b[1])],
            Piece::Arc { c, r, .. } => [c[0] - r, c[1] - r, c[0] + r, c[1] + r],
        }
    }
    /// places where the lines or circles that carry two pieces meet (a touch: the one place)
    pub(crate) fn meets(&self, o: &Piece, near: f64) -> Vec<P2> {
        // (what only touches crosses by its last digits: two places far apart for so small a depth. The depth decides, not they)
        let touch = |depth: f64| depth <= num!(length.contact.offset_touch);
        let line_circle = |a: P2, b: P2, c: P2, r: f64| {
            let d = sub(b, a);
            let l = len(d);
            let u = [d[0] / l, d[1] / l];
            let foot = on(a, u, dot(sub(c, a), u));
            let h = len(sub(c, foot));
            match h > r + near {
                true => vec![],
                false => { let k = (r * r - h * h).max(0.0).sqrt(); if k <= near || touch(r - h) { vec![foot] } else { vec![on(foot, u, k), on(foot, u, -k)] } }
            }
        };
        match (self, o) {
            (Piece::Seg(a, b), Piece::Seg(c, d)) => {
                let (u, v) = (sub(*b, *a), sub(*d, *c));
                let x = cross(u, v);
                if x.abs() <= num!(angle.parallel.solids) * len(u) * len(v) { vec![] } else { vec![on(*a, u, cross(sub(*c, *a), v) / x)] }
            }
            (Piece::Seg(a, b), Piece::Arc { c, r, .. }) | (Piece::Arc { c, r, .. }, Piece::Seg(a, b)) => line_circle(*a, *b, *c, *r),
            (Piece::Arc { c, r, .. }, Piece::Arc { c: e, r: s, .. }) => {
                let v = sub(*e, *c);
                let d = len(v);
                if d <= near || d > r + s + near || d < (r - s).abs() - near {
                    return vec![];
                }
                let u = [v[0] / d, v[1] / d];
                let x = (d * d + r * r - s * s) / (2.0 * d);
                let k = (r * r - x * x).max(0.0).sqrt();
                let m = on(*c, u, x);
                if k <= near || touch((r + s - d).min(d - (r - s).abs())) { vec![m] } else { vec![on(m, [-u[1], u[0]], k), on(m, [u[1], -u[0]], k)] }
            }
        }
    }
}

fn pieces_of(d: &Drawn2) -> Result<Vec<Piece>, Offset2Stop> {
    let (mut p, mut out) = (d.start, vec![]);
    for s in &d.sides {
        let q = match s {
            Side::Line(q) => {
                if len(sub(*q, p)) > num!(length.same_point.model) {
                    out.push(Piece::Seg(p, *q));
                }
                *q
            }
            Side::Arc { to, center, ccw } => {
                let (u, v) = (sub(p, *center), sub(*to, *center));
                let (a, b) = (u[1].atan2(u[0]), v[1].atan2(v[0]));
                let mut turn = if *ccw { b - a } else { a - b }.rem_euclid(TAU);
                if turn * len(u) <= num!(length.same_point.model) {
                    turn = TAU;
                }
                out.push(Piece::Arc { c: *center, r: 0.5 * (len(u) + len(v)), a, turn: if *ccw { turn } else { -turn } });
                *to
            }
            Side::Curve(_) => return stop(Some(p), "a spline, ellipse or parabola has no exact line beside it: draw it with arcs there"),
        };
        if !q.iter().all(|x| x.is_finite()) {
            return stop(None, "a coordinate is not a number");
        }
        p = q;
    }
    if d.closed && len(sub(p, d.start)) > num!(length.same_point.model_find) {
        return stop(Some(p), "the line is said to be closed, but it does not end where it begins");
    }
    Ok(out)
}

// what is laid down beside the elements; the material (what lies nearer to them) is to the left of every piece
fn laid(chain: &[Piece], d: &Drawn2, by: f64, which: Beside, corner: OuterCorner) -> Vec<Piece> {
    let mut out = vec![];
    let sides: &[f64] = match which { Beside::Around => &[1.0, -1.0], Beside::Left => &[1.0], Beside::Right => &[-1.0] };
    let left = |w: P2| [-w[1], w[0]];
    if chain.is_empty() {
        out.push(Piece::Arc { c: d.start, r: by, a: 0.0, turn: TAU });
        return out;
    }
    for &s in sides {
        for p in chain {
            let beside = match p {
                Piece::Seg(a, b) => { let n = left(p.way(0.0)); Some(Piece::Seg(on(*a, n, by * s), on(*b, n, by * s))) }
                Piece::Arc { c, r, a, turn } => { let r = r - by * s * turn.signum(); (r > num!(length.smallest_size.solids)).then_some(Piece::Arc { c: *c, r, a: *a, turn: *turn }) }
            };
            // (going the way it was drawn the material is to the right of the left line)
            out.extend(beside.map(|b| if s > 0.0 { b.back() } else { b }));
        }
        let n = chain.len();
        for i in 0..if d.closed { n } else { n - 1 } {
            let (w, v) = (chain[i].way(1.0), chain[(i + 1) % n].way(0.0));
            let turn = cross(w, v).atan2(dot(w, v));
            // an outer corner of this side: the way turns away from it (straight back: both sides)
            if turn * s >= -num!(angle.full_turn.solids) && turn.abs() < PI - num!(angle.full_turn.solids) || turn.abs() <= num!(angle.full_turn.solids) {
                continue;
            }
            let p = chain[i].at(1.0);
            let (a, b) = (left(w).map(|x| x * s), left(v).map(|x| x * s));
            let whole = if turn.abs() >= PI - num!(angle.full_turn.solids) { PI } else { turn.abs() };
            let reach = 1.0 / (whole / 2.0).cos();
            if corner == OuterCorner::Sharp && whole < PI && reach <= num!(relative.factor_on_tolerance.offset_mitre) {
                let m = { let x = [a[0] + b[0], a[1] + b[1]]; let l = len(x); on(p, [x[0] / l, x[1] / l], by * reach) };
                let (q, r) = (on(p, a, by), on(p, b, by));
                out.extend(if s > 0.0 { [Piece::Seg(r, m), Piece::Seg(m, q)] } else { [Piece::Seg(q, m), Piece::Seg(m, r)] });
            } else {
                // counter-clockwise about the corner
                let from = if s > 0.0 { b } else { a };
                out.push(Piece::Arc { c: p, r: by, a: from[1].atan2(from[0]), turn: whole });
            }
        }
    }
    if which == Beside::Around && !d.closed {
        let n = chain.len() - 1;
        for (p, w) in [(chain[0].at(0.0), chain[0].way(0.0).map(|x| -x)), (chain[n].at(1.0), chain[n].way(1.0))] {
            // half round the end, from its right to its left
            out.push(Piece::Arc { c: p, r: by, a: (-w[0]).atan2(w[1]), turn: PI });
        }
    }
    out
}

/// The offset of drawn lines by `by` (above 0). All lines together: what lies nearer than `by` to any of them is one thing
pub fn offset_lines(lines: &[Drawn2], by: f64, which: Beside, corner: OuterCorner) -> Result<Offset2, Offset2Stop> {
    if !(by.is_finite() && by > num!(length.smallest_size.solids)) {
        return stop(None, "the distance must be above 0");
    }
    let mut source: Vec<Piece> = vec![];
    let mut dots: Vec<P2> = vec![];
    let mut all: Vec<Piece> = vec![];
    for d in lines {
        let chain = pieces_of(d)?;
        if chain.is_empty() {
            dots.push(d.start);
        }
        all.extend(laid(&chain, d, by, which, corner));
        source.extend(chain);
    }
    let near = num!(length.same_point.geom_tol);
    // cut wherever two meet, and where one ends on another
    let boxes: Vec<[f64; 4]> = all.iter().map(Piece::bounds).collect();
    let mut cuts: Vec<Vec<f64>> = vec![vec![0.0, 1.0]; all.len()];
    for i in 0..all.len() {
        for j in i + 1..all.len() {
            if (0..2).any(|k| boxes[i][k] > boxes[j][k + 2] + near || boxes[j][k] > boxes[i][k + 2] + near) {
                continue;
            }
            let ends = [all[i].at(0.0), all[i].at(1.0), all[j].at(0.0), all[j].at(1.0)];
            for p in all[i].meets(&all[j], near).into_iter().chain(ends) {
                if let (Some(t), Some(u)) = (all[i].param(p, near), all[j].param(p, near)) {
                    cuts[i].push(t);
                    cuts[j].push(u);
                }
            }
        }
    }
    let free = |p: P2| by - num!(length.contact.offset) <= source.iter().map(|s| s.off(p)).chain(dots.iter().map(|q| len(sub(p, *q)))).fold(f64::MAX, f64::min);
    let mut kept: Vec<(usize, Piece)> = vec![];
    for (i, mut t) in cuts.into_iter().enumerate() {
        t.sort_by(f64::total_cmp);
        // (what is shorter than the room in which ends are joined would close on itself: it belongs to its neighbour)
        let hair = num!(relative.factor_on_tolerance.offset_ends) * near / all[i].long();
        let mut from = 0.0;
        for u in t.into_iter().filter(|u| *u > 0.0) {
            // (two cuts in one place are one; the last one is the end)
            if u - from <= hair || (u < 1.0 && 1.0 - u <= hair) {
                continue;
            }
            let p = all[i].part(from, u);
            if free(p.at(0.5)) {
                kept.push((i, p));
            }
            from = u;
        }
    }
    // pieces that lie on each other: one of them, or none when the material is on both sides
    let ends = num!(relative.factor_on_tolerance.offset_ends) * near;
    let mut gone = vec![false; kept.len()];
    for i in 0..kept.len() {
        for j in i + 1..kept.len() {
            let (a, b) = (&kept[i].1, &kept[j].1);
            if gone[i] || gone[j] || len(sub(a.at(0.5), b.at(0.5))) > near {
                continue;
            }
            let same = len(sub(a.at(0.0), b.at(0.0))) <= ends && len(sub(a.at(1.0), b.at(1.0))) <= ends;
            let back = len(sub(a.at(0.0), b.at(1.0))) <= ends && len(sub(a.at(1.0), b.at(0.0))) <= ends;
            if back && !same && dot(a.way(0.5), b.way(0.5)) < 0.0 {
                (gone[i], gone[j]) = (true, true);
            } else if same || back {
                gone[j] = true;
            }
        }
    }
    let kept: Vec<(usize, Piece)> = kept.into_iter().zip(gone).filter(|x| !x.1).map(|x| x.0).collect();
    chained(&kept, which, lines.iter().all(|l| l.closed || l.sides.is_empty()))
}

// from piece to piece; where several go on, the one that turns farthest to the left (the outlines touch there and stay apart)
fn chained(kept: &[(usize, Piece)], which: Beside, whole: bool) -> Result<Offset2, Offset2Stop> {
    let near = num!(relative.factor_on_tolerance.offset_ends) * num!(length.same_point.geom_tol);
    let next = |p: &Piece, used: &[bool]| {
        let (e, w) = (p.at(1.0), p.way(1.0));
        (0..kept.len()).filter(|j| !used[*j] && len(sub(kept[*j].1.at(0.0), e)) <= near).max_by(|a, b| {
            let turn = |j: usize| { let v = kept[j].1.way(0.0); let x = cross(w, v).atan2(dot(w, v)); if x > PI - num!(angle.full_turn.boolean) { -PI } else { x } };
            turn(*a).total_cmp(&turn(*b))
        })
    };
    let begins = |i: usize| !(0..kept.len()).any(|j| j != i && len(sub(kept[j].1.at(1.0), kept[i].1.at(0.0))) <= near);
    let mut order: Vec<usize> = (0..kept.len()).filter(|i| begins(*i) && len(sub(kept[*i].1.at(0.0), kept[*i].1.at(1.0))) > near).collect();
    order.extend(0..kept.len());
    let mut used = vec![false; kept.len()];
    let mut out = Offset2::default();
    for s in order {
        if used[s] {
            continue;
        }
        let first = kept[s].1.at(0.0);
        let (mut chain, mut now): (Vec<(usize, Piece)>, usize) = (vec![], s);
        let closed = loop {
            used[now] = true;
            chain.push(kept[now]);
            if len(sub(kept[now].1.at(1.0), first)) <= near {
                break true;
            }
            match next(&kept[now].1, &used) {
                Some(n) => now = n,
                None => break false,
            }
        };
        if !closed && (which == Beside::Around || whole) {
            return stop(Some(kept[now].1.at(1.0)), "the line beside does not close there");
        }
        // pieces of one line or circle that follow each other are one
        let joined = |a: &(usize, Piece), b: &(usize, Piece)| -> Option<Piece> {
            match (&a.1, &b.1) {
                (Piece::Seg(p, q), Piece::Seg(_, r)) if a.0 == b.0 || cross(sub(*q, *p), sub(*r, *p)).abs() <= num!(length.same_point.solids) * len(sub(*r, *p)) => Some(Piece::Seg(*p, *r)),
                (Piece::Arc { c, r, a: x, turn }, Piece::Arc { c: e, r: s, turn: u, .. }) if len(sub(*c, *e)) <= num!(length.same_point.solids) && (r - s).abs() <= num!(length.same_point.solids) && turn * u > 0.0 => Some(Piece::Arc { c: *c, r: *r, a: *x, turn: turn + u }),
                _ => None,
            }
        };
        let mut one: Vec<(usize, Piece)> = vec![];
        for p in chain {
            match one.last_mut().and_then(|l| joined(l, &p).map(|x| (l, x))) {
                Some((l, x)) => l.1 = x,
                None => one.push(p),
            }
        }
        while closed && one.len() > 1 {
            let Some(x) = joined(&one[one.len() - 1], &one[0]) else { break };
            one[0].1 = x;
            one.pop();
        }
        if let (true, [(_, Piece::Arc { c, r, turn, .. })]) = (closed, &one[..]) {
            out.closed.push(Loop2 { outline: Outline::Circle { center: *c, radius: *r }, inner: *turn < 0.0 && which == Beside::Around });
            continue;
        }
        let area: f64 = one.iter().map(|(_, p)| { let (a, b) = (sub(p.at(0.0), first), sub(p.at(1.0), first)); 0.5 * cross(a, b) + if let Piece::Arc { r, turn, .. } = p { 0.5 * r * r * (turn - turn.sin()) } else { 0.0 } }).sum();
        if (closed && area < 0.0) || (which == Beside::Left && !closed) {
            one = one.into_iter().rev().map(|(i, p)| (i, p.back())).collect();
        }
        let start = one[0].1.at(0.0);
        let n = one.len();
        // (every side ends in the very numbers in which the next one begins)
        let sides: Vec<Side> = (0..n).map(|i| {
            let to = if i + 1 < n { one[i + 1].1.at(0.0) } else if closed { start } else { one[i].1.at(1.0) };
            match &one[i].1 {
                Piece::Seg(..) => Side::Line(to),
                Piece::Arc { c, turn, .. } => Side::Arc { to, center: *c, ccw: *turn > 0.0 },
            }
        }).collect();
        match closed {
            true => out.closed.push(Loop2 { outline: Outline::Bent { start, sides }, inner: which == Beside::Around && area < 0.0 }),
            false => out.open.push(Drawn2 { start, sides, closed: false }),
        }
    }
    Ok(out)
}
