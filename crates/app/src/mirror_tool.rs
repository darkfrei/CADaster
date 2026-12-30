// the tool Mirror of a sketch: which pieces, then the line they are mirrored about (the command and what it makes: doc_mirror.rs).
//
//   PIECES FIRST   lines, circles, helper lines are picked, then the button: the next click is the mirror line already
//   TOOL FIRST     clicks take pieces (a second click lets one go), Enter or the tab "Mirror line" goes on to the line
//   THE PANEL      its two tabs are the two steps, the line under them says what the next click picks
// The images are picked afterwards, so Move and Delete take them.
use crate::app::{App, Mode, Sel, Tool};
use crate::forms::{mode_tabs, tab_at};
use crate::panels;
use crate::view::Canvas;

/// the key of the button Mirror (it has no letter)
pub(crate) const MIRROR_KEY: char = '\u{e0dc}';
pub(crate) const MENU_MIRROR: &str = "Mirror about a line";
pub(crate) const STEPS: [&str; 2] = ["Pieces", "Mirror line"];

impl App {
    /// the button, and the menu of a piece
    pub(crate) fn mirror_start(&mut self) {
        // (corners and sizes are no pieces that can be mirrored)
        let picked: Vec<Sel> = if self.mode == Mode::Sketch { self.selected_things().into_iter().filter(|t| matches!(t, Sel::Line(_) | Sel::Circle(_) | Sel::Helper(_))).collect() } else { vec![] };
        self.mode = Mode::Sketch;
        self.tool(Tool::Mirror);
        self.pieces_take(picked);
        self.mirror_line = self.sel != Sel::None;
        self.note = self.mirror_says();
    }

    /// what the next click picks
    pub(crate) fn mirror_says(&self) -> String {
        match self.mirror_line {
            true => format!("Click the line {} mirrored about: a drawn line or a helper line", if self.selected_things().len() == 1 { "it is" } else { "they are" }),
            false if self.sel == Sel::None => String::from("Click the lines, arcs, circles and helper lines to mirror"),
            false => String::from("Click more pieces (again: not this one), then press Enter"),
        }
    }

    /// what lies under the mouse, when it is a line that can be mirrored about: is it a drawn one, and its number
    fn mirror_under(&self, hit: Sel) -> Option<(bool, usize)> {
        match hit {
            Sel::Line(i) if self.sketch_doc().line_there(i) && self.sketch_doc().is_straight(i) => Some((true, i)),
            Sel::Helper(n) => Some((false, n)),
            _ => None,
        }
    }

    /// a click of the tool in the view
    pub(crate) fn mirror_click(&mut self, sx: f64, sy: f64) {
        let hit = self.pick_sketch(sx, sy);
        if !self.mirror_line {
            if hit != Sel::None {
                let mut all = self.selected_things();
                match all.iter().position(|t| *t == hit) {
                    Some(k) => {
                        all.remove(k);
                    }
                    None => all.push(hit),
                }
                self.pieces_take(all);
            }
            self.note = self.mirror_says();
            return;
        }
        let Some((drawn, n)) = self.mirror_under(hit) else {
            self.note = String::from(match hit {
                Sel::None => "! no line lies here: click the straight line or the helper line to mirror about",
                _ => "! a mirror line is straight: click a straight line or a helper line",
            });
            return;
        };
        let there = |a: &App| -> Vec<Sel> {
            let d = a.sketch_doc();
            d.lines_there().map(Sel::Line).chain(d.circles_there().map(Sel::Circle)).chain(d.helpers().into_iter().map(|h| Sel::Helper(h.0))).collect()
        };
        let was = there(self);
        let words = self.pieces_picked().words();
        if self.run(&format!("mirrorpiece{words} about {} {n}", if drawn { "line" } else { "helper" })) {
            let new = there(self).into_iter().filter(|t| !was.contains(t)).collect();
            let said = self.note.clone();
            self.tool(Tool::Select);
            self.pieces_take(new);
            self.note = said;
        }
    }

    /// a key while the tool is on. true: used
    pub(crate) fn mirror_key(&mut self, c: char) -> bool {
        if self.tool != Tool::Mirror || self.mode != Mode::Sketch {
            return false;
        }
        match c {
            '\n' | '\t' => self.mirror_step(c == '\n' || !self.mirror_line),
            // (nothing is typed here)
            '0'..='9' | '.' | '-' => self.note = self.mirror_says(),
            _ => return false,
        }
        true
    }

    fn mirror_step(&mut self, line: bool) {
        self.mirror_line = line && self.sel != Sel::None;
        self.note = match line && !self.mirror_line {
            true => String::from("! nothing is picked yet: click the pieces to mirror first"),
            false => self.mirror_says(),
        };
    }

    // where the panel stands, and how high it is
    pub(crate) fn mirror_box(&self) -> Option<(f64, f64, f64)> {
        if self.tool != Tool::Mirror || self.mode != Mode::Sketch || panels::now(self).is_some() {
            return None;
        }
        let (x, y) = panels::corner(self);
        Some((x, y, 27.0 + mode_tabs(x, y, &STEPS).1 + 54.0))
    }

    /// a click on the panel. true: used
    pub(crate) fn mirror_press(&mut self, sx: f64, sy: f64) -> bool {
        let Some((x, y, tall)) = self.mirror_box() else { return false };
        if self.popup.is_some() || self.menu.is_some() || sx < x || sx >= x + panels::WIDE || sy < y || sy >= y + tall {
            return false;
        }
        if let Some(k) = tab_at(x, y + 27.0, &STEPS, sx, sy) {
            self.mirror_step(k == 1);
        }
        self.click = None;
        true
    }

    /// the panel, and the images as they would lie while a line is under the mouse
    pub(crate) fn mirror_paint(&self, c: &mut Canvas) {
        let Some((x, y, tall)) = self.mirror_box() else { return };
        if let Some((lines, circles, helpers)) = self.mirror_under(self.hover_sel).filter(|_| self.mirror_line).and_then(|by| self.sketch_doc().images_shown(&self.pieces_picked(), by)) {
            let color = self.col("preview");
            lines.iter().for_each(|w| self.chain(c, w, color, true));
            circles.iter().for_each(|(o, r)| self.chain(c, &self.ring(*o, *r), color, true));
            helpers.iter().for_each(|l| self.dash_chain(c, &self.helper_run(l), color, false, true));
        }
        self.window_box(c, (x, y, panels::WIDE - 2.0, tall - 2.0), 23.0);
        c.letters_bold(x as isize + 10, y as isize + 4, "Mirror", self.col("text"));
        self.tabs_paint(c, x, y + 27.0, &STEPS, usize::from(self.mirror_line));
        for (k, l) in crate::letters::lines(&self.mirror_says(), panels::WIDE - 22.0).iter().take(3).enumerate() {
            c.letters(x as isize + 10, (y + tall - 52.0 + 16.0 * k as f64) as isize, l, self.col("text_dim"));
        }
    }
}

#[cfg(test)]
#[path = "mirror_tests.rs"]
mod tests;
