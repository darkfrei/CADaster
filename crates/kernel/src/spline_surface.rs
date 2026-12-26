// B-spline surfaces (plain and rational), stage 7 of the STEP reader. The surface is kept exactly as
// the file writes it. Points and derivatives follow from the textbook basis recursion (Cox - de Boor);
// the foot of a point (the parameters of the nearest surface point) from Newton steps on the condition
// that the difference is square to both tangents.

use crate::geom::{cross3, dot3, sub3};
use crate::model::Vec3;
use std::cell::Cell;

/// a B-spline surface: `points[i * nv + j]` is the control point i along u, j along v; knots and
/// multiplicities as in `SplineCurve`, one set each way; `weights` (all > 0, in the order of the
/// points) make it rational. Its normal is dS/du x dS/dv.
#[derive(Clone, Debug, PartialEq)]
pub struct SplineSurface {
    pub degree: [usize; 2],
    /// number of control points along v
    pub nv: usize,
    pub points: Vec<Vec3>,
    pub weights: Option<Vec<f64>>,
    pub knots: [Vec<f64>; 2],
    pub mults: [Vec<usize>; 2],
    /// the file's closed flags (kept for writing back)
    pub closed: [bool; 2],
}

impl SplineSurface {
    /// why the numbers do not make a surface, if they do not
    pub fn fault(&self) -> Option<&'static str> {
        if self.nv == 0 || self.points.is_empty() || self.points.len() % self.nv != 0 {
            return Some("has rows of control points of different lengths");
        }
        let n = [self.points.len() / self.nv, self.nv];
        for k in 0..2 {
            // one way is a curve: the same rules hold
            let c = crate::spline::SplineCurve {
                degree: self.degree[k],
                points: vec![[0.0; 3]; n[k]],
                weights: None,
                knots: self.knots[k].clone(),
                mults: self.mults[k].clone(),
                closed: false,
            };
            if let Some(t) = c.fault() {
                return Some(t);
            }
        }
        if self.degree.iter().any(|d| *d > MAX) {
            return Some("has a degree over 12");
        }
        if let Some(w) = &self.weights {
            if w.len() != self.points.len() || w.iter().any(|x| !(*x > 0.0 && x.is_finite())) {
                return Some("has weights that are not all positive");
            }
        }
        if self.points.iter().flatten().any(|x| !x.is_finite()) {
            return Some("has a control point that is not a number");
        }
        if self.points.iter().all(|p| *p == self.points[0]) {
            return Some("has all its control points at one place");
        }
        None
    }

    /// the surface with every control point moved by `f` (a rigid motion or a mirror)
    pub(crate) fn mapped(&self, f: &dyn Fn(Vec3) -> Vec3) -> SplineSurface {
        SplineSurface { points: self.points.iter().map(|p| f(*p)).collect(), ..self.clone() }
    }

    /// the point at (u, v)
    pub fn point(&self, u: f64, v: f64) -> Vec3 {
        Patch::new(self).spot([u, v])
    }

    /// the parameters of the surface point nearest to `p` and its distance
    pub fn nearest(&self, p: Vec3) -> ([f64; 2], f64) {
        Patch::new(self).nearest(p)
    }
}

const MAX: usize = 12;

/// point and derivatives at one place
#[derive(Clone, Copy, Debug)]
pub(crate) struct Jet {
    pub p: Vec3,
    pub u: Vec3,
    pub v: Vec3,
    pub uu: Vec3,
    pub uv: Vec3,
    pub vv: Vec3,
}

impl Jet {
    /// dS/du x dS/dv
    pub fn cross(&self) -> Vec3 {
        cross3(self.u, self.v)
    }
}

/// a surface ready for many evaluations
pub(crate) struct Patch<'a> {
    pub s: &'a SplineSurface,
    flat: [Vec<f64>; 2],
    n: [usize; 2],
    /// the parameter range: [low, high] of u and of v
    pub lo: [f64; 2],
    pub hi: [f64; 2],
    /// a typical length of dS/du and dS/dv times the range: the size of the patch each way
    pub size: [f64; 2],
    // starting places for `nearest`: parameters and points, `step` of them to one side
    grid: Vec<([f64; 2], Vec3)>,
    // the pieces between knots that were asked for last: the next question is mostly in the same ones
    last: [Cell<usize>; 2],
}

// values, first and second derivatives of the degree + 1 basis functions at t, and the index of the
// first one
fn basis(flat: &[f64], p: usize, n: usize, t: f64) -> (usize, [[f64; MAX + 1]; 3]) {
    let t = if t.is_finite() { t } else { flat[p] };
    let mut k = (flat[p..=n].partition_point(|x| *x <= t) + p).saturating_sub(1).clamp(p, n - 1);
    while k > p && flat[k] == flat[k + 1] {
        k -= 1;
    }
    // rows of degree p, p - 1, p - 2
    let mut rows = [[0.0; MAX + 1]; 3];
    let mut b = [0.0; MAX + 1];
    b[0] = 1.0;
    if p < 3 {
        rows[p] = b;
    }
    for d in 1..=p {
        let mut saved = 0.0;
        for r in 0..d {
            let (hi, lo) = (flat[k + r + 1], flat[k + 1 + r - d]);
            let q = b[r] / (hi - lo);
            b[r] = saved + (hi - t) * q;
            saved = (t - lo) * q;
        }
        b[d] = saved;
        if p - d < 3 {
            rows[p - d] = b;
        }
    }
    // the derivative of the functions of degree d from those of degree d - 1:
    // N'_(i,d) = d (N_(i,d-1) / (u_(i+d) - u_i) - N_(i+1,d-1) / (u_(i+d+1) - u_(i+1)))
    let lift = |low: &[f64; MAX + 1], d: usize| -> [f64; MAX + 1] {
        let mut out = [0.0; MAX + 1];
        for (r, o) in out.iter_mut().enumerate().take(d + 1) {
            let i = k - d + r;
            let left = if r > 0 { low[r - 1] / (flat[i + d] - flat[i]) } else { 0.0 };
            let right = if r < d { low[r] / (flat[i + d + 1] - flat[i + 1]) } else { 0.0 };
            *o = d as f64 * (left - right);
        }
        out
    };
    let one = lift(&rows[1], p);
    let two = if p >= 2 { lift(&lift(&rows[2], p - 1), p) } else { [0.0; MAX + 1] };
    (k - p, [rows[0], one, two])
}

/// the degree up to which `basis_of` is made
const QUICK: usize = 5;

/// `basis` for the degree N - 1, N known to the compiler, up to the derivative ORDER: the same steps in the same order, so the same
/// numbers to the last bit; but what `basis` divides several times is divided once. (The quotients of the last step are those that the
/// first derivative is made of, those of the step before the ones of the second.) `last`: the piece the last question was in
#[inline]
fn basis_of<const N: usize, const ORDER: usize>(flat: &[f64], n: usize, t: f64, last: &Cell<usize>, out: &mut [[f64; QUICK + 1]; 3]) -> usize {
    let p = N - 1;
    let t = if t.is_finite() { t } else { flat[p] };
    let mut k = last.get();
    if !(k >= p && k < n && flat[k] <= t && t < flat[k + 1]) {
        k = (flat[p..=n].partition_point(|x| *x <= t) + p).saturating_sub(1).clamp(p, n - 1);
        while k > p && flat[k] == flat[k + 1] {
            k -= 1;
        }
        last.set(k);
    }
    // the knots round this piece: w[i] = flat[k + 1 - p + i]
    let w = &flat[k + 1 - p..k + 1 + p];
    let mut b = [0.0; N];
    b[0] = 1.0;
    let (mut q, mut before) = ([0.0; N], [0.0; N]);
    for d in 1..=p {
        before = q;
        let mut saved = 0.0;
        for r in 0..d {
            let (hi, lo) = (w[r + p], w[r + p - d]);
            q[r] = b[r] / (hi - lo);
            b[r] = saved + (hi - t) * q[r];
            saved = (t - lo) * q[r];
        }
        b[d] = saved;
    }
    out[0][..N].copy_from_slice(&b);
    if ORDER > 0 {
        for r in 0..N {
            let (left, right) = (if r > 0 { q[r - 1] } else { 0.0 }, if r < p { q[r] } else { 0.0 });
            out[1][r] = p as f64 * (left - right);
        }
    }
    if ORDER > 1 {
        if p < 2 {
            out[2] = [0.0; QUICK + 1];
        } else {
            let mut c = [0.0; N];
            for r in 0..p {
                let (left, right) = (if r > 0 { before[r - 1] } else { 0.0 }, if r + 1 < p { before[r] } else { 0.0 });
                c[r] = (p - 1) as f64 * (left - right) / (w[r + p] - w[r]);
            }
            for r in 0..N {
                let (left, right) = (if r > 0 { c[r - 1] } else { 0.0 }, if r < p { c[r] } else { 0.0 });
                out[2][r] = p as f64 * (left - right);
            }
        }
    }
    k - p
}

/// a surface with parameter `o` at one place: control points (homogeneous) of S and its derivative by `o`
/// along the other parameter
pub(crate) struct Line<'a> {
    patch: &'a Patch<'a>,
    o: usize,
    c: Vec<[[f64; 4]; 2]>,
}

impl Line<'_> {
    /// `at`, faster: the same numbers to the last bit
    pub fn quick(&self, t: f64) -> [Vec3; 3] {
        let (p, k) = (self.patch, 1 - self.o);
        let mut b = [[0.0; QUICK + 1]; 3];
        let Some(first) = p.bases::<1>(k, t, &mut b) else { return self.at(t) };
        let mut a = [[0.0; 4]; 3];
        for (j, c) in self.c[first..=first + p.s.degree[k]].iter().enumerate() {
            for x in 0..4 {
                a[0][x] += b[0][j] * c[0][x];
                a[1][x] += b[0][j] * c[1][x];
                a[2][x] += b[1][j] * c[0][x];
            }
        }
        let [s, d1, d2]: [Vec3; 3] = if p.s.weights.is_some() {
            let w = a[0][3];
            let s: Vec3 = std::array::from_fn(|x| a[0][x] / w);
            let d = |k: usize| std::array::from_fn(|x| (a[k][x] - a[k][3] * s[x]) / w);
            [s, d(1), d(2)]
        } else {
            [0, 1, 2].map(|k| [a[k][0], a[k][1], a[k][2]])
        };
        if self.o == 0 {
            [s, d1, d2]
        } else {
            [s, d2, d1]
        }
    }

    /// S, dS/du, dS/dv where the other parameter is t
    pub fn at(&self, t: f64) -> [Vec3; 3] {
        let (p, k) = (self.patch, 1 - self.o);
        let (first, b) = basis(&p.flat[k], p.s.degree[k], p.n[k], t.clamp(p.lo[k], p.hi[k]));
        // S, its derivative by `o`, that along the line; homogeneous
        let mut a = [[0.0; 4]; 3];
        for j in 0..=p.s.degree[k] {
            let c = &self.c[first + j];
            for x in 0..4 {
                a[0][x] += b[0][j] * c[0][x];
                a[1][x] += b[0][j] * c[1][x];
                a[2][x] += b[1][j] * c[0][x];
            }
        }
        let w = if p.s.weights.is_some() { a[0][3] } else { 1.0 };
        let s: Vec3 = std::array::from_fn(|x| a[0][x] / w);
        let d = |k: usize| -> Vec3 {
            if p.s.weights.is_some() {
                std::array::from_fn(|x| (a[k][x] - a[k][3] * s[x]) / w)
            } else {
                [a[k][0], a[k][1], a[k][2]]
            }
        };
        if self.o == 0 {
            [s, d(1), d(2)]
        } else {
            [s, d(2), d(1)]
        }
    }
}

fn len(v: Vec3) -> f64 {
    dot3(v, v).sqrt()
}

impl<'a> Patch<'a> {
    pub fn new(s: &'a SplineSurface) -> Patch<'a> {
        let n = [s.points.len() / s.nv, s.nv];
        let flat = [0, 1].map(|k| s.knots[k].iter().zip(&s.mults[k]).flat_map(|(x, &m)| std::iter::repeat(*x).take(m)).collect::<Vec<f64>>());
        let lo = [0, 1].map(|k| flat[k][s.degree[k]]);
        let hi = [0, 1].map(|k| flat[k][n[k]]);
        let mut out = Patch { s, flat, n, lo, hi, size: [0.0; 2], grid: Vec::new(), last: Default::default() };
        let mut sum = [0.0; 2];
        for i in 0..5 {
            for j in 0..5 {
                let q = out.jet([0, 1].map(|k| lo[k] + (hi[k] - lo[k]) * ([i, j][k] as f64 + 0.5) / 5.0));
                sum[0] += len(q.u) / 25.0 * (hi[0] - lo[0]);
                sum[1] += len(q.v) / 25.0 * (hi[1] - lo[1]);
            }
        }
        out.size = sum;
        out
    }

    /// point and derivatives at (u, v), brought into the range
    pub fn at(&self, q: [f64; 2]) -> Jet {
        let (pu, pv) = (self.s.degree[0], self.s.degree[1]);
        let (iu, bu) = basis(&self.flat[0], pu, self.n[0], q[0].clamp(self.lo[0], self.hi[0]));
        let (iv, bv) = basis(&self.flat[1], pv, self.n[1], q[1].clamp(self.lo[1], self.hi[1]));
        // homogeneous sums: S, Su, Sv, Suu, Suv, Svv
        let mut a = [[0.0; 4]; 6];
        for i in 0..=pu {
            // along v first
            let mut row = [[0.0; 4]; 3];
            for j in 0..=pv {
                let k = (iu + i) * self.s.nv + iv + j;
                let (p, w) = (self.s.points[k], self.s.weights.as_ref().map_or(1.0, |w| w[k]));
                for d in 0..3 {
                    let c = bv[d][j] * w;
                    row[d][0] += c * p[0];
                    row[d][1] += c * p[1];
                    row[d][2] += c * p[2];
                    row[d][3] += c;
                }
            }
            for c in 0..4 {
                a[0][c] += bu[0][i] * row[0][c];
                a[1][c] += bu[1][i] * row[0][c];
                a[2][c] += bu[0][i] * row[1][c];
                a[3][c] += bu[2][i] * row[0][c];
                a[4][c] += bu[1][i] * row[1][c];
                a[5][c] += bu[0][i] * row[2][c];
            }
        }
        let x = |k: usize| -> Vec3 { [a[k][0], a[k][1], a[k][2]] };
        if self.s.weights.is_none() {
            return Jet { p: x(0), u: x(1), v: x(2), uu: x(3), uv: x(4), vv: x(5) };
        }
        // S = A / w and the product rule
        let w = a[0][3];
        let p: Vec3 = std::array::from_fn(|c| a[0][c] / w);
        let u: Vec3 = std::array::from_fn(|c| (a[1][c] - a[1][3] * p[c]) / w);
        let v: Vec3 = std::array::from_fn(|c| (a[2][c] - a[2][3] * p[c]) / w);
        Jet {
            p,
            u,
            v,
            uu: std::array::from_fn(|c| (a[3][c] - 2.0 * a[1][3] * u[c] - a[3][3] * p[c]) / w),
            uv: std::array::from_fn(|c| (a[4][c] - a[1][3] * v[c] - a[2][3] * u[c] - a[4][3] * p[c]) / w),
            vv: std::array::from_fn(|c| (a[5][c] - 2.0 * a[2][3] * v[c] - a[5][3] * p[c]) / w),
        }
    }

    /// `at`, faster: the same numbers to the last bit
    pub fn jet(&self, q: [f64; 2]) -> Jet {
        self.sums::<2>(q)
    }

    /// the point of `at` alone
    pub fn spot(&self, q: [f64; 2]) -> Vec3 {
        self.sums::<0>(q).p
    }

    /// the basis functions of both parameters up to the derivative ORDER, and the places of the first ones; None: a degree that `basis_of` is
    /// not made for
    #[inline]
    fn bases<const ORDER: usize>(&self, k: usize, t: f64, out: &mut [[f64; QUICK + 1]; 3]) -> Option<usize> {
        let (flat, n, t, last) = (&self.flat[k][..], self.n[k], t.clamp(self.lo[k], self.hi[k]), &self.last[k]);
        Some(match self.s.degree[k] {
            1 => basis_of::<2, ORDER>(flat, n, t, last, out),
            2 => basis_of::<3, ORDER>(flat, n, t, last, out),
            3 => basis_of::<4, ORDER>(flat, n, t, last, out),
            4 => basis_of::<5, ORDER>(flat, n, t, last, out),
            5 => basis_of::<6, ORDER>(flat, n, t, last, out),
            _ => return None,
        })
    }

    // the sums of `at` up to the derivatives ORDER (what is left out stands at 0)
    fn sums<const ORDER: usize>(&self, q: [f64; 2]) -> Jet {
        let (mut bu, mut bv) = ([[0.0; QUICK + 1]; 3], [[0.0; QUICK + 1]; 3]);
        let (Some(iu), Some(iv)) = (self.bases::<ORDER>(0, q[0], &mut bu), self.bases::<ORDER>(1, q[1], &mut bv)) else { return self.at(q) };
        match self.s.degree[1] {
            1 => self.sums_of::<2, ORDER>(iu, iv, &bu, &bv),
            2 => self.sums_of::<3, ORDER>(iu, iv, &bu, &bv),
            3 => self.sums_of::<4, ORDER>(iu, iv, &bu, &bv),
            4 => self.sums_of::<5, ORDER>(iu, iv, &bu, &bv),
            _ => self.sums_of::<6, ORDER>(iu, iv, &bu, &bv),
        }
    }

    // N: the functions of v
    #[inline]
    fn sums_of<const N: usize, const ORDER: usize>(&self, iu: usize, iv: usize, bu: &[[f64; QUICK + 1]; 3], bv: &[[f64; QUICK + 1]; 3]) -> Jet {
        // S; Su, Sv; Suu, Suv, Svv
        let mut a = [[0.0; 4]; 6];
        for i in 0..=self.s.degree[0] {
            let first = (iu + i) * self.s.nv + iv;
            let line: &[Vec3] = &self.s.points[first..first + N];
            let mut row = [[0.0; 4]; 3];
            match &self.s.weights {
                None => {
                    for d in 0..=ORDER {
                        for j in 0..N {
                            for x in 0..3 {
                                row[d][x] += bv[d][j] * line[j][x];
                            }
                        }
                    }
                }
                Some(w) => {
                    let w = &w[first..first + N];
                    for d in 0..=ORDER {
                        for j in 0..N {
                            let c = bv[d][j] * w[j];
                            for x in 0..3 {
                                row[d][x] += c * line[j][x];
                            }
                            row[d][3] += c;
                        }
                    }
                }
            }
            for c in 0..4 {
                a[0][c] += bu[0][i] * row[0][c];
                if ORDER > 0 {
                    a[1][c] += bu[1][i] * row[0][c];
                    a[2][c] += bu[0][i] * row[1][c];
                }
                if ORDER > 1 {
                    a[3][c] += bu[2][i] * row[0][c];
                    a[4][c] += bu[1][i] * row[1][c];
                    a[5][c] += bu[0][i] * row[2][c];
                }
            }
        }
        let x = |k: usize| -> Vec3 { [a[k][0], a[k][1], a[k][2]] };
        if self.s.weights.is_none() {
            return Jet { p: x(0), u: x(1), v: x(2), uu: x(3), uv: x(4), vv: x(5) };
        }
        let w = a[0][3];
        let p: Vec3 = std::array::from_fn(|c| a[0][c] / w);
        if ORDER == 0 {
            return Jet { p, u: x(1), v: x(1), uu: x(1), uv: x(1), vv: x(1) };
        }
        let u: Vec3 = std::array::from_fn(|c| (a[1][c] - a[1][3] * p[c]) / w);
        let v: Vec3 = std::array::from_fn(|c| (a[2][c] - a[2][3] * p[c]) / w);
        if ORDER == 1 {
            return Jet { p, u, v, uu: x(3), uv: x(3), vv: x(3) };
        }
        Jet {
            p,
            u,
            v,
            uu: std::array::from_fn(|c| (a[3][c] - 2.0 * a[1][3] * u[c] - a[3][3] * p[c]) / w),
            uv: std::array::from_fn(|c| (a[4][c] - a[1][3] * v[c] - a[2][3] * u[c] - a[4][3] * p[c]) / w),
            vv: std::array::from_fn(|c| (a[5][c] - 2.0 * a[2][3] * v[c] - a[5][3] * p[c]) / w),
        }
    }

    /// the point and the first derivatives of `at` (the second ones are 0)
    pub fn first(&self, q: [f64; 2]) -> Jet {
        self.sums::<1>(q)
    }

    /// the curve on which parameter `o` stands at x, for many places along it
    pub fn line(&self, o: usize, x: f64) -> Line<'_> {
        let p = self.s.degree[o];
        let (at, b) = basis(&self.flat[o], p, self.n[o], x.clamp(self.lo[o], self.hi[o]));
        // from one point to the next along `o`, and along the line
        let (step, next) = if o == 0 { (self.s.nv, 1) } else { (1, self.s.nv) };
        let mut c = vec![[[0.0; 4]; 2]; self.n[1 - o]];
        for i in 0..=p {
            for (j, c) in c.iter_mut().enumerate() {
                let k = (at + i) * step + j * next;
                let (p, w) = (self.s.points[k], self.s.weights.as_ref().map_or(1.0, |w| w[k]));
                for d in 0..2 {
                    let b = b[d][i] * w;
                    for x in 0..3 {
                        c[d][x] += b * p[x];
                    }
                    c[d][3] += b;
                }
            }
        }
        Line { patch: self, o, c }
    }

    /// the parameters where polynomial pieces join, between a and b (both included), along k
    pub fn cuts(&self, k: usize, a: f64, b: f64) -> Vec<f64> {
        let mut out = vec![a];
        out.extend(self.s.knots[k].iter().copied().filter(|x| *x > a.min(b) && *x < a.max(b)));
        if a > b {
            out[1..].reverse();
        }
        out.push(b);
        out
    }

    /// parameters for a dense look: every piece between two knots in `n` steps
    pub fn lines(&self, k: usize, n: usize) -> Vec<f64> {
        let mut out = vec![self.lo[k]];
        for w in self.cuts(k, self.lo[k], self.hi[k]).windows(2) {
            out.extend((1..=n).map(|i| w[0] + (w[1] - w[0]) * i as f64 / n as f64));
        }
        out
    }

    /// Newton steps from `q` to the foot of `p` inside the range: the parameters, the surface there and
    /// the distance. `fix`: this parameter stays as it is
    pub fn foot(&self, p: Vec3, q: [f64; 2], fix: Option<usize>) -> ([f64; 2], Jet, f64) {
        let mut q = [0, 1].map(|k| q[k].clamp(self.lo[k], self.hi[k]));
        let mut j = self.jet(q);
        let mut best = dot3(sub3(j.p, p), sub3(j.p, p));
        for _ in 0..int!(steps.newton.spline_foot) {
            let r = sub3(j.p, p);
            let g = [dot3(r, j.u), dot3(r, j.v)];
            // a side of the range the point lies beyond: stay on it
            let held = [0, 1].map(|k| fix == Some(k) || (q[k] <= self.lo[k] && g[k] > 0.0) || (q[k] >= self.hi[k] && g[k] < 0.0));
            let (uu, vv) = (dot3(j.u, j.u), dot3(j.v, j.v));
            let (mut a, mut b, mut c) = (uu + dot3(r, j.uu), dot3(j.u, j.v) + dot3(r, j.uv), vv + dot3(r, j.vv));
            // far from the surface the full matrix may point the wrong way
            if !(a > 0.0 && c > 0.0 && a * c > b * b) {
                (a, b, c) = (uu, dot3(j.u, j.v), vv);
            }
            // where a tangent vanishes (a side drawn together) that parameter stands still
            let least = num!(relative.degenerate.spline_foot) * ((self.size[0] / (self.hi[0] - self.lo[0])).powi(2) + (self.size[1] / (self.hi[1] - self.lo[1])).powi(2)) + num!(guard.division.mesh);
            let step = match (held[0] || a <= least, held[1] || c <= least) {
                (true, true) => [0.0, 0.0],
                (true, false) => [0.0, -g[1] / c],
                (false, true) => [-g[0] / a, 0.0],
                (false, false) => {
                    let det = a * c - b * b;
                    if det > num!(relative.degenerate.boolean) * a * c {
                        [(b * g[1] - c * g[0]) / det, (b * g[0] - a * g[1]) / det]
                    } else {
                        [-g[0] / a / 2.0, -g[1] / c / 2.0]
                    }
                }
            };
            if !(step[0].is_finite() && step[1].is_finite()) {
                return (q, j, best.sqrt());
            }
            // shorter steps until the distance does not grow
            let mut k = 1.0;
            let done;
            loop {
                let t = [0, 1].map(|i| (q[i] + k * step[i]).clamp(self.lo[i], self.hi[i]));
                let moved = [0, 1].map(|i| (t[i] - q[i]).abs() / (self.hi[i] - self.lo[i]));
                if moved[0].max(moved[1]) < num!(iterate.param_still.boolean) {
                    done = true;
                    break;
                }
                let n = self.jet(t);
                let d = dot3(sub3(n.p, p), sub3(n.p, p));
                if d <= best {
                    let small = moved[0] * self.size[0] + moved[1] * self.size[1] < num!(iterate.residual.fillet) * (self.size[0] + self.size[1]);
                    q = t;
                    j = n;
                    done = small || (best - d <= num!(square.zero.folded) && moved[0].max(moved[1]) < num!(iterate.param_still.spline));
                    best = d;
                    break;
                }
                // at the level of rounding: the steps have settled
                if moved[0].max(moved[1]) < num!(iterate.param_still.spline) || d - best <= num!(relative.result_check.spline_foot) * best {
                    done = true;
                    break;
                }
                k /= 2.0;
                if k < num!(guard.division.spline) {
                    done = true;
                    break;
                }
            }
            if done {
                return (q, j, best.sqrt());
            }
        }
        (q, j, best.sqrt())
    }

    /// the place of p in the plane that touches the surface at its foot q, in the measure of the parameters:
    /// q itself inside the range, a little outside for a point beyond an end
    pub fn beside(&self, p: Vec3, q: [f64; 2]) -> [f64; 2] {
        if (0..2).all(|k| q[k] > self.lo[k] && q[k] < self.hi[k]) {
            return q;
        }
        let j = self.first(q);
        let d = sub3(p, j.p);
        let (a, b, c) = (dot3(j.u, j.u), dot3(j.u, j.v), dot3(j.v, j.v));
        let part = [0, 1].map(|k| (self.size[k] / (self.hi[k] - self.lo[k])).powi(2));
        let det = a * c - b * b;
        // beside a point drawn together there is no such plane
        if a < num!(relative.degenerate.spline) * part[0] || c < num!(relative.degenerate.spline) * part[1] || det < num!(relative.degenerate.spline) * a * c {
            return q;
        }
        let (x, y) = (dot3(j.u, d), dot3(j.v, d));
        let s = [(c * x - b * y) / det, (a * y - b * x) / det];
        // (only a little: the plane is not the surface)
        [0, 1].map(|k| {
            let most = num!(march.step.spline_beside) * (self.hi[k] - self.lo[k]);
            q[k] + s[k].clamp(-most, most)
        })
    }

    /// how the foot (q, j) of a point p moves when p moves by dp: the change of the parameters. `fix` as in
    /// `foot`; a parameter held at its end or without a tangent stands still
    pub fn drift(&self, p: Vec3, dp: Vec3, q: [f64; 2], j: &Jet, fix: Option<usize>) -> [f64; 2] {
        let r = sub3(j.p, p);
        let g = [dot3(r, j.u), dot3(r, j.v)];
        let (a, b, c) = (dot3(j.u, j.u) + dot3(r, j.uu), dot3(j.u, j.v) + dot3(r, j.uv), dot3(j.v, j.v) + dot3(r, j.vv));
        let part = [0, 1].map(|k| self.size[k] / (self.hi[k] - self.lo[k]));
        let held = [0, 1].map(|k| {
            // at an end with the point clearly beyond it
            let beyond = num!(length.margin.spline_drift) * part[k] * self.size[k].max(num!(length.margin.spline_drift_2));
            fix == Some(k) || (q[k] <= self.lo[k] && g[k] > beyond) || (q[k] >= self.hi[k] && g[k] < -beyond)
        });
        let (x, y) = (dot3(j.u, dp), dot3(j.v, dp));
        let least = [num!(square.zero.spline) * part[0] * part[0], num!(square.zero.spline) * part[1] * part[1]];
        match (held[0] || a <= least[0], held[1] || c <= least[1]) {
            (true, true) => [0.0, 0.0],
            (true, false) => [0.0, y / c],
            (false, true) => [x / a, 0.0],
            (false, false) => {
                let det = a * c - b * b;
                if det > num!(relative.degenerate.boolean) * a * c {
                    [(c * x - b * y) / det, (a * y - b * x) / det]
                } else {
                    [0.0, 0.0]
                }
            }
        }
    }

    // starting places over the whole patch
    fn seed(&mut self) {
        if self.grid.is_empty() {
            let per = [0, 1].map(|k| if self.s.knots[k].len() > int!(samples.along.spline_seed) { 2 } else { (self.s.degree[k] + 1).max(3) });
            let (us, vs) = (self.lines(0, per[0]), self.lines(1, per[1]));
            self.grid = us.iter().flat_map(|u| vs.iter().map(|v| [*u, *v])).map(|q| (q, self.spot(q))).collect();
        }
    }

    /// a patch that will be asked for `feet`
    pub fn seeded(s: &'a SplineSurface) -> Patch<'a> {
        let mut p = Patch::new(s);
        p.seed();
        p
    }

    /// every place of the surface within `tol` of `p` (nearest first; two on a seam), or, when there is
    /// none, the nearest place found (the first version of `feet_soon`, which the tests compare it with)
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn feet(&self, p: Vec3, tol: f64) -> Vec<([f64; 2], f64)> {
        let mut near: Vec<(f64, [f64; 2])> = self.grid.iter().map(|(q, s)| (dot3(sub3(*s, p), sub3(*s, p)), *q)).collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut out: Vec<([f64; 2], f64)> = Vec::new();
        let apart = |a: [f64; 2], b: [f64; 2]| (0..2).any(|k| (a[k] - b[k]).abs() > num!(param.inside.spline_feet) * (self.hi[k] - self.lo[k]));
        // neighbours on the grid lead to one foot: only starts away from the feet found are tried
        let mut tried: Vec<[f64; 2]> = Vec::new();
        for (_, q) in near.into_iter().take(int!(samples.along.spline_feet_2)) {
            if tried.len() >= int!(samples.along.spline_feet) || tried.iter().any(|t| (0..2).all(|k| (t[k] - q[k]).abs() < num!(param.inside.spline_feet_2) * (self.hi[k] - self.lo[k]))) {
                continue;
            }
            tried.push(q);
            let (f, _, d) = self.foot(p, q, None);
            if out.iter().all(|o| apart(o.0, f)) {
                out.push((f, d));
            }
        }
        // none within reach: the nearest places of all, however close together
        if out.iter().all(|x| x.1 > tol) {
            let mut near: Vec<(f64, [f64; 2])> = self.grid.iter().map(|(q, s)| (dot3(sub3(*s, p), sub3(*s, p)), *q)).collect();
            near.sort_by(|a, b| a.0.total_cmp(&b.0));
            for (_, q) in near.into_iter().take(int!(samples.along.spline_seed)) {
                let (f, _, d) = self.foot(p, q, None);
                out.push((f, d));
                if d <= tol {
                    break;
                }
            }
        }
        out.sort_by(|a, b| a.1.total_cmp(&b.1));
        if out.first().is_some_and(|x| x.1 <= tol) {
            out.retain(|x| x.1 <= tol);
        } else {
            out.truncate(1);
        }
        out
    }

    /// `feet`, faster: the same places to the last bit. Of the grid, which may hold ten thousand places, only the 400 nearest ones that
    /// `feet` looks at are put in order (equal distances in the order of the grid, as there)
    pub fn feet_soon(&self, p: Vec3, tol: f64) -> Vec<([f64; 2], f64)> {
        let mut near: Vec<(f64, u32)> = self.grid.iter().zip(0..).map(|((_, s), i)| (dot3(sub3(*s, p), sub3(*s, p)), i)).collect();
        let by = |a: &(f64, u32), b: &(f64, u32)| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1));
        if near.len() > int!(limit.most.spline_feet_soon) {
            near.select_nth_unstable_by(int!(limit.most.spline_feet_soon, usize).saturating_sub(1), by);
            near.truncate(int!(limit.most.spline_feet_soon, usize));
        }
        near.sort_unstable_by(by);
        let start = |x: &(f64, u32)| self.grid[x.1 as usize].0;
        let mut out: Vec<([f64; 2], f64)> = Vec::new();
        let apart = |a: [f64; 2], b: [f64; 2]| (0..2).any(|k| (a[k] - b[k]).abs() > num!(param.inside.spline_feet) * (self.hi[k] - self.lo[k]));
        let mut tried: Vec<[f64; 2]> = Vec::new();
        for q in near.iter().map(start) {
            if tried.len() >= int!(steps.retries.spline_feet_soon) {
                break;
            }
            if tried.iter().any(|t| (0..2).all(|k| (t[k] - q[k]).abs() < num!(param.inside.spline_feet_2) * (self.hi[k] - self.lo[k]))) {
                continue;
            }
            tried.push(q);
            let (f, _, d) = self.foot(p, q, None);
            if out.iter().all(|o| apart(o.0, f)) {
                out.push((f, d));
            }
        }
        if out.iter().all(|x| x.1 > tol) {
            for q in near.iter().take(int!(samples.along.spline_seed)).map(start) {
                let (f, _, d) = self.foot(p, q, None);
                out.push((f, d));
                if d <= tol {
                    break;
                }
            }
        }
        out.sort_by(|a, b| a.1.total_cmp(&b.1));
        if out.first().is_some_and(|x| x.1 <= tol) {
            out.retain(|x| x.1 <= tol);
        } else {
            out.truncate(1);
        }
        out
    }

    pub fn nearest(&mut self, p: Vec3) -> ([f64; 2], f64) {
        self.seed();
        self.feet_soon(p, 0.0).first().copied().unwrap_or((self.lo, f64::INFINITY))
    }

    /// the unit normal dS/du x dS/dv at q; where it vanishes (a side drawn together) that of a place a
    /// little nearer to the middle
    pub fn normal(&self, q: [f64; 2]) -> Vec3 {
        let mut q = q;
        for k in [0.0, num!(param.difference_step.spline_normal), num!(param.difference_step.spline_normal_2), num!(param.difference_step.spline_normal_3)] {
            q = [0, 1].map(|i| q[i] + k * ((self.lo[i] + self.hi[i]) / 2.0 - q[i]));
            let n = self.first(q).cross();
            let l = len(n);
            if l > num!(guard.direction.boolean) * self.unit_area() {
                return [n[0] / l, n[1] / l, n[2] / l];
            }
        }
        [0.0, 0.0, 1.0]
    }

    /// about how long the surface is, the longer way
    pub fn size(&self) -> f64 {
        self.size[0].max(self.size[1])
    }

    /// a typical size of |dS/du x dS/dv|
    pub fn unit_area(&self) -> f64 {
        self.size[0] * self.size[1] / ((self.hi[0] - self.lo[0]) * (self.hi[1] - self.lo[1]))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // a quarter of a cylinder of radius 2 (rational, 2 x 1), 3 high
    fn quarter() -> SplineSurface {
        let c = std::f64::consts::FRAC_1_SQRT_2;
        let plan = [[2.0, 0.0], [2.0, 2.0], [0.0, 2.0]];
        SplineSurface {
            degree: [2, 1],
            nv: 2,
            points: plan.iter().flat_map(|p| [[p[0], p[1], 0.0], [p[0], p[1], 3.0]]).collect(),
            weights: Some(vec![1.0, 1.0, c, c, 1.0, 1.0]),
            knots: [vec![0.0, 1.0], vec![0.0, 1.0]],
            mults: [vec![3, 3], vec![2, 2]],
            closed: [false; 2],
        }
    }

    // a wavy plain surface with inner knots, 3 x 2
    pub(super) fn wavy() -> SplineSurface {
        let (nu, nv) = (7, 5);
        let points = (0..nu * nv).map(|k| {
            let (i, j) = ((k / nv) as f64, (k % nv) as f64);
            [i * 2.0, j * 3.0 + 0.2 * i, (i * 1.3).sin() + 0.5 * (j * 1.7).cos()]
        });
        SplineSurface {
            degree: [3, 2],
            nv,
            points: points.collect(),
            weights: None,
            knots: [vec![0.0, 1.0, 1.5, 4.0, 5.0], vec![-1.0, 0.0, 2.0, 3.0]],
            mults: [vec![4, 1, 1, 1, 4], vec![3, 1, 1, 3]],
            closed: [false; 2],
        }
    }

    // numbers from 0 to 1 in a fixed order
    fn draw(k: &mut u64) -> f64 {
        *k = k.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (*k >> 11) as f64 / (1u64 << 53) as f64
    }

    #[test]
    fn the_fast_sums_are_those_of_the_first_version_to_the_last_bit() {
        let mut k = 69;
        for round in 0..400 {
            let degree = [1 + round % 7, 1 + round / 7 % 7];
            // knots of any multiplicity, wide and narrow pieces
            let way = |k: &mut u64, p: usize| {
                let pieces = 1 + (draw(k) * 6.0) as usize;
                let mut t = draw(k) - 0.5;
                let (mut knots, mut mults) = (vec![t], vec![p + 1]);
                for i in 0..pieces {
                    t += if draw(k) < 0.2 { 1e-6 } else { draw(k) + 0.01 };
                    knots.push(t);
                    mults.push(if i + 1 == pieces { p + 1 } else { 1 + (draw(k) * p as f64) as usize });
                }
                let n = mults.iter().sum::<usize>() - p - 1;
                (knots, mults, n)
            };
            let ((ku, mu, nu), (kv, mv, nv)) = (way(&mut k, degree[0]), way(&mut k, degree[1]));
            let points = (0..nu * nv).map(|_| std::array::from_fn(|_| (100.0 * draw(&mut k) - 50.0) * if draw(&mut k) < 0.1 { 0.0 } else { 1.0 })).collect();
            let weights = (round % 3 == 0).then(|| (0..nu * nv).map(|_| 0.2 + draw(&mut k)).collect());
            let s = SplineSurface { degree, nv, points, weights, knots: [ku, kv], mults: [mu, mv], closed: [false; 2] };
            assert_eq!(s.fault(), None);
            let p = Patch::new(&s);
            for i in 0..60 {
                let q = [0, 1].map(|o| match (draw(&mut k) * 8.0) as usize {
                    0 => p.lo[o],
                    1 => p.hi[o],
                    2 => s.knots[o][(draw(&mut k) * s.knots[o].len() as f64) as usize],
                    3 => p.lo[o] + (p.hi[o] - p.lo[o]) * (3.0 * draw(&mut k) - 1.0),
                    _ => p.lo[o] + (p.hi[o] - p.lo[o]) * draw(&mut k),
                });
                let bits = |v: Vec3| v.map(f64::to_bits);
                let (a, b, c, d) = (p.at(q), p.jet(q), p.first(q), p.spot(q));
                for (x, y) in [(a.p, b.p), (a.u, b.u), (a.v, b.v), (a.uu, b.uu), (a.uv, b.uv), (a.vv, b.vv), (a.p, c.p), (a.u, c.u), (a.v, c.v), (a.p, d)] {
                    assert_eq!(bits(x), bits(y), "degree {degree:?} place {i} {q:?}: {x:?} {y:?}");
                }
                for o in 0..2 {
                    let l = p.line(o, q[o]);
                    assert_eq!(l.at(q[1 - o]).map(bits), l.quick(q[1 - o]).map(bits));
                }
            }
        }
    }

    #[test]
    fn a_rational_quarter_keeps_its_radius_and_its_derivatives() {
        for s in [quarter(), wavy(), SplineSurface { weights: Some((0..35).map(|k| 1.0 + 0.3 * (k as f64).sin()).collect()), ..wavy() }] {
            assert_eq!(s.fault(), None);
            let p = Patch::new(&s);
            for k in 0..60 {
                let q = [0, 1].map(|i| p.lo[i] + (p.hi[i] - p.lo[i]) * (0.01 + 0.98 * ((k * (7 + 6 * i)) % 60) as f64 / 60.0));
                let j = p.at(q);
                if s.degree == [2, 1] {
                    assert!((j.p[0].hypot(j.p[1]) - 2.0).abs() < 1e-14);
                }
                let h = 1e-5;
                let d = |a: [f64; 2], b: [f64; 2], f: &dyn Fn(&Jet) -> Vec3| -> Vec3 {
                    let (x, y) = (f(&p.at(b)), f(&p.at(a)));
                    std::array::from_fn(|i| (x[i] - y[i]) / (2.0 * h))
                };
                let (u0, u1, v0, v1) = ([q[0] - h, q[1]], [q[0] + h, q[1]], [q[0], q[1] - h], [q[0], q[1] + h]);
                // second derivatives jump at a knot of low multiplicity only in their slope
                for (a, b, tol) in [
                    (d(u0, u1, &|j| j.p), j.u, 1e-7),
                    (d(v0, v1, &|j| j.p), j.v, 1e-7),
                    (d(u0, u1, &|j| j.u), j.uu, 1e-4),
                    (d(v0, v1, &|j| j.u), j.uv, 1e-4),
                ] {
                    assert!((0..3).all(|i| (a[i] - b[i]).abs() < tol), "{:?} {:?} {:?}", q, a, b);
                }
            }
        }
    }

    #[test]
    fn the_foot_of_a_moved_point_is_where_it_came_from() {
        for s in [quarter(), wavy()] {
            let mut p = Patch::new(&s);
            for k in 0..200 {
                let q = [0, 1].map(|i| p.lo[i] + (p.hi[i] - p.lo[i]) * ((k * (37 + 24 * i) + 11 * i) % 201) as f64 / 200.0);
                let (j, n) = (p.at(q), p.normal(q));
                let x: Vec3 = std::array::from_fn(|i| j.p[i] + 0.03 * n[i]);
                let (f, d) = p.nearest(x);
                assert!((d - 0.03).abs() < 1e-12, "{:?} -> {:?}: {}", q, f, d);
                assert!((0..2).all(|i| (f[i] - q[i]).abs() < 1e-7), "{:?} -> {:?}", q, f);
            }
        }
    }

    #[test]
    fn the_nearest_places_are_found_as_by_sorting_the_whole_grid() {
        let mut k = 5;
        // (many knots: a grid of some thousand places; a closed one: equal distances)
        let wide = |n: usize| {
            let way = |n: usize| (0..=n - 3).map(|i| i as f64).collect::<Vec<f64>>();
            let mults = |n: usize| (0..=n - 3).map(|i| if i == 0 || i == n - 3 { 4 } else { 1 }).collect::<Vec<usize>>();
            let points = (0..n * n).map(|k| [(k / n) as f64, (k % n) as f64, ((k / n) as f64 * 0.7).sin() * ((k % n) as f64 * 0.9).cos()]).collect();
            SplineSurface { degree: [3, 3], nv: n, points, weights: None, knots: [way(n), way(n)], mults: [mults(n), mults(n)], closed: [false; 2] }
        };
        for s in [quarter(), wavy(), wide(14)] {
            let p = Patch::seeded(&s);
            let (lo, hi) = s.points.iter().fold(([f64::MAX; 3], [f64::MIN; 3]), |(l, h), p| (std::array::from_fn(|i| p[i].min(l[i])), std::array::from_fn(|i| p[i].max(h[i]))));
            for i in 0..60 {
                let mut x: Vec3 = std::array::from_fn(|i| lo[i] - 0.5 + (hi[i] - lo[i] + 1.0) * draw(&mut k));
                if i % 3 == 0 {
                    x = p.grid[(draw(&mut k) * p.grid.len() as f64) as usize].1;
                }
                for tol in [0.0, 1e-6, 0.3, 5.0] {
                    let (a, b) = (p.feet(x, tol), p.feet_soon(x, tol));
                    assert_eq!(format!("{a:?}"), format!("{b:?}"), "{x:?} {tol}");
                }
            }
        }
    }

    #[test]
    fn broken_numbers_are_told() {
        let w = wavy();
        assert!(SplineSurface { nv: 4, ..w.clone() }.fault().is_some());
        assert!(SplineSurface { degree: [2, 2], ..w.clone() }.fault().is_some());
        assert!(SplineSurface { weights: Some(vec![0.0; 35]), ..w.clone() }.fault().is_some());
        assert!(SplineSurface { knots: [vec![0.0, 1.0, 1.0, 4.0, 5.0], w.knots[1].clone()], ..w }.fault().is_some());
    }
}
