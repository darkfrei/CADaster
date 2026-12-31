// the parts of the ribbon added in 0.0.45 (docs/spec-ribbon-direct.md, section 1):
//   - the CORNER of a group: a small box with an arrow at the right end of its caption; a click
//     opens the list of all tools of the group (State::group_lines);
//   - rows "More" (a menu and no command: a click anywhere opens the list);
//   - buttons that cannot be used now (Action::usable): dimmed, a click writes why;
//   - Less: only the main tools (setting view.ribbon_less, command ribbon less on|off|switch);
//   - the ribbon folded away (view.ribbon_folded, ribbon fold on|off|switch): only the tabs
//     stay, a click on a tab shows its buttons over the view until a tool is chosen or a
//     click lands elsewhere;
//   - the interface command `view ...`: directions, flip, last view, the tree, full screen.
// All of it is interface: nothing goes into the project log.
use crate::app::App;
use crate::ribbon::Action;
use crate::view::Canvas;

/// the name of an icon when the program has a picture of it, else the fallback (else "cube").
/// The ribbon asks when its rows are built, so a picture that comes later is used without
/// another change; a row is never left out for want of its picture
pub(crate) fn icon_or(want: &'static str, fallback: &'static str) -> &'static str {
    if crate::icons::known(want) {
        want
    } else if crate::icons::known(fallback) {
        fallback
    } else {
        "cube"
    }
}

/// the label and icon a button shows now: the button Less reads More while less is shown
pub(crate) fn face_of(app: &App, action: Option<&Action>, label: &str, icon: &str) -> (String, String) {
    match action.map(|a| a.id) {
        Some("ribbon.less") if app.ribbon_less() => (String::from("More"), icon_or("ui.more", "ui.value_plus").to_string()),
        _ => (label.to_string(), icon.to_string()),
    }
}

// ---------------------------------------------------------------- can it be used now

/// a pull needs an open sketch, or a part whose last step it changes (App::pull_open says the same)
pub(crate) fn has_part(app: &App) -> Result<(), &'static str> {
    match app.project.sketch_open() || app.project.has_part() && !app.project.part_doc().empty() {
        true => Ok(()),
        false => Err("no sketch is open: draw one first"),
    }
}

/// fuse, cut, common: two different parts selected (the key does the same test)
pub(crate) fn two_parts(app: &App) -> Result<(), &'static str> {
    let mut rows: Vec<usize> = app.picks.iter().map(|i| app.project.owner(*i)).collect();
    let n = rows.len();
    rows.dedup();
    match n == 2 && rows.len() == 2 {
        true => Ok(()),
        false => Err("select two parts first (click one, Shift+click the other)"),
    }
}

/// a command on the selected rows: something must be selected (the command refuses otherwise)
pub(crate) fn selected(app: &App) -> Result<(), &'static str> {
    match app.selected_labels().is_empty() {
        true => Err("select a row first (click it in the tree or in the view)"),
        false => Ok(()),
    }
}

/// Delete: a row, or a line or circle that is selected in the open sketch
pub(crate) fn picked_or_drawn(app: &App) -> Result<(), &'static str> {
    match app.mode == crate::app::Mode::Sketch && app.sel != crate::app::Sel::None {
        true => Ok(()),
        false => picked(app),
    }
}

/// Delete takes the row that was clicked last
pub(crate) fn picked(app: &App) -> Result<(), &'static str> {
    match app.picked.is_some() {
        true => Ok(()),
        false => Err("click a part, a sketch or an assembly first"),
    }
}

// ---------------------------------------------------------------- switches

/// the words on, off and switch: the new state, or None for another word
pub(crate) fn switch_word(word: &str, now: bool) -> Option<bool> {
    match word {
        "on" => Some(true),
        "off" => Some(false),
        "switch" => Some(!now),
        _ => None,
    }
}

impl App {
    /// the ribbon shows only its main tools
    pub(crate) fn ribbon_less(&self) -> bool {
        self.set.s("view.ribbon_less") == "on"
    }

    /// the ribbon is folded away (only the tabs stay)
    pub(crate) fn ribbon_folded(&self) -> bool {
        self.set.s("view.ribbon_folded") == "on"
    }

    /// a switch of the interface is kept in the settings (in the file when this run uses files)
    pub(crate) fn keep_switch(&mut self, key: &str, on: bool) {
        self.keep_value(key, if on { "on" } else { "off" });
    }

    /// a value the program itself keeps in the settings (in the file when this run uses files)
    pub(crate) fn keep_value(&mut self, key: &str, value: &str) {
        if self.set.s(key) == value {
            return;
        }
        if !self.swin.files {
            self.set.put_quiet(key, value);
            return;
        }
        let dir = self.folder();
        if let Err(e) = self.set.put_checked(&dir, key, value) {
            self.set.put_quiet(key, value);
            self.note = format!("{}   ! {e}", self.note);
        }
    }

    /// the room of the view changed (ribbon folded, tree hidden, more rows of tabs): the model
    /// stays in the middle of the view
    pub(crate) fn keep_view(&mut self, bar: f64, tree: f64) {
        self.view.shift[1] += (self.bar_h() - bar) / 2.0;
        self.view.shift[0] += (self.tree_w() - tree) / 2.0;
    }

    /// `ribbon less on|off|switch`
    pub(crate) fn ribbon_less_word(&mut self, word: &str) -> bool {
        let Some(on) = switch_word(word, self.ribbon_less()) else {
            self.note = String::from("! ribbon less on|off|switch");
            return false;
        };
        self.keep_switch("view.ribbon_less", on);
        self.note = String::from(if on { "the ribbon shows its main tools only (ribbon less off, or the button More, shows all)" } else { "the ribbon shows all its tools" });
        true
    }

    /// `ribbon fold on|off|switch`
    pub(crate) fn ribbon_fold_word(&mut self, word: &str) -> bool {
        let Some(on) = switch_word(word, self.ribbon_folded()) else {
            self.note = String::from("! ribbon fold on|off|switch");
            return false;
        };
        let (bar, tree) = (self.bar_h(), self.tree_w());
        self.keep_switch("view.ribbon_folded", on);
        self.ribbon_pop = false;
        self.keep_view(bar, tree);
        self.note = String::from(if on { "the ribbon is folded away: a click on a tab shows its buttons (ribbon fold off, or the button at the right end of the tabs, brings it back)" } else { "the ribbon is shown" });
        true
    }

    /// the interface command `view ...` (not logged): front, back, left, right, top, bottom
    /// (seen from that side, with the up axis of the project up), corner, fit, fit all, area (the work area and what fills it), sees (view_sees.rs), flip (from
    /// behind), last (the view before), tree on|off|switch, full on|off|switch (full screen:
    /// ribbon folded and tree hidden)
    pub(crate) fn view_command(&mut self, rest: &str) -> bool {
        let w: Vec<&str> = rest.split_whitespace().collect();
        // (a question: it changes nothing, also not what `view last` goes back to)
        if w.first() == Some(&"sees") {
            return self.sees_word(&w[1..]);
        }
        let before = self.view.clone();
        let ok = match w[..] {
            [dir @ ("front" | "back" | "left" | "right" | "top" | "bottom")] => {
                self.view.turn = self.direction(dir);
                self.note = format!("view from the {dir}");
                true
            }
            ["corner"] => {
                self.corner();
                self.note = String::from("view from the corner");
                true
            }
            ["fit"] => {
                self.fit();
                true
            }
            // everything that is shown, whichever part is active
            ["fit", "all"] => {
                if !self.fit_shown() {
                    self.note = String::from("! view fit all: no body is shown");
                    return false;
                }
                self.note = String::from("everything that is shown is in the window");
                true
            }
            ["area"] => {
                self.note = self.area_said();
                true
            }
            ["flip"] => {
                let t = self.view.turn;
                self.view.turn = [t[0].map(|x| -x), t[1], t[2].map(|x| -x)];
                self.note = String::from("view from behind");
                true
            }
            ["last"] => match self.view_before.take() {
                Some(v) => {
                    self.view_before = Some(std::mem::replace(&mut self.view, v));
                    self.note = String::from("the view before");
                    return true;
                }
                None => {
                    self.note = String::from("! view last: there is no view before");
                    return false;
                }
            },
            ["tree", word] => {
                let shown = self.set.s("view.tree_hidden") != "on";
                match switch_word(word, shown).map(|show| !show) {
                    Some(hide) => {
                        let (bar, tree) = (self.bar_h(), self.tree_w());
                        self.keep_switch("view.tree_hidden", hide);
                        self.keep_view(bar, tree);
                        self.note = String::from(if hide { "the tree is hidden (view tree off shows it)" } else { "the tree is shown" });
                        return true;
                    }
                    None => false,
                }
            }
            ["full", word] => {
                let full = self.ribbon_folded() && self.set.s("view.tree_hidden") == "on";
                match switch_word(word, full) {
                    Some(on) => {
                        let (bar, tree) = (self.bar_h(), self.tree_w());
                        self.keep_switch("view.ribbon_folded", on);
                        self.keep_switch("view.tree_hidden", on);
                        self.ribbon_pop = false;
                        self.keep_view(bar, tree);
                        self.note = String::from(if on { "full screen: the ribbon is folded and the tree hidden (view full off, or the button at the right end of the tabs, brings the ribbon back)" } else { "the ribbon and the tree are shown" });
                        return true;
                    }
                    None => false,
                }
            }
            _ => false,
        };
        if !ok {
            self.note = String::from("! view front|back|left|right|top|bottom|corner|fit|fit all|flip|last, view sees at x y, view sees point x y z, view tree on|off|switch, view full on|off|switch");
            return false;
        }
        self.view_before = Some(before);
        true
    }

    /// the turn of the view from one side: the rows are right, up and towards the person. The
    /// up axis of the project points up in the views from the side
    pub(crate) fn direction(&self, dir: &str) -> [[f64; 3]; 3] {
        let neg = |v: [f64; 3]| v.map(|x| -x);
        let cross = |a: [f64; 3], b: [f64; 3]| [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
        // up and the direction from the model to a person in front of it
        let (up, front) = match self.project.up {
            'z' => ([0.0, 0.0, 1.0], [0.0, -1.0, 0.0]),
            _ => ([0.0, 1.0, 0.0], [0.0, 0.0, 1.0]),
        };
        let right = cross(up, front);
        // towards the person, and up on the screen
        let (toward, screen_up) = match dir {
            "back" => (neg(front), up),
            "left" => (neg(right), up),
            "right" => (right, up),
            "top" => (up, neg(front)),
            "bottom" => (neg(up), front),
            _ => (front, up),
        };
        [cross(screen_up, toward), screen_up, toward]
    }

    // ---------------------------------------------------------------- the corner of a group

    /// the name of the group whose corner box is under the point
    pub(crate) fn corner_at(&self, sx: f64, sy: f64) -> Option<String> {
        if sy < self.strip_h() || sy >= self.ribbon_drawn_h() {
            return None;
        }
        let (_, spans) = self.ribbon_now();
        crate::ribbon_layout::corner_hit(&spans, &self.ribbon_geo(), sx, sy).map(|s| s.name.clone())
    }

    /// the list of the corner of a group of the shown tab opens under it
    pub(crate) fn open_group_menu(&mut self, group: &str) {
        let (_, spans) = self.ribbon_now();
        let Some(s) = spans.iter().find(|s| s.name == group) else { return };
        let lines = self.ribbon.group_lines(self.tab_now(), group);
        let lines = crate::ribbon_addons::lines_on(self, lines);
        let y = self.ribbon_drawn_h();
        self.open_ribbon_lines(group, lines, s.from, y);
    }

    /// the corner box: a small frame with an arrow pointing down to the right
    pub(crate) fn corner_paint(&self, c: &mut Canvas, (x, y, w, h): (f64, f64, f64, f64), s: &crate::ribbon_layout::Span) {
        let (mx, my) = self.mouse;
        let over = self.popup.is_none() && mx >= x - 1.0 && mx < x + w + 1.0 && my >= y - 1.0 && my < y + h + 2.0 && s.corner;
        if over {
            self.plate_on(c, (x, y, w, h), crate::plates::Plate::Over, self.col("captions"));
        }
        let ink = self.col(if over { "text" } else { "text_dim" });
        let (bx, by, side) = ((x + 2.0).floor(), (y + 2.0).floor(), (w - 5.0).min(h - 4.0).floor());
        // two sides of a frame (top and left) and the arrow from the middle to the bottom right
        c.rect(bx, by, side, 1.0, ink);
        c.rect(bx, by, 1.0, side, ink);
        for k in 0..(side as i32 - 2) {
            c.rect(bx + 2.0 + k as f64, by + 2.0 + k as f64, 2.0, 1.0, ink);
        }
        c.rect(bx + side - 4.0, by + side - 1.0, 4.0, 1.0, ink);
        c.rect(bx + side - 1.0, by + side - 4.0, 1.0, 4.0, ink);
    }

    // ---------------------------------------------------------------- clicks

    /// a left click in the ribbon (tab strip, buttons, corners). true: used. A click under the
    /// ribbon closes the buttons of a folded ribbon that were shown over the view (and is used)
    pub(crate) fn ribbon_press(&mut self, sx: f64, sy: f64) -> bool {
        if sy < self.strip_h() {
            self.strip_press(sx, sy);
            return true;
        }
        if sy >= self.ribbon_drawn_h() {
            if self.ribbon_pop {
                self.ribbon_pop = false;
                return true;
            }
            return false;
        }
        if let Some(group) = self.corner_at(sx, sy) {
            self.open_group_menu(&group);
            return true;
        }
        match self.button_at(sx, sy) {
            // the corner arrow of a button with a menu (all of a row More) opens its lines
            Some(b) if self.on_arrow(&b, sx, sy) => self.open_ribbon_menu(&b),
            Some(b) if b.why.is_some() => self.note = format!("{}: {}", b.label, b.why.unwrap_or_default()),
            Some(b) => {
                self.ribbon_pop = false;
                self.button_key(b.key);
            }
            None => {}
        }
        true
    }
}

impl App {
    /// is the point on the ribbon as it is drawn now (folded: only the tab strip, unless a tab
    /// is shown over the view)
    pub(crate) fn in_ribbon(&self, _sx: f64, sy: f64) -> bool {
        sy < self.ribbon_drawn_h()
    }
}
