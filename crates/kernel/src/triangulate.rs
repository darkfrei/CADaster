// triangulation of a planar region with holes, no bridges and no new points:
// monotone decomposition by a top-to-bottom sweep, then a stack pass per piece.
// loops run with the material on the left (outer counter-clockwise, holes clockwise).

type P = [f64; 2];

fn orient(a: P, b: P, c: P) -> f64 {
    (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
}

// a is higher than b: larger y, ties broken by smaller x
fn above(p: &[P], a: usize, b: usize) -> bool {
    p[a][1] > p[b][1] || (p[a][1] == p[b][1] && p[a][0] < p[b][0])
}

/// `starts` are the first point of each loop, the loops partition `pts` in order.
/// A point that lies on the straight line between its two neighbours (block 12: a flat face
/// whose side is cut into several edges) is left out of the triangulation proper and put back
/// afterwards by cutting the triangle at the edge it lies on, so no flat triangle is made.
pub fn triangulate(pts: &[P], starts: &[usize]) -> Vec<[u32; 3]> {
    let n = pts.len();
    // loop bounds
    let bounds: Vec<(usize, usize)> = starts.iter().enumerate().map(|(k, &s)| (s, starts.get(k + 1).copied().unwrap_or(n))).collect();
    // straight points: orient is (nearly) 0 and the neighbours lie on both sides
    let mut straight = vec![false; n];
    let mut any = false;
    for &(s, e) in &bounds {
        let m = e - s;
        if m < 4 {
            continue;
        }
        for i in s..e {
            let a = pts[if i == s { e - 1 } else { i - 1 }];
            let (b, c) = (pts[i], pts[if i + 1 == e { s } else { i + 1 }]);
            let (u, v) = ([b[0] - a[0], b[1] - a[1]], [c[0] - b[0], c[1] - b[1]]);
            let (lu, lv) = ((u[0] * u[0] + u[1] * u[1]).sqrt(), (v[0] * v[0] + v[1] * v[1]).sqrt());
            let cr = u[0] * v[1] - u[1] * v[0];
            if lu > 0.0 && lv > 0.0 && cr.abs() <= num!(angle.parallel.solids) * lu * lv && u[0] * v[0] + u[1] * v[1] > 0.0 {
                straight[i] = true;
                any = true;
            }
        }
    }
    if !any {
        return triangulate_core(pts, starts);
    }
    // keep a loop of at least three points
    for &(s, e) in &bounds {
        let kept = (s..e).filter(|&i| !straight[i]).count();
        if kept < 3 {
            for i in s..e {
                straight[i] = false;
            }
        }
    }
    let keep: Vec<usize> = (0..n).filter(|&i| !straight[i]).collect();
    let mut new_index = vec![u32::MAX; n];
    for (k, &i) in keep.iter().enumerate() {
        new_index[i] = k as u32;
    }
    let reduced: Vec<P> = keep.iter().map(|&i| pts[i]).collect();
    let mut new_starts = Vec::new();
    for &(s, e) in &bounds {
        if let Some(k) = (s..e).find(|&i| !straight[i]) {
            new_starts.push(new_index[k] as usize);
        }
    }
    let mut tris: Vec<[u32; 3]> = triangulate_core(&reduced, &new_starts).into_iter().map(|t| [keep[t[0] as usize] as u32, keep[t[1] as usize] as u32, keep[t[2] as usize] as u32]).collect();
    // put the straight points back: a run a, b1 .. bk, c of the loop lies on the edge a -> c
    for &(s, e) in &bounds {
        let m = e - s;
        let mut i = 0;
        while i < m {
            let a = s + i;
            if straight[a] {
                i += 1;
                continue;
            }
            let mut run = Vec::new();
            let mut j = i + 1;
            while j < i + m && straight[s + j % m] {
                run.push((s + j % m) as u32);
                j += 1;
            }
            let c = (s + j % m) as u32;
            if !run.is_empty() {
                let a = a as u32;
                let hit = tris.iter().position(|t| (0..3).any(|k| t[k] == a && t[(k + 1) % 3] == c));
                if let Some(h) = hit {
                    let t = tris.swap_remove(h);
                    let k = (0..3).find(|&k| t[k] == a && t[(k + 1) % 3] == c).unwrap_or(0);
                    let x = t[(k + 2) % 3];
                    let mut chain = vec![a];
                    chain.extend(run.iter().copied());
                    chain.push(c);
                    for w in chain.windows(2) {
                        tris.push([w[0], w[1], x]);
                    }
                }
            }
            i = j.max(i + 1);
        }
    }
    tris
}

pub(crate) fn triangulate_core(pts: &[P], starts: &[usize]) -> Vec<[u32; 3]> {
    let n = pts.len();
    let mut out = Vec::with_capacity(n);
    if n < 3 {
        return out;
    }
    let (next, prev) = links(n, starts);
    let mut sweep = Sweep { p: pts, next, prev, status: Vec::new(), helper: vec![0; n], merge: vec![false; n], diags: Vec::new() };
    let mut order: Vec<u32> = (0..n as u32).collect();
    order.sort_unstable_by(|&a, &b| {
        let (a, b) = (pts[a as usize], pts[b as usize]);
        b[1].partial_cmp(&a[1]).unwrap().then(a[0].partial_cmp(&b[0]).unwrap())
    });
    for &v in &order {
        sweep.handle(v as usize);
    }
    let pieces = sweep.pieces();
    for piece in &pieces {
        monotone(pts, piece, &mut out);
    }
    out
}

fn links(n: usize, starts: &[usize]) -> (Vec<u32>, Vec<u32>) {
    let mut next = vec![0u32; n];
    let mut prev = vec![0u32; n];
    for (k, &s) in starts.iter().enumerate() {
        let e = starts.get(k + 1).copied().unwrap_or(n);
        for i in s..e {
            next[i] = if i + 1 < e { i + 1 } else { s } as u32;
            prev[i] = if i > s { i - 1 } else { e - 1 } as u32;
        }
    }
    (next, prev)
}

struct Sweep<'a> {
    p: &'a [P],
    next: Vec<u32>,
    prev: Vec<u32>,
    // edges (named by their upper point) crossing the sweep line, left to right
    status: Vec<u32>,
    helper: Vec<u32>,
    merge: Vec<bool>,
    diags: Vec<(u32, u32)>,
}

impl Sweep<'_> {
    // is the point q to the right (east) of the downward edge named e
    fn east_of(&self, e: u32, q: P) -> bool {
        let up = self.p[e as usize];
        orient(up, self.p[self.next[e as usize] as usize], q) > 0.0
    }

    fn slot(&self, q: P) -> usize {
        self.status.partition_point(|&e| self.east_of(e, q))
    }

    fn insert(&mut self, v: usize) {
        let i = self.slot(self.p[v]);
        self.status.insert(i, v as u32);
        self.helper[v] = v as u32;
    }

    fn remove(&mut self, e: usize) {
        let q = self.p[self.next[e] as usize];
        let i = self.slot(q);
        if self.status.get(i) == Some(&(e as u32)) {
            self.status.remove(i);
        } else if let Some(k) = self.status.iter().position(|&x| x == e as u32) {
            self.status.remove(k);
        }
    }

    fn left_edge(&self, v: usize) -> Option<usize> {
        let i = self.slot(self.p[v]);
        if i == 0 { None } else { Some(self.status[i - 1] as usize) }
    }

    fn diag(&mut self, a: usize, b: usize) {
        self.diags.push((a as u32, b as u32));
    }

    // close a pending merge vertex held as helper of edge e
    fn fix_merge_helper(&mut self, v: usize, e: usize) {
        let h = self.helper[e] as usize;
        if self.merge[h] {
            self.diag(v, h);
        }
    }

    fn handle(&mut self, v: usize) {
        let u = self.prev[v] as usize;
        let w = self.next[v] as usize;
        let (u_below, w_below) = (above(self.p, v, u), above(self.p, v, w));
        let convex = orient(self.p[u], self.p[v], self.p[w]) > 0.0;
        match (u_below, w_below) {
            (true, true) if convex => self.insert(v),
            (true, true) => self.split(v),
            (false, false) if convex => {
                self.fix_merge_helper(v, u);
                self.remove(u);
            }
            (false, false) => self.merge_vertex(v, u),
            (false, true) => {
                self.fix_merge_helper(v, u);
                self.remove(u);
                self.insert(v);
            }
            (true, false) => {
                if let Some(j) = self.left_edge(v) {
                    self.fix_merge_helper(v, j);
                    self.helper[j] = v as u32;
                }
            }
        }
    }

    fn split(&mut self, v: usize) {
        if let Some(j) = self.left_edge(v) {
            let h = self.helper[j] as usize;
            self.diag(v, h);
            self.helper[j] = v as u32;
        }
        self.insert(v);
    }

    fn merge_vertex(&mut self, v: usize, u: usize) {
        self.merge[v] = true;
        self.fix_merge_helper(v, u);
        self.remove(u);
        if let Some(j) = self.left_edge(v) {
            self.fix_merge_helper(v, j);
            self.helper[j] = v as u32;
        }
    }

    // cut the loops along the diagonals; every piece is a counter-clockwise cycle
    fn pieces(&mut self) -> Vec<Vec<u32>> {
        let n = self.p.len();
        let mut d: Vec<(u32, u32)> = self.diags.iter().filter(|(a, b)| a != b).map(|&(a, b)| (a.min(b), a.max(b))).collect();
        d.sort_unstable();
        d.dedup();
        let mut offs = vec![0u32; n + 1];
        for v in 0..n {
            offs[v + 1] = 1;
        }
        for &(a, b) in &d {
            offs[a as usize + 1] += 1;
            offs[b as usize + 1] += 1;
        }
        for v in 0..n {
            offs[v + 1] += offs[v];
        }
        let mut to = vec![0u32; offs[n] as usize];
        let mut fill = offs.clone();
        for v in 0..n {
            to[fill[v] as usize] = self.next[v];
            fill[v] += 1;
        }
        for &(a, b) in &d {
            to[fill[a as usize] as usize] = b;
            fill[a as usize] += 1;
            to[fill[b as usize] as usize] = a;
            fill[b as usize] += 1;
        }
        self.trace(&offs, &to)
    }

    fn trace(&self, offs: &[u32], to: &[u32]) -> Vec<Vec<u32>> {
        let n = self.p.len();
        let mut seen = vec![false; to.len()];
        let mut pieces = Vec::new();
        for v in 0..n {
            for s in offs[v] as usize..offs[v + 1] as usize {
                if seen[s] {
                    continue;
                }
                let mut cycle = Vec::new();
                let (mut cv, mut cs) = (v, s);
                while !seen[cs] {
                    seen[cs] = true;
                    cycle.push(cv as u32);
                    let b = to[cs] as usize;
                    cs = self.pick(offs, to, b, cv);
                    cv = b;
                }
                pieces.push(cycle);
            }
        }
        pieces
    }

    // at b, arriving from a: the outgoing edge first met turning clockwise from b->a
    fn pick(&self, offs: &[u32], to: &[u32], b: usize, a: usize) -> usize {
        let (lo, hi) = (offs[b] as usize, offs[b + 1] as usize);
        if hi - lo == 1 {
            return lo;
        }
        let ang = |c: usize| (self.p[c][1] - self.p[b][1]).atan2(self.p[c][0] - self.p[b][0]);
        let back = ang(a);
        let two_pi = std::f64::consts::TAU;
        let mut best = (f64::MAX, lo);
        for s in lo..hi {
            let mut d = (back - ang(to[s] as usize)).rem_euclid(two_pi);
            if d < num!(length.zero_edge.solids_way) {
                d = two_pi;
            }
            if d < best.0 {
                best = (d, s);
            }
        }
        best.1
    }
}

fn emit(p: &[P], out: &mut Vec<[u32; 3]>, a: u32, b: u32, c: u32) {
    if orient(p[a as usize], p[b as usize], p[c as usize]) < 0.0 {
        out.push([a, c, b]);
    } else {
        out.push([a, b, c]);
    }
}

// vertices of a y-monotone cycle sorted from top to bottom, with a side flag (0 left, 1 right)
fn sorted_chains(p: &[P], cyc: &[u32]) -> Vec<(u32, u8)> {
    let m = cyc.len();
    let (mut it, mut ib) = (0, 0);
    for i in 1..m {
        if above(p, cyc[i] as usize, cyc[it] as usize) {
            it = i;
        }
        if above(p, cyc[ib] as usize, cyc[i] as usize) {
            ib = i;
        }
    }
    let left: Vec<u32> = (1..m).map(|k| cyc[(it + k) % m]).take_while(|&v| v != cyc[ib]).collect();
    let mut right: Vec<u32> = (1..m).map(|k| cyc[(ib + k) % m]).take_while(|&v| v != cyc[it]).collect();
    right.reverse();
    let mut seq = Vec::with_capacity(m);
    seq.push((cyc[it], 0));
    let (mut i, mut j) = (0, 0);
    while i < left.len() || j < right.len() {
        let take_left = j >= right.len() || (i < left.len() && above(p, left[i] as usize, right[j] as usize));
        if take_left {
            seq.push((left[i], 0));
            i += 1;
        } else {
            seq.push((right[j], 1));
            j += 1;
        }
    }
    seq.push((cyc[ib], 2));
    seq
}

fn monotone(p: &[P], cyc: &[u32], out: &mut Vec<[u32; 3]>) {
    if cyc.len() < 3 {
        return;
    }
    if cyc.len() == 3 {
        emit(p, out, cyc[0], cyc[1], cyc[2]);
        return;
    }
    let seq = sorted_chains(p, cyc);
    let m = seq.len();
    let mut stack = vec![seq[0], seq[1]];
    for j in 2..m - 1 {
        let (u, side) = seq[j];
        if stack.last().unwrap().1 != side {
            for k in 0..stack.len() - 1 {
                emit(p, out, u, stack[k].0, stack[k + 1].0);
            }
            stack.clear();
            stack.push(seq[j - 1]);
        } else {
            let mut last = stack.pop().unwrap();
            while let Some(&top) = stack.last() {
                let turn = orient(p[top.0 as usize], p[last.0 as usize], p[u as usize]);
                let valid = if side == 0 { turn > 0.0 } else { turn < 0.0 };
                if !valid {
                    break;
                }
                emit(p, out, u, last.0, top.0);
                last = stack.pop().unwrap();
            }
            stack.push(last);
        }
        stack.push(seq[j]);
    }
    let bottom = seq[m - 1].0;
    for k in 0..stack.len() - 1 {
        emit(p, out, bottom, stack[k].0, stack[k + 1].0);
    }
}
