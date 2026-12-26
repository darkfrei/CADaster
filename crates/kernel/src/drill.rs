// drill: a round hole in any direction, cut through flat faces (see PASSPORT.md, block 6)

use crate::geom::{cross3, crosses_ray, dot3, sub3};
use crate::mesh::{plane_basis, Mesh};
use crate::model::*;

// chord error of the mesh that the clearance tests look at; curved things are trusted only
// up to MARGIN_FACTOR chords
#[allow(dead_code)] pub(crate) const CHORD: f64 = crate::numbers::DEFAULT.mesh.chord.solids_chord;
#[allow(dead_code)] pub(crate) const MARGIN_FACTOR: f64 = crate::numbers::DEFAULT.relative.factor_on_tolerance.solids_margin_factor;
// a plane whose normal is this square to the axis counts as parallel to it
#[allow(dead_code)] pub(crate) const PARALLEL: f64 = crate::numbers::DEFAULT.angle.parallel.solids_parallel;
// a cut this square to the axis is a circle
#[allow(dead_code)] pub(crate) const SQUARE: f64 = crate::numbers::DEFAULT.angle.square.solids_square;
#[allow(dead_code)] pub(crate) const LIMIT: f64 = crate::numbers::DEFAULT.limit.largest_size.solids_limit;

pub(crate) fn add3(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

pub(crate) fn scale3(a: Vec3, s: f64) -> Vec3 {
    [a[0] * s, a[1] * s, a[2] * s]
}

pub(crate) fn norm3(a: Vec3) -> f64 {
    dot3(a, a).sqrt()
}

pub(crate) fn unit3(a: Vec3) -> Vec3 {
    scale3(a, 1.0 / norm3(a))
}

// the part of v square to the unit d
pub(crate) fn perp3(v: Vec3, d: Vec3) -> Vec3 {
    sub3(v, scale3(d, dot3(v, d)))
}

// one fixed unit vector square to d (the same rule as the STEP writer)
pub(crate) fn square_to(d: Vec3) -> Vec3 {
    let c = cross3([0.0, 0.0, 1.0], d);
    if dot3(c, c) < num!(guard.direction.solids) {
        [1.0, 0.0, 0.0]
    } else {
        unit3(c)
    }
}

/// is the plan view (x, y) point q inside the plan view of an ellipse
pub(crate) fn plan_ellipse_contains(c: Vec3, major: Vec3, minor: Vec3, q: [f64; 2]) -> bool {
    let det = major[0] * minor[1] - major[1] * minor[0];
    if det.abs() < num!(relative.degenerate.round) {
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
    for _ in 0..int!(steps.bisection.solids_plan_ellipse_dist) {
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
pub(crate) fn seg_axis_dist(p: Vec3, q: Vec3, o: Vec3, d: Vec3, lo: f64, hi: f64) -> f64 {
    let tp = dot3(sub3(p, o), d);
    let tq = dot3(sub3(q, o), d);
    let (mut s0, mut s1) = (0.0f64, 1.0f64);
    let dt = tq - tp;
    if dt.abs() < num!(guard.division.mesh) {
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
    if a <= num!(guard.division.mesh) && e <= num!(guard.division.mesh) {
        (s, t) = (0.0, 0.0);
    } else if a <= num!(guard.division.mesh) {
        s = 0.0;
        t = (f / e).clamp(0.0, 1.0);
    } else {
        let c = dot3(d1, r);
        if e <= num!(guard.division.mesh) {
            t = 0.0;
            s = (-c / a).clamp(0.0, 1.0);
        } else {
            let b = dot3(d1, d2);
            let den = a * e - b * b;
            let mut ss = if den > num!(guard.division.mesh) { ((b * f - c * e) / den).clamp(0.0, 1.0) } else { 0.0 };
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
pub(crate) fn point_tri_dist(p: Vec3, t: &[Vec3; 3]) -> f64 {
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
                            if den.abs() < num!(guard.division.mesh) {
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
pub(crate) fn seg_hits_tri(p: Vec3, q: Vec3, t: &[Vec3; 3]) -> bool {
    let dir = sub3(q, p);
    match ray_tri(p, dir, t) {
        Some(s) => (0.0..=1.0).contains(&s),
        None => false,
    }
}

// parameter s of the hit of the line p + s dir with the triangle (Moller-Trumbore)
pub(crate) fn ray_tri(p: Vec3, dir: Vec3, t: &[Vec3; 3]) -> Option<f64> {
    let (e1, e2) = (sub3(t[1], t[0]), sub3(t[2], t[0]));
    let h = cross3(dir, e2);
    let a = dot3(e1, h);
    if a.abs() < num!(guard.division.mesh) {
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

pub(crate) fn seg_tri_dist(p: Vec3, q: Vec3, t: &[Vec3; 3]) -> f64 {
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
pub(crate) fn point_in_mesh(m: &Mesh, p: Vec3) -> bool {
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

/// the three rays of `point_in_mesh`
pub(crate) const RAYS: [Vec3; 3] = [[0.5773, 0.3011, 0.7581], [-0.2897, 0.8134, -0.5051], [0.1279, -0.6613, -0.7385]];

/// how often a ray goes through triangles `t` that lie in a tree: only those are asked whose boxes it meets
pub(crate) fn hits_in_tree(tree: &crate::boxes::Tree, t: impl Fn(usize) -> [Vec3; 3], p: Vec3, d: Vec3) -> usize {
    let mut hits = 0;
    tree.along(p, d, |i| hits += usize::from(ray_tri(p, d, &t(i)).is_some_and(|s| s > 0.0)));
    hits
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
        for (fi, f) in self.faces.iter().enumerate() {
            // a flat ring between two hole walls (a step of a bore or of a stepped pocket)
            // marks a wider room inside the material
            let is_ring = matches!(f.surface, Surface::Plane { .. }) && self.two_rims(f) && {
                let rims = [f.outer[0].0, f.inner[0][0].0];
                rims.iter().all(|&e| {
                    self.faces.iter().enumerate().any(|(gi, g)| {
                        gi != fi
                            && !g.outward
                            && matches!(g.surface, Surface::Cylinder { .. } | Surface::Cone { .. })
                            && std::iter::once(&g.outer).chain(g.inner.iter()).any(|l| l.iter().any(|&(x, _)| x == e))
                    })
                })
            };
            // a cone of a bore (any direction, also vertical) or a sideways cylinder
            let (axis, is_cone) = match &f.surface {
                Surface::Cylinder { axis, .. } => (axis, false),
                Surface::Cone { axis, .. } => (axis, true),
                Surface::Plane { normal, .. } if is_ring => (normal, true),
                _ => continue,
            };
            if !is_cone && axis[0] == 0.0 && axis[1] == 0.0 {
                continue;
            }
            if is_cone && !is_ring && (f.outward || !self.two_rims(f)) {
                // an outer cone (chamfer, revolve) or one of another kind: not looked at here
                continue;
            }
            if !is_cone && !self.drilled_wall(f, *axis) {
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
            if lo[0] <= b[2] && hi[0] >= b[0] && lo[1] <= b[3] && hi[1] >= b[1] && lo[2] <= zhi && hi[2] >= zlo {
                return true;
            }
        }
        false
    }

    // a face bounded by exactly two closed round edges (circle or ellipse): outer and inner[0]
    pub(crate) fn two_rims(&self, f: &Face) -> bool {
        let rim = |l: &Loop| if let [(e, _)] = l.as_slice() { self.rim_plane(*e).is_some() } else { false };
        f.inner.len() == 1 && rim(&f.outer) && rim(&f.inner[0])
    }

    // is a point of the plane of the flat face `f` inside the face (outer loop in, inner
    // loops out), the loops taken as the sampled polylines of the mesh
    pub(crate) fn face_has_point(&self, m: &Mesh, f: &Face, n: Vec3, p: Vec3) -> bool {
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
}
