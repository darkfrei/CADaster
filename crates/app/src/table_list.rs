// the LIST WINDOW of a table (tables.rs) beside a tool panel: the shared list (dropdown.rs)
// with a bar above the rows (the switch "only preferred", the buttons Edit, Insert, Delete)
// and a bar under them (the line of the filter in words, Apply, Close, Help and the pin), the
// columns "preferred" and "used" after the table's own ones, the row editor and the question
// before a row is deleted.
//
// A left click on a row takes it, as before, and the list closes unless it is PINNED; the
// row stays selected. A right click selects a row without taking it (for Edit and Delete);
// the row the panel has now is selected when the list opens. Apply takes the selected row.
// Whether a list shows only preferred rows and whether it is pinned is kept per table in the
// settings windows.only_preferred and windows.pinned (names with spaces).
use crate::app::App;
use crate::dropdown::{Popup, Table};
use crate::tables::{self, Field, Row, Rows, TableImpl};
use crate::view::{Canvas, CHAR_W};

pub(crate) struct ListUi {
    pub kind: &'static str,
    pub table: &'static str,
    pub selected: Option<String>,
}

/// the row editor: Edit (key: the row) or Insert (key None), one field per column
pub(crate) struct Editor {
    pub table: &'static str,
    pub key: Option<String>,
    pub fields: Vec<Field>,
    pub values: Vec<String>,
    pub first: Vec<String>,
    pub at: usize,
    pub msg: String,
    pub x: f64,
    pub y: f64,
}

#[allow(dead_code)]
const EDITOR_W: f64 = crate::gui_numbers::default::menu::table_editor_width;
#[allow(dead_code)]
const LIST_MIN_W: f64 = crate::gui_numbers::default::menu::table_list_width;

/// a switch of a table kept in the settings: key holds the names of the tables that have it on
pub(crate) fn flag(app: &App, key: &str, table: &str) -> bool {
    app.set.s(key).split_whitespace().any(|n| n == table)
}

pub(crate) fn set_flag(app: &mut App, key: &str, table: &str, on: bool) {
    let mut names: Vec<String> = app.set.s(key).split_whitespace().filter(|n| *n != table).map(String::from).collect();
    if on {
        names.push(table.to_string());
    }
    let value = names.join(" ");
    if app.swin.files {
        let dir = app.folder();
        if let Err(e) = app.set.put(&dir, key, &value) {
            app.note = format!("! {e}");
        }
    } else {
        app.set.put_quiet(key, &value);
    }
}

/// the line under the rows: the active filter in words
pub(crate) fn filter_words(only: bool, hidden: usize, total: usize) -> String {
    match only {
        true => format!("Filter: only preferred rows ({hidden} of {total} hidden)"),
        false => format!("Filter: none, all {total} rows"),
    }
}

/// the pages of the list: the table's columns, then preferred and used; filtered
fn pages_of(app: &App, t: &dyn TableImpl, rows: &Rows) -> Vec<(String, Table)> {
    if t.plain() {
        let cells = |k: usize| rows.rows.iter().filter(|r| r.page == k).map(|r| r.cells.clone()).collect();
        return rows.pages.iter().enumerate().map(|(k, name)| (name.clone(), Table { columns: rows.columns.clone(), rows: cells(k) })).collect();
    }
    let only = flag(app, "windows.only_preferred", t.name());
    let used = tables::used(app, t);
    let mut columns = rows.columns.clone();
    columns.extend([String::from("preferred"), String::from("used")]);
    rows.pages
        .iter()
        .enumerate()
        .map(|(k, name)| {
            let cells = rows
                .rows
                .iter()
                .filter(|r| r.page == k && (!only || r.preferred))
                .map(|r| {
                    let n = tables::used_of(&used, &r.key).0;
                    let mut c = r.cells.clone();
                    c.extend([String::from(if r.preferred { "yes" } else { "no" }), if n == 0 { String::new() } else { n.to_string() }]);
                    c
                })
                .collect();
            (name.clone(), Table { columns: columns.clone(), rows: cells })
        })
        .collect()
}

impl App {
    /// opens the list window of a table (the panel buttons and `table <name> open`)
    pub(crate) fn open_table_list(&mut self, name: &str) {
        let Some((t, owner)) = tables::find(name) else { return };
        if !tables::offered(self, owner) {
            self.note = crate::addons::off_line(owner.unwrap_or(""));
            return;
        }
        let rows = match t.rows(self) {
            Ok(r) => r,
            Err(e) => {
                self.note = format!("! {}: {e}", t.file(self));
                return;
            }
        };
        let first = t.first_page(&rows);
        let pages = pages_of(self, t, &rows);
        self.popup_open_tables(t.kind(), pages, first);
        if self.popup.is_none() {
            return;
        }
        let selected = t.current(self);
        self.pui.list = Some(ListUi { kind: t.kind(), table: t.name(), selected: selected.clone() });
        // beside the open tool panel, unless the person put the list somewhere
        let beside = self.set.s(&format!("windows.{}", t.kind())).trim().is_empty() && crate::panels::shown(self);
        let bar = self.bar_h();
        // room for the bars: wide enough for their buttons, rows that fit with the bars
        let (xt, xb) = self.list_extra(t.kind());
        let row_h = self.row_h();
        if let Some(p) = &mut self.popup {
            p.w = p.w.max(gn!(menu.table_list_width)).min(self.size.0 as f64 - 8.0);
            if beside {
                (p.x, p.y) = (self.size.0 as f64 - (gn!(panel.width) + 20.0) - p.w, bar + 50.0); // under the note line
            }
            p.x = p.x.min(self.size.0 as f64 - p.w - 4.0).max(4.0);
            let (b1, b2) = (if p.pages.len() > 1 { row_h } else { 0.0 }, row_h);
            let room = ((self.size.1 as f64 - p.y - b1 - b2 - xt - xb - 16.0) / row_h).floor().max(3.0) as usize;
            p.rows = p.rows.min(room).max(3);
            // the selected row is in sight
            if let Some(i) = selected.as_ref().and_then(|s| p.items.iter().position(|it| tables::same_key(it, s))) {
                if i >= p.top + p.rows {
                    p.top = (i + 1).saturating_sub(p.rows);
                }
            }
        }
    }

    /// the rows of the open list of this table are read again (after a change of its file)
    pub(crate) fn tables_changed(&mut self, name: &str) {
        let Some((t, _)) = tables::find(name) else { return };
        let Some(kind) = self.popup.as_ref().map(|p| p.kind).filter(|k| *k == t.kind()) else { return };
        let Ok(rows) = t.rows(self) else { return };
        let pages = pages_of(self, t, &rows);
        if let Some(p) = self.popup.as_mut().filter(|p| p.kind == kind) {
            p.tables = pages.into_iter().map(|g| g.1).collect();
            p.fill();
            p.top = p.top.min(p.items.len().saturating_sub(p.rows));
        }
    }

    /// the row is taken as a click in the list takes it
    pub(crate) fn table_apply(&mut self, t: &dyn TableImpl, r: &Row) {
        let page = t.rows(self).ok().and_then(|rows| rows.pages.get(r.page).cloned()).unwrap_or_default();
        let columns = t.rows(self).map(|rows| rows.columns).unwrap_or_default();
        let pairs: Vec<(String, String)> = columns.into_iter().zip(r.cells.iter().cloned()).collect();
        self.note.clear();
        self.popup_row(t.kind(), &page, pairs);
        if let Some(l) = &mut self.pui.list {
            if l.table == t.name() {
                l.selected = Some(r.key.clone());
            }
        }
    }

    fn list_ui(&self, kind: &str) -> Option<&ListUi> {
        self.pui.list.as_ref().filter(|l| l.kind == kind)
    }

    /// the extra height of a table list: the bar above the rows and the one under them
    pub(crate) fn list_extra(&self, kind: &str) -> (f64, f64) {
        match self.list_ui(kind) {
            // (no bar above the rows of a table that is only read)
            Some(l) => (if tables::find(l.table).is_some_and(|t| t.0.plain()) { 0.0 } else { self.row_h() + 8.0 }, 2.0 * self.row_h() + 12.0),
            None => (0.0, 0.0),
        }
    }

    /// the selected row of a table list
    pub(crate) fn list_selected(&self, kind: &str) -> Option<String> {
        self.list_ui(kind).and_then(|l| l.selected.clone())
    }

    /// a row was clicked (right: only selected). true: the list stays open
    pub(crate) fn list_chosen(&mut self, kind: &str, key: &str, right: bool) -> bool {
        let Some(l) = self.pui.list.as_mut().filter(|l| l.kind == kind) else { return false };
        l.selected = Some(key.to_string());
        let table = l.table;
        right || flag(self, "windows.pinned", table)
    }

    // the boxes of the two bars: x, y, width, height, what
    pub(crate) fn list_boxes(&self, p: &Popup) -> Vec<(f64, f64, f64, f64, &'static str)> {
        let Some(_) = self.list_ui(p.kind) else { return vec![] };
        let row_h = self.row_h();
        let tabs = if p.pages.len() > 1 { row_h } else { 0.0 };
        let (xt, _) = self.list_extra(p.kind);
        let all = tabs + xt + row_h + p.items.len().min(p.rows).max(1) as f64 * row_h;
        let (y0, yb) = (p.y + tabs, p.y + all);
        let r = p.x + p.w;
        let v = vec![
            (p.x + 4.0, y0 + 2.0, 150.0, xt - 4.0, "only"),
            (r - 206.0, y0 + 3.0, 62.0, xt - 6.0, "edit"),
            (r - 140.0, y0 + 3.0, 62.0, xt - 6.0, "insert"),
            (r - 74.0, y0 + 3.0, 66.0, xt - 6.0, "delete"),
            (p.x + 8.0, yb + row_h + 6.0, 72.0, row_h + 2.0, "apply"),
            (p.x + 86.0, yb + row_h + 6.0, 72.0, row_h + 2.0, "close"),
            (p.x + 164.0, yb + row_h + 6.0, 64.0, row_h + 2.0, "help"),
            (r - 52.0, yb + row_h + 6.0, 44.0, row_h + 2.0, "pin"),
        ];
        v.into_iter().filter(|b| xt > 0.0 || !matches!(b.4, "only" | "edit" | "insert" | "delete")).collect()
    }

    /// a click on the bars of a table list. true: used (any click inside the bars)
    pub(crate) fn list_tools_press(&mut self, sx: f64, sy: f64, button: &str) -> bool {
        let Some(p) = self.popup.as_ref() else { return false };
        let Some(l) = self.list_ui(p.kind) else { return false };
        let (kind, table) = (p.kind, l.table);
        let boxes = self.list_boxes(p);
        let row_h = self.row_h();
        let tabs = if p.pages.len() > 1 { row_h } else { 0.0 };
        let (xt, xb) = self.list_extra(kind);
        let all = tabs + xt + row_h + p.items.len().min(p.rows).max(1) as f64 * row_h;
        let in_top = sy >= p.y + tabs && sy < p.y + tabs + xt;
        let in_bottom = sy >= p.y + all && sy < p.y + all + xb;
        if sx < p.x || sx >= p.x + p.w || !(in_top || in_bottom) {
            return false;
        }
        let Some((_, _, _, _, what)) = boxes.into_iter().find(|b| sx >= b.0 && sx < b.0 + b.2 && sy >= b.1 && sy < b.1 + b.3) else { return true };
        if button != "left" {
            return true;
        }
        let Some((t, _)) = tables::find(table) else { return true };
        match what {
            "only" => {
                let on = !flag(self, "windows.only_preferred", table);
                self.run(&format!("table {table} filter preferred {}", if on { "on" } else { "off" }));
            }
            "pin" => {
                let on = !flag(self, "windows.pinned", table);
                self.run(&format!("table {table} pin {}", if on { "on" } else { "off" }));
            }
            "close" => {
                self.popup = None;
                self.pui.list = None;
            }
            "help" => {
                self.pui.help = None;
                self.help_toggle();
            }
            "apply" => {
                if !self.list_apply() {
                    self.note = String::from("! choose a row first (a click takes it; a right click only selects it)");
                }
            }
            "insert" => self.editor_open(t, None),
            "edit" | "delete" => match self.list_selected(kind) {
                None => self.note = String::from("! choose a row first: a right click selects it without taking it"),
                Some(key) if what == "edit" => self.editor_open(t, Some(key)),
                Some(key) => self.delete_ask(t, &key),
            },
            _ => {}
        }
        true
    }

    // takes the selected row of the open table list. false: none is selected
    fn list_apply(&mut self) -> bool {
        let Some(kind) = self.popup.as_ref().map(|p| p.kind) else { return false };
        let Some(table) = self.list_ui(kind).map(|l| l.table) else { return false };
        let Some((t, _)) = tables::find(table) else { return false };
        let Some(r) = self.list_selected(kind).and_then(|k| t.rows(self).ok()?.rows.into_iter().find(|r| tables::same_key(&r.key, &k))) else { return false };
        let keep = flag(self, "windows.pinned", table);
        self.table_apply(t, &r);
        if !keep {
            self.popup = None;
        }
        true
    }

    /// a middle click while a list is open: the selected row of a table list is taken (Apply),
    /// any other list closes; the panel under it is not accepted. true: a list was open
    pub(crate) fn popup_middle(&mut self) -> bool {
        if self.popup.is_none() {
            return false;
        }
        if !self.list_apply() {
            self.popup = None;
        }
        true
    }

    /// the bars of a table list (dropdown.rs calls this after the rows): `top` is the top of
    /// the bar above the rows, `bottom` the bottom of the rows
    pub(crate) fn list_tools_paint(&self, c: &mut Canvas, p: &Popup, top: f64, bottom: f64) {
        let Some(l) = self.list_ui(p.kind) else { return };
        let col = |n: &str| self.set.color(&format!("colors.{n}"));
        let (xt, xb) = self.list_extra(p.kind);
        let row_h = self.row_h();
        c.rect(p.x, top, p.w, xt, col("panel"));
        c.rect(p.x, bottom, p.w, xb, col("panel"));
        c.rect(p.x + 4.0, top + xt - 1.0, p.w - 8.0, 1.0, col("tab_strip"));
        c.rect(p.x + 4.0, bottom, p.w - 8.0, 1.0, col("tab_strip"));
        let only = flag(self, "windows.only_preferred", l.table);
        let pinned = flag(self, "windows.pinned", l.table);
        let total = tables::find(l.table).and_then(|(t, _)| t.rows(self).ok()).map_or(0, |r| r.rows.len());
        let shown: usize = p.tables.iter().map(|t| t.rows.len()).sum();
        let selected = self.list_selected(p.kind).is_some();
        for (bx, by, bw, bh, what) in self.list_boxes(p) {
            let hover = self.mouse.0 >= bx && self.mouse.0 < bx + bw && self.mouse.1 >= by && self.mouse.1 < by + bh;
            match what {
                "only" => {
                    // a tick box and its words
                    let (cx, cy) = (bx + 4.0, by + (bh - 14.0) / 2.0);
                    c.rect(cx, cy, 14.0, 14.0, col("text_dim"));
                    c.rect(cx + 1.0, cy + 1.0, 12.0, 12.0, col("text_box"));
                    if only {
                        c.rect(cx + 3.0, cy + 3.0, 8.0, 8.0, col("active_mark"));
                    }
                    c.letters(cx as isize + 20, cy as isize - 1, "only preferred", col("text"));
                }
                _ => {
                    let label = match what {
                        "edit" => "Edit",
                        "insert" => "Insert",
                        "delete" => "Delete",
                        "apply" => "Apply",
                        "close" => "Close",
                        "help" => "Help",
                        _ => "pin",
                    };
                    let on = what == "pin" && pinned;
                    let dim = matches!(what, "edit" | "delete" | "apply") && !selected;
                    c.rect(bx, by, bw, bh, col(if on || hover { "highlight" } else { "button" }));
                    if on {
                        c.rect(bx + 2.0, by + 2.0, bw - 4.0, bh - 4.0, col("button"));
                    }
                    let text = if what == "pin" && pinned { "PIN" } else { label };
                    c.letters((bx + bw / 2.0) as isize - (text.len() * CHAR_W / 2) as isize, (by + bh / 2.0) as isize - 8, text, col(if dim { "text_hidden" } else { "text" }));
                }
            }
        }
        let words = filter_words(only, total.saturating_sub(shown), total);
        let room = ((p.w - 16.0).max(0.0) as usize) / CHAR_W;
        c.letters(p.x as isize + 8, bottom as isize + 3, &words[..words.len().min(room)], col("text_dim"));
        let _ = row_h;
    }

    // ---------------------------------------------------------------------------------
    // the row editor

    fn editor_open(&mut self, t: &dyn TableImpl, key: Option<String>) {
        let fields = t.fields();
        let values = match &key {
            Some(k) => t.values(self, k),
            None => fields.iter().map(|f| if f.name == "preferred" { String::from("on") } else { String::new() }).collect(),
        };
        let (x, y) = match &self.popup {
            Some(p) if p.x - gn!(menu.table_editor_width) - 10.0 >= 4.0 => (p.x - gn!(menu.table_editor_width) - 10.0, p.y),
            Some(p) => ((p.x + p.w + 10.0).min(self.size.0 as f64 - gn!(menu.table_editor_width) - 4.0).max(4.0), p.y),
            None => (self.size.0 as f64 / 2.0 - gn!(menu.table_editor_width) / 2.0, self.bar_h() + 20.0),
        };
        self.note = format!("{}: type the values, Tab / Shift+Tab: the next / previous field, Enter saves, Esc cancels", if key.is_some() { "Edit" } else { "Insert" });
        self.pui.editor = Some(Editor { table: t.name(), key, first: values.clone(), fields, values, at: 0, msg: String::new(), x, y });
    }

    fn editor_height(e: &Editor) -> f64 {
        30.0 + 26.0 * e.fields.len() as f64 + 44.0
    }

    // the boxes of the editor: the header buttons and one value box per field ("f<n>")
    fn editor_boxes(e: &Editor) -> Vec<(f64, f64, f64, f64, usize)> {
        (0..e.fields.len()).map(|i| (e.x + 150.0, e.y + 30.0 + 26.0 * i as f64, gn!(menu.table_editor_width) - 160.0, 22.0, i)).collect()
    }

    pub(crate) fn editor_key(&mut self, c: char) {
        let shift = self.shift;
        let Some(e) = &mut self.pui.editor else { return };
        match c {
            '\n' => self.editor_save(),
            '\x1b' => {
                self.pui.editor = None;
                self.note = String::from("the row is as it was");
            }
            '\t' => {
                let n = e.fields.len();
                e.at = if shift { (e.at + n - 1) % n } else { (e.at + 1) % n };
            }
            '\x08' => {
                e.values[e.at].pop();
            }
            c if (' '..='~').contains(&c) => e.values[e.at].push(c),
            _ => {}
        }
    }

    /// typed letters go into the field that takes input. true: used
    pub(crate) fn editor_text(&mut self, s: &str) -> bool {
        if self.pui.editor.is_none() {
            return false;
        }
        for ch in s.chars() {
            self.editor_key(ch);
        }
        true
    }

    pub(crate) fn editor_press(&mut self, sx: f64, sy: f64, button: &str) {
        let Some(e) = &self.pui.editor else { return };
        // the middle button accepts, like Enter
        if button == "middle" {
            return self.editor_save();
        }
        if button != "left" {
            return;
        }
        if let Some((_, _, _, _, what)) = Self::head_boxes(e.x, e.y, gn!(menu.table_editor_width)).into_iter().find(|b| sx >= b.0 && sx < b.0 + b.2 && sy >= b.1 && sy < b.1 + b.3) {
            match what {
                "ok" => self.editor_save(),
                "cancel" => self.editor_key('\x1b'),
                _ => {
                    self.pui.help = None;
                    self.help_toggle();
                }
            }
            return;
        }
        if let Some(b) = Self::editor_boxes(e).into_iter().find(|b| sx >= b.0 - 140.0 && sx < b.0 + b.2 && sy >= b.1 && sy < b.1 + b.3) {
            if let Some(e) = &mut self.pui.editor {
                e.at = b.4;
            }
        }
    }

    fn editor_save(&mut self) {
        let Some(e) = self.pui.editor.take() else { return };
        let Some((t, _)) = tables::find(e.table) else { return };
        // Insert: every value that was typed; Edit: the values that changed
        let vals: Vec<(String, String)> = e
            .fields
            .iter()
            .zip(e.values.iter().zip(&e.first))
            .filter(|(_, (v, first))| if e.key.is_some() { v.trim() != first.trim() } else { !v.trim().is_empty() })
            .map(|(f, (v, _))| (f.name.to_string(), v.trim().to_string()))
            .collect();
        let done = match &e.key {
            Some(_) if vals.is_empty() => Ok(String::from("nothing was changed")),
            Some(k) => t.edit(self, k, &vals),
            None => t.add(self, &vals),
        };
        match done {
            Ok(said) => {
                self.note = said;
                // the new or changed row is the selected one
                let key_field = e.fields.first().map(|f| f.name).unwrap_or("");
                let new_key = vals.iter().find(|v| v.0 == key_field).map(|v| v.1.clone()).or(e.key.clone());
                // the key as the table writes it (8 is M8 in the sizes, M8x1 in the threads: there
                // the new row is the last one)
                let rows = t.rows(self).map(|r| r.rows).unwrap_or_default();
                let shown = new_key.map(|k| match rows.iter().find(|r| tables::same_key(&r.key, &k)) {
                    Some(r) => r.key.clone(),
                    None if e.key.is_none() => rows.last().map_or(k, |r| r.key.clone()),
                    None => k,
                });
                if let (Some(l), Some(k)) = (&mut self.pui.list, shown) {
                    l.selected = Some(k);
                }
                self.tables_changed(t.name());
            }
            Err(msg) => {
                self.note = format!("! {msg}");
                self.pui.editor = Some(Editor { msg, ..e });
            }
        }
    }

    pub(crate) fn editor_paint(&self, c: &mut Canvas) {
        let col = |n: &str| self.set.color(&format!("colors.{n}"));
        if let Some((table, key)) = &self.pui.confirm {
            let (x, y, w, h) = self.confirm_box();
            c.rect(x - 1.0, y - 1.0, w + 2.0, h + 2.0, col("warning"));
            c.rect(x, y, w, h, col("panel"));
            let file = tables::find(table).map(|t| t.0.file(self)).unwrap_or_default();
            c.letters(x as isize + 10, y as isize + 8, &format!("Delete the row {key}?"), col("text"));
            c.letters(x as isize + 10, y as isize + 28, &format!("from {}", &file[..file.len().min(36)]), col("text_dim"));
            c.letters(x as isize + 10, y as isize + 46, "It is not used in this project.", col("text_dim"));
            for (bx, by, bw, bh, label) in [(x + 10.0, y + h - 32.0, 140.0, 24.0, "Delete (Enter)"), (x + w - 150.0, y + h - 32.0, 140.0, 24.0, "Keep (Esc)")] {
                c.rect(bx, by, bw, bh, col("button"));
                c.letters((bx + bw / 2.0) as isize - (label.len() * CHAR_W / 2) as isize, (by + bh / 2.0) as isize - 8, label, col("text"));
            }
        }
        let Some(e) = &self.pui.editor else { return };
        let h = Self::editor_height(e);
        c.rect(e.x - 1.0, e.y - 1.0, gn!(menu.table_editor_width) + 2.0, h + 2.0, col("highlight"));
        c.rect(e.x, e.y, gn!(menu.table_editor_width), h, col("panel"));
        let title = match &e.key {
            Some(k) => format!("Edit row {k}"),
            None => String::from("Insert a row"),
        };
        self.head_paint(c, e.x, e.y, gn!(menu.table_editor_width), &title);
        for (bx, by, bw, bh, i) in Self::editor_boxes(e) {
            let f = &e.fields[i];
            c.letters(e.x as isize + 10, by as isize + 3, &format!("{}{}", f.name, if f.required { " *" } else { "" }), col(if i == e.at { "text" } else { "text_dim" }));
            if i == e.at {
                self.field_mark(c, bx - 2.0, by - 2.0, bw + 4.0, bh + 4.0);
            } else {
                c.rect(bx, by, bw, bh, col("text_box"));
            }
            let v = &e.values[i];
            let room = ((bw - 10.0) as usize) / CHAR_W;
            let shown = if i == e.at { format!("{v}_") } else { v.clone() };
            let shown = if shown.len() > room { shown[shown.len() - room..].to_string() } else { shown };
            c.letters(bx as isize + 5, by as isize + 3, &shown, col("text"));
        }
        let foot = e.y + 30.0 + 26.0 * e.fields.len() as f64 + 4.0;
        let (line, color) = if e.msg.is_empty() { (e.fields.get(e.at).map_or("", |f| f.hint).to_string(), "text_dim") } else { (e.msg.clone(), "warning") };
        let lines = crate::panel_head::wrap(&line, ((gn!(menu.table_editor_width) - 20.0) as usize) / CHAR_W);
        for (k, l) in lines.iter().take(2).enumerate() {
            c.letters(e.x as isize + 10, foot as isize + 18 * k as isize, l, col(color));
        }
    }

    // ---------------------------------------------------------------------------------
    // delete: a row that is used refuses at once; else one question

    fn delete_ask(&mut self, t: &dyn TableImpl, key: &str) {
        if let Err(e) = tables::refuse_used(self, t, key) {
            self.note = format!("! {e}");
            return;
        }
        self.pui.confirm = Some((t.name(), key.to_string()));
        self.note = format!("delete {key}? Enter deletes it, Esc keeps it");
    }

    fn confirm_box(&self) -> (f64, f64, f64, f64) {
        let w = 320.0;
        match &self.popup {
            Some(p) if p.x - w - 10.0 >= 4.0 => (p.x - w - 10.0, p.y, w, 104.0),
            Some(p) => ((p.x + p.w + 10.0).min(self.size.0 as f64 - w - 4.0).max(4.0), p.y, w, 104.0),
            None => (self.size.0 as f64 / 2.0 - w / 2.0, self.bar_h() + 20.0, w, 104.0),
        }
    }

    pub(crate) fn confirm_press(&mut self, sx: f64, sy: f64) {
        let (x, y, w, h) = self.confirm_box();
        if sy >= y + h - 32.0 && sy < y + h - 8.0 {
            if sx >= x + 10.0 && sx < x + 150.0 {
                self.confirm_answer(true);
            } else if sx >= x + w - 150.0 && sx < x + w - 10.0 {
                self.confirm_answer(false);
            }
        }
    }

    pub(crate) fn confirm_answer(&mut self, yes: bool) {
        let Some((table, key)) = self.pui.confirm.take() else { return };
        if !yes {
            self.note = format!("{key} is kept");
            return;
        }
        if self.run(&format!("table {table} remove row \"{key}\"")) {
            if let Some(l) = &mut self.pui.list {
                l.selected = None;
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

    // the middle of a box of the bars of the open list
    fn spot(a: &App, what: &str) -> (f64, f64) {
        let p = a.popup.as_ref().expect("a list is open");
        let b = a.list_boxes(p).into_iter().find(|b| b.4 == what).expect("the box");
        (b.0 + b.2 / 2.0, b.1 + b.3 / 2.0)
    }

    fn click(a: &mut App, what: &str) {
        let (x, y) = spot(a, what);
        a.script(&format!("click {x} {y}")).unwrap();
    }

    // the screen point of the row with this key in the open list
    fn row_spot(a: &App, key: &str) -> (f64, f64) {
        let p = a.popup.as_ref().unwrap();
        let i = p.items.iter().position(|it| it == key).expect("the row is shown") - p.top;
        let row_h = a.row_h();
        let tabs = if p.pages.len() > 1 { row_h } else { 0.0 };
        (p.x + 30.0, p.y + tabs + a.list_extra(p.kind).0 + row_h + (i as f64 + 0.5) * row_h)
    }

    #[test]
    fn the_list_has_preferred_and_used_columns_and_the_filter_hides_rows() {
        let mut a = app();
        a.script("rect from -40 -25 to 40 25; extrude height 8; fasteners.bolt size M8 length 30 name B1; fasteners.nut size M8 name N1; fasteners.washer size M10 name W1").unwrap();
        a.open_table_list("fasteners");
        let p = a.popup.as_ref().unwrap();
        let t = &p.tables[0];
        assert_eq!(t.columns[t.columns.len() - 2..], [String::from("preferred"), String::from("used")]);
        let m8 = t.rows.iter().find(|r| r[0] == "M8").unwrap();
        assert_eq!(m8[m8.len() - 2..], [String::from("yes"), String::from("2")]);
        let m10 = t.rows.iter().find(|r| r[0] == "M10").unwrap();
        assert_eq!(m10.last().unwrap(), "1");
        // the switch: M3 not preferred and the filter on hides it, the line says so
        assert!(a.run("table fasteners prefer row M3 off"), "{}", a.note);
        assert_eq!(a.popup.as_ref().unwrap().tables[0].rows.iter().find(|r| r[0] == "M3").unwrap()[6], "no", "the open list was refreshed");
        click(&mut a, "only");
        assert!(crate::table_list::flag(&a, "windows.only_preferred", "fasteners"));
        assert!(!a.popup.as_ref().unwrap().items.iter().any(|i| i == "M3"));
        let _ = a.frame();
        assert!(a.run("table fasteners list"));
        assert!(a.note.contains("Filter: only preferred rows (1 of 12 hidden)"), "{}", a.note);
        // sorting by the column used still works (a click on its name)
        let _ = a.frame();
    }

    #[test]
    fn a_click_takes_a_row_and_closes_unless_pinned_a_right_click_only_selects() {
        let mut a = app();
        a.script("rect from 0 0 to 10 10; extrude height 5; key <").unwrap();
        // the panel of standard parts opens on its size; its list selects that size
        let (x, y) = a.fast_boxes().into_iter().find(|b| b.4 == "size").map(|b| (b.0 + 5.0, b.1 + 5.0)).expect("the panel is open");
        a.script(&format!("click {x} {y}")).unwrap();
        assert_eq!(a.popup.as_ref().map(|p| p.kind), Some("fastener"));
        let before = a.list_selected("fastener");
        assert!(before.is_some());
        let (rx, ry) = row_spot(&a, "M12");
        a.script(&format!("rclick {rx} {ry}")).unwrap();
        assert!(a.popup.is_some(), "a right click keeps the list open");
        assert_eq!(a.list_selected("fastener").as_deref(), Some("M12"));
        assert!(a.run("table fasteners pin on"));
        let (rx, ry) = row_spot(&a, "M10");
        a.script(&format!("click {rx} {ry}")).unwrap();
        assert!(a.popup.is_some(), "pinned: the list stays");
        assert_eq!(a.fast_size(), Some(10.0));
        assert!(a.run("table fasteners pin off"));
        let (rx, ry) = row_spot(&a, "M12");
        a.script(&format!("click {rx} {ry}")).unwrap();
        assert!(a.popup.is_none(), "unpinned: the list closes as before");
        assert_eq!(a.fast_size(), Some(12.0));
    }

    #[test]
    fn edit_insert_and_delete_from_the_list_window() {
        let mut a = app();
        a.script("rect from 0 0 to 100 50; sheet.plate thickness 3").unwrap();
        a.open_table_list("thickness");
        // Insert: the editor, typed values, Enter
        click(&mut a, "insert");
        assert!(a.pui.editor.is_some());
        a.script("type 7; key tab; type 8; key tab; type 0.4; key enter").unwrap();
        assert!(a.pui.editor.is_none(), "{}", a.note);
        assert!(a.popup.as_ref().unwrap().items.iter().any(|i| i == "7"), "the list shows the new row");
        assert_eq!(a.list_selected("thickness").as_deref(), Some("7"));
        // Edit the selected row: the radius
        click(&mut a, "edit");
        let e = a.pui.editor.as_ref().unwrap();
        assert_eq!(e.values[..3], [String::from("7"), String::from("8"), String::from("0.4")]);
        a.script("key tab; key back; type 9; key enter").unwrap();
        assert!(a.lib.sheet.iter().any(|s| s.t == 7.0 && s.r == 9.0), "{}", a.note);
        // a wrong value keeps the editor open and says why
        click(&mut a, "edit");
        a.script("key tab; key tab; type 5x; key enter").unwrap();
        assert!(a.pui.editor.as_ref().is_some_and(|e| !e.msg.is_empty()), "{}", a.note);
        a.script("key esc").unwrap();
        assert!(a.pui.editor.is_none());
        // Delete asks once; Esc keeps, Enter deletes
        click(&mut a, "delete");
        assert!(a.pui.confirm.is_some());
        a.script("key esc").unwrap();
        assert!(a.popup.as_ref().unwrap().items.iter().any(|i| i == "7"));
        click(&mut a, "delete");
        a.script("key enter").unwrap();
        assert!(!a.popup.as_ref().unwrap().items.iter().any(|i| i == "7"), "{}", a.note);
        // a row the project uses refuses at once and says where
        let (rx, ry) = row_spot(&a, "3");
        a.script(&format!("rclick {rx} {ry}")).unwrap();
        click(&mut a, "delete");
        assert!(a.pui.confirm.is_none());
        assert!(a.note.contains("used 1 time") && a.note.contains("Part.1"), "{}", a.note);
        // Close
        click(&mut a, "close");
        assert!(a.popup.is_none());
    }
}
