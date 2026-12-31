//! What a show draws over the window: the cursor with the ring of a press, the words of `ui:say`, the line of the script and
//! the word "paused". The cursor is drawn by ONE function (`show_cursor`): the picture of a mouse with three buttons, the next
//! work, goes there.
use super::{Flash, Scene, Seen, Spot};
use crate::app::App;
use crate::icons_paint::mix;
use crate::letters::{fit, lines, widest};
use crate::view::Canvas;

/// the arrow, in parts of its height: the tip is the point it means
const ARROW: [[f64; 2]; 7] = [[0.0, 0.0], [0.0, 0.85], [0.2, 0.65], [0.36, 1.0], [0.52, 0.93], [0.37, 0.59], [0.63, 0.59]];
const PIECES: [[usize; 3]; 5] = [[0, 1, 2], [0, 2, 5], [0, 5, 6], [2, 3, 4], [2, 4, 5]];
const BLACK: u32 = 0x000000;
const WHITE: u32 = 0xffffff;

impl App {
    /// the button of the ribbon that stands here is drawn pressed
    pub(crate) fn show_pressed(&self, x: f64, y: f64) -> bool {
        self.show.as_ref().and_then(|s| s.scene.pressed).is_some_and(|(r, _)| (r[0] - x).abs() < 0.5 && (r[1] - y).abs() < 0.5)
    }

    pub(crate) fn show_paint(&self, c: &mut Canvas) {
        let Some(show) = &self.show else { return };
        let s = &show.scene;
        // (the last picture that stands is the part alone: no cursor, no line of the script; the words of a stop stay)
        if show.stands {
            if let Some(w) = &s.words {
                self.show_words(c, &w.text, w.at, s.cursor);
            }
            return;
        }
        self.show_line(c, s);
        // (a press on something that is no button of the ribbon: a light over it)
        if let Some((r, _)) = s.pressed.filter(|(r, _)| r[1] + r[3] > self.ribbon_drawn_h() || r[1] < self.strip_h()) {
            c.veil(r[0], r[1], r[2], r[3], self.col("highlight"), 0.45);
        }
        if let Some(w) = &s.words {
            self.show_words(c, &w.text, w.at, s.cursor);
        }
        if s.paused {
            let text = "paused: Space goes on, Esc stops";
            let x = (self.size.0 as f64 - widest(&[text.to_string()])) / 2.0;
            self.tip_box(c, x, self.bar_h() + 8.0, text, self.col("text"));
        }
        self.show_cursor(c, s.cursor, s.flash.as_ref());
    }

    /// the cursor of the show: an arrow; at a press a ring that spreads and the words which button, or which way the wheel went
    fn show_cursor(&self, c: &mut Canvas, [x, y]: [f64; 2], flash: Option<&Flash>) {
        let tall = gn!(show.cursor_height);
        let mark = self.col("highlight");
        if let Some(f) = flash {
            let [fx, fy] = f.at;
            let part = (f.age / gn!(show.flash_seconds)).clamp(0.0, 1.0);
            if f.kind != 'k' {
                let r = gn!(show.ring_radius) * (0.4 + 0.6 * part);
                let thick = 3.0 * (1.0 - part) + 1.0;
                let n = 32;
                for k in 0..n {
                    let (a, b) = (k as f64 / n as f64 * std::f64::consts::TAU, (k + 1) as f64 / n as f64 * std::f64::consts::TAU);
                    let p = |a: f64, r: f64| [fx + r * a.cos(), fy + r * a.sin()];
                    c.triangle(p(a, r), p(b, r), p(b, r + thick), mark);
                    c.triangle(p(a, r), p(b, r + thick), p(a, r + thick), mark);
                }
            }
            let text = f.words.clone();
            let lx = fx + tall * 0.9;
            self.tip_box(c, lx, fy + tall * 0.9, &text, self.col("text"));
            if matches!(f.kind, '^' | 'v') {
                self.wedge(c, lx - 8.0, fy + tall * 0.9 + 12.0, 6.0, f.kind, mark);
            }
        }
        let at = |k: usize, dx: f64, dy: f64| [x + ARROW[k][0] * tall + dx, y + ARROW[k][1] * tall + dy];
        for (dx, dy) in [(-1.5, 0.0), (1.5, 0.0), (0.0, -1.5), (0.0, 1.5), (-1.0, -1.0), (1.0, 1.0), (-1.0, 1.0), (1.0, -1.0)] {
            for p in PIECES {
                c.triangle(at(p[0], dx, dy), at(p[1], dx, dy), at(p[2], dx, dy), BLACK);
            }
        }
        for p in PIECES {
            c.triangle(at(p[0], 0.0, 0.0), at(p[1], 0.0, 0.0), at(p[2], 0.0, 0.0), mix(WHITE, mark, if flash.is_some() { 0.35 } else { 0.0 }));
        }
    }

    // the words of the lesson in a plain box, in letters of the size show.text_scale
    fn show_words(&self, c: &mut Canvas, text: &str, at: Spot, cursor: [f64; 2]) {
        let (w, h) = (self.size.0 as f64, self.size.1 as f64);
        let [x, y, wide, tall] = self.words_box(text, at, cursor, c.words_end);
        let k = self.set.n("show.text_scale");
        let all = lines(text, self.words_room(wide - 24.0, k));
        let (x, y) = (x.min(w - wide - 6.0).max(6.0).round(), y.min(h - tall - 6.0).max(6.0).round());
        self.shadow(c, (x - 1.0, y - 1.0, wide + 2.0, tall + 2.0));
        self.note_box(c, (x, y, wide, tall));
        for (n, l) in all.iter().enumerate() {
            c.letters_scaled(x + 12.0, y + 8.0 + 16.0 * k * n as f64, l, self.col("text"), k);
        }
    }

    // the room of a line in the pixels of the program's letters, for a box that may be so wide on the screen
    fn words_room(&self, wide: f64, k: f64) -> f64 {
        (wide / k + 0.01).max(40.0)
    }

    // the panels and boxes that are open over the view: x, y, w, h
    fn open_boxes(&self) -> Vec<[f64; 4]> {
        let (x, y) = crate::panels::corner(self);
        let wide = gn!(panel.width);
        let mut all = vec![];
        if let Some(tall) = crate::panels::now(self).and_then(|p| (p.tall)(self)) {
            all.push([x, y, wide, tall]);
        }
        if let Some((_, names, _)) = self.ways() {
            let (x, y, tall) = self.way_box(&names);
            all.push([x, y, wide, tall]);
        }
        if let Some((x, y, tall)) = self.mirror_box().or_else(|| self.round_box()) {
            all.push([x, y, wide, tall]);
        }
        if let Some(b) = self.code_box() {
            all.push([b.0, b.1, b.2, b.3]);
        }
        all
    }

    /// where the box of the words stands: x, y, width, height. `words_end`: where the message lines at the top end. A box
    /// at the top begins below them; where an open panel is in its way it goes below the panel, or, with no room there,
    /// stands left of it
    pub(crate) fn words_box(&self, text: &str, at: Spot, cursor: [f64; 2], words_end: f64) -> [f64; 4] {
        let (w, h) = (self.size.0 as f64, self.size.1 as f64);
        let k = self.set.n("show.text_scale");
        let left = self.tree_w();
        let size = |most: f64| {
            let all = lines(text, self.words_room(most, k));
            (widest(&all).ceil() * k + 24.0, 16.0 * k * all.len() as f64 + 16.0)
        };
        let most = (gn!(show.words_width) * k).min(w - left - 36.0);
        let (wide, tall) = size(most);
        let (wide, tall) = (wide.ceil(), tall.ceil());
        let middle = left + (w - left - wide) / 2.0;
        match at {
            Spot::Bottom => [middle, h - tall - 110.0, wide, tall],
            Spot::Cursor => {
                let below = cursor[1] + gn!(show.cursor_height) * 2.0 + 12.0;
                let y = if below + tall < h - 80.0 { below } else { cursor[1] - tall - 16.0 };
                [cursor[0] + 12.0, y, wide, tall]
            }
            Spot::Top => {
                let mut b = [middle, (self.bar_h() + 12.0).max(words_end + 4.0), wide, tall];
                let low = h - gn!(window.hints) - gn!(window.command_line) - 8.0;
                for o in self.open_boxes() {
                    let meets = |b: &[f64; 4]| b[0] < o[0] + o[2] + 6.0 && b[0] + b[2] > o[0] - 6.0 && b[1] < o[1] + o[3] + 6.0 && b[1] + b[3] > o[1] - 6.0;
                    if !meets(&b) {
                        continue;
                    }
                    if o[1] + o[3] + 8.0 + b[3] <= low {
                        b[1] = o[1] + o[3] + 8.0;
                        continue;
                    }
                    let room = o[0] - left - 16.0;
                    if b[2] > room {
                        let (wide, tall) = size(room - 24.0);
                        (b[2], b[3]) = (wide.ceil(), tall.ceil());
                    }
                    b[0] = (o[0] - 8.0 - b[2]).max(left + 6.0);
                }
                b
            }
        }
    }

    // the script that plays: the line that runs, one before and one after, at the lower left of the view
    fn show_line(&self, c: &mut Canvas, s: &Scene) {
        if s.seen != Seen::Line || s.line == 0 {
            return;
        }
        let all: Vec<&str> = s.text.lines().collect();
        let from = s.line.saturating_sub(2);
        let shown: Vec<(usize, String)> = (from..(s.line + 1).min(all.len())).map(|k| (k + 1, all[k].replace('\t', "  "))).collect();
        let (w, h) = (self.size.0 as f64, self.size.1 as f64);
        let x = self.tree_w() + 8.0;
        let wide = gn!(show.line_width).min(w - x - 8.0);
        let tall = 16.0 * (shown.len() as f64 + 1.0) + 12.0;
        let y = h - tall - gn!(window.hints) - gn!(window.command_line) - 8.0;
        self.note_box(c, (x, y, wide, tall));
        c.letters_bold(x as isize + 8, y as isize + 4, &format!("{}  line {}", s.name, s.line), self.col("text_dim"));
        for (k, (n, l)) in shown.iter().enumerate() {
            let at = y + 22.0 + 16.0 * k as f64;
            if *n == s.line {
                c.rect(x + 2.0, at, 3.0, 16.0, self.col("highlight"));
            }
            c.letters(x as isize + 10, at as isize, fit(l, wide - 18.0), self.col(if *n == s.line { "text" } else { "text_dim" }));
        }
    }
}
