//! The middle lines of strokes, found again from their outline: which segments and arcs, drawn with a round pen of one width, give this
//! outline and the holes in it. `None` when no pen does. The drawing they came from is not needed, and an outline that was drawn by hand
//! as a stroke counts as one.
//!
//! Every side of the outline lies beside a middle line at the half width, a round end about its end. So all sides go inwards by the half
//! width; what then lies on one line or circle is joined, also over a gap where another stroke crosses; an end that is no round end goes on
//! to the stroke it runs into. At the end the pen is taken along what was found: it must give the outline that was asked about.
use crate::outline::Outline;
use crate::outline_offset::Piece;
use crate::ridge::{guesses, inwards, sides};
use std::f64::consts::{PI, TAU};

type P2 = [f64; 2];

pub(crate) fn sub(a: P2, b: P2) -> P2 {
    [a[0] - b[0], a[1] - b[1]]
}
pub(crate) fn len(a: P2) -> f64 {
    a[0].hypot(a[1])
}
pub(crate) fn dot(a: P2, b: P2) -> f64 {
    a[0] * b[0] + a[1] * b[1]
}
pub(crate) fn cross(a: P2, b: P2) -> f64 {
    a[0] * b[1] - a[1] * b[0]
}
fn same(a: P2, b: P2) -> bool {
    len(sub(a, b)) <= num!(length.same_point.roof)
}

/// middle lines (arcs turn to the left, no one of them is a whole circle) and dots
#[derive(Clone, Debug, Default)]
pub(crate) struct Net {
    pub lines: Vec<Piece>,
    pub dots: Vec<P2>,
    /// half as wide as the strokes
    pub half: f64,
}

impl Net {
    pub fn off(&self, p: P2) -> f64 {
        self.lines.iter().map(|l| l.off(p)).chain(self.dots.iter().map(|d| len(sub(*d, p)))).fold(f64::MAX, f64::min)
    }
}

// one line or circle, and what of it is a middle line: from, to in mm along it
struct Carrier {
    of: Piece,
    runs: Vec<[f64; 2]>,
}

impl Carrier {
    fn new(p: &Piece) -> Carrier {
        match p {
            Piece::Seg(a, _) => { let w = p.way(0.0); Carrier { of: Piece::Seg(*a, [a[0] + w[0], a[1] + w[1]]), runs: vec![[0.0, p.long()]] } }
            Piece::Arc { c, r, a, turn } => Carrier { of: Piece::Arc { c: *c, r: *r, a: if *turn > 0.0 { *a } else { a + turn }, turn: 1.0 }, runs: vec![[0.0, p.long()]] },
        }
    }
    // how long once round is (a line: never)
    fn round(&self) -> f64 {
        if let Piece::Arc { r, .. } = self.of { TAU * r } else { f64::INFINITY }
    }
    fn per(&self) -> f64 {
        if let Piece::Arc { r, .. } = self.of { r } else { 1.0 }
    }
    fn at(&self, s: f64) -> P2 {
        self.of.at(s / self.per())
    }
    fn place(&self, p: P2) -> f64 {
        match &self.of {
            Piece::Seg(a, _) => dot(sub(p, *a), self.of.way(0.0)),
            Piece::Arc { c, r, a, .. } => { let v = sub(p, *c); (v[1].atan2(v[0]) - a).rem_euclid(TAU) * r }
        }
    }
    fn carries(&self, p: &Piece) -> bool {
        let near = num!(length.lies_on.roof);
        match (&self.of, p) {
            (Piece::Seg(a, _), Piece::Seg(..)) => { let w = self.of.way(0.0); [0.0, 1.0].iter().all(|t| cross(w, sub(p.at(*t), *a)).abs() <= near) }
            (Piece::Arc { c, r, .. }, Piece::Arc { c: e, r: q, .. }) => len(sub(*c, *e)) <= near && (r - q).abs() <= near,
            _ => false,
        }
    }
    fn take(&mut self, p: &Piece) {
        let (a, b) = (self.place(p.at(0.0)), self.place(p.at(1.0)));
        self.runs.push(match p {
            Piece::Seg(..) => [a.min(b), a.max(b)],
            Piece::Arc { turn, .. } => { let from = if *turn > 0.0 { a } else { b }; [from, from + p.long()] }
        });
    }
    // runs that touch are one; on a circle also over its beginning
    fn melt(&mut self) {
        let (near, round) = (num!(length.same_point.roof), self.round());
        let mut done = false;
        while !done {
            done = true;
            'all: for i in 0..self.runs.len() {
                for j in 0..self.runs.len() {
                    if i == j { continue }
                    let (a, b) = (self.runs[i], self.runs[j]);
                    for by in if round.is_finite() { vec![0.0, round, -round] } else { vec![0.0] } {
                        if b[0] + by >= a[0] - near && b[0] + by <= a[1] + near {
                            self.runs[i][1] = a[1].max(b[1] + by);
                            self.runs.remove(j);
                            done = false;
                            break 'all;
                        }
                    }
                }
            }
        }
        for r in &mut self.runs {
            if r[1] - r[0] >= round - near { r[1] = r[0] + round }
        }
    }
    fn holds(&self, s: f64) -> bool {
        let near = num!(length.same_point.roof);
        self.runs.iter().any(|r| [0.0, self.round(), -self.round()].iter().any(|by| by.is_finite() && s + by >= r[0] - near && s + by <= r[1] + near))
    }
}

/// the strokes whose outline this is
pub(crate) fn strokes_of(outer: &Outline, holes: &[Outline]) -> Option<Net> {
    let mut loops = vec![sides(outer, false)?];
    for h in holes {
        loops.push(sides(h, true)?);
    }
    // half as wide: the radius of a round end, or half of what lies between two walls that face each other; the smallest first
    let tries = guesses(&loops, f64::MAX);
    let walls: Vec<Piece> = loops.into_iter().flatten().collect();
    tries.into_iter().find_map(|half| found(&walls, half))
}

fn found(walls: &[Piece], half: f64) -> Option<Net> {
    let near = num!(length.same_point.roof);
    let border = |p: P2| walls.iter().map(|w| w.off(p)).fold(f64::MAX, f64::min);
    // does the pen stay within the outline from s to t
    let steps: i32 = int!(samples.along.roof_path);
    let within = |c: &Carrier, s: f64, t: f64| (0..=2 * steps).all(|i| border(c.at(s + (t - s) * f64::from(i) / (2.0 * num!(samples.along.roof_path)))) >= half - num!(length.lies_on.roof));
    let (mut all, mut ends): (Vec<Carrier>, Vec<P2>) = (vec![], vec![]);
    for w in walls {
        if let Piece::Arc { c, r, turn, .. } = w {
            if *turn > 0.0 && (r - half).abs() <= near {
                if !ends.iter().any(|e| same(*e, *c)) { ends.push(*c) }
                continue;
            }
        }
        let m = inwards(w, half)?;
        if m.long() <= near { continue }
        match all.iter_mut().find(|c| c.carries(&m)) {
            Some(c) => c.take(&m),
            None => all.push(Carrier::new(&m)),
        }
    }
    for c in &mut all {
        c.melt();
        // over the gap where another stroke crosses
        let mut i = 0;
        while c.runs.len() > 1 && i < c.runs.len() {
            let round = c.round();
            let from = c.runs[i][1];
            let next = c.runs.iter().enumerate().filter(|(j, _)| *j != i).flat_map(|(_, r)| [r[0], r[0] + round]).filter(|s| s.is_finite() && *s > from).fold(f64::MAX, f64::min);
            if next < f64::MAX && within(c, from, next) {
                c.runs.push([from, next]);
                c.melt();
                i = 0;
            } else {
                i += 1;
            }
        }
    }
    // an end that is no round end goes on to the next stroke
    let mut longer: Vec<(usize, [f64; 2])> = vec![];
    for (i, c) in all.iter().enumerate() {
        for r in &c.runs {
            if r[1] - r[0] >= c.round() - near { continue }
            for (s, way) in [(r[0], -1.0), (r[1], 1.0)] {
                let p = c.at(s);
                if ends.iter().any(|e| same(*e, p)) || all.iter().enumerate().any(|(j, o)| j != i && carrier_off(o, p) <= near && o.holds(o.place(p))) {
                    continue;
                }
                let ahead = |q: P2| { let d = (c.place(q) - s) * way; if c.round().is_finite() { d.rem_euclid(c.round()) } else { d } };
                // (another stroke that itself has to go on to that place)
                let there = |o: &Carrier, q: P2| { let t = o.place(q); o.runs.iter().any(|r| [r[0], r[1]].iter().any(|e| (e - t).abs() <= num!(relative.factor_on_tolerance.offset_mitre) * half && within(o, *e, t))) };
                let mut hits: Vec<f64> = ends.iter().filter(|e| carrier_off(c, **e) <= near).map(|e| ahead(*e)).collect();
                let mut later: Vec<f64> = vec![];
                for (j, o) in all.iter().enumerate() {
                    if j != i {
                        for q in c.of.meets(&o.of, near) {
                            if o.holds(o.place(q)) { hits.push(ahead(q)) } else if there(o, q) { later.push(ahead(q)) }
                        }
                    }
                }
                let first = |l: Vec<f64>| l.into_iter().filter(|d| *d > 0.0 && within(c, s, s + way * d)).fold(f64::MAX, f64::min);
                // (a stroke that is there comes before one that would have to go on)
                let far = match first(hits) { f64::MAX => first(later), d => d };
                if far == f64::MAX { return None }
                longer.push((i, if way > 0.0 { [s, s + far] } else { [s - far, s] }));
            }
        }
    }
    for (i, r) in longer {
        all[i].runs.push(r);
    }
    let mut net = Net { half, ..Net::default() };
    for c in &mut all {
        c.melt();
    }
    for (i, c) in all.iter().enumerate() {
        let others: Vec<Piece> = all.iter().enumerate().filter(|(j, _)| *j != i).flat_map(|(_, o)| o.runs.iter().map(|r| match o.of {
            Piece::Seg(..) => Piece::Seg(o.at(r[0]), o.at(r[1])),
            Piece::Arc { c, r: q, a, .. } => Piece::Arc { c, r: q, a: a + r[0] / q, turn: (r[1] - r[0]) / q },
        })).chain(ends.iter().map(|e| Piece::Arc { c: *e, r: near, a: 0.0, turn: TAU })).collect();
        for r in &c.runs {
            match c.of {
                Piece::Seg(..) => net.lines.push(Piece::Seg(c.at(r[0]), c.at(r[1]))),
                Piece::Arc { c: m, r: q, a, .. } => {
                    let (from, turn) = (a + r[0] / q, (r[1] - r[0]) / q);
                    let n = if turn >= TAU - near { 2 } else { 1 };
                    // (a ring is cut in two where no other stroke is near)
                    let round = |from: f64| { let p = |t: f64| [m[0] + q * t.cos(), m[1] + q * t.sin()]; others.iter().map(|o| o.off(p(from)).min(o.off(p(from + PI)))).fold(f64::MAX, f64::min) };
                    let from = if n == 1 { from } else { (0..steps).map(|k| from + PI * f64::from(k) / num!(samples.along.roof_path)).max_by(|x, y| round(*x).total_cmp(&round(*y)))? };
                    net.lines.extend((0..n).map(|k| Piece::Arc { c: m, r: q, a: from + turn / f64::from(n) * f64::from(k), turn: turn / f64::from(n) }));
                }
            }
        }
    }
    net.dots = ends.iter().copied().filter(|e| !net.lines.iter().any(|l| l.off(*e) <= near)).collect();
    // the pen along them stays within the outline, and every place of the outline is at its rim
    let good = net.lines.iter().all(|l| (0..=2 * steps).all(|i| border(l.at(f64::from(i) / (2.0 * num!(samples.along.roof_path)))) >= half - 2.0 * near))
        && walls.iter().all(|w| (0..=2 * steps).all(|i| (net.off(w.at(f64::from(i) / (2.0 * num!(samples.along.roof_path)))) - half).abs() <= num!(relative.factor_on_tolerance.offset_ends) * near));
    (good && !(net.lines.is_empty() && net.dots.is_empty())).then_some(net)
}

fn carrier_off(c: &Carrier, p: P2) -> f64 {
    match &c.of {
        Piece::Seg(a, _) => cross(c.of.way(0.0), sub(p, *a)).abs(),
        Piece::Arc { c: m, r, .. } => (len(sub(p, *m)) - r).abs(),
    }
}

/// a wall beside a middle line or round the end of one
#[derive(Clone, Copy, Debug)]
pub(crate) enum Wall {
    /// number of the line, and 1: to the left of a segment, outside of an arc; -1 the other side
    Side(usize, f64),
    /// about a point: from this angle, so far
    Cap(P2, f64, f64),
}

impl Net {
    pub fn walls(&self) -> Vec<Wall> {
        let mut out = vec![];
        let mut ends: Vec<P2> = vec![];
        for (i, l) in self.lines.iter().enumerate() {
            out.extend([Wall::Side(i, 1.0), Wall::Side(i, -1.0)]);
            for t in [0.0, 1.0] {
                let p = l.at(t);
                if !ends.iter().any(|e| same(*e, p)) { ends.push(p) }
            }
        }
        // round an end only where nothing of its lines is nearer: beyond all of them
        for e in ends {
            let (mut arc, mut whole): (Option<(f64, f64)>, bool) = (Some((0.0, TAU)), true);
            for l in &self.lines {
                if l.off(e) > num!(length.same_point.roof) { continue }
                let away: Vec<P2> = [0.0, 1.0].iter().filter(|t| same(l.at(**t), e)).map(|t| { let w = l.way(*t); if *t == 0.0 { [-w[0], -w[1]] } else { w } }).collect();
                if away.is_empty() { arc = None }
                for w in away {
                    // the half circle about this way, and what it has in common with the arc so far
                    let from = (-w[0]).atan2(w[1]);
                    arc = arc.and_then(|(a, turn)| if whole { Some((from, PI)) } else {
                        let d = (from - a + PI).rem_euclid(TAU) - PI;
                        let (lo, hi) = (d.max(0.0), (d + PI).min(turn));
                        (hi - lo > num!(length.same_point.geom_tol)).then_some((a + lo, hi - lo))
                    });
                    whole = false;
                }
            }
            out.extend(arc.map(|(a, turn)| Wall::Cap(e, a, turn)));
        }
        // (alone it would be a whole circle: two halves)
        out.extend(self.dots.iter().flat_map(|d| [Wall::Cap(*d, 0.0, PI), Wall::Cap(*d, PI, PI)]));
        out
    }
    /// the wall where the strokes are still this wide on either side, the material to its left
    pub fn wall(&self, w: &Wall, rho: f64) -> Option<Piece> {
        match w {
            Wall::Cap(c, a, turn) => Some(Piece::Arc { c: *c, r: rho, a: *a, turn: *turn }),
            Wall::Side(i, s) => match &self.lines[*i] {
                l @ Piece::Seg(a, b) => {
                    let v = l.way(0.0);
                    let n = [-v[1] * rho * s, v[0] * rho * s];
                    let (a, b) = ([a[0] + n[0], a[1] + n[1]], [b[0] + n[0], b[1] + n[1]]);
                    Some(if *s > 0.0 { Piece::Seg(b, a) } else { Piece::Seg(a, b) })
                }
                Piece::Arc { c, r, a, turn } => {
                    let q = r + s * rho;
                    if q <= num!(length.smallest_size.geom_tol) { return None }
                    let p = Piece::Arc { c: *c, r: q, a: *a, turn: *turn };
                    Some(if *s > 0.0 { p } else { p.back() })
                }
            },
        }
    }
    /// how far a place lies from what the wall belongs to, and the way in which that grows
    pub fn far(&self, w: &Wall, p: P2) -> Option<(f64, P2)> {
        let from = |c: P2| { let v = sub(p, c); let l = len(v); (l > num!(guard.direction.boolean)).then_some((l, [v[0] / l, v[1] / l])) };
        match w {
            Wall::Cap(c, ..) => from(*c),
            Wall::Side(i, s) => match &self.lines[*i] {
                l @ Piece::Seg(a, _) => { let v = l.way(0.0); let n = [-v[1] * s, v[0] * s]; Some((dot(n, sub(p, *a)), n)) }
                Piece::Arc { c, r, .. } => from(*c).map(|(l, g)| ((l - r) * s, [g[0] * s, g[1] * s])),
            },
        }
    }
}
