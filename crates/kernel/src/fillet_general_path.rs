// the numerical core of the general fillet (docs/research-fillet-general.md): distances to any
// surface, and the path of the centre of a ball that touches two of them, followed step by step.
//
// All signed distances here count from the BODY's side: above 0 outside the material. The offset of a
// face by d is the set of points at distance d; the centre of the ball is at distance d from both faces,
// d = -r at an outer edge (the ball lies in the material), d = +r at an inner one.

use crate::boolean_pool::{add3, len3, scale3, unit3};
use crate::geom::{cross3, dot3, sub3};
use crate::model::*;
use crate::refusal::{trace, Refusal};
use crate::spline_surface::{Patch, SplineSurface};
use std::cell::Cell;
use std::rc::Rc;

/// a direction or a normal may turn by this much (radians) in one step
#[allow(dead_code)] const TURN: f64 = crate::numbers::DEFAULT.angle.limit.fillet_turn;
/// the offset of a face is stretched to this part of the face at least; less counts as a fold
#[allow(dead_code)] pub(crate) const FOLD: f64 = crate::numbers::DEFAULT.relative.factor_on_tolerance.fillet_fold;
/// cosine of the largest angle of the arc of the ball between its feet (175 degrees)
#[allow(dead_code)] const WIDE: f64 = -crate::numbers::DEFAULT.angle.same_direction.fillet_wide;
/// cosine of the smallest one (0.5 degrees)
#[allow(dead_code)] const NARROW: f64 = crate::numbers::DEFAULT.angle.same_direction.fillet_narrow;

/// the solution of three equations rows[i] . x = b[i]
pub(crate) fn solve3(rows: [Vec3; 3], b: Vec3) -> Option<Vec3> {
    let [r0, r1, r2] = rows;
    let (c0, c1, c2) = (cross3(r1, r2), cross3(r2, r0), cross3(r0, r1));
    let det = dot3(r0, c0);
    if det.abs() < num!(relative.degenerate.chamfer) {
        return None;
    }
    Some(std::array::from_fn(|i| (b[0] * c0[i] + b[1] * c1[i] + b[2] * c2[i]) / det))
}

/// the surface under a face, ready to tell distances counted from the body
pub(crate) struct Carrier<'a> {
    surface: &'a Surface,
    // +1: the body's normal is that of the surface
    side: f64,
    patch: Option<Rc<Patch<'a>>>,
    // a spline surface that comes back to its start: along u, along v
    round: [bool; 2],
    last: Cell<Option<[f64; 2]>>,
    /// the point that place was asked for
    asked: Cell<Vec3>,
}

/// a spline surface ready for a carrier: its seeds are worked out once for all that ask (`Around::held`)
#[derive(Clone)]
pub(crate) struct Held<'a> {
    pub patch: Rc<Patch<'a>>,
    round: [bool; 2],
}

impl<'a> Held<'a> {
    pub fn new(s: &'a SplineSurface) -> Held<'a> {
        let mut round = [false; 2];
        let p = Patch::seeded(s);
        for (k, r) in round.iter_mut().enumerate() {
            *r = (0..int!(samples.along.fillet_new)).all(|i| {
                let x = p.lo[1 - k] + (p.hi[1 - k] - p.lo[1 - k]) * i as f64 / 8.0;
                let at = |y: f64| p.spot(if k == 0 { [y, x] } else { [x, y] });
                len3(sub3(at(p.lo[k]), at(p.hi[k]))) < num!(length.zero_edge.boolean)
            });
        }
        Held { patch: Rc::new(p), round }
    }
}

impl<'a> Carrier<'a> {
    /// None for a screw surface
    pub fn new(surface: &'a Surface, outward: bool) -> Option<Carrier<'a>> {
        Carrier::with(surface, outward, if let Surface::Spline(s) = surface { Some(Held::new(s)) } else { None })
    }

    /// `new` with the spline surface ready. (Every carrier starts its search anew: what it finds does not depend on what was asked
    /// of others.)
    pub fn with(surface: &'a Surface, outward: bool, held: Option<Held<'a>>) -> Option<Carrier<'a>> {
        if let Surface::Screw { .. } = surface {
            return None;
        }
        let round = held.as_ref().map_or([false; 2], |h| h.round);
        Some(Carrier { surface, side: if outward { 1.0 } else { -1.0 }, patch: held.map(|h| h.patch), round, last: Cell::new(None), asked: Cell::new([0.0; 3]) })
    }

    pub fn is_spline(&self) -> bool {
        self.patch.is_some()
    }

    /// signed distance of `p` from the surface (above 0 outside the body) and the body's normal at its
    /// foot. The offset of the surface by d goes through p when the distance is d, with this normal
    /// there; the foot is `p - distance * normal`. Beside the end of a spline surface its tangent plane
    /// goes on. None where there is no foot (the axis, beyond the tip of a cone).
    pub fn level(&self, p: Vec3) -> Option<(f64, Vec3)> {
        let (d, n) = match (&self.patch, self.surface) {
            (Some(patch), _) => {
                // (a jump to another part of the wall begins anew: from the old place the steps may end at a wrong end of it)
                let jump = len3(sub3(p, self.asked.replace(p))) > num!(march.reach.fillet_level) * patch.size();
                let start = self.last.get().filter(|_| !jump).or_else(|| patch.feet_soon(p, 0.0).first().map(|x| x.0))?;
                let (mut q, mut j, mut far) = patch.foot(p, start, None);
                // over the seam of a closed surface
                for k in 0..2 {
                    if self.round[k] && (q[k] <= patch.lo[k] || q[k] >= patch.hi[k]) {
                        let mut o = q;
                        o[k] = if q[k] <= patch.lo[k] { patch.hi[k] } else { patch.lo[k] };
                        let (q1, j1, far1) = patch.foot(p, o, None);
                        if far1 < far {
                            (q, j, far) = (q1, j1, far1);
                        }
                    }
                }
                self.last.set(Some(q));
                let n = patch.normal(q);
                (dot3(sub3(p, j.p), n), n)
            }
            (None, s) => crate::spline::level(s, p)?,
        };
        // the sheet that is meant: feet beyond the tip of a cone or of a lemon are none
        let foot = sub3(p, scale3(n, d));
        match self.surface {
            Surface::Cone { origin, axis, radius, half_angle } if radius + dot3(sub3(foot, *origin), *axis) * half_angle.tan() <= 0.0 => return None,
            Surface::Torus { origin, axis, major, minor } if major < minor => {
                let v = sub3(p, *origin);
                let rho = len3(cross3(v, *axis));
                if rho - d * dot3(n, sub3(v, scale3(*axis, dot3(v, *axis)))) / rho.max(num!(guard.division.mesh)) <= 0.0 {
                    return None;
                }
            }
            _ => {}
        }
        Some((self.side * d, scale3(n, self.side)))
    }

    /// the two main curvatures at the surface point `q`, counted so that the offset by d is stretched by
    /// 1 + d k (d from the body's side)
    pub fn bend(&self, q: Vec3) -> [f64; 2] {
        let k = match self.surface {
            Surface::Plane { .. } | Surface::Screw { .. } => [0.0; 2],
            Surface::Cylinder { radius, .. } => [1.0 / radius, 0.0],
            Surface::Sphere { radius, .. } => [1.0 / radius; 2],
            Surface::Cone { origin, axis, half_angle, .. } => [half_angle.cos() / len3(cross3(sub3(q, *origin), *axis)).max(num!(guard.division.mesh)), 0.0],
            Surface::Torus { origin, axis, major, minor } => {
                let rho = len3(cross3(sub3(q, *origin), *axis)).max(num!(guard.division.mesh));
                [1.0 / minor, (rho - major) / minor / rho]
            }
            Surface::Spline(_) => {
                let Some(patch) = &self.patch else { return [0.0; 2] };
                let (uv, j, _) = patch.foot(q, self.last.get().unwrap_or(patch.lo), None);
                let n = patch.normal(uv);
                let (e, f, g) = (dot3(j.u, j.u), dot3(j.u, j.v), dot3(j.v, j.v));
                let (l, m, o) = (dot3(j.uu, n), dot3(j.uv, n), dot3(j.vv, n));
                let det = e * g - f * f;
                if !(det > num!(relative.degenerate.fillet) * e * g) {
                    return [f64::INFINITY, f64::NEG_INFINITY];
                }
                let mean = (e * o - 2.0 * f * m + g * l) / det / 2.0;
                let root = (mean * mean - (l * o - m * m) / det).max(0.0).sqrt();
                // (the normal curvature is above 0 where the surface bends towards n)
                [-(mean - root), -(mean + root)]
            }
        };
        k.map(|x| self.side * x)
    }

    /// the smallest stretch of the offset by d over the surface point q (at 0 it folds)
    pub fn stretch(&self, q: Vec3, d: f64) -> f64 {
        self.bend(q).iter().map(|k| 1.0 + d * k).fold(f64::INFINITY, f64::min)
    }
}

/// the ball at one place of its path
#[derive(Clone, Copy, Debug)]
pub(crate) struct Cut {
    /// its centre and the direction of the path there
    pub c: Vec3,
    pub t: Vec3,
    /// unit directions from the centre to the feet, and the feet: on the first and on the second face
    pub a: [Vec3; 2],
    pub p: [Vec3; 2],
}

impl Cut {
    /// cosine of the angle between the directions to the two feet
    pub fn cos(&self) -> f64 {
        dot3(self.a[0], self.a[1]).clamp(-1.0, 1.0)
    }
}

/// a node of the path: length from the start, centre, direction
#[derive(Clone, Copy, Debug)]
pub(crate) struct Node {
    pub s: f64,
    pub c: Vec3,
    pub t: Vec3,
}

/// the path of the centre
pub(crate) struct Path<'a> {
    pub pair: Pair<'a>,
    pub nodes: Vec<Node>,
    pub closed: bool,
}

/// two carriers and the ball between them, before the path is known
pub(crate) struct Pair<'a> {
    pub on: [Carrier<'a>; 2],
    pub r: f64,
    pub convex: bool,
}

// the arc of the turn between two unit vectors
fn angle(a: Vec3, b: Vec3) -> f64 {
    len3(cross3(a, b)).atan2(dot3(a, b))
}

// length of a smooth arc over its chord when its direction turns by `a`
fn arc_over_chord(a: f64) -> f64 {
    let h = a / 2.0;
    if h < num!(param.range_end.fillet) {
        1.0 + h * h / 6.0
    } else {
        h / h.sin()
    }
}

/// `Pair::meet` for any two carriers
pub(crate) fn meet(on: [&Carrier; 2], r: f64, x: Vec3, t: Vec3, d: f64) -> Option<(Vec3, [Vec3; 2])> {
    let size = x.iter().fold(r.max(1.0), |m, v| m.max(v.abs()));
    let mut q = x;
    let mut best: Option<(f64, Vec3, [Vec3; 2])> = None;
    for _ in 0..int!(steps.newton.fillet_meet) {
        let ((l0, n0), (l1, n1)) = (on[0].level(q)?, on[1].level(q)?);
        let h = dot3(sub3(q, x), t);
        let off = (l0 - d).abs().max((l1 - d).abs()).max(h.abs());
        let better = best.map_or(true, |b| off < 0.5 * b.0);
        if better || best.is_some_and(|b| off < b.0) {
            best = Some((off, q, [n0, n1]));
        }
        if off <= num!(iterate.residual.boolean_pierces) * size || (!better && best.is_some_and(|b| b.0 <= num!(iterate.residual.chamfer) * size)) {
            break;
        }
        let step = solve3([n0, n1, t], [d - l0, d - l1, -h])?;
        // far from the goal: no longer steps than the ball
        let long = len3(step);
        let k = if long > r { r / long } else { 1.0 };
        q = add3(q, scale3(step, k));
        if !q.iter().all(|v| v.is_finite()) {
            return None;
        }
    }
    best.filter(|b| b.0 <= num!(iterate.residual.chamfer) * size).map(|b| (b.1, b.2))
}

impl<'a> Pair<'a> {
    pub fn d(&self) -> f64 {
        if self.convex {
            -self.r
        } else {
            self.r
        }
    }

    /// the point at distance `d` from both faces in the plane through `x` square to `t`, by Newton
    /// steps from x, with both normals. Accuracy: both distances within 1e-13 of the size of the
    /// coordinates (1e-11 where a spline foot is not sharper)
    pub fn meet(&self, x: Vec3, t: Vec3, d: f64) -> Option<(Vec3, [Vec3; 2])> {
        meet([&self.on[0], &self.on[1]], self.r, x, t, d)
    }

    /// the ball whose centre lies in the plane through x square to t
    pub fn cut(&self, x: Vec3, t: Vec3) -> Option<Cut> {
        let (c, n) = self.meet(x, t, self.d())?;
        let k = if self.convex { 1.0 } else { -1.0 };
        let dir = unit3(cross3(n[0], n[1]))?;
        let a = n.map(|v| scale3(v, k));
        Some(Cut { c, t: scale3(dir, k), a, p: a.map(|v| add3(c, scale3(v, self.r))) })
    }

    /// from the edge point `p` (direction `t` as the first face walks it) to the ball: blown up
    /// from nothing in the plane square to the edge
    pub fn blow_up(&self, p: Vec3, t: Vec3) -> Option<Cut> {
        let (mut x, mut n) = self.meet(p, t, 0.0)?;
        let d = self.d();
        #[allow(dead_code)] const N: usize = crate::numbers::DEFAULT.samples.along.fillet_n_3 as usize;
        for i in 1..=int!(samples.along.fillet_n_3, usize) {
            let e = 1.0 + dot3(n[0], n[1]);
            let ahead: Vec3 = std::array::from_fn(|k| x[k] + d / int!(samples.along.fillet_n_3, usize) as f64 * (n[0][k] + n[1][k]) / e);
            // back into the plane through p
            let ahead = sub3(ahead, scale3(t, dot3(sub3(ahead, p), t)));
            (x, n) = self.meet(ahead, t, d * i as f64 / int!(samples.along.fillet_n_3, usize) as f64)?;
        }
        let c = self.cut(x, t)?;
        (dot3(c.t, t) > 0.0).then_some(c)
    }

    /// back from the ball to the edge in the plane square to the path: the point of both faces
    pub fn corner(&self, cut: &Cut) -> Option<Vec3> {
        let k = if self.convex { 1.0 } else { -1.0 };
        let (mut x, mut n) = (cut.c, cut.a.map(|v| scale3(v, k)));
        #[allow(dead_code)] const N: usize = crate::numbers::DEFAULT.samples.along.fillet_n as usize;
        for i in (0..int!(samples.along.fillet_n, usize)).rev() {
            let e = 1.0 + dot3(n[0], n[1]);
            let ahead: Vec3 = std::array::from_fn(|k| x[k] - self.d() / int!(samples.along.fillet_n, usize) as f64 * (n[0][k] + n[1][k]) / e);
            // (the normals off the feet are not square to the path: back into the plane of the ball)
            let ahead = sub3(ahead, scale3(cut.t, dot3(sub3(ahead, cut.c), cut.t)));
            (x, n) = self.meet(ahead, cut.t, self.d() * i as f64 / int!(samples.along.fillet_n, usize) as f64)?;
        }
        Some(x)
    }

    // is the ball at this place one that a fillet can be made of
    pub fn sound(&self, c: &Cut) -> Result<(), Refusal> {
        for k in 0..2 {
            if self.on[k].stretch(c.p[k], self.d()) < num!(relative.factor_on_tolerance.fillet_fold) {
                return Err(trace(Refusal::FilletFolds, file!(), line!()));
            }
        }
        if c.cos() > num!(angle.same_direction.fillet_narrow) || c.cos() < (-num!(angle.same_direction.fillet_wide)) {
            return Err(trace(Refusal::FilletPath, file!(), line!()));
        }
        Ok(())
    }

    /// follows the path from `start`. `back`: against its direction. `done` tells for each new place
    /// whether the path may end there; `ring`: it ends where it comes back to the start. `most`: the
    /// longest step. The nodes, without the start itself
    fn follow(&self, start: &Cut, back: bool, ring: bool, most: f64, longest: f64, done: &dyn Fn(&Cut) -> Result<bool, Refusal>) -> Result<Vec<Node>, Refusal> {
        let lost = || trace(Refusal::FilletPath, file!(), line!());
        let sign = if back { -1.0 } else { 1.0 };
        let mut out: Vec<Node> = Vec::new();
        let (mut at, mut s) = (*start, 0.0);
        let mut h = (num!(march.step.fillet_follow_5) * self.r).min(most);
        let mut last_t: Option<(Vec3, f64)> = None;
        loop {
            // straight on, bent as the last step was
            let mut ahead = add3(at.c, scale3(at.t, sign * h));
            if let Some((t, l)) = last_t {
                ahead = add3(ahead, scale3(sub3(at.t, t), sign * h * h / (2.0 * l)));
            }
            let next = self.cut(ahead, at.t);
            let turned = next.map(|n| angle(n.t, at.t).max(angle(n.a[0], at.a[0])).max(angle(n.a[1], at.a[1])));
            let Some((n, turned)) = next.zip(turned).filter(|(n, w)| *w <= num!(angle.limit.fillet_turn) && dot3(n.t, at.t) > 0.0 && len3(sub3(n.c, at.c)) < num!(march.step.fillet_follow) * h) else {
                h /= 2.0;
                if h < num!(march.step.fillet_follow_3) * self.r {
                    return Err(lost());
                }
                continue;
            };
            let chord = len3(sub3(n.c, at.c));
            let step = chord * arc_over_chord(angle(n.t, at.t));
            if ring && s > num!(march.step.fillet_follow_11) * h {
                // over the plane of the start, near it: round
                let (x, y) = (dot3(sub3(at.c, start.c), start.t) * sign, dot3(sub3(n.c, start.c), start.t) * sign);
                if x < 0.0 && y >= 0.0 && len3(sub3(start.c, at.c)) < num!(march.step.fillet_follow) * h {
                    // the last piece must lead to the start itself
                    let to = self.cut(start.c, start.t).ok_or_else(lost)?;
                    if len3(sub3(to.c, start.c)) > num!(length.same_point.model) * (1.0 + s) || angle(at.t, start.t) > num!(angle.limit.fillet_follow) * num!(angle.limit.fillet_turn) {
                        return Err(lost());
                    }
                    let rest = len3(sub3(start.c, at.c));
                    // a very short last piece joins the one before
                    if rest < num!(march.step.fillet_follow_2) * h && out.len() > 3 {
                        out.pop();
                    }
                    let (c0, t0, s0) = out.last().map_or((start.c, start.t, 0.0), |p| (p.c, p.t, p.s));
                    let l = len3(sub3(start.c, c0)) * arc_over_chord(angle(t0, start.t));
                    out.push(Node { s: s0 + l, c: start.c, t: start.t });
                    return Ok(out);
                }
            }
            self.sound(&n)?;
            s += step;
            out.push(Node { s, c: n.c, t: n.t });
            if done(&n)? && !ring {
                return Ok(out);
            }
            if s > longest || out.len() > int!(limit.most.fillet_follow) {
                return Err(lost());
            }
            last_t = Some((at.t, step));
            at = n;
            h = (h * (num!(march.step.fillet_follow_8) * num!(angle.limit.fillet_turn) / turned.max(num!(guard.division.mesh_bend))).clamp(num!(march.step.fillet_follow_7), 1.6)).min(most);
        }
    }

    /// the whole path. `p`, `t`: a point of the edge and its direction; `length` of the edge. Open: `past`
    /// tells whether the section there lies wholly beyond the end (false: at the start of the edge)
    #[cfg(test)]
    pub fn path(self, p: Vec3, t: Vec3, length: f64, closed: bool, past: &dyn Fn(&Pair, &Cut, bool) -> Result<bool, Refusal>) -> Result<Path<'a>, Refusal> {
        let start = self.blow_up(p, t).ok_or_else(|| trace(Refusal::RadiusTooLarge, file!(), line!()))?;
        let most = self.stride(length);
        self.path_from(&start, length, most, closed, past)
    }

    /// the longest step to follow an edge of this length with
    pub fn stride(&self, length: f64) -> f64 {
        length / if self.on.iter().any(|c| c.is_spline()) { 64.0 } else { 16.0 }
    }

    /// the whole path from a ball that is known; `most`: the longest step
    pub fn path_from(self, start: &Cut, length: f64, most: f64, closed: bool, past: &dyn Fn(&Pair, &Cut, bool) -> Result<bool, Refusal>) -> Result<Path<'a>, Refusal> {
        self.sound(start)?;
        let longest = 8.0 * length + 40.0 * self.r;
        let first = Node { s: 0.0, c: start.c, t: start.t };
        let mut nodes = vec![first];
        if closed {
            nodes.extend(self.follow(start, false, true, most, longest, &|_| Ok(false))?);
        } else {
            let on = self.follow(start, false, false, most, longest, &|c| past(&self, c, true))?;
            let back = self.follow(start, true, false, most, longest, &|c| past(&self, c, false))?;
            let l = back.last().map_or(0.0, |n| n.s);
            nodes = back.iter().rev().map(|n| Node { s: l - n.s, ..*n }).collect();
            nodes.push(Node { s: l, ..first });
            nodes.extend(on.iter().map(|n| Node { s: l + n.s, ..*n }));
        }
        Ok(Path { pair: self, nodes, closed })
    }
}

impl Path<'_> {
    /// an open path cut off at a ball that is a place of it, near its end (`last`) or its start
    pub fn cut_off(&mut self, at: &Cut, last: bool) -> Result<(), Refusal> {
        let none = || trace(Refusal::RadiusTooLarge, file!(), line!());
        let n = &mut self.nodes;
        // the walk goes one step over the ball: that node is replaced. One close before it goes, too
        let step = |a: &Node| len3(sub3(a.c, at.c)) * arc_over_chord(angle(a.t, at.t));
        if last {
            n.pop();
            let wide = n.windows(2).last().map_or(0.0, |w| w[1].s - w[0].s);
            if n.len() > int!(relative.result_check.fillet_cut_off_2) && n.last().is_some_and(|a| step(a) < num!(relative.result_check.fillet_cut_off) * wide) {
                n.pop();
            }
            let a = *n.last().ok_or_else(none)?;
            if dot3(sub3(at.c, a.c), at.t) <= 0.0 {
                return Err(none());
            }
            n.push(Node { s: a.s + step(&a), c: at.c, t: at.t });
        } else {
            n.remove(0);
            let wide = n.get(1).map_or(0.0, |b| b.s - n[0].s);
            if n.len() > int!(relative.result_check.fillet_cut_off_2) && n.first().is_some_and(|a| step(a) < num!(relative.result_check.fillet_cut_off) * wide) {
                n.remove(0);
            }
            let a = *n.first().ok_or_else(none)?;
            if dot3(sub3(a.c, at.c), at.t) <= 0.0 {
                return Err(none());
            }
            let by = step(&a) - a.s;
            n.iter_mut().for_each(|x| x.s += by);
            n.insert(0, Node { s: 0.0, c: at.c, t: at.t });
        }
        Ok(())
    }
}

impl Path<'_> {
    pub fn length(&self) -> f64 {
        self.nodes[self.nodes.len() - 1].s
    }

    // the place on the cubic between two nodes
    fn guess(&self, s: f64) -> (Vec3, Vec3) {
        let l = self.length();
        let s = if self.closed { s.rem_euclid(l) } else { s.clamp(0.0, l) };
        let k = self.nodes.partition_point(|n| n.s <= s).clamp(1, self.nodes.len() - 1);
        let (a, b) = (&self.nodes[k - 1], &self.nodes[k]);
        let h = b.s - a.s;
        let x = (s - a.s) / h;
        let (y, x2) = (1.0 - x, x * x);
        let (h00, h10, h01, h11) = ((1.0 + 2.0 * x) * y * y, x * y * y, x2 * (3.0 - 2.0 * x), -x2 * y);
        let c = std::array::from_fn(|i| h00 * a.c[i] + h * h10 * a.t[i] + h01 * b.c[i] + h * h11 * b.t[i]);
        let t: Vec3 = std::array::from_fn(|i| 6.0 * x * y * (b.c[i] - a.c[i]) / h + y * (1.0 - 3.0 * x) * a.t[i] + x * (3.0 * x - 2.0) * b.t[i]);
        (c, unit3(t).unwrap_or(a.t))
    }

    /// the ball at the length `s` of the path (a closed path goes on over its ends): the cubic between
    /// the nodes brought back onto the meet of the offsets
    pub fn at(&self, s: f64) -> Result<Cut, Refusal> {
        let (c, t) = self.guess(s);
        self.pair.cut(c, t).ok_or_else(|| trace(Refusal::FilletPath, file!(), line!()))
    }

    /// the ball whose section holds the point `q`, looked for from the place s
    pub fn beside(&self, q: Vec3, s: f64) -> Result<Cut, Refusal> {
        let mut cut = self.at(s)?;
        for _ in 0..int!(steps.newton.fillet_beside) {
            let h = dot3(sub3(q, cut.c), cut.t);
            if h.abs() <= num!(iterate.residual.fillet) * (1.0 + len3(cut.c)) {
                break;
            }
            cut = self.pair.cut(add3(cut.c, scale3(cut.t, h)), cut.t).ok_or_else(|| trace(Refusal::FilletPath, file!(), line!()))?;
        }
        Ok(cut)
    }

    /// how the direction changes with the true length at s, and how fast the true length runs with s (nearly 1: s
    /// is the length by the cubics between the nodes)
    pub fn curl(&self, s: f64) -> Result<(Vec3, f64), Refusal> {
        // five places; over the end of an open path the cubic is not carried on
        let l = self.length();
        let h = (num!(param.difference_step.fillet_curl) * self.pair.r).min(num!(param.difference_step.fillet_stop) * l);
        let s = if self.closed { s } else { s.clamp(num!(param.difference_step.fillet_curl_2) * h, l - num!(param.difference_step.fillet_curl_2) * h) };
        let c: Vec<Cut> = [-2.0, -1.0, 0.0, 1.0, 2.0].iter().map(|k| self.at(s + k * h)).collect::<Result<_, _>>()?;
        // the places by their true lengths from the middle one, and the weights of the derivative there
        let x: Vec<f64> = c.iter().map(|q| len3(sub3(q.c, c[2].c)) * arc_over_chord(angle(q.t, c[2].t)) * dot3(sub3(q.c, c[2].c), c[2].t).signum()).collect();
        let mut curl = [0.0; 3];
        for i in [0, 1, 3, 4] {
            let w: f64 = [0, 1, 3, 4].iter().filter(|j| **j != i).map(|j| -x[*j] / (x[i] - x[*j])).product::<f64>() / x[i];
            for k in 0..3 {
                curl[k] += w * (c[i].t[k] - c[2].t[k]);
            }
        }
        let run = (x[0] - 8.0 * x[1] + 8.0 * x[3] - x[4]) / (12.0 * h);
        Ok((curl, run))
    }
}

/// for the chamfers (chamfer_edges.rs), which follow the edge itself in place of a ball
pub(crate) mod shared {
    use super::*;
    pub(crate) fn angle(a: Vec3, b: Vec3) -> f64 {
        super::angle(a, b)
    }
    pub(crate) fn arc_over_chord(a: f64) -> f64 {
        super::arc_over_chord(a)
    }
    /// the place on the cubic between two nodes, and the direction there
    pub(crate) fn guess(path: &Path, s: f64) -> (Vec3, Vec3) {
        path.guess(s)
    }
}
