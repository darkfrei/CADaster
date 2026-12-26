// the room between an edge and its general fillet: its volume, integrated from the true surfaces
// without the fitted splines, its skin, and what of the body stands in it.
//
// A section square to the path at the length s: polar coordinates (angle, q) about the centre, the
// angle from the first foot (0) over the edge point (`mid`) to the second foot (`full`). The room there
// lies between q = r and the faces. A volume element is (1 - q dir . curl) q dq dangle ds.

use crate::boolean_pool::{add3, len3, scale3};
use crate::drill::{point_tri_dist, seg_tri_dist};
use crate::boxes::{self, edge_box};
use crate::fillet::Look;
use crate::fillet_clear::{bulge, chain, edges_clear, rooms_free, rooms_free_near, Fine, Flock, Room};
use crate::fillet_general_path::{meet, Carrier, Cut, Pair, Path};
use crate::geom::{dot3, sub3};
use crate::mesh::Mesh;
use crate::model::*;
use crate::refusal::{trace, Refusal};
use crate::sphere_torus::EdgeCurve;
use crate::spline::gauss;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

/// pieces of a face's line in a ring of the skin (the arc has twice as many)
#[allow(dead_code)] const PARTS: usize = crate::numbers::DEFAULT.samples.along.fillet_parts as usize;

/// one section of the room
pub(crate) struct Section {
    pub cut: Cut,
    /// the edge point
    pub e: Vec3,
    b: Vec3,
    pub mid: f64,
    pub full: f64,
}

/// the face through which a fillet runs out
#[derive(Clone)]
pub(crate) enum Wall<'a> {
    /// a plane: point and normal, turned so that the edge runs through it along n
    Flat { o: Vec3, n: Vec3 },
    /// any other surface; `sign`: 1 where the edge leaves the material through it, -1 where it comes down on it
    Round { on: Rc<Carrier<'a>>, sign: f64 },
}

impl Wall<'_> {
    /// how far a point is beyond the wall (before it: below 0), and the direction square to it, as the edge runs
    pub fn level(&self, p: Vec3) -> Result<(f64, Vec3), Refusal> {
        match self {
            Wall::Flat { o, n } => Ok((dot3(sub3(p, *o), *n), *n)),
            Wall::Round { on, sign } => on.level(p).map(|(d, n)| (sign * d, scale3(n, *sign))).ok_or_else(|| trace(Refusal::EdgeEndCurved, file!(), line!())),
        }
    }

    pub fn off(&self, p: Vec3) -> Result<f64, Refusal> {
        self.level(p).map(|x| x.0)
    }
}

/// an end: the wall, and the length of the path from which on (or up to which) the whole section is inside.
/// `square`: the wall is the plane of the section at `clear` itself (the fillet goes on in the next one)
pub(crate) struct Stop<'a> {
    pub wall: Wall<'a>,
    pub clear: f64,
    pub square: bool,
    pub lean: Option<Lean<'a>>,
}

/// A joint in which the edge between the two faces of one side leans against the section: the last sections
/// before the joint have their foot on the one face and their corner already on the next one
pub(crate) struct Lean<'a> {
    pub side: usize,
    /// the next face, and the edge between the two, from the foot of the ball in the joint to the old corner
    pub next: Carrier<'a>,
    pub edge: EdgeCurve<'a>,
    pub span: [f64; 2],
    /// the length of the path at which the section goes through the old corner
    pub from: f64,
}

impl Section {
    pub fn of(path: &Path, cut: Cut) -> Result<Section, Refusal> {
        let lost = || trace(Refusal::FilletPath, file!(), line!());
        let e = path.pair.corner(&cut).ok_or_else(lost)?;
        Section::of_corner(&cut, e, path.pair.r)
    }

    /// the section with the known edge point e
    pub fn of_corner(cut: &Cut, e: Vec3, r: f64) -> Result<Section, Refusal> {
        let lost = || trace(Refusal::FilletPath, file!(), line!());
        let cut = *cut;
        let cos = cut.cos();
        let sin = (1.0 - cos * cos).sqrt();
        let b: Vec3 = std::array::from_fn(|i| (cut.a[1][i] - cos * cut.a[0][i]) / sin);
        let v = sub3(e, cut.c);
        let (mid, full) = (dot3(v, b).atan2(dot3(v, cut.a[0])), sin.atan2(cos));
        // the edge is seen between the feet, beyond the ball
        if !(mid > 0.0 && mid < full && len3(v) > r) {
            return Err(lost());
        }
        Ok(Section { cut, e, b, mid, full })
    }

    pub fn dir(&self, t: f64) -> Vec3 {
        let (s, c) = t.sin_cos();
        std::array::from_fn(|i| c * self.cut.a[0][i] + s * self.b[i])
    }

    /// the distance from the centre to face `k` along `dir`
    fn ray(&self, pair: &Pair, k: usize, dir: Vec3, angle: f64) -> Result<f64, Refusal> {
        self.ray_to(&pair.on[k], pair.r, dir, angle)
    }

    fn ray_to(&self, on: &Carrier, r: f64, dir: Vec3, angle: f64) -> Result<f64, Refusal> {
        let far = len3(sub3(self.e, self.cut.c));
        // as if the face were flat between foot and edge
        let mut q = (r / angle.cos().max(num!(guard.division.fillet))).min(far);
        let mut last = f64::INFINITY;
        for _ in 0..int!(steps.newton.fillet_meet) {
            let (l, n) = on.level(add3(self.cut.c, scale3(dir, q))).ok_or_else(|| trace(Refusal::FilletPath, file!(), line!()))?;
            let slope = dot3(n, dir);
            if l.abs() <= num!(iterate.residual.fillet) * (1.0 + len3(self.cut.c)) || (l.abs() < num!(iterate.residual.boolean_meet) * r && l.abs() >= num!(iterate.residual.fillet_ray_to) * last) {
                return if q >= r * (1.0 - num!(relative.factor_on_tolerance.fillet_lay_of)) && q <= num!(limit.largest_size.fillet_ray_to) * far { Ok(q.max(r)) } else { Err(trace(Refusal::FilletPath, file!(), line!())) };
            }
            last = l.abs();
            if slope.abs() < num!(iterate.residual.defeature) {
                break;
            }
            q = (q - (l / slope).clamp(-num!(march.step.fillet_ray_to) * far, num!(march.step.fillet_ray_to) * far)).max(num!(march.step.fillet_ray_to) * r);
        }
        Err(trace(Refusal::FilletPath, file!(), line!()))
    }

    /// the angle at the part x (0 to 1) of side `k` (0: from foot 1 to the edge, 1: on to foot 2), and its change
    /// with x. The parts are even in the tangent of the angle from the foot: on a flat face even in length, and
    /// the area is a polynomial then, however sharp the edge
    fn turn(&self, k: usize, x: f64) -> (f64, f64) {
        let (span, x) = if k == 0 { (self.mid, x) } else { (self.full - self.mid, 1.0 - x) };
        let (t, by) = if span < num!(angle.limit.fillet_turn_2) {
            let w = span.tan();
            ((x * w).atan(), w / (1.0 + x * w * x * w))
        } else {
            (x * span, span)
        };
        (if k == 0 { t } else { self.full - t }, by)
    }

    /// the point at the part `x` of side `k` (see `turn`) and the part `y` of the way from the ball to the
    /// face; with it the change of the angle, way, distance
    pub fn place(&self, pair: &Pair, k: usize, x: f64, y: f64) -> Result<(Vec3, f64, f64, f64), Refusal> {
        let r = pair.r;
        let (t, span) = self.turn(k, x);
        let dir = self.dir(t);
        let w = self.ray(pair, k, dir, if k == 0 { t } else { self.full - t })? - r;
        let q = r + y * w;
        Ok((add3(self.cut.c, scale3(dir, q)), span, w, q))
    }

    // its area, with the stretch by the curl of the path
    fn area(&self, path: &Path, curl: Vec3, rule: &[(f64, f64)]) -> Result<f64, Refusal> {
        let r = path.pair.r;
        let mut sum = 0.0;
        for k in 0..2 {
            for (x, w) in rule {
                let (t, span) = self.turn(k, (x + 1.0) / 2.0);
                let dir = self.dir(t);
                let q = self.ray(&path.pair, k, dir, if k == 0 { t } else { self.full - t })?;
                let bent = dot3(dir, curl);
                if q * bent > num!(relative.factor_on_tolerance.fillet_area) {
                    // neighbouring sections cross inside the room
                    return Err(trace(Refusal::FilletFolds, file!(), line!()));
                }
                sum += w / 2.0 * span * (q * q / 2.0 - bent * q * q * q / 3.0);
            }
        }
        Ok(sum - self.sector(r, curl))
    }

    // the sector of the ball
    fn sector(&self, r: f64, curl: Vec3) -> f64 {
        let (sin, cos) = self.full.sin_cos();
        let mean: Vec3 = std::array::from_fn(|i| sin * self.cut.a[0][i] + (1.0 - cos) * self.b[i]);
        r * r / 2.0 * self.full - r * r * r / 3.0 * dot3(mean, curl)
    }

    /// as `area`, for a section between the old corner and a leaning joint: one side goes over from its face to the
    /// next one where the edge between them meets the section
    fn area_over(&self, path: &Path, curl: Vec3, rule: &[(f64, f64)], lean: &Lean) -> Result<f64, Refusal> {
        let lost = || trace(Refusal::FilletPath, file!(), line!());
        let (pair, r, k) = (&path.pair, path.pair.r, lean.side);
        let angle = |p: Vec3| { let v = sub3(p, self.cut.c); dot3(v, self.b).atan2(dot3(v, self.cut.a[0])) };
        let off = |z: f64| -> Result<f64, Refusal> { Ok(dot3(sub3((lean.edge.at)(z).0, self.cut.c), self.cut.t)) };
        // (at the ends of the stretch a rounding may put the place just beyond)
        let (f0, f1) = (off(lean.span[0])?, off(lean.span[1])?);
        let z = if f0 * f1 > 0.0 { lean.span[usize::from(f1.abs() < f0.abs())] } else { root(&off, lean.span[0], lean.span[1])? };
        let over = angle((lean.edge.at)(z).0);
        let on = if k == 0 { [&lean.next, &pair.on[1]] } else { [&pair.on[0], &lean.next] };
        let corner = angle(meet(on, r, self.e, self.cut.t, 0.0).ok_or_else(lost)?.0);
        // from the foot of side `s` between two angles counted from that foot
        let piece = |s: usize, on: &Carrier, a: f64, b: f64| -> Result<f64, Refusal> {
            if b > num!(angle.limit.fillet_turn_2) || a < -num!(angle.limit.fillet_area_over) {
                return Err(lost());
            }
            let (ta, tb) = (a.tan(), b.tan());
            let mut sum = 0.0;
            for (x, w) in rule {
                let y = ta + (tb - ta) * (x + 1.0) / 2.0;
                let t = y.atan();
                let dir = self.dir(if s == 0 { t } else { self.full - t });
                let q = self.ray_to(on, r, dir, t)?;
                let bent = dot3(dir, curl);
                if q * bent > num!(relative.factor_on_tolerance.fillet_area) {
                    return Err(trace(Refusal::FilletFolds, file!(), line!()));
                }
                sum += w / 2.0 * (tb - ta) / (1.0 + y * y) * (q * q / 2.0 - bent * q * q * q / 3.0);
            }
            Ok(sum)
        };
        let from = |s: usize, t: f64| if s == 0 { t } else { self.full - t };
        let sum = piece(k, &pair.on[k], 0.0, from(k, over))? + piece(k, &lean.next, from(k, over), from(k, corner))? + piece(1 - k, &pair.on[1 - k], 0.0, from(1 - k, corner))?;
        Ok(sum - self.sector(r, curl))
    }

    /// a chain of points round the section: the edge point, along the first face, the arc, along the second
    /// face. `m` pieces on every part
    pub fn outline(&self, pair: &Pair, m: usize) -> Result<Vec<Vec3>, Refusal> {
        let mut out = vec![self.e];
        for i in (1..m).rev() {
            out.push(self.place(pair, 0, i as f64 / m as f64, 1.0)?.0);
        }
        out.extend((0..=2 * m).map(|i| add3(self.cut.c, scale3(self.dir(self.full * i as f64 / (2 * m) as f64), pair.r))));
        for i in (1..m).rev() {
            out.push(self.place(pair, 1, i as f64 / m as f64, 1.0)?.0);
        }
        Ok(out)
    }
}

/// the volume of the room (above 0) and an error estimate: the difference between two rules. Between
/// the ends whole sections are summed; at a slanted end every line of the room is followed to the plane.
pub(crate) fn volume(path: &Path, ends: Option<&[Stop; 2]>) -> Result<(f64, f64), Refusal> {
    let section = |s: f64| -> Result<Section, Refusal> { Section::of(path, path.at(s)?) };
    let (lo, hi) = ends.map_or((0.0, path.length()), |e| (e[0].clear, e[1].clear));
    // the pieces: from node to node of the path, as its cubics are smooth only between them
    let mut cuts = vec![lo];
    cuts.extend(path.nodes.iter().map(|n| n.s).filter(|s| *s > lo && *s < hi));
    // (between an old corner and a leaning joint the sections are of another kind)
    let lean = |k: usize| ends.and_then(|e| e[k].lean.as_ref());
    let kind = |s: f64| lean(0).filter(|l| s < l.from).or(lean(1).filter(|l| s > l.from));
    cuts.extend((0..2).filter_map(lean).map(|l| l.from).filter(|s| *s > lo && *s < hi));
    cuts.push(hi);
    cuts.sort_by(f64::total_cmp);
    // (the rules across are asked for several times with the same sections: these, and the sums, are worked out once)
    let sums: RefCell<HashMap<(usize, usize), f64>> = Default::default();
    let sections: RefCell<HashMap<usize, Vec<(Vec3, f64, Section)>>> = Default::default();
    let whole = |order: usize, over: usize| -> Result<f64, Refusal> {
        if let Some(sum) = sums.borrow().get(&(order, over)) {
            return Ok(*sum);
        }
        let key = (order, over);
        let (along, over) = (gauss(order), gauss(over));
        let mut held = sections.borrow_mut();
        let known = held.entry(order).or_default();
        let (mut sum, mut i) = (0.0, 0);
        for c in cuts.windows(2) {
            let h = c[1] - c[0];
            for (x, w) in &along {
                let s = c[0] + h * (x + 1.0) / 2.0;
                if known.len() == i {
                    let (curl, speed) = path.curl(s)?;
                    known.push((curl, speed, section(s)?));
                }
                let (curl, speed, sec) = &known[i];
                i += 1;
                sum += w * h / 2.0 * speed * match kind(s) {
                    None => sec.area(path, *curl, &over)?,
                    Some(l) => sec.area_over(path, *curl, &over, l)?,
                };
            }
        }
        sums.borrow_mut().insert(key, sum);
        Ok(sum)
    };
    // (at a sharp edge the lines along a round face are long: finer rules across)
    let (mut over, mut part) = (12, 8);
    let mut across = (whole(2, part)? - whole(2, over)?).abs();
    let size = whole(2, over)?;
    while across > num!(relative.result_check.fillet_volume) * size && over < int!(steps.retries.fillet_volume) {
        (over, part) = (2 * over, over);
        across = (whole(2, part)? - whole(2, over)?).abs();
    }
    let mut one = whole(4, over)?;
    let mut err = (whole(3, over)? - one).abs() + across;
    let Some(ends) = ends else { return Ok((one, err)) };
    for (i, end) in ends.iter().enumerate() {
        // where a line of the room goes through the plane, from the clear section outwards
        if end.square {
            continue;
        }
        let rim = if i == 0 { 0.0 } else { path.length() };
        let tail = |order: usize| -> Result<f64, Refusal> {
            let rule = gauss(order);
            let mut sum = 0.0;
            for k in 0..2 {
                for (x, wx) in &rule {
                    for (y, wy) in &rule {
                        let (x, y) = ((x + 1.0) / 2.0, (y + 1.0) / 2.0);
                        let off = |s: f64| -> Result<f64, Refusal> { end.wall.off(section(s)?.place(&path.pair, k, x, y)?.0) };
                        let s = root(&off, end.clear, rim)?;
                        for (z, wz) in &rule {
                            let at = end.clear + (s - end.clear) * (z + 1.0) / 2.0;
                            let (p, (c, speed)) = (section(at)?, path.curl(at)?);
                            let (_, span, way, q) = p.place(&path.pair, k, x, y)?;
                            let t = p.turn(k, x).0;
                            sum += wx * wy * wz / 8.0 * speed * (s - end.clear).abs() * span * way * q * (1.0 - q * dot3(p.dir(t), c));
                        }
                    }
                }
            }
            Ok(sum)
        };
        if (rim - end.clear).abs() < num!(relative.result_check.fillet_proven_2) * path.pair.r {
            continue;
        }
        let (mut a, mut b) = (tail(7)?, tail(10)?);
        if (a - b).abs() > num!(relative.result_check.fillet_volume) * one && matches!(end.wall, Wall::Round { .. }) {
            // (a round wall: the lengths of the lines are no polynomial)
            (a, b) = (b, tail(16)?);
        }
        one += b;
        err += (a - b).abs();
    }
    Ok((one, err))
}

/// the place between `a` (f < 0) and `b` (f > 0) where f is 0
pub(crate) fn root(f: &dyn Fn(f64) -> Result<f64, Refusal>, a: f64, b: f64) -> Result<f64, Refusal> {
    let (mut a, mut b) = (a, b);
    let (mut fa, mut fb) = (f(a)?, f(b)?);
    if fa.abs() < num!(iterate.residual.fillet) {
        return Ok(a);
    }
    if fa * fb > 0.0 {
        return Err(trace(Refusal::FilletPath, file!(), line!()));
    }
    // false position with halving of the value that stays (Illinois)
    let mut side = 0;
    for i in 0..int!(steps.bisection.fillet_root) {
        if (b - a).abs() < num!(iterate.param_still.boolean_locate) * (1.0 + a.abs()) {
            break;
        }
        let mut m = (fb * a - fa * b) / (fb - fa);
        if i % 8 == 7 {
            m = (a + b) / 2.0;
        }
        let fm = f(m)?;
        if fm.abs() < num!(iterate.residual.fillet) {
            return Ok(m);
        }
        if fm * fb > 0.0 {
            (b, fb) = (m, fm);
            if side == -1 {
                fa /= 2.0;
            }
            side = -1;
        } else {
            (a, fa) = (m, fm);
            if side == 1 {
                fb /= 2.0;
            }
            side = 1;
        }
    }
    Ok((a + b) / 2.0)
}

/// the room as a skin of triangles, and how far the true skin may lie off it
pub(crate) struct Skin {
    pub room: Room,
    pub off: f64,
    pub centres: Vec<Vec3>,
}

pub(crate) fn skin(path: &Path, ends: Option<&[Stop; 2]>, span: [f64; 2], beside: Vec<FaceId>) -> Result<Skin, Refusal> {
    // sections from the places where the edge itself ends; a slanted end is drawn into its plane
    let m = path.nodes.len().clamp(int!(samples.along.fillet_end_free), 96);
    let steps = if path.closed { m } else { m + 1 };
    let mut rings: Vec<Vec<Vec3>> = Vec::new();
    let mut centres = Vec::new();
    for i in 0..steps {
        let s = span[0] + (span[1] - span[0]) * i as f64 / m as f64;
        let sec = Section::of(path, path.at(s)?)?;
        centres.push(sec.cut.c);
        rings.push(sec.outline(&path.pair, int!(samples.along.fillet_parts, usize))?);
    }
    if let Some(e) = ends {
        // (the outermost points pushed along the path into the plane; the rest of the room is beyond
        // no face but the end face, which is looked at on its own)
        for (ring, i) in [(0usize, 0usize), (steps - 1, 1)] {
            if e[i].square {
                continue;
            }
            let t = path.at(span[i])?.t;
            for p in rings[ring].iter_mut() {
                for _ in 0..if matches!(e[i].wall, Wall::Flat { .. }) { 1 } else { 8 } {
                    let (off, n) = e[i].wall.level(*p)?;
                    let lean = dot3(t, n);
                    if lean.abs() < num!(angle.limit.fillet_skin) {
                        return Err(trace(Refusal::EdgeEndSlanted, file!(), line!()));
                    }
                    *p = sub3(*p, scale3(t, off / lean));
                }
            }
        }
    }
    // how far the middle ring is from the chord of its neighbours: about four times what a ring is
    let mut off = 0.0f64;
    let n = rings.len();
    for i in 1..n - 1 {
        for j in 0..rings[i].len() {
            let d: Vec3 = std::array::from_fn(|k| rings[i][j][k] - (rings[i - 1][j][k] + rings[i + 1][j][k]) / 2.0);
            // (not the way along the path)
            let along = sub3(rings[i + 1][j], rings[i - 1][j]);
            let l2 = dot3(along, along).max(num!(guard.division.mesh));
            off = off.max(len3(sub3(d, scale3(along, dot3(d, along) / l2))) / 2.0);
        }
    }
    for ring in &rings {
        // (not at the feet, where the ring turns back)
        for (_, w) in ring.windows(3).enumerate().filter(|(i, _)| i + 1 != int!(samples.along.fillet_parts, usize) && i + 1 != 3 * int!(samples.along.fillet_parts, usize)) {
            off = off.max(len3(std::array::from_fn(|k| w[1][k] - (w[0][k] + w[2][k]) / 2.0)) / 2.0);
        }
    }
    Ok(Skin { room: Room::new(&rings, path.closed, beside), off: off.min(num!(march.step.fillet_follow_2) * path.pair.r), centres })
}

/// is the room free: no other edge of the two faces in it, no other face, and the ball nowhere through one
/// of its two faces or of those `near_by` (the faces of the next fillets of a chain). `skip`: edges that may touch it (the edge itself and those beside its ends)
pub(crate) fn free(body: &Body, mesh: &Mesh, chord: f64, sk: &Skin, faces: [FaceId; 2], near_by: &[FaceId], r: f64, skip: &[EdgeId]) -> Result<(), Refusal> {
    let tris: Vec<([Vec3; 3], Vec3, Vec3)> = boxes(&sk.room.skin, None);
    let lo: Vec3 = std::array::from_fn(|k| tris.iter().map(|t| t.1[k]).fold(f64::MAX, f64::min));
    let hi: Vec3 = std::array::from_fn(|k| tris.iter().map(|t| t.2[k]).fold(f64::MIN, f64::max));
    for f in faces {
        let face = &body.faces[f.0 as usize];
        for &(e, _) in std::iter::once(&face.outer).chain(face.inner.iter()).flatten().filter(|u| !skip.contains(&u.0)) {
            let (pts, off) = chain(body, e).ok_or(Refusal::Unsupported)?;
            let m = num!(length.margin.fillet_gap) + off + sk.off;
            for w in pts.windows(2) {
                let (a, b): (Vec3, Vec3) = (std::array::from_fn(|k| w[0][k].min(w[1][k]) - m), std::array::from_fn(|k| w[0][k].max(w[1][k]) + m));
                if (0..3).any(|k| a[k] > hi[k] || b[k] < lo[k]) {
                    continue;
                }
                if tris.iter().any(|t| (0..3).all(|k| a[k] <= t.2[k] && b[k] >= t.1[k]) && seg_tri_dist(w[0], w[1], &t.0) <= m) {
                    return Err(trace(Refusal::RadiusTooLarge, file!(), line!()));
                }
            }
        }
    }
    let near = r - num!(mesh.heuristic.fillet_free) * chord - num!(relative.factor_on_tolerance.fillet_free);
    for f in faces.iter().chain(near_by) {
        let own = boxes(mesh, Some(*f));
        for c in &sk.centres {
            if own.iter().any(|t| (0..3).all(|k| c[k] + near > t.1[k] && c[k] - near < t.2[k]) && point_tri_dist(*c, &t.0) < near) {
                return Err(trace(Refusal::RadiusTooLarge, file!(), line!()));
            }
        }
    }
    if !rooms_free(body, mesh, chord.max(sk.off / 2.0), std::slice::from_ref(&sk.room)) {
        return Err(trace(Refusal::FilletBlocked, file!(), line!()));
    }
    Ok(())
}

/// The question of `free`, asked only of what is near (as `rooms_free_near`): of the edges of the two faces those whose box
/// comes near the room, and meshes of single faces in place of one of the whole body. `centres` against the face `f` itself:
/// the ball's centre has the distance r from the surface under a plane, a cylinder, a cone, a ball or a ring (that is how it was found, and
/// for these forms it is the distance from the whole surface), and the triangles lie within a chord of the surface; `tight`: the
/// edges, too. So the ball cannot reach through these. A spline surface that surely stays clear of the ball by a chord more
/// (`Cover`) cannot let it through either. The others are meshed and asked
#[allow(clippy::too_many_arguments)]
pub(crate) fn free_near(fine: &Fine, chord: f64, sk: &Skin, faces: [FaceId; 2], near_by: &[FaceId], r: f64, skip: &[EdgeId], tight: bool) -> Result<(), Refusal> {
    let body = fine.at.body;
    let skin = Flock::new(&sk.room.skin);
    for f in faces {
        let face = &body.faces[f.0 as usize];
        for &(e, _) in std::iter::once(&face.outer).chain(face.inner.iter()).flatten().filter(|u| !skip.contains(&u.0)) {
            let of = edge_box(body, e);
            if boxes::apart(&of, &skin.all(), num!(relative.factor_on_tolerance.fillet_free_on_plane_near) * num!(length.contact.fillet_gap) + bulge(body, e, &of) + sk.off) {
                continue;
            }
            let (pts, off) = chain(body, e).ok_or(Refusal::Unsupported)?;
            if pts.windows(2).any(|w| skin.meets_line(w[0], w[1], num!(length.contact.fillet_gap) + off + sk.off)) {
                return Err(trace(Refusal::RadiusTooLarge, file!(), line!()));
            }
        }
    }
    let near = r - num!(mesh.heuristic.fillet_free) * chord - num!(relative.factor_on_tolerance.fillet_free);
    for f in faces.iter().chain(near_by).filter(|_| near > 0.0) {
        let face = &body.faces[f.0 as usize];
        if tight && !matches!(face.surface, Surface::Spline(_) | Surface::Screw { .. }) {
            let on = fine.at.carrier(*f).ok_or(Refusal::EdgeKind)?;
            if sk.centres.iter().all(|c| on.level(*c).is_some_and(|l| l.0.abs() >= near + num!(mesh.heuristic.fillet_free_near) * chord)) {
                continue;
            }
        }
        if tight && fine.cover(*f).is_some_and(|s| sk.centres.iter().all(|c| s.clear_of_ball(*c, near + num!(mesh.heuristic.fillet_free_near) * chord))) {
            continue;
        }
        let (own, _) = fine.face(*f)?;
        if sk.centres.iter().any(|c| own.nearer(*c, near)) {
            return Err(trace(Refusal::RadiusTooLarge, file!(), line!()));
        }
    }
    if !rooms_free_near(fine, chord.max(sk.off / 2.0), std::slice::from_ref(&sk.room))? {
        return Err(trace(Refusal::FilletBlocked, file!(), line!()));
    }
    Ok(())
}

/// do two rooms of one chain keep clear of each other
pub(crate) fn apart(a: &Skin, b: &Skin) -> bool {
    let (s, t) = (boxes(&a.room.skin, None), boxes(&b.room.skin, None));
    let whole = |x: &[Boxed]| -> (Vec3, Vec3) { (std::array::from_fn(|k| x.iter().map(|t| t.1[k]).fold(f64::MAX, f64::min)), std::array::from_fn(|k| x.iter().map(|t| t.2[k]).fold(f64::MIN, f64::max))) };
    let m = num!(length.margin.fillet_gap) + a.off + b.off;
    let clear = |x: &(Vec3, Vec3), y: &(Vec3, Vec3)| (0..3).any(|k| x.0[k] > y.1[k] + m || y.0[k] > x.1[k] + m);
    let (ba, bb) = (whole(&s), whole(&t));
    if clear(&ba, &bb) {
        return true;
    }
    let s: Vec<_> = s.into_iter().filter(|x| !clear(&(x.1, x.2), &bb)).collect();
    let t: Vec<_> = t.into_iter().filter(|x| !clear(&(x.1, x.2), &ba)).collect();
    let touch = |x: &Boxed, y: &Boxed| (0..3).any(|k| seg_tri_dist(x.0[k], x.0[(k + 1) % 3], &y.0) <= m || seg_tri_dist(y.0[k], y.0[(k + 1) % 3], &x.0) <= m);
    let ok = s.iter().all(|x| t.iter().all(|y| clear(&(x.1, x.2), &(y.1, y.2)) || !touch(x, y)));
    if !ok && std::env::var_os("CADASTER_TRACE").is_some() {
        eprintln!("rooms of one chain meet: off {} {} boxes {ba:?} {bb:?}", a.off, b.off);
    }
    ok
}

/// the piece of a round wall that the room of a fillet meets is free of the other edges of that face
pub(crate) fn wall_free(look: Look, body: &Body, face: FaceId, path: &Path, end: &Stop, last: bool, skip: &[EdgeId]) -> Result<(), Refusal> {
    #[allow(dead_code)] const N: usize = crate::numbers::DEFAULT.samples.along.fillet_n_2 as usize;
    let rim = if last { path.length() } else { 0.0 };
    let mut grid: Vec<Vec<Vec3>> = Vec::new();
    for k in 0..2 {
        for i in usize::from(k == 1)..=int!(samples.along.fillet_n_2, usize) {
            // (from the first foot over the edge to the second one; not at the feet, where the way is 0)
            let x = i as f64 / int!(samples.along.fillet_n_2, usize) as f64;
            let line = (0..=int!(samples.along.fillet_n_2, usize) / 2).map(|j| {
                let y = 2.0 * j as f64 / int!(samples.along.fillet_n_2, usize) as f64;
                let at = |s: f64| -> Result<Vec3, Refusal> { Ok(Section::of(path, path.at(s)?)?.place(&path.pair, k, x, y)?.0) };
                at(root(&|s| end.wall.off(at(s)?), end.clear, rim)?)
            });
            grid.push(line.collect::<Result<_, _>>()?);
        }
    }
    let mut tris: Vec<[Vec3; 3]> = Vec::new();
    let mut off = 0.0f64;
    for w in grid.windows(2) {
        for j in 0..int!(samples.along.fillet_n_2, usize) / 2 {
            let (a, b, c, d) = (w[0][j], w[1][j], w[1][j + 1], w[0][j + 1]);
            for (x, y) in [(a, c), (b, d), (a, b), (c, d), (a, d), (b, c)] {
                off = off.max(end.wall.off(std::array::from_fn(|i| (x[i] + y[i]) / 2.0))?.abs());
            }
            tris.extend([[a, b, c], [a, c, d]]);
        }
    }
    if look == Look::Near {
        return if edges_clear(body, face, &tris, 2.0 * off, skip)? { Ok(()) } else { Err(trace(Refusal::FilletBlocked, file!(), line!())) };
    }
    let f = &body.faces[face.0 as usize];
    for &(e, _) in std::iter::once(&f.outer).chain(f.inner.iter()).flatten().filter(|u| !skip.contains(&u.0)) {
        let (pts, bulge) = chain(body, e).ok_or(Refusal::Unsupported)?;
        let m = num!(length.margin.fillet_gap) + bulge + 2.0 * off;
        if pts.windows(2).any(|w| tris.iter().any(|t| seg_tri_dist(w[0], w[1], t) <= m)) {
            return Err(trace(Refusal::FilletBlocked, file!(), line!()));
        }
    }
    Ok(())
}

type Boxed = ([Vec3; 3], Vec3, Vec3);

fn boxes(m: &Mesh, of: Option<FaceId>) -> Vec<([Vec3; 3], Vec3, Vec3)> {
    m.triangles
        .iter()
        .zip(&m.face_of)
        .filter(|(_, f)| of.map_or(true, |g| **f == g.0))
        .map(|(t, _)| {
            let t = t.map(|i| m.points[i as usize]);
            let side = |f: fn(f64, f64) -> f64| std::array::from_fn(|k| f(f(t[0][k], t[1][k]), t[2][k]));
            (t, side(f64::min), side(f64::max))
        })
        .collect()
}
