// the ribbon (the tabs and buttons at the top of the window) comes from a file, ribbon.lua,
// in the folder settings beside the program. This file holds:
//   - the ACTIONS: everything a button can do, with a stable text id ("combine.mirror"),
//     its default label, icon and tip, the key char it sends (so key() stays the one place
//     where things happen) and a way to know whether it is lit now. The core registers its
//     actions in ribbon_core.rs, an add-on registers its own (addons/sheet/ribbon.rs).
//     Every action can be called as the text command `ui <id>` (macros.rs);
//   - the file: EVERY row of it is a command line (run = "ui combine.mirror", or model
//     commands, or `macro <name>`). It is written with the default rows when it is not
//     there, read at the start (rows that cannot be read are skipped with ONE note line, a
//     `ui` action that no row calls is added), and written again by the Ribbon page of the
//     settings window;
//   - the LAYOUT that paint.rs and app.rs ask for: the tabs and the buttons of a tab.
// The file is interface, not model: what a button does still goes through key() and the
// text commands of App::run.
use crate::app::App;
use crate::luaml::{self, Table, Value};
use std::sync::OnceLock;

/// the name of the file (in the folder settings)
pub(crate) const FILE: &str = "ribbon.lua";

/// the first key char of the buttons that run a command line of their own (a private range)
const RUN_KEY_FROM: u32 = 0xE100;
/// how many such buttons there can be
const RUN_KEYS: usize = 0x600;

// ---------------------------------------------------------------- actions

/// one thing a button can do
pub(crate) struct Action {
    pub id: &'static str,
    pub label: &'static str,
    pub icon: &'static str,
    pub key: char,
    pub tip: &'static str,
    /// the button needs the cone code of the kernel (feature cones): without it it is not shown
    pub cones: bool,
    /// is the button lit now
    pub lit: Option<fn(&App) -> bool>,
}

impl Action {
    pub(crate) fn new(id: &'static str, label: &'static str, icon: &'static str, key: char, tip: &'static str) -> Action {
        Action { id, label, icon, key, tip, cones: false, lit: None }
    }

    pub(crate) fn lit(mut self, f: fn(&App) -> bool) -> Action {
        self.lit = Some(f);
        self
    }

    pub(crate) fn cones(mut self) -> Action {
        self.cones = true;
        self
    }
}

/// a place in the default ribbon
pub(crate) struct Place {
    pub tab: &'static str,
    pub group: &'static str,
    /// the action whose label, icon and tip the row takes ("" for a row of its own)
    pub id: &'static str,
    /// what the row runs; None: `ui <id>`
    pub run: Option<&'static str>,
    /// label, icon and tip of a row that is no action
    pub own: Option<(&'static str, &'static str, &'static str)>,
}

/// all actions, the default rows, the default macros and the order of the default tabs
pub(crate) struct Registry {
    pub actions: Vec<Action>,
    /// the default ribbon, in order. An action may stand in several places (Undo); its first
    /// place is where it is added when a file does not call it.
    pub places: Vec<Place>,
    /// the default macros: name and text (written when the macros folder lacks the name)
    pub macros: Vec<(&'static str, &'static str)>,
    /// a tab of an add-on and the tab it follows
    tabs: Vec<(&'static str, &'static str)>,
}

impl Registry {
    pub(crate) fn add(&mut self, a: Action) {
        self.actions.push(a);
    }

    /// a default row that runs `ui <id>`
    pub(crate) fn place(&mut self, tab: &'static str, group: &'static str, id: &'static str) {
        self.places.push(Place { tab, group, id, run: None, own: None });
    }

    /// a default row with the look of an action that runs something else (a macro)
    pub(crate) fn place_run(&mut self, tab: &'static str, group: &'static str, id: &'static str, run: &'static str) {
        self.places.push(Place { tab, group, id, run: Some(run), own: None });
    }

    /// a default row that belongs to no action
    pub(crate) fn place_own(&mut self, tab: &'static str, group: &'static str, label: &'static str, icon: &'static str, tip: &'static str, run: &'static str) {
        self.places.push(Place { tab, group, id: "", run: Some(run), own: Some((label, icon, tip)) });
    }

    pub(crate) fn macro_file(&mut self, name: &'static str, text: &'static str) {
        self.macros.push((name, text));
    }

    /// a tab that an add-on brings: it stands right after another tab
    pub(crate) fn tab_after(&mut self, tab: &'static str, after: &'static str) {
        self.tabs.push((tab, after));
    }

    fn build() -> Registry {
        let mut r = Registry { actions: vec![], places: vec![], macros: vec![], tabs: vec![] };
        crate::ribbon_core::register(&mut r);
        crate::addons::sheet::ribbon::register(&mut r);
        r
    }

    pub(crate) fn action(&self, id: &str) -> Option<&Action> {
        self.actions.iter().find(|a| a.id == id)
    }

    /// the default tabs in order
    pub(crate) fn tab_order(&self) -> Vec<&'static str> {
        let mut out: Vec<&'static str> = crate::ribbon_core::CORE_TABS.to_vec();
        for (tab, after) in &self.tabs {
            let at = out.iter().position(|t| t == after).map_or(out.len(), |p| p + 1);
            out.insert(at, tab);
        }
        out
    }

    fn entry_of(&self, p: &Place) -> Option<Entry> {
        let (label, icon, tip, run) = match (p.own, self.action(p.id)) {
            (Some((l, i, t)), _) => (l, i, t, p.run.unwrap_or("").to_string()),
            (None, Some(a)) => (a.label, a.icon, a.tip, p.run.map_or(format!("ui {}", a.id), |r| r.to_string())),
            _ => return None,
        };
        Some(Entry { tab: p.tab.to_string(), group: p.group.to_string(), label: label.to_string(), icon: icon.to_string(), tip: tip.to_string(), run, off: false })
    }

    /// the default ribbon as rows
    pub(crate) fn default_entries(&self) -> Vec<Entry> {
        let order = self.tab_order();
        let mut rows: Vec<(usize, Entry)> = vec![];
        for p in &self.places {
            let Some(e) = self.entry_of(p) else { continue };
            let at = order.iter().position(|t| *t == p.tab).unwrap_or(order.len());
            rows.push((at, e));
        }
        rows.sort_by_key(|r| r.0);
        rows.into_iter().map(|r| r.1).collect()
    }

    /// the first default place of an action
    fn first_place(&self, id: &str) -> Option<&Place> {
        self.places.iter().find(|p| p.id == id)
    }

    /// the command lines by which a row calls an action: `ui <id>` and what its default
    /// places run (a macro)
    fn calls(&self, id: &str) -> Vec<String> {
        let mut out = vec![format!("ui {id}")];
        out.extend(self.places.iter().filter(|p| p.id == id).filter_map(|p| p.run.map(|r| r.trim().to_string())));
        out
    }
}

pub(crate) fn registry() -> &'static Registry {
    static R: OnceLock<Registry> = OnceLock::new();
    R.get_or_init(Registry::build)
}

// ---------------------------------------------------------------- rows of the file

/// one row of ribbon.lua: a button and the command line it runs
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Entry {
    pub tab: String,
    pub group: String,
    pub label: String,
    pub icon: String,
    pub tip: String,
    /// text commands separated by ';': model commands, `ui <id>`, `macro <name>`
    pub run: String,
    pub off: bool,
}

/// the action when the command line is exactly one `ui <id>`
pub(crate) fn single_ui(run: &str) -> Option<&'static Action> {
    let t = run.trim();
    if t.contains(';') {
        return None;
    }
    let id = t.strip_prefix("ui")?.trim();
    match id.is_empty() {
        true => None,
        false => registry().action(id),
    }
}

/// plain ASCII, no control characters, no more than `n` letters
pub(crate) fn clean(s: &str, n: usize) -> String {
    s.chars().map(|c| if (' '..='~').contains(&c) { c } else { '?' }).take(n).collect::<String>().trim().to_string()
}

pub(crate) const MAX_TAB: usize = 20;
pub(crate) const MAX_GROUP: usize = 30;
pub(crate) const MAX_LABEL: usize = 30;
pub(crate) const MAX_TIP: usize = 300;
pub(crate) const MAX_RUN: usize = 300;

/// the rows of a tab stand together, the tabs in the order of their first row
pub(crate) fn normalize(entries: Vec<Entry>) -> Vec<Entry> {
    let mut tabs: Vec<String> = vec![];
    for e in &entries {
        if !tabs.contains(&e.tab) {
            tabs.push(e.tab.clone());
        }
    }
    let mut out = Vec::with_capacity(entries.len());
    for t in &tabs {
        out.extend(entries.iter().filter(|e| &e.tab == t).cloned());
    }
    out
}

fn field(row: &Table, key: &str, max: usize) -> Result<Option<String>, String> {
    match row.get(key) {
        None | Some(Value::Nil) => Ok(None),
        Some(Value::Str(s)) => Ok(Some(clean(s, max)).filter(|s| !s.is_empty())),
        Some(_) => Err(format!("{key} must be a text")),
    }
}

/// the first `ui` word of a command line that names no action
pub(crate) fn unknown_ui(run: &str, reg: &Registry) -> Option<String> {
    for part in run.split(';').map(str::trim) {
        let mut w = part.split_whitespace();
        if w.next() == Some("ui") {
            if let Some(id) = w.next() {
                if reg.action(id).is_none() {
                    return Some(id.to_string());
                }
            }
        }
    }
    None
}

/// a row of the file as an entry, or why it cannot be used
fn entry_of(row: &Table, reg: &Registry) -> Result<Entry, String> {
    let tab = field(row, "tab", MAX_TAB)?.ok_or("no tab")?;
    let group = field(row, "group", MAX_GROUP)?.ok_or("no group")?;
    // a row written for an older version says its commands in the old form
    let (run, notes) = crate::pairs::migrate_run_noted(&field(row, "run", MAX_RUN)?.ok_or("no run")?);
    let label = field(row, "label", MAX_LABEL)?.ok_or("no label")?;
    let icon = field(row, "icon", 20)?;
    let tip = field(row, "tip", MAX_TIP)?;
    if let Some(i) = &icon {
        if !crate::icons::known(i) {
            return Err(format!("unknown icon \"{i}\""));
        }
    }
    if let Some(id) = unknown_ui(&run, reg) {
        return Err(format!("unknown ui action \"{id}\""));
    }
    let action = single_ui(&run);
    let icon = icon.unwrap_or_else(|| action.map_or(RUN_ICON, |a| a.icon).to_string());
    let mut tip = tip.unwrap_or_else(|| action.map_or_else(|| format!("runs: {run}"), |a| a.tip.to_string()));
    if !notes.is_empty() {
        // what the move to the new form could not carry over stays with the button
        tip = format!("{tip}   (moved to the new form: {})", notes.join("; "));
    }
    let off = matches!(row.get("off"), Some(Value::Bool(true)));
    Ok(Entry { tab, group, label, icon, tip, run, off })
}

/// the text of one row, one line
pub(crate) fn row_text(e: &Entry) -> String {
    let mut s = format!(
        "{{ tab = {}, group = {}, label = {}, icon = {}, tip = {}, run = {}",
        luaml::quote(&e.tab),
        luaml::quote(&e.group),
        luaml::quote(&e.label),
        luaml::quote(&e.icon),
        luaml::quote(&e.tip),
        luaml::quote(&e.run)
    );
    if e.off {
        s.push_str(", off = true");
    }
    s.push_str(" },");
    s
}

/// the comment at the top of the file
fn header() -> String {
    let reg = registry();
    let mut s = String::from(
        "\
--[[
  CADaster ribbon: the tabs and the buttons at the top of the window.
  Format: LuaML (Lua syntax as data, nothing is run): https://github.com/darkfrei/LuaML

  One row per line, in the order of the ribbon. The tabs stand in the order of their first
  row, the buttons of a tab in the order of its rows, and a button group ends where the name
  of the group changes. Change this file with a text editor (the program reads it at the
  start) or in the settings window, page Ribbon: that writes this file at once and the ribbon
  changes at once (it writes the rows again, then your own comments in this file are lost).

  EVERY row is a command line: the button runs the text in run. Nothing about a button is
  built into the program that you cannot change here.

  The fields of a row:
    tab     the tab the button stands in; a new name makes a new tab. Required.
    group   the name written under a run of buttons. Required.
    label   the words on the button. Required.
    icon    the picture on the button. One of:
",
    );
    s.push_str(&format!("              {}\n", crate::icons::NAMES.join(" ")));
    s.push_str("              and many more: every name of the built-in set (tree.part, sketch.arc, ...) and of the\n              file icons.lua; each thing has variants <id>.a, <id>.b ... to choose from\n");
    s.push_str(
        "\
    tip     the sentence that is shown under the ribbon while the mouse is on the button.
    run     the command line of the button. Required. Text commands separated by \";\":
              model commands, for example \"bolt size M8 length 30\" or \"copy row Part.1; mirror plane xy row Part.1.1\"
              ui <id>        a built-in function of the interface, for example
                             \"ui combine.mirror\" (the list is below; the command ui alone
                             lists them in the program)
              macro <name>   the commands of the file macros/<name>.txt
            A button whose run is exactly one \"ui <id>\" is lit when that function is
            lit (the active tool, a switch that is on).
    off     off = true hides the button. A visible button has no off field at all.

  A row that cannot be used (an unknown ui id, an unknown icon, no tab, group, label or run,
  a line that cannot be read) is skipped and the program says so once at the start. If
  nothing usable is left, the built-in ribbon is used. A built-in function that no row of
  this file calls (a new one that an update brings) is added at the end of its tab and group,
  and written here, so that an update never loses a button.

  The built-in functions (id: label, default tab and group):
",
    );
    for a in &reg.actions {
        let at = reg.first_place(a.id).map_or(String::new(), |p| format!("  ({} / {})", p.tab, p.group));
        s.push_str(&format!("    {:<18} {}{}\n", a.id, a.label, at));
    }
    s.push_str("]]\n\nribbon = {\n");
    s
}

/// the whole file for these rows
pub(crate) fn text_of(entries: &[Entry]) -> String {
    let mut s = header();
    let mut last: Option<&str> = None;
    for e in entries {
        if last.is_some_and(|t| t != e.tab) {
            s.push('\n');
        }
        last = Some(&e.tab);
        s.push_str("  ");
        s.push_str(&row_text(e));
        s.push('\n');
    }
    s.push_str("}\n");
    s
}

// ---------------------------------------------------------------- reading

/// what reading the file gave
pub(crate) struct Read {
    pub entries: Vec<Entry>,
    /// the rows that were skipped, each with its reason
    pub skipped: Vec<String>,
    /// the actions that were added because no row called them
    pub added: Vec<String>,
    /// the whole file could not be used: why (the built-in layout is taken)
    pub fallback: Option<String>,
    /// the file should be written again (new actions were added to a good file)
    pub rewrite: bool,
}

impl Read {
    /// the one line that tells what happened; empty when all was well
    pub(crate) fn note(&self) -> String {
        let mut parts: Vec<String> = vec![];
        if !self.skipped.is_empty() {
            let shown: Vec<&str> = self.skipped.iter().take(6).map(|s| s.as_str()).collect();
            let more = if self.skipped.len() > 6 { format!(" and {} more", self.skipped.len() - 6) } else { String::new() };
            parts.push(format!("skipped {}{}", shown.join(", "), more));
        }
        if let Some(why) = &self.fallback {
            parts.push(why.clone());
        }
        let bad = !parts.is_empty();
        if !self.added.is_empty() {
            let what = format!("new buttons added at the end of their tab and group{}: {}", if self.rewrite { " and written to the file" } else { "" }, self.added.join(", "));
            parts.push(what);
        }
        match (parts.is_empty(), bad) {
            (true, _) => String::new(),
            (false, true) => format!("! {FILE}: {}", parts.join("; ")),
            (false, false) => format!("{FILE}: {}", parts.join("; ")),
        }
    }
}

// the rows of a file that was read as a whole: (name of the row, the row or why not)
type Rows = Vec<(String, Result<Table, String>)>;

// when the file cannot be read as a whole: the lines that look like a row, one by one
fn rows_by_line(text: &str) -> Rows {
    let mut out: Rows = vec![];
    let mut in_comment = false;
    for (n, line) in text.lines().enumerate() {
        let t = line.trim();
        if in_comment {
            if t.contains("]]") {
                in_comment = false;
            }
            continue;
        }
        if let Some(at) = t.find("--[[") {
            if !t[at..].contains("]]") {
                in_comment = true;
            }
            continue;
        }
        if !t.starts_with('{') {
            continue;
        }
        let body = t.trim_end_matches(',').trim();
        let name = format!("line {}", n + 1);
        let row = luaml::read(&format!("r = {body}")).map_err(|e| e.replace("line 1: ", "")).and_then(|r| r.table("r").cloned().ok_or(String::from("not a table")));
        out.push((name, row));
    }
    out
}

pub(crate) fn read(text: &str, reg: &Registry) -> Read {
    let mut r = Read { entries: vec![], skipped: vec![], added: vec![], fallback: None, rewrite: false };
    let mut whole = true;
    let rows: Rows = match luaml::read(text) {
        Ok(root) => match root.table("ribbon") {
            Some(t) => t
                .list
                .iter()
                .enumerate()
                .map(|(n, v)| match v {
                    Value::Table(row) => (format!("row {}", n + 1), Ok(row.clone())),
                    _ => (format!("row {}", n + 1), Err(String::from("not a table"))),
                })
                .collect(),
            None => {
                r.fallback = Some(String::from("the table ribbon = { ... } is missing, the built-in ribbon is used"));
                r.entries = reg.default_entries();
                return r;
            }
        },
        Err(e) => {
            whole = false;
            r.fallback = Some(format!("the file cannot be read as a whole ({e}); its good lines are used"));
            rows_by_line(text)
        }
    };
    // the command lines of all rows, also of those that are skipped
    let mut lines: Vec<String> = vec![];
    for (name, row) in rows {
        let row = match row {
            Ok(row) => row,
            Err(e) => {
                r.skipped.push(format!("{name} ({e})"));
                continue;
            }
        };
        if let Some(run) = row.text("run") {
            lines.extend(run.split(';').map(|p| p.split_whitespace().collect::<Vec<_>>().join(" ")));
        }
        match entry_of(&row, reg) {
            Ok(e) => r.entries.push(e),
            Err(why) => r.skipped.push(format!("{name} ({why})")),
        }
    }
    if r.entries.is_empty() {
        let was = r.fallback.take();
        r.fallback = Some(match was {
            Some(w) => format!("{w}; no usable row is left, the built-in ribbon is used"),
            None => String::from("no usable row is left, the built-in ribbon is used"),
        });
        r.entries = reg.default_entries();
        return r;
    }
    r.entries = normalize(std::mem::take(&mut r.entries));
    // a function that no row calls comes back at the end of its default tab and group
    for a in &reg.actions {
        if reg.calls(a.id).iter().any(|c| lines.contains(c)) {
            continue;
        }
        let Some(place) = reg.first_place(a.id) else { continue };
        let Some(e) = reg.entry_of(place) else { continue };
        let (tab, group) = (place.tab, place.group);
        let at = r
            .entries
            .iter()
            .rposition(|o| o.tab == tab && o.group == group)
            .or_else(|| r.entries.iter().rposition(|o| o.tab == tab))
            .map_or(r.entries.len(), |p| p + 1);
        r.entries.insert(at, e);
        r.added.push(format!("{} ({tab} / {group})", a.id));
    }
    r.rewrite = whole && !r.added.is_empty();
    r
}

// ---------------------------------------------------------------- the layout

/// a button as the window draws it
pub(crate) struct Shown {
    pub group: String,
    pub label: String,
    pub icon: String,
    pub key: char,
    pub on: bool,
    pub tip: String,
}

struct Row {
    tab: usize,
    group: String,
    label: String,
    icon: String,
    tip: String,
    key: char,
    /// the action when the row runs exactly one `ui <id>`: it decides lit, and the cone filter
    action: Option<&'static Action>,
    /// the command line, for a row that is not a single `ui` (it runs when its private key comes)
    run: Option<String>,
}

/// the tabs and the buttons that are shown (rows that are off are not here)
pub(crate) struct Layout {
    pub tabs: Vec<String>,
    rows: Vec<Row>,
}

impl Layout {
    fn build(entries: &[Entry], reg: &'static Registry) -> Layout {
        let mut tabs: Vec<String> = vec![];
        let mut rows: Vec<Row> = vec![];
        let mut runs = 0usize;
        for e in entries {
            let action = single_ui(&e.run);
            // every row with a command line of its own gets a key char, also when it is off, so
            // that the chars stay the same when a row is switched
            let key = match action {
                Some(a) => a.key,
                None => {
                    runs += 1;
                    char::from_u32(RUN_KEY_FROM + (runs - 1).min(RUN_KEYS - 1) as u32).unwrap_or('\0')
                }
            };
            if e.off {
                continue;
            }
            let tab = match tabs.iter().position(|t| *t == e.tab) {
                Some(p) => p,
                None => {
                    tabs.push(e.tab.clone());
                    tabs.len() - 1
                }
            };
            rows.push(Row {
                tab,
                group: e.group.clone(),
                label: e.label.clone(),
                icon: e.icon.clone(),
                tip: e.tip.clone(),
                key,
                action,
                run: action.is_none().then(|| e.run.clone()),
            });
        }
        if rows.is_empty() {
            return Layout::build(&reg.default_entries(), reg);
        }
        Layout { tabs, rows }
    }

    /// the command line of a button by its key char
    pub(crate) fn command_of(&self, c: char) -> Option<&str> {
        self.rows.iter().find(|r| r.run.is_some() && r.key == c).and_then(|r| r.run.as_deref())
    }
}

/// the picture of a button that names no icon and runs no single action
pub(crate) const RUN_ICON: &str = "cube";

/// the ribbon of the program: the rows of the file and what is built from them
pub(crate) struct State {
    pub entries: Vec<Entry>,
    pub layout: Layout,
    /// tabs the person added in the settings window that have no button yet (not kept in the file)
    pub extra_tabs: Vec<String>,
}

impl Default for State {
    fn default() -> State {
        let mut s = State { entries: vec![], layout: Layout { tabs: vec![], rows: vec![] }, extra_tabs: vec![] };
        s.set(registry().default_entries());
        s
    }
}

impl State {
    pub(crate) fn set(&mut self, entries: Vec<Entry>) {
        self.entries = normalize(entries);
        self.layout = Layout::build(&self.entries, registry());
    }

    /// the buttons of a tab, as paint.rs draws them
    pub(crate) fn shown(&self, app: &App, tab: usize) -> Vec<Shown> {
        let mut out = vec![];
        for r in self.layout.rows.iter().filter(|r| r.tab == tab) {
            if let Some(a) = r.action {
                if a.cones && !crate::model::CONES {
                    continue;
                }
            }
            let on = r.action.and_then(|a| a.lit).is_some_and(|f| f(app));
            out.push(Shown { group: r.group.clone(), label: r.label.clone(), icon: r.icon.clone(), key: r.key, on, tip: r.tip.clone() });
        }
        out
    }
}

// ---------------------------------------------------------------- files, keys

fn path_of(app: &App) -> std::path::PathBuf {
    crate::places::ribbon_file(&app.folder())
}

fn add_note(app: &mut App, note: String) {
    if note.is_empty() {
        return;
    }
    app.note = if app.note.is_empty() { note } else { format!("{} | {note}", app.note) };
}

/// reads settings/ribbon.lua (writes it with the default rows when it is not there) and takes
/// the ribbon from it; writes the default macros that the macros folder lacks. Called at the
/// start of the window and by the script word files.
pub(crate) fn load_files(app: &mut App) {
    let path = path_of(app);
    let reg = registry();
    crate::macros::write_defaults(&app.folder());
    match std::fs::read_to_string(&path) {
        Ok(text) => {
            let r = read(&text, reg);
            if r.rewrite {
                if let Err(e) = std::fs::write(&path, text_of(&r.entries)) {
                    let note = format!("! {FILE} not written: {e}");
                    add_note(app, note);
                }
            }
            let note = r.note();
            app.ribbon.set(r.entries);
            add_note(app, note);
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            app.ribbon.set(reg.default_entries());
            if let Err(e) = std::fs::write(&path, text_of(&app.ribbon.entries)) {
                let note = format!("! {FILE} not written: {e}");
                add_note(app, note);
            }
        }
        Err(e) => {
            app.ribbon.set(reg.default_entries());
            add_note(app, format!("! {FILE} cannot be read: {e}; the built-in ribbon is used"));
        }
    }
    keep_tab(app, None);
}

/// the open tab stays the same one by its name when the tabs change; None: only keep it in range
fn keep_tab(app: &mut App, name: Option<String>) {
    let tabs = &app.ribbon.layout.tabs;
    app.tab = match name.and_then(|n| tabs.iter().position(|t| *t == n)) {
        Some(p) => p,
        None => app.tab.min(tabs.len().saturating_sub(1)),
    };
}

/// a change of the rows: written to the file (when this run uses files) and taken at once.
/// When the file cannot be written nothing changes.
pub(crate) fn change(app: &mut App, entries: Vec<Entry>) -> Result<(), String> {
    let entries = normalize(entries);
    if entries.is_empty() {
        return Err(String::from("the ribbon cannot be empty"));
    }
    if app.swin.files {
        std::fs::write(path_of(app), text_of(&entries)).map_err(|e| format!("{FILE} could not be written: {e}"))?;
    }
    let name = app.ribbon.layout.tabs.get(app.tab).cloned();
    app.ribbon.set(entries);
    keep_tab(app, name);
    Ok(())
}

/// a button with a command line of its own was pressed: runs its commands. False: not such a key.
pub(crate) fn run_key(app: &mut App, c: char) -> bool {
    let Some(cmd) = app.ribbon.layout.command_of(c).map(str::to_string) else { return false };
    for part in cmd.split(';').map(str::trim).filter(|p| !p.is_empty()) {
        if !app.run(part) {
            break;
        }
    }
    true
}

#[cfg(test)]
mod tests;
