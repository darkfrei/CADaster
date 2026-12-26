//! Which place of a net is the nearest: a tree of boxes over the triangles; how far two nets are apart, and how far one of them lies
//! off the other.
use crate::model::Vec3;
use crate::net::Net;
use std::collections::HashMap;

fn sub(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn on(a: Vec3, b: Vec3, k: f64) -> Vec3 {
    [a[0] + b[0] * k, a[1] + b[1] * k, a[2] + b[2] * k]
}
fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn dot(a: Vec3, b: Vec3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// triangles in the last boxes
const LEAF: usize = 4;

struct Box3 {
    lo: Vec3,
    hi: Vec3,
    /// a last box: its triangles `order[from..to]`; else its two halves are the boxes `from` and `to`
    from: u32,
    to: u32,
    last: bool,
}

/// a net with its tree
pub struct NetTree {
    pub net: Net,
    boxes: Vec<Box3>,
    order: Vec<u32>,
    /// the directions out of the material at the corners and along the sides (weighted by the angles: whether a point lies inside
    /// is right with them also where the nearest place is a corner or a side)
    corner_out: Vec<Vec3>,
    side_out: HashMap<(u32, u32), Vec3>,
    pub closed: bool,
}

/// a nearest place: how far, where, on which triangle, and in which part of it (a corner, a side, or inside: 0..2, 3..5, 6)
#[derive(Clone, Copy, Debug)]
pub struct NetPlace {
    pub far: f64,
    pub at: Vec3,
    pub triangle: u32,
    pub part: u8,
}

/// the two nearest places of two nets
#[derive(Clone, Copy, Debug)]
pub struct NetPair {
    pub far: f64,
    pub at: [Vec3; 2],
    pub triangles: [u32; 2],
}

/// how far the places of one net lie off another one
#[derive(Clone, Debug)]
pub struct NetOff {
    /// how many places were looked at
    pub places: usize,
    pub mean: f64,
    /// the root of the mean square
    pub rms: f64,
    /// the farthest place: how far, where, and the place of the other net nearest to it
    pub most: (f64, Vec3, Vec3),
    /// the same of what lies outside the other net and of what lies inside it; None: nothing does, or the other one is not closed
    pub outside: Option<(f64, Vec3, Vec3)>,
    pub inside: Option<(f64, Vec3, Vec3)>,
    /// which part of the area lies farther off than was asked, 0 to 1
    pub over: f64,
}

/// the nearest point of a triangle and in which part of it that lies
fn on_triangle([a, b, c]: [Vec3; 3], p: Vec3) -> (Vec3, u8) {
    let (ab, ac, ap) = (sub(b, a), sub(c, a), sub(p, a));
    let (d1, d2) = (dot(ab, ap), dot(ac, ap));
    if d1 <= 0.0 && d2 <= 0.0 {
        return (a, 0);
    }
    let bp = sub(p, b);
    let (d3, d4) = (dot(ab, bp), dot(ac, bp));
    if d3 >= 0.0 && d4 <= d3 {
        return (b, 1);
    }
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 && d1 > d3 {
        return (on(a, ab, d1 / (d1 - d3)), 3);
    }
    let cp = sub(p, c);
    let (d5, d6) = (dot(ab, cp), dot(ac, cp));
    if d6 >= 0.0 && d5 <= d6 {
        return (c, 2);
    }
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 && d2 > d6 {
        return (on(a, ac, d2 / (d2 - d6)), 5);
    }
    let va = d3 * d6 - d5 * d4;
    if va <= 0.0 && d4 - d3 >= 0.0 && d5 - d6 >= 0.0 && (d4 - d3) + (d5 - d6) > 0.0 {
        return (on(b, sub(c, b), (d4 - d3) / ((d4 - d3) + (d5 - d6))), 4);
    }
    let all = va + vb + vc;
    if !(all > 0.0) {
        return (a, 0);
    }
    (on(on(a, ab, vb / all), ac, vc / all), 6)
}

// the nearest points of two straight pieces
fn of_pieces(p: Vec3, q: Vec3, r: Vec3, s: Vec3) -> (Vec3, Vec3) {
    let (d, e, w) = (sub(q, p), sub(s, r), sub(p, r));
    let (a, b, c, f, g) = (dot(d, d), dot(d, e), dot(e, e), dot(d, w), dot(e, w));
    let den = a * c - b * b;
    let mut t = if den > 0.0 { ((b * g - c * f) / den).clamp(0.0, 1.0) } else { 0.0 };
    let mut u = if c > 0.0 { (b * t + g) / c } else { 0.0 };
    if !(0.0..=1.0).contains(&u) {
        u = u.clamp(0.0, 1.0);
        t = if a > 0.0 { ((b * u - f) / a).clamp(0.0, 1.0) } else { 0.0 };
    }
    (on(p, d, t), on(r, e, u))
}

// where the piece p q goes through a triangle
fn through([a, b, c]: [Vec3; 3], p: Vec3, q: Vec3) -> Option<Vec3> {
    let n = cross(sub(b, a), sub(c, a));
    let (h, k) = (dot(sub(p, a), n), dot(sub(q, a), n));
    if h == k || (h > 0.0) == (k > 0.0) && h != 0.0 && k != 0.0 {
        return None;
    }
    let x = on(p, sub(q, p), h / (h - k));
    [(a, b), (b, c), (c, a)].iter().all(|(u, v)| dot(cross(sub(*v, *u), sub(x, *u)), n) >= 0.0).then_some(x)
}

fn of_triangles(s: [Vec3; 3], t: [Vec3; 3]) -> (f64, [Vec3; 2]) {
    for k in 0..3 {
        if let Some(x) = through(t, s[k], s[(k + 1) % 3]).or_else(|| through(s, t[k], t[(k + 1) % 3])) {
            return (0.0, [x, x]);
        }
    }
    let mut best = (f64::MAX, [s[0], t[0]]);
    let mut take = |a: Vec3, b: Vec3| {
        let d = sub(a, b);
        if dot(d, d) < best.0 {
            best = (dot(d, d), [a, b]);
        }
    };
    for k in 0..3 {
        take(s[k], on_triangle(t, s[k]).0);
        take(on_triangle(s, t[k]).0, t[k]);
        for j in 0..3 {
            let (a, b) = of_pieces(s[k], s[(k + 1) % 3], t[j], t[(j + 1) % 3]);
            take(a, b);
        }
    }
    (best.0.sqrt(), best.1)
}

impl NetTree {
    pub fn new(net: Net) -> NetTree {
        let mid: Vec<Vec3> = (0..net.triangles.len()).map(|t| net.corners(t)).map(|c| [0, 1, 2].map(|k| c[0][k] + c[1][k] + c[2][k])).collect();
        let mut t = NetTree { boxes: vec![], order: (0..net.triangles.len() as u32).collect(), corner_out: vec![[0.0; 3]; net.points.len()], side_out: HashMap::new(), closed: !net.triangles.is_empty() && net.open_sides() == 0, net };
        if !t.order.is_empty() {
            t.grow(0, t.order.len(), &mid);
        }
        for k in 0..t.net.triangles.len() {
            let c = t.net.corners(k);
            let n = cross(sub(c[1], c[0]), sub(c[2], c[0]));
            let l = dot(n, n).sqrt();
            if l == 0.0 {
                continue;
            }
            let (n, ids) = (n.map(|v| v / l), t.net.triangles[k]);
            for i in 0..3 {
                let (u, v) = (sub(c[(i + 1) % 3], c[i]), sub(c[(i + 2) % 3], c[i]));
                let turn = { let x = cross(u, v); dot(x, x).sqrt().atan2(dot(u, v)) };
                t.corner_out[ids[i] as usize] = on(t.corner_out[ids[i] as usize], n, turn);
                let (a, b) = (ids[i], ids[(i + 1) % 3]);
                let side = t.side_out.entry((a.min(b), a.max(b))).or_insert([0.0; 3]);
                *side = on(*side, n, 1.0);
            }
        }
        t
    }

    fn grow(&mut self, from: usize, to: usize, mid: &[Vec3]) -> u32 {
        let (mut lo, mut hi, mut ml, mut mh) = ([f64::MAX; 3], [f64::MIN; 3], [f64::MAX; 3], [f64::MIN; 3]);
        for &t in &self.order[from..to] {
            for p in self.net.corners(t as usize) {
                (0..3).for_each(|k| (lo[k], hi[k]) = (lo[k].min(p[k]), hi[k].max(p[k])));
            }
            (0..3).for_each(|k| (ml[k], mh[k]) = (ml[k].min(mid[t as usize][k]), mh[k].max(mid[t as usize][k])));
        }
        let me = self.boxes.len();
        self.boxes.push(Box3 { lo, hi, from: from as u32, to: to as u32, last: true });
        if to - from > LEAF {
            let k = (0..3).max_by(|a, b| (mh[*a] - ml[*a]).total_cmp(&(mh[*b] - ml[*b]))).unwrap_or(0);
            let half = (to - from) / 2;
            self.order[from..to].select_nth_unstable_by(half, |a, b| mid[*a as usize][k].total_cmp(&mid[*b as usize][k]));
            let a = self.grow(from, from + half, mid);
            let b = self.grow(from + half, to, mid);
            (self.boxes[me].from, self.boxes[me].to, self.boxes[me].last) = (a, b, false);
        }
        me as u32
    }

    /// the nearest place of the net to a point
    pub fn nearest(&self, p: Vec3) -> Option<NetPlace> {
        let off = |b: &Box3| (0..3).map(|k| (b.lo[k] - p[k]).max(p[k] - b.hi[k]).max(0.0)).map(|v| v * v).sum::<f64>();
        let mut best: Option<NetPlace> = None;
        let mut most = f64::MAX;
        let mut open = vec![(off(self.boxes.first()?), 0u32)];
        while let Some((d, i)) = open.pop() {
            if d >= most {
                continue;
            }
            let b = &self.boxes[i as usize];
            if b.last {
                for &t in &self.order[b.from as usize..b.to as usize] {
                    let (at, part) = on_triangle(self.net.corners(t as usize), p);
                    let v = sub(p, at);
                    if dot(v, v) < most {
                        most = dot(v, v);
                        best = Some(NetPlace { far: most.sqrt(), at, triangle: t, part });
                    }
                }
                continue;
            }
            let (x, y) = ((off(&self.boxes[b.from as usize]), b.from), (off(&self.boxes[b.to as usize]), b.to));
            open.extend(if x.0 < y.0 { [y, x] } else { [x, y] });
        }
        best
    }

    /// does a point lie outside the material, seen from its nearest place (only for a closed net)
    pub fn outside(&self, p: Vec3, near: &NetPlace) -> bool {
        let t = self.net.triangles[near.triangle as usize];
        let n = match near.part {
            k @ 0..=2 => self.corner_out[t[k as usize] as usize],
            k @ 3..=5 => {
                let (a, b) = (t[k as usize - 3], t[(k as usize - 2) % 3]);
                self.side_out.get(&(a.min(b), a.max(b))).copied().unwrap_or([0.0; 3])
            }
            _ => { let [a, b, c] = self.net.corners(near.triangle as usize); cross(sub(b, a), sub(c, a)) }
        };
        dot(sub(p, near.at), n) >= 0.0
    }

    /// the nearest places of two nets; `far` is 0 where they meet or run through each other
    pub fn nearest_pair(&self, other: &NetTree) -> Option<NetPair> {
        let off = |a: &Box3, b: &Box3| (0..3).map(|k| (a.lo[k] - b.hi[k]).max(b.lo[k] - a.hi[k]).max(0.0)).map(|v| v * v).sum::<f64>().sqrt();
        let size = |b: &Box3| (0..3).map(|k| b.hi[k] - b.lo[k]).sum::<f64>();
        let mut best: Option<NetPair> = None;
        let mut most = f64::MAX;
        let mut open = vec![(off(self.boxes.first()?, other.boxes.first()?), 0u32, 0u32)];
        while let Some((d, i, j)) = open.pop() {
            if d >= most {
                continue;
            }
            let (a, b) = (&self.boxes[i as usize], &other.boxes[j as usize]);
            if a.last && b.last {
                for &s in &self.order[a.from as usize..a.to as usize] {
                    for &t in &other.order[b.from as usize..b.to as usize] {
                        let (far, at) = of_triangles(self.net.corners(s as usize), other.net.corners(t as usize));
                        if far < most {
                            most = far;
                            best = Some(NetPair { far, at, triangles: [s, t] });
                        }
                    }
                }
                continue;
            }
            let split_a = b.last || (!a.last && size(a) >= size(b));
            let two = if split_a { [(a.from, j), (a.to, j)] } else { [(i, b.from), (i, b.to)] };
            let mut two = two.map(|(i, j)| (off(&self.boxes[i as usize], &other.boxes[j as usize]), i, j));
            if two[0].0 < two[1].0 {
                two.swap(0, 1);
            }
            open.extend(two);
        }
        best
    }

    /// the nearest pair of every two groups of triangles that come nearer to each other than `reach` (`group`: a number for a triangle of this
    /// net and one for a triangle of the other: the faces they belong to), the nearest first
    pub fn near_pairs(&self, other: &NetTree, reach: f64, group: &dyn Fn(u32, u32) -> (u32, u32)) -> Vec<NetPair> {
        let off = |a: &Box3, b: &Box3| (0..3).map(|k| (a.lo[k] - b.hi[k]).max(b.lo[k] - a.hi[k]).max(0.0)).map(|v| v * v).sum::<f64>().sqrt();
        let size = |b: &Box3| (0..3).map(|k| b.hi[k] - b.lo[k]).sum::<f64>();
        let mut found: HashMap<(u32, u32), NetPair> = HashMap::new();
        let mut open = if self.boxes.is_empty() || other.boxes.is_empty() { vec![] } else { vec![(0u32, 0u32)] };
        while let Some((i, j)) = open.pop() {
            let (a, b) = (&self.boxes[i as usize], &other.boxes[j as usize]);
            if off(a, b) > reach {
                continue;
            }
            if a.last && b.last {
                for &s in &self.order[a.from as usize..a.to as usize] {
                    for &t in &other.order[b.from as usize..b.to as usize] {
                        let (far, at) = of_triangles(self.net.corners(s as usize), other.net.corners(t as usize));
                        let e = NetPair { far, at, triangles: [s, t] };
                        if far <= reach {
                            found.entry(group(s, t)).and_modify(|x| if far < x.far { *x = e }).or_insert(e);
                        }
                    }
                }
            } else if b.last || (!a.last && size(a) >= size(b)) {
                open.extend([(a.from, j), (a.to, j)]);
            } else {
                open.extend([(i, b.from), (i, b.to)]);
            }
        }
        let mut out: Vec<((u32, u32), NetPair)> = found.into_iter().collect();
        out.sort_by(|a, b| a.1.far.total_cmp(&b.1.far).then(a.0.cmp(&b.0)));
        out.into_iter().map(|x| x.1).collect()
    }

    /// about `count` places, spread evenly over the area of the net
    pub fn spread(&self, count: usize) -> Vec<Vec3> {
        let area: Vec<f64> = (0..self.net.triangles.len()).map(|t| self.net.corners(t)).map(|[a, b, c]| { let n = cross(sub(b, a), sub(c, a)); dot(n, n).sqrt() }).collect();
        let step = area.iter().sum::<f64>() / count.max(1) as f64;
        if !(step > 0.0) {
            return vec![];
        }
        // (the two irrational steps of the plastic number: evenly spread, and the same places every time)
        let mut out = Vec::with_capacity(count);
        let (mut sum, mut next) = (0.0, 0.5 * step);
        for (t, a) in area.iter().enumerate() {
            sum += a;
            while next < sum {
                let n = out.len() as f64;
                let (mut u, mut v) = ((n * 0.754_877_666_246_692_7).fract(), (n * 0.569_840_290_998_053_2).fract());
                if u + v > 1.0 {
                    (u, v) = (1.0 - u, 1.0 - v);
                }
                let [a, b, c] = self.net.corners(t);
                out.push(on(on(a, sub(b, a), u), sub(c, a), v));
                next += step;
            }
        }
        out
    }

    /// How far this net lies off the other one: at `count` places spread evenly over its area (the mean) and at its corners too (the
    /// farthest place). `tolerance`: the part of the area that lies farther off than this is told
    pub fn off(&self, other: &NetTree, count: usize, tolerance: f64) -> Option<NetOff> {
        let even = self.spread(count);
        let mut used = vec![false; self.net.points.len()];
        self.net.triangles.iter().flatten().for_each(|k| used[*k as usize] = true);
        let corners = self.net.points.iter().zip(&used).filter(|x| *x.1).map(|x| *x.0);
        let (mut sum, mut square, mut over) = (0.0, 0.0, 0);
        let mut most = (-1.0, [0.0; 3], [0.0; 3]);
        let (mut outside, mut inside) = (None, None);
        let further = |o: &mut Option<(f64, Vec3, Vec3)>, x: (f64, Vec3, Vec3)| if o.is_none_or(|b| x.0 > b.0) { *o = Some(x) };
        let mut places = 0;
        for (i, p) in even.iter().copied().chain(corners).enumerate() {
            let n = other.nearest(p)?;
            places += 1;
            if i < even.len() {
                sum += n.far;
                square += n.far * n.far;
                over += usize::from(n.far > tolerance);
            }
            let x = (n.far, p, n.at);
            if x.0 > most.0 {
                most = x;
            }
            if other.closed {
                further(if other.outside(p, &n) { &mut outside } else { &mut inside }, x);
            }
        }
        let n = even.len().max(1) as f64;
        (places > 0).then_some(NetOff { places, mean: sum / n, rms: (square / n).sqrt(), most, outside, inside, over: over as f64 / n })
    }
}
