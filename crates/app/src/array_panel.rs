// the panel of the button Array: a row is repeated in a line (or a grid), around an axis or on a helix; the same
// panel changes an array that is there (right click on its row: Change array). It shows the places as thin outlines
// while the numbers are typed. Nothing here changes the model: OK (Enter) sends ONE command `array ...` (repeats.rs).
// Along: a click on an edge in the view says which one the members stand on. An array can be repeated as a whole (Array again).
// Tab goes from field to field, a click takes one; the ticks below switch single members off and on.
use crate::app::{App, Mode, Tool};
use crate::doc::short;
use crate::named::{Kind as Name, Named};
use crate::panels::{self, Panel};
use crate::project::{Kind, Way};
use crate::view::Canvas;

/// the key of the button (it has no letter)
pub(crate) const KEY: char = '\u{e009}';
/// the lines of the right-click menu
pub(crate) const CHANGE: &str = "Change array";
pub(crate) const APART: &str = "Take apart";
pub(crate) const AGAIN: &str = "Array of this array";
pub(crate) const SKIP: &str = "Switch this member off";

#[allow(dead_code)]
const LINE: f64 = crate::gui_numbers::default::panel::list_row;
#[allow(dead_code)]
const FIELD: f64 = crate::gui_numbers::default::panel::field_row;
/// the first field under the top of the panel, after the kinds
const TOP: f64 = 58.0;
/// the tabs of the kinds take two rows
const TABS: f64 = 24.0;
const KINDS: [&str; 4] = ["line", "around", "helix", "along"];
const NAMES: [&str; 5] = ["Line", "Grid", "Around", "Helix", "Along"];

/// one number of the panel: its word in the command, what stands before it, and the value as typed
#[derive(Clone, Debug)]
pub(crate) struct Number {
    word: &'static str,
    label: &'static str,
    pub value: String,
}

fn number(word: &'static str, label: &'static str, v: f64) -> Number {
    Number { word, label, value: short(v) }
}

#[derive(Clone, Debug)]
pub(crate) struct Arraying {
    /// the row that is repeated, or the array that is changed (its label)
    row: String,
    change: bool,
    /// line, around, helix, along
    pub kind: usize,
    axis: usize,
    /// the numbers of each kind: what was typed for one stays while another is looked at
    pub fields: [Vec<Number>; 4],
    now: usize,
    /// the first digit replaces the number
    /// the numbers of the members that are off
    pub skip: Vec<usize>,
    scroll: usize,
    /// Along: the part and the edge that was clicked, and do the members turn with the edge
    pub edge: Option<(String, u32)>,
    turned: bool,
    /// a face beside that edge, clicked: the members stand on it
    face: Option<String>,
    /// a line with a second way
    pub grid: bool,
    /// Line, Grid, Around: the numbers are the whole way (or angle), not the step from one to the next
    whole: bool,
}

impl Arraying {
    fn count(&self) -> usize {
        self.shown().iter().filter(|f| f.word.starts_with("count")).map(|f| f.value.parse::<usize>().unwrap_or(1).max(1)).product()
    }
    /// the numbers that are shown: a line has no second way
    fn shown(&self) -> &[Number] {
        let all = &self.fields[self.kind];
        if self.kind == 0 && !self.grid { &all[..4.min(all.len())] } else { all }
    }
    /// the tab of the kind
    fn tab(&self) -> usize {
        match self.kind {
            0 => self.grid as usize,
            k => k + 1,
        }
    }
    fn top(&self) -> f64 {
        if self.change { TOP } else { TOP + TABS }
    }
    /// how far down the ticks begin
    fn head(&self) -> f64 {
        self.top() + self.shown().len() as f64 * gn!(panel.field_row) + [1.0, 2.0, 1.0, 2.0][self.kind] * gn!(panel.field_row) + 22.0
    }
    /// the whole way or the step: the words and labels of the numbers change, not the numbers
    fn set_whole(&mut self, whole: bool) {
        self.whole = whole;
        let line = [("dx", "Step X", "Whole way X"), ("dy", "Step Y", "Whole way Y"), ("dz", "Step Z", "Whole way Z")];
        for (n, (word, step, all)) in self.fields[0].iter_mut().skip(1).zip(line) {
            (n.word, n.label) = if whole { ("to", all) } else { (word, step) };
        }
        if let Some(n) = self.fields[1].get_mut(1) {
            (n.word, n.label) = if whole { ("angle", "Angle (all)") } else { ("step", "Step (deg)") };
        }
    }
}

pub(crate) static PANEL: Panel = Panel {
    name: "array",
    opens: |_, c| c == KEY,
    open: |app, _| app.array_open(None),
    title: |_| Some((String::from("Array"), "array")),
    tall: |app| Some(app.array_size().1),
    confirm: App::array_confirm,
    revert: |app| app.pui.entry.text.take().is_some(),
    accept: App::array_ok,
    cancel: App::array_cancel,
    key: App::array_key,
    press: App::array_press,
    wheel: App::array_wheel,
    paint: App::array_paint,
    ran: |app, cmd| {
        if !matches!(cmd.split_whitespace().next(), Some("edges" | "list" | "regions" | "measure" | "select")) {
            app.panel.shut();
        }
    },
    named: App::array_named,
    reveal: |app, k| {
        if let Some(s) = app.panel.get_mut::<Arraying>() {
            s.scroll = k;
        }
    },
    ..Panel::NONE
};

/// what lies under a point of the panel
#[derive(Clone, Copy, PartialEq)]
enum Spot {
    Kind(usize),
    Axis(usize),
    /// Along: turned with the edge, or as the first one stands
    Turned,
    /// the whole way, or the step from one to the next
    Whole,
    Field(usize),
    Member(usize),
    Panel,
}

impl App {
    pub(crate) fn arraying(&self) -> Option<&Arraying> {
        self.panel.get()
    }

    /// opens the panel for the selected row (else the active part); a row of an array, or a member of one: that array
    /// is changed
    pub(crate) fn array_open(&mut self, row: Option<usize>) {
        self.array_begin(row, false);
    }

    /// an array of this array: all its members are repeated together
    pub(crate) fn array_open_again(&mut self, row: usize) {
        self.array_begin(Some(row), true);
    }

    fn array_begin(&mut self, row: Option<usize>, again: bool) {
        panels::leave(self);
        let p = &self.project;
        let row = row.or(self.picks.first().copied()).or(self.picked).or(Some(p.part)).filter(|i| *i < p.nodes.len());
        let Some(mut i) = row else {
            self.note = String::from("! array: select a part, an assembly or an array first");
            return;
        };
        if let Some((a, _)) = p.member_of(i) {
            i = a;
        } else if let Some(a) = p.source_of(i) {
            i = a;
        }
        // a chain has a panel of its own
        if !again && p.array_of(i).is_some_and(|a| matches!(a.way, Way::Chain { .. })) {
            return self.chain_open(i);
        }
        if p.is_sketch(i) {
            self.note = format!("! array: {} is a sketch: pull it first, a part is repeated", p.nodes[i].name);
            return;
        }
        // a step that leaves the first one free
        let size = p.placed.get(i).and_then(|b| b.as_ref()).map_or(20.0, |b| {
            let (lo, hi) = b.points.iter().fold((f64::MAX, f64::MIN), |m, q| (m.0.min(q[0]), m.1.max(q[0])));
            ((hi - lo) * 1.5).ceil().max(1.0)
        });
        let at = |v: [f64; 3]| vec![number("at", "Axis at X", v[0]), number("at", "Axis at Y", v[1]), number("at", "Axis at Z", v[2])];
        let step = |s: [f64; 3]| vec![number("dx", "Step X", s[0]), number("dy", "Step Y", s[1]), number("dz", "Step Z", s[2])];
        let second = |m: usize, s: [f64; 3]| [vec![number("count2", "Rows (2nd way)", m as f64)], vec![number("dx", "Row step X", s[0]), number("dy", "Row step Y", s[1]), number("dz", "Row step Z", s[2])]].concat();
        let mut s = Arraying {
            row: p.nodes[i].name.clone(),
            change: false,
            kind: 1,
            axis: 2,
            fields: [
                [vec![number("count", "Count", 4.0)], step([size, 0.0, 0.0]), second(1, [0.0, size, 0.0])].concat(),
                [vec![number("count", "Count", 6.0), number("angle", "Angle (all)", 360.0)], at([0.0; 3])].concat(),
                [vec![number("count", "Count", 12.0), number("step", "Step (deg)", 30.0), number("rise", "Rise (mm)", 5.0)], at([0.0; 3])].concat(),
                vec![number("count", "Count", 6.0), number("from", "From (0..1)", 0.0), number("to", "To (0..1)", 1.0)],
            ],
            now: 0,
            skip: vec![],
            scroll: 0,
            edge: None,
            turned: true,
            face: None,
            grid: false,
            whole: true,
        };
        if let Some(a) = p.array_of(i).filter(|_| !again) {
            s.change = true;
            s.skip = a.skip.iter().map(|k| a.number(*k)).collect();
            s.skip.sort_unstable();
            let count = vec![number("count", "Count", a.count as f64)];
            match &a.way {
                // (handled above)
                Way::Chain { .. } => {}
                Way::Line { by, whole, second: two } => {
                    s.kind = 0;
                    let one = if *whole { vec![number("to", "Whole way X", by[0]), number("to", "Whole way Y", by[1]), number("to", "Whole way Z", by[2])] } else { step(*by) };
                    (s.grid, s.whole) = (two.is_some(), *whole);
                    s.fields[0] = [count, one, second(two.map_or(1, |t| t.1), two.map_or([0.0, size, 0.0], |t| t.0))].concat();
                }
                Way::Around { axis, at: q, angle, step } => {
                    (s.kind, s.axis, s.whole) = (1, *axis, !*step);
                    s.fields[1] = [count, vec![if *step { number("step", "Step (deg)", *angle) } else { number("angle", "Angle (all)", *angle) }], at(*q)].concat();
                }
                Way::Helix { axis, at: q, step, rise } => {
                    (s.kind, s.axis) = (2, *axis);
                    s.fields[2] = [count, vec![number("step", "Step (deg)", *step), number("rise", "Rise (mm)", *rise)], at(*q)].concat();
                }
                Way::Along { from, to, .. } | Way::Wall { from, to, .. } => {
                    s.kind = 3;
                    s.fields[3] = [count, vec![number("from", "From (0..1)", *from), number("to", "To (0..1)", *to)]].concat();
                }
            }
        }
        (self.mode, self.menu) = (Mode::Model, None);
        self.tool(Tool::Select);
        self.note = format!("array of {}: type the numbers (Tab: the next one), a tick below switches a member off; Enter accepts, Esc cancels", s.row);
        panels::open(self, &PANEL, s);
    }

    /// the one command the panel stands for: with what is typed into the marked field, as OK would take it
    pub(crate) fn array_command(&self) -> Result<String, String> {
        self.array_command_of(true)
    }

    // typed_too false: the confirmed numbers only (the preview)
    fn array_command_of(&self, typed_too: bool) -> Result<String, String> {
        let s = self.arraying().ok_or("no array panel is open")?;
        let mut fields = s.shown().to_vec();
        if let (true, Some(t), Some(f)) = (typed_too, &self.pui.entry.text, fields.get_mut(s.now)) {
            f.value = t.clone();
        }
        if let Some(f) = fields.iter().find(|f| f.value.replace(',', ".").parse::<f64>().is_err()) {
            return Err(format!("array: {} needs a number", f.label));
        }
        let mut cmd = format!("array row \"{}\"", s.row);
        if !s.change {
            cmd += &format!(" {}", KINDS[s.kind]);
        }
        if s.kind == 3 && !s.change && s.edge.is_none() {
            return Err(String::from("array: click the edge the members stand along, in the view"));
        }
        if let Some((part, e)) = s.edge.as_ref().filter(|_| s.kind == 3) {
            cmd += &format!(" edge {e}");
            if !s.change {
                cmd += &format!(" of \"{part}\" orient {}", if s.turned { "normal" } else { "keep" });
            }
            if let Some(f) = &s.face {
                cmd += &format!(" face {f}");
            }
        }
        if matches!(s.kind, 1 | 2) {
            cmd += &format!(" axis {}", ["x", "y", "z"][s.axis]);
        }
        let one = fields.iter().find(|f| f.word == "count2").is_none_or(|f| f.value == "1");
        let had_two = s.change && s.kind == 0 && matches!(self.project.find(&s.row).ok().and_then(|i| self.project.array_of(i)).map(|a| &a.way), Some(Way::Line { second: Some(_), .. }));
        let mut last = "";
        for (k, f) in fields.iter().enumerate() {
            let second = s.kind == 0 && k >= 4;
            if second && one && !had_two {
                break;
            }
            if f.word == "count2" {
                cmd += " line2";
            }
            // three numbers after one word
            cmd += &if f.word == last && matches!(f.word, "at" | "to") { format!(" {}", f.value) } else { format!(" {} {}", f.word, f.value) };
            last = f.word;
        }
        let places = s.count();
        let skip: Vec<String> = s.skip.iter().filter(|n| **n <= places).map(usize::to_string).collect();
        if !skip.is_empty() {
            cmd += &format!(" skip {}", skip.join(" "));
        } else if s.change {
            cmd += " skip off";
        }
        Ok(cmd)
    }

    fn array_ok(&mut self) {
        match self.array_command() {
            // carried out: the panel closes (`ran`); refused: it stays, the note says what to change
            Ok(cmd) => {
                self.run(&cmd);
            }
            Err(e) => self.note = format!("! {e}"),
        }
    }

    fn array_cancel(&mut self) {
        self.panel.shut();
        self.note = String::from("array: cancelled");
    }

    /// the menu line of a member: the array without it
    pub(crate) fn array_skip_one(&mut self, node: usize) {
        let Some((i, n)) = self.project.member_of(node) else { return };
        let Some(a) = self.project.array_of(i) else { return };
        let mut skip: Vec<usize> = a.skip.iter().map(|k| a.number(*k)).chain([n]).collect();
        skip.sort_unstable();
        let words: Vec<String> = skip.iter().map(usize::to_string).collect();
        self.run(&format!("array row {} skip {}", self.project.name_of(i), words.join(" ")));
    }

    /// how many ticks fit, and the height of the panel
    fn array_size(&self) -> (usize, f64) {
        let Some(s) = self.arraying() else { return (0, 0.0) };
        let room = ((self.size.1 as f64 - self.bar_h() - 60.0 - s.head() - 8.0) / gn!(panel.list_row)).floor().clamp(2.0, gn!(panel.array_rows)) as usize;
        let vis = s.count().saturating_sub(1).min(room);
        (vis, s.head() + vis as f64 * gn!(panel.list_row) + 8.0)
    }

    fn array_named(&self) -> Vec<Named> {
        let Some(s) = self.arraying() else { return vec![] };
        let (x, y) = panels::corner(self);
        let row = |k: usize| y + s.top() + k as f64 * gn!(panel.field_row);
        let fields = s.shown().len();
        let mut all = if s.change { vec![] } else { crate::named::tabs(x, y + 30.0, &NAMES, Some(s.tab())) };
        all.extend(s.shown().iter().enumerate().map(|(k, f)| Named::new(Name::Field, f.label, (x + 130.0, row(k), 110.0, 22.0))));
        if matches!(s.kind, 1 | 2) {
            all.extend(["X", "Y", "Z"].iter().enumerate().map(|(k, n)| Named::new(Name::Button, *n, (x + 130.0 + k as f64 * 34.0, row(fields), 30.0, 22.0))));
        }
        let wide = gn!(panel.width) - 18.0;
        if matches!(s.kind, 0 | 1) {
            all.push(Named::new(Name::Button, "numbers", (x + 8.0, row(fields + s.kind), wide, 22.0)));
        }
        if s.kind == 3 && !s.change {
            all.push(Named::new(Name::Button, "turned", (x + 8.0, row(s.fields[3].len() + 1), wide, 22.0)));
        }
        let (vis, tall) = (self.array_size().0, gn!(panel.list_row));
        for k in 0..s.count().saturating_sub(1) {
            let seen = k >= s.scroll && k < s.scroll + vis;
            let at = y + s.head() + if seen { (k - s.scroll) as f64 * tall } else { 0.0 };
            let mut n = Named::new(Name::Line, format!("member {}", k + 2), (x + 8.0, at, 100.0, tall));
            n.hidden = (!seen).then_some(k.min(s.count().saturating_sub(1).saturating_sub(vis)));
            all.push(n);
        }
        all
    }

    fn array_spot(&self, sx: f64, sy: f64) -> Option<Spot> {
        let s = self.arraying()?;
        if !panels::over(self, sx, sy) {
            return None;
        }
        let (x, y) = panels::corner(self);
        let (dx, dy) = (sx - x, sy - y);
        let fields = s.shown().len();
        if (30.0..30.0 + 2.0 * TABS).contains(&dy) && !s.change {
            return Some(crate::forms::tab_at(x, y + 30.0, &NAMES, sx, sy).map_or(Spot::Panel, Spot::Kind));
        }
        let row = ((dy - s.top()) / gn!(panel.field_row)).floor();
        if row >= 0.0 && (row as usize) < fields {
            return Some(Spot::Field(row as usize));
        }
        if row as usize == fields && row >= 0.0 && matches!(s.kind, 1 | 2) {
            let k = ((dx - 130.0) / 34.0).floor();
            return Some(if (0.0..3.0).contains(&k) { Spot::Axis(k as usize) } else { Spot::Panel });
        }
        if s.kind == 3 && !s.change && row as usize == fields + 1 && row >= 0.0 {
            return Some(Spot::Turned);
        }
        if matches!(s.kind, 0 | 1) && row >= 0.0 && row as usize == fields + s.kind {
            return Some(Spot::Whole);
        }
        let k = ((dy - s.head()) / gn!(panel.list_row)).floor();
        Some(match k >= 0.0 && (k as usize) < self.array_size().0 {
            // (the first member is not switched off)
            true => Spot::Member(s.scroll + k as usize + 2),
            false => Spot::Panel,
        })
    }

    fn array_press(&mut self, sx: f64, sy: f64) -> bool {
        let Some(spot) = self.array_spot(sx, sy) else { return self.array_edge(sx, sy) };
        let Some(s) = self.panel.get_mut::<Arraying>() else { return false };
        match spot {
            Spot::Kind(k) => {
                (s.kind, s.grid) = (k.saturating_sub(1), k == 1);
                (s.now, s.scroll) = (0, 0);
                s.set_whole(s.kind == 1);
                if s.grid && s.fields[0].get(4).is_some_and(|f| f.value == "1") {
                    s.fields[0][4].value = String::from("2");
                }
            }
            Spot::Whole => s.set_whole(!s.whole),
            Spot::Axis(k) => s.axis = k,
            Spot::Turned => s.turned = !s.turned,
            Spot::Field(k) => s.now = k,
            Spot::Member(n) => match s.skip.iter().position(|x| *x == n) {
                Some(at) => {
                    s.skip.remove(at);
                }
                None => {
                    s.skip.push(n);
                    s.skip.sort_unstable();
                }
            },
            Spot::Panel => {}
        }
        true
    }

    // Along: a click in the view takes the edge under the mouse. true: used
    fn array_edge(&mut self, sx: f64, sy: f64) -> bool {
        if sy < self.ribbon_drawn_h() || sx < self.tree_w() || self.arraying().is_none_or(|s| s.kind != 3) {
            return false;
        }
        // a face beside the edge that is chosen: the members stand on that one
        if let (None, Some((part, _))) = (self.hover_edge, self.arraying().and_then(|s| s.edge.clone())) {
            let hit = self.pick_body_pub(sx, sy).filter(|b| self.project.nodes[self.project.owner(b.0)].name == part);
            let own = hit.filter(|b| self.project.nodes[self.project.owner(b.0)].kind.part().is_some_and(|d| d.untouched()));
            if let Some(f) = own.and_then(|(n, t)| self.part_of(n)?.face_of.get(t).copied()) {
                if let Some(s) = self.panel.get_mut::<Arraying>() {
                    s.face = Some(format!("face {f}"));
                }
                self.note = format!("the members stand on face {f} of {part}");
                return true;
            }
        }
        let Some((node, _)) = self.hover_edge else {
            self.note = String::from("! array along: click an edge of a part (it lights up under the mouse)");
            return true;
        };
        let part = self.project.owner(node);
        let own = self.arraying().map(|s| s.row.clone()).unwrap_or_default();
        let found = self.project.nodes[part].kind.part().ok_or(String::from("not a part")).and_then(|d| d.edge_rows(None)).map(|rows| self.edge_id_under(&rows));
        let name = self.project.nodes[part].name.clone();
        match found {
            Ok(_) if name == own => self.note = format!("! array along: {name} cannot stand on an edge of its own: click an edge of another part"),
            Ok(Some(e)) => {
                if let Some(s) = self.panel.get_mut::<Arraying>() {
                    (s.edge, s.face) = (Some((name.clone(), e)), None);
                }
                self.note = format!("along edge {e} of {name}; type the numbers, Enter accepts");
            }
            Ok(None) => self.note = format!("! array along: this edge of {name} was made by another part (a cut, a fuse): it has no number of its own to hold on to"),
            Err(e) => self.note = format!("! {e}"),
        }
        true
    }

    // what is typed goes into the marked field
    fn array_confirm(&mut self) -> bool {
        let Some(s) = self.arraying() else { return true };
        let label = s.fields[s.kind].get(s.now).map_or("array", |f| f.label);
        let Ok(text) = self.entry_take(label) else { return false };
        if let (Some(t), Some(s)) = (text, self.panel.get_mut::<Arraying>()) {
            s.fields[s.kind][s.now].value = t;
        }
        true
    }

    fn array_key(&mut self, c: char) -> bool {
        if c == '\t' && !self.array_confirm() {
            return true;
        }
        let Some(s) = self.panel.get_mut::<Arraying>() else { return false };
        let n = s.shown().len();
        match c {
            '0'..='9' | '.' | ',' | '-' | '\x08' => {
                let value = &s.fields[s.kind][s.now].value;
                self.pui.entry.key(value, if c == ',' { '.' } else { c });
            }
            '\t' => s.now = (s.now + 1) % n,
            // the button once more
            KEY => self.array_cancel(),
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

    fn array_wheel(&mut self, notches: f64) -> bool {
        if self.array_spot(self.mouse.0, self.mouse.1).is_none() {
            return false;
        }
        let vis = self.array_size().0;
        if let Some(s) = self.panel.get_mut::<Arraying>() {
            let most = (s.count() - 1).saturating_sub(vis);
            s.scroll = (s.scroll as f64 - notches * 3.0).clamp(0.0, most as f64) as usize;
        }
        true
    }

    // the places of the members as thin outlines; of very many: a cross each
    fn array_preview(&self, c: &mut Canvas) -> Option<String> {
        let cmd = self.array_command_of(false).ok()?;
        let (src, places) = match self.project.array_would(&cmd) {
            Ok(x) => x,
            Err(e) => return Some(e),
        };
        let (w, h) = self.size;
        let col = |name: &str| self.set.color(&format!("colors.{name}"));
        // the edges of what is repeated, as it stands now (every part in an assembly)
        let mut lines: Vec<Vec<[f64; 3]>> = vec![];
        let mut open = vec![src];
        while let Some(i) = open.pop() {
            match &self.project.nodes[i].kind {
                Kind::Assembly | Kind::Array(_) => open.extend((0..self.project.nodes.len()).filter(|k| self.project.nodes[*k].parent == Some(i) && !self.project.is_sketch(*k))),
                _ => {
                    if let Some(p) = self.project.placed.get(i).and_then(|p| p.as_ref()) {
                        lines.extend(p.edges.iter().map(|e| e.iter().map(|k| p.points[*k as usize]).collect::<Vec<_>>()));
                    }
                }
            }
        }
        let points = lines.iter().map(Vec::len).sum::<usize>();
        let few = points * places.len() < 60_000;
        let (lo, hi) = lines.iter().flatten().fold(([f64::MAX; 3], [f64::MIN; 3]), |m, q| ([0, 1, 2].map(|k| m.0[k].min(q[k])), [0, 1, 2].map(|k| m.1[k].max(q[k]))));
        let mid = [0, 1, 2].map(|k| (lo[k] + hi[k]) / 2.0);
        for (_, skipped, (t, s)) in places.iter().filter(|m| m.0 > 1) {
            let color = col(if *skipped { "text_hidden" } else { "highlight" });
            let put = |p: [f64; 3]| {
                let q = crate::project::apply(t, p);
                self.view.at(&[0, 1, 2].map(|i| q[i] + s[i]), w, h)
            };
            if points > 0 {
                let m = put(mid);
                for (dx, dy) in [(4.0, 0.0), (0.0, 4.0)] {
                    c.line([m[0] - dx, m[1] - dy, m[2]], [m[0] + dx, m[1] + dy, m[2]], color, None, false);
                }
            }
            if few && !*skipped {
                for l in &lines {
                    let seen: Vec<[f64; 3]> = l.iter().map(|p| put(*p)).collect();
                    for s in seen.windows(2) {
                        c.line(s[0], s[1], color, None, false);
                    }
                }
            }
        }
        None
    }

    fn array_paint(&self, c: &mut Canvas) {
        let Some(s) = self.arraying() else { return };
        let wrong = self.array_preview(c);
        let col = |name: &str| self.set.color(&format!("colors.{name}"));
        let (x, y) = panels::corner(self);
        let (vis, ph) = self.array_size();
        self.panel_box(c, x, y, ph);
        self.head_paint(c, x, y, gn!(panel.width) - 2.0, if s.change { "Array: change" } else { "Array" });
        let cut = crate::letters::fit_dots;
        match s.change {
            true => c.letters(x as isize + 10, y as isize + 34, &cut(&format!("{}: {}", s.row, KINDS[s.kind]), gn!(panel.width) - 20.0), col("text_dim")),
            false => self.tabs_paint(c, x, y + 30.0, &NAMES, s.tab()),
        }
        for (k, f) in s.shown().iter().enumerate() {
            let ry = y + s.top() + k as f64 * gn!(panel.field_row);
            c.letters(x as isize + 10, ry as isize + 4, f.label, col("text"));
            self.field(c, (x + 130.0, ry, 110.0, 22.0), self.pui.entry.shown(s.now == k, &f.value), s.now == k, col("text"));
        }
        if matches!(s.kind, 1 | 2) {
            let ry = y + s.top() + s.shown().len() as f64 * gn!(panel.field_row);
            c.letters(x as isize + 10, ry as isize + 4, "Axis", col("text"));
            for (k, name) in ["X", "Y", "Z"].iter().enumerate() {
                let bx = x + 130.0 + k as f64 * 34.0;
                self.plate(c, (bx, ry, 30.0, 22.0), name, s.axis == k, true);
            }
        }
        if matches!(s.kind, 0 | 1) {
            let ry = y + s.top() + (s.shown().len() + s.kind) as f64 * gn!(panel.field_row);
            self.plate(c, (x + 8.0, ry, gn!(panel.width) - 18.0, 22.0), if s.whole { "numbers: all together" } else { "numbers: from one to next" }, false, true);
        }
        if s.kind == 3 {
            let ry = y + s.top() + s.fields[3].len() as f64 * gn!(panel.field_row);
            let text = match &s.edge {
                Some((part, e)) => format!("edge {e}{} of {part}", s.face.as_ref().map_or(String::new(), |f| format!(", {f}"))),
                None if s.change => String::from("the edge it has"),
                None => String::from("click an edge in the view"),
            };
            c.letters(x as isize + 10, ry as isize + 4, &cut(&text, gn!(panel.width) - 20.0), col("text"));
            if !s.change {
                self.plate(c, (x + 8.0, ry + gn!(panel.field_row), gn!(panel.width) - 18.0, 22.0), if s.turned { "turned: out of the face" } else { "as the first one stands" }, false, true);
            }
        }
        let head = y + s.head();
        let places = s.count();
        let off = s.skip.iter().filter(|n| **n <= places).count();
        let text = wrong.map_or(format!("{} members, {off} off", places - off), |e| e.trim_start_matches("array: ").to_string());
        c.letters(x as isize + 10, head as isize - 18, &cut(&text, gn!(panel.width) - 20.0), col("text_dim"));
        for i in 0..vis {
            let n = s.scroll + i + 2;
            if n > places {
                break;
            }
            let ry = head + i as f64 * gn!(panel.list_row);
            if self.array_spot(self.mouse.0, self.mouse.1) == Some(Spot::Member(n)) {
                self.row_bar(c, (x + 2.0, ry - 1.0, gn!(panel.width) - 6.0, gn!(panel.list_row)), false, col("panel"));
            }
            self.tick(c, x + 8.0, ry + 1.0, !s.skip.contains(&n), true);
            c.letters(x as isize + 26, ry as isize, &format!("member {n}"), col("text"));
        }
        if places - 1 > vis {
            let (len, all) = (gn!(panel.list_row) * vis as f64, (places - 1) as f64);
            self.scroll_bar(c, (x + gn!(panel.width) - 12.0, head, 7.0, len), vis as f64 / all, s.scroll as f64 / all);
        }
    }
}
