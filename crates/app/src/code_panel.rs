//! THE PANEL CODE: the text of the script that was run last (to be read; it is written in an editor of one's own), the line of an error
//! marked, what it printed, and two buttons. It lies at the right edge, beside the panel of a tool when one is open. The wheel over it moves
//! the text; the lower part shows the end of the output.
use crate::app::App;
use crate::code::held;
use crate::view::{Canvas, CHAR_W};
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
fn shown(s: &str, most: usize) -> String {
    s.replace('\t', "    ").chars().map(|c| if c.is_control() { '?' } else { c }).take(most).collect()
}

impl App {
    /// all that is shown, in the room the panel leaves free
    pub(crate) fn code_look(&mut self) {
        let (mut lo, mut hi) = ([f64::MAX; 3], [f64::MIN; 3]);
        for i in (0..self.project.nodes.len()).filter(|&i| self.project.visible(i) && !self.project.is_sketch(i)) {
            for q in self.part_of(i).iter().flat_map(|p| p.points.iter()) {
                (0..3).for_each(|k| (lo[k], hi[k]) = (lo[k].min(q[k]), hi[k].max(q[k])));
            }
        }
        if lo[0] > hi[0] {
            return;
        }
        let reach = (0..3).map(|k| (hi[k] - lo[k]).powi(2)).sum::<f64>().sqrt() / 2.0;
        let (w, h) = self.size;
        let from = self.tree_w();
        let free = self.code_box().map_or(w as f64, |b| b.0) - from;
        // (the reach is fitted into the smaller side of the window)
        let part = self.set.n("view.fit_part_of_window") * (free / w.min(h) as f64).min(1.0);
        self.view.fit([0, 1, 2].map(|k| (lo[k] + hi[k]) / 2.0), reach, part, self.limits());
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

    fn code_buttons(b: Box4) -> [(Box4, &'static str); 2] {
        [((b.0 + b.2 - 166.0, b.1 + 6.0, 92.0, 22.0), "Run again"), ((b.0 + b.2 - 66.0, b.1 + 6.0, 58.0, 22.0), "Close")]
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
            match App::code_buttons(b).iter().find(|x| within(x.0, sx, sy)).map(|x| x.1) {
                Some("Run again") => {
                    self.code_again();
                }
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
        let code = held(&self.code);
        let most = ((w - 20.0) / CHAR_W as f64) as usize;
        c.rect(x - 1.0, y - 1.0, w + 2.0, h + 2.0, self.col("highlight"));
        c.rect(x, y, w, h, self.col("panel"));
        let name = code.path.file_name().map_or(String::from("Code"), |n| format!("Code: {}", n.to_string_lossy()));
        c.letters(x as isize + 10, y as isize + 9, &shown(&name, ((w - 190.0) / CHAR_W as f64).max(4.0) as usize), self.col("text"));
        for (r, label) in App::code_buttons(b) {
            let hover = within(r, self.mouse.0, self.mouse.1);
            c.rect(r.0, r.1, r.2, r.3, self.col(if hover { "highlight" } else { "button" }));
            c.letters((r.0 + (r.2 - (label.len() * CHAR_W) as f64) / 2.0) as isize, r.1 as isize + 3, label, self.col("text"));
        }
        // the text
        let wrong = code.error.as_ref().map_or(0, |e| e.0);
        let digits = code.text.lines().count().max(1).to_string().len();
        c.rect(x + 4.0, y + HEAD, w - 8.0, rows as f64 * LINE + 6.0, self.col("text_box"));
        for (k, l) in code.text.lines().enumerate().skip(top).take(rows) {
            let at = y + HEAD + 3.0 + (k - top) as f64 * LINE;
            if k + 1 == wrong {
                c.rect(x + 4.0, at, w - 8.0, LINE, self.col("button"));
                c.rect(x + 4.0, at, 4.0, LINE, self.col("warning"));
            }
            c.letters(x as isize + 10, at as isize, &format!("{:>digits$}", k + 1), self.col("text_dim"));
            let note = l.trim_start().starts_with("--") && k + 1 != wrong;
            c.letters(x as isize + 10 + ((digits + 2) * CHAR_W) as isize, at as isize, &shown(l, most.saturating_sub(digits + 2)), self.col(if k + 1 == wrong { "warning" } else if note { "text_dim" } else { "text" }));
        }
        // what it said
        let mut out: Vec<(String, bool)> = code.prints.iter().rev().take(BELOW).rev().map(|l| (shown(l, most), false)).collect();
        match &code.error {
            Some((_, why)) => out.extend(crate::panel_head::wrap(&shown(why, 4000), most).into_iter().map(|l| (l, true))),
            None if !code.path.as_os_str().is_empty() => out.push((shown(&format!("{} commands in {:.1} s{}", code.commands, code.took.as_secs_f64(), if untouched { "" } else { "; the project was changed since" }), most), false)),
            None => out.push((String::from("File > Open takes a .cdc"), false)),
        }
        let from = y + HEAD + rows as f64 * LINE + 14.0;
        let skip = out.len().saturating_sub(((y + h - from) / LINE) as usize);
        for (k, (l, bad)) in out.iter().skip(skip).enumerate() {
            c.letters(x as isize + 10, (from + k as f64 * LINE) as isize, l, self.col(if *bad { "warning" } else { "text" }));
        }
    }
}
