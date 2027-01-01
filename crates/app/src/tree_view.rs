// What the tree at the left SHOWS: the rows of the project, and lines that are only views of them.
//
//   Sketch.1
//   Bolt M8x30  x 4  8.8, steel          a FOLDER: every instance of one part (tree.group = part) or of one body (body)
//     model 1  3021.3 mm3                the BODY, one level inside its part
//     Bolt M8x30.1 ...                   its instances
//     Array.1  200 x                     an array is one row in the folder of what it repeats
//   Cover.1                              a part that stands once needs no folder; its body is inside it when it is unfolded
//
// A folder is no object: nothing is moved into it or out of it. Its eye, a click on it and the lines of its menu act on all
// rows it holds. The order is that of the owner: sketches first, then everything by name. The rows themselves, their
// order without folders and the folders "Sketches" come from Project::tree.
use crate::app::{App, On};
use crate::project::{natural, Kind};

/// what a line of the tree is
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum What {
    Row,
    /// the folder "Sketches" of the row
    Sketches,
    /// all instances of the part (or body) with this number that lie in the same assembly; the row is the first of them
    Folder(usize),
    /// the body of the row
    Body,
}

/// a line of the tree
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Line {
    pub depth: usize,
    pub row: usize,
    pub what: What,
}

/// the lines of the menu of a folder
pub(crate) const HIDE: &str = "Hide all of them";
pub(crate) const SHOW: &str = "Show all of them";
pub(crate) const FOLD: &str = "Fold or unfold";
pub(crate) const REMOVE: &str = "Delete all of them";

/// by what the rows are laid together
#[derive(Clone, Copy, PartialEq)]
enum Group {
    Part,
    Body,
    Off,
}

impl App {
    fn group(&self) -> Group {
        match self.set.s("tree.group").trim() {
            "body" => Group::Body,
            "off" => Group::Off,
            _ => Group::Part,
        }
    }

    /// the row that stands for the part of this one: an array gives what it repeats; None: an assembly, a sketch
    fn place_of(&self, row: usize) -> Option<usize> {
        let mut at = row;
        while let Kind::Array(a) = &self.project.nodes[at].kind {
            at = self.project.at_label(&a.source)?;
        }
        self.project.is_place(at).then_some(at)
    }

    /// the number of the part or body a row belongs to
    fn group_of(&self, row: usize) -> Option<usize> {
        let item = self.project.item_of(self.place_of(row)?)?;
        Some(if self.group() == Group::Body { item.body } else { item.number })
    }

    /// how many times what the row holds stands there: an array counts its members
    fn stands(&self, row: usize) -> usize {
        match &self.project.nodes[row].kind {
            Kind::Array(a) => a.members() * self.project.at_label(&a.source).map_or(1, |s| self.stands(s)),
            _ => 1,
        }
    }

    /// the lines under "Project", from top to bottom
    pub(crate) fn rows(&self) -> Vec<Line> {
        if self.group() == Group::Off {
            return self.project.tree().into_iter().map(|(depth, row, folder)| Line { depth, row, what: if folder { What::Sketches } else { What::Row } }).collect();
        }
        let mut out = vec![];
        self.lines_in(None, 0, false, &mut out);
        out
    }

    // `plain`: inside an array: its members, not laid together again
    fn lines_in(&self, parent: Option<usize>, depth: usize, plain: bool, out: &mut Vec<Line>) {
        let p = &self.project;
        let key = |i: usize| {
            let (name, nums) = p.split(i);
            (natural(&name), nums, i)
        };
        let mut kids: Vec<usize> = (0..p.nodes.len()).filter(|&i| p.nodes[i].parent == parent).collect();
        kids.sort_by_cached_key(|&i| key(i));
        let (sketches, rest): (Vec<usize>, Vec<usize>) = kids.into_iter().partition(|&i| p.is_sketch(i));
        if let (Some(row), false) = (parent, sketches.is_empty()) {
            out.push(Line { depth, row, what: What::Sketches });
        }
        let deeper = usize::from(parent.is_some());
        out.extend(sketches.into_iter().map(|row| Line { depth: depth + deeper, row, what: What::Row }));
        // the rows of one part together, at the place of its name
        let mut groups: Vec<(Option<usize>, Vec<usize>)> = vec![];
        for row in rest {
            let g = if plain { None } else { self.group_of(row) };
            match groups.iter_mut().find(|x| g.is_some() && x.0 == g) {
                Some(x) => x.1.push(row),
                None => groups.push((g, vec![row])),
            }
        }
        groups.sort_by_cached_key(|(g, rows)| match g {
            Some(_) => (natural(&p.designation(self.place_of(rows[0]).unwrap_or(rows[0]))), p.split(rows[0]).1, rows[0]),
            None => key(rows[0]),
        });
        for (g, rows) in groups {
            let many: usize = rows.iter().map(|&r| self.stands(r)).sum();
            match g.filter(|_| many > 1) {
                Some(n) => {
                    let line = Line { depth, row: rows[0], what: What::Folder(n) };
                    out.push(line);
                    if self.unfolded(&line, rows.len()) {
                        if self.shows_bodies() {
                            out.push(Line { depth: depth + 1, row: rows[0], what: What::Body });
                        }
                        rows.into_iter().for_each(|r| self.row_lines(r, depth + 1, false, out));
                    }
                }
                None => rows.into_iter().for_each(|r| self.row_lines(r, depth, !plain, out)),
            }
        }
    }

    // a row and what lies in it; `alone`: it stands in no folder, its body lies in it
    fn row_lines(&self, row: usize, depth: usize, alone: bool, out: &mut Vec<Line>) {
        let line = Line { depth, row, what: What::Row };
        out.push(line);
        let array = matches!(self.project.nodes[row].kind, Kind::Array(_));
        let open = self.unfolded(&line, 0);
        if alone && open && self.foldable(&line) && !array {
            out.push(Line { depth: depth + 1, row, what: What::Body });
        }
        if !array || open {
            self.lines_in(Some(row), depth + 1, array, out);
        }
    }

    fn shows_bodies(&self) -> bool {
        self.set.s("tree.bodies").trim() != "off"
    }

    /// the line has something in it that can be folded away: a folder, an array, a part with its body
    pub(crate) fn foldable(&self, l: &Line) -> bool {
        let part = || self.shows_bodies() && self.project.is_place(l.row) && self.project.doc_at(l.row).is_some_and(|d| d.part.is_some());
        match l.what {
            What::Folder(_) => true,
            What::Row if self.group() == Group::Off => false,
            What::Row => matches!(self.project.nodes[l.row].kind, Kind::Array(_)) || (part() && self.in_folder(l.row).is_none()),
            _ => false,
        }
    }

    // the number of the folder a row lies in, and the rows of that folder
    fn in_folder(&self, row: usize) -> Option<(usize, Vec<usize>)> {
        let n = self.group_of(row)?;
        let rows = self.folder_rows(row, n);
        (rows.iter().map(|&r| self.stands(r)).sum::<usize>() > 1).then_some((n, rows))
    }

    /// what lies in the folder of this part or body beside the row: rows and arrays, not the members of arrays
    pub(crate) fn folder_rows(&self, row: usize, number: usize) -> Vec<usize> {
        let parent = self.project.nodes[row].parent;
        (0..self.project.nodes.len()).filter(|&i| self.project.nodes[i].parent == parent && self.group_of(i) == Some(number)).collect()
    }

    // how the program remembers that a line was folded: by names, they outlive a change of the tree
    fn fold_key(&self, l: &Line) -> String {
        let name = |i: Option<usize>| i.map_or(String::new(), |i| self.project.nodes[i].name.clone());
        match l.what {
            What::Folder(n) => format!("{} {n} in {}", if self.group() == Group::Body { "body" } else { "part" }, name(self.project.nodes[l.row].parent)),
            _ => format!("row {}", name(Some(l.row))),
        }
    }

    /// is what lies in the line shown: as the person left it, else a folder with up to tree.fold_from rows is open, an array and
    /// a single part are folded
    fn unfolded(&self, l: &Line, rows: usize) -> bool {
        self.tree_open.get(&self.fold_key(l)).copied().unwrap_or(matches!(l.what, What::Folder(_)) && (rows as f64) < self.set.n("tree.fold_from"))
    }

    pub(crate) fn is_unfolded(&self, l: &Line) -> bool {
        let rows = if let What::Folder(n) = l.what { self.folder_rows(l.row, n).len() } else { 0 };
        self.unfolded(l, rows)
    }

    pub(crate) fn fold(&mut self, l: &Line) {
        let open = self.is_unfolded(l);
        self.tree_open.insert(self.fold_key(l), !open);
    }

    /// the text of a line that is no row of its own
    pub(crate) fn line_text(&self, l: &Line) -> String {
        let p = &self.project;
        let at = self.place_of(l.row).unwrap_or(l.row);
        match l.what {
            What::Folder(n) => {
                let many: usize = self.folder_rows(l.row, n).iter().map(|&r| self.stands(r)).sum();
                let name = p.designation(at);
                match self.group() {
                    Group::Body => {
                        let parts = p.items.iter().filter(|x| x.body == n).count();
                        format!("{name}  {many} x  model {n}{}", if parts > 1 { format!(", {parts} parts") } else { String::new() })
                    }
                    _ => {
                        let said = p.words_of(at).text();
                        format!("{name}  {many} x{}{said}", if said.is_empty() { "" } else { "  " })
                    }
                }
            }
            What::Body => {
                let volume = p.doc_at(at).and_then(|d| d.part.as_ref()).map(|b| b.volume).filter(|v| v.is_finite());
                format!("model {}{}", p.item_of(at).map_or(0, |x| x.body), volume.map_or(String::new(), |v| format!("  {v:.1} mm3")))
            }
            _ => String::new(),
        }
    }

    /// the rows a click on a folder or a body chooses
    pub(crate) fn rows_of_line(&self, l: &Line) -> Vec<usize> {
        match l.what {
            What::Folder(n) => self.folder_rows(l.row, n),
            // every row with this body, wherever it stands
            What::Body => {
                let h = self.project.owner(self.place_of(l.row).unwrap_or(l.row));
                (0..self.project.nodes.len()).filter(|&i| self.project.is_place(i) && self.project.owner(i) == h && self.project.member_of(i).is_none()).collect()
            }
            _ => vec![l.row],
        }
    }

    // `hide` or `show` for all rows of a line: when one of them is seen, they are hidden
    fn eye_of_line(&mut self, l: &Line, word: Option<&str>) {
        let rows = self.rows_of_line(l);
        let word = word.unwrap_or(if rows.iter().any(|&r| self.project.nodes[r].shown) { "hide" } else { "show" });
        self.on_rows(word, &rows);
    }

    pub(crate) fn on_rows(&mut self, word: &str, rows: &[usize]) -> bool {
        let names: Vec<String> = rows.iter().map(|&r| self.project.name_of(r)).collect();
        !names.is_empty() && self.run(&format!("{word} row {}", names.join(" ")))
    }

    fn choose_line(&mut self, l: &Line) {
        let rows = self.rows_of_line(l);
        self.face = None;
        (self.picked, self.picks) = (rows.last().copied(), rows);
        self.note = match l.what {
            What::Folder(_) => format!("selected: {} ({} rows)", self.line_text(l), self.picks.len()),
            _ => format!("selected: every row on {}", self.line_text(l)),
        };
    }

    /// a click on a line of the tree. Plain: this line alone. Ctrl: it is added, or taken out when it is in. Shift: every line from the
    /// one that was clicked last without Shift to this one, in the order the tree shows them. Ctrl + Shift: that range is added.
    /// A folder that is folded stands for all rows it holds; of an open one the rows count that are in the range. A hidden row that
    /// is listed counts. The right button changes nothing on a row that is selected already
    pub(crate) fn tree_choose(&mut self, l: &Line, button: &str) {
        let one = if matches!(l.what, What::Folder(_) | What::Body) { self.rows_of_line(l) } else { vec![l.row] };
        let left = button == "left";
        if !left && one.iter().all(|r| self.picks.contains(r)) {
            return;
        }
        if left && !self.shift && self.tree_adds(&one) {
            return;
        }
        if left {
            self.pick.quiet = false;
        }
        (self.face, self.chosen.faces, self.mv.made) = (None, vec![], None);
        // (a row chosen now: the key Delete is for it, not for a line selected in the sketch before)
        (self.sel, self.sel_more) = (crate::app::Sel::None, vec![]);
        let from = Some(()).filter(|_| left && self.shift).and_then(|_| self.anchor_line());
        let to = self.rows().iter().position(|m| m == l);
        match (from, to) {
            (Some(a), Some(b)) => {
                let lines = self.rows();
                let mut rows: Vec<usize> = if self.ctrl { self.picks.clone() } else { vec![] };
                let mut add = |r: usize| if !rows.contains(&r) { rows.push(r) };
                // (from the first one on: cut, fuse and negative take the row that was chosen first as the part)
                let mut range: Vec<&Line> = lines[a.min(b)..=a.max(b)].iter().collect();
                if b < a {
                    range.reverse();
                }
                for m in range {
                    match m.what {
                        What::Row => add(m.row),
                        What::Folder(_) if !self.is_unfolded(m) => self.rows_of_line(m).into_iter().for_each(&mut add),
                        _ => {}
                    }
                }
                one.iter().for_each(|&r| add(r));
                self.picks = rows;
                // (the row that was clicked is the chosen one)
                self.picked = one.last().copied();
            }
            _ => {
                if left && self.ctrl {
                    match one.iter().all(|r| self.picks.contains(r)) {
                        true => self.picks.retain(|r| !one.contains(r)),
                        false => {
                            let new: Vec<usize> = one.iter().copied().filter(|r| !self.picks.contains(r)).collect();
                            self.picks.extend(new);
                        }
                    }
                } else {
                    self.picks = one;
                }
                self.picked = self.picks.last().copied();
                self.pui.anchor = Some(self.project.nodes[l.row].name.clone());
            }
        }
        if matches!(l.what, What::Folder(_) | What::Body) && !(left && (self.ctrl || self.shift)) {
            self.note = match l.what {
                What::Folder(_) => format!("selected: {} ({} rows)", self.line_text(l), self.picks.len()),
                _ => format!("selected: every row on {}", self.line_text(l)),
            };
        } else if left && (self.ctrl || self.shift) {
            self.note = match self.picks.len() {
                0 => String::from("nothing is selected"),
                1 => format!("selected {}", self.project.name_of(self.picks[0])),
                n => format!("selected {n} rows"),
            };
        }
        self.pull_follows();
    }

    // the line a range begins at: the row clicked last without Shift, else the one chosen last (in the view, by a command)
    fn anchor_line(&self) -> Option<usize> {
        let row = self.pui.anchor.as_ref().and_then(|n| self.project.at_label(n)).or(self.picked).filter(|r| *r < self.project.nodes.len())?;
        self.line_of(row)
    }

    /// a click in the tree on something that is no row: a folder, a body, the fold mark at the right edge. true: done
    pub(crate) fn tree_press(&mut self, sx: f64, sy: f64, button: &str) -> bool {
        let Some(l) = self.tree_at(sy) else { return false };
        let view = matches!(l.what, What::Folder(_) | What::Body);
        if button == "left" && self.foldable(&l) && sx >= self.tree_w() - 26.0 {
            self.fold(&l);
            self.click = None;
            return true;
        }
        if !view {
            return false;
        }
        if button == "left" {
            match sx < 26.0 {
                true => self.eye_of_line(&l, None),
                false => self.tree_choose(&l, button),
            }
            self.click = None;
        }
        // (the right button: the menu comes when it is let go)
        true
    }

    /// the menu of a folder or a body; None: the line is a row
    pub(crate) fn tree_menu(&mut self, sy: f64) -> Option<On> {
        let l = self.tree_at(sy).filter(|l| matches!(l.what, What::Folder(_) | What::Body))?;
        self.choose_line(&l);
        Some(On::Rows(l))
    }

    pub(crate) fn line_menu(&self, l: &Line) -> Vec<String> {
        let rows = self.rows_of_line(l);
        let mut v = vec![if rows.iter().any(|&r| self.project.nodes[r].shown) { HIDE } else { SHOW }];
        if self.foldable(l) {
            v.push(FOLD);
        }
        v.push(REMOVE);
        v.into_iter().map(String::from).collect()
    }

    pub(crate) fn line_menu_do(&mut self, l: &Line, what: &str) {
        match what {
            HIDE => self.eye_of_line(l, Some("hide")),
            SHOW => self.eye_of_line(l, Some("show")),
            FOLD => self.fold(l),
            REMOVE => {
                let rows = self.rows_of_line(l);
                crate::panels::leave_bodies(self);
                if self.on_rows("delete", &rows) {
                    self.forget();
                }
            }
            _ => {}
        }
    }

    /// the line of a row, or that of the folded line it lies in
    pub(crate) fn line_of(&self, row: usize) -> Option<usize> {
        let lines = self.rows();
        let mut at = row;
        loop {
            if let Some(n) = lines.iter().position(|l| l.row == at && l.what == What::Row) {
                return Some(n);
            }
            let folder = self.group_of(at).and_then(|g| lines.iter().position(|l| l.what == What::Folder(g) && self.project.nodes[l.row].parent == self.project.nodes[at].parent));
            if folder.is_some() {
                return folder;
            }
            at = self.project.nodes[at].parent?;
        }
    }
}
