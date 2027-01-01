// THE PANELS OF THE BUTTONS FILLET AND CHAMFER: the radius or the size, and the edges that were PICKED, in one line
// (`4 edges`; the arrow opens their names, each with a cross). Edges that were selected when the tool was pressed are its
// edges; while the panel is open every click on an edge in the view adds it or takes it out (edge_pick.rs: what lies
// behind is taken by a second click on the same place). The picked edges are drawn over the picture and the body is
// shown as it would become. Nothing here changes the model: OK (Enter) sends ONE text command (fillet ..., chamfer ...,
// doc_fillet.rs), Esc cancels. The same panel opens for a step that is there already (right click on the part: Change
// step): its edges are those of the body before that step. Smooth edges are no edges to round. With `follow smooth
// edges` on, edges that run on into each other are taken together and the command names one of them.
use crate::app::{App, Mode, Sel, Tool};
use crate::arrow_value::{STEPS, STEP_ROW};
use crate::doc::short;
use crate::edge_pick::{Near, Thing};
use crate::fillet::{EdgeRow, Legs};
use crate::model::Part;
use crate::named::{Kind as Name, Named};
use crate::panels::{self, Panel};
use crate::view::Canvas;
use std::rc::Rc;

/// the key of the button (it has no letter)
pub(crate) const KEY: char = '\u{e007}';
/// the internal key of the button Chamfer (the letter for it: settings, keys.chamfer)
pub(crate) const CHAMFER_KEY: char = '\u{e008}';

/// the state while the panel is open
#[derive(Clone, Debug)]
pub(crate) struct Filleting {
    /// the row of the part
    pub node: usize,
    /// the step that is changed (from 1); None: a new fillet
    pub step: Option<usize>,
    /// the confirmed radius or size (what is typed and waits lies in App::pui.entry: typed_entry.rs)
    pub typed: String,
    /// the edges that can take a fillet
    pub rows: Vec<EdgeRow>,
    pub on: Vec<u32>,
    /// what was picked when the panel opened: only a change is written into the command
    pub(crate) was: Vec<u32>,
    /// edges that run on smoothly are taken together
    pub follow: bool,
    /// the names of the edges are shown
    pub open: bool,
    /// the first name that is shown (the wheel scrolls)
    pub scroll: usize,
    /// the edges are cut by a chamfer: what the panel Chamfer has beside; None: a fillet
    pub cut: Option<Cutting>,
    /// the body as it would become
    shown: Shown,
    /// the edges in the order they were picked, each with the row it was clicked on: the arrow stands at the last
    picks: Vec<(u32, usize)>,
    /// the arrows that drag the radius or the sizes (blend_arrow.rs)
    arrows: arrow::Arrows,
}

#[path = "blend_arrow.rs"]
mod arrow;
#[path = "blend_face.rs"]
mod face;

/// the command of the preview, and the body it gives at every place of the part (none: it is refused)
#[derive(Clone, Default)]
struct Shown {
    line: String,
    /// why there is no body: the refusal of the command
    why: String,
    at: Vec<(usize, Rc<Part>)>,
}

impl std::fmt::Debug for Shown {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "preview of `{}`", self.line)
    }
}

/// what the slot of the tool panel (panels.rs) needs to know
pub(crate) static PANEL: Panel = Panel {
    name: "fillet",
    opens: |_, c| c == KEY,
    open: |app, _| app.fillet_open(None),
    title: |_| Some((String::from("Fillet"), "fillet")),
    tall: |app| Some(app.blend_tall()),
    shows_typed: true,
    confirm: App::blend_confirm,
    revert: |app| app.pui.entry.text.take().is_some(),
    accept: App::fillet_ok,
    cancel: App::fillet_cancel,
    key: App::fillet_key,
    press: App::blend_press,
    drag: |app, dx, dy| app.blend_drag(dx, dy),
    drop: |app, _| app.blend_drop(),
    moved: |app, sx, sy| {
        let on = panels::over(app, sx, sy);
        if on {
            (app.hover, app.hover_edge, app.hover_sel) = (None, None, Sel::None);
        }
        on
    },
    wheel: App::blend_wheel,
    paint: App::blend_paint,
    named: App::blend_named,
    // the edges belong to the body before this command
    ran: |app, cmd| {
        if !matches!(cmd.split_whitespace().next(), Some("edges" | "list" | "regions" | "measure")) {
            app.panel.shut();
        }
    },
    ..Panel::NONE
};

pub(crate) static CHAMFER: Panel = Panel {
    name: "chamfer",
    opens: |_, c| c == CHAMFER_KEY,
    open: |app, _| app.chamfer_open(None),
    title: |_| Some((String::from("Chamfer"), "chamfer")),
    tall: PANEL.tall,
    shows_typed: true,
    confirm: PANEL.confirm,
    revert: PANEL.revert,
    drag: PANEL.drag,
    drop: PANEL.drop,
    accept: App::chamfer_ok,
    cancel: App::chamfer_cancel,
    key: App::chamfer_key,
    press: PANEL.press,
    wheel: PANEL.wheel,
    paint: PANEL.paint,
    named: PANEL.named,
    // over the panel nothing of the view lights up
    moved: PANEL.moved,
    ran: PANEL.ran,
    ..Panel::NONE
};

/// which numbers a chamfer has
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Kind {
    Equal,
    Two,
    Angle,
}

const KINDS: [(Kind, &str, f64); 3] = [(Kind::Equal, "Equal", 60.0), (Kind::Two, "Two legs", 80.0), (Kind::Angle, "Leg, angle", 94.0)];

/// what the panel Chamfer has beside the edges; its first number is `Filleting::typed`
#[derive(Clone, Debug)]
pub(crate) struct Cutting {
    pub kind: Kind,
    /// the second number for each kind that has one: the second leg, the angle
    pub second: [String; 2],
    /// the second number is the active field
    pub on_second: bool,
    /// the second face (as the row names it) of the first edge gets the first leg
    pub flip: bool,
    /// what the step had when the panel opened (the word flip)
    had_flip: Option<bool>,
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

/// what lies under a point of the panel
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Spot {
    Kind(usize),
    First,
    Second,
    Flip,
    /// the line `4 edges` with its arrow
    Edges,
    /// the name of a picked edge (its place in the picked ones), and its cross
    Name(usize),
    Cross(usize),
    Follow,
    /// a box of the row with the step of the arrow
    Step(usize),
    /// the button Remove (a step that is there already)
    Remove,
    Panel,
}

type Area = (f64, f64, f64, f64);

/// an edge is named once: with `follow` its whole run by the first of it
fn named(f: &Filleting) -> String {
    let first = |e: &&u32| !f.follow || f.rows.iter().find(|r| r.id == **e).is_none_or(|r| f.on.iter().find(|o| r.chain.contains(o)).is_none_or(|o| o == *e));
    f.on.iter().filter(first).map(|e| format!(" edge {e}")).collect()
}

/// the picked edges and those that run on from them
fn with_runs(rows: &[EdgeRow], on: &mut Vec<u32>) {
    for k in 0..on.len() {
        let more: Vec<u32> = rows.iter().find(|r| r.id == on[k]).map_or(vec![], |r| r.chain.clone());
        for e in more {
            if !on.contains(&e) && rows.iter().any(|r| r.id == e) {
                on.push(e);
            }
        }
    }
}

impl App {
    pub(crate) fn rounding(&self) -> Option<&Filleting> {
        self.panel.get()
    }

    fn rounding_mut(&mut self) -> Option<&mut Filleting> {
        self.panel.get_mut()
    }

    /// the picked edges of the open panel are these (a click on the same place again goes back)
    pub(crate) fn set_ticked(&mut self, on: Vec<u32>) {
        if let Some(f) = self.rounding_mut() {
            f.on = on;
        }
    }

    /// the edges of the part that a tool can take (`probe`: a line the guard is asked with); `step`: of the body before
    /// that step
    fn edges_to_take(&self, word: &str, probe: &str, step: Option<usize>) -> Result<Vec<EdgeRow>, String> {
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

    // the part a tool works on: that of the edges picked before it, else the selected or the active one
    fn blend_part(&mut self, word: &str, picked: &[(usize, usize)]) -> Result<(), String> {
        let Some(&(first, _)) = picked.first() else { return self.work_on_chosen(word) };
        let h = self.project.owner(first);
        if picked.iter().any(|e| self.project.owner(e.0) != h) {
            return Err(format!("{word}: the picked edges are of two models, and one {word} takes the edges of one: pick those of one part"));
        }
        if self.project.has_part() && self.project.owner(self.project.part) == h {
            return Ok(());
        }
        match self.run(&format!("activate row {}", self.project.name_of(first))) {
            true => Ok(()),
            false => Err(self.note.trim_start_matches("! ").to_string()),
        }
    }

    // opens the panel; `step`: the step to change (from 1); `chamfer`: the chamfer panel
    fn blend_open(&mut self, chamfer: bool, step: Option<usize>) {
        // the edges that are selected are the edges of the tool
        let picked = if step.is_none() { self.picked_edges() } else { vec![] };
        // a preview of another panel goes first: the edges are those of the written body
        panels::leave(self);
        let word = if chamfer { "chamfer" } else { "fillet" };
        if let Err(e) = step.map_or_else(|| self.blend_part(word, &picked), |_| Ok(())) {
            self.note = format!("! {e}");
            return;
        }
        let probe = if chamfer { "chamfer size 1 edge 0" } else { "fillet radius 1 edge 0" };
        let rows = match self.edges_to_take(word, probe, step) {
            Ok(r) => r,
            Err(e) => {
                self.note = format!("! {e}");
                return;
            }
        };
        let (typed, on, follow, cut) = match chamfer {
            false => {
                let had = step.and_then(|n| self.part_doc().fillet_of(n));
                let radius = had.as_ref().map(|h| h.0).or(self.part_doc().fillet_last()).unwrap_or(2.0);
                let follow = step.and_then(|n| self.part_doc().fillet_follows(n)).unwrap_or(true);
                (short(radius), had.map(|h| h.1), follow, None)
            }
            true => {
                let had = step.and_then(|n| self.part_doc().chamfer_of(n));
                let legs = had.as_ref().map(|h| h.legs).or(self.part_doc().chamfer_last()).unwrap_or(Legs::Equal(1.0));
                // (a kind that is chosen later starts with the same leg, and with half a square corner)
                let (kind, second) = match legs {
                    Legs::Equal(a) => (Kind::Equal, [short(a), String::from("45")]),
                    Legs::Two(_, b) => (Kind::Two, [short(b), String::from("45")]),
                    Legs::Angle(a, w) => (Kind::Angle, [short(a), short(w)]),
                };
                let flip = had.as_ref().is_some_and(|h| h.flip != h.second);
                let cut = Cutting { kind, second, on_second: false, flip, had_flip: had.as_ref().map(|h| h.flip), second_first: had.as_ref().is_some_and(|h| h.second) };
                let follow = had.as_ref().is_none_or(|h| h.chain);
                (short(legs.first()), had.map(|h| h.edges), follow, Some(cut))
            }
        };
        let mut on = on.unwrap_or_default();
        let mut left_out = 0;
        let mut picks: Vec<(u32, usize)> = on.iter().map(|&id| (id, self.project.part)).collect();
        for &(node, e) in &picked {
            match self.edge_id_of(node, e, &rows) {
                Some(id) if !on.contains(&id) => {
                    on.push(id);
                    picks.push((id, node));
                }
                Some(_) => {}
                None => left_out += 1,
            }
        }
        let was = if step.is_some() { on.clone() } else { vec![] };
        if follow && step.is_none() {
            with_runs(&rows, &mut on);
        }
        let node = self.project.part;
        (self.mode, self.menu) = (Mode::Model, None);
        self.tool(Tool::Select);
        let count = on.len();
        panels::open(self, if chamfer { &CHAMFER } else { &PANEL }, Filleting { node, step, typed, rows, was, on, follow, open: false, scroll: 0, cut, shown: Shown::default(), picks, arrows: Default::default() });
        let size = if chamfer { "the size (Tab: the second number)" } else { "the radius" };
        self.note = format!("{word}: click edges or a face (all its edges) to add them or take them out, type {size}; Enter makes it, Esc cancels");
        if count > 0 {
            self.note = format!("{word}: {count} {}; type {size}; a click on an edge or a face adds or takes out, Enter makes it, Esc cancels", if count == 1 { "edge" } else { "edges" });
        }
        if left_out > 0 {
            self.note = format!("! {left_out} of the selected edges cannot take a {word} (smooth, or on a screw face). {}", self.note);
        }
        self.blend_preview();
    }

    /// opens the panel for the active part; `step`: the fillet step to change (from 1)
    pub(crate) fn fillet_open(&mut self, step: Option<usize>) {
        self.blend_open(false, step);
    }

    /// opens the panel for the active part; `step`: the chamfer step to change (from 1)
    pub(crate) fn chamfer_open(&mut self, step: Option<usize>) {
        self.blend_open(true, step);
    }

    /// the one command the panel stands for
    pub(crate) fn fillet_command(&self) -> Result<String, String> {
        let f = self.rounding().ok_or("no fillet panel is open")?;
        let radius = f.typed.replace(',', ".").parse::<f64>().ok().filter(|r| *r > 0.0).ok_or("fillet: type a radius in mm above 0")?;
        if f.on.is_empty() {
            return Err(String::from("fillet: click at least one edge"));
        }
        let had = f.step.and_then(|n| self.part_doc().fillet_follows(n));
        // a step names its edges again only when they or the switch changed
        let edges = f.step.is_none() || f.on != f.was || had != Some(f.follow);
        let chain = match (f.follow, had) {
            (false, _) if edges => " chain off",
            (true, Some(false)) => " chain on",
            _ => "",
        };
        let list = if edges { named(f) } else { String::new() };
        Ok(match f.step {
            None => format!("fillet radius {radius}{chain}{list}"),
            Some(n) => format!("fillet change step {n} radius {radius}{chain}{list}"),
        })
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
            return Err(String::from("chamfer: click at least one edge"));
        }
        let had = f.step.and_then(|n| self.part_doc().chamfer_of(n)).map(|h| h.chain);
        let edges = f.step.is_none() || f.on != f.was || had != Some(f.follow);
        // edges by number: the first face is that of the row; else what the step named first
        let flip = c.kind != Kind::Equal && c.flip != (c.second_first && !edges);
        if c.kind != Kind::Equal && flip != c.had_flip.unwrap_or(false) {
            line += if flip { " flip on" } else { " flip off" };
        }
        if !f.follow && edges {
            line += " chain off";
        } else if f.follow && had == Some(false) {
            line += " chain on";
        }
        if edges {
            line += &named(f);
        }
        Ok(match f.step {
            None => format!("chamfer {line}"),
            Some(n) => format!("chamfer change step {n} {line}"),
        })
    }

    /// the line under the panel: whether the picture shows the new body, and why not. The preview is that of the confirmed numbers; a
    /// number that is typed and waits is not in it, Enter takes it first
    fn blend_said(&self) -> String {
        let Some(f) = self.rounding() else { return String::new() };
        let shown = !f.shown.at.is_empty();
        if let Some(t) = &self.pui.entry.text {
            return match shown {
                true => format!("old preview; Enter takes {t}"),
                false => format!("{t} typed: Enter takes it"),
            };
        }
        if f.shown.line.is_empty() {
            return String::from("Enter makes it, Esc leaves");
        }
        if shown {
            return String::from("preview; Enter makes it");
        }
        // (the command of the preview is that of Enter: what refuses the one refuses the other)
        String::from(match &f.shown.why {
            w if w.contains("is too large") => "no preview: the size is too large",
            w if w.contains("in a corner") => "no preview: edges meet in a corner",
            _ => "no preview: Enter says why",
        })
    }

    // the body as the command of the panel would make it, at every place of the part
    fn blend_preview(&mut self) {
        self.blend_stands();
        let Some(f) = self.rounding() else { return };
        let line = if f.cut.is_some() { self.chamfer_command() } else { self.fillet_command() }.unwrap_or_default();
        if f.shown.line == line {
            return;
        }
        let owner = self.project.owner(f.node);
        let since = std::time::Instant::now();
        let (mut at, mut why) = (vec![], String::new());
        if !line.is_empty() {
            let mut doc = self.part_doc().clone();
            if let Some(body) = doc.run(&line).map_err(|e| why = e).ok().and(doc.part) {
                for i in (0..self.project.nodes.len()).filter(|&i| self.part_of(i).is_some() && self.project.owner(i) == owner) {
                    let (t, s) = self.project.pose_of(i);
                    let mut p = body.clone();
                    p.points.iter_mut().for_each(|q| {
                        let r = crate::project::apply(&t, *q);
                        *q = [r[0] + s[0], r[1] + s[1], r[2] + s[2]];
                    });
                    for n in p.normals.iter_mut().flatten() {
                        *n = crate::project::apply(&t, n.map(f64::from)).map(|x| x as f32);
                    }
                    p.middle = {
                        let r = crate::project::apply(&t, p.middle);
                        [r[0] + s[0], r[1] + s[1], r[2] + s[2]]
                    };
                    at.push((i, Rc::new(p)));
                }
            }
        }
        if let Some(f) = self.rounding_mut() {
            f.shown = Shown { line, why, at };
            f.arrows.slow |= since.elapsed() > std::time::Duration::from_millis(gn!(time.drag_live, u64));
        }
    }

    /// what is drawn in place of a body while the panel is open
    pub(crate) fn blend_picture(&self, i: usize) -> Option<Rc<Part>> {
        self.rounding()?.shown.at.iter().find(|x| x.0 == i).map(|x| x.1.clone())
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

    fn chamfer_ok(&mut self) {
        match self.chamfer_command() {
            Ok(cmd) => {
                self.run(&cmd);
            }
            Err(e) => self.note = format!("! {e}"),
        }
    }

    fn fillet_cancel(&mut self) {
        self.panel.shut();
        self.note = String::from("fillet: cancelled");
    }

    fn chamfer_cancel(&mut self) {
        self.panel.shut();
        self.note = String::from("chamfer: cancelled");
    }

    // the active field of the panel: its name, and whether it is the second number
    fn blend_field(&self) -> (&'static str, bool) {
        match self.rounding().and_then(|f| f.cut.as_ref()) {
            None => ("Radius", false),
            Some(c) if c.on_second && c.kind == Kind::Two => ("Size 2", true),
            Some(c) if c.on_second && c.kind == Kind::Angle => ("Angle", true),
            Some(_) => ("Size", false),
        }
    }

    // the text of the first field, or of the second one
    fn blend_text(&mut self, second: bool) -> Option<&mut String> {
        let f = self.rounding_mut()?;
        match second {
            false => Some(&mut f.typed),
            true => f.cut.as_mut()?.second(),
        }
    }

    // what is typed goes into the active field, and the preview follows. false: it is no number and stays
    fn blend_confirm(&mut self) -> bool {
        let (label, second) = self.blend_field();
        if self.rounding().is_none() {
            return true;
        }
        let Ok(text) = self.entry_take(label) else { return false };
        if let Some(t) = text {
            if let Some(field) = self.blend_text(second) {
                *field = t;
            }
            self.blend_preview();
        }
        true
    }

    // a digit or Backspace: only the field changes
    fn blend_typed(&mut self, c: char) {
        let second = self.blend_field().1;
        let Some(value) = self.blend_text(second).map(|t| t.clone()) else { return };
        self.pui.entry.key(&value, if c == ',' { '.' } else { c });
    }

    // where the line of the edges stands under the top of the panel, and how many names fit under it
    fn blend_rows(&self) -> (f64, usize) {
        let Some(f) = self.rounding() else { return (0.0, 0) };
        let head = if f.cut.is_some() { 134.0 } else { 58.0 };
        let room = ((self.size.1 as f64 - self.bar_h() - 60.0 - head - 84.0 - STEP_ROW) / gn!(panel.list_row)).floor().max(3.0) as usize;
        (head, if f.open { f.on.len().min(room) } else { 0 })
    }

    fn blend_tall(&self) -> f64 {
        let (head, vis) = self.blend_rows();
        let step = self.rounding().is_some_and(|f| f.step.is_some());
        head + 24.0 + vis as f64 * gn!(panel.list_row) + 24.0 + if step { 28.0 } else { 0.0 } + 20.0 + STEP_ROW
    }

    /// the places of the panel
    pub(crate) fn blend_boxes(&self) -> Vec<(Spot, Area)> {
        let Some(f) = self.rounding() else { return vec![] };
        let (x, y) = panels::corner(self);
        let mut out = vec![];
        match &f.cut {
            None => out.push((Spot::First, (x + 70.0, y + 31.0, 100.0, 22.0))),
            Some(c) => {
                let mut at = x + 6.0;
                for (k, (_, _, w)) in KINDS.iter().enumerate() {
                    out.push((Spot::Kind(k), (at, y + 30.0, *w, 22.0)));
                    at += w + 2.0;
                }
                out.push((Spot::First, (x + 70.0, y + 58.0, 80.0, 22.0)));
                if c.kind != Kind::Equal {
                    out.push((Spot::Second, (x + 70.0, y + 84.0, 80.0, 22.0)));
                    out.push((Spot::Flip, (x + 196.0, y + 84.0, 44.0, 22.0)));
                }
            }
        }
        let (head, vis) = self.blend_rows();
        out.push((Spot::Edges, (x + 8.0, y + head, 160.0, 20.0)));
        let mut at = y + head + 24.0;
        for k in (f.scroll..f.on.len()).take(vis) {
            // (the cross lies on its name and is asked first)
            out.push((Spot::Cross(k), (x + gn!(panel.width) - 34.0, at - 1.0, 18.0, gn!(panel.list_row))));
            out.push((Spot::Name(k), (x + 8.0, at - 1.0, gn!(panel.width) - 24.0, gn!(panel.list_row))));
            at += gn!(panel.list_row);
        }
        out.push((Spot::Follow, (x + 8.0, at + 3.0, 180.0, 18.0)));
        if f.step.is_some() {
            out.push((Spot::Remove, (x + 180.0, at + 27.0, 60.0, 22.0)));
        }
        for (k, b) in crate::arrow_value::step_boxes(x, self.blend_step_y()).into_iter().enumerate() {
            out.push((Spot::Step(k), (b.0, b.1, b.2, b.3)));
        }
        out
    }

    /// what a show and the typed `click` can name in the panel: the fields, the tabs of a chamfer, the buttons, and the
    /// lines of the edges that are picked ("edge 12"; an edge that is not picked yet is clicked in the view)
    fn blend_named(&self) -> Vec<Named> {
        let Some(f) = self.rounding() else { return vec![] };
        let angle = f.cut.as_ref().is_some_and(|c| c.kind == Kind::Angle);
        self.blend_boxes().into_iter().filter_map(|(spot, b)| {
            Some(match spot {
                Spot::Kind(k) => Named { on: f.cut.as_ref().is_some_and(|c| c.kind == KINDS[k].0), ..Named::new(Name::Tab, KINDS[k].1, b) },
                Spot::First => Named::new(Name::Field, if f.cut.is_some() { "Size" } else { "Radius" }, b),
                Spot::Second => Named::new(Name::Field, if angle { "Angle" } else { "Size 2" }, b),
                Spot::Flip => Named::new(Name::Button, "Flip", b),
                Spot::Edges => Named::new(Name::Button, "Edges", b),
                Spot::Follow => Named::new(Name::Button, "Follow smooth edges", b),
                Spot::Remove => Named::new(Name::Button, "Remove", b),
                Spot::Name(k) => Named::new(Name::Line, format!("edge {}", f.on.get(k)?), b),
                Spot::Step(k) => Named::new(Name::Button, format!("Step {}", STEPS[k].1), b),
                _ => return None,
            })
        }).collect()
    }

    pub(crate) fn blend_spot(&self, sx: f64, sy: f64) -> Option<Spot> {
        self.rounding()?;
        if !panels::over(self, sx, sy) {
            return None;
        }
        let hit = self.blend_boxes().into_iter().find(|(_, b)| sx >= b.0 && sx < b.0 + b.2 && sy >= b.1 && sy < b.1 + b.3);
        Some(hit.map_or(Spot::Panel, |h| h.0))
    }

    /// a pick: with `follow` on the edges that go together, else this one alone
    fn blend_tick(&mut self, id: u32) {
        let Some(f) = self.rounding_mut() else { return };
        let row = f.rows.iter().find(|r| r.id == id);
        let words = row.map(EdgeRow::text).unwrap_or_default();
        // the edge first, then those that go with it
        let mut all = vec![id];
        if f.follow {
            all.extend(row.iter().flat_map(|r| &r.chain).filter(|e| **e != id));
        }
        let had = f.on.contains(&id);
        f.on.retain(|e| !all.contains(e));
        if !had {
            f.on.extend(all);
        }
        f.scroll = f.scroll.min(f.on.len().saturating_sub(1));
        self.note = format!("{} {words}", if had { "-" } else { "+" });
    }

    // the edges of the panel near a point of the view, at every place of the part (those of a step that is changed are
    // the edges of the body before it: they are picked where they are drawn)
    fn blend_near(&self, sx: f64, sy: f64) -> Vec<Near> {
        let Some(f) = self.rounding() else { return vec![] };
        let owner = self.project.owner(f.node);
        let mut out: Vec<Near> = vec![];
        for i in (0..self.project.nodes.len()).filter(|&i| self.project.visible(i) && self.part_of(i).is_some() && self.project.owner(i) == owner) {
            for r in &f.rows {
                let line = self.blend_line(i, r);
                out.extend(self.near_line(line.windows(2).map(|s| [s[0], s[1]]), (sx, sy), i, r.id as usize));
            }
        }
        out
    }

    // an edge of the panel on the screen, at the place of row `i`
    fn blend_line(&self, i: usize, r: &EdgeRow) -> Vec<[f64; 3]> {
        let (w, h) = self.size;
        let (t, s) = self.project.pose_of(i);
        r.points.iter().map(|p| {
            let q = crate::project::apply(&t, *p);
            self.view.at(&[0, 1, 2].map(|k| q[k] + s[k]), w, h)
        }).collect()
    }

    // a click on the bodies while the panel is open
    fn blend_click(&mut self, sx: f64, sy: f64) {
        let near = self.blend_near(sx, sy);
        let things = Self::things_of(near, Thing::Front);
        let (thing, k) = self.take_at(sx, sy, &things);
        if let Thing::Edge(node, id) = thing {
            self.blend_tick(id as u32);
            if let Some(f) = self.rounding_mut() {
                f.picks.retain(|p| p.0 != id as u32);
                f.picks.push((id as u32, node));
            }
            if things.len() > 1 {
                let next = if matches!(things[(k + 1) % things.len()], Thing::Front) { "what is in front" } else { "the edge behind" };
                self.note = format!("{}{} (click again: {next})", self.note, if k > 0 { " (behind)" } else { "" });
            }
        } else if things.len() > 1 {
            self.note = String::from("no edge in front here; click again: the edge behind the body (a face is taken by a click away from every edge)");
        } else {
            // near no edge, seen or behind: the face under the mouse
            self.blend_face(sx, sy);
        }
        self.taken();
    }

    /// a click: the panel, or an edge of the part in the view. true: used
    fn blend_press(&mut self, sx: f64, sy: f64) -> bool {
        match self.blend_spot(sx, sy) {
            None => {
                if sy < self.bar_h() || sx < self.tree_w() {
                    return false;
                }
                // (an edge under the mouse wins, but not on the head of an arrow)
                if self.blend_arrow_press(sx, sy) {
                    return true;
                }
                self.blend_click(sx, sy);
            }
            Some(Spot::Step(_)) => {
                let (x, y) = (panels::corner(self).0, self.blend_step_y());
                self.step_press("model.drag_round_mm", x, y, sx, sy);
            }
            Some(Spot::Remove) => {
                let word = if self.rounding().is_some_and(|f| f.cut.is_some()) { "chamfer" } else { "fillet" };
                if let Some(n) = self.rounding().and_then(|f| f.step) {
                    self.run(&format!("{word} remove step {n}"));
                }
            }
            Some(Spot::Cross(k)) => {
                if let Some(id) = self.rounding().and_then(|f| f.on.get(k).copied()) {
                    self.blend_tick(id);
                }
            }
            Some(spot) => {
                let Some(f) = self.rounding_mut() else { return true };
                match spot {
                    Spot::Edges => (f.open, f.scroll) = (!f.open, 0),
                    Spot::Follow => {
                        f.follow = !f.follow;
                        // on again: what is picked takes its run along
                        if f.follow {
                            with_runs(&f.rows, &mut f.on);
                        }
                    }
                    Spot::Kind(k) => {
                        if let Some(c) = &mut f.cut {
                            (c.kind, c.on_second) = (KINDS[k].0, false);
                        }
                    }
                    Spot::First | Spot::Second => {
                        if let Some(c) = &mut f.cut {
                            c.on_second = spot == Spot::Second;
                        }
                    }
                    Spot::Flip => {
                        if let Some(c) = &mut f.cut {
                            c.flip = !c.flip;
                        }
                    }
                    _ => {}
                }
            }
        }
        self.blend_preview();
        true
    }

    /// the edge under the mouse by its number in the commands (`edges`); `rows`: the edges of the part it lies on
    pub(crate) fn edge_id_under(&self, rows: &[EdgeRow]) -> Option<u32> {
        let (node, e) = self.hover_edge?;
        self.edge_id_of(node, e, rows)
    }

    /// line `e` of the mesh of row `node` as an edge of `rows`
    pub(crate) fn edge_id_of(&self, node: usize, e: usize, rows: &[EdgeRow]) -> Option<u32> {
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
        if self.rounding().is_none() {
            return false;
        }
        match c {
            // (only the field changes: the preview waits for the confirmation)
            '0'..='9' | '.' | ',' | '\x08' => self.blend_typed(c),
            '\t' => {
                self.blend_confirm();
            }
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

    /// a key while the panel Chamfer is open. true: used
    fn chamfer_key(&mut self, k: char) -> bool {
        if self.rounding().is_none_or(|f| f.cut.is_none()) {
            return false;
        }
        match k {
            '0'..='9' | '.' | ',' | '\x08' => self.blend_typed(k),
            // confirmed, and on to the other number (a text that is no number holds it)
            '\t' => {
                if self.blend_confirm() {
                    if let Some(c) = self.rounding_mut().and_then(|f| f.cut.as_mut()) {
                        c.on_second = c.kind != Kind::Equal && !c.on_second;
                    }
                }
            }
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

    /// the wheel over the panel scrolls the names. true: used
    fn blend_wheel(&mut self, notches: f64) -> bool {
        if self.blend_spot(self.mouse.0, self.mouse.1).is_none() {
            return false;
        }
        let vis = self.blend_rows().1;
        if let Some(f) = self.rounding_mut() {
            f.scroll = (f.scroll as f64 - notches * 3.0).clamp(0.0, f.on.len().saturating_sub(vis) as f64) as usize;
        }
        true
    }

    /// the picked edges over the picture, and the panel
    fn blend_paint(&self, c: &mut Canvas) {
        let Some(f) = self.rounding() else { return };
        let col = |name: &str| self.set.color(&format!("colors.{name}"));
        let over = self.blend_spot(self.mouse.0, self.mouse.1);
        // lit: the edge of the name under the mouse, or the edge of the view under it, with its run
        let under = match over {
            Some(Spot::Name(k) | Spot::Cross(k)) => f.on.get(k).copied(),
            _ => None,
        };
        // in the view: the edge the next click would take, and the word for one that lies behind
        let mut word = None;
        let under = under.or_else(|| {
            let (mx, my) = self.mouse;
            if over.is_some() || mx < self.tree_w() || my < self.bar_h() || self.blend_arrow_takes(mx, my) {
                return None;
            }
            let things = Self::things_of(self.blend_near(mx, my), Thing::Front);
            let k = self.next_at(mx, my, &things);
            // (nothing in front: the first click takes nothing, the word names the edge the second takes)
            let k = if k == 0 && things[0] == Thing::Front { 1 } else { k };
            let Some(&Thing::Edge(_, id)) = things.get(k) else { return None };
            if k > 0 {
                let twice = if things[0] == Thing::Front && self.next_at(mx, my, &things) == 0 { " (click twice)" } else { "" };
                word = Some(format!("edge {id}, behind{twice}"));
            }
            Some(id as u32)
        });
        let lit: Vec<u32> = under.and_then(|id| f.rows.iter().find(|r| r.id == id)).map_or(vec![], |r| if f.follow && !r.chain.is_empty() { r.chain.clone() } else { vec![r.id] });
        let owner = self.project.owner(f.node);
        c.bold = 2.0;
        for i in (0..self.project.nodes.len()).filter(|&i| self.project.visible(i) && self.part_of(i).is_some() && self.project.owner(i) == owner) {
            for r in f.rows.iter().filter(|r| lit.contains(&r.id) || f.on.contains(&r.id)) {
                let color = col(if lit.contains(&r.id) { "hover_edge" } else { "selected" });
                self.blend_line(i, r).windows(2).for_each(|l| c.line(l[0], l[1], color, None, false));
            }
        }
        c.bold = 0.0;
        self.blend_arrows_paint(c);
        if let Some(word) = word {
            c.text(self.mouse.0 as isize + 14, self.mouse.1 as isize - 24, &word, col("hover_edge"));
        }
        let (x, y) = panels::corner(self);
        let (ix, iy) = (x as isize, y as isize);
        self.panel_box(c, x, y, self.blend_tall());
        let name = if f.cut.is_some() { "Chamfer" } else { "Fillet" };
        self.head_paint(c, x, y, gn!(panel.width) - 2.0, &f.step.map_or(String::from(name), |n| format!("{name}, step {n}")));
        let two = f.cut.as_ref().is_some_and(|c| c.kind != Kind::Equal);
        for (spot, b) in self.blend_boxes() {
            match spot {
                Spot::Kind(k) => self.plate(c, b, KINDS[k].1, f.cut.as_ref().is_some_and(|c| c.kind == KINDS[k].0), true),
                Spot::First | Spot::Second => {
                    let second = spot == Spot::Second;
                    let (typed, on_second) = match &f.cut {
                        Some(cut) => (match cut.kind {
                            _ if !second => &f.typed,
                            Kind::Angle => &cut.second[1],
                            _ => &cut.second[0],
                        }, cut.on_second && two),
                        None => (&f.typed, false),
                    };
                    let marked = second == on_second;
                    self.field(c, b, self.pui.entry.shown(marked, typed), marked, col("text"));
                }
                Spot::Flip => self.plate(c, b, "Flip", f.cut.as_ref().is_some_and(|c| c.flip), true),
                Spot::Remove => self.plate(c, b, "Remove", false, true),
                Spot::Edges => {
                    if over == Some(spot) {
                        self.row_bar(c, (b.0 - 4.0, b.1, b.2, b.3), false, col("panel"));
                    }
                    crate::icons::draw_in(c, "ui.dropdown", b.0, b.1 + 1.0, 18.0, &self.palette(col("panel")));
                    let words = match f.on.len() {
                        0 => String::from("no edge yet: click one"),
                        1 => String::from("1 edge"),
                        n => format!("{n} edges"),
                    };
                    c.letters(b.0 as isize + 18, b.1 as isize + 2, &words, col("text"));
                }
                Spot::Name(k) => {
                    if matches!(over, Some(Spot::Name(j) | Spot::Cross(j)) if j == k) {
                        self.row_bar(c, (x + 2.0, b.1, gn!(panel.width) - 6.0, b.3), false, col("panel"));
                    }
                    let words = f.on.get(k).and_then(|id| f.rows.iter().find(|r| r.id == *id)).map(EdgeRow::brief).unwrap_or_default();
                    c.letters(b.0 as isize + 16, b.1 as isize + 1, &crate::letters::fit_dots(&words, gn!(panel.width) - 66.0), col("text"));
                    // the cross of this name
                    let at = (x + gn!(panel.width) - 34.0, b.1);
                    if over == Some(Spot::Cross(k)) {
                        self.row_bar(c, (at.0, at.1, 18.0, b.3), false, col("panel"));
                    }
                    crate::icons::draw_in(c, "ui.cancel", at.0 + 1.0, at.1 + 1.0, 16.0, &self.palette(col("panel")));
                }
                Spot::Follow => {
                    self.tick(c, b.0, b.1 + 1.0, f.follow, true);
                    c.letters(b.0 as isize + 20, b.1 as isize, "follow smooth edges", col("text"));
                }
                _ => {}
            }
        }
        match &f.cut {
            None => {
                c.letters(ix + 10, iy + 34, "Radius", col("text"));
                c.letters(ix + 178, iy + 34, "mm", col("text_dim"));
            }
            Some(cut) => {
                c.letters(ix + 10, iy + 62, "Size", col("text"));
                c.letters(ix + 158, iy + 62, "mm", col("text_dim"));
                let (name, unit) = if cut.kind == Kind::Angle { ("Angle", "deg") } else { ("Size 2", "mm") };
                c.letters(ix + 10, iy + 88, name, col(if two { "text" } else { "text_hidden" }));
                if two {
                    c.letters(ix + 158, iy + 88, unit, col("text_dim"));
                }
                // which face gets the size: that of the first edge that is picked
                if let Some(r) = f.on.first().and_then(|e| f.rows.iter().find(|r| r.id == *e)).filter(|_| two) {
                    let [a, b] = if cut.flip { [1, 0] } else { [0, 1] };
                    let rest = if cut.kind == Kind::Two { format!(", 2: {}", r.faces[b]) } else { String::new() };
                    let text = format!("Size on {}{rest}", r.faces[a]);
                    c.letters(ix + 10, iy + 112, &crate::letters::fit_dots(&text, gn!(panel.width) - 20.0), col("text_dim"));
                }
            }
        }
        // under all: whether the picture shows the new body
        let low = self.blend_step_y() - 18.0;
        c.letters(ix + 10, low as isize, &crate::letters::fit_dots(&self.blend_said(), gn!(panel.width) - 20.0), col("text_dim"));
        self.step_paint(c, "model.drag_round_mm", x, self.blend_step_y());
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

#[cfg(test)]
#[path = "blend_said_tests.rs"]
mod said_tests;
