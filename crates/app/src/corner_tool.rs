// the tool Fillet of a sketch: a corner of two straight lines is rounded (the command and what it makes: doc_corner.rs).
//
//   TOOL FIRST    the radius is typed once and taken with Enter (or by the first click); every click on a corner rounds it with it, one
//                 corner after the other, until the tool is left (Esc). Another number + Enter: another radius. The radius is kept
//   PICKED FIRST  a corner (or its two lines) is picked, then the button: Enter rounds it (after the radius, when a new one is typed)
//   UNDER MOUSE   the corner is lit, and the arc it would get is shown
use crate::app::{dist, App, Mode, Sel, Tool};
use crate::doc::short;
use crate::panels;
use crate::regions::Piece;
use crate::view::Canvas;

/// the key of the button (it has no letter)
pub(crate) const ROUND_KEY: char = '\u{e0e4}';

/// how high the panel is
const TALL: f64 = 27.0 + 82.0;

impl App {
    /// the button
    pub(crate) fn round_start(&mut self) {
        let picked: Vec<Sel> = if self.mode == Mode::Sketch { self.selected_things() } else { vec![] };
        let corner = self.round_of_picked(&picked);
        self.mode = Mode::Sketch;
        self.tool(Tool::Round);
        if let Some(lines) = corner {
            self.pieces_take(vec![Sel::Line(lines[0]), Sel::Line(lines[1])]);
        }
        self.note = self.round_says();
    }

    // the corner that is picked already: a corner itself, or its two lines
    fn round_of_picked(&self, picked: &[Sel]) -> Option<[usize; 2]> {
        match *picked {
            [Sel::End(i, end)] => {
                let (a, b) = self.sketch_doc().line(i);
                self.round_at(if end { b } else { a }).ok()
            }
            [Sel::Line(a), Sel::Line(b)] => self.sketch_doc().corner_shown([a, b], f64::MIN_POSITIVE).ok().map(|_| [a, b]),
            _ => None,
        }
    }

    // the two lines that end in this place
    fn round_at(&self, p: [f64; 2]) -> Result<[usize; 2], &'static str> {
        let d = self.sketch_doc();
        let mut there: Vec<usize> = self.lines_seen().into_iter().filter(|&i| {
            let (a, b) = d.line(i);
            dist(a, p) <= num!(length.same_point.model) || dist(b, p) <= num!(length.same_point.model)
        }).collect();
        // (an auxiliary diagonal through the corner of a rectangle is in the way of nothing)
        if there.iter().any(|&i| !d.line_aux(i)) {
            there.retain(|&i| !d.line_aux(i));
        }
        match there[..] {
            [a, b] => Ok([a, b]),
            [_] => Err("one line ends here: this is no corner of two lines"),
            [] => Err("no corner lies here: click where two straight lines meet"),
            _ => Err("more than two lines meet here: a corner to round has two"),
        }
    }

    /// the end of a line nearest to the mouse
    pub(crate) fn fillet_end_under(&self, sx: f64, sy: f64) -> Option<(usize, bool)> {
        if !self.project.sketch_open() || !self.open_sketch_seen() {
            return None;
        }
        let mut best = (self.set.n("sketch.pick_pixels"), None);
        for i in self.lines_seen() {
            let (a, b) = self.sketch_doc().line(i);
            for (end, p) in [(false, a), (true, b)] {
                let q = self.px(p);
                let far = (q[0] - sx).hypot(q[1] - sy);
                if far < best.0 && !self.covered(q[0], q[1], q[2]) {
                    best = (far, Some((i, end)));
                }
            }
        }
        best.1
    }

    /// what the next step is
    pub(crate) fn round_says(&self) -> String {
        match (self.round_radius, self.selected_things().len() == 2) {
            (None, _) => String::from("Type the radius in mm and press Enter"),
            (Some(r), true) => format!("Press Enter: the picked corner is rounded with radius {}", short(r)),
            (Some(r), false) => format!("Click corners: each is rounded with radius {}. Esc ends", short(r)),
        }
    }

    // the number that was typed becomes the radius. false: it is none
    fn round_put(&mut self) -> bool {
        let text = std::mem::take(&mut self.typed);
        if text.is_empty() {
            return true;
        }
        match text.parse::<f64>().ok().filter(|r| r.is_finite() && *r > 0.0) {
            Some(r) => {
                self.round_radius = Some(r);
                true
            }
            None => {
                self.note = format!("! the radius is a size in mm above 0, not {text}");
                false
            }
        }
    }

    fn round_run(&mut self, [a, b]: [usize; 2]) -> bool {
        let Some(r) = self.round_radius else {
            self.note = String::from("! type the radius first (mm, then Enter), then click the corner");
            return false;
        };
        let done = self.run(&format!("roundcorner line {a} {b} radius {r}"));
        if done {
            self.pieces_take(vec![]);
        }
        done
    }

    /// a click of the tool in the view
    pub(crate) fn round_click(&mut self, sx: f64, sy: f64) {
        if !self.round_put() {
            return;
        }
        let Some((i, end)) = self.fillet_end_under(sx, sy) else {
            self.note = String::from("! no corner lies here: click where two straight lines meet");
            return;
        };
        let (a, b) = self.sketch_doc().line(i);
        match self.round_at(if end { b } else { a }) {
            Ok(lines) => {
                self.round_run(lines);
            }
            Err(why) => self.note = format!("! {why}"),
        }
    }

    /// a key while the tool is on. true: used
    pub(crate) fn round_key(&mut self, c: char) -> bool {
        if self.tool != Tool::Round || self.mode != Mode::Sketch {
            return false;
        }
        match c {
            '0'..='9' | '.' => self.typed.push(c),
            '-' => self.note = String::from("! the radius is a size in mm above 0"),
            '\n' => {
                if self.round_put() {
                    match self.round_of_picked(&self.selected_things()) {
                        Some(lines) if self.round_radius.is_some() => {
                            self.round_run(lines);
                        }
                        _ => self.note = self.round_says(),
                    }
                }
            }
            _ => return false,
        }
        true
    }

    pub(crate) fn round_box(&self) -> Option<(f64, f64, f64)> {
        if self.tool != Tool::Round || self.mode != Mode::Sketch || panels::now(self).is_some() {
            return None;
        }
        let (x, y) = panels::corner(self);
        Some((x, y, TALL))
    }

    /// a click on the panel: it stays there. true: used
    pub(crate) fn round_press(&mut self, sx: f64, sy: f64) -> bool {
        let Some((x, y, tall)) = self.round_box() else { return false };
        if self.popup.is_some() || self.menu.is_some() || sx < x || sx >= x + panels::WIDE || sy < y || sy >= y + tall {
            return false;
        }
        self.click = None;
        true
    }

    /// the panel, and the arc the corner under the mouse would get
    pub(crate) fn round_paint(&self, c: &mut Canvas) {
        let Some((x, y, tall)) = self.round_box() else { return };
        let typed = self.typed.parse::<f64>().ok();
        if let (Some(r), Sel::End(i, end)) = (typed.or(self.round_radius), self.hover_sel) {
            let (a, b) = self.sketch_doc().line(i);
            if let Some(made) = self.round_at(if end { b } else { a }).ok().and_then(|l| self.sketch_doc().corner_shown(l, r).ok()) {
                let arc = Piece::bulged(made.touch[0], made.touch[1], made.bulge).points(num!(angle.mesh_step.model_arc_step));
                self.chain(c, &arc, self.col("preview"), true);
            }
        }
        self.window_box(c, (x, y, panels::WIDE - 2.0, tall - 2.0), 23.0);
        c.letters_bold(x as isize + 10, y as isize + 4, "Fillet", self.col("text"));
        c.letters(x as isize + 10, y as isize + 31, "Radius", self.col("text_dim"));
        let shown = if self.typed.is_empty() { self.round_radius.map_or(String::new(), short) } else { self.typed.clone() };
        self.field(c, (x + 76.0, y + 29.0, panels::WIDE - 88.0, 19.0), &shown, true, self.col("text"));
        for (k, l) in crate::letters::lines(&self.round_says(), panels::WIDE - 22.0).iter().take(3).enumerate() {
            c.letters(x as isize + 10, (y + 55.0 + 16.0 * k as f64) as isize, l, self.col("text_dim"));
        }
    }
}

#[cfg(test)]
#[path = "corner_tests.rs"]
mod tests;
