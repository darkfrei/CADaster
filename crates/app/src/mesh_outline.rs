// THE OUTLINE OF A MESH AS SKETCH ELEMENTS: the straight pieces in which a plane cuts a net of triangles (kernel net.rs) become as few lines,
// arcs, circles and curves as stay within a tolerance of them. Pure mathematics in the plane; the command is mesh.section (underlay.rs).
//
//   points      points that lie on the straight way between their neighbours go first (the plane cuts the diagonals of flat squares too).
//               What is left of a round wall are points ON the circle it was made from, not beside it: a hole of 6 mm comes back as 6 mm
//   lines       a line from point to point that passes the points between within the tolerance
//   arcs        from the same point the line and the arc that reach farthest; the arc is taken where it goes on well past the line
//   spline      between two sharp corners one curve through as few of the points as keep all others within the tolerance
//
// Every element begins and ends in a point of the section, so a closed line stays closed.
use crate::curves::{spline, Spacing};
use cadaster_kernel::Span;

type P2 = [f64; 2];

#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Fit {
    Lines,
    Arcs,
    Spline,
}

#[derive(Clone, Debug)]
pub(crate) enum Side {
    Line(P2),
    /// to a point with a bulge (the tangent of a quarter of the turn, left above 0)
    Arc(P2, f64),
    Curve(Span),
}

#[derive(Clone, Debug)]
pub(crate) enum Drawn {
    Circle(P2, f64),
    Path { start: P2, sides: Vec<Side>, closed: bool },
}

/// a chord of an arc turns by this much at most (degrees), and is at most so many times as long as the middle one of the arc
const STEP_DEG: f64 = 50.0;
const UNEVEN: f64 = 3.0;
/// the arc is taken when it passes so many points more than the line
const PAST: usize = 2;
/// a corner of a run of curves: the way turns by more (degrees)
const CORNER_DEG: f64 = 35.0;

fn sub(a: P2, b: P2) -> P2 {
    [a[0] - b[0], a[1] - b[1]]
}
fn len(a: P2) -> f64 {
    a[0].hypot(a[1])
}
fn cross(a: P2, b: P2) -> f64 {
    a[0] * b[1] - a[1] * b[0]
}
fn dot(a: P2, b: P2) -> f64 {
    a[0] * b[0] + a[1] * b[1]
}
fn turn(a: P2, b: P2, c: P2) -> f64 {
    let (u, v) = (sub(b, a), sub(c, b));
    cross(u, v).atan2(dot(u, v))
}

/// how far p lies off the straight piece a b
fn off(p: P2, a: P2, b: P2) -> f64 {
    let (d, v) = (sub(b, a), sub(p, a));
    let l = dot(d, d);
    let t = if l > 0.0 { (dot(v, d) / l).clamp(0.0, 1.0) } else { 0.0 };
    len([v[0] - d[0] * t, v[1] - d[1] * t])
}

/// without the points that lie on the way between their neighbours (`near`: as exactly as the numbers of the file tell)
pub(crate) fn bare(p: &[P2], closed: bool, near: f64) -> Vec<P2> {
    let mut out: Vec<P2> = vec![];
    for q in p {
        if out.last().is_none_or(|l| len(sub(*q, *l)) > near) {
            out.push(*q);
        }
    }
    while closed && out.len() > 1 && len(sub(out[0], out[out.len() - 1])) <= near {
        out.pop();
    }
    // (a point goes only when all that went before it lie on the new way too: a finely cut round line does not creep away)
    let n = out.len();
    if n < 3 {
        return out;
    }
    let on = |from: usize, to: usize| (from + 1..to).all(|k| off(out[k % n], out[from % n], out[to % n]) <= near);
    // begin in a point that stays
    let start = if closed { (0..n).find(|&i| off(out[i], out[(i + n - 1) % n], out[(i + 1) % n]) > near).unwrap_or(0) } else { 0 };
    let end = if closed { start + n } else { n - 1 };
    let (mut kept, mut i) = (vec![out[start]], start);
    while i < end {
        let mut j = i + 1;
        while j < end && on(i, j + 1) {
            j += 1;
        }
        if j < end || !closed {
            kept.push(out[j % n]);
        }
        i = j;
    }
    kept
}

// the bulge of the arc from a to b through p
fn bulge_through(a: P2, b: P2, p: P2) -> f64 {
    // the angle a p b is 180 degrees less half the turn
    let (u, v) = (sub(p, a), sub(b, p));
    (cross(u, v).atan2(dot(u, v)) / 2.0).tan()
}

/// centre and radius of the arc from a to b with this bulge
pub(crate) fn circle_of(a: P2, b: P2, bulge: f64) -> (P2, f64) {
    let (d, m) = (sub(b, a), [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0]);
    let k = (1.0 - bulge * bulge) / (4.0 * bulge);
    let c = [m[0] - d[1] * k, m[1] + d[0] * k];
    (c, len(sub(a, c)))
}

// the arc that passes the points from..=to within the tolerance, when there is one
fn arc(p: &[P2], tol: f64) -> Option<f64> {
    let (a, b) = (p[0], p[p.len() - 1]);
    if p.len() < 4 || len(sub(a, b)) <= tol {
        return None;
    }
    let mut all: Vec<f64> = p[1..p.len() - 1].iter().map(|q| bulge_through(a, b, *q)).collect();
    all.sort_by(f64::total_cmp);
    let bulge = all[all.len() / 2];
    if !bulge.is_finite() || bulge.abs() < num!(relative.degenerate.spline) || bulge.abs() > 20.0 {
        return None;
    }
    let (c, r) = circle_of(a, b, bulge);
    let mut chords: Vec<f64> = p.windows(2).map(|w| len(sub(w[1], w[0]))).collect();
    // every step goes on in the same sense, and no step is a long straight side
    let steady = p.windows(2).all(|w| {
        let s = cross(sub(w[0], c), sub(w[1], c)).atan2(dot(sub(w[0], c), sub(w[1], c)));
        s * bulge.signum() > 0.0 && s.abs() <= STEP_DEG.to_radians()
    });
    if !steady || p.iter().any(|q| (len(sub(*q, c)) - r).abs() > tol) {
        return None;
    }
    let most = chords.iter().fold(0.0, |m: f64, v| m.max(*v));
    chords.sort_by(f64::total_cmp);
    (most <= UNEVEN * chords[chords.len() / 2]).then_some(bulge)
}

fn line(p: &[P2], tol: f64) -> bool {
    p[1..p.len() - 1].iter().all(|q| off(*q, p[0], p[p.len() - 1]) <= tol)
}

// the farthest `to` for which `good(to)` holds: in growing steps, then halved
fn farthest(from: usize, least: usize, end: usize, good: &dyn Fn(usize) -> bool) -> usize {
    if from + least > end || !good(from + least) {
        return from;
    }
    let (mut ok, mut step) = (from + least, 1);
    loop {
        let next = (ok + step).min(end);
        if next == ok {
            return ok;
        }
        if good(next) {
            (ok, step) = (next, step * 2);
        } else if step == 1 {
            return ok;
        } else {
            step = 1;
        }
    }
}

/// parts of the tolerance that are tried
const TRIED: [f64; 4] = [1.0 / 64.0, 1.0 / 16.0, 0.25, 1.0];

// Line and arc from point to point: the places where one ends and the next begins. As few as possible, and of those the ones that lie nearest
// to the points: with the whole tolerance a line would run on a little way into the round corner behind it
fn greedy(p: &[P2], fit: Fit, tol: f64) -> Vec<(usize, Option<f64>)> {
    let mut best = greedy_within(p, fit, tol * TRIED[0]);
    for k in &TRIED[1..] {
        let next = greedy_within(p, fit, tol * k);
        if next.len() < best.len() {
            best = next;
        }
    }
    best
}

fn greedy_within(p: &[P2], fit: Fit, tol: f64) -> Vec<(usize, Option<f64>)> {
    let (mut out, mut i, end) = (vec![], 0, p.len() - 1);
    while i < end {
        let l = farthest(i, 1, end, &|j| line(&p[i..=j], tol));
        let mut a = if fit == Fit::Arcs { farthest(i, 3, end, &|j| arc(&p[i..=j], tol).is_some()) } else { i };
        // (a whole turn is two arcs: one of them has no direction)
        if a == end && len(sub(p[i], p[a])) <= tol {
            a = i + (end - i) / 2;
        }
        let b = (a > l + PAST || (a > l && l == i + 1)).then(|| arc(&p[i..=a], tol)).flatten();
        match b {
            Some(b) => {
                out.push((a, Some(b)));
                i = a;
            }
            None => {
                out.push((l, None));
                i = l;
            }
        }
    }
    out
}

// the circle nearest to the points (least squares of the squared distances)
fn round(p: &[P2]) -> Option<(P2, f64)> {
    let n = p.len() as f64;
    let m = p.iter().fold([0.0; 2], |s, q| [s[0] + q[0] / n, s[1] + q[1] / n]);
    let (mut a, mut b, mut c, mut d, mut e) = (0.0, 0.0, 0.0, 0.0, 0.0);
    for q in p {
        let [x, y] = sub(*q, m);
        let z = x * x + y * y;
        (a, b, c, d, e) = (a + x * x, b + x * y, c + y * y, d + x * z, e + y * z);
    }
    let det = 2.0 * (a * c - b * b);
    if !(det > 0.0) {
        return None;
    }
    let o = [(d * c - e * b) / det, (a * e - b * d) / det];
    let c = [m[0] + o[0], m[1] + o[1]];
    Some((c, p.iter().map(|q| len(sub(*q, c))).sum::<f64>() / n))
}

fn whole_circle(p: &[P2], tol: f64) -> Option<(P2, f64)> {
    if p.len() < 7 {
        return None;
    }
    let (c, r) = round(p)?;
    let n = p.len();
    let good = (0..n).all(|i| {
        let (u, v) = (sub(p[i], c), sub(p[(i + 1) % n], c));
        (len(u) - r).abs() <= tol && cross(u, v).atan2(dot(u, v)).abs() <= STEP_DEG.to_radians() && cross(u, v) * cross(sub(p[1], c), sub(p[2], c)) > 0.0
    });
    good.then_some((c, r))
}

// A run of points without a corner as one curve; `closed`: round and round. Between two neighbours it stays as near to the straight way as a
// round line with the turn that the points make there would: else the middle of that way becomes a point too
fn curve(p: &[P2], closed: bool, tol: f64) -> Option<Vec<Span>> {
    let mut p = p.to_vec();
    loop {
        let made = curve_through(&p, closed, tol)?;
        let n = p.len();
        let at = |i: usize| if closed { p[i % n] } else { p[i.min(n - 1)] };
        let bend = |i: usize| if !closed && (i == 0 || i >= n - 1) { 0.0 } else { turn(at(i + n - 1), at(i), at(i + 1)).abs() };
        let more: Vec<(usize, P2)> = (0..if closed { n } else { n - 1 }).filter_map(|i| {
            let (a, b) = (at(i), at(i + 1));
            let m = [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0];
            let most = tol + len(sub(b, a)) * bend(i).min(bend(i + 1)) / 8.0;
            let off = made.iter().map(|s| s.nearest(m).1).fold(f64::MAX, f64::min);
            (off > most).then_some((i + 1, m))
        }).collect();
        if more.is_empty() {
            return Some(made);
        }
        more.into_iter().rev().for_each(|(i, m)| p.insert(i, m));
    }
}

/// a straight side between curves: so many times longer than the shorter one of its neighbours
const SIDE: f64 = 6.0;

// one curve through as few of the points as keep all others within the tolerance
fn curve_through(p: &[P2], closed: bool, tol: f64) -> Option<Vec<Span>> {
    let n = p.len();
    let first = if closed { 8 } else { 3 }.min(n);
    let mut take: Vec<usize> = (0..first).map(|k| if closed { k * n / first } else { k * (n - 1) / (first - 1).max(1) }).collect();
    take.dedup();
    loop {
        let q: Vec<P2> = take.iter().map(|k| p[*k]).collect();
        let made = spline(&q, closed, [None; 2], Spacing::Centripetal).ok()?;
        // of every piece the worst point between its two ends becomes a point of the curve
        let mut more = vec![];
        for (k, s) in made.iter().enumerate() {
            let (a, b) = (take[k], take.get(k + 1).copied().unwrap_or(n));
            if let Some((at, d)) = (a + 1..b).map(|i| (i, s.nearest(p[i]).1)).max_by(|x, y| x.1.total_cmp(&y.1)) {
                if d > tol {
                    more.push(at);
                }
            }
        }
        if more.is_empty() {
            return Some(made);
        }
        take.extend(more);
        take.sort_unstable();
    }
}

// curves between the corners; a corner: the way turns sharply there, or a long straight side begins or ends
fn curved(p: &[P2], closed: bool, tol: f64) -> Option<Drawn> {
    let (mut p, n) = (p.to_vec(), p.len());
    let long = |p: &[P2], i: usize, j: usize| len(sub(p[j % n], p[i % n]));
    let sharp = |p: &[P2], i: usize| {
        let (a, b) = (long(p, i + n - 1, i), long(p, i, i + 1));
        turn(p[(i + n - 1) % n], p[i], p[(i + 1) % n]).abs() > CORNER_DEG.to_radians() || a.max(b) > (SIDE * a.min(b)).max(40.0 * tol)
    };
    let corners: Vec<usize> = (0..n).filter(|i| if closed { sharp(&p, *i) } else { *i == 0 || *i == n - 1 || sharp(&p, *i) }).collect();
    let Some(&first) = corners.first() else {
        let s = curve(&p, true, tol)?;
        return Some(Drawn::Path { start: s[0].start(), sides: s.into_iter().map(Side::Curve).collect(), closed: true });
    };
    if closed {
        p.rotate_left(first);
        p.push(p[0]);
    }
    let ends = corners[1..].iter().map(|i| i - first).chain(closed.then_some(n));
    let (mut sides, mut i) = (vec![], 0);
    for e in ends {
        let run = &p[i..=e];
        if line(run, tol) {
            sides.push(Side::Line(p[e]));
        } else {
            sides.extend(curve(run, false, tol)?.into_iter().map(Side::Curve));
        }
        i = e;
    }
    Some(Drawn::Path { start: p[0], sides, closed })
}

/// a cut line as sketch elements. `near`: how exactly the points are known; `tol`: how far an element may pass a point
pub(crate) fn fitted(p: &[P2], closed: bool, fit: Fit, tol: f64, near: f64) -> Option<Drawn> {
    let mut p = bare(p, closed, near);
    if p.len() < if closed { 3 } else { 2 } {
        return None;
    }
    if closed && fit != Fit::Lines {
        if let Some((c, r)) = whole_circle(&p, tol) {
            return Some(Drawn::Circle(c, r));
        }
    }
    let n = p.len();
    if let (Fit::Spline, Some(d)) = (fit, curved(&p, closed, tol)) {
        return Some(d);
    }
    // (what no curve could follow becomes lines and arcs)
    let fit = if fit == Fit::Spline { Fit::Arcs } else { fit };
    if closed {
        // where one element ends is not known before: once round from anywhere, and again from the end of the longest one
        p.push(p[0]);
        let made = greedy(&p, fit, tol);
        let long = |k: usize| { let from = if k == 0 { 0 } else { made[k - 1].0 }; p[from..=made[k].0].windows(2).map(|w| len(sub(w[1], w[0]))).sum::<f64>() };
        let first = (0..made.len()).max_by(|a, b| long(*a).total_cmp(&long(*b))).map_or(0, |k| made[k].0);
        p.pop();
        p.rotate_left(first % n);
        p.push(p[0]);
    }
    let sides: Vec<Side> = greedy(&p, fit, tol).into_iter().map(|(i, b)| b.map_or(Side::Line(p[i]), |b| Side::Arc(p[i], b))).collect();
    // (two lines there and back hold nothing)
    if closed && sides.len() < 3 && sides.iter().all(|s| matches!(s, Side::Line(_))) {
        return None;
    }
    Some(Drawn::Path { start: p[0], sides, closed })
}

impl Drawn {
    /// how far a point lies off the elements
    pub(crate) fn off(&self, q: P2) -> f64 {
        match self {
            Drawn::Circle(c, r) => (len(sub(q, *c)) - r).abs(),
            Drawn::Path { start, sides, .. } => {
                let (mut a, mut best) = (*start, f64::MAX);
                for s in sides {
                    let b = match s {
                        Side::Line(b) => {
                            best = best.min(off(q, a, *b));
                            *b
                        }
                        Side::Arc(b, k) => {
                            let (c, r) = circle_of(a, *b, *k);
                            let (u, v) = (sub(q, a), sub(*b, q));
                            // on the arc: seen from q its ends lie as they do from a point of it
                            let inside = cross(sub(a, c), sub(q, c)) * k >= 0.0 && cross(sub(q, c), sub(*b, c)) * k >= 0.0 || (k.abs() > 1.0 && cross(u, v) * k >= 0.0);
                            best = best.min(if inside { (len(sub(q, c)) - r).abs() } else { len(u).min(len(v)) });
                            *b
                        }
                        Side::Curve(c) => {
                            best = best.min(c.nearest(q).1);
                            c.end()
                        }
                    };
                    a = b;
                }
                best
            }
        }
    }

    pub(crate) fn sides(&self) -> usize {
        match self {
            Drawn::Circle(..) => 1,
            Drawn::Path { sides, .. } => sides.len(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ring(c: P2, r: f64, n: usize) -> Vec<P2> {
        (0..n).map(|k| (k as f64 / n as f64 * std::f64::consts::TAU).sin_cos()).map(|(s, x)| [c[0] + r * x, c[1] + r * s]).collect()
    }

    // points on the straight ways between: what the diagonals of the walls add
    fn cut_up(p: &[P2]) -> Vec<P2> {
        (0..p.len()).flat_map(|i| { let (a, b) = (p[i], p[(i + 1) % p.len()]); [a, [a[0] + 0.3 * (b[0] - a[0]), a[1] + 0.3 * (b[1] - a[1])]] }).collect()
    }

    #[test]
    fn a_hole_comes_back_with_its_own_size() {
        for n in [8, 12, 40, 200] {
            let Some(Drawn::Circle(c, r)) = fitted(&cut_up(&ring([4.0, -7.0], 3.0, n)), true, Fit::Arcs, 0.02, 1e-6) else { panic!("{n}") };
            assert!((r - 3.0).abs() < 1e-9 && (c[0] - 4.0).abs() < 1e-9 && (c[1] + 7.0).abs() < 1e-9, "{n}: {c:?} {r}");
        }
        // a hexagon is no circle
        assert!(matches!(fitted(&ring([0.0; 2], 5.0, 6), true, Fit::Arcs, 0.02, 1e-6), Some(Drawn::Path { sides, .. }) if sides.len() == 6));
    }

    // a rectangle 40 x 20 with corners of radius 5, in chords; begun in the middle of a corner
    fn rounded(n: usize) -> Vec<P2> {
        let mut p: Vec<P2> = vec![];
        for (k, c) in [[15.0, 5.0], [-15.0, 5.0], [-15.0, -5.0], [15.0, -5.0]].iter().enumerate() {
            p.extend((0..=n).map(|j| (k as f64 + j as f64 / n as f64) * std::f64::consts::FRAC_PI_2).map(|a| [c[0] + 5.0 * a.cos(), c[1] + 5.0 * a.sin()]));
        }
        p.rotate_left(n / 2);
        p
    }

    #[test]
    fn lines_and_arcs_are_found_again() {
        for n in [4, 8, 30] {
            let p = cut_up(&rounded(n));
            let d = fitted(&p, true, Fit::Arcs, 0.01, 1e-6).unwrap();
            let Drawn::Path { start, sides, closed: true } = &d else { panic!() };
            assert_eq!(sides.len(), 8, "{n}: {sides:?}");
            let (mut a, mut radii) = (*start, vec![]);
            for s in sides {
                match s {
                    Side::Line(b) => a = *b,
                    Side::Arc(b, k) => {
                        radii.push(circle_of(a, *b, *k).1);
                        a = *b;
                    }
                    _ => panic!(),
                }
            }
            assert!(a == *start && radii.len() == 4 && radii.iter().all(|r| (r - 5.0).abs() < 1e-6), "{radii:?}");
            let most = p.iter().map(|q| (d.off(*q), *q)).max_by(|a, b| a.0.total_cmp(&b.0)).unwrap();
            assert!(most.0 <= 5.0 * (1.0 - (std::f64::consts::FRAC_PI_4 / n as f64).cos()) + 1e-9, "{n}: {most:?} {d:?}");
            // lines only: as many as the tolerance asks for
            assert!(fitted(&p, true, Fit::Lines, 0.5, 1e-6).unwrap().sides() < 14);
        }
    }

    #[test]
    fn a_free_line_becomes_a_curve_between_its_corners() {
        // half an ellipse and its chord
        let mut p: Vec<P2> = (0..=90).map(|k| (f64::from(k) * 2.0).to_radians().sin_cos()).map(|(s, c)| [30.0 * c, 9.0 * s]).collect();
        p.extend([[-10.0, 0.0], [10.0, 0.0]]);
        let d = fitted(&p, true, Fit::Spline, 0.02, 1e-6).unwrap();
        let Drawn::Path { sides, closed: true, .. } = &d else { panic!() };
        let lines = sides.iter().filter(|s| matches!(s, Side::Line(_))).count();
        assert!(lines == 1 && sides.len() < 20, "{} sides, {lines} lines", sides.len());
        assert!(p.iter().all(|q| d.off(*q) <= 0.02 + 1e-9));
        // round all the way: one closed curve
        let e: Vec<P2> = (0..120).map(|k| (f64::from(k) * 3.0).to_radians().sin_cos()).map(|(s, c)| [30.0 * c, 9.0 * s]).collect();
        let d = fitted(&e, true, Fit::Spline, 0.02, 1e-6).unwrap();
        assert!(matches!(&d, Drawn::Path { sides, closed: true, .. } if sides.len() < 30 && sides.iter().all(|s| matches!(s, Side::Curve(_)))));
        assert!(e.iter().all(|q| d.off(*q) <= 0.02 + 1e-9));
    }
}
