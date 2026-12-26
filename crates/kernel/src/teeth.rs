// gear teeth: the outline of a toothed wheel or ring from the numbers of its tool, the walls of that outline laid on a round
// blank (upright, screwed, or in a zigzag), and how two outlines run in each other.
//
// The outline is COMPUTED, not cut in small steps. The tool is a rack (a toothed bar) that rolls on the pitch circle r. A point
// (x, y) of the tool, x along the pitch line, y outwards from it, with the tangent (x', y'), touches the finished tooth when the bar
// has gone s = -x - y y'/x' (the normal at the touching point goes through the pitch point). There the wheel has turned by s / r.
//   flat tip of the tool          the root: an exact arc round the axis
//   its round corner              the foot of the tooth (a trochoid). Normal through the centre of the corner circle
//   straight flank, angle a       the involute of the circle rb = r cos a, here in its closed form
//   cycloid flank, circle rg      epicycloid above the pitch circle, hypocycloid below; both are the path of one point of rg
// All angles are measured from the middle of a gap. Along one side of a gap the radius only grows, so an outline is a table radius ->
// angle and cannot cross itself while the angle stays between 0 and half a tooth pitch: that is what is checked.
//
// Why arcs, not splines: arcs become cylinders (upright) and exact screw surfaces (helical); all of the kernel knows them. Spline
// sides would need less faces, but prism, twist and the later steps of a part do not take them.

use crate::bent::{self, Seg};
use crate::geom::*;
use crate::mesh::Mesh;
use crate::model::*;
use crate::outline::{Outline, Side};
use crate::refusal::Refusal;
use crate::spline::SplineCurve;
use std::f64::consts::{FRAC_PI_2, PI, TAU};

/// the form of the sides of the teeth
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Flank {
    /// the usual one; the pressure angle in degrees: how much the tool's side leans
    Involute { angle: f64 },
    /// the clockmaker's form; the radius of the circle that rolls outside and inside (mm)
    Cycloid { roll: f64 },
}

/// the numbers of a toothed wheel, in the plane square to its axis, all lengths in mm
#[derive(Clone, Debug, PartialEq)]
pub struct Teeth {
    pub count: usize,
    /// pitch circle diameter / count
    pub module: f64,
    pub flank: Flank,
    /// the tool set this much farther out
    pub shift: f64,
    /// height of the teeth above and below the pitch circle (a ring: towards the axis, and away from it)
    pub addendum: f64,
    pub dedendum: f64,
    /// the round corner of the tool; made smaller where it does not fit
    pub round: f64,
    /// how much thinner than half the pitch a tooth is, along the pitch circle
    pub thin: f64,
    /// teeth inside a ring
    pub inner: bool,
    /// the largest distance of the arcs from the true curves
    pub tolerance: f64,
}

/// why there is no such wheel
#[derive(Clone, Debug, PartialEq)]
pub enum TeethFault {
    NotFinite,
    /// this number must be above 0 (or, for angles, between 0 and 45 degrees)
    Number(&'static str),
    TooFew,
    /// the sides of a tooth meet below its tip, at this radius
    Pointed { at: f64 },
    /// the sides of a gap meet before its bottom
    GapPointed,
    /// a ring: its tips would reach inside the base circle, where the involute ends. The largest addendum
    TipInsideBase { most: f64 },
    /// the rolling circle is larger than half the pitch circle, or too small for the height of the teeth
    Roll { least: f64, most: f64 },
    /// a cycloid tool cannot be set in or out
    ShiftCycloid,
    /// the corner of the tool would stand outside the pitch line. The largest shift
    ShiftTooLarge { most: f64 },
    /// the computed line is no clean outline (the program's own check)
    Unproven,
}

/// one side of a gap from its middle to the middle of the tooth, seen in the frame of the gap (its middle on +X), and the whole outline
#[derive(Clone, Debug)]
pub struct Toothed {
    pub teeth: Teeth,
    /// a tooth stands on +X, counter-clockwise
    pub outline: Outline,
    pub area: f64,
    pub pitch: f64,
    /// 0 for cycloids
    pub base: f64,
    pub tip: f64,
    pub root: f64,
    /// width of a tooth at its tip
    pub tip_width: f64,
    /// width of a tooth (along a circle) at its thinnest place between the pitch circle and its foot
    pub neck: f64,
    /// the round corner that was used
    pub round: f64,
    /// the tool's corner has eaten the foot of the involute away up to this radius
    pub undercut: Option<f64>,
    /// where the true flank begins: root side of what can touch the partner
    pub flank_from: f64,
    /// the largest distance of the arcs from the true curves that was found
    pub error: f64,
    /// from the middle of a gap to its corner at the tip
    half: Vec<Seg>,
    /// (radius, angle) along `half`, in the order of the walk
    table: Vec<[f64; 2]>,
}

type P2 = [f64; 2];

fn turned(p: P2, a: f64) -> P2 {
    let (s, c) = a.sin_cos();
    [c * p[0] - s * p[1], s * p[0] + c * p[1]]
}

fn len2(p: P2) -> f64 {
    p[0].hypot(p[1])
}

// a point of the tool relative to the pitch point (X along the pitch line, y outwards) at the bar's way s, in the frame of the gap
fn on_wheel(r: f64, x: f64, y: f64, s: f64) -> P2 {
    let (sn, c) = (s / r).sin_cos();
    [sn * x + c * (r + y), c * x - sn * (r + y)]
}

fn dir_on_wheel(r: f64, t: P2, s: f64) -> P2 {
    let (sn, c) = (s / r).sin_cos();
    [sn * t[0] + c * t[1], c * t[0] - sn * t[1]]
}

// a curve with its tangent (unit, forwards)
type Curve<'a> = Box<dyn Fn(f64) -> (P2, P2) + 'a>;

// where a rising function is 0
fn root_of(f: &dyn Fn(f64) -> f64, mut lo: f64, mut hi: f64) -> f64 {
    for _ in 0..int!(steps.newton.solids_root_of) {
        let m = 0.5 * (lo + hi);
        if m <= lo || m >= hi {
            break;
        }
        if f(m) < 0.0 { lo = m } else { hi = m }
    }
    0.5 * (lo + hi)
}

/// the side of a gap of a wheel cut by the rack: half the width of the gap on the pitch circle is `w`
struct Cut {
    r: f64,
    w: f64,
    shift: f64,
    flank: Flank,
    /// centre of the round corner of the tool relative to the pitch line, its radius, where the flat tip ends
    corner: P2,
    round: f64,
    /// the parameter of the flank at the corner of the tool
    joint: f64,
}

impl Cut {
    /// the flank: involute by its angle of pressure at the point (0 on the base circle), cycloid by the angle of the rolling circle
    /// (< 0 inside the pitch circle). The radius grows with t
    fn flank(&self, t: f64) -> (P2, P2) {
        let (x, y, s, dir) = match self.flank {
            Flank::Involute { angle } => {
                let (sn, c) = angle.to_radians().sin_cos();
                let y = sn * (self.r * c * t.tan() - self.r * sn);
                let x = self.w + (y - self.shift) * sn / c;
                (-y * c / sn, y, -x - y * c / sn, [sn, c])
            }
            Flank::Cycloid { roll } => {
                let y = t.signum() * roll * (1.0 - t.cos());
                (-roll * t.sin(), y, -self.w - roll * t, [(0.5 * t.abs()).sin(), (0.5 * t).cos()])
            }
        };
        (on_wheel(self.r, x, y, s), dir_on_wheel(self.r, dir, s))
    }

    /// the parameter of the flank at the radius rho
    fn at_radius(&self, rho: f64) -> f64 {
        match self.flank {
            Flank::Involute { angle } => (self.r * angle.to_radians().cos() / rho).min(1.0).acos(),
            Flank::Cycloid { .. } => root_of(&|t| len2(self.flank(t).0) - rho, -PI, PI),
        }
    }

    /// the foot: the envelope of the round corner of the tool, by the way of the bar
    fn foot(&self, s: f64) -> (P2, P2) {
        let c = [self.corner[0] + s, self.corner[1]];
        let d = len2(c);
        let u = [c[0] / d, c[1] / d];
        (on_wheel(self.r, u[0] * (d + self.round), u[1] * (d + self.round), s), dir_on_wheel(self.r, [-u[1], u[0]], s))
    }
}

fn angle_of(p: P2) -> f64 {
    p[1].atan2(p[0])
}

// ---------------------------------------------------------------- arcs for a curve

fn arc_from(p: P2, t: P2, q: P2) -> Option<P2> {
    // the centre of the circle through p with the tangent t there, and through q; None: a straight line
    let (n, v) = ([-t[1], t[0]], [q[0] - p[0], q[1] - p[1]]);
    let (k, l) = (v[0] * n[0] + v[1] * n[1], v[0] * v[0] + v[1] * v[1]);
    // the height of the arc over its chord is about |k| / 4
    (k.abs() > num!(guard.division.solids)).then(|| [p[0] + 0.5 * l / k * n[0], p[1] + 0.5 * l / k * n[1]])
}

// two arcs that leave p along t, meet smoothly and arrive in q along u
fn two_arcs(p: P2, t: P2, q: P2, u: P2) -> [Seg; 2] {
    let v = [q[0] - p[0], q[1] - p[1]];
    let dot = |a: P2, b: P2| a[0] * b[0] + a[1] * b[1];
    let sum = [t[0] + u[0], t[1] + u[1]];
    let c = 2.0 * (1.0 - dot(t, u));
    let vs = dot(v, sum);
    // d: how far the arcs' corner points stand from the ends (the same for both). Written without the difference of two large numbers
    let d = dot(v, v) / (vs + (vs * vs + c * dot(v, v)).sqrt());
    let j = [0, 1].map(|i| 0.5 * (p[i] + q[i] + d * (t[i] - u[i])));
    let turn = |t: P2, v: P2| t[0] * v[1] - t[1] * v[0] > 0.0;
    let a = Seg { from: p, to: j, arc: arc_from(p, t, j).map(|c| (c, turn(t, [j[0] - p[0], j[1] - p[1]]))) };
    let back = [-u[0], -u[1]];
    let b = Seg { from: j, to: q, arc: arc_from(q, back, j).map(|c| (c, !turn(back, [j[0] - q[0], j[1] - q[1]]))) };
    [a, b]
}

// the least number of such pairs that stay within tol, each as long as it can be; and the largest distance found
fn fit(f: &dyn Fn(f64) -> (P2, P2), a: f64, b: f64, tol: f64) -> (Vec<Seg>, f64) {
    #[allow(dead_code)] const SAMPLES: usize = crate::numbers::DEFAULT.samples.along.solids_samples as usize;
    let one = |a: f64, b: f64| {
        let ((p, t), (q, u)) = (f(a), f(b));
        let s = two_arcs(p, t, q, u);
        let prims = [s[0].prim(), s[1].prim()];
        let off = (1..int!(samples.along.solids_samples, usize)).map(|i| f(a + (b - a) * i as f64 / int!(samples.along.solids_samples, usize) as f64).0).map(|p| distance(&prims[0], p).min(distance(&prims[1], p))).fold(0.0, f64::max);
        (s, off)
    };
    let (mut out, mut worst, mut from) = (vec![], 0.0f64, a);
    while out.len() < int!(limit.most.solids_followed) {
        let (s, off) = one(from, b);
        if off <= tol {
            out.extend(s);
            return (out, worst.max(off));
        }
        let (mut lo, mut hi) = (from, b);
        for _ in 0..int!(steps.newton.solids_fit) {
            let m = 0.5 * (lo + hi);
            if one(from, m).1 <= tol { lo = m } else { hi = m }
        }
        if lo == from {
            break;
        }
        // no crumb at the end: the rest is halved
        if b - lo < num!(march.step.solids_fit) * (lo - from) {
            lo = 0.5 * (from + b);
        }
        let (s, off) = one(from, lo);
        out.extend(s);
        (worst, from) = (worst.max(off), lo);
    }
    (out, f64::INFINITY)
}

fn distance(p: &crate::arcs::Prim, q: P2) -> f64 {
    match p {
        crate::arcs::Prim::Seg(a, b) => seg_point_dist(*a, *b, q),
        crate::arcs::Prim::Arc(a) => a.point_dist(q),
    }
}

// ---------------------------------------------------------------- the outline

/// the largest shift that leaves the teeth a tip at least `width` wide (0: when they come to a point); by trying
pub fn largest_shift(t: &Teeth, width: f64) -> f64 {
    let fits = |x: f64| toothed(&Teeth { shift: x, ..t.clone() }).is_ok_and(|g| g.tip_width >= width);
    let (mut lo, mut hi) = (0.0, t.dedendum);
    if !fits(lo) {
        return 0.0;
    }
    for _ in 0..int!(steps.bisection.solids_largest_shift) {
        let m = 0.5 * (lo + hi);
        if fits(m) { lo = m } else { hi = m }
    }
    lo
}

/// the outline of a wheel (or of the hole of a ring) with these teeth
pub fn toothed(t: &Teeth) -> Result<Toothed, TeethFault> {
    let all = [t.module, t.shift, t.addendum, t.dedendum, t.round, t.thin, t.tolerance];
    if all.iter().any(|x| !x.is_finite()) {
        return Err(TeethFault::NotFinite);
    }
    for (n, v) in [("module", t.module), ("addendum", t.addendum), ("dedendum", t.dedendum), ("tolerance", t.tolerance)] {
        if v <= 0.0 {
            return Err(TeethFault::Number(n));
        }
    }
    if t.round < 0.0 {
        return Err(TeethFault::Number("round"));
    }
    if t.count < 3 || t.count > int!(limit.most.solids_followed) {
        return Err(TeethFault::TooFew);
    }
    let r = 0.5 * t.module * t.count as f64;
    let half_pitch = PI / t.count as f64;
    let base = match t.flank {
        Flank::Involute { angle } => {
            if !(angle > 0.0 && angle < num!(angle.limit.solids_toothed)) {
                return Err(TeethFault::Number("angle"));
            }
            r * angle.to_radians().cos()
        }
        Flank::Cycloid { roll } => {
            if !roll.is_finite() {
                return Err(TeethFault::NotFinite);
            }
            if t.shift != 0.0 {
                return Err(TeethFault::ShiftCycloid);
            }
            // a point of the rolling circle comes 2 roll high
            let least = num!(march.step.solids_toothed) * t.addendum.max(t.dedendum);
            if roll < least || roll > 0.5 * r {
                return Err(TeethFault::Roll { least, most: 0.5 * r });
            }
            0.0
        }
    };
    let sign = if t.inner { -1.0 } else { 1.0 };
    let (tip, root) = (r + t.shift + sign * t.addendum, r + t.shift - sign * t.dedendum);
    if root.min(tip) <= 0.0 {
        return Err(TeethFault::TooFew);
    }
    let made = if t.inner { ring_side(t, r, base, tip, root, half_pitch)? } else { wheel_side(t, r, base, tip, root, half_pitch)? };
    let Half { half, round, undercut, flank_from, error } = made;
    // the radius goes one way and the angle stays inside half a pitch: the outline is simple
    let mut table: Vec<[f64; 2]> = vec![];
    for s in &half {
        for i in 0..8 {
            let p = along(s, i as f64 / 8.0);
            table.push([len2(p), angle_of(p)]);
        }
    }
    let end = half[half.len() - 1].to;
    table.push([len2(end), angle_of(end)]);
    // (a cycloid tooth can be thinnest below its tip)
    if let Some(p) = table.iter().find(|p| p[1] >= half_pitch) {
        return Err(TeethFault::Pointed { at: p[0] });
    }
    // (points of the root arc have one radius: a hair)
    let ok = table.windows(2).all(|w| (w[1][0] - w[0][0]) * sign > -num!(length.contact.solids)) && table.iter().skip(1).all(|p| p[1] > 0.0 && p[1] < half_pitch);
    if std::env::var_os("CADASTER_TRACE").is_some() {
        let bad = table.windows(2).position(|w| (w[1][0] - w[0][0]) * sign <= -num!(length.contact.solids));
        eprintln!("teeth: error {error:e}, clean {ok}, first step back {bad:?} of {} {:?}, shortest side {:e}", table.len(), bad.map(|i| [table[i], table[i + 1]]), half.iter().map(|s| dist(s.from, s.to)).fold(f64::MAX, f64::min));
    }
    if !ok || !(error <= t.tolerance) || half.iter().any(|s| dist(s.from, s.to) <= num!(length.zero_edge.solids_toothed)) {
        return Err(TeethFault::Unproven);
    }
    let neck = table.iter().filter(|p| (r - p[0]) * sign > 0.0).map(|p| 2.0 * (half_pitch - p[1]) * p[0]).fold(2.0 * (0.25 * PI * t.module - 0.5 * t.thin), f64::min);
    let tip_width = 2.0 * (half_pitch - angle_of(end)) * tip;
    // all gaps: up one side, down the other, then the tip of the tooth
    let mut sides = Vec::with_capacity(t.count * (2 * half.len() + 1));
    let flip = |p: P2| [p[0], -p[1]];
    let place = |k: usize, p: P2| turned(p, half_pitch * (2 * k + 1) as f64);
    let side = |to: P2, arc: Option<(P2, bool)>| match arc {
        None => Side::Line(to),
        Some((center, ccw)) => Side::Arc { to, center, ccw },
    };
    let start = place(0, flip(end));
    for k in 0..t.count {
        // (the mirror image walked backwards turns the same way as the side itself)
        for s in half.iter().rev() {
            sides.push(side(place(k, flip(s.from)), s.arc.map(|(c, ccw)| (place(k, flip(c)), ccw))));
        }
        for s in &half {
            sides.push(side(place(k, s.to), s.arc.map(|(c, ccw)| (place(k, c), ccw))));
        }
        let next = if k + 1 == t.count { start } else { place(k + 1, flip(end)) };
        sides.push(Side::Arc { to: next, center: [0.0; 2], ccw: true });
    }
    let area = bent::area(&bent::segs(start, &sides));
    Ok(Toothed { teeth: t.clone(), outline: Outline::Bent { start, sides }, area, pitch: r, base, tip, root, tip_width, neck, round, undercut, flank_from, error, half, table })
}

struct Half {
    half: Vec<Seg>,
    round: f64,
    undercut: Option<f64>,
    flank_from: f64,
    error: f64,
}

fn along(s: &Seg, k: f64) -> P2 {
    match s.arc {
        None => [0, 1].map(|i| s.from[i] + k * (s.to[i] - s.from[i])),
        Some((c, _)) => {
            let q = turned([s.from[0] - c[0], s.from[1] - c[1]], k * s.sweep());
            [c[0] + q[0], c[1] + q[1]]
        }
    }
}

fn root_arc(rho: f64, to: P2) -> Option<Seg> {
    (angle_of(to) * rho > num!(length.zero_edge.boolean)).then_some(Seg { from: [rho, 0.0], to, arc: Some(([0.0; 2], true)) })
}

// the side of a gap between outer teeth
fn wheel_side(t: &Teeth, r: f64, base: f64, tip: f64, root: f64, half_pitch: f64) -> Result<Half, TeethFault> {
    let w = 0.25 * PI * t.module + 0.5 * t.thin;
    let bottom = t.shift - t.dedendum;
    // the round corner touches the flat tip and the flank of the tool: where its centre stands, and the flank there
    let corner = |rho: f64| -> (P2, f64) {
        let y = bottom + rho;
        match t.flank {
            Flank::Involute { angle } => {
                let (sn, c) = angle.to_radians().sin_cos();
                let yj = y - rho * sn;
                ([w + (y - t.shift) * sn / c - rho / c, y], ((r * sn + yj / sn) / (r * c)).atan())
            }
            Flank::Cycloid { roll } => {
                let f = root_of(&|f| -(-roll * (1.0 - f.cos()) + rho * (0.5 * f).sin() + t.dedendum - rho), 0.0, PI);
                ([w - roll * (f - f.sin()) - rho * (0.5 * f).cos(), y], -f)
            }
        }
    };
    let flat = num!(march.step.solids_wheel_side_3) * w;
    let mut round = t.round.max(num!(march.step.solids_wheel_side) * t.module);
    if corner(round).0[0] < flat {
        if corner(0.0).0[0] < flat {
            return Err(TeethFault::GapPointed);
        }
        round = root_of(&|x| flat - corner(x).0[0], 0.0, round);
    }
    let (c, joint) = corner(round);
    if c[1] > -num!(march.step.solids_wheel_side) * t.module {
        return Err(TeethFault::ShiftTooLarge { most: t.dedendum - round - num!(march.step.solids_wheel_side_2) * t.module });
    }
    let cut = Cut { r, w, shift: t.shift, flank: t.flank, corner: c, round, joint };
    // where the foot would go over into the flank
    let end = match t.flank {
        Flank::Involute { angle } => -c[1] / angle.to_radians().tan() - c[0],
        Flank::Cycloid { roll } => -w - roll * joint,
    };
    let (mut foot_end, mut from, mut undercut) = (end, cut.joint, None);
    if base > 0.0 && joint < 0.0 {
        // the straight flank of the tool reaches below the point where its involute ends: foot and involute cross, or just miss each other
        let radius = |s: f64| len2(cut.foot(s).0);
        let over = |s: f64| {
            let p = cut.foot(s).0;
            angle_of(cut.flank(cut.at_radius(len2(p))).0) - angle_of(p)
        };
        // the last place of the foot below the base circle
        let low = if radius(-c[0]) >= base { -c[0] } else { root_of(&|s| radius(s) - base, -c[0], end) };
        if over(low) >= 0.0 {
            // thinner than can be seen: they meet on the base circle
            (foot_end, from) = (low, cut.at_radius(radius(low)));
        } else {
            foot_end = root_of(&over, low, end);
            let rho = radius(foot_end);
            (from, undercut) = (cut.at_radius(rho), Some(rho));
        }
        if radius(foot_end) >= tip {
            return Err(TeethFault::Pointed { at: radius(foot_end) });
        }
    }
    let to = cut.at_radius(tip);
    if to <= from {
        return Err(TeethFault::ShiftTooLarge { most: 0.0 });
    }
    if angle_of(cut.flank(to).0) >= half_pitch - num!(param.range_end.solids) {
        let at = root_of(&|x| angle_of(cut.flank(x).0) - half_pitch, from, to);
        return Err(TeethFault::Pointed { at: len2(cut.flank(at).0) });
    }
    let mut half: Vec<Seg> = root_arc(root, cut.foot(-c[0]).0).into_iter().collect();
    let foot: Curve = Box::new(|s| cut.foot(s));
    let flank: Curve = Box::new(|x| cut.flank(x));
    let (a, e1) = fit(&*foot, -c[0], foot_end, t.tolerance);
    let cuts = if from < 0.0 && to > 0.0 { vec![from, 0.0, to] } else { vec![from, to] };
    half.extend(a);
    let mut error = e1;
    for k in cuts.windows(2) {
        let (b, e) = fit(&*flank, k[0], k[1], t.tolerance);
        half.extend(b);
        error = error.max(e);
    }
    joined(&mut half)?;
    Ok(Half { half, round, undercut, flank_from: len2(cut.flank(from).0), error })
}

// the side of a gap between the teeth of a ring: the flank is that of an outer tooth of the same tool that fills the gap; the foot is a
// round corner that touches flank and root
fn ring_side(t: &Teeth, r: f64, base: f64, tip: f64, root: f64, half_pitch: f64) -> Result<Half, TeethFault> {
    if tip < base * (1.0 + num!(march.step.solids_ring_side)) {
        return Err(TeethFault::TipInsideBase { most: r + t.shift - base });
    }
    let cut = Cut { r, w: 0.25 * PI * t.module - 0.5 * t.thin, shift: t.shift, flank: t.flank, corner: [0.0; 2], round: 0.0, joint: 0.0 };
    // seen from the middle of the gap, walked inwards
    let over = |p: P2| turned([p[0], -p[1]], half_pitch);
    let flank = |x: f64| {
        let (p, d) = cut.flank(-x);
        let q = turned([d[0], -d[1]], half_pitch);
        (over(p), [-q[0], -q[1]])
    };
    let (inside, outside) = (-cut.at_radius(tip), -cut.at_radius(root));
    if angle_of(flank(inside).0) >= half_pitch - num!(param.range_end.solids) {
        return Err(TeethFault::Pointed { at: tip });
    }
    // the corner circle: its centre lies its radius beside the flank and its radius inside the root
    let corner = |rho: f64| {
        let centre = |x: f64| {
            let (p, d) = flank(x);
            [p[0] - rho * d[1], p[1] + rho * d[0]]
        };
        // (inwards the distance falls)
        let x = root_of(&|x| root - rho - len2(centre(x)), outside, inside);
        (x, centre(x))
    };
    let asked = t.round.max(num!(march.step.solids_wheel_side) * t.module);
    let fits = |rho: f64| angle_of(corner(rho).1) > num!(march.step.solids_wheel_side) * half_pitch;
    let round = if fits(asked) {
        asked
    } else {
        let k = (1..int!(samples.along.solids_ring_side)).rev().map(|i| asked * i as f64 / 200.0).find(|x| fits(*x)).ok_or(TeethFault::GapPointed)?;
        let (mut lo, mut hi) = (k, k + asked / 200.0);
        for _ in 0..int!(steps.bisection.solids_ring_side) {
            let m = 0.5 * (lo + hi);
            if fits(m) { lo = m } else { hi = m }
        }
        lo
    };
    let (x, c) = corner(round);
    if x >= inside - num!(length.contact.solids) {
        return Err(TeethFault::GapPointed);
    }
    let a = angle_of(c);
    let low = [root * a.cos(), root * a.sin()];
    let mut half: Vec<Seg> = root_arc(root, low).into_iter().collect();
    half.push(Seg { from: low, to: flank(x).0, arc: Some((c, true)) });
    let cuts = if x < 0.0 && inside > 0.0 { vec![x, 0.0, inside] } else { vec![x, inside] };
    let mut error = 0.0f64;
    for k in cuts.windows(2) {
        let (b, e) = fit(&flank, k[0], k[1], t.tolerance);
        half.extend(b);
        error = error.max(e);
    }
    joined(&mut half)?;
    Ok(Half { half, round, undercut: None, flank_from: len2(flank(x).0), error })
}

// neighbours share their corner to the last digit
fn joined(half: &mut [Seg]) -> Result<(), TeethFault> {
    for i in 1..half.len() {
        if dist(half[i - 1].to, half[i].from) > num!(length.same_point.local) {
            return Err(TeethFault::Unproven);
        }
        half[i].from = half[i - 1].to;
    }
    Ok(())
}

// ---------------------------------------------------------------- the body

/// the round wall with the radius `wall` round the Z axis, whole from z = 0 to `height`, and its upper and lower circle; `hole`: the wall
/// of a hole. `with_teeth` takes these three out of the numbering of the blank: what stood behind them moves up, the teeth come last
pub fn round_wall(blank: &Body, wall: f64, height: f64, hole: bool) -> Option<(FaceId, [EdgeId; 2])> {
    let circle = |l: &Loop, z: f64| match l[..] {
        [(e, _)] => matches!(&blank.edges[e.0 as usize], Edge::Circle { center, radius, .. } if center[0].hypot(center[1]) < num!(length.same_geometry.solids) && (center[2] - z).abs() < num!(length.same_geometry.solids) && (radius - wall).abs() < num!(length.same_geometry.solids)).then_some(e),
        _ => None,
    };
    blank.faces.iter().enumerate().find_map(|(i, f)| match &f.surface {
        Surface::Cylinder { origin, axis, radius } if f.outward != hole && f.inner.len() == 1 && (radius - wall).abs() < num!(length.same_geometry.solids) && origin[0].hypot(origin[1]) < num!(length.same_geometry.solids) && axis[0].hypot(axis[1]) < num!(length.same_geometry.solids_screw_mesh) => {
            let up = |a: &Loop, b: &Loop| Some([circle(a, height)?, circle(b, 0.0)?]);
            up(&f.outer, &f.inner[0]).or_else(|| up(&f.inner[0], &f.outer)).map(|e| (FaceId(i as u32), e))
        }
        _ => None,
    })
}

/// The round wall of the blank `blank` (z = 0 to the last height of `layers`, radius `wall` round the Z axis) replaced by the walls of
/// the teeth `g`. The wall must be there whole, with its two full circles; everything else of the blank stays as it is, so whatever was
/// done to it (a bore, pockets, a hub) is kept. `layers`: [height, degrees], from [0, 0] up: between two of them the outline turns evenly
/// (exact screw surfaces, no turn: planes and cylinders). Two layers with opposite turns are a herringbone.
/// `ends`: the teeth are cut off by a cone at both ends (exact cones; the curves where they cut the flanks are splines within 1e-7 mm).
/// Refused: BrokenModel (no such wall), NotInsideFace (the teeth do not go round it: the blank reaches into them), NotFinite, NotPositive.
pub fn with_teeth(blank: &Body, wall: f64, g: &Toothed, layers: &[[f64; 2]], ends: Option<EndCut>) -> Result<Body, Refusal> {
    if layers.iter().flatten().any(|x| !x.is_finite()) || !wall.is_finite() {
        return Err(Refusal::NotFinite);
    }
    if layers.len() < 2 || layers[0] != [0.0; 2] || layers.windows(2).any(|w| w[1][0] - w[0][0] <= num!(length.zero_edge.geom_tol) || (w[1][1] - w[0][1]).abs() > num!(angle.limit.solids_with_teeth)) {
        return Err(Refusal::NotPositive);
    }
    let height = layers[layers.len() - 1][0];
    let inner = g.teeth.inner;
    if let Some(e) = ends {
        if !(e.depth.is_finite() && e.angle.is_finite()) {
            return Err(Refusal::NotFinite);
        }
        // it stays on the teeth, and in the first and the last layer
        let room = (layers[1][0] - layers[0][0]).min(height - layers[layers.len() - 2][0]) * if layers.len() == 2 { 0.5 } else { 1.0 };
        if e.depth <= num!(length.smallest_size.solids_with_teeth) || !(e.angle > num!(angle.limit.solids_with_teeth_2) && e.angle < num!(angle.limit.solids_with_teeth_3)) || e.depth >= (g.tip - g.root).abs() - num!(length.smallest_size.sheet_app) || e.high() >= room - num!(length.smallest_size.sheet_app) {
            return Err(Refusal::TooDeep);
        }
    }
    if if inner { wall <= g.root } else { wall >= g.root } {
        return Err(Refusal::NotInsideFace);
    }
    let (FaceId(gone), [top, bottom]) = round_wall(blank, wall, height, inner).ok_or(Refusal::BrokenModel)?;
    let gone = gone as usize;
    // nothing else of the blank may reach the teeth
    let lost = [top, bottom].map(|e| blank.edge_ends(e, false).0);
    let reaches = |p: Vec3| if inner { p[0].hypot(p[1]) < wall } else { p[0].hypot(p[1]) > wall };
    if blank.vertices.iter().enumerate().any(|(i, p)| !lost.contains(&VertexId(i as u32)) && reaches(*p)) {
        return Err(Refusal::NotInsideFace);
    }
    // the blank without that wall, numbered anew
    let mut b = Body::empty();
    let place = |keep: &dyn Fn(usize) -> bool, n: usize| -> Vec<u32> {
        let mut next = 0;
        (0..n).map(|i| if keep(i) { next += 1; next - 1 } else { u32::MAX }).collect()
    };
    let vs = place(&|i| !lost.contains(&VertexId(i as u32)), blank.vertices.len());
    let es = place(&|i| i != top.0 as usize && i != bottom.0 as usize, blank.edges.len());
    let fs = place(&|i| i != gone, blank.faces.len());
    b.vertices = blank.vertices.iter().enumerate().filter(|(i, _)| vs[*i] != u32::MAX).map(|v| *v.1).collect();
    for (i, e) in blank.edges.iter().enumerate().filter(|(i, _)| es[*i] != u32::MAX) {
        let mut e = e.clone();
        renumber(&mut e, &vs);
        if [blank.edge_ends(EdgeId(i as u32), false).0, blank.edge_ends(EdgeId(i as u32), false).1].iter().any(|v| lost.contains(v)) {
            return Err(Refusal::BrokenModel);
        }
        b.edges.push(e);
    }
    let rims = tooth_walls(&mut b, g, layers, ends);
    let mut used = [false; 2];
    let teeth_faces = std::mem::take(&mut b.faces);
    for (i, f) in blank.faces.iter().enumerate().filter(|(i, _)| *i != gone) {
        let mut f = f.clone();
        for l in std::iter::once(&mut f.outer).chain(f.inner.iter_mut()) {
            let at = [top, bottom].iter().position(|e| l.iter().any(|x| x.0 == *e));
            match at {
                Some(k) if l.len() == 1 && matches!(blank.faces[i].surface, Surface::Plane { .. }) => {
                    *l = rims[k].clone();
                    used[k] = true;
                }
                Some(_) => return Err(Refusal::BrokenModel),
                None => l.iter_mut().for_each(|x| x.0 = EdgeId(es[x.0 .0 as usize])),
            }
        }
        b.faces.push(f);
    }
    if used != [true; 2] {
        return Err(Refusal::BrokenModel);
    }
    b.faces.extend(teeth_faces);
    b.caps = blank.caps.iter().filter(|c| c.0 .0 as usize != gone && c.1 .0 as usize != gone).map(|c| (FaceId(fs[c.0 .0 as usize]), FaceId(fs[c.1 .0 as usize]))).collect();
    b.check()?;
    Ok(b)
}

fn renumber(e: &mut Edge, to: &[u32]) {
    let new = |v: &mut VertexId| v.0 = to[v.0 as usize];
    match e {
        Edge::Circle { vertex, .. } | Edge::Ellipse { vertex, .. } => new(vertex),
        Edge::Line { from, to } | Edge::Hyperbola { from, to, .. } | Edge::Arc { from, to, .. } | Edge::Helix { from, to, .. } | Edge::EllipseArc { from, to, .. } | Edge::Parabola { from, to, .. } | Edge::Spline { from, to, .. } => {
            new(from);
            new(to);
        }
    }
}

/// the ends of the teeth cut off by a cone on both sides of the wheel, as the head of a bolt is
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EndCut {
    /// how much is taken off the tip of a tooth on the end face, square to the axis
    pub depth: f64,
    /// the angle between the cone and the end face, in degrees
    pub angle: f64,
}

impl EndCut {
    fn slope(&self) -> f64 {
        self.angle.to_radians().tan()
    }
    /// how far it reaches down from the end face
    pub fn high(&self) -> f64 {
        self.depth * self.slope()
    }
    /// the radius where the cone meets the end face
    pub fn from(&self, g: &Toothed) -> f64 {
        if g.teeth.inner { g.tip + self.depth } else { g.tip - self.depth }
    }
    /// what one such cut takes away: the ring under the cone as far as it is tooth, summed over the radius
    pub fn volume(&self, g: &Toothed) -> f64 {
        let (hp, from, n) = (PI / g.teeth.count as f64, self.from(g), 400);
        let step = (g.tip - from) / n as f64;
        (0..n).map(|i| from + step * (i as f64 + 0.5)).map(|p| (hp - g.angle_at(p)) * p * (p - from).abs()).sum::<f64>() * step.abs() * 2.0 * g.teeth.count as f64 * self.slope()
    }
}

// the curve in which a cone round the axis cuts the wall over one side of the outline, as a spline over the parameter of that side (so
// that the wall can be measured and drawn between its two curves): at u the side point stands at the height z(its radius), turned by
// turn * (that height - z0) / rise
fn cone_cut(s: &Seg, z: &dyn Fn(f64) -> [f64; 2], (z0, rise, turn): (f64, f64, f64)) -> SplineCurve {
    let at = |u: f64| -> (Vec3, Vec3) {
        let p = along(s, u);
        let d = match s.arc {
            None => [s.to[0] - s.from[0], s.to[1] - s.from[1]],
            Some((c, _)) => [-(p[1] - c[1]) * s.sweep(), (p[0] - c[0]) * s.sweep()],
        };
        let rho = len2(p);
        let [h, slope] = z(rho);
        let dh = slope * (p[0] * d[0] + p[1] * d[1]) / rho;
        let (a, da) = (turn * (h - z0) / rise, turn * dh / rise);
        let (q, v) = (turned(p, a), turned([d[0] - da * p[1], d[1] + da * p[0]], a));
        ([q[0], q[1], h], [v[0], v[1], dh])
    };
    let mut n = 2;
    loop {
        let mut points = vec![at(0.0).0];
        let w = 1.0 / n as f64;
        let mut off = 0.0f64;
        for i in 0..n {
            let ((p, d), (q, e)) = (at(i as f64 * w), at((i + 1) as f64 * w));
            let (a, b): (Vec3, Vec3) = (std::array::from_fn(|k| p[k] + d[k] * w / 3.0), std::array::from_fn(|k| q[k] - e[k] * w / 3.0));
            let m = at((i as f64 + 0.5) * w).0;
            off = (0..3).map(|k| ((p[k] + 3.0 * a[k] + 3.0 * b[k] + q[k]) / 8.0 - m[k]).abs()).fold(off, f64::max);
            points.extend([a, b, q]);
        }
        if off < num!(iterate.integral.solids_cone_cut) || n >= int!(limit.most.solids_cone_cut) {
            let mut mults = vec![3; n + 1];
            (mults[0], mults[n]) = (4, 4);
            return SplineCurve { degree: 3, points, weights: None, knots: (0..=n).map(|i| i as f64 * w).collect(), mults, closed: false };
        }
        n *= 2;
    }
}

// the walls of all layers and the cones at the ends; the loops for the top and the bottom plane
fn tooth_walls(b: &mut Body, g: &Toothed, layers: &[[f64; 2]], ends: Option<EndCut>) -> [Loop; 2] {
    let Outline::Bent { start, sides } = &g.outline else { return [vec![], vec![]] };
    let mut segs = bent::segs(*start, sides);
    // the material of a ring lies outside: a hole runs clockwise
    if g.teeth.inner {
        segs = bent::reverse(&segs);
    }
    // the sides under the cone, parted where it meets the end face
    let from = ends.map(|e| e.from(g));
    let beyond = |s: &Seg| from.is_some_and(|f| (len2(along(s, 0.5)) - f) * (g.tip - f) > 0.0);
    if let Some(f) = from {
        segs = segs.iter().flat_map(|s| {
            let over = |k: f64| (len2(along(s, k)) - f) * if len2(s.from) < len2(s.to) { 1.0 } else { -1.0 };
            let k = root_of(&over, 0.0, 1.0);
            let p = along(s, k);
            if dist(p, s.from) < num!(length.same_point.model_find) || dist(p, s.to) < num!(length.same_point.model_find) { vec![*s] } else { vec![Seg { to: p, ..*s }, Seg { from: p, ..*s }] }
        }).collect();
    }
    let n = segs.len();
    let high: Vec<bool> = segs.iter().map(&beyond).collect();
    let height = layers[layers.len() - 1][0];
    // the rim of the outline at the height z: its corners and edges. `cut`: the end face there (+1 top, -1 bottom); `lift`: height,
    // rise and turn (radians) of the layer beside it, with the angle at its lower end
    let rim = |b: &mut Body, z: f64, end: f64, (z0, rise, turn, a0): (f64, f64, f64, f64)| -> (Vec<VertexId>, Vec<EdgeId>) {
        let under = |rho: f64| match (ends, from) {
            (Some(e), Some(f)) if end != 0.0 => {
                // (by the side the tips are on, not by the sign of rho - f: that is a hair of either sign where the cone begins)
                let way = (g.tip - f).signum();
                [z - end * e.slope() * way * (rho - f), -end * e.slope() * way]
            }
            _ => [z, 0.0],
        };
        let lifted = |p: P2, h: f64| turned(p, a0 + turn * (h - z0) / rise);
        let v: Vec<VertexId> = (0..n)
            .map(|i| {
                let p = segs[i].from;
                let h = if end != 0.0 && high[i] && high[(i + n - 1) % n] { under(len2(p))[0] } else { z };
                let q = lifted(p, h);
                b.push_vertex([q[0], q[1], h])
            })
            .collect();
        let e = (0..n)
            .map(|i| {
                let (s, from, to) = (&segs[i], v[i], v[(i + 1) % n]);
                let round = s.arc.is_some_and(|(c, _)| len2(c) < num!(length.same_geometry.solids));
                b.push_edge(match s.arc {
                    _ if end != 0.0 && high[i] && !round => {
                        let base = Seg { from: turned(s.from, a0), to: turned(s.to, a0), arc: s.arc.map(|(c, ccw)| (turned(c, a0), ccw)) };
                        let mut curve = cone_cut(&base, &under, (z0, rise, turn));
                        let last = curve.points.len() - 1;
                        (curve.points[0], curve.points[last]) = (b.pos(from), b.pos(to));
                        Edge::Spline { from, to, curve: Box::new(curve), range: [0.0, 1.0], meet: None }
                    }
                    None => Edge::Line { from, to },
                    Some((c, ccw)) => {
                        let h = b.pos(from)[2];
                        let q = lifted(c, h);
                        Edge::Arc { from, to, center: [q[0], q[1], h], axis: [0.0, 0.0, if ccw { 1.0 } else { -1.0 }], radius: s.radius() }
                    }
                })
            })
            .collect();
        (v, e)
    };
    // the loop of an end face, and the cones of the teeth there
    let close = |b: &mut Body, z: f64, end: f64, v: &[VertexId], e: &[EdgeId]| -> Loop {
        let up = end > 0.0;
        let (Some(cut), Some(f), Some(first)) = (ends, from, (0..n).find(|&i| high[i] && !high[(i + n - 1) % n])) else {
            return if up { e.iter().map(|&e| (e, false)).collect() } else { e.iter().rev().map(|&e| (e, true)).collect() };
        };
        let mut plane: Loop = vec![];
        let mut i = 0;
        while i < n {
            let k = (first + i) % n;
            if !high[k] {
                plane.push((e[k], false));
                i += 1;
                continue;
            }
            let long = (0..n).take_while(|j| high[(k + j) % n]).count();
            let ccw = if g.teeth.inner { -1.0 } else { 1.0 };
            let arc = b.push_edge(Edge::Arc { from: v[k], to: v[(k + long) % n], center: [0.0, 0.0, z], axis: [0.0, 0.0, ccw], radius: f });
            plane.push((arc, false));
            let mut outer: Loop = (0..long).map(|j| (e[(k + j) % n], false)).collect();
            outer.push((arc, true));
            if !up {
                outer = outer.iter().rev().map(|x| (x.0, !x.1)).collect();
            }
            let grows = if g.teeth.inner { end } else { -end };
            b.push_face(Face { surface: Surface::Cone { origin: [0.0, 0.0, z], axis: [0.0, 0.0, grows], radius: f, half_angle: FRAC_PI_2 - cut.angle.to_radians() }, outward: !g.teeth.inner, outer, inner: vec![] });
            i += long;
        }
        if up { plane } else { plane.iter().rev().map(|x| (x.0, true)).collect() }
    };
    let layer = |k: usize| {
        let w = [layers[k], layers[k + 1]];
        (w[0][0], w[1][0] - w[0][0], (w[1][1] - w[0][1]).to_radians(), w[0][1].to_radians())
    };
    let count = layers.len() - 1;
    let (mut vb, mut eb) = rim(b, 0.0, -1.0, layer(0));
    let bottom = close(b, 0.0, -1.0, &vb, &eb);
    for k in 0..count {
        let (z, rise, turn, a0) = layer(k);
        let straight = turn.abs() < num!(angle.parallel.solids_tooth_walls);
        let (vt, et) = rim(b, z + rise, if k + 1 == count { 1.0 } else { 0.0 }, (z, rise, if straight { 0.0 } else { turn }, a0));
        let up: Vec<EdgeId> = (0..n)
            .map(|i| {
                let (from, to) = (vb[i], vt[i]);
                let part = (b.pos(to)[2] - b.pos(from)[2]) / rise;
                b.push_edge(if straight { Edge::Line { from, to } } else { Edge::Helix { from, to, angle: turn * part, rise: rise * part } })
            })
            .collect();
        for i in 0..n {
            let t = &segs[i];
            let s = Seg { from: turned(t.from, a0), to: turned(t.to, a0), arc: t.arc.map(|(c, ccw)| (turned(c, a0), ccw)) };
            let outer = vec![(eb[i], false), (up[(i + 1) % n], false), (et[i], true), (up[i], true)];
            let (surface, outward) = match (s.arc, straight) {
                (None, true) => {
                    let d = [s.to[0] - s.from[0], s.to[1] - s.from[1]];
                    let l = len2(d);
                    (Surface::Plane { origin: [s.from[0], s.from[1], z], normal: [d[1] / l, -d[0] / l, 0.0] }, true)
                }
                (Some((c, ccw)), true) => (Surface::Cylinder { origin: [c[0], c[1], z], axis: [0.0, 0.0, 1.0], radius: s.radius() }, ccw),
                (None, false) => (Surface::Screw { gen: Generator::Line { from: [s.from[0], s.from[1], z], to: [s.to[0], s.to[1], z] }, angle: turn, rise }, true),
                (Some((c, _)), false) => (Surface::Screw { gen: Generator::Arc { center: c, z, radius: s.radius(), start: crate::arcs::ang(c, s.from), sweep: s.sweep() }, angle: turn, rise }, true),
            };
            b.push_face(Face { surface, outward, outer, inner: vec![] });
        }
        (vb, eb) = (vt, et);
    }
    [close(b, height, 1.0, &vb, &eb), bottom]
}

impl Body {
    // the four sides of a wall of a level generator that climbs: [lower rim, upper rim, side at u = 0, side at u = 1], each with "it runs the
    // way u (a rim) or the height of the screw (a side) grows". Found by place, not by the order of the loop: a mirrored wall has another one
    fn screw_sides(&self, f: &Face) -> Option<[(EdgeId, bool); 4]> {
        let Surface::Screw { gen, angle, rise } = &f.surface else { return None };
        let level = gen.at(0.0)[2];
        if f.outer.len() != 4 || !f.inner.is_empty() || (gen.at(1.0)[2] - level).abs() > num!(length.same_geometry.solids_screw_mesh) {
            return None;
        }
        let climbs = |k: usize| matches!(self.edges[f.outer[k].0 .0 as usize], Edge::Helix { .. });
        let k = if !climbs(0) && climbs(1) && !climbs(2) && climbs(3) { 0 } else if climbs(0) && !climbs(1) && climbs(2) && !climbs(3) { 1 } else { return None };
        let ends = |e: EdgeId| {
            let (a, b) = self.edge_ends(e, false);
            [self.pos(a), self.pos(b)]
        };
        let turn = |p: Vec3| (p[2] - level) / rise;
        let off = |p: Vec3, u: f64| {
            let d = sub3(p, crate::screw::screw_at(gen, *angle, *rise, u, turn(p)));
            dot3(d, d)
        };
        let rim = |k: usize| {
            let (e, p) = (f.outer[k].0, ends(f.outer[k].0));
            (e, off(p[0], 0.0) + off(p[1], 1.0) <= off(p[0], 1.0) + off(p[1], 0.0))
        };
        let side = |k: usize| {
            let (e, p) = (f.outer[k].0, ends(f.outer[k].0));
            (e, turn(p[0]) < turn(p[1]))
        };
        let (mut low, mut top) = (rim(k), rim(k + 2));
        let mean = |e: EdgeId| ends(e).map(turn).iter().sum::<f64>();
        if mean(low.0) > mean(top.0) {
            (low, top) = (top, low);
        }
        let (mut left, mut right) = (side(k + 1), side((k + 3) % 4));
        let at = |e: EdgeId, u: f64| off(ends(e)[0], u);
        if at(left.0, 0.0) + at(right.0, 1.0) > at(left.0, 1.0) + at(right.0, 0.0) {
            (left, right) = (right, left);
        }
        Some([low, top, left, right])
    }

    // its lower and its upper end at u along the generator, as parts of the rise
    fn screw_ends(&self, f: &Face) -> Option<impl Fn(f64) -> [f64; 2] + '_> {
        let Surface::Screw { gen, rise, .. } = &f.surface else { return None };
        let [low, top, ..] = self.screw_sides(f)?;
        let (level, rise) = (gen.at(0.0)[2], *rise);
        Some(move |u: f64| [low, top].map(|(e, way)| {
            let z = match &self.edges[e.0 as usize] {
                Edge::Spline { curve, .. } => curve.point(if way { u } else { 1.0 - u })[2],
                _ => self.pos(self.edge_ends(e, false).0)[2],
            };
            (z - level) / rise
        }))
    }

    // does the wall go over the whole height of its screw, from the generator on
    fn screw_whole(&self, f: &Face) -> bool {
        let Some([low, top, ..]) = self.screw_sides(f) else { return true };
        let curved = |e: EdgeId| matches!(self.edges[e.0 as usize], Edge::Spline { .. });
        let [a, b] = self.screw_ends(f).map_or([0.0, 1.0], |e| e(0.0));
        !curved(low.0) && !curved(top.0) && a.abs() < num!(param.range_end.solids) && (b - 1.0).abs() < num!(param.range_end.solids)
    }

    /// flux and area of a screw wall between two curves over the parameter of its generator (measure.rs has the whole screw). None: it is a
    /// whole one
    pub(crate) fn screw_part(&self, f: &Face) -> Option<(f64, f64)> {
        if self.screw_whole(f) {
            return None;
        }
        let ends = self.screw_ends(f)?;
        let Surface::Screw { gen, angle, rise } = &f.surface else { return None };
        // the curves are cubic in up to 64 pieces, the rest is smooth: panels at the same places
        let (n, x, w) = (64, [0.0, (3.0f64 / 7.0 - 2.0 / 7.0 * 1.2f64.sqrt()).sqrt(), (3.0f64 / 7.0 + 2.0 / 7.0 * 1.2f64.sqrt()).sqrt()], [0.0, (18.0 + 30f64.sqrt()) / 36.0, (18.0 - 30f64.sqrt()) / 36.0]);
        let (mut flux, mut area) = (0.0, 0.0);
        for i in 0..n {
            for (k, side) in [(1, -1.0), (1, 1.0), (2, -1.0), (2, 1.0)] {
                let u = (i as f64 + 0.5 + 0.5 * side * x[k]) / n as f64;
                let weight = 0.5 * w[k] / n as f64;
                let (g, e) = (crate::screw::screw_at(gen, 0.0, 0.0, u, 0.0), crate::screw::normal_element(gen, *angle, *rise, u));
                let [a, b] = ends(u);
                flux += weight * ((b - a) * dot3(g, e) + 0.5 * rise * e[2] * (b * b - a * a));
                area += weight * (b - a) * dot3(e, e).sqrt();
            }
        }
        Some((flux, area))
    }

    // a screw wall as a grid between its four boundary lines
    fn mesh_screw_part(&self, f: &Face, edges: &[Vec<u32>], points: &mut Vec<Vec3>, tris: &mut Vec<[u32; 3]>) -> bool {
        let (Some(ends), Some(sides), Surface::Screw { gen, angle, rise }) = (self.screw_ends(f), self.screw_sides(f), &f.surface) else { return false };
        let [low, top, left, right] = sides.map(|(e, way)| {
            let mut ids = edges[e.0 as usize].clone();
            if !way {
                ids.reverse();
            }
            ids
        });
        let (nu, ns) = (low.len() - 1, left.len() - 1);
        if top.len() != nu + 1 || right.len() != ns + 1 {
            return false;
        }
        let mut grid = vec![vec![0u32; nu + 1]; ns + 1];
        for (j, row) in grid.iter_mut().enumerate() {
            for (i, at) in row.iter_mut().enumerate() {
                *at = match (i, j) {
                    (_, 0) => low[i],
                    (_, j) if j == ns => top[i],
                    (0, _) => left[j],
                    (i, _) if i == nu => right[j],
                    _ => {
                        let u = i as f64 / nu as f64;
                        let [a, b] = ends(u);
                        points.push(crate::screw::screw_at(gen, *angle, *rise, u, a + (b - a) * j as f64 / ns as f64));
                        points.len() as u32 - 1
                    }
                };
            }
        }
        for j in 0..ns {
            for i in 0..nu {
                let q = [grid[j][i], grid[j][i + 1], grid[j + 1][i + 1], grid[j + 1][i]];
                let far = |a: u32, b: u32| {
                    let d = sub3(points[a as usize], points[b as usize]);
                    dot3(d, d)
                };
                if far(q[0], q[2]) <= far(q[1], q[3]) {
                    tris.extend([[q[0], q[1], q[2]], [q[0], q[2], q[3]]]);
                } else {
                    tris.extend([[q[0], q[1], q[3]], [q[1], q[2], q[3]]]);
                }
            }
        }
        true
    }
}

/// the triangles of a body with screw walls between faces of any other kind (a helical wheel with a rounded bore): the screw faces as
/// `mesh` draws them, all others as `mesh_checked_rel` does. A body without screw walls: `mesh_checked_rel`. Closed, else refused
pub fn mesh_with_screws(body: &Body, chord: f64, rel: f64) -> Result<Mesh, Refusal> {
    if !body.has_screw() {
        return body.mesh_checked_rel(chord, rel);
    }
    let chord = if chord.is_finite() && chord > 0.0 { chord } else { num!(mesh.chord.solids_helix_steps) };
    let steps = body.helix_steps(chord);
    let cuts = body.rim_cuts(chord, steps);
    // the round faces beside the screws, as fine as their radius asks for
    let mut fine = vec![chord; body.edges.len()];
    let of = |f: &Face| match &f.surface {
        Surface::Cylinder { radius, .. } | Surface::Sphere { radius, .. } | Surface::Torus { minor: radius, .. } if rel.is_finite() => chord.min((rel * radius).max(chord / 20.0)),
        _ => chord,
    };
    for f in &body.faces {
        for (e, _) in std::iter::once(&f.outer).chain(&f.inner).flatten() {
            fine[e.0 as usize] = fine[e.0 as usize].min(of(f));
        }
    }
    let mut m = Mesh { points: body.vertices.clone(), ..Mesh::default() };
    let edges: Vec<Vec<u32>> = body.edges.iter().enumerate().map(|(k, e)| body.sample_edge(EdgeId(k as u32), e, fine[k], (steps, cuts[k]), &mut m.points)).collect();
    // the lower and the upper rim of a screw wall need the same number of points, at the same places along the generator
    let mut edges = edges;
    let mut wide = vec![0usize; body.edges.len()];
    let mut walls: Vec<[usize; 2]> = vec![];
    for f in &body.faces {
        let (Some([low, top, ..]), Surface::Screw { gen, angle, .. }) = (body.screw_sides(f), &f.surface) else { continue };
        let w = [low, top].map(|e| e.0 .0 as usize);
        walls.push(w);
        // (a quad of the width w whose rows are turned by d is off the wall by d w / 4: screw.rs, `rim_cuts`)
        let long = match gen {
            Generator::Line { from, to } => (to[0] - from[0]).hypot(to[1] - from[1]),
            Generator::Arc { radius, sweep, .. } => radius * sweep.abs(),
        };
        wide[w[0]] = wide[w[0]].max(((long * angle.abs() / steps as f64 / (num!(mesh.heuristic.solids_rim_cuts) * chord)).ceil() as usize).clamp(1, 5000));
    }
    // (three layers at most hang together over their rims)
    for _ in 0..int!(steps.retries.solids_mesh_with_screws) {
        for [a, b] in &walls {
            let most = (edges[*a].len() - 1).max(edges[*b].len() - 1).max(wide[*a]).max(wide[*b]);
            (wide[*a], wide[*b]) = (most, most);
        }
    }
    for (k, n) in wide.iter().enumerate() {
        if *n == 0 || (edges[k].len() - 1 == *n && !matches!(body.edges[k], Edge::Spline { .. })) {
            continue;
        }
        let (a, b) = body.edge_ends(EdgeId(k as u32), false);
        let mut ids = vec![a.0];
        for i in 1..*n {
            let u = i as f64 / *n as f64;
            m.points.push(match &body.edges[k] {
                Edge::Spline { curve, .. } => curve.point(u),
                Edge::Arc { center, axis, .. } => {
                    let q = turned([body.pos(a)[0] - center[0], body.pos(a)[1] - center[1]], body.arc_sweep(EdgeId(k as u32)) * u * axis[2]);
                    [center[0] + q[0], center[1] + q[1], center[2]]
                }
                _ => std::array::from_fn(|j| body.pos(a)[j] + u * (body.pos(b)[j] - body.pos(a)[j])),
            });
            ids.push(m.points.len() as u32 - 1);
        }
        ids.push(b.0);
        edges[k] = ids;
    }
    let scale = body.vertices.iter().flatten().fold(1.0f64, |m, x| m.max(x.abs()));
    for (i, f) in body.faces.iter().enumerate() {
        match &f.surface {
            Surface::Screw { .. } => {
                if !body.mesh_screw_part(f, &edges, &mut m.points, &mut m.triangles) {
                    body.mesh_screw(f, &edges, &mut m.points, &mut m.triangles)
                }
            }
            Surface::Spline(s) => body.mesh_face_spline(f, s, of(f), scale, &edges, &mut m.points, &mut m.triangles, crate::mesh_any::Fill::Fine, &|_| {})?,
            Surface::Sphere { .. } | Surface::Torus { .. } => body.mesh_face_curved(f, of(f), scale, &edges, &mut m.points, &mut m.triangles, crate::mesh_any::Fill::Fine)?,
            _ => body.mesh_face_any(f, of(f), scale, &edges, &mut m.points, &mut m.triangles, crate::mesh_any::Fill::Fine)?,
        }
        m.face_of.resize(m.triangles.len(), i as u32);
    }
    m.edges = edges;
    if m.is_closed() { Ok(m) } else { Err(Refusal::Unsupported) }
}

// ---------------------------------------------------------------- two wheels in each other

impl Toothed {
    // half the angle of a gap at the radius rho, between root and tip
    fn angle_at(&self, rho: f64) -> f64 {
        let sign = if self.teeth.inner { -1.0 } else { 1.0 };
        let i = self.table.partition_point(|t| (t[0] - rho) * sign < 0.0).clamp(1, self.table.len() - 1);
        let (l, h) = (self.table[i - 1], self.table[i]);
        let k = if h[0] == l[0] { 1.0 } else { (rho - l[0]) / (h[0] - l[0]) };
        l[1] + k * (h[1] - l[1])
    }

    /// how far a point (in the coordinates of the wheel) is from the skin: > 0 in the free, < 0 in the material
    pub fn away(&self, p: P2) -> f64 {
        let (hp, rho) = (PI / self.teeth.count as f64, len2(p));
        // seen from the nearest gap, on its upper side
        let a = angle_of(p).rem_euclid(2.0 * hp) - hp;
        let q = [rho * a.abs().cos(), rho * a.abs().sin()];
        let sign = if self.teeth.inner { -1.0 } else { 1.0 };
        let free = if (rho - self.tip) * sign >= 0.0 {
            true
        } else if (rho - self.root) * sign <= 0.0 {
            false
        } else {
            a.abs() < self.angle_at(rho)
        };
        let end = self.half[self.half.len() - 1].to;
        let tip = Seg { from: end, to: [self.tip * hp.cos(), self.tip * hp.sin()], arc: Some(([0.0; 2], true)) };
        let d = self.half.iter().chain([&tip]).map(|s| distance(&s.prim(), q)).fold(f64::MAX, f64::min);
        if free { d } else { -d }
    }

    // points of the outline of all teeth
    fn points(&self) -> Vec<P2> {
        let hp = PI / self.teeth.count as f64;
        let end = self.half[self.half.len() - 1].to;
        let tip = Seg { from: end, to: [self.tip * hp.cos(), self.tip * hp.sin()], arc: Some(([0.0; 2], true)) };
        let one: Vec<P2> = self.half.iter().chain([&tip]).flat_map(|s| (0..int!(samples.along.solids_fitted)).map(move |i| along(s, i as f64 / 6.0))).collect();
        (0..self.teeth.count).flat_map(|k| one.iter().flat_map(move |p| [turned(*p, hp * (2 * k + 1) as f64), turned([p[0], -p[1]], hp * (2 * k + 1) as f64)])).collect()
    }
}

/// what two wheels do that turn together through one tooth pitch
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Running {
    /// the smallest distance between their outlines at any position; below 0: that deep they run into each other
    pub gap: f64,
    /// the largest of the smallest distances
    pub widest: f64,
    /// the way of the pitch point (as a part of the pitch) at the smallest one
    pub at: f64,
}

/// `a` stands at the origin, `b` (a wheel, or a ring round `a`) with its axis at [`x`, 0]; `turn` are their angles at the start (radians). They
/// roll through one tooth pitch in `steps` positions
pub fn running(a: &Toothed, b: &Toothed, x: f64, turn: P2, steps: usize) -> Running {
    let hand = if a.teeth.inner != b.teeth.inner { 1.0 } else { -1.0 };
    let (pa, pb) = (a.points(), b.points());
    let far = a.teeth.module.max(b.teeth.module);
    let near = |g: &Toothed, rho: f64| if g.teeth.inner { rho > g.tip - far } else { rho < g.tip + far };
    let mut out = Running { gap: f64::MAX, widest: 0.0, at: 0.0 };
    for i in 0..steps.max(1) {
        let k = i as f64 / steps.max(1) as f64;
        let (ta, tb) = (turn[0] + k * TAU / a.teeth.count as f64, turn[1] + hand * k * TAU / b.teeth.count as f64);
        let mut least = f64::MAX;
        for p in &pb {
            let q = turned(*p, tb);
            let q = [q[0] + x, q[1]];
            if near(a, len2(q)) {
                least = least.min(a.away(turned(q, -ta)));
            }
        }
        for p in &pa {
            let q = turned(*p, ta);
            let q = [q[0] - x, q[1]];
            if near(b, len2(q)) {
                least = least.min(b.away(turned(q, -tb)));
            }
        }
        if least < out.gap {
            (out.gap, out.at) = (least, k);
        }
        out.widest = out.widest.max(least);
    }
    out
}

/// The distance of the axes at which two involute wheels run without play when their tools were shifted (mm): from
/// `inv(aw) = inv(a) + 2 tan(a) (x1 +- x2) / (m (z1 +- z2))`, inv(a) = tan a - a; - for a ring `b`. Without shifts, and for cycloids: the sum
/// (or difference) of the pitch radii. None: there is no such distance
pub fn axes_apart(a: &Teeth, b: &Teeth) -> Option<f64> {
    let sign = if b.inner { -1.0 } else { 1.0 };
    let n = b.count as f64 + sign * a.count as f64;
    let plain = 0.5 * a.module * n;
    let Flank::Involute { angle } = a.flank else { return (plain > 0.0).then_some(plain) };
    let w = angle.to_radians();
    let inv = |x: f64| x.tan() - x;
    let want = inv(w) + 2.0 * w.tan() * (b.shift + sign * a.shift) / (a.module * n);
    if plain <= 0.0 || want < 0.0 {
        return None;
    }
    if a.shift == 0.0 && b.shift == 0.0 {
        return Some(plain);
    }
    let aw = root_of(&|x| inv(x) - want, 0.0, FRAC_PI_2 - num!(param.range_end.sheet_app));
    Some(plain * w.cos() / aw.cos())
}
