// THE REFERENCE OF "PARALLEL": the line the parallels refer to is the one that was clicked LAST. While the tool is open a click on a
// line (drawn, helper, origin, straight edge of a body) takes that one; a click on no line is a point of the next parallel. A point
// that is caught off the reference (an end, a crossing, a corner ..) is a point also where a line runs through it; so is every
// click while a distance is typed. Esc lets the
// line go, Esc again closes the tool. The reference is lit, and the words beside the mouse name it.
use crate::app::{dist, App, Mode, Tool};
use crate::catching::Caught;
use crate::doc::{off_from, HelperLine};
use crate::view::Canvas;

impl App {
    /// the parallel tool is open and has its line
    fn parallel_has_base(&self) -> Option<HelperLine> {
        self.base.filter(|_| self.tool == Tool::Parallel && self.mode == Mode::Sketch)
    }

    /// the line a click here would take in place of the reference (the reference itself too). None: the click is a point
    fn parallel_line_at(&self, sx: f64, sy: f64) -> Option<(HelperLine, Option<String>)> {
        let base = self.parallel_has_base()?;
        // (with a distance typed the click says the side of it, on a line too. Ctrl and Shift ask for the middle of a thing: a point)
        if !self.typed.is_empty() || self.draw_typed() || self.middle_held() {
            return None;
        }
        // (the middle of a line is where one clicks to take it, so it does not count here)
        let point = matches!(self.catch(sx, sy), Some((p, Caught::End | Caught::Corner | Caught::Centre | Caught::Crossing | Caught::Origin | Caught::Quarter)) if off_from(base, p).abs() > num!(length.same_point.model));
        if point {
            return None;
        }
        self.line_to_take(sx, sy)
    }

    // the same endless line, whichever of its points and ways it is told by
    fn same_line(a: HelperLine, b: HelperLine) -> bool {
        let near = num!(length.same_point.model);
        off_from(a, b.0).abs() <= near && off_from(a, [0, 1].map(|k| b.0[k] + b.1[k])).abs() <= near
    }

    /// a click of the tool that has its line already. false: it was not on a line
    pub(crate) fn parallel_retake(&mut self, sx: f64, sy: f64) -> bool {
        if self.parallel_line_at(sx, sy).is_none() {
            return false;
        }
        self.base_click(sx, sy);
        true
    }

    /// Esc with a line taken: the line is let go, the tool stays
    pub(crate) fn parallel_let_go(&mut self) -> bool {
        if self.parallel_has_base().is_none() {
            return false;
        }
        (self.base, self.way.edge, self.way.edge_down) = (None, None, false);
        self.draw = Default::default();
        self.note = String::from("no line now: click the line the parallels refer to; Esc again ends the tool");
        true
    }

    // the drawn line that lies as this one
    fn drawn_as(&self, l: HelperLine) -> Option<usize> {
        let d = self.sketch_doc();
        self.lines_seen().into_iter().find(|&i| {
            let (a, b) = d.line(i);
            let long = dist(a, b);
            d.is_straight(i) && long > num!(length.same_point.model) && Self::same_line(l, (a, [(b[0] - a[0]) / long, (b[1] - a[1]) / long]))
        })
    }

    /// what a line is called beside the mouse
    pub(crate) fn line_name(&self, l: HelperLine, edge: Option<&str>) -> String {
        if let Some(e) = edge {
            return e.to_string();
        }
        if let Some(i) = self.drawn_as(l) {
            return format!("line {i}");
        }
        let near = num!(length.same_point.model);
        let found = self.helpers_seen().into_iter().find(|h| Self::same_line(h.1, l));
        match found {
            Some((_, h)) if off_from(h, [0.0; 2]).abs() <= near && h.1[1].abs() <= near => String::from("the level origin line"),
            Some((_, h)) if off_from(h, [0.0; 2]).abs() <= near && h.1[0].abs() <= near => String::from("the upright origin line"),
            Some((Some(n), _)) => format!("helper line {n}"),
            _ => String::from("the line"),
        }
    }

    /// the reference named, while a parallel hangs on the mouse (an edge is named with its distance: construction.rs)
    pub(crate) fn parallel_of(&self) -> Option<String> {
        let l = self.parallel_has_base().filter(|_| self.way.edge.is_none())?;
        Some(format!("parallel of {}", self.line_name(l, None)))
    }

    /// the mouse is on ANOTHER line: it is lit and named, and no parallel hangs on the mouse. false: not so
    pub(crate) fn parallel_offer(&self, c: &mut Canvas) -> bool {
        let Some((l, edge)) = self.parallel_line_at(self.mouse.0, self.mouse.1) else { return false };
        if self.base.is_some_and(|b| Self::same_line(b, l)) {
            return false;
        }
        let col = self.col("hover_edge");
        self.line_lit(c, l, col);
        let said = format!("click: parallels of {}", self.line_name(l, edge.as_deref()));
        c.text(self.mouse.0 as isize + 14, self.mouse.1 as isize - 24, &said, col);
        true
    }

    // a drawn line thick as far as it goes, any other endless
    fn line_lit(&self, c: &mut Canvas, l: HelperLine, color: u32) {
        match self.drawn_as(l).filter(|_| self.way.edge.is_none()) {
            Some(i) => self.chain(c, &self.sketch_doc().line_points(i), color, true),
            // (an edge of a body may lie outside the frame of the sketch: it is lit as far as the window goes)
            None if self.way.edge.is_some() => {
                let far = 2.0 * (self.size.0 + self.size.1) as f64 / self.view.scale(self.size.0, self.size.1).max(num!(guard.division.window));
                self.dash_chain(c, &[-far, far].map(|t| [l.0[0] + l.1[0] * t, l.0[1] + l.1[1] * t]), color, false, true)
            }
            None => self.dash_chain(c, &self.helper_run(&l), color, false, true),
        }
    }

    /// the reference, lit while the tool is open
    pub(crate) fn parallel_base_paint(&self, c: &mut Canvas) {
        if let Some(l) = self.parallel_has_base() {
            self.line_lit(c, l, self.col("selected"));
        }
    }
}

#[cfg(test)]
#[path = "parallel_ref_tests.rs"]
mod tests;
