// what the window does around a command so that a first user is not surprised (0.0.91): the sketch that was pulled is closed,
// a part that was made is the active one and nothing is selected, no drawing tool stays on without a sketch.
use crate::app::{App, Tool};

/// the state a command found
pub(crate) struct Before {
    rows: usize,
    /// the active part, while it waits for its first body
    waiting: Option<usize>,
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
        Before { rows: self.project.nodes.len(), waiting: self.project.empty_part(), sketch: self.project.sketch_open() }
    }

    /// after a command of the window. A part that was made (a new row that is the active one, or the first body of the part that
    /// waited for it) is ACTIVE and not selected: whatever was selected is let go. A drawing tool goes off with the sketch it drew in
    pub(crate) fn after_command(&mut self, was: Before) {
        let now = self.project.nodes.len();
        let part = self.project.part;
        let new = now > was.rows && part >= was.rows && self.project.has_part() && self.project.is_place(part) && !self.project.is_sketch(part);
        let filled = was.waiting == Some(part) && self.project.empty_part().is_none();
        if new || filled {
            self.mv.made = None;
            self.select_nothing();
        }
        if was.sketch && !self.project.sketch_open() && draws(self.tool) {
            self.tool(Tool::Select);
        }
    }

    /// no row, face or edge is selected; the active part stays what it is
    pub(crate) fn select_nothing(&mut self) {
        (self.picked, self.face) = (None, None);
        self.picks.clear();
        self.chosen.faces.clear();
        self.pick_drop();
        self.project.selection.clear();
    }

    /// the tool a new or an empty project starts with (setting sketch.tool_at_start)
    pub(crate) fn first_tool(&self) -> Tool {
        if self.set.s("sketch.tool_at_start") == "rect" { Tool::Rect } else { Tool::Select }
    }
}
