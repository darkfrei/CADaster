// the panel of the Fillet button: the radius, and the edges of the active part to tick (their
// number, length and faces). The ticked ones are drawn over the picture. Nothing here changes the
// model: OK (Enter) sends ONE text command (fillet ..., doc_fillet.rs), Esc cancels. The same panel
// opens for a fillet that is there already (right click on the part: Change step): it lists the
// edges of the body before that step. A click on an edge in the view ticks it too: the program
// finds the edge under the mouse for Measure, the panel only asks it. Smooth edges are left out. Edges that run
// on into each other are ticked together (each keeps its row, which says how many go with it); the command names
// one of them, the fillet takes the others along.
// The panel of the Chamfer button stands below: the same list of edges (`Filleting`, with `cut` for the numbers of a chamfer).
use crate::app::{App, Mode, Sel, Tool};
use crate::doc::short;
use crate::fillet::{EdgeRow, Legs};
use crate::named::{Kind as Name, Named};
use crate::panels::{self, Panel};
use crate::view::Canvas;

/// the key of the button (it has no letter)
pub(crate) const KEY: char = '\u{e007}';
#[allow(dead_code)]
const LINE: f64 = crate::gui_numbers::default::panel::list_row;
/// where the first edge stands under the top of the panel
const HEAD: f64 = 82.0;

/// the state while the panel is open
#[derive(Clone, Debug)]
pub(crate) struct Filleting {
    /// the row of the part
    pub node: usize,
    /// the step that is changed (from 1); None: a new fillet
    pub step: Option<usize>,
    pub typed: String,
    /// the radius is the one the panel opened with: the first digit replaces it
    fresh: bool,
    /// the edges that can take a fillet
    pub rows: Vec<EdgeRow>,
    pub on: Vec<u32>,
    /// what was ticked when the panel opened: only a change is written into the command
    pub(crate) was: Vec<u32>,
    /// the first edge that is shown (the wheel scrolls)
    pub scroll: usize,
    /// the edges are cut by a chamfer: what the panel Chamfer has beside the list; None: a fillet
    pub cut: Option<Cutting>,
}

/// what the slot of the tool panel (panels.rs) needs to know
pub(crate) static PANEL: Panel = Panel {
    name: "fillet",
    opens: |_, c| c == KEY,
    open: |app, _| app.fillet_open(None),
    title: |_| Some((String::from("Fillet"), "fillet")),
    tall: |app| Some(app.fillet_size().1),
    accept: App::fillet_ok,
    cancel: App::fillet_cancel,
    key: App::fillet_key,
    press: App::fillet_press,
    moved: |app, sx, sy| {
        let on = panels::over(app, sx, sy);
        if on {
            (app.hover, app.hover_edge, app.hover_sel) = (None, None, Sel::None);
        }
        on
    },
    wheel: App::fillet_wheel,
    paint: App::fillet_paint,
    named: App::fillet_named,
    reveal: App::edge_reveal,
    // the edges of the list belong to the body before this command
    ran: |app, cmd| {
        if !matches!(cmd.split_whitespace().next(), Some("edges" | "list" | "regions" | "measure")) {
            app.panel.shut();
        }
    },
    ..Panel::NONE
};

/// what lies under a point of the panel
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Spot {
    Row(usize),
    /// the button Remove (a fillet that is there already)
    Remove,
    Panel,
}

impl App {
    pub(crate) fn rounding(&self) -> Option<&Filleting> {
        self.panel.get()
    }

    fn rounding_mut(&mut self) -> Option<&mut Filleting> {
        self.panel.get_mut()
    }

    /// opens the panel for the active part; `step`: the fillet step to change (from 1)
    pub(crate) fn fillet_open(&mut self, step: Option<usize>) {
        // a preview of another panel goes first: the edges are those of the written body
        panels::leave(self);
        // the part that is selected, else the active one (through_panel.rs)
        if let Err(e) = step.map_or_else(|| self.work_on_chosen("fillet"), |_| Ok(())) {
            self.note = format!("! {e}");
            return;
        }
        let node = self.project.part;
        let edges = match self.project.has_part() && self.part_doc().part.is_some() {
            true => self.project.guard("fillet radius 1 edge 0").and_then(|_| self.part_doc().edge_rows(step)),
            false => Err(String::from("fillet: no part with a body is active (activate row <part>, or pull a sketch first)")),
        };
        let rows = match edges {
            Ok(r) => r.into_iter().filter(|r| r.outer.is_some()).collect::<Vec<_>>(),
            Err(e) => {
                self.note = format!("! {e}");
                return;
            }
        };
        if rows.is_empty() {
            self.note = String::from("! fillet: no edge of this part can take a fillet (all its edges are smooth, or lie on a screw face)");
            return;
        }
        let had = step.and_then(|n| self.part_doc().fillet_of(n));
        let radius = had.as_ref().map(|h| h.0).or(self.part_doc().fillet_last()).unwrap_or(2.0);
        let on = had.map(|h| h.1).unwrap_or_default();
        (self.mode, self.menu) = (Mode::Model, None);
        self.tool(Tool::Select);
        panels::open(self, &PANEL, Filleting { node, step, typed: short(radius), fresh: true, rows, was: on.clone(), on, scroll: 0, cut: None });
        self.note = String::from("fillet: tick edges in the panel or click them in the view, type the radius; Enter accepts, Esc cancels");
    }

    /// the one command the panel stands for
    pub(crate) fn fillet_command(&self) -> Result<String, String> {
        let f = self.rounding().ok_or("no fillet panel is open")?;
        let radius = f.typed.replace(',', ".").parse::<f64>().ok().filter(|r| *r > 0.0).ok_or("fillet: type a radius in mm above 0")?;
        if f.on.is_empty() {
            return Err(String::from("fillet: tick at least one edge"));
        }
        // one edge names its whole chain (all of it is ticked)
        let first = |e: &&u32| f.rows.iter().find(|r| r.id == **e).is_none_or(|r| f.on.iter().find(|o| r.chain.contains(o)).is_none_or(|o| o == *e));
        let edges: String = f.on.iter().filter(first).map(|e| format!(" edge {e}")).collect();
        Ok(match f.step {
            None => format!("fillet radius {radius}{edges}"),
            Some(n) if f.on == f.was => format!("fillet change step {n} radius {radius}"),
            Some(n) => format!("fillet change step {n} radius {radius}{edges}"),
        })
    }

    fn fillet_ok(&mut self) {
        match self.fillet_command() {
            // carried out: the panel closes (`ran`); refused: it stays, the note says what to change
            Ok(cmd) => {
                self.run(&cmd);
            }
            Err(e) => self.note = format!("! {e}"),
        }
    }

    /// the button Remove: the fillet that is changed goes, by its own command
    fn fillet_remove(&mut self) {
        if let Some(n) = self.rounding().and_then(|f| f.step) {
            self.run(&format!("fillet remove step {n}"));
        }
    }

    fn fillet_cancel(&mut self) {
        self.panel.shut();
        self.note = String::from("fillet: cancelled");
    }

    /// how many edges fit, and the height of the panel
    fn fillet_size(&self) -> (usize, f64) {
        let n = self.rounding().map_or(0, |f| f.rows.len());
        let room = ((self.size.1 as f64 - self.bar_h() - 60.0 - HEAD - 8.0) / gn!(panel.list_row)).floor().max(3.0) as usize;
        let vis = n.min(room);
        (vis, HEAD + vis as f64 * gn!(panel.list_row) + 8.0)
    }

    /// the button Remove: x, y, width, height
    pub(crate) fn fillet_remove_box(x: f64, y: f64) -> (f64, f64, f64, f64) {
        (x + 180.0, y + 56.0, 60.0, 22.0)
    }

    pub(crate) fn fillet_spot(&self, sx: f64, sy: f64) -> Option<Spot> {
        let f = self.rounding()?;
        let (x, y) = panels::corner(self);
        if !panels::over(self, sx, sy) {
            return None;
        }
        let r = Self::fillet_remove_box(x, y);
        if f.step.is_some() && sx >= r.0 && sx < r.0 + r.2 && sy >= r.1 && sy < r.1 + r.3 {
            return Some(Spot::Remove);
        }
        let vis = self.fillet_size().0;
        let k = ((sy - y - HEAD) / gn!(panel.list_row)).floor();
        Some(match k >= 0.0 && (k as usize) < vis {
            true => Spot::Row(f.scroll + k as usize),
            false => Spot::Panel,
        })
    }

    fn fillet_tick(&mut self, id: u32) {
        let Some(f) = self.rounding_mut() else { return };
        let row = f.rows.iter().find(|r| r.id == id);
        let words = row.map(EdgeRow::text).unwrap_or_default();
        // the edge first, then those that go with it
        let mut all = vec![id];
        all.extend(row.iter().flat_map(|r| &r.chain).filter(|e| **e != id));
        let had = f.on.contains(&id);
        f.on.retain(|e| !all.contains(e));
        if !had {
            f.on.extend(all);
        }
        self.note = format!("{} {words}", if had { "-" } else { "+" });
    }

    /// a click: the panel, or an edge of the part in the view. true: used
    fn fillet_press(&mut self, sx: f64, sy: f64) -> bool {
        match self.fillet_spot(sx, sy) {
            Some(Spot::Remove) => self.fillet_remove(),
            Some(Spot::Row(k)) => {
                if let Some(id) = self.rounding().and_then(|f| f.rows.get(k)).map(|r| r.id) {
                    self.fillet_tick(id);
                }
            }
            Some(Spot::Panel) => {}
            None => {
                if sy < self.bar_h() || sx < self.tree_w() {
                    return false;
                }
                match self.fillet_under() {
                    Some(id) => self.fillet_tick(id),
                    None => return false,
                }
            }
        }
        true
    }

    // the edge of the list that lies under the mouse in the view (hover_edge is what Measure takes)
    fn fillet_under(&self) -> Option<u32> {
        let (f, (node, _)) = (self.rounding()?, self.hover_edge?);
        // (at every place of the model)
        if self.project.owner(node) != self.project.owner(f.node) {
            return None;
        }
        self.edge_id_under(&f.rows)
    }

    /// the edge under the mouse by its number in the commands (`edges`); `rows`: the edges of the part it lies on
    pub(crate) fn edge_id_under(&self, rows: &[EdgeRow]) -> Option<u32> {
        let (node, e) = self.hover_edge?;
        let p = self.part_of(node)?;
        // the picture is made of short straight pieces: their ends lie on the edge
        let (t, s) = self.project.pose_of(node);
        let back = crate::project::back(&t);
        let line: Vec<[f64; 3]> = p.edges.get(e)?.iter().map(|&i| {
            let q = p.points[i as usize];
            crate::project::apply(&back, [q[0] - s[0], q[1] - s[1], q[2] - s[2]])
        }).collect();
        let (a, b) = (*line.first()?, *line.last()?);
        let half = [0, 1, 2].map(|i| (a[i] + b[i]) / 2.0);
        let mid = if line.len() > 2 { line[line.len() / 2] } else { half };
        rows.iter().filter(|r| [a, b, mid].iter().all(|q| r.away(*q) < num!(march.reach.window_edge_id_under))).map(|r| r.id).next()
    }

    /// a key while the panel is open. true: used
    fn fillet_key(&mut self, c: char) -> bool {
        let Some(f) = self.rounding_mut() else { return false };
        match c {
            '0'..='9' | '.' | ',' => {
                if std::mem::take(&mut f.fresh) {
                    f.typed.clear();
                }
                f.typed.push(if c == ',' { '.' } else { c });
            }
            '\x08' => {
                f.fresh = false;
                f.typed.pop();
            }
            '\t' => {}
            // the button once more
            KEY => self.fillet_cancel(),
            '\n' | '\x1b' => return false,
            // keys that only change the view leave the panel alone
            'x' | 'h' | 'f' | '!' | 'g' | '~' => return false,
            _ => {
                self.panel.shut();
                return false;
            }
        }
        true
    }

    /// the wheel over the panel scrolls the edges. true: used
    fn fillet_wheel(&mut self, notches: f64) -> bool {
        if self.fillet_spot(self.mouse.0, self.mouse.1).is_none() {
            return false;
        }
        let (vis, _) = self.fillet_size();
        if let Some(f) = self.rounding_mut() {
            f.scroll = (f.scroll as f64 - notches * 3.0).clamp(0.0, f.rows.len().saturating_sub(vis) as f64) as usize;
        }
        true
    }

    /// the ticked edges over the picture, and the panel
    fn fillet_named(&self) -> Vec<Named> {
        let Some(f) = self.rounding() else { return vec![] };
        let (x, y) = panels::corner(self);
        let mut all = vec![Named::new(Name::Field, "Radius", (x + 70.0, y + 31.0, 100.0, 22.0))];
        if f.step.is_some() {
            all.push(Named::new(Name::Button, "Remove", Self::fillet_remove_box(x, y)));
        }
        all.extend(self.edge_lines(f, x, y + HEAD, self.fillet_size().0));
        all
    }

    fn chamfer_named(&self) -> Vec<Named> {
        let Some((f, cut)) = self.rounding().and_then(|f| Some((f, f.cut.as_ref()?))) else { return vec![] };
        let (x, y) = panels::corner(self);
        let mut all = vec![];
        for (spot, b) in self.chamfer_boxes() {
            all.push(match spot {
                CutSpot::Kind(k) => Named::new(Name::Tab, KINDS[k].1, b),
                CutSpot::First => Named::new(Name::Field, "Size", b),
                CutSpot::Second => Named::new(Name::Field, if cut.kind == Kind::Angle { "Angle" } else { "Size 2" }, b),
                CutSpot::Flip => Named::new(Name::Button, "Flip", b),
                CutSpot::Chain => Named::new(Name::Button, "Chain", b),
                CutSpot::Remove => Named::new(Name::Button, "Remove", b),
                _ => continue,
            });
        }
        all.extend(self.edge_lines(f, x, y + CHAMFER_HEAD, self.chamfer_size().0));
        all
    }

    // the lines of the list of edges: "edge 12", also those that are scrolled out
    fn edge_lines(&self, f: &Filleting, x: f64, top: f64, vis: usize) -> Vec<Named> {
        let tall = gn!(panel.list_row);
        f.rows.iter().enumerate().map(|(k, r)| {
            let seen = k >= f.scroll && k < f.scroll + vis;
            let y = top + if seen { (k - f.scroll) as f64 * tall } else { 0.0 };
            let mut n = Named::new(Name::Line, format!("edge {}", r.id), (x + 20.0, y, 120.0, tall));
            n.hidden = (!seen).then_some(k);
            n
        }).collect()
    }

    fn edge_reveal(&mut self, k: usize) {
        if let Some(f) = self.rounding_mut() {
            f.scroll = k.min(f.rows.len().saturating_sub(1));
        }
        let vis = if self.rounding().is_some_and(|f| f.cut.is_some()) { self.chamfer_size().0 } else { self.fillet_size().0 };
        if let Some(f) = self.rounding_mut() {
            f.scroll = f.scroll.min(f.rows.len().saturating_sub(vis));
        }
    }

    fn fillet_paint(&self, c: &mut Canvas) {
        let Some(f) = self.rounding() else { return };
        let (w, h) = self.size;
        let col = |name: &str| self.set.color(&format!("colors.{name}"));
        let (t, s) = self.project.pose_of(f.node);
        let hover = match self.fillet_spot(self.mouse.0, self.mouse.1) {
            Some(Spot::Row(k)) => Some(k),
            _ => None,
        };
        c.bold = 2.0;
        // the row under the mouse shows all the edges it ticks
        let with = |r: &EdgeRow| hover.and_then(|h| f.rows.get(h)).is_some_and(|h| h.id == r.id || h.chain.contains(&r.id));
        for r in &f.rows {
            let color = match (with(r), f.on.contains(&r.id)) {
                (true, _) => col("hover_edge"),
                (false, true) => col("selected"),
                _ => continue,
            };
            let seen: Vec<[f64; 3]> = r.points.iter().map(|p| {
                let q = crate::project::apply(&t, *p);
                self.view.at(&[0, 1, 2].map(|i| q[i] + s[i]), w, h)
            }).collect();
            for l in seen.windows(2) {
                c.line(l[0], l[1], color, None, false);
            }
        }
        c.bold = 0.0;
        let (x, y) = panels::corner(self);
        let (vis, ph) = self.fillet_size();
        self.panel_box(c, x, y, ph);
        self.head_paint(c, x, y, gn!(panel.width) - 2.0, &f.step.map_or(String::from("Fillet"), |n| format!("Fillet, step {n}")));
        c.letters(x as isize + 10, y as isize + 34, "Radius", col("text"));
        self.field(c, (x + 70.0, y + 31.0, 100.0, 22.0), &f.typed, true, col("text"));
        c.letters(x as isize + 178, y as isize + 34, "mm", col("text_dim"));
        c.letters(x as isize + 10, y as isize + 60, &format!("{} of {}{} ticked", f.on.len(), f.rows.len(), if f.step.is_some() { "" } else { " edges" }), col("text_dim"));
        if f.step.is_some() {
            self.plate(c, Self::fillet_remove_box(x, y), "Remove", false, true);
        }
        let bar = f.rows.len() > vis;
        let most = gn!(panel.width) - 36.0 - if bar { 12.0 } else { 0.0 };
        for (i, (k, r)) in f.rows.iter().enumerate().skip(f.scroll).take(vis).enumerate() {
            let ry = y + HEAD + i as f64 * gn!(panel.list_row);
            let on = f.on.contains(&r.id);
            if hover == Some(k) {
                self.row_bar(c, (x + 2.0, ry - 1.0, gn!(panel.width) - 6.0, gn!(panel.list_row)), false, col("panel"));
            }
            self.tick(c, x + 8.0, ry + 1.0, on, true);
            // "7: 40  1 top / 1 side 0"; a circle by its diameter, an arc by its radius, the kind of the others;
            // "7 +3:" three more edges go with it
            let size = match (r.kind, r.round) {
                ("circle", Some((_, q))) => format!("D{}", short(q * 2.0)),
                ("arc", Some((_, q))) => format!("arc R{}", short(q)),
                ("line", _) => short(r.length),
                (kind, _) => format!("{kind} {}", short(r.length)),
            };
            let more = if r.chain.is_empty() { String::new() } else { format!(" +{}", r.chain.len() - 1) };
            let text = format!("{}{more}: {size}  {} / {}", r.id, r.faces[0], r.faces[1]);
            c.letters(x as isize + 26, ry as isize, &crate::letters::fit_dots(&text, most), col("text"));
        }
        if bar {
            let (top, len, all) = (y + HEAD, gn!(panel.list_row) * vis as f64, f.rows.len() as f64);
            self.scroll_bar(c, (x + gn!(panel.width) - 12.0, top, 7.0, len), vis as f64 / all, f.scroll as f64 / all);
        }
    }
}

// ---------------------------------------------------------------- the panel Chamfer
// The list, its ticks and the edge under the mouse are those of the panel Fillet (`rounding`, `fillet_tick`,
// `fillet_under`); it has more fields over the list, so it has its own places, painting and command.

/// the internal key of the button Chamfer (the letter for it: settings, keys.chamfer)
pub(crate) const CHAMFER_KEY: char = '\u{e008}';
/// where the first edge stands under the top of this panel
const CHAMFER_HEAD: f64 = 182.0;

/// which numbers a chamfer has
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Kind {
    Equal,
    Two,
    Angle,
}

const KINDS: [(Kind, &str, f64); 3] = [(Kind::Equal, "Equal", 60.0), (Kind::Two, "Two legs", 80.0), (Kind::Angle, "Leg, angle", 94.0)];

/// what the panel Chamfer has beside the list of edges; its first number is `Filleting::typed`
#[derive(Clone, Debug)]
pub(crate) struct Cutting {
    pub kind: Kind,
    /// the second number for each kind that has one: the second leg, the angle
    pub second: [String; 2],
    /// the second number is the active field
    pub on_second: bool,
    /// the first digit replaces the second number
    fresh: bool,
    /// the second face (as the row names it) of the first edge gets the first leg
    pub flip: bool,
    pub chain: bool,
    /// what the step had when the panel opened (the words flip, chain)
    had: Option<(bool, bool)>,
    /// the edges of the step are named by `between`, the second face first
    second_first: bool,
}

impl Cutting {
    fn second(&mut self) -> Option<&mut String> {
        match self.kind {
            Kind::Equal => None,
            Kind::Two => Some(&mut self.second[0]),
            Kind::Angle => Some(&mut self.second[1]),
        }
    }
}

pub(crate) static CHAMFER: Panel = Panel {
    name: "chamfer",
    opens: |_, c| c == CHAMFER_KEY,
    open: |app, _| app.chamfer_open(None),
    title: |_| Some((String::from("Chamfer"), "chamfer")),
    tall: |app| Some(app.chamfer_size().1),
    accept: App::chamfer_ok,
    cancel: App::chamfer_cancel,
    key: App::chamfer_key,
    press: App::chamfer_press,
    wheel: App::chamfer_wheel,
    paint: App::chamfer_paint,
    named: App::chamfer_named,
    reveal: App::edge_reveal,
    // over the panel nothing of the view lights up; the edges belong to the body before this command
    moved: PANEL.moved,
    ran: PANEL.ran,
    ..Panel::NONE
};

/// what lies under a point of the panel Chamfer
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum CutSpot {
    Kind(usize),
    First,
    Second,
    Flip,
    Chain,
    Remove,
    Row(usize),
    Panel,
}

type Area = (f64, f64, f64, f64);

impl App {
    /// the edges of the active part that a tool can take (`probe`: a line the guard is asked with); `step`: of the
    /// body before that step
    fn edges_to_tick(&self, word: &str, probe: &str, step: Option<usize>) -> Result<Vec<EdgeRow>, String> {
        if !self.project.has_part() || self.part_doc().part.is_none() {
            return Err(format!("{word}: no part with a body is active (activate row <part>, or pull a sketch first)"));
        }
        self.project.guard(probe)?;
        let rows: Vec<EdgeRow> = self.part_doc().edge_rows(step)?.into_iter().filter(|r| r.outer.is_some()).collect();
        match rows.is_empty() {
            true => Err(format!("{word}: no edge of this part can take a {word} (all its edges are smooth, or lie on a screw face)")),
            false => Ok(rows),
        }
    }

    /// opens the panel for the active part; `step`: the chamfer step to change (from 1)
    pub(crate) fn chamfer_open(&mut self, step: Option<usize>) {
        panels::leave(self);
        // the part that is selected, else the active one (through_panel.rs)
        if let Err(e) = step.map_or_else(|| self.work_on_chosen("chamfer"), |_| Ok(())) {
            self.note = format!("! {e}");
            return;
        }
        let rows = match self.edges_to_tick("chamfer", "chamfer size 1 edge 0", step) {
            Ok(r) => r,
            Err(e) => {
                self.note = format!("! {e}");
                return;
            }
        };
        let had = step.and_then(|n| self.part_doc().chamfer_of(n));
        let legs = had.as_ref().map(|h| h.legs).or(self.part_doc().chamfer_last()).unwrap_or(Legs::Equal(1.0));
        // (a kind that is chosen later starts with the same leg, and with half a square corner)
        let (kind, second) = match legs {
            Legs::Equal(a) => (Kind::Equal, [short(a), String::from("45")]),
            Legs::Two(_, b) => (Kind::Two, [short(b), String::from("45")]),
            Legs::Angle(a, w) => (Kind::Angle, [short(a), short(w)]),
        };
        let (flip, chain) = had.as_ref().map_or((false, true), |h| (h.flip != h.second, h.chain));
        let cut = Cutting { kind, second, on_second: false, fresh: true, flip, chain, had: had.as_ref().map(|h| (h.flip, h.chain)), second_first: had.as_ref().is_some_and(|h| h.second) };
        let on = had.map(|h| h.edges).unwrap_or_default();
        let node = self.project.part;
        (self.mode, self.menu) = (Mode::Model, None);
        self.tool(Tool::Select);
        panels::open(self, &CHAMFER, Filleting { node, step, typed: short(legs.first()), fresh: true, rows, was: on.clone(), on, scroll: 0, cut: Some(cut) });
        self.note = String::from("chamfer: tick edges in the panel or click them in the view, type the size (Tab: the second number); Enter accepts, Esc cancels");
    }

    /// the one command the panel stands for
    pub(crate) fn chamfer_command(&self) -> Result<String, String> {
        let f = self.rounding().ok_or("no chamfer panel is open")?;
        let c = f.cut.as_ref().ok_or("no chamfer panel is open")?;
        let number = |t: &str, what: &str| t.replace(',', ".").parse::<f64>().ok().filter(|r| *r > 0.0).ok_or(format!("chamfer: type {what} above 0"));
        let size = number(&f.typed, "a size in mm")?;
        let mut line = match c.kind {
            Kind::Equal => format!("size {size}"),
            Kind::Two => format!("size {size} size2 {}", number(&c.second[0], "a second size in mm")?),
            Kind::Angle => format!("size {size} angle {}", number(&c.second[1], "an angle in degrees")?),
        };
        if f.on.is_empty() {
            return Err(String::from("chamfer: tick at least one edge"));
        }
        let edges = f.step.is_none() || f.on != f.was;
        // edges by number: the first face is that of the row; else what the step named first
        let flip = c.kind != Kind::Equal && c.flip != (c.second_first && !edges);
        if c.kind != Kind::Equal && flip != c.had.is_some_and(|h| h.0) {
            line += if flip { " flip on" } else { " flip off" };
        }
        if !c.chain && (edges || c.had.is_some_and(|h| h.1)) {
            line += " chain off";
        } else if c.chain && c.had.is_some_and(|h| !h.1) {
            line += " chain on";
        }
        if edges {
            // one edge names its whole chain (all of it is ticked); with chain off each is named
            let first = |e: &&u32| !c.chain || f.rows.iter().find(|r| r.id == **e).is_none_or(|r| f.on.iter().find(|o| r.chain.contains(o)).is_none_or(|o| o == *e));
            line += &f.on.iter().filter(first).map(|e| format!(" edge {e}")).collect::<String>();
        }
        Ok(match f.step {
            None => format!("chamfer {line}"),
            Some(n) => format!("chamfer change step {n} {line}"),
        })
    }

    fn chamfer_ok(&mut self) {
        match self.chamfer_command() {
            // carried out: the panel closes (`ran`); refused: it stays, the note says what to change
            Ok(cmd) => {
                self.run(&cmd);
            }
            Err(e) => self.note = format!("! {e}"),
        }
    }

    fn chamfer_cancel(&mut self) {
        self.panel.shut();
        self.note = String::from("chamfer: cancelled");
    }

    /// how many edges fit, and the height of the panel
    fn chamfer_size(&self) -> (usize, f64) {
        let n = self.rounding().map_or(0, |f| f.rows.len());
        let room = ((self.size.1 as f64 - self.bar_h() - 60.0 - CHAMFER_HEAD - 8.0) / gn!(panel.list_row)).floor().max(3.0) as usize;
        let vis = n.min(room);
        (vis, CHAMFER_HEAD + vis as f64 * gn!(panel.list_row) + 8.0)
    }

    /// the places of the panel over the list
    pub(crate) fn chamfer_boxes(&self) -> Vec<(CutSpot, Area)> {
        let (x, y) = panels::corner(self);
        let mut out = vec![];
        let mut at = x + 6.0;
        for (k, (_, _, w)) in KINDS.iter().enumerate() {
            out.push((CutSpot::Kind(k), (at, y + 30.0, *w, 22.0)));
            at += w + 2.0;
        }
        out.push((CutSpot::First, (x + 70.0, y + 58.0, 80.0, 22.0)));
        let Some(f) = self.rounding() else { return out };
        if f.cut.as_ref().is_some_and(|c| c.kind != Kind::Equal) {
            out.push((CutSpot::Second, (x + 70.0, y + 84.0, 80.0, 22.0)));
            out.push((CutSpot::Flip, (x + 196.0, y + 84.0, 44.0, 22.0)));
        }
        out.push((CutSpot::Chain, (x + 8.0, y + 134.0, 90.0, 18.0)));
        if f.step.is_some() {
            out.push((CutSpot::Remove, (x + 180.0, y + 154.0, 60.0, 22.0)));
        }
        out
    }

    pub(crate) fn chamfer_spot(&self, sx: f64, sy: f64) -> Option<CutSpot> {
        let f = self.rounding()?;
        if !panels::over(self, sx, sy) {
            return None;
        }
        let hit = self.chamfer_boxes().into_iter().find(|(_, b)| sx >= b.0 && sx < b.0 + b.2 && sy >= b.1 && sy < b.1 + b.3);
        let k = ((sy - panels::corner(self).1 - CHAMFER_HEAD) / gn!(panel.list_row)).floor();
        Some(match hit {
            Some((s, _)) => s,
            None if k >= 0.0 && (k as usize) < self.chamfer_size().0 => CutSpot::Row(f.scroll + k as usize),
            None => CutSpot::Panel,
        })
    }

    /// a tick: with chain on the edges that go together, with chain off this one alone
    fn chamfer_tick(&mut self, id: u32) {
        if self.rounding().and_then(|f| f.cut.as_ref()).is_none_or(|c| c.chain) {
            return self.fillet_tick(id);
        }
        let Some(f) = self.rounding_mut() else { return };
        let words = f.rows.iter().find(|r| r.id == id).map(EdgeRow::text).unwrap_or_default();
        let had = f.on.contains(&id);
        f.on.retain(|e| *e != id);
        if !had {
            f.on.push(id);
        }
        self.note = format!("{} {words}", if had { "-" } else { "+" });
    }

    /// a click: the panel, or an edge of the part in the view. true: used
    fn chamfer_press(&mut self, sx: f64, sy: f64) -> bool {
        let spot = self.chamfer_spot(sx, sy);
        match spot {
            Some(CutSpot::Remove) => {
                if let Some(n) = self.rounding().and_then(|f| f.step) {
                    self.run(&format!("chamfer remove step {n}"));
                }
            }
            Some(CutSpot::Row(k)) => {
                if let Some(id) = self.rounding().and_then(|f| f.rows.get(k)).map(|r| r.id) {
                    self.chamfer_tick(id);
                }
            }
            Some(CutSpot::Panel) => {}
            Some(field) => {
                let Some(f) = self.rounding_mut() else { return true };
                let Some(c) = &mut f.cut else { return true };
                match field {
                    CutSpot::Kind(k) => {
                        c.kind = KINDS[k].0;
                        c.on_second = false;
                    }
                    CutSpot::First => c.on_second = false,
                    CutSpot::Second => c.on_second = true,
                    CutSpot::Flip => c.flip = !c.flip,
                    CutSpot::Chain => {
                        c.chain = !c.chain;
                        // on again: what is ticked takes its chain along
                        if c.chain {
                            for k in 0..f.rows.len() {
                                let r = &f.rows[k];
                                if !f.on.contains(&r.id) && r.chain.iter().any(|e| f.on.contains(e)) {
                                    f.on.push(r.id);
                                }
                            }
                        }
                    }
                    _ => {}
                }
            }
            None => {
                if sy < self.bar_h() || sx < self.tree_w() {
                    return false;
                }
                match self.fillet_under() {
                    Some(id) => self.chamfer_tick(id),
                    None => return false,
                }
            }
        }
        true
    }

    /// a key while the panel is open. true: used
    fn chamfer_key(&mut self, k: char) -> bool {
        let Some(f) = self.rounding_mut() else { return false };
        let Some(c) = &mut f.cut else { return false };
        let on_second = c.on_second && c.kind != Kind::Equal;
        match k {
            '0'..='9' | '.' | ',' | '\x08' => {
                let fresh = std::mem::take(if on_second { &mut c.fresh } else { &mut f.fresh });
                let text = match c.second().filter(|_| on_second) {
                    Some(t) => t,
                    None => &mut f.typed,
                };
                match k {
                    '\x08' => {
                        text.pop();
                    }
                    _ => {
                        if fresh {
                            text.clear();
                        }
                        text.push(if k == ',' { '.' } else { k });
                    }
                }
            }
            '\t' => c.on_second = c.kind != Kind::Equal && !c.on_second,
            CHAMFER_KEY => self.chamfer_cancel(),
            '\n' | '\x1b' => return false,
            // keys that only change the view leave the panel alone
            'x' | 'h' | 'f' | '!' | 'g' | '~' => return false,
            _ => {
                self.panel.shut();
                return false;
            }
        }
        true
    }

    /// the wheel over the panel scrolls the edges. true: used
    fn chamfer_wheel(&mut self, notches: f64) -> bool {
        if self.chamfer_spot(self.mouse.0, self.mouse.1).is_none() {
            return false;
        }
        let vis = self.chamfer_size().0;
        if let Some(f) = self.rounding_mut() {
            f.scroll = (f.scroll as f64 - notches * 3.0).clamp(0.0, f.rows.len().saturating_sub(vis) as f64) as usize;
        }
        true
    }

    /// the edges that are ticked, and those of the row `hover`, over the picture
    fn ticks_paint(&self, c: &mut Canvas, f: &Filleting, hover: &[u32]) {
        let (w, h) = self.size;
        let (t, s) = self.project.pose_of(f.node);
        c.bold = 2.0;
        for r in f.rows.iter().filter(|r| hover.contains(&r.id) || f.on.contains(&r.id)) {
            let color = self.set.color(if hover.contains(&r.id) { "colors.hover_edge" } else { "colors.selected" });
            let seen: Vec<[f64; 3]> = r.points.iter().map(|p| {
                let q = crate::project::apply(&t, *p);
                self.view.at(&[0, 1, 2].map(|i| q[i] + s[i]), w, h)
            }).collect();
            seen.windows(2).for_each(|l| c.line(l[0], l[1], color, None, false));
        }
        c.bold = 0.0;
    }

    /// `vis` rows of edges with their ticks, the first at x, y
    fn edge_rows_paint(&self, c: &mut Canvas, f: &Filleting, x: f64, y: f64, vis: usize, hover: Option<usize>) {
        let col = |name: &str| self.set.color(&format!("colors.{name}"));
        let bar = f.rows.len() > vis;
        let most = gn!(panel.width) - 36.0 - if bar { 12.0 } else { 0.0 };
        for (i, (k, r)) in f.rows.iter().enumerate().skip(f.scroll).take(vis).enumerate() {
            let ry = y + i as f64 * gn!(panel.list_row);
            if hover == Some(k) {
                self.row_bar(c, (x + 2.0, ry - 1.0, gn!(panel.width) - 6.0, gn!(panel.list_row)), false, col("panel"));
            }
            self.tick(c, x + 8.0, ry + 1.0, f.on.contains(&r.id), true);
            c.letters(x as isize + 26, ry as isize, &crate::letters::fit_dots(&r.brief(), most), col("text"));
        }
        if bar {
            let (len, all) = (gn!(panel.list_row) * vis as f64, f.rows.len() as f64);
            self.scroll_bar(c, (x + gn!(panel.width) - 12.0, y, 7.0, len), vis as f64 / all, f.scroll as f64 / all);
        }
    }

    /// a box of 12 pixels with its tick
    fn chamfer_paint(&self, c: &mut Canvas) {
        let Some((f, cut)) = self.rounding().and_then(|f| Some((f, f.cut.as_ref()?))) else { return };
        let col = |name: &str| self.set.color(&format!("colors.{name}"));
        let hover = match self.chamfer_spot(self.mouse.0, self.mouse.1) {
            Some(CutSpot::Row(k)) => Some(k),
            _ => None,
        };
        // the row under the mouse shows all the edges it ticks
        let lit: Vec<u32> = hover.and_then(|k| f.rows.get(k)).map_or(vec![], |r| if cut.chain && !r.chain.is_empty() { r.chain.clone() } else { vec![r.id] });
        self.ticks_paint(c, f, &lit);
        let (x, y) = panels::corner(self);
        let (vis, ph) = self.chamfer_size();
        self.panel_box(c, x, y, ph);
        self.head_paint(c, x, y, gn!(panel.width) - 2.0, &f.step.map_or(String::from("Chamfer"), |n| format!("Chamfer, step {n}")));
        let two = cut.kind != Kind::Equal;
        for (spot, b) in self.chamfer_boxes() {
            match spot {
                CutSpot::Kind(k) => self.plate(c, b, KINDS[k].1, KINDS[k].0 == cut.kind, true),
                CutSpot::First | CutSpot::Second => {
                    let second = spot == CutSpot::Second;
                    let typed = match cut.kind {
                        _ if !second => &f.typed,
                        Kind::Angle => &cut.second[1],
                        _ => &cut.second[0],
                    };
                    self.field(c, b, typed, second == (cut.on_second && two), col("text"));
                }
                CutSpot::Flip => self.plate(c, b, "Flip", cut.flip, true),
                CutSpot::Remove => self.plate(c, b, "Remove", false, true),
                CutSpot::Chain => {
                    self.tick(c, b.0, b.1 + 1.0, cut.chain, true);
                    c.letters(b.0 as isize + 20, b.1 as isize, "Chain", col("text"));
                }
                _ => {}
            }
        }
        let (ix, iy) = (x as isize, y as isize);
        c.letters(ix + 10, iy + 62, "Size", col("text"));
        c.letters(ix + 158, iy + 62, "mm", col("text_dim"));
        let (name, unit) = if cut.kind == Kind::Angle { ("Angle", "deg") } else { ("Size 2", "mm") };
        c.letters(ix + 10, iy + 88, name, col(if two { "text" } else { "text_hidden" }));
        if two {
            c.letters(ix + 158, iy + 88, unit, col("text_dim"));
        }
        // which face gets the size: that of the first edge that is ticked
        let first = f.on.first().and_then(|e| f.rows.iter().find(|r| r.id == *e)).filter(|_| two);
        if let Some(r) = first {
            let [a, b] = if cut.flip { [1, 0] } else { [0, 1] };
            let rest = if cut.kind == Kind::Two { format!(", 2: {}", r.faces[b]) } else { String::new() };
            let text = format!("Size on {}{rest}", r.faces[a]);
            c.letters(ix + 10, iy + 112, &crate::letters::fit_dots(&text, gn!(panel.width) - 20.0), col("text_dim"));
        }
        c.letters(ix + 10, iy + 158, &format!("{} of {}{} ticked", f.on.len(), f.rows.len(), if f.step.is_some() { "" } else { " edges" }), col("text_dim"));
        self.edge_rows_paint(c, f, x, y + CHAMFER_HEAD, vis, hover);
    }
}

impl EdgeRow {
    /// the row of a panel: `7: 40  1 top / 1 side 0`; a circle by its diameter, an arc by its radius, the kind of the
    /// others; `7 +3:` three more edges go with it
    fn brief(&self) -> String {
        let size = match (self.kind, self.round) {
            ("circle", Some((_, q))) => format!("D{}", short(q * 2.0)),
            ("arc", Some((_, q))) => format!("arc R{}", short(q)),
            ("line", _) => short(self.length),
            (kind, _) => format!("{kind} {}", short(self.length)),
        };
        let more = if self.chain.is_empty() { String::new() } else { format!(" +{}", self.chain.len() - 1) };
        format!("{}{more}: {size}  {} / {}", self.id, self.faces[0], self.faces[1])
    }
}
