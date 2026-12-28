// the tool Spline: a smooth curve through the points that are clicked in the open sketch. A click on the first point closes it, Enter or Esc
// ends it open. The key keys.smooth_end (Space) instead of the click on the end of a line or
// curve, for the first or the last point: the spline goes on from it without a corner.
// It sends the command `spline`; the mathematics is in curves.rs. Ellipse, parabola and conic by numbers and clicks: tool.curves in forms_core.rs.
use crate::app::{dist, App, Mode, Tool};
use crate::curves::{spline, Spacing};

/// the key of the button (it has no letter)
pub(crate) const SPLINE_KEY: char = '\u{e045}';

/// the point under the mouse is taken as a smooth end (setting keys.smooth_end)
pub(crate) const SMOOTH_KEY: char = '\u{e0dd}';

/// how finely the curve is drawn (radians between two points)
#[allow(dead_code)] const STEP: f64 = cadaster_kernel::numbers::DEFAULT.angle.mesh_step.model_step;

impl App {
    fn spline_on(&self) -> bool {
        self.mode == Mode::Sketch && self.tool == Tool::Spline
    }

    /// the line of the open sketch that ends in p, and the direction a curve has that goes on from it (`arrives`: that runs into it)
    fn spline_beside(&self, p: [f64; 2], arrives: bool) -> Option<(usize, f64)> {
        (0..self.sketch_doc().line_count()).rev().find_map(|i| self.sketch_doc().goes_on(i, p, arrives).map(|a| (i, a)))
    }

    /// a click of the tool at the point p
    pub(crate) fn spline_click(&mut self, p: [f64; 2]) {
        self.spline_take(p, false);
    }

    fn spline_take(&mut self, p: [f64; 2], smoothly: bool) {
        if self.pending.len() >= 3 && dist(self.pending[0], p) < num!(length.same_point.model) {
            let cmd = format!("spline points{} closed", self.spline_points());
            return self.spline_done(&cmd);
        }
        if self.pending.last().is_some_and(|l| dist(*l, p) < num!(length.same_point.model)) {
            return;
        }
        let smooth = smoothly.then(|| self.spline_beside(p, !self.pending.is_empty()).map(|x| x.0)).flatten();
        if smoothly && smooth.is_none() {
            self.note = String::from("! here ends no line or curve that the spline could go on from without a corner; a click takes the point");
            return;
        }
        if self.pending.is_empty() {
            self.curve_ends = [smooth, None];
            self.pending.push(p);
            self.note = match smooth {
                Some(i) => format!("the spline goes on from line {i} without a corner; click its points"),
                None => String::from("click the next points; Enter ends it, a click on the first point closes it"),
            };
            return;
        }
        self.pending.push(p);
        if smooth.is_some() {
            // a smooth end is the last point
            self.curve_ends[1] = smooth;
            self.spline_end();
        }
    }

    fn spline_points(&self) -> String {
        self.pending.iter().map(|p| format!(" {} {}", p[0] + 0.0, p[1] + 0.0)).collect()
    }

    /// the open spline is finished as it stands
    pub(crate) fn spline_end(&mut self) {
        let mut cmd = format!("spline points{}", self.spline_points());
        for (word, end) in ["start_along", "end_along"].iter().zip(self.curve_ends) {
            if let Some(i) = end {
                cmd += &format!(" {word} line {i}");
            }
        }
        self.spline_done(&cmd);
    }

    // a spline that is refused stays on the mouse: another point may help
    fn spline_done(&mut self, cmd: &str) {
        if self.drawn_run(cmd) {
            self.pending.clear();
            self.curve_ends = [None; 2];
        }
    }

    /// Enter, Esc and Backspace of the tool. true: used
    pub(crate) fn spline_key(&mut self, c: char) -> bool {
        if self.spline_on() && c == SMOOTH_KEY {
            if let Some(p) = self.snap(self.mouse.0, self.mouse.1) {
                self.spline_take(p.map(|v| v + 0.0), true);
            }
            return true;
        }
        if !self.spline_on() || self.pending.is_empty() || !self.typed.is_empty() {
            return false;
        }
        match c {
            '\n' | '\x1b' if self.pending.len() >= 2 => {
                self.spline_end();
                // Esc always comes out of it
                if c == '\x1b' && !self.pending.is_empty() {
                    self.pending.clear();
                }
            }
            '\x1b' | '\x08' | 'z' | crate::chain::BACK_KEY => {
                self.pending.pop();
            }
            _ => return false,
        }
        true
    }

    /// the curve up to the mouse, for drawing: through the points taken and m
    pub(crate) fn spline_walk(&self, m: [f64; 2]) -> Vec<[f64; 2]> {
        let mut p = self.pending.clone();
        let closes = p.len() >= 3 && dist(p[0], m) < num!(length.same_point.model);
        if !closes && p.last().is_some_and(|l| dist(*l, m) > num!(length.same_point.model_find)) {
            p.push(m);
        }
        let start = self.curve_ends[0].and_then(|i| self.sketch_doc().goes_on(i, *p.first()?, false));
        match spline(&p, closes, [start.filter(|_| !closes), None], Spacing::Chord) {
            Ok(v) => v.iter().flat_map(|s| s.places(num!(angle.mesh_step.model_step)).into_iter().map(|t| s.at(t))).collect(),
            Err(_) => p,
        }
    }
}
