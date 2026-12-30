//! A vase of two spirals without creases: the two sections are blended into one at every height.
//!
//! The union of two spirals of one section takes at every place the outer one of two radii, r = max(a, b). Where they are equal its wall
//! has a crease: along the upright seams between the lobes, and all round where the two sections lie on each other. Here the larger one
//! is taken softly: r = w ln(e^(a / w) + e^(b / w)). That is one smooth function of angle and height, so nothing has to be cut or
//! united: seams, level rings and the places where they cross (there a - b is a saddle) are all the same formula. It adds w ln 2 at a
//! crease and dies out quickly beside it. A crease in which the slopes of two straight walls differ by g gets the radius 4 w / g^2: w is
//! chosen so that the SHARPEST seam gets the radius that is asked; a flatter crease, as the level ones are, gets a larger one.
//!
//! The wall is a grid of points of that function with a cubic spline through them, round about and up, in four faces that run into each
//! other without a jump of slope or curvature.

use crate::model::*;
use crate::outline::Outline;
use crate::plane;
use crate::refusal::Refusal;
use crate::spline::SplineCurve;
use crate::spline_surface::SplineSurface;
use crate::twist::{laws, moved_in, runs, Law, Run, Vase, VaseRefusal};
use std::f64::consts::TAU;
use std::sync::Arc;

/// what came out
#[derive(Clone, Debug, PartialEq)]
pub struct VaseBlended {
    pub body: Body,
    pub volume: f64,
    /// the largest measured distance (mm) of the wall from the formula
    pub error: f64,
    /// how much the wall stands out at a crease (mm): it is filled so high
    pub filled: f64,
    /// where only the level creases are rounded: the stretches of height in which the wall was changed (vase_rings.rs)
    pub bands: Vec<[f64; 2]>,
    /// [height, largest radius] where it is narrowest and widest
    pub narrow: [f64; 2],
    pub wide: [f64; 2],
}

/// faces round about
const PARTS: usize = 4;

pub(crate) fn no<T>(why: Refusal, z: Option<f64>, text: &str) -> Result<T, VaseRefusal> {
    Err(VaseRefusal { why, z, text: text.into() })
}

/// a section by angle: every ray from the axis meets it once
pub(crate) struct Polar {
    sides: Vec<Run>,
    /// the angles at which the sides begin, rising from the first one
    from: Vec<f64>,
}

impl Polar {
    pub(crate) fn new(sides: Vec<Run>) -> Option<Polar> {
        let angle = |p: [f64; 2]| p[1].atan2(p[0]);
        let mut from = vec![angle(sides[0].p)];
        for r in &sides {
            // (a side turns less than half round seen from the axis, but a full circle)
            let n = int!(samples.along.vase_blend_side);
            for i in 0..=n {
                let x = f64::from(i) / n as f64;
                if plane::cross(r.at(x), r.way(x)) <= num!(length.smallest_size.geom_tol) {
                    return None;
                }
            }
            let mut by = 0.0;
            for i in 0..n {
                let (a, b) = (r.at(f64::from(i) / n as f64), r.at(f64::from(i + 1) / n as f64));
                by += plane::cross(a, b).atan2(plane::dot(a, b));
            }
            from.push(from[from.len() - 1] + by);
        }
        ((from[from.len() - 1] - from[0] - TAU).abs() < num!(angle.full_turn.vase_blend)).then_some(Polar { sides, from })
    }

    /// the largest angle between two sides at a joint
    fn corner(&self) -> f64 {
        let n = self.sides.len();
        (0..n).map(|i| { let (a, b) = (self.sides[i].way(1.0), self.sides[(i + 1) % n].way(0.0)); plane::cross(a, b).atan2(plane::dot(a, b)).abs() }).fold(0.0, f64::max)
    }

    /// the radius at an angle, and how it changes with it
    pub(crate) fn at(&self, angle: f64) -> [f64; 2] {
        let w = self.from[0] + (angle - self.from[0]).rem_euclid(TAU);
        let k = self.from[1..self.sides.len()].partition_point(|a| *a <= w);
        let r = &self.sides[k];
        let (s, c) = w.sin_cos();
        let d = [c, s];
        // where along the side: from an even share on by Newton steps, held inside
        let (mut lo, mut hi) = (0.0, 1.0);
        let mut x = ((w - self.from[k]) / (self.from[k + 1] - self.from[k])).clamp(0.0, 1.0);
        let far = |x: f64| plane::cross(d, r.at(x));
        if r.arc.is_none() && r.bend.is_none() {
            let (a, b) = (plane::cross(d, r.p), plane::cross(d, r.q));
            x = if a == b { 0.0 } else { (a / (a - b)).clamp(0.0, 1.0) };
        } else {
            for _ in 0..int!(steps.newton.vase_blend) {
                let f = far(x);
                if f > 0.0 { hi = x } else { lo = x }
                let h = num!(param.difference_step.vase_blend);
                let slope = (far(x + h) - far(x - h)) / (2.0 * h);
                let y = x - f / slope;
                let y = if y > lo && y < hi { y } else { (lo + hi) / 2.0 };
                if (y - x).abs() < num!(iterate.param_still.vase_blend) {
                    x = y;
                    break;
                }
                x = y;
            }
        }
        let (p, t) = (r.at(x), r.way(x));
        let rho = plane::dot(p, d);
        [rho, rho * plane::dot(t, d) / plane::cross(d, t)]
    }
}

// the softer larger one of two numbers
fn soft(a: f64, b: f64, w: f64) -> f64 {
    a.max(b) + w * (-(a - b).abs() / w).exp().ln_1p()
}

/// the outside of the two (or their hollow: the section moved inwards by the wall)
#[derive(Clone, Copy)]
pub(crate) struct Blend<'x> {
    pub(crate) drawn: &'x [Run],
    pub(crate) whole: &'x Polar,
    pub(crate) size: &'x Law,
    pub(crate) turn: [&'x Law; 2],
    pub(crate) wall: f64,
    pub(crate) w: f64,
}

impl Blend<'_> {
    // the section at a height at the scale 1
    pub(crate) fn section(&self, z: f64) -> Result<std::borrow::Cow<'_, Polar>, VaseRefusal> {
        if self.wall == 0.0 {
            return Ok(std::borrow::Cow::Borrowed(self.whole));
        }
        let k = self.size.at(z)[0];
        match moved_in(self.drawn, self.wall / k).and_then(Polar::new) {
            Some(p) => Ok(std::borrow::Cow::Owned(p)),
            None => no(Refusal::WallTooThick, Some(z), "the wall is too thick for the section there"),
        }
    }

    /// The heights between which the laws are one curve each (at a point of a law its curve is of another piece), and `more`
    pub(crate) fn pieces(&self, low: f64, height: f64, more: &[f64]) -> Vec<f64> {
        let mut points: Vec<f64> = [self.size, self.turn[0], self.turn[1]].iter().flat_map(|l| l.places()).chain(more.iter().copied()).filter(|z| *z > low && *z < height).chain([low, height]).collect();
        points.sort_by(f64::total_cmp);
        points.dedup_by(|a, b| (*a - *b).abs() < num!(length.zero_edge.boolean));
        points
    }

    fn radius(&self, p: &Polar, z: f64, angle: f64) -> f64 {
        let [a, b] = self.turn.map(|t| p.at(angle - t.at(z)[0].to_radians())[0]);
        self.size.at(z)[0] * soft(a, b, self.w / self.size.at(z)[0])
    }

    /// radii in rows: heights, and `n` angles all round, from `shift` steps on
    fn rows(&self, heights: &[f64], n: usize, shift: f64) -> Result<Vec<Vec<f64>>, VaseRefusal> {
        heights.iter().map(|&z| { let p = self.section(z)?; Ok((0..n).map(|i| self.radius(&p, z, TAU * (i as f64 + shift) / n as f64)).collect()) }).collect()
    }
}

impl Clone for Polar {
    fn clone(&self) -> Polar {
        Polar { sides: self.sides.clone(), from: self.from.clone() }
    }
}

// control values of the periodic cubic spline with even knots through these values (the pole of the filter is sqrt 3 - 2)
fn periodic(f: &[[f64; 2]]) -> Vec<[f64; 2]> {
    let n = f.len() as i64;
    let pole = 3f64.sqrt() - 2.0;
    let far = int!(samples.along.vase_blend_filter, i64);
    let part: Vec<f64> = (0..=far).map(|k| 3f64.sqrt() * pole.powi(k as i32)).collect();
    (0..n).map(|i| (-far..=far).fold([0.0; 2], |s, k| { let (v, w) = (f[(i + k).rem_euclid(n) as usize], part[k.unsigned_abs() as usize]); [s[0] + w * v[0], s[1] + w * v[1]] })).collect()
}

/// the wall as a net of control points: round about periodic and even, up clamped with these breaks
struct Net {
    breaks: Vec<f64>,
    // rows[j][i]: control point i round about of the row j; its height is up[j]
    rows: Vec<Vec<[f64; 2]>>,
    up: Vec<f64>,
}

impl Net {
    fn new(b: &Blend, breaks: Vec<f64>, n: usize) -> Result<Net, VaseRefusal> {
        let heights = crate::fillet_general_fit::sites(&breaks, 3);
        let radii = b.rows(&heights, n, 0.0)?;
        let round: Vec<Vec<f64>> = radii.iter().map(|r| {
            let p: Vec<[f64; 2]> = r.iter().enumerate().map(|(i, r)| { let (s, c) = (TAU * i as f64 / n as f64).sin_cos(); [r * c, r * s] }).collect();
            periodic(&p).concat()
        }).collect();
        let net = crate::fillet_general_fit::interpolate(&breaks, 3, &round).ok_or(VaseRefusal { why: Refusal::LawTooFast, z: None, text: "no spline through the rows".into() })?;
        Ok(Net { up: heights, rows: net.iter().map(|r| r.chunks(2).map(|c| [c[0], c[1]]).collect()).collect(), breaks })
    }

    /// face k of the wall
    fn face(&self, k: usize) -> SplineSurface {
        let n = self.rows[0].len();
        let m = n / PARTS;
        let nv = self.rows.len();
        let first = (k * m) as i64;
        let c = |j: usize, i: i64| self.rows[j][(first + i).rem_euclid(n as i64) as usize];
        // the even knots stop at both ends of the face: the polar forms there
        let row = |j: usize, i: usize| -> [f64; 2] {
            let end = |a: i64, s: i64| -> [[f64; 2]; 2] {
                let (x, y, z) = (c(j, a - s), c(j, a), c(j, a + s));
                [[0, 1].map(|q| (x[q] + 4.0 * y[q] + z[q]) / 6.0), [0, 1].map(|q| (2.0 * y[q] + z[q]) / 3.0)]
            };
            match i {
                0 | 1 => end(0, 1)[i],
                _ if i >= m + 1 => end(m as i64, -1)[m + 2 - i],
                _ => c(j, i as i64 - 1),
            }
        };
        let mut mults = vec![1; self.breaks.len()];
        let last = mults.len() - 1;
        (mults[0], mults[last]) = (4, 4);
        let mut round = vec![1; m + 1];
        (round[0], round[m]) = (4, 4);
        SplineSurface {
            degree: [3, 3],
            nv,
            points: (0..m + 3).flat_map(|i| (0..nv).map(move |j| (i, j))).map(|(i, j)| { let p = row(j, i); [p[0], p[1], self.up[j]] }).collect(),
            weights: None,
            knots: [(0..=m).map(|i| i as f64).collect(), self.breaks.clone()],
            mults: [round, mults],
            closed: [false; 2],
        }
    }
}

/// The solid of a wall in layers: each has its faces round about (as many in every layer; across counter-clockwise, up from below) and stands on the
/// one before. Where two layers meet their level edges are the same, number for number as near as the lines are the same
pub(crate) fn solid(layers: Vec<(Vec<SplineSurface>, [f64; 2])>) -> Result<Body, VaseRefusal> {
    let (parts, last) = (layers[0].0.len(), layers.len() - 1);
    let mut b = Body::empty();
    let of = |s: &SplineSurface, k: usize, points: Vec<Vec3>| SplineCurve { degree: 3, points, weights: None, knots: s.knots[k].clone(), mults: s.mults[k].clone(), closed: false };
    let ends = |v: &[f64]| [v[0], v[v.len() - 1]];
    // the level edges: under every layer, and over the last one
    let (mut at, mut rims): (Vec<Vec<VertexId>>, Vec<Vec<EdgeId>>) = (vec![], vec![]);
    for l in 0..=last + 1 {
        let (faces, top) = (&layers[l.min(last)].0, l > last);
        let from = |s: &SplineSurface| if top { s.nv - 1 } else { 0 };
        let here: Vec<VertexId> = faces.iter().map(|s| b.push_vertex(s.points[from(s)])).collect();
        rims.push(faces.iter().enumerate().map(|(k, s)| {
            let points = s.points.iter().skip(from(s)).step_by(s.nv).copied().collect();
            b.push_edge(Edge::Spline { from: here[k], to: here[(k + 1) % parts], curve: Box::new(of(s, 0, points)), range: ends(&s.knots[0]), meet: None })
        }).collect());
        at.push(here);
    }
    b.push_face(plane_face([0.0, 0.0, layers[0].1[0]], [0.0, 0.0, -1.0]));
    b.push_face(plane_face([0.0, 0.0, layers[last].1[1]], [0.0, 0.0, 1.0]));
    b.faces[0].outer = rims[0].iter().rev().map(|r| (*r, true)).collect();
    b.faces[1].outer = rims[last + 1].iter().map(|r| (*r, false)).collect();
    for (l, (faces, _)) in layers.into_iter().enumerate() {
        let upright: Vec<EdgeId> = faces.iter().enumerate().map(|(k, s)| b.push_edge(Edge::Spline { from: at[l][k], to: at[l + 1][k], curve: Box::new(of(s, 1, s.points[..s.nv].to_vec())), range: ends(&s.knots[1]), meet: None })).collect();
        for (k, s) in faces.into_iter().enumerate() {
            b.push_face(Face { surface: Surface::Spline(Arc::new(s)), outward: true, outer: vec![(rims[l][k], false), (upright[(k + 1) % parts], false), (rims[l + 1][k], true), (upright[k], true)], inner: vec![] });
        }
    }
    b.check().map_err(|_| VaseRefusal { why: Refusal::VaseUnproven, z: None, text: "the faces do not close".into() })?;
    Ok(b)
}

/// every piece between two points cut into even parts of at most `step`
pub(crate) fn shared_out(points: &[f64], step: f64) -> Vec<f64> {
    let mut breaks = vec![points[0]];
    for w in points.windows(2) {
        let n = ((w[1] - w[0]) / step).ceil() as usize;
        breaks.extend((1..=n).map(|i| w[0] + (w[1] - w[0]) * i as f64 / n as f64));
    }
    breaks
}

/// The wall of a blend from the height `low` on, fitted: the body and its measured error
fn fitted(b: &Blend, low: f64, height: f64, near: f64) -> Result<(Body, f64), VaseRefusal> {
    let points = b.pieces(low, height, &[]);
    let reach = (0..=32).map(|i| b.size.at(low + (height - low) * f64::from(i) / 32.0)[0]).fold(0.0, f64::max) * crate::twist::reach_of(b.drawn);
    let mut round = (TAU * reach / num!(march.step.vase_blend) / PARTS as f64).ceil().max(4.0) as usize * PARTS;
    let mut up = num!(march.step.vase_blend_up);
    loop {
        let breaks = shared_out(&points, up);
        let net = Net::new(b, breaks.clone(), round)?;
        let body = solid(vec![((0..PARTS).map(|k| net.face(k)).collect(), [low, height])])?;
        // measured between the places that were asked: half a step on round about, and in the middle of every row
        let patches: Vec<SplineSurface> = (0..PARTS).map(|k| net.face(k)).collect();
        let patches: Vec<crate::spline_surface::Patch> = patches.iter().map(crate::spline_surface::Patch::new).collect();
        let off = |heights: &[f64], shift: f64| -> Result<f64, VaseRefusal> {
            let want = b.rows(heights, round, shift)?;
            let m = round / PARTS;
            let mut worst = 0.0f64;
            for (z, row) in heights.iter().zip(&want) {
                for (i, r) in row.iter().enumerate() {
                    let p = patches[i / m].spot([(i % m) as f64 + shift, *z]);
                    worst = worst.max((p[0].hypot(p[1]) - r).abs());
                }
            }
            Ok(worst)
        };
        let middles: Vec<f64> = breaks.windows(2).map(|w| (w[0] + w[1]) / 2.0).collect();
        let across = off(&breaks, 0.5)?;
        let along = off(&middles, 0.0)?;
        if across.max(along) <= near {
            return Ok((body, across.max(along)));
        }
        let more = |x: f64| (x / near).sqrt().clamp(1.3, 2.0);
        if across > near / 2.0 {
            round = (round as f64 * more(across) / PARTS as f64).ceil() as usize * PARTS;
        }
        if along > near / 2.0 {
            up /= more(along);
        }
        if round * breaks.len() > int!(limit.most.vase_blend, usize) {
            return no(Refusal::LawTooFast, None, "the blended wall changes too fast to be drawn");
        }
    }
}

/// The sharpest seam (the difference of the slopes) and the width w of the blend that gives it this radius
pub(crate) fn width(whole: &Polar, size: &Law, turn: [&Law; 2], height: f64, round: f64) -> Option<(f64, f64)> {
    // Every seam in the level sections: there the blend has the radius r of both, the mean of their slopes, and beside the mean of their
    // second derivatives the bend g^2 / 4 w. The least w with which none is bent inwards sharper than `round` (the walls themselves bulge there,
    // or are hollow there, so it takes a little less or more than for two straight ones)
    let (rows, n) = (int!(samples.along.vase_blend_rows, usize), int!(samples.along.vase_blend_round, usize));
    let (mut sharp, mut w) = (0.0f64, 0.0f64);
    for j in 0..=rows {
        let z = height * j as f64 / rows as f64;
        let turns = turn.map(|t| t.at(z)[0].to_radians());
        let k = size.at(z)[0];
        let at = |x: f64| turns.map(|t| whole.at(TAU * x / n as f64 - t));
        let mut last = at(0.0);
        for i in 1..=n {
            let now = at(i as f64);
            let (x, y) = (last[0][0] - last[1][0], now[0][0] - now[1][0]);
            if (x > 0.0) != (y > 0.0) {
                let seam = i as f64 - 1.0 + x / (x - y);
                let ([p, q], h) = (at(seam), num!(param.difference_step.vase_blend_bend));
                let (lo, hi) = (at(seam - h), at(seam + h));
                let step = 2.0 * h * TAU / n as f64;
                let bend = (0..2).map(|m| (hi[m][1] - lo[m][1]) / step).sum::<f64>() / 2.0;
                let (r, slope, g) = ((p[0] + q[0]) / 2.0, (p[1] + q[1]) / 2.0, p[1] - q[1]);
                sharp = sharp.max((g / r).abs());
                let square = r * r + slope * slope;
                let asked = square * square.sqrt() * k / round / r;
                let more = r + 2.0 * slope * slope / r + asked - bend;
                // (in a hollow that is nearly as sharp itself no blend gets there: at most twice what two straight walls would take)
                w = w.max(k * g * g / (4.0 * more.max(asked / 2.0)));
            }
            last = now;
        }
    }
    (sharp >= num!(angle.limit.fillet_min_angle) && w > 0.0).then_some((sharp, w))
}

/// what both kinds of rounding begin with
pub(crate) struct Ready {
    pub(crate) drawn: Vec<Run>,
    pub(crate) whole: Polar,
    pub(crate) size: Law,
    pub(crate) turn: [Law; 2],
    /// the width of a blend whose sharpest seam has the radius asked for
    pub(crate) w: f64,
}

impl Ready {
    pub(crate) fn new(outline: &Outline, a: &Vase, b: &Vase, round: f64, near: f64) -> Result<Ready, VaseRefusal> {
        if !(round.is_finite() && near.is_finite()) {
            return no(Refusal::NotFinite, None, "the radius of the rounding is no number");
        }
        if round <= 0.0 || near <= 0.0 {
            return no(Refusal::NotPositive, None, "the radius of the rounding must be above 0");
        }
        crate::twist::valid(outline, a.height).map_err(|why| VaseRefusal { why, z: None, text: "the section".into() })?;
        let ((size, one), (_, two)) = (laws(a)?, laws(b)?);
        let drawn = runs(outline);
        let Some(whole) = Polar::new(drawn.clone()) else { return no(Refusal::SelfOverlap, None, "a ray from the axis meets the section twice") };
        if whole.corner() > num!(angle.same_direction.fillet_on) {
            return no(Refusal::RoundTooLarge, None, "the section has a sharp corner");
        }
        let Some((_, w)) = width(&whole, &size, [&one, &two], a.height, round) else { return no(Refusal::Empty, None, "the two spirals have no seam") };
        Ok(Ready { drawn, whole, size, turn: [one, two], w })
    }

    /// the outside
    pub(crate) fn blend(&self) -> Blend<'_> {
        Blend { drawn: &self.drawn, whole: &self.whole, size: &self.size, turn: [&self.turn[0], &self.turn[1]], wall: 0.0, w: self.w }
    }
}

/// The body with its hollow and the proof of it. `filled`, `bands`: as in `VaseBlended`; `rows`: the radii of the outside by height
pub(crate) fn finished(outside: (Body, f64), hollow: Option<(Body, f64)>, height: f64, filled: f64, bands: Vec<[f64; 2]>, rows: &dyn Fn(&[f64], usize) -> Result<Vec<Vec<f64>>, VaseRefusal>) -> Result<VaseBlended, VaseRefusal> {
    let (mut body, mut error) = outside;
    if let Some((hollow, off)) = hollow {
        body = crate::two_spirals::hollowed(&body, &hollow, height).map_err(|s| VaseRefusal { why: Refusal::VaseUnproven, z: None, text: s.text })?;
        error = error.max(off);
    }
    let volume = body.volume_measured().map_err(|why| VaseRefusal { why, z: None, text: "the blended body cannot be measured".into() })?.value;
    if !body.mesh_checked(num!(mesh.chord.vase_blend)).is_ok_and(|m| m.is_closed()) {
        return no(Refusal::VaseUnproven, None, "the triangles of the blended body do not close");
    }
    // the largest radius by height
    let (many, n) = (int!(samples.along.vase_blend_rows, usize), int!(samples.along.vase_blend_round, usize));
    let heights: Vec<f64> = (0..=many).map(|j| height * j as f64 / many as f64).collect();
    let far: Vec<[f64; 2]> = heights.iter().zip(rows(&heights, n)?).map(|(z, r)| [*z, r.into_iter().fold(0.0, f64::max)]).collect();
    let pick = |f: &dyn Fn(f64, f64) -> bool| far.iter().copied().reduce(|a, b| if f(b[1], a[1]) { b } else { a }).unwrap_or([0.0; 2]);
    Ok(VaseBlended { body, volume, error, filled, bands, narrow: pick(&|x, y| x < y), wide: pick(&|x, y| x > y) })
}

/// Two spirals of one section, one size at every height, with ALL their creases rounded: `round` (mm) is the radius of the sharpest seam, any
/// flatter crease gets a larger one. The wall is held within `near` (mm) of the formula. Refused besides what `vase` refuses:
/// a section with sharp corners (RoundTooLarge), one that a ray from the axis meets twice (SelfOverlap). Only the level creases: `vase_ringed`
pub fn vase_blended(outline: &Outline, a: &Vase, b: &Vase, round: f64, near: f64) -> Result<VaseBlended, VaseRefusal> {
    let ready = Ready::new(outline, a, b, round, near)?;
    let outside = ready.blend();
    let made = fitted(&outside, 0.0, a.height, near)?;
    let hollow = match &a.wall {
        Some(wall) => Some(fitted(&Blend { wall: wall.thickness, ..outside }, wall.floor, a.height, near)?),
        None => None,
    };
    finished(made, hollow, a.height, ready.w * std::f64::consts::LN_2, vec![], &|z, n| outside.rows(z, n, 0.0))
}
