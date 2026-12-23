// the room between an edge and its general fillet: its volume, integrated from the true surfaces
// without the fitted splines, its skin, and what of the body stands in it.
//
// A section square to the path at the length s: polar coordinates (angle, q) about the centre, the
// angle from the first foot (0) over the edge point (`mid`) to the second foot (`full`). The room there
// lies between q = r and the faces. A volume element is (1 - q dir . curl) q dq dangle ds.

use crate::boolean_pool::{add3, len3, scale3};
use crate::drill::{point_tri_dist, seg_tri_dist};
use crate::fillet_clear::{chain, rooms_free, Room, GAP};
use crate::fillet_general_path::{Cut, Pair, Path};
use crate::geom::{dot3, sub3};
use crate::mesh::Mesh;
use crate::model::*;
use crate::refusal::{trace, Refusal};
use crate::spline::gauss;

/// pieces of a face's line in a ring of the skin (the arc has twice as many)
const PARTS: usize = 5;

/// one section of the room
pub(crate) struct Section {
    pub cut: Cut,
    /// the edge point
    pub e: Vec3,
    b: Vec3,
    pub mid: f64,
    pub full: f64,
}

/// a flat end: the plane (point, outward normal) and the length of the path from which on (or up to
/// which) the whole section is inside
#[derive(Clone, Copy, Debug)]
pub(crate) struct Stop {
    pub o: Vec3,
    pub n: Vec3,
    pub clear: f64,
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
        let far = len3(sub3(self.e, self.cut.c));
        let r = pair.r;
        // as if the face were flat between foot and edge
        let mut q = (r / angle.cos().max(0.05)).min(far);
        let mut last = f64::INFINITY;
        for _ in 0..40 {
            let (l, n) = pair.on[k].level(add3(self.cut.c, scale3(dir, q))).ok_or_else(|| trace(Refusal::FilletPath, file!(), line!()))?;
            let slope = dot3(n, dir);
            if l.abs() <= 1e-13 * (1.0 + len3(self.cut.c)) || (l.abs() < 1e-10 * r && l.abs() >= 0.5 * last) {
                return if q >= r * (1.0 - 1e-9) && q <= 4.0 * far { Ok(q.max(r)) } else { Err(trace(Refusal::FilletPath, file!(), line!())) };
            }
            last = l.abs();
            if slope.abs() < 1e-3 {
                break;
            }
            q = (q - (l / slope).clamp(-0.5 * far, 0.5 * far)).max(0.5 * r);
        }
        Err(trace(Refusal::FilletPath, file!(), line!()))
    }

    /// the angle at the part x (0 to 1) of side `k` (0: from foot 1 to the edge, 1: on to foot 2), and its change
    /// with x. The parts are even in the tangent of the angle from the foot: on a flat face even in length, and
    /// the area is a polynomial then, however sharp the edge
    fn turn(&self, k: usize, x: f64) -> (f64, f64) {
        let (span, x) = if k == 0 { (self.mid, x) } else { (self.full - self.mid, 1.0 - x) };
        let (t, by) = if span < 1.55 {
            let w = span.tan();
            ((x * w).atan(), w / (1.0 + x * w * x * w))
        } else {
            (x * span, span)
        };
        (if k == 0 { t } else { self.full - t }, by)
    }

    /// the point at the part `x` of side `k` (see `turn`) and the part `y` of the way from the ball to the
    /// face; with it the change of the angle, way, distance
    fn place(&self, pair: &Pair, k: usize, x: f64, y: f64) -> Result<(Vec3, f64, f64, f64), Refusal> {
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
                if q * bent > 0.99 {
                    // neighbouring sections cross inside the room
                    return Err(trace(Refusal::FilletFolds, file!(), line!()));
                }
                sum += w / 2.0 * span * (q * q / 2.0 - bent * q * q * q / 3.0);
            }
        }
        // less the sector of the ball
        let (sin, cos) = self.full.sin_cos();
        let mean: Vec3 = std::array::from_fn(|i| sin * self.cut.a[0][i] + (1.0 - cos) * self.b[i]);
        Ok(sum - r * r / 2.0 * self.full + r * r * r / 3.0 * dot3(mean, curl))
    }

    /// a chain of points round the section: the edge point, along the first face, the arc, along the second
    /// face. `m` pieces on every part
    pub fn outline(&self, pair: &Pair, m: usize) -> Result<Vec<Vec3>, Refusal> {
        let mut out = vec![self.e];
        for i in (1..m).rev() {
            out.push(self.place(pair, 0, i as f64 / m as f64, 1.0)?.0);
        }
        out.extend((0..=2 * m).map(|i| add3(self.cut.c, scale3(self.dir(self.full * i as f64 / (2 * m) as f64), pair.r))));
        for i in 1..m {
            out.push(self.place(pair, 1, i as f64 / m as f64, 1.0)?.0);
        }
        Ok(out)
    }
}

/// the volume of the room (above 0) and an error estimate: the difference between two rules. Between
/// the ends whole sections are summed; at a slanted end every line of the room is followed to the plane.
pub(crate) fn volume(path: &Path, ends: Option<[Stop; 2]>) -> Result<(f64, f64), Refusal> {
    let section = |s: f64| -> Result<Section, Refusal> { Section::of(path, path.at(s)?) };
    let (lo, hi) = ends.map_or((0.0, path.length()), |e| (e[0].clear, e[1].clear));
    // the pieces: from node to node of the path, as its cubics are smooth only between them
    let mut cuts = vec![lo];
    cuts.extend(path.nodes.iter().map(|n| n.s).filter(|s| *s > lo && *s < hi));
    cuts.push(hi);
    let whole = |order: usize, over: usize| -> Result<f64, Refusal> {
        let (along, over) = (gauss(order), gauss(over));
        let mut sum = 0.0;
        for c in cuts.windows(2) {
            let h = c[1] - c[0];
            for (x, w) in &along {
                let s = c[0] + h * (x + 1.0) / 2.0;
                let (curl, speed) = path.curl(s)?;
                sum += w * h / 2.0 * speed * section(s)?.area(path, curl, &over)?;
            }
        }
        Ok(sum)
    };
    let mut one = whole(4, 12)?;
    let mut err = (whole(3, 12)? - one).abs() + (whole(2, 8)? - whole(2, 12)?).abs();
    let Some(ends) = ends else { return Ok((one, err)) };
    for (i, end) in ends.iter().enumerate() {
        // where a line of the room goes through the plane, from the clear section outwards
        let rim = if i == 0 { 0.0 } else { path.length() };
        let tail = |order: usize| -> Result<f64, Refusal> {
            let rule = gauss(order);
            let mut sum = 0.0;
            for k in 0..2 {
                for (x, wx) in &rule {
                    for (y, wy) in &rule {
                        let (x, y) = ((x + 1.0) / 2.0, (y + 1.0) / 2.0);
                        let off = |s: f64| -> Result<f64, Refusal> { Ok(dot3(sub3(section(s)?.place(&path.pair, k, x, y)?.0, end.o), end.n)) };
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
        if (rim - end.clear).abs() < 1e-9 * path.pair.r {
            continue;
        }
        let (a, b) = (tail(7)?, tail(10)?);
        one += b;
        err += (a - b).abs();
    }
    Ok((one, err))
}

/// the place between `a` (f < 0) and `b` (f > 0) where f is 0
pub(crate) fn root(f: &dyn Fn(f64) -> Result<f64, Refusal>, a: f64, b: f64) -> Result<f64, Refusal> {
    let (mut a, mut b) = (a, b);
    let (mut fa, mut fb) = (f(a)?, f(b)?);
    if fa.abs() < 1e-13 {
        return Ok(a);
    }
    if fa * fb > 0.0 {
        return Err(trace(Refusal::FilletPath, file!(), line!()));
    }
    // false position with halving of the value that stays (Illinois)
    let mut side = 0;
    for i in 0..100 {
        if (b - a).abs() < 1e-14 * (1.0 + a.abs()) {
            break;
        }
        let mut m = (fb * a - fa * b) / (fb - fa);
        if i % 8 == 7 {
            m = (a + b) / 2.0;
        }
        let fm = f(m)?;
        if fm.abs() < 1e-13 {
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

pub(crate) fn skin(path: &Path, ends: Option<[Stop; 2]>, span: [f64; 2], beside: Vec<FaceId>) -> Result<Skin, Refusal> {
    // sections from the places where the edge itself ends; a slanted end is drawn into its plane
    let m = path.nodes.len().clamp(24, 96);
    let steps = if path.closed { m } else { m + 1 };
    let mut rings: Vec<Vec<Vec3>> = Vec::new();
    let mut centres = Vec::new();
    for i in 0..steps {
        let s = span[0] + (span[1] - span[0]) * i as f64 / m as f64;
        let sec = Section::of(path, path.at(s)?)?;
        centres.push(sec.cut.c);
        rings.push(sec.outline(&path.pair, PARTS)?);
    }
    if let Some(e) = ends {
        // (the outermost points pushed along the path into the plane; the rest of the room is beyond
        // no face but the end face, which is looked at on its own)
        for (ring, i) in [(0usize, 0usize), (steps - 1, 1)] {
            let t = path.at(span[i])?.t;
            for p in rings[ring].iter_mut() {
                *p = sub3(*p, scale3(t, dot3(sub3(*p, e[i].o), e[i].n) / dot3(t, e[i].n)));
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
            let l2 = dot3(along, along).max(1e-300);
            off = off.max(len3(sub3(d, scale3(along, dot3(d, along) / l2))) / 2.0);
        }
    }
    for ring in &rings {
        // (not at the feet, where the ring turns back)
        for (_, w) in ring.windows(3).enumerate().filter(|(i, _)| i + 1 != PARTS && i + 1 != 3 * PARTS) {
            off = off.max(len3(std::array::from_fn(|k| w[1][k] - (w[0][k] + w[2][k]) / 2.0)) / 2.0);
        }
    }
    Ok(Skin { room: Room::new(&rings, path.closed, beside), off: off.min(0.2 * path.pair.r), centres })
}

/// is the room free: no other edge of the two faces in it, no other face, and the ball nowhere through one
/// of its two faces. `skip`: edges that may touch it (the edge itself and those beside its ends)
pub(crate) fn free(body: &Body, mesh: &Mesh, chord: f64, sk: &Skin, faces: [FaceId; 2], r: f64, skip: &[EdgeId]) -> Result<(), Refusal> {
    let tris: Vec<([Vec3; 3], Vec3, Vec3)> = boxes(&sk.room.skin, None);
    let lo: Vec3 = std::array::from_fn(|k| tris.iter().map(|t| t.1[k]).fold(f64::MAX, f64::min));
    let hi: Vec3 = std::array::from_fn(|k| tris.iter().map(|t| t.2[k]).fold(f64::MIN, f64::max));
    for f in faces {
        let face = &body.faces[f.0 as usize];
        for &(e, _) in std::iter::once(&face.outer).chain(face.inner.iter()).flatten().filter(|u| !skip.contains(&u.0)) {
            let (pts, off) = chain(body, e).ok_or(Refusal::Unsupported)?;
            let m = GAP + off + sk.off;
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
        let near = r - 3.0 * chord - 1e-6;
        let own = boxes(mesh, Some(f));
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
