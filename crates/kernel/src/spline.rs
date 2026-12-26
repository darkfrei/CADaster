// B-spline curves (plain and rational, any degree) as edges, stage 5 of the STEP reader.
// The curve is kept exactly as the file writes it. Values and derivatives follow from the
// textbook basis recursion (Cox - de Boor); integrals along it are taken with Gauss-Legendre
// panels between the knots, halved until two results agree, and give that difference as error.

use crate::geom::{cross3, dot3, sub3};
use crate::model::*;

/// a B-spline curve: `points.len() + degree + 1` is the sum of `mults`, `knots` are the
/// different knots in rising order, `weights` (all > 0) make it rational
#[derive(Clone, Debug, PartialEq)]
pub struct SplineCurve {
    pub degree: usize,
    pub points: Vec<Vec3>,
    pub weights: Option<Vec<f64>>,
    pub knots: Vec<f64>,
    pub mults: Vec<usize>,
    /// the file's closed_curve flag (kept for writing back)
    pub closed: bool,
}

/// the exact rule of an edge: the curve is where surface `a` meets surface `b`. The spline of
/// the edge is only the file's picture of it.
#[derive(Clone, Debug, PartialEq)]
pub struct Meet {
    pub a: Surface,
    pub b: Surface,
}

impl SplineCurve {
    /// why the numbers do not make a curve, if they do not
    pub fn fault(&self) -> Option<&'static str> {
        let p = self.degree;
        if p == 0 || p > int!(limit.most.spline_fault) {
            return Some("has a degree outside 1 to 25");
        }
        if self.points.len() < p + 1 {
            return Some("has too few control points for its degree");
        }
        if self.knots.len() != self.mults.len() || self.knots.len() < 2 {
            return Some("has knots and multiplicities that do not match");
        }
        let last = self.mults.len() - 1;
        if self.mults.iter().enumerate().any(|(i, &m)| m == 0 || m > p + 1 || (m > p && i > 0 && i < last)) {
            return Some("has a knot multiplicity that breaks the curve");
        }
        let sum: usize = self.mults.iter().sum();
        if sum != self.points.len() + p + 1 {
            return Some("has a knot count that does not fit its control points");
        }
        if self.knots.windows(2).any(|w| !(w[1] > w[0])) || self.knots.iter().any(|k| !k.is_finite()) {
            return Some("has knots that do not rise");
        }
        if let Some(w) = &self.weights {
            if w.len() != self.points.len() || w.iter().any(|x| !(*x > 0.0 && x.is_finite())) {
                return Some("has weights that are not all positive");
            }
        }
        let (a, b) = self.domain();
        if !(b > a) {
            return Some("has an empty parameter range");
        }
        None
    }

    pub(crate) fn flat_knots(&self) -> Vec<f64> {
        self.knots.iter().zip(self.mults.iter()).flat_map(|(k, &m)| std::iter::repeat(*k).take(m)).collect()
    }

    /// the parameter range of the curve
    pub fn domain(&self) -> (f64, f64) {
        let u = self.flat_knots();
        (u[self.degree], u[self.points.len()])
    }

    /// the parameters where polynomial pieces meet, with both ends of the range
    pub fn breaks(&self) -> Vec<f64> {
        let (a, b) = self.domain();
        self.knots.iter().copied().filter(|k| *k >= a && *k <= b).collect()
    }

    /// the point at `t`
    pub fn point(&self, t: f64) -> Vec3 {
        self.with_slope(t).0
    }

    /// the point and the derivative at `t`
    pub fn with_slope(&self, t: f64) -> (Vec3, Vec3) {
        self.quick(&self.flat_knots(), t)
    }

    /// the curve ready for many points: point and derivative at a parameter
    pub(crate) fn ready(&self) -> impl Fn(f64) -> (Vec3, Vec3) + '_ {
        let u = self.flat_knots();
        move |t| self.quick(&u, t)
    }

    /// `eval`, faster: the same numbers to the last bit
    pub(crate) fn quick(&self, u: &[f64], t: f64) -> (Vec3, Vec3) {
        match self.degree {
            1 => self.quick_of::<2>(u, t),
            2 => self.quick_of::<3>(u, t),
            3 => self.quick_of::<4>(u, t),
            4 => self.quick_of::<5>(u, t),
            5 => self.quick_of::<6>(u, t),
            6 => self.quick_of::<7>(u, t),
            7 => self.quick_of::<8>(u, t),
            _ => self.eval(u, t),
        }
    }

    // `eval` for the degree N - 1, N known to the compiler; the quotients of the last step are those that the derivative is made of
    // (spline_surface.rs, `basis_of`)
    fn quick_of<const N: usize>(&self, u: &[f64], t: f64) -> (Vec3, Vec3) {
        let (p, n) = (N - 1, self.points.len());
        let t = t.clamp(u[p], u[n]);
        let mut k = u[p..=n].partition_point(|x| *x <= t) + p - 1;
        k = k.min(n - 1);
        while k > p && u[k] == u[k + 1] {
            k -= 1;
        }
        let w = &u[k + 1 - p..k + 1 + p];
        let (mut b, mut q) = ([0.0; N], [0.0; N]);
        b[0] = 1.0;
        for d in 1..=p {
            let mut saved = 0.0;
            for r in 0..d {
                let (hi, lo) = (w[r + p], w[r + p - d]);
                q[r] = b[r] / (hi - lo);
                b[r] = saved + (hi - t) * q[r];
                saved = (t - lo) * q[r];
            }
            b[d] = saved;
        }
        let db: [f64; N] = std::array::from_fn(|r| p as f64 * (if r > 0 { q[r - 1] } else { 0.0 } - if r < p { q[r] } else { 0.0 }));
        let points: &[Vec3] = &self.points[k - p..k + 1];
        let Some(weights) = &self.weights else {
            let (mut a, mut da) = ([0.0; 3], [0.0; 3]);
            for r in 0..N {
                for c in 0..3 {
                    a[c] += b[r] * points[r][c];
                    da[c] += db[r] * points[r][c];
                }
            }
            return (a, da);
        };
        let weights = &weights[k - p..k + 1];
        let (mut a, mut da) = ([0.0; 4], [0.0; 4]);
        for r in 0..N {
            let (x, y) = (b[r] * weights[r], db[r] * weights[r]);
            for c in 0..3 {
                a[c] += x * points[r][c];
                da[c] += y * points[r][c];
            }
            a[3] += x;
            da[3] += y;
        }
        let q: Vec3 = std::array::from_fn(|c| a[c] / a[3]);
        (q, std::array::from_fn(|c| (da[c] - da[3] * q[c]) / a[3]))
    }

    pub(crate) fn eval(&self, u: &[f64], t: f64) -> (Vec3, Vec3) {
        let (p, n) = (self.degree, self.points.len());
        let t = t.clamp(u[p], u[n]);
        // the piece holding t (the last one for the end of the range)
        let mut k = u[p..=n].partition_point(|x| *x <= t) + p - 1;
        k = k.min(n - 1);
        while k > p && u[k] == u[k + 1] {
            k -= 1;
        }
        // the basis functions of degree p - 1, then of degree p
        // (a curve of a file has a degree of 25 at most)
        let mut b = [0.0; 27];
        let mut low = [0.0; 27];
        b[0] = 1.0;
        for d in 1..=p {
            if d == p {
                low = b;
            }
            let mut saved = 0.0;
            for r in 0..d {
                let (hi, lo) = (u[k + r + 1], u[k + 1 + r - d]);
                let q = b[r] / (hi - lo);
                b[r] = saved + (hi - t) * q;
                saved = (t - lo) * q;
            }
            b[d] = saved;
        }
        let (mut a, mut da) = ([0.0; 4], [0.0; 4]);
        for r in 0..=p {
            let i = k - p + r;
            // N'_(i,p) = p (N_(i,p-1) / (u_(i+p) - u_i) - N_(i+1,p-1) / (u_(i+p+1) - u_(i+1)))
            let left = if r > 0 { low[r - 1] / (u[i + p] - u[i]) } else { 0.0 };
            let right = if r < p { low[r] / (u[i + p + 1] - u[i + 1]) } else { 0.0 };
            let db = p as f64 * (left - right);
            let w = self.weights.as_ref().map_or(1.0, |w| w[i]);
            for c in 0..3 {
                a[c] += b[r] * w * self.points[i][c];
                da[c] += db * w * self.points[i][c];
            }
            a[3] += b[r] * w;
            da[3] += db * w;
        }
        if self.weights.is_none() {
            return ([a[0], a[1], a[2]], [da[0], da[1], da[2]]);
        }
        let q: Vec3 = std::array::from_fn(|c| a[c] / a[3]);
        (q, std::array::from_fn(|c| (da[c] - da[3] * q[c]) / a[3]))
    }

    /// parameters from `t0` to `t1` (either way) with every knot between and `n` steps in each
    /// piece; both ends included
    pub(crate) fn steps(&self, t0: f64, t1: f64, n: usize) -> Vec<f64> {
        let (lo, hi) = (t0.min(t1), t0.max(t1));
        let mut cuts = vec![lo];
        // (not a knot beside an end: a piece of no length)
        let hair = num!(param.range_end.spline) * (hi - lo);
        cuts.extend(self.knots.iter().copied().filter(|k| *k > lo + hair && *k < hi - hair));
        cuts.push(hi);
        let mut out = vec![lo];
        for w in cuts.windows(2) {
            for j in 1..=n {
                out.push(if j == n { w[1] } else { w[0] + (w[1] - w[0]) * j as f64 / n as f64 });
            }
        }
        if t0 > t1 {
            out.reverse();
        }
        out
    }

    /// how many samples of a piece make a dense check
    pub(crate) fn dense(&self) -> usize {
        (8 * (self.degree + 1)).max(int!(samples.along.spline_dense))
    }

    /// the parameter of the curve point nearest to `p` and its distance
    pub fn nearest(&self, p: Vec3) -> (f64, f64) {
        let (a, b) = self.domain();
        let at = self.ready();
        let d2 = |t: f64| {
            let d = sub3(at(t).0, p);
            dot3(d, d)
        };
        let ts = self.steps(a, b, self.dense());
        let i = (0..ts.len()).min_by(|&i, &j| d2(ts[i]).total_cmp(&d2(ts[j]))).unwrap_or(0);
        // golden section between the neighbours
        let (mut lo, mut hi) = (ts[i.saturating_sub(1)], ts[(i + 1).min(ts.len() - 1)]);
        let g = (5f64.sqrt() - 1.0) / 2.0;
        for _ in 0..int!(steps.bisection.spline_nearest) {
            let (x, y) = (hi - g * (hi - lo), lo + g * (hi - lo));
            if d2(x) < d2(y) {
                hi = y;
            } else {
                lo = x;
            }
        }
        let best = [ts[i], (lo + hi) / 2.0, a, b].into_iter().min_by(|x, y| d2(*x).total_cmp(&d2(*y))).unwrap_or(ts[i]);
        (best, d2(best).sqrt())
    }

    /// the integral of f(point, derivative) dt from t0 to t1, and an error estimate: the sum
    /// over the panels of the difference between one 12-point Gauss rule and two on the halves
    /// (a panel is halved until that is at the level of rounding). Polynomials up to degree 23
    /// are exact, so plain splines give the closed-form value of p x dp.
    pub(crate) fn integral<const N: usize>(&self, t0: f64, t1: f64, f: &dyn Fn(Vec3, Vec3) -> [f64; N], floor: f64) -> ([f64; N], f64) {
        let u = self.flat_knots();
        let (mut sum, err) = integrate(&self.steps(t0.min(t1), t0.max(t1), 1), &|t| self.quick(&u, t), f, floor);
        if t0 > t1 {
            sum.iter_mut().for_each(|x| *x = -*x);
        }
        (sum, err)
    }

    /// how large the coordinates are and how long the curve is at most: its points are known to
    /// about 1e-16 of the first, an integral over it to that times the second
    fn extent(&self) -> (f64, f64) {
        let far = self.points.iter().flatten().fold(0.0f64, |m, x| m.max(x.abs()));
        let long = self.points.windows(2).map(|w| dot3(sub3(w[1], w[0]), sub3(w[1], w[0])).sqrt()).sum();
        (far, long)
    }

    /// the curve with every control point moved by `f` (a rigid motion or a mirror)
    pub(crate) fn mapped(&self, f: &dyn Fn(Vec3) -> Vec3) -> SplineCurve {
        SplineCurve { points: self.points.iter().map(|p| f(*p)).collect(), ..self.clone() }
    }

    /// sample parameters from t0 to t1 so that the polyline stays within `chord` of the curve
    pub(crate) fn polyline(&self, t0: f64, t1: f64, chord: f64) -> Vec<f64> {
        let mut out = vec![t0];
        let at = self.ready();
        let point = |t: f64| at(t).0;
        let far = |a: Vec3, b: Vec3, p: Vec3| -> f64 {
            let (d, v) = (sub3(b, a), sub3(p, a));
            let l2 = dot3(d, d);
            let t = if l2 > 0.0 { (dot3(v, d) / l2).clamp(0.0, 1.0) } else { 0.0 };
            let q: Vec3 = std::array::from_fn(|i| v[i] - t * d[i]);
            dot3(q, q).sqrt()
        };
        for c in self.steps(t0, t1, 1).windows(2) {
            let mut todo = vec![(c[0], c[1], 0)];
            while let Some((a, b, depth)) = todo.pop() {
                let (pa, pb) = (point(a), point(b));
                let off = [0.25, 0.5, 0.75].iter().map(|k| far(pa, pb, point(a + (b - a) * k))).fold(0.0, f64::max);
                if off <= chord || depth >= int!(limit.most.spline_polyline) {
                    out.push(b);
                } else {
                    let m = (a + b) / 2.0;
                    todo.push((m, b, depth + 1));
                    todo.push((a, m, depth + 1));
                }
            }
        }
        out
    }
}

/// the integral of f(point, derivative) dt along any curve `at`, from the first to the last of
/// the rising `cuts` (the parameters where its smooth pieces meet), with the error estimate of
/// `SplineCurve::integral`. `floor`: a difference this small ends the halving too (the level of
/// rounding where the integral itself may be nothing); it is still counted as error
pub(crate) fn integrate<const N: usize>(cuts: &[f64], at: &dyn Fn(f64) -> (Vec3, Vec3), f: &dyn Fn(Vec3, Vec3) -> [f64; N], floor: f64) -> ([f64; N], f64) {
    integrate_to(cuts, at, f, &[floor; N], 14)
}

/// as `integrate`, with a floor for every component and the largest number of halvings
pub(crate) fn integrate_to<const N: usize>(
    cuts: &[f64],
    at: &dyn Fn(f64) -> (Vec3, Vec3),
    f: &dyn Fn(Vec3, Vec3) -> [f64; N],
    floor: &[f64; N],
    most: u32,
) -> ([f64; N], f64) {
    static RULE: std::sync::OnceLock<[(f64, f64); 12]> = std::sync::OnceLock::new();
    let rule = *RULE.get_or_init(gauss12);
    let panel = |a: f64, b: f64| -> ([f64; N], f64) {
        let (mut s, mut size) = ([0.0; N], 0.0);
        for (x, w) in rule {
            let (p, d) = at((a + b) / 2.0 + (b - a) / 2.0 * x);
            let v = f(p, d);
            for i in 0..N {
                s[i] += w * (b - a) / 2.0 * v[i];
                size += (w * (b - a) / 2.0 * v[i]).abs();
            }
        }
        (s, size)
    };
    let (mut sum, mut err) = ([0.0; N], 0.0);
    for c in cuts.windows(2) {
        let mut todo = vec![(c[0], c[1], panel(c[0], c[1]).0, 0u32)];
        while let Some((a, b, whole, depth)) = todo.pop() {
            let m = (a + b) / 2.0;
            let ((l, sl), (r, sr)) = (panel(a, m), panel(m, b));
            let diff = (0..N).map(|i| (l[i] + r[i] - whole[i]).abs()).fold(0.0, f64::max);
            let fine = (0..N).all(|i| (l[i] + r[i] - whole[i]).abs() <= (num!(iterate.integral.spline_integrate_to) * (sl + sr)).max(floor[i]));
            if fine || depth >= most {
                for i in 0..N {
                    sum[i] += l[i] + r[i];
                }
                err += diff;
            } else {
                todo.push((a, m, l, depth + 1));
                todo.push((m, b, r, depth + 1));
            }
        }
    }
    (sum, err)
}

// nodes and weights of the 12-point Gauss-Legendre rule, from the Legendre recursion
fn gauss12() -> [(f64, f64); 12] {
    let g = gauss(12);
    std::array::from_fn(|i| g[i])
}

/// nodes in (-1, 1) and weights of the n-point Gauss-Legendre rule
pub(crate) fn gauss(n: usize) -> Vec<(f64, f64)> {
    (0..n).map(|i| {
        let mut x = (std::f64::consts::PI * (i as f64 + 0.75) / (n as f64 + 0.5)).cos();
        let mut dp = 1.0;
        for _ in 0..int!(steps.newton.spline_gauss) {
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
        (x, 2.0 / ((1.0 - x * x) * dp * dp))
    }).collect()
}

// signed distance from a plane, cylinder, cone, sphere or torus and its gradient; None for other surfaces
pub(crate) fn level(s: &Surface, p: Vec3) -> Option<(f64, Vec3)> {
    let round = |o: Vec3, z: Vec3| -> Option<(f64, f64, Vec3)> {
        let d = sub3(p, o);
        let h = dot3(d, z);
        let v: Vec3 = std::array::from_fn(|i| d[i] - h * z[i]);
        let rho = dot3(v, v).sqrt();
        (rho > 0.0).then(|| (h, rho, std::array::from_fn(|i| v[i] / rho)))
    };
    match s {
        Surface::Plane { origin, normal } => Some((dot3(sub3(p, *origin), *normal), *normal)),
        Surface::Cylinder { origin, axis, radius } => round(*origin, *axis).map(|(_, rho, u)| (rho - radius, u)),
        Surface::Cone { origin, axis, radius, half_angle } => {
            let (sn, cs) = half_angle.sin_cos();
            round(*origin, *axis).map(|(h, rho, u)| ((rho - radius) * cs - h * sn, std::array::from_fn(|i| cs * u[i] - sn * axis[i])))
        }
        Surface::Sphere { origin, radius, .. } => {
            let d = sub3(p, *origin);
            let l = dot3(d, d).sqrt();
            (l > 0.0).then(|| (l - radius, std::array::from_fn(|i| d[i] / l)))
        }
        Surface::Torus { origin, axis, major, minor } => crate::sphere_torus::torus_level(*origin, *axis, *major, *minor, p),
        // through `Ready`, which keeps the prepared surface
        Surface::Spline(_) | Surface::Screw { .. } => None,
    }
}

// a surface ready to tell many distances: a spline surface with the place of the last foot
enum Side<'a> {
    Plain(&'a Surface),
    Patch(Box<crate::spline_surface::Patch<'a>>, std::cell::Cell<Option<[f64; 2]>>),
}

impl Side<'_> {
    fn of(s: &Surface) -> Side<'_> {
        match s {
            Surface::Spline(s) => Side::Patch(Box::new(crate::spline_surface::Patch::seeded(s)), std::cell::Cell::new(None)),
            s => Side::Plain(s),
        }
    }
    fn level(&self, p: Vec3) -> Option<(f64, Vec3)> {
        match self {
            Side::Plain(s) => level(s, p),
            Side::Patch(s, last) => {
                let start = last.get().or_else(|| s.feet_soon(p, 0.0).first().map(|x| x.0))?;
                let (q, j, _) = s.foot(p, start, None);
                last.set(Some(q));
                let n = s.normal(q);
                Some((dot3(sub3(p, j.p), n), n))
            }
        }
    }
}

/// both surfaces of a `Meet`, ready for many points along one edge
pub(crate) struct Ready<'a>(Side<'a>, Side<'a>);

impl Meet {
    /// the point of the true curve near `p` (Newton steps square to the curve); None where the
    /// two surfaces touch without crossing or the steps do not settle
    pub fn point_near(&self, p: Vec3) -> Option<Vec3> {
        self.ready().near(p)
    }

    pub(crate) fn ready(&self) -> Ready<'_> {
        Ready(Side::of(&self.a), Side::of(&self.b))
    }
}

impl Ready<'_> {
    /// `Meet::point_near` for points in order along an edge
    pub fn near(&self, p: Vec3) -> Option<Vec3> {
        let mut q = p;
        let size = p.iter().fold(1.0f64, |m, x| m.max(x.abs()));
        for _ in 0..int!(steps.newton.spline_near) {
            let ((fa, na), (fb, nb)) = (self.0.level(q)?, self.1.level(q)?);
            if fa.abs().max(fb.abs()) <= num!(iterate.residual.boolean_pierces) * size {
                return Some(q);
            }
            let c = dot3(na, nb);
            let x = cross3(na, nb);
            let det = dot3(x, x);
            if det < num!(relative.degenerate.spline_near) {
                return None;
            }
            let (la, lb) = ((fa - c * fb) / det, (fb - c * fa) / det);
            q = std::array::from_fn(|i| q[i] - la * na[i] - lb * nb[i]);
        }
        let (fa, fb) = (self.0.level(q)?.0, self.1.level(q)?.0);
        (fa.abs().max(fb.abs()) <= num!(iterate.residual.boolean_edge_through) * size).then_some(q)
    }
}

impl Body {
    /// the integral of -h dt (h height along the unit axis z, t the angle about it, both from
    /// o) along a spline edge walked forward, with its error estimate
    pub(crate) fn spline_turn(&self, e: EdgeId, o: Vec3, z: Vec3) -> (f64, f64) {
        let Edge::Spline { curve, range, .. } = &self.edges[e.0 as usize] else { return (f64::NAN, f64::INFINITY) };
        let ([s], err) = curve.integral(range[0], range[1], &|p, dp| {
            let d = sub3(p, o);
            let h = dot3(d, z);
            let v: Vec3 = std::array::from_fn(|i| d[i] - h * z[i]);
            [-h * dot3(cross3(v, dp), z) / dot3(v, v)]
        }, num!(iterate.integral.spline_spline_turn) * curve.extent().0);
        (s, err)
    }

    /// the integral of (p - p0) x dp along a spline edge walked forward, with its error
    pub(crate) fn spline_cross(&self, e: EdgeId, p0: Vec3) -> (Vec3, f64) {
        let Edge::Spline { curve, range, .. } = &self.edges[e.0 as usize] else { return ([f64::NAN; 3], f64::INFINITY) };
        let (far, long) = curve.extent();
        curve.integral(range[0], range[1], &|p, dp| cross3(sub3(p, p0), dp), num!(iterate.integral.spline_spline_turn) * far * long)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // a quarter circle as a rational quadratic piece, and a full turn of four
    fn circle(pieces: usize) -> SplineCurve {
        let h = std::f64::consts::FRAC_PI_4;
        let points = (0..=2 * pieces).map(|k| {
            let (a, r) = (h * k as f64, if k % 2 == 1 { 1.0 / h.cos() } else { 1.0 });
            [r * a.cos(), r * a.sin(), 2.0]
        });
        let mut mults = vec![2; pieces + 1];
        (mults[0], mults[pieces]) = (3, 3);
        SplineCurve {
            degree: 2,
            points: points.collect(),
            weights: Some((0..=2 * pieces).map(|k| if k % 2 == 1 { h.cos() } else { 1.0 }).collect()),
            knots: (0..=pieces).map(|k| k as f64).collect(),
            mults,
            closed: pieces == 4,
        }
    }

    #[test]
    fn the_fast_curve_is_the_first_one_to_the_last_bit() {
        let mut k = 7u64;
        let mut draw = move || {
            k = k.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            (k >> 11) as f64 / (1u64 << 53) as f64
        };
        for round in 0..600 {
            let p = 1 + round % 9;
            let pieces = 1 + (draw() * 6.0) as usize;
            let mut t = draw() - 0.5;
            let (mut knots, mut mults) = (vec![t], vec![p + 1]);
            for i in 0..pieces {
                t += if draw() < 0.2 { 1e-6 } else { draw() + 0.01 };
                knots.push(t);
                mults.push(if i + 1 == pieces { p + 1 } else { 1 + (draw() * p as f64) as usize });
            }
            let n = mults.iter().sum::<usize>() - p - 1;
            let points = (0..n).map(|_| std::array::from_fn(|_| (90.0 * draw() - 40.0) * if draw() < 0.1 { 0.0 } else { 1.0 })).collect();
            let weights = (round % 2 == 0).then(|| (0..n).map(|_| 0.2 + draw()).collect());
            let c = SplineCurve { degree: p, points, weights, knots, mults, closed: false };
            assert_eq!(c.fault(), None);
            let (u, (a, b)) = (c.flat_knots(), c.domain());
            for _ in 0..60 {
                let t = match (draw() * 6.0) as usize {
                    0 => a,
                    1 => b,
                    2 => c.knots[(draw() * c.knots.len() as f64) as usize],
                    3 => a + (b - a) * (3.0 * draw() - 1.0),
                    _ => a + (b - a) * draw(),
                };
                let bits = |(x, y): (Vec3, Vec3)| (x.map(f64::to_bits), y.map(f64::to_bits));
                assert_eq!(bits(c.eval(&u, t)), bits(c.quick(&u, t)), "degree {p} at {t}");
            }
        }
    }

    #[test]
    fn a_rational_circle_has_its_radius_slope_and_area() {
        let c = circle(4);
        assert_eq!(c.fault(), None);
        for k in 0..=100 {
            let t = 0.04 * k as f64;
            let (p, d) = c.with_slope(t);
            assert!((p[0].hypot(p[1]) - 1.0).abs() < 1e-14);
            assert!((p[0] * d[0] + p[1] * d[1]).abs() < 1e-13);
            if k % 25 != 0 {
                let (a, b) = (c.point(t - 1e-6), c.point(t + 1e-6));
                assert!((0..3).all(|i| ((b[i] - a[i]) / 2e-6 - d[i]).abs() < 1e-8));
            }
        }
        let (v, err) = c.integral(0.0, 4.0, &|p, dp| cross3(p, dp), 0.0);
        assert!((v[2] / 2.0 - std::f64::consts::PI).abs() < 1e-13 && err < 1e-12);
        // against the curve: the other sign
        let (w, _) = c.integral(4.0, 0.0, &|p, dp| cross3(p, dp), 0.0);
        assert_eq!(w[2], -v[2]);
        let (t, d) = c.nearest([0.0, 3.0, 2.0]);
        assert!((t - 1.0).abs() < 1e-6 && (d - 2.0).abs() < 1e-12);
    }

    #[test]
    fn high_degrees_and_uneven_knots_keep_a_straight_line_straight() {
        // control points at the knot averages give x(t) = t for every degree and knots
        for degree in 1..=9usize {
            let knots = vec![0.0, 0.5, 2.0, 2.25, 7.0];
            let mut mults = vec![1; 5];
            mults[2] = degree.min(2);
            (mults[0], mults[4]) = (degree + 1, degree + 1);
            let flat: Vec<f64> = knots.iter().zip(&mults).flat_map(|(k, &m)| std::iter::repeat(*k).take(m)).collect();
            let n = flat.len() - degree - 1;
            let points = (0..n).map(|i| [flat[i + 1..=i + degree].iter().sum::<f64>() / degree as f64, 0.0, 0.0]).collect();
            let c = SplineCurve { degree, points, weights: None, knots, mults, closed: false };
            assert_eq!(c.fault(), None);
            for k in 0..=70 {
                let t = 0.1 * k as f64;
                let (p, d) = c.with_slope(t);
                assert!((p[0] - t).abs() < 1e-13 && (d[0] - 1.0).abs() < 1e-12, "degree {} t {}: {:?} {:?}", degree, t, p, d);
            }
        }
    }
}
