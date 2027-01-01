// the menu of a right click as a context menu: the list under More (and the list menus that open at once: a sketch row, the
// pieces of a sketch, empty space) holds the lines that fit what was clicked, a picture on every line; the steps of the
// history and the ways of saving are one line each, which opens them beside the menu; no menu leaves the window (downward,
// else upward, else as high as the window with the wheel). With view.right_menu = list it is the list of words of before,
// kept in the window the same way. A child of right_menu.rs.
use super::{a_tool, Button};
use crate::app::{App, On};
use crate::doc::Replays;
use crate::plates::Plate;
use crate::project::Kind;
use crate::view::Canvas;

/// the line that opens the steps of the history
pub(crate) const HISTORY: &str = "History";
/// the line that opens the ways of saving
pub(crate) const EXPORT: &str = "Export";
// how far a menu stays from the border of the window (its frame), the strip with the mark "there is more", the padding of a list
const EDGE: f64 = 2.0;
const MARK: f64 = 14.0;
const PAD: f64 = 3.0;

/// what the open list menu knows besides where it was opened
#[derive(Default)]
pub(crate) struct Open {
    /// not empty: the list is More, under these buttons
    pub(crate) rest: Vec<Button>,
    /// the step of the history (from 1) that made the clicked face
    pub(crate) made: Option<usize>,
    // the first row shown
    top: usize,
    // the group whose list is open beside, and its first row
    side: Option<(&'static str, usize)>,
}

/// a column of rows as it lies in the window
#[derive(Clone, Copy, Debug)]
pub(crate) struct Column {
    pub(crate) x: f64,
    pub(crate) y: f64,
    pub(crate) w: f64,
    pub(crate) h: f64,
    head: f64,
    row: f64,
    /// the first row shown and how many are; `all`: how many there are
    pub(crate) first: usize,
    pub(crate) shown: usize,
    all: usize,
}

impl Column {
    /// `down`: the top it has when it opens downward; `up`: the bottom it has when it opens upward
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn new(x: f64, down: f64, up: f64, w: f64, head: f64, pad: f64, row: f64, all: usize, top: usize, size: (usize, usize)) -> Column {
        let (wide, high) = (size.0 as f64, size.1 as f64);
        let tall = head + all as f64 * row + pad;
        let (y, h) = if down >= EDGE && down + tall <= high - EDGE {
            (down, tall)
        } else if up - tall >= EDGE && up <= high - EDGE {
            (up - tall, tall)
        } else if tall <= high - 2.0 * EDGE {
            (high - EDGE - tall, tall)
        } else {
            (EDGE, high - 2.0 * EDGE)
        };
        let shown = if h < tall { (((h - head - pad - 2.0 * MARK) / row).floor().max(1.0) as usize).min(all) } else { all };
        Column { x: x.min(wide - w - EDGE).max(EDGE), y, w, h, head, row, first: top.min(all - shown), shown, all }
    }

    fn scrolls(&self) -> bool {
        self.shown < self.all
    }

    /// the place of the k-th row that is shown
    pub(crate) fn at(&self, k: usize) -> [f64; 4] {
        let mark = if self.scrolls() { MARK } else { 0.0 };
        [self.x, self.y + self.head + mark + k as f64 * self.row, self.w, self.row]
    }

    pub(crate) fn over(&self, sx: f64, sy: f64) -> bool {
        sx >= self.x && sx < self.x + self.w && sy >= self.y && sy < self.y + self.h
    }

    /// which of the shown rows the point is on
    pub(crate) fn row_under(&self, sx: f64, sy: f64) -> Option<usize> {
        let across = sx >= self.x && sx < self.x + self.w;
        (0..self.shown).find(|&k| across && sy >= self.at(k)[1] && sy < self.at(k)[1] + self.row)
    }

    /// the point is on the mark above (-1) or under (1) the rows of a list that scrolls
    pub(crate) fn mark(&self, sx: f64, sy: f64) -> Option<i32> {
        if !self.scrolls() || !self.over(sx, sy) {
            return None;
        }
        let top = self.y + self.head;
        if sy >= top && sy < top + MARK {
            Some(-1)
        } else {
            (sy >= self.at(self.shown)[1]).then_some(1)
        }
    }

    /// the first row after `by` rows of turning
    pub(crate) fn turned(&self, by: i32) -> usize {
        (self.first as i64 + i64::from(by)).clamp(0, (self.all - self.shown) as i64) as usize
    }
}

fn is_step(line: &str) -> bool {
    line.starts_with("Change step ") || line == crate::addons::vase::CHANGE || line == crate::addons::gears::CHANGE
}

fn is_export(line: &str) -> bool {
    line.starts_with("Save STEP") || line == crate::menus::STL || line == crate::menus::STL_PLACED || line == crate::menus::STL_ALL
}

// what is done ON a face
fn of_a_face(line: &str) -> bool {
    matches!(line, "Add material here (sketch)" | "Cut material here (sketch)" | "Cone cut on this face" | "New part on this face (sketch)" | "Section and sketch through the axis" | "Flange on a side")
        || line == crate::hole_panel::HERE
        || line == crate::addons::fasteners::TAG
        || line == crate::addons::fasteners::UNTAG
}

// the number of a step line, and what it says the step is
fn step_of(line: &str) -> Option<(usize, &str)> {
    let rest = line.strip_prefix("Change step ")?;
    let (n, what) = rest.split_once(" (")?;
    Some((n.parse().ok()?, what.strip_suffix(')').unwrap_or(what)))
}

// what a step is, short: "chamfer 5", not the edges it names
fn short_step(what: &str) -> String {
    let what = what.split(", ").next().unwrap_or(what);
    let what = what.split(" (").next().unwrap_or(what);
    what.replacen("chamfer size ", "chamfer ", 1).replacen("fillet radius ", "fillet ", 1)
}

/// the words of a line of the menu: its label and the sentence that says what it does
pub(crate) fn words(line: &str) -> (String, String) {
    match line {
        HISTORY => (HISTORY.into(), "the steps that made this part: choose one to change its numbers".into()),
        EXPORT => (EXPORT.into(), "write STEP or STL files".into()),
        _ => match step_of(line) {
            Some((n, what)) => (format!("Step {n}: {}", short_step(what)), App::menu_words(line).1),
            None => App::menu_words(line),
        },
    }
}

/// the picture of a line: the one the same tool has on the ribbon
pub(crate) fn picture(line: &str) -> Option<&'static str> {
    use crate::{array_panel as array, menus as m};
    if let Some((_, what)) = step_of(line) {
        let is = |w: &str| what.starts_with(w);
        return Some(match () {
            _ if is("extrude") && (what.contains(" cut")) => "model.extrude_cut",
            _ if is("revolve") => "model.revolve",
            _ if is("helix") => "model.helix",
            _ if is("chamfer") => "model.edge_chamfer",
            _ if is("fillet") => "model.edge_fillet",
            _ if is("cone cut") => "model.chamfer",
            _ if is("sheet") => "sheet.sheet",
            _ if is("hole") => "model.hole",
            _ if is("delete") => "mod3d.remove_face",
            _ if is("move") => "model.move",
            _ => "model.extrude",
        });
    }
    Some(match line {
        HISTORY => "sys.history",
        EXPORT => "file.export",
        "Add material here (sketch)" => "sketch.add_on",
        "Cut material here (sketch)" => "sketch.cut_on",
        "Cone cut on this face" => "model.chamfer",
        "New part on this face (sketch)" | "New part" | "New part here" => "tree.part",
        "New assembly" | "New assembly here" => "tree.assembly",
        "New sketch on XY" => "plane.xy",
        "New sketch on XZ" => "plane.xz",
        "New sketch on YZ" => "plane.yz",
        "Section and sketch through the axis" | "Section here" | "Section off" => "view.section",
        "Flip section" => "view.flip",
        "Flange on a side" => "sheet.flange_l",
        "Flat pattern (a new part beside it)" => "sheet.flat",
        "Move" => "model.move",
        "Copy (a part of its own)" | "Copy (with its sketches)" | "Copy (a sketch of its own)" | "Copy (with a first one of its own)" => "struct.copy",
        "Copy (instances)" => "way.asm_instances",
        "Copy (own parts)" => "way.asm_copies",
        "Instance (the same part once more)" => "model.instance",
        "Activate this part" | "Activate (make it the active part)" | "Activate its part" => "tree.active",
        "Hide this part" | "Hide" => "view.eye_off",
        "Show" => "view.eye_on",
        "Rename" => "cs.rename",
        "Delete this part" | "Delete" | "Delete (with all in it)" | "Delete (with the sketches in it)" | "Delete (the first one stays)" => "util.delete",
        "Save STEP of this part" | "Save STEP" | "Save STEP of the whole project (one file)" => "file.save_step",
        "Open (draw in it)" => "sketch.edit",
        "Move out (to the project)" => "ui.move_up",
        m::ARRAY => "tree.array",
        m::NEGATIVE => "combine.negative",
        m::NEGATIVE_OFF => "combine.negative_off",
        m::APPLY => "combine.cut",
        m::FIX | m::FIX_OFF => "struct.fix",
        m::JOIN | m::JOIN_OFF => "struct.join",
        m::STL => "file.save_stl",
        m::STL_PLACED => "print.pose",
        m::STL_ALL => "file.save_stl_all",
        array::CHANGE | array::AGAIN => "tree.array",
        array::APART => "struct.unshare",
        array::SKIP => "ui.row_remove",
        crate::through_panel::OWN => "struct.unshare",
        crate::hole_panel::HERE => "model.hole",
        crate::deleting::MENU => "edit.scissors",
        crate::addons::fasteners::TAG => "std.threadform.a",
        crate::addons::fasteners::UNTAG => "std.threadform.c",
        crate::addons::vase::CHANGE => "std.vase",
        crate::addons::gears::CHANGE => "std.gear",
        crate::project::recognising::MENU => "model.extrude",
        crate::mesh_panel::SECTION => "view.section",
        // the pieces of a sketch
        "Take the set size away" => "sketch.dimension",
        "Move (by numbers)" | "Move from point to point" => "mod2d.move",
        "Pick the whole outline" => "sketch.chain",
        "Make auxiliary" | "Make real again" => "sketch.aux",
        crate::select_way::MENU_REAL_LINES => "sketch.select",
        crate::mirror_tool::MENU_MIRROR => "sketch.mirror",
        crate::helper_tool::MENU_TURN => "mod2d.turn",
        // the folder lines of the tree
        crate::tree_view::HIDE => "view.eye_off",
        crate::tree_view::SHOW => "view.eye_on",
        crate::tree_view::FOLD => "tree.collapse",
        crate::tree_view::REMOVE => "util.delete",
        _ => return None,
    })
}

impl App {
    fn wants_list(&self) -> bool {
        self.set.s("view.right_menu") == "list"
    }

    /// the lines of the old menu that fit what More was opened for, under these buttons of the menu of tools
    pub(crate) fn more_for(&self, on: On, buttons: &[Button]) -> Vec<String> {
        if matches!(on, On::Node(n) | On::Face(n, _) if n >= self.project.nodes.len()) {
            return vec![];
        }
        let mut v = self.menu_items(on);
        // (an edge: none of the lines acts on an edge; the steps of its part stay)
        if buttons.contains(&Button::Fillet) {
            v.retain(|l| is_step(l));
        } else if matches!(on, On::Face(..)) {
            v.retain(|l| is_step(l) || of_a_face(l));
            if buttons.contains(&Button::Sketch) {
                v.retain(|l| l != "Add material here (sketch)");
            }
        }
        v.retain(|l| !a_tool(l, buttons));
        v
    }

    /// what More knows when it is opened
    pub(crate) fn more_open(&self, on: On, rest: Vec<Button>) -> Open {
        let made = match on {
            On::Face(node, tri) => self.step_that_made(node, tri),
            _ => None,
        };
        Open { rest, made, ..Open::default() }
    }

    // the step (from 1) of the history that made the face of this triangle (doc_face.rs says it in words)
    fn step_that_made(&self, node: usize, tri: usize) -> Option<usize> {
        let face = *self.part_of(node)?.face_of.get(tri)? as usize;
        let Kind::Part(d) = &self.project.nodes[self.project.owner(node)].kind else { return None };
        let said = d.made_words(face, &mut Replays::default())?;
        match said.rsplit_once("(step ") {
            Some((_, after)) => after.split(|c: char| !c.is_ascii_digit()).next()?.parse().ok(),
            // (the body made from numbers is the first step)
            None => (said.starts_with("vase ") || said.starts_with("gear,")).then_some(1),
        }
    }

    // the lines before they are put into groups
    fn menu_all(&self, on: On) -> Vec<String> {
        if self.menu_more.rest.is_empty() {
            self.menu_items(on)
        } else {
            self.more_for(on, &self.menu_more.rest)
        }
    }

    /// the lines of the open list menu, as they stand in it
    pub(crate) fn menu_shown(&self, on: On) -> Vec<String> {
        let mut v = self.menu_all(on);
        if self.wants_list() {
            return v;
        }
        // one saving alone needs no line that opens it
        let group = v.iter().filter(|l| is_export(l)).count() > 1;
        if group {
            v.retain(|l| !is_export(l));
            v.push(EXPORT.into());
        }
        if v.iter().any(|l| is_step(l)) {
            v.retain(|l| !is_step(l));
            v.insert(0, HISTORY.into());
        }
        v
    }

    /// the lines a group line opens beside the menu; the step that made the clicked face is the first
    pub(crate) fn menu_side(&self, on: On, group: &str) -> Vec<String> {
        let mut v = self.menu_all(on);
        v.retain(|l| if group == HISTORY { is_step(l) } else { group == EXPORT && is_export(l) });
        if group == HISTORY {
            if let Some(k) = v.iter().position(|l| self.is_made(l)) {
                let line = v.remove(k);
                v.insert(0, line);
            }
        }
        v
    }

    /// the line of the step that made the clicked face
    pub(crate) fn is_made(&self, line: &str) -> bool {
        self.menu_more.made.is_some_and(|m| match step_of(line) {
            Some((n, _)) => n == m,
            None => m == 1 && is_step(line),
        })
    }

    fn menu_width(&self, lines: &[String]) -> f64 {
        if self.wants_list() {
            return self.set.n("layout.menu_width") * 0.62;
        }
        // (a picture in front, the arrow of a group behind)
        let widest = lines.iter().map(|l| crate::letters::wide(&words(l).0).ceil()).fold(0.0, f64::max);
        gn!(menu.right_width).max(widest + 64.0).min(self.size.0 as f64 - 2.0 * EDGE)
    }

    fn menu_row_height(&self) -> f64 {
        if self.wants_list() {
            self.row_h()
        } else {
            gn!(menu.right_row)
        }
    }

    /// the open list menu and, when a group is open, its list beside: each with its lines
    pub(crate) fn menu_columns(&self) -> Vec<(Column, Vec<String>)> {
        let Some((on, x, y)) = self.menu else { return vec![] };
        let lines = self.menu_shown(on);
        let (w, row) = (self.menu_width(&lines), self.menu_row_height());
        let main = Column::new(x, y - PAD, y, w, PAD, PAD, row, lines.len(), self.menu_more.top, self.size);
        let group = self.menu_more.side.and_then(|(g, top)| {
            let k = lines.iter().position(|l| l == g)?.checked_sub(main.first).filter(|k| *k < main.shown)?;
            Some((g, top, main.at(k)))
        });
        let mut out = vec![(main, lines)];
        if let Some((g, top, at)) = group {
            let side = self.menu_side(on, g);
            let wide = self.menu_width(&side);
            // to the right when there is room, else to the left
            let right = main.x + main.w + 3.0;
            let sx = if right + wide <= self.size.0 as f64 - EDGE { right } else { main.x - wide - 3.0 };
            out.push((Column::new(sx, at[1] - PAD, at[1] + at[3] + PAD, wide, PAD, PAD, row, side.len(), top, self.size), side));
        }
        out
    }

    /// the lines that are shown and their places (x, y, width, height); those of the list beside come after the menu's own
    pub(crate) fn menu_boxes(&self) -> Vec<(String, [f64; 4])> {
        self.menu_columns().iter().flat_map(|(c, lines)| (0..c.shown).map(|k| (lines[c.first + k].clone(), c.at(k)))).collect()
    }

    /// a press while a list menu is open. false: none was open
    pub(crate) fn menu_press(&mut self, sx: f64, sy: f64, button: &str) -> bool {
        let Some((on, ..)) = self.menu else { return false };
        let columns = self.menu_columns();
        // (the list beside lies over the menu where they meet)
        for (k, (c, lines)) in columns.iter().enumerate().rev().filter(|x| button == "left" && x.1 .0.over(sx, sy)) {
            if let Some(by) = c.mark(sx, sy) {
                let top = c.turned(by);
                match (k, &mut self.menu_more.side) {
                    (0, _) => self.menu_more.top = top,
                    (_, Some(s)) => s.1 = top,
                    _ => {}
                }
                return true;
            }
            let Some(line) = c.row_under(sx, sy).map(|n| lines[c.first + n].clone()) else { return true };
            if !self.wants_list() && (line == HISTORY || line == EXPORT) {
                let group = if line == HISTORY { HISTORY } else { EXPORT };
                let open = self.menu_more.side.is_some_and(|s| s.0 == group);
                self.menu_more.side = (!open).then_some((group, 0));
                self.record(&format!("  menu: {group}"));
                return true;
            }
            self.menu = None;
            self.menu_do(on, &line);
            return true;
        }
        self.menu = None;
        true
    }

    /// the wheel while a menu of a right click is open: a menu higher than the window scrolls. true: a menu is open
    pub(crate) fn menu_wheel(&mut self, notches: f64) -> bool {
        let by = if notches > 0.0 { -1 } else { 1 };
        if self.tools_menu.is_some() {
            self.tools_turn(by);
            return true;
        }
        if self.menu.is_none() {
            return false;
        }
        let columns = self.menu_columns();
        match (columns.get(1).filter(|c| c.0.over(self.mouse.0, self.mouse.1)), &mut self.menu_more.side) {
            (Some((c, _)), Some(s)) => s.1 = c.turned(by),
            _ => self.menu_more.top = columns.first().map_or(0, |c| c.0.turned(by)),
        }
        true
    }

    /// one row with its picture, as the menu of tools and the list menus draw it; `true`: the mouse is on it
    pub(crate) fn menu_row(&self, c: &mut Canvas, r: [f64; 4], icon: Option<&str>, name: &str, marked: bool) -> bool {
        let under = self.under_mouse((r[0], r[1], r[2], r[3]));
        let kind = if under { Plate::Over } else { Plate::Plain };
        self.plate_on(c, (r[0] + 3.0, r[1] + 1.0, r[2] - 6.0, r[3] - 2.0), kind, self.col("panel"));
        if marked {
            c.rect(r[0] + 4.0, r[1] + 3.0, 3.0, r[3] - 6.0, self.col("active_mark"));
        }
        if let Some(icon) = icon {
            let pal = self.palette(self.plate_ground(kind, self.col("panel")));
            let side = (r[3] - 6.0).min(22.0);
            crate::icons::draw_in(c, icon, r[0] + 10.0, (r[1] + (r[3] - side) / 2.0).round(), side, &pal);
        }
        let text = crate::letters::fit_dots(name, r[2] - 48.0);
        c.letters(r[0] as isize + 40, (r[1] + r[3] / 2.0) as isize - 8, &text, self.col("text"));
        under
    }

    /// the marks of a column that scrolls: an arrow where there is more
    pub(crate) fn menu_marks(&self, c: &mut Canvas, col: &Column) {
        if !col.scrolls() {
            return;
        }
        let x = col.x + col.w / 2.0;
        if col.first > 0 {
            self.wedge(c, x, col.y + col.head + MARK / 2.0, 6.0, '^', self.col("text"));
        }
        if col.first + col.shown < col.all {
            self.wedge(c, x, col.at(col.shown)[1] + MARK / 2.0, 6.0, 'v', self.col("text"));
        }
    }

    /// the open list menu and the list beside it
    pub(crate) fn menu_paint(&self, c: &mut Canvas) {
        let columns = self.menu_columns();
        let list = self.wants_list();
        let mut tip = None;
        for (k, (col, lines)) in columns.iter().enumerate() {
            self.window_box(c, (col.x, col.y, col.w, col.h), 0.0);
            for n in 0..col.shown {
                let line = &lines[col.first + n];
                let r = col.at(n);
                let (label, about) = if list { App::menu_words(line) } else { words(line) };
                let under = if list {
                    let b = (r[0], r[1], r[2], r[3]);
                    let under = self.under_mouse(b);
                    if under {
                        self.row_bar(c, (r[0] + 2.0, r[1], r[2] - 4.0, r[3]), true, self.col("panel"));
                    }
                    c.letters(r[0] as isize + 10, Self::line_in(b), crate::letters::fit(&label, r[2] - 14.0), self.col("text"));
                    under
                } else {
                    let group = line == HISTORY || line == EXPORT;
                    let under = self.menu_row(c, r, picture(line), &label, k > 0 && self.is_made(line));
                    if group {
                        self.wedge(c, r[0] + r[2] - 14.0, r[1] + r[3] / 2.0, 4.0, '>', self.col("text_dim"));
                    }
                    under
                };
                // (with a list open beside, only its lines say what they do: a tip of the menu would cover it)
                if under && k + 1 == columns.len() {
                    tip = Some((*col, r[1], about));
                }
            }
            self.menu_marks(c, col);
        }
        // what the row under the mouse does, beside the menu
        if let Some((col, top, about)) = tip.filter(|_| self.show.is_none()) {
            let wide = crate::letters::wide(&about).ceil() + 16.0;
            // (on the other side: clear of the menu too, when the tip is of a list beside it)
            let left = columns.iter().map(|c| c.0.x).fold(col.x, f64::min);
            let tx = if col.x + col.w + 6.0 + wide < self.size.0 as f64 { col.x + col.w + 6.0 } else { (left - wide - 6.0).max(4.0) };
            self.tip_box(c, tx, top - 2.0, &about, self.col("text"));
        }
    }
}
