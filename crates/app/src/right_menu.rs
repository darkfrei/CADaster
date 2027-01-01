// the right click on what is selected: a menu of TOOLS, as buttons with the ribbon's icons (setting view.right_menu; `list`: the
// menu of words of before). Every tool works on what is selected; only when nothing is selected the thing under the mouse is selected
// first. What the old menu had and is no tool stands under the last button, More. A child of app.rs.
use super::{App, Mode, On, Op, Tool};
use crate::view::Canvas;

#[path = "context_menu.rs"]
pub(crate) mod context_menu;
pub(crate) use context_menu::Open;
use context_menu::Column;

#[allow(dead_code)]
const WIDE: f64 = crate::gui_numbers::default::menu::right_width;
#[allow(dead_code)]
const HIGH: f64 = crate::gui_numbers::default::menu::right_row;
#[allow(dead_code)]
const HEAD: f64 = crate::gui_numbers::default::menu::right_head;

/// the open menu of tools
#[derive(Clone, Copy)]
pub(crate) struct ToolMenu {
    pub(crate) x: f64,
    pub(crate) y: f64,
    /// whose words More shows
    under: On,
    // (a menu higher than the window: the first button shown)
    top: usize,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Button {
    Cut,
    MoveFace,
    Pull,
    Sketch,
    Fillet,
    Chamfer,
    /// on faces: the edges round them
    FilletFace,
    ChamferFace,
    Measure,
    Place,
    Hide,
    Own,
    Apply,
    Vase,
    Properties,
    More,
    /// a mesh for reference becomes a part
    Recognise,
}

impl Button {
    /// its name, its picture, and what it does
    pub(crate) fn words(self) -> (&'static str, &'static str, &'static str) {
        match self {
            Button::Cut => ("Cut", "edit.scissors", "delete what is selected (key Delete)"),
            Button::MoveFace => ("Move", "model.move", "drag the arrow of the face, or click it and type how far"),
            Button::Pull => ("Pull", "model.pull", "type how far the face goes out; minus goes in"),
            Button::Sketch => ("Sketch on it", "sketch.on_face", "draw on this face"),
            Button::Fillet => ("Fillet", "model.edge_fillet", "round the selected edges, and more of them"),
            Button::Chamfer => ("Chamfer", "model.edge_chamfer", "cut the selected edges off flat, and more of them"),
            Button::FilletFace => ("Fillet its edges", "model.edge_fillet", "round the edges round the selected face; they are shown picked before Enter"),
            Button::ChamferFace => ("Chamfer its edges", "model.edge_chamfer", "cut the edges round the selected face off flat; they are shown picked first"),
            Button::Measure => ("Measure", "inspect.measure", "what the selected face is; two faces: their angle; else click an edge, then a face"),
            Button::Place => ("Move / Place", "model.move", "move or turn the selected parts"),
            Button::Hide => ("Hide", "view.eye_off", "do not show the selected parts"),
            Button::Own => ("Make own", "model.instance", "this instance becomes a part of its own"),
            Button::Apply => ("Apply cuts", "combine.cut", "the cuts become steps of the part, the tools are free"),
            Button::Vase => ("Change vase", "std.vase", "the numbers of the vase"),
            Button::Properties => ("Properties", "model.material", "colour, material and other words of the part"),
            Button::Recognise => ("Make a part", "model.extrude", "the closed mesh becomes a part: every flat region of it is one face"),
            Button::More => ("More ...", "ui.more", "the other lines of the menu"),
        }
    }
}

// does one of these buttons do what this line of the old menu does? (on a face the lines that speak of the whole part stay)
fn a_tool(line: &str, buttons: &[Button]) -> bool {
    let button = match line {
        l if l == crate::deleting::MENU => Button::Cut,
        l if l == crate::through_panel::OWN => Button::Own,
        l if l == crate::menus::APPLY => Button::Apply,
        l if l == crate::project::recognising::MENU => Button::Recognise,
        l if l == crate::addons::vase::CHANGE => Button::Vase,
        "Move" => Button::Place,
        "Hide" | "Hide this part" => Button::Hide,
        // (Cut on a whole part)
        "Delete" | "Delete this part" | "Delete (with all in it)" | "Delete (with the sketches in it)" => Button::Place,
        _ => return false,
    };
    buttons.contains(&button)
}

impl App {
    // the selected faces, and the selected rows that are selected as a whole (no sketches)
    fn selection_kinds(&self) -> (Vec<(usize, u32)>, Vec<usize>) {
        let count = self.project.nodes.len();
        let rows: Vec<usize> = if self.picks.is_empty() { self.picked.into_iter().collect() } else { self.picks.clone() };
        let rows: Vec<usize> = rows.into_iter().filter(|&r| r < count).collect();
        let faces: Vec<(usize, u32)> = self.chosen.faces.iter().copied().filter(|f| rows.contains(&f.0)).collect();
        let whole = rows.into_iter().filter(|r| !faces.iter().any(|f| f.0 == *r) && !self.project.is_sketch(*r)).collect();
        (faces, whole)
    }

    /// no tool, panel or pull is at work, and the menu of tools is wanted: a right click on empty space has a menu
    pub(crate) fn nothing_at_work(&self) -> bool {
        self.tool == Tool::Select && self.pull().is_none() && crate::panels::none_open(self) && self.set.s("view.right_menu") != "list"
    }

    // the row, or an assembly or array it lies in, is selected
    fn row_is_selected(&self, row: usize) -> bool {
        let chosen = |i: usize| if self.picks.is_empty() { self.picked == Some(i) } else { self.picks.contains(&i) };
        std::iter::successors(Some(row), |&i| self.project.nodes.get(i).and_then(|n| n.parent)).any(chosen)
    }

    /// A RIGHT CLICK AND THE SELECTION, the same in the tree and in the view: on something that is selected the selection stays as it
    /// is; on anything else that alone is selected. Here: the row becomes the selection unless it is in it
    pub(crate) fn right_choose(&mut self, row: usize) {
        if !self.row_is_selected(row) {
            (self.picked, self.picks) = (Some(row), vec![row]);
            self.chosen.faces.clear();
            self.pull_follows();
        }
    }

    /// Hide, Show and Delete of the menu of a row: a row that is itself selected stands for all that are, in ONE line (one undo); a
    /// row outside the selection, or a row that only lies in something selected, for itself
    pub(super) fn menu_rows_do(&mut self, row: usize, what: &str) {
        let rows = if self.picks.contains(&row) { self.picks.clone() } else { vec![row] };
        match what {
            "Hide" => {
                self.on_rows("hide", &rows);
            }
            "Show" => {
                self.on_rows("show", &rows);
            }
            _ => {
                crate::panels::leave_bodies(self);
                if self.on_rows("delete", &rows) {
                    self.forget();
                }
            }
        }
    }

    /// the right click in the view is on a body that is selected. When it is on one that is not, nothing is selected afterwards.
    /// (With the menu of words, view.right_menu = list, the face under the mouse is then taken as by a click: its lines speak of one face)
    pub(crate) fn right_on_selected(&mut self, sx: f64, sy: f64, edge: Option<(usize, usize)>) -> bool {
        let under = self.pick_body(sx, sy).map(|b| b.0).or_else(|| self.pick_front(sx, sy).map(|b| b.1)).or(edge.map(|e| e.0));
        let Some(row) = under else { return false };
        // (of a part of which only faces are selected, another face is not in the selection)
        let face = self.pick_body(sx, sy).and_then(|(n, t)| Some((n, *self.part_of(n)?.face_of.get(t)?)));
        let other = face.is_some_and(|f| !self.chosen.faces.contains(&f) && self.chosen.faces.iter().any(|x| x.0 == f.0));
        if self.row_is_selected(row) && (!other || self.set.s("view.right_menu") == "list") {
            return true;
        }
        (self.picked, self.picks) = (None, vec![]);
        self.chosen.faces.clear();
        false
    }

    /// the tools for the selected edges, at the place of the right click; `node`: the row of the edge under it
    pub(crate) fn tools_open_edges(&mut self, at: (f64, f64), node: usize) -> bool {
        self.menu = None;
        self.tools_place(ToolMenu { x: at.0, y: at.1, under: On::Node(node), top: 0 })
    }

    fn tools_place(&mut self, m: ToolMenu) -> bool {
        self.tools_menu = Some(m);
        true
    }

    /// opens the tools for what is selected. false: there is nothing they could work on, or the setting wants the list
    pub(crate) fn tools_open(&mut self, at: (f64, f64), under: Option<On>) -> bool {
        let (faces, whole) = self.selection_kinds();
        if self.set.s("view.right_menu") == "list" || (faces.is_empty() && whole.is_empty()) {
            return false;
        }
        let first = faces.first().map(|f| f.0).or(whole.first().copied()).unwrap_or(0);
        let face = faces.first().and_then(|&(n, id)| Some(On::Face(n, self.triangle_of(n, id)?)));
        let under = match under {
            // (a row of the tree speaks of the part, also while a face of it is what is selected)
            Some(On::Node(n)) if whole.contains(&n) || faces.iter().any(|f| f.0 == n) => On::Node(n),
            _ => face.unwrap_or(On::Node(first)),
        };
        self.menu = None;
        self.tools_place(ToolMenu { x: at.0, y: at.1, under, top: 0 })
    }

    fn triangle_of(&self, node: usize, id: u32) -> Option<usize> {
        self.part_of(node)?.face_of.iter().position(|f| *f == id)
    }

    /// the buttons of the open menu, from the top
    pub(crate) fn tool_buttons(&self) -> Vec<Button> {
        let Some(m) = self.tools_menu else { return vec![] };
        // (More only when a line of it fits what was clicked)
        let more = |mut v: Vec<Button>| {
            v.push(Button::More);
            if self.more_for(m.under, &v).is_empty() {
                v.pop();
            }
            v
        };
        if !self.picked_edges().is_empty() {
            return more(vec![Button::Fillet, Button::Chamfer, Button::Measure]);
        }
        let (faces, whole) = self.selection_kinds();
        let mut v = vec![Button::Cut];
        if whole.is_empty() {
            v.push(Button::MoveFace);
            // (one arrow: the number has one meaning)
            if self.one_way() {
                v.push(Button::Pull);
            }
            if let [(n, id)] = faces[..] {
                if self.triangle_of(n, id).and_then(|t| self.face_frame(n, t)).is_some() {
                    v.push(Button::Sketch);
                }
            }
            v.extend([Button::FilletFace, Button::ChamferFace, Button::Measure]);
        } else {
            if whole.iter().any(|&r| self.project.mesh_row(r).is_some()) {
                v.push(Button::Recognise);
            }
            v.extend([Button::Place, Button::Hide]);
            if !faces.is_empty() {
                v.push(Button::Measure);
            } else {
                if whole.iter().any(|&r| self.may_own(r)) {
                    v.push(Button::Own);
                }
                if whole.iter().any(|&r| self.more_lines(r).iter().any(|l| l == crate::menus::APPLY)) {
                    v.push(Button::Apply);
                }
                if whole.len() == 1 && self.project.doc_at(whole[0]).is_some_and(|d| d.vase.is_some()) {
                    v.push(Button::Vase);
                }
                v.push(Button::Properties);
            }
        }
        more(v)
    }

    // the place of the open menu of tools
    fn tools_column(&self) -> Option<Column> {
        let m = self.tools_menu?;
        let (w, row, head) = (gn!(menu.right_width), gn!(menu.right_row), gn!(menu.right_head));
        let x = if m.x + w <= self.size.0 as f64 - 2.0 || m.x < w { m.x } else { m.x - w };
        Some(Column::new(x, m.y, m.y, w, head, 2.0, row, self.tool_buttons().len(), m.top, self.size))
    }

    /// the wheel over a menu of tools higher than the window
    fn tools_turn(&mut self, by: i32) {
        let top = self.tools_column().map_or(0, |c| c.turned(by));
        if let Some(m) = &mut self.tools_menu {
            m.top = top;
        }
    }

    /// x, y, width, height of every button that is shown
    pub(crate) fn tool_boxes(&self) -> Vec<(Button, [f64; 4])> {
        let Some(col) = self.tools_column() else { return vec![] };
        let buttons = self.tool_buttons();
        (0..col.shown).map(|k| (buttons[col.first + k], col.at(k))).collect()
    }

    /// a press while the menu is open: it closes, and a button under the mouse does its work (the mark of a menu that scrolls
    /// turns it). false: no menu was open
    pub(crate) fn tools_press(&mut self, sx: f64, sy: f64, button: &str) -> bool {
        if let Some(by) = self.tools_column().and_then(|c| c.mark(sx, sy)).filter(|_| button == "left") {
            self.tools_turn(by);
            return true;
        }
        let hit = self.tools_column().and_then(|c| c.row_under(sx, sy)).map(|k| self.tool_boxes()[k].0);
        let Some(m) = self.tools_menu.take() else { return false };
        if let Some(b) = hit.filter(|_| button == "left") {
            self.tool_do(m, b);
        }
        true
    }

    fn tool_do(&mut self, m: ToolMenu, button: Button) {
        let (faces, whole) = self.selection_kinds();
        // (the buttons that were shown: More leaves their lines out)
        self.tools_menu = Some(m);
        let buttons = self.tool_buttons();
        self.tools_menu = None;
        self.record(&format!("  tool: {}", button.words().0));
        match button {
            Button::Cut => self.key('\x7f'),
            Button::MoveFace => {
                self.pick.quiet = false;
                self.mode = Mode::Model;
                self.tool(Tool::Select);
                self.note = String::from("move: drag an arrow of the face, or click one and type how far in mm, then Enter");
            }
            Button::Pull => {
                self.pick.quiet = false;
                self.mode = Mode::Model;
                self.tool(Tool::Select);
                self.take_the_arrow();
            }
            Button::Sketch => {
                let Some(&(n, id)) = faces.first() else { return };
                self.face = self.triangle_of(n, id).map(|t| (n, t));
                self.step_on_face(Op::Add);
            }
            Button::Fillet => self.fillet_open(None),
            Button::Chamfer => self.chamfer_open(None),
            Button::FilletFace | Button::ChamferFace => {
                let edges = self.edges_of_faces(&faces);
                self.select_edges(edges);
                match button {
                    Button::FilletFace => self.fillet_open(None),
                    _ => self.chamfer_open(None),
                }
            }
            Button::Measure if !self.picked_edges().is_empty() => self.measure_edges(),
            Button::Measure => {
                let name = |a: &App, n: usize| format!("\"{}\"", a.project.nodes[n].name);
                match faces[..] {
                    [(n, id)] => {
                        let line = format!("measure face {id} {}", name(self, n));
                        self.run(&line);
                    }
                    [(n, id), (k, other)] => {
                        let line = format!("measure angle face {id} {} face {other} {}", name(self, n), name(self, k));
                        self.run(&line);
                    }
                    _ => self.key('m'),
                }
            }
            Button::Recognise => self.mesh_recognise(&whole),
            Button::Place => {
                self.mode = Mode::Model;
                self.key('i');
            }
            Button::Hide => {
                let names: Vec<String> = whole.iter().map(|&r| self.project.name_of(r)).collect();
                self.run(&format!("hide row {}", names.join(" ")));
            }
            Button::Own => {
                if let Some(&r) = whole.iter().find(|&&r| self.may_own(r)) {
                    self.own_do(r);
                }
            }
            Button::Apply => {
                let rows: Vec<String> = whole.iter().filter(|&&r| self.more_lines(r).iter().any(|l| l == crate::menus::APPLY)).map(|&r| self.project.name_of(r)).collect();
                for row in rows {
                    self.run(&format!("apply row {row}"));
                }
            }
            Button::Vase => crate::addons::vase::panel::open(self, whole.first().copied()),
            Button::Properties => self.key('\u{e0b1}'),
            Button::More => {
                self.menu_more = self.more_open(m.under, buttons);
                self.menu = Some((m.under, m.x, m.y));
            }
        }
    }

    // Measure in the menu of the selected edges: one edge: what it is; two: their angle
    fn measure_edges(&mut self) {
        let mut things = vec![];
        for (node, e) in self.picked_edges() {
            let id = self.project.doc_at(node).and_then(|d| d.edge_rows(None).ok()).and_then(|rows| self.edge_id_of(node, e, &rows));
            things.extend(id.map(|id| format!("edge {id} \"{}\"", self.project.nodes[node].name)));
        }
        match &things[..] {
            [one] => {
                self.run(&format!("measure {one}"));
            }
            [one, other] => {
                self.run(&format!("measure angle {one} {other}"));
            }
            _ => self.note = String::from("! measure: select one edge (what it is) or two (their angle)"),
        }
    }

    pub(crate) fn tools_paint(&self, c: &mut Canvas) {
        let Some(col) = self.tools_column() else { return };
        self.window_box(c, (col.x, col.y, col.w, col.h), gn!(menu.right_head) - 1.0);
        let head = crate::letters::fit_dots(&self.selected_words(), col.w - 16.0);
        c.letters(col.x as isize + 9, col.y as isize + 3, &head, self.col("text_dim"));
        let mut tip = None;
        for (b, r) in self.tool_boxes() {
            let (name, icon, about) = b.words();
            if self.menu_row(c, r, Some(icon), name, false) {
                tip = Some((r[1], about));
            }
        }
        self.menu_marks(c, &col);
        if let Some((top, about)) = tip.filter(|_| self.show.is_none()) {
            let wide = crate::letters::wide(about).ceil() + 16.0;
            let x = if col.x + col.w + 6.0 + wide < self.size.0 as f64 { col.x + col.w + 6.0 } else { (col.x - wide - 6.0).max(4.0) };
            self.tip_box(c, x, top + 1.0, about, self.col("text"));
        }
    }
}
