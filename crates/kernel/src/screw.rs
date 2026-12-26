// screw motions around the Z axis: helices and screw surfaces. Points, exact volume,
// numerical area, the sampled mesh of a face, and the piecewise polynomial (B-spline) data
// that STEP needs for the curves and surfaces that STEP has no entity for

use crate::geom::{cross3, dot3, sub3};
use crate::model::*;
use std::f64::consts::PI;

/// polynomial degree of the pieces of a helix in the STEP file
pub(crate) const DEG: usize = 5;

/// Error wanted of the rotation polynomials per unit of radius times the largest radius
/// (mm). The spec asks for 1e-6; the pieces are made 100 times finer than that needs.
#[allow(dead_code)] const SPLINE_TARGET: f64 = crate::numbers::DEFAULT.iterate.residual.solids_spline_target;

// 8 point Gauss-Legendre rule (half of the nodes; the others are the mirror images)
const GL_X: [f64; 4] = [0.18343464249564980, 0.52553240991632899, 0.79666647741362674, 0.96028985649753623];
const GL_W: [f64; 4] = [0.36268378337836198, 0.31370664587788729, 0.22238103445337447, 0.10122853629037626];

/// integral of f over [a, b] with `panels` panels of the 8 point rule
pub(crate) fn integrate(a: f64, b: f64, panels: usize, f: &dyn Fn(f64) -> f64) -> f64 {
    let panels = panels.max(1);
    let h = (b - a) / panels as f64;
    let mut sum = 0.0;
    for p in 0..panels {
        let mid = a + h * (p as f64 + 0.5);
        for k in 0..4 {
            let d = 0.5 * h * GL_X[k];
            sum += GL_W[k] * (f(mid - d) + f(mid + d));
        }
    }
    sum * 0.5 * h
}

impl Generator {
    /// the point at u in [0, 1]
    pub(crate) fn at(&self, u: f64) -> Vec3 {
        match self {
            Generator::Line { from, to } => std::array::from_fn(|i| from[i] + u * (to[i] - from[i])),
            Generator::Arc { center, z, radius, start, sweep } => {
                let (s, c) = (start + sweep * u).sin_cos();
                [center[0] + radius * c, center[1] + radius * s, *z]
            }
        }
    }

    /// the derivative by u
    pub(crate) fn d(&self, u: f64) -> Vec3 {
        match self {
            Generator::Line { from, to } => sub3(*to, *from),
            Generator::Arc { radius, start, sweep, .. } => {
                let (s, c) = (start + sweep * u).sin_cos();
                [-radius * s * sweep, radius * c * sweep, 0.0]
            }
        }
    }

    /// an upper bound of the distance of its points from the Z axis
    pub(crate) fn rmax(&self) -> f64 {
        match self {
            Generator::Line { from, to } => from[0].hypot(from[1]).max(to[0].hypot(to[1])),
            Generator::Arc { center, radius, .. } => center[0].hypot(center[1]) + radius,
        }
    }

    // number of panels for a smooth integral over the generator
    fn panels(&self) -> usize {
        match self {
            Generator::Line { .. } => int!(mesh.segments.solids_panels),
            Generator::Arc { sweep, .. } => (sweep.abs() / (PI / 6.0)).ceil() as usize + 1,
        }
    }
}

/// the point of the screw surface at (u, s)
pub(crate) fn screw_at(gen: &Generator, angle: f64, rise: f64, u: f64, s: f64) -> Vec3 {
    helix_at(gen.at(u), angle, rise, s)
}

/// the point `p0` after the screw motion of parameter s: turned by angle s, lifted by rise s
pub(crate) fn helix_at(p0: Vec3, angle: f64, rise: f64, s: f64) -> Vec3 {
    let (sn, c) = (angle * s).sin_cos();
    [c * p0[0] - sn * p0[1], sn * p0[0] + c * p0[1], p0[2] + rise * s]
}

// the vector S_u x S_s of the surface, rotated back to s = 0 (its length is the area element)
pub(crate) fn normal_element(gen: &Generator, angle: f64, rise: f64, u: f64) -> Vec3 {
    let g = gen.at(u);
    let d = gen.d(u);
    [d[1] * rise - d[2] * angle * g[0], -d[2] * angle * g[1] - d[0] * rise, angle * (g[0] * d[0] + g[1] * d[1])]
}

/// area of a screw surface: the element does not depend on s, so one integral over u
pub(crate) fn screw_area(gen: &Generator, angle: f64, rise: f64) -> f64 {
    integrate(0.0, 1.0, gen.panels() * 2, &|u| {
        let n = normal_element(gen, angle, rise, u);
        dot3(n, n).sqrt()
    })
}

/// the integral of p . n dA over the surface (n the S_u x S_s direction): three times the
/// volume that the surface contributes by the divergence theorem. In the frame that turns
/// with s the integrand is h (c x d) - dz a |c|^2 + a (gz + h/2) (c . d) after the s integral,
/// c the plan point of the generator, d its derivative, a the angle, h the rise.
pub(crate) fn screw_flux(gen: &Generator, angle: f64, rise: f64) -> f64 {
    integrate(0.0, 1.0, gen.panels() * 2, &|u| {
        let g = gen.at(u);
        let d = gen.d(u);
        rise * (g[0] * d[1] - g[1] * d[0]) - d[2] * angle * (g[0] * g[0] + g[1] * g[1])
            + angle * (g[2] + 0.5 * rise) * (g[0] * d[0] + g[1] * d[1])
    })
}

/// integral of (p - p0) x dp along a helix from `start`, forward
pub(crate) fn helix_cross(start: Vec3, angle: f64, rise: f64, p0: Vec3) -> Vec3 {
    let panels = (angle.abs() / (PI / 6.0)).ceil() as usize + 1;
    let comp = |k: usize| {
        integrate(0.0, 1.0, panels, &|s| {
            let p = helix_at(start, angle, rise, s);
            let (sn, c) = (angle * s).sin_cos();
            let dp = [angle * (-sn * start[0] - c * start[1]), angle * (c * start[0] - sn * start[1]), rise];
            cross3(sub3(p, p0), dp)[k]
        })
    };
    [comp(0), comp(1), comp(2)]
}

// ---------------------------------------------------------------------------------------
// the polynomial pieces

/// the number of pieces of a helix of angle `angle` whose points are at most `rmax` from the
/// axis: the quintic that matches value, slope and curvature of cos and sin at both ends of a
/// piece of angle phi is off by at most phi^6 / 46080 (per unit of radius)
pub(crate) fn pieces(angle: f64, rmax: f64) -> usize {
    let phi = (46080.0 * num!(iterate.residual.solids_spline_target) / rmax.max(1.0)).powf(1.0 / 6.0).min(PI / 6.0);
    ((angle.abs() / phi).ceil() as usize).clamp(1, 1_000_000)
}

/// Bezier points (c, s) of the quintic that stands for (cos, sin) of the angle
/// `angle j / n + (angle / n) t`, t in [0, 1]: Hermite data of order two at both ends
pub(crate) fn rot_piece(angle: f64, j: usize, n: usize) -> [[f64; 2]; DEG + 1] {
    let phi = angle / n as f64;
    let a0 = angle * (j as f64) / (n as f64);
    let a1 = angle * ((j + 1) as f64) / (n as f64);
    let (s0, c0) = a0.sin_cos();
    let (s1, c1) = a1.sin_cos();
    let k = DEG as f64;
    // f = (c, s), f' = phi (-s, c), f'' = -phi^2 f
    let b0 = [c0, s0];
    let b1 = [c0 - phi * s0 / k, s0 + phi * c0 / k];
    let sec = phi * phi / (k * (k - 1.0));
    let b2 = [2.0 * b1[0] - b0[0] - sec * c0, 2.0 * b1[1] - b0[1] - sec * s0];
    let b5 = [c1, s1];
    let b4 = [c1 + phi * s1 / k, s1 - phi * c1 / k];
    let b3 = [2.0 * b4[0] - b5[0] - sec * c1, 2.0 * b4[1] - b5[1] - sec * s1];
    [b0, b1, b2, b3, b4, b5]
}

/// control points of the helix of the point `p0` as a chain of `n` Bezier pieces (the pieces
/// share their end points): 5 n + 1 points
pub(crate) fn helix_ctrl(p0: Vec3, angle: f64, rise: f64, n: usize) -> Vec<Vec3> {
    let mut out = Vec::with_capacity(DEG * n + 1);
    for j in 0..n {
        let piece = rot_piece(angle, j, n);
        for (k, b) in piece.iter().enumerate() {
            if k == 0 && j > 0 {
                continue;
            }
            let s = (j as f64 + k as f64 / DEG as f64) / n as f64;
            out.push([b[0] * p0[0] - b[1] * p0[1], b[1] * p0[0] + b[0] * p0[1], p0[2] + rise * s]);
        }
    }
    out
}

/// knots of a chain of `n` pieces: (distinct values, multiplicities)
pub(crate) fn chain_knots(n: usize, deg: usize) -> (Vec<f64>, Vec<usize>) {
    let knots: Vec<f64> = (0..=n).map(|j| j as f64 / n as f64).collect();
    let mut mult = vec![deg; n + 1];
    mult[0] = deg + 1;
    mult[n] = deg + 1;
    (knots, mult)
}

/// the exact arc as a rational quadratic B-spline: (plan points, weights, distinct knots,
/// multiplicities); every piece of at most a quarter turn
pub(crate) fn arc_nurbs(center: [f64; 2], radius: f64, start: f64, sweep: f64) -> (Vec<[f64; 2]>, Vec<f64>, Vec<f64>, Vec<usize>) {
    let n = ((sweep.abs() / (PI / 2.0)).ceil() as usize).max(1);
    let step = sweep / n as f64;
    let w = (step / 2.0).cos();
    let at = |a: f64, r: f64| [center[0] + r * a.cos(), center[1] + r * a.sin()];
    let mut pts = vec![at(start, radius)];
    let mut wts = vec![1.0];
    for i in 0..n {
        pts.push(at(start + step * (i as f64 + 0.5), radius / w));
        wts.push(w);
        pts.push(at(start + step * (i as f64 + 1.0), radius));
        wts.push(1.0);
    }
    let knots: Vec<f64> = (0..=n).map(|j| j as f64 / n as f64).collect();
    let mut mult = vec![2; n + 1];
    mult[0] = 3;
    mult[n] = 3;
    (pts, wts, knots, mult)
}

/// Largest distance between the quintic rotation and the true rotation, times `rmax`, found
/// by sampling every piece of the chain (de Casteljau) at 64 places. This is the error of
/// every helix edge and screw surface of a body, since both are linear in the rotation.
pub(crate) fn rotation_error(angle: f64, n: usize, rmax: f64) -> f64 {
    let mut worst: f64 = 0.0;
    for j in 0..n {
        let b = rot_piece(angle, j, n);
        for i in 0..=int!(samples.along.solids_rotation_error) {
            let t = i as f64 / int!(samples.along.solids_rotation_error, usize) as f64;
            // Bernstein form
            let (mut c, mut s) = (0.0, 0.0);
            let mut binom = 1.0;
            for (k, p) in b.iter().enumerate() {
                if k > 0 {
                    binom = binom * (DEG - k + 1) as f64 / k as f64;
                }
                let w = binom * t.powi(k as i32) * (1.0 - t).powi((DEG - k) as i32);
                c += w * p[0];
                s += w * p[1];
            }
            let a = angle * (j as f64 + t) / n as f64;
            worst = worst.max((c - a.cos()).hypot(s - a.sin()));
        }
    }
    worst * rmax
}

// ---------------------------------------------------------------------------------------
// body level helpers

impl Body {
    /// the generator data of a screw face
    pub(crate) fn screw_of(f: &Face) -> Option<(&Generator, f64, f64)> {
        match &f.surface {
            Surface::Screw { gen, angle, rise } => Some((gen, *angle, *rise)),
            _ => None,
        }
    }

    // the largest radius and the largest angle among all screw surfaces and helix edges
    fn screw_extent(&self) -> (f64, f64) {
        let (mut r, mut a): (f64, f64) = (0.0, 0.0);
        for f in &self.faces {
            if let Some((g, ang, _)) = Self::screw_of(f) {
                r = r.max(g.rmax());
                a = a.max(ang.abs());
            }
        }
        for e in &self.edges {
            if let Edge::Helix { from, angle, .. } = e {
                let p = self.pos(*from);
                r = r.max(p[0].hypot(p[1]));
                a = a.max(angle.abs());
            }
        }
        (r, a)
    }

    /// the number of pieces of every helix and screw surface of the body in a STEP file
    pub(crate) fn spline_pieces(&self) -> usize {
        let (r, a) = self.screw_extent();
        pieces(a, r)
    }

    /// The largest distance between the B-spline curves and surfaces that `step` writes for
    /// the helices and screw surfaces of this body and the exact shapes (mm); 0 when there
    /// are none. Sampled: see PASSPORT.md.
    pub fn spline_error(&self) -> f64 {
        let (r, a) = self.screw_extent();
        if a == 0.0 {
            return 0.0;
        }
        rotation_error(a, self.spline_pieces(), r)
    }

    /// number of samples along every helix of the body for a mesh with the given chord
    pub(crate) fn helix_steps(&self, chord: f64) -> usize {
        let (r, a) = self.screw_extent();
        if a == 0.0 {
            return 1;
        }
        let chord = if chord.is_finite() && chord > 0.0 { chord } else { num!(mesh.chord.solids_helix_steps) };
        let step = if r > chord { 2.0 * (1.0 - chord / r).acos() } else { PI / 2.0 };
        // never coarser than 15 degrees, so that thin faces still show their twist
        let step = step.min(PI / 12.0);
        ((a / step).ceil() as usize).clamp(2, 400_000)
    }

    /// For every edge the least number of pieces it must be cut into (1 when free). A screw
    /// face is a grid whose quads are cut by a diagonal; a quad of width w (along the
    /// generator, seen from above) and a turn of d between its rows is off the surface by
    /// about d w / 4, so the rims of the face (bottom and top) get w <= 4 chord / d.
    pub(crate) fn rim_cuts(&self, chord: f64, steps: usize) -> Vec<usize> {
        let mut cuts = vec![1usize; self.edges.len()];
        let chord = if chord.is_finite() && chord > 0.0 { chord } else { num!(mesh.chord.solids_helix_steps) };
        for f in &self.faces {
            let Some((gen, angle, _)) = Self::screw_of(f) else { continue };
            if f.outer.len() != 4 {
                continue;
            }
            let len = match gen {
                Generator::Line { from, to } => (to[0] - from[0]).hypot(to[1] - from[1]),
                Generator::Arc { radius, sweep, .. } => radius * sweep.abs(),
            };
            let turn = angle.abs() / steps as f64;
            let n = ((len * turn / (num!(mesh.heuristic.solids_rim_cuts) * chord)).ceil() as usize).clamp(1, 5000);
            for k in [0, 2] {
                let e = f.outer[k].0 .0 as usize;
                cuts[e] = cuts[e].max(n);
            }
        }
        cuts
    }

    /// the face of a screw surface as a grid between its four boundary polylines
    pub(crate) fn mesh_screw(
        &self,
        f: &Face,
        edges: &[Vec<u32>],
        points: &mut Vec<[f64; 3]>,
        tris: &mut Vec<[u32; 3]>,
    ) {
        let Some((gen, angle, rise)) = Self::screw_of(f) else { return };
        if f.outer.len() != 4 {
            return;
        }
        // the polyline of a loop entry in walking order
        let walk = |k: usize| -> Vec<u32> {
            let (e, rev) = f.outer[k];
            let p = &edges[e.0 as usize];
            if rev {
                p.iter().rev().copied().collect()
            } else {
                p.clone()
            }
        };
        let bottom = walk(0);
        let right = walk(1);
        let mut top = walk(2);
        top.reverse();
        let mut left = walk(3);
        left.reverse();
        let (nu, ns) = (bottom.len() - 1, left.len() - 1);
        if top.len() != bottom.len() || right.len() != left.len() {
            return;
        }
        let mut grid = vec![vec![0u32; nu + 1]; ns + 1];
        for j in 0..=ns {
            for i in 0..=nu {
                grid[j][i] = if j == 0 {
                    bottom[i]
                } else if j == ns {
                    top[i]
                } else if i == 0 {
                    left[j]
                } else if i == nu {
                    right[j]
                } else {
                    points.push(screw_at(gen, angle, rise, i as f64 / nu as f64, j as f64 / ns as f64));
                    points.len() as u32 - 1
                };
            }
        }
        for j in 0..ns {
            for i in 0..nu {
                let (a, b, c, d) = (grid[j][i], grid[j][i + 1], grid[j + 1][i + 1], grid[j + 1][i]);
                // the shorter diagonal keeps thin twisted faces from folding
                let (pa, pb, pc, pd) = (points[a as usize], points[b as usize], points[c as usize], points[d as usize]);
                let len = |p: [f64; 3], q: [f64; 3]| dot3(sub3(p, q), sub3(p, q));
                if len(pa, pc) <= len(pb, pd) {
                    tris.push([a, b, c]);
                    tris.push([a, c, d]);
                } else {
                    tris.push([a, b, d]);
                    tris.push([b, c, d]);
                }
            }
        }
    }
}

