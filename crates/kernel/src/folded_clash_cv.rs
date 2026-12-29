// block 13: convex prisms and their exact distance. A `Cv` is a convex polytope given as a prism
// of a convex polygon pushed along a direction square to its plane. Two of them are compared by
// (1) a separating axis test with a tolerance of PEN (they share volume when no axis separates
// them by more than -PEN), and (2) when they do not share volume, the minimum over the feature
// pairs vertex-face and edge-edge, which is the exact distance of two disjoint convex polytopes.

use crate::folded::{add, cross, dot, len, mul, sub, unit, V3};
use crate::space;

#[allow(dead_code)] pub(crate) const PEN: f64 = crate::numbers::DEFAULT.length.contact.folded_pen;

pub(crate) struct Cv {
    pub v: Vec<V3>,
    pub edges: Vec<(usize, usize)>,
    pub faces: Vec<Vec<usize>>,
    /// outward unit normal and offset of every face (inside: dot(n, p) <= off)
    pub planes: Vec<(V3, f64)>,
    pub dirs: Vec<V3>,
    pub lo: V3,
    pub hi: V3,
}

impl Cv {
    /// the prism of the convex polygon `base` (either direction) pushed along `dir` (square to
    /// the plane of the polygon); None when the polygon has no area
    pub fn prism(base: &[V3], dir: V3) -> Option<Cv> {
        let n = base.len();
        if n < 3 || len(dir) <= 0.0 {
            return None;
        }
        let mut nb = [0.0; 3];
        for i in 0..n {
            let c = space::tri_normal(base[0], base[i], base[(i + 1) % n]);
            nb = add(nb, c);
        }
        // Newell's sum is independent of the origin only for closed loops, which these are
        let l = len(nb);
        if !(l > 0.0) || !l.is_finite() {
            return None;
        }
        let mut nu = mul(nb, 1.0 / l);
        if dot(nu, dir) < 0.0 {
            nu = mul(nu, -1.0);
        }
        let mut v: Vec<V3> = base.to_vec();
        v.extend(base.iter().map(|&p| add(p, dir)));
        let mut edges = Vec::new();
        let mut dirs = vec![unit(dir)];
        for i in 0..n {
            edges.push((i, (i + 1) % n));
            edges.push((n + i, n + (i + 1) % n));
            edges.push((i, n + i));
            let e = unit(sub(base[(i + 1) % n], base[i]));
            if len(e) > num!(angle.limit.folded_prism) {
                dirs.push(e);
            }
        }
        let mut c = [0.0; 3];
        for p in base {
            c = add(c, *p);
        }
        c = mul(c, 1.0 / n as f64);
        let mut faces: Vec<Vec<usize>> = Vec::new();
        let mut planes: Vec<(V3, f64)> = Vec::new();
        faces.push((0..n).collect());
        planes.push((mul(nu, -1.0), -dot(nu, base[0])));
        faces.push((n..2 * n).collect());
        planes.push((nu, dot(nu, v[n])));
        for i in 0..n {
            let e = sub(base[(i + 1) % n], base[i]);
            let mut nn = cross(e, dir);
            let l = len(nn);
            if !(l > 0.0) {
                continue;
            }
            nn = mul(nn, 1.0 / l);
            // a degenerate side (zero length) has no face
            if len(e) <= 0.0 {
                continue;
            }
            if dot(nn, sub(base[i], c)) < 0.0 {
                nn = mul(nn, -1.0);
            }
            faces.push(vec![i, (i + 1) % n, n + (i + 1) % n, n + i]);
            planes.push((nn, dot(nn, base[i])));
        }
        let mut lo = [f64::MAX; 3];
        let mut hi = [f64::MIN; 3];
        for p in &v {
            for k in 0..3 {
                lo[k] = lo[k].min(p[k]);
                hi[k] = hi[k].max(p[k]);
            }
        }
        Some(Cv { v, edges, faces, planes, dirs, lo, hi })
    }

    fn span(&self, ax: V3) -> (f64, f64) {
        let mut lo = f64::MAX;
        let mut hi = f64::MIN;
        for p in &self.v {
            let d = dot(*p, ax);
            lo = lo.min(d);
            hi = hi.max(d);
        }
        (lo, hi)
    }
}

/// the gap of the bounding boxes (the Euclidean distance of the two boxes)
pub(crate) fn box_gap(a: &Cv, b: &Cv) -> f64 {
    let mut s = 0.0;
    for k in 0..3 {
        let g = (a.lo[k] - b.hi[k]).max(b.lo[k] - a.hi[k]).max(0.0);
        s += g * g;
    }
    s.sqrt()
}

/// do the two share volume (no axis separates them or lets them touch within PEN)
pub(crate) fn penetrates(a: &Cv, b: &Cv) -> bool {
    for k in 0..3 {
        if a.lo[k] > b.hi[k] - num!(length.contact.folded_pen) || b.lo[k] > a.hi[k] - num!(length.contact.folded_pen) {
            return false;
        }
    }
    let apart = |ax: V3| -> bool {
        let (al, ah) = a.span(ax);
        let (bl, bh) = b.span(ax);
        bl - ah >= -num!(length.contact.folded_pen) || al - bh >= -num!(length.contact.folded_pen)
    };
    for (n, _) in a.planes.iter().chain(b.planes.iter()) {
        if apart(*n) {
            return false;
        }
    }
    for &da in &a.dirs {
        for &db in &b.dirs {
            let c = cross(da, db);
            let l = len(c);
            if l > num!(guard.direction.boolean) && apart(mul(c, 1.0 / l)) {
                return false;
            }
        }
    }
    true
}

fn seg_seg(p1: V3, q1: V3, p2: V3, q2: V3) -> (V3, V3) {
    let d1 = sub(q1, p1);
    let d2 = sub(q2, p2);
    let r = sub(p1, p2);
    let a = dot(d1, d1);
    let e = dot(d2, d2);
    let f = dot(d2, r);
    let (mut s, mut t);
    if a <= num!(square.zero.folded) && e <= num!(square.zero.folded) {
        return (p1, p2);
    }
    if a <= num!(square.zero.folded) {
        s = 0.0;
        t = (f / e).clamp(0.0, 1.0);
    } else {
        let c = dot(d1, r);
        if e <= num!(square.zero.folded) {
            t = 0.0;
            s = (-c / a).clamp(0.0, 1.0);
        } else {
            let b = dot(d1, d2);
            let denom = a * e - b * b;
            s = if denom > num!(relative.degenerate.round) * a * e { ((b * f - c * e) / denom).clamp(0.0, 1.0) } else { 0.0 };
            t = (b * s + f) / e;
            if t < 0.0 {
                t = 0.0;
                s = (-c / a).clamp(0.0, 1.0);
            } else if t > 1.0 {
                t = 1.0;
                s = ((b - c) / a).clamp(0.0, 1.0);
            }
        }
    }
    (add(p1, mul(d1, s)), add(p2, mul(d2, t)))
}

/// is the point p (on the plane of face `fi` of `c`) inside that face
fn in_face(c: &Cv, fi: usize, p: V3, tol: f64) -> bool {
    let f = &c.faces[fi];
    let n = c.planes[fi].0;
    let (mut pos, mut neg) = (false, false);
    for k in 0..f.len() {
        let (a, b) = (c.v[f[k]], c.v[f[(k + 1) % f.len()]]);
        let s = dot(space::tri_normal(a, b, p), n);
        let e = len(sub(b, a));
        let s = if e > 0.0 { s / e } else { 0.0 };
        if s > tol {
            pos = true;
        }
        if s < -tol {
            neg = true;
        }
    }
    !(pos && neg)
}

/// the exact distance of two convex polytopes that share no volume, with the two nearest points
pub(crate) fn distance(a: &Cv, b: &Cv) -> (f64, V3, V3) {
    let mut best = (f64::MAX, [0.0; 3], [0.0; 3]);
    let mut consider = |d: f64, p: V3, q: V3| {
        if d < best.0 {
            best = (d, p, q);
        }
    };
    for &(i, j) in &a.edges {
        for &(k, l) in &b.edges {
            let (p, q) = seg_seg(a.v[i], a.v[j], b.v[k], b.v[l]);
            consider(len(sub(p, q)), p, q);
        }
    }
    for (x, y, swap) in [(a, b, false), (b, a, true)] {
        for &p in &x.v {
            for fi in 0..y.faces.len() {
                let (n, off) = y.planes[fi];
                let d = dot(n, p) - off;
                if d < 0.0 {
                    continue;
                }
                let q = sub(p, mul(n, d));
                if in_face(y, fi, q, num!(length.lies_on.folded)) {
                    if swap {
                        consider(d, q, p);
                    } else {
                        consider(d, p, q);
                    }
                }
            }
        }
    }
    best
}

/// the part of the segment p0-p1 that lies inside c (within PEN), as its two end points
fn clip(c: &Cv, p0: V3, p1: V3) -> Option<(V3, V3)> {
    let (mut tmin, mut tmax) = (0.0f64, 1.0f64);
    for (n, off) in &c.planes {
        let d0 = dot(*n, p0) - off;
        let d1 = dot(*n, p1) - off;
        let den = d1 - d0;
        if den > 0.0 {
            tmax = tmax.min((num!(length.contact.folded_pen) - d0) / den);
        } else if den < 0.0 {
            tmin = tmin.max((num!(length.contact.folded_pen) - d0) / den);
        } else if d0 > num!(length.contact.folded_pen) {
            return None;
        }
        if tmin > tmax {
            return None;
        }
    }
    let d = sub(p1, p0);
    Some((add(p0, mul(d, tmin)), add(p0, mul(d, tmax))))
}

/// a point of the common region of two convex polytopes that share volume: the mean of the
/// corners of the common region (end points of every edge of one clipped to the other)
pub(crate) fn common_point(a: &Cv, b: &Cv) -> V3 {
    let mut sum = [0.0; 3];
    let mut n = 0.0;
    for (x, y) in [(a, b), (b, a)] {
        for &(i, j) in &x.edges {
            if let Some((p, q)) = clip(y, x.v[i], x.v[j]) {
                sum = add(add(sum, p), q);
                n += 2.0;
            }
        }
    }
    if n > 0.0 {
        return mul(sum, 1.0 / n);
    }
    // numerical fallback: the middle of the overlap of the boxes
    std::array::from_fn(|k| 0.5 * (a.lo[k].max(b.lo[k]) + a.hi[k].min(b.hi[k])))
}
