// closed outlines of lines and arcs: validation, area, and the walls of a pulled outline

use crate::arcs::*;
use crate::geom::*;
use crate::model::*;
use crate::outline::Side;
use crate::refusal::Refusal;
use std::f64::consts::TAU;

/// one side with its two ends; `arc` holds the centre and the travel direction (ccw seen
/// from +z) of an arc side
#[derive(Clone, Copy, Debug)]
pub(crate) struct Seg {
    pub from: [f64; 2],
    pub to: [f64; 2],
    pub arc: Option<([f64; 2], bool)>,
}

impl Seg {
    pub fn prim(&self) -> Prim {
        match self.arc {
            None => Prim::Seg(self.from, self.to),
            Some((c, ccw)) => Prim::Arc(Arc2::new(self.from, self.to, c, ccw)),
        }
    }

    pub fn reversed(&self) -> Seg {
        Seg { from: self.to, to: self.from, arc: self.arc.map(|(c, ccw)| (c, !ccw)) }
    }

    /// signed angle swept (positive counter-clockwise), 0 for a line
    pub fn sweep(&self) -> f64 {
        match self.arc {
            None => 0.0,
            Some((c, true)) => (ang(c, self.to) - ang(c, self.from)).rem_euclid(TAU),
            Some((c, false)) => -(ang(c, self.from) - ang(c, self.to)).rem_euclid(TAU),
        }
    }

    pub fn radius(&self) -> f64 {
        self.arc.map_or(0.0, |(c, _)| 0.5 * (dist(c, self.from) + dist(c, self.to)))
    }

    // unit direction of travel at the start or at the end
    fn tangent(&self, at_end: bool) -> [f64; 2] {
        match self.arc {
            None => {
                let l = dist(self.from, self.to);
                [(self.to[0] - self.from[0]) / l, (self.to[1] - self.from[1]) / l]
            }
            Some((c, ccw)) => {
                let p = if at_end { self.to } else { self.from };
                let (r, s) = (dist(c, p), if ccw { 1.0 } else { -1.0 });
                [-s * (p[1] - c[1]) / r, s * (p[0] - c[0]) / r]
            }
        }
    }
}

/// the sides as segments; the end of the last side is the start (it was checked to be there)
pub(crate) fn segs(start: [f64; 2], sides: &[Side]) -> Vec<Seg> {
    let n = sides.len();
    let mut out = Vec::with_capacity(n);
    let mut cur = start;
    for (i, s) in sides.iter().enumerate() {
        let (to, arc) = match s {
            Side::Line(t) => (*t, None),
            Side::Arc { to, center, ccw } => (*to, Some((*center, *ccw))),
            // (never built: `check` refuses it; curved.rs is for outlines with curves)
            Side::Curve(c) => (c.end(), None),
        };
        let to = if i + 1 == n { start } else { to };
        out.push(Seg { from: cur, to, arc });
        cur = to;
    }
    out
}

/// even-odd test of a point against the outline, without building lists
pub(crate) fn contains(start: [f64; 2], sides: &[Side], q: [f64; 2]) -> bool {
    let n = sides.len();
    let mut cur = start;
    let mut inside = false;
    for (i, s) in sides.iter().enumerate() {
        let (to, arc) = match s {
            Side::Line(t) => (*t, None),
            Side::Arc { to, center, ccw } => (*to, Some((*center, *ccw))),
            // (never built: `check` refuses it; curved.rs is for outlines with curves)
            Side::Curve(c) => (c.end(), None),
        };
        let to = if i + 1 == n { start } else { to };
        if prim_crossed(&Seg { from: cur, to, arc }.prim(), q) {
            inside = !inside;
        }
        cur = to;
    }
    inside
}

pub(crate) fn reverse(g: &[Seg]) -> Vec<Seg> {
    g.iter().rev().map(|s| s.reversed()).collect()
}

/// signed area, positive when counter-clockwise: the corner polygon plus the signed circular
/// segment of every arc
pub(crate) fn area(g: &[Seg]) -> f64 {
    let corners: Vec<[f64; 2]> = g.iter().map(|s| s.from).collect();
    let mut a = signed_area(&corners);
    for s in g {
        let (r, d) = (s.radius(), s.sweep());
        a += 0.5 * r * r * (d - d.sin());
    }
    a
}

pub(crate) fn bbox(g: &[Seg]) -> [f64; 4] {
    let mut b = [f64::MAX, f64::MAX, f64::MIN, f64::MIN];
    for s in g {
        let q = match s.prim() {
            Prim::Seg(a, c) => [a[0].min(c[0]), a[1].min(c[1]), a[0].max(c[0]), a[1].max(c[1])],
            Prim::Arc(x) => x.bbox(),
        };
        b = [b[0].min(q[0]), b[1].min(q[1]), b[2].max(q[2]), b[3].max(q[3])];
    }
    b
}

/// all structure checks of a Bent outline (the numbers are known to be finite)
pub(crate) fn check(start: [f64; 2], sides: &[Side]) -> Result<(), Refusal> {
    if sides.iter().any(|s| matches!(s, Side::Curve(_))) {
        return Err(Refusal::Unsupported);
    }
    let n = sides.len();
    if n < 2 || (n == 2 && sides.iter().all(|s| matches!(s, Side::Line(_)))) {
        return Err(Refusal::TooFewPoints);
    }
    let mut cur = start;
    for s in sides {
        match s {
            Side::Line(t) => {
                if dist(cur, *t) <= num!(length.same_point.model) {
                    return Err(Refusal::ZeroLengthSide);
                }
                cur = *t;
            }
            Side::Arc { to, center, .. } => {
                let (r0, r1) = (dist(*center, cur), dist(*center, *to));
                if (r0 - r1).abs() > num!(length.same_geometry.round) || 0.5 * (r0 + r1) <= num!(length.same_point.model) || dist(cur, *to) <= num!(length.smallest_size.solids) {
                    return Err(Refusal::BadArc);
                }
                cur = *to;
            }
            Side::Curve(c) => cur = c.end(),
        }
    }
    if dist(cur, start) > num!(length.same_point.model) {
        return Err(Refusal::NotClosed);
    }
    let g = segs(start, sides);
    // a cusp: a side that turns straight back on the one before
    for i in 0..n {
        let (a, b) = (&g[i], &g[(i + 1) % n]);
        let (ta, tb) = (a.tangent(true), b.tangent(false));
        if (ta[0] * tb[1] - ta[1] * tb[0]).abs() < num!(angle.parallel.model) && ta[0] * tb[0] + ta[1] * tb[1] < 0.0 {
            return Err(Refusal::SelfCrossing);
        }
    }
    for i in 0..n {
        for j in i + 1..n {
            if j == i + 1 {
                if adjacent_clash(&g[i], &g[j], g[j].from, (n == 2).then_some(g[i].from)) {
                    return Err(Refusal::SelfCrossing);
                }
            } else if i == 0 && j == n - 1 {
                if adjacent_clash(&g[j], &g[i], g[i].from, None) {
                    return Err(Refusal::SelfCrossing);
                }
            } else if prim_gap(&g[i].prim(), &g[j].prim()) <= num!(length.contact.geom_tol) {
                return Err(Refusal::SelfCrossing);
            }
        }
    }
    if area(&g).abs() <= num!(area.zero.geom_tol) * num!(area.zero.geom_tol) {
        return Err(Refusal::SelfCrossing);
    }
    Ok(())
}

// side `a` ends in `e` and side `b` starts there. Do they share anything besides `e` (and
// `other`, the second shared end of a two-sided outline)? The second common point of a
// line or circle through `e` is computed directly, so a tangent joint is no trouble.
fn adjacent_clash(a: &Seg, b: &Seg, e: [f64; 2], other: Option<[f64; 2]>) -> bool {
    let allowed = |p: [f64; 2]| dist(p, e) <= num!(length.same_point.geom_tol) || other.map_or(false, |o| dist(p, o) <= num!(length.same_point.geom_tol));
    match (a.prim(), b.prim()) {
        (Prim::Seg(a0, _), Prim::Seg(_, b1)) => seg_point_dist(b.from, b1, a0) <= num!(length.contact.geom_tol) || seg_point_dist(a0, a.to, b1) <= num!(length.contact.geom_tol),
        (Prim::Seg(far, _), Prim::Arc(x)) | (Prim::Arc(x), Prim::Seg(_, far)) => {
            let l = dist(far, e);
            let u = [(far[0] - e[0]) / l, (far[1] - e[1]) / l];
            let t = -2.0 * (u[0] * (e[0] - x.c[0]) + u[1] * (e[1] - x.c[1]));
            if t <= num!(length.same_point.geom_tol) || t > l + num!(length.same_point.geom_tol) {
                return false;
            }
            let p = [e[0] + t * u[0], e[1] + t * u[1]];
            x.on(ang(x.c, p)) && !allowed(p)
        }
        (Prim::Arc(x), Prim::Arc(y)) => {
            let d = dist(x.c, y.c);
            if d <= num!(length.contact.solids) {
                // one circle: fine only when both go on the same way and do not wrap round
                return a.arc.map(|v| v.1) != b.arc.map(|v| v.1) || a.sweep().abs() + b.sweep().abs() >= TAU - num!(angle.full_turn.solids);
            }
            let u = [(y.c[0] - x.c[0]) / d, (y.c[1] - x.c[1]) / d];
            let proj = (e[0] - x.c[0]) * u[0] + (e[1] - x.c[1]) * u[1];
            let foot = [x.c[0] + proj * u[0], x.c[1] + proj * u[1]];
            let p = [2.0 * foot[0] - e[0], 2.0 * foot[1] - e[1]];
            dist(p, e) > num!(length.same_point.geom_tol) && x.on(ang(x.c, p)) && y.on(ang(y.c, p)) && !allowed(p)
        }
    }
}

/// the walls of a pulled outline: one plane per line, one cylinder part per arc, the vertical
/// edges where sides meet. The outline `g` runs between z.0 (base) and z.1; `right` tells
/// that the body normal of the walls stands to the right of the travel seen from +z.
/// Returns (the loop of the far edges forward, the loop of the base edges reversed).
pub(crate) fn add_walls(b: &mut Body, g: &[Seg], z: (f64, f64), right: bool) -> (Loop, Loop) {
    let n = g.len();
    let vb: Vec<VertexId> = g.iter().map(|s| b.push_vertex([s.from[0], s.from[1], z.0])).collect();
    let vt: Vec<VertexId> = g.iter().map(|s| b.push_vertex([s.from[0], s.from[1], z.1])).collect();
    let rim = |b: &mut Body, v: &[VertexId], h: f64| -> Vec<EdgeId> {
        (0..n)
            .map(|i| {
                let e = match g[i].arc {
                    None => Edge::Line { from: v[i], to: v[(i + 1) % n] },
                    Some((c, ccw)) => Edge::Arc {
                        from: v[i],
                        to: v[(i + 1) % n],
                        center: [c[0], c[1], h],
                        axis: [0.0, 0.0, if ccw { 1.0 } else { -1.0 }],
                        radius: g[i].radius(),
                    },
                };
                b.push_edge(e)
            })
            .collect()
    };
    let eb = rim(b, &vb, z.0);
    let et = rim(b, &vt, z.1);
    let ev: Vec<EdgeId> = (0..n).map(|i| b.push_edge(Edge::Line { from: vb[i], to: vt[i] })).collect();
    let k = if right { 1.0 } else { -1.0 };
    for i in 0..n {
        let j = (i + 1) % n;
        let s = &g[i];
        let (surface, outward) = match s.arc {
            None => {
                let d = [s.to[0] - s.from[0], s.to[1] - s.from[1]];
                let len = (d[0] * d[0] + d[1] * d[1]).sqrt();
                (Surface::Plane { origin: [s.from[0], s.from[1], z.0], normal: [k * d[1] / len, -k * d[0] / len, 0.0] }, true)
            }
            // a ccw arc has its centre on the left, so the radial direction points right
            Some((c, ccw)) => (Surface::Cylinder { origin: [c[0], c[1], z.0], axis: [0.0, 0.0, 1.0], radius: s.radius() }, ccw == right),
        };
        let outer = vec![(eb[i], false), (ev[j], false), (et[i], true), (ev[i], true)];
        b.push_face(Face { surface, outward, outer, inner: Vec::new() });
    }
    (et.iter().map(|&e| (e, false)).collect(), eb.iter().rev().map(|&e| (e, true)).collect())
}
