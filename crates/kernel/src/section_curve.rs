// a side of a vase's section that is a curve (spline, ellipse, parabola, conic): what twist.rs and vase_mesh.rs ask of it. A line and an arc
// moved inwards are a line and an arc again; a curve is not. So a moved side is kept as what it is: the curve scaled by k and moved by d
// along its own normal, `k C(u) + d N(u)`, N to the left. That is linear in k and d like the rest of a vase, and exact; only the walls inside
// are splines that follow it within the tolerance (`followed`). Outside the wall is the curve itself.

use crate::curved::{parts, Kind, Part, Strand};
use crate::geom::dist;
use crate::outline::Outline;
use crate::refusal::Refusal;
use crate::span::Span;
use crate::spline::{gauss, SplineCurve};
use std::sync::Arc;

type P2 = [f64; 2];

/// pieces of the table of lengths for every span
#[allow(dead_code)] const STEPS: usize = crate::numbers::DEFAULT.samples.along.solids_steps as usize;

#[derive(Debug)]
pub(crate) struct Curve {
    /// the curve as one spline in the plane, and its pieces between its knots
    pub spline: SplineCurve,
    strand: Strand,
    knots: Vec<f64>,
    spans: Vec<Span>,
    // (parameter, length up to there, point)
    table: Vec<(f64, f64, P2)>,
}

/// a side: the curve scaled by k and moved by d to its left, between two parameters
#[derive(Clone, Debug)]
pub(crate) struct Bend {
    pub c: Arc<Curve>,
    pub k: f64,
    pub d: f64,
    pub r: P2,
}

/// point, unit tangent, speed, and how fast the tangent turns, by the parameter
struct Here {
    p: P2,
    t: P2,
    s: f64,
    g: f64,
}

impl Curve {
    fn new(s: &Strand) -> Result<Curve, Refusal> {
        let spline = s.curve()?;
        let knots = spline.knots.clone();
        let n = knots.len() - 1;
        let spans = if spline.degree == 2 {
            let (p, w) = (|i: usize| [spline.points[i][0], spline.points[i][1]], |i: usize| spline.weights.as_ref().map_or(1.0, |w| w[i]));
            (0..n).map(|k| Span { degree: 2, p: [p(2 * k), p(2 * k + 1), p(2 * k + 2), [0.0; 2]], w: [w(2 * k), w(2 * k + 1), w(2 * k + 2), 1.0] }).collect()
        } else {
            s.spans.clone()
        };
        let mut c = Curve { spline, strand: s.clone(), knots, spans, table: vec![] };
        if c.spans.len() != n {
            return Err(Refusal::Unsupported);
        }
        let rule = gauss(8);
        let mut l = 0.0;
        c.table.push((c.knots[0], 0.0, c.spans[0].start()));
        for i in 0..n {
            let h = (c.knots[i + 1] - c.knots[i]) / int!(samples.along.solids_steps, usize) as f64;
            for k in 0..int!(samples.along.solids_steps, usize) {
                let a = c.knots[i] + h * k as f64;
                l += rule.iter().map(|(x, w)| w * c.here(a + 0.5 * h * (1.0 + x)).s).sum::<f64>() * 0.5 * h;
                let u = if k + 1 == int!(samples.along.solids_steps, usize) { c.knots[i + 1] } else { a + h };
                c.table.push((u, l, c.here(u).p));
            }
        }
        Ok(c)
    }

    fn piece(&self, u: f64) -> (usize, f64) {
        let i = self.knots.partition_point(|k| *k <= u).clamp(1, self.spans.len()) - 1;
        (i, self.knots[i + 1] - self.knots[i])
    }

    // the derivatives in the piece i (at a knot: of that side)
    fn jet_in(&self, i: usize, u: f64) -> [P2; 3] {
        let h = self.knots[i + 1] - self.knots[i];
        let [p, d, e] = self.spans[i].jet((u - self.knots[i]) / h);
        [p, d.map(|x| x / h), e.map(|x| x / h / h)]
    }

    fn here(&self, u: f64) -> Here {
        let [p, d, e] = self.jet_in(self.piece(u).0, u);
        let s = d[0].hypot(d[1]).max(num!(guard.division.solids_at));
        Here { p, t: [d[0] / s, d[1] / s], s, g: (d[0] * e[1] - d[1] * e[0]) / (s * s) }
    }

    // the length up to u
    fn length(&self, u: f64) -> f64 {
        let i = self.table.partition_point(|t| t.0 <= u).clamp(1, self.table.len() - 1);
        let (a, b) = (self.table[i - 1], self.table[i]);
        a.1 + (b.1 - a.1) * ((u - a.0) / (b.0 - a.0))
    }

    // the place of a length (as exactly as a net of points needs it: the point itself is always on the curve)
    fn reached(&self, l: f64) -> f64 {
        let i = self.table.partition_point(|t| t.1 <= l).clamp(1, self.table.len() - 1);
        let (a, b) = (self.table[i - 1], self.table[i]);
        a.0 + (b.0 - a.0) * ((l - a.1) / (b.1 - a.1)).clamp(0.0, 1.0)
    }
}

impl Bend {
    fn whole(c: Curve) -> Bend {
        let r = [c.knots[0], c.knots[c.knots.len() - 1]];
        Bend { c: Arc::new(c), k: 1.0, d: 0.0, r }
    }

    fn param(&self, x: f64) -> f64 {
        if x <= 0.0 || x >= 1.0 {
            return self.r[usize::from(x >= 1.0)];
        }
        let (a, b) = (self.c.length(self.r[0]), self.c.length(self.r[1]));
        self.c.reached(a + (b - a) * x).clamp(self.r[0], self.r[1])
    }

    fn part(&self, u: f64) -> f64 {
        let (a, b) = (self.c.length(self.r[0]), self.c.length(self.r[1]));
        ((self.c.length(u) - a) / (b - a)).clamp(0.0, 1.0)
    }

    fn put(&self, h: &Here) -> P2 {
        [self.k * h.p[0] - self.d * h.t[1], self.k * h.p[1] + self.d * h.t[0]]
    }

    /// the point at the parameter, and its derivative
    pub fn walk(&self, u: f64) -> (P2, P2) {
        let h = self.c.here(u);
        let v = self.k * h.s - self.d * h.g;
        (self.put(&h), [v * h.t[0], v * h.t[1]])
    }

    /// at the part x of its length
    pub fn at(&self, x: f64) -> P2 {
        self.put(&self.c.here(self.param(x)))
    }

    pub fn way(&self, x: f64) -> P2 {
        self.c.here(self.param(x)).t
    }

    /// the curvature of the scaled curve before it is moved
    pub fn bend(&self, x: f64) -> f64 {
        let h = self.c.here(self.param(x));
        h.g / h.s / self.k
    }

    /// the length of the scaled curve before it is moved
    pub fn length(&self) -> f64 {
        self.k * (self.c.length(self.r[1]) - self.c.length(self.r[0]))
    }

    /// another scale and shift
    pub fn with(&self, k: f64, d: f64) -> Bend {
        Bend { k, d, ..self.clone() }
    }

    /// the distance of the nearest place, and its part of the way
    pub fn nearest(&self, p: P2) -> (f64, f64) {
        let q = [p[0] / self.k, p[1] / self.k];
        let t = &self.c.table;
        let (i, j) = (t.partition_point(|x| x.0 < self.r[0]), t.partition_point(|x| x.0 <= self.r[1]));
        let far = |p: P2| (p[0] - q[0]).powi(2) + (p[1] - q[1]).powi(2);
        let mut best = (f64::INFINITY, self.r[0]);
        for x in &t[i..j.max(i)] {
            let d = far(x.2);
            if d < best.0 {
                best = (d, x.0);
            }
        }
        // (the foot on the curve is the foot on the moved curve)
        let mut u = best.1;
        for _ in 0..int!(steps.retries.solids_nearest) {
            let h = self.c.here(u);
            let d = [q[0] - h.p[0], q[1] - h.p[1]];
            let along = d[0] * h.t[0] + d[1] * h.t[1];
            let slope = h.s - h.g * (d[1] * h.t[0] - d[0] * h.t[1]);
            let to = (u + if slope > num!(march.step.solids_nearest) * h.s { along / slope } else { along / h.s }).clamp(self.r[0], self.r[1]);
            let gone = (to - u).abs();
            u = to;
            if gone < num!(iterate.param_still.solids_nearest) * (self.r[1] - self.r[0]) {
                break;
            }
        }
        (dist(self.put(&self.c.here(u)), p), self.part(u))
    }

    // the breaks between the ends
    fn cuts(&self) -> Vec<f64> {
        let e = num!(param.difference_step.solids_cuts) * (self.r[1] - self.r[0]);
        std::iter::once(self.r[0]).chain(self.c.knots.iter().copied().filter(|k| *k > self.r[0] + e && *k < self.r[1] - e)).chain([self.r[1]]).collect()
    }

    fn integral(&self, f: &dyn Fn(f64) -> f64) -> f64 {
        let rule = gauss(10);
        self.cuts().windows(2).map(|w| {
            let h = (w[1] - w[0]) / 8.0;
            (0..8).map(|k| rule.iter().map(|(x, g)| g * f(w[0] + h * (k as f64 + 0.5 + 0.5 * x))).sum::<f64>()).sum::<f64>() * 0.5 * h
        }).sum()
    }

    /// what it adds to the area over that of its chord; its length as it stands; how far it turns
    pub fn sums(&self) -> [f64; 3] {
        let (p, q) = (self.walk(self.r[0]).0, self.walk(self.r[1]).0);
        let area = self.integral(&|u| { let (p, v) = self.walk(u); 0.5 * (p[0] * v[1] - v[0] * p[1]) });
        [area - 0.5 * (p[0] * q[1] - q[0] * p[1]), self.integral(&|u| { let v = self.walk(u).1; v[0].hypot(v[1]) }), self.integral(&|u| self.c.here(u).g)]
    }

    /// can it move `d` further to its left without folding: the distance is less than its smallest radius on that side
    pub fn holds(&self, d: f64) -> bool {
        let e = self.d + d;
        self.c.table.iter().filter(|t| t.0 >= self.r[0] && t.0 <= self.r[1]).all(|t| { let h = self.c.here(t.0); self.k * h.s - e * h.g > num!(relative.result_check.solids_holds) * self.k * h.s })
    }

    /// places on it, as fine as its table
    pub fn places(&self) -> impl Iterator<Item = f64> + '_ {
        self.c.table.iter().map(|t| t.0).filter(|u| *u >= self.r[0] && *u <= self.r[1]).map(|u| self.part(u))
    }

    /// the spans and knots of its curve turned and scaled by (x, y) -> (a x - b y, b x + a y)
    pub fn strand(&self, a: f64, b: f64) -> Strand {
        Strand { spans: self.c.strand.spans.iter().map(|s| s.mapped(|p| [a * p[0] - b * p[1], b * p[0] + a * p[1]])).collect() }
    }

    /// `C` and `N` between the ends as splines of degree 5 with the same knots (without a jump of the slope): control points of both, and how
    /// far `far C + wide N` is off at most. None: they do not come within `tol`
    pub fn followed(&self, far: f64, wide: f64, tol: f64) -> Option<Followed> {
        let c = &self.c;
        // C and N with two derivatives, in the piece that holds `near`
        let jet = |u: f64, near: f64| -> [[f64; 4]; 3] {
            let i = c.piece(near).0;
            let [p, v, a] = c.jet_in(i, u);
            // (the third derivative by the second beside: the pieces are smooth functions also a little beyond their ends)
            let e = num!(param.difference_step.solids_followed) * (c.knots[i + 1] - c.knots[i]);
            let (x, y) = (c.jet_in(i, u - e)[2], c.jet_in(i, u + e)[2]);
            let j = [(y[0] - x[0]) / (2.0 * e), (y[1] - x[1]) / (2.0 * e)];
            let s2 = v[0] * v[0] + v[1] * v[1];
            let s = s2.sqrt();
            let t = [v[0] / s, v[1] / s];
            let cross = |a: P2, b: P2| a[0] * b[1] - a[1] * b[0];
            let g = cross(v, a) / s2;
            let g1 = cross(v, j) / s2 - 2.0 * g * (v[0] * a[0] + v[1] * a[1]) / s2;
            let n = [-t[1], t[0]];
            [[p[0], p[1], n[0], n[1]], [v[0], v[1], -g * t[0], -g * t[1]], [a[0], a[1], -g1 * t[0] - g * g * n[0], -g1 * t[1] - g * g * n[1]]]
        };
        let mut cuts = self.cuts();
        let mut nets: Vec<[[f64; 4]; 6]> = vec![];
        let (mut i, mut error) = (0, 0.0f64);
        while i + 1 < cuts.len() {
            let (a, b) = (cuts[i], cuts[i + 1]);
            let (h, mid) = (b - a, 0.5 * (a + b));
            let (f, g) = (jet(a, mid), jet(b, mid));
            let of = |x: &dyn Fn(usize) -> f64| -> [f64; 4] { std::array::from_fn(x) };
            let net = [
                f[0],
                of(&|k| f[0][k] + h * f[1][k] / 5.0),
                of(&|k| f[0][k] + 0.4 * h * f[1][k] + h * h * f[2][k] / 20.0),
                of(&|k| g[0][k] - 0.4 * h * g[1][k] + h * h * g[2][k] / 20.0),
                of(&|k| g[0][k] - h * g[1][k] / 5.0),
                g[0],
            ];
            let mut worst = 0.0f64;
            for m in 1..int!(samples.along.solids_followed) {
                let t = f64::from(m) / 12.0;
                let mut q = net;
                for r in 1..int!(samples.along.solids_fitted) {
                    for x in 0..int!(samples.along.solids_fitted, usize) - r {
                        q[x] = of(&|k| q[x][k] + t * (q[x + 1][k] - q[x][k]));
                    }
                }
                let w = c.here(a + h * t);
                worst = worst.max(far * (q[0][0] - w.p[0]).hypot(q[0][1] - w.p[1]) + wide * (q[0][2] + w.t[1]).hypot(q[0][3] - w.t[0]));
            }
            if worst <= num!(mesh.heuristic.solids_followed) * tol {
                error = error.max(worst / num!(mesh.heuristic.solids_followed));
                nets.push(net);
                i += 1;
            } else {
                if cuts.len() > int!(limit.most.solids_followed) {
                    return None;
                }
                cuts.insert(i + 1, mid);
            }
        }
        let m = nets.len();
        let q: Vec<[f64; 4]> = [nets[0][0]].into_iter().chain(nets.iter().flat_map(|n| n[1..5].to_vec())).chain([nets[m - 1][5]]).collect();
        Some(Followed { c: q.iter().map(|q| [q[0], q[1]]).collect(), n: q.iter().map(|q| [q[2], q[3]]).collect(), mults: (0..=m).map(|i| if i == 0 || i == m { 6 } else { 4 }).collect(), knots: cuts, error })
    }
}

/// see `Bend::followed`; degree 5
pub(crate) struct Followed {
    pub c: Vec<P2>,
    pub n: Vec<P2>,
    pub knots: Vec<f64>,
    pub mults: Vec<usize>,
    pub error: f64,
}

/// one side of an outline with curves, counter-clockwise round it
pub(crate) enum Way {
    Line(P2, P2),
    Arc { p: P2, q: P2, c: P2, r: f64, from: f64, sweep: f64 },
    Curve { p: P2, q: P2, bend: Bend },
}

/// the sides of an outline with a curve, one for every curve that runs on smoothly; checked
pub(crate) fn ways(o: &Outline) -> Result<Vec<Way>, Refusal> {
    parts(o, true)?
        .iter()
        .map(|s: &Part| {
            Ok(match &s.kind {
                Kind::Line => Way::Line(s.from, s.to),
                Kind::Arc(c, ccw) => {
                    let (sweep, r) = crate::loft_match::sweep_of(s, *c, *ccw);
                    Way::Arc { p: s.from, q: s.to, c: *c, r, from: (s.from[1] - c[1]).atan2(s.from[0] - c[0]), sweep: if *ccw { sweep } else { -sweep } }
                }
                Kind::Curve(c) => Way::Curve { p: s.from, q: s.to, bend: Bend::whole(Curve::new(c)?) },
            })
        })
        .collect()
}
