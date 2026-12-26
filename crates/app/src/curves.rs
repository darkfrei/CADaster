// curves of a sketch: a spline through points, arcs of an ellipse, a parabola, any conic. Pure mathematics: every curve comes out as
// spans (kernel::Span, polynomial or rational pieces of degree 2 or 3) that hold it exactly. The words of the commands: curve_words.rs;
// how a sketch keeps them: doc_curves.rs.
use cadaster_kernel::Span;

type P2 = [f64; 2];

fn sub(a: P2, b: P2) -> P2 {
    [a[0] - b[0], a[1] - b[1]]
}
fn len(a: P2) -> f64 {
    a[0].hypot(a[1])
}
fn num(v: f64) -> String {
    crate::doc::short(v)
}

/// how the parameter of a spline runs from point to point
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Spacing {
    /// as long as the straight way between two points (the common rule)
    Chord,
    /// as the root of that way: calmer where long and short ways follow each other in sharp turns
    Centripetal,
}

/// more points are not taken for one spline
#[allow(dead_code)] const MOST: usize = cadaster_kernel::numbers::DEFAULT.limit.most.model_most as usize;

/// the spline through the points: cubic from point to point, direction and curvature run on in every one of them. `ends`: the direction
/// (degrees, counter-clockwise from the X axis, the way the curve runs) in the first and the last point; None: free, the curve ends
/// without curvature. `closed`: it goes on from the last point to the first in the same way. One span between two points
pub(crate) fn spline(p: &[P2], closed: bool, ends: [Option<f64>; 2], spacing: Spacing) -> Result<Vec<Span>, String> {
    let n = p.len();
    if closed && n < 3 {
        return Err(String::from("a closed spline needs at least 3 points"));
    }
    if n < 2 || (n == 2 && ends == [None, None]) {
        return Err(String::from("a spline needs at least 3 points, or 2 and a direction at an end (start_angle, end_angle): else it is a line"));
    }
    if n > int!(limit.most.model_most, usize) {
        return Err(format!("a spline of {n} points is too much: {MOST} at most"));
    }
    if closed && ends != [None, None] {
        return Err(String::from("a closed spline has no ends: no start_angle and end_angle with closed"));
    }
    let count = if closed { n } else { n - 1 };
    let chord: Vec<P2> = (0..count).map(|i| sub(p[(i + 1) % n], p[i])).collect();
    if let Some(i) = chord.iter().position(|c| len(*c) <= num!(length.same_point.model_find)) {
        return Err(format!("two points of the spline that follow each other lie on one spot: {} {}", num(p[i][0]), num(p[i][1])));
    }
    let h: Vec<f64> = chord.iter().map(|c| if spacing == Spacing::Chord { len(*c) } else { len(*c).sqrt() }).collect();
    // the derivative in every point: a row of the system for each, 3 numbers and two right sides
    let mut a = vec![vec![0.0; n]; n];
    let mut r = vec![[0.0; 2]; n];
    for i in 0..n {
        let (before, after) = if closed { ((i + count - 1) % count, i) } else { (i.wrapping_sub(1), i) };
        let slope = |k: usize, c: usize| chord[k][c] / h[k];
        if !closed && (i == 0 || i == n - 1) {
            let (k, other) = if i == 0 { (0, 1) } else { (count - 1, n - 2) };
            match ends[usize::from(i > 0)] {
                Some(deg) => {
                    // (as fast as the way to the next point is on the average)
                    let v = len(chord[k]) / h[k];
                    a[i][i] = 1.0;
                    let (s, c) = turned(deg);
                    r[i] = [v * c, v * s];
                }
                None => {
                    (a[i][i], a[i][other]) = (2.0, 1.0);
                    r[i] = [3.0 * slope(k, 0), 3.0 * slope(k, 1)];
                }
            }
            continue;
        }
        let (h0, h1) = (h[before], h[after]);
        a[i][(i + n - 1) % n] += h1;
        a[i][i] += 2.0 * (h0 + h1);
        a[i][(i + 1) % n] += h0;
        r[i] = [0, 1].map(|c| 3.0 * (h1 * slope(before, c) + h0 * slope(after, c)));
    }
    solve(&mut a, &mut r);
    let spans: Vec<Span> = (0..count)
        .map(|i| {
            let (q, s) = (p[i], p[(i + 1) % n]);
            let (d, e) = (r[i], r[(i + 1) % n]);
            let k = h[i] / 3.0;
            Span::cubic([q, [q[0] + k * d[0], q[1] + k * d[1]], [s[0] - k * e[0], s[1] - k * e[1]], s])
        })
        .collect();
    if let Some(i) = spans.iter().position(|s| s.looped()) {
        let (a, b) = (p[i], p[(i + 1) % n]);
        return Err(format!("the spline makes a loop between {} {} and {} {}: more points there, or another direction at its end", num(a[0]), num(a[1]), num(b[0]), num(b[1])));
    }
    Ok(spans)
}

/// sine and cosine of an angle in degrees; quarter turns exactly
pub(crate) fn turned(deg: f64) -> (f64, f64) {
    match deg.rem_euclid(360.0) {
        0.0 => (0.0, 1.0),
        90.0 => (1.0, 0.0),
        180.0 => (0.0, -1.0),
        270.0 => (-1.0, 0.0),
        d => d.to_radians().sin_cos(),
    }
}

// elimination; the diagonal is the largest number of its row, so no exchange of rows is needed. Zeros are passed over: three numbers a row
// stay three (and the corner of a closed one)
fn solve(a: &mut [Vec<f64>], r: &mut [P2]) {
    let n = r.len();
    for i in 0..n {
        let (top, rest) = a.split_at_mut(i + 1);
        let row = &top[i];
        for (k, below) in rest.iter_mut().enumerate() {
            if below[i] == 0.0 {
                continue;
            }
            let f = below[i] / row[i];
            for j in i..n {
                if row[j] != 0.0 {
                    below[j] -= f * row[j];
                }
            }
            for c in 0..2 {
                r[i + 1 + k][c] -= f * r[i][c];
            }
        }
    }
    for i in (0..n).rev() {
        for c in 0..2 {
            let s: f64 = (i + 1..n).filter(|j| a[i][*j] != 0.0).map(|j| a[i][j] * r[j][c]).sum();
            r[i][c] = (r[i][c] - s) / a[i][i];
        }
    }
}

/// an ellipse: its centre, its two radii (the first along `angle` degrees from the X axis)
#[derive(Clone, Copy, Debug)]
pub(crate) struct Ellipse {
    pub at: P2,
    pub radii: P2,
    pub angle: f64,
}

impl Ellipse {
    pub fn check(&self) -> Result<(), String> {
        let [a, b] = self.radii;
        if !(a > num!(length.smallest_size.round) && b > num!(length.smallest_size.round)) {
            return Err(String::from("both radii of an ellipse must be above 0"));
        }
        if (a - b).abs() <= num!(length.same_geometry.solids) * a {
            return Err(format!("an ellipse with two radii of {} mm is a circle: draw that (circle at .. radius .., arc .. around ..)", num(a)));
        }
        Ok(())
    }

    fn axes(&self) -> [P2; 2] {
        let (s, c) = turned(self.angle);
        [[self.radii[0] * c, self.radii[0] * s], [-self.radii[1] * s, self.radii[1] * c]]
    }

    /// the parameter of the point in which the ray from the centre through q meets it, and that point
    pub fn toward(&self, q: P2) -> (f64, P2) {
        let [x, y] = self.axes();
        let d = sub(q, self.at);
        let on = |v: P2| (d[0] * v[0] + d[1] * v[1]) / (v[0] * v[0] + v[1] * v[1]);
        let t = on(y).atan2(on(x));
        (t, self.point(t))
    }

    fn point(&self, t: f64) -> P2 {
        let ([x, y], (s, c)) = (self.axes(), t.sin_cos());
        [0, 1].map(|i| self.at[i] + x[i] * c + y[i] * s)
    }

    /// the arc from the parameter t0 to t1 (above t0: counter-clockwise)
    pub fn arc(&self, t0: f64, t1: f64) -> Vec<Span> {
        let [x, y] = self.axes();
        Span::ellipse(self.at, x, y, t0, t1)
    }

    /// the whole of it, from the end of its first radius round to there
    pub fn whole(&self) -> Vec<Span> {
        let mut v = self.arc(0.0, std::f64::consts::TAU);
        let first = v[0].p[0];
        v[3].p[2] = first;
        v
    }
}

/// a parabola: its lowest point (the vertex) and its focus; the axis runs from the one to the other
#[derive(Clone, Copy, Debug)]
pub(crate) struct Parabola {
    pub vertex: P2,
    pub focus: P2,
}

impl Parabola {
    /// the arc between two distances from the axis, measured to the right of the way from the vertex to the focus (to the left: below 0)
    pub fn arc(&self, from: f64, to: f64) -> Result<Span, String> {
        let d = sub(self.focus, self.vertex);
        let f = len(d);
        if !(f > num!(length.smallest_size.solids)) {
            return Err(String::from("the focus of a parabola lies beside its vertex, not on it"));
        }
        if (from - to).abs() <= num!(length.same_point.model_find) {
            return Err(String::from("this piece of the parabola has no length"));
        }
        let (z, x) = ([d[0] / f, d[1] / f], [d[1] / f, -d[0] / f]);
        let lay = |w: f64, h: f64| [0, 1].map(|i| self.vertex[i] + w * x[i] + h * z[i]);
        // the tangents at both ends meet over the middle, at the height w0 w1 / 4 f
        Ok(Span::conic(lay(from, from * from / (4.0 * f)), lay((from + to) / 2.0, from * to / (4.0 * f)), lay(to, to * to / (4.0 * f)), 1.0))
    }

    /// how far from the axis it is at this height over the vertex
    pub fn reach(&self, height: f64) -> f64 {
        (4.0 * len(sub(self.focus, self.vertex)) * height).sqrt()
    }

    /// the one parabola through three points whose axis runs in this direction (degrees), from the first point to the third
    pub fn through(p: [P2; 3], angle: f64) -> Result<Span, String> {
        let (s, c) = turned(angle);
        // across the axis and along it
        let q = p.map(|p| [p[0] * s - p[1] * c, p[0] * c + p[1] * s]);
        let [d1, d2, d3] = [q[1][0] - q[0][0], q[2][0] - q[1][0], q[2][0] - q[0][0]];
        if !(d1 * d2 > 0.0) {
            return Err(String::from("the three points of a parabola must follow each other across its axis (the direction angle): the second between the other two"));
        }
        let k = ((q[2][1] - q[1][1]) / d2 - (q[1][1] - q[0][1]) / d1) / d3;
        if k.abs() * d3 * d3 <= num!(length.lies_on.sheet_app) * len(sub(p[2], p[0])) {
            return Err(String::from("the three points lie on one line: no parabola goes through them"));
        }
        // the tangent in the first point, up to the middle
        let slope = (q[1][1] - q[0][1]) / d1 - k * d1;
        let m = [(q[0][0] + q[2][0]) / 2.0, q[0][1] + slope * d3 / 2.0];
        Ok(Span::conic(p[0], [m[0] * s + m[1] * c, -m[0] * c + m[1] * s], p[2], 1.0))
    }
}

/// the arc of a conic between two points whose tangents there meet in `apex`; `rho`: how far it goes from the chord towards that point,
/// above 0 and below 1 (below 0.5 an ellipse, 0.5 a parabola, above a hyperbola)
pub(crate) fn conic(a: P2, b: P2, apex: P2, rho: f64) -> Result<Span, String> {
    if !(rho > num!(length.smallest_size.sheet_app) && rho < num!(angle.limit.model_conic)) {
        return Err(format!("rho says how far the curve goes from the chord towards the apex: above 0 and below 1 (0.5 a parabola), not {}", num(rho)));
    }
    let (d, e) = (sub(b, a), sub(apex, a));
    if len(d) <= num!(length.zero_edge.boolean) {
        return Err(String::from("the two ends of a conic arc must not lie on one spot"));
    }
    if (d[0] * e[1] - d[1] * e[0]).abs() <= num!(angle.parallel.model) * len(d) * len(d).max(len(e)) {
        return Err(String::from("the apex (where the tangents of both ends meet) lies on the line through the ends: the curve would be straight"));
    }
    Ok(Span::conic(a, apex, b, rho / (1.0 - rho)))
}

/// what a span is a piece of, for the person
pub(crate) fn kind(s: &Span) -> &'static str {
    if s.degree == 3 {
        return "spline";
    }
    let w = s.w[1] / (s.w[0] * s.w[2]).sqrt();
    if (w - 1.0).abs() <= num!(relative.result_check.model_kind) {
        "parabola"
    } else if w < 1.0 {
        "ellipse"
    } else {
        "hyperbola"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn near(a: P2, b: P2, eps: f64) -> bool {
        len(sub(a, b)) <= eps
    }

    #[test]
    fn a_spline_goes_through_its_points_and_runs_on() {
        let p = [[0.0, 0.0], [10.0, 6.0], [13.0, 20.0], [40.0, 22.0], [45.0, 0.0]];
        for spacing in [Spacing::Chord, Spacing::Centripetal] {
            for (closed, ends) in [(false, [None, None]), (true, [None, None]), (false, [Some(90.0), None]), (false, [Some(30.0), Some(-90.0)])] {
                let s = spline(&p, closed, ends, spacing).unwrap();
                assert_eq!(s.len(), if closed { 5 } else { 4 });
                for (i, s) in s.iter().enumerate() {
                    assert!(s.start() == p[i] && s.end() == p[(i + 1) % 5]);
                }
                let joints = if closed { 5 } else { 3 };
                for i in 0..joints {
                    let (a, b) = (&s[i], &s[(i + 1) % s.len()]);
                    let (d, e) = (a.way(true), b.way(false));
                    assert!((d[0] * e[1] - d[1] * e[0]).abs() < 1e-10 * len(d) * len(e) && d[0] * e[0] + d[1] * e[1] > 0.0);
                    assert!((a.curvature(1.0) - b.curvature(0.0)).abs() < 1e-10, "{closed} {ends:?}");
                }
                if !closed {
                    for (k, a) in ends.iter().enumerate() {
                        let end = if k == 0 { &s[0] } else { &s[3] };
                        match a {
                            Some(a) => {
                                let (sn, cs) = turned(*a);
                                let d = end.way(k == 1);
                                assert!((d[0] * sn - d[1] * cs).abs() < 1e-12 * len(d) && d[0] * cs + d[1] * sn > 0.0);
                            }
                            None => assert!(end.curvature(k as f64).abs() < 1e-12),
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn a_spline_through_points_of_a_line_is_that_line() {
        let s = spline(&[[0.0, 0.0], [3.0, 1.0], [12.0, 4.0]], false, [None, None], Spacing::Chord).unwrap();
        assert!(s.iter().all(|s| s.straight(1e-12)));
        // a cubic given by its points and end directions with even spacing comes back
        assert!(spline(&[[0.0, 0.0], [1.0, 1.0]], false, [None, None], Spacing::Chord).is_err());
        assert!(spline(&[[0.0, 0.0], [0.0, 0.0], [5.0, 1.0]], false, [None, None], Spacing::Chord).is_err());
        assert!(spline(&[[0.0, 0.0], [10.0, 0.0]], false, [Some(60.0), Some(-60.0)], Spacing::Chord).is_ok());
    }

    #[test]
    fn conics_have_their_points() {
        let e = Ellipse { at: [3.0, 4.0], radii: [10.0, 5.0], angle: 30.0 };
        let a: f64 = e.whole().iter().map(|s| s.area([0.0; 2])).sum();
        assert!((a - std::f64::consts::PI * 50.0).abs() < 1e-11);
        let (t, q) = e.toward([30.0, 4.0]);
        assert!((q[1] - 4.0).abs() < 1e-12 && near(e.arc(t, t + 1.0)[0].start(), q, 1e-12));
        // the parabola y = x^2 / 12, over both ways of giving it
        let p = Parabola { vertex: [0.0, 0.0], focus: [0.0, 3.0] };
        assert_eq!(p.reach(12.0), 12.0);
        let s = p.arc(-3.0, 12.0).unwrap();
        let t = Parabola::through([[-3.0, 0.75], [6.0, 3.0], [12.0, 12.0]], 90.0).unwrap();
        for s in [s, t] {
            assert!(near(s.start(), [-3.0, 0.75], 1e-13) && near(s.end(), [12.0, 12.0], 1e-13));
            for k in 0..=10 {
                let q = s.at(k as f64 / 10.0);
                assert!((q[1] - q[0] * q[0] / 12.0).abs() < 1e-13, "{q:?}");
            }
        }
        // rho a half is a parabola; the middle of the arc lies rho of the way to the apex
        let c = conic([0.0, 0.0], [10.0, 0.0], [5.0, 8.0], 0.3).unwrap();
        assert!(near(c.at(0.5), [5.0, 2.4], 1e-13) && kind(&c) == "ellipse");
        assert_eq!(kind(&conic([0.0, 0.0], [10.0, 0.0], [5.0, 8.0], 0.5).unwrap()), "parabola");
        assert_eq!(kind(&conic([0.0, 0.0], [10.0, 0.0], [5.0, 8.0], 0.7).unwrap()), "hyperbola");
    }
}
