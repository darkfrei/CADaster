// WHO TAKES A TYPED NUMBER when no panel and no field beside the mouse does (those come first: panels.rs, drawing.rs).
//
// A NUMBER NEVER PULLS BY ITSELF. It makes or changes a body only while a pull is on (Extrude, Revolve, Sheet ...: their panel takes the keys)
// or while the arrow of a face waits for it (moving.rs). Everywhere else the number belongs to the tool that is on; when that has no use for
// one, the digits are not collected and the line at the bottom says what takes a number.
use crate::app::{App, Mode, Sel, Tool};

const PULL_FIRST: &str = "a typed number pulls nothing by itself: press Extrude, Revolve or another pull first, then type the height";

impl App {
    /// may a digit be typed now; else what to do first
    pub(crate) fn number_taker(&self) -> Result<(), String> {
        if self.mode == Mode::Model {
            return Err(match () {
                () if !self.chosen.faces.is_empty() => String::from("a typed number moves no face by itself: click the arrow of the face, or right click it and take Pull, then type how far"),
                () if self.project.sketch_open() => String::from(PULL_FIRST),
                () => String::from("nothing that is on takes a number"),
            });
        }
        if let Some(what) = self.helper_waits() {
            return Err(format!("{what} first, no number belongs here yet"));
        }
        match (self.tool, self.sel) {
            // (the first point: X, Tab, Y)
            (Tool::Line | Tool::Rect | Tool::Circle | Tool::Hex | Tool::Parallel | Tool::Angle | Tool::TurnLine, _) => Ok(()),
            (Tool::Select, _) if self.helper_picked().is_some() => Ok(()),
            (Tool::Select, _) if self.helper_among() => Err(String::from("a number shifts one helper line: pick it alone, or press Move and type how far all of them go")),
            (Tool::Select, Sel::Circle(_) | Sel::Dia(_)) => Ok(()),
            // (a line that exists has no length to type: this program knows no sizes that hold, only shifts)
            (Tool::Select, Sel::Line(_) | Sel::Size(_)) => Err(String::from("a drawn line takes no typed length: drag it, or Move with a typed way; what hangs on it changes its size")),
            (Tool::Select, Sel::End(..)) => Err(String::from("a corner is picked, and it has no size: drag the corner, or Move with a typed way")),
            (Tool::Select, _) if self.project.sketch_open() => Err(String::from(PULL_FIRST)),
            (Tool::Spline | Tool::Mark, _) => Err(String::from("this tool takes points by clicks, no numbers")),
            _ => Err(String::from("nothing that is on takes a number")),
        }
    }

    /// a digit, a point or a minus that no panel and no field took
    pub(crate) fn number_key(&mut self, c: char) {
        match self.number_taker() {
            Err(why) => self.note = format!("! {why}"),
            // (a size has no sign; a way and an angle have)
            Ok(()) if c == '-' && (!self.typed.is_empty() || !(matches!(self.tool, Tool::TurnLine | Tool::Angle) || self.helper_among())) => {}
            Ok(()) => self.typed.push(c),
        }
    }

    /// what the number that is typed now is
    pub(crate) fn number_words(&self) -> String {
        match (self.tool, self.sel) {
            (Tool::Angle, _) => String::from("angle in degrees"),
            (Tool::Circle, _) if self.pending.is_empty() && self.way.circle == 0 => {
                format!("{} (Enter: every click sets a circle of it; Tab: it is the X of the center)", if self.circle_across() { "diameter" } else { "radius" })
            }
            (Tool::Line | Tool::Rect | Tool::Circle | Tool::Hex, _) => String::from("X of the first point (then Tab, its Y, Enter)"),
            (_, Sel::Circle(i) | Sel::Dia(i)) => format!("diameter of circle {i}"),
            _ => self.helper_typed_words().unwrap_or_default(),
        }
    }
}

#[cfg(test)]
#[path = "typed_number_tests.rs"]
mod tests;
