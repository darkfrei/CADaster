//! A SOLID LINE COVERS THE DASHED ONES: where a helper, an auxiliary or a centre line lies on a drawn line, its dashes are left
//! out there (all in screen pixels), so that no dash shows through the drawn line or beside it.

type P = [f64; 2];

/// the pieces of the dash from `a` to `b` that no drawn segment lies on, as shares of the way (0 = at a, 1 = at b). A segment
/// lies on the dash when both ends of the dash are within `near` of its endless line
pub(crate) fn uncovered(a: P, b: P, drawn: &[(P, P)], near: f64) -> Vec<(f64, f64)> {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let long = dx * dx + dy * dy;
    let mut left = vec![(0.0, 1.0)];
    if !(long > 0.0) {
        return left;
    }
    for (p, q) in drawn {
        let (ex, ey) = (q[0] - p[0], q[1] - p[1]);
        let l = ex.hypot(ey);
        let off = |s: P| ((s[0] - p[0]) * ey - (s[1] - p[1]) * ex).abs() / l.max(f64::MIN_POSITIVE);
        if !(l > 0.0) || off(a) > near || off(b) > near {
            continue;
        }
        let t = |s: &P| ((s[0] - a[0]) * dx + (s[1] - a[1]) * dy) / long;
        let (from, to) = (t(p).min(t(q)), t(p).max(t(q)));
        left = left.into_iter().flat_map(|(u, v)| [(u, v.min(from)), (u.max(to), v)]).filter(|(u, v)| v - u > 0.0).collect();
    }
    left
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_dash_under_a_drawn_line_is_left_out() {
        let drawn = [([10.0, 0.0], [20.0, 0.0]), ([40.0, 0.5], [30.0, 0.5])];
        assert_eq!(uncovered([12.0, 0.0], [18.0, 0.0], &drawn, 1.5), []);
        assert_eq!(uncovered([5.0, 0.0], [25.0, 0.0], &drawn, 1.5), [(0.0, 0.25), (0.75, 1.0)]);
        assert_eq!(uncovered([25.0, 0.0], [45.0, 0.0], &drawn, 1.5), [(0.0, 0.25), (0.75, 1.0)]);
        // one that only crosses it, or runs beside it, stays whole
        assert_eq!(uncovered([15.0, -5.0], [15.0, 5.0], &drawn, 1.5), [(0.0, 1.0)]);
        assert_eq!(uncovered([12.0, 4.0], [18.0, 4.0], &drawn, 1.5), [(0.0, 1.0)]);
    }
}
