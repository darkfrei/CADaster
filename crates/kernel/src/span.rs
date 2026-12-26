// one span of a curve in the plane: a polynomial or rational Bezier piece of degree 1 to 3. A spline in a sketch is a
// row of cubic spans, an arc of an ellipse, a parabola or a hyperbola a rational quadratic one: every one of them is
// held exactly. Here is the mathematics of ONE span and of two of them (where they meet); textbook methods: de Casteljau,
// Bernstein polynomials, halving with boxes of the control points, Newton steps.
// What bodies are made of them: curved.rs.

type P2 = [f64; 2];

/// a piece of a curve: `p[0..=degree]` are its control points (it starts in the first and ends in the last), `w` their
/// weights (all above 0; all 1: a polynomial piece). What stands behind `degree` in the lists means nothing
#[derive(Clone, Copy, Debug)]
pub struct Span {
    pub degree: usize,
    pub p: [P2; 4],
    pub w: [f64; 4],
}

impl PartialEq for Span {
    fn eq(&self, o: &Span) -> bool {
        self.degree == o.degree && self.ctrl() == o.ctrl() && self.w[..=self.degree] == o.w[..=self.degree]
    }
}

fn sub(a: P2, b: P2) -> P2 {
    [a[0] - b[0], a[1] - b[1]]
}
fn len(a: P2) -> f64 {
    a[0].hypot(a[1])
}
fn cross(a: P2, b: P2) -> f64 {
    a[0] * b[1] - a[1] * b[0]
}
fn dot(a: P2, b: P2) -> f64 {
    a[0] * b[0] + a[1] * b[1]
}

/// the value of a polynomial in Bernstein form
fn bern(c: &[f64], t: f64) -> f64 {
    let mut v = [0.0; 12];
    v[..c.len()].copy_from_slice(c);
    for k in (1..c.len()).rev() {
        for i in 0..k {
            v[i] += (v[i + 1] - v[i]) * t;
        }
    }
    v[0]
}

/// the places in [0, 1] where a polynomial in Bernstein form changes its sign (0 counts as below: the half open rule)
fn roots(c: &[f64]) -> Vec<f64> {
    if c.len() < 2 {
        return vec![];
    }
    let d: Vec<f64> = c.windows(2).map(|w| w[1] - w[0]).collect();
    let mut cuts = vec![0.0];
    cuts.extend(roots(&d));
    cuts.push(1.0);
    // (the ends are the outer numbers themselves, so that two pieces that meet there agree)
    let sign = |t: f64| if t <= 0.0 { c[0] > 0.0 } else if t >= 1.0 { c[c.len() - 1] > 0.0 } else { bern(c, t) > 0.0 };
    let mut out = vec![];
    for w in cuts.windows(2) {
        let (mut a, mut b) = (w[0], w[1]);
        let up = sign(b);
        if sign(a) == up {
            continue;
        }
        // between two turning points: one root; halving with secant steps
        for _ in 0..int!(steps.bisection.solids_roots) {
            let (fa, fb) = (bern(c, a), bern(c, b));
            let s = a + (b - a) * (fa / (fa - fb));
            for t in [s, 0.5 * (a + b)] {
                if t > a && t < b {
                    if (bern(c, t) > 0.0) == up { b = t } else { a = t }
                }
            }
            if b - a <= num!(iterate.param_still.solids) {
                break;
            }
        }
        out.push(0.5 * (a + b));
    }
    out
}

/// the product of two polynomials in Bernstein form
fn times(a: &[f64], b: &[f64]) -> Vec<f64> {
    let choose = |n: usize, k: usize| (0..k).fold(1.0, |x, i| x * (n - i) as f64 / (i + 1) as f64);
    let (m, n) = (a.len() - 1, b.len() - 1);
    let mut c = vec![0.0; m + n + 1];
    for i in 0..=m {
        for j in 0..=n {
            c[i + j] += choose(m, i) * choose(n, j) * a[i] * b[j];
        }
    }
    c.iter().enumerate().map(|(k, x)| x / choose(m + n, k)).collect()
}

impl Span {
    /// a straight piece
    pub fn line(a: P2, b: P2) -> Span {
        Span { degree: 1, p: [a, b, b, b], w: [1.0; 4] }
    }

    /// a polynomial piece of degree 3
    pub fn cubic(p: [P2; 4]) -> Span {
        Span { degree: 3, p, w: [1.0; 4] }
    }

    /// an arc of a conic from `a` to `b` whose tangents at the ends meet in `apex`: `w` below 1 an ellipse, 1 a parabola,
    /// above 1 a hyperbola
    pub fn conic(a: P2, apex: P2, b: P2, w: f64) -> Span {
        Span { degree: 2, p: [a, apex, b, b], w: [1.0, w, 1.0, 1.0] }
    }

    /// an arc of the ellipse center + x cos t + y sin t from t0 to t1 as pieces of a quarter turn at most (`x`, `y`: any two
    /// conjugate half diameters). A circle: two of one length that stand square to each other
    pub fn ellipse(center: P2, x: P2, y: P2, t0: f64, t1: f64) -> Vec<Span> {
        let n = (((t1 - t0).abs() / std::f64::consts::FRAC_PI_2 - num!(angle.full_turn.solids)).ceil() as usize).max(1);
        let half = (t1 - t0) / n as f64 / 2.0;
        let at = |t: f64, k: f64| {
            let (s, c) = t.sin_cos();
            [0, 1].map(|i| center[i] + k * (x[i] * c + y[i] * s))
        };
        (0..n)
            .map(|k| {
                let a = |j: usize| t0 + half * j as f64;
                Span::conic(at(a(2 * k), 1.0), at(a(2 * k + 1), 1.0 / half.cos()), at(a(2 * k + 2), 1.0), half.cos())
            })
            .collect()
    }

    /// the control points
    pub fn ctrl(&self) -> &[P2] {
        &self.p[..=self.degree]
    }

    pub fn start(&self) -> P2 {
        self.p[0]
    }

    pub fn end(&self) -> P2 {
        self.p[self.degree]
    }

    /// is it a polynomial piece (all weights alike)
    pub fn plain(&self) -> bool {
        self.w[..=self.degree].iter().all(|w| (w - self.w[0]).abs() <= num!(relative.result_check.solids_plain) * self.w[0])
    }

    /// finite numbers, weights above 0, and not all in one point
    pub fn sound(&self) -> bool {
        (1..=3).contains(&self.degree)
            && self.ctrl().iter().flatten().all(|x| x.is_finite())
            && self.w[..=self.degree].iter().all(|w| w.is_finite() && *w > 0.0)
            && self.ctrl().iter().any(|q| len(sub(*q, self.p[0])) > num!(length.same_point.model))
    }

    /// the point at t, the first and the second derivative
    pub fn jet(&self, t: f64) -> [P2; 3] {
        let n = self.degree;
        // the weighted points and the weight, and their derivatives, as polynomials in Bernstein form
        let mut c = [[0.0; 4]; 3];
        for i in 0..=n {
            (c[0][i], c[1][i], c[2][i]) = (self.p[i][0] * self.w[i], self.p[i][1] * self.w[i], self.w[i]);
        }
        let mut v = [[0.0; 3]; 3];
        for k in 0..3 {
            let one: [f64; 3] = std::array::from_fn(|i| if i < n { n as f64 * (c[k][i + 1] - c[k][i]) } else { 0.0 });
            let two: [f64; 2] = std::array::from_fn(|i| if i + 1 < n { (n - 1) as f64 * (one[i + 1] - one[i]) } else { 0.0 });
            v[k] = [bern(&c[k][..=n], t), bern(&one[..n], t), if n > 1 { bern(&two[..n - 1], t) } else { 0.0 }];
        }
        let w = v[2];
        let p = [0, 1].map(|k| v[k][0] / w[0]);
        let d = [0, 1].map(|k| (v[k][1] - w[1] * p[k]) / w[0]);
        let e = [0, 1].map(|k| (v[k][2] - 2.0 * w[1] * d[k] - w[2] * p[k]) / w[0]);
        [p, d, e]
    }

    /// the point at t (the ends exactly)
    pub fn at(&self, t: f64) -> P2 {
        if t <= 0.0 {
            return self.start();
        }
        if t >= 1.0 {
            return self.end();
        }
        self.jet(t)[0]
    }

    /// the direction at an end as the curve runs, not of length 1 (control points that fall together are passed over)
    pub fn way(&self, at_end: bool) -> P2 {
        let c = self.ctrl();
        let size = c.iter().map(|q| len(sub(*q, c[0]))).fold(0.0, f64::max);
        let found = match at_end {
            false => c[1..].iter().map(|q| sub(*q, c[0])).find(|d| len(*d) > num!(length.zero_edge.solids_way) * size),
            true => c[..self.degree].iter().rev().map(|q| sub(c[self.degree], *q)).find(|d| len(*d) > num!(length.zero_edge.solids_way) * size),
        };
        found.unwrap_or([0.0; 2])
    }

    /// the curvature at t, above 0 where the curve turns left
    pub fn curvature(&self, t: f64) -> f64 {
        let [_, d, e] = self.jet(t);
        cross(d, e) / len(d).powi(3).max(num!(guard.division.mesh))
    }

    /// the two pieces beside t (de Casteljau: the same curve)
    pub fn split(&self, t: f64) -> (Span, Span) {
        let n = self.degree;
        let mut h: [[f64; 3]; 4] = std::array::from_fn(|i| [self.p[i][0] * self.w[i], self.p[i][1] * self.w[i], self.w[i]]);
        let (mut a, mut b) = (*self, *self);
        let put = |s: &mut Span, i: usize, q: [f64; 3]| {
            s.p[i] = [q[0] / q[2], q[1] / q[2]];
            s.w[i] = q[2];
        };
        for k in 0..=n {
            // row k: the first of it belongs to the left piece, the last to the right one (the outer ends stay as they are)
            if k > 0 {
                put(&mut a, k, h[0]);
                put(&mut b, n - k, h[n - k]);
            }
            for i in 0..n - k {
                for c in 0..3 {
                    h[i][c] += (h[i + 1][c] - h[i][c]) * t;
                }
            }
        }
        (a, b)
    }

    /// the piece from t0 to t1 (t0 < t1)
    pub fn part(&self, t0: f64, t1: f64) -> Span {
        let head = if t1 >= 1.0 { *self } else { self.split(t1).0 };
        if t0 <= 0.0 {
            return head;
        }
        head.split(t0 / t1.min(1.0)).1
    }

    pub fn reversed(&self) -> Span {
        let n = self.degree;
        let mut s = *self;
        for i in 0..=n {
            (s.p[i], s.w[i]) = (self.p[n - i], self.w[n - i]);
        }
        s
    }

    /// every control point moved by `f` (a rigid motion, a mirror, a scaling or any other affine map)
    pub fn mapped(&self, f: impl Fn(P2) -> P2) -> Span {
        Span { p: self.p.map(f), ..*self }
    }

    /// the same curve with its ends put exactly where they are meant (a hair away at most)
    pub fn with_ends(&self, a: P2, b: P2) -> Span {
        let mut s = *self;
        s.p[0] = a;
        s.p[self.degree] = b;
        s
    }

    /// is it straight: no control point farther than `tol` from the chord, and none beyond its ends
    pub fn straight(&self, tol: f64) -> bool {
        let (a, d) = (self.start(), sub(self.end(), self.start()));
        let l = len(d);
        l > 0.0 && self.ctrl().iter().all(|q| {
            let v = sub(*q, a);
            cross(d, v).abs() <= tol * l && dot(d, v) >= -tol * l && dot(d, v) <= l * (l + tol)
        })
    }

    /// the box of the control points: the curve lies in it
    fn hull_box(&self) -> [f64; 4] {
        self.ctrl().iter().fold([f64::MAX, f64::MAX, f64::MIN, f64::MIN], |b, q| [b[0].min(q[0]), b[1].min(q[1]), b[2].max(q[0]), b[3].max(q[1])])
    }

    /// [min x, min y, max x, max y] of the curve itself
    pub fn bbox(&self) -> [f64; 4] {
        let (a, b) = (self.start(), self.end());
        let mut bb = [a[0].min(b[0]), a[1].min(b[1]), a[0].max(b[0]), a[1].max(b[1])];
        for k in 0..2 {
            for t in self.turns(k) {
                let q = self.at(t);
                bb = [bb[0].min(q[0]), bb[1].min(q[1]), bb[2].max(q[0]), bb[3].max(q[1])];
            }
        }
        bb
    }

    /// where coordinate k turns from growing to falling or back
    pub fn turns(&self, k: usize) -> Vec<f64> {
        let n = self.degree;
        if n == 1 {
            return vec![];
        }
        let num: Vec<f64> = (0..=n).map(|i| self.p[i][k] * self.w[i]).collect();
        let d = |c: &[f64]| c.windows(2).map(|w| w[1] - w[0]).collect::<Vec<f64>>();
        if self.plain() {
            return roots(&d(&num));
        }
        // the numerator of the derivative of a quotient
        let w = &self.w[..=n];
        let (a, b) = (times(&d(&num), w), times(&num, &d(w)));
        roots(&a.iter().zip(&b).map(|(x, y)| x - y).collect::<Vec<_>>())
    }

    /// where the curve crosses the height y: the places t. An end exactly on y counts as below it, so that two pieces that
    /// meet there give one crossing or two, never a half
    pub fn cross_y(&self, y: f64) -> Vec<f64> {
        roots(&(0..=self.degree).map(|i| self.w[i] * (self.p[i][1] - y)).collect::<Vec<_>>())
    }

    /// the signed area between the curve and the point c: half the integral of (p - c) x dp
    pub fn area(&self, c: P2) -> f64 {
        let (a, b) = (sub(self.start(), c), sub(self.end(), c));
        // the chord, and the integral of what lies between it and the curve
        let f = |t: f64| {
            let [p, d, _] = self.jet(t);
            cross(sub(p, self.start()), d)
        };
        let rule = crate::spline::gauss(8);
        let n = if self.degree == 1 { 0 } else if self.plain() { 1 } else { 8 };
        let over: f64 = (0..n).map(|k| rule.iter().map(|(x, w)| w * f((k as f64 + 0.5 + 0.5 * x) / n as f64)).sum::<f64>() / n as f64 / 2.0).sum();
        0.5 * (cross(a, b) + over)
    }

    /// the angle the curve sweeps seen from q (q not on it)
    pub fn angle_from(&self, q: P2) -> f64 {
        fn go(s: &Span, q: P2, depth: usize) -> f64 {
            let v: Vec<P2> = s.ctrl().iter().map(|p| sub(*p, q)).collect();
            // all control points on one side of a line through q: the curve too, and it goes the short way
            let m = v.iter().fold([0.0; 2], |a, b| {
                let l = len(*b).max(num!(guard.division.mesh));
                [a[0] + b[0] / l, a[1] + b[1] / l]
            });
            if depth > int!(limit.most.solids_go_3) || v.iter().all(|x| dot(*x, m) > 0.0) {
                return cross(v[0], v[s.degree]).atan2(dot(v[0], v[s.degree]));
            }
            let (a, b) = s.split(0.5);
            go(&a, q, depth + 1) + go(&b, q, depth + 1)
        }
        go(self, q, 0)
    }

    /// the place nearest to q and its distance
    pub fn nearest(&self, q: P2) -> (f64, f64) {
        let d = |t: f64| len(sub(self.at(t), q));
        if self.degree == 1 {
            let v = sub(self.end(), self.start());
            let l = dot(v, v);
            let t = if l > 0.0 { (dot(sub(q, self.start()), v) / l).clamp(0.0, 1.0) } else { 0.0 };
            return (t, d(t));
        }
        const N: usize = 24;
        let at: [f64; N + 1] = std::array::from_fn(|i| d(i as f64 / N as f64));
        let mut best = if at[0] <= at[N] { (0.0, at[0]) } else { (1.0, at[N]) };
        for i in 0..=N {
            let low = (i == 0 || at[i] <= at[i - 1]) && (i == N || at[i] <= at[i + 1]);
            if !low {
                continue;
            }
            let (lo, hi) = (i.saturating_sub(1) as f64 / N as f64, (i + 1).min(N) as f64 / N as f64);
            let (mut a, mut b, mut t) = (lo, hi, i as f64 / N as f64);
            for _ in 0..int!(steps.newton.solids_nearest) {
                let [p, d1, d2] = self.jet(t);
                let v = sub(p, q);
                let (g, h) = (dot(v, d1), dot(d1, d1) + dot(v, d2));
                if g > 0.0 { b = t } else { a = t }
                let s = t - g / h;
                let next = if h > 0.0 && s >= a && s <= b { s } else { 0.5 * (a + b) };
                if (next - t).abs() <= num!(iterate.param_still.solids) || b - a <= num!(iterate.param_still.solids) {
                    break;
                }
                t = next;
            }
            for t in [t, lo, hi] {
                let x = d(t);
                if x < best.1 {
                    best = (t, x);
                }
            }
        }
        best
    }

    /// places from 0 to 1 so that the curve turns by at most `step` radians between two
    pub fn places(&self, step: f64) -> Vec<f64> {
        fn go(s: &Span, a: f64, b: f64, step: f64, depth: usize, out: &mut Vec<f64>) {
            if s.turn() > step && depth < int!(limit.most.solids_go) {
                let m = 0.5 * (a + b);
                let (x, y) = s.split(0.5);
                go(&x, a, m, step, depth + 1, out);
                go(&y, m, b, step, depth + 1, out);
            } else {
                out.push(b);
            }
        }
        let mut out = vec![0.0];
        go(self, 0.0, 1.0, step, 0, &mut out);
        out
    }

    /// how far the legs of the control points turn in all: the curve turns no more
    pub fn turn(&self) -> f64 {
        let size = self.ctrl().iter().map(|q| len(sub(*q, self.p[0]))).fold(0.0, f64::max);
        let legs: Vec<P2> = self.ctrl().windows(2).map(|w| sub(w[1], w[0])).filter(|d| len(*d) > num!(length.zero_edge.solids_way) * size).collect();
        legs.windows(2).map(|w| cross(w[0], w[1]).atan2(dot(w[0], w[1])).abs()).sum()
    }

    /// does the curve cross itself (a loop), or turn back in a sharp point
    pub fn looped(&self) -> bool {
        fn go(s: &Span, depth: usize) -> bool {
            // less than half a turn: it cannot come back to itself
            if s.degree < 3 || s.turn() < std::f64::consts::PI - num!(angle.full_turn.solids) {
                return false;
            }
            if depth > int!(limit.most.solids_go_2) {
                return true;
            }
            let (a, b) = s.split(0.5);
            let eps = num!(length.same_point.model) * s.size();
            let far = |x: &[f64; 2]| len(sub(a.at(x[0]), a.end())) > num!(relative.factor_on_tolerance.solids_checked) * eps;
            meets(&a, &b, eps).iter().any(far) || go(&a, depth + 1) || go(&b, depth + 1)
        }
        go(self, 0)
    }

    fn size(&self) -> f64 {
        let b = self.hull_box();
        (b[2] - b[0]).max(b[3] - b[1])
    }
}

/// the places [t on a, t on b] where two spans meet, cross or touch, nearer than `eps` to each other. Where one runs along the
/// other for a stretch only the ends of the stretch are given (they are ends of a or b). A touch is one place
pub fn meets(a: &Span, b: &Span, eps: f64) -> Vec<[f64; 2]> {
    let apart = |x: &[f64; 4], y: &[f64; 4]| x[0] > y[2] + eps || y[0] > x[2] + eps || x[1] > y[3] + eps || y[1] > x[3] + eps;
    if apart(&a.hull_box(), &b.hull_box()) {
        return vec![];
    }
    // the ends of each that lie on the other
    let mut ends: Vec<[f64; 2]> = vec![];
    let put = |list: &mut Vec<[f64; 2]>, m: [f64; 2]| {
        if !list.iter().any(|x| len(sub(a.at(x[0]), a.at(m[0]))) <= num!(relative.factor_on_tolerance.solids_meets) * eps && len(sub(b.at(x[1]), b.at(m[1]))) <= num!(relative.factor_on_tolerance.solids_meets) * eps) {
            list.push(m);
        }
    };
    // (end on end first: these are the exact ones)
    for t in [0.0, 1.0] {
        for u in [0.0, 1.0] {
            if len(sub(a.at(t), b.at(u))) <= eps {
                put(&mut ends, [t, u]);
            }
        }
    }
    for t in [0.0, 1.0] {
        let (u, d) = b.nearest(a.at(t));
        if d <= eps {
            put(&mut ends, [t, u]);
        }
        let (s, d) = a.nearest(b.at(t));
        if d <= eps {
            put(&mut ends, [s, t]);
        }
    }
    ends.sort_by(|x, y| x[0].total_cmp(&y[0]));
    // the stretches of a between them that run along b
    let along = |t0: f64, t1: f64| [0.25, 0.5, 0.75].iter().all(|k| b.nearest(a.at(t0 + (t1 - t0) * k)).1 <= eps);
    let mut from = 0.0;
    let mut free = vec![];
    for w in ends.windows(2) {
        if along(w[0][0], w[1][0]) {
            free.push([from, w[0][0]]);
            from = w[1][0];
        }
    }
    free.push([from, 1.0]);
    let mut found = vec![];
    let mut work = 0;
    for f in free {
        if f[1] - f[0] > num!(param.inside.solids_meets) {
            crossings(a, b, &a.part(f[0], f[1]), b, f, [0.0, 1.0], eps, &mut work, &mut found);
        }
    }
    // one place for one contact: an end stands for what lies beside it
    let mut all: Vec<([f64; 2], bool)> = ends.iter().map(|m| (*m, true)).collect();
    for m in found {
        if !all.iter().any(|x| len(sub(a.at(x.0[0]), a.at(m[0]))) <= eps) {
            all.push((m, false));
        }
    }
    all.sort_by(|x, y| x.0[0].total_cmp(&y.0[0]));
    let mut out: Vec<([f64; 2], bool)> = vec![];
    for m in all {
        if let Some(l) = out.last_mut() {
            if !(l.1 && m.1) && along(l.0[0], m.0[0]) {
                if !l.1 {
                    // two roots of one touch: the place between them; or the end that follows
                    *l = if m.1 {
                        m
                    } else {
                        let t = 0.5 * (l.0[0] + m.0[0]);
                        ([t, b.nearest(a.at(t)).0], false)
                    };
                }
                continue;
            }
        }
        out.push(m);
    }
    out.into_iter().map(|m| m.0).collect()
}

// halving: `x` is the piece `s` of a, `y` the piece `u` of b
#[allow(clippy::too_many_arguments)]
fn crossings(a: &Span, b: &Span, x: &Span, y: &Span, s: [f64; 2], u: [f64; 2], eps: f64, work: &mut usize, out: &mut Vec<[f64; 2]>) {
    *work += 1;
    let (p, q) = (x.hull_box(), y.hull_box());
    if *work > int!(limit.most.solids_crossings) || p[0] > q[2] + eps || q[0] > p[2] + eps || p[1] > q[3] + eps || q[1] > p[3] + eps {
        return;
    }
    let (lx, ly) = (x.size(), y.size());
    let least = num!(length.zero_edge.solids_crossings) * a.size().max(b.size()).max(eps);
    let small = lx.max(ly) <= least;
    if small || one_crossing(x, y) {
        // Newton steps from the middle, on the whole curves
        let mid = |r: [f64; 2]| 0.5 * (r[0] + r[1]);
        let (mut t, mut v) = (mid(s), mid(u));
        let mut settled = false;
        for _ in 0..int!(steps.newton.solids_crossings) {
            let ([pa, da, _], [pb, db, _]) = (a.jet(t), b.jet(v));
            let r = sub(pb, pa);
            let det = cross(da, db);
            let (la, lb) = (dot(da, da), dot(db, db));
            // side by side: the shortest step that brings them together (least squares)
            let (dt, dv) = if det.abs() > num!(relative.degenerate.spline) * (la * lb).sqrt() { (cross(r, db) / det, cross(r, da) / det) } else { (0.5 * dot(r, da) / la, -0.5 * dot(r, db) / lb) };
            let (nt, nv) = ((t + dt).clamp(-num!(param.inside.solids_crossings), num!(param.inside.solids_crossings_2)), (v + dv).clamp(-num!(param.inside.solids_crossings), num!(param.inside.solids_crossings_2)));
            let step = (nt - t).abs().max((nv - v).abs());
            (t, v) = (nt, nv);
            if step <= num!(iterate.param_still.boolean) {
                settled = true;
                break;
            }
        }
        let slack = |r: [f64; 2]| num!(param.range_end.solids) + if small { r[1] - r[0] } else { 0.0 };
        let within = |t: f64, r: [f64; 2]| t >= r[0] - slack(r) && t <= r[1] + slack(r);
        let (ct, cv) = (t.clamp(0.0, 1.0), v.clamp(0.0, 1.0));
        if within(t, s) && within(v, u) && len(sub(a.at(ct), b.at(cv))) <= eps {
            out.push([ct, cv]);
            return;
        }
        if small || settled {
            return;
        }
    }
    // the longer one in halves
    if lx >= ly {
        let ((h, k), m) = (x.split(0.5), 0.5 * (s[0] + s[1]));
        crossings(a, b, &h, y, [s[0], m], u, eps, work, out);
        crossings(a, b, &k, y, [m, s[1]], u, eps, work, out);
    } else {
        let ((h, k), m) = (y.split(0.5), 0.5 * (u[0] + u[1]));
        crossings(a, b, x, &h, s, [u[0], m], eps, work, out);
        crossings(a, b, x, &k, s, [m, u[1]], eps, work, out);
    }
}

// no direction of the one is a direction of the other: they cross once at most
fn one_crossing(x: &Span, y: &Span) -> bool {
    let (tx, ty) = (x.turn(), y.turn());
    if tx > num!(angle.limit.solids_one_crossing) || ty > num!(angle.limit.solids_one_crossing) {
        return false;
    }
    let (d, e) = (sub(x.end(), x.start()), sub(y.end(), y.start()));
    // every tangent lies within the turn of the legs from the chord
    let angle = cross(d, e).abs().atan2(dot(d, e).abs());
    angle > tx + ty + num!(angle.limit.solids_one_crossing_2)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::{PI, TAU};

    fn circle(c: P2, r: f64) -> Vec<Span> {
        Span::ellipse(c, [r, 0.0], [0.0, r], 0.0, TAU)
    }

    #[test]
    fn a_circle_of_spans_is_a_circle() {
        let c = circle([3.0, -2.0], 5.0);
        assert_eq!(c.len(), 4);
        for s in &c {
            for k in 0..=20 {
                let [p, d, _] = s.jet(k as f64 / 20.0);
                assert!((len(sub(p, [3.0, -2.0])) - 5.0).abs() < 1e-14);
                assert!(dot(sub(p, [3.0, -2.0]), d).abs() < 1e-13);
                assert!((s.curvature(k as f64 / 20.0) - 0.2).abs() < 1e-13);
            }
        }
        assert!((c.iter().map(|s| s.area([0.0; 2])).sum::<f64>() - 25.0 * PI).abs() < 1e-12);
        assert!((c.iter().map(|s| s.angle_from([5.0, 0.0])).sum::<f64>() - TAU).abs() < 1e-12);
        assert!(c.iter().map(|s| s.angle_from([8.5, 0.0])).sum::<f64>().abs() < 1e-12);
        let b = c.iter().map(|s| s.bbox()).fold([f64::MAX, f64::MAX, f64::MIN, f64::MIN], |a, b| [a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])]);
        assert!([b[0] + 2.0, b[1] + 7.0, b[2] - 8.0, b[3] - 3.0].iter().all(|x| x.abs() < 1e-13));
    }

    #[test]
    fn pieces_and_the_way_back_are_the_same_curve() {
        let s = Span::cubic([[0.0, 0.0], [10.0, 20.0], [30.0, -15.0], [40.0, 5.0]]);
        let c = Span::conic([0.0, 0.0], [4.0, 9.0], [11.0, 1.0], 0.4);
        for s in [s, c] {
            let (a, b) = s.split(0.3);
            assert!(len(sub(a.end(), b.start())) == 0.0);
            let m = s.part(0.2, 0.7);
            for k in 0..=10 {
                let t = k as f64 / 10.0;
                assert!(s.nearest(m.at(t)).1 < 1e-13 && s.nearest(a.at(t)).1 < 1e-13 && s.nearest(b.at(t)).1 < 1e-13);
                assert!(len(sub(s.reversed().at(1.0 - t), s.at(t))) < 1e-13);
            }
            assert!(len(sub(m.start(), s.at(0.2))) < 1e-13 && len(sub(m.end(), s.at(0.7))) < 1e-13);
            let whole = s.area([1.0, 2.0]);
            assert!((a.area([1.0, 2.0]) + b.area([1.0, 2.0]) - whole).abs() < 1e-12 && (s.reversed().area([1.0, 2.0]) + whole).abs() < 1e-12);
            // against the sum of thin triangles
            let n = 20000;
            let p = |k: usize| sub(s.at(k as f64 / n as f64), [1.0, 2.0]);
            let sum: f64 = (0..n).map(|k| 0.5 * cross(p(k), p(k + 1))).sum();
            assert!((sum - whole).abs() < 1e-5, "{sum} {whole}");
        }
    }

    #[test]
    fn crossings_and_touches_of_circles_and_curves() {
        let all = |a: &[Span], b: &[Span]| {
            let mut v: Vec<P2> = vec![];
            for x in a {
                for y in b {
                    for m in meets(x, y, 1e-6) {
                        let p = x.at(m[0]);
                        assert!(len(sub(p, y.at(m[1]))) <= 1e-6);
                        if !v.iter().any(|q| len(sub(*q, p)) < 1e-5) {
                            v.push(p);
                        }
                    }
                }
            }
            v
        };
        let c = circle([0.0, 0.0], 5.0);
        let v = all(&c, &circle([6.0, 0.0], 5.0));
        assert!(v.len() == 2 && v.iter().all(|p| (p[0] - 3.0).abs() < 1e-12 && (p[1].abs() - 4.0).abs() < 1e-12), "{v:?}");
        // touching from outside and inside, away from the ends of the spans
        let (s, k) = (0.3f64.sin(), 0.3f64.cos());
        for r in [2.0, -2.0] {
            let v = all(&c, &circle([(5.0 + r) * k, (5.0 + r) * s], 2.0));
            assert!(v.len() == 1 && len(sub(v[0], [5.0 * k, 5.0 * s])) < 1e-3, "{r}: {v:?}");
        }
        // a line through, a tangent line, one that misses
        assert_eq!(all(&c, &[Span::line([-9.0, 1.0], [9.0, 1.0])]).len(), 2);
        let t = [Span::line([5.0 * k - 7.0 * s, 5.0 * s + 7.0 * k], [5.0 * k + 6.0 * s, 5.0 * s - 6.0 * k])];
        assert_eq!(all(&c, &t).len(), 1);
        assert_eq!(all(&c, &[Span::line([-9.0, 5.01], [9.0, 5.01])]).len(), 0);
        // a cubic wave against its middle line: three crossings; against itself: the two ends of the stretch
        let w = Span::cubic([[0.0, 0.0], [10.0, 20.0], [20.0, -20.0], [30.0, 0.0]]);
        assert_eq!(all(&[w], &[Span::line([-1.0, 0.0], [31.0, 0.0])]).len(), 3);
        assert_eq!(all(&[w], &[w]).len(), 2);
        assert_eq!(all(&[w.part(0.0, 0.6)], &[w.part(0.3, 1.0).reversed()]).len(), 2);
    }

    #[test]
    fn a_smooth_joint_is_one_point() {
        // a natural end: the curvature is 0 at the joint, the line and the curve are the same for a long way
        let s = Span::cubic([[0.0, 0.0], [10.0, 0.0], [20.0, 0.0], [30.0, 9.0]]);
        let l = Span::line([-20.0, 0.0], [0.0, 0.0]);
        assert_eq!(meets(&l, &s, 1e-6), vec![[1.0, 0.0]]);
        // and when both run the same way from it
        let l = Span::line([0.0, 0.0], [50.0, 0.0]);
        assert_eq!(meets(&l, &s, 1e-6).len(), 1);
    }

    #[test]
    fn loops_are_seen() {
        assert!(Span::cubic([[0.0, 0.0], [30.0, 20.0], [-10.0, 20.0], [20.0, 0.0]]).looped());
        assert!(!Span::cubic([[0.0, 0.0], [10.0, 20.0], [20.0, -20.0], [30.0, 0.0]]).looped());
        assert!(!Span::cubic([[0.0, 0.0], [0.0, 20.0], [20.0, 20.0], [20.0, 0.0]]).looped());
    }

    #[test]
    fn random_pairs_meet_where_a_dense_search_says() {
        let mut k = 11u64;
        let mut draw = move || {
            k = k.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            (k >> 11) as f64 / (1u64 << 53) as f64 * 100.0
        };
        for n in 0..400 {
            let mut one = |cubic: bool| {
                let p = [[draw(), draw()], [draw(), draw()], [draw(), draw()], [draw(), draw()]];
                if cubic { Span::cubic(p) } else { Span::conic(p[0], p[1], p[2], 0.2 + p[3][0] / 40.0) }
            };
            let (a, b) = (one(n % 2 == 0), one(n % 3 == 0));
            let m = meets(&a, &b, 1e-6);
            // chains of short lines of both: every crossing of theirs lies beside a place found
            let (pa, pb): (Vec<P2>, Vec<P2>) = (0..=400).map(|i| (a.at(i as f64 / 400.0), b.at(i as f64 / 400.0))).unzip();
            let mut count = 0;
            for u in pa.windows(2) {
                for v in pb.windows(2) {
                    let (d, e, r) = (sub(u[1], u[0]), sub(v[1], v[0]), sub(v[0], u[0]));
                    let det = cross(d, e);
                    let (s, t) = (cross(r, e) / det, cross(r, d) / det);
                    if (0.0..1.0).contains(&s) && (0.0..1.0).contains(&t) {
                        count += 1;
                        let p = [u[0][0] + s * d[0], u[0][1] + s * d[1]];
                        let steep = det.abs() / (len(d) * len(e));
                        assert!(m.iter().any(|x| len(sub(a.at(x[0]), p)) < 0.02 / steep.max(0.01)), "pair {n}: {p:?} not found in {m:?}");
                    }
                }
            }
            assert!(m.len() >= count.min(1) && m.len() <= 9, "pair {n}: {} places, {count} seen", m.len());
        }
    }
}
