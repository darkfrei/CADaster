// the dash-dot pattern of auxiliary lines: pure arithmetic, lengths in screen pixels

/// the pattern of the setting `sketch.aux_pattern`: dash, gap, dash, gap ... An odd count, a
/// number that is not above 0 or a sum below 3 pixels gives the default of that pattern
pub fn pattern(text: &str, default: &[f64]) -> Vec<f64> {
    let words: Vec<&str> = text.split_whitespace().collect();
    let v: Vec<f64> = words.iter().filter_map(|t| t.replace(',', ".").parse::<f64>().ok()).filter(|x| x.is_finite() && *x > 0.0).collect();
    match v.len() == words.len() && v.len() >= 2 && v.len() % 2 == 0 && v.iter().sum::<f64>() >= 3.0 {
        true => v,
        false => default.to_vec(),
    }
}

/// the drawn pieces (from, to) of a stretch of a line, as distances along it. `start`: where in
/// the pattern the line begins (0 = at the start of a dash); only the part from `lo` to `hi`
/// along the line is given (the part on the screen)
pub fn spans(pat: &[f64], start: f64, lo: f64, hi: f64) -> Vec<(f64, f64)> {
    let period: f64 = pat.iter().sum();
    let mut out = vec![];
    if !(period > 0.0) || !(hi > lo) {
        return out;
    }
    let mut at = (start + lo).rem_euclid(period);
    let mut i = 0;
    while at >= pat[i] {
        at -= pat[i];
        i += 1;
    }
    let (mut pos, mut left) = (lo, pat[i] - at);
    while pos < hi {
        let step = left.min(hi - pos);
        if i % 2 == 0 {
            out.push((pos, pos + step));
        }
        pos += step;
        left -= step;
        if left <= 1e-9 {
            i = (i + 1) % pat.len();
            left = pat[i];
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_pattern_is_read_and_a_bad_one_gives_the_default() {
        assert_eq!(pattern("6 2 1 2", &[6.0, 4.0]), [6.0, 2.0, 1.0, 2.0]);
        for bad in ["", "5", "1 2 3", "a b", "0 4", "1 1", "-3 4"] {
            assert_eq!(pattern(bad, &[6.0, 4.0]), [6.0, 4.0], "{bad}");
        }
    }

    #[test]
    fn long_dash_gap_dot_gap_in_pixels() {
        let p = [12.0, 4.0, 2.0, 4.0];
        let s = spans(&p, 0.0, 0.0, 100.0);
        assert_eq!(s.len(), 9);
        assert_eq!(s[0], (0.0, 12.0));
        assert_eq!(s[1], (16.0, 18.0));
        assert_eq!(s[2], (22.0, 34.0));
        assert_eq!(s[8], (88.0, 100.0));
    }

    #[test]
    fn the_rhythm_runs_on_over_a_corner() {
        let p = [12.0, 4.0, 2.0, 4.0];
        // a second piece that starts 30 pixels into the pattern: 30 = 22 + 8: 4 pixels of the
        // dash are left, then the gap of 4, then the dot
        let s = spans(&p, 30.0, 0.0, 10.0);
        assert_eq!(s, [(0.0, 4.0), (8.0, 10.0)]);
    }

    #[test]
    fn the_same_count_at_every_zoom() {
        // the lengths are pixels, not mm: ten periods of 22 pixels are ten dashes and ten dots,
        // whatever the line measures in mm
        let p = pattern("12 4 2 4", &[6.0, 4.0]);
        assert_eq!(spans(&p, 0.0, 0.0, 220.0).len(), 20);
        // a stretch cut out of the middle (the part on the screen) keeps the phase
        assert_eq!(spans(&p, 0.0, 22.0, 44.0), [(22.0, 34.0), (38.0, 40.0)]);
    }
}
