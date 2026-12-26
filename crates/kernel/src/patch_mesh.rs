// the net of ONE face for a mesh with well shaped triangles (regular_mesh.rs). It starts from any triangles that fill the face
// between its border points, whatever their shape, and changes them step by step on the surface itself: points of a regular
// net are put in, all other inner points are taken out, sides are turned over, long ones divided, short ones drawn together, and
// the points that belong to no net are moved to the middle of their neighbours. The border is never touched, so the
// faces beside it fit. Every step is looked at before it is done: no triangle may turn its back to the surface.
//
// No flat chart is needed (a ball, a ring, a face round its axis are all the same here); only the places of the net are numbers
// of the surface (`Grid`).

use crate::geom::{cross3, dot3, sub3};
use std::collections::HashSet;

pub(crate) type V3 = [f64; 3];

/// the surface under a face
pub(crate) trait Skin {
    /// the point of the surface nearest to p, its parameters and the normal there (out of the body). `near`: parameters close by
    fn foot(&self, p: V3, near: [f64; 2]) -> (V3, [f64; 2], V3);
    /// the period of each parameter (0: none)
    fn turns(&self) -> [f64; 2];
    fn flat(&self) -> bool {
        false
    }
}

/// point of the border: it stays
pub(crate) const BORDER: u8 = 0;
/// point of the regular net
pub(crate) const NET: u8 = 1;
/// any other point: it may move and go
pub(crate) const FREE: u8 = 2;

const DEAD: [u32; 3] = [u32::MAX; 3];

fn len(v: V3) -> f64 {
    dot3(v, v).sqrt()
}

fn wrap(x: f64, turn: f64) -> f64 {
    if turn > 0.0 { x - turn * (x / turn).round() } else { x }
}

/// how long a side may be at a place: `h` across the way in which the surface bends least, `k` times longer (1 at least) along it
#[derive(Clone, Copy, Debug)]
pub(crate) struct Wish {
    pub h: f64,
    pub k: f64,
    pub along: V3,
}

impl Wish {
    /// how long a step in the direction d counts, in lengths of the first kind
    pub fn long(&self, d: V3) -> f64 {
        let a = dot3(d, self.along);
        (dot3(d, d) - self.off() * a * a).max(0.0).sqrt()
    }

    fn off(&self) -> f64 {
        1.0 - 1.0 / (self.k * self.k)
    }
}

/// the places of a regular net: column i, row j at (a0 + i da, b0 + j db), in the finest numbering
pub(crate) struct Grid<'a> {
    pub at: [f64; 2],
    pub step: [f64; 2],
    /// columns and rows of a whole turn (0: open)
    pub round: [i64; 2],
    /// is this place wanted: its point on the surface, column and row
    pub takes: &'a dyn Fn(V3, [f64; 2], [i64; 2]) -> bool,
    pub point: &'a dyn Fn([f64; 2]) -> V3,
    /// the finest numbering counts this many to a cell of the size wished round a place (point, parameters, how far round it)
    pub fine: &'a dyn Fn(V3, [f64; 2], f64) -> i64,
}

pub(crate) struct Work<'a> {
    pub p: Vec<V3>,
    n: Vec<V3>,
    /// the length of the sides wished at every point
    h: Vec<Wish>,
    pub prm: Vec<[f64; 2]>,
    pub kind: Vec<u8>,
    pub tri: Vec<[u32; 3]>,
    at: Vec<Vec<u32>>,
    skin: &'a dyn Skin,
    wish: &'a dyn Fn(V3, [f64; 2]) -> Wish,
}

impl<'a> Work<'a> {
    /// `prm`: parameters of the points, or places near them
    pub fn new(p: Vec<V3>, prm: Vec<[f64; 2]>, kind: Vec<u8>, tri: Vec<[u32; 3]>, skin: &'a dyn Skin, wish: &'a dyn Fn(V3, [f64; 2]) -> Wish) -> Work<'a> {
        let mut w = Work { n: Vec::with_capacity(p.len()), h: Vec::with_capacity(p.len()), at: vec![Vec::new(); p.len()], p, prm, kind, tri, skin, wish };
        for i in 0..w.p.len() {
            let (_, _, n) = skin.foot(w.p[i], w.prm[i]);
            w.n.push(n);
            w.h.push(wish(w.p[i], w.prm[i]));
        }
        for t in 0..w.tri.len() {
            for k in w.tri[t] {
                w.at[k as usize].push(t as u32);
            }
        }
        w
    }

    fn add(&mut self, p: V3, prm: [f64; 2], n: V3, kind: u8) -> u32 {
        self.h.push((self.wish)(p, prm));
        self.p.push(p);
        self.n.push(n);
        self.prm.push(prm);
        self.kind.push(kind);
        self.at.push(Vec::new());
        self.p.len() as u32 - 1
    }

    fn lay(&mut self, t: u32, v: [u32; 3]) {
        let old = self.tri[t as usize];
        if old != DEAD {
            for k in old {
                if !v.contains(&k) {
                    self.at[k as usize].retain(|x| *x != t);
                }
            }
        }
        for k in v {
            if v != DEAD && !old.contains(&k) {
                self.at[k as usize].push(t);
            }
        }
        self.tri[t as usize] = v;
    }

    fn push(&mut self, v: [u32; 3]) -> u32 {
        self.tri.push(DEAD);
        let t = self.tri.len() as u32 - 1;
        self.lay(t, v);
        t
    }

    // the triangles at the side a-b with their third corner; the first one walks from a to b
    fn beside(&self, a: u32, b: u32) -> ([Option<(u32, u32)>; 2], usize) {
        let (mut out, mut n) = ([None; 2], 0);
        for &t in &self.at[a as usize] {
            let v = self.tri[t as usize];
            let Some(k) = v.iter().position(|x| *x == a) else { continue };
            if v[(k + 1) % 3] == b {
                out[0] = Some((t, v[(k + 2) % 3]));
                n += 1;
            } else if v[(k + 2) % 3] == b {
                out[1] = Some((t, v[(k + 1) % 3]));
                n += 1;
            }
        }
        (out, n)
    }

    fn joined(&self, a: u32, b: u32) -> bool {
        self.at[a as usize].iter().any(|t| self.tri[*t as usize].contains(&b))
    }

    /// length of a side as it is measured against the wish
    fn long(&self, a: u32, b: u32) -> f64 {
        self.metric([a, b], sub3(self.p[a as usize], self.p[b as usize])).sqrt()
    }

    // the square of the length of d as it is measured at these points
    fn metric<const N: usize>(&self, at: [u32; N], d: V3) -> f64 {
        let mut l = dot3(d, d);
        for k in at {
            let w = &self.h[k as usize];
            if w.k > 1.0 {
                let x = dot3(d, w.along);
                l -= w.off() * x * x / N as f64;
            }
        }
        l.max(0.0)
    }

    fn asked(&self, a: u32, b: u32) -> f64 {
        0.5 * (self.h[a as usize].h + self.h[b as usize].h)
    }

    /// 1 for three equal sides, 0 for none
    fn shape(&self, v: [u32; 3]) -> f64 {
        self.shape_with(v, v.map(|k| self.p[k as usize]))
    }

    fn shape_with(&self, v: [u32; 3], p: [V3; 3]) -> f64 {
        let l = [0, 1, 2].map(|i| self.metric(v, sub3(p[(i + 1) % 3], p[i])));
        let s = l[0] + l[1] + l[2];
        if s > 0.0 { 4.0 * 3f64.sqrt() * area_of(l) / s } else { 0.0 }
    }

    // does the triangle look the way the surface does
    fn faces(&self, v: [u32; 3]) -> bool {
        self.faces_at(v.map(|k| self.p[k as usize]), v)
    }

    fn faces_at(&self, p: [V3; 3], v: [u32; 3]) -> bool {
        let n = cross3(sub3(p[1], p[0]), sub3(p[2], p[0]));
        let [a, b, c] = v.map(|k| self.n[k as usize]);
        let s = [a[0] + b[0] + c[0], a[1] + b[1] + c[1], a[2] + b[2] + c[2]];
        dot3(n, s) > num!(angle.limit.mesh_faces_at) * len(n) * len(s)
    }

    fn cot(&self, o: u32, a: u32, b: u32) -> f64 {
        let [p, q, r] = [o, a, b].map(|k| self.p[k as usize]);
        let l = [sub3(q, p), sub3(r, p), sub3(r, q)].map(|d| self.metric([o, a, b], d));
        (l[0] + l[1] - l[2]) / (4.0 * area_of(l)).max(num!(guard.division.mesh))
    }

    // does the side of two points of the net rise with both parameters: the way all its diagonals run
    fn rising(&self, a: u32, b: u32) -> f64 {
        let t = self.skin.turns();
        let d = [0, 1].map(|k| wrap(self.prm[b as usize][k] - self.prm[a as usize][k], t[k]));
        d[0] * d[1]
    }

    // turn the side a-b over. `force`: also where the angles do not ask for it, when the worse of the two triangles gets better
    fn flip(&mut self, a: u32, b: u32, force: bool) -> Option<(u32, u32)> {
        let ([Some((t, c)), Some((u, d))], 2) = self.beside(a, b) else { return None };
        if c == d {
            return None;
        }
        let (old, new) = ([[a, b, c], [b, a, d]], [[c, a, d], [d, b, c]]);
        let least = |v: [[u32; 3]; 2]| self.shape(v[0]).min(self.shape(v[1]));
        if force {
            if least(new) <= num!(relative.result_check.mesh_flip) * least(old) {
                return None;
            }
        } else {
            let s = self.cot(c, a, b) + self.cot(d, a, b);
            let tie = s < num!(angle.limit.mesh_flip_4) && [a, b, c, d].iter().all(|k| self.kind[*k as usize] != FREE) && self.rising(a, b) < 0.0 && self.rising(c, d) > 0.0 && least(new) > num!(angle.limit.mesh_flip) * least(old);
            if s > -num!(angle.limit.mesh_flip_2) && !tie {
                return None;
            }
        }
        let right = |v: [[u32; 3]; 2]| v.iter().filter(|v| self.faces(**v)).count();
        if right(new) < right(old) || !(least(new) > num!(angle.limit.mesh_flip_3) || least(new) > least(old)) || self.joined(c, d) {
            return None;
        }
        self.lay(t, new[0]);
        self.lay(u, new[1]);
        Some((c, d))
    }

    /// all sides that the angles ask for are turned over
    pub fn turn_over(&mut self) {
        let mut todo = self.sides();
        let mut left = 12 * todo.len() + 100;
        while let Some((a, b)) = todo.pop() {
            if left == 0 {
                break;
            }
            if let Some((c, d)) = self.flip(a, b, false) {
                left -= 1;
                todo.extend([(a, c), (a, d), (b, c), (b, d)]);
            }
        }
    }

    // every side with two triangles, once
    fn sides(&self) -> Vec<(u32, u32)> {
        let mut out = Vec::with_capacity(self.tri.len() * 3 / 2);
        for v in self.tri.iter().filter(|v| **v != DEAD) {
            for k in 0..3 {
                let (a, b) = (v[k], v[(k + 1) % 3]);
                if a < b && self.beside(a, b).1 == 2 {
                    out.push((a, b));
                }
            }
        }
        out
    }

    // a new point on the inner side a-b
    fn cut_at(&mut self, a: u32, b: u32, p: V3, prm: [f64; 2], n: V3, kind: u8) -> Option<(u32, [u32; 4])> {
        let ([Some((t, c)), Some((u, d))], 2) = self.beside(a, b) else { return None };
        let m = self.add(p, prm, n, kind);
        self.lay(t, [a, m, c]);
        self.lay(u, [b, m, d]);
        let (x, y) = (self.push([m, b, c]), self.push([m, a, d]));
        Some((m, [t, u, x, y]))
    }

    // parameters near the middle of a side: those of a corner that is no border point where there is one (a point of a seam has two places)
    fn near(&self, a: u32, b: u32) -> [f64; 2] {
        let mut l = vec![a, b];
        l.extend(self.beside(a, b).0.iter().flatten().map(|x| x.1));
        let one = l.into_iter().find(|k| self.kind[*k as usize] != BORDER).unwrap_or(a);
        self.prm[one as usize]
    }

    fn cut(&mut self, a: u32, b: u32) -> Option<u32> {
        let mid: V3 = std::array::from_fn(|i| (self.p[a as usize][i] + self.p[b as usize][i]) / 2.0);
        let (p, prm, n) = self.skin.foot(mid, self.near(a, b));
        // (a foot far away: the surface has more than one near)
        if len(sub3(p, mid)) > num!(march.step.mesh_cut) * len(sub3(self.p[a as usize], self.p[b as usize])) {
            return None;
        }
        self.cut_at(a, b, p, prm, n, FREE).map(|x| x.0)
    }

    // the point u is drawn to its neighbour v. The triangles that come out are no worse than `least` or than those there were, no new
    // side is longer than `most` times the wish
    fn draw_to(&mut self, u: u32, v: u32, least: f64, most: f64) -> bool {
        let (two, n) = self.beside(u, v);
        let [Some((t0, c)), Some((t1, d))] = two else { return false };
        if n != 2 {
            return false;
        }
        // the two share no other neighbour
        let ring: Vec<u32> = self.at[v as usize].iter().flat_map(|t| self.tri[*t as usize]).collect();
        let mut was = 1.0f64;
        for &t in &self.at[u as usize] {
            let x = self.tri[t as usize];
            was = was.min(self.shape(x));
            for k in x {
                if k != u && k != v && k != c && k != d && ring.contains(&k) {
                    return false;
                }
            }
        }
        let floor = least.min(was * num!(relative.result_check.mesh_draw_to));
        for &t in &self.at[u as usize] {
            if t == t0 || t == t1 {
                continue;
            }
            let old = self.tri[t as usize];
            let x = old.map(|k| if k == u { v } else { k });
            if self.shape(x) < floor || (!self.faces(x) && self.faces(old)) || !(self.shape(x) > num!(angle.limit.mesh_draw_to)) {
                return false;
            }
            if x.iter().any(|&k| k != v && self.long(k, v) > most * self.asked(k, v)) {
                return false;
            }
        }
        for t in self.at[u as usize].clone() {
            let x = self.tri[t as usize];
            if t == t0 || t == t1 {
                self.lay(t, DEAD);
            } else {
                self.lay(t, x.map(|k| if k == u { v } else { k }));
            }
        }
        true
    }

    fn neighbours(&self, u: u32) -> Vec<u32> {
        let mut out: Vec<u32> = self.at[u as usize].iter().flat_map(|t| self.tri[*t as usize]).filter(|k| *k != u).collect();
        out.sort_unstable();
        out.dedup();
        out
    }

    // the worst shape round u if it stood at p
    fn worst_at(&self, u: u32, p: V3) -> (f64, bool) {
        let (mut w, mut right) = (1.0f64, true);
        for &t in &self.at[u as usize] {
            let v = self.tri[t as usize];
            w = w.min(self.shape_with(v, v.map(|k| if k == u { p } else { self.p[k as usize] })));
            right &= self.faces_at(v.map(|k| if k == u { p } else { self.p[k as usize] }), v);
        }
        (w, right)
    }

    // u moves to the middle of its neighbours, those that ask for long sides pull more
    fn settle(&mut self, u: u32, part: f64) -> bool {
        let (mut sum, mut w) = ([0.0; 3], 0.0);
        for &t in &self.at[u as usize] {
            let v = self.tri[t as usize];
            let p = v.map(|k| self.p[k as usize]);
            let size = v.iter().map(|k| self.h[*k as usize].h).sum::<f64>() / 3.0;
            let a = 0.5 * len(cross3(sub3(p[1], p[0]), sub3(p[2], p[0]))) / (size * size);
            for q in p {
                sum = std::array::from_fn(|i| sum[i] + a * q[i] / 3.0);
            }
            w += a;
        }
        if !(w > 0.0) {
            return false;
        }
        let here = self.p[u as usize];
        let to: V3 = std::array::from_fn(|i| here[i] + part * (sum[i] / w - here[i]));
        let (p, prm, n) = self.skin.foot(to, self.prm[u as usize]);
        let (was, now) = (self.worst_at(u, here), self.worst_at(u, p));
        if !now.1 && was.1 || now.0 < was.0.min(num!(angle.limit.mesh_settle)) {
            return false;
        }
        let k = u as usize;
        (self.p[k], self.prm[k], self.n[k]) = (p, prm, n);
        self.h[k] = (self.wish)(p, prm);
        true
    }

    /// long sides are divided until none is longer than `most` times the wish; those between two points of the net only from 2 on
    fn divide(&mut self, most: f64) -> usize {
        let mut done = 0;
        for _ in 0..int!(steps.retries.mesh_divide) {
            let mut list: Vec<(f64, u32, u32)> = self
                .sides()
                .into_iter()
                .filter_map(|(a, b)| {
                    let k = self.long(a, b) / self.asked(a, b);
                    let net = self.kind[a as usize] == NET && self.kind[b as usize] == NET;
                    (k > if net { most.max(2.0) } else { most }).then_some((k, a, b))
                })
                .collect();
            if list.is_empty() || self.tri.len() > int!(limit.most.mesh_divide) {
                break;
            }
            list.sort_by(|x, y| y.0.total_cmp(&x.0).then((x.1, x.2).cmp(&(y.1, y.2))));
            let mut any = 0;
            for (_, a, b) in list {
                // (only where it is the longest side of a triangle beside it: so the parts stay round)
                let tops = self.beside(a, b).0;
                let l = self.long(a, b);
                if !tops.iter().flatten().any(|(_, c)| self.long(a, *c) <= l * num!(relative.factor_on_tolerance.mesh_divide) && self.long(b, *c) <= l * num!(relative.factor_on_tolerance.mesh_divide)) {
                    continue;
                }
                any += usize::from(self.cut(a, b).is_some());
            }
            done += any;
            if any == 0 {
                break;
            }
        }
        done
    }

    fn free_ones(&self) -> Vec<u32> {
        (0..self.p.len() as u32).filter(|&k| self.kind[k as usize] == FREE && !self.at[k as usize].is_empty()).collect()
    }

    // the free points whose nearest neighbour is too near go
    fn thin(&mut self, least: f64) -> usize {
        let mut done = 0;
        for u in self.free_ones() {
            let mut l: Vec<(f64, u32)> = self.neighbours(u).into_iter().map(|v| (self.long(u, v) / self.asked(u, v), v)).collect();
            l.sort_by(|a, b| a.0.total_cmp(&b.0));
            for (k, v) in l {
                if k >= least {
                    break;
                }
                if self.draw_to(u, v, num!(angle.limit.mesh_thin), num!(angle.limit.mesh_thin_2)) {
                    done += 1;
                    break;
                }
            }
        }
        done
    }

    /// triangles near the size of the net, so that every place of it is found in one of them
    pub fn prepare(&mut self) {
        self.turn_over();
        self.divide(3.0);
    }

    /// the places of the net are put in where the triangles are, in the parameters of the surface
    pub fn sow(&mut self, g: &Grid) {
        let turn = self.skin.turns();
        let mut seen: HashSet<[i64; 2]> = HashSet::new();
        let mut todo: Vec<u32> = (0..self.tri.len() as u32).collect();
        while let Some(t) = todo.pop() {
            let v = self.tri[t as usize];
            if v == DEAD {
                continue;
            }
            let a = self.prm[v[0] as usize];
            let to = |k: usize| -> [f64; 2] { std::array::from_fn(|i| wrap(self.prm[v[k] as usize][i] - a[i], turn[i])) };
            let (b, c) = (to(1), to(2));
            // (a triangle over a pole or a tip has no place in the parameters)
            if (0..2).any(|i| turn[i] > 0.0 && [b[i], c[i], c[i] - b[i]].iter().any(|x| x.abs() > num!(angle.limit.mesh_sow) * turn[i])) {
                continue;
            }
            let d = b[0] * c[1] - b[1] * c[0];
            if !(d.abs() > num!(guard.division.mesh)) {
                continue;
            }
            let p = v.map(|k| self.p[k as usize]);
            let mid: V3 = std::array::from_fn(|i| (p[0][i] + p[1][i] + p[2][i]) / 3.0);
            let wide = p.iter().map(|x| len(sub3(*x, mid))).fold(0.0, f64::max);
            let every = (g.fine)(mid, [0, 1].map(|i| a[i] + (b[i] + c[i]) / 3.0), wide);
            let range = |i: usize| {
                let (lo, hi) = (0f64.min(b[i]).min(c[i]), 0f64.max(b[i]).max(c[i]));
                let s = g.step[i] * every as f64;
                (((a[i] + lo - g.at[i]) / s - num!(param.range_end.solids)).ceil() as i64, ((a[i] + hi - g.at[i]) / s + num!(param.range_end.solids)).floor() as i64)
            };
            let (ri, rj) = (range(0), range(1));
            if ri.1 < ri.0 || rj.1 < rj.0 || (ri.1 - ri.0 + 1) as f64 * (rj.1 - rj.0 + 1) as f64 > num!(samples.along.mesh_sow) {
                continue;
            }
            let mut found = Vec::new();
            for i in ri.0..=ri.1 {
                for j in rj.0..=rj.1 {
                    let ij = [i * every, j * every];
                    let q = [0, 1].map(|k| g.at[k] + g.step[k] * ij[k] as f64);
                    let e = [q[0] - a[0], q[1] - a[1]];
                    let (y, z) = ((e[0] * c[1] - e[1] * c[0]) / d, (b[0] * e[1] - b[1] * e[0]) / d);
                    let w = [1.0 - y - z, y, z];
                    if w.iter().any(|x| *x < -num!(param.range_end.solids)) {
                        continue;
                    }
                    let key = [0, 1].map(|k| if g.round[k] > 0 { ij[k].rem_euclid(g.round[k]) } else { ij[k] });
                    if seen.contains(&key) {
                        continue;
                    }
                    let at = (g.point)(q);
                    if !(g.takes)(at, q, ij) {
                        seen.insert(key);
                        continue;
                    }
                    found.push((key, q, at, w));
                }
            }
            if found.is_empty() {
                continue;
            }
            let (key, q, at, w) = found[found.len() / 2];
            seen.insert(key);
            let (at, _, n) = self.skin.foot(at, q);
            // on a corner, on a side, or inside
            if let Some(k) = (0..3).find(|&k| w[k] > num!(param.inside.mesh_sow_3) - num!(param.inside.mesh_sow_2)) {
                let k = v[k] as usize;
                if self.kind[k] == FREE {
                    (self.p[k], self.n[k], self.prm[k], self.kind[k]) = (at, n, q, NET);
                    self.h[k] = (self.wish)(at, q);
                }
                todo.push(t);
                continue;
            }
            let side = (0..3).find(|&k| w[k] < num!(param.inside.mesh_sow));
            if let Some(k) = side {
                if let Some((_, l)) = self.cut_at(v[(k + 1) % 3], v[(k + 2) % 3], at, q, n, NET) {
                    todo.extend(l);
                } else {
                    todo.push(t);
                }
                continue;
            }
            let m = self.add(at, q, n, NET);
            self.lay(t, [v[0], v[1], m]);
            let (x, y) = (self.push([v[1], v[2], m]), self.push([v[2], v[0], m]));
            todo.extend([t, x, y]);
        }
    }

    /// the points that were there before the net go, as far as they can
    fn clear(&mut self) {
        for round in 0..int!(steps.retries.mesh_clear_2) {
            self.turn_over();
            let mut done = 0;
            for u in self.free_ones() {
                let mut l: Vec<(f64, u32)> = self.neighbours(u).into_iter().map(|v| (self.long(u, v), v)).collect();
                l.sort_by(|a, b| a.0.total_cmp(&b.0));
                done += usize::from(l.into_iter().any(|(_, v)| self.draw_to(u, v, if round < 2 { num!(angle.limit.mesh_clear) } else { num!(angle.limit.mesh_flip_2) }, if round < int!(steps.retries.mesh_clear) { 2.2 } else { 4.0 })));
            }
            if done == 0 {
                break;
            }
        }
        self.turn_over();
    }

    /// the whole way from the first triangles to the net. `far`: how far the middle of a triangle and of a side is from the surface may be
    pub fn run(&mut self, far: f64, gap: &dyn Fn(V3, [f64; 2]) -> f64) {
        self.clear();
        for _ in 0..int!(steps.retries.mesh_run_2) {
            let mut n = self.divide(num!(angle.limit.mesh_run));
            self.turn_over();
            n += self.thin(num!(angle.limit.mesh_mend_2));
            self.turn_over();
            for _ in 0..int!(steps.retries.mesh_clear) {
                for u in self.free_ones() {
                    self.settle(u, 1.0);
                }
                self.turn_over();
            }
            if n == 0 {
                break;
            }
        }
        self.mend();
        if self.skin.flat() {
            return;
        }
        for _ in 0..int!(steps.retries.mesh_run) {
            if self.near_enough(far, gap) == 0 {
                break;
            }
            self.mend();
        }
    }

    // the triangles that are still slender: another diagonal, a point less, a point more, whatever makes the worst one better
    fn mend(&mut self) {
        for round in 0..int!(steps.retries.mesh_clear_2) {
            let mut bad: Vec<(f64, [u32; 3])> = self.tri.iter().filter(|v| **v != DEAD).map(|v| (self.shape(*v), *v)).filter(|x| x.0 < num!(angle.limit.mesh_mend_2)).collect();
            if bad.is_empty() {
                break;
            }
            bad.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
            let mut any = false;
            for (was, v) in bad {
                let stands = |w: &Work| w.at[v[0] as usize].iter().any(|t| w.tri[*t as usize] == v);
                if !stands(self) {
                    continue;
                }
                let mut l: Vec<(f64, u32, u32)> = (0..3).map(|k| (v[k], v[(k + 1) % 3])).map(|(a, b)| (self.long(a, b), a, b)).collect();
                l.sort_by(|a, b| b.0.total_cmp(&a.0));
                if l.iter().any(|x| self.flip(x.1, x.2, true).is_some()) {
                    any = true;
                    continue;
                }
                for &k in &v {
                    if self.kind[k as usize] != BORDER && self.better(k) {
                        any = true;
                    }
                }
                if !stands(self) || self.shape(v) > num!(angle.limit.mesh_mend_2) {
                    continue;
                }
                // the shortest side drawn together
                let (_, a, b) = l[2];
                let goes = |w: &mut Work, a: u32, b: u32| w.kind[a as usize] != BORDER && w.draw_to(a, b, (num!(angle.limit.mesh_mend_3) * was).min(num!(angle.limit.mesh_mend)), 1.9);
                if goes(self, a, b) || goes(self, b, a) {
                    any = true;
                    continue;
                }
                if was < num!(angle.limit.mesh_mend_4) && round > 0 {
                    // a corner of it goes altogether
                    let gone = v.iter().any(|&k| {
                        self.kind[k as usize] != BORDER && self.neighbours(k).into_iter().any(|n| self.draw_to(k, n, (num!(angle.limit.mesh_mend_5) * was).min(num!(angle.limit.mesh_mend)), 1.9))
                    });
                    if gone {
                        any = true;
                        continue;
                    }
                    // the longest side divided, when it is an inner one and long enough
                    let (long, a, b) = l[0];
                    if long > num!(angle.limit.mesh_flip) * self.asked(a, b) {
                        if let Some(m) = self.cut(a, b) {
                            self.better(m);
                            for n in self.neighbours(m) {
                                if self.kind[n as usize] == FREE {
                                    self.better(n);
                                }
                            }
                            any = true;
                        }
                    }
                }
            }
            self.turn_over();
            for u in self.free_ones() {
                self.settle(u, num!(angle.limit.mesh_settle));
            }
            self.turn_over();
            if !any {
                break;
            }
        }
    }

    // u moves a little in eight directions as long as the worst triangle at it gets better; a point of the net only when it is bad
    fn better(&mut self, u: u32) -> bool {
        let k = u as usize;
        let (mut best, right) = self.worst_at(u, self.p[k]);
        if self.kind[k] == NET && best > num!(angle.limit.mesh_better) {
            return false;
        }
        let n = self.n[k];
        let (x, y) = crate::mesh::plane_basis(n);
        let l = self.neighbours(u).into_iter().map(|v| len(sub3(self.p[k], self.p[v as usize]))).fold(f64::MAX, f64::min).min(self.h[k].h);
        let mut step = num!(march.step.mesh_better) * l.max(num!(march.step.mesh_better) * self.h[k].h);
        let mut any = false;
        for _ in 0..int!(steps.retries.mesh_snipped) {
            let mut to = None;
            for i in 0..int!(samples.along.mesh_better) {
                let (s, c) = (i as f64 * std::f64::consts::FRAC_PI_4).sin_cos();
                let at: V3 = std::array::from_fn(|j| self.p[k][j] + step * (c * x[j] + s * y[j]));
                let f = self.skin.foot(at, self.prm[k]);
                let (w, r) = self.worst_at(u, f.0);
                if w > best * num!(relative.result_check.mesh_better) && (r || !right) {
                    (best, to) = (w, Some(f));
                }
            }
            match to {
                Some((p, prm, n)) => {
                    (self.p[k], self.prm[k], self.n[k], self.kind[k]) = (p, prm, n, FREE);
                    self.h[k] = (self.wish)(p, prm);
                    any = true;
                }
                None => step *= 0.5,
            }
        }
        any
    }

    // sides whose middle, or whose triangle's middle, is too far from the surface are divided
    fn near_enough(&mut self, far: f64, gap: &dyn Fn(V3, [f64; 2]) -> f64) -> usize {
        let mut cut: HashSet<(u32, u32)> = HashSet::new();
        for v in self.tri.iter().filter(|v| **v != DEAD) {
            let p = v.map(|k| self.p[k as usize]);
            let mid: V3 = std::array::from_fn(|i| (p[0][i] + p[1][i] + p[2][i]) / 3.0);
            let near = v.iter().find(|k| self.kind[**k as usize] != BORDER).unwrap_or(&v[0]);
            if gap(mid, self.prm[*near as usize]) <= far {
                continue;
            }
            let side = (0..3)
                .map(|k| (v[k], v[(k + 1) % 3]))
                .filter(|(a, b)| self.beside(*a, *b).1 == 2)
                .max_by(|x, y| self.long(x.0, x.1).total_cmp(&self.long(y.0, y.1)));
            if let Some((a, b)) = side {
                cut.insert((a.min(b), a.max(b)));
            }
        }
        let mut list: Vec<_> = cut.into_iter().collect();
        list.sort_unstable();
        let n = list.iter().filter(|(a, b)| self.cut(*a, *b).is_some()).count();
        self.turn_over();
        n
    }

    /// the triangles that are left
    pub fn made(&self) -> Vec<[u32; 3]> {
        self.tri.iter().copied().filter(|v| *v != DEAD).collect()
    }
}

// the area of a triangle from the squares of its sides
fn area_of(l: [f64; 3]) -> f64 {
    let [a, b, c] = l;
    0.25 * (2.0 * (a * b + b * c + c * a) - a * a - b * b - c * c).max(0.0).sqrt()
}
