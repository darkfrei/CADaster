// Small things of the window that have no file of their own: the four switches of View > Show, what an export says first about a threaded standard part, and the notice box.
use crate::app::{App, Mode, Sel, Tool};
use crate::project::Kind;
use crate::view::Canvas;

pub(crate) const SHOW_AXES: &str = "view.show_axes";
pub(crate) const SHOW_SIZES: &str = "view.show_sizes";
pub(crate) const SHOW_SKETCHES: &str = "view.show_sketches";
pub(crate) const SHOW_AUX: &str = "view.show_aux";

/// the keys of the four buttons, the setting each one switches and what the answer calls it
const SWITCHES: [(char, &str, &str); 4] = [
    ('\u{e0d4}', SHOW_AXES, "the axes of the world"),
    ('\u{e0d5}', SHOW_SIZES, "the sizes of sketches"),
    ('\u{e0d6}', SHOW_SKETCHES, "the sketches among the bodies"),
    ('\u{e0d7}', SHOW_AUX, "the auxiliary and helper lines"),
];

impl App {
    /// is what this setting switches drawn (everything is unless it says off)
    pub(crate) fn shows(&self, key: &str) -> bool {
        self.set.s(key) != "off"
    }

    /// a sketch that a part was pulled from and that is not drawn for that reason (setting sketch.hide_after_pull)
    pub(crate) fn hidden_used(&self, i: usize) -> bool {
        self.set.s("sketch.hide_after_pull") == "on" && self.project.sketch_used(i)
    }

    /// a used sketch is only looked at: in the 3d mode a face or an edge of a body under the mouse is taken, not its lines
    /// (they lie on the edges of what was pulled from them); chosen as a row, or away from the bodies, it is taken as any other
    pub(crate) fn gives_way(&self, sketch: usize, sx: f64, sy: f64) -> bool {
        self.mode == Mode::Model && self.project.sketch_used(sketch) && !self.is_chosen(sketch) && (self.pick_front(sx, sy).is_some() || self.pick_edge(sx, sy).is_some())
    }

    /// the open sketch is still worked on (Fit boxes its drawing beside a panel): not one that a part was pulled from and that is
    /// only looked at
    pub(crate) fn sketch_at_work(&self) -> bool {
        self.open_sketch_seen() && (!self.project.sketch_used(self.project.open) || self.mode == Mode::Sketch || self.pull().is_some())
    }

    /// the open sketch is drawn and can be clicked: always while it is drawn in or pulled
    pub(crate) fn open_sketch_seen(&self) -> bool {
        (self.shows(SHOW_SKETCHES) && !self.hidden_used(self.project.open)) || self.mode == Mode::Sketch || self.pull().is_some()
    }

    /// a line or circle of the open sketch that is not drawn because it is auxiliary and those are off
    pub(crate) fn hidden_aux(&self, what: Sel) -> bool {
        !self.shows(SHOW_AUX)
            && match what {
                Sel::Line(i) | Sel::End(i, _) | Sel::Size(i) => self.sketch_doc().line_aux(i),
                Sel::Circle(i) | Sel::Dia(i) => self.sketch_doc().circle_aux(i),
                Sel::Helper(_) => true,
                Sel::None => false,
            }
    }

    /// the lines of the open sketch that are there and not hidden, and its circles
    pub(crate) fn lines_seen(&self) -> Vec<usize> {
        self.sketch_doc().lines_there().filter(|&i| !self.hidden_aux(Sel::Line(i))).collect()
    }

    pub(crate) fn circles_seen(&self) -> Vec<usize> {
        self.sketch_doc().circles_there().filter(|&i| !self.hidden_aux(Sel::Circle(i))).collect()
    }

    /// the key of one of the four buttons. false: not one of them
    pub(crate) fn show_key(&mut self, c: char) -> bool {
        let Some(&(_, key, what)) = SWITCHES.iter().find(|s| s.0 == c) else { return false };
        let on = !self.shows(key);
        self.note = format!("{what}: {} (set {key} {})", if on { "shown" } else { "hidden" }, if on { "off hides them" } else { "on shows them" });
        self.keep_switch(key, on);
        // (what cannot be seen is not left selected: Delete would take it)
        if !on && (key == SHOW_AUX || key == SHOW_SKETCHES) {
            (self.sel, self.sel_more) = (Sel::None, vec![]);
        }
        true
    }

    /// after a STEP or STL file was written (`node` None: the whole project): when a threaded standard part is among the rows,
    /// the answer starts with what became of its thread, and a notice says it too
    pub(crate) fn say_thread(&mut self, node: Option<usize>, stl: bool) {
        if self.note.starts_with('!') {
            return;
        }
        let rows: Vec<usize> = match node {
            Some(n) if matches!(self.project.nodes[n].kind, Kind::Part(_) | Kind::Instance(_) | Kind::Sharer(_)) => vec![n],
            _ => {
                let without = self.not_exported();
                let all = match node {
                    Some(n) => self.project.parts_in(n),
                    None => (0..self.project.nodes.len()).collect(),
                };
                all.into_iter().filter(|&i| matches!(self.project.nodes[i].kind, Kind::Part(_) | Kind::Instance(_) | Kind::Sharer(_)) && self.project.visible(i) && !without.contains(&i)).collect()
            }
        };
        // the threaded standard parts, and those of them the thread can still be made of
        let (mut threaded, mut real) = (0, 0);
        for i in rows {
            let Kind::Part(d) = &self.project.nodes[self.project.owner(i)].kind else { continue };
            if d.part.is_some() && d.print.is_some() {
                threaded += 1;
                real += usize::from(d.untouched());
            }
        }
        if threaded == 0 {
            return;
        }
        let parts = |n: usize| format!("{n} part{}", if n == 1 { "" } else { "s" });
        let said = match (stl, self.set.n("stl.fastener_threads") != 0.0) {
            (false, _) => format!("the thread is NOT written: STEP gets the smooth bolt or nut ({}); save STL to print the thread", parts(threaded)),
            (true, false) => format!("the thread is NOT written: stl.fastener_threads is 0 ({}); set stl.fastener_threads 1 and save again", parts(threaded)),
            (true, true) if real == 0 => format!("the thread is NOT written: {} changed by a cut or a mirror, written smooth", parts(threaded)),
            (true, true) if real < threaded => format!("real thread written: {}; NOT written: {} changed by a cut or a mirror", parts(real), parts(threaded - real)),
            (true, true) => format!("real thread written: {}", parts(real)),
        };
        self.note = format!("{said}. {}", self.note);
        self.notice = said;
    }

    /// the notice box in the middle of the upper half of the view, until the next click or key
    pub(crate) fn notice_paint(&self, c: &mut Canvas) {
        if self.notice.is_empty() {
            return;
        }
        let wide = self.size.0 as f64;
        let mut lines = crate::letters::lines(&self.notice, (wide - 100.0).clamp(160.0, 520.0));
        lines.push(String::from("(a click or a key closes this)"));
        let w = crate::letters::widest(lines.iter()) + 40.0;
        let h = lines.len() as f64 * 20.0 + 24.0;
        let (x, y) = (((wide - w) / 2.0).max(4.0).floor(), (self.size.1 as f64 * 0.3).floor());
        self.window_framed(c, (x, y, w, h), 0.0, self.col("warning"));
        for (k, l) in lines.iter().enumerate() {
            let color = if k + 1 == lines.len() { "text_dim" } else { "text" };
            c.letters(x as isize + 20, y as isize + 12 + 20 * k as isize, l, self.col(color));
        }
    }
}

// MARKS THAT STAY, AND SKETCHES THAT HAVE DONE THEIR WORK
impl crate::project::Project {
    /// a pull from the open sketch; the sketch is marked as used (the eye of its folder "Sketches", which a sketch row has
    /// no other use for: it has none inside; so it is kept in the files and undone like the rest)
    pub(crate) fn pull_used(&mut self, w: &[&str], cmd: &str) -> Result<String, String> {
        let sketch = self.open;
        let said = self.pull(w, cmd)?;
        self.nodes[sketch].folder = false;
        Ok(said)
    }

    /// a sketch that a part was pulled from
    pub(crate) fn sketch_used(&self, i: usize) -> bool {
        i < self.nodes.len() && self.is_sketch(i) && !self.nodes[i].folder
    }

    /// `show` and `hide` of a row; `show row <sketch>` also draws a used sketch again
    pub(crate) fn show_row(&mut self, i: usize, on: bool) {
        if on && self.is_sketch(i) {
            self.nodes[i].folder = true;
        }
        self.nodes[i].shown = on;
    }
}

impl App {
    /// the tool changes: what Measure drew goes with it
    pub(crate) fn measure_left(&mut self, to: Tool) {
        if matches!(self.tool, Tool::Measure | Tool::MeasureAngle) && to != self.tool {
            self.measured = None;
            self.angle_clear(true);
        }
    }

    /// a panel closes: a measure panel takes its lines and labels with it
    pub(crate) fn measure_drawn_off(&mut self) {
        if self.filling().is_some_and(|f| f.tool.help.starts_with("measure")) {
            self.measured = None;
            self.angle_clear(true);
        }
    }

    /// a command made the model another one: what lay under the mouse may be anywhere now. Its mark and label go until the
    /// mouse moves (`lines`: how long the recipe was before)
    pub(crate) fn hover_stale(&mut self, lines: usize) {
        if self.project.recipe().len() != lines {
            (self.hover, self.hover_edge, self.hover_sel) = (None, None, Sel::None);
        }
    }
}

#[cfg(test)]
#[path = "mends_tests.rs"]
mod tests;
