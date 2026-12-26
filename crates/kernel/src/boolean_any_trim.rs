// the general boolean, second part (docs/research-boolean-any.md, 1 to 3): a face laid flat with its outline, where an
// edge goes through a face, and the curve in which two surfaces meet, from end to end and as an edge of the model.

use crate::boolean_any::*;
use crate::boolean_pool::{add3, len3, scale3, seg_dist, unit3};
use crate::fillet_general_fit::{curve, sites};
use crate::fillet_general_path::solve3;
use crate::geom::{cross3, dot3, sub3};
use crate::local::{words, Stop};
use crate::model::*;
use crate::refusal::Refusal;
use crate::sphere_torus::{frame, spread, EdgeCurve};
use crate::spline::SplineCurve;
use crate::spline_surface::Patch;
use std::f64::consts::TAU;

// ---------------------------------------------------------------------------------------
// a face with its surface, laid flat

#[derive(Clone, Copy)]
pub(crate) enum Flat {
    Plane { o: Vec3, x: Vec3, y: Vec3 },
    /// round an axis: (angle, height)
    Turn { o: Vec3, x: Vec3, y: Vec3, z: Vec3 },
    /// a ball seen from its point o + r z
    Ball { o: Vec3, x: Vec3, y: Vec3, z: Vec3, r: f64 },
    /// a torus: (angle about the axis, angle about the tube)
    Ring { o: Vec3, x: Vec3, y: Vec3, z: Vec3, major: f64 },
    /// the parameters of a spline surface
    Net,
}

// what a face knows about a point: its distance (above 0 outside the body), the body's normal at the foot, the place
// of the foot in the flat picture, and the distance from the foot
pub(crate) struct Foot {
    pub d: f64,
    pub n: Vec3,
    pub uv: P2,
    pub far: f64,
}

// one use of an edge in a loop: points along the edge (in its own direction) with their places
pub(crate) struct Rim {
    pub edge: u32,
    pub rev: bool,
    pub ts: Vec<f64>,
    pub ps: Vec<Vec3>,
    pub uv: Vec<P2>,
}

pub(crate) struct Skin<'a> {
    pub surface: &'a Surface,
    pub side: f64,
    pub flat: Flat,
    pub patch: Option<Patch<'a>>,
    /// places all over a spline surface, from which the foot of a point is looked for
    pub grid: Vec<(P2, Vec3)>,
    pub round: [bool; 2],
    /// a closed spline surface of which a side is drawn together to a point
    pub tip: bool,
    /// lengths of a full turn in the flat picture (0: not closed that way)
    pub span: P2,
    pub rims: Vec<Vec<Rim>>,
    /// how far the straight pieces between the points of the rims may be off the edges
    pub sag: f64,
}

// a straight piece of an outline in the flat picture; `of` tells whose it is
#[derive(Clone, Copy)]
pub(crate) struct Step {
    pub a: P2,
    pub b: P2,
    pub of: usize,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Loc {
    In,
    Out,
    On,
}

pub(crate) fn samples_of(b: &Body, e: EdgeId, bent: bool) -> Option<(Vec<f64>, EdgeCurve<'_>)> {
    let c = b.edge_curve(e)?;
    let n = match &b.edges[e.0 as usize] {
        Edge::Line { .. } => if bent { 24 } else { 1 },
        Edge::Spline { curve, .. } => curve.dense(),
        _ => int!(samples.along.boolean_way),
    };
    let mut ts = vec![c.cuts[0]];
    for w in c.cuts.windows(2) {
        ts.extend((1..=n).map(|k| if k == n { w[1] } else { w[0] + (w[1] - w[0]) * k as f64 / n as f64 }));
    }
    Some((ts, c))
}

// a quarter turn of the picture (clockwise), k times
pub(crate) fn turned(p: P2, k: usize) -> P2 {
    match k % 4 {
        0 => p,
        1 => [p[1], -p[0]],
        2 => [-p[0], -p[1]],
        _ => [-p[1], p[0]],
    }
}

// Straight up from q (after k quarter turns of the picture): the way to the nearest step met, whose it is, and
// whether the inner side of that step looks down at q
pub(crate) fn look_up(steps: &[Step], q: P2, span: P2, k: usize) -> Option<(f64, usize, bool)> {
    let q = turned(q, k);
    let span = if k % 2 == 0 { span } else { [span[1], span[0]] };
    let mut best: Option<(f64, usize, bool)> = None;
    for s in steps {
        let (a, b) = (turned(s.a, k), turned(s.b, k));
        let du = b[0] - a[0];
        if du == 0.0 {
            continue;
        }
        let (lo, hi) = (a[0].min(b[0]), a[0].max(b[0]));
        let mut x = q[0];
        if span[0] > 0.0 {
            x = lo + (x - lo).rem_euclid(span[0]);
        }
        if !(x >= lo && x < hi) {
            continue;
        }
        let mut up = a[1] + (x - a[0]) / du * (b[1] - a[1]) - q[1];
        if span[1] > 0.0 {
            up = up.rem_euclid(span[1]);
        }
        if up <= 0.0 {
            continue;
        }
        let down = du < 0.0;
        let better = match best {
            None => true,
            Some(o) => up < o.0 - num!(param.range_end.boolean) || (up <= o.0 + num!(param.range_end.boolean) && down && !o.2),
        };
        if better {
            best = Some((up, s.of, down));
        }
    }
    best
}

impl<'a> Skin<'a> {
    /// `avoid`: points near which the cuts will run
    pub(crate) fn new(b: &'a Body, face: usize, avoid: &[Vec3]) -> Result<Skin<'a>, Stop> {
        let f = &b.faces[face];
        let lost = || cannot(format!("the outline of {} is not understood", words(b, face)));
        let side = if f.outward { 1.0 } else { -1.0 };
        let mut s = Skin { surface: &f.surface, side, flat: Flat::Net, patch: None, grid: Vec::new(), round: [false; 2], tip: false, span: [0.0; 2], rims: Vec::new(), sag: 0.0 };
        let loops: Vec<&'a Loop> = std::iter::once(&f.outer).chain(f.inner.iter()).collect();
        match &f.surface {
            Surface::Plane { origin, normal } => {
                let (x, y) = frame(*normal);
                s.flat = Flat::Plane { o: *origin, x, y };
            }
            Surface::Cylinder { origin, axis, .. } | Surface::Cone { origin, axis, .. } => {
                let (x, y) = frame(*axis);
                (s.flat, s.span) = (Flat::Turn { o: *origin, x, y, z: *axis }, [TAU, 0.0]);
            }
            Surface::Torus { origin, axis, major, minor } => {
                let (x, y) = frame(*axis);
                (s.flat, s.span) = (Flat::Ring { o: *origin, x, y, z: *axis, major: *major }, [TAU, if major < minor { 0.0 } else { TAU }]);
            }
            Surface::Sphere { origin, radius, .. } => {
                // seen from the direction farthest from everything that is drawn on it
                let mut dirs: Vec<Vec3> = avoid.iter().filter_map(|p| unit3(sub3(*p, *origin))).collect();
                for &(e, _) in loops.iter().copied().flatten() {
                    dirs.extend(b.edge_curve(e).ok_or_else(lost)?.samples(8).iter().filter_map(|p| unit3(sub3(*p, *origin))));
                }
                let room = |q: &Vec3| dirs.iter().map(|d| -dot3(*d, *q)).fold(1.0, f64::min);
                let z = spread(300).into_iter().max_by(|p, q| room(p).total_cmp(&room(q))).ok_or_else(lost)?;
                let (x, y) = frame(z);
                s.flat = Flat::Ball { o: *origin, x, y, z, r: *radius };
            }
            Surface::Spline(sp) => {
                let nu = sp.points.len() / sp.nv;
                let one = |n: usize, at: &dyn Fn(usize) -> usize| (0..n).all(|i| len3(sub3(sp.points[at(i)], sp.points[at(0)])) < num!(length.zero_edge.solids));
                s.tip = [0, sp.nv - 1].iter().any(|j| one(nu, &|i| i * sp.nv + j)) || [0, nu - 1].iter().any(|i| one(sp.nv, &|j| i * sp.nv + j));
                let t = b.trimmed_kept(f, sp, num!(length.contact.spline_far)).map_err(|x| cannot(format!("{}: {}", words(b, face), x.text)))?;
                for l in &t.loops {
                    let mut out = Vec::new();
                    for w in l {
                        let (ts, c) = samples_of(b, w.edge, true).ok_or_else(lost)?;
                        let mut uv = w.walked();
                        if w.rev {
                            uv.reverse();
                        }
                        // (the followed edge has as many places as `trimmed` took)
                        let ts = if ts.len() == uv.len() {
                            ts
                        } else {
                            let n = (uv.len() - 1) / (c.cuts.len() - 1);
                            c.cuts.windows(2).flat_map(|w| (0..n).map(|k| w[0] + (w[1] - w[0]) * k as f64 / n as f64).collect::<Vec<_>>()).chain(c.cuts.last().copied()).collect()
                        };
                        if ts.len() != uv.len() {
                            return Err(lost());
                        }
                        let ps = ts.iter().map(|t| (c.at)(*t).0).collect();
                        out.push(Rim { edge: w.edge.0, rev: w.rev, ts, ps, uv: uv.into_iter().map(|q| [side * q[0], q[1]]).collect() });
                    }
                    s.rims.push(out);
                }
                let p = t.patch;
                for k in 0..2 {
                    s.round[k] = (0..int!(samples.along.boolean_new)).all(|i| {
                        let x = p.lo[1 - k] + (p.hi[1 - k] - p.lo[1 - k]) * i as f64 / 8.0;
                        let at = |y: f64| p.at(if k == 0 { [y, x] } else { [x, y] }).p;
                        len3(sub3(at(p.lo[k]), at(p.hi[k]))) < num!(length.zero_edge.boolean)
                    });
                }
                let per = [0, 1].map(|k| 16usize.div_ceil(sp.knots[k].len() - 1).max(if sp.knots[k].len() < int!(samples.along.boolean_new_2) { 2 } else { 1 }));
                let (us, vs) = (p.lines(0, per[0]), p.lines(1, per[1]));
                s.grid = us.iter().flat_map(|u| vs.iter().map(|v| [*u, *v])).map(|q| (q, p.at(q).p)).collect();
                s.patch = Some(p);
            }
            Surface::Screw { .. } => return Err(cannot("a twisted wall that was not rewritten")),
        }
        if s.patch.is_none() {
            for l in loops {
                let mut out: Vec<Rim> = Vec::new();
                let mut last: Option<P2> = None;
                for &(e, rev) in l {
                    let (ts, c) = samples_of(b, e, !matches!(s.flat, Flat::Plane { .. } | Flat::Turn { .. })).ok_or_else(lost)?;
                    let ps: Vec<Vec3> = ts.iter().map(|t| (c.at)(*t).0).collect();
                    let raw: Vec<Option<P2>> = ps.iter().map(|p| s.place(*p)).collect();
                    let n = ps.len();
                    // (at a tip the angle is that of the point beside it)
                    let mut uv: Vec<P2> = Vec::with_capacity(n);
                    for k in 0..n {
                        let i = if rev { n - 1 - k } else { k };
                        let beside = if k == 0 { if rev { i.checked_sub(1) } else { Some(i + 1) } } else { None };
                        let q = match (raw[i], beside.and_then(|j| raw.get(j).copied().flatten()), uv.last()) {
                            (Some(q), _, _) => q,
                            (None, Some(o), _) => [o[0], s.height(ps[i])],
                            (None, None, Some(o)) => [o[0], s.height(ps[i])],
                            _ => return Err(lost()),
                        };
                        let q = last.map_or(q, |l| s.beside(q, l));
                        last = Some(q);
                        uv.push(q);
                    }
                    if rev {
                        uv.reverse();
                    }
                    out.push(Rim { edge: e.0, rev, ts, ps, uv });
                }
                s.rims.push(out);
            }
        }
        for r in s.rims.iter().flatten() {
            if matches!(b.edges[r.edge as usize], Edge::Line { .. }) {
                continue;
            }
            for w in r.ps.windows(3) {
                s.sag = s.sag.max(len3(sub3(w[1], scale3(add3(w[0], w[2]), 0.5))) / 3.0);
            }
        }
        Ok(s)
    }

    // the place of a point near the surface (not for spline surfaces); None where there is no angle
    pub(crate) fn place(&self, p: Vec3) -> Option<P2> {
        let q = match self.flat {
            Flat::Plane { o, x, y } => [dot3(sub3(p, o), x), dot3(sub3(p, o), y)],
            Flat::Turn { o, x, y, z } => {
                let d = sub3(p, o);
                let (a, b) = (dot3(d, x), dot3(d, y));
                if a.hypot(b) < num!(guard.direction.boolean) {
                    return None;
                }
                [b.atan2(a), dot3(d, z)]
            }
            Flat::Ring { o, x, y, z, major } => {
                let d = sub3(p, o);
                let (a, b) = (dot3(d, x), dot3(d, y));
                if a.hypot(b) < num!(length.zero_edge.boolean) {
                    return None;
                }
                [b.atan2(a), dot3(d, z).atan2(a.hypot(b) - major)]
            }
            Flat::Ball { o, x, y, z, r } => {
                let d = sub3(p, o);
                let l = len3(d);
                let q = 2.0 * r / (l - dot3(d, z)).max(num!(guard.division.window) * l);
                // (y turned over: a loop that runs counter-clockwise seen from outside stays so)
                [q * dot3(d, x), -q * dot3(d, y)]
            }
            Flat::Net => return None,
        };
        Some([self.side * q[0], q[1]])
    }

    pub(crate) fn height(&self, p: Vec3) -> f64 {
        match self.flat {
            Flat::Turn { o, z, .. } => dot3(sub3(p, o), z),
            Flat::Ring { o, x, y, z, major } => {
                let d = sub3(p, o);
                dot3(d, z).atan2(dot3(d, x).hypot(dot3(d, y)) - major)
            }
            _ => 0.0,
        }
    }

    // q moved by whole turns next to `to`
    pub(crate) fn beside(&self, q: P2, to: P2) -> P2 {
        std::array::from_fn(|k| if self.span[k] > 0.0 { q[k] + self.span[k] * ((to[k] - q[k]) / self.span[k]).round() } else { q[k] })
    }

    pub(crate) fn level(&self, p: Vec3, hint: Option<P2>) -> Option<Foot> {
        let Some(patch) = &self.patch else {
            let (d, n) = crate::spline::level(self.surface, p)?;
            let uv = self.place(sub3(p, scale3(n, d)))?;
            return Some(Foot { d: self.side * d, n: scale3(n, self.side), uv: hint.map_or(uv, |h| self.beside(uv, h)), far: d.abs() });
        };
        let start = match hint {
            Some(h) => [self.side * h[0], h[1]],
            None => {
                let far = |q: &Vec3| dot3(sub3(*q, p), sub3(*q, p));
                self.grid.iter().map(|g| (far(&g.1), g.0)).min_by(|a, b| a.0.total_cmp(&b.0))?.1
            }
        };
        let (mut q, mut j, mut far) = patch.foot(p, start, None);
        for k in 0..2 {
            if self.round[k] && (q[k] <= patch.lo[k] || q[k] >= patch.hi[k]) {
                let mut o = q;
                o[k] = if q[k] <= patch.lo[k] { patch.hi[k] } else { patch.lo[k] };
                let (q1, j1, far1) = patch.foot(p, o, None);
                // (on the seam itself both sides are as near: the side that was asked for stays)
                if far1 < far - num!(length.margin.boolean_level) {
                    (q, j, far) = (q1, j1, far1);
                }
            }
        }
        // beside a point drawn together (the tip of a turned face) a small way in space is a wide turn in the parameters: the steps from the
        // old place may stay stuck. Then from all around
        let slant = |q: P2, p: Vec3, far: f64| far - dot3(sub3(p, patch.spot(q)), patch.normal(q)).abs();
        if self.tip && far < num!(march.reach.boolean_curves) * self.patch.as_ref().map_or(0.0, |s| s.size()) && slant(q, p, far) > num!(relative.degenerate.boolean_level) {
            for i in 0..int!(samples.along.boolean_level) {
                let k = usize::from(!self.round[0]);
                let mut o = q;
                o[k] = patch.lo[k] + (patch.hi[k] - patch.lo[k]) * (f64::from(i) + 0.5) / 24.0;
                let (q1, j1, far1) = patch.foot(p, o, None);
                if far1 < far - num!(iterate.residual.fillet) {
                    (q, j, far) = (q1, j1, far1);
                }
            }
        }
        let n = unit3(j.cross()).unwrap_or_else(|| patch.normal(q));
        Some(Foot { d: self.side * dot3(sub3(p, j.p), n), n: scale3(n, self.side), uv: [self.side * q[0], q[1]], far })
    }

    /// does the surface end before p (its tangent plane goes on)
    pub(crate) fn beyond(&self, p: Vec3, uv: P2) -> bool {
        self.level(p, Some(uv)).map_or(true, |f| f.far > f.d.abs() + num!(length.contact.boolean_near))
    }

    pub(crate) fn steps(&self) -> Vec<Step> {
        let mut out = Vec::new();
        for l in &self.rims {
            for (k, r) in l.iter().enumerate() {
                let next = &l[(k + 1) % l.len()];
                let go = if next.rev { next.uv[next.uv.len() - 1] } else { next.uv[0] };
                let mut add = |a: P2, b: P2| out.push(Step { a, b, of: 0 });
                let end = if r.rev {
                    r.uv.windows(2).rev().for_each(|w| add(w[1], w[0]));
                    r.uv[0]
                } else {
                    r.uv.windows(2).for_each(|w| add(w[0], w[1]));
                    r.uv[r.uv.len() - 1]
                };
                // (a side drawn together: a way in the picture, a point in space)
                let go = self.beside(go, end);
                if go != end {
                    add(end, go);
                }
            }
        }
        out
    }

    /// is a point of the surface in the face
    pub(crate) fn locate(&self, b: &Body, p: Vec3, uv: P2) -> Result<Loc, Stop> {
        // near the outline: from the outline itself
        let mut best: (f64, Option<(&Rim, usize)>) = (f64::MAX, None);
        for r in self.rims.iter().flatten() {
            for i in 1..r.ps.len() {
                let d = seg_dist(p, r.ps[i - 1], r.ps[i]).0;
                if d < best.0 {
                    best = (d, Some((r, i)));
                }
            }
        }
        if let (d, Some((r, i))) = best {
            if d <= num!(relative.factor_on_tolerance.boolean_curves) * self.sag + 2.0 * num!(length.contact.boolean_near) {
                let c = b.edge_curve(EdgeId(r.edge)).ok_or_else(|| cannot("an edge that cannot be followed"))?;
                let (lo, hi) = (r.ts[0], r.ts[r.ts.len() - 1]);
                let mut t = r.ts[i - 1] + seg_dist(p, r.ps[i - 1], r.ps[i]).1.clamp(0.0, 1.0) * (r.ts[i] - r.ts[i - 1]);
                for _ in 0..int!(steps.newton.boolean_locate) {
                    let (q, dq) = (c.at)(t);
                    let go = (t + dot3(sub3(p, q), dq) / dot3(dq, dq).max(num!(guard.division.mesh))).clamp(lo, hi);
                    if (go - t).abs() < num!(iterate.param_still.boolean_locate) * (hi - lo) {
                        break;
                    }
                    t = go;
                }
                let (q, dq) = (c.at)(t);
                let away = sub3(p, q);
                if len3(away) <= num!(length.contact.boolean_near) {
                    return Ok(Loc::On);
                }
                if t > lo + num!(param.range_end.solids) * (hi - lo) && t < hi - num!(param.range_end.solids) * (hi - lo) && self.rims.iter().flatten().filter(|x| x.edge == r.edge).count() == 1 {
                    let n = self.level(p, Some(uv)).ok_or_else(|| cannot("a point off its surface"))?.n;
                    let left = dot3(cross3(n, dq), away) * if r.rev { -1.0 } else { 1.0 };
                    return Ok(if left > 0.0 { Loc::In } else { Loc::Out });
                }
            }
        }
        let steps = self.steps();
        for k in 0..4 {
            if let Some((_, _, down)) = look_up(&steps, uv, self.span, k) {
                return Ok(if down { Loc::In } else { Loc::Out });
            }
        }
        // nothing straight ahead (a small outline on a wide surface): towards the outline itself, past the copies of all
        // steps that a closed surface has within a turn
        let mut copies: Vec<Step> = Vec::new();
        for s in &steps {
            let a = self.beside(s.a, uv);
            for (i, j) in (0..9).map(|k| (f64::from(k % 3 - 1), f64::from(k / 3 - 1))) {
                if (i != 0.0 && self.span[0] == 0.0) || (j != 0.0 && self.span[1] == 0.0) {
                    continue;
                }
                let a = [a[0] + i * self.span[0], a[1] + j * self.span[1]];
                copies.push(Step { a, b: [a[0] + s.b[0] - s.a[0], a[1] + s.b[1] - s.a[1]], of: 0 });
            }
        }
        for s in copies.iter().step_by(1 + copies.len() / 7) {
            let d = [0.5 * (s.a[0] + s.b[0]) - uv[0], 0.5 * (s.a[1] + s.b[1]) - uv[1]];
            let l = d[0].hypot(d[1]).max(num!(guard.division.mesh));
            // turned so that d points up
            let turn = |p: P2| -> P2 { let p = [p[0] - uv[0], p[1] - uv[1]]; [(p[0] * d[1] - p[1] * d[0]) / l, (p[0] * d[0] + p[1] * d[1]) / l] };
            let seen: Vec<Step> = copies.iter().map(|s| Step { a: turn(s.a), b: turn(s.b), of: 0 }).collect();
            if let Some((_, _, down)) = look_up(&seen, [0.0; 2], [0.0; 2], 0) {
                return Ok(if down { Loc::In } else { Loc::Out });
            }
        }
        Err(cannot("a point that sees no outline"))
    }
}

// ---------------------------------------------------------------------------------------
// where an edge goes through a face

pub(crate) struct Pierce {
    pub t: f64,
    pub p: Vec3,
}

// what is known of an edge at a parameter: the distance from the face and the point
pub(crate) fn edge_level(c: &EdgeCurve, g: &Skin, t: f64, hint: Option<P2>) -> Option<(f64, Foot, Vec3)> {
    let p = (c.at)(t).0;
    let f = g.level(p, hint)?;
    Some((f.d, f, p))
}

pub(crate) fn pierces(a: &Body, e: EdgeId, b: &Body, g: &Skin, lo: &Vec3, hi: &Vec3, named: &dyn Fn() -> String) -> Result<Vec<Pierce>, Stop> {
    let (ts, c) = samples_of(a, e, true).ok_or_else(|| cannot("an edge that cannot be followed"))?;
    let size = len3(sub3(*hi, *lo));
    let lost = || touching(format!("{}: an edge runs along a face or only touches it", named()));
    let corner = || touching(format!("{}: a face goes through a corner, or two edges meet", named()));
    let mut out: Vec<Pierce> = Vec::new();
    let ps: Vec<Vec3> = ts.iter().map(|t| (c.at)(*t).0).collect();
    // the runs of the edge that come near the box of the face, finely cut
    let mut run: Vec<f64> = Vec::new();
    let mut runs: Vec<Vec<f64>> = Vec::new();
    for i in 1..ts.len() {
        let x = box_of(&ps[i - 1..=i]);
        let long = len3(sub3(ps[i], ps[i - 1]));
        if boxes_apart((&x.0, &x.1), (lo, hi), num!(length.margin.boolean_pierces) * long + num!(length.margin.boolean_near)) {
            if run.len() > 1 {
                runs.push(std::mem::take(&mut run));
            }
            run.clear();
            continue;
        }
        let n = ((long / (size / 24.0)).ceil() as usize).clamp(1, 64);
        if run.is_empty() {
            run.push(ts[i - 1]);
        }
        run.extend((1..=n).map(|k| ts[i - 1] + (ts[i] - ts[i - 1]) * k as f64 / n as f64));
    }
    if run.len() > 1 {
        runs.push(run);
    }
    let ends = [ts[0], ts[ts.len() - 1]];
    let on_face = |f: &Foot, p: Vec3| -> Result<Loc, Stop> { if f.far > num!(march.reach.boolean_through) { Ok(Loc::Out) } else { g.locate(b, p, f.uv) } };
    for run in runs {
        let at: Vec<Option<(f64, Foot, Vec3)>> = run.iter().map(|t| edge_level(&c, g, *t, None)).collect();
        // a vertex on the face
        for i in [0, run.len() - 1] {
            if let (true, Some((d, f, p))) = (ends.contains(&run[i]), &at[i]) {
                if d.abs() < num!(length.lies_on.boolean_near) && on_face(f, *p)? != Loc::Out {
                    return Err(corner());
                }
            }
        }
        let mut brackets: Vec<(f64, f64, P2, P2)> = Vec::new();
        for i in 1..run.len() {
            let (Some(x), Some(y)) = (&at[i - 1], &at[i]) else { continue };
            if x.0 * y.0 <= 0.0 {
                brackets.push((run[i - 1], run[i], x.1.uv, y.1.uv));
                continue;
            }
            // nearest between its neighbours, without a change of sides
            let Some(Some(z)) = at.get(i + 1) else { continue };
            if y.0 * z.0 > 0.0 && y.0.abs() <= x.0.abs() && y.0.abs() <= z.0.abs() && y.0.abs() < len3(sub3(z.2, x.2)) {
                let (mut l, mut r) = (run[i - 1], run[i + 1]);
                let mut low = (run[i], y.0, y.1.uv);
                for _ in 0..int!(steps.bisection.boolean_pierces) {
                    let (m, n) = (l + 0.382 * (r - l), l + 0.618 * (r - l));
                    let (Some(p), Some(q)) = (edge_level(&c, g, m, Some(low.2)), edge_level(&c, g, n, Some(low.2))) else { break };
                    for (t, v) in [(m, &p), (n, &q)] {
                        if v.0 * y.0.signum() < low.1 * y.0.signum() {
                            low = (t, v.0, v.1.uv);
                        }
                    }
                    if low.1 * y.0 < 0.0 {
                        break;
                    }
                    if p.0.abs() < q.0.abs() { r = n } else { l = m }
                }
                if low.1 * y.0 < 0.0 {
                    brackets.push((run[i - 1], low.0, x.1.uv, low.2));
                    brackets.push((low.0, run[i + 1], low.2, z.1.uv));
                } else if low.1.abs() < num!(length.lies_on.boolean_near) {
                    let Some((_, f, p)) = edge_level(&c, g, low.0, Some(low.2)) else { continue };
                    if on_face(&f, p)? != Loc::Out {
                        return Err(lost());
                    }
                }
            }
        }
        for (mut a0, mut b0, ha, hb) in brackets {
            // false position with halving (Illinois)
            let (Some(x), Some(y)) = (edge_level(&c, g, a0, Some(ha)), edge_level(&c, g, b0, Some(hb))) else { continue };
            let (mut fa, mut fb) = (x.0, y.0);
            let mut best = if fa.abs() < fb.abs() { (a0, x) } else { (b0, y) };
            let mut kept = 0;
            for i in 0..int!(steps.bisection.boolean_pierces_2) {
                if fa == fb || (b0 - a0).abs() < num!(guard.division.model) * (1.0 + a0.abs()) {
                    break;
                }
                let m = if i % 6 == 5 { 0.5 * (a0 + b0) } else { (fb * a0 - fa * b0) / (fb - fa) };
                let Some(z) = edge_level(&c, g, m, Some(best.1 .1.uv)) else { break };
                let fm = z.0;
                if fm.abs() < best.1 .0.abs() {
                    best = (m, z);
                }
                if fm.abs() < num!(iterate.residual.boolean_pierces) {
                    break;
                }
                if fm * fb > 0.0 {
                    (b0, fb) = (m, fm);
                    if kept == -1 {
                        fa /= 2.0;
                    }
                    kept = -1;
                } else {
                    (a0, fa) = (m, fm);
                    if kept == 1 {
                        fb /= 2.0;
                    }
                    kept = 1;
                }
            }
            let (t, (d, f, p)) = best;
            // (a change of sides without a root: the foot jumped)
            if d.abs() > num!(iterate.residual.boolean) * (1.0 + len3(p)) || f.far > num!(length.lies_on.model) {
                continue;
            }
            match on_face(&f, p)? {
                Loc::Out => continue,
                Loc::On => return Err(corner()),
                Loc::In => {}
            }
            let way = unit3((c.at)(t).1).ok_or_else(lost)?;
            if dot3(way, f.n).abs() < num!(angle.tangent.boolean_curves) * num!(angle.tangent.boolean_flat) {
                return Err(lost());
            }
            if [ps[0], ps[ps.len() - 1]].iter().any(|v| len3(sub3(*v, p)) < num!(length.same_point.boolean_near)) {
                return Err(corner());
            }
            if out.iter().all(|o| len3(sub3(o.p, p)) > num!(length.same_point.model)) {
                out.push(Pierce { t, p });
            }
        }
    }
    out.sort_by(|a, b| a.t.total_cmp(&b.t));
    if out.windows(2).any(|w| len3(sub3(w[0].p, w[1].p)) < num!(length.same_point.boolean_near)) {
        return Err(lost());
    }
    Ok(out)
}

// ---------------------------------------------------------------------------------------
// the curve in which two surfaces meet

#[derive(Clone, Copy, Debug)]
pub(crate) struct Node {
    pub p: Vec3,
    /// the direction: (normal of the first) x (normal of the second), unit; its length before
    pub t: Vec3,
    pub sin: f64,
    pub uv: [P2; 2],
    pub n: [Vec3; 2],
}

// the point on both surfaces in the plane through x square to t
pub(crate) fn meet(on: [&Skin; 2], x: Vec3, t: Vec3, hint: [Option<P2>; 2], most: f64) -> Option<Node> {
    let size = x.iter().fold(1.0f64, |m, v| m.max(v.abs()));
    let mut q = x;
    let mut h = hint;
    let mut best: Option<(f64, Node)> = None;
    for _ in 0..int!(steps.newton.boolean_meet) {
        let (f, g) = (on[0].level(q, h[0])?, on[1].level(q, h[1])?);
        let along = dot3(sub3(q, x), t);
        let off = f.d.abs().max(g.d.abs()).max(along.abs());
        let c = cross3(f.n, g.n);
        let sin = len3(c);
        let last = best.as_ref().map_or(f64::INFINITY, |b| b.0);
        if off < last {
            best = Some((off, Node { p: q, t: scale3(c, 1.0 / sin.max(num!(guard.division.mesh))), sin, uv: [f.uv, g.uv], n: [f.n, g.n] }));
        }
        if off <= num!(iterate.residual.boolean_pierces) * size || (off >= num!(relative.factor_on_tolerance.boolean_meet) * last && last <= num!(iterate.residual.chamfer) * size) {
            break;
        }
        let step = solve3([f.n, g.n, t], [-f.d, -g.d, -along])?;
        let long = len3(step);
        q = add3(q, scale3(step, if long > most { most / long } else { 1.0 }));
        if !q.iter().all(|v| v.is_finite()) || len3(sub3(q, x)) > num!(march.reach.boolean_meet) * most {
            return None;
        }
        h = [Some(f.uv), Some(g.uv)];
    }
    best.filter(|b| b.0 <= num!(iterate.residual.boolean_meet) * size).map(|b| b.1)
}

// Newton steps from anywhere near to the curve of both surfaces
pub(crate) fn fall(on: [&Skin; 2], p: Vec3, most: f64) -> Option<Node> {
    let mut q = p;
    let mut h = [None; 2];
    for _ in 0..int!(steps.newton.boolean_fall) {
        let (f, g) = (on[0].level(q, h[0])?, on[1].level(q, h[1])?);
        let c = dot3(f.n, g.n);
        let x = cross3(f.n, g.n);
        let det = dot3(x, x);
        if f.d.abs().max(g.d.abs()) <= num!(iterate.residual.boolean_meet) * (1.0 + len3(q)) {
            return Some(Node { p: q, t: scale3(x, 1.0 / det.sqrt().max(num!(guard.division.mesh))), sin: det.sqrt(), uv: [f.uv, g.uv], n: [f.n, g.n] });
        }
        if det < num!(relative.degenerate.boolean_fall) {
            return None;
        }
        let (la, lb) = ((f.d - c * g.d) / det, (g.d - c * f.d) / det);
        let step: Vec3 = std::array::from_fn(|i| -la * f.n[i] - lb * g.n[i]);
        let long = len3(step);
        q = add3(q, scale3(step, if long > most { most / long } else { 1.0 }));
        if len3(sub3(q, p)) > num!(march.reach.boolean_fall) * most {
            return None;
        }
        h = [Some(f.uv), Some(g.uv)];
    }
    None
}

// Where the two surfaces come nearest to each other about p, and how near. First from one surface to the other and
// back; where they are nearly parallel that creeps, so then Newton steps (by differences) to the place where the gap,
// seen over the tangent plane, is level.
pub(crate) fn nearest(on: [&Skin; 2], p: Vec3, most: f64) -> Option<(f64, Vec3, [P2; 2])> {
    let mut q = p;
    let mut h = [None; 2];
    let mut n = [[0.0; 3]; 2];
    let mut d = f64::INFINITY;
    for _ in 0..int!(steps.newton.boolean_nearest) {
        let f = on[0].level(q, h[0])?;
        let x = sub3(q, scale3(f.n, f.d));
        let g = on[1].level(x, h[1])?;
        q = sub3(x, scale3(g.n, g.d));
        (h, n) = ([Some(f.uv), Some(g.uv)], [f.n, g.n]);
        let was = d;
        d = g.d.abs();
        if d < num!(iterate.residual.boolean) || (was - d).abs() < num!(iterate.residual.boolean_nearest) * d {
            break;
        }
    }
    if d >= num!(length.same_point.model) && len3(cross3(n[0], n[1])) < num!(angle.limit.boolean_nearest) {
        let (x, y) = frame(n[0]);
        let gap = |a: f64, b: f64, q: Vec3| -> Option<(f64, Vec3)> {
            let mut s = add3(q, add3(scale3(x, a), scale3(y, b)));
            for _ in 0..int!(steps.retries.boolean_nearest) {
                let g = on[1].level(s, h[1])?;
                s = sub3(s, scale3(n[0], g.d / dot3(g.n, n[0])));
            }
            Some((on[0].level(s, h[0])?.d, s))
        };
        let e = num!(march.step.boolean_nearest) * most;
        for _ in 0..int!(steps.newton.boolean_nearest) {
            let v = |a: f64, b: f64| gap(a * e, b * e, q).map(|g| g.0);
            let (o, l, r, u, w, c) = (v(0.0, 0.0)?, v(-1.0, 0.0)?, v(1.0, 0.0)?, v(0.0, -1.0)?, v(0.0, 1.0)?, v(1.0, 1.0)?);
            let (ga, gb) = ((r - l) / 2.0, (w - u) / 2.0);
            let (aa, bb, ab) = (l + r - 2.0 * o, u + w - 2.0 * o, c - r - w + o);
            // the step in the two main directions of the bend; none along one where the gap does not bend
            let half = 0.5 * (2.0 * ab).atan2(aa - bb);
            let (sn, cs) = half.sin_cos();
            let mut step = [0.0; 2];
            for m in [[cs, sn], [-sn, cs]] {
                let bend = aa * m[0] * m[0] + 2.0 * ab * m[0] * m[1] + bb * m[1] * m[1];
                if bend.abs() > num!(guard.division.mesh_bend) * e {
                    let k = -(ga * m[0] + gb * m[1]) / bend * e;
                    let k = k.clamp(-most, most);
                    (step[0], step[1]) = (step[0] + k * m[0], step[1] + k * m[1]);
                }
            }
            let (_, s) = gap(step[0], step[1], q)?;
            let far = len3(sub3(s, q));
            q = s;
            if len3(sub3(q, p)) > num!(march.reach.boolean_fall) * most {
                return None;
            }
            if far < num!(iterate.residual.boolean) {
                break;
            }
        }
        d = gap(0.0, 0.0, q)?.0.abs();
        h = [Some(on[0].level(q, h[0])?.uv), Some(on[1].level(q, h[1])?.uv)];
    }
    Some((d, q, [h[0]?, h[1]?]))
}

/// a curve in which face `f` of the first body meets face `g` of the second
pub(crate) struct Cut {
    pub f: usize,
    pub g: usize,
    pub nodes: Vec<Node>,
    /// length along the curve at the nodes
    pub s: Vec<f64>,
    /// the points where it starts and ends (one point for a closed curve)
    pub from: usize,
    pub to: usize,
    pub edge: Edge,
}

// length of a smooth arc over its chord when its direction turns by a
pub(crate) fn arc_over_chord(a: Vec3, b: Vec3) -> f64 {
    let h = 0.5 * len3(cross3(a, b)).atan2(dot3(a, b));
    if h < num!(param.inside.boolean_arc_over_chord) { 1.0 + h * h / 6.0 } else { h / h.sin() }
}

pub(crate) fn between(a: Vec3, b: Vec3) -> f64 {
    len3(cross3(a, b)).atan2(dot3(a, b))
}

// follows the curve from `start` along its direction until it comes to one of the points `goals`; `size`: how far a
// curve can reach here
pub(crate) fn follow(on: [&Skin; 2], start: Node, goals: &[Vec3], size: f64, named: &dyn Fn() -> String) -> Result<(Vec<Node>, usize), Stop> {
    let small = || touching(format!("{} meet at too small an angle", named()));
    let astray = |why: &str| touching(format!("{}: the curve of their meeting is lost ({why})", named()));
    let mut nodes = vec![start];
    let mut h = num!(march.step.boolean_nearest) * size;
    let mut way = 0.0;
    loop {
        let at = nodes[nodes.len() - 1];
        if at.sin < num!(angle.tangent.boolean_flat) {
            return Err(small());
        }
        // where the last step turned to, once more
        let ahead = add3(at.p, scale3(at.t, h));
        let hint = if nodes.len() > 1 {
            let was = nodes[nodes.len() - 2];
            let k = h / len3(sub3(at.p, was.p)).max(num!(guard.division.mesh));
            [0, 1].map(|i| Some([0, 1].map(|c| at.uv[i][c] + k.min(num!(relative.factor_on_tolerance.boolean_assembled)) * (at.uv[i][c] - was.uv[i][c]))))
        } else {
            at.uv.map(Some)
        };
        let next = meet(on, ahead, at.t, hint, h).or_else(|| meet(on, ahead, at.t, at.uv.map(Some), h));
        let good = next.filter(|n| {
            dot3(n.t, at.t) > 0.0 && between(n.t, at.t) <= num!(angle.limit.boolean_turn) && (0..2).all(|k| between(n.n[k], at.n[k]) <= num!(angle.limit.boolean_turn)) && len3(sub3(sub3(n.p, at.p), scale3(at.t, h))) <= num!(relative.result_check.boolean_follow) * h
        });
        // (with its plane square to the way the step cannot miss a goal between: it is looked for on the way to `ahead`)
        let Some(next) = good else {
            h /= 2.0;
            if h < num!(march.step.boolean_follow) * size {
                return Err(astray("steps too small"));
            }
            continue;
        };
        let mut found: Option<(f64, usize, Node)> = None;
        for (i, q) in goals.iter().enumerate() {
            let w = sub3(*q, at.p);
            let s = dot3(w, at.t);
            if s <= num!(iterate.residual.boolean) || s > h * num!(relative.factor_on_tolerance.boolean_follow) || len3(sub3(w, scale3(at.t, s))) > num!(relative.result_check.boolean_follow) * s + num!(march.reach.boolean_follow) {
                continue;
            }
            if let Some(n) = meet(on, *q, at.t, hint, h) {
                if len3(sub3(n.p, *q)) <= num!(march.reach.boolean_follow) && dot3(n.t, at.t) > num!(angle.same_direction.boolean) && found.as_ref().map_or(true, |f| s < f.0) {
                    found = Some((s, i, n));
                }
            }
        }
        if let Some((_, i, mut n)) = found {
            // a place on a seam is the one that the curve comes to, not that on the other side
            n.uv = [0, 1].map(|k| arrive(on[k], &nodes, n, k));
            nodes.push(n);
            return Ok((nodes, i));
        }
        way += len3(sub3(next.p, at.p));
        nodes.push(next);
        if way > num!(march.reach.boolean_fall) * size || nodes.len() > int!(limit.most.boolean_follow) {
            return Err(astray("no end"));
        }
        h = (1.5 * h).min(num!(march.step.boolean_follow_2) * size);
    }
}

// the place of the last node n in the picture of surface k, reached from the nodes before it
pub(crate) fn arrive(s: &Skin, nodes: &[Node], n: Node, k: usize) -> P2 {
    let a = nodes[nodes.len() - 1].uv[k];
    let Some(patch) = &s.patch else { return s.beside(n.uv[k], a) };
    let (q, _, far) = patch.foot(n.p, [s.side * a[0], a[1]], None);
    if far < num!(length.lies_on.model) { [s.side * q[0], q[1]] } else { n.uv[k] }
}

impl Cut {
    // the segment holding the length x, and the point and direction there as the nodes tell them
    pub(crate) fn guess(&self, x: f64) -> (usize, f64, Vec3, Vec3) {
        let i = self.s.partition_point(|v| *v <= x).clamp(1, self.s.len() - 1);
        let (a, b) = (&self.nodes[i - 1], &self.nodes[i]);
        let l = self.s[i] - self.s[i - 1];
        let k = ((x - self.s[i - 1]) / l).clamp(0.0, 1.0);
        let (k2, k3) = (k * k, k * k * k);
        let (h0, h1, h2, h3) = (2.0 * k3 - 3.0 * k2 + 1.0, k3 - 2.0 * k2 + k, -2.0 * k3 + 3.0 * k2, k3 - k2);
        let p = std::array::from_fn(|c| h0 * a.p[c] + h1 * l * a.t[c] + h2 * b.p[c] + h3 * l * b.t[c]);
        let (d0, d1, d2, d3) = (6.0 * k2 - 6.0 * k, 3.0 * k2 - 4.0 * k + 1.0, 6.0 * k - 6.0 * k2, 3.0 * k2 - 2.0 * k);
        let d: Vec3 = std::array::from_fn(|c| d0 * a.p[c] / l + d1 * a.t[c] + d2 * b.p[c] / l + d3 * b.t[c]);
        (i, k, p, unit3(d).unwrap_or(a.t))
    }

    pub(crate) fn at(&self, on: [&Skin; 2], x: f64) -> Option<Node> {
        let (i, k, p, t) = self.guess(x);
        let hint = [0, 1].map(|j| Some([0, 1].map(|c| self.nodes[i - 1].uv[j][c] * (1.0 - k) + self.nodes[i].uv[j][c] * k)));
        meet(on, p, t, hint, (self.s[i] - self.s[i - 1]).max(num!(march.step.boolean_at)))
    }

    // how far a point of both surfaces is from the curve
    pub(crate) fn off(&self, on: [&Skin; 2], p: Vec3) -> f64 {
        let mut best = (f64::MAX, 0.0);
        for i in 1..self.nodes.len() {
            let (d, k) = seg_dist(p, self.nodes[i - 1].p, self.nodes[i].p);
            if d < best.0 {
                best = (d, self.s[i - 1] + k * (self.s[i] - self.s[i - 1]));
            }
        }
        let mut x = best.1;
        for _ in 0..int!(steps.newton.boolean_nearest) {
            let (_, _, q, t) = self.guess(x);
            x = (x + dot3(sub3(p, q), t)).clamp(0.0, self.s[self.s.len() - 1]);
        }
        let rough = best.0.min(len3(sub3(p, self.guess(x).2)));
        // (the guess is off by more than nothing between the nodes)
        if rough < num!(march.reach.boolean_curves) { self.at(on, x).map_or(rough, |n| rough.min(len3(sub3(p, n.p)))) } else { rough }
    }
}

// a line, circle or ellipse in which the two surfaces meet, running along t at p
pub(crate) fn known(a: &Surface, b: &Surface, p: Vec3, t: Vec3) -> Option<Edge> {
    let v = VertexId(0);
    let turning = |s: &Surface| -> Option<(Vec3, Vec3)> {
        match s {
            Surface::Cylinder { origin, axis, .. } | Surface::Cone { origin, axis, .. } | Surface::Torus { origin, axis, .. } => Some((*origin, *axis)),
            _ => None,
        }
    };
    let circle = |c: Vec3, z: Vec3| -> Option<Edge> {
        let r = sub3(p, c);
        let axis = if dot3(cross3(z, r), t) >= 0.0 { z } else { scale3(z, -1.0) };
        Some(Edge::Circle { center: c, axis, radius: len3(r), vertex: v })
    };
    let on_axis = |o: Vec3, z: Vec3| -> Option<Edge> { circle(add3(o, scale3(z, dot3(sub3(p, o), z))), z) };
    match (a, b) {
        (Surface::Plane { .. }, Surface::Plane { .. }) => Some(Edge::Line { from: v, to: v }),
        (Surface::Plane { origin, normal }, s) | (s, Surface::Plane { origin, normal }) => match s {
            Surface::Sphere { origin: o, .. } => circle(sub3(*o, scale3(*normal, dot3(sub3(*o, *origin), *normal))), *normal),
            Surface::Spline(s) => crate::turned_conic::plane_cut(*origin, *normal, s, p, t),
            _ => {
                let (o, z) = turning(s)?;
                let c = dot3(z, *normal);
                if len3(cross3(z, *normal)) < num!(angle.parallel.solids) {
                    return on_axis(o, z);
                }
                let Surface::Cylinder { radius, .. } = s else { return None };
                if c.abs() < num!(guard.division.window) {
                    return Some(Edge::Line { from: v, to: v });
                }
                let center = add3(o, scale3(z, dot3(sub3(*origin, o), *normal) / c));
                let m = unit3(cross3(z, *normal))?;
                let major = scale3(cross3(m, *normal), radius / c.abs());
                let mut minor = scale3(m, *radius);
                // the turn of the point must go along t
                if dot3(cross3(cross3(major, minor), sub3(p, center)), t) < 0.0 {
                    minor = scale3(minor, -1.0);
                }
                Some(Edge::Ellipse { center, major, minor, vertex: v })
            }
        },
        (Surface::Sphere { origin: o, .. }, Surface::Sphere { origin: c, .. }) => {
            let z = unit3(sub3(*c, *o))?;
            on_axis(*o, z)
        }
        (Surface::Sphere { origin: c, .. }, s) | (s, Surface::Sphere { origin: c, .. }) => {
            let (o, z) = turning(s)?;
            (len3(cross3(sub3(*c, o), z)) < num!(length.lies_on.boolean) * (1.0 + len3(sub3(*c, o)))).then(|| on_axis(o, z))?
        }
        (x, y) => {
            let ((o, z), (c, w)) = (turning(x)?, turning(y)?);
            (len3(cross3(z, w)) < num!(angle.parallel.solids) && len3(cross3(sub3(c, o), z)) < num!(length.lies_on.boolean) * (1.0 + len3(sub3(c, o)))).then(|| on_axis(o, z))?
        }
    }
}

// the same form between two vertices (a closed one when they are the same)
pub(crate) fn with_ends(e: Edge, from: VertexId, to: VertexId) -> Edge {
    match e {
        Edge::Circle { center, axis, radius, .. } if from != to => Edge::Arc { from, to, center, axis, radius },
        Edge::Circle { center, axis, radius, .. } => Edge::Circle { center, axis, radius, vertex: from },
        Edge::Ellipse { center, major, minor, .. } if from != to => Edge::EllipseArc { from, to, center, major, minor },
        Edge::Ellipse { center, major, minor, .. } => Edge::Ellipse { center, major, minor, vertex: from },
        Edge::Line { .. } => Edge::Line { from, to },
        Edge::Arc { center, axis, radius, .. } => Edge::Arc { from, to, center, axis, radius },
        Edge::EllipseArc { center, major, minor, .. } => Edge::EllipseArc { from, to, center, major, minor },
        Edge::Hyperbola { center, axis, refdir, a, b, .. } => Edge::Hyperbola { from, to, center, axis, refdir, a, b },
        Edge::Parabola { apex, axis, refdir, focal, .. } => Edge::Parabola { from, to, apex, axis, refdir, focal },
        Edge::Helix { angle, rise, .. } => Edge::Helix { from, to, angle, rise },
        Edge::Spline { curve, range, meet, .. } => Edge::Spline { from, to, curve, range, meet },
    }
}

// the piece of an edge between two parameters of its curve
pub(crate) fn piece_of(e: &Edge, a: f64, b: f64) -> Edge {
    match e {
        Edge::Spline { from, to, curve, range, meet } => {
            let k = if range[1] > range[0] { 1.0 } else { -1.0 };
            Edge::Spline { from: *from, to: *to, curve: curve.clone(), range: [k * a, k * b], meet: meet.clone() }
        }
        e => e.clone(),
    }
}

// the model's edge for a followed curve: exact where it can be, else a spline; `p`: its two ends as the vertices are
pub(crate) fn edge_for(c: &Cut, on: [&Skin; 2], p: [Vec3; 2], named: &dyn Fn() -> String) -> Result<Edge, Stop> {
    let (a, z) = (&c.nodes[0], &c.nodes[c.nodes.len() - 1]);
    let off = [sub3(p[0], a.p), sub3(p[1], z.p)];
    let loose = len3(off[0]).max(len3(off[1]));
    if loose < num!(length.smallest_size.boolean_edge_for) {
        if let Some(e) = known(on[0].surface, on[1].surface, a.p, a.t) {
            let mut b = Body::empty();
            let from = b.push_vertex(p[0]);
            let to = if c.from == c.to { from } else { b.push_vertex(p[1]) };
            let id = b.push_edge(with_ends(e, from, to));
            let curve = b.edge_curve(id);
            // (as a check of the formulas: the followed points lie on it)
            let fits = curve.is_some_and(|k| {
                let (t0, t1) = (k.cuts[0], k.cuts[k.cuts.len() - 1]);
                let ps: Vec<Vec3> = (0..=int!(samples.along.boolean_edge_for_2)).map(|i| (k.at)(t0 + (t1 - t0) * i as f64 / int!(samples.along.boolean_edge_for_2, usize) as f64).0).collect();
                let long: f64 = ps.windows(2).map(|w| len3(sub3(w[1], w[0]))).sum();
                let sag = long * long / int!(samples.along.boolean_edge_for_2, usize) as f64 / int!(samples.along.boolean_edge_for_2, usize) as f64 / 2.0 / long.max(num!(guard.division.mesh_bend)) * TAU;
                let all = c.s[c.s.len() - 1];
                (long / all - 1.0).abs() < num!(relative.result_check.boolean_edge_for)
                    && c.nodes.iter().all(|n| ps.windows(2).map(|w| seg_dist(n.p, w[0], w[1]).0).fold(f64::MAX, f64::min) < sag + num!(length.lies_on.model_turn_round))
                    && ps.iter().all(|q| crate::fillet_general_lay::shared::gap_to(on[0].surface, *q).max(crate::fillet_general_lay::shared::gap_to(on[1].surface, *q)) < num!(length.lies_on.boolean_edge_for) * (1.0 + len3(*q)))
            });
            if fits {
                return Ok(b.edges.swap_remove(id.0 as usize));
            }
        }
    }
    let all = c.s[c.s.len() - 1];
    let lost = || crate::refusal::trace(Refusal::FilletPath, file!(), line!());
    let lead = |x: f64| add3(scale3(off[0], 1.0 - x), scale3(off[1], x));
    let at = |x: f64| -> Result<Vec3, Refusal> {
        if x <= 0.0 || x >= 1.0 {
            return Ok(p[usize::from(x >= 1.0)]);
        }
        Ok(add3(c.at(on, x * all).ok_or_else(lost)?.p, lead(x)))
    };
    let miss = |q: Vec3, x: f64| -> Result<f64, Refusal> {
        let (i, ..) = c.guess(x * all);
        let q = sub3(q, lead(x));
        let d = |k: usize| on[k].level(q, Some(c.nodes[i].uv[k])).map(|f| f.d.abs());
        Ok(d(0).ok_or_else(lost)?.max(d(1).ok_or_else(lost)?))
    };
    let curve = fitted(&at, &miss, (all / size_of_turn(c)).clamp(num!(samples.along.boolean_edge_for), 32.0) as usize).map_err(|_| cannot(format!("{} meet in a curve that no spline of a sensible size holds", named())))?;
    Ok(Edge::Spline { from: VertexId(0), to: VertexId(0), curve: Box::new(curve), range: [0.0, 1.0], meet: None })
}

// about how long the curve runs while it turns by half a radian
pub(crate) fn size_of_turn(c: &Cut) -> f64 {
    let turn: f64 = c.nodes.windows(2).map(|w| between(w[0].t, w[1].t)).sum();
    c.s[c.s.len() - 1] * 0.5 / turn.max(num!(guard.division.boolean_size_of_turn))
}

// a spline through the points at(x), x from 0 to 1, that `off` tells to be within FIT: pieces are halved where it is not
pub(crate) fn fitted(at: &dyn Fn(f64) -> Result<Vec3, Refusal>, off: &dyn Fn(Vec3, f64) -> Result<f64, Refusal>, n: usize) -> Result<SplineCurve, Refusal> {
    let mut breaks: Vec<f64> = (0..=n).map(|k| k as f64 / n as f64).collect();
    loop {
        let points: Vec<Vec3> = sites(&breaks, int!(samples.along.fillet_along, usize)).into_iter().map(at).collect::<Result<_, _>>()?;
        let c = curve(&breaks, &points, false).ok_or(Refusal::FilletTolerance)?;
        let ready = c.ready();
        let mut finer = vec![0.0];
        for w in breaks.windows(2) {
            let mut bad = 0.0f64;
            for k in [0.1, 0.3, 0.5, 0.7, 0.9] {
                let x = w[0] + k * (w[1] - w[0]);
                bad = bad.max(off(ready(x).0, x)?);
            }
            if bad > num!(iterate.residual.boolean_fit) {
                let parts = if bad > num!(relative.factor_on_tolerance.boolean_fitted) * num!(iterate.residual.boolean_fit) { 3 } else { 2 };
                finer.extend((1..parts).map(|i| w[0] + (w[1] - w[0]) * f64::from(i) / f64::from(parts)));
            }
            finer.push(w[1]);
        }
        if finer.len() == breaks.len() {
            drop(ready);
            return Ok(c);
        }
        if finer.len() > int!(limit.most.boolean_fitted) {
            return Err(crate::refusal::trace(Refusal::FilletTolerance, file!(), line!()));
        }
        breaks = finer;
    }
}

