//! LETTERS AS SHAPES: the outlines of the font of the window (shapes.bin, made by tools/letters/outlines.py from Inter, SIL Open
//! Font License: THIRD-PARTY.md), cut into triangles. For letters that are drawn large (the name in What is new, the words of a
//! show: letters.rs letters_scaled): there the small pictures of letters.rs would be blurred. The
//! triangles are smoothed by the painter (soft.rs; the samples of the video card).
use std::collections::HashMap;
use std::sync::OnceLock;

static BAKED: &[u8] = include_bytes!("shapes.bin");

pub(crate) type Triangle = [[f64; 2]; 3];

struct Glyph {
    wide: f64,
    triangles: Vec<Triangle>,
}

struct Font {
    /// the height of a capital, in units of the font
    cap: f64,
    glyphs: HashMap<char, Glyph>,
}

/// the inside of closed contours (by how often they wind round a point) as triangles: between two heights of corners no side
/// begins or ends, so every piece there is a trapezoid between two sides
fn filled(contours: &[Vec<[f64; 2]>]) -> Vec<Triangle> {
    let sides: Vec<[[f64; 2]; 2]> = contours.iter().flat_map(|c| (0..c.len()).map(|i| [c[i], c[(i + 1) % c.len()]])).filter(|s| s[0][1] != s[1][1]).collect();
    let mut heights: Vec<f64> = sides.iter().flatten().map(|p| p[1]).collect();
    heights.sort_by(f64::total_cmp);
    heights.dedup();
    let mut out = vec![];
    for band in heights.windows(2) {
        let (low, high) = (band[0], band[1]);
        let mid = (low + high) / 2.0;
        let x = |s: &[[f64; 2]; 2], y: f64| s[0][0] + (s[1][0] - s[0][0]) * (y - s[0][1]) / (s[1][1] - s[0][1]);
        let mut here: Vec<(&[[f64; 2]; 2], i32)> = sides.iter().filter(|s| (s[0][1] < mid) != (s[1][1] < mid)).map(|s| (s, if s[1][1] > s[0][1] { 1 } else { -1 })).collect();
        here.sort_by(|a, b| x(a.0, mid).total_cmp(&x(b.0, mid)));
        let mut wound = 0;
        let mut from = None;
        for (side, turn) in here {
            wound += turn;
            match from {
                None if wound != 0 => from = Some(side),
                Some(left) if wound == 0 => {
                    let q = [[x(left, low), low], [x(side, low), low], [x(side, high), high], [x(left, high), high]];
                    out.extend([[q[0], q[1], q[2]], [q[0], q[2], q[3]]]);
                    from = None;
                }
                _ => {}
            }
        }
    }
    out
}

fn read() -> Option<Font> {
    let mut at = BAKED.strip_prefix(b"OUT1")?;
    let mut take = |n: usize| {
        let (head, rest) = at.split_at_checked(n)?;
        at = rest;
        Some(head)
    };
    let word = |b: &[u8]| u16::from_le_bytes([b[0], b[1]]);
    let cap = f64::from(word(take(2)?));
    let count = word(take(2)?);
    let mut glyphs = HashMap::new();
    for _ in 0..count {
        let c = take(4)?;
        let code = char::from_u32(u32::from_le_bytes([c[0], c[1], c[2], c[3]]))?;
        let wide = f64::from(word(take(2)?));
        let contours: Option<Vec<Vec<[f64; 2]>>> = (0..word(take(2)?))
            .map(|_| {
                let n = usize::from(word(take(2)?));
                Some(take(n * 4)?.chunks_exact(4).map(|p| [[p[0], p[1]], [p[2], p[3]]].map(|v| f64::from(i16::from_le_bytes(v)))).collect())
            })
            .collect();
        glyphs.insert(code, Glyph { wide, triangles: filled(&contours?) });
    }
    Some(Font { cap, glyphs })
}

fn font() -> &'static Font {
    static FONT: OnceLock<Font> = OnceLock::new();
    FONT.get_or_init(|| read().unwrap_or_else(|| Font { cap: 1.0, glyphs: HashMap::new() }))
}

/// a line of text, a capital `high` high, standing on y = 0 from x = 0, y upwards; and how wide it is. A letter the font does
/// not have is a "?"
pub(crate) fn laid(text: &str, high: f64) -> (Vec<Triangle>, f64) {
    let f = font();
    let k = high / f.cap;
    let (mut out, mut x) = (vec![], 0.0);
    for ch in text.chars() {
        let Some(g) = f.glyphs.get(&ch).or_else(|| f.glyphs.get(&'?')) else { continue };
        out.extend(g.triangles.iter().map(|t| t.map(|p| [x + p[0] * k, p[1] * k])));
        x += g.wide * k;
    }
    (out, x)
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_baked_shapes_are_read_and_a_dot_is_a_small_square() {
        let (dot, wide) = super::laid(".", 100.0);
        let all: Vec<f64> = dot.iter().flatten().map(|p| p[1]).collect();
        let (low, high) = (all.iter().copied().fold(f64::MAX, f64::min), all.iter().copied().fold(f64::MIN, f64::max));
        assert!(!dot.is_empty() && wide > 20.0 && low.abs() < 2.0 && high > 10.0 && high < 25.0, "{low} {high} {wide}");
        // the ring of an O stays open: no triangle covers its middle
        let (o, wide) = super::laid("O", 100.0);
        let mid = [wide / 2.0, 50.0];
        let side = |a: [f64; 2], b: [f64; 2]| (b[0] - a[0]) * (mid[1] - a[1]) - (b[1] - a[1]) * (mid[0] - a[0]);
        assert!(!o.iter().any(|t| {
            let s = [side(t[0], t[1]), side(t[1], t[2]), side(t[2], t[0])];
            s.iter().all(|v| *v > 0.0) || s.iter().all(|v| *v < 0.0)
        }));
        assert!(super::laid("Эскиз", 10.0).0.len() > 20);
    }
}
