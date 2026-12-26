// tray: elliptic arcs and the cylinder parts that a mitre plane cuts (see PASSPORT-tray.md)

use crate::geom::{cross3, dot3, sub3};
use crate::model::*;
use std::f64::consts::TAU;

fn unit(v: Vec3) -> Vec3 {
    let l = dot3(v, v).sqrt();
    [v[0] / l, v[1] / l, v[2] / l]
}

// n-point Gauss-Legendre nodes and weights on [-1, 1] by Newton iteration
fn gauss_legendre(n: usize) -> Vec<(f64, f64)> {
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let mut x = (std::f64::consts::PI * (i as f64 + 0.75) / (n as f64 + 0.5)).cos();
        let mut dp = 1.0;
        for _ in 0..int!(steps.newton.folded_gauss_legendre) {
            let (mut p0, mut p1) = (1.0, x);
            for k in 2..=n {
                let p2 = ((2 * k - 1) as f64 * x * p1 - (k - 1) as f64 * p0) / k as f64;
                p0 = p1;
                p1 = p2;
            }
            dp = n as f64 * (x * p1 - p0) / (x * x - 1.0);
            let dx = p1 / dp;
            x -= dx;
            if dx.abs() < num!(iterate.param_still.solids) {
                break;
            }
        }
        out.push((x, 2.0 / ((1.0 - x * x) * dp * dp)));
    }
    out
}

impl Body {
    /// (t of the start vertex, sweep in (0, 2 pi)) of an `EllipseArc` edge
    pub(crate) fn ellipse_arc_range(&self, e: EdgeId) -> Option<(f64, f64)> {
        let Edge::EllipseArc { from, to, center, major, minor } = &self.edges[e.0 as usize] else { return None };
        let t = |v: VertexId| {
            let d = sub3(self.pos(v), *center);
            (dot3(d, *minor) / dot3(*minor, *minor)).atan2(dot3(d, *major) / dot3(*major, *major))
        };
        let (t0, t1) = (t(*from), t(*to));
        let sweep = (t1 - t0).rem_euclid(TAU);
        (sweep.is_finite() && sweep > 0.0).then_some((t0, sweep))
    }

    /// the plan view of an elliptic arc as a polyline of 32 chords (a tray arc seen from above
    /// is a straight piece, so the polyline is exact there)
    pub(crate) fn plan_poly(&self, e: EdgeId) -> Vec<[f64; 2]> {
        let Edge::EllipseArc { from, to, center, major, minor } = &self.edges[e.0 as usize] else { return Vec::new() };
        let Some((t0, sweep)) = self.ellipse_arc_range(e) else { return vec![[self.pos(*from)[0], self.pos(*from)[1]], [self.pos(*to)[0], self.pos(*to)[1]]] };
        (0..=int!(samples.along.folded_plan_poly))
            .map(|k| {
                let (s, c) = (t0 + sweep * k as f64 / int!(samples.along.folded_plan_poly, usize) as f64).sin_cos();
                [center[0] + major[0] * c + minor[0] * s, center[1] + major[1] * c + minor[1] * s]
            })
            .collect()
    }

    /// a cylinder face whose outer loop has exactly two elliptic arcs (the cuts of two planes)
    /// and otherwise straight edges: the two arcs
    pub(crate) fn mitred_part(&self, f: &Face) -> Option<(EdgeId, EdgeId)> {
        if !matches!(f.surface, Surface::Cylinder { .. }) || !f.inner.is_empty() {
            return None;
        }
        let mut arcs = Vec::new();
        let mut lines = 0;
        for &(e, _) in &f.outer {
            match &self.edges[e.0 as usize] {
                Edge::EllipseArc { .. } => arcs.push(e),
                Edge::Line { .. } => lines += 1,
                _ => return None,
            }
        }
        // the mitred wall of a tray has its two straight seams; a patch between two arcs only
        // (a lens of the wall) is not that and goes the general way
        (arcs.len() == 2 && lines >= 1).then(|| (arcs[0], arcs[1]))
    }

    // radial vector (length r, square to the axis d) of the first arc at parameter t
    fn arc_radial(&self, e: EdgeId, d: Vec3, t: f64) -> Vec3 {
        let Edge::EllipseArc { major, minor, .. } = &self.edges[e.0 as usize] else { return [0.0; 3] };
        let (s, c) = t.sin_cos();
        let p = |v: Vec3| -> Vec3 {
            let k = dot3(v, d);
            [v[0] - k * d[0], v[1] - k * d[1], v[2] - k * d[2]]
        };
        let (pm, pn) = (p(*major), p(*minor));
        std::array::from_fn(|i| pm[i] * c + pn[i] * s)
    }

    // the plane of an elliptic arc: (unit normal, centre)
    fn arc_plane(&self, e: EdgeId) -> Option<(Vec3, Vec3)> {
        match &self.edges[e.0 as usize] {
            Edge::EllipseArc { center, major, minor, .. } => Some((unit(cross3(*major, *minor)), *center)),
            _ => None,
        }
    }

    /// (integral of p.n over the face, area) of a mitred cylinder part, both exact to rounding
    /// (Gauss-Legendre of a trigonometric polynomial of degree 2). A point of the face is
    /// O + lambda d + rho(t), rho(t) the radial vector (length r) of the first arc; the plane of
    /// each arc gives lambda as a linear function of rho; dA = r dt dlambda and p.n = (O.rho)/r + r.
    pub(crate) fn mitred_terms(&self, f: &Face) -> Option<(f64, f64)> {
        let (a, b) = self.mitred_part(f)?;
        let Surface::Cylinder { origin, axis, radius } = &f.surface else { return None };
        let d = unit(*axis);
        let (t0, sweep) = self.ellipse_arc_range(a)?;
        let (na, ca) = self.arc_plane(a)?;
        let (nb, cb) = self.arc_plane(b)?;
        let (da, db) = (dot3(na, d), dot3(nb, d));
        if da.abs() < num!(guard.division.window) || db.abs() < num!(guard.division.window) {
            return None;
        }
        let lam = |n: Vec3, c: Vec3, dn: f64, rho: Vec3| (dot3(n, sub3(c, *origin)) - dot3(n, rho)) / dn;
        let (mut vol, mut len) = (0.0, 0.0);
        // split long sweeps so that one panel is never wider than about a quarter turn
        let panels = ((sweep / 1.6).ceil() as usize).max(1);
        let gl = gauss_legendre(16);
        for p in 0..panels {
            let (lo, hi) = (t0 + sweep * p as f64 / panels as f64, t0 + sweep * (p + 1) as f64 / panels as f64);
            for &(x, w) in &gl {
                let t = 0.5 * (lo + hi) + 0.5 * (hi - lo) * x;
                let wt = 0.5 * (hi - lo) * w;
                let rho = self.arc_radial(a, d, t);
                let l = lam(nb, cb, db, rho) - lam(na, ca, da, rho);
                len += wt * l;
                vol += wt * (dot3(*origin, rho) + radius * radius) * l;
            }
        }
        let s = if len < 0.0 { -1.0 } else { 1.0 };
        Some((s * vol, (s * len * radius)))
    }

    /// mesh of a mitred cylinder part: a strip between the two sampled arcs (equal samples)
    pub(crate) fn mesh_mitred(&self, f: &Face, edges: &[Vec<u32>], points: &[[f64; 3]], tris: &mut Vec<[u32; 3]>) {
        let Some((a, b)) = self.mitred_part(f) else { return };
        let Surface::Cylinder { origin, axis, .. } = &f.surface else { return };
        let d = unit(*axis);
        let (pa, mut pb) = (edges[a.0 as usize].clone(), edges[b.0 as usize].clone());
        if pa.len() != pb.len() {
            return;
        }
        let radial = |id: u32| -> Vec3 {
            let r = sub3(points[id as usize], *origin);
            let k = dot3(r, d);
            [r[0] - k * d[0], r[1] - k * d[1], r[2] - k * d[2]]
        };
        let (r0, r1, rb0) = (radial(pa[0]), radial(*pa.last().unwrap_or(&pa[0])), radial(pb[0]));
        let close = |p: Vec3, q: Vec3| dot3(sub3(p, q), sub3(p, q)) < num!(relative.degenerate.round) * (1.0 + dot3(p, p));
        if !close(r0, rb0) {
            if close(r1, rb0) || close(r0, radial(*pb.last().unwrap_or(&pb[0]))) {
                pb.reverse();
            } else {
                return;
            }
        }
        for i in 0..pa.len() - 1 {
            for t in [[pa[i], pa[i + 1], pb[i + 1]], [pa[i], pb[i + 1], pb[i]]] {
                if t[0] == t[1] || t[1] == t[2] || t[0] == t[2] {
                    continue;
                }
                let (p, q, r) = (points[t[0] as usize], points[t[1] as usize], points[t[2] as usize]);
                let nt = cross3(sub3(q, p), sub3(r, p));
                let g: Vec3 = std::array::from_fn(|k| (p[k] + q[k] + r[k]) / 3.0 - origin[k]);
                let along = dot3(g, d);
                let rad: Vec3 = std::array::from_fn(|k| g[k] - along * d[k]);
                let want = if f.outward { dot3(nt, rad) } else { -dot3(nt, rad) };
                tris.push(if want >= 0.0 { t } else { [t[0], t[2], t[1]] });
            }
        }
    }
}
