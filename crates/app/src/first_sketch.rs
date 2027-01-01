//! A NEW PROJECT BEGINS WITH AN EMPTY SKETCH on XY, as a row of the tree (setting start.first_sketch). The row and what
//! becomes of it: start_sketch.rs. Here: when the window puts it in, and what the view shows when it is gone
use crate::app::{App, Tool};

impl App {
    /// a new project of a person (the first start, New project): the starting sketch, when the setting wants it
    pub(crate) fn begin_new(&mut self) {
        if self.set.s("start.first_sketch") == "off" || self.building.is_some() || !self.project.can_begin() {
            return;
        }
        let (line, said) = (self.sketch_line("sketch xy"), std::mem::take(&mut self.note));
        let (from, logged) = (self.project.recipe().len(), self.project.logged.clone());
        if self.run_quiet(&line) {
            self.project.adopt_start(from);
            self.project.logged = logged;
        }
        self.note = said;
    }

    /// the full file: the untouched starting sketch is not in its picture and its bodies either
    pub(crate) fn full_bytes_saved(&mut self) -> Vec<u8> {
        if !self.project.start_untouched() {
            return self.full_bytes();
        }
        let kept = (std::mem::take(&mut self.project.nodes), std::mem::take(&mut self.project.placed), std::mem::replace(&mut self.project.open, usize::MAX));
        let bytes = self.full_bytes();
        (self.project.nodes, self.project.placed, self.project.open) = kept;
        bytes
    }

    /// a tool that puts something into a sketch is in hand: only then an empty project shows where that would lie
    pub(crate) fn drawing_tool(&self) -> bool {
        !matches!(self.tool, Tool::Select | Tool::Measure | Tool::MeasureAngle | Tool::Move)
    }

    /// the last row went: no drawing tool stays in hand, so the view is empty
    pub(crate) fn emptied(&mut self, deleted: bool) {
        if deleted && self.project.nodes.is_empty() {
            self.tool(Tool::Select);
        }
    }

    /// the number of rows that stay when something of its own comes in (the untouched starting sketch gives way to it)
    pub(crate) fn rows_that_stay(&self) -> usize {
        if self.project.start_untouched() { 0 } else { self.project.nodes.len() }
    }
}

#[cfg(test)]
#[path = "first_sketch_tests.rs"]
mod tests;
