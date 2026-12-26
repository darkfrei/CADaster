// the curves in which two round surfaces cross when they are neither coaxial nor parallel. They
// have no simple formula: each is followed step by step along the true curve (Newton steps back
// onto both surfaces) and written as a cubic spline that stays within `FIT` of it; the exact
// rule (the two surfaces) goes along with the spline as its `Meet`.

use crate::boolean_pool::{add3, len3, scale3, seg_dist, unit3, V3};
use crate::geom::{cross3, dot3, sub3};
use crate::local_curve::{Form, Free};
use crate::refusal::Refusal;
use crate::round_geo::*;
use crate::spline::{Meet, SplineCurve};
use std::f64::consts::TAU;
use std::rc::Rc;

/// how far the spline may lie off the true curve
#[allow(dead_code)] const FIT: f64 = crate::numbers::DEFAULT.iterate.residual.local_fit;
/// surfaces that cross at a smaller angle (its sine) are taken as touching
#[allow(dead_code)] const FLAT: f64 = crate::numbers::DEFAULT.length.contact.local_flat;

struct Walk<'a> {
    f: &'a Surf,
    g: &'a Surf,
    meet: Meet,
    lo: V3,
    hi: V3,
}

impl Walk<'_> {
    fn tangent(&self, p: V3) -> Result<V3, Refusal> {
        let c = cross3(self.f.normal_at(p), self.g.normal_at(p));
        if len3(c) < num!(length.contact.local_flat) {
            return Err(Refusal::Touching);
        }
        unit3(c).ok_or(Refusal::Touching)
    }
    fn within(&self, p: V3) -> bool {
        (0..3).all(|k| p[k] >= self.lo[k] && p[k] <= self.hi[k])
    }
    // on from p (tangent d) until the curve closes or leaves the box: points, tangents, lengths
    fn follow(&self, p0: V3, d0: V3, h0: f64) -> Result<(Vec<(V3, V3)>, Vec<f64>, bool), Refusal> {
        let sign = if dot3(d0, self.tangent(p0)?) > 0.0 { 1.0 } else { -1.0 };
        let mut pts = vec![(p0, d0)];
        let mut lens = Vec::new();
        let (mut p, mut d, mut h, mut gone) = (p0, d0, h0, 0.0);
        while pts.len() < int!(limit.most.local_follow) {
            // the last step ends where the walk began
            let back = sub3(p0, p);
            let near = len3(back);
            let last = gone > num!(march.step.local_follow_5) * near && near > 0.0 && near < num!(march.step.local_follow_4) * h && dot3(back, d) > num!(angle.same_direction.boolean) * near && dot3(d, d0) > num!(angle.same_direction.local);
            let q = if last { p0 } else { self.meet.point_near(add3(p, scale3(d, h))).ok_or(Refusal::Touching)? };
            let e = if last { d0 } else { scale3(self.tangent(q)?, sign) };
            let chord = len3(sub3(q, p));
            let bend = dot3(d, e).clamp(-1.0, 1.0).acos();
            let l = chord * (1.0 + bend * bend / 24.0);
            let at = |s: f64| hermite(p, d, q, e, l, s);
            let good = bend < num!(angle.limit.local_follow) && dot3(d, e) > 0.0 && chord > num!(march.step.local_follow) * if last { near } else { h } && {
                let mut off = 0.0f64;
                for s in [0.25, 0.5, 0.75] {
                    let m = at(s);
                    off = off.max(self.meet.point_near(m).map_or(1.0, |t| len3(sub3(t, m))));
                }
                off <= num!(iterate.residual.local_fit)
            };
            if !good {
                h *= num!(march.step.local_follow_2);
                if h < num!(length.smallest_size.round) {
                    return Err(Refusal::Touching);
                }
                continue;
            }
            lens.push(l);
            pts.push((q, e));
            if last {
                return Ok((pts, lens, true));
            }
            (p, d) = (q, e);
            gone += l;
            h *= num!(march.step.local_follow_3);
            if !self.within(p) {
                return Ok((pts, lens, false));
            }
        }
        Err(Refusal::Unsupported)
    }
}

fn hermite(p: V3, d: V3, q: V3, e: V3, l: f64, s: f64) -> V3 {
    let (s2, s3) = (s * s, s * s * s);
    let (a, b, c, k) = (2.0 * s3 - 3.0 * s2 + 1.0, s3 - 2.0 * s2 + s, 3.0 * s2 - 2.0 * s3, s3 - s2);
    std::array::from_fn(|i| a * p[i] + b * l * d[i] + c * q[i] + k * l * e[i])
}

// the pieces as one cubic spline: every piece a Bezier piece, inner knots twice (the slope runs
// on evenly, so the third control point of one piece follows from the next)
fn spline(pts: &[(V3, V3)], lens: &[f64], closed: bool) -> SplineCurve {
    let mut points = vec![pts[0].0];
    let (mut knots, mut mults) = (vec![0.0], vec![4]);
    let mut t = 0.0;
    for (i, l) in lens.iter().enumerate() {
        points.push(add3(pts[i].0, scale3(pts[i].1, l / 3.0)));
        points.push(sub3(pts[i + 1].0, scale3(pts[i + 1].1, l / 3.0)));
        t += l;
        knots.push(t);
        mults.push(2);
    }
    points.push(pts[pts.len() - 1].0);
    if let Some(m) = mults.last_mut() {
        *m = 4;
    }
    SplineCurve { degree: 3, points, weights: None, knots, mults, closed }
}

// points on both surfaces from the straight lines of the first one
fn seeds(f: &Surf, g: &Surf, out: &mut Vec<V3>) {
    #[allow(dead_code)] const N: usize = crate::numbers::DEFAULT.samples.along.local_n_2 as usize;
    for k in 0..int!(samples.along.local_n_2, usize) {
        let (s, c) = (TAU * (k as f64 + 0.37) / int!(samples.along.local_n_2, usize) as f64).sin_cos();
        let u: V3 = std::array::from_fn(|i| f.u0[i] * c + f.v0[i] * s);
        let (p, d) = match f.kind {
            Kind::Cyl => (add3(f.o, scale3(u, f.r)), f.a),
            _ => (f.o, add3(f.a, scale3(u, f.th))),
        };
        if let Some((ts, _)) = g.ray(p, d) {
            out.extend(ts.into_iter().filter(|t| f.kind == Kind::Cyl || *t > 0.0).map(|t| add3(p, scale3(d, t))));
        }
    }
}

/// the crossing curves of two round faces inside the box they share; Touching where the
/// surfaces only touch
pub fn crossing(f: &RFace, g: &RFace) -> Result<Vec<Curve>, Refusal> {
    let lo: V3 = std::array::from_fn(|k| f.lo[k].max(g.lo[k]));
    let hi: V3 = std::array::from_fn(|k| f.hi[k].min(g.hi[k]));
    let m = num!(length.margin.local_change_by) * (0..3).map(|k| hi[k] - lo[k]).fold(1.0, f64::max);
    let w = Walk { f: &f.surf, g: &g.surf, meet: Meet { a: f.surf.src.clone(), b: g.surf.src.clone() }, lo: lo.map(|x| x - m), hi: hi.map(|x| x + m) };
    let mut start = Vec::new();
    seeds(&f.surf, &g.surf, &mut start);
    seeds(&g.surf, &f.surf, &mut start);
    let mut done: Vec<(Vec<V3>, Curve)> = Vec::new();
    for p in start {
        if !w.within(p) {
            continue;
        }
        let Some(p) = w.meet.point_near(p) else { return Err(Refusal::Touching) };
        // already on a curve that was followed (its points lie closer than its bend shows)
        if done.iter().any(|(l, _)| l.windows(2).any(|s| seg_dist(p, s[0], s[1]).0 <= num!(march.reach.local_load_face_2) * len3(sub3(s[0], s[1])) + num!(march.reach.local_load_face))) {
            continue;
        }
        let d = w.tangent(p)?;
        let h = num!(march.step.local_crossing_2) * f.surf.r.min(g.surf.r).max(num!(march.step.local_crossing));
        let (mut pts, mut lens, closed) = w.follow(p, d, h)?;
        if !closed {
            // the other way too, and both as one
            let (mut other, mut ol, c) = w.follow(p, scale3(d, -1.0), h)?;
            if c {
                return Err(Refusal::Touching);
            }
            other.iter_mut().for_each(|x| x.1 = scale3(x.1, -1.0));
            other.reverse();
            ol.reverse();
            other.pop();
            other.append(&mut pts);
            ol.append(&mut lens);
            (pts, lens) = (other, ol);
        }
        let curve = spline(&pts, &lens, closed);
        let t1 = lens.iter().sum::<f64>();
        let t1 = curve.knots.last().copied().unwrap_or(t1);
        let free = Free::new(Form::Spline { curve: Box::new(curve), meet: Some(Box::new(w.meet.clone())) }, closed.then_some(t1), 0.0, t1);
        done.push((pts.iter().map(|x| x.0).collect(), Curve::Free(Rc::new(free))));
    }
    Ok(done.into_iter().map(|x| x.1).collect())
}
