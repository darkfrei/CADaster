// the ribbon (the tabs and buttons at the top of the window) comes from a SET file: one of
// settings/ribbons/<name>.lua (the setting view.ribbon names the one shown; ribbon_sets.rs
// lists, switches and writes the sets). This file holds:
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

/// the name of the file of the old layout (settings/ribbon.lua, now settings/ribbons/default.lua)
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
    pub lit: Option<&'static (dyn Fn(&App) -> bool + Send + Sync)>,
    /// the add-on that registered it (None: the core)
    pub addon: Option<&'static str>,
    /// can it be used now; Err: why not (the button is dimmed, a click writes the reason).
    /// Only where the answer is cheap and certain; None: always usable
    pub usable: Option<fn(&App) -> Result<(), &'static str>>,
}

impl Action {
    pub(crate) fn new(id: &'static str, label: &'static str, icon: &'static str, key: char, tip: &'static str) -> Action {
        Action { id, label, icon, key, tip, cones: false, lit: None, addon: None, usable: None }
    }

    pub(crate) fn usable(mut self, f: fn(&App) -> Result<(), &'static str>) -> Action {
        self.usable = Some(f);
        self
    }

    /// why the action cannot be used now (None: it can)
    pub(crate) fn why_not(&self, app: &App) -> Option<&'static str> {
        self.usable.and_then(|f| f(app).err())
    }

    pub(crate) fn lit(mut self, f: impl Fn(&App) -> bool + Send + Sync + 'static) -> Action {
        self.lit = Some(Box::leak(Box::new(f)));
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
    /// the add-on that placed it (None: the core)
    pub addon: Option<&'static str>,
    /// a small button, three in a column (else a large one)
    pub small: bool,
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
        self.places.push(Place { tab, group, id, run: None, own: None, addon: None, small: false });
    }

    /// a default row that runs `ui <id>`, as a small button: for tabs with more buttons than the window is wide
    pub(crate) fn place_small(&mut self, tab: &'static str, group: &'static str, id: &'static str) {
        self.places.push(Place { tab, group, id, run: None, own: None, addon: None, small: true });
    }

    /// a default row with the look of an action that runs something else (a macro)
    pub(crate) fn place_run(&mut self, tab: &'static str, group: &'static str, id: &'static str, run: &'static str) {
        self.places.push(Place { tab, group, id, run: Some(run), own: None, addon: None, small: false });
    }

    pub(crate) fn place_run_small(&mut self, tab: &'static str, group: &'static str, id: &'static str, run: &'static str) {
        self.places.push(Place { tab, group, id, run: Some(run), own: None, addon: None, small: true });
    }

    /// a default row that belongs to no action
    pub(crate) fn place_own(&mut self, tab: &'static str, group: &'static str, label: &'static str, icon: &'static str, tip: &'static str, run: &'static str) {
        self.places.push(Place { tab, group, id: "", run: Some(run), own: Some((label, icon, tip)), addon: None, small: false });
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
        // every add-on registers its own; what it adds is marked as its own
        for addon in crate::addons::ADDONS.iter().copied() {
            let (a, p) = (r.actions.len(), r.places.len());
            (addon.register)(&mut r);
            r.actions[a..].iter_mut().for_each(|x| x.addon = Some(addon.name));
            r.places[p..].iter_mut().for_each(|x| x.addon = Some(addon.name));
        }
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
        let menu = crate::ribbon_core::default_menu(&run, p.tab, p.group);
        Some(Entry { tab: p.tab.to_string(), group: p.group.to_string(), label: label.to_string(), icon: icon.to_string(), tip: tip.to_string(), run, menu, size: if p.small { Size::Row } else { Size::Large }, ..Default::default() })
    }

    /// the default ribbon of the core as rows (an add-on puts in its own rows: ribbon_addons.rs)
    pub(crate) fn default_entries(&self) -> Vec<Entry> {
        self.entries_of(None)
    }

    /// the default rows an add-on placed
    pub(crate) fn addon_entries(&self, name: &str) -> Vec<Entry> {
        self.entries_of(Some(name))
    }

    fn entries_of(&self, owner: Option<&str>) -> Vec<Entry> {
        let order = self.tab_order();
        let mut rows: Vec<(usize, Entry)> = vec![];
        for p in self.places.iter().filter(|p| p.addon == owner) {
            let Some(e) = self.entry_of(p) else { continue };
            let at = order.iter().position(|t| *t == p.tab).unwrap_or(order.len());
            rows.push((at, e));
        }
        rows.sort_by_key(|r| r.0);
        rows.into_iter().map(|r| r.1).collect()
    }

    /// the first default place of an action
    pub(crate) fn first_place(&self, id: &str) -> Option<&Place> {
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

/// one row of a set file: a button and the command line it runs
#[derive(Clone, Debug, PartialEq, Default)]
pub(crate) struct Entry {
    pub tab: String,
    pub group: String,
    pub label: String,
    pub icon: String,
    pub tip: String,
    /// text commands separated by ';': model commands, `ui <id>`, `macro <name>`
    pub run: String,
    pub off: bool,
    /// how large the button is drawn
    pub size: Size,
    /// a button of a function that is not built yet: drawn dimmed, a click only says so
    pub soon: bool,
    /// the lines of the corner menu (the same tool with other input, or tools that did not
    /// fit): rows without tab and group of their own; empty: no corner arrow
    pub menu: Vec<Entry>,
    /// level = "main": a third-height row that stays when the ribbon shows less (full-height
    /// buttons always stay)
    pub main: bool,
}

impl Entry {
    /// a row "... More": a menu and no command of its own (a click anywhere opens the list)
    pub(crate) fn is_more(&self) -> bool {
        !self.soon && self.run.trim().is_empty() && !self.menu.is_empty()
    }
}

/// the size of a button: two parameters, the height (the full height of the ribbon or one
/// third of it) and whether the label is shown
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub(crate) enum Size {
    /// full height, the label under the icon (the buttons of before)
    #[default]
    Large,
    /// full height, no label: the icon fills the button
    Tall,
    /// one third of the height, the label beside the icon; three stand in one column
    Row,
    /// one third of the height, no label; three stand in one column
    Icon,
}

impl Size {
    /// the word of 0.0.43 (size = "large" | "row" | "icon"); still read, no longer written
    pub(crate) fn word(self) -> &'static str {
        match self {
            Size::Large => "large",
            Size::Tall => "tall",
            Size::Row => "row",
            Size::Icon => "icon",
        }
    }

    pub(crate) fn of(word: &str) -> Option<Size> {
        [Size::Large, Size::Row, Size::Icon].into_iter().find(|s| s.word() == word)
    }

    /// the label is shown
    pub(crate) fn label(self) -> bool {
        matches!(self, Size::Large | Size::Row)
    }

    /// the button takes the full height of the ribbon
    pub(crate) fn full(self) -> bool {
        matches!(self, Size::Large | Size::Tall)
    }

    pub(crate) fn of_parts(label: bool, full: bool) -> Size {
        match (full, label) {
            (true, true) => Size::Large,
            (true, false) => Size::Tall,
            (false, true) => Size::Row,
            (false, false) => Size::Icon,
        }
    }

    /// how the settings window names it
    pub(crate) fn describe(self) -> String {
        format!("{} height, {}", if self.full() { "full" } else { "third" }, if self.label() { "label" } else { "no label" })
    }
}

/// how the names of the groups are written
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub(crate) enum Captions {
    /// under the buttons, on the ribbon itself (as before)
    #[default]
    Plain,
    /// in a strip of their own under the buttons, the groups parted by lines
    Strip,
    /// not at all
    None,
}

impl Captions {
    pub(crate) fn word(self) -> &'static str {
        match self {
            Captions::Plain => "plain",
            Captions::Strip => "strip",
            Captions::None => "none",
        }
    }

    fn of(word: &str) -> Option<Captions> {
        [Captions::Plain, Captions::Strip, Captions::None].into_iter().find(|s| s.word() == word)
    }
}

/// what a set file says beside its rows
#[derive(Clone, Debug, PartialEq, Default)]
pub(crate) struct SetLook {
    pub captions: Captions,
    /// the height of the ribbon (tabs and buttons) in pixels; None: the setting layout.ribbon_height
    pub height: Option<f64>,
    /// group_corners = true: every group has a corner box at the right end of its caption that
    /// opens the list of all its tools (a group may say corner = false in `groups`)
    pub corners: bool,
    /// what the set says about single groups (`groups = { ... }`)
    pub groups: Vec<GroupList>,
}

/// a line of `groups = { ... }`: a group (of one tab, or of every tab when tab is left out)
/// with its own extra lines for the list of its corner, or without a corner
#[derive(Clone, Debug, PartialEq, Default)]
pub(crate) struct GroupList {
    /// empty: the group of this name in every tab
    pub tab: String,
    pub group: String,
    /// corner = false: this group has no corner
    pub no_corner: bool,
    /// lines that only the list of the corner shows (after the tools of the group)
    pub menu: Vec<Entry>,
}

impl SetLook {
    /// does this group of this tab have a corner
    pub(crate) fn corner_of(&self, tab: &str, group: &str) -> bool {
        self.corners && self.captions != Captions::None && !self.groups.iter().any(|g| g.no_corner && g.group == group && (g.tab.is_empty() || g.tab == tab))
    }

    /// the extra lines of the corner list of a group
    pub(crate) fn extra_of(&self, tab: &str, group: &str) -> Vec<Entry> {
        self.groups.iter().filter(|g| g.group == group && (g.tab.is_empty() || g.tab == tab)).flat_map(|g| g.menu.iter().cloned()).collect()
    }

    /// a set laid out in the close style of the set direct (captions in a strip): smaller gaps
    /// between groups, less room around labels, tabs as wide as their names
    pub(crate) fn compact(&self) -> bool {
        self.captions == Captions::Strip
    }
}

/// the smallest and the largest height a set may ask for
pub(crate) const HEIGHTS: (f64, f64) = (60.0, 240.0);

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

/// the most lines a corner menu may have
pub(crate) const MAX_MENU: usize = 24;

/// the size of a row: the words of 0.0.44 (show_label = true|false, height = "full"|"third") over
/// the word of 0.0.43 (size = "large" | "row" | "icon")
fn size_of(row: &Table) -> Result<Size, String> {
    let old = match field(row, "size", 10)? {
        None => Size::Large,
        Some(w) => Size::of(&w).ok_or("size must be large, row or icon")?,
    };
    let full = match field(row, "height", 10)? {
        None => old.full(),
        Some(w) if w == "full" => true,
        Some(w) if w == "third" => false,
        Some(_) => return Err(String::from("height must be \"full\" or \"third\"")),
    };
    // `label` is the text of the button, so the switch has a name of its own
    let label = match row.get("show_label") {
        None | Some(Value::Nil) => old.label(),
        Some(Value::Bool(b)) => *b,
        Some(_) => return Err(String::from("show_label must be true or false")),
    };
    Ok(Size::of_parts(label, full))
}

/// the lines of the corner menu of a row
fn menu_of(row: &Table, reg: &Registry, tab: &str, group: &str) -> Result<Vec<Entry>, String> {
    let Some(t) = row.get("menu") else { return Ok(vec![]) };
    let Value::Table(t) = t else { return Err(String::from("menu must be a table of rows")) };
    let mut out = vec![];
    for (n, v) in t.list.iter().enumerate() {
        let Value::Table(line) = v else { return Err(format!("menu line {} is not a table", n + 1)) };
        let mut e = entry_fields(line, reg, tab.to_string(), group.to_string()).map_err(|why| format!("menu line {}: {why}", n + 1))?;
        e.size = Size::Row;
        out.push(e);
    }
    if out.len() > MAX_MENU {
        return Err(format!("a menu may have {MAX_MENU} lines at most"));
    }
    Ok(out)
}

/// a row of the file as an entry, or why it cannot be used
pub(crate) fn entry_of(row: &Table, reg: &Registry) -> Result<Entry, String> {
    let tab = field(row, "tab", MAX_TAB)?.ok_or("no tab")?;
    let group = field(row, "group", MAX_GROUP)?.ok_or("no group")?;
    let mut e = entry_fields(row, reg, tab.clone(), group.clone())?;
    e.size = size_of(row)?;
    e.menu = menu_of(row, reg, &tab, &group)?;
    for line in &mut e.menu {
        crate::ribbon_core::renew_picture(&e.run, line);
    }
    e.main = match field(row, "level", 10)? {
        None => false,
        Some(w) if w == "main" => true,
        Some(_) => return Err(String::from("level must be \"main\" (or left out)")),
    };
    if e.run.is_empty() && !e.soon && e.menu.is_empty() {
        return Err(String::from("no run"));
    }
    if e.run.is_empty() && !e.soon && e.tip == MORE_TIP_MARK {
        e.tip = String::from("more tools: a click opens the list");
    }
    Ok(e)
}

// the tip a row "More" gets when its file names none (replaced in entry_of)
const MORE_TIP_MARK: &str = "\u{1}more";

/// tips of buttons as older versions wrote them into the files of the sets, wrong by now: a row
/// that still has one shows the tip of its button today
const OLD_TIPS: [&str; 6] = [
    "save the active part alone (its sketches and what is made of them; a sketch without a body too) under a name into the folder parts",
    "write the selected part (or the active one) as a STEP file next to the program",
    "write the selected part (or the active one) as an STL file for printing, next to the program; threaded standard parts get their real thread (settings: stl.*)",
    "round chamfer: the circle sketched on a flat face is the edge of a cone, everything outside it is cut away (or right click a face: Round chamfer)",
    "click an edge (the angle between its two faces), or two things: faces, edges, lines of the open sketch; or three corners, the vertex second (command angle)",
    "every edge face of the active sheet part with its angle to the main surface; those that are not exactly 90 degrees (command angle edgefaces)",
];

/// labels of the button that is the cone cut since 0.0.66, as files of before have them
const OLD_CONE_LABELS: [&str; 2] = ["Round chamfer (cone)", "Round chamfer"];

/// the fields a row and a line of a menu share: label, icon, tip, run, soon, off
fn entry_fields(row: &Table, reg: &Registry, tab: String, group: String) -> Result<Entry, String> {
    let soon = matches!(row.get("soon"), Some(Value::Bool(true)));
    let size = Size::Large;
    // a row written for an older version says its commands in the old form; a button that is
    // not built yet needs no command line
    // a row "More" has a menu and no command of its own (entry_of checks that it has the menu)
    let more = matches!(row.get("menu"), Some(Value::Table(_)));
    let run = match (field(row, "run", MAX_RUN)?, soon) {
        (Some(r), _) => r,
        (None, true) => String::new(),
        (None, false) if more => String::new(),
        (None, false) => return Err(String::from("no run")),
    };
    let (run, notes) = crate::pairs::migrate_run_noted(&run);
    let mut label = field(row, "label", MAX_LABEL)?.ok_or("no label")?;
    if OLD_CONE_LABELS.contains(&label.as_str()) && run.trim() == format!("ui {}", crate::pairs::OLD_ACTION.1) {
        label = String::from("Cone cut");
    }
    // as long as a name of icons.lua may be (sketch.chamfer_corner has 21 letters)
    let icon = field(row, "icon", 40)?;
    let tip = field(row, "tip", MAX_TIP)?.filter(|t| !OLD_TIPS.contains(&t.as_str()));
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
    let mut tip = tip.unwrap_or_else(|| match soon {
        true => String::from("not built yet"),
        false if run.is_empty() => String::from(MORE_TIP_MARK),
        false => action.map_or_else(|| format!("runs: {run}"), |a| a.tip.to_string()),
    });
    if !notes.is_empty() {
        // what the move to the new form could not carry over stays with the button
        tip = format!("{tip}   (moved to the new form: {})", notes.join("; "));
    }
    let off = matches!(row.get("off"), Some(Value::Bool(true)));
    Ok(Entry { tab, group, label, icon, tip, run, off, size, soon, menu: vec![], main: false })
}

/// the text of one row, one line
pub(crate) fn row_text(e: &Entry) -> String {
    let mut s = format!("{{ {}", fields_text(e, true));
    if !e.size.full() {
        s.push_str(", height = \"third\"");
    }
    if !e.size.label() {
        s.push_str(", show_label = false");
    }
    if e.main {
        s.push_str(", level = \"main\"");
    }
    if e.off {
        s.push_str(", off = true");
    }
    if !e.menu.is_empty() {
        let lines: Vec<String> = e.menu.iter().map(|m| format!("{{ {} }}", fields_text(m, false))).collect();
        s.push_str(&format!(", menu = {{ {} }}", lines.join(", ")));
    }
    s.push_str(" },");
    s
}

// tab and group (when asked for), label, icon, tip, run and soon of a row or a menu line
fn fields_text(e: &Entry, place: bool) -> String {
    let mut s = String::new();
    if place {
        s.push_str(&format!("tab = {}, group = {}, ", luaml::quote(&e.tab), luaml::quote(&e.group)));
    }
    s.push_str(&format!("label = {}, icon = {}, tip = {}", luaml::quote(&e.label), luaml::quote(&e.icon), luaml::quote(&e.tip)));
    // a row not built yet and a row "More" need no command line
    if !(e.run.is_empty() && (e.soon || !e.menu.is_empty())) {
        s.push_str(&format!(", run = {}", luaml::quote(&e.run)));
    }
    if e.soon {
        s.push_str(", soon = true");
    }
    s
}

/// the comment at the top of the file
fn header() -> String {
    let reg = registry();
    let mut s = String::from(
        "\
--[[
  CADaster ribbon set: the tabs and the buttons at the top of the window.
  Format: LuaML (Lua syntax as data, nothing is run): https://github.com/darkfrei/LuaML

  Every file *.lua in the folder settings/ribbons is a set; the setting view.ribbon names the
  one that is shown (the list at the right end of the tabs, the command ribbon set <name>).
  Copy a file under a new name to make a set of your own.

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
              model commands, for example \"bolt size M8 length 30\" or \"copy row Part.1; mirror plane xy row Part.2\"
              ui <id>        a built-in function of the interface, for example
                             \"ui combine.mirror\" (the list is below; the command ui alone
                             lists them in the program)
              macro <name>   the commands of the file macros/<name>.txt
            A button whose run is exactly one \"ui <id>\" is lit when that function is
            lit (the active tool, a switch that is on).
    off     off = true hides the button. A visible button has no off field at all.
    height  \"full\" (the full height of the ribbon: the default) or \"third\" (one third of
            it). In a group the rows stand in their order: a full button takes a column of
            its own, third buttons that follow each other stand three in a column.
    show_label  true (the default) or false: the label is written on the button (under the
            icon of a full button, beside the icon of a third one) or not. The icon takes all
            the room that is left. (The word size = \"large\" | \"row\" | \"icon\" of 0.0.43
            is still read: large = full with label, row = third with label, icon = third
            without label; the file is written with the new words.)
    soon    soon = true: a function that is not built yet. The button is drawn dimmed and a
            click only says so; it needs no run.
    menu    the corner menu: a small arrow at the bottom right corner of the button (at the
            right end of a third button) opens a list of more lines; a click on the rest of
            the button runs the button itself. Each line has the fields label, icon, tip,
            run and soon of a row (no tab, no group), for example
              menu = { { label = \"Cut\", icon = \"model.extrude_cut\", run = \"ui combine.cut\" },
                       { label = \"Twist\", icon = \"model.extrude_twist\", soon = true } }
            The same tool with other input, or tools that did not fit into the group.
            A row with a menu and no run is a row \"More\": a click anywhere on it opens
            the list (label it More, icon common.more).
    level   level = \"main\": the row stays when the ribbon shows less (ribbon less on, the
            button Less); full-height buttons always stay, other rows only with this word.

  Beside the table ribbon a set may say (left out: as written here)
    captions = \"plain\"   the names of the groups under the buttons; \"strip\": in a strip of
                         their own with lines between the groups; \"none\": no names
    height = 104         the height of the ribbon, tabs included, in pixels (60 to 240);
                         left out: the setting layout.ribbon_height
    group_corners = true every group gets a small box with an arrow at the right end of its
                         name; a click opens the list of ALL tools of the group: its rows,
                         every line of their menus and the extra lines of groups below
    groups = { { tab = \"Modeling\", group = \"Draw\", menu = { { label = \"Polygon\",
                 run = \"ui sketch.polygon\" } } }, { group = \"Utilities\", corner = false } }
                         lines for single groups (tab left out: the group of that name in every
                         tab): menu = extra lines of the list of its corner, corner = false: no
                         corner for this group

  A row that cannot be used (an unknown ui id, an unknown icon, no tab, group, label or run,
  a line that cannot be read) is skipped and the program says so once at the start. If
  nothing usable is left, the built-in rows of the set are used. In the set default only: a
  built-in function that no row of this file calls (a new one that an update brings) is added
  at the end of its tab and group, and written here, so that an update never loses a button.

  The built-in functions (id: label, default tab and group):
",
    );
    for a in &reg.actions {
        let at = reg.first_place(a.id).map_or(String::new(), |p| format!("  ({} / {})", p.tab, p.group));
        s.push_str(&format!("    {:<18} {}{}\n", a.id, a.label, at));
    }
    s.push_str("]]\n\n");
    s
}

/// the whole file for these rows (with the look of the default set)
pub(crate) fn text_of(entries: &[Entry]) -> String {
    text_with(entries, &SetLook::default())
}

/// the text of the words beside the rows: captions, height, group_corners, groups
pub(crate) fn look_text(look: &SetLook) -> String {
    let mut s = String::new();
    if look.captions != Captions::Plain {
        s.push_str(&format!("captions = {}\n", luaml::quote(look.captions.word())));
    }
    if let Some(h) = look.height {
        s.push_str(&format!("height = {}\n", h.round()));
    }
    if look.corners {
        s.push_str("group_corners = true\n");
    }
    if !look.groups.is_empty() {
        s.push_str("groups = {\n");
        for g in &look.groups {
            let mut line = String::from("  { ");
            if !g.tab.is_empty() {
                line.push_str(&format!("tab = {}, ", luaml::quote(&g.tab)));
            }
            line.push_str(&format!("group = {}", luaml::quote(&g.group)));
            if g.no_corner {
                line.push_str(", corner = false");
            }
            if !g.menu.is_empty() {
                let lines: Vec<String> = g.menu.iter().map(|m| format!("{{ {} }}", fields_text(m, false))).collect();
                line.push_str(&format!(", menu = {{ {} }}", lines.join(", ")));
            }
            line.push_str(" },\n");
            s.push_str(&line);
        }
        s.push_str("}\n");
    }
    s
}

/// the whole file for these rows and this look
pub(crate) fn text_with(entries: &[Entry], look: &SetLook) -> String {
    let mut s = header();
    s.push_str(&look_text(look));
    s.push_str("ribbon = {\n");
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
    /// captions and height of the set
    pub look: SetLook,
    /// the name of the file in the note
    pub file: String,
    /// a kept file of a built-in set made from an older built-in layout: the line that says so
    pub newer: Option<String>,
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
        if let Some(n) = &self.newer {
            parts.insert(0, n.clone());
        }
        if !self.added.is_empty() {
            let what = format!("new buttons added at the end of their tab and group{}: {}", if self.rewrite { " and written to the file" } else { "" }, self.added.join(", "));
            parts.push(what);
        }
        match (parts.is_empty(), bad) {
            (true, _) => String::new(),
            (false, true) => format!("! {}: {}", self.file, parts.join("; ")),
            (false, false) => format!("{}: {}", self.file, parts.join("; ")),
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

/// reads the text of the set default (the file of before)
pub(crate) fn read(text: &str, reg: &Registry) -> Read {
    read_with(text, reg, &reg.default_entries(), SetLook::default(), true, FILE)
}

/// the look a file asks for; what cannot be used is said in `skipped`
fn look_of(root: &luaml::Table, skipped: &mut Vec<String>) -> SetLook {
    let mut look = SetLook::default();
    match root.get("captions") {
        None | Some(Value::Nil) => {}
        Some(Value::Str(w)) if Captions::of(w.trim()).is_some() => look.captions = Captions::of(w.trim()).unwrap_or_default(),
        Some(_) => skipped.push(String::from("captions (must be \"plain\", \"strip\" or \"none\")")),
    }
    match root.get("height") {
        None | Some(Value::Nil) => {}
        Some(Value::Num(h)) if h.is_finite() && (HEIGHTS.0..=HEIGHTS.1).contains(h) => look.height = Some(h.round()),
        Some(_) => skipped.push(format!("height (must be a number from {} to {})", HEIGHTS.0, HEIGHTS.1)),
    }
    match root.get("group_corners") {
        None | Some(Value::Nil) => {}
        Some(Value::Bool(b)) => look.corners = *b,
        Some(_) => skipped.push(String::from("group_corners (must be true or false)")),
    }
    match root.get("groups") {
        None | Some(Value::Nil) => {}
        Some(Value::Table(t)) => {
            for (n, v) in t.list.iter().enumerate() {
                match group_list(v) {
                    Ok(g) => look.groups.push(g),
                    Err(why) => skipped.push(format!("groups line {} ({why})", n + 1)),
                }
            }
        }
        Some(_) => skipped.push(String::from("groups (must be a table of lines)")),
    }
    look
}

// a line of `groups = { ... }`
fn group_list(v: &Value) -> Result<GroupList, String> {
    let Value::Table(row) = v else { return Err(String::from("not a table")) };
    let tab = field(row, "tab", MAX_TAB)?.unwrap_or_default();
    let group = field(row, "group", MAX_GROUP)?.ok_or("no group")?;
    let no_corner = match row.get("corner") {
        None | Some(Value::Nil) => false,
        Some(Value::Bool(b)) => !*b,
        Some(_) => return Err(String::from("corner must be true or false")),
    };
    let menu = menu_of(row, registry(), &tab, &group)?;
    Ok(GroupList { tab, group, no_corner, menu })
}

/// reads the text of a set file. `builtin`/`builtin_look`: what is used when nothing usable is
/// left; `append`: a built-in function that no row calls is added (the set default only)
pub(crate) fn read_with(text: &str, reg: &Registry, builtin: &[Entry], builtin_look: SetLook, append: bool, file: &str) -> Read {
    read_owned(text, reg, builtin, builtin_look, append, file, None)
}

/// the same for the rows of a set file (owner None) or of the file of an add-on: `append` adds
/// only the actions of that owner
pub(crate) fn read_owned(text: &str, reg: &Registry, builtin: &[Entry], builtin_look: SetLook, append: bool, file: &str, owner: Option<&str>) -> Read {
    let mut r = Read { entries: vec![], skipped: vec![], added: vec![], fallback: None, rewrite: false, look: SetLook::default(), file: file.to_string(), newer: None };
    let mut whole = true;
    let rows: Rows = match luaml::read(text) {
        Ok(root) => match root.table("ribbon") {
            Some(t) => {
                r.look = look_of(&root, &mut r.skipped);
                t
                .list
                .iter()
                .enumerate()
                .map(|(n, v)| match v {
                    Value::Table(row) => (format!("row {}", n + 1), Ok(row.clone())),
                    _ => (format!("row {}", n + 1), Err(String::from("not a table"))),
                })
                .collect()
            }
            None => {
                r.fallback = Some(String::from("the table ribbon = { ... } is missing, the built-in ribbon is used"));
                r.entries = builtin.to_vec();
                r.look = builtin_look;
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
        // a function that a line of a corner menu calls is called too
        for m in row.table("menu").map(|t| t.list.clone()).unwrap_or_default() {
            if let Value::Table(m) = m {
                if let Some(run) = m.text("run") {
                    lines.extend(run.split(';').map(|p| p.split_whitespace().collect::<Vec<_>>().join(" ")));
                }
            }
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
        r.entries = builtin.to_vec();
        r.look = builtin_look;
        return r;
    }
    r.entries = normalize(std::mem::take(&mut r.entries));
    // a function that no row calls comes back at the end of its default tab and group (only in
    // the set default: in a set of another layout it would spoil the layout)
    for a in reg.actions.iter().filter(|a| append && a.addon == owner) {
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
    /// the action when the row runs exactly one `ui <id>` (two actions may share a key)
    pub id: Option<&'static str>,
    pub group: String,
    pub label: String,
    pub icon: String,
    pub key: char,
    pub on: bool,
    pub tip: String,
    pub size: Size,
    pub soon: bool,
    /// the lines of the corner menu (empty: no arrow)
    pub menu: Vec<Entry>,
    /// a row "More": a click anywhere on it opens its list
    pub more: bool,
    /// it cannot be used now: why (dimmed; a click writes the reason)
    pub why: Option<&'static str>,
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
    size: Size,
    /// not built yet: a click only says so
    soon: bool,
    menu: Vec<Entry>,
    main: bool,
    more: bool,
}

impl Row {
    /// the row as a line of a list (the list of the corner of its group)
    fn line(&self) -> Entry {
        let run = match self.action {
            Some(a) => format!("ui {}", a.id),
            None => self.run.clone().unwrap_or_default(),
        };
        Entry { label: self.label.clone(), icon: self.icon.clone(), tip: self.tip.clone(), run, soon: self.soon, size: Size::Row, ..Default::default() }
    }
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
            // a button that is not built yet does nothing of its own: it gets a private key
            let action = if e.soon { None } else { single_ui(&e.run) };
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
                size: e.size,
                soon: e.soon,
                menu: e.menu.clone(),
                main: e.main,
                more: e.is_more(),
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

    /// the label of a button that is not built yet, by its key char
    pub(crate) fn soon_of(&self, c: char) -> Option<&str> {
        self.rows.iter().find(|r| r.soon && r.key == c).map(|r| r.label.as_str())
    }
}

/// the picture of a button that names no icon and runs no single action
pub(crate) const RUN_ICON: &str = "cube";

/// the ribbon of the program: the rows of the set file and what is built from them
pub(crate) struct State {
    /// the name of the set that is shown
    pub name: String,
    pub entries: Vec<Entry>,
    pub look: SetLook,
    pub layout: Layout,
    /// tabs the person added in the settings window that have no button yet (not kept in the file)
    pub extra_tabs: Vec<String>,
}

impl Default for State {
    fn default() -> State {
        let mut s = State { name: String::from(crate::ribbon_sets::DEFAULT), entries: vec![], look: SetLook::default(), layout: Layout { tabs: vec![], rows: vec![] }, extra_tabs: vec![] };
        s.set(registry().default_entries());
        s
    }
}

impl State {
    /// another set: its name, rows and look
    pub(crate) fn show(&mut self, name: &str, entries: Vec<Entry>, look: SetLook) {
        self.name = name.to_string();
        self.look = look;
        self.extra_tabs.clear();
        self.set(entries);
    }

    pub(crate) fn set(&mut self, entries: Vec<Entry>) {
        self.entries = normalize(entries);
        self.layout = Layout::build(&self.entries, registry());
    }

    /// the command line of a row that is not a single `ui`, by its private key
    pub(crate) fn run_of(&self, key: char) -> Option<String> {
        self.layout.rows.iter().find(|r| r.key == key).and_then(|r| r.run.clone())
    }

    /// the buttons of a tab, as paint.rs draws them (with Less on only the main ones)
    pub(crate) fn shown(&self, app: &App, tab: usize) -> Vec<Shown> {
        let less = app.ribbon_less();
        let mut out = vec![];
        for r in self.layout.rows.iter().filter(|r| r.tab == tab) {
            if let Some(a) = r.action {
                if a.cones && !crate::model::CONES {
                    continue;
                }
            }
            if less && !(r.size.full() || r.main) {
                continue;
            }
            let on = r.action.and_then(|a| a.lit).is_some_and(|f| f(app));
            let why = if r.soon { None } else { r.action.and_then(|a| a.why_not(app)) };
            let (label, icon) = crate::ribbon_more::face_of(app, r.action, &r.label, &r.icon);
            out.push(Shown { id: r.action.map(|a| a.id), group: r.group.clone(), label, icon, key: r.key, on, tip: r.tip.clone(), size: r.size, soon: r.soon, menu: r.menu.clone(), more: r.more, why });
        }
        out
    }

    /// every tool of a group of a tab, for the list of its corner: each row (also those that
    /// Less hides), then the lines of its menu, then the extra lines the set gives the group.
    /// A line that is the same as one before it (same command, or same label when it is not
    /// built yet) is left out; a row "More" itself is no line, its menu is
    pub(crate) fn group_lines(&self, tab: usize, group: &str) -> Vec<Entry> {
        let mut out: Vec<Entry> = vec![];
        let mut push = |l: Entry| {
            let same = |o: &Entry| match l.soon || l.run.is_empty() {
                true => o.soon == l.soon && o.label == l.label && o.icon == l.icon && o.run == l.run,
                false => o.run == l.run,
            };
            if !out.iter().any(same) {
                out.push(l);
            }
        };
        for r in self.layout.rows.iter().filter(|r| r.tab == tab && r.group == group) {
            if let Some(a) = r.action {
                if a.cones && !crate::model::CONES {
                    continue;
                }
            }
            if !r.more {
                push(r.line());
            }
            for m in &r.menu {
                push(m.clone());
            }
        }
        let tab_name = self.layout.tabs.get(tab).map_or("", |t| t.as_str());
        for m in self.look.extra_of(tab_name, group) {
            push(m);
        }
        out
    }
}

// ---------------------------------------------------------------- files, keys

pub(crate) fn add_note(app: &mut App, note: String) {
    if note.is_empty() {
        return;
    }
    app.note = if app.note.is_empty() { note } else { format!("{} | {note}", app.note) };
}

/// writes the default macros that the macros folder lacks and the files of the built-in sets
/// that are missing, then shows the set the setting view.ribbon names. Called at the start of
/// the window and by the script word files.
pub(crate) fn load_files(app: &mut App) {
    crate::macros::write_defaults(&app.folder());
    crate::ribbon_sets::load_files(app);
    keep_tab(app, None);
}

/// the open tab stays the same one by its name when the tabs change; None: only keep it in range
pub(crate) fn keep_tab(app: &mut App, name: Option<String>) {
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
        // the core rows to the set file, the rows of each add-on to its own file
        crate::ribbon_addons::write(app, &entries)?;
    }
    let name = app.ribbon.layout.tabs.get(app.tab).cloned();
    app.ribbon.set(entries);
    keep_tab(app, name);
    Ok(())
}

/// the text of a line of a corner menu in the list
pub(crate) fn menu_item(line: &Entry) -> String {
    match line.soon {
        true => format!("{} (not built yet)", line.label),
        false => line.label.clone(),
    }
}

/// a line of a corner menu was chosen: a line that is not built yet says so, else its command
/// line runs (stops at the first command that is refused). False: refused or not built
pub(crate) fn run_line(app: &mut App, line: &Entry) -> bool {
    if line.soon {
        app.note = format!("{}: not built yet", line.label);
        return false;
    }
    if let Some(why) = line_why(app, line) {
        app.note = format!("{}: {why}", line.label);
        return false;
    }
    for part in line.run.split(';').map(str::trim).filter(|p| !p.is_empty()) {
        if !app.run_typed(part) {
            return false;
        }
    }
    true
}

/// a line that runs exactly one `ui <id>` whose action cannot be used now: why
pub(crate) fn line_why(app: &App, line: &Entry) -> Option<&'static str> {
    if line.soon {
        return None;
    }
    single_ui(&line.run).and_then(|a| a.why_not(app))
}

/// a button with a command line of its own was pressed: runs its commands. False: not such a key.
pub(crate) fn run_key(app: &mut App, c: char) -> bool {
    if let Some(label) = app.ribbon.layout.soon_of(c).map(str::to_string) {
        app.note = format!("{label}: not built yet");
        return true;
    }
    let Some(cmd) = app.ribbon.layout.command_of(c).map(str::to_string) else { return false };
    for part in cmd.split(';').map(str::trim).filter(|p| !p.is_empty()) {
        if !app.run_typed(part) {
            break;
        }
    }
    true
}

#[cfg(test)]
mod tests;
#[cfg(test)]
mod sets_tests;
#[cfg(test)]
mod menu_tests;
#[cfg(test)]
mod direct_tests;
#[cfg(test)]
mod reach_tests;
