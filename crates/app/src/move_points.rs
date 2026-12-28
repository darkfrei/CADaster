// the way "2 points" of the tool Move with pieces of a sketch: a click where the shift starts, a click where that point arrives. Both catch as
// a drawn point does (ends, centres, middles, helper lines); a line shows the way. One command: `movepiece ... from <x> <y> to <x> <y>`.
use crate::app::{App, Sel};
use crate::catching::Caught;
use crate::doc::short;
use crate::view::Canvas;

type P = [f64; 2];

pub(crate) const MENU_POINTS: &str = "Move from point to point";

impl App {
    /// does a click give a point now (and not a piece)
    pub(crate) fn move_two(&self) -> bool {
        self.mv.two.is_some() && self.move_pieces().is_some()
    }

    /// the button of the panel, and the menu of a piece
    pub(crate) fn move_two_set(&mut self, on: bool) {
        self.typed.clear();
        self.mv.axis = None;
        self.mv.two = on.then_some(None);
        self.note = String::from(if on { "click the point to start from (an end, a centre, any point)" } else { "drag an arrow, or type how far it goes" });
    }

    /// where the shift starts, where it goes with the mouse as it stands, and what that point caught
    pub(crate) fn move_two_way(&self) -> Option<(P, P, Caught)> {
        let from = self.mv.two.flatten().filter(|_| self.move_two())?;
        let (to, what) = self.catch(self.mouse.0, self.mouse.1)?;
        Some((from, to, what))
    }

    /// a click in the view. false: this way is not on, or Ctrl + click takes one more piece
    pub(crate) fn move_two_click(&mut self, sx: f64, sy: f64) -> bool {
        if !self.move_two() || (self.ctrl && self.pick_piece(sx, sy) != Sel::None) {
            return false;
        }
        let Some(p) = self.catch(sx, sy).map(|c| c.0.map(|v| v + 0.0)) else {
            self.note = String::from("! the sketch plane is seen from its edge: turn the view first");
            return true;
        };
        match self.mv.two.flatten() {
            None => {
                self.mv.two = Some(Some(p));
                self.note = format!("from {} {}: now click the point it arrives at; Esc: another start", short(p[0]), short(p[1]));
            }
            Some(from) if from == p => self.note = String::from("! that is the point it starts from: click where it arrives"),
            Some(from) => {
                if self.move_two_run(from, p) {
                    self.mv.two = Some(None);
                    self.note += "; click the next point to start from, or Enter: done";
                }
            }
        }
        true
    }

    /// Esc and a right click let the start go first. true: there was one
    pub(crate) fn move_two_back(&mut self) -> bool {
        let had = self.move_two() && self.mv.two.flatten().is_some();
        if had {
            self.move_two_set(true);
        }
        had
    }

    /// the way as a line from start to arrival; before the first click the point the mouse has caught
    pub(crate) fn move_two_paint(&self, c: &mut Canvas) {
        if !self.move_two() || self.in_panel(self.mouse.0, self.mouse.1) || crate::panels::over(self, self.mouse.0, self.mouse.1) {
            return;
        }
        let Some((to, what)) = self.catch(self.mouse.0, self.mouse.1) else { return };
        let color = self.col("preview");
        let dot = |c: &mut Canvas, p: P| {
            let q = self.px(p);
            c.rect(q[0] - 3.0, q[1] - 3.0, 6.0, 6.0, color);
        };
        dot(c, to);
        let word = if what == Caught::Crossing { self.crossing_words(to) } else { what.word().to_string() };
        let said = match self.move_two_way() {
            Some((from, ..)) => {
                dot(c, from);
                c.line(self.px(from), self.px(to), color, None, false);
                format!("dX {}  dY {}  {}", short(to[0] - from[0]), short(to[1] - from[1]), word)
            }
            None => format!("X {}  Y {}  {}", short(to[0]), short(to[1]), word),
        };
        c.text(self.mouse.0 as isize + 14, self.mouse.1 as isize - 24, said.trim_end(), self.col("hover_edge"));
    }
}
