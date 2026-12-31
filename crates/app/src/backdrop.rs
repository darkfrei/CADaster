// the BACKGROUND of the 3D view: one color, or a gradient of two or three colors.
//   view.background         "theme" (the color of the theme), "#1c2028", "#101418 #2a3340" (top to
//                           bottom) or "#101418 #2a3340 #0c0e12" (top, middle, bottom)
//   view.background_middle  percent from the top where the middle color sits (three colors), 50
//   view.background_angle   degrees: 0 top to bottom, 90 left to right
// The gradient is mixed in LINEAR LIGHT (not in the numbers of the screen: a mix of dark and light
// would be too dark in the middle) and DITHERED with an ordered 8x8 pattern, so that a slow
// gradient shows no bands on a large window. One function (`fill`) makes the picture for the
// processor painter and for the video card (which shows the same pixels as a texture), so both
// show exactly the same picture.
use crate::tint::{from_linear, hex, parse_hex, to_linear};

#[derive(Clone, Debug, PartialEq)]
pub struct Backdrop {
    /// 1 to 3 colors, 0xrrggbb
    pub colors: Vec<u32>,
    /// where the middle color of three sits, 0..1 from the start
    pub middle: f64,
    /// degrees: 0 from the top down, 90 from the left to the right
    pub angle: f64,
    /// the pixel rows the colors run between (above the first and below the second they stay); None: the whole picture
    pub rows: Option<[f64; 2]>,
}

impl crate::app::App {
    /// the ground of the window as it is painted now: the gradient of the theme runs from the lower edge of the ribbon to the
    /// line of hints (the 3D view), a background that was set by hand over the whole window as before
    pub(crate) fn ground(&self) -> Backdrop {
        let mut back = self.set.backdrop();
        if back.rows.is_some() {
            let top = self.bar_h();
            back.rows = Some([top, (self.size.1 as f64 - gn!(window.hints)).max(top + 1.0)]);
        }
        back
    }
}

/// the colors of a text of the setting: "theme" gives None (the color of the theme), else 1 to 3
/// colors; a plain refusal when the text is wrong
pub fn parse(text: &str) -> Result<Option<Vec<u32>>, String> {
    let t = text.trim();
    if t.is_empty() || t.eq_ignore_ascii_case("theme") {
        return Ok(None);
    }
    let words: Vec<&str> = t.split_whitespace().collect();
    if words.len() > 3 {
        return Err(format!("view.background: one, two or three colors, not {}", words.len()));
    }
    let mut out = vec![];
    for w in words {
        match parse_hex(w) {
            Some(c) => out.push(c),
            None => return Err(format!("view.background: \"{w}\" is not a color like #1c2028")),
        }
    }
    Ok(Some(out))
}

/// the text of the setting for some colors
pub fn text_of(colors: &[u32]) -> String {
    colors.iter().map(|c| hex(*c)).collect::<Vec<_>>().join(" ")
}

fn bayer(x: usize, y: usize) -> f32 {
    let mut v = 0u32;
    for level in 0..3 {
        let (bx, by) = ((x >> (2 - level)) & 1, (y >> (2 - level)) & 1);
        let q = match (bx, by) {
            (0, 0) => 0,
            (1, 0) => 2,
            (0, 1) => 3,
            _ => 1,
        };
        v += q << (2 * level);
    }
    (v as f32 + 0.5) / 64.0
}

impl Backdrop {
    pub fn flat(color: u32) -> Backdrop {
        Backdrop { colors: vec![color], middle: 0.5, angle: 0.0, rows: None }
    }

    /// one color: no gradient, the window is cleared with it
    pub fn single(&self) -> Option<u32> {
        match self.colors.as_slice() {
            [c] => Some(*c),
            [a, b] if a == b => Some(*a),
            [a, b, c] if a == b && b == c => Some(*a),
            [] => Some(0),
            _ => None,
        }
    }

    /// the color of the start of the gradient (what the window is cleared with)
    pub fn first(&self) -> u32 {
        self.colors.first().copied().unwrap_or(0)
    }

    /// the color at a place of the gradient, t 0..1, as 0..1 numbers of the screen (not rounded)
    pub fn at(&self, t: f64) -> [f32; 3] {
        let lin = |c: u32| [16, 8, 0].map(|s| to_linear(((c >> s) & 255) as f64 / 255.0));
        let t = t.clamp(0.0, 1.0);
        let (a, b, k) = match self.colors.as_slice() {
            [] => ([0.0; 3], [0.0; 3], 0.0),
            [c] => (lin(*c), lin(*c), 0.0),
            [a, b] => (lin(*a), lin(*b), t),
            [a, b, c, ..] => {
                let m = self.middle.clamp(0.01, 0.99);
                if t < m {
                    (lin(*a), lin(*b), t / m)
                } else {
                    (lin(*b), lin(*c), (t - m) / (1.0 - m))
                }
            }
        };
        [0, 1, 2].map(|i| from_linear(a[i] + (b[i] - a[i]) * k) as f32)
    }

    /// the place of a pixel along the gradient, 0 at the start corner and 1 at the far one
    pub fn place(&self, x: f64, y: f64, w: f64, h: f64) -> f64 {
        // the ground of the view: top to bottom between its two rows
        if let Some([from, to]) = self.rows {
            return ((y - from) / (to - from).max(1.0)).clamp(0.0, 1.0);
        }
        let (s, c) = self.angle.to_radians().sin_cos();
        let (dx, dy) = (s, c);
        let len = dx.abs() * w + dy.abs() * h;
        if len < 1e-9 {
            return 0.0;
        }
        (((x - w / 2.0) * dx + (y - h / 2.0) * dy) / len + 0.5).clamp(0.0, 1.0)
    }

    /// the color of one place of a w x h picture, rounded (no dither): for small previews
    pub fn plain(&self, x: f64, y: f64, w: f64, h: f64) -> u32 {
        if let Some(c) = self.single() {
            return c;
        }
        let v = self.at(self.place(x, y, w, h)).map(|v| (v * 255.0 + 0.5).floor() as u32);
        v[0] << 16 | v[1] << 8 | v[2]
    }

    /// the whole picture: 0x00rrggbb per pixel, row by row
    pub fn fill(&self, w: usize, h: usize, px: &mut [u32]) {
        if let Some(c) = self.single() {
            px.fill(c);
            return;
        }
        // the colors along the gradient are worked out once, finely; a pixel takes the nearest
        // one (the step is far below what the dither can show)
        let n = ((w + h) * 2).max(16);
        let table: Vec<[f32; 3]> = (0..=n).map(|i| self.at(i as f64 / n as f64).map(|v| v * 255.0)).collect();
        for y in 0..h {
            for x in 0..w {
                let t = self.place(x as f64 + 0.5, y as f64 + 0.5, w as f64, h as f64);
                let c = table[(t * n as f64).round() as usize];
                let d = bayer(x, y);
                let f = |v: f32| ((v + d).floor().clamp(0.0, 255.0)) as u32;
                px[y * w + x] = f(c[0]) << 16 | f(c[1]) << 8 | f(c[2]);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_three_forms_parse() {
        assert_eq!(parse("#1c2028").unwrap(), Some(vec![0x1c2028]));
        assert_eq!(parse("#101418 #2a3340").unwrap(), Some(vec![0x101418, 0x2a3340]));
        assert_eq!(parse("#101418 #2a3340 #0c0e12").unwrap(), Some(vec![0x101418, 0x2a3340, 0x0c0e12]));
        assert_eq!(parse("  101418   2A3340 ").unwrap(), Some(vec![0x101418, 0x2a3340]));
        assert_eq!(parse("theme").unwrap(), None);
        assert!(parse("#101418 #2a3340 #0c0e12 #ffffff").is_err());
        assert!(parse("#12345").is_err());
        assert!(parse("red blue").is_err());
        assert!(parse("#101418 nonsense").unwrap_err().contains("not a color"));
    }

    #[test]
    fn the_gradient_runs_from_the_first_to_the_last_color_and_is_mixed_in_linear_light() {
        let b = Backdrop { colors: vec![0x000000, 0xffffff], middle: 0.5, angle: 0.0, rows: None };
        assert_eq!(b.at(0.0), [0.0; 3]);
        assert_eq!(b.at(1.0), [1.0; 3]);
        // half way in linear light is brighter than the half of the numbers
        assert!(b.at(0.5)[0] > 0.7 && b.at(0.5)[0] < 0.77, "{}", b.at(0.5)[0]);
        let t = Backdrop { colors: vec![0xff0000, 0x00ff00, 0x0000ff], middle: 0.25, angle: 0.0, rows: None };
        assert_eq!(t.at(0.25), [0.0, 1.0, 0.0]);
        // angle 90: left to right
        let mut px = vec![0u32; 40 * 20];
        Backdrop { colors: vec![0x000000, 0xffffff], middle: 0.5, angle: 90.0, rows: None }.fill(40, 20, &mut px);
        assert!((px[0] & 255) < 0x30 && (px[39] & 255) > 0xe0 && (px[0] & 255).abs_diff(px[19 * 40] & 255) <= 1 && (px[10 * 40 + 20] >> 8 & 255) > 150);
        // angle 0: top to bottom
        Backdrop { colors: vec![0x000000, 0xffffff], middle: 0.5, angle: 0.0, rows: None }.fill(40, 20, &mut px);
        assert!((px[0] & 255) < 0x30 && (px[19 * 40] & 255) > 0xe0 && (px[0] & 255).abs_diff(px[39] & 255) <= 1);
    }

    #[test]
    fn a_slow_gradient_is_dithered_so_that_it_has_no_wide_bands() {
        // 0x10 to 0x14 over 1000 pixels: without dither there are 5 flat bands of 200 pixels
        let b = Backdrop { colors: vec![0x101010, 0x141414], middle: 0.5, angle: 90.0, rows: None };
        let (w, h) = (1000, 16);
        let mut px = vec![0u32; w * h];
        b.fill(w, h, &mut px);
        // a column of 16 rows is a mix of two values; the mean of the columns follows the ramp in
        // many small steps (without dither there would be 5 flat steps)
        let mean = |x: usize| (0..h).map(|y| (px[y * w + x] & 255) as f64).sum::<f64>() / h as f64;
        let mut distinct: Vec<i64> = (0..w).map(|x| (mean(x) * 16.0).round() as i64).collect();
        distinct.dedup();
        assert!(distinct.len() > 25, "{} steps", distinct.len());
        assert!(mean(900) > mean(100));
    }

    #[test]
    fn one_color_is_a_plain_fill() {
        let mut px = vec![0u32; 12];
        Backdrop::flat(0x1c2028).fill(4, 3, &mut px);
        assert!(px.iter().all(|p| *p == 0x1c2028));
        assert_eq!(Backdrop { colors: vec![0x111111, 0x111111], middle: 0.5, angle: 0.0, rows: None }.single(), Some(0x111111));
    }
}

#[cfg(test)]
#[path = "ground_tests.rs"]
mod ground_tests;
