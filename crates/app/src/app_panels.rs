// the extrude panel (extrude, revolve, cone cut) and the sheet panel, and the panel of
// standard parts: their buttons, their fields and how they are drawn, with the shared header
// and the shared mark of the field that takes typed numbers (panel_head.rs).
//
// Fields that make no sense in the present state stand dimmed in a block "not used now" under
// the live ones: in the extrude panel Add / Cut for the first body of a part, New body and
// Twist on a face; in the sheet panel the Length of a flat sheet.
use super::{App, Pull};
use crate::doc::{short, Op};
use crate::model::How;
use crate::named::{Kind as Name, Named};
use crate::panels::{self, Panel};
use crate::view::Canvas;

// the buttons of the four tools that share this panel
fn how_of(c: char) -> Option<How> {
    match c {
        'e' => Some(How::Pull),
        'd' if crate::model::CONES => Some(How::Turn),
        'u' if crate::model::CONES => Some(How::Chamfer),
        'j' => Some(How::Sheet),
        _ => None,
    }
}

/// what the slot of the tool panel (panels.rs) needs to know
pub(crate) static PANEL: Panel = Panel {
    name: "pull",
    opens: |_, c| how_of(c).is_some(),
    open: |app, c| {
        if let Some(how) = how_of(c) {
            app.pull_open(how);
        }
    },
    owner: |app| if app.pull().is_some_and(|p| p.how == How::Sheet) { "sheet" } else { "" },
    title: |app| {
        let p = app.pull()?;
        Some(match p.how {
            How::Pull if app.pull_free => (String::from("Extrude (new parts)"), "make"),
            How::Pull => (String::from("Extrude"), "extrude"),
            How::Turn if p.screw[1] != 0.0 => (String::from("Helix"), "helix"),
            How::Turn => (String::from("Revolve"), "revolve"),
            How::Chamfer => (String::from("Cone cut"), "conecut"),
            How::Sheet if app.doc().has_profile() => (String::from("Sheet"), "sheet.profile"),
            How::Sheet => (String::from("Sheet"), "sheet.plate"),
        })
    },
    tall: |app| Some(app.pull_tall() + app.lean_tall() + app.take_tall()),
    // a run that is still open is closed first (Enter, OK, the middle click)
    accept: |app| {
        if app.pui.run.is_some() {
            app.run_close();
        } else {
            app.pull_enter();
        }
    },
    confirm: App::pull_confirm,
    revert: |app| app.typed_take_back(),
    cancel: App::pull_cancel,
    leave: App::pull_cancel,
    key: App::pull_key,
    press: |app, sx, sy| {
        // (the list under the numbers first: pull_press takes every other click on the panel)
        // (while a run of lines is picked the lines come before the arrow that lies over them)
        let run = app.pui.run.is_some() && !panels::over(app, sx, sy);
        let (x, y) = panels::corner(app);
        if app.pull_arrow().is_some() && app.step_press("model.drag_round_mm", x, y + app.pull_tall() - crate::arrow_value::STEP_ROW - 2.0, sx, sy) {
            return true;
        }
        let used = app.lean_block_press(sx, sy) || app.take_press(sx, sy) || app.pull_shift_press(sx, sy) || run && app.region_press(sx, sy) || app.pull_field_press(sx, sy) || app.pull_press(sx, sy) || app.tie_press(sx, sy);
        if used {
            app.pull_raw = None;
        }
        used
    },
    drag: |app, dx, dy| {
        let on = app.pull().is_some_and(|p| p.drag);
        if on {
            app.pull_drag(dx, dy);
        }
        on
    },
    drop: |app, _| {
        let held = app.pull_mut().is_some_and(|p| std::mem::take(&mut p.drag));
        // a click on the arrow, without a drag, is meant for the region that lies under it
        if let Some(at) = app.pui.arrow_at.take().filter(|_| held) {
            app.arrow_clicked(at);
        }
        false
    },
    wheel: |app, notches| app.take_wheel(notches),
    paint: |app, c| {
        app.pulling(c);
        app.lean_block_paint(c);
        app.take_paint(c);
    },
    named: App::pull_named,
    reveal: |app, k| app.pui.take_top = k,
    ..Panel::NONE
};

type Box5 = (f64, f64, f64, f64, &'static str);

impl App {
    pub(crate) fn pull(&self) -> Option<Pull> {
        self.panel.get().copied()
    }

    pub(crate) fn pull_mut(&mut self) -> Option<&mut Pull> {
        self.panel.get_mut()
    }

    /// the part the open pull changes: the one the sketch lies on, else (Revolve with a free sketch) the active one
    pub(crate) fn pull_onto(&self) -> Option<usize> {
        match self.project.sketch_open() {
            true => self.project.tied(self.project.open).or(self.project.turn_target()),
            false => self.project.has_part().then_some(self.project.part),
        }
    }

    // New, Add or Cut of Revolve
    pub(super) fn turn_as(&mut self, op: Op) -> bool {
        let Some(p) = self.pull() else { return false };
        if op == Op::New && !self.pull_first() {
            self.note = String::from("! this sketch lies on a part: its outline is added to that part or cut out of it (a sketch on a plane of its own makes a part)");
            return false;
        }
        if op != Op::New && self.pull_onto().is_none() {
            self.note = String::from("! there is no part to change: double click one in the tree first, it is the active one then");
            return false;
        }
        self.pull_try(Pull { op, screw: if op == Op::New { p.screw } else { [0.0; 2] }, ..p })
    }

    /// how far the last point of the part lies behind the sketch of the step that is changed
    pub(super) fn step_depth(&self) -> f64 {
        let f = self.sketch_frame();
        let rows = Some(self.pull_places()).filter(|r| !r.is_empty()).unwrap_or_else(|| vec![self.project.part]);
        let depth = rows.iter().filter_map(|&t| self.part_of(t)).flat_map(|p| &p.points).map(|q| -(0..3).map(|k| (q[k] - f.o[k]) * f.n[k]).sum::<f64>()).fold(0.0, f64::max);
        // (the points of a mesh are the true ones but for the last digits)
        (depth * 1e6).round() / 1e6
    }

    // the switch Through of a step that is changed: right through the part, whatever it becomes
    pub(super) fn pull_through(&mut self) -> bool {
        let Some(p) = self.pull() else { return false };
        if let Some((h, stand)) = self.pui.proposal.through.take() {
            return self.pull_try(Pull { h, stand, ..p });
        }
        // (off its face the height says which way it goes, and that stays)
        let h = if p.stand.plain() && !self.pui.proposal.anywhere { -self.step_depth() } else { p.h };
        if h == 0.0 {
            self.note = String::from("! there is no material behind this sketch");
            return false;
        }
        self.pui.proposal.through = Some((p.h, p.stand));
        if self.pull_try(Pull { h, op: Op::Cut, ..p }) {
            return true;
        }
        let said = std::mem::take(&mut self.note);
        self.pui.proposal.through = None;
        self.pull_try(p);
        self.note = said;
        false
    }

    // Esc and Cancel: the preview goes, and a number that was typed with it
    /// what is typed goes into its field. false: it cannot be read (it stays), or the body cannot be built so
    pub(crate) fn pull_confirm(&mut self) -> bool {
        if self.typed.is_empty() {
            return true;
        }
        if !self.typed_reads() {
            return false;
        }
        let field = self.pull_fields_all().get(self.pull_field_now()).map_or("height", |f| f.0);
        let v = crate::typed_entry::number(&std::mem::take(&mut self.typed));
        v.is_none_or(|v| self.pull_put(field, v))
    }

    fn pull_cancel(&mut self) {
        self.typed.clear();
        self.pull_end(false);
    }

    /// a key while the panel is open. true: used
    fn pull_key(&mut self, c: char) -> bool {
        match c {
            '0'..='9' | '.' | ',' => self.typed.push(c),
            '-' if self.typed.is_empty() => self.typed.push(c),
            // a run of lines that is being picked: its last piece goes, Esc drops all of it
            '\x08' if self.typed.is_empty() && self.pui.run.is_some() => self.run_back(),
            '\x1b' if self.pui.run.is_some() => {
                self.run_drop();
                self.note = String::from("the run is dropped; click a line to begin another one");
            }
            '\x08' => {
                self.typed.pop();
            }
            '\t' => self.pull_tab(self.shift),
            // they only change the view; Enter and Esc are those of every panel
            'f' | 'h' | 'x' | '\n' | '\x1b' => return false,
            // the button of another of the four tools: this one is cancelled
            _ if how_of(c).is_some_and(|how| self.pull().is_some_and(|p| p.how != how)) => {
                panels::leave(self);
                return false;
            }
            // the pictures of the unfolding; any other key does nothing while the panel is open
            _ => {
                crate::addons::sheet::unfold_play::key(self, c);
            }
        }
        true
    }

    /// the fields of the open panel that take typed numbers, top to bottom: name and top
    pub(crate) fn pull_fields(&self) -> Vec<(&'static str, f64)> {
        let Some(p) = self.pull() else { return vec![] };
        let first = self.pull_first();
        match p.how {
            How::Pull => {
                // (the shift stands on top, with the ways under it: pull_ways.rs. Tab comes to it last)
                let mut names = vec!["height"];
                names.extend((p.way() == 2).then_some("back"));
                names.extend(crate::model::CONES.then_some("angle"));
                names.extend(first.then_some("twist"));
                let mut v: Vec<(&'static str, f64)> = names.into_iter().enumerate().map(|(k, n)| (n, 84.0 + 28.0 * k as f64)).collect();
                v.push(("shift", 30.0));
                v
            }
            How::Chamfer => vec![("angle", 30.0)],
            How::Turn => vec![("pitch", 30.0), ("turns", 58.0)],
            How::Sheet if self.doc().has_profile() => vec![("thickness", 58.0), ("length", 86.0)],
            How::Sheet => vec![("thickness", 58.0)],
        }
    }

    /// the field that takes typed numbers now: the one chosen with Tab, else the first one of
    /// the tool (the length of a profile, else the first field)
    pub(crate) fn pull_field_now(&self) -> usize {
        let fields = self.pull_fields_all();
        let first = fields.iter().position(|f| f.0 == "length").unwrap_or(0);
        self.pui.pull_field.unwrap_or(first).min(fields.len().saturating_sub(1))
    }

    // the typed number goes into a field; false: the body cannot be built so
    pub(crate) fn pull_put(&mut self, field: &str, v: f64) -> bool {
        let Some(p) = self.pull() else { return false };
        match field {
            "height" => {
                // the sign is the way, whatever was dragged before: plus along the normal, minus against it. (The button Against is the sign itself)
                self.pull_set(if p.pick == 1 { 0.0 - v.abs() } else { v }, p.op)
            }
            "angle" if p.how == How::Pull => self.pull_try(Pull { angle: v, screw: [0.0; 2], ..p }),
            "angle" => self.pull_try(Pull { angle: v, ..p }),
            "shift" | "back" => self.pull_stand_put(field, v),
            // (app_lean.rs: the chosen side)
            "lean" => self.lean_put(Some((v, false))),
            "reach" => self.lean_put(Some((v, true))),
            "twist" => self.pull_try(Pull { screw: [v, 0.0], angle: 0.0, ..p }),
            // a helix: the number that is not typed yet gets a start (turns 0: a plain full turn again)
            "pitch" => self.pull_try(Pull { screw: if v == 0.0 { [0.0; 2] } else { [v, if p.screw[1] == 0.0 { 1.0 } else { p.screw[1] }] }, op: if v == 0.0 { p.op } else { Op::New }, ..p }),
            "turns" => self.pull_try(Pull { screw: if v <= 0.0 { [0.0; 2] } else { [if p.screw[0] == 0.0 { self.helix_pitch() } else { p.screw[0] }, v] }, op: if v <= 0.0 { p.op } else { Op::New }, ..p }),
            "thickness" => self.pull_try(Pull { sheet: Some(self.sheet_of(v, p.sheet.is_some_and(|s| s.flip))), ..p }),
            _ => self.pull_set(v, p.op),
        }
    }

    /// Enter in the panel: the typed number goes into its field, then the panel is accepted
    pub(crate) fn pull_enter(&mut self) {
        if self.pull_confirm() {
            self.pull_end(true);
        }
    }

    /// Tab / Shift+Tab: the typed number goes into its field and the next (previous) field
    /// takes the typing
    pub(crate) fn pull_tab(&mut self, back: bool) {
        let fields = self.pull_fields_all();
        if fields.is_empty() {
            return;
        }
        let now = self.pull_field_now();
        if !self.pull_confirm() {
            return;
        }
        let n = fields.len();
        self.pui.pull_field = Some(if back { (now + n - 1) % n } else { (now + 1) % n });
    }

    /// the buttons of the open panel: x, y, width, height, what. The header holds OK, Cancel
    /// and Help; the dimmed ones stand in the block under the live ones
    pub(crate) fn pull_boxes_now(&self) -> Vec<Box5> {
        let (x, y) = (self.size.0 as f64 - (gn!(panel.width) + 10.0), self.bar_h() + 10.0);
        let row = |top: f64, less: &'static str, more: &'static str| Self::step_boxes(x, y + top, less, more);
        let mut v = Self::head_boxes(x, y, gn!(panel.width) - 2.0);
        let Some(p) = self.pull() else { return v };
        match p.how {
            How::Sheet => {
                let profile = self.doc().has_profile();
                // material and thickness are chosen from lists
                v.push((x + 10.0, y + 30.0, 230.0, 22.0, "material"));
                v.push((x + 96.0, y + 58.0, 144.0, 22.0, "thickness"));
                if profile {
                    v.extend(row(86.0, "minus", "plus"));
                }
                v.push((x + 10.0, y + if profile { 114.0 } else { 86.0 }, 230.0, 22.0, "side"));
            }
            How::Turn => {
                v.extend(row(30.0, "pminus", "pplus"));
                v.extend(row(58.0, "nminus", "nplus"));
                for (k, what) in ["new", "add", "cut"].into_iter().enumerate() {
                    v.push((x + 10.0 + k as f64 * 78.0, y + 88.0, 74.0, 22.0, what));
                }
            }
            How::Chamfer => v.extend(row(30.0, "aminus", "aplus")),
            How::Pull => {
                let fields = self.pull_fields();
                for (name, top) in &fields {
                    let (less, more) = match *name {
                        "height" => ("minus", "plus"),
                        "shift" => ("sminus", "splus"),
                        "back" => ("bminus", "bplus"),
                        "angle" => ("aminus", "aplus"),
                        _ => ("wminus", "wplus"),
                    };
                    v.extend(row(*top, less, more));
                }
                v.extend(crate::pull_ways::way_boxes(x + 10.0, y + 58.0, 230.0));
                v.extend(fields.iter().filter_map(|(name, top)| crate::pull_ways::LAST.iter().find(|l| l.0 == *name).map(|l| (x + 81.0, y + top, 20.0, 22.0, l.1))));
                // the two actions, under them the two switches
                let ops = 56.0 + 28.0 * fields.len() as f64;
                v.extend([(x + 10.0, y + ops, 112.0, 24.0, "add"), (x + 128.0, y + ops, 112.0, 24.0, "cut"), (x + 10.0, y + ops + 28.0, 112.0, 20.0, "new"), (x + 128.0, y + ops + 28.0, 112.0, 20.0, "through")]);
            }
        }
        v
    }

    /// the panel of the open pull (extrude, revolve, cone cut) or sheet
    pub(crate) fn pull_panel_paint(&self, c: &mut Canvas, p: Pull) {
        let col = |n: &str| self.set.color(&format!("colors.{n}"));
        let (words, dim, gone) = (col("text"), col("text_dim"), col("text_hidden"));
        let (x, y) = (self.size.0 as f64 - (gn!(panel.width) + 10.0), self.bar_h() + 10.0);
        let pw = gn!(panel.width);
        // (the blocks under it, app_lean.rs and app_regions.rs, stand on the same ground)
        self.panel_box(c, x, y, (PANEL.tall)(self).unwrap_or(self.pull_tall()));
        let fields = self.pull_fields();
        let now = self.pull_fields_all().get(self.pull_field_now()).map(|f| f.0);
        // the value of a field: what is typed into it, else its number
        let value = |name: &str, v: f64| if now == Some(name) && !self.typed.is_empty() { self.typed.clone() } else { short(v) };
        let first = self.pull_first();
        if p.how == How::Sheet {
            return self.sheet_panel_paint(c, p, &value);
        }
        let title = match p.how {
            How::Pull => "Extrude",
            How::Turn => "Revolve",
            How::Chamfer => "Cone cut",
            How::Sheet => "Sheet",
        };
        self.head_paint(c, x, y, pw - 2.0, &format!("{title}: {}", self.doc().name));
        // a number field: the label, the mark when it takes the typing, the value
        let field = |c: &mut Canvas, name: &str, label: &str, top: f64, v: f64| {
            // (the unit after the name is dim)
            let (what, unit) = label.split_once(' ').unwrap_or((label, ""));
            let line = (y + top) as isize + 3;
            c.letters(x as isize + 10, line, what, words);
            c.letters((x + 10.0 + crate::letters::wide(what) + 4.0) as isize, line, unit, dim);
            self.field(c, Self::step_field(x, y + top, 104.0), &value(name, v), now == Some(name), words);
        };
        match p.how {
            How::Pull => {
                for (name, top) in &fields {
                    match *name {
                        "height" => field(c, "height", match p.way() { 3 => "Whole mm", 4 => "Each mm", _ => "Height mm" }, *top, p.h),
                        "shift" => field(c, "shift", "Shift mm", *top, p.stand.shift),
                        "back" => field(c, "back", "Back mm", *top, p.stand.back),
                        "angle" => field(c, "angle", "Angle deg", *top, p.angle),
                        _ => field(c, "twist", "Twist deg", *top, p.screw[0]),
                    }
                }
                // what is changed
                let ops = 56.0 + 28.0 * fields.len() as f64;
                c.letters(x as isize + 10, (y + ops + 52.0) as isize, &crate::letters::fit_dots(&self.pull_target_words(p), 232.0), dim);
                c.letters(x as isize + 10, (y + ops + 69.0) as isize, &crate::letters::fit_dots(&self.pull_way_words(p, p.h), 232.0), dim);
            }
            How::Chamfer => {
                field(c, "angle", "Angle deg", 30.0, p.angle);
                c.letters(x as isize + 10, y as isize + 64, "between the cone and", dim);
                c.letters(x as isize + 10, y as isize + 82, "the face; all outside", dim);
                c.letters(x as isize + 10, y as isize + 100, "the cone is cut away", dim);
            }
            _ => {
                field(c, "pitch", "Pitch mm", 30.0, p.screw[0]);
                field(c, "turns", "Turns", 58.0, p.screw[1]);
                let onto = self.pull_onto().map(|t| self.project.nodes[t].name.clone());
                let into: String = match (p.op, onto) {
                    (Op::New, _) => String::from("a part of its own"),
                    (Op::Add, t) => format!("added to {}", t.unwrap_or_default()),
                    (_, t) => format!("cut out of {}", t.unwrap_or_default()),
                };
                c.letters(x as isize + 10, y as isize + 116, &crate::letters::fit_dots(&into, 232.0), words);
                c.letters(x as isize + 10, y as isize + 136, "around the vertical line", dim);
                c.letters(x as isize + 10, y as isize + 152, "of the sketch origin;", dim);
                c.letters(x as isize + 10, y as isize + 168, "turns 0: one full turn", dim);
            }
        }
        if self.pull_arrow().is_some() {
            self.step_paint(c, "model.drag_round_mm", x, y + self.pull_tall() - crate::arrow_value::STEP_ROW - 2.0);
        }
        for (bx, by, bw, bh, what) in self.pull_boxes_now() {
            let (label, on, off) = match what {
                "minus" | "sminus" | "bminus" | "aminus" | "wminus" | "pminus" | "nminus" => {
                    self.stepper(c, (bx, by, bw, bh), false);
                    continue;
                }
                "plus" | "splus" | "bplus" | "aplus" | "wplus" | "pplus" | "nplus" => {
                    self.stepper(c, (bx, by, bw, bh), true);
                    continue;
                }
                "hlast" | "blast" | "slast" => {
                    self.recall(c, (bx, by, bw, bh), self.pull_last(what));
                    continue;
                }
                _ => match self.pull_box_words(p, what) {
                    Some(w) => w,
                    None => continue,
                },
            };
            // a switch: a box with a mark in it, and its name
            if p.how == How::Pull && matches!(what, "new" | "through") {
                self.tick(c, bx, by + 3.0, on, !off);
                c.letters(bx as isize + 21, by as isize + 2, label, if off { gone } else { words });
                continue;
            }
            self.plate(c, (bx, by, bw, bh), label, on, !off);
            // the action that is on has the colour of the arrow under it
            if p.how == How::Pull && on && matches!(what, "add" | "cut") {
                let r = gn!(look.plate_radius);
                c.rect(bx + r, by + bh - 3.0, bw - 2.0 * r, 2.0, col(if what == "cut" { "handle_cut" } else { "handle_add" }));
            }
        }
    }

    /// a button of the panel Extrude or Revolve: its words, is it on, is it dimmed
    fn pull_box_words(&self, p: Pull, what: &str) -> Option<(&'static str, bool, bool)> {
        // (with no sketch open the first body of a part has nothing to be added to; a sketch on a face makes no new part)
        let (open, tied) = (self.project.sketch_open(), self.project.tied(self.project.open).is_some());
        let can = !self.project.pull_wants().is_empty() && open;
        let first = self.pull_first();
        Some(match what {
            "along" | "against" | "two" | "whole" | "each" => {
                let k = crate::pull_ways::WAYS.iter().position(|w| w.1 == what).unwrap_or(0);
                (crate::pull_ways::WAYS[k].0, p.way() == k, false)
            }
            "new" if p.how == How::Turn => ("New", p.op == Op::New, !first),
            "add" | "cut" if p.how == How::Turn => (if what == "add" { "Add" } else { "Cut" }, p.op.word() == what, self.pull_onto().is_none() || p.screw[1] != 0.0),
            "through" => ("Through", self.pui.proposal.through.is_some(), !can && !tied),
            "new" => ("New part", p.op == Op::New, !can || tied),
            // (lit: the pull joins a part. A part of its own has the box New part ticked and Add dark; with nothing to join, Add as ever)
            "add" => ("Add", p.op == Op::Add || (p.op == Op::New && !can), false),
            "cut" => ("Take away", p.op == Op::Cut, first && !can),
            _ => return None,
        })
    }

    fn pull_named(&self) -> Vec<Named> {
        let Some(p) = self.pull() else { return vec![] };
        let (x, y) = panels::corner(self);
        let mut all = vec![];
        for (name, top) in self.pull_fields_all() {
            let label = match name {
                "height" => "Height",
                "shift" => "Shift",
                "back" => "Back",
                "angle" => "Angle",
                "twist" => "Twist",
                "pitch" => "Pitch",
                "turns" => "Turns",
                "lean" => "Lean",
                "reach" => "Reach",
                "length" => "Length",
                _ => "Thickness",
            };
            if p.how != How::Sheet || name == "length" {
                let top = if name == "length" { 86.0 } else { top };
                all.push(Named::new(Name::Field, label, Self::step_field(x, y + top, 104.0)));
            }
        }
        for (bx, by, bw, bh, what) in self.pull_boxes_now() {
            let b = (bx, by, bw, bh);
            match what {
                "material" => all.push(Named::new(Name::Field, "Material", b)),
                "thickness" => all.push(Named::new(Name::Field, "Thickness", b)),
                "side" => all.push(Named::new(Name::Button, "Side", b)),
                _ => {
                    if let Some((label, on, off)) = self.pull_box_words(p, what) {
                        let mut n = Named::new(Name::Button, label, b);
                        // the ways and Add / Take away are choices; Through and New part are switches (a second press: off)
                        n.on = on && match what {
                            "through" => false,
                            "new" => p.how == How::Turn,
                            "add" | "cut" => p.how == How::Turn || self.pui.proposal.through.is_none(),
                            _ => true,
                        };
                        n.off = off.then_some("it is dimmed now");
                        all.push(n);
                    }
                }
            }
        }
        for (bx, by, bw, bh, what) in self.lean_boxes() {
            let b = (bx, by, bw, bh);
            match what {
                "lpick" => all.push(Named::new(Name::Button, "Lean of single sides", b)),
                "lnone" => all.push(Named::new(Name::Button, "by the angle", b)),
                _ => {}
            }
        }
        all.extend(self.take_named());
        all
    }

    // the sheet panel: material and thickness from the library, length of a profile, side
    fn sheet_panel_paint(&self, c: &mut Canvas, p: Pull, value: &dyn Fn(&str, f64) -> String) {
        let col = |n: &str| self.set.color(&format!("colors.{n}"));
        let (words, dim, gone) = (col("text"), col("text_dim"), col("text_hidden"));
        let (x, y) = (self.size.0 as f64 - (gn!(panel.width) + 10.0), self.bar_h() + 10.0);
        let profile = self.doc().has_profile();
        let Some(s) = p.sheet else { return };
        self.head_paint(c, x, y, gn!(panel.width) - 2.0, "Sheet");
        let now = self.pull_fields().get(self.pull_field_now()).map(|f| f.0);
        c.letters(x as isize + 10, y as isize + 61, "Thick. mm", dim);
        let side = match (profile, s.flip) {
            (true, false) => "Side: left of the lines",
            (true, true) => "Side: right of the lines",
            (false, false) => "Side: above the plane",
            (false, true) => "Side: below the plane",
        };
        let flat = self.project.preview_doc().part.as_ref().and_then(|b| b.flat.as_ref()).map_or(String::new(), |f| format!("flat {} x {}", short(f.width), short(f.length)));
        let below = if profile { 142.0 } else { 114.0 };
        c.letters(x as isize + 10, (y + below) as isize, &format!("bend r {}  K {}", short(s.r), short(s.k)), dim);
        c.letters(x as isize + 10, (y + below + 16.0) as isize, &flat, dim);
        if profile {
            c.letters(x as isize + 10, y as isize + 89, "Length mm", dim);
            self.field(c, Self::step_field(x, y + 86.0, 104.0), &value("length", p.h), now == Some("length"), words);
        } else {
            // the length of a flat sheet makes no sense: dimmed under the live rows
            self.groove(c, x + 10.0, y + 148.0, 230.0);
            c.letters(x as isize + 10, y as isize + 152, "not used now:", gone);
            c.letters(x as isize + 10, y as isize + 168, "Length mm (profiles only)", gone);
        }
        let thickness = format!("{} mm", value("thickness", s.t));
        for (bx, by, bw, bh, what) in self.pull_boxes_now() {
            let b = (bx, by, bw, bh);
            match what {
                "material" => self.chooser(c, b, &self.sheet_material, false),
                "thickness" => self.chooser(c, b, &thickness, now == Some("thickness")),
                "minus" => self.stepper(c, b, false),
                "plus" => self.stepper(c, b, true),
                "side" => self.plate(c, b, side, false, true),
                _ => {}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::app::App;
    use crate::settings::Settings;

    fn app() -> App {
        let mut a = App::new(Settings::defaults());
        a.script("size 1600 900").unwrap();
        a
    }

    fn middle(a: &App, what: &str) -> (f64, f64) {
        let b = a.pull_boxes().into_iter().find(|b| b.4 == what).expect("the box");
        (b.0 + b.2 / 2.0, b.1 + b.3 / 2.0)
    }

    #[test]
    fn the_header_buttons_do_what_enter_esc_and_f1_do() {
        let mut a = app();
        a.script("rect from 0 0 to 40 20; key e").unwrap();
        // typed digits go into the height (the highlighted field); OK of the header accepts
        a.script("key 1; key 2").unwrap();
        let (x, y) = middle(&a, "ok");
        a.script(&format!("click {x} {y}")).unwrap();
        assert!(a.pull().is_none(), "{}", a.note);
        // Help: the box with the forms of extrude; F1 closes it again
        a.script("sketch add on 1; rect from 5 5 to 10 10; key e").unwrap();
        assert!(a.pull().is_some(), "{}", a.note);
        let (x, y) = middle(&a, "help");
        a.script(&format!("click {x} {y}")).unwrap();
        assert!(a.pui.help.as_ref().is_some_and(|h| h.lines.iter().any(|l| l.contains("Names of extrude"))));
        a.script("key f1").unwrap();
        assert!(a.pui.help.is_none());
        a.script("key f1").unwrap();
        assert!(a.pui.help.is_some());
        // Esc closes the help first, then the panel
        a.script("key esc").unwrap();
        assert!(a.pui.help.is_none() && a.pull().is_some());
        let (x, y) = middle(&a, "cancel");
        a.script(&format!("click {x} {y}")).unwrap();
        assert!(a.pull().is_none());
    }

    #[test]
    fn tab_moves_the_typing_between_height_and_twist_and_dead_ways_are_dimmed_below() {
        let mut a = app();
        a.script("rect from 0 0 to 40 20; key e").unwrap();
        let names: Vec<&str> = a.pull_fields().iter().map(|f| f.0).collect();
        assert_eq!(names, ["height", "angle", "twist", "shift"]);
        a.script("key 3; key 0; key tab").unwrap();
        assert_eq!(a.pull().unwrap().h, 30.0, "Tab takes the typed height");
        while a.pull_fields()[a.pull_field_now()].0 != "twist" {
            a.script("key tab").unwrap();
        }
        assert_eq!(a.pull_fields()[a.pull_field_now()].0, "twist");
        a.script("key 4; key 5; key enter").unwrap();
        assert!(a.pull().is_none());
        assert_eq!(a.project.last_step(), "extrude height 30 twist 45");
        // the first body: Add and Cut stand under New body (dimmed block)
        a.script("sketch add on 1; rect from 5 5 to 10 10; key e").unwrap();
        let new = a.pull_boxes().into_iter().find(|b| b.4 == "new").unwrap();
        let add = a.pull_boxes().into_iter().find(|b| b.4 == "add").unwrap();
        assert!(new.1 > add.1, "on a face New body is the dimmed one, under Add");
        // Shift+Tab goes back round: from the first field to the last
        a.shift = true;
        a.script("key tab").unwrap();
        a.shift = false;
        assert_eq!(a.pull_field_now(), a.pull_fields().len() - 1);
        let _ = a.frame();
    }
}
