// circle arcs in the plane: distances, hits and ray crossings, shared by outlines and loops

use crate::geom::*;
use std::f64::consts::{FRAC_PI_2, PI, TAU};

/// an arc normalised to run counter-clockwise (seen from +z) from `p0` to `p1`: it starts at
/// angle `th0` and sweeps `dth` (0 < dth <= 2 pi; a full circle has p0 == p1)
#[derive(Clone, Copy, Debug)]
pub(crate) struct Arc2 {
    pub c: [f64; 2],
    pub r: f64,
    pub th0: f64,
    pub dth: f64,
    pub p0: [f64; 2],
    pub p1: [f64; 2],
}

pub(crate) fn ang(c: [f64; 2], p: [f64; 2]) -> f64 {
    (p[1] - c[1]).atan2(p[0] - c[0])
}

impl Arc2 {
    /// from `from` to `to` around `c`; `ccw` is the travel direction seen from +z
    pub fn new(from: [f64; 2], to: [f64; 2], c: [f64; 2], ccw: bool) -> Arc2 {
        let r = 0.5 * (dist(c, from) + dist(c, to));
        let (p0, p1) = if ccw { (from, to) } else { (to, from) };
        let th0 = ang(c, p0);
        let dth = (ang(c, p1) - th0).rem_euclid(TAU);
        Arc2 { c, r, th0, dth, p0, p1 }
    }

    pub fn full(c: [f64; 2], r: f64) -> Arc2 {
        Arc2 { c, r, th0: 0.0, dth: TAU, p0: [c[0] + r, c[1]], p1: [c[0] + r, c[1]] }
    }

    /// is the direction `angle` inside the angular range (a hair of slack at both ends)
    pub fn on(&self, angle: f64) -> bool {
        let a = (angle - self.th0).rem_euclid(TAU);
        a <= self.dth + num!(angle.full_turn.solids_on) || a >= TAU - num!(angle.full_turn.solids_on)
    }

    pub fn at(&self, th: f64) -> [f64; 2] {
        [self.c[0] + self.r * th.cos(), self.c[1] + self.r * th.sin()]
    }

    /// distance from a point to the arc line
    pub fn point_dist(&self, q: [f64; 2]) -> f64 {
        let d = dist(self.c, q);
        if d > num!(length.zero_edge.solids_way) && self.on(ang(self.c, q)) {
            (d - self.r).abs()
        } else {
            dist(q, self.p0).min(dist(q, self.p1)).min(if d <= num!(length.smallest_size.solids_point_dist) { self.r } else { f64::MAX })
        }
    }

    /// [min x, min y, max x, max y]
    pub fn bbox(&self) -> [f64; 4] {
        if self.dth >= TAU {
            return [self.c[0] - self.r, self.c[1] - self.r, self.c[0] + self.r, self.c[1] + self.r];
        }
        let mut b = [self.p0[0].min(self.p1[0]), self.p0[1].min(self.p1[1]), self.p0[0].max(self.p1[0]), self.p0[1].max(self.p1[1])];
        for k in 0..4 {
            let th = FRAC_PI_2 * k as f64;
            if self.on(th) {
                let p = self.at(th);
                b = [b[0].min(p[0]), b[1].min(p[1]), b[2].max(p[0]), b[3].max(p[1])];
            }
        }
        b
    }

    /// does the ray from q to +x cross this arc (half open rule on monotone pieces, as
    /// `crosses_ray` does for a segment)
    pub fn crossed_by_ray(&self, q: [f64; 2]) -> bool {
        // the ray misses the whole circle: above, below, or starting to the right of it
        if (q[1] - self.c[1]).abs() > self.r || q[0] >= self.c[0] + self.r {
            return false;
        }
        // cut the arc where y has an extreme (angles pi/2 + m pi)
        let end = self.th0 + self.dth;
        let mut cuts = vec![self.th0];
        for m in -3..=5 {
            let b = FRAC_PI_2 + PI * m as f64;
            if b > self.th0 + num!(angle.full_turn.solids_on) && b < end - num!(angle.full_turn.solids_on) {
                cuts.push(b);
            }
        }
        cuts.push(end);
        let mut inside = false;
        for k in 0..cuts.len() - 1 {
            let a = if k == 0 { self.p0 } else { self.at(cuts[k]) };
            let b = if k + 2 == cuts.len() { self.p1 } else { self.at(cuts[k + 1]) };
            if (a[1] > q[1]) == (b[1] > q[1]) {
                continue;
            }
            let side = if (0.5 * (cuts[k] + cuts[k + 1])).cos() > 0.0 { 1.0 } else { -1.0 };
            let dy = q[1] - self.c[1];
            let x = self.c[0] + side * (self.r * self.r - dy * dy).max(0.0).sqrt();
            if q[0] < x {
                inside = !inside;
            }
        }
        inside
    }
}

/// a boundary piece of an outline or of a loop
#[derive(Clone, Copy, Debug)]
pub(crate) enum Prim {
    Seg([f64; 2], [f64; 2]),
    Arc(Arc2),
}

impl Prim {
    /// [min x, min y, max x, max y]
    pub fn bbox(&self) -> [f64; 4] {
        match self {
            Prim::Seg(a, b) => [a[0].min(b[0]), a[1].min(b[1]), a[0].max(b[0]), a[1].max(b[1])],
            Prim::Arc(x) => x.bbox(),
        }
    }
}

pub(crate) fn prim_gap(a: &Prim, b: &Prim) -> f64 {
    match (a, b) {
        (Prim::Seg(p, q), Prim::Seg(r, s)) => seg_seg_dist(*p, *q, *r, *s),
        (Prim::Seg(p, q), Prim::Arc(x)) | (Prim::Arc(x), Prim::Seg(p, q)) => seg_arc_gap(*p, *q, x),
        (Prim::Arc(x), Prim::Arc(y)) => arc_arc_gap(x, y),
    }
}

/// does the ray from q to +x cross the piece
pub(crate) fn prim_crossed(p: &Prim, q: [f64; 2]) -> bool {
    match p {
        Prim::Seg(a, b) => crosses_ray(*a, *b, q),
        Prim::Arc(x) => x.crossed_by_ray(q),
    }
}

// points where the segment a-b meets the circle line and lies on the arc
fn seg_arc_hits(a: [f64; 2], b: [f64; 2], x: &Arc2) -> Vec<[f64; 2]> {
    let d = [b[0] - a[0], b[1] - a[1]];
    let f = [a[0] - x.c[0], a[1] - x.c[1]];
    let (qa, qb, qc) = (d[0] * d[0] + d[1] * d[1], 2.0 * (f[0] * d[0] + f[1] * d[1]), f[0] * f[0] + f[1] * f[1] - x.r * x.r);
    let disc = qb * qb - 4.0 * qa * qc;
    let mut out = Vec::new();
    if disc < 0.0 || qa <= 0.0 {
        return out;
    }
    let sq = disc.sqrt();
    for t in [(-qb - sq) / (2.0 * qa), (-qb + sq) / (2.0 * qa)] {
        if (-num!(param.range_end.boolean)..=1.0 + num!(param.range_end.boolean)).contains(&t) {
            let p = [a[0] + t * d[0], a[1] + t * d[1]];
            if x.on(ang(x.c, p)) {
                out.push(p);
            }
        }
    }
    out
}

/// smallest distance between a segment and an arc, 0 when they cross or touch
pub(crate) fn seg_arc_gap(a: [f64; 2], b: [f64; 2], x: &Arc2) -> f64 {
    if !seg_arc_hits(a, b, x).is_empty() {
        return 0.0;
    }
    // the minimum sits at an end of one piece, or where the common normal runs through the
    // circle centre (the foot of the centre on the segment)
    let mut best = x.point_dist(a).min(x.point_dist(b)).min(seg_point_dist(a, b, x.p0)).min(seg_point_dist(a, b, x.p1));
    let d = [b[0] - a[0], b[1] - a[1]];
    let l2 = d[0] * d[0] + d[1] * d[1];
    if l2 > 0.0 {
        let t = (((x.c[0] - a[0]) * d[0] + (x.c[1] - a[1]) * d[1]) / l2).clamp(0.0, 1.0);
        let q = [a[0] + t * d[0], a[1] + t * d[1]];
        let dq = dist(q, x.c);
        if dq > num!(length.zero_edge.solids_way) && x.on(ang(x.c, q)) {
            best = best.min((dq - x.r).abs());
        }
    }
    best
}

/// smallest distance between two arcs, 0 when they cross or touch
pub(crate) fn arc_arc_gap(x: &Arc2, y: &Arc2) -> f64 {
    let mut best = x.point_dist(y.p0).min(x.point_dist(y.p1)).min(y.point_dist(x.p0)).min(y.point_dist(x.p1));
    let d = dist(x.c, y.c);
    if d <= num!(length.contact.solids) {
        // concentric: the radii differ by the same amount everywhere
        if x.on(y.th0) || y.on(x.th0) {
            best = best.min((x.r - y.r).abs());
        }
        return best;
    }
    let u = [(y.c[0] - x.c[0]) / d, (y.c[1] - x.c[1]) / d];
    if d <= x.r + y.r && d >= (x.r - y.r).abs() {
        let a = (d * d + x.r * x.r - y.r * y.r) / (2.0 * d);
        let h = (x.r * x.r - a * a).max(0.0).sqrt();
        for s in [-1.0, 1.0] {
            let p = [x.c[0] + a * u[0] - s * h * u[1], x.c[1] + a * u[1] + s * h * u[0]];
            if x.on(ang(x.c, p)) && y.on(ang(y.c, p)) {
                return 0.0;
            }
        }
    }
    // the common normal of two circles runs along the line of the centres
    for s in [-1.0, 1.0] {
        let p = [x.c[0] + s * x.r * u[0], x.c[1] + s * x.r * u[1]];
        if !x.on(ang(x.c, p)) {
            continue;
        }
        for t in [-1.0, 1.0] {
            let q = [y.c[0] + t * y.r * u[0], y.c[1] + t * y.r * u[1]];
            if y.on(ang(y.c, q)) {
                best = best.min(dist(p, q));
            }
        }
    }
    best
}
