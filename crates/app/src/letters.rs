// THE LETTERS OF THE WINDOW: the baked font (letters.bin, made by tools/letters/bake.py from Inter, SIL Open Font
// License: THIRD-PARTY.md) and the ATLAS both painters read: one grey picture with every letter, the round corners of
// plates and boxes, and a row of plain grey values. A quad of the picture (Canvas::over) that has places in the atlas
// is painted with the grey there as its cover (0 nothing, 255 all of its colour); gpu.rs and soft.rs do the same.
//
// Every letter has its own width: what fits into a room is asked here (wide, fit, tail, lines), never counted in letters.
// The labels in the 3D view stay in the one-width letters of view.rs (Canvas::text).
use crate::view::Canvas;
use std::collections::HashMap;
use std::sync::OnceLock;

static BAKED: &[u8] = include_bytes!("letters.bin");
/// the atlas is this wide
pub(crate) const ATLAS_W: usize = 1024;
/// a corner of a quad that is painted without the atlas
pub(crate) const PLAIN: [f32; 2] = [-1.0, -1.0];
/// round corners are there for these radii: 1 to this
pub(crate) const ROUND: usize = 16;
/// from the top of the cell of a line (16 high) down to the base line
const BASE: f64 = 12.0;

#[derive(Clone, Copy, Default)]
struct Drawn {
    u: u16,
    v: u16,
    left: i8,
    top: i8,
    w: u8,
    h: u8,
}

#[derive(Clone)]
struct Letter {
    wide: f64,
    drawn: [Drawn; 4],
}

pub(crate) struct Atlas {
    pub(crate) h: usize,
    pub(crate) px: Vec<u8>,
    /// where the quarter disc of each radius lies
    round: Vec<(usize, usize)>,
    faces: Vec<HashMap<char, Letter>>,
    /// the widths of the first letters, without a look into the table
    ascii: Vec<[f64; 128]>,
}

/// puts pictures beside each other into the atlas
struct Shelf {
    px: Vec<u8>,
    x: usize,
    y: usize,
    tall: usize,
}

impl Shelf {
    fn put(&mut self, w: usize, h: usize, grey: &[u8]) -> (usize, usize) {
        if self.x + w > ATLAS_W {
            (self.x, self.y, self.tall) = (0, self.y + self.tall, 0);
        }
        self.tall = self.tall.max(h);
        self.px.resize((self.y + self.tall) * ATLAS_W, 0);
        for (row, line) in grey.chunks_exact(w.max(1)).enumerate() {
            let at = (self.y + row) * ATLAS_W + self.x;
            self.px[at..at + w].copy_from_slice(line);
        }
        let at = (self.x, self.y);
        self.x += w;
        at
    }
}

/// the upper left quarter of a disc of this radius: how much of each pixel it covers
fn quarter(r: usize) -> Vec<u8> {
    let (fine, rf) = (8, r as f64);
    let mut out = Vec::with_capacity(r * r);
    for y in 0..r {
        for x in 0..r {
            let hits = (0..fine * fine).filter(|k| {
                let at = |c: usize, i: usize| rf - (c as f64 + (i as f64 + 0.5) / fine as f64);
                at(x, k % fine).hypot(at(y, k / fine)) <= rf
            });
            out.push((hits.count() * 255 / (fine * fine)) as u8);
        }
    }
    out
}

fn read() -> Option<Atlas> {
    let mut shelf = Shelf { px: vec![], x: 0, y: 0, tall: 0 };
    // the first row: every grey value once
    shelf.put(256, 1, &(0..=255).collect::<Vec<u8>>());
    shelf.x = ATLAS_W;
    let round = (0..=ROUND).map(|r| shelf.put(r, r, &quarter(r))).collect();
    let mut b = BAKED.strip_prefix(b"LTR1")?;
    let mut take = |n: usize| {
        let (a, rest) = b.split_at_checked(n)?;
        b = rest;
        Some(a)
    };
    let two = |a: &[u8]| u16::from_le_bytes([a[0], a[1]]) as usize;
    let (phases, faces) = (two(take(2)?), two(take(2)?));
    if phases != 4 {
        return None;
    }
    let mut out = vec![];
    for _ in 0..faces {
        let mut face = HashMap::new();
        for _ in 0..two(take(2)?) {
            let head = take(6)?;
            let code = char::from_u32(u32::from_le_bytes([head[0], head[1], head[2], head[3]]))?;
            let mut l = Letter { wide: two(&head[4..]) as f64 / 64.0, drawn: [Drawn::default(); 4] };
            for d in &mut l.drawn {
                let (left, top, w, h) = <[u8; 4]>::try_from(take(4)?).ok()?.into();
                let (u, v) = shelf.put(w as usize, h as usize, take(w as usize * h as usize)?);
                *d = Drawn { u: u as u16, v: v as u16, left: left as i8, top: top as i8, w, h };
            }
            face.insert(code, l);
        }
        out.push(face);
    }
    let ascii = out.iter().map(|f| std::array::from_fn(|i| f.get(&(i as u8 as char)).map_or(0.0, |l| l.wide))).collect();
    let h = shelf.y + shelf.tall;
    Some(Atlas { h, px: shelf.px, round, faces: out, ascii })
}

pub(crate) fn atlas() -> &'static Atlas {
    static A: OnceLock<Atlas> = OnceLock::new();
    // (the file is part of the program and a test reads it: it is never wrong)
    A.get_or_init(|| read().unwrap_or(Atlas { h: 1, px: vec![0; ATLAS_W], round: vec![(0, 0); ROUND + 1], faces: vec![HashMap::new(); 2], ascii: vec![[0.0; 128]; 2] }))
}

fn letter(face: usize, c: char) -> Option<&'static Letter> {
    let f = &atlas().faces[face];
    // (a letter the font does not have is shown as its sign for that)
    f.get(&c).or_else(|| if c.is_control() { f.get(&' ') } else { f.get(&'\u{fffd}').or(f.get(&'?')) })
}

fn step(face: usize, c: char) -> f64 {
    match (c as usize) < 128 {
        true => atlas().ascii[face][c as usize],
        false => letter(face, c).map_or(0.0, |l| l.wide),
    }
}

fn wide_in(face: usize, text: &str) -> f64 {
    text.chars().map(|c| step(face, c)).sum()
}

/// how wide a text is in the letters of the window, in pixels
pub(crate) fn wide(text: &str) -> f64 {
    wide_in(0, text)
}

/// the same in the strong letters (titles)
pub(crate) fn wide_bold(text: &str) -> f64 {
    wide_in(1, text)
}

/// the widest of these texts
pub(crate) fn widest<T: AsRef<str>>(texts: impl IntoIterator<Item = T>) -> f64 {
    texts.into_iter().map(|t| wide(t.as_ref())).fold(0.0, f64::max)
}

fn fit_in(face: usize, text: &str, room: f64) -> &str {
    let mut x = 0.0;
    for (i, c) in text.char_indices() {
        x += step(face, c);
        if x > room + 0.01 {
            return &text[..i];
        }
    }
    text
}

/// as much of the beginning of a text as fits into this room
pub(crate) fn fit(text: &str, room: f64) -> &str {
    fit_in(0, text, room)
}

/// the same; a text that is cut ends in two dots
pub(crate) fn fit_dots(text: &str, room: f64) -> String {
    dots_in(0, text, room)
}

pub(crate) fn fit_dots_bold(text: &str, room: f64) -> String {
    dots_in(1, text, room)
}

fn dots_in(face: usize, text: &str, room: f64) -> String {
    if wide_in(face, text) <= room + 0.01 {
        return text.to_string();
    }
    format!("{}..", fit_in(face, text, room - wide_in(face, "..")).trim_end())
}

/// as much of the END of a text as fits (a field shows the place where one types)
pub(crate) fn tail(text: &str, room: f64) -> &str {
    let mut x = 0.0;
    for (i, c) in text.char_indices().rev() {
        x += step(0, c);
        if x > room + 0.01 {
            return &text[i + c.len_utf8()..];
        }
    }
    text
}

/// a text in lines that fit into this room, broken at blanks where there are any
pub(crate) fn lines(text: &str, room: f64) -> Vec<String> {
    let mut out = vec![];
    let mut rest = text.trim();
    loop {
        let head = fit(rest, room);
        if head.len() == rest.len() {
            out.push(rest.to_string());
            return out;
        }
        // (a line takes one letter at least, whatever the room)
        let whole = head.len().max(rest.chars().next().map_or(0, char::len_utf8));
        let next_blank = rest[whole..].starts_with(' ');
        let cut = if next_blank { whole } else { rest[..whole].rfind(' ').filter(|i| *i > whole / 3).unwrap_or(whole) };
        out.push(rest[..cut].trim_end().to_string());
        rest = rest[cut..].trim_start();
        if rest.is_empty() {
            return out;
        }
    }
}

/// the same in at most so many lines; what does not fit ends in three dots
pub(crate) fn lines_most(text: &str, room: f64, most: usize) -> Vec<String> {
    let mut all = lines(text, room);
    if all.len() > most {
        all.truncate(most);
        if let Some(l) = all.last_mut() {
            *l = format!("{}...", fit(l, room - wide("...")).trim_end());
        }
    }
    all
}

impl Canvas {
    /// a quad of this colour that takes its cover from the atlas: from u v on, du dv to the opposite corner (a negative
    /// one turns the picture round, 0 takes one value for all of it). Whole pixels only
    fn cover(&mut self, [x, y, w, h]: [f64; 4], [u, v, du, dv]: [f64; 4], color: u32) {
        self.mask.resize(self.over.len() / 6, PLAIN);
        for i in [[0.0, 0.0], [0.0, 1.0], [1.0, 1.0], [0.0, 0.0], [1.0, 1.0], [1.0, 0.0]] {
            crate::view::corner(&mut self.over, [x + w * i[0], y + h * i[1], 0.0], color);
            self.mask.push([(u + du * i[0]) as f32, (v + dv * i[1]) as f32]);
        }
    }

    /// a box of a colour one can see through: k = 1 hides what is under it
    pub(crate) fn veil(&mut self, x: f64, y: f64, w: f64, h: f64, color: u32, k: f64) {
        let grey = (k.clamp(0.0, 1.0) * 255.0).round();
        if grey > 0.0 && w > 0.0 && h > 0.0 {
            self.cover([x.round(), y.round(), w.round(), h.round()], [grey + 0.5, 0.5, 0.0, 0.0], color);
        }
    }

    /// the letters of the window k times as large (the words of a show): the pictures of the atlas are taken between their
    /// pixels and painted as boxes of one cover, so they are smooth on both painters. x y: the upper left corner of the line,
    /// which is 16 k high
    pub(crate) fn letters_scaled(&mut self, x: f64, y: f64, text: &str, color: u32, k: f64) {
        if (k - 1.0).abs() < 0.01 {
            return self.letters(x.round() as isize, y.round() as isize, text, color);
        }
        let px = &atlas().px;
        let mut at = x;
        for c in text.chars() {
            let Some(l) = letter(0, c) else { continue };
            let d = l.drawn[0];
            let (w, h) = (d.w as usize, d.h as usize);
            let grey = |i: isize, j: isize| -> f64 {
                if i < 0 || j < 0 || i >= w as isize || j >= h as isize {
                    return 0.0;
                }
                px[(d.v as usize + j as usize) * ATLAS_W + d.u as usize + i as usize] as f64 / 255.0
            };
            let (left, top) = (at + d.left as f64 * k, y + (BASE + d.top as f64) * k);
            for row in top.floor() as isize..(top + h as f64 * k).ceil() as isize {
                let sy = (row as f64 + 0.5 - top) / k - 0.5;
                let (mut from, mut cover) = (0isize, 0u8);
                for col in left.floor() as isize..=(left + w as f64 * k).ceil() as isize {
                    let sx = (col as f64 + 0.5 - left) / k - 0.5;
                    let (i, j) = (sx.floor(), sy.floor());
                    let (a, b) = (sx - i, sy - j);
                    let (i, j) = (i as isize, j as isize);
                    let v = grey(i, j) * (1.0 - a) * (1.0 - b) + grey(i + 1, j) * a * (1.0 - b) + grey(i, j + 1) * (1.0 - a) * b + grey(i + 1, j + 1) * a * b;
                    // (a little harder at the rims; sixteen steps, so neighbours join into one box)
                    let step = (((v - 0.5) * 1.3 + 0.5).clamp(0.0, 1.0) * 15.0).round() as u8;
                    if step != cover {
                        self.veil(from as f64, row as f64, (col - from) as f64, 1.0, color, cover as f64 / 15.0);
                        (from, cover) = (col, step);
                    }
                }
                self.veil(from as f64, row as f64, ((left + w as f64 * k).ceil() as isize + 1 - from) as f64, 1.0, color, cover as f64 / 15.0);
            }
            at += l.wide * k;
        }
    }

    /// a box with round corners (radius upper left, upper right, lower right, lower left) whose colour falls from top to bottom
    pub(crate) fn fall(&mut self, x: f64, y: f64, w: f64, h: f64, r: [f64; 4], top: u32, bottom: u32) {
        let (x0, y0) = (x.round(), y.round());
        let (w, h) = ((x + w).round() - x0, (y + h).round() - y0);
        if w < 1.0 || h < 1.0 {
            return;
        }
        let r = r.map(|r| r.round().clamp(0.0, (w.min(h) / 2.0).floor().min(ROUND as f64)));
        let color = |row: f64| crate::icons_paint::mix(top, bottom, if h > 1.0 { row / (h - 1.0) } else { 0.0 });
        let (up, low) = (r[0].max(r[1]), r[2].max(r[3]));
        let flat = top == bottom;
        let mut row = 0.0;
        while row < h {
            // so many rows look alike: all rows of a corner of one colour, a row of a corner, the rows of one colour between
            let zone = if row < up { up } else if row < h - low { h - low } else { h };
            let c = color(row);
            let mut n = if flat { zone - row } else { 1.0 };
            while !flat && row >= up && row + n < zone && color(row + n) == c {
                n += 1.0;
            }
            let (left, right) = if row < up { (r[0], r[1]) } else if row < h - low { (0.0, 0.0) } else { (r[3], r[2]) };
            for (rad, px, turned) in [(left, x0, false), (right, x0 + w - right, true)] {
                if rad == 0.0 {
                    continue;
                }
                let (u, v) = atlas().round[rad as usize];
                let us = if turned { (u as f64 + rad, -rad) } else { (u as f64, rad) };
                // the rows of this corner, and (when the other corner beside it is larger) the full ones
                let (cut, full) = if row < up { (n.min((rad - row).max(0.0)), 0.0) } else { let f = (h - rad - row).clamp(0.0, n); (n - f, f) };
                if cut > 0.0 {
                    let vs = if row < up { (v as f64 + row, cut) } else { (v as f64 + h - row - full, -cut) };
                    self.cover([px, y0 + row + full, rad, cut], [us.0, vs.0, us.1, vs.1], c);
                }
                if n > cut {
                    self.rect(px, y0 + row + if row < up { cut } else { 0.0 }, rad, n - cut, c);
                }
            }
            self.rect(x0 + left, y0 + row, w - left - right, n, c);
            row += n;
        }
    }

    /// a box with round corners in one colour
    pub(crate) fn round(&mut self, x: f64, y: f64, w: f64, h: f64, r: f64, color: u32) {
        self.fall(x, y, w, h, [r; 4], color, color);
    }

    fn set(&mut self, face: usize, x: f64, y: isize, text: &str, color: u32) {
        let mut at = x;
        for c in text.chars() {
            let Some(l) = letter(face, c) else { continue };
            let quarter = (at * 4.0).round();
            let d = l.drawn[quarter.rem_euclid(4.0) as usize];
            if d.w > 0 {
                let p = [(quarter / 4.0).floor() + d.left as f64, y as f64 + BASE + d.top as f64, d.w as f64, d.h as f64];
                self.cover(p, [d.u as f64, d.v as f64, d.w as f64, d.h as f64], color);
            }
            at += l.wide;
        }
    }

    /// a text in the letters of the window; x y: the upper left corner of its line, which is 16 high
    pub fn letters(&mut self, x: isize, y: isize, text: &str, color: u32) {
        self.set(0, x as f64, y, text, color);
    }

    /// the same in the strong letters
    pub fn letters_bold(&mut self, x: isize, y: isize, text: &str, color: u32) {
        self.set(1, x as f64, y, text, color);
    }

    /// a text whose columns were made with blanks: what follows two or more of them begins at its own place, so many
    /// cells of one width from the start, and never in the text before it. What does not fit into the room is cut off
    pub(crate) fn letters_columns(&mut self, x: f64, y: isize, text: &str, room: f64, color: u32) {
        const CELL: f64 = 7.0;
        let (mut at, mut cells, mut rest) = (0.0f64, 0, text);
        while !rest.is_empty() {
            let blank = rest.len() - rest.trim_start_matches(' ').len();
            cells += blank;
            rest = &rest[blank..];
            let end = rest.find("  ").unwrap_or(rest.len());
            let piece = &rest[..end];
            let from = (cells as f64 * CELL).max(at);
            let shown = fit(piece, room - from);
            self.letters((x + from) as isize, y, shown, color);
            if shown.len() < piece.len() {
                return;
            }
            at = from + wide(piece) + CELL;
            cells += piece.chars().count();
            rest = &rest[end..];
        }
    }

    /// a text with its middle at x
    pub(crate) fn letters_mid(&mut self, x: f64, y: isize, text: &str, color: u32) {
        self.set(0, (x - wide(text) / 2.0).round(), y, text, color);
    }

    /// a text that ends at x
    pub(crate) fn letters_end(&mut self, x: f64, y: isize, text: &str, color: u32) {
        self.set(0, x - wide(text), y, text, color);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_baked_letters_are_read_whole() {
        let a = read().expect("letters.bin");
        assert_eq!(a.faces.len(), 2);
        assert_eq!(a.px.len(), a.h * ATLAS_W);
        assert!(a.h <= 2048, "{} rows: a video card may refuse it", a.h);
        for face in &a.faces {
            for c in ('!'..='~').chain('А'..='я').chain("äöüÄÖÜßéñøØčšžёЁ°±×²³µ→·–—…₀".chars().filter(|c| *c != '₀')) {
                let l = face.get(&c).unwrap_or_else(|| panic!("{c} is missing"));
                assert!(l.wide > 1.0 && l.drawn.iter().all(|d| d.w > 0 && d.h > 0), "{c} is empty");
            }
        }
        assert_eq!(&a.px[..256], &(0..=255).collect::<Vec<u8>>()[..]);
    }

    #[test]
    fn what_fits_is_measured_by_the_true_widths() {
        assert!(wide("iiii") < wide("mmmm") / 2.0);
        assert!(wide_bold("Extrude") > wide("Extrude"));
        assert_eq!(fit("abc", 1000.0), "abc");
        let half = fit("Equidistance", wide("Equid"));
        assert_eq!((half, tail("Equidistance", wide("tance"))), ("Equid", "tance"));
        assert_eq!(fit("ж", 1.0), "");
        assert!(wide(&fit_dots("a long name of a part", 60.0)) <= 60.01);
        let l = lines("click: select a flat face and draw on it", 100.0);
        assert!(l.len() > 1 && l.iter().all(|l| wide(l) <= 100.01), "{l:?}");
        assert_eq!(l.join(" "), "click: select a flat face and draw on it");
        assert_eq!(lines_most("aaaa bbbb cccc dddd eeee ffff", 60.0, 2).len(), 2);
        assert_eq!(lines("", 50.0), [""]);
        assert!(lines("Wort", 0.0).len() == 4);
    }
}
