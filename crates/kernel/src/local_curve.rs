// curves of the boolean that are neither lines nor circles or ellipses: hyperbolas and
// parabolas (closed forms) and the splines of parts read from STEP files, which are carried
// along as the file writes them (a cut makes a shorter piece of the same spline). The
// parameter always rises along the curve.

use crate::boolean_pool::{len3, seg_dist, V3};
use crate::geom::{cross3, dot3, sub3};
use crate::model::{Edge, Vec3, VertexId};
use crate::spline::{Meet, SplineCurve};

#[derive(Clone, Debug)]
pub enum Form {
    /// c + a cosh t x + b sinh t y
    Hyperbola { c: V3, x: V3, y: V3, a: f64, b: f64 },
    /// c + f t^2 x + 2 f t y
    Parabola { c: V3, x: V3, y: V3, f: f64 },
    Spline { curve: Box<SplineCurve>, meet: Option<Box<Meet>> },
}

/// `period`: the length of the parameter range of a closed curve
#[derive(Clone, Debug)]
pub struct Free {
    pub form: Form,
    pub period: Option<f64>,
    /// the parameters a spline may take (of no meaning for the closed forms)
    pub t0: f64,
    pub t1: f64,
    // of a spline: its knots written out, and points along it to look for the nearest one
    knots: Vec<f64>,
    table: Vec<(f64, V3)>,
}

impl Free {
    pub fn new(form: Form, period: Option<f64>, t0: f64, t1: f64) -> Free {
        let mut f = Free { form, period, t0, t1, knots: Vec::new(), table: Vec::new() };
        if let Form::Spline { curve, .. } = &f.form {
            f.knots = curve.flat_knots();
            f.table = f.steps(t0, t1, num!(mesh.chord.local_new)).into_iter().map(|t| (t, f.eval(t).0)).collect();
        }
        f
    }

    fn wrap(&self, t: f64) -> f64 {
        match self.period {
            Some(p) if t > self.t1 => t - p,
            _ => t,
        }
    }

    pub fn eval(&self, t: f64) -> (V3, V3) {
        match &self.form {
            Form::Hyperbola { c, x, y, a, b } => {
                let (s, k) = (t.sinh(), t.cosh());
                (std::array::from_fn(|i| c[i] + a * k * x[i] + b * s * y[i]), std::array::from_fn(|i| a * s * x[i] + b * k * y[i]))
            }
            Form::Parabola { c, x, y, f } => {
                (std::array::from_fn(|i| c[i] + f * t * t * x[i] + 2.0 * f * t * y[i]), std::array::from_fn(|i| 2.0 * f * (t * x[i] + y[i])))
            }
            Form::Spline { curve, .. } => curve.quick(&self.knots, self.wrap(t)),
        }
    }

    /// the parameter of the point of the curve nearest to p (for the closed forms: of the point
    /// with the same place along the curve)
    pub fn param(&self, p: V3) -> f64 {
        match &self.form {
            Form::Hyperbola { c, y, b, .. } => (dot3(sub3(p, *c), *y) / b).asinh(),
            Form::Parabola { c, y, f, .. } => dot3(sub3(p, *c), *y) / (2.0 * f),
            Form::Spline { .. } => {
                let l = &self.table;
                let near = |w: &[(f64, V3)]| seg_dist(p, w[0].1, w[1].1).0;
                let i = (0..l.len() - 1).min_by(|&i, &j| near(&l[i..i + 2]).total_cmp(&near(&l[j..j + 2]))).unwrap_or(0);
                let d = |t: f64| len3(sub3(self.eval(t).0, p));
                let (mut lo, mut hi) = (l[i.saturating_sub(1)].0, l[(i + 2).min(l.len() - 1)].0);
                let ends = (lo, hi);
                for _ in 0..int!(steps.bisection.local_param) {
                    let (m1, m2) = (lo + (hi - lo) / 3.0, hi - (hi - lo) / 3.0);
                    if d(m1) < d(m2) {
                        hi = m2;
                    } else {
                        lo = m1;
                    }
                }
                let t = [0.5 * (lo + hi), ends.0, ends.1].into_iter().min_by(|a, b| d(*a).total_cmp(&d(*b))).unwrap_or(lo);
                // both ends of a closed curve are one point
                if self.period.is_some() && t >= self.t1 { self.t0 } else { t }
            }
        }
    }

    pub fn normal(&self) -> Option<V3> {
        match &self.form {
            Form::Hyperbola { x, y, .. } | Form::Parabola { x, y, .. } => Some(cross3(*x, *y)),
            Form::Spline { .. } => None,
        }
    }

    /// parameters from ta to tb whose polyline stays within `sag` of the curve
    pub fn steps(&self, ta: f64, tb: f64, sag: f64) -> Vec<f64> {
        let mut cuts = vec![ta];
        if let Form::Spline { curve, .. } = &self.form {
            let per = self.period.unwrap_or(0.0);
            let turns: &[f64] = if self.period.is_some() { &[0.0, 1.0] } else { &[0.0] };
            let mut k: Vec<f64> = turns.iter().flat_map(|n| curve.breaks().into_iter().map(move |b| b + n * per)).filter(|b| *b > ta && *b < tb).collect();
            k.sort_by(f64::total_cmp);
            k.dedup();
            cuts.extend(k);
        }
        cuts.push(tb);
        let mut out = vec![ta];
        for w in cuts.windows(2) {
            let mut todo = vec![(w[0], w[1], 0)];
            while let Some((a, b, depth)) = todo.pop() {
                let (pa, pb) = (self.eval(a).0, self.eval(b).0);
                let off = [0.25, 0.5, 0.75].iter().map(|k| seg_dist(self.eval(a + (b - a) * k).0, pa, pb).0).fold(0.0, f64::max);
                if (off <= sag && depth >= 2) || depth >= int!(limit.most.local_steps) {
                    out.push(b);
                } else {
                    let m = 0.5 * (a + b);
                    todo.push((m, b, depth + 1));
                    todo.push((a, m, depth + 1));
                }
            }
        }
        out
    }

    /// the same curve (within 1e-7), and whether it runs the other way
    pub fn same(&self, o: &Free) -> Option<bool> {
        let near = |a: V3, b: V3, m: f64| len3(sub3(a, b)) <= m;
        let along = |a: V3, b: V3| len3(cross3(a, b)) < num!(angle.parallel.model);
        match (&self.form, &o.form) {
            (Form::Hyperbola { c, x, y, a, b }, Form::Hyperbola { c: c2, x: x2, y: y2, a: a2, b: b2 }) => {
                let ok = near(*c, *c2, num!(length.same_point.local)) && near(*x, *x2, num!(length.same_point.model)) && along(*y, *y2) && (a - a2).abs() <= num!(length.same_point.local) && (b - b2).abs() <= num!(length.same_point.local);
                ok.then(|| dot3(*y, *y2) < 0.0)
            }
            (Form::Parabola { c, x, y, f }, Form::Parabola { c: c2, x: x2, y: y2, f: f2 }) => {
                let ok = near(*c, *c2, num!(length.same_point.local)) && near(*x, *x2, num!(length.same_point.model)) && along(*y, *y2) && (f - f2).abs() <= num!(length.same_point.solids) * f.abs().max(1.0);
                ok.then(|| dot3(*y, *y2) < 0.0)
            }
            (Form::Spline { curve, .. }, Form::Spline { curve: c2, .. }) => (self.t0 == o.t0 && self.t1 == o.t1 && self.period == o.period && curve == c2).then_some(false),
            _ => None,
        }
    }

    /// the edge for the piece from parameter ta to tb
    pub fn edge(&self, from: VertexId, to: VertexId, ta: f64, tb: f64) -> Option<Edge> {
        Some(match &self.form {
            Form::Hyperbola { c, x, y, a, b } => Edge::Hyperbola { from, to, center: *c, axis: cross3(*x, *y), refdir: *x, a: *a, b: *b },
            Form::Parabola { c, x, y, f } => Edge::Parabola { from, to, apex: *c, axis: cross3(*x, *y), refdir: *x, focal: *f },
            Form::Spline { curve, meet } => {
                // a piece of a closed spline over its joint cannot be written as one range
                if tb > self.t1 + num!(param.range_end.boolean) * (self.t1 - self.t0) {
                    return None;
                }
                Edge::Spline { from, to, curve: curve.clone(), range: [ta, tb.min(self.t1)], meet: meet.clone() }
            }
        })
    }
}

/// the curve of an edge that is a hyperbola, a parabola or a spline, whether the edge runs
/// against it, and the parameters of its first and last point along the curve
pub fn free_of(e: &Edge, ends: (Vec3, Vec3)) -> Option<(Free, bool, f64, f64)> {
    let two = |form: Form| {
        let f = Free::new(form, None, f64::NEG_INFINITY, f64::INFINITY);
        let (a, b) = (f.param(ends.0), f.param(ends.1));
        (f, false, a, b)
    };
    match e {
        Edge::Hyperbola { center, axis, refdir, a, b, .. } => Some(two(Form::Hyperbola { c: *center, x: *refdir, y: cross3(*axis, *refdir), a: *a, b: *b })),
        Edge::Parabola { apex, axis, refdir, focal, .. } => Some(two(Form::Parabola { c: *apex, x: *refdir, y: cross3(*axis, *refdir), f: *focal })),
        Edge::Spline { from, to, curve, range, meet } => {
            let (t0, t1) = (range[0].min(range[1]), range[0].max(range[1]));
            let period = (from == to).then_some(t1 - t0);
            Some((Free::new(Form::Spline { curve: curve.clone(), meet: meet.clone() }, period, t0, t1), range[0] > range[1], t0, t1))
        }
        _ => None,
    }
}
