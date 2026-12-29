// The window's side of through.rs: a tool works on what is SELECTED, each where it lies; with nothing selected on the active row.
//   - the panel of a pull: its line, the preview through the rows, the outline at every place that will change (`through_paint`),
//     Add and Cut of a sketch that lies on no part
//   - fillet, chamfer, delete face: the selected part is the one they work on
//   - "Make a part of its own": the lines of the menus, and what the panel Copy shows before OK
use crate::app::{App, Pull};
use crate::doc::Op;
use crate::model::How;
use crate::project::Kind;
use crate::view::Canvas;

/// the line of the right-click menu of an instance, in the tree and in the view
pub(crate) const OWN: &str = "Make a part of its own";

impl App {
    /// the command of the open pull with these numbers. `rg`: the regions, `lean`: the sides with a lean of their own
    pub(crate) fn pull_line(&self, p: Pull, rg: &str, lean: &str) -> String {
        let st = p.stand.words();
        let angle = if p.angle == 0.0 { String::new() } else { format!(" angle {}", p.angle) };
        // (right through is a word of its own, no depth that happens to be enough)
        let through = p.op == Op::Cut && self.pui.proposal.through.is_some();
        let goes = if through { format!(" {}", crate::doc::THROUGH) } else { String::new() };
        match p.how {
            // the first body keeps the side in its height; on a face the word says it
            How::Pull if self.pull_first() && p.screw[0] != 0.0 => format!("extrude height {}{st} twist {}{rg}", p.h, p.screw[0]),
            How::Pull if self.pull_free && !lean.is_empty() => format!("extrude height {}{st}{angle}{lean}{rg}", p.h),
            // direct modeling: a sketch on its own gives new parts and stays
            How::Pull if self.pull_free => format!("make height {}{st}{angle}{rg}{}", p.h, if self.pull_rows.is_empty() { String::new() } else { format!(" sketches{}", self.pull_rows.iter().map(|n| format!(" {n}")).collect::<String>()) }),
            How::Pull if self.pull_first() => format!("extrude height {}{st}{angle}{lean}{rg}", p.h),
            How::Turn if p.screw[1] != 0.0 => format!("helix pitch {} turns {}", p.screw[0], p.screw[1]),
            How::Turn if p.op != Op::New => format!("revolve {}{rg}", p.op.word()),
            How::Pull if self.pui.proposal.anywhere => format!("extrude height {}{st} {} {}{goes}{angle}{lean}{rg}", p.h, p.op.word(), crate::doc::ANYWHERE),
            How::Pull if through => format!("extrude cut{goes}{angle}{lean}{rg}"),
            How::Pull => format!("extrude height {} {}{angle}{lean}{rg}", p.h.abs(), p.op.word()),
            How::Turn => format!("revolve{rg}"),
            How::Chamfer => format!("conecut angle {}", p.angle),
            How::Sheet => {
                let s = p.sheet.unwrap_or(self.sheet_of(self.set.n("sheet.default_thickness_mm"), false));
                let length = if self.doc().has_profile() { format!(" length {}", p.h) } else { String::new() };
                format!("{} thickness {} radius {} k {}{length}{}{rg}", if self.doc().has_profile() { "sheet.profile" } else { "sheet.plate" }, s.t, s.r, s.k, if s.flip { " flip" } else { "" })
            }
        }
    }

    // a pull with these numbers changes parts that are there (it makes no new one)
    fn pull_changes(&self, p: Pull) -> bool {
        self.project.sketch_open() && match p.how {
            How::Pull | How::Chamfer => !self.pull_first(),
            How::Turn => p.op != Op::New && p.screw[1] == 0.0,
            How::Sheet => false,
        }
    }

    /// the preview through the rows that are chosen. None: the old rule holds (the part the sketch lies on)
    pub(crate) fn preview_by_rows(&mut self, want: Pull) -> Option<Result<(), String>> {
        if !self.pull_changes(want) {
            return None;
        }
        self.project.selection = self.selected_labels();
        let rg = if self.region_tool() { self.doc().region_words() } else { String::new() };
        let lean = self.lean_text();
        let only = self.pui.proposal.rows.clone();
        // the old form first where it can say it; what it refuses may go with the word `anywhere`
        let straight = want.how == How::Pull;
        self.pui.proposal.anywhere = straight && !Self::pull_plainly(want);
        let mut tried = Ok(false);
        if !self.pui.proposal.anywhere {
            tried = self.preview_line(&self.pull_line(want, &rg, &lean), only.clone());
            if matches!(tried, Ok(false)) && straight {
                // (the part the sketch lies on: Project::preview shows it)
                let m = crate::doc::Make { h: want.h.abs(), op: want.op, how: want.how, angle: want.angle, screw: want.screw, sheet: want.sheet, anywhere: false, stand: want.stand, through: self.pui.proposal.through.is_some() };
                tried = self.project.preview(m).map(|_| true);
            }
        }
        if straight && (self.pui.proposal.anywhere || tried.is_err()) {
            self.pui.proposal.anywhere = true;
            let rows = only.clone().unwrap_or_else(|| self.project.pull_wants());
            let again = self.preview_line(&self.pull_line(want, &rg, &lean), Some(rows));
            tried = match (tried, again) {
                (_, Ok(b)) => Ok(b),
                // (where the sketch lies on no face the second answer is the one that says something)
                (Err(e), Err(_)) if !e.contains("does not lie on a flat face") => Err(e),
                (_, Err(e)) => Err(e),
            };
        }
        match tried {
            Ok(false) => None,
            Ok(true) => Some(Ok(())),
            Err(e) => {
                // the last numbers that worked are shown on
                self.project.cancel_preview();
                self.pui.proposal.anywhere = false;
                if let Some(p) = self.pull().filter(|p| self.pull_changes(*p) && (p.span() != 0.0 || p.how != How::Pull)) {
                    self.pui.proposal.anywhere = straight && !Self::pull_plainly(p);
                    let line = self.pull_line(p, &rg, &lean);
                    let rows = only.or_else(|| Some(self.project.pull_wants()).filter(|_| self.pui.proposal.anywhere));
                    let _ = self.preview_line(&line, rows);
                }
                Some(Err(e))
            }
        }
    }

    fn preview_line(&mut self, line: &str, rows: Option<Vec<usize>>) -> Result<bool, String> {
        match rows {
            Some(r) => self.project.preview_on(line, &r).map(|_| true),
            None => self.project.preview_through(line),
        }
    }

    /// the rows the open pull goes through; empty: it makes a part of its own
    pub(crate) fn pull_places(&self) -> Vec<usize> {
        match self.pull() {
            Some(p) if self.pull_changes(p) && self.pui.proposal.rows.is_some() => self.pui.proposal.rows.clone().unwrap_or_default(),
            Some(p) if self.pull_changes(p) => self.project.pull_rows_now().ok().flatten().or_else(|| self.pull_onto().map(|t| vec![t])).unwrap_or_default(),
            _ => vec![],
        }
    }

    /// what the open pull changes, for the note under the picture
    pub(crate) fn pull_says(&self) -> String {
        let rows = self.pull_places();
        match rows.iter().map(|&r| self.project.places_of_model(r).len()).sum::<usize>() {
            0 | 1 => String::new(),
            _ => format!("; changes {}", self.project.through_words(&rows)),
        }
    }

    /// other rows were selected while a pull is open: it is shown through them
    pub(crate) fn pull_follows(&mut self) {
        self.project.selection = self.selected_labels();
        let Some(p) = self.pull().filter(|p| self.pull_changes(*p)) else { return };
        let said = std::mem::take(&mut self.note);
        if self.pull_try(p) {
            self.note = said;
        }
    }

    /// the outline of what an open pull cuts or adds, at every place that will show it
    pub(crate) fn through_paint(&self, c: &mut Canvas) {
        let color = self.col("measure");
        let shift = self.pull().map_or(0.0, |p| p.stand.shift);
        for (a, b) in self.project.outlines_through(&self.pull_places(), shift) {
            let (a, b) = (self.view.at(&a, self.size.0, self.size.1), self.view.at(&b, self.size.0, self.size.1));
            c.line(a, b, color, None, true);
        }
    }

    /// fillet, chamfer and delete face name edges and faces by numbers of ONE part: that of the selection when there is one, else
    /// the active one. Err: the selection holds several models
    pub(crate) fn work_on_chosen(&mut self, cmd: &str) -> Result<(), String> {
        let w: Vec<&str> = cmd.split_whitespace().take(2).collect();
        let ours = matches!(w[..], ["fillet" | "chamfer"]) || matches!(w[..], ["fillet" | "chamfer", second] if second != "change" && second != "off") || matches!(w[..], ["deface", _] | ["delete", "face"]);
        if !ours || self.picks.iter().any(|i| *i >= self.project.nodes.len()) {
            return Ok(());
        }
        let rows: Vec<usize> = if self.picks.is_empty() { self.picked.into_iter().collect() } else { self.picks.clone() };
        let rows: Vec<usize> = rows.into_iter().filter(|&i| i < self.project.nodes.len() && self.project.is_place(i)).collect();
        let Some(&first) = rows.first() else { return Ok(()) };
        let h = self.project.owner(first);
        if let Some(&other) = rows.iter().find(|&&r| self.project.owner(r) != h) {
            return Err(format!("{}: {} and {} are selected and are two models; edges and faces have numbers of their own in each: select one of them", w[0], self.project.nodes[first].name, self.project.nodes[other].name));
        }
        if self.project.has_part() && self.project.owner(self.project.part) == h {
            return Ok(());
        }
        match self.run(&format!("activate row {}", self.project.name_of(first))) {
            true => Ok(()),
            false => Err(self.note.trim_start_matches("! ").to_string()),
        }
    }

    // ---- an instance becomes a part of its own

    /// does the menu of this row offer it
    pub(crate) fn may_own(&self, node: usize) -> bool {
        matches!(self.project.nodes[node].kind, Kind::Instance(_) | Kind::Sharer(_)) && self.project.own_rows(node).is_ok()
    }

    /// the line of the menu: the row that was clicked, or all selected instances when it is one of them
    pub(crate) fn own_do(&mut self, node: usize) {
        let mut rows: Vec<usize> = if self.picks.contains(&node) { self.picks.clone() } else { vec![node] };
        rows.retain(|&r| r == node || self.may_own(r));
        let names: Vec<String> = rows.iter().map(|&r| self.project.name_of(r)).collect();
        self.run(&format!("own row {}", names.join(" ")));
    }

    /// what an empty field of the panel stands for: the selected rows; in Make own the names the parts will get
    pub(crate) fn form_stands_for(&self, line: &str, word: &str, row: &str) -> Option<String> {
        if word == "row" {
            return Some(self.selected_labels().join(", ")).filter(|t| !t.is_empty());
        }
        if (line, word) != ("own", "name") {
            return None;
        }
        let rows: Vec<String> = if row.is_empty() { self.selected_labels() } else { vec![row.to_string()] };
        let mut names: Vec<String> = vec![];
        for i in rows.iter().filter_map(|r| self.project.find(r).ok()).filter_map(|i| self.project.own_rows(i).ok()).flatten() {
            names.push(self.project.own_label(i, &names).unwrap_or_else(|| self.project.nodes[i].name.clone()));
        }
        Some(names.join(", ")).filter(|t| !t.is_empty())
    }
}
