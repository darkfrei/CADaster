// block 11, part 2: contacts of two faces with round surfaces. The surfaces meet in carrier
// curves (lines, circles, ellipses) or coincide; the carriers are cut at the places where an
// edge of one face pierces the surface of the other, and the stretches that lie in both faces
// become segments of both faces.

use crate::boolean_pool::{add3, len3, scale3, unit3, Loc, V3};
use crate::geom::{cross3, dot3, sub3};
use crate::refusal::Refusal;
use crate::round_geo::*;
use std::cmp::Ordering;
use std::f64::consts::TAU;

pub enum Rel {
    Apart,
    /// the surfaces coincide; true when the body normals agree
    Same(bool),
    Curves(Vec<Curve>),
}

fn perp_unit(v: V3, a: V3) -> Option<V3> {
    unit3(sub3(v, scale3(a, dot3(v, a))))
}

fn circle(c: V3, n: V3, r: f64, xdir: V3) -> Curve {
    let ex = scale3(xdir, r);
    let ey = scale3(cross3(n, xdir), r);
    Curve::Conic { c, ex, ey }
}

// the range of the plane function over the boundary of a face: (min, max)
fn plane_range(geo: &Geo, pl: &Surf, f: &RFace) -> (f64, f64) {
    let mut lo = f64::MAX;
    let mut hi = f64::MIN;
    for s in f.segs() {
        let (a, b) = (pl.g(geo.p(s.a)), pl.g(geo.p(s.b)));
        lo = lo.min(a).min(b);
        hi = hi.max(a).max(b);
        if let Curve::Conic { c, ex, ey } = &geo.curves[s.curve as usize] {
            let m = pl.g(*c);
            let r = dot3(pl.a, *ex).hypot(dot3(pl.a, *ey));
            // the arc may not reach the extremes of the whole conic; use the sampled values
            // for an arc, the whole range for a closed conic
            if s.a == s.b {
                lo = lo.min(m - r);
                hi = hi.max(m + r);
            } else {
                for p in geo.poly(s).iter() {
                    let v = pl.g(*p);
                    lo = lo.min(v);
                    hi = hi.max(v);
                }
                lo -= num!(length.margin.round_sag);
                hi += num!(length.margin.round_sag);
            }
        } else if let Curve::Free(_) = &geo.curves[s.curve as usize] {
            for p in geo.poly(s).iter() {
                let v = pl.g(*p);
                lo = lo.min(v - num!(length.margin.round_sag));
                hi = hi.max(v + num!(length.margin.round_sag));
            }
        }
    }
    (lo, hi)
}

fn boxes_apart(f: &RFace, g: &RFace) -> bool {
    (0..3).any(|k| f.lo[k] > g.hi[k] + num!(length.margin.boolean_band) || g.lo[k] > f.hi[k] + num!(length.margin.boolean_band))
}

pub fn relation(geo: &Geo, f: &RFace, g: &RFace) -> Result<Rel, Refusal> {
    if boxes_apart(f, g) {
        return Ok(Rel::Apart);
    }
    let (sf, sg) = (&f.surf, &g.surf);
    use Kind::*;
    // a plane against a curved face: clearly on one side of the whole boundary
    for (pl, o) in [(sf, g), (sg, f)] {
        if pl.kind == Plane && o.surf.kind != Plane {
            let (lo, hi) = plane_range(geo, pl, o);
            if lo > num!(length.contact.boolean_band) || hi < -num!(length.contact.boolean_band) {
                return Ok(Rel::Apart);
            }
        }
    }
    match (sf.kind, sg.kind) {
        (Plane, Plane) => {
            let c = cross3(sf.a, sg.a);
            let s = len3(c);
            if s < num!(angle.parallel.model) {
                let delta = dot3(sf.a, sub3(sg.o, sf.o)).abs();
                return if delta <= num!(length.same_point.boolean_snap) {
                    crate::zero::wide(delta);
                    Ok(Rel::Same(dot3(sf.a, sg.a) > 0.0))
                } else if delta <= num!(length.contact.boolean_band) {
                    Err(crate::refusal::trace(Refusal::Touching, file!(), line!()))
                } else {
                    Ok(Rel::Apart)
                };
            }
            if s < num!(angle.parallel.boolean) {
                return Err(crate::refusal::trace(Refusal::Touching, file!(), line!()));
            }
            let (df, dg) = (dot3(sf.a, sf.o), dot3(sg.a, sg.o));
            let s2 = s * s;
            let p0 = scale3(add3(scale3(cross3(sg.a, c), df), scale3(cross3(c, sf.a), dg)), 1.0 / s2);
            Ok(Rel::Curves(vec![Curve::Line { p: p0, d: scale3(c, 1.0 / s) }]))
        }
        (Plane, Cyl) | (Cyl, Plane) => {
            let (p, c, face) = if sf.kind == Plane { (sf, sg, g) } else { (sg, sf, f) };
            // a plane along the touch line of a fillet: the round face only ends there. Where the flat
            // faces beside that line fall together their own outlines give what the cut needs
            if dot3(p.a, c.a).abs() < num!(angle.square.round) {
                let d = dot3(p.a, sub3(c.o, p.o));
                if (d.abs() - c.r).abs() <= num!(length.lies_on.boolean_snap) && ends_at(face, add3(c.o, scale3(p.a, -c.r * d.signum()))) {
                    return Ok(Rel::Apart);
                }
            }
            plane_cyl(p, c)
        }
        (Plane, Cone) | (Cone, Plane) => {
            let (p, k) = if sf.kind == Plane { (sf, sg) } else { (sg, sf) };
            let den = dot3(p.a, k.a);
            if len3(cross3(p.a, k.a)) < num!(angle.parallel.round) {
                let z = dot3(p.a, sub3(p.o, k.o)) / den;
                let rho = z * k.th;
                if z <= 0.0 || rho <= num!(length.smallest_size.round) {
                    return if rho.abs() <= num!(length.smallest_size.round) && z.abs() <= num!(length.smallest_size.round) { Err(crate::refusal::trace(Refusal::Touching, file!(), line!())) } else { Ok(Rel::Apart) };
                }
                let c = add3(k.o, scale3(k.a, z));
                return Ok(Rel::Curves(vec![circle(c, k.a, rho, k.u0)]));
            }
            Err(crate::refusal::trace(Refusal::Unsupported, file!(), line!()))
        }
        (Cyl, Cyl) => {
            if len3(cross3(sf.a, sg.a)) >= num!(angle.parallel.model) {
                return Err(crate::refusal::trace(Refusal::Unsupported, file!(), line!()));
            }
            let off = sub3(sg.o, sf.o);
            let perp = sub3(off, scale3(sf.a, dot3(off, sf.a)));
            let d = len3(perp);
            let (r1, r2) = (sf.r, sg.r);
            if d <= num!(length.same_point.boolean_snap) {
                let dr = (r1 - r2).abs();
                return if dr <= num!(length.same_geometry.boolean_snap) {
                    crate::zero::wide(d.max(dr));
                    Ok(Rel::Same(sf.eps == sg.eps))
                } else if dr <= num!(length.contact.boolean_band) {
                    Err(crate::refusal::trace(Refusal::Touching, file!(), line!()))
                } else {
                    Ok(Rel::Apart)
                };
            }
            if d <= num!(length.contact.boolean_band) {
                return Err(crate::refusal::trace(Refusal::Touching, file!(), line!()));
            }
            if d > r1 + r2 + num!(length.contact.boolean_band) || d < (r1 - r2).abs() - num!(length.contact.boolean_band) {
                return Ok(Rel::Apart);
            }
            if (d - (r1 + r2)).abs() <= num!(length.contact.boolean_band) || (d - (r1 - r2).abs()).abs() <= num!(length.contact.boolean_band) {
                return Err(crate::refusal::trace(Refusal::Touching, file!(), line!()));
            }
            let e = scale3(perp, 1.0 / d);
            let x = (d * d + r1 * r1 - r2 * r2) / (2.0 * d);
            let y2 = r1 * r1 - x * x;
            if y2 <= 0.0 {
                return Err(crate::refusal::trace(Refusal::Touching, file!(), line!()));
            }
            let y = y2.sqrt();
            let w = cross3(sf.a, e);
            let base = add3(sf.o, scale3(e, x));
            Ok(Rel::Curves(vec![
                Curve::Line { p: add3(base, scale3(w, y)), d: sf.a },
                Curve::Line { p: add3(base, scale3(w, -y)), d: sf.a },
            ]))
        }
        (Cyl, Cone) | (Cone, Cyl) | (Cone, Cone) => {
            if len3(cross3(sf.a, sg.a)) >= num!(angle.parallel.model) {
                return Err(crate::refusal::trace(Refusal::Unsupported, file!(), line!()));
            }
            // coaxial: the apex or axis point of g lies on the axis of f
            let off = sub3(sg.o, sf.o);
            if len3(sub3(off, scale3(sf.a, dot3(off, sf.a)))) > num!(length.same_geometry.boolean_snap) {
                return Err(crate::refusal::trace(Refusal::Unsupported, file!(), line!()));
            }
            // radius as a function of the coordinate s along sf.a (from sf.o)
            let rho = |k: &Surf, o_s: f64, sigma: f64, s: f64| -> f64 { k.th * sigma * (s - o_s) };
            let s_of = |p: V3| dot3(sub3(p, sf.o), sf.a);
            match (sf.kind, sg.kind) {
                (Cyl, Cone) | (Cone, Cyl) => {
                    let (cy, co) = if sf.kind == Cyl { (sf, sg) } else { (sg, sf) };
                    let sigma = dot3(co.a, sf.a);
                    let so = s_of(co.o);
                    // th * sigma * (s - so) = r
                    let s = so + cy.r / (co.th * sigma);
                    let c = add3(sf.o, scale3(sf.a, s));
                    Ok(Rel::Curves(vec![circle(c, sf.a, cy.r, sf.u0)]))
                }
                _ => {
                    let (s1, s2) = (1.0, dot3(sg.a, sf.a));
                    let (o1, o2) = (0.0 + s_of(sf.o), s_of(sg.o));
                    let (k1, k2) = (sf.th * s1, sg.th * s2);
                    let coef = k1 - k2;
                    if coef.abs() < num!(relative.grazing_ray.round) {
                        // same slope: the same cone (same apex, same way) or never meeting
                        return if (o1 - o2).abs() <= num!(length.same_geometry.boolean_snap) && s2 > 0.0 {
                            Ok(Rel::Same(sf.eps == sg.eps))
                        } else {
                            Ok(Rel::Apart)
                        };
                    }
                    let s = (k1 * o1 - k2 * o2) / coef;
                    let (z1, z2) = (s1 * (s - o1), s2 * (s - o2));
                    if z1 <= num!(length.smallest_size.solids) || z2 <= num!(length.smallest_size.solids) {
                        return Ok(Rel::Apart);
                    }
                    let r = rho(sf, o1, s1, s);
                    if r <= num!(length.smallest_size.round) {
                        return Err(crate::refusal::trace(Refusal::Touching, file!(), line!()));
                    }
                    let c = add3(sf.o, scale3(sf.a, s));
                    Ok(Rel::Curves(vec![circle(c, sf.a, r, sf.u0)]))
                }
            }
        }
    }
}

// does the straight line of a cylinder through the point q (on the surface) nowhere run through
// the inside of the face: at no height is there material on both sides of it
fn ends_at(face: &RFace, q: V3) -> bool {
    #[allow(dead_code)] const ASIDE: f64 = crate::numbers::DEFAULT.march.nudge.round_aside;
    let x = face.surf.chart(q)[0];
    let polys: Vec<&crate::round_geo::Poly> = face.polys.iter().collect();
    let mut ys: Vec<f64> = polys.iter().flat_map(|p| p.pts.iter().map(|q| q[1])).collect();
    ys.sort_by(f64::total_cmp);
    ys.dedup_by(|a, b| *a - *b < num!(length.same_point.model));
    let on = |x: f64, y: f64| crate::round_geo::winding(&polys, face.surf.period(), [x, y]) == 1;
    !face.tip && ys.windows(2).all(|w| {
        let y = (w[0] + w[1]) / 2.0;
        !(on(x - num!(march.nudge.round_aside), y) && on(x + num!(march.nudge.round_aside), y))
    })
}

fn plane_cyl(p: &Surf, c: &Surf) -> Result<Rel, Refusal> {
    let n = p.a;
    let a = c.a;
    let cosv = dot3(n, a).abs();
    let sinv = len3(cross3(n, a));
    if sinv < num!(angle.parallel.round) {
        let t = dot3(n, sub3(p.o, c.o)) / dot3(n, a);
        let ctr = add3(c.o, scale3(a, t));
        return Ok(Rel::Curves(vec![circle(ctr, a, c.r, c.u0)]));
    }
    if cosv < num!(angle.square.round) {
        // the plane is parallel to the axis
        let dist = dot3(n, sub3(c.o, p.o));
        let r = c.r;
        if dist.abs() > r + num!(length.contact.boolean_band) {
            return Ok(Rel::Apart);
        }
        if (dist.abs() - r).abs() <= num!(length.contact.boolean_band) {
            return Err(crate::refusal::trace(Refusal::Touching, file!(), line!()));
        }
        let foot = sub3(c.o, scale3(n, dist));
        let w = unit3(cross3(n, a)).ok_or(Refusal::Unsupported)?;
        let s = (r * r - dist * dist).sqrt();
        return Ok(Rel::Curves(vec![
            Curve::Line { p: add3(foot, scale3(w, s)), d: a },
            Curve::Line { p: add3(foot, scale3(w, -s)), d: a },
        ]));
    }
    if cosv < num!(angle.square.round_plane_cyl) {
        return Err(crate::refusal::trace(Refusal::Unsupported, file!(), line!()));
    }
    let t = dot3(n, sub3(p.o, c.o)) / dot3(n, a);
    let ctr = add3(c.o, scale3(a, t));
    let m = perp_unit(a, n).ok_or(Refusal::Unsupported)?;
    let minor = unit3(cross3(n, a)).ok_or(Refusal::Unsupported)?;
    Ok(Rel::Curves(vec![Curve::Conic { c: ctr, ex: scale3(m, c.r / cosv), ey: scale3(minor, c.r) }]))
}

/// the numeric roots of g along a segment, interior only
pub enum Roots {
    Whole,
    Pts(Vec<V3>),
}

fn sgn(x: f64) -> i32 {
    if x > 0.0 {
        1
    } else if x < 0.0 {
        -1
    } else {
        0
    }
}

pub fn roots(geo: &Geo, s: Seg, g: &dyn Fn(V3) -> f64) -> Result<Roots, Refusal> {
    roots_near(geo, s, g, &|_| true)
}

// `roots`, where a mere touch at a place that is not `near` is no reason to refuse
fn roots_near(geo: &Geo, s: Seg, g: &dyn Fn(V3) -> f64, near: &dyn Fn(V3) -> bool) -> Result<Roots, Refusal> {
    let c = &geo.curves[s.curve as usize];
    let (t0, t1) = geo.range(s);
    let sw = t1 - t0;
    let n = match c {
        Curve::Line { .. } => int!(samples.along.round_roots_near, usize),
        Curve::Conic { .. } => ((sw / TAU * 720.0).ceil() as usize).clamp(int!(samples.along.round_roots_near_2), 720),
        Curve::Free(_) => (2 * geo.poly(s).len()).clamp(int!(samples.along.round_roots_near), 2000),
    };
    let tk = |k: usize| t0 + sw * k as f64 / n as f64;
    let f: Vec<f64> = (0..=n).map(|k| g(c.at(tk(k)))).collect();
    if f.iter().all(|v| v.abs() <= num!(length.lies_on.boolean_snap)) {
        return Ok(Roots::Whole);
    }
    let maxabs = f.iter().fold(0.0f64, |m, v| m.max(v.abs()));
    let bisect = |mut lo: f64, mut hi: f64| -> f64 {
        let flo = sgn(g(c.at(lo)));
        for _ in 0..int!(steps.bisection.round_roots_near_2) {
            let mid = 0.5 * (lo + hi);
            if mid == lo || mid == hi {
                break;
            }
            let fm = sgn(g(c.at(mid)));
            if fm == 0 {
                return mid;
            }
            if fm == flo {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        0.5 * (lo + hi)
    };
    let mut ts: Vec<f64> = Vec::new();
    for k in 0..n {
        let (a, b) = (f[k], f[k + 1]);
        if sgn(a) * sgn(b) < 0 {
            ts.push(bisect(tk(k), tk(k + 1)));
        } else if a == 0.0 && k > 0 {
            ts.push(tk(k));
        }
    }
    // a pair of roots (or a touch) between samples: a local minimum of |f| without a change
    for k in 1..n {
        let (a, b, d) = (f[k - 1], f[k], f[k + 1]);
        if b == 0.0 || sgn(a) != sgn(b) || sgn(d) != sgn(b) {
            continue;
        }
        if !(b.abs() <= a.abs() && b.abs() <= d.abs()) || b.abs() > num!(relative.factor_on_tolerance.round_roots_near) * maxabs {
            continue;
        }
        let sg = sgn(b) as f64;
        let (mut lo, mut hi) = (tk(k - 1), tk(k + 1));
        for _ in 0..int!(steps.bisection.round_roots_near) {
            let (m1, m2) = (lo + (hi - lo) / 3.0, hi - (hi - lo) / 3.0);
            if sg * g(c.at(m1)) < sg * g(c.at(m2)) {
                hi = m2;
            } else {
                lo = m1;
            }
        }
        let tm = 0.5 * (lo + hi);
        let fm = g(c.at(tm));
        if sgn(fm) != sgn(b) {
            ts.push(bisect(tk(k - 1), tm));
            ts.push(bisect(tm, tk(k + 1)));
        } else if fm.abs() <= num!(length.contact.boolean_band) && near(c.at(tm)) {
            return Err(crate::refusal::trace(Refusal::Touching, file!(), line!()));
        }
    }
    Ok(Roots::Pts(ts.into_iter().map(|t| c.at(t)).collect()))
}

// what is farther than this from the box of a face has nothing to do with it (mm)
#[allow(dead_code)] const NEAR: f64 = crate::numbers::DEFAULT.march.reach.round_near;

struct Hit {
    p: V3,
    vid: Option<u32>,
}

// where the boundary of x meets the surface of y: vertices on it, and interior crossings. The
// surface goes on beyond the face (a fillet's cylinder all round): what meets it far from the box
// of the face y is left out. Such a place is outside y, on a line of both surfaces just as well as
// off it, so no stretch of the section can begin or end there.
fn edge_hits(geo: &Geo, x: &RFace, y: &RFace) -> Result<Vec<Hit>, Refusal> {
    let mut out = Vec::new();
    let g = |p: V3| y.surf.g(p);
    let m = num!(march.reach.round_near) + 4.0 * geo.tol + y.loose;
    let near = |p: V3| y.in_box(p, m);
    let mut seen: Vec<u32> = Vec::new();
    let mut segs: Vec<Seg> = x.segs().collect();
    segs.sort();
    segs.dedup();
    for &s in &segs {
        for v in [s.a, s.b] {
            if seen.contains(&v) {
                continue;
            }
            seen.push(v);
            let p = geo.p(v);
            if !near(p) {
                continue;
            }
            let d = g(p).abs();
            if d <= num!(length.lies_on.boolean_snap) && y.surf.on_sheet(p) {
                out.push(Hit { p, vid: Some(v) });
            } else if d > num!(length.same_point.boolean_snap) && d <= num!(length.contact.boolean_band) {
                return Err(crate::refusal::trace(Refusal::Touching, file!(), line!()));
            }
        }
        // a straight edge that only touches a cylinder: as two crossings its place would be known
        // to the root of the rounding error only. On the outline of the face (the touch line of a
        // fillet) it is one place, beside the face none
        if let Some(p) = grazing(geo, s, y) {
            match y.locate(geo, p) {
                Ok(Loc::On) => out.push(Hit { p, vid: None }),
                Ok(Loc::Out) => {}
                _ => return Err(crate::refusal::trace(Refusal::Touching, file!(), line!())),
            }
            continue;
        }
        if let Roots::Pts(ps) = roots_near(geo, s, &g, &near)? {
            for p in ps {
                if near(p) && y.surf.on_sheet(p) {
                    out.push(Hit { p, vid: None });
                }
            }
        }
    }
    Ok(out)
}

// the point where a straight edge touches the cylinder of a face without crossing it
fn grazing(geo: &Geo, s: Seg, y: &RFace) -> Option<V3> {
    let Curve::Line { p, d } = &geo.curves[s.curve as usize] else { return None };
    if y.surf.kind != Kind::Cyl {
        return None;
    }
    let square = |v: V3| sub3(v, scale3(y.surf.a, dot3(v, y.surf.a)));
    let (w, e) = (square(sub3(*p, y.surf.o)), square(*d));
    let k = dot3(e, e);
    if k < num!(length.smallest_size.round) {
        return None;
    }
    let t = -dot3(w, e) / k;
    let (t0, t1) = geo.range(s);
    (t > t0 && t < t1 && (len3(add3(w, scale3(e, t))) - y.surf.r).abs() <= num!(length.lies_on.boolean_snap)).then(|| add3(*p, scale3(*d, t)))
}

fn on_curve(c: &Curve, p: V3, tol: f64) -> bool {
    match c {
        Curve::Line { p: p0, d } => {
            let off = sub3(p, *p0);
            len3(sub3(off, scale3(*d, dot3(off, *d)))) <= tol
        }
        Curve::Conic { .. } | Curve::Free(_) => {
            let q = c.at(c.param(p));
            len3(sub3(q, p)) <= tol
        }
    }
}

struct Cand {
    t: f64,
    p: V3,
    vid: Option<u32>,
}

/// sort and merge candidates on the curve, make the stretches and keep those whose middle
/// lies in (or on) every face of `faces`
fn finish(geo: &mut Geo, k: u32, mut cands: Vec<Cand>, faces: &[&RFace]) -> Result<Vec<Seg>, Refusal> {
    let closed = geo.curves[k as usize].closed();
    // a closed spline is only written from its joint to its joint: a vertex there
    if let (Curve::Free(f), true, false) = (&geo.curves[k as usize], closed, cands.is_empty()) {
        cands.push(Cand { t: f.t0, p: f.eval(f.t0).0, vid: None });
    }
    cands.sort_by(|a, b| a.t.partial_cmp(&b.t).unwrap_or(Ordering::Equal));
    let mut reps: Vec<Cand> = Vec::new();
    for c in cands {
        if let Some(r) = reps.last_mut() {
            let d = len3(sub3(r.p, c.p));
            if d <= num!(length.same_point.boolean_snap) {
                if r.vid.is_none() && c.vid.is_some() {
                    *r = c;
                }
                continue;
            }
            if d <= num!(length.contact.boolean_band) {
                return Err(crate::refusal::trace(Refusal::Touching, file!(), line!()));
            }
        }
        reps.push(c);
    }
    if closed && reps.len() > 1 {
        let (a, b) = (&reps[0], &reps[reps.len() - 1]);
        let d = len3(sub3(a.p, b.p));
        if d <= num!(length.same_point.boolean_snap) {
            let last = reps.pop().unwrap_or(Cand { t: 0.0, p: [0.0; 3], vid: None });
            if reps[0].vid.is_none() && last.vid.is_some() {
                reps[0] = last;
            }
        } else if d <= num!(length.contact.boolean_band) {
            return Err(crate::refusal::trace(Refusal::Touching, file!(), line!()));
        }
    }
    let inside = |geo: &Geo, p: V3| -> Result<bool, Refusal> {
        for f in faces {
            if f.locate(geo, p)? == Loc::Out {
                return Ok(false);
            }
        }
        Ok(true)
    };
    let mut ids: Vec<u32> = Vec::new();
    for r in &reps {
        ids.push(match r.vid {
            Some(v) => v,
            None => geo.pool.add(r.p)?,
        });
    }
    let mut out = Vec::new();
    if reps.is_empty() {
        if closed {
            let p = geo.curves[k as usize].at(0.0);
            if inside(geo, p)? {
                let v = geo.pool.add(p)?;
                out.push(Seg { curve: k, a: v, b: v });
            }
        }
        return Ok(out);
    }
    let m = ids.len();
    let pairs: Vec<(u32, u32)> = if closed { (0..m).map(|i| (ids[i], ids[(i + 1) % m])).collect() } else { (0..m.saturating_sub(1)).map(|i| (ids[i], ids[i + 1])).collect() };
    for (a, b) in pairs {
        if a == b && m > 1 {
            continue;
        }
        let seg = if closed {
            Seg { curve: k, a, b }
        } else {
            let (s, _) = geo.line_seg(k, a, b);
            s
        };
        if inside(geo, geo.mid(seg))? {
            out.push(seg);
        }
    }
    Ok(out)
}

/// the segments where two faces with different surfaces touch (to be added to both)
pub fn section(geo: &mut Geo, f: &RFace, g: &RFace, curves: Vec<Curve>) -> Result<Vec<Seg>, Refusal> {
    let hf = edge_hits(geo, f, g)?;
    let hg = edge_hits(geo, g, f)?;
    let mut out = Vec::new();
    for c in curves {
        let (k, _) = geo.intern(c);
        let cv = geo.curves[k as usize].clone();
        let mut cands: Vec<Cand> = Vec::new();
        for h in hf.iter().chain(hg.iter()) {
            if on_curve(&cv, h.p, geo.tol) {
                cands.push(Cand { t: cv.param(h.p), p: h.p, vid: h.vid });
            }
        }
        out.extend(finish(geo, k, cands, &[f, g])?);
    }
    Ok(out)
}

// the function that is zero on the carrier of a curve lying on a surface
fn implicit_on(surf: &Surf, c: &Curve) -> Result<Box<dyn Fn(V3) -> f64>, Refusal> {
    match (surf.kind, c) {
        (Kind::Plane, Curve::Line { p, d }) => {
            let m = unit3(cross3(surf.a, *d)).ok_or(Refusal::Unsupported)?;
            let p = *p;
            Ok(Box::new(move |q| dot3(sub3(q, p), m)))
        }
        (Kind::Plane, Curve::Conic { c: ctr, ex, ey }) => {
            let (ctr, ex, ey) = (*ctr, *ex, *ey);
            let (a, b) = (len3(ex), len3(ey));
            if (a - b).abs() <= num!(length.same_geometry.solids) * a {
                Ok(Box::new(move |q| len3(sub3(q, ctr)) - a))
            } else {
                Ok(Box::new(move |q| {
                    let d = sub3(q, ctr);
                    let (x, y) = (dot3(d, ex) / (a * a), dot3(d, ey) / (b * b));
                    (x * x + y * y - 1.0) * a.min(b)
                }))
            }
        }
        (Kind::Cyl, Curve::Line { p, d }) => {
            if len3(cross3(*d, surf.a)) > num!(angle.parallel.model) {
                return Err(crate::refusal::trace(Refusal::Unsupported, file!(), line!()));
            }
            let rad = perp_unit(sub3(*p, surf.o), surf.a).ok_or(Refusal::Unsupported)?;
            let w = cross3(surf.a, rad);
            let p = *p;
            Ok(Box::new(move |q| dot3(sub3(q, p), w)))
        }
        (Kind::Cyl, Curve::Conic { c: ctr, .. }) | (Kind::Cone, Curve::Conic { c: ctr, .. }) => {
            let n = c.normal();
            let ctr = *ctr;
            Ok(Box::new(move |q| dot3(sub3(q, ctr), n)))
        }
        _ => Err(crate::refusal::trace(Refusal::Unsupported, file!(), line!())),
    }
}

/// the parts of the boundary of `f` that lie in the face `g` of the same surface
pub fn clip_same(geo: &mut Geo, f: &RFace, g: &RFace) -> Result<Vec<Seg>, Refusal> {
    let mut segs: Vec<Seg> = f.segs().collect();
    segs.sort();
    segs.dedup();
    let mut gsegs: Vec<Seg> = g.segs().collect();
    gsegs.sort();
    gsegs.dedup();
    let mut gverts: Vec<u32> = gsegs.iter().flat_map(|s| [s.a, s.b]).collect();
    gverts.sort();
    gverts.dedup();
    let mut out = Vec::new();
    for e in segs {
        let k = e.curve;
        let cv = geo.curves[k as usize].clone();
        let mut cands: Vec<Cand> = Vec::new();
        for v in [e.a, e.b] {
            let p = geo.p(v);
            cands.push(Cand { t: cv.param(p), p, vid: Some(v) });
        }
        for &v in &gverts {
            let p = geo.p(v);
            let d = geo.dist(e, p);
            if d <= num!(length.same_point.boolean_snap) {
                cands.push(Cand { t: cv.param(p), p, vid: Some(v) });
            } else if d <= num!(length.contact.boolean_band) {
                return Err(crate::refusal::trace(Refusal::Touching, file!(), line!()));
            }
        }
        for &s in &gsegs {
            if s.curve == k {
                continue;
            }
            let free = |k: u32| matches!(geo.curves[k as usize], Curve::Free(_));
            if free(s.curve) || free(k) {
                // no function that is zero on a spline: the crossings are looked for along the
                // spline instead; two that may meet are not decided
                let ((al, ah), (bl, bh)) = (geo.bbox(s), geo.bbox(e));
                if (0..3).any(|i| al[i] > bh[i] + geo.tol || bl[i] > ah[i] + geo.tol) {
                    continue;
                }
                if free(k) && free(s.curve) {
                    return Err(crate::refusal::trace(Refusal::Unsupported, file!(), line!()));
                }
                if free(k) {
                    let h = implicit_on(&g.surf, &geo.curves[s.curve as usize])?;
                    if let Roots::Pts(ps) = roots(geo, e, &*h)? {
                        for p in ps {
                            if geo.dist(s, p) <= geo.tol {
                                cands.push(Cand { t: cv.param(p), p, vid: None });
                            }
                        }
                    }
                    continue;
                }
                let h = implicit_on(&g.surf, &cv)?;
                if let Roots::Pts(ps) = roots(geo, s, &*h)? {
                    for p in ps {
                        if geo.dist(e, p) <= geo.tol {
                            cands.push(Cand { t: cv.param(p), p, vid: None });
                        }
                    }
                }
                continue;
            }
            let h = implicit_on(&g.surf, &geo.curves[s.curve as usize])?;
            if let Roots::Pts(ps) = roots(geo, e, &*h)? {
                for p in ps {
                    if geo.dist(s, p) <= geo.tol {
                        cands.push(Cand { t: cv.param(p), p, vid: None });
                    }
                }
            }
        }
        // the ends of e are the first candidates; a closed e with one vertex starts at it
        out.extend(finish_on_seg(geo, e, cands, g)?);
    }
    Ok(out)
}

// like `finish`, for the stretches of one existing segment, tested against one face
fn finish_on_seg(geo: &mut Geo, e: Seg, mut cands: Vec<Cand>, g: &RFace) -> Result<Vec<Seg>, Refusal> {
    let (t0, t1) = geo.range(e);
    let closed_full = e.a == e.b;
    // measure candidates along the segment from its start
    let cv = geo.curves[e.curve as usize].clone();
    let rel = |t: f64| -> f64 {
        cv.beyond(t, t0)
    };
    let len = t1 - t0;
    let turn = cv.period().unwrap_or(TAU);
    cands.retain(|c| {
        let r = rel(c.t);
        r <= len + num!(param.range_end.solids) || (closed_full && r >= turn - num!(param.range_end.solids)) || r >= turn - num!(param.range_end.solids)
    });
    for c in cands.iter_mut() {
        c.t = rel(c.t);
        if c.t > len {
            c.t = if closed_full { 0.0 } else { len.min(c.t) };
        }
        if closed_full && c.t >= turn - num!(param.range_end.solids) {
            c.t = 0.0;
        }
    }
    cands.sort_by(|a, b| a.t.partial_cmp(&b.t).unwrap_or(Ordering::Equal));
    let mut reps: Vec<Cand> = Vec::new();
    for c in cands {
        if let Some(r) = reps.last_mut() {
            let d = len3(sub3(r.p, c.p));
            if d <= num!(length.same_point.boolean_snap) {
                if r.vid.is_none() && c.vid.is_some() {
                    *r = c;
                }
                continue;
            }
            if d <= num!(length.contact.boolean_band) {
                return Err(crate::refusal::trace(Refusal::Touching, file!(), line!()));
            }
        }
        reps.push(c);
    }
    if closed_full && reps.len() > 1 {
        let d = len3(sub3(reps[0].p, reps[reps.len() - 1].p));
        if d <= num!(length.same_point.boolean_snap) {
            let last = reps.pop();
            if let Some(l) = last {
                if reps[0].vid.is_none() && l.vid.is_some() {
                    reps[0] = l;
                }
            }
        }
    }
    let mut ids: Vec<u32> = Vec::new();
    for r in &reps {
        ids.push(match r.vid {
            Some(v) => v,
            None => geo.pool.add(r.p)?,
        });
    }
    let m = ids.len();
    let mut out = Vec::new();
    if m == 0 {
        return Ok(out);
    }
    let pairs: Vec<(u32, u32)> = if closed_full { (0..m).map(|i| (ids[i], ids[(i + 1) % m])).collect() } else { (0..m - 1).map(|i| (ids[i], ids[i + 1])).collect() };
    for (a, b) in pairs {
        if a == b && m > 1 {
            continue;
        }
        let seg = Seg { curve: e.curve, a, b };
        if g.locate(geo, geo.mid(seg))? != Loc::Out {
            out.push(seg);
        }
    }
    Ok(out)
}
