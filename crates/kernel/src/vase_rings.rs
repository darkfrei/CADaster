//! A vase of two spirals in which only the LEVEL creases are rounded, the rings at the heights where the two sections lie on each other. The
//! upright seams stay sharp.
//!
//! The wall of the union is the larger of two radii a and b. Near a ring at the height c the two are p(m - e / 2) and p(m + e / 2), p the section
//! by angle, e the angle the two have turned from the ring: so |a - b| = |e| X, X the mean slope of p between the two angles. X is 0
//! at the peaks and hollows of p: these are the seams; |e| is 0 at the ring: that is its crease. The union is
//!     r = (a + b) / 2 + |e| X / 2
//! and only |e| has a corner in the height. In a band of the half height h round the ring it gives way to two smooth functions of the height:
//!     |e| X   ->   E ( A X + F Y ),      E = |e| over the distance from the ring, A and F lengths
//! A is flat at the ring and is the distance itself from the edge of the band on: with it a seam runs out towards the ring, always flatter
//! than in the union. F is the rest of the smoothest curve that begins and ends as the distance does; it fills the crease. Y is |X| over a
//! wider angle, and soft where that is 0: so the fill has no crease of its own, neither at the seams nor where two arcs of the section meet.
//! Outside the bands nothing is changed: it is the larger radius, the very wall of the union.
//!
//! The faces reach from seam to seam. In height they end at the edges of the bands, where one surface is cut in two without any change of it, so
//! every band has faces of its own; and at a ring that is to keep its crease.

use crate::fillet_general_fit::{interpolate, sites};
use crate::model::*;
use crate::outline::Outline;
use crate::refusal::Refusal;
use crate::spline_surface::{Patch, SplineSurface};
use crate::twist::{reach_of, Vase, VaseRefusal};
use crate::two_spirals::two_spirals_rings;
use crate::vase_blend::{finished, no, shared_out, solid, Blend, Polar, Ready, VaseBlended};
use std::f64::consts::TAU;

/// a ring: its height, half the height of its band, the whole parts the two have turned against each other there
struct Band {
    at: f64,
    half: f64,
    parts: f64,
}

struct Ringed<'x> {
    b: Blend<'x>,
    bands: Vec<Band>,
    /// the heights of the rings that keep their crease
    left: Vec<f64>,
    /// the angle of an equal part of the section
    part: f64,
    /// the steepest slope of the section times how soft
    soft: f64,
    /// the seams, followed up from the foot: height, and their angles, rising
    seams: Vec<(f64, Vec<f64>)>,
}

// from 0 to 1 without a corner at either end
fn step(x: f64) -> f64 {
    x * x * x * (10.0 - 15.0 * x + 6.0 * x * x)
}

/// the two lengths A and F at the part x (0 to 1) of half a band, over its half height
fn shares(x: f64) -> [f64; 2] {
    // second derivative 5/4 (1 - x^4), at 1 the value 1 and the slope 1
    let all = (5.0 + 7.5 * x * x - 0.5 * x.powi(6)) / 12.0;
    let own = step(x) * all;
    [own, all - own]
}

impl<'x> Ringed<'x> {
    // the angle the two have turned from the ring of the band, or from the nearest place where the sections lie on each other, and the angles of the two
    fn turned(&self, z: f64) -> (f64, [f64; 2]) {
        let t = self.b.turn.map(|t| t.at(z)[0].to_radians());
        let d = t[0] - t[1];
        // (in a band its own ring counts, up to half way to the next one)
        let parts = self.bands.iter().find(|b| (z - b.at).abs() < b.half).map_or((d / self.part).round(), |b| b.parts);
        (d - self.part * parts, t)
    }

    // the mean slope of the section between the two places, `mid` between them
    fn slope(&self, p: &Polar, e: f64, mid: f64) -> f64 {
        if e.abs() < num!(march.step.vase_rings_turn) { -p.at(mid)[1] } else { (p.at(mid - e / 2.0)[0] - p.at(mid + e / 2.0)[0]) / e }
    }

    /// the radius at a height whose section is p
    fn radius(&self, p: &Polar, z: f64, angle: f64) -> f64 {
        let k = self.b.size.at(z)[0];
        let (e, t) = self.turned(z);
        let [a, b] = t.map(|t| p.at(angle - t)[0]);
        let Some(band) = self.bands.iter().find(|b| (z - b.at).abs() < b.half) else { return k * a.max(b) };
        let far = z - band.at;
        let e = if far.abs() < num!(march.step.vase_rings_beside) { 0.0 } else { e };
        // how fast the two turn against each other, from the ring on
        let fast = if e == 0.0 { (self.b.turn[0].at(z)[1] - self.b.turn[1].at(z)[1]).to_radians().abs() } else { (e / far).abs() };
        let mid = angle - t[0] + self.turned(z).0 / 2.0;
        let own = self.slope(p, e, mid).abs();
        let wide = self.slope(p, self.part / num!(march.step.vase_rings_window), mid).abs();
        let fill = wide + self.soft * (-2.0 * wide / self.soft).exp().ln_1p();
        let [x, y] = shares(far.abs() / band.half);
        k * ((a + b) / 2.0 + fast * band.half / 2.0 * (x * own + y * fill))
    }

    // the angles of all seams at a height, from 0 on; none where the section has a stretch of one radius
    fn zeros(&self, p: &Polar, z: f64) -> Vec<f64> {
        let (e, t) = self.turned(z);
        let n = int!(samples.along.vase_rings_round);
        let at = |x: f64| self.slope(p, e, x - t[0] + e / 2.0) > 0.0;
        let place = |i: i32| TAU * (f64::from(i) + 1.0 / 3.0) / n as f64;
        let mut out = Vec::new();
        let mut last = at(place(0));
        for i in 1..=n {
            let now = at(place(i));
            if now != last {
                out.push(self.between(&at, place(i - 1), place(i)));
            }
            last = now;
        }
        out
    }

    fn between(&self, at: &dyn Fn(f64) -> bool, lo: f64, hi: f64) -> f64 {
        let (mut lo, mut hi) = (lo, hi);
        let first = at(lo);
        for _ in 0..int!(steps.bisection.solids_back) {
            let m = (lo + hi) / 2.0;
            if at(m) == first { lo = m } else { hi = m }
        }
        (lo + hi) / 2.0
    }

    // these angles in the order of the ones before, each with the turns that bring it nearest
    fn in_order(now: &[f64], before: &[f64]) -> Option<Vec<f64>> {
        let n = before.len();
        if n < 2 || now.len() != n {
            return None;
        }
        let near = |x: f64, y: f64| x + TAU * ((y - x) / TAU).round();
        let of = |m: usize| -> Vec<f64> { (0..n).map(|k| near(now[(k + m) % n], before[k])).collect() };
        let far = |v: &[f64]| v.iter().zip(before).map(|(x, y)| (x - y).abs()).fold(0.0, f64::max);
        let best = (0..n).map(of).min_by(|a, b| far(a).total_cmp(&far(b)))?;
        // (each has moved less than to its neighbour, and they still follow each other)
        let gap = (0..n).map(|k| if k + 1 < n { before[k + 1] - before[k] } else { before[0] + TAU - before[k] }).fold(f64::MAX, f64::min);
        let rising = best.windows(2).all(|w| w[1] > w[0]) && best[0] + TAU > best[n - 1];
        (rising && far(&best) < gap / 2.0).then_some(best)
    }

    fn new(b: Blend<'x>, bands: Vec<Band>, left: Vec<f64>, part: f64, soft: f64, low: f64, height: f64) -> Result<Ringed<'x>, VaseRefusal> {
        let mut out = Ringed { b, bands, left, part, soft, seams: vec![] };
        let n = int!(samples.along.vase_rings_rows, usize);
        for i in 0..=n {
            let z = low + (height - low) * i as f64 / n as f64;
            let now = out.zeros(out.b.section(z)?.as_ref(), z);
            let now = match out.seams.last() {
                None => Some(now).filter(|s| s.len() >= 2),
                Some((_, before)) => Ringed::in_order(&now, before),
            };
            let Some(now) = now else { return no(Refusal::Pieces, Some(z), "seams of the two spirals begin or end there") };
            out.seams.push((z, now));
        }
        Ok(out)
    }

    /// the seams at any height, in the order of the foot
    fn seams_at(&self, p: &Polar, z: f64) -> Result<Vec<f64>, VaseRefusal> {
        let k = self.seams.partition_point(|s| s.0 <= z).clamp(1, self.seams.len() - 1);
        let (a, b) = (&self.seams[k - 1], &self.seams[k]);
        let x = ((z - a.0) / (b.0 - a.0)).clamp(0.0, 1.0);
        let (e, t) = self.turned(z);
        let at = |x: f64| self.slope(p, e, x - t[0] + e / 2.0) > 0.0;
        let step = TAU / int!(samples.along.vase_rings_round, usize) as f64;
        a.1.iter().zip(&b.1).map(|(u, v)| {
            let guess = u + x * (v - u);
            // outwards until there is one side and the other
            let mut by = step / 8.0;
            while by < num!(march.reach.vase_rings) * step {
                if at(guess - by) != at(guess + by) {
                    return Ok(self.between(&at, guess - by, guess + by));
                }
                by *= 2.0;
            }
            no(Refusal::Pieces, Some(z), "a seam of the two spirals is lost there")
        }).collect()
    }

    /// the wall from the height `low` on, fitted in faces from seam to seam and, in height, from band to band: the body and its largest measured
    /// distance from the formula. A band has faces of its own; a ring that is left parts the wall in a crease
    fn fitted(&self, low: f64, height: f64, near: f64) -> Result<(Body, f64), VaseRefusal> {
        let within = |v: Vec<f64>| -> Vec<f64> { let mut v: Vec<f64> = v.into_iter().filter(|z| *z > low && *z < height).chain([low, height]).collect(); v.sort_by(f64::total_cmp); v.dedup_by(|a, b| (*a - *b).abs() < num!(length.zero_edge.boolean)); v };
        let creases = within(self.left.clone());
        let ends = within(self.bands.iter().flat_map(|b| [b.at - b.half, b.at + b.half]).collect());
        let faces = self.seams[0].1.len();
        let reach = (0..=32).map(|i| self.b.size.at(low + (height - low) * f64::from(i) / 32.0)[0]).fold(0.0, f64::max) * reach_of(self.b.drawn);
        let mut round = (TAU * reach / num!(march.step.vase_blend) / faces as f64).ceil().max(4.0) as usize;
        let mut up = num!(march.step.vase_blend_up);
        loop {
            let mut layers = Vec::new();
            let (mut off, mut many) = ([0.0f64; 2], 0);
            for w in creases.windows(2) {
                let more: Vec<f64> = ends.iter().copied().chain(self.bands.iter().map(|b| b.at)).collect();
                let breaks = shared_out(&self.b.pieces(w[0], w[1], &more), up);
                many += faces * round * breaks.len();
                let net = self.net(&breaks, round)?;
                off = self.missed(&net.faces(faces), &breaks, round, off)?;
                // (cut where a band begins or ends: the same surface on both sides, exactly)
                let mut rest = net;
                for z in ends.iter().filter(|z| **z > w[0] && **z < w[1]) {
                    let (below, above) = rest.cut(*z).ok_or_else(lost)?;
                    layers.push((below.faces(faces), below.ends()));
                    rest = above;
                }
                layers.push((rest.faces(faces), rest.ends()));
            }
            let worst = off[0].max(off[1]);
            if worst <= near {
                return Ok((solid(layers)?, worst));
            }
            let more = |x: f64| (x / near).sqrt().clamp(1.3, 2.0);
            if off[0] > near / 2.0 {
                round = (round as f64 * more(off[0])).ceil() as usize;
            }
            if off[1] > near / 2.0 {
                up /= more(off[1]);
            }
            if many > int!(limit.most.vase_rings, usize) {
                return no(Refusal::LawTooFast, None, "the wall changes too fast to be drawn");
            }
        }
    }

    /// splines through a grid of points: between these heights, `round` steps in every face
    fn net(&self, breaks: &[f64], round: usize) -> Result<Net, VaseRefusal> {
        let faces = self.seams[0].1.len();
        let across: Vec<f64> = (0..=round).map(|i| i as f64).collect();
        let along = sites(&across, 3);
        // for every height the control points round about of all faces, then upwards
        let mut rows: Vec<Vec<f64>> = Vec::new();
        for z in sites(breaks, 3) {
            let p = self.b.section(z)?;
            let s = self.seams_at(&p, z)?;
            let corner: Vec<[f64; 2]> = s.iter().map(|w| { let r = self.radius(&p, z, *w); [r * w.cos(), r * w.sin()] }).collect();
            let mut row = Vec::new();
            for k in 0..faces {
                let (from, to) = (s[k], if k + 1 < faces { s[k + 1] } else { s[0] + TAU });
                let mut line: Vec<Vec<f64>> = along.iter().map(|u| { let w = from + (to - from) * u / round as f64; let r = self.radius(&p, z, w); vec![r * w.cos(), r * w.sin()] }).collect();
                // (two faces have the same corner, number for number)
                let last = line.len() - 1;
                (line[0], line[last]) = (corner[k].to_vec(), corner[(k + 1) % faces].to_vec());
                row.extend(interpolate(&across, 3, &line).ok_or_else(lost)?.concat());
            }
            row.push(z);
            rows.push(row);
        }
        Ok(Net { across, breaks: breaks.to_vec(), rows: interpolate(breaks, 3, &rows).ok_or_else(lost)? })
    }

    // the largest distances from the formula, measured in the middle of the steps round about and in the middle of the rows; `off`: known ones
    fn missed(&self, made: &[SplineSurface], breaks: &[f64], round: usize, mut off: [f64; 2]) -> Result<[f64; 2], VaseRefusal> {
        let patches: Vec<Patch> = made.iter().map(Patch::new).collect();
        let middles: Vec<f64> = breaks.windows(2).map(|w| (w[0] + w[1]) / 2.0).collect();
        for (m, heights, shift) in [(0, breaks, 0.5), (1, &middles[..], 0.0)] {
            for &z in heights {
                let p = self.b.section(z)?;
                for patch in &patches {
                    for i in 0..round {
                        let q = patch.spot([i as f64 + shift, z]);
                        off[m] = off[m].max((q[0].hypot(q[1]) - self.radius(&p, z, q[1].atan2(q[0]))).abs());
                    }
                }
            }
        }
        Ok(off)
    }
}

fn lost() -> VaseRefusal {
    VaseRefusal { why: Refusal::LawTooFast, z: None, text: "no spline through the rows".into() }
}

/// a stretch of the wall: clamped cubic splines, round about with these breaks in every face, upwards with those
struct Net {
    across: Vec<f64>,
    breaks: Vec<f64>,
    /// a row for every control point upwards: x and y of the control points of all faces, one behind the other, and the height
    rows: Vec<Vec<f64>>,
}

impl Net {
    fn ends(&self) -> [f64; 2] {
        [self.breaks[0], self.breaks[self.breaks.len() - 1]]
    }

    fn faces(&self, faces: usize) -> Vec<SplineSurface> {
        let clamped = |n: usize| { let mut m = vec![1; n]; (m[0], m[n - 1]) = (4, 4); m };
        let (nu, nv) = (self.across.len() + 2, self.rows.len());
        (0..faces).map(|k| SplineSurface {
            degree: [3, 3],
            nv,
            points: (0..nu).flat_map(|i| self.rows.iter().map(move |r| { let at = 2 * (k * nu + i); [r[at], r[at + 1], r[r.len() - 1]] })).collect(),
            weights: None,
            knots: [self.across.clone(), self.breaks.clone()],
            mults: [clamped(self.across.len()), clamped(self.breaks.len())],
            closed: [false; 2],
        }).collect()
    }

    /// the parts below and above one of its inner breaks: the knot is put in until the control points there are points of the surface
    fn cut(&self, z: f64) -> Option<(Net, Net)> {
        let k = (1..self.breaks.len() - 1).min_by(|&a, &b| (self.breaks[a] - z).abs().total_cmp(&(self.breaks[b] - z).abs()))?;
        let t = self.breaks[k];
        let mut u: Vec<f64> = vec![self.breaks[0]; 3];
        u.extend(&self.breaks);
        u.extend([self.breaks[self.breaks.len() - 1]; 3]);
        let mut rows = self.rows.clone();
        for _ in 0..2 {
            let last = u.iter().rposition(|x| *x == t)?;
            let next = (0..=rows.len()).map(|i| {
                if i + 3 <= last {
                    return rows[i].clone();
                }
                if i > last {
                    return rows[i - 1].clone();
                }
                let x = (t - u[i]) / (u[i + 3] - u[i]);
                rows[i].iter().zip(&rows[i - 1]).map(|(a, b)| x * a + (1.0 - x) * b).collect()
            }).collect();
            rows = next;
            u.insert(last + 1, t);
        }
        let at = u.iter().position(|x| *x == t)? - 1;
        let part = |breaks: &[f64], rows: &[Vec<f64>]| Net { across: self.across.clone(), breaks: breaks.to_vec(), rows: rows.to_vec() };
        Some((part(&self.breaks[..=k], &rows[..=at]), part(&self.breaks[k..], &rows[at..])))
    }

}

/// Two spirals of one section, one size at every height, with only their LEVEL creases rounded, those at the heights of `two_spirals_rings`; the
/// upright seams stay sharp and run out into the smooth ring. `round` (mm): a ring gets just as soft as `vase_blended` makes it with this
/// radius, and its band is as high as that takes; `band` (mm): the whole height of every band instead. A band ends half way to the next ring
/// and at the foot and the top; its faces reach just over it. `left`: heights, the ring nearest to each keeps its crease. Away from the bands the wall is that of the union, held within `near` (mm). Refused as `vase_blended`, and:
/// Empty where there is no ring inside, Pieces where a seam begins or ends on the way up (the radius of the section must rise and fall with
/// the angle, without a stretch on a circle round the axis)
pub fn vase_ringed(outline: &Outline, a: &Vase, b: &Vase, round: f64, band: Option<f64>, left: &[f64], near: f64) -> Result<VaseBlended, VaseRefusal> {
    let ready = Ready::new(outline, a, b, round, near)?;
    if band.is_some_and(|b| !(b > 0.0 && b.is_finite())) {
        return no(Refusal::NotPositive, None, "the height of the band must be above 0");
    }
    let rings = two_spirals_rings(outline, a, b)?;
    let part = TAU / rings.parts as f64;
    // the steepest slope of the section by angle
    let n = int!(samples.along.vase_blend_round);
    let steep = (0..n).map(|i| ready.whole.at(TAU * f64::from(i) / n as f64)[1].abs()).fold(0.0, f64::max);
    let nearest = |z: f64| (0..rings.heights.len()).min_by(|&i, &j| (rings.heights[i] - z).abs().total_cmp(&(rings.heights[j] - z).abs()));
    let keeps: Vec<usize> = left.iter().filter_map(|z| nearest(*z)).collect();
    let mut bands: Vec<Band> = Vec::new();
    for (i, &z) in rings.heights.iter().enumerate() {
        let speed = (ready.turn[0].at(z)[1] - ready.turn[1].at(z)[1]).to_radians().abs();
        // how much the slope of the wall jumps there; (two that only touch and turn back make no crease)
        let jump = steep * ready.size.at(z)[0] * speed;
        if keeps.contains(&i) || jump < num!(angle.limit.fillet_min_angle) {
            continue;
        }
        let next = [i.checked_sub(1).map(|k| rings.heights[k]), rings.heights.get(i + 1).copied()].into_iter().flatten().map(|o| (o - z).abs() / 2.0).fold(f64::MAX, f64::min);
        // the bend of a blend is jump^2 / 4 w at a ring, that of a band 5/4 of half the jump over its half height
        let half = band.map_or(2.5 * ready.w / jump, |b| b / 2.0).min(next);
        let turn = (ready.turn[0].at(z)[0] - ready.turn[1].at(z)[0]).to_radians();
        bands.push(Band { at: z, half, parts: (turn / part).round() });
    }
    if bands.is_empty() {
        return no(Refusal::Empty, None, "the two spirals have no ring to round");
    }
    // (inside a band the nearest place where the two lie on each other is its ring)
    for b in &mut bands {
        let off = |z: f64| (ready.turn[0].at(z)[0] - ready.turn[1].at(z)[0]).to_radians() / part - b.parts;
        while (1..=16).any(|i| { let by = b.half * f64::from(i) / 16.0; [b.at - by, b.at + by].iter().any(|z| (0.0..=a.height).contains(z) && off(*z).abs() > 0.5 + num!(angle.parallel.model)) }) {
            b.half -= b.half / 8.0;
        }
    }
    let soft = num!(march.step.vase_rings_soft) * steep;
    let limits = |low: f64| -> Vec<Band> { bands.iter().filter(|b| b.at + b.half > low).map(|b| Band { ..*b }).collect() };
    let kept: Vec<f64> = (0..rings.heights.len()).filter(|i| keeps.contains(i)).map(|i| rings.heights[i]).collect();
    let outside = Ringed::new(ready.blend(), limits(0.0), kept.clone(), part, soft, 0.0, a.height)?;
    let made = outside.fitted(0.0, a.height, near)?;
    let hollow = match &a.wall {
        Some(w) => Some(Ringed::new(Blend { wall: w.thickness, ..ready.blend() }, limits(w.floor), kept, part, soft, w.floor, a.height)?.fitted(w.floor, a.height, near)?),
        None => None,
    };
    let rows = |heights: &[f64], n: usize| -> Result<Vec<Vec<f64>>, VaseRefusal> { heights.iter().map(|&z| { let p = outside.b.section(z)?; Ok((0..n).map(|i| outside.radius(&p, z, TAU * i as f64 / n as f64)).collect()) }).collect() };
    // most is filled at the ring itself
    let filled = bands.iter().map(|b| {
        let k = ready.size.at(b.at)[0];
        let t = ready.turn[0].at(b.at)[0].to_radians();
        (0..n).map(|i| { let w = TAU * f64::from(i) / n as f64; outside.radius(&ready.whole, b.at, w) - k * ready.whole.at(w - t)[0] }).fold(0.0, f64::max)
    }).fold(0.0, f64::max);
    let stretches = bands.iter().map(|b| [(b.at - b.half).max(0.0), (b.at + b.half).min(a.height)]).collect();
    finished(made, hollow, a.height, filled, stretches, &rows)
}
