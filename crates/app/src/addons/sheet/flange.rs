// flanges of a sheet: every side of the plate may be bent up on its own, by its own angle
// and to its own height, with an upper rim bent back level (a Z shape). This file works out
// the flat pieces for the kernel (kernel::folded): where neighbouring walls meet at a
// corner their ends are cut obliquely so that they stand `gap` apart after bending.
//
// A sheet is cut flat and square to its surface, so two walls with different angles cannot
// touch over their whole thickness: `gap` is the smallest distance in the joint (between
// the inner edges at a box corner), from there the joint opens like a wedge.

use cadaster_kernel as kernel;

type V3 = [f64; 3];

/// what the person asks for one side of the plate
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ask {
    /// the side: from point `side` of the outline to the next
    pub side: usize,
    /// degrees the sheet is raised by, 0 < angle < 180 (90: a square wall)
    pub angle: f64,
    /// true: `size` is the height over the lower face of the plate (to the upper face of
    /// the rim, or without a rim to the highest point of the wall); false: the length of
    /// the flat wall after the bend
    pub by_height: bool,
    pub size: f64,
    /// the flat length of the upper rim, bent back level with the plate; 0: no rim
    pub rim: f64,
    /// true: the rim is bent on INWARD, over the plate (a C shape, the same way as the wall:
    /// a lid); false: back level outward (a Z shape)
    pub rim_in: bool,
    /// the wall is shorter than its side by these lengths at its left and right end (seen
    /// from outside, looking at the wall); 0: as long as the neighbours allow. An end that
    /// is set back is cut square.
    pub ends: [f64; 2],
    /// the rim is shorter than the top of the wall by these lengths at its left and right end
    pub inset: [f64; 2],
    /// beside a short rim the wall goes on straight up to the height of the rim, parted
    /// from the bend by a slit of this width; 0: the wall ends where the bend starts
    pub slit: f64,
    /// when this bend is made: a whole number from 1, bends with one number are bent together.
    /// Without a word it is the order the flanges were made in (doc.rs, flange_words). It says
    /// nothing about the shape: `plan` does not read it
    pub priority: u32,
}

/// the largest priority of a bend
pub const MAX_PRIORITY: u32 = 999;

/// the number a new flange gets when none is said: after all the plate has
pub fn next_priority(asks: &[Ask]) -> u32 {
    (asks.iter().map(|a| a.priority).max().unwrap_or(0) + 1).min(MAX_PRIORITY)
}

/// the order of bending in words: "1: side 3; 2: sides 0, 2"
pub fn order_words(asks: &[Ask]) -> String {
    let mut by: std::collections::BTreeMap<u32, Vec<String>> = Default::default();
    for a in asks {
        by.entry(a.priority).or_default().push(a.side.to_string());
    }
    by.iter().map(|(n, s)| format!("{n}: {} {}", if s.len() == 1 { "side" } else { "sides" }, s.join(", "))).collect::<Vec<_>>().join("; ")
}

fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn mul(a: V3, k: f64) -> V3 {
    [a[0] * k, a[1] * k, a[2] * k]
}
fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn unit(a: V3) -> V3 {
    let l = dot(a, a).sqrt();
    if l < num!(guard.direction.sheet_app) { a } else { mul(a, 1.0 / l) }
}

// one wall in space: s runs along the side from its first point, w up the wall from the end
// of the bend; `up` is the point of the upper face at s = 0, w = 0
struct Wall {
    ask: Ask,
    len: f64,
    p: V3,
    e: V3,
    o: V3,
    ew: V3,
    n: V3,
    up: V3,
    w1: f64,
    /// the rim: the point of its upper face at s = 0, w = 0 (its w runs along o, its normal is z)
    rim_up: V3,
    /// where the bend may run along the side
    from: f64,
    to: f64,
    /// the cut lines of the two ends, s = a + b w: low end (keep s above), high end (keep s below)
    low: Option<(f64, f64)>,
    high: Option<(f64, f64)>,
    /// the wall is flat above this w also beside its neighbours
    clear: [f64; 2],
    rim_low: Option<(f64, f64)>,
    rim_high: Option<(f64, f64)>,
    /// the second bend and the rim must stay between these s: beside them stands the wall
    /// of a neighbour
    rim_cap: [f64; 2],
}

// the distance of two convex polygons in the plane; 0 when they meet
fn apart(a: &[[f64; 2]], b: &[[f64; 2]]) -> f64 {
    let split = |p: &[[f64; 2]], q: &[[f64; 2]]| {
        (0..p.len()).any(|i| {
            let (u, v) = (p[i], p[(i + 1) % p.len()]);
            let n = [v[1] - u[1], u[0] - v[0]];
            let side = |x: &[f64; 2]| (x[0] - u[0]) * n[0] + (x[1] - u[1]) * n[1];
            let own = p.iter().map(side).fold(0.0f64, |m, x| if x.abs() > m.abs() { x } else { m });
            q.iter().all(|x| side(x) * own < 0.0 || own == 0.0 && side(x) != 0.0)
        })
    };
    if !split(a, b) && !split(b, a) {
        return 0.0;
    }
    let seg = |x: [f64; 2], u: [f64; 2], v: [f64; 2]| {
        let d = [v[0] - u[0], v[1] - u[1]];
        let l = d[0] * d[0] + d[1] * d[1];
        let t = if l < num!(guard.division.mesh) { 0.0 } else { (((x[0] - u[0]) * d[0] + (x[1] - u[1]) * d[1]) / l).clamp(0.0, 1.0) };
        (u[0] + d[0] * t - x[0]).hypot(u[1] + d[1] * t - x[1])
    };
    let mut best = f64::MAX;
    for (p, q) in [(a, b), (b, a)] {
        for x in p {
            for i in 0..q.len() {
                best = best.min(seg(*x, q[i], q[(i + 1) % q.len()]));
            }
        }
    }
    best
}

/// the flanges for the kernel. `base`: the plate (a closed polygon), `t` the thickness, `r`
/// the inside radius of every bend, `gap` the distance neighbours keep.
pub fn plan(base: &[[f64; 2]], t: f64, r: f64, gap: f64, asks: &[Ask]) -> Result<Vec<kernel::Flange>, String> {
    let n = base.len();
    if n < 3 {
        return Err(String::from("the plate needs a closed outline"));
    }
    let area: f64 = (0..n).map(|i| base[i][0] * base[(i + 1) % n][1] - base[(i + 1) % n][0] * base[i][1]).sum();
    let ccw = area > 0.0;
    let z = [0.0, 0.0, 1.0];
    let mut walls: Vec<Wall> = vec![];
    for (k, a) in asks.iter().enumerate() {
        if a.side >= n {
            return Err(format!("the outline has the sides 0 to {}, not {}", n - 1, a.side));
        }
        if asks[..k].iter().any(|b| b.side == a.side) {
            return Err(format!("side {} has a flange already", a.side));
        }
        if !(a.angle > 0.0 && a.angle < 180.0) {
            return Err(String::from("the angle of a flange lies between 0 and 180 degrees (90: a square wall)"));
        }
        if a.rim < 0.0 || !a.rim.is_finite() || !a.size.is_finite() || a.ends.iter().chain(&a.inset).chain([&a.slit]).any(|x| !x.is_finite() || *x < 0.0) {
            return Err(String::from("the sizes of a flange must be numbers above 0"));
        }
        let (p, q) = (base[a.side], base[(a.side + 1) % n]);
        let len = (q[0] - p[0]).hypot(q[1] - p[1]);
        let e = [(q[0] - p[0]) / len, (q[1] - p[1]) / len, 0.0];
        let o = if ccw { [e[1], -e[0], 0.0] } else { [-e[1], e[0], 0.0] };
        let (sin, cos) = a.angle.to_radians().sin_cos();
        let (ew, nw) = (add(mul(o, cos), mul(z, sin)), add(mul(o, -sin), mul(z, cos)));
        let p3 = [p[0], p[1], 0.0];
        let up = add(add(p3, mul(z, t + r)), mul(add(mul(o, sin), mul(z, -cos)), r));
        // the length of the wall from the height asked for
        let w1 = match (a.by_height, a.rim > 0.0) {
            (false, _) => a.size,
            // an inward rim: the highest point of the outside of its bend lies at the height
            (true, true) if a.rim_in => (a.size - up[2] - r * cos - (r + t) * if 2.0 * a.angle >= 180.0 { 1.0 } else { -(2.0 * a.angle).to_radians().cos() }) / sin,
            // with a rim: the upper face of the rim lies at the height
            (true, true) => (a.size - t - (2.0 * r + t) * (1.0 - cos)) / sin,
            // without: the highest point of the end of the wall
            (true, false) => (a.size - up[2] - (-t * cos).max(0.0)) / sin,
        };
        if !(w1 > num!(length.smallest_size.round)) {
            return Err(format!("side {}: the height is too small for the bend{}", a.side, if a.rim > 0.0 { "s" } else { "" }));
        }
        let top = add(up, mul(ew, w1));
        let rim_up = add(sub(top, mul(nw, t + r)), mul(z, t + r));
        walls.push(Wall { ask: *a, len, p: p3, e, o, ew, n: nw, up, w1, rim_up, from: 0.0, to: len, low: None, high: None, clear: [0.0; 2], rim_low: None, rim_high: None, rim_cap: [f64::MIN, f64::MAX] });
    }
    // every corner where two flanged sides meet: A ends there (its high end), B begins
    for ia in 0..walls.len() {
        let next = (walls[ia].ask.side + 1) % n;
        let Some(ib) = walls.iter().position(|w| w.ask.side == next) else { continue };
        if ib == ia {
            continue;
        }
        let (a, b) = (&walls[ia], &walls[ib]);
        let v = cross(a.n, b.n);
        if dot(v, v).sqrt() < num!(length.zero_edge.solids) {
            continue;
        }
        let v = unit(v);
        // a point of the line where the two upper faces meet
        let (da, db) = (dot(a.n, a.up), dot(b.n, b.up));
        let det = dot(a.n, cross(b.n, v));
        let x0 = mul(add(add(mul(cross(b.n, v), da), mul(cross(v, a.n), db)), mul(cross(a.n, b.n), 0.0)), 1.0 / det);
        // the ways into each wall, square to that line
        let mut pa = unit(cross(a.n, v));
        if dot(pa, a.e) > 0.0 {
            pa = mul(pa, -1.0);
        }
        let mut pb = unit(cross(b.n, v));
        if dot(pb, b.e) < 0.0 {
            pb = mul(pb, -1.0);
        }
        // seen along the line each wall is a strip that ends square; how far must the
        // ends stand back from the line so that the strips are `gap` apart
        let (b1, b2) = (pa, cross(v, pa));
        let flat = |x: V3| [dot(x, b1), dot(x, b2)];
        let strip = |back: f64, into: V3, normal: V3| {
            let far = 1000.0 + back;
            [mul(into, back), sub(mul(into, back), mul(normal, t)), sub(mul(into, far), mul(normal, t)), mul(into, far)].map(flat)
        };
        let far_apart = |back: f64| apart(&strip(back, pa, a.n), &strip(back, pb, b.n));
        let (mut lo, mut hi) = (0.0, 10.0 * (gap + t) + 1.0);
        if far_apart(lo) >= gap {
            hi = lo;
        }
        for _ in 0..int!(steps.bisection.sheet_app_plan) {
            let mid = 0.5 * (lo + hi);
            if far_apart(mid) < gap { lo = mid } else { hi = mid }
        }
        let back = hi;
        let line = |w: &Wall| {
            let (s0, w0) = (dot(sub(x0, w.p), w.e), dot(sub(x0, w.up), w.ew));
            let slope = dot(v, w.e) / dot(v, w.ew);
            (s0 - w0 * slope, slope)
        };
        let (la, lb) = (line(a), line(b));
        let high = (la.0 - back * (1.0 + la.1 * la.1).sqrt(), la.1);
        let low = (lb.0 + back * (1.0 + lb.1 * lb.1).sqrt(), lb.1);
        // below this height one of the two is still in its bend
        let level = a.up[2].max(b.up[2]) + t;
        let clear = |w: &Wall| ((level - w.up[2]) / w.ew[2].max(num!(guard.division.mesh_bend))).max(0.0);
        let (ca, cb) = (clear(a), clear(b));
        // the rims: both level with the plate; where they overlap in height they are
        // mitred along the line through the corners of their inner and outer edges
        let mut rims = None;
        if a.ask.rim > 0.0 && b.ask.rim > 0.0 && !a.ask.rim_in && !b.ask.rim_in && (a.rim_up[2] - b.rim_up[2]).abs() < t + gap {
            let meet = |pa: V3, pb: V3| {
                // pa + x a.e = pb + y b.e in the plan
                let d = a.e[0] * (-b.e[1]) - a.e[1] * (-b.e[0]);
                let (rx, ry) = (pb[0] - pa[0], pb[1] - pa[1]);
                let x = (rx * (-b.e[1]) - ry * (-b.e[0])) / d;
                add(pa, mul(a.e, x))
            };
            let m0 = meet(a.rim_up, b.rim_up);
            let m1 = meet(add(a.rim_up, mul(a.o, a.ask.rim)), add(b.rim_up, mul(b.o, b.ask.rim)));
            let mitre = |w: &Wall, keep: f64| {
                let at = |m: V3| (dot(sub(m, w.p), w.e), dot(sub(m, w.rim_up), w.o));
                let ((s0, w0), (s1, w1)) = (at(m0), at(m1));
                let slope = (s1 - s0) / (w1 - w0);
                (s0 - w0 * slope + keep * 0.5 * gap * (1.0 + slope * slope).sqrt(), slope)
            };
            rims = Some((mitre(a, -1.0), mitre(b, 1.0)));
        }
        // the second bend and the rim of one beside the WALL of the other: every point of
        // them keeps `gap` from the wall (from its face on their side), as far up as that
        // wall stands
        let cap = |w: &Wall, other: &Wall, into: V3| -> Option<f64> {
            if w.ask.rim <= 0.0 {
                return None;
            }
            let side = if dot(other.n, into) >= 0.0 { 1.0 } else { -1.0 };
            let need = if side > 0.0 { gap } else { gap + t };
            let top = add(w.up, mul(w.ew, w.w1));
            let centre = sub(top, mul(w.n, t + r));
            let other_top = other.up[2] + other.w1 * other.ew[2] + (-t * other.n[2]).max(0.0) + t;
            let mut pts = vec![];
            let a = w.ask.angle.to_radians();
            if w.ask.rim_in {
                // the inward bend turns about a centre on the upper side of the wall
                let centre = add(top, mul(w.n, r));
                let radial = |phi: f64| add(mul(w.n, -phi.cos()), mul(w.ew, phi.sin()));
                for i in 0..=int!(samples.along.sheet_app_plan) {
                    pts.push(add(centre, mul(radial(a * i as f64 / int!(samples.along.sheet_app_plan, usize) as f64), r)));
                    pts.push(add(centre, mul(radial(a * i as f64 / int!(samples.along.sheet_app_plan, usize) as f64), r + t)));
                }
                let d = add(mul(w.ew, a.cos()), mul(w.n, a.sin()));
                for (along, off) in [(0.0, r), (w.ask.rim, r), (0.0, r + t), (w.ask.rim, r + t)] {
                    pts.push(add(add(centre, mul(radial(a), off)), mul(d, along)));
                }
            }
            for i in (0..=int!(samples.along.sheet_app_plan)).filter(|_| !w.ask.rim_in) {
                let phi = a * (1.0 - i as f64 / int!(samples.along.sheet_app_plan, usize) as f64);
                let dir = add(mul(w.o, -phi.sin()), mul(z, phi.cos()));
                pts.push(add(centre, mul(dir, r)));
                pts.push(add(centre, mul(dir, r + t)));
            }
            for (along, down) in [(0.0, 0.0), (w.ask.rim, 0.0), (0.0, t), (w.ask.rim, t)].into_iter().filter(|_| !w.ask.rim_in) {
                pts.push(sub(add(w.rim_up, mul(w.o, along)), mul(z, down)));
            }
            let c = side * dot(other.n, w.e);
            if c.abs() < num!(angle.parallel.model) {
                return None;
            }
            let mut best: Option<f64> = None;
            for q in pts.iter().filter(|q| q[2] <= other_top) {
                // side n.(q + s e - up) >= need
                let s = (need - side * dot(other.n, sub(*q, other.up))) / c;
                best = Some(match (best, c < 0.0) {
                    (None, _) => s,
                    (Some(b), true) => b.min(s),
                    (Some(b), false) => b.max(s),
                });
            }
            best
        };
        let cap_a = cap(a, b, pa).filter(|_| dot(b.n, a.e) * if dot(b.n, pa) >= 0.0 { 1.0 } else { -1.0 } < 0.0);
        let cap_b = cap(b, a, pb).filter(|_| dot(a.n, b.e) * if dot(a.n, pb) >= 0.0 { 1.0 } else { -1.0 } > 0.0);
        let (a, b) = (ia, ib);
        if let Some(s) = cap_a {
            walls[a].rim_cap[1] = s;
        }
        if let Some(s) = cap_b {
            walls[b].rim_cap[0] = s;
        }
        (walls[a].high, walls[a].clear[1]) = (Some(high), ca);
        (walls[b].low, walls[b].clear[0]) = (Some(low), cb);
        if let Some((ra, rb)) = rims {
            walls[a].rim_high = Some(ra);
            walls[b].rim_low = Some(rb);
        }
    }
    let mut out = vec![];
    for w in &walls {
        // the bend stays `gap` away from a corner that has a neighbour, and inside the cuts
        // left and right are seen from outside: on a plate drawn counter-clockwise the side
        // runs from left to right, on a clockwise one from right to left
        let (e_lo, e_hi) = if ccw { (w.ask.ends[0], w.ask.ends[1]) } else { (w.ask.ends[1], w.ask.ends[0]) };
        let (i_lo, i_hi) = if ccw { (w.ask.inset[0], w.ask.inset[1]) } else { (w.ask.inset[1], w.ask.inset[0]) };
        let (mut from, mut to) = (w.from, w.to);
        if let Some((s, _)) = w.low {
            from = from.max(gap).max(s);
        }
        if let Some((s, _)) = w.high {
            to = to.min(w.len - gap).min(s);
        }
        // an end that is set back is cut square there, away from the neighbour
        let (low_cut, high_cut) = (w.low.filter(|_| e_lo <= 0.0), w.high.filter(|_| e_hi <= 0.0));
        from = from.max(e_lo);
        to = to.min(w.len - e_hi);
        if to - from < num!(length.smallest_size.sheet_app) {
            return Err(format!("side {}: nothing is left of the flange between its neighbours", w.ask.side));
        }
        // one end of a flat piece: from the end of its joint up to the far edge, along the
        // cut line; where the line starts beyond the joint a short slanted cut leads to it
        let end = |joint: f64, cut: Option<(f64, f64)>, clear: f64, far: f64, high: bool| -> Vec<[f64; 2]> {
            let Some((s, k)) = cut else { return vec![[joint, far]] };
            let reach = if high { s - joint } else { joint - s };
            let turn = clear.max(reach).min(far);
            let mut pts = vec![];
            if turn > num!(param.range_end.sheet_app) && turn < far - num!(param.range_end.sheet_app) {
                pts.push([s + k * turn, turn]);
            }
            pts.push([s + k * far, far]);
            pts
        };
        let hi = end(to, high_cut, w.clear[1], w.w1, true);
        let lo = end(from, low_cut, w.clear[0], w.w1, false);
        let (top_hi, top_lo) = (hi[hi.len() - 1][0], lo[lo.len() - 1][0]);
        if top_hi - top_lo < num!(length.smallest_size.sheet_app) {
            return Err(format!("side {}: the wall runs out between its neighbours before it reaches its height", w.ask.side));
        }
        // the top side of the wall runs from the high end back to the low end
        let (mut top_from, mut top_to) = (hi.clone(), lo.clone());
        let mut flanges = vec![];
        if w.ask.rim > 0.0 {
            let (mut r_hi, mut r_lo) = (top_hi.min(w.rim_cap[1]), top_lo.max(w.rim_cap[0]));
            if let Some((s, _)) = w.rim_high {
                r_hi = r_hi.min(s);
            }
            if let Some((s, _)) = w.rim_low {
                r_lo = r_lo.max(s);
            }
            // a rim shorter than the top of the wall: set back from its ends, cut square there
            let (rim_low, rim_high) = (w.rim_low.filter(|_| i_lo <= 0.0), w.rim_high.filter(|_| i_hi <= 0.0));
            r_lo = r_lo.max(top_lo + i_lo);
            r_hi = r_hi.min(top_hi - i_hi);
            if r_hi - r_lo < num!(length.smallest_size.sheet_app) {
                return Err(format!("side {}: nothing is left of the rim between its ends", w.ask.side));
            }
            // beside a short rim the wall goes on straight, as high as the rim lies, with a
            // slit between it and the bend. `more` is the length the wall needs for that:
            // the bend lifts the upper face of the rim by (r + t/2)(1 - cos a) + t/2 over
            // the middle of the end of the wall, a straight piece of length x by
            // x sin a + t/2 |cos a|
            let a = w.ask.angle.to_radians();
            let more = ((r + t / 2.0) * (1.0 - a.cos()) + t / 2.0 * (1.0 - a.cos().abs())) / a.sin();
            let slit = w.ask.slit;
            let tab = |end: &mut Vec<[f64; 2]>, joint: f64, inset: f64, rim_end: f64, high: bool| {
                let room = if high { end[end.len() - 1][0] - rim_end } else { rim_end - end[end.len() - 1][0] };
                if !(slit > 0.0 && inset > 0.0 && more > num!(length.smallest_size.round) && room > slit + num!(length.smallest_size.sheet_app)) {
                    return;
                }
                // the end of the wall goes on in its line where that line draws back from the
                // neighbour, and straight up where it would run on outwards: up there the
                // neighbour may have a bend to its own rim, which lies nearer than its wall
                let last = end[end.len() - 1];
                let before = if end.len() >= 2 { end[end.len() - 2] } else { [joint, 0.0] };
                let k = if (last[1] - before[1]).abs() > num!(relative.degenerate.chamfer) { (last[0] - before[0]) / (last[1] - before[1]) } else { 0.0 };
                let k = if high { k.min(0.0) } else { k.max(0.0) };
                let n = end.len();
                end[n - 1] = [last[0] + k * more, w.w1 + more];
                let at = if high { rim_end + slit } else { rim_end - slit };
                end.push([at, w.w1 + more]);
                end.push([at, w.w1]);
            };
            tab(&mut top_from, to, i_hi, r_hi, true);
            tab(&mut top_to, from, i_lo, r_lo, false);
            let e_hi = end(r_hi, rim_high, 0.0, w.ask.rim, true);
            let e_lo = end(r_lo, rim_low, 0.0, w.ask.rim, false);
            let mut rim = vec![[r_hi, 0.0], [r_lo, 0.0]];
            rim.extend(e_lo.iter().copied());
            rim.extend(e_hi.iter().rev().copied());
            // into the s of the top side: counted from its first point
            let first = top_from[top_from.len() - 1][0];
            let rim: Vec<[f64; 2]> = rim.iter().map(|q| [first - q[0], q[1]]).collect();
            flanges.push(kernel::Flange { side: 1 + top_from.len(), from: first - r_hi, to: first - r_lo, angle: if w.ask.rim_in { w.ask.angle } else { -w.ask.angle }, radius: r, outline: rim, flanges: vec![] });
        }
        let mut outline = vec![[from, 0.0], [to, 0.0]];
        outline.extend(top_from.iter().copied());
        outline.extend(top_to.iter().rev().copied());
        out.push(kernel::Flange { side: w.ask.side, from, to, angle: w.ask.angle, radius: r, outline, flanges });
    }
    Ok(out)
}
