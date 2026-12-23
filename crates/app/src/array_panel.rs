// the panel of the button Array: a row is repeated in a line (or a grid), around an axis or on a helix; the same
// panel changes an array that is there (right click on its row: Change array). It shows the places as thin outlines
// while the numbers are typed. Nothing here changes the model: OK (Enter) sends ONE command `array ...` (repeats.rs).
// Tab goes from field to field, a click takes one; the ticks below switch single members off and on.
use crate::app::{App, Mode, Tool};
use crate::doc::short;
use crate::panels::{self, Panel, WIDE};
use crate::project::{Kind, Way};
use crate::view::{Canvas, CHAR_W};

/// the key of the button (it has no letter)
pub(crate) const KEY: char = '\u{e009}';
/// the lines of the right-click menu
pub(crate) const CHANGE: &str = "Change array";
pub(crate) const APART: &str = "Take apart";
pub(crate) const SKIP: &str = "Switch this member off";

const LINE: f64 = 18.0;
const FIELD: f64 = 24.0;
/// the first field under the top of the panel, after the kinds
const TOP: f64 = 58.0;
const KINDS: [&str; 4] = ["line", "around", "helix", "along"];
const NAMES: [&str; 3] = ["Line", "Around", "Helix"];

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
    fresh: bool,
    /// the numbers of the members that are off
    pub skip: Vec<usize>,
    scroll: usize,
}

impl Arraying {
    fn count(&self) -> usize {
        self.fields[self.kind].iter().filter(|f| f.word.starts_with("count")).map(|f| f.value.parse::<usize>().unwrap_or(1).max(1)).product()
    }
    /// how far down the ticks begin
    fn head(&self) -> f64 {
        TOP + self.fields[self.kind].len() as f64 * FIELD + if matches!(self.kind, 1 | 2) { FIELD } else { 0.0 } + 22.0
    }
}

pub(crate) static PANEL: Panel = Panel {
    name: "array",
    opens: |_, c| c == KEY,
    open: |app, _| app.array_open(None),
    title: |_| Some((String::from("Array"), "array")),
    tall: |app| Some(app.array_size().1),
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
    ..Panel::NONE
};

/// what lies under a point of the panel
#[derive(Clone, Copy, PartialEq)]
enum Spot {
    Kind(usize),
    Axis(usize),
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
                vec![],
            ],
            now: 0,
            fresh: true,
            skip: vec![],
            scroll: 0,
        };
        if let Some(a) = p.array_of(i) {
            s.change = true;
            s.skip = a.skip.iter().map(|k| a.number(*k)).collect();
            s.skip.sort_unstable();
            let count = vec![number("count", "Count", a.count as f64)];
            match &a.way {
                Way::Line { by, whole, second: two } => {
                    s.kind = 0;
                    let one = if *whole { vec![number("to", "Whole way X", by[0]), number("to", "Whole way Y", by[1]), number("to", "Whole way Z", by[2])] } else { step(*by) };
                    s.fields[0] = [count, one, second(two.map_or(1, |t| t.1), two.map_or([0.0, size, 0.0], |t| t.0))].concat();
                }
                Way::Around { axis, at: q, angle, step } => {
                    (s.kind, s.axis) = (1, *axis);
                    s.fields[1] = [count, vec![if *step { number("step", "Step (deg)", *angle) } else { number("angle", "Angle (all)", *angle) }], at(*q)].concat();
                }
                Way::Helix { axis, at: q, step, rise } => {
                    (s.kind, s.axis) = (2, *axis);
                    s.fields[2] = [count, vec![number("step", "Step (deg)", *step), number("rise", "Rise (mm)", *rise)], at(*q)].concat();
                }
                Way::Along { from, to, .. } => {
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

    /// the one command the panel stands for
    pub(crate) fn array_command(&self) -> Result<String, String> {
        let s = self.arraying().ok_or("no array panel is open")?;
        let fields = &s.fields[s.kind];
        if let Some(f) = fields.iter().find(|f| f.value.replace(',', ".").parse::<f64>().is_err()) {
            return Err(format!("array: {} needs a number", f.label));
        }
        let mut cmd = format!("array row \"{}\"", s.row);
        if !s.change {
            cmd += &format!(" {}", KINDS[s.kind]);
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
        let room = ((self.size.1 as f64 - self.bar_h() - 60.0 - s.head() - 8.0) / LINE).floor().clamp(2.0, 12.0) as usize;
        let vis = s.count().saturating_sub(1).min(room);
        (vis, s.head() + vis as f64 * LINE + 8.0)
    }

    fn array_spot(&self, sx: f64, sy: f64) -> Option<Spot> {
        let s = self.arraying()?;
        if !panels::over(self, sx, sy) {
            return None;
        }
        let (x, y) = panels::corner(self);
        let (dx, dy) = (sx - x, sy - y);
        let fields = s.fields[s.kind].len();
        if (30.0..54.0).contains(&dy) && !s.change {
            let k = ((dx - 8.0) / 78.0).floor();
            return Some(if (0.0..3.0).contains(&k) { Spot::Kind(k as usize) } else { Spot::Panel });
        }
        let row = ((dy - TOP) / FIELD).floor();
        if row >= 0.0 && (row as usize) < fields {
            return Some(Spot::Field(row as usize));
        }
        if row as usize == fields && row >= 0.0 && matches!(s.kind, 1 | 2) {
            let k = ((dx - 130.0) / 34.0).floor();
            return Some(if (0.0..3.0).contains(&k) { Spot::Axis(k as usize) } else { Spot::Panel });
        }
        let k = ((dy - s.head()) / LINE).floor();
        Some(match k >= 0.0 && (k as usize) < self.array_size().0 {
            // (the first member is not switched off)
            true => Spot::Member(s.scroll + k as usize + 2),
            false => Spot::Panel,
        })
    }

    fn array_press(&mut self, sx: f64, sy: f64) -> bool {
        let Some(spot) = self.array_spot(sx, sy) else { return false };
        let Some(s) = self.panel.get_mut::<Arraying>() else { return false };
        match spot {
            Spot::Kind(k) => (s.kind, s.now, s.fresh, s.scroll) = (k, 0, true, 0),
            Spot::Axis(k) => s.axis = k,
            Spot::Field(k) => (s.now, s.fresh) = (k, true),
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

    fn array_key(&mut self, c: char) -> bool {
        let Some(s) = self.panel.get_mut::<Arraying>() else { return false };
        let n = s.fields[s.kind].len();
        match c {
            '0'..='9' | '.' | ',' | '-' => {
                let f = &mut s.fields[s.kind][s.now];
                if std::mem::take(&mut s.fresh) {
                    f.value.clear();
                }
                f.value.push(if c == ',' { '.' } else { c });
            }
            '\x08' => {
                s.fresh = false;
                s.fields[s.kind][s.now].value.pop();
            }
            '\t' => (s.now, s.fresh) = ((s.now + 1) % n, true),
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
        let cmd = self.array_command().ok()?;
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
        c.rect(x - 1.0, y - 1.0, WIDE, ph, col("highlight"));
        c.rect(x, y, WIDE - 2.0, ph - 2.0, col("panel"));
        self.head_paint(c, x, y, WIDE - 2.0, if s.change { "Array: change" } else { "Array" });
        let most = |room: f64| (room / CHAR_W as f64) as usize;
        let cut = |t: &str, room: f64| t.chars().take(most(room)).collect::<String>();
        match s.change {
            true => c.letters(x as isize + 10, y as isize + 34, &cut(&format!("{}: {}", s.row, KINDS[s.kind]), WIDE - 20.0), col("text_dim")),
            false => {
                for (k, name) in NAMES.iter().enumerate() {
                    let bx = x + 8.0 + k as f64 * 78.0;
                    if s.kind == k {
                        self.field_mark(c, bx, y + 30.0, 74.0, 22.0);
                    } else {
                        c.rect(bx, y + 30.0, 74.0, 22.0, col("button"));
                    }
                    c.letters(bx as isize + 8, y as isize + 34, name, col("text"));
                }
            }
        }
        for (k, f) in s.fields[s.kind].iter().enumerate() {
            let ry = y + TOP + k as f64 * FIELD;
            c.letters(x as isize + 10, ry as isize + 4, f.label, col("text"));
            let typed = if s.now == k {
                self.field_mark(c, x + 130.0, ry, 108.0, 22.0);
                format!("{}_", f.value)
            } else {
                c.rect(x + 130.0, ry, 108.0, 22.0, col("text_box"));
                f.value.clone()
            };
            c.letters(x as isize + 138, ry as isize + 4, &cut(&typed, 98.0), col("text"));
        }
        if matches!(s.kind, 1 | 2) {
            let ry = y + TOP + s.fields[s.kind].len() as f64 * FIELD;
            c.letters(x as isize + 10, ry as isize + 4, "Axis", col("text"));
            for (k, name) in ["X", "Y", "Z"].iter().enumerate() {
                let bx = x + 130.0 + k as f64 * 34.0;
                if s.axis == k {
                    self.field_mark(c, bx, ry, 30.0, 22.0);
                } else {
                    c.rect(bx, ry, 30.0, 22.0, col("button"));
                }
                c.letters(bx as isize + 11, ry as isize + 4, name, col("text"));
            }
        }
        let head = y + s.head();
        let places = s.count();
        let off = s.skip.iter().filter(|n| **n <= places).count();
        let text = wrong.map_or(format!("{} members, {off} off", places - off), |e| e.trim_start_matches("array: ").to_string());
        c.letters(x as isize + 10, head as isize - 18, &cut(&text, WIDE - 20.0), col("text_dim"));
        for i in 0..vis {
            let n = s.scroll + i + 2;
            if n > places {
                break;
            }
            let ry = head + i as f64 * LINE;
            if self.array_spot(self.mouse.0, self.mouse.1) == Some(Spot::Member(n)) {
                c.rect(x + 2.0, ry - 1.0, WIDE - 6.0, LINE, col("button"));
            }
            c.rect(x + 8.0, ry + 2.0, 12.0, 12.0, col("text_dim"));
            c.rect(x + 9.0, ry + 3.0, 10.0, 10.0, col("text_box"));
            if !s.skip.contains(&n) {
                c.rect(x + 11.0, ry + 5.0, 6.0, 6.0, col("selected"));
            }
            c.letters(x as isize + 26, ry as isize, &format!("member {n}"), col("text"));
        }
        if places - 1 > vis {
            let (len, all) = (LINE * vis as f64, (places - 1) as f64);
            c.rect(x + WIDE - 10.0, head, 5.0, len, col("tab_strip"));
            c.rect(x + WIDE - 10.0, head + len * s.scroll as f64 / all, 5.0, (len * vis as f64 / all).max(8.0), col("highlight"));
        }
    }
}
