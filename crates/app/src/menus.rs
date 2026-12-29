// functions that were reached only by a typed command before 0.0.77: their lines in the right-click menu of a row, their lists
// to choose from, and what their buttons do. All of it ends in ONE text command through App::run.
//   - Array, Make negative of ..., End negative
//   - Fix on a mark ..., Join to a mark ... (the marks are named points of sketches: tool Mark), Fix off, Join off
//   - STL of one row (in its own coordinates, or as it stands), STL of everything
//   - the up axis of the project, how a part alone is written to STL
//   - Revolve and Helix: the first pitch that can be built
use crate::app::{App, Mode, Tool};
use crate::filedialog::What;
use crate::project::Kind;

// ---------------------------------------------------------------- the keys of the buttons (they have no letters)
pub(crate) const NEGATIVE_KEY: char = '\u{e025}';
pub(crate) const NEGATIVE_OFF_KEY: char = '\u{e026}';
pub(crate) const STL_ALL_KEY: char = '\u{e027}';
pub(crate) const STL_POSE_KEY: char = '\u{e028}';
pub(crate) const UP_KEY: char = '\u{e029}';
pub(crate) const FIX_KEY: char = '\u{e02a}';
pub(crate) const JOIN_KEY: char = '\u{e02b}';
pub(crate) const SAVE_FULL_KEY: char = '\u{e02c}';

// ---------------------------------------------------------------- the lines of the menu
pub(crate) const ARRAY: &str = "Array (in a line, around an axis, on a helix, along an edge)";
pub(crate) const NEGATIVE: &str = "Make negative of ...";
pub(crate) const NEGATIVE_OFF: &str = "End negative";
pub(crate) const APPLY: &str = "Apply cuts (the tools are free then)";
pub(crate) const FIX: &str = "Fix on a mark ...";
pub(crate) const FIX_OFF: &str = "Fix off";
pub(crate) const JOIN: &str = "Join to a mark ...";
pub(crate) const JOIN_OFF: &str = "Join off";
pub(crate) const STL: &str = "Save STL";
pub(crate) const STL_PLACED: &str = "Save STL as it stands in the project";
pub(crate) const STL_ALL: &str = "Save STL of the whole project (one file)";

/// the short label of these lines and what they do (paint.rs, menu_words)
pub(crate) fn words(line: &str) -> Option<(&'static str, &'static str)> {
    Some(match line {
        ARRAY => ("Array ...", "repeat it in a line, a grid, around an axis, on a helix or along an edge; count and steps can be changed later"),
        NEGATIVE => ("Make negative of ..", "it takes material away from another part from now on and stays a row that can be moved, changed and repeated"),
        NEGATIVE_OFF => ("End negative", "it cuts nothing any more and is an ordinary part again; what it cut is whole again"),
        APPLY => ("Apply cuts", "its live cuts, fuses and commons become steps of the part; the tools can then be moved, changed or deleted and the part stays"),
        FIX => ("Fix on a mark ...", "its origin goes onto a named point of another part (tool Mark of the Sketch tab) and follows that part from then on"),
        FIX_OFF => ("Fix off", "it is free again and stays where it is"),
        JOIN => ("Join to a mark ...", "it is moved so that one of its marks lies on the axis through a mark of another part, and follows that part"),
        JOIN_OFF => ("Join off", "it is free again and stays where it is"),
        STL => ("Save STL", "for printing: this part alone in its own coordinates, upright as it was built (setting stl.pose)"),
        STL_PLACED => ("STL as it stands", "for printing: this part alone as it was moved and turned in the project"),
        STL_ALL => ("Save STL", "every shown part at its place in one STL file"),
        _ => return None,
    })
}

impl App {
    /// does a cut, fuse or common made in the window become a step of the part at once (setting cut.keeps)
    pub(crate) fn applies(&self) -> bool {
        self.set.s("cut.keeps").trim() != "live"
    }

    fn has_body(&self, i: usize) -> bool {
        !self.project.is_sketch(i) && self.part_of(i).is_some()
    }

    /// this row (or a member, or the parts in it) takes material away by its own shape now
    fn cuts_now(&self, i: usize) -> bool {
        self.project.nodes.iter().filter_map(|n| n.kind.part()).flat_map(|d| &d.combined).any(|c| c.0 == 'n' && self.project.at_label(&c.1).is_some_and(|t| t == i || self.project.source_of(t) == Some(i)))
    }

    /// every mark of the parts and of the sketches that lie in them: the row and the name of the mark
    fn marks_but(&self, but: Option<usize>) -> Vec<(usize, String)> {
        let mut out = vec![];
        for (i, n) in self.project.nodes.iter().enumerate().filter(|(i, _)| Some(*i) != but && !self.project.is_sketch(*i)) {
            if let Kind::Part(d) = &n.kind {
                out.extend(d.every_mark().into_iter().map(|m| (i, m)));
            }
        }
        out
    }

    /// the lines of a row for these functions; they stand before Rename in its menu
    pub(crate) fn more_lines(&self, node: usize) -> Vec<String> {
        let mut v: Vec<&str> = vec![];
        let n = &self.project.nodes[node];
        let (array, assembly) = (matches!(n.kind, Kind::Array(_)), matches!(n.kind, Kind::Assembly));
        let member = self.project.member_of(node).is_some();
        if self.project.is_sketch(node) {
            return vec![];
        }
        if !member && !array && (assembly || self.has_body(node)) {
            v.push(ARRAY);
        }
        let others = (0..self.project.nodes.len()).any(|i| i != node && matches!(self.project.nodes[i].kind, Kind::Part(_)) && self.has_body(i));
        if self.cuts_now(node) {
            v.push(NEGATIVE_OFF);
        } else if !member && others && (array || assembly || self.has_body(node)) {
            v.push(NEGATIVE);
        }
        if self.project.doc_at(self.project.owner(node)).is_some_and(|d| !d.combined.is_empty()) && !member && !array {
            v.push(APPLY);
        }
        if !array && !member {
            if n.fixed.is_some() {
                v.push(FIX_OFF);
            } else if !self.marks_but(Some(node)).is_empty() {
                v.push(FIX);
            }
            if !n.joined.is_empty() {
                v.push(JOIN_OFF);
            } else if matches!(&n.kind, Kind::Part(d) if !d.every_mark().is_empty()) && !self.marks_but(Some(node)).is_empty() {
                v.push(JOIN);
            }
        }
        if self.has_body(node) {
            v.extend([STL, STL_PLACED]);
        } else if array || assembly {
            v.push(STL);
        }
        v.into_iter().map(String::from).collect()
    }

    /// these lines in the menu of a row: before Rename
    pub(crate) fn put_more(&self, node: usize, v: &mut Vec<String>) {
        let at = v.iter().position(|l| l == "Rename").unwrap_or(v.len());
        v.splice(at..at, self.more_lines(node));
    }

    /// one of these lines was chosen. true: it was one of them
    pub(crate) fn more_do(&mut self, node: Option<usize>, what: &str) -> bool {
        if what == STL_ALL {
            self.stl_everything();
            return true;
        }
        let Some(n) = node.filter(|_| words(what).is_some()) else { return false };
        let name = self.project.name_of(n);
        match what {
            ARRAY => self.array_open(Some(n)),
            NEGATIVE => {
                (self.picked, self.picks) = (Some(n), vec![n]);
                self.negative_ask();
            }
            NEGATIVE_OFF => {
                self.run(&format!("negative row {name} off"));
            }
            APPLY => {
                self.run(&format!("apply row {name}"));
            }
            FIX => {
                (self.picked, self.picks) = (Some(n), vec![n]);
                self.fix_ask();
            }
            FIX_OFF => {
                self.run(&format!("fix row {name} off"));
            }
            JOIN => {
                (self.picked, self.picks) = (Some(n), vec![n]);
                self.join_ask();
            }
            JOIN_OFF => {
                self.run(&format!("join row {name} off"));
            }
            STL => {
                if !self.wants_file(What::SaveStl(Some(n))) {
                    self.save_stl_posed(Some(n), None, false, None);
                }
            }
            _ => {
                if !self.wants_file(What::SaveStlPlaced(Some(n))) {
                    self.save_stl_posed(Some(n), None, false, Some(true));
                }
            }
        }
        true
    }

    /// the key of one of the buttons. true: used
    pub(crate) fn more_key(&mut self, c: char) -> bool {
        match c {
            NEGATIVE_KEY => self.negative_ask(),
            NEGATIVE_OFF_KEY => {
                self.run("negative off");
            }
            STL_ALL_KEY => self.stl_everything(),
            STL_POSE_KEY => {
                let to = if self.stl_placed() { "own" } else { "project" };
                self.run(&format!("set stl.pose {to}"));
            }
            UP_KEY => {
                let to = if self.project.up == 'z' { 'y' } else { 'z' };
                self.run(&format!("up axis {to}"));
            }
            FIX_KEY => self.fix_ask(),
            JOIN_KEY => self.join_ask(),
            SAVE_FULL_KEY => {
                self.asking = Some(("save_full", String::new()));
                self.note = String::from("type a name for the full file (.cdg: the formula, the bodies and a picture) and press Enter (it goes into the folder projects beside the program)");
            }
            c if self.touch_start(c) => {}
            _ => return self.code_key(c),
        }
        true
    }

    // ---- lists to choose from

    /// which part the selected rows take material away from: two or more selected, the first is the part and the others cut it
    /// (as with Cut); one selected: a list of the other parts, or at once when there is only one
    pub(crate) fn negative_ask(&mut self) {
        let rows: Vec<usize> = if self.picks.is_empty() { self.picked.into_iter().collect() } else { self.picks.clone() };
        if rows.is_empty() {
            self.note = String::from("! select the body that is to take material away first (click it), or the part and then the body (Shift+click)");
            return;
        }
        if rows.len() >= 2 {
            let names: Vec<String> = rows[1..].iter().map(|i| self.project.name_of(*i)).collect();
            self.run(&format!("negative row {} of {}", names.join(" "), self.project.name_of(rows[0])));
            return;
        }
        // a tool of the part itself, sketches and members of arrays are no targets
        let own = self.project.owner(rows[0]);
        let mut parts: Vec<usize> = (0..self.project.nodes.len()).filter(|&i| matches!(self.project.nodes[i].kind, Kind::Part(_)) && i != rows[0] && i != own && self.has_body(i) && self.project.source_of(i).is_none_or(|a| a != rows[0])).collect();
        // the active part first
        parts.sort_by_key(|i| *i != self.project.part);
        match parts[..] {
            [] => self.note = String::from("! there is no other part with a body that could be cut"),
            [one] => self.negative_from(&self.project.nodes[one].name.clone()),
            _ => {
                self.note = format!("{}: choose the part it takes material away from", self.project.nodes[rows[0]].name);
                self.popup_open("negative_of", parts.iter().map(|i| self.project.nodes[*i].name.clone()).collect());
            }
        }
    }

    fn negative_from(&mut self, part: &str) {
        let Some(n) = self.picked.filter(|n| *n < self.project.nodes.len()) else { return };
        self.run(&format!("negative row {} of \"{part}\"", self.project.name_of(n)));
    }

    fn fix_ask(&mut self) {
        let Some(n) = self.picked.filter(|n| *n < self.project.nodes.len()) else {
            self.note = String::from("! select the row that is to be fixed first (a bolt, a part), then Fix");
            return;
        };
        if self.project.nodes[n].fixed.is_some() {
            self.run(&format!("fix row {} off", self.project.name_of(n)));
            return;
        }
        let marks = self.marks_but(Some(n));
        if marks.is_empty() {
            self.note = String::from("! no other part has a mark: put one with the tool Mark into its sketch before it is pulled (Sketch tab)");
            return;
        }
        self.note = format!("{}: choose the mark its origin goes onto", self.project.nodes[n].name);
        let at = |f: &str| marks.iter().map(|(i, m)| format!("{}: {m}{f}", self.project.nodes[*i].name)).collect::<Vec<_>>();
        let items = [at(""), at("  (turned over)")].concat();
        self.popup_open("fix_on", items);
    }

    fn join_ask(&mut self) {
        let Some(n) = self.picked.filter(|n| *n < self.project.nodes.len()) else {
            self.note = String::from("! select the part that is to move first, then Join");
            return;
        };
        if !self.project.nodes[n].joined.is_empty() {
            self.run(&format!("join row {} off", self.project.name_of(n)));
            return;
        }
        let own = self.project.nodes[self.project.owner(n)].kind.part().map(|d| d.every_mark()).unwrap_or_default();
        let marks = self.marks_but(Some(n));
        if own.is_empty() || marks.is_empty() {
            self.note = format!("! {}: put marks with the tool Mark into the sketches of both parts before they are pulled (Sketch tab)", if own.is_empty() { format!("{} has no mark", self.project.nodes[n].name) } else { String::from("no other part has a mark") });
            return;
        }
        self.note = format!("{}: choose its mark and the mark it goes onto", self.project.nodes[n].name);
        let items = own.iter().flat_map(|o| marks.iter().map(move |(i, m)| (o, i, m))).map(|(o, i, m)| format!("{o} -> {}: {m}", self.project.nodes[*i].name)).collect();
        self.popup_open("join_to", items);
    }

    /// a line of one of these lists. true: it was one of them
    pub(crate) fn more_picked(&mut self, kind: &str, item: &str) -> bool {
        if self.form_picked(kind, item) {
            return true;
        }
        let row = self.picked.filter(|n| *n < self.project.nodes.len()).map(|n| self.project.name_of(n));
        match (kind, row) {
            ("macro", _) => {
                self.run(&format!("macro {item}"));
            }
            ("negative_of", _) => self.negative_from(item),
            ("fix_on", Some(row)) => {
                let (item, flip) = item.strip_suffix("  (turned over)").map_or((item, ""), |i| (i, " flip"));
                if let Some((part, mark)) = item.rsplit_once(": ") {
                    self.run(&format!("fix row {row} on \"{part}\" mark \"{mark}\"{flip}"));
                }
            }
            ("join_to", Some(row)) => {
                if let Some((own, (part, mark))) = item.split_once(" -> ").and_then(|(o, r)| Some((o, r.rsplit_once(": ")?))) {
                    self.run(&format!("join row {row} mark \"{own}\" to \"{part}\" to_mark \"{mark}\""));
                }
            }
            _ => return false,
        }
        true
    }

    /// Fix and Join need something selected
    pub(crate) fn marks_there(&self) -> Result<(), &'static str> {
        crate::ribbon_more::selected(self)
    }

    // ---- helix

    /// a pitch the outline of the open sketch can climb with: higher than the outline (else the screw runs into itself), a
    /// quarter more, in steps of 0.5
    pub(crate) fn helix_pitch(&self) -> f64 {
        let d = self.doc();
        let ends = (0..d.line_count()).filter(|i| d.line_state(*i) == 0).flat_map(|i| [d.line(i).0, d.line(i).1]);
        let (lo, hi) = ends.fold((f64::MAX, f64::MIN), |m, q| (m.0.min(q[1]), m.1.max(q[1])));
        let high = if hi > lo { hi - lo } else { 0.0 };
        ((high * 1.25 / 0.5).ceil() * 0.5).max(0.5)
    }

    /// the 3D view with the tool Select, for a panel that picks faces or edges
    pub(crate) fn pick_in_view(&mut self) {
        (self.mode, self.menu) = (Mode::Model, None);
        self.tool(Tool::Select);
    }
}
