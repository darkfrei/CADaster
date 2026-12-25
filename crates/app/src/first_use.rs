// what the window does around a command so that a first user is not surprised (0.0.91): the sketch that was pulled is closed,
// what was made is selected, no drawing tool stays on without a sketch.
use crate::app::{App, Tool};

/// the state a command found
pub(crate) struct Before {
    rows: usize,
    selection: bool,
    sketch: bool,
}

/// the tools that draw into a sketch
fn draws(t: Tool) -> bool {
    matches!(t, Tool::Rect | Tool::Circle | Tool::Line | Tool::Hex | Tool::Parallel | Tool::Square | Tool::Angle | Tool::Mark)
}

impl App {
    /// an accepted pull of the window closes its sketch (setting sketch.after_pull; it stays in the tree). The step is
    /// `activate row <the part>`, a line of the log that `undo` takes back together with the pull
    pub(crate) fn close_pulled(&mut self) {
        if self.set.s("sketch.after_pull") == "stay" || !self.project.sketch_open() || !self.project.has_part() || self.note.starts_with('!') {
            return;
        }
        let said = std::mem::take(&mut self.note);
        self.run(&format!("activate row {}", self.project.name_of(self.project.part)));
        self.note = said;
    }

    pub(crate) fn before_command(&self) -> Before {
        Before { rows: self.project.nodes.len(), selection: !self.selected_labels().is_empty(), sketch: self.project.sketch_open() }
    }

    /// after a command of the window. A new part that is the active one takes the place of the old selection (with nothing
    /// selected nothing is: the commands then act on the active part, which is the new one). A drawing tool goes off with the sketch it drew in
    pub(crate) fn after_command(&mut self, was: Before) {
        let now = self.project.nodes.len();
        let part = self.project.part;
        if now > was.rows && self.project.has_part() && part >= was.rows && was.selection {
            let new: Vec<usize> = (was.rows..now).filter(|&i| self.project.is_place(i) && !self.project.is_sketch(i)).collect();
            if new.contains(&part) {
                self.forget();
                (self.picked, self.picks) = (Some(part), new);
                self.project.selection = self.selected_labels();
            }
        }
        if was.sketch && !self.project.sketch_open() && draws(self.tool) {
            self.tool(Tool::Select);
        }
    }

    /// the tool a new or an empty project starts with (setting sketch.tool_at_start)
    pub(crate) fn first_tool(&self) -> Tool {
        if self.set.s("sketch.tool_at_start") == "rect" { Tool::Rect } else { Tool::Select }
    }
}
