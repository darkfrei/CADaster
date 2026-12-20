// drill: a round hole in any direction, cut through flat faces (see PASSPORT.md, block 6)

use crate::geom::{cross3, crosses_ray, dot3, sub3, TOL};
use crate::mesh::{plane_basis, Mesh};
use crate::model::*;
use crate::refusal::Refusal;
use std::f64::consts::PI;

// chord error of the mesh that the clearance tests look at; curved things are trusted only
// up to MARGIN_FACTOR chords
const CHORD: f64 = 0.01;
const MARGIN_FACTOR: f64 = 4.0;
// a plane whose normal is this square to the axis counts as parallel to it
const PARALLEL: f64 = 1e-9;
// a cut this square to the axis is a circle
const SQUARE: f64 = 1e-10;
const LIMIT: f64 = 1e9;

fn add3(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn scale3(a: Vec3, s: f64) -> Vec3 {
    [a[0] * s, a[1] * s, a[2] * s]
}

fn norm3(a: Vec3) -> f64 {
    dot3(a, a).sqrt()
}

fn unit3(a: Vec3) -> Vec3 {
    scale3(a, 1.0 / norm3(a))
}

// the part of v square to the unit d
fn perp3(v: Vec3, d: Vec3) -> Vec3 {
    sub3(v, scale3(d, dot3(v, d)))
}

// one fixed unit vector square to d (the same rule as the STEP writer)
fn square_to(d: Vec3) -> Vec3 {
    let c = cross3([0.0, 0.0, 1.0], d);
    if dot3(c, c) < 1e-12 {
        [1.0, 0.0, 0.0]
    } else {
        unit3(c)
    }
}

/// is the plan view (x, y) point q inside the plan view of an ellipse
pub(crate) fn plan_ellipse_contains(c: Vec3, major: Vec3, minor: Vec3, q: [f64; 2]) -> bool {
    let det = major[0] * minor[1] - major[1] * minor[0];
    if det.abs() < 1e-12 {
        return false;
    }
    let (dx, dy) = (q[0] - c[0], q[1] - c[1]);
    let a = (dx * minor[1] - dy * minor[0]) / det;
    let b = (major[0] * dy - major[1] * dx) / det;
    a * a + b * b < 1.0
}

/// distance of the plan view point q from the plan view of an ellipse (numerical, 1e-12)
pub(crate) fn plan_ellipse_dist(c: Vec3, major: Vec3, minor: Vec3, q: [f64; 2]) -> f64 {
    let at = |t: f64| {
        let (s, k) = t.sin_cos();
        let p = [c[0] + major[0] * k + minor[0] * s, c[1] + major[1] * k + minor[1] * s];
        ((p[0] - q[0]).powi(2) + (p[1] - q[1]).powi(2)).sqrt()
    };
    let n = 720;
    let step = std::f64::consts::TAU / n as f64;
    let mut best = (f64::MAX, 0.0);
    for k in 0..n {
        let t = step * k as f64;
        let d = at(t);
        if d < best.0 {
            best = (d, t);
        }
    }
    let (mut lo, mut hi) = (best.1 - step, best.1 + step);
    for _ in 0..80 {
        let (m1, m2) = (lo + (hi - lo) / 3.0, hi - (hi - lo) / 3.0);
        if at(m1) < at(m2) {
            hi = m2;
        } else {
            lo = m1;
        }
    }
    at(0.5 * (lo + hi)).min(best.0)
}

// closest approach of the part of the segment p-q with axis coordinate in [lo, hi] to the
// axis line through o along d (INFINITY when no part is inside the slab)
fn seg_axis_dist(p: Vec3, q: Vec3, o: Vec3, d: Vec3, lo: f64, hi: f64) -> f64 {
    let tp = dot3(sub3(p, o), d);
    let tq = dot3(sub3(q, o), d);
    let (mut s0, mut s1) = (0.0f64, 1.0f64);
    let dt = tq - tp;
    if dt.abs() < 1e-300 {
        if tp < lo || tp > hi {
            return f64::INFINITY;
        }
    } else {
        let (a, b) = ((lo - tp) / dt, (hi - tp) / dt);
        s0 = s0.max(a.min(b));
        s1 = s1.min(a.max(b));
        if s0 > s1 {
            return f64::INFINITY;
        }
    }
    let w0 = perp3(sub3(p, o), d);
    let w1 = perp3(sub3(q, p), d);
    let ww = dot3(w1, w1);
    let s = if ww > 0.0 { (-dot3(w0, w1) / ww).clamp(s0, s1) } else { s0 };
    norm3(add3(w0, scale3(w1, s)))
}

// closest distance between segments a0-a1 and b0-b1
fn seg_seg_dist3(a0: Vec3, a1: Vec3, b0: Vec3, b1: Vec3) -> f64 {
    let (d1, d2, r) = (sub3(a1, a0), sub3(b1, b0), sub3(a0, b0));
    let (a, e, f) = (dot3(d1, d1), dot3(d2, d2), dot3(d2, r));
    let (s, t);
    if a <= 1e-300 && e <= 1e-300 {
        (s, t) = (0.0, 0.0);
    } else if a <= 1e-300 {
        s = 0.0;
        t = (f / e).clamp(0.0, 1.0);
    } else {
        let c = dot3(d1, r);
        if e <= 1e-300 {
            t = 0.0;
            s = (-c / a).clamp(0.0, 1.0);
        } else {
            let b = dot3(d1, d2);
            let den = a * e - b * b;
            let mut ss = if den > 1e-300 { ((b * f - c * e) / den).clamp(0.0, 1.0) } else { 0.0 };
            let mut tt = (b * ss + f) / e;
            if tt < 0.0 {
                tt = 0.0;
                ss = (-c / a).clamp(0.0, 1.0);
            } else if tt > 1.0 {
                tt = 1.0;
                ss = ((b - c) / a).clamp(0.0, 1.0);
            }
            (s, t) = (ss, tt);
        }
    }
    let p = add3(a0, scale3(d1, s));
    let q = add3(b0, scale3(d2, t));
    norm3(sub3(p, q))
}

// distance of a point from a triangle
fn point_tri_dist(p: Vec3, t: &[Vec3; 3]) -> f64 {
    let (a, b, c) = (t[0], t[1], t[2]);
    let (ab, ac, ap) = (sub3(b, a), sub3(c, a), sub3(p, a));
    let (d1, d2) = (dot3(ab, ap), dot3(ac, ap));
    let closest = if d1 <= 0.0 && d2 <= 0.0 {
        a
    } else {
        let bp = sub3(p, b);
        let (d3, d4) = (dot3(ab, bp), dot3(ac, bp));
        if d3 >= 0.0 && d4 <= d3 {
            b
        } else {
            let vc = d1 * d4 - d3 * d2;
            if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
                add3(a, scale3(ab, d1 / (d1 - d3)))
            } else {
                let cp = sub3(p, c);
                let (d5, d6) = (dot3(ab, cp), dot3(ac, cp));
                if d6 >= 0.0 && d5 <= d6 {
                    c
                } else {
                    let vb = d5 * d2 - d1 * d6;
                    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
                        add3(a, scale3(ac, d2 / (d2 - d6)))
                    } else {
                        let va = d3 * d6 - d5 * d4;
                        if va <= 0.0 && (d4 - d3) >= 0.0 && (d5 - d6) >= 0.0 {
                            let w = (d4 - d3) / ((d4 - d3) + (d5 - d6));
                            add3(b, scale3(sub3(c, b), w))
                        } else {
                            let den = va + vb + vc;
                            if den.abs() < 1e-300 {
                                a
                            } else {
                                let (v, w) = (vb / den, vc / den);
                                add3(a, add3(scale3(ab, v), scale3(ac, w)))
                            }
                        }
                    }
                }
            }
        }
    };
    norm3(sub3(p, closest))
}

// does the segment p-q cross the triangle
fn seg_hits_tri(p: Vec3, q: Vec3, t: &[Vec3; 3]) -> bool {
    let dir = sub3(q, p);
    match ray_tri(p, dir, t) {
        Some(s) => (0.0..=1.0).contains(&s),
        None => false,
    }
}

// parameter s of the hit of the line p + s dir with the triangle (Moller-Trumbore)
fn ray_tri(p: Vec3, dir: Vec3, t: &[Vec3; 3]) -> Option<f64> {
    let (e1, e2) = (sub3(t[1], t[0]), sub3(t[2], t[0]));
    let h = cross3(dir, e2);
    let a = dot3(e1, h);
    if a.abs() < 1e-300 {
        return None;
    }
    let f = 1.0 / a;
    let s = sub3(p, t[0]);
    let u = f * dot3(s, h);
    if !(0.0..=1.0).contains(&u) {
        return None;
    }
    let qv = cross3(s, e1);
    let v = f * dot3(dir, qv);
    if v < 0.0 || u + v > 1.0 {
        return None;
    }
    Some(f * dot3(e2, qv))
}

fn seg_tri_dist(p: Vec3, q: Vec3, t: &[Vec3; 3]) -> f64 {
    if seg_hits_tri(p, q, t) {
        return 0.0;
    }
    let mut best = point_tri_dist(p, t).min(point_tri_dist(q, t));
    for k in 0..3 {
        best = best.min(seg_seg_dist3(p, q, t[k], t[(k + 1) % 3]));
    }
    best
}

// is a point inside the closed mesh (parity of the hits of three skew rays, majority)
fn point_in_mesh(m: &Mesh, p: Vec3) -> bool {
    let dirs = [[0.5773, 0.3011, 0.7581], [-0.2897, 0.8134, -0.5051], [0.1279, -0.6613, -0.7385]];
    let mut votes = 0;
    for d in dirs {
        let mut hits = 0;
        for t in &m.triangles {
            let tri = [m.points[t[0] as usize], m.points[t[1] as usize], m.points[t[2] as usize]];
            if let Some(s) = ray_tri(p, d, &tri) {
                if s > 0.0 {
                    hits += 1;
                }
            }
        }
        if hits % 2 == 1 {
            votes += 1;
        }
    }
    votes >= 2
}

// a crossing of the axis with a flat face
struct Crossing {
    face: usize,
    normal: Vec3,
    t: f64,
    // the axis leaves the material here (normal . d > 0)
    exit: bool,
}

// where one end of a wall lies
#[derive(Clone, Copy)]
enum End {
    Floor(f64),
    Cross(usize),
}

impl Body {
    /// does a face have an elliptic loop (the cut of a tilted hole)
    pub(crate) fn face_has_ellipse(&self, f: &Face) -> bool {
        std::iter::once(&f.outer)
            .chain(f.inner.iter())
            .any(|l| l.iter().any(|&(e, _)| matches!(self.edges[e.0 as usize], Edge::Ellipse { .. })))
    }

    /// does a drilled wall that is not vertical (a cylinder whose axis is not +-z) come near
    /// the box `b` = [xmin, ymin, xmax, ymax] between the heights z0 and z1 (over-estimated:
    /// the box of its two rims, which holds the wall)
    pub(crate) fn drill_walls_in_box(&self, b: [f64; 4], z0: f64, z1: f64) -> bool {
        let (zlo, zhi) = (z0.min(z1), z0.max(z1));
        for f in &self.faces {
            let Surface::Cylinder { axis, radius, .. } = &f.surface else { continue };
            if axis[0] == 0.0 && axis[1] == 0.0 {
                continue;
            }
            if !self.drilled_wall(f, *axis) {
                // a cylinder of another kind, tilted: never built by the kernel; be careful
                return true;
            }
            let mut lo = [f64::MAX; 3];
            let mut hi = [f64::MIN; 3];
            for l in std::iter::once(&f.outer).chain(f.inner.iter()) {
                for &(e, _) in l {
                    let (c, ext): (Vec3, Vec3) = match &self.edges[e.0 as usize] {
                        Edge::Circle { center, axis, radius, .. } => {
                            (*center, std::array::from_fn(|i| radius * (1.0 - axis[i] * axis[i]).max(0.0).sqrt()))
                        }
                        Edge::Ellipse { center, major, minor, .. } => {
                            (*center, std::array::from_fn(|i| (major[i] * major[i] + minor[i] * minor[i]).sqrt()))
                        }
                        _ => ([0.0; 3], [f64::MAX; 3]),
                    };
                    for i in 0..3 {
                        lo[i] = lo[i].min(c[i] - ext[i]);
                        hi[i] = hi[i].max(c[i] + ext[i]);
                    }
                }
            }
            let _ = radius;
            if lo[0] <= b[2] && hi[0] >= b[0] && lo[1] <= b[3] && hi[1] >= b[1] && lo[2] <= zhi && hi[2] >= zlo {
                return true;
            }
        }
        false
    }

    // is a point of the plane of the flat face `f` inside the face (outer loop in, inner
    // loops out), the loops taken as the sampled polylines of the mesh
    fn face_has_point(&self, m: &Mesh, f: &Face, n: Vec3, p: Vec3) -> bool {
        let (u, v) = plane_basis(n);
        let q = [dot3(p, u), dot3(p, v)];
        let mut inside = false;
        for l in std::iter::once(&f.outer).chain(f.inner.iter()) {
            let ids = self.loop_points(l, &m.edges);
            let k = ids.len();
            for i in 0..k {
                let (a, b) = (m.points[ids[i] as usize], m.points[ids[(i + 1) % k] as usize]);
                if crosses_ray([dot3(a, u), dot3(a, v)], [dot3(b, u), dot3(b, v)], q) {
                    inside = !inside;
                }
            }
        }
        inside
    }

    /// cuts a round hole: all material inside the cylinder of `radius` around the line
    /// through `origin` along `dir` (any length, any direction), between the two planes
    /// square to `dir` at the distances `from` and `to` from `origin` (mm along `dir`,
    /// from < to), is removed. Answers how many separate walls were cut (0: the cylinder
    /// meets no material, the body is unchanged). On a refusal the body is unchanged.
    ///
    /// A wall is a stretch of the axis inside material. Wherever the cylinder goes into or
    /// out of the material it must do so through the inside of one flat face (the whole cut
    /// circle or ellipse strictly inside it, clear of its edges and holes by 1e-7), and the
    /// cylinder must stay clear of every edge and every round, conical or screw face. A
    /// stretch end inside material gives a flat round floor (a blind hole). A stretch that
    /// starts and ends inside the same material, with no face crossed, would be a closed
    /// cavity, not a hole: it is refused (Unsupported).
    pub fn drill(&mut self, origin: Vec3, dir: Vec3, radius: f64, from: f64, to: f64) -> Result<usize, Refusal> {
        let all = [origin[0], origin[1], origin[2], dir[0], dir[1], dir[2], radius, from, to];
        if !all.iter().all(|v| v.is_finite()) {
            return Err(Refusal::NotFinite);
        }
        let big = dir[0].abs().max(dir[1].abs()).max(dir[2].abs());
        if radius <= 0.0 || big == 0.0 || from >= to {
            return Err(Refusal::NotPositive);
        }
        if all[..3].iter().chain(all[6..].iter()).any(|v| v.abs() > LIMIT) {
            return Err(Refusal::Unsupported);
        }
        let d = unit3(scale3(dir, 1.0 / big));
        let r = radius;
        let (lo, hi) = (from - TOL, to + TOL);
        let m = self.mesh(CHORD);
        let margin = TOL + MARGIN_FACTOR * CHORD;
        let at = |t: f64| add3(origin, scale3(d, t));

        // 1. round, conical and screw faces: the capsule round the axis must miss every
        //    triangle of their mesh by more than the mesh may be off
        let (a, b) = (at(lo), at(hi));
        let reach = r + margin;
        let (qlo, qhi): (Vec3, Vec3) = (
            std::array::from_fn(|i| a[i].min(b[i]) - reach),
            std::array::from_fn(|i| a[i].max(b[i]) + reach),
        );
        for (k, t) in m.triangles.iter().enumerate() {
            if matches!(self.faces[m.face_of[k] as usize].surface, Surface::Plane { .. }) {
                continue;
            }
            let tri = [m.points[t[0] as usize], m.points[t[1] as usize], m.points[t[2] as usize]];
            let off = (0..3).any(|i| {
                let (tl, th) = (tri[0][i].min(tri[1][i]).min(tri[2][i]), tri[0][i].max(tri[1][i]).max(tri[2][i]));
                th < qlo[i] || tl > qhi[i]
            });
            if !off && seg_tri_dist(a, b, &tri) <= reach {
                return Err(Refusal::Unsupported);
            }
        }

        // 2. edges: no edge may come into the cylinder (an edge outside the slab does not)
        let mut offending = Vec::new();
        for (k, e) in self.edges.iter().enumerate() {
            let line = matches!(e, Edge::Line { .. });
            let need = r + TOL + if line { 0.0 } else { MARGIN_FACTOR * CHORD };
            let poly = &m.edges[k];
            let near = poly
                .windows(2)
                .any(|w| seg_axis_dist(m.points[w[0] as usize], m.points[w[1] as usize], origin, d, lo, hi) <= need);
            if near {
                offending.push(k);
            }
        }
        // the flat faces and where the axis meets their planes
        let plane_of = |f: &Face| match &f.surface {
            Surface::Plane { origin, normal } => Some((*origin, unit3(*normal))),
            _ => None,
        };
        let meets = |p: Vec3, n: Vec3| -> Option<f64> {
            let c = dot3(n, d);
            (c.abs() >= PARALLEL).then(|| dot3(n, sub3(p, origin)) / c)
        };
        if !offending.is_empty() {
            for &k in &offending {
                for (fi, f) in self.faces.iter().enumerate() {
                    let uses = std::iter::once(&f.outer).chain(f.inner.iter()).any(|l| l.iter().any(|&(e, _)| e.0 as usize == k));
                    let Some((p, n)) = plane_of(f) else { continue };
                    if !uses {
                        continue;
                    }
                    let _ = fi;
                    if let Some(t) = meets(p, n) {
                        return Err(if self.face_has_point(&m, f, n, at(t)) { Refusal::TooCloseToEdge } else { Refusal::NotInsideFace });
                    }
                }
            }
            return Err(Refusal::Unsupported);
        }

        // 3. flat faces: where is the cylinder inside a face?
        let mut crossings: Vec<Crossing> = Vec::new();
        for (fi, f) in self.faces.iter().enumerate() {
            let Some((p, n)) = plane_of(f) else { continue };
            let c = dot3(n, d);
            if c.abs() < PARALLEL {
                // the axis runs along the plane: a face that the cylinder meets is not supported
                let dist = dot3(n, sub3(origin, p));
                if dist.abs() > r + TOL {
                    continue;
                }
                let probe = sub3(at(0.5 * (from + to)), scale3(n, dist));
                if self.face_has_point(&m, f, n, probe) {
                    return Err(Refusal::Unsupported);
                }
                continue;
            }
            let tc = dot3(n, sub3(p, origin)) / c;
            let np = norm3(perp3(n, d));
            let w = r * np / c.abs();
            if tc + w < from - TOL || tc - w > to + TOL {
                continue;
            }
            let probe = if np < SQUARE {
                at(tc)
            } else {
                let ts = tc.clamp(from, to);
                let u0 = scale3(perp3(n, d), 1.0 / np);
                add3(at(ts), scale3(u0, (tc - ts) * c / np))
            };
            if !self.face_has_point(&m, f, n, probe) {
                continue;
            }
            // the whole cut must lie between the two end planes, clear of them
            if tc - w <= from + TOL || tc + w >= to - TOL {
                return Err(Refusal::Unsupported);
            }
            crossings.push(Crossing { face: fi, normal: n, t: tc, exit: c > 0.0 });
        }
        crossings.sort_by(|x, y| x.t.partial_cmp(&y.t).unwrap_or(std::cmp::Ordering::Equal));
        if crossings.windows(2).any(|w| w[1].t - w[0].t <= TOL) {
            return Err(Refusal::Unsupported);
        }

        // 4. the walls
        let mut inside = match crossings.first() {
            Some(c) => c.exit,
            None => {
                if point_in_mesh(&m, at(from)) {
                    // inside material from end to end, no face crossed: a closed cavity
                    return Err(Refusal::Unsupported);
                }
                return Ok(0);
            }
        };
        let mut walls: Vec<(End, End)> = Vec::new();
        let mut open = if inside { Some(End::Floor(from)) } else { None };
        for (k, c) in crossings.iter().enumerate() {
            if c.exit != inside {
                return Err(Refusal::Unsupported);
            }
            if inside {
                walls.push((open.take().unwrap_or(End::Floor(from)), End::Cross(k)));
            } else {
                open = Some(End::Cross(k));
            }
            inside = !inside;
        }
        if inside {
            walls.push((open.take().unwrap_or(End::Floor(to)), End::Floor(to)));
        }

        // 5. build on a copy, check the result against the formula, then keep it
        let mut work = self.clone();
        let before = self.volume();
        let mut lost = 0.0;
        let e1 = square_to(d);
        for &(s, e) in &walls {
            let tpos = |x: End| match x {
                End::Floor(t) => t,
                End::Cross(k) => crossings[k].t,
            };
            let (t0, t1) = (tpos(s), tpos(e));
            lost += PI * r * r * (t1 - t0);
            let rims: Vec<EdgeId> = [s, e].iter().map(|&x| work.rim_edge(x, &crossings, origin, d, e1, r)).collect();
            let wall = Face {
                surface: Surface::Cylinder { origin: at(t0), axis: d, radius: r },
                outward: false,
                outer: vec![(rims[1], false)],
                inner: vec![vec![(rims[0], true)]],
            };
            work.push_face(wall);
            for (x, rim) in [s, e].iter().zip(&rims) {
                match *x {
                    End::Floor(t) => {
                        // the floor faces into the hole: along +d at the start, -d at the end
                        let start = t == from;
                        let normal = if start { d } else { scale3(d, -1.0) };
                        work.push_face(Face {
                            surface: Surface::Plane { origin: at(t), normal },
                            outward: true,
                            outer: vec![(*rim, !start)],
                            inner: Vec::new(),
                        });
                    }
                    End::Cross(k) => {
                        let c = &crossings[k];
                        work.faces[c.face].inner.push(vec![(*rim, c.exit)]);
                    }
                }
            }
        }
        let after = work.volume();
        let expect = before - lost;
        if work.check().is_err() || !after.is_finite() || (after - expect).abs() > 1e-9 * before.abs().max(1.0) {
            return Err(Refusal::Unsupported);
        }
        *self = work;
        Ok(walls.len())
    }

    // the closed edge that bounds the hole at one end of a wall: a circle, or the ellipse of
    // the cut with a tilted plane (runs counter-clockwise about +d)
    fn rim_edge(&mut self, x: End, crossings: &[Crossing], o: Vec3, d: Vec3, e1: Vec3, r: f64) -> EdgeId {
        let (t, normal) = match x {
            End::Floor(t) => (t, None),
            End::Cross(k) => (crossings[k].t, Some(crossings[k].normal)),
        };
        let center = add3(o, scale3(d, t));
        if let Some(n) = normal {
            let np = perp3(n, d);
            let len = norm3(np);
            if len >= SQUARE {
                let c = dot3(n, d);
                let u0 = scale3(np, 1.0 / len);
                // the major semi-axis: r u0 - (r |n_perp| / c) d, of length r / |c|
                let major = sub3(scale3(u0, r), scale3(d, r * len / c));
                let minor = scale3(cross3(d, u0), r);
                let vertex = self.push_vertex(add3(center, major));
                return self.push_edge(Edge::Ellipse { center, major, minor, vertex });
            }
        }
        let vertex = self.push_vertex(add3(center, scale3(e1, r)));
        self.push_edge(Edge::Circle { center, axis: d, radius: r, vertex })
    }
}
