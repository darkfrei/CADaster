// block 11, part 2: geometry for the boolean with round faces. Curves (lines and conics),
// segments (a piece of a curve between two pool vertices), surfaces (plane, cylinder, cone) with
// a chart (x, y) in which the face is traced, and the internal face record with its loops as
// unwrapped polylines. Nothing here decides a boolean question by itself.

use crate::boolean_pool::{add3, frame, len3, scale3, seg_dist, unit3, Loc, Pool, V3};
use crate::geom::{cross3, dot3, sub3};
use crate::local_curve::Free;
use crate::model::Surface;
use crate::refusal::Refusal;
use std::cell::RefCell;
use std::collections::HashMap;
use std::f64::consts::TAU;
use std::rc::Rc;
use crate::plane;

/// largest distance between a curve and the polyline that stands for it in decisions
#[allow(dead_code)] pub const SAG: f64 = crate::numbers::DEFAULT.length.contact.round_sag;
/// a point nearer than this to a curved boundary cannot be told in from out by the polylines
#[allow(dead_code)] pub const AMB: f64 = crate::numbers::DEFAULT.length.contact.round_amb;

#[derive(Clone, Debug)]
pub enum Curve {
    /// p + t d, d a unit vector
    Line { p: V3, d: V3 },
    /// c + ex cos t + ey sin t, ex and ey square to each other (a circle when equally long)
    Conic { c: V3, ex: V3, ey: V3 },
    /// a hyperbola, a parabola or a spline (only made by local.rs)
    Free(Rc<Free>),
}

impl Curve {
    pub fn at(&self, t: f64) -> V3 {
        match self {
            Curve::Line { p, d } => add3(*p, scale3(*d, t)),
            Curve::Conic { c, ex, ey } => {
                let (s, k) = t.sin_cos();
                std::array::from_fn(|i| c[i] + ex[i] * k + ey[i] * s)
            }
            Curve::Free(f) => f.eval(t).0,
        }
    }
    pub fn deriv(&self, t: f64) -> V3 {
        match self {
            Curve::Line { d, .. } => *d,
            Curve::Conic { ex, ey, .. } => {
                let (s, k) = t.sin_cos();
                std::array::from_fn(|i| ey[i] * k - ex[i] * s)
            }
            Curve::Free(f) => f.eval(t).1,
        }
    }
    /// the parameter of a point of the curve (conic: in [0, 2 pi))
    pub fn param(&self, p: V3) -> f64 {
        match self {
            Curve::Line { p: p0, d } => dot3(sub3(p, *p0), *d),
            Curve::Conic { c, ex, ey } => {
                let q = sub3(p, *c);
                (dot3(q, *ey) / dot3(*ey, *ey)).atan2(dot3(q, *ex) / dot3(*ex, *ex)).rem_euclid(TAU)
            }
            Curve::Free(f) => f.param(p),
        }
    }
    pub fn closed(&self) -> bool {
        self.period().is_some()
    }
    /// after which length the parameter of a closed curve starts again
    pub fn period(&self) -> Option<f64> {
        match self {
            Curve::Line { .. } => None,
            Curve::Conic { .. } => Some(TAU),
            Curve::Free(f) => f.period,
        }
    }
    /// how far the parameter t lies beyond t0 along the curve
    pub fn beyond(&self, t: f64, t0: f64) -> f64 {
        match self.period() {
            None => t - t0,
            Some(p) => (t - t0).rem_euclid(p),
        }
    }
    pub fn amax(&self) -> f64 {
        match self {
            Curve::Line { .. } => 0.0,
            Curve::Conic { ex, ey, .. } => len3(*ex).max(len3(*ey)),
            Curve::Free(_) => 0.0,
        }
    }
    /// unit normal of the plane of a conic
    pub fn normal(&self) -> V3 {
        match self {
            Curve::Conic { ex, ey, .. } => unit3(cross3(*ex, *ey)).unwrap_or([0.0, 0.0, 1.0]),
            Curve::Line { d, .. } => *d,
            Curve::Free(f) => f.normal().and_then(unit3).unwrap_or([0.0, 0.0, 1.0]),
        }
    }
    pub fn is_circle(&self) -> bool {
        match self {
            Curve::Conic { ex, ey, .. } => (len3(*ex) - len3(*ey)).abs() <= num!(length.same_geometry.solids) * len3(*ex).max(1.0),
            Curve::Line { .. } | Curve::Free(_) => false,
        }
    }
}

/// a piece of a curve from vertex `a` to vertex `b` in the direction of growing parameter
/// (a line: t(a) < t(b); a conic: counter-clockwise about its normal; a == b is the whole
/// closed conic)
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Seg {
    pub curve: u32,
    pub a: u32,
    pub b: u32,
}

/// a directed use of a segment: (segment, walked backwards)
pub type Use = (Seg, bool);

pub struct Geo {
    pub pool: Pool,
    pub curves: Vec<Curve>,
    cache: RefCell<HashMap<Seg, Rc<Vec<V3>>>>,
    boxes: RefCell<HashMap<Seg, (V3, V3)>>,
    /// how far a point may lie off a curve it belongs to (a file's own looseness)
    pub tol: f64,
    // parameters of vertices on free curves, and of the points of their polylines
    pins: RefCell<HashMap<(u32, u32), f64>>,
    steps: RefCell<HashMap<Seg, Rc<Vec<f64>>>>,
}

impl Geo {
    pub fn new() -> Geo {
        Geo { pool: Pool::new(), curves: Vec::new(), cache: RefCell::new(HashMap::new()), boxes: RefCell::default(), tol: num!(length.same_point.model_find), pins: RefCell::default(), steps: RefCell::default() }
    }

    pub fn p(&self, v: u32) -> V3 {
        self.pool.pts[v as usize]
    }

    /// says where vertex `v` lies on the free curve `k`
    pub fn pin(&self, k: u32, v: u32, t: f64) {
        self.pins.borrow_mut().insert((k, v), t);
    }

    /// the parameter of vertex `v` on curve `k`
    pub fn param_of(&self, k: u32, v: u32) -> f64 {
        let c = &self.curves[k as usize];
        if !matches!(c, Curve::Free(_)) {
            return c.param(self.p(v));
        }
        if let Some(t) = self.pins.borrow().get(&(k, v)) {
            return *t;
        }
        let t = c.param(self.p(v));
        self.pin(k, v, t);
        t
    }

    /// the id of a curve equal to `c` (within 1e-7), and whether `c` runs the other way
    /// (a line against the stored direction, a conic about the opposite normal)
    pub fn intern(&mut self, c: Curve) -> (u32, bool) {
        for (k, e) in self.curves.iter().enumerate() {
            match (e, &c) {
                (Curve::Line { p, d }, Curve::Line { p: p2, d: d2 }) => {
                    let s = len3(cross3(*d, *d2));
                    let off = sub3(*p2, *p);
                    let perp = len3(sub3(off, scale3(*d, dot3(off, *d))));
                    if s < num!(length.same_geometry.solids) && perp <= num!(length.same_geometry.round) {
                        return (k as u32, dot3(*d, *d2) < 0.0);
                    }
                }
                (Curve::Conic { c: c1, ex: x1, ey: y1 }, Curve::Conic { c: c2, ex: x2, ey: y2 }) => {
                    if len3(sub3(*c1, *c2)) > num!(length.same_geometry.round) {
                        continue;
                    }
                    let (n1, n2) = (e.normal(), c.normal());
                    if len3(cross3(n1, n2)) > num!(angle.parallel.model) {
                        continue;
                    }
                    let (a1, b1, a2, b2) = (len3(*x1), len3(*y1), len3(*x2), len3(*y2));
                    if (a1 - a2).abs() > num!(length.same_geometry.round) || (b1 - b2).abs() > num!(length.same_geometry.round) {
                        continue;
                    }
                    if !e.is_circle() && len3(cross3(*x1, *x2)) > num!(angle.parallel.round_intern) * a1 * a2 {
                        continue;
                    }
                    let _ = (y1, y2);
                    return (k as u32, dot3(n1, n2) < 0.0);
                }
                (Curve::Free(f), Curve::Free(g)) => {
                    if let Some(flip) = f.same(g) {
                        return (k as u32, flip);
                    }
                }
                _ => {}
            }
        }
        self.curves.push(c);
        (self.curves.len() as u32 - 1, false)
    }

    /// a line segment between two vertices on curve `k` (normalised so that a is before b);
    /// true when the two were swapped
    pub fn line_seg(&self, k: u32, va: u32, vb: u32) -> (Seg, bool) {
        if self.param_of(k, va) <= self.param_of(k, vb) {
            (Seg { curve: k, a: va, b: vb }, false)
        } else {
            (Seg { curve: k, a: vb, b: va }, true)
        }
    }

    pub fn range(&self, s: Seg) -> (f64, f64) {
        let c = &self.curves[s.curve as usize];
        let t0 = self.param_of(s.curve, s.a);
        match c {
            Curve::Free(f) => {
                let t1 = self.param_of(s.curve, s.b);
                match f.period {
                    Some(p) if s.a == s.b || t1 <= t0 => (t0, t1 + p),
                    _ => (t0, t1),
                }
            }
            Curve::Line { .. } => (t0, c.param(self.p(s.b))),
            Curve::Conic { .. } => {
                if s.a == s.b {
                    (t0, t0 + TAU)
                } else {
                    let mut sw = (c.param(self.p(s.b)) - t0).rem_euclid(TAU);
                    if sw < num!(angle.full_turn.solids_on) {
                        sw = TAU;
                    }
                    (t0, t0 + sw)
                }
            }
        }
    }

    /// the point of the segment at parameter t (the two ends are the pool points)
    pub fn at(&self, s: Seg, t: f64) -> V3 {
        self.curves[s.curve as usize].at(t)
    }

    pub fn mid(&self, s: Seg) -> V3 {
        let (t0, t1) = self.range(s);
        self.at(s, 0.5 * (t0 + t1))
    }

    /// forward polyline, both ends exact
    pub fn poly(&self, s: Seg) -> Rc<Vec<V3>> {
        if let Some(p) = self.cache.borrow().get(&s) {
            return p.clone();
        }
        let c = &self.curves[s.curve as usize];
        let v = match c {
            Curve::Line { .. } => vec![self.p(s.a), self.p(s.b)],
            Curve::Free(f) => {
                let ts = self.steps_of(s, f);
                let mut v: Vec<V3> = ts.iter().map(|t| f.eval(*t).0).collect();
                let n = v.len();
                v[0] = self.p(s.a);
                v[n - 1] = self.p(s.b);
                v
            }
            Curve::Conic { .. } => {
                let (t0, t1) = self.range(s);
                let sw = t1 - t0;
                let amax = c.amax().max(num!(guard.division.mesh_bend));
                let dt = (8.0 * num!(length.contact.round_sag) / amax).sqrt();
                let n = ((sw / dt).ceil() as usize).clamp(int!(mesh.segments.round_poly), 40_000);
                let mut v = Vec::with_capacity(n + 1);
                v.push(self.p(s.a));
                for k in 1..n {
                    v.push(c.at(t0 + sw * k as f64 / n as f64));
                }
                v.push(self.p(s.b));
                v
            }
        };
        let rc = Rc::new(v);
        self.cache.borrow_mut().insert(s, rc.clone());
        rc
    }

    // the parameters of the polyline of a piece of a free curve
    fn steps_of(&self, s: Seg, f: &Free) -> Rc<Vec<f64>> {
        if let Some(t) = self.steps.borrow().get(&s) {
            return t.clone();
        }
        let (t0, t1) = self.range(s);
        let v = Rc::new(f.steps(t0, t1, num!(length.contact.round_sag)));
        self.steps.borrow_mut().insert(s, v.clone());
        v
    }

    pub fn tan_start(&self, s: Seg) -> V3 {
        let (t0, _) = self.range(s);
        self.curves[s.curve as usize].deriv(t0)
    }

    pub fn tan_end(&self, s: Seg) -> V3 {
        let (_, t1) = self.range(s);
        self.curves[s.curve as usize].deriv(t1)
    }

    /// distance of a point from the segment (a polyline for conics refined to 1e-12)
    pub fn dist(&self, s: Seg, q: V3) -> f64 {
        let c = &self.curves[s.curve as usize];
        match c {
            Curve::Line { .. } => seg_dist(q, self.p(s.a), self.p(s.b)).0,
            Curve::Free(f) => {
                let ts = self.steps_of(s, f);
                let poly = self.poly(s);
                let near = poly.windows(2).enumerate().map(|(i, w)| (i, seg_dist(q, w[0], w[1]).0)).min_by(|a, b| a.1.total_cmp(&b.1));
                let Some((i, far)) = near else { return f64::MAX };
                let ends = len3(sub3(self.p(s.a), q)).min(len3(sub3(self.p(s.b), q)));
                if far > num!(relative.factor_on_tolerance.round_dist) * num!(length.contact.round_sag) {
                    return far.min(ends);
                }
                let d = |t: f64| len3(sub3(f.eval(t).0, q));
                let (mut lo, mut hi) = (ts[i.saturating_sub(1)], ts[(i + 2).min(ts.len() - 1)]);
                for _ in 0..int!(steps.newton.round_dist) {
                    let (m1, m2) = (lo + (hi - lo) / 3.0, hi - (hi - lo) / 3.0);
                    if d(m1) < d(m2) {
                        hi = m2;
                    } else {
                        lo = m1;
                    }
                }
                d(0.5 * (lo + hi)).min(ends)
            }
            Curve::Conic { .. } => {
                let (t0, t1) = self.range(s);
                let sw = t1 - t0;
                let n = ((sw / TAU * 192.0).ceil() as usize).clamp(int!(samples.along.round_dist), 192);
                let f = |t: f64| len3(sub3(c.at(t), q));
                let mut best = (f64::MAX, t0);
                for k in 0..=n {
                    let t = t0 + sw * k as f64 / n as f64;
                    let d = f(t);
                    if d < best.0 {
                        best = (d, t);
                    }
                }
                let step = sw / n as f64;
                let (mut lo, mut hi) = ((best.1 - step).max(t0), (best.1 + step).min(t1));
                for _ in 0..int!(steps.newton.round_dist) {
                    let (m1, m2) = (lo + (hi - lo) / 3.0, hi - (hi - lo) / 3.0);
                    if f(m1) < f(m2) {
                        hi = m2;
                    } else {
                        lo = m1;
                    }
                }
                best.0.min(f(0.5 * (lo + hi))).min(len3(sub3(self.p(s.a), q))).min(len3(sub3(self.p(s.b), q)))
            }
        }
    }

    /// box of the segment (from its polyline, a hair larger)
    pub fn bbox(&self, s: Seg) -> (V3, V3) {
        if let Some(b) = self.boxes.borrow().get(&s) {
            return *b;
        }
        let b = self.bbox_new(s);
        self.boxes.borrow_mut().insert(s, b);
        b
    }

    fn bbox_new(&self, s: Seg) -> (V3, V3) {
        let mut lo = [f64::MAX; 3];
        let mut hi = [f64::MIN; 3];
        for p in self.poly(s).iter() {
            for k in 0..3 {
                lo[k] = lo[k].min(p[k]);
                hi[k] = hi[k].max(p[k]);
            }
        }
        (std::array::from_fn(|k| lo[k] - 2.0 * num!(length.margin.round_sag)), std::array::from_fn(|k| hi[k] + 2.0 * num!(length.margin.round_sag)))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Plane,
    Cyl,
    Cone,
}

/// a surface with its orientation. `a` is the unit normal of a plane (pointing out of the
/// body) or the unit axis of a cylinder / cone; `o` a point of the plane, a point of the
/// axis, or the apex; `th` the tangent of the half angle of a cone; `r` the radius of a
/// cylinder, or the reference radius that scales the x of the chart of a cone. The body
/// normal is the surface normal times `eps` (a plane: always the normal `a`).
#[derive(Clone, Debug)]
pub struct Surf {
    pub kind: Kind,
    pub o: V3,
    pub a: V3,
    pub r: f64,
    pub th: f64,
    pub eps: f64,
    pub u0: V3,
    pub v0: V3,
    pub src: Surface,
}

impl Surf {
    pub fn from_face(s: &Surface, outward: bool) -> Result<Surf, Refusal> {
        let eps = if outward { 1.0 } else { -1.0 };
        match s {
            Surface::Plane { origin, normal } => {
                let a = unit3(*normal).ok_or(Refusal::NotFinite)?;
                let (u0, v0) = frame(a);
                Ok(Surf { kind: Kind::Plane, o: *origin, a, r: 0.0, th: 0.0, eps: 1.0, u0, v0, src: s.clone() })
            }
            Surface::Cylinder { origin, axis, radius } => {
                let a = unit3(*axis).ok_or(Refusal::NotFinite)?;
                if !(*radius > 0.0) || !radius.is_finite() {
                    return Err(Refusal::Unsupported);
                }
                let (u0, v0) = frame(a);
                Ok(Surf { kind: Kind::Cyl, o: *origin, a, r: *radius, th: 0.0, eps, u0, v0, src: s.clone() })
            }
            Surface::Cone { origin, axis, radius, half_angle } => {
                let a = unit3(*axis).ok_or(Refusal::NotFinite)?;
                if !(*radius > 0.0) || !(*half_angle > 0.0) || !radius.is_finite() {
                    return Err(Refusal::Unsupported);
                }
                let th = half_angle.tan();
                let apex = add3(*origin, scale3(a, -radius / th));
                let (u0, v0) = frame(a);
                Ok(Surf { kind: Kind::Cone, o: apex, a, r: *radius, th, eps, u0, v0, src: s.clone() })
            }
            Surface::Screw { .. } | Surface::Sphere { .. } | Surface::Torus { .. } | Surface::Spline(_) => Err(Refusal::Unsupported),
        }
    }

    /// the same surface with the body on the other side
    pub fn flipped(&self) -> Surf {
        let mut s = self.clone();
        match self.kind {
            Kind::Plane => {
                s.a = scale3(self.a, -1.0);
                let (u0, v0) = frame(s.a);
                s.u0 = u0;
                s.v0 = v0;
            }
            _ => s.eps = -self.eps,
        }
        s
    }

    /// the model surface and its `outward` flag
    pub fn to_model(&self) -> (Surface, bool) {
        match (&self.src, self.kind) {
            (Surface::Plane { origin, .. }, Kind::Plane) => (Surface::Plane { origin: *origin, normal: self.a }, true),
            (s, _) => (s.clone(), self.eps > 0.0),
        }
    }

    pub fn period(&self) -> Option<f64> {
        match self.kind {
            Kind::Plane => None,
            _ => Some(TAU * self.r),
        }
    }

    /// signed distance-like function that is zero on the surface
    pub fn g(&self, p: V3) -> f64 {
        let q = sub3(p, self.o);
        match self.kind {
            Kind::Plane => dot3(q, self.a),
            Kind::Cyl => {
                let z = dot3(q, self.a);
                let perp = std::array::from_fn(|i| q[i] - z * self.a[i]);
                len3(perp) - self.r
            }
            Kind::Cone => {
                let z = dot3(q, self.a);
                let perp = std::array::from_fn(|i| q[i] - z * self.a[i]);
                (len3(perp) - z * self.th) / (1.0 + self.th * self.th).sqrt()
            }
        }
    }

    /// is the point on the right sheet of a cone (always true for the others)
    pub fn on_sheet(&self, p: V3) -> bool {
        match self.kind {
            Kind::Cone => dot3(sub3(p, self.o), self.a) > 0.0,
            _ => true,
        }
    }


    /// the chart of a point of the surface; x is unwrapped by the caller
    pub fn chart(&self, p: V3) -> [f64; 2] {
        let q = sub3(p, self.o);
        match self.kind {
            Kind::Plane => [dot3(q, self.u0), dot3(q, self.v0)],
            _ => {
                let phi = dot3(q, self.v0).atan2(dot3(q, self.u0));
                [self.eps * self.r * phi, dot3(q, self.a)]
            }
        }
    }

    pub fn unchart(&self, c: [f64; 2]) -> V3 {
        match self.kind {
            Kind::Plane => std::array::from_fn(|i| self.o[i] + self.u0[i] * c[0] + self.v0[i] * c[1]),
            _ => {
                let phi = self.eps * c[0] / self.r;
                let (s, k) = phi.sin_cos();
                let rho = if self.kind == Kind::Cyl { self.r } else { c[1] * self.th };
                std::array::from_fn(|i| self.o[i] + self.a[i] * c[1] + rho * (self.u0[i] * k + self.v0[i] * s))
            }
        }
    }

    /// the unit normal of the body at a point of the surface
    pub fn normal_at(&self, p: V3) -> V3 {
        if self.kind == Kind::Plane {
            return self.a;
        }
        let q = sub3(p, self.o);
        let z = dot3(q, self.a);
        let perp: V3 = std::array::from_fn(|i| q[i] - z * self.a[i]);
        let l = len3(perp).max(num!(guard.division.mesh));
        let k = if self.kind == Kind::Cone { 1.0 / (1.0 + self.th * self.th).sqrt() } else { 1.0 };
        std::array::from_fn(|i| self.eps * k * (perp[i] / l - self.th * self.a[i]))
    }

    /// the image in the chart of a tangent vector at a point of the surface
    pub fn dir(&self, p: V3, t: V3) -> [f64; 2] {
        match self.kind {
            Kind::Plane => [dot3(t, self.u0), dot3(t, self.v0)],
            _ => {
                let q = sub3(p, self.o);
                let z = dot3(q, self.a);
                let perp: V3 = std::array::from_fn(|i| q[i] - z * self.a[i]);
                let rl = len3(perp).max(num!(guard.division.window));
                let w = cross3(self.a, scale3(perp, 1.0 / rl));
                [self.eps * self.r * dot3(t, w) / rl, dot3(t, self.a)]
            }
        }
    }

    /// parameters t of the points p + t d on the surface, with the discriminant scale (small
    /// when the ray only grazes the surface); None when the ray is parallel to a plane
    pub fn ray(&self, p: V3, d: V3) -> Option<(Vec<f64>, f64)> {
        let q = sub3(p, self.o);
        match self.kind {
            Kind::Plane => {
                let den = dot3(self.a, d);
                if den.abs() < num!(relative.degenerate.round) {
                    return None;
                }
                Some((vec![-dot3(self.a, q) / den], 1.0))
            }
            _ => {
                let (qa, da) = (dot3(q, self.a), dot3(d, self.a));
                let qp: V3 = std::array::from_fn(|i| q[i] - qa * self.a[i]);
                let dp: V3 = std::array::from_fn(|i| d[i] - da * self.a[i]);
                let (a2, b2, c2) = if self.kind == Kind::Cyl {
                    (dot3(dp, dp), 2.0 * dot3(qp, dp), dot3(qp, qp) - self.r * self.r)
                } else {
                    let k = self.th * self.th;
                    (dot3(dp, dp) - k * da * da, 2.0 * (dot3(qp, dp) - k * qa * da), dot3(qp, qp) - k * qa * qa)
                };
                let scale = (a2.abs() + b2.abs() + c2.abs()).max(num!(guard.division.mesh));
                let mut out = Vec::new();
                let disc;
                if a2.abs() < num!(relative.degenerate.round) * scale {
                    if b2.abs() < num!(relative.degenerate.round) * scale {
                        return None;
                    }
                    out.push(-c2 / b2);
                    disc = 1.0;
                } else {
                    let dd = b2 * b2 - 4.0 * a2 * c2;
                    disc = dd / (b2 * b2 + 4.0 * (a2 * c2).abs()).max(num!(guard.division.mesh));
                    if dd >= 0.0 {
                        let sq = dd.sqrt();
                        let qq = -0.5 * (b2 + if b2 >= 0.0 { sq } else { -sq });
                        out.push(qq / a2);
                        if qq != 0.0 {
                            out.push(c2 / qq);
                        }
                    }
                }
                if self.kind == Kind::Cone {
                    out.retain(|&t| qa + t * da > 0.0);
                }
                Some((out, disc))
            }
        }
    }
}

/// is an unwrapped chart polyline pair of loops: points and the number of turns of its closing
#[derive(Clone, Debug)]
pub struct Poly {
    pub pts: Vec<[f64; 2]>,
    pub nu: i32,
    // the box outside which the loop adds nothing to `winding`: x from, to, y from, to
    pub span: [f64; 4],
}

impl Poly {
    pub fn area(&self) -> f64 {
        let n = self.pts.len();
        let mut s = 0.0;
        for i in 0..n {
            let (a, b) = (self.pts[i], self.pts[(i + 1) % n]);
            s += plane::cross(a, b);
        }
        0.5 * s
    }
}

// a hair larger than the points; a loop round the axis counts for all that lies below it
fn span_of(pts: &[[f64; 2]], nu: i32) -> [f64; 4] {
    let mut b = [f64::MAX, f64::MIN, f64::MAX, f64::MIN];
    for p in pts {
        b = [b[0].min(p[0]), b[1].max(p[0]), b[2].min(p[1]), b[3].max(p[1])];
    }
    [b[0] - num!(param.inside.round_mesh_cyl_general), b[1] + num!(param.inside.round_mesh_cyl_general), if nu == 0 { b[2] - num!(param.inside.round_mesh_cyl_general) } else { f64::NEG_INFINITY }, b[3] + num!(param.inside.round_mesh_cyl_general)]
}

/// the unwrapped chart polyline of a loop of directed segments
pub fn loop_poly(geo: &Geo, surf: &Surf, l: &[Use]) -> Poly {
    let period = surf.period();
    let mut pts: Vec<[f64; 2]> = Vec::new();
    let mut first: Option<[f64; 2]> = None;
    let unwrap = |c: [f64; 2], pts: &mut Vec<[f64; 2]>| {
        let mut c = c;
        if let (Some(p), Some(per)) = (pts.last(), period) {
            c[0] += per * ((p[0] - c[0]) / per).round();
        }
        pts.push(c);
    };
    for &(s, back) in l {
        let poly = geo.poly(s);
        let n = poly.len();
        let idx: Vec<usize> = if back { (1..n).rev().collect() } else { (0..n - 1).collect() };
        for i in idx {
            let c = surf.chart(poly[i]);
            if first.is_none() {
                first = Some(c);
            }
            unwrap(c, &mut pts);
        }
    }
    let mut nu = 0;
    if let (Some(f), Some(per), Some(last)) = (first, period, pts.last()) {
        let close = f[0] + per * ((last[0] - f[0]) / per).round();
        nu = ((close - f[0]) / per).round() as i32;
    }
    let span = span_of(&pts, nu);
    Poly { pts, nu, span }
}

/// the winding-like count of the upward ray from q against the loops, all translates of the
/// periodic ones included: a point inside material (the loops keep it on their left) gives 1
pub fn winding(polys: &[&Poly], period: Option<f64>, q: [f64; 2]) -> i32 {
    // the query moves a hair to the right, so that a query exactly on the x of a vertex
    // (a seam, where the ends of a wrapping loop meet only up to rounding) never falls into a gap
    let q = [q[0] + num!(march.nudge.round_winding), q[1]];
    let mut total = 0;
    for pl in polys {
        let n = pl.pts.len();
        if n < 2 {
            continue;
        }
        // above the loop, or beside it, nothing is crossed; below a closed loop the crossings cancel
        if q[1] < pl.span[2] || q[1] > pl.span[3] || (period.is_none() && (q[0] < pl.span[0] || q[0] > pl.span[1])) {
            continue;
        }
        let shift = pl.nu as f64 * period.unwrap_or(0.0);
        for i in 0..n {
            let a = pl.pts[i];
            let mut b = pl.pts[(i + 1) % n];
            if i + 1 == n {
                b[0] += shift;
            }
            if a[0] == b[0] {
                continue;
            }
            let (xl, xh) = (a[0].min(b[0]), a[0].max(b[0]));
            let (k0, k1) = match period {
                Some(p) => (((q[0] - xh) / p).floor() as i64, ((q[0] - xl) / p).floor() as i64 + 1),
                None => (0, 0),
            };
            for k in k0..=k1 {
                let off = k as f64 * period.unwrap_or(0.0);
                let right = a[0] < b[0];
                let hit = if right { a[0] + off <= q[0] && q[0] < b[0] + off } else { b[0] + off <= q[0] && q[0] < a[0] + off };
                if !hit {
                    continue;
                }
                let y = a[1] + (q[0] - off - a[0]) * (b[1] - a[1]) / (b[0] - a[0]);
                if y > q[1] {
                    total += if right { -1 } else { 1 };
                }
            }
        }
    }
    total
}

/// a face with its surface and loops of directed segments (outer first), and the cached box
/// and unwrapped loops
#[derive(Clone)]
pub struct RFace {
    pub surf: Surf,
    pub loops: Vec<Vec<Use>>,
    pub polys: Vec<Poly>,
    pub lo: V3,
    pub hi: V3,
    /// a cone face that ends in its tip (only made by local.rs)
    pub tip: bool,
    /// cusps of the outline are allowed (only set by local.rs)
    pub eased: bool,
    /// how far the file's edges lie off this face (0: exact)
    pub loose: f64,
}

impl RFace {
    pub fn new(geo: &Geo, surf: Surf, loops: Vec<Vec<Use>>) -> RFace {
        let polys: Vec<Poly> = loops.iter().map(|l| loop_poly(geo, &surf, l)).collect();
        let mut lo = [f64::MAX; 3];
        let mut hi = [f64::MIN; 3];
        for l in &loops {
            for &(s, _) in l {
                let (a, b) = geo.bbox(s);
                for k in 0..3 {
                    lo[k] = lo[k].min(a[k]);
                    hi[k] = hi[k].max(b[k]);
                }
            }
        }
        RFace { surf, loops, polys, lo, hi, tip: false, eased: false, loose: 0.0 }
    }

    pub fn segs(&self) -> impl Iterator<Item = Seg> + '_ {
        self.loops.iter().flatten().map(|&(s, _)| s)
    }

    pub fn in_box(&self, p: V3, m: f64) -> bool {
        (0..3).all(|k| p[k] >= self.lo[k] - m && p[k] <= self.hi[k] + m)
    }

    /// where a point of the surface lies against the face. On: within SNAP of a boundary
    /// segment. Touching: nearer to the boundary than the polylines can tell.
    pub fn locate(&self, geo: &Geo, p: V3) -> Result<Loc, Refusal> {
        self.locate_by(geo, p, num!(length.same_point.boolean_snap), num!(length.contact.boolean_band))
    }

    /// the same for a place in the middle of a piece: it is judged finer than two things are joined (a strip may be no wider than the
    /// precision of zero, and its middle lies half of that from its edges)
    pub fn locate_sample(&self, geo: &Geo, p: V3) -> Result<Loc, Refusal> {
        self.locate_by(geo, p, num!(length.same_point.boolean_sample), num!(length.contact.boolean_sample))
    }

    fn locate_by(&self, geo: &Geo, p: V3, snap: f64, band: f64) -> Result<Loc, Refusal> {
        if !self.in_box(p, num!(length.margin.boolean_band)) {
            return Ok(Loc::Out);
        }
        for &(s, _) in self.loops.iter().flatten() {
            let (a, b) = geo.bbox(s);
            if (0..3).any(|k| p[k] < a[k] - num!(length.contact.round_amb) - self.loose || p[k] > b[k] + num!(length.contact.round_amb) + self.loose) {
                continue;
            }
            let d = geo.dist(s, p);
            if d <= snap {
                return Ok(Loc::On);
            }
            let line = matches!(geo.curves[s.curve as usize], Curve::Line { .. });
            if d <= band || (!line && d <= num!(length.contact.round_amb)) || (self.loose > 0.0 && d <= num!(relative.factor_on_tolerance.round_same_surf) * self.loose) {
                return Err(Refusal::Touching);
            }
        }
        let q = self.surf.chart(p);
        let refs: Vec<&Poly> = self.polys.iter().collect();
        Ok(if winding(&refs, self.surf.period(), q) == 1 { Loc::In } else { Loc::Out })
    }
}
