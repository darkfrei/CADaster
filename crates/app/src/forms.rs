// ONE panel for every tool that is a command with numbers, names and choices: the tables in forms_core.rs say which TOOLS there
// are, the MODES of each (a row of tabs at the top of the panel, one click changes it and its fields follow) and the FIELDS of a
// mode. The panel puts them together to ONE text command and sends it through App::run. A new tool, mode or word is a line in
// that table and no code here. A field can be typed, chosen from a list, switched, or filled by a click: on an edge, a face, a
// point or a row (while its field is marked). What is left empty is left out of the command.
use crate::app::{App, Mode as Side, Sel, Tool as Draw};
use crate::doc::short;
use crate::named::Named;
use crate::panels::{self, Panel};
use crate::project;
use crate::view::Canvas;

#[path = "shell_faces.rs"]
mod open_faces;
#[path = "shell_arrow.rs"]
mod shell_arrow;
#[path = "chain_panel.rs"]
pub(crate) mod chain_panel;

/// what a field is and how it goes into the command
#[derive(Clone, Copy, Debug)]
pub(crate) enum Kind {
    /// a number: what stands there at first ("" = may stay empty)
    Num(&'static str),
    /// a number without which there is no command
    Need(&'static str),
    /// a text in quotes; as it is typed; the second: it may not be empty
    Text(bool),
    Raw(&'static str),
    /// one of these: what the panel shows, the words of the command
    Pick(&'static [(&'static str, &'static str)]),
    /// a word that is there or not
    Flag,
    /// a row of the tree, from a list or by a click; true: it may not be empty
    Row(bool),
    /// a coordinate of a point: fields with one word follow each other. A click in the view fills all of them
    Space,
    /// the same in the coordinates of the active part, and in the open sketch (two of them)
    Own,
    Flat,
    /// an edge and a face of the shown body by their numbers, by a click
    Edge,
    Face,
    /// one more edge; it may be empty
    EdgeToo,
    /// one more face, that may be left out
    FaceToo,
    /// an edge or face of the active part as fillet and chamfer name them
    OwnFace,
    /// a line and a circle of the open sketch, by a click
    Line,
    Circle,
    /// an endless helper line of the open sketch (helper_tool.rs)
    Helper,
    /// for a new sketch (new_sketch.rs): a plane, a sketch or a flat face; a point of space as Space, also an end of a sketch line and the
    /// origin; and where a direction looks to
    Plane,
    Spot,
    Toward,
    /// a text in quotes with letters of every script that the stroke font has (stroke_font.rs); it may not be empty
    Letters,
    /// for a chain (chain_panel.rs): a row that may be left out; the sketch of the line, by a click on the line too; a hinge
    /// point of a link in the link's own coordinates, by a click on a round edge or face, or on a flat face
    Spare,
    Path,
    Hinge,
}

impl Kind {
    /// a number that counts when it is confirmed
    fn holds_number(self) -> bool {
        matches!(self, Kind::Num(_) | Kind::Need(_) | Kind::Space | Kind::Own | Kind::Flat | Kind::Spot | Kind::Hinge)
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Field {
    pub word: &'static str,
    pub label: &'static str,
    pub kind: Kind,
}

#[derive(Clone, Copy)]
pub(crate) struct FormMode {
    pub name: &'static str,
    /// how the command begins
    pub line: &'static str,
    /// one or two lines under the fields
    pub about: &'static str,
    pub fields: &'static [Field],
    /// a click on its tab does it at once (a question, a tool that goes on with clicks)
    pub at_once: bool,
    /// what is done with the words instead of running them as a command
    pub go: Option<fn(&mut App, &str) -> bool>,
}

pub(crate) const PLAIN: FormMode = FormMode { name: "", line: "", about: "", fields: &[], at_once: false, go: None };

pub(crate) struct FormTool {
    pub id: &'static str,
    pub title: &'static str,
    pub icon: &'static str,
    pub key: char,
    pub tip: &'static str,
    /// the command its help is about
    pub help: &'static str,
    /// the add-on it belongs to ("": the core)
    pub addon: &'static str,
    /// it stays open after OK (several things in a row)
    pub stays: bool,
    pub modes: &'static [FormMode],
}

pub(crate) struct Filling {
    pub tool: &'static FormTool,
    pub mode: usize,
    pub values: Vec<Vec<String>>,
    now: usize,
    /// the first digit replaces what stands in the field
    fresh: bool,
    /// the panel itself marked a face field (shell_faces.rs): a number that is typed is not meant for it
    own_mark: bool,
    /// Shell: the arrow while it is held, was a preview too slow to follow it, and the bodies of the preview (shell_arrow.rs)
    arrow: crate::arrow_value::Held,
    slow: bool,
    shown: Vec<(usize, std::rc::Rc<crate::model::Part>)>,
}

#[allow(dead_code)]
const FIELD: f64 = crate::gui_numbers::default::panel::field_row;
const TABS_AT: f64 = 30.0;
pub(crate) const TAB_H: f64 = 22.0;

pub(crate) static PANEL: Panel = Panel {
    name: "form",
    opens: |_, c| crate::forms_core::TOOLS.iter().any(|t| t.key == c),
    open: |app, c| {
        if let Some(t) = crate::forms_core::TOOLS.iter().find(|t| t.key == c) {
            app.form_open(t, app.form_first_mode(t));
        }
    },
    owner: |app| app.filling().map_or("", |f| f.tool.addon),
    title: |app| app.filling().map(|f| (format!("{}: {}", f.tool.title, f.tool.modes[f.mode].name), f.tool.help)),
    tall: |app| app.filling().map(|_| app.form_tall()),
    shows_typed: true,
    confirm: App::form_confirm,
    revert: |app| app.pui.entry.text.take().is_some(),
    drag: App::shell_drag,
    drop: |app, _| app.shell_drop(),
    accept: App::form_ok,
    cancel: |app| {
        app.form_end();
        app.note = String::from("closed");
    },
    leave: App::form_end,
    key: App::form_key,
    press: App::form_press,
    wheel: App::params_wheel,
    moved: |app, sx, sy| {
        let on = panels::over(app, sx, sy);
        if on {
            (app.hover, app.hover_edge, app.hover_sel) = (None, None, Sel::None);
        }
        on || app.params_tip_left()
    },
    paint: App::form_paint,
    named: App::form_things,
    reveal: App::params_reveal,
    ..Panel::NONE
};

/// the tabs of the modes of a tool, in as many rows as they need: x, y, width of each; and how high all of it is. The one
/// layout of modes for every tool panel
pub(crate) fn mode_tabs(x: f64, y: f64, names: &[&str]) -> (Vec<(f64, f64, f64)>, f64) {
    let (left, right) = (x + 8.0, x + gn!(panel.width) - 10.0);
    let (mut at, mut row) = (left, 0.0);
    let mut out = vec![];
    for n in names {
        let w = crate::letters::wide(n).ceil() + 14.0;
        if at > left && at + w > right {
            (at, row) = (left, row + 1.0);
        }
        out.push((at, y + row * (TAB_H + 2.0), w));
        at += w + 3.0;
    }
    (out, (row + 1.0) * (TAB_H + 2.0))
}

/// the tab under a point
pub(crate) fn tab_at(x: f64, y: f64, names: &[&str], sx: f64, sy: f64) -> Option<usize> {
    mode_tabs(x, y, names).0.iter().position(|b| sx >= b.0 && sx < b.0 + b.2 && sy >= b.1 && sy < b.1 + TAB_H)
}

impl App {
    pub(crate) fn tabs_paint(&self, c: &mut Canvas, x: f64, y: f64, names: &[&str], now: usize) {
        for (k, (b, n)) in mode_tabs(x, y, names).0.iter().zip(names).enumerate() {
            self.plate(c, (b.0, b.1, b.2, TAB_H), n, k == now, true);
        }
    }

    pub(crate) fn filling(&self) -> Option<&Filling> {
        self.panel.get()
    }

    /// the marked field of the open tool takes a part by a click (hover_look.rs lights it whole)
    pub(crate) fn row_asked(&self) -> bool {
        self.filling().is_some_and(|f| f.tool.modes[f.mode].fields.get(f.now).is_some_and(|d| matches!(d.kind, Kind::Row(_) | Kind::Spare | Kind::Path)))
    }

    /// opens a tool at one of its modes
    pub(crate) fn form_open(&mut self, tool: &'static FormTool, mode: usize) {
        if self.filling().is_some_and(|f| f.tool.id == tool.id && f.mode == mode) {
            // its button once more
            self.form_end();
            return;
        }
        let selected = self.faces_selected();
        panels::leave(self);
        let values = tool.modes.iter().map(|m| m.fields.iter().map(|f| match f.kind {
            Kind::Num(v) | Kind::Need(v) | Kind::Raw(v) => v.to_string(),
            Kind::Pick(l) => String::from(if l == crate::forms_core::KEEPS && !self.applies() { "1" } else { "0" }),
            // (the line that is picked already)
            Kind::Helper => self.helper_picked().map_or(String::new(), |n| n.to_string()),
            Kind::Plane => self.plane_picked().unwrap_or_default(),
            _ => String::new(),
        }).collect()).collect();
        panels::open(self, &PANEL, Filling { tool, mode, values, now: 0, fresh: true, own_mark: false, arrow: Default::default(), slow: false, shown: vec![] });
        // (the lines of a sketch that is drawn in stay what is clicked)
        if !tool.modes.iter().any(|m| m.fields.iter().any(|f| matches!(f.kind, Kind::Line | Kind::Circle | Kind::Helper | Kind::Flat))) {
            (self.mode, self.menu) = (Side::Model, None);
        }
        let (sel, more) = (self.sel, self.sel_more.clone());
        self.tool(Draw::Select);
        (self.sel, self.sel_more) = (sel, more);
        self.form_mode(mode);
        self.faces_at_open(&selected);
    }

    /// opens a tool at one of its modes, both by name: the lines of corner menus and tests
    pub(crate) fn form_named(&mut self, id: &str, mode: &str) -> bool {
        let found = crate::forms_core::TOOLS.iter().find(|t| t.id == id).and_then(|t| Some((t, t.modes.iter().position(|m| m.name.eq_ignore_ascii_case(mode))?)));
        match found {
            Some((t, m)) => {
                if self.filling().is_none_or(|f| f.tool.id != id || f.mode != m) {
                    self.form_open(t, m);
                }
                true
            }
            None => {
                self.note = format!("! there is no tool {id} with the mode {mode}");
                false
            }
        }
    }

    fn form_mode(&mut self, mode: usize) {
        let Some(f) = self.panel.get_mut::<Filling>() else { return };
        (f.mode, f.now, f.fresh) = (mode, 0, true);
        let m = &f.tool.modes[mode];
        self.note = String::from(m.about);
        // (the form of a code says itself what it is; an old question or refusal of it is over)
        if self.params_of_code() {
            self.note.clear();
            self.params_forget();
        }
        if matches!(self.tool, Draw::Measure | Draw::MeasureAngle) {
            self.tool(Draw::Select);
        }
        if m.at_once {
            self.form_ok();
        }
    }

    /// the sketch is made: the panel is not needed any more
    pub(crate) fn new_sketch_shut(&mut self) {
        if self.new_sketch_way().is_some() {
            self.panel.shut();
        }
    }

    fn form_end(&mut self) {
        self.measure_drawn_off();
        if matches!(self.tool, Draw::Measure | Draw::MeasureAngle) {
            self.tool(Draw::Select);
        }
        if self.filling().is_some() {
            self.panel.shut();
        }
    }

    /// the command of the mode with what stands in its fields
    pub(crate) fn form_command(&self) -> Result<String, String> {
        let f = self.filling().ok_or("no panel is open")?;
        let m = &f.tool.modes[f.mode];
        let mut cmd = String::from(m.line);
        let mut k = 0;
        while k < m.fields.len() {
            // (the marked field with what is typed into it: what OK would take)
            let at = |k: usize| self.pui.entry.shown(k == f.now, &f.values[f.mode][k]).trim();
            let (d, v) = (&m.fields[k], at(k));
            let number = |v: &str| v.replace(',', ".").parse::<f64>().ok().filter(|x| x.is_finite()).map(|_| v.replace(',', ".")).ok_or(format!("{}: {v} is no number", d.label));
            let missing = || Err(format!("{} is missing", d.label));
            k += 1;
            match d.kind {
                Kind::Space | Kind::Spot | Kind::Own | Kind::Flat | Kind::Hinge => {
                    // all fields of the point
                    let last = k - 1 + m.fields[k - 1..].iter().take_while(|x| x.word == d.word).count();
                    let all: Vec<&str> = (k - 1..last).map(at).collect();
                    k = last;
                    if all.iter().all(|v| v.is_empty()) {
                        continue;
                    }
                    if let Some(j) = all.iter().position(|v| v.is_empty()) {
                        return Err(format!("{} is missing", m.fields[k - all.len() + j].label));
                    }
                    cmd += &format!(" {}", d.word);
                    for v in all {
                        cmd += &format!(" {}", number(v)?);
                    }
                }
                Kind::Flag => {
                    if v == "1" {
                        cmd += &format!(" {}", d.word);
                    }
                }
                Kind::Pick(list) => {
                    let words = list[v.parse::<usize>().unwrap_or(0).min(list.len() - 1)].1;
                    if !words.is_empty() {
                        cmd += &format!(" {words}");
                    }
                }
                Kind::Need(_) | Kind::Edge | Kind::Face | Kind::Line | Kind::Circle | Kind::Helper | Kind::Plane | Kind::Toward | Kind::OwnFace | Kind::Text(true) | Kind::Letters | Kind::Row(true) | Kind::Path if v.is_empty() => return missing(),
                _ if v.is_empty() => {}
                Kind::Num(_) | Kind::Need(_) => {
                    let n = number(v)?;
                    // (fields that share a word: `ends 10 20`)
                    cmd += &if k >= 2 && m.fields[k - 2].word == d.word && !at(k - 2).is_empty() { format!(" {n}") } else { format!(" {} {n}", d.word) };
                }
                Kind::Letters => cmd += &format!(" {} \"{}\"", d.word, v.replace('"', "\u{201d}")),
                Kind::Text(_) | Kind::Row(_) | Kind::Spare | Kind::Path => cmd += &format!(" {} \"{}\"", d.word, v.replace('"', "")),
                _ => cmd += format!(" {} {v}", d.word).trim_end(),
            }
        }
        crate::new_sketch::numbers_there(f.tool.id, m.name, &cmd)?;
        // (a word may be empty: the value stands alone)
        Ok(cmd.split(' ').filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" "))
    }

    fn form_ok(&mut self) {
        if self.params_of_code() {
            self.params_enter();
            return;
        }
        let Some((tool, mode)) = self.filling().map(|f| (f.tool, f.mode)) else { return };
        let m = &tool.modes[mode];
        let cmd = match self.form_command() {
            Ok(c) => c,
            Err(e) => {
                self.note = format!("! {}: {e}", m.name);
                return;
            }
        };
        self.pui.help = None;
        let ok = match m.go {
            Some(go) => go(self, &cmd),
            // (Sketch on ...)
            None if tool.id == "tool.plane" => self.new_sketch_run(&cmd),
            None => self.run(&cmd),
        };
        // refused: it stays, the note says what to change
        if ok && !tool.stays && self.filling().is_some_and(|f| f.tool.id == tool.id) {
            self.panel.shut();
        }
        if self.note.contains('\n') {
            self.answer_box(m.name);
        }
    }

    /// is a text typed into the marked field: then every letter goes there
    pub(crate) fn form_types(&self) -> bool {
        if self.params_of_code() {
            return crate::code::held(&self.code).form.edit.is_some();
        }
        self.filling().and_then(|f| f.tool.modes[f.mode].fields.get(f.now)).is_some_and(|d| matches!(d.kind, Kind::Text(_) | Kind::Letters | Kind::Raw(_) | Kind::Row(_) | Kind::Spare | Kind::Path | Kind::OwnFace))
    }

    /// what stands in the marked field, for Ctrl+C
    pub(crate) fn form_value(&self) -> Option<String> {
        let f = self.filling()?;
        f.values[f.mode].get(f.now).filter(|v| !v.is_empty()).cloned()
    }

    /// letters for the marked field. true: used
    pub(crate) fn form_text(&mut self, s: &str) -> bool {
        if !self.form_types() {
            return false;
        }
        let any = self.form_letters();
        for c in s.chars() {
            match c {
                // (what is no letter of the font is typed too: the answer names it)
                c if any && !c.is_control() && !('\u{e000}'..='\u{f8ff}').contains(&c) => self.form_put(c),
                '\t' => {
                    self.form_key('\t');
                }
                c if (' '..='~').contains(&c) => self.form_put(c),
                _ => {}
            }
        }
        true
    }

    /// is the marked field one for letters of every script
    pub(crate) fn form_letters(&self) -> bool {
        // (a text of a code may have letters of every script)
        if self.params_of_code() {
            return true;
        }
        self.filling().and_then(|f| f.tool.modes[f.mode].fields.get(f.now)).is_some_and(|d| matches!(d.kind, Kind::Letters))
    }

    fn form_put(&mut self, c: char) {
        if self.params_of_code() {
            return self.params_put(c);
        }
        let Some(f) = self.panel.get_mut::<Filling>() else { return };
        let Some(v) = f.values[f.mode].get_mut(f.now) else { return };
        if std::mem::take(&mut f.fresh) {
            v.clear();
        }
        if v.len() < 80 {
            v.push(c);
        }
    }

    /// a button of the ribbon while a text is typed into a form: its letter must not go into the text
    pub(crate) fn form_yield(&mut self, c: char) {
        if self.form_types() && (' '..='~').contains(&c) {
            self.form_end();
        }
    }

    /// a button was pressed (ribbon, `ui <id>`, a lesson): its key, which never goes into a field as a letter.
    /// A button of files leaves the form where it is (saving.rs)
    pub(crate) fn button_key(&mut self, c: char) {
        if !crate::saving::is_file_key(c) {
            self.form_yield(c);
        }
        self.key(c);
    }

    // what is typed goes into the marked field
    fn form_confirm(&mut self) -> bool {
        let Some(f) = self.filling() else { return true };
        let label = f.tool.modes[f.mode].fields.get(f.now).map_or("", |d| d.label);
        let Ok(text) = self.entry_take(label) else { return false };
        if let (Some(t), Some(f)) = (text, self.panel.get_mut::<Filling>()) {
            if let Some(v) = f.values[f.mode].get_mut(f.now) {
                *v = t;
            }
            self.shell_preview();
        }
        true
    }

    fn form_key(&mut self, c: char) -> bool {
        // (the form of the parameters of a code has rows of its own: params_form.rs)
        if let Some(used) = self.params_form_key(c) {
            return used;
        }
        if c == '\t' && !self.form_confirm() {
            return true;
        }
        let types = self.form_types();
        let back = self.shift;
        let Some(f) = self.panel.get_mut::<Filling>() else { return false };
        let n = f.tool.modes[f.mode].fields.len();
        f.number_typed(c);
        match c {
            '\n' | '\x1b' => return false,
            '\t' => {
                f.own_mark = false;
                if n > 0 {
                    (f.now, f.fresh) = (if back { (f.now + n - 1) % n } else { (f.now + 1) % n }, true);
                }
            }
            '\x08' => {
                let numbers = f.tool.modes[f.mode].fields.get(f.now).is_some_and(|d| d.kind.holds_number());
                if let Some(v) = f.values[f.mode].get_mut(f.now) {
                    if numbers {
                        self.pui.entry.key(v, c);
                    } else {
                        v.pop();
                    }
                }
                f.fresh = false;
            }
            c if types && (' '..='~').contains(&c) => self.form_put(c),
            '0'..='9' | '.' | ',' | '-' => {
                if let Some(Kind::Flag | Kind::Pick(_)) = f.tool.modes[f.mode].fields.get(f.now).map(|d| d.kind) {
                    return true;
                }
                let c = if c == ',' { '.' } else { c };
                match f.tool.modes[f.mode].fields.get(f.now) {
                    Some(d) if d.kind.holds_number() => self.pui.entry.key(&f.values[f.mode][f.now], c),
                    _ => self.form_put(c),
                }
            }
            // its own button closes it, another of the same panel changes the tool
            c if crate::forms_core::TOOLS.iter().any(|t| t.key == c) => return false,
            // keys that only change the view leave the panel alone
            'x' | 'h' | 'f' | '!' | 'g' | '~' => return false,
            _ => {
                self.form_end();
                return false;
            }
        }
        true
    }

    fn form_tabs(&self) -> Vec<&'static str> {
        self.filling().map_or(vec![], |f| f.tool.modes.iter().map(|m| m.name).collect())
    }

    /// where the first field stands under the top of the panel
    fn form_top(&self) -> f64 {
        TABS_AT + mode_tabs(0.0, 0.0, &self.form_tabs()).1 + 6.0
    }

    /// these texts into the fields of the open mode, and the last of them is the marked one
    pub(crate) fn form_fill(&mut self, v: &[String]) {
        if self.params_of_code() {
            return self.params_fill(v);
        }
        if let Some(f) = self.panel.get_mut::<Filling>() {
            for (k, v) in v.iter().enumerate().take(f.values[f.mode].len()) {
                f.values[f.mode][k] = v.clone();
                (f.now, f.fresh, f.own_mark) = (k, true, false);
            }
        }
    }

    fn form_about(&self) -> Vec<String> {
        self.filling().map_or(vec![], |f| crate::letters::lines(f.tool.modes[f.mode].about, gn!(panel.width) - 22.0))
    }

    fn form_tall(&self) -> f64 {
        if let Some(tall) = self.params_form_tall() {
            return tall;
        }
        let n = self.filling().map_or(0, |f| f.tool.modes[f.mode].fields.len());
        self.form_top() + n as f64 * gn!(panel.field_row) + (self.form_about().len() + self.chain_foot().len()) as f64 * 16.0 + 12.0 + self.params_tall() + if self.shell_on() { crate::arrow_value::STEP_ROW } else { 0.0 }
    }

    fn form_things(&self) -> Vec<Named> {
        if let Some(all) = self.params_named() {
            return all;
        }
        let Some(f) = self.filling() else { return vec![] };
        let (x, y) = panels::corner(self);
        let mut all = crate::named::tabs(x, y + TABS_AT, &self.form_tabs(), Some(f.mode));
        all.extend(f.tool.modes[f.mode].fields.iter().enumerate().map(|(k, d)| Named::new(crate::named::Kind::Field, d.label, self.form_box(k))));
        all
    }

    /// the box of field k
    pub(crate) fn form_box(&self, k: usize) -> (f64, f64, f64, f64) {
        let (x, y) = panels::corner(self);
        (x + 118.0, y + self.form_top() + k as f64 * gn!(panel.field_row), 124.0, 22.0)
    }

    fn form_press(&mut self, sx: f64, sy: f64) -> bool {
        if let Some(used) = self.params_form_press(sx, sy) {
            return used;
        }
        let (x, y) = panels::corner(self);
        if !panels::over(self, sx, sy) {
            // (the arrow of Shell lies over the faces; after a click on one the preview follows the faces)
            if self.shell_arrow_press(sx, sy) {
                return true;
            }
            let used = self.form_click(sx, sy);
            if used && self.filling().is_some_and(|f| !f.shown.is_empty()) {
                self.shell_preview();
            }
            return used;
        }
        if self.shell_on() && self.step_press("model.drag_round_mm", x, y + self.form_tall() - crate::arrow_value::STEP_ROW - 2.0, sx, sy) {
            return true;
        }
        if let Some(m) = tab_at(x, y + TABS_AT, &self.form_tabs(), sx, sy) {
            self.form_mode(m);
            return true;
        }
        let n = self.filling().map_or(0, |f| f.tool.modes[f.mode].fields.len());
        if self.params_press(sy, y + self.form_tall() - self.params_tall() - 4.0) {
            return true;
        }
        let hit = (0..n).find(|k| sy >= self.form_box(*k).1 && sy < self.form_box(*k).1 + 22.0);
        let Some(k) = hit else { return true };
        let Some(f) = self.panel.get_mut::<Filling>() else { return true };
        (f.now, f.fresh, f.own_mark) = (k, true, false);
        let v = &mut f.values[f.mode][k];
        match f.tool.modes[f.mode].fields[k].kind {
            Kind::Flag => *v = String::from(if v == "1" { "" } else { "1" }),
            Kind::Pick(list) if list.len() == 2 => *v = String::from(if v == "1" { "0" } else { "1" }),
            Kind::Pick(list) => self.popup_open("form_pick", list.iter().map(|l| l.0.to_string()).collect()),
            Kind::Row(_) | Kind::Spare | Kind::Path => {
                let path = matches!(f.tool.modes[f.mode].fields[k].kind, Kind::Path);
                let rows: Vec<String> = (0..self.project.nodes.len()).filter(|&i| !path || self.project.is_sketch(i)).map(|i| self.project.nodes[i].name.clone()).collect();
                self.popup_open("form_row", rows);
            }
            _ => {}
        }
        true
    }

    /// a line of a list of the panel was chosen. true: it was one of them
    pub(crate) fn form_picked(&mut self, kind: &str, item: &str) -> bool {
        if kind == "param_pick" {
            self.params_picked(item);
            return true;
        }
        if !matches!(kind, "form_pick" | "form_row") {
            return false;
        }
        if let Some(f) = self.panel.get_mut::<Filling>() {
            let value = match f.tool.modes[f.mode].fields[f.now].kind {
                Kind::Pick(list) => list.iter().position(|l| l.0 == item).unwrap_or(0).to_string(),
                _ => item.to_string(),
            };
            f.values[f.mode][f.now] = value;
        }
        true
    }

    // a click into the tree or the view fills the marked field, when it is one that is clicked. true: used
    fn form_click(&mut self, sx: f64, sy: f64) -> bool {
        let Some(f) = self.filling() else { return false };
        let (mode, now) = (f.mode, f.now);
        let fields = f.tool.modes[mode].fields;
        let Some(d) = fields.get(now) else { return false };
        if sy < self.ribbon_drawn_h() || self.on_tree_edge(sx, sy) {
            return false;
        }
        let tree = sx < self.tree_w();
        if tree && !matches!(d.kind, Kind::Row(_) | Kind::Plane | Kind::Spare | Kind::Path) {
            return false;
        }
        let body = if tree { None } else { self.pick_body_pub(sx, sy) };
        // (a click on a face is taken by a tool with faces that stay open, whatever field is marked)
        let (now, d) = match open_faces::next_face(fields, &f.values[mode]) {
            Some(k) if body.is_some() && !matches!(d.kind, Kind::FaceToo) => (k, &fields[k]),
            _ => (now, d),
        };
        let found: Result<Vec<String>, &str> = match d.kind {
            Kind::Path if tree => match self.tree_row(sy) {
                Some(Some(n)) if self.project.is_sketch(n) => Ok(vec![self.project.name_of(n)]),
                _ => return false,
            },
            Kind::Path => return self.chain_line_clicked(now, sx, sy),
            Kind::Hinge => return self.chain_hinge_clicked(now, sx, sy),
            // (a pin hole clicked while the link itself is still marked names the link and is its first hinge at once)
            Kind::Row(_) if !tree && fields.get(now + 1).is_some_and(|d| matches!(d.kind, Kind::Hinge)) && self.chain_hinge_under(sx, sy).is_some() => return self.chain_hinge_clicked(now + 1, sx, sy),
            Kind::Row(_) | Kind::Spare if tree => match self.tree_row(sy) {
                Some(Some(n)) if sx >= 26.0 => Ok(vec![self.project.nodes[n].name.clone()]),
                _ => return false,
            },
            Kind::Plane if tree => match self.tree_row(sy) {
                Some(Some(n)) if self.project.is_sketch(n) => Ok(vec![self.project.name_of(n)]),
                _ => return false,
            },
            Kind::Plane => self.plane_under(sx, sy).map(|p| vec![p]),
            Kind::Toward => self.toward_under(sx, sy).map(|p| vec![p]),
            Kind::Spot => self.corner_under(sx, sy).or_else(|| self.space_under(sx, sy).map(|p| p.1)).map(|p| p.iter().map(|v| short(crate::drawing::clean(*v))).collect()).ok_or("click a corner, the end of a sketch line, the origin (0 0 0) or a place on a body, or type it"),
            Kind::Row(_) | Kind::Spare => body.map(|b| vec![self.project.nodes[b.0].name.clone()]).ok_or("click a part"),
            Kind::Edge | Kind::EdgeToo => self.hover_edge.map(|e| vec![format!("{} \"{}\"", e.1, self.project.nodes[e.0].name)]).ok_or("click an edge (it lights up under the mouse)"),
            Kind::Face | Kind::FaceToo => body.and_then(|(n, t)| Some(vec![format!("{} \"{}\"", self.part_of(n)?.face_of.get(t)?, self.project.nodes[n].name)])).ok_or("click a face"),
            Kind::OwnFace => match body.filter(|b| self.project.has_part() && self.project.owner(b.0) == self.project.owner(self.project.part)) {
                Some((n, t)) if self.part_doc().untouched() => self.part_of(n).and_then(|p| p.face_of.get(t)).map(|f| vec![format!("face {f}")]).ok_or("click a face"),
                Some(_) => Err("other parts have changed this body, so the numbers of its faces are not those of its steps: type the face as 1 top, 1 side 0, 2 circle 0"),
                None => Err("click a face of the active part"),
            },
            Kind::Space | Kind::Own => self.space_under(sx, sy).map(|(n, p)| {
                let p = if matches!(d.kind, Kind::Own) {
                    let (t, s) = self.project.pose_of(n);
                    project::apply(&project::back(&t), [0, 1, 2].map(|k| p[k] - s[k]))
                } else {
                    p
                };
                p.iter().map(|v| short((v * num!(output.rounding.window_form_click)).round() / num!(output.rounding.window_form_click))).collect()
            }).ok_or("click a point of a body"),
            Kind::Flat => self.snap(sx, sy).map(|p| p.iter().map(|v| short(*v + 0.0)).collect()).ok_or("the sketch plane is seen from its edge: turn the view first"),
            Kind::Line => match self.pick_sketch(sx, sy) {
                Sel::Line(i) => Ok(vec![i.to_string()]),
                _ => Err("click a line of the open sketch"),
            },
            Kind::Circle => match self.pick_sketch(sx, sy) {
                Sel::Circle(i) => Ok(vec![i.to_string()]),
                _ => Err("click a circle of the open sketch"),
            },
            Kind::Helper => self.helper_under(sx, sy).map(|n| vec![n.to_string()]).ok_or("click a helper line of the open sketch"),
            _ => return false,
        };
        match found {
            Ok(mut v) if matches!(d.kind, Kind::FaceToo) => self.face_opened(now, v.remove(0)),
            Ok(v) => {
                // a point fills all fields of its word, from the first one on
                let from = fields.iter().position(|x| x.word == d.word && std::mem::discriminant(&x.kind) == std::mem::discriminant(&d.kind)).filter(|_| v.len() > 1).unwrap_or(now);
                self.note = format!("{}: {}", d.label, v.join(" "));
                if let Some(f) = self.panel.get_mut::<Filling>() {
                    for (k, t) in v.iter().enumerate() {
                        if let Some(x) = f.values[mode].get_mut(from + k) {
                            *x = t.clone();
                        }
                    }
                    (f.now, f.fresh) = ((from + v.len()).min(fields.len() - 1), true);
                }
                self.new_sketch_clicked(from);
            }
            Err(e) => self.note = format!("! {}: {e}", d.label),
        }
        true
    }

    /// the point of a body under the mouse: a corner of it when one is near
    fn space_under(&self, sx: f64, sy: f64) -> Option<(usize, [f64; 3])> {
        let (_, node, tri) = self.pick_front(sx, sy)?;
        let p = self.part_of(node)?;
        let (w, h) = self.size;
        let reach = self.set.n("sketch.snap_pixels");
        let near = |q: &[f64; 3]| {
            let s = self.view.at(q, w, h);
            (s[0] - sx).hypot(s[1] - sy)
        };
        let ends = p.edges.iter().flat_map(|e| [e.first(), e.last()]).flatten().map(|k| p.points[*k as usize]);
        if let Some(q) = ends.filter(|q| near(q) <= reach).min_by(|a, b| near(a).total_cmp(&near(b))) {
            return Some((node, q));
        }
        // where the line of sight meets the triangle
        let [a, b, c] = p.triangles[tri].map(|k| p.points[k as usize]);
        let (sa, sb, sc) = (self.view.at(&a, w, h), self.view.at(&b, w, h), self.view.at(&c, w, h));
        let area = (sb[0] - sa[0]) * (sc[1] - sa[1]) - (sb[1] - sa[1]) * (sc[0] - sa[0]);
        if area.abs() < num!(area.zero.sheet_app) {
            return None;
        }
        let u = ((sb[0] - sx) * (sc[1] - sy) - (sb[1] - sy) * (sc[0] - sx)) / area;
        let v = ((sc[0] - sx) * (sa[1] - sy) - (sc[1] - sy) * (sa[0] - sx)) / area;
        Some((node, [0, 1, 2].map(|k| a[k] * u + b[k] * v + c[k] * (1.0 - u - v))))
    }

    fn form_paint(&self, c: &mut Canvas) {
        if let Some((title, tall)) = self.params_form_head() {
            let (x, y) = panels::corner(self);
            self.panel_box(c, x, y, tall);
            self.head_paint(c, x, y, gn!(panel.width) - 2.0, &title);
            return self.params_form_paint(c);
        }
        let Some(f) = self.filling() else { return };
        let (x, y) = panels::corner(self);
        let tall = self.form_tall();
        self.panel_box(c, x, y, tall);
        self.head_paint(c, x, y, gn!(panel.width) - 2.0, f.tool.title);
        self.tabs_paint(c, x, y + TABS_AT, &self.form_tabs(), f.mode);
        let m = &f.tool.modes[f.mode];
        for (k, d) in m.fields.iter().enumerate() {
            let b = self.form_box(k);
            c.letters(x as isize + 10, b.1 as isize + 3, crate::letters::fit(d.label, 106.0), self.col("text"));
            let v = &f.values[f.mode][k];
            let marked = k == f.now;
            let stands = self.form_stands_for(m.line, d.word, f.values[f.mode].first().map_or("", |r| r.trim()));
            let (text, color) = match d.kind {
                Kind::Flag => {
                    self.tick(c, b.0 + 2.0, b.1 + 4.0, v == "1", true);
                    c.letters(b.0 as isize + 23, b.1 as isize + 3, if v == "1" { "yes" } else { "no" }, self.col("text"));
                    if marked {
                        self.frame_mark(c, (b.0 - 1.0, b.1 + 1.0, 50.0, 20.0));
                    }
                    continue;
                }
                Kind::Pick(list) => {
                    self.chooser(c, b, list[v.parse::<usize>().unwrap_or(0).min(list.len() - 1)].0, marked);
                    continue;
                }
                Kind::Edge | Kind::Face | Kind::Line | Kind::Circle | Kind::Helper | Kind::Plane | Kind::Toward | Kind::OwnFace | Kind::Row(true) | Kind::Path if v.is_empty() => (String::from("click it"), "text_dim"),
                Kind::Spare if v.is_empty() => (String::from("none"), "text_dim"),
                Kind::Row(false) if v.is_empty() => (stands.unwrap_or(String::from("selected")), "text_dim"),
                Kind::Text(false) if v.is_empty() && stands.is_some() => (stands.unwrap_or_default(), "text_dim"),
                _ if v.is_empty() && !marked => (String::from("-"), "text_dim"),
                _ => (self.pui.entry.shown(marked, v).to_string(), "text"),
            };
            self.field(c, b, &text, marked, self.col(color));
        }
        let below = self.form_top() + m.fields.len() as f64 * gn!(panel.field_row) + 4.0;
        for (k, l) in self.form_about().iter().enumerate() {
            c.letters(x as isize + 10, (y + below) as isize + 16 * k as isize, l, self.col("text_dim"));
        }
        let below = below + self.form_about().len() as f64 * 16.0;
        for (k, l) in self.chain_foot().iter().enumerate() {
            c.letters(x as isize + 10, (y + below) as isize + 16 * k as isize, l, self.col("text"));
        }
        self.chain_paint(c);
        self.params_paint(c, x, y + tall - self.params_tall() - 4.0);
        if self.shell_on() {
            self.step_paint(c, "model.drag_round_mm", x, y + tall - crate::arrow_value::STEP_ROW - 2.0);
            if let Some(a) = self.shell_arrow() {
                a.paint(self, c, &f.arrow);
            }
        }
        // the point that was clicked or typed, as a cross in space
        for (k, d) in m.fields.iter().enumerate().filter(|(_, d)| matches!(d.kind, Kind::Space | Kind::Spot | Kind::Own)) {
            if k > 0 && m.fields[k - 1].word == d.word {
                continue;
            }
            let v: Vec<f64> = f.values[f.mode][k..].iter().take(3).filter_map(|v| v.parse().ok()).collect();
            if let [px, py, pz] = v[..] {
                let p = if matches!(d.kind, Kind::Own) && self.project.has_part() {
                    let (t, s) = self.project.pose_of(self.project.part);
                    let q = project::apply(&t, [px, py, pz]);
                    [0, 1, 2].map(|k| q[k] + s[k])
                } else {
                    [px, py, pz]
                };
                let q = self.view.at(&p, self.size.0, self.size.1);
                for (dx, dy) in [(8.0, 0.0), (0.0, 8.0)] {
                    c.line([q[0] - dx, q[1] - dy, 0.0], [q[0] + dx, q[1] + dy, 0.0], self.col("measure"), Some(1e6), true);
                }
            }
        }
    }
}

#[cfg(test)]
impl App {
    pub(crate) fn form_set(&mut self, k: usize, v: &str) {
        if let Some(f) = self.panel.get_mut::<Filling>() {
            f.values[f.mode][k] = v.to_string();
        }
    }
}
