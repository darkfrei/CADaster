//! The outline of strokes pulled with a draft all round, whatever its walls do on the way: over the middle lines of the strokes the body is
//! highest, and at every height its section is the same strokes drawn with a thinner pen. A letter needs this: where the bowl of an n
//! leaves the stem, a piece of the wall of the stem comes out only higher up, that no side of the outline tells of (so `leaning` refuses).
//!
//! Method: the middle lines are found (stroke_net.rs). The section is laid at many heights; between two heights where it consists of the
//! same corners in the same walls each corner runs along the curve in which its two walls cross. Where the corners differ the change is
//! closed in by halves; the corners that end and begin there meet in one vertex, which is then settled from the walls themselves.
use crate::boolean_any_trim::with_ends;
use crate::boolean_proof::proved_whole;
use crate::model::*;
use crate::outline::Outline;
use crate::outline_offset::Piece;
use crate::ridge::{sides, Ridged};
use crate::stroke_net::{cross, dot, len, strokes_of, sub, Net, Wall};
use std::f64::consts::{FRAC_PI_4, PI, TAU};
use crate::space::lift as up;
use crate::space;

type P2 = [f64; 2];

/// an edge as the face of a wall walks along it: the way it takes at its beginning and at its end, seen from above
#[derive(Clone, Copy)]
struct Step {
    e: EdgeId,
    back: bool,
    out: P2,
    on: P2,
}

impl Step {
    fn of(e: EdgeId, back: bool, out: P2, on: P2) -> Step {
        if back { Step { e, back, out: [-on[0], -on[1]], on: [-out[0], -out[1]] } } else { Step { e, back, out, on } }
    }
}

/// a closed line of a section: walls and their pieces, the material to the left
type Ring = Vec<(usize, Piece)>;

// the strokes as wide as 2 rho, as the walls that bound them
fn section(net: &Net, walls: &[Wall], rho: f64) -> Option<Vec<Ring>> {
    let near = num!(length.same_point.geom_tol);
    let all: Vec<(usize, Piece)> = walls.iter().enumerate().filter_map(|(i, w)| net.wall(w, rho).map(|p| (i, p))).collect();
    let boxes: Vec<[f64; 4]> = all.iter().map(|p| p.1.bounds()).collect();
    let mut cuts: Vec<Vec<f64>> = vec![vec![0.0, 1.0]; all.len()];
    for i in 0..all.len() {
        for j in i + 1..all.len() {
            if (0..2).any(|k| boxes[i][k] > boxes[j][k + 2] + near || boxes[j][k] > boxes[i][k + 2] + near) {
                continue;
            }
            let (p, q) = (&all[i].1, &all[j].1);
            for x in p.meets(q, near).into_iter().chain([p.at(0.0), p.at(1.0), q.at(0.0), q.at(1.0)]) {
                if let (Some(t), Some(u)) = (p.param(x, near), q.param(x, near)) {
                    cuts[i].push(t);
                    cuts[j].push(u);
                }
            }
        }
    }
    let mut kept: Vec<(usize, Piece)> = vec![];
    for ((id, p), mut t) in all.iter().zip(cuts) {
        t.sort_by(f64::total_cmp);
        let hair = num!(relative.factor_on_tolerance.offset_ends) * near / p.long();
        let mut from = 0.0;
        for u in t.into_iter().filter(|u| *u > 0.0) {
            if u - from <= hair || (u < 1.0 && 1.0 - u <= hair) {
                continue;
            }
            let q = p.part(from, u);
            from = u;
            // nothing drawn is nearer than the pen reaches; and no other wall lies on this one
            let m = q.at(0.5);
            if net.off(m) >= rho - num!(length.contact.offset) && !kept.iter().any(|k| len(sub(k.1.at(0.5), m)) <= near && dot(k.1.way(0.5), q.way(0.5)) > 0.0) {
                kept.push((*id, q));
            }
        }
    }
    let near = num!(relative.factor_on_tolerance.offset_ends) * near;
    let mut used = vec![false; kept.len()];
    let mut out = vec![];
    for s in 0..kept.len() {
        if used[s] {
            continue;
        }
        let (mut ring, mut now): (Ring, usize) = (vec![], s);
        loop {
            used[now] = true;
            match ring.last_mut() {
                Some((w, p)) if *w == kept[now].0 => *p = joined(p, &kept[now].1),
                _ => ring.push(kept[now]),
            }
            let (e, w) = (kept[now].1.at(1.0), kept[now].1.way(1.0));
            if len(sub(e, kept[s].1.at(0.0))) <= near {
                break;
            }
            let turn = |j: usize| { let v = kept[j].1.way(0.0); cross(w, v).atan2(dot(w, v)) };
            let next = (0..kept.len()).filter(|j| !used[*j] && len(sub(kept[*j].1.at(0.0), e)) <= near).max_by(|a, b| turn(*a).total_cmp(&turn(*b)));
            now = next?;
        }
        if ring.len() > 1 && ring[0].0 == ring[ring.len() - 1].0 {
            let (_, last) = ring.pop()?;
            ring[0].1 = joined(&last, &ring[0].1);
        }
        out.push(ring);
    }
    (!out.is_empty() && out.iter().all(|r| r.len() > 1)).then_some(out)
}

fn joined(a: &Piece, b: &Piece) -> Piece {
    match (a, b) {
        (Piece::Seg(p, _), Piece::Seg(_, q)) => Piece::Seg(*p, *q),
        (Piece::Arc { c, r, a, turn }, Piece::Arc { turn: t, .. }) => Piece::Arc { c: *c, r: *r, a: *a, turn: turn + t },
        _ => *a,
    }
}

/// a corner of a section: where the wall `a` ends and `b` begins
#[derive(Clone, Copy, Debug)]
struct Corner {
    a: usize,
    b: usize,
    p: P2,
}

fn corners(s: &[Ring]) -> Vec<Corner> {
    s.iter().flat_map(|r| (0..r.len()).map(|i| { let j = (i + 1) % r.len(); Corner { a: r[i].0, b: r[j].0, p: r[i].1.at(1.0) } })).collect()
}
fn key(c: &[Corner]) -> Vec<(usize, usize)> {
    let mut k: Vec<(usize, usize)> = c.iter().map(|c| (c.a, c.b)).collect();
    k.sort_unstable();
    k
}

// the walls run on into each other: the foot of the place where they do
fn smooth(net: &Net, walls: &[Wall], c: &Corner) -> Option<(P2, P2)> {
    let ((d, n), (_, m)) = (net.far(&walls[c.a], c.p)?, net.far(&walls[c.b], c.p)?);
    (cross(n, m).abs() <= num!(angle.parallel.roof) && dot(n, m) > 0.0).then(|| ([c.p[0] - n[0] * d, c.p[1] - n[1] * d], [-n[1], n[0]]))
}

struct Track {
    a: usize,
    b: usize,
    /// places on the way, from below: the half width there
    way: Vec<(P2, f64)>,
    foot: Option<(P2, P2)>,
    from: usize,
    to: usize,
}

struct Roof<'a> {
    net: &'a Net,
    walls: Vec<Wall>,
    tracks: Vec<Track>,
    /// place and half width
    nodes: Vec<(P2, f64)>,
}

impl Roof<'_> {
    // the place where these corners meet: as far from each of their walls as the pen is wide there. `rho`: given, else found
    fn settled(&self, of: &[(usize, usize, Option<(P2, P2)>)], p: P2, rho: f64, fixed: bool) -> Option<(P2, f64)> {
        let mut ids: Vec<usize> = of.iter().flat_map(|c| [c.0, c.1]).collect();
        ids.sort_unstable();
        ids.dedup();
        // the bottom of a round hole that closes: its middle
        let inner = |i: &usize| match self.walls[*i] { Wall::Side(k, s) if s < 0.0 => if let Piece::Arc { c, r, .. } = self.net.lines[k] { Some((c, r)) } else { None }, _ => None };
        if let Some((c, r)) = ids.first().and_then(inner).filter(|_| !fixed) {
            if (r - rho).abs() <= num!(march.reach.roof) * r && ids.iter().all(|i| inner(i).is_some_and(|(d, q)| len(sub(c, d)) <= num!(length.same_point.roof) && (q - r).abs() <= num!(length.same_point.roof))) {
                return Some((c, r));
            }
        }
        let (mut p, mut rho, start) = (p, rho, p);
        for _ in 0..int!(steps.newton.roof) {
            // least squares of: far(wall) = rho, and on the line in which two walls run on
            let (mut m, mut v) = ([[0.0; 3]; 3], [0.0; 3]);
            let mut row = |g: [f64; 3], f: f64| for i in 0..3 { for j in 0..3 { m[i][j] += g[i] * g[j] } v[i] -= g[i] * f };
            for i in &ids {
                let (d, n) = self.net.far(&self.walls[*i], p)?;
                row([n[0], n[1], if fixed { 0.0 } else { -1.0 }], d - rho);
            }
            for c in of {
                if let Some((q, t)) = c.2 { row([t[0], t[1], 0.0], dot(t, sub(p, q))) }
            }
            if fixed { m[2] = [0.0, 0.0, 1.0]; v[2] = 0.0 }
            let x = solved(m, v)?;
            p = [p[0] + x[0], p[1] + x[1]];
            rho += x[2];
            if x.iter().all(|x| x.abs() <= num!(iterate.residual.roof)) {
                return (len(sub(p, start)) <= num!(march.reach.roof) * self.net.half.max(1.0)).then_some((p, rho));
            }
        }
        None
    }

    // `tracks` that are open go on through sections with the same corners
    fn follow(&mut self, open: &mut [usize], c: &[Corner], rho: f64) -> Option<()> {
        let mut left: Vec<&Corner> = c.iter().collect();
        for t in open.iter() {
            let (a, b, last) = { let t = &self.tracks[*t]; (t.a, t.b, t.way[t.way.len() - 1].0) };
            let k = (0..left.len()).filter(|k| (left[*k].a, left[*k].b) == (a, b)).min_by(|x, y| len(sub(left[*x].p, last)).total_cmp(&len(sub(left[*y].p, last))))?;
            let c = left.swap_remove(k);
            let foot = smooth(self.net, &self.walls, c);
            let p = self.settled(&[(a, b, foot)], c.p, rho, true)?.0;
            let t = &mut self.tracks[*t];
            t.foot = t.foot.or(foot);
            t.way.push((p, rho));
        }
        left.is_empty().then_some(())
    }

    // the node in this place, of those from `first` on, or a new one
    fn node(&mut self, p: (P2, f64), first: usize) -> usize {
        (first..self.nodes.len()).find(|n| len(sub(self.nodes[*n].0, p.0)) <= num!(length.same_point.roof)).unwrap_or_else(|| { self.nodes.push(p); self.nodes.len() - 1 })
    }

    fn begin(&mut self, c: &Corner, node: usize) -> usize {
        let foot = smooth(self.net, &self.walls, c);
        self.tracks.push(Track { a: c.a, b: c.b, way: vec![self.nodes[node]], foot, from: node, to: usize::MAX });
        self.tracks.len() - 1
    }
}

fn solved(mut m: [[f64; 3]; 3], mut v: [f64; 3]) -> Option<[f64; 3]> {
    for i in 0..3 {
        let k = (i..3).max_by(|a, b| m[*a][i].abs().total_cmp(&m[*b][i].abs()))?;
        if m[k][i].abs() <= num!(length.same_point.roof) { return None }
        m.swap(i, k);
        v.swap(i, k);
        for j in 0..3 {
            if j != i {
                let f = m[j][i] / m[i][i];
                for c in i..3 { m[j][c] -= f * m[i][c] }
                v[j] -= f * v[i];
            }
        }
    }
    Some([v[0] / m[0][0], v[1] / m[1][1], v[2] / m[2][2]])
}

// half widths just before and after every change of the section, from below
fn events(net: &Net, walls: &[Wall], from: f64, to: f64) -> Option<Vec<(f64, f64)>> {
    let look = |rho: f64| section(net, walls, rho).map(|s| key(&corners(&s)));
    let mut out = vec![];
    let n = int!(samples.along.roof, i32);
    let mut lo = (from, look(from)?);
    for i in 1..=n {
        let rho = from + (to - from) * f64::from(i) / f64::from(n);
        let hi = (rho, look(rho).or_else(|| look(rho * (1.0 + num!(march.step.roof_event))))?);
        within(&look, &lo, &hi, 0, &mut out)?;
        lo = hi;
    }
    Some(out)
}

type Seen = (f64, Vec<(usize, usize)>);
fn within(look: &dyn Fn(f64) -> Option<Vec<(usize, usize)>>, lo: &Seen, hi: &Seen, deep: usize, out: &mut Vec<(f64, f64)>) -> Option<()> {
    if lo.1 == hi.1 {
        return Some(());
    }
    if lo.0 - hi.0 <= num!(march.step.roof_event) || deep > int!(steps.bisection.roof, usize) {
        out.push((lo.0, hi.0));
        return Some(());
    }
    // (at the very place of a change a section may not close: beside it)
    let w = lo.0 - hi.0;
    let mid = [(1, 2), (4, 9), (5, 9)].iter().find_map(|(m, n)| { let rho = hi.0 + w * f64::from(*m) / f64::from(*n); look(rho).map(|k| (rho, k)) });
    let Some(mid) = mid else {
        out.push((lo.0, hi.0));
        return (w <= num!(length.same_point.roof)).then_some(());
    };
    within(look, lo, &mid, deep + 1, out)?;
    within(look, &mid, hi, deep + 1, out)
}

/// The body over the outline of strokes (one width, round ends) and the holes in it, all walls leaning inwards by the same draft (degrees):
/// as high as asked, or up to the ridge over the middle lines when that is lower. None: the outline is not that of strokes, or a body
/// could not be made and proved
pub fn to_roof(outer: &Outline, holes: &[Outline], height: f64, degrees: f64) -> Option<Ridged> {
    if !(height > 0.0 && height.is_finite() && degrees > num!(angle.full_turn.boolean) && degrees < num!(angle.limit.lean_leaning)) {
        return None;
    }
    let net = strokes_of(outer, holes)?;
    let k = degrees.to_radians().tan();
    let end = net.half * num!(march.step.roof_end);
    // (a flat top as narrow as that is the ridge itself)
    let closes = net.half - height * k <= num!(length.same_point.roof);
    let top = net.half - height * k;
    if !closes && top <= end {
        return None;
    }
    let walls = net.walls();
    let last = if closes { end } else { top };
    let mut changes = events(&net, &walls, net.half, last)?;
    // a change right at the floor or at the top is none: the walls that begin or end there have no length at that height
    let near = num!(length.same_point.roof);
    let at_floor = changes.iter().take_while(|c| net.half - c.1 <= near).last().map_or(net.half, |c| c.1);
    let at_top = if closes { last } else { changes.iter().rev().take_while(|c| c.0 - last <= near).last().map_or(last, |c| c.0) };
    changes.retain(|c| c.0 <= at_floor && c.1 >= at_top);
    let mut r = Roof { net: &net, walls, tracks: vec![], nodes: vec![] };
    let floor = section(&net, &r.walls, at_floor)?;
    // (a wide plate whose small round corners were taken for the ends of strokes: the strokes are its rim alone)
    let ring = |o: &Outline, hole: bool| sides(o, hole).map(|l| area(&l.into_iter().map(|p| (0, p)).collect()));
    let whole = holes.iter().try_fold(ring(outer, false)?, |sum, h| ring(h, true).map(|a| sum + a))?;
    if (floor.iter().map(area).sum::<f64>() - whole).abs() > num!(relative.result_check.lean_grow) * (1.0 + whole) {
        return None;
    }
    let (mut open, mut feet) = (vec![], vec![]);
    for ring in &floor {
        let mut l = vec![];
        for c in corners(std::slice::from_ref(ring)) {
            let foot = smooth(&net, &r.walls, &c);
            let p = r.settled(&[(c.a, c.b, foot)], c.p, net.half, true)?;
            let n = r.node(p, 0);
            l.push(n);
            open.push(r.begin(&c, n));
        }
        feet.push(l);
    }
    let (mut now, steps): (f64, i32) = (net.half, int!(samples.along.roof_path));
    for change in changes.iter().map(|c| Some(*c)).chain([None]) {
        let to = change.map_or(last, |c| c.0);
        for i in 1..=steps {
            let rho = now + (to - now) * f64::from(i) / num!(samples.along.roof_path);
            if now - to > num!(march.step.roof_event) {
                r.follow(&mut open, &corners(&section(&net, &r.walls, rho)?), rho)?;
            }
        }
        let Some((before, after)) = change else { break };
        now = after;
        r.changed(&mut open, before, after)?;
    }
    let head = section(&net, &r.walls, at_top)?;
    let body = if closes { r.ridge(&open, (&floor, &feet), &head, k)? } else { r.flat(&open, (&floor, &feet), &head, last, k)? };
    let v = proved_whole(&body);
    (v.ok()? > 0.0).then(|| Ridged { body, height: if closes { net.half / k } else { height } })
}

impl Roof<'_> {
    // over a change: the corners that are the same go on, the others end or begin in a vertex
    fn changed(&mut self, open: &mut Vec<usize>, before: f64, after: f64) -> Option<()> {
        let reach = num!(march.reach.roof) * self.net.half;
        let c = corners(&section(self.net, &self.walls, after)?);
        let was = corners(&section(self.net, &self.walls, before)?);
        // (where the open ones are now)
        let mut old: Vec<(usize, Corner)> = vec![];
        let mut left = was;
        for t in open.iter() {
            let (a, b, last) = { let t = &self.tracks[*t]; (t.a, t.b, t.way[t.way.len() - 1].0) };
            let k = (0..left.len()).filter(|k| (left[*k].a, left[*k].b) == (a, b)).min_by(|x, y| len(sub(left[*x].p, last)).total_cmp(&len(sub(left[*y].p, last))))?;
            old.push((*t, left.swap_remove(k)));
        }
        let mut new = c;
        let mut on = vec![];
        old.retain(|(t, o)| match (0..new.len()).filter(|k| (new[*k].a, new[*k].b) == (o.a, o.b) && len(sub(new[*k].p, o.p)) <= reach).min_by(|x, y| len(sub(new[*x].p, o.p)).total_cmp(&len(sub(new[*y].p, o.p)))) {
            Some(k) => { new.swap_remove(k); on.push(*t); false }
            None => true,
        });
        while let Some(p) = old.first().map(|x| x.1.p).or(new.first().map(|c| c.p)) {
            // all that lies together, from place to place
            let (mut ends, mut begins): (Vec<(usize, Corner)>, Vec<Corner>) = (vec![], vec![]);
            let mut at = vec![p];
            loop {
                let n = at.len();
                let by = |q: P2, at: &[P2]| at.iter().any(|a| len(sub(*a, q)) <= reach);
                old.retain(|x| if by(x.1.p, &at) { ends.push(*x); false } else { true });
                new.retain(|x| if by(x.p, &at) { begins.push(*x); false } else { true });
                at = ends.iter().map(|x| x.1.p).chain(begins.iter().map(|x| x.p)).collect();
                if at.len() == n || at.is_empty() { break }
            }
            let of: Vec<(usize, usize, Option<(P2, P2)>)> = ends.iter().map(|x| (x.1.a, x.1.b, self.tracks[x.0].foot)).chain(begins.iter().map(|c| (c.a, c.b, smooth(self.net, &self.walls, c)))).collect();
            let mid = |k: usize| at.iter().map(|p| p[k]).sum::<f64>() / at.len() as f64;
            let node = self.settled(&of, [mid(0), mid(1)], 0.5 * (before + after), false)?;
            if (node.1 - 0.5 * (before + after)).abs() > reach { return None }
            self.nodes.push(node);
            let n = self.nodes.len() - 1;
            for (t, _) in &ends {
                self.tracks[*t].way.push(node);
                self.tracks[*t].to = n;
            }
            for c in &begins {
                on.push(self.begin(c, n));
            }
        }
        *open = on;
        Some(())
    }

    // the edge along which two walls cross
    fn edge(&self, t: &Track, k: f64) -> Option<Edge> {
        let line = Edge::Line { from: VertexId(0), to: VertexId(0) };
        // a wall: a plane, or a cone with its middle, its radius where the strokes are 0 wide, and 1 when it shrinks upwards, else -1
        let cone = |w: &Wall| match w { Wall::Cap(c, ..) => Some((*c, 0.0, 1.0)), Wall::Side(i, s) => if let Piece::Arc { c, r, .. } = self.net.lines[*i] { Some((c, r, *s)) } else { None } };
        let (p, q) = (self.walls[t.a], self.walls[t.b]);
        let whole = self.net.half;
        let z = |rho: f64| (whole - rho) / k;
        let at: Vec<Vec3> = t.way.iter().map(|w| up(w.0, z(w.1))).collect();
        let ends = [at[0], at[at.len() - 1]];
        let long = ends[1][2] - ends[0][2];
        let between: Vec<Vec3> = at[1..at.len() - 1].iter().copied().filter(|p| p[2] - ends[0][2] > num!(length.same_point.roof) && ends[1][2] - p[2] > num!(length.same_point.roof)).collect();
        if t.foot.is_some() || (cone(&p).is_none() && cone(&q).is_none()) || between.is_empty() {
            return Some(line);
        }
        if between.iter().all(|x| (0..3).all(|i| (ends[0][i] + (ends[1][i] - ends[0][i]) * (x[2] - ends[0][2]) / long - x[i]).abs() <= num!(length.lies_on.boolean))) {
            return Some(line);
        }
        let (c, r, s) = cone(&p).or_else(|| cone(&q))?;
        // (the radius at z is r + s rho: at z = 0 r + s half)
        let (o, n) = match (if cone(&p).is_none() { Some(&p) } else if cone(&q).is_none() { Some(&q) } else { None }, cone(&q)) {
            (Some(w), _) => { let (_, n) = self.net.far(w, ends[0].first_chunk().copied()?)?; let l = (1.0 + k * k).sqrt(); (ends[0], [n[0] / l, n[1] / l, k / l]) }
            (None, Some((e, t, u))) => {
                let (r0, t0) = (r + s * whole, t + u * whole);
                let n = [2.0 * (e[0] - c[0]), 2.0 * (e[1] - c[1]), 2.0 * k * (r0 * s - t0 * u)];
                let l = space::len(n);
                if l <= num!(length.zero_edge.boolean) { return None }
                (ends[0], n.map(|v| v / l))
            }
            _ => return None,
        };
        crate::lean::conic(o, n, up(c, s * (r + s * whole) / k), [0.0, 0.0, -s], (k, 0.0), ends, &between)
    }

    // the edges of a ring at one height: which wall each belongs to (`at`: the nodes in which its pieces end)
    fn rims(&self, b: &mut Body, r: &Ring, at: &[usize], v: &[VertexId], rho: f64, z: f64) -> Vec<(usize, Step)> {
        let m = r.len();
        let mut out = vec![];
        for i in 0..m {
            let (from, to) = (at[(i + m - 1) % m], at[i]);
            if from == to { continue }
            let mut p = r[i].1;
            if let (Piece::Arc { r, .. }, Some(Piece::Arc { r: q, .. })) = (&mut p, self.net.wall(&self.walls[r[i].0], rho)) { *r = q }
            let e = b.push_edge(rim(&p, v[from], v[to], z));
            out.push((r[i].0, Step::of(e, false, p.way(0.0), p.way(1.0))));
        }
        out
    }

    // vertices, the edges that go up and the floor; and for every wall the edges round it, as they are walked
    fn begun(&mut self, (floor, feet): (&[Ring], &[Vec<usize>]), k: f64) -> Option<(Body, Vec<VertexId>, Vec<Vec<Step>>)> {
        let mut b = Body::empty();
        let whole = self.net.half;
        let v: Vec<VertexId> = self.nodes.iter().map(|n| b.push_vertex(up(n.0, (whole - n.1) / k))).collect();
        let mut round: Vec<Vec<Step>> = vec![vec![]; self.walls.len()];
        for t in &self.tracks {
            let e = b.push_edge(with_ends(self.edge(t, k)?, v[t.from], v[t.to]));
            let n = t.way.len();
            let (out, on) = (sub(t.way[1].0, t.way[0].0), sub(t.way[n - 1].0, t.way[n - 2].0));
            round[t.a].push(Step::of(e, false, out, on));
            round[t.b].push(Step::of(e, true, out, on));
        }
        let mut loops: Vec<(f64, Loop)> = vec![];
        for (r, l) in floor.iter().zip(feet) {
            let foot = self.rims(&mut b, r, l, &v, whole, 0.0);
            for (w, s) in &foot {
                round[*w].push(*s);
            }
            loops.push((area(r), foot.iter().rev().map(|(_, s)| (s.e, true)).collect()));
        }
        loops.sort_by(|a, b| b.0.total_cmp(&a.0));
        if loops.iter().filter(|l| l.0 > 0.0).count() != 1 {
            return None;
        }
        let mut l = loops.into_iter().map(|l| l.1);
        let outer = l.next()?;
        b.push_face(Face { surface: Surface::Plane { origin: b.pos(v[0]), normal: [0.0, 0.0, -1.0] }, outward: true, outer, inner: l.collect() });
        Some((b, v, round))
    }

    // every wall from the edges round it: closed ways, each a face
    fn walled(&self, b: &mut Body, round: Vec<Vec<Step>>, k: f64, high: f64) -> Option<()> {
        let half = k.atan();
        let whole = self.net.half;
        for (w, mut left) in self.walls.iter().zip(round) {
            while let Some(first) = left.pop() {
                let mut way = vec![first];
                loop {
                    let last = way[way.len() - 1];
                    let (start, end) = (b.edge_ends(first.e, first.back).0, b.edge_ends(last.e, last.back).1);
                    // (two pieces of one wall may touch in a vertex: the one farthest to the left stays in this piece;
                    // the way back is to the left: a wall has no slits)
                    let turn = |s: &Step| { let x = cross(last.on, s.out).atan2(dot(last.on, s.out)); if x < -PI + FRAC_PI_4 { x + TAU } else { x } };
                    let next = (0..left.len()).filter(|i| b.edge_ends(left[*i].e, left[*i].back).0 == end).max_by(|x, y| turn(&left[*x]).total_cmp(&turn(&left[*y])));
                    if start == end && next.is_none_or(|i| turn(&left[i]) <= turn(&first)) { break }
                    way.push(left.swap_remove(next?));
                }
                let (surface, outward) = match w {
                    Wall::Cap(c, ..) => (Surface::Cone { origin: up(*c, 0.0), axis: [0.0, 0.0, -1.0], radius: whole, half_angle: half }, true),
                    Wall::Side(i, s) => match self.net.lines[*i] {
                        Piece::Seg(..) => { let p = b.pos(b.edge_ends(first.e, false).0); let (_, n) = self.net.far(w, [p[0], p[1]])?; (Surface::Plane { origin: p, normal: [n[0] * half.cos(), n[1] * half.cos(), half.sin()] }, true) }
                        Piece::Arc { c, r, .. } if *s > 0.0 => (Surface::Cone { origin: up(c, 0.0), axis: [0.0, 0.0, -1.0], radius: r + whole, half_angle: half }, true),
                        // (it may begin higher up: measured from the top)
                        Piece::Arc { c, r, .. } => (Surface::Cone { origin: up(c, high), axis: [0.0, 0.0, 1.0], radius: r - whole + high * k, half_angle: half }, false),
                    },
                };
                b.push_face(Face { surface, outward, outer: way.iter().map(|s| (s.e, s.back)).collect(), inner: vec![] });
            }
        }
        Some(())
    }

    fn flat(&mut self, open: &[usize], floor: (&[Ring], &[Vec<usize>]), head: &[Ring], rho: f64, k: f64) -> Option<Body> {
        let high = (self.net.half - rho) / k;
        let first = self.nodes.len();
        // the corners of the top
        let mut at: Vec<Vec<usize>> = vec![];
        let mut left: Vec<usize> = open.to_vec();
        for c in head.iter().map(|r| corners(std::slice::from_ref(r))) {
            let mut l = vec![];
            for c in c {
                let end = |t: usize| self.tracks[t].way[self.tracks[t].way.len() - 1].0;
                let i = (0..left.len()).filter(|i| (self.tracks[left[*i]].a, self.tracks[left[*i]].b) == (c.a, c.b)).min_by(|x, y| len(sub(end(left[*x]), c.p)).total_cmp(&len(sub(end(left[*y]), c.p))))?;
                let t = left.swap_remove(i);
                self.tracks[t].to = self.node((end(t), rho), first);
                l.push(self.tracks[t].to);
            }
            at.push(l);
        }
        if !left.is_empty() { return None }
        let (mut b, v, mut round) = self.begun(floor, k)?;
        let mut tops: Vec<(f64, Loop, &Ring)> = vec![];
        for (r, l) in head.iter().zip(&at) {
            let e = self.rims(&mut b, r, l, &v, rho, high);
            for (w, s) in &e {
                round[*w].push(Step::of(s.e, true, s.out, s.on));
            }
            tops.push((area(r), e.iter().map(|(_, s)| (s.e, false)).collect(), r));
        }
        self.walled(&mut b, round, k, high)?;
        // every outline with the holes that lie in it (the smallest outline round a hole)
        tops.sort_by(|a, b| a.0.total_cmp(&b.0));
        let (holes, outer): (Vec<_>, Vec<_>) = tops.into_iter().partition(|t| t.0 < 0.0);
        let mut inner: Vec<Vec<Loop>> = vec![vec![]; outer.len()];
        for h in holes {
            let o = outer.iter().position(|o| holds(o.2, h.2[0].1.at(0.5)))?;
            inner[o].push(h.1);
        }
        for (o, inner) in outer.into_iter().zip(inner) {
            b.push_face(Face { surface: Surface::Plane { origin: [0.0, 0.0, high], normal: [0.0, 0.0, 1.0] }, outward: true, outer: o.1, inner });
        }
        Some(b)
    }

    fn ridge(&mut self, open: &[usize], floor: (&[Ring], &[Vec<usize>]), head: &[Ring], k: f64) -> Option<Body> {
        let near = num!(length.same_point.roof);
        let reach = num!(relative.factor_on_tolerance.offset_ends) * self.net.half;
        let first = self.nodes.len();
        // where every corner comes to in the end: a place that both middle lines have
        let mut left: Vec<usize> = open.to_vec();
        let mut at: Vec<Vec<usize>> = vec![];
        let own = |w: &Wall| match w { Wall::Cap(c, ..) => (vec![*c], None), Wall::Side(i, _) => { let l = self.net.lines[*i]; (vec![l.at(0.0), l.at(1.0)], Some(l)) } };
        let mut nodes = std::mem::take(&mut self.nodes);
        for r in head {
            let mut l = vec![];
            for c in corners(std::slice::from_ref(r)) {
                let end = |t: usize| self.tracks[t].way[self.tracks[t].way.len() - 1].0;
                let i = (0..left.len()).filter(|i| (self.tracks[left[*i]].a, self.tracks[left[*i]].b) == (c.a, c.b)).min_by(|x, y| len(sub(end(left[*x]), c.p)).total_cmp(&len(sub(end(left[*y]), c.p))))?;
                let t = left.swap_remove(i);
                let p = end(t);
                let ((ea, la), (eb, lb)) = (own(&self.walls[c.a]), own(&self.walls[c.b]));
                let on = |q: P2, e: &[P2], l: &Option<Piece>| e.iter().any(|x| len(sub(*x, q)) <= near) || l.is_some_and(|l| l.off(q) <= near);
                let mut all: Vec<P2> = ea.iter().chain(&eb).copied().collect();
                if let (Some(x), Some(y)) = (&la, &lb) { all.extend(x.meets(y, near)) }
                let q = match self.tracks[t].foot {
                    // (the walls run on: straight to the place where the middle lines do)
                    Some((q, _)) => all.into_iter().filter(|x| len(sub(*x, q)) <= num!(march.reach.roof)).min_by(|x, y| len(sub(*x, q)).total_cmp(&len(sub(*y, q)))).unwrap_or(q),
                    None => all.into_iter().filter(|q| on(*q, &ea, &la) && on(*q, &eb, &lb) && len(sub(*q, p)) <= reach).min_by(|x, y| len(sub(*x, p)).total_cmp(&len(sub(*y, p))))?,
                };
                let n = (first..nodes.len()).find(|n| len(sub(nodes[*n].0, q)) <= num!(relative.factor_on_tolerance.offset_ends) * near).unwrap_or_else(|| { nodes.push((q, 0.0)); nodes.len() - 1 });
                self.tracks[t].to = n;
                self.tracks[t].way.push((nodes[n].0, 0.0));
                l.push(n);
            }
            at.push(l);
        }
        self.nodes = nodes;
        if !left.is_empty() { return None }
        let (mut b, v, mut round) = self.begun(floor, k)?;
        let high = self.net.half / k;
        // the pieces of the middle lines that the walls end in: every one from both sides
        let mut made: Vec<(usize, usize, usize, EdgeId, i32)> = vec![];
        for (r, l) in head.iter().zip(&at) {
            for i in 0..r.len() {
                let (from, to) = (l[(i + r.len() - 1) % r.len()], l[i]);
                let Wall::Side(line, s) = self.walls[r[i].0] else { if from != to { return None } continue };
                if from == to { continue }
                let m = self.net.lines[line];
                // the wall goes along its line, or against it
                let along = (s < 0.0) == matches!(m, Piece::Seg(..));
                let (u, w) = if along { (from, to) } else { (to, from) };
                let place = |n: usize| m.param(self.nodes[n].0, num!(relative.factor_on_tolerance.offset_ends) * near);
                let (t, x) = (place(u)?, place(w)?);
                if x <= t { return None }
                let mut cut: Vec<(f64, usize)> = (first..self.nodes.len()).filter(|n| *n != u && *n != w).filter_map(|n| place(n).map(|t| (t, n))).filter(|c| c.0 > t && c.0 < x).collect();
                cut.push((t, u));
                cut.push((x, w));
                cut.sort_by(|a, b| a.0.total_cmp(&b.0));
                for c in cut.windows(2) {
                    let (p, q) = (c[0].1, c[1].1);
                    let e = match made.iter_mut().find(|e| (e.0, e.1, e.2) == (line, p, q)) {
                        Some(e) => { e.4 += 1; e.3 }
                        None => { let e = b.push_edge(rim(&m.part(c[0].0, c[1].0), v[p], v[q], high)); made.push((line, p, q, e, 1)); e }
                    };
                    let part = m.part(c[0].0, c[1].0);
                    round[r[i].0].push(Step::of(e, along, part.way(0.0), part.way(1.0)));
                }
            }
        }
        if made.iter().any(|m| m.4 != 2) { return None }
        self.walled(&mut b, round, k, high)?;
        Some(b)
    }
}

fn rim(p: &Piece, from: VertexId, to: VertexId, z: f64) -> Edge {
    match p {
        Piece::Seg(..) => Edge::Line { from, to },
        Piece::Arc { c, r, turn, .. } => Edge::Arc { from, to, center: up(*c, z), axis: [0.0, 0.0, turn.signum()], radius: *r },
    }
}

fn area(r: &Ring) -> f64 {
    r.iter().map(|(_, p)| { let (a, b) = (p.at(0.0), p.at(1.0)); 0.5 * cross(a, b) + if let Piece::Arc { r, turn, .. } = p { 0.5 * r * r * (turn - turn.sin()) } else { 0.0 } }).sum()
}

// is the point within the ring (how often it goes round)
fn holds(r: &Ring, p: P2) -> bool {
    let steps = int!(samples.along.roof, i32);
    let turn: f64 = r.iter().flat_map(|(_, q)| (0..steps).map(move |i| (q.at(f64::from(i) / f64::from(steps)), q.at(f64::from(i + 1) / f64::from(steps))))).map(|(a, b)| { let (u, v) = (sub(a, p), sub(b, p)); cross(u, v).atan2(dot(u, v)) }).sum();
    turn.abs() > PI
}
