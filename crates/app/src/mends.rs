// Small things of the window that have no file of their own: the four switches of View > Show, Delete for the lines and
// circles of the open sketch, what an export says first about a threaded standard part, and the notice box.
use crate::app::{App, Mode, Sel};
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

    /// the open sketch is drawn and can be clicked: always while it is drawn in or pulled
    pub(crate) fn open_sketch_seen(&self) -> bool {
        self.shows(SHOW_SKETCHES) || self.mode == Mode::Sketch || self.pull().is_some()
    }

    /// a line or circle of the open sketch that is not drawn because it is auxiliary and those are off
    pub(crate) fn hidden_aux(&self, what: Sel) -> bool {
        !self.shows(SHOW_AUX)
            && match what {
                Sel::Line(i) => self.sketch_doc().line_aux(i),
                Sel::Circle(i) => self.sketch_doc().circle_aux(i),
                Sel::None => false,
            }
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

    /// the key Delete (and the scissors) on what is selected in the open sketch. false: nothing is
    pub(crate) fn delete_drawn(&mut self) -> bool {
        if self.mode != Mode::Sketch || !self.project.sketch_open() || !self.project.visible(self.project.open) {
            return false;
        }
        let (mut lines, mut circles) = (vec![], vec![]);
        for t in self.selected_things() {
            match t {
                Sel::Line(i) if i < self.sketch_doc().line_count() => lines.push(i),
                Sel::Circle(i) if i < self.sketch_doc().circle_count() => circles.push(i),
                _ => {}
            }
        }
        if lines.is_empty() && circles.is_empty() {
            return false;
        }
        let mut cmd = String::from("delete");
        for (word, mut list) in [("line", lines), ("circle", circles)] {
            list.sort_unstable();
            if !list.is_empty() {
                cmd += &format!(" {word}");
                list.iter().for_each(|i| cmd += &format!(" {i}"));
            }
        }
        // (the numbers move: what was selected by number is let go)
        if self.run(&cmd) {
            (self.sel, self.sel_more) = (Sel::None, vec![]);
            self.typed.clear();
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

#[cfg(test)]
#[path = "mends_tests.rs"]
mod tests;
