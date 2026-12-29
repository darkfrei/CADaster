// constrained Delaunay triangulation of a region of the plane bounded by closed polygons
// (several, nested: a point is inside when a ray from it crosses the polygons an odd number
// of times), with refinement by new points inside the region. Written from the textbook
// algorithms: incremental insertion with Lawson flips, constraint recovery by flipping the
// edges a segment crosses (Sloan), region by parity across constrained edges.

use crate::plane;

const NONE: usize = usize::MAX;

pub(crate) type P2 = [f64; 2];

// the sign (and about the size) of the orientation of three points, right for any three: the plain formula
// when it is clear of its rounding error, else the exact sum of the six products. So a point on an edge is
// on it for both triangles, and points a hair off a line are on the right side of it
fn orient(a: P2, b: P2, c: P2) -> f64 {
    let (l, r) = ((b[0] - a[0]) * (c[1] - a[1]), (b[1] - a[1]) * (c[0] - a[0]));
    let d = l - r;
    // three subtractions, a product and a difference: under 4 units of rounding of l and r
    if d.abs() > num!(relative.degenerate.mesh_orient) * (l.abs() + r.abs()) {
        return d;
    }
    exact_orient(a, b, c)
}

// a x b + b x c + c x a: every product and sum without rounding, as a list of numbers that do not overlap
fn exact_orient(a: P2, b: P2, c: P2) -> f64 {
    let two_sum = |x: f64, y: f64| {
        let s = x + y;
        let v = s - x;
        (s, (x - (s - v)) + (y - v))
    };
    let mut list: [f64; 12] = [0.0; 12];
    let mut n = 0;
    for (x, y) in [(a[0], b[1]), (-a[1], b[0]), (b[0], c[1]), (-b[1], c[0]), (c[0], a[1]), (-c[1], a[0])] {
        let p = x * y;
        // the product's rounding error, exactly
        let e = x.mul_add(y, -p);
        for t in [e, p] {
            let mut q = t;
            let mut m = 0;
            for k in 0..n {
                let (s, r) = two_sum(q, list[k]);
                if r != 0.0 {
                    list[m] = r;
                    m += 1;
                }
                q = s;
            }
            if q != 0.0 {
                list[m] = q;
                m += 1;
            }
            n = m;
        }
    }
    // the last and largest one has the sign of the sum
    if n == 0 {
        0.0
    } else {
        list[n - 1]
    }
}

// > 0 when d lies inside the circle through a, b, c (counter-clockwise)
fn incircle(a: P2, b: P2, c: P2, d: P2) -> f64 {
    let (adx, ady) = (a[0] - d[0], a[1] - d[1]);
    let (bdx, bdy) = (b[0] - d[0], b[1] - d[1]);
    let (cdx, cdy) = (c[0] - d[0], c[1] - d[1]);
    let ad = adx * adx + ady * ady;
    let bd = bdx * bdx + bdy * bdy;
    let cd = cdx * cdx + cdy * cdy;
    let d = adx * (bdy * cd - bd * cdy) - ady * (bdx * cd - bd * cdx) + ad * (bdx * cdy - bdy * cdx);
    // four points on one circle but for rounding: neither diagonal is better, none is flipped
    let size = adx.abs() * ((bdy * cd).abs() + (bd * cdy).abs()) + ady.abs() * ((bdx * cd).abs() + (bd * cdx).abs()) + ad * ((bdx * cdy).abs() + (bdy * cdx).abs());
    if d.abs() <= num!(relative.degenerate.boolean) * size {
        0.0
    } else {
        d
    }
}

pub(crate) struct Cdt {
    pub pts: Vec<P2>,
    /// vertices of every triangle, counter-clockwise
    pub tri: Vec<[usize; 3]>,
    // nbr[t][i]: the triangle across the edge opposite vertex i
    nbr: Vec<[usize; 3]>,
    // cons[t][i]: the edge opposite vertex i is a constraint
    cons: Vec<[bool; 3]>,
    /// the triangle lies in the region (after `classify`)
    pub inside: Vec<bool>,
    last: usize,
    // a triangle at every point
    of: Vec<usize>,
    // the three corners of the big starting triangle are points 0, 1, 2
}

impl Cdt {
    /// a triangulation of the box [lo, hi] grown a lot, ready for points
    pub fn new(lo: P2, hi: P2) -> Cdt {
        let c = [(lo[0] + hi[0]) / 2.0, (lo[1] + hi[1]) / 2.0];
        let d = (hi[0] - lo[0]).max(hi[1] - lo[1]).max(num!(guard.division.mesh_bend)) * 50.0;
        let pts = vec![[c[0] - 2.0 * d, c[1] - d], [c[0] + 2.0 * d, c[1] - d], [c[0], c[1] + 2.0 * d]];
        Cdt { pts, tri: vec![[0, 1, 2]], nbr: vec![[NONE; 3]], cons: vec![[false; 3]], inside: vec![false], last: 0, of: vec![0; 3] }
    }

    fn p(&self, i: usize) -> P2 {
        self.pts[i]
    }

    fn set_nbr(&mut self, t: usize, old: usize, new: usize) {
        if t == NONE {
            return;
        }
        for k in 0..3 {
            if self.nbr[t][k] == old {
                self.nbr[t][k] = new;
                return;
            }
        }
    }

    fn lay(&mut self, t: usize, v: [usize; 3]) {
        self.tri[t] = v;
        for k in v {
            if self.of.len() <= k {
                self.of.resize(k + 1, t);
            }
            self.of[k] = t;
        }
    }

    fn push(&mut self, v: [usize; 3], n: [usize; 3], c: [bool; 3]) -> usize {
        self.tri.push(v);
        self.lay(self.tri.len() - 1, v);
        self.nbr.push(n);
        self.cons.push(c);
        self.inside.push(false);
        self.tri.len() - 1
    }

    // the triangle holding q and where: (t, None) strictly inside, (t, Some(i)) on the edge
    // opposite vertex i
    fn locate(&mut self, q: P2) -> Option<(usize, Option<usize>)> {
        let mut t = self.last.min(self.tri.len() - 1);
        // the walk starts at the nearest of a few triangles spread over the list
        let n = self.tri.len();
        if n > int!(samples.along.mesh_locate) {
            let far = |t: usize| {
                let p = self.p(self.tri[t][0]);
                (p[0] - q[0]).powi(2) + (p[1] - q[1]).powi(2)
            };
            let mut best = far(t);
            let k = (n as f64).cbrt() as usize * 2;
            for i in 0..k {
                let s = i * n / k + (i * 7919 + n) % (n / k);
                if s < n && far(s) < best {
                    (best, t) = (far(s), s);
                }
            }
        }
        for _ in 0..(4 * self.tri.len() + 64) {
            let v = self.tri[t];
            let mut moved = false;
            let mut on = None;
            for i in 0..3 {
                let o = orient(self.p(v[(i + 1) % 3]), self.p(v[(i + 2) % 3]), q);
                if o < 0.0 {
                    let n = self.nbr[t][i];
                    if n == NONE {
                        break;
                    }
                    t = n;
                    moved = true;
                    break;
                }
                if o == 0.0 {
                    on = Some(i);
                }
            }
            if !moved {
                if (0..3).all(|i| orient(self.p(v[(i + 1) % 3]), self.p(v[(i + 2) % 3]), q) >= 0.0) {
                    self.last = t;
                    return Some((t, on));
                }
                break;
            }
        }
        // a walk that loops: look at every triangle
        for t in 0..self.tri.len() {
            let v = self.tri[t];
            let o: Vec<f64> = (0..3).map(|i| orient(self.p(v[(i + 1) % 3]), self.p(v[(i + 2) % 3]), q)).collect();
            if o.iter().all(|&x| x >= 0.0) {
                return Some((t, o.iter().position(|&x| x == 0.0)));
            }
        }
        None
    }

    /// add a point; its index, or None when it falls on an existing point or outside
    pub fn insert(&mut self, q: P2) -> Option<usize> {
        let (t, on) = self.locate(q)?;
        let v = self.tri[t];
        if v.iter().any(|&i| self.p(i) == q) {
            return None;
        }
        self.pts.push(q);
        let p = self.pts.len() - 1;
        match on {
            None => self.split3(t, p),
            Some(i) => self.split_edge(t, i, p),
        }
        Some(p)
    }

    // p strictly inside t
    fn split3(&mut self, t: usize, p: usize) {
        let [a, b, c] = self.tri[t];
        let [na, nb, nc] = self.nbr[t];
        let [ca, cb, cc] = self.cons[t];
        let inside = self.inside[t];
        let t1 = self.push([b, c, p], [NONE, t, na], [false, false, ca]);
        let t2 = self.push([c, a, p], [t, t1, nb], [false, false, cb]);
        self.nbr[t1][0] = t2;
        self.lay(t, [a, b, p]);
        self.nbr[t] = [t1, t2, nc];
        self.cons[t] = [false, false, cc];
        self.inside[t1] = inside;
        self.inside[t2] = inside;
        self.set_nbr(na, t, t1);
        self.set_nbr(nb, t, t2);
        self.legalize(t, 2);
        self.legalize(t1, 2);
        self.legalize(t2, 2);
    }

    // p on the edge opposite vertex i of t (that edge is never a constraint here)
    fn split_edge(&mut self, t: usize, i: usize, p: usize) {
        let v = self.tri[t];
        let (a, x, y) = (v[i], v[(i + 1) % 3], v[(i + 2) % 3]);
        let u = self.nbr[t][i];
        // t = [a, x, y]: opposite x is (y, a), opposite y is (a, x)
        let (n_ya, n_ax) = (self.nbr[t][(i + 1) % 3], self.nbr[t][(i + 2) % 3]);
        let (c_ya, c_ax) = (self.cons[t][(i + 1) % 3], self.cons[t][(i + 2) % 3]);
        let tin = self.inside[t];
        if u == NONE {
            // on the outer hull: only two triangles
            let t1 = self.push([a, p, y], [NONE, n_ya, t], [false, c_ya, false]);
            self.lay(t, [a, x, p]);
            self.nbr[t] = [NONE, t1, n_ax];
            self.cons[t] = [false, false, c_ax];
            self.inside[t1] = tin;
            self.set_nbr(n_ya, t, t1);
            self.legalize(t, 0);
            self.legalize(t1, 0);
            return;
        }
        let w = self.tri[u];
        let j = (0..3).find(|&k| w[k] != x && w[k] != y).unwrap_or(0);
        let b = w[j];
        // u = [b, y, x]: opposite y is (x, b), opposite x is (b, y)
        let (n_xb, n_by) = (self.nbr[u][(j + 1) % 3], self.nbr[u][(j + 2) % 3]);
        let (c_xb, c_by) = (self.cons[u][(j + 1) % 3], self.cons[u][(j + 2) % 3]);
        let uin = self.inside[u];
        // t0 = [a, x, p], t1 = [a, p, y], u0 = [b, y, p], u1 = [b, p, x]
        let t1 = self.push([a, p, y], [NONE; 3], [false; 3]);
        let u1 = self.push([b, p, x], [NONE; 3], [false; 3]);
        self.lay(t, [a, x, p]);
        self.nbr[t] = [u1, t1, n_ax];
        self.cons[t] = [false, false, c_ax];
        self.nbr[t1] = [u, n_ya, t];
        self.cons[t1] = [false, c_ya, false];
        self.lay(u, [b, y, p]);
        self.nbr[u] = [t1, u1, n_by];
        self.cons[u] = [false, false, c_by];
        self.nbr[u1] = [t, n_xb, u];
        self.cons[u1] = [false, c_xb, false];
        self.inside[t1] = tin;
        self.inside[u1] = uin;
        self.set_nbr(n_ya, t, t1);
        self.set_nbr(n_xb, u, u1);
        self.legalize(t, 2);
        self.legalize(t1, 1);
        self.legalize(u, 2);
        self.legalize(u1, 1);
    }

    // flip the edge opposite vertex i of t; returns the two new triangles (t keeps vertex
    // t[i] = p: t' = [p, x, q], u' = [p, q, y])
    fn flip(&mut self, t: usize, i: usize) -> Option<(usize, usize)> {
        let u = self.nbr[t][i];
        if u == NONE {
            return None;
        }
        let v = self.tri[t];
        let (p, x, y) = (v[i], v[(i + 1) % 3], v[(i + 2) % 3]);
        let w = self.tri[u];
        let j = (0..3).find(|&k| w[k] != x && w[k] != y)?;
        let q = w[j];
        // t: opposite x (y, p) -> A, opposite y (p, x) -> B; u = [q, y, x]: opposite y (x, q)
        // -> C, opposite x (q, y) -> D
        let (na, ca) = (self.nbr[t][(i + 1) % 3], self.cons[t][(i + 1) % 3]);
        let (nb, cb) = (self.nbr[t][(i + 2) % 3], self.cons[t][(i + 2) % 3]);
        let (nc, cc) = (self.nbr[u][(j + 1) % 3], self.cons[u][(j + 1) % 3]);
        let (nd, cd) = (self.nbr[u][(j + 2) % 3], self.cons[u][(j + 2) % 3]);
        self.lay(t, [p, x, q]);
        self.nbr[t] = [nc, u, nb];
        self.cons[t] = [cc, false, cb];
        self.lay(u, [p, q, y]);
        self.nbr[u] = [nd, na, t];
        self.cons[u] = [cd, ca, false];
        self.set_nbr(nc, u, t);
        self.set_nbr(na, t, u);
        Some((t, u))
    }

    // make the edge opposite vertex i of t (the new point) Delaunay, flipping as needed
    fn legalize(&mut self, t: usize, i: usize) {
        let mut stack = vec![(t, i)];
        let mut guard = 0usize;
        while let Some((t, i)) = stack.pop() {
            guard += 1;
            if guard > int!(steps.retries.mesh_legalize) {
                return;
            }
            let u = self.nbr[t][i];
            if u == NONE || self.cons[t][i] {
                continue;
            }
            let v = self.tri[t];
            let (x, y) = (v[(i + 1) % 3], v[(i + 2) % 3]);
            let w = self.tri[u];
            let Some(j) = (0..3).find(|&k| w[k] != x && w[k] != y) else { continue };
            // only where the two new triangles are proper ones: rounding in `incircle` must not turn one over
            let (p, q) = (self.p(v[i]), self.p(w[j]));
            let proper = orient(p, self.p(x), q) > 0.0 && orient(p, q, self.p(y)) > 0.0;
            if proper && incircle(self.p(v[0]), self.p(v[1]), self.p(v[2]), self.p(w[j])) > 0.0 {
                if let Some((t2, u2)) = self.flip(t, i) {
                    stack.push((t2, 0));
                    stack.push((u2, 0));
                }
            }
        }
    }

    // the triangle and slot of the edge a-b, if it exists
    fn find_edge(&self, a: usize, b: usize) -> Option<(usize, usize)> {
        // round the point a from one of its triangles
        let slot = |t: usize| self.tri[t].iter().position(|&x| x == a);
        let start = self.of[a];
        if slot(start).is_some() {
            let mut t = start;
            for _ in 0..self.tri.len() {
                let Some(k) = slot(t) else { break };
                if self.tri[t][(k + 1) % 3] == b {
                    return Some((t, (k + 2) % 3));
                }
                // across the side from a to the third corner
                t = self.nbr[t][(k + 1) % 3];
                if t == start {
                    return None;
                }
                if t == NONE {
                    break;
                }
            }
        }
        // a point of the outer hull: every triangle
        for (t, v) in self.tri.iter().enumerate() {
            for i in 0..3 {
                if v[(i + 1) % 3] == a && v[(i + 2) % 3] == b {
                    return Some((t, i));
                }
            }
        }
        None
    }

    /// make the segment a-b an edge and mark it as a constraint; false when that fails (a
    /// point lies on the segment, or the cavity cannot be closed)
    pub fn constrain(&mut self, a: usize, b: usize) -> bool {
        if let Some((t, i)) = self.find_edge(a, b).or_else(|| self.find_edge(b, a)) {
            self.mark(t, i);
            return true;
        }
        let (pa, pb) = (self.p(a), self.p(b));
        // the triangles the segment passes through: an edge of theirs is crossed properly
        let mut gone = vec![false; self.tri.len()];
        let mut any = false;
        for t in 0..self.tri.len() {
            let v = self.tri[t];
            for i in 0..3 {
                let (x, y) = (v[(i + 1) % 3], v[(i + 2) % 3]);
                if x == a || x == b || y == a || y == b {
                    continue;
                }
                let (px, py) = (self.p(x), self.p(y));
                let (o1, o2) = (orient(pa, pb, px), orient(pa, pb, py));
                let (o3, o4) = (orient(px, py, pa), orient(px, py, pb));
                if (o1 > 0.0) != (o2 > 0.0) && (o3 > 0.0) != (o4 > 0.0) && o3 != 0.0 && o4 != 0.0 {
                    if o1 == 0.0 || o2 == 0.0 {
                        // a point on the segment
                        return false;
                    }
                    if self.cons[t][i] {
                        // two constraints cross
                        return false;
                    }
                    gone[t] = true;
                    any = true;
                }
            }
        }
        if !any {
            return false;
        }
        // the boundary of the cavity: edges of gone triangles whose other side stays
        let mut border: std::collections::HashMap<(usize, usize), (usize, bool)> = std::collections::HashMap::new();
        let mut next: std::collections::HashMap<usize, usize> = std::collections::HashMap::new();
        let mut slots: Vec<usize> = Vec::new();
        for t in 0..self.tri.len() {
            if !gone[t] {
                continue;
            }
            slots.push(t);
            let v = self.tri[t];
            for i in 0..3 {
                let (x, y) = (v[(i + 1) % 3], v[(i + 2) % 3]);
                let u = self.nbr[t][i];
                if u != NONE && gone[u] {
                    continue;
                }
                border.insert((x, y), (u, self.cons[t][i]));
                if next.insert(x, y).is_some() {
                    return false;
                }
            }
        }
        // walk the border from a to b and from b to a: the two sides of the segment
        let walk = |from: usize, to: usize| -> Option<Vec<usize>> {
            let mut out = vec![from];
            let mut cur = from;
            for _ in 0..=next.len() {
                cur = *next.get(&cur)?;
                out.push(cur);
                if cur == to {
                    return Some(out);
                }
            }
            None
        };
        let (Some(s1), Some(s2)) = (walk(a, b), walk(b, a)) else { return false };
        if s1.len() + s2.len() - 2 != next.len() {
            return false;
        }
        // triangulate both sides (each a polygon closed by the segment)
        let mut made: Vec<[usize; 3]> = Vec::new();
        for side in [&s1, &s2] {
            if !self.pseudo(side, &mut made) {
                return false;
            }
        }
        if made.len() != slots.len() {
            return false;
        }
        // put the new triangles into the slots of the gone ones and link them
        let mut own: std::collections::HashMap<(usize, usize), (usize, usize)> = std::collections::HashMap::new();
        for (k, tri) in made.iter().enumerate() {
            let t = slots[k];
            self.lay(t, *tri);
            self.nbr[t] = [NONE; 3];
            self.cons[t] = [false; 3];
            for i in 0..3 {
                own.insert((tri[(i + 1) % 3], tri[(i + 2) % 3]), (t, i));
            }
        }
        for k in 0..made.len() {
            let t = slots[k];
            let tri = made[k];
            for i in 0..3 {
                let (x, y) = (tri[(i + 1) % 3], tri[(i + 2) % 3]);
                if let Some(&(u, _)) = own.get(&(y, x)) {
                    self.nbr[t][i] = u;
                    self.cons[t][i] = (x == a && y == b) || (x == b && y == a);
                } else if let Some(&(u, c)) = border.get(&(x, y)) {
                    self.nbr[t][i] = u;
                    self.cons[t][i] = c;
                    if u != NONE {
                        let w = self.tri[u];
                        for j in 0..3 {
                            if w[(j + 1) % 3] == y && w[(j + 2) % 3] == x {
                                self.nbr[u][j] = t;
                            }
                        }
                    }
                } else {
                    return false;
                }
            }
        }
        true
    }

    fn mark(&mut self, t: usize, i: usize) {
        self.cons[t][i] = true;
        let u = self.nbr[t][i];
        if u != NONE {
            for k in 0..3 {
                if self.nbr[u][k] == t {
                    self.cons[u][k] = true;
                }
            }
        }
    }

    // triangulate the polygon side[0] .. side[n-1] closed by the segment from its last point
    // back to its first (Delaunay within the polygon); false when a triangle would be flat
    fn pseudo(&self, side: &[usize], out: &mut Vec<[usize; 3]>) -> bool {
        if side.len() < 3 {
            return true;
        }
        let (a, b) = (side[0], side[side.len() - 1]);
        // the point c of the chain whose circle with a, b holds no other chain point
        let mut c = 1;
        for k in 2..side.len() - 1 {
            let (pa, pb, pc) = (self.p(a), self.p(b), self.p(side[c]));
            let (pa, pb) = if orient(pa, pb, pc) > 0.0 { (pa, pb) } else { (pb, pa) };
            if incircle(pa, pb, pc, self.p(side[k])) > 0.0 {
                c = k;
            }
        }
        let tri = if orient(self.p(a), self.p(b), self.p(side[c])) > 0.0 { [a, b, side[c]] } else { [b, a, side[c]] };
        if orient(self.p(tri[0]), self.p(tri[1]), self.p(tri[2])) <= 0.0 {
            return false;
        }
        out.push(tri);
        self.pseudo(&side[..=c], out) && self.pseudo(&side[c..], out)
    }

    /// mark the triangles inside the region: parity of constrained edges crossed from the
    /// big starting triangle's corners
    pub fn classify(&mut self) {
        let n = self.tri.len();
        let mut depth = vec![usize::MAX; n];
        let mut queue = std::collections::VecDeque::new();
        for t in 0..n {
            if self.tri[t].iter().any(|&v| v < 3) {
                depth[t] = 0;
                queue.push_back(t);
            }
        }
        while let Some(t) = queue.pop_front() {
            for i in 0..3 {
                let u = self.nbr[t][i];
                // the smallest number of crossings counts: a slit (a constraint with the region on
                // both sides) is walked round, not crossed
                if u == NONE || depth[u] <= depth[t] + self.cons[t][i] as usize {
                    continue;
                }
                depth[u] = depth[t] + self.cons[t][i] as usize;
                if self.cons[t][i] {
                    queue.push_back(u);
                } else {
                    queue.push_front(u);
                }
            }
        }
        for t in 0..n {
            self.inside[t] = depth[t] != usize::MAX && depth[t] % 2 == 1;
        }
    }

    /// put a new point at the centroid of triangle t (inside the region only); its index
    pub fn insert_centroid(&mut self, t: usize) -> Option<usize> {
        let v = self.tri[t];
        let c = [(self.p(v[0])[0] + self.p(v[1])[0] + self.p(v[2])[0]) / 3.0, (self.p(v[0])[1] + self.p(v[1])[1] + self.p(v[2])[1]) / 3.0];
        if orient(self.p(v[0]), self.p(v[1]), c) <= 0.0 || orient(self.p(v[1]), self.p(v[2]), c) <= 0.0 || orient(self.p(v[2]), self.p(v[0]), c) <= 0.0 {
            return None;
        }
        self.pts.push(c);
        let p = self.pts.len() - 1;
        self.split3(t, p);
        Some(p)
    }

    /// `insert` for a point inside the region (after `classify`) that stays `room` away from the corners of the triangle it
    /// falls into and half of that from its constraints; None: it does not, nothing is added
    pub fn insert_inside(&mut self, q: P2, room: f64) -> Option<usize> {
        let (t, _) = self.locate(q)?;
        if !self.inside[t] {
            return None;
        }
        let v = self.tri[t];
        for i in 0..3 {
            let (a, b, c) = (self.p(v[i]), self.p(v[(i + 1) % 3]), self.p(v[(i + 2) % 3]));
            if plane::len(plane::sub(a, q)) < room {
                return None;
            }
            if self.cons[t][i] && orient(b, c, q) <= num!(relative.factor_on_tolerance.mesh_insert_inside) * room * plane::len(plane::sub(b, c)) {
                return None;
            }
        }
        self.insert(q)
    }

    /// is the edge opposite vertex i of t a constraint
    pub fn constrained(&self, t: usize, i: usize) -> bool {
        self.cons[t][i]
    }

    pub fn area2(&self, t: usize) -> f64 {
        let v = self.tri[t];
        orient(self.p(v[0]), self.p(v[1]), self.p(v[2]))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    impl Cdt {
        // every neighbour link is mutual and every triangle counter-clockwise
        pub(super) fn consistent(&self) -> Result<(), String> {
            for t in 0..self.tri.len() {
                let v = self.tri[t];
                if orient(self.p(v[0]), self.p(v[1]), self.p(v[2])) <= 0.0 {
                    return Err(format!("triangle {} not counter-clockwise", t));
                }
                for i in 0..3 {
                    let u = self.nbr[t][i];
                    if u == NONE {
                        continue;
                    }
                    let (x, y) = (v[(i + 1) % 3], v[(i + 2) % 3]);
                    let w = self.tri[u];
                    let back = (0..3).find(|&k| w[(k + 1) % 3] == y && w[(k + 2) % 3] == x);
                    match back {
                        Some(k) if self.nbr[u][k] == t && self.cons[u][k] == self.cons[t][i] => {}
                        _ => return Err(format!("link {} {} not mutual", t, i)),
                    }
                }
            }
            Ok(())
        }
    }

    struct Rng(u64);
    impl Rng {
        fn next(&mut self) -> f64 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            (self.0 >> 11) as f64 / (1u64 << 53) as f64
        }
    }

    #[test]
    fn the_side_of_a_line_is_right_for_points_a_hair_off_it() {
        let next = |x: f64, k: i64| f64::from_bits((x.to_bits() as i64 + k) as u64);
        for i in 0..50 {
            let (a, b) = ([0.1 + i as f64, 1000.3], [7.7 + i as f64, 1000.3 + 7.6 * 0.5]);
            // the middle in whole numbers of 2^-60 decides
            for k in -5i64..=5 {
                let c = [(a[0] + b[0]) / 2.0, next((a[1] + b[1]) / 2.0, k)];
                let big = |x: f64| (x * 2f64.powi(42)) as i128;
                let (p, q, r) = ([big(a[0]), big(a[1])], [big(b[0]), big(b[1])], [big(c[0]), big(c[1])]);
                let want = (q[0] - p[0]) * (r[1] - p[1]) - (q[1] - p[1]) * (r[0] - p[0]);
                // (the numbers here are whole multiples of 2^-42 or finer ones, left out then)
                if [a[0], b[0], c[0], a[1], b[1], c[1]].iter().all(|x| (x * 2f64.powi(42)).fract() == 0.0) {
                    assert_eq!(orient(a, b, c).partial_cmp(&0.0), want.partial_cmp(&0), "{:?} {:?} {:?}", a, b, c);
                }
                assert_eq!(orient(a, b, c) > 0.0, orient(b, c, a) > 0.0);
                assert_eq!(orient(a, b, c) > 0.0, orient(b, a, c) < 0.0);
            }
        }
        assert_eq!(orient([0.0, 0.0], [1e-9, 1e-9], [1e9, 1e9]), 0.0);
        assert!(orient([0.0, 0.0], [1e-9, 1e-9], [1e9, next(1e9, 1)]) > 0.0);
    }

    #[test]
    fn random_points_keep_a_sound_triangulation() {
        let mut r = Rng(12345);
        for round in 0..20 {
            let mut c = Cdt::new([0.0, 0.0], [1.0, 1.0]);
            for k in 0..300 {
                // some on a grid (collinear, on edges), some random
                let q = if k % 3 == 0 { [(k % 17) as f64 / 16.0, (k / 17) as f64 / 16.0] } else { [r.next(), r.next()] };
                c.insert(q);
                if let Err(e) = c.consistent() {
                    panic!("round {} point {}: {}", round, k, e);
                }
            }
        }
    }

    #[test]
    fn a_polygon_with_a_hole_is_recovered() {
        let mut r = Rng(777);
        for _ in 0..20 {
            let mut c = Cdt::new([-2.0, -2.0], [2.0, 2.0]);
            // a star-shaped outline and a square hole
            let n = 40;
            let mut outer = Vec::new();
            for k in 0..n {
                let a = std::f64::consts::TAU * k as f64 / n as f64;
                let rad = 1.0 + 0.5 * r.next();
                outer.push(c.insert([rad * a.cos(), rad * a.sin()]).unwrap());
            }
            let hole: Vec<usize> = [[-0.3, -0.3], [-0.3, 0.3], [0.3, 0.3], [0.3, -0.3]].iter().map(|q| c.insert(*q).unwrap()).collect();
            for _ in 0..50 {
                c.insert([r.next() * 0.2 + 0.5, r.next() * 0.2]);
            }
            for l in [&outer, &hole] {
                for k in 0..l.len() {
                    assert!(c.constrain(l[k], l[(k + 1) % l.len()]));
                    c.consistent().unwrap();
                }
            }
            c.classify();
            let area: f64 = (0..c.tri.len()).filter(|&t| c.inside[t]).map(|t| c.area2(t) / 2.0).sum();
            let mut want = 0.0;
            for k in 0..n {
                let (a, b) = (c.pts[outer[k]], c.pts[outer[(k + 1) % n]]);
                want += (a[0] * b[1] - b[0] * a[1]) / 2.0;
            }
            want -= 0.36;
            assert!((area - want).abs() < 1e-9, "{} {}", area, want);
        }
    }
}

#[cfg(test)]
mod debug_face {
    use super::*;
    #[test]
    fn replay_dumped_face() {
        let Some(path) = std::env::var_os("CDT_REPLAY") else { return };
        let text = std::fs::read_to_string(path).unwrap();
        // a tiny parser of [[[x,y],...],...]
        let nums: Vec<f64> = text.split(|c: char| c == '[' || c == ']' || c == ',').filter(|s| !s.trim().is_empty()).map(|s| s.trim().parse().unwrap()).collect();
        let mut loops: Vec<Vec<P2>> = Vec::new();
        let mut depth = 0;
        let mut cur: Vec<P2> = Vec::new();
        let mut k = 0;
        let mut pending: Vec<f64> = Vec::new();
        for ch in text.chars() {
            match ch {
                '[' => depth += 1,
                ']' => {
                    if depth == 3 {
                        cur.push([nums[k], nums[k + 1]]);
                        k += 2;
                    } else if depth == 2 {
                        loops.push(std::mem::take(&mut cur));
                    }
                    depth -= 1;
                }
                _ => {}
            }
        }
        let _ = &mut pending;
        let (mut lo, mut hi) = ([f64::MAX; 2], [f64::MIN; 2]);
        for q in loops.iter().flatten() {
            lo = [lo[0].min(q[0]), lo[1].min(q[1])];
            hi = [hi[0].max(q[0]), hi[1].max(q[1])];
        }
        let mut c = Cdt::new(lo, hi);
        let mut ix: Vec<Vec<usize>> = Vec::new();
        for l in &loops {
            let mut v = Vec::new();
            for q in l {
                match c.insert(*q) {
                    Some(k) => v.push(k),
                    None => {
                        eprintln!("insert of {:?} failed; points so far {}; consistent {:?}", q, c.pts.len(), c.consistent());
                        let dup = c.pts.iter().position(|p| p == q);
                        eprintln!("same point already: {:?}", dup);
                        panic!("insert");
                    }
                }
                if let Err(e) = c.consistent() {
                    panic!("after inserting {:?}: {}", q, e);
                }
            }
            ix.push(v);
        }
        for (li, l) in ix.iter().enumerate() {
            for k in 0..l.len() {
                let (a, b) = (l[k], l[(k + 1) % l.len()]);
                if !c.constrain(a, b) {
                    let (pa, pb) = (c.p(a), c.p(b));
                    eprintln!("loop {} seg {}: {:?} {:?}", li, k, pa, pb);
                    for t in 0..c.tri.len() {
                        let v = c.tri[t];
                        for i in 0..3 {
                            let (x, y) = (v[(i + 1) % 3], v[(i + 2) % 3]);
                            if x > y || x == a || y == a || x == b || y == b {
                                continue;
                            }
                            let (px, py) = (c.p(x), c.p(y));
                            let (o1, o2, o3, o4) = (orient(pa, pb, px), orient(pa, pb, py), orient(px, py, pa), orient(px, py, pb));
                            if (o1 > 0.0) != (o2 > 0.0) && (o3 > 0.0) != (o4 > 0.0) {
                                eprintln!("  crossing edge {:?}-{:?} {:?} {:?} o {:e} {:e} {:e} {:e} cons {}", x, y, px, py, o1, o2, o3, o4, c.cons[t][i]);
                            }
                        }
                    }
                    panic!("failed");
                }
            }
        }
    }
}
