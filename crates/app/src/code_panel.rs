//! THE PANEL CODE: the text of the script that was run last (to be read; it is written in an editor of one's own), the line of an error
//! marked, what it printed, and two buttons. It lies at the right edge, beside the panel of a tool when one is open. The wheel over it moves
//! the text; the lower part shows the end of the output.
use crate::app::App;
use crate::code::held;
use crate::letters::{fit, fit_dots_bold, lines, wide};
use crate::view::Canvas;
use std::time::SystemTime;

/// the button Code of the ribbon, and Run again
pub(crate) const KEY: char = '\u{e0d2}';
pub(crate) const AGAIN: char = '\u{e0d3}';

const LINE: f64 = 16.0;
const HEAD: f64 = 34.0;
/// lines of the lower part
const BELOW: usize = 9;

#[derive(Default)]
pub(crate) struct Ui {
    pub open: bool,
    /// the first line that is shown
    pub top: usize,
    /// Run again was pressed once on a project that is not that of the code
    pub sure: bool,
    /// the file at the last look
    pub last: Option<SystemTime>,
    /// the line of the error is to be brought into sight
    look: Option<usize>,
    /// the line of a show that runs now (0: none)
    pub playing: usize,
}

impl Ui {
    /// it was run: the line of the error, if there is one
    pub(crate) fn seen(&mut self, error: Option<usize>) {
        self.look = error.filter(|l| *l > 0);
    }
}

type Box4 = (f64, f64, f64, f64);

fn within(b: Box4, x: f64, y: f64) -> bool {
    x >= b.0 && x < b.0 + b.2 && y >= b.1 && y < b.1 + b.3
}

// tabs as places, nothing that is no letter
pub(crate) fn shown(s: &str, most: usize) -> String {
    s.replace('\t', "    ").chars().map(|c| if c.is_control() { '?' } else { c }).take(most).collect()
}

impl App {
    /// the middle of all bodies that are shown, and how far they reach from there. None: nothing is shown
    pub(crate) fn shown_reach(&self) -> Option<([f64; 3], f64)> {
        let (mut lo, mut hi) = ([f64::MAX; 3], [f64::MIN; 3]);
        for i in (0..self.project.nodes.len()).filter(|&i| self.project.visible(i) && !self.project.is_sketch(i)) {
            for q in self.part_of(i).iter().flat_map(|p| p.points.iter()) {
                (0..3).for_each(|k| (lo[k], hi[k]) = (lo[k].min(q[k]), hi[k].max(q[k])));
            }
        }
        (lo[0] <= hi[0]).then(|| ([0, 1, 2].map(|k| (lo[k] + hi[k]) / 2.0), (0..3).map(|k| (hi[k] - lo[k]).powi(2)).sum::<f64>().sqrt() / 2.0))
    }

    /// all that is shown, in the room the panel leaves free
    pub(crate) fn code_look(&mut self) {
        let Some((middle, reach)) = self.shown_reach() else { return };
        let (w, h) = self.size;
        let from = self.tree_w();
        let right = self.code_box().map(|b| b.0).or_else(|| crate::panels::shown(self).then(|| crate::panels::corner(self).0));
        let free = right.unwrap_or(w as f64) - from;
        // (the reach is fitted into the smaller side of the window)
        let part = self.set.n("view.fit_part_of_window") * (free / w.min(h) as f64).min(1.0);
        self.view.fit(middle, reach, part, self.limits());
        self.view.pan(from + free / 2.0 - w as f64 / 2.0 - self.view.shift[0], 0.0, w, h);
    }

    /// where the panel lies; None: it is closed
    pub(crate) fn code_box(&self) -> Option<Box4> {
        if !held(&self.code).ui.open {
            return None;
        }
        let beside = if crate::panels::shown(self) { gn!(panel.width) + 20.0 } else { 0.0 };
        let (w, h) = (self.size.0 as f64, self.size.1 as f64);
        let wide = gn!(panel.code_width).min(w - self.tree_w() - beside - 20.0);
        let y = self.bar_h() + 40.0;
        let tall = h - y - 56.0;
        (wide > 180.0 && tall > 220.0).then_some((w - beside - wide - 10.0, y, wide, tall))
    }

    // Parameters: the form of the code, while it is closed
    fn code_buttons(&self, b: Box4) -> Vec<(Box4, &'static str)> {
        let mut all = vec![((b.0 + b.2 - 166.0, b.1 + 6.0, 92.0, 22.0), "Run again"), ((b.0 + b.2 - 66.0, b.1 + 6.0, 58.0, 22.0), "Close")];
        if b.2 >= 380.0 && !self.params_shown() && self.code_form().is_some() {
            all.push(((b.0 + b.2 - 270.0, b.1 + 6.0, 96.0, 22.0), "Parameters"));
        }
        all
    }

    // how many lines of the text fit
    fn code_rows(b: Box4) -> usize {
        ((b.3 - HEAD - BELOW as f64 * LINE - 40.0) / LINE).max(3.0) as usize
    }

    // the first line that is shown
    fn code_top(&self, rows: usize) -> usize {
        let c = held(&self.code);
        let most = c.text.lines().count().saturating_sub(rows);
        match c.ui.look {
            Some(l) => l.saturating_sub(rows / 2).min(most),
            None => c.ui.top.min(most),
        }
    }

    pub(crate) fn code_press(&mut self, sx: f64, sy: f64, button: &str) -> bool {
        let Some(b) = self.code_box().filter(|b| within(*b, sx, sy)) else { return false };
        if button == "left" {
            match self.code_buttons(b).iter().find(|x| within(x.0, sx, sy)).map(|x| x.1) {
                Some("Run again") => {
                    self.code_again();
                }
                Some("Parameters") => self.params_tool(),
                Some(_) => held(&self.code).ui.open = false,
                None => {}
            }
        }
        true
    }

    pub(crate) fn code_wheel(&mut self, notches: f64) -> bool {
        let Some(b) = self.code_box().filter(|b| within(*b, self.mouse.0, self.mouse.1)) else { return false };
        let top = self.code_top(App::code_rows(b)) as f64 - notches * 3.0;
        let mut c = held(&self.code);
        c.ui.look = None;
        c.ui.top = top.max(0.0) as usize;
        true
    }

    pub(crate) fn code_paint(&self, c: &mut Canvas) {
        let Some(b) = self.code_box() else { return };
        let (x, y, w, h) = b;
        let rows = App::code_rows(b);
        let top = self.code_top(rows);
        let untouched = self.code_untouched();
        let buttons = self.code_buttons(b);
        let code = held(&self.code);
        let most = w - 22.0;
        let whole = |t: &str| shown(t, 4000);
        self.window_box(c, b, HEAD - 1.0);
        let name = code.path.file_name().map_or(String::from("Code"), |n| format!("Code: {}", n.to_string_lossy()));
        c.letters_bold(x as isize + 10, y as isize + 9, &fit_dots_bold(&name, (w - 190.0 - 104.0 * (buttons.len() - 2) as f64).max(30.0)), self.col("text"));
        for (r, label) in buttons {
            self.plate_word(c, r, label, self.plate_of(r, false, true), self.col("strip"));
        }
        // the text
        let wrong = code.error.as_ref().map_or(0, |e| e.0);
        let digits = code.text.lines().count().max(1).to_string().len();
        self.sunk_in(c, (x + 4.0, y + HEAD, w - 8.0, rows as f64 * LINE + 6.0), self.col("text_box"));
        let gutter = wide("0") * digits as f64;
        for (k, l) in code.text.lines().enumerate().skip(top).take(rows) {
            let at = y + HEAD + 3.0 + (k - top) as f64 * LINE;
            if k + 1 == wrong {
                self.row_bar(c, (x + 5.0, at, w - 10.0, LINE), true, self.col("text_box"));
                c.rect(x + 5.0, at, 3.0, LINE, self.col("warning"));
            }
            if k + 1 == code.ui.playing {
                c.rect(x + 5.0, at, 3.0, LINE, self.col("highlight"));
            }
            c.letters_end(x + 10.0 + gutter, at as isize, &(k + 1).to_string(), self.col("text_dim"));
            let note = l.trim_start().starts_with("--") && k + 1 != wrong;
            // (what stands under each other with blanks stays so)
            let from = x + 24.0 + gutter;
            c.letters_columns(from, at as isize, &whole(l), x + w - 8.0 - from, self.col(if k + 1 == wrong { "warning" } else if note { "text_dim" } else { "text" }));
        }
        // what it said
        let mut out: Vec<(String, bool)> = code.prints.iter().rev().take(BELOW).rev().map(|l| (fit(&whole(l), most).to_string(), false)).collect();
        match &code.error {
            Some((_, why)) => out.extend(lines(&whole(why), most).into_iter().map(|l| (l, true))),
            None if !code.path.as_os_str().is_empty() => out.push((format!("{} commands in {:.1} s{}", code.commands, code.took.as_secs_f64(), if untouched { "" } else { "; the project was changed since" }), false)),
            None => out.push((String::from("File > Open takes a .cdc"), false)),
        }
        let from = y + HEAD + rows as f64 * LINE + 14.0;
        let skip = out.len().saturating_sub(((y + h - from) / LINE) as usize);
        for (k, (l, bad)) in out.iter().skip(skip).enumerate() {
            c.letters(x as isize + 10, (from + k as f64 * LINE) as isize, l, self.col(if *bad { "warning" } else { "text" }));
        }
    }
}
