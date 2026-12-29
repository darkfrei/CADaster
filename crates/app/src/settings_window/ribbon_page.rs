// the page "Ribbon" of the settings window: the tabs of the ribbon at the left, the rows of the
// chosen tab at the right (a check box switches a row on or off, a click selects it), buttons
// to move the selected row, to change its label, group or tab, to add a button with a command
// of the person's own, to add a tab, to remove such a button and to reset all.
// The page shows and edits the ribbon SET that is shown (settings/ribbons/<name>.lua); the button
// Other set opens the list of the sets (the same list as the one at the right end of the tabs).
// Every change is written to the file of the set at once and the ribbon changes at once
// (ribbon::change).
// The page is a child of settings_window.rs: it uses its geometry and its message line.
use super::{inside, say, Geo};
use crate::app::App;
use crate::ribbon::{self, Entry};
use crate::letters::{fit, wide};
use crate::view::Canvas;

/// the width of the list of tabs
#[allow(dead_code)]
const TABS_W: f64 = crate::gui_numbers::default::window::ribbon_tabs;
const FORM_FIELDS: [&str; 4] = ["tab *", "group *", "label *", "command *"];
#[allow(dead_code)]
const PER_ROW: usize = crate::gui_numbers::default::window::ribbon_icons as usize;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Typing {
    Label,
    Group,
    Icon,
    Tip,
    Command,
    ToTab,
    NewTab,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Btn {
    Up,
    Down,
    Label,
    Icon,
    Tip,
    Command,
    Group,
    ToTab,
    Remove,
    AddCommand,
    AddTab,
    Reset,
    Set,
    ShowLabel,
    Height,
    Addons,
    /// the chooser "tabs that do not fit" (setting view.ribbon_tab_rows), in a line of its own
    TabRows,
}

impl Btn {
    fn name(self, confirm: bool) -> &'static str {
        match self {
            Btn::Up => "Up",
            Btn::Down => "Down",
            Btn::Label => "Label",
            Btn::Icon => "Icon",
            Btn::Tip => "Tip",
            Btn::Command => "Command",
            Btn::Group => "Group",
            Btn::ToTab => "To tab",
            Btn::Remove => "Remove",
            Btn::AddCommand => "Add button",
            Btn::AddTab => "Add tab",
            Btn::Reset if confirm => "Really reset?",
            Btn::Reset => "Reset",
            Btn::Set => "Other set",
            Btn::ShowLabel => "Show label",
            Btn::Height => "Height",
            Btn::Addons => "Add-ons",
            Btn::TabRows => "Tabs that do not fit:",
        }
    }
}

/// the form of a new button with a command
struct Form {
    /// tab, group, label, command
    values: [String; 4],
    icon: usize,
    focus: usize,
}

#[derive(Default)]
pub struct Page {
    /// the chosen tab (by name; a name that is gone means the first tab)
    tab: String,
    /// the selected row: its place in app.ribbon.entries
    sel: Option<usize>,
    top: usize,
    typing: Option<(Typing, String)>,
    form: Option<Form>,
    /// Reset was clicked once
    confirm: bool,
}

// ---------------------------------------------------------------- what the page shows

/// the tabs: those of the rows in order, then the empty ones the person added
fn tabs(app: &App) -> Vec<String> {
    let mut out: Vec<String> = vec![];
    for e in &app.ribbon.entries {
        if !out.contains(&e.tab) {
            out.push(e.tab.clone());
        }
    }
    for t in &app.ribbon.extra_tabs {
        if !out.contains(t) {
            out.push(t.clone());
        }
    }
    out
}

/// the chosen tab: its name is kept when it still exists
fn tab_name(app: &App) -> String {
    let all = tabs(app);
    match all.contains(&app.swin.ribbon.tab) {
        true => app.swin.ribbon.tab.clone(),
        false => all.first().cloned().unwrap_or_default(),
    }
}

/// the places of the rows of the chosen tab in app.ribbon.entries
fn rows(app: &App) -> Vec<usize> {
    let t = tab_name(app);
    app.ribbon.entries.iter().enumerate().filter(|(_, e)| e.tab == t).map(|(i, _)| i).collect()
}

fn label_of(e: &Entry) -> String {
    e.label.clone()
}

/// the command line, after the size when it is not the large one and a mark when not built yet
fn what_of(e: &Entry) -> String {
    let mut out = String::new();
    if e.size != ribbon::Size::Large {
        out.push_str(&format!("[{}] ", e.size.describe()));
    }
    if !e.menu.is_empty() {
        out.push_str(&format!("[menu: {}] ", e.menu.len()));
    }
    if e.soon {
        out.push_str("[not built yet] ");
    }
    out + &e.run
}

/// the selected row switches one of its two parameters: the label shown or not, the full
/// height or one third
fn switch_size(app: &mut App, label: bool) {
    let Some(i) = selected(app) else { return say(app, String::from("! select a row first (click it)")) };
    let mut v = app.ribbon.entries.clone();
    let s = v[i].size;
    v[i].size = match label {
        true => ribbon::Size::of_parts(!s.label(), s.full()),
        false => ribbon::Size::of_parts(s.label(), !s.full()),
    };
    let msg = format!("{}: {} now", v[i].label, v[i].size.describe());
    apply(app, v, msg);
}

/// the list of the page: the rows of the tab, then (when there are macros) a heading and the macros
fn macro_lines(app: &App) -> Vec<String> {
    let all = crate::macros::list(app);
    if all.is_empty() {
        return vec![];
    }
    let mut out = vec![String::from("macros (text files in the folder macros; a row runs one with: macro <name>)")];
    out.extend(all.into_iter().map(|(n, c)| format!("{n:<18} {c}")));
    out
}

fn shown_rows(_app: &App, g: &Geo) -> usize {
    ((g.y + g.h - 22.0 - g.area_y) / g.row).floor().max(1.0) as usize
}

// ---------------------------------------------------------------- where things stand

fn list_x(g: &Geo) -> f64 {
    g.x + g.pane + 8.0 + gn!(window.ribbon_tabs) + 8.0
}

/// the buttons: two lines under the title; the first line has the ones for the selected row
fn buttons(g: &Geo, confirm: bool) -> Vec<(Btn, (f64, f64, f64, f64))> {
    let x0 = g.x + g.pane + 8.0;
    let mut out = vec![];
    for (line, set) in [
        (0.0, vec![Btn::Up, Btn::Down, Btn::Label, Btn::Icon, Btn::Tip, Btn::Command, Btn::ShowLabel, Btn::Height]),
        (g.row + 4.0, vec![Btn::Group, Btn::ToTab, Btn::Remove, Btn::AddCommand, Btn::AddTab, Btn::Reset, Btn::Set, Btn::Addons]),
    ] {
        let mut x = x0;
        for b in set {
            let w = wide(b.name(confirm)).ceil() + 16.0;
            out.push((b, (x, g.tool_y + line, w, g.row)));
            x += w + 6.0;
        }
    }
    let x = x0 + wide(Btn::TabRows.name(false)).ceil() + 8.0;
    out.push((Btn::TabRows, (x, g.tool_y + 2.0 * (g.row + 4.0), gn!(window.ribbon_tabs), g.row)));
    out
}

fn form_buttons(g: &Geo) -> [(f64, f64, f64, f64); 2] {
    super::form_buttons(g)
}

fn box_x(g: &Geo) -> f64 {
    g.x + g.pane + 8.0 + 88.0
}

fn box_w() -> f64 {
    320.0
}

fn grid_y(g: &Geo) -> f64 {
    g.area_y + FORM_FIELDS.len() as f64 * g.row + 22.0
}

fn icon_cell(g: &Geo, k: usize) -> (f64, f64, f64, f64) {
    (g.x + g.pane + 8.0 + (k % gn!(window.ribbon_icons, usize)) as f64 * 30.0, grid_y(g) + (k / gn!(window.ribbon_icons, usize)) as f64 * 30.0, 28.0, 28.0)
}

// ---------------------------------------------------------------- changes

/// takes new rows: written and shown at once; the message says what happened
fn apply(app: &mut App, entries: Vec<Entry>, done: String) -> bool {
    match ribbon::change(app, entries) {
        Ok(()) => {
            let at = if app.swin.files { format!("; written to {}", crate::ribbon_sets::file_name(&app.ribbon.name)) } else { String::new() };
            say(app, format!("{done}{at}"));
            true
        }
        Err(e) => {
            say(app, format!("! {e}"));
            false
        }
    }
}

fn selected(app: &App) -> Option<usize> {
    app.swin.ribbon.sel.filter(|i| *i < app.ribbon.entries.len())
}

/// the effective name of a tab or a group for the message line
fn switch_off(app: &mut App, i: usize) {
    let mut v = app.ribbon.entries.clone();
    let Some(e) = v.get_mut(i) else { return };
    e.off = !e.off;
    let word = if e.off { "switched off (hidden)" } else { "switched on" };
    let msg = format!("{} {word}", label_of(e));
    if e.off && v.iter().all(|e| e.off) {
        return say(app, String::from("! at least one button must stay on (else the built-in ribbon is shown)"));
    }
    apply(app, v, msg);
}

fn move_row(app: &mut App, up: bool) {
    let Some(i) = selected(app) else { return say(app, String::from("! select a row first (click it)")) };
    let mut v = app.ribbon.entries.clone();
    let tab = v[i].tab.clone();
    let j = match up {
        true if i > 0 && v[i - 1].tab == tab => i - 1,
        false if i + 1 < v.len() && v[i + 1].tab == tab => i + 1,
        _ => return say(app, format!("the row is already the {} of its tab", if up { "first" } else { "last" })),
    };
    let msg;
    if v[j].group == v[i].group {
        v.swap(i, j);
        app.swin.ribbon.sel = Some(j);
        msg = format!("row moved {}", if up { "up" } else { "down" });
    } else {
        // over the border of a group: the row joins the group of its neighbour
        v[i].group = v[j].group.clone();
        msg = format!("row moved over the border into the group {}", v[j].group);
    }
    apply(app, v, msg);
}

fn begin(app: &mut App, what: Typing) {
    let start = match (what, selected(app)) {
        (Typing::Label, Some(i)) => label_of(&app.ribbon.entries[i]),
        (Typing::Group, Some(i)) => app.ribbon.entries[i].group.clone(),
        (Typing::Icon, Some(i)) => app.ribbon.entries[i].icon.clone(),
        (Typing::Tip, Some(i)) => app.ribbon.entries[i].tip.clone(),
        (Typing::Command, Some(i)) => app.ribbon.entries[i].run.clone(),
        (Typing::ToTab | Typing::NewTab, _) => String::new(),
        (_, None) => return say(app, String::from("! select a row first (click it)")),
    };
    let prompt = match what {
        Typing::Label => "label (the words on the button)",
        Typing::Group => "group",
        Typing::Icon => "picture (one of the names in the Add button form)",
        Typing::Tip => "tip (the sentence under the ribbon)",
        Typing::Command => "command line (commands separated by ;, ui <id>, macro <name>)",
        Typing::ToTab => "move the row to the tab (a new name makes a new tab)",
        Typing::NewTab => "name of the new tab",
    };
    app.swin.ribbon.typing = Some((what, start));
    say(app, format!("{prompt}: type, Enter accepts, Esc cancels"));
}

fn commit(app: &mut App, what: Typing, text: String) {
    match what {
        Typing::NewTab => {
            let name = ribbon::clean(&text, ribbon::MAX_TAB);
            if name.is_empty() || tabs(app).contains(&name) {
                return say(app, String::from("! a new tab needs a name that is not used yet"));
            }
            app.ribbon.extra_tabs.push(name.clone());
            app.swin.ribbon.tab = name.clone();
            app.swin.ribbon.sel = None;
            say(app, format!("tab {name} added: it is kept when it gets a button (Add button, or To tab on a row)"));
        }
        Typing::Label | Typing::Group | Typing::Icon | Typing::Tip | Typing::Command => {
            let Some(i) = selected(app) else { return };
            let mut v = app.ribbon.entries.clone();
            let msg;
            match what {
                Typing::Group => {
                    let t = ribbon::clean(&text, ribbon::MAX_GROUP);
                    if t.is_empty() {
                        return say(app, String::from("! the group needs a name"));
                    }
                    msg = format!("group is {t} now");
                    v[i].group = t;
                }
                Typing::Label => {
                    let t = ribbon::clean(&text, ribbon::MAX_LABEL);
                    if t.is_empty() {
                        return say(app, String::from("! a button needs a label"));
                    }
                    msg = format!("label is {t} now");
                    v[i].label = t;
                }
                Typing::Icon => {
                    let t = text.trim().to_string();
                    if !crate::icons::known(&t) {
                        return say(app, format!("! no picture {t}: {}", crate::icons::NAMES.join(" ")));
                    }
                    msg = format!("picture is {t} now");
                    v[i].icon = t;
                }
                Typing::Tip => {
                    let t = ribbon::clean(&text, ribbon::MAX_TIP);
                    v[i].tip = if t.is_empty() { format!("runs: {}", v[i].run) } else { t };
                    msg = String::from("tip changed");
                }
                _ => {
                    let t = ribbon::clean(&text, ribbon::MAX_RUN);
                    if t.is_empty() {
                        return say(app, String::from("! a button needs a command line"));
                    }
                    if let Some(id) = ribbon::unknown_ui(&t, ribbon::registry()) {
                        return say(app, format!("! there is no ui function {id} (the command ui alone lists them)"));
                    }
                    msg = String::from("command line changed");
                    v[i].run = t;
                }
            }
            apply(app, v, msg);
        }
        Typing::ToTab => {
            let name = ribbon::clean(&text, 20);
            let Some(i) = selected(app) else { return };
            if name.is_empty() {
                return say(app, String::from("! the tab needs a name"));
            }
            let mut v = app.ribbon.entries.clone();
            let e = v.remove(i);
            if v.is_empty() {
                return say(app, String::from("! the last row cannot leave"));
            }
            let at = v.iter().rposition(|o| o.tab == name).map_or(v.len(), |p| p + 1);
            let mut e = e;
            e.tab = name.clone();
            v.insert(at, e);
            if apply(app, v, format!("row moved to the tab {name}")) {
                app.ribbon.extra_tabs.retain(|t| *t != name);
                app.swin.ribbon.tab = name;
                app.swin.ribbon.sel = Some(at);
            }
        }
    }
}

fn remove(app: &mut App) {
    let Some(i) = selected(app) else { return say(app, String::from("! select a row first (click it)")) };
    if app.ribbon.name == crate::ribbon_sets::DEFAULT && ribbon::single_ui(&app.ribbon.entries[i].run).is_some() {
        return say(app, String::from("! a button of a built-in function is only switched off (the check box): an update would add it again"));
    }
    let mut v = app.ribbon.entries.clone();
    v.remove(i);
    if v.is_empty() {
        return say(app, String::from("! the last row cannot be removed"));
    }
    if apply(app, v, String::from("button removed")) {
        app.swin.ribbon.sel = None;
    }
}

fn reset(app: &mut App) {
    if !app.swin.ribbon.confirm {
        app.swin.ribbon.confirm = true;
        return say(app, String::from("click Reset once more to go back to the built-in rows of this set (Esc cancels)"));
    }
    app.swin.ribbon.confirm = false;
    // a set of the person's own goes back to the rows of the set default
    let (rows, look) = crate::ribbon_sets::builtin(&app.ribbon.name).or_else(|| crate::ribbon_sets::builtin(crate::ribbon_sets::DEFAULT)).unwrap_or_default();
    let rows = crate::ribbon_addons::builtin_merged(app, &app.ribbon.name.clone(), rows);
    let was = std::mem::replace(&mut app.ribbon.look, look);
    if !apply(app, rows, String::from("the built-in rows are back")) {
        app.ribbon.look = was;
    } else {
        app.ribbon.extra_tabs.clear();
        app.swin.ribbon.sel = None;
        app.swin.ribbon.tab = String::new();
        app.swin.ribbon.top = 0;
    }
}

fn open_form(app: &mut App) {
    let tab = tab_name(app);
    let group = selected(app).map_or(String::from("Mine"), |i| app.ribbon.entries[i].group.clone());
    let icon = crate::icons::NAMES.iter().position(|n| *n == ribbon::RUN_ICON).unwrap_or(0);
    app.swin.ribbon.form = Some(Form { values: [tab, group, String::new(), String::new()], icon, focus: 2 });
    say(app, String::from("new button with a command: type the values (* = required), pick a picture, Tab goes on, Enter adds, Esc cancels"));
}

fn submit_form(app: &mut App) {
    let Some(f) = app.swin.ribbon.form.take() else { return };
    let [tab, group, label, cmd] = &f.values;
    let missing = FORM_FIELDS.iter().zip(f.values.iter()).position(|(_, v)| ribbon::clean(v, 300).is_empty());
    if let Some(at) = missing {
        say(app, format!("! {} is required", FORM_FIELDS[at].trim_end_matches(" *")));
        app.swin.ribbon.form = Some(Form { focus: at, ..f });
        return;
    }
    let run = ribbon::clean(cmd, ribbon::MAX_RUN);
    if let Some(id) = ribbon::unknown_ui(&run, ribbon::registry()) {
        say(app, format!("! there is no ui function {id} (the command ui alone lists them)"));
        app.swin.ribbon.form = Some(Form { focus: 3, ..f });
        return;
    }
    let e = Entry {
        tab: ribbon::clean(tab, ribbon::MAX_TAB),
        group: ribbon::clean(group, ribbon::MAX_GROUP),
        label: ribbon::clean(label, ribbon::MAX_LABEL),
        icon: crate::icons::NAMES[f.icon.min(crate::icons::NAMES.len() - 1)].to_string(),
        tip: format!("runs: {run}"),
        run,
        off: false,
        size: ribbon::Size::Large,
        menu: vec![],
        soon: false,
        main: false,
    };
    let mut v = app.ribbon.entries.clone();
    let at = v
        .iter()
        .rposition(|o| o.tab == e.tab && o.group == e.group)
        .or_else(|| v.iter().rposition(|o| o.tab == e.tab))
        .map_or(v.len(), |p| p + 1);
    let name = e.tab.clone();
    let shown = e.label.clone();
    v.insert(at, e);
    if apply(app, v, format!("button {shown} added to the tab {name}")) {
        app.ribbon.extra_tabs.retain(|t| *t != name);
        app.swin.ribbon.tab = name;
        app.swin.ribbon.sel = Some(at);
    } else {
        app.swin.ribbon.form = Some(f);
    }
}

// ---------------------------------------------------------------- input

/// a text is being typed on this page
pub(super) fn typing(app: &App) -> bool {
    app.swin.ribbon.typing.is_some() || app.swin.ribbon.form.is_some()
}

/// a key; true when the page used it (a typed text, the form, a question)
pub(super) fn key(app: &mut App, c: char) -> bool {
    if let Some((what, mut text)) = app.swin.ribbon.typing.take() {
        match c {
            '\n' => commit(app, what, text),
            '\x1b' => say(app, String::from("cancelled")),
            _ => {
                match c {
                    '\x08' => {
                        text.pop();
                    }
                    c if (' '..='~').contains(&c) && text.len() < 300 => text.push(c),
                    _ => {}
                }
                app.swin.ribbon.typing = Some((what, text));
            }
        }
        return true;
    }
    if app.swin.ribbon.form.is_some() {
        match c {
            '\n' => submit_form(app),
            '\x1b' => {
                app.swin.ribbon.form = None;
                say(app, String::from("cancelled"));
            }
            _ => {
                if let Some(f) = &mut app.swin.ribbon.form {
                    match c {
                        '\t' => f.focus = (f.focus + 1) % f.values.len(),
                        '\x08' => {
                            f.values[f.focus].pop();
                        }
                        c if (' '..='~').contains(&c) && f.values[f.focus].len() < 200 => f.values[f.focus].push(c),
                        _ => {}
                    }
                }
            }
        }
        return true;
    }
    if app.swin.ribbon.confirm {
        app.swin.ribbon.confirm = false;
        if c == '\x1b' {
            say(app, String::from("cancelled"));
            return true;
        }
    }
    false
}

pub(super) fn wheel(app: &mut App, notches: f64) {
    let g = super::geo(app, &app.swin);
    let most = (rows(app).len() + macro_lines(app).len()).saturating_sub(shown_rows(app, &g));
    app.swin.ribbon.top = (app.swin.ribbon.top as f64 - notches * 3.0).clamp(0.0, most as f64) as usize;
}

pub(super) fn press(app: &mut App, sx: f64, sy: f64) {
    let g = super::geo(app, &app.swin);
    let was_confirm = app.swin.ribbon.confirm;
    app.swin.ribbon.confirm = false;
    // while a text is typed the mouse waits
    if app.swin.ribbon.typing.is_some() {
        return;
    }
    if app.swin.ribbon.form.is_some() {
        let [ok, cancel] = form_buttons(&g);
        if inside(sx, sy, ok) {
            return submit_form(app);
        }
        if inside(sx, sy, cancel) {
            app.swin.ribbon.form = None;
            return say(app, String::from("cancelled"));
        }
        let n = ((sy - g.area_y) / g.row).floor();
        let count = FORM_FIELDS.len();
        if n >= 0.0 && (n as usize) < count && sx >= box_x(&g) - 2.0 {
            if let Some(f) = &mut app.swin.ribbon.form {
                f.focus = n as usize;
            }
        }
        for k in 0..crate::icons::NAMES.len() {
            if inside(sx, sy, icon_cell(&g, k)) {
                if let Some(f) = &mut app.swin.ribbon.form {
                    f.icon = k;
                }
            }
        }
        return;
    }
    for (b, r) in buttons(&g, was_confirm) {
        if !inside(sx, sy, r) {
            continue;
        }
        return match b {
            Btn::Up => move_row(app, true),
            Btn::Down => move_row(app, false),
            Btn::Label => begin(app, Typing::Label),
            Btn::Icon => begin(app, Typing::Icon),
            Btn::Tip => begin(app, Typing::Tip),
            Btn::Command => begin(app, Typing::Command),
            Btn::Group => begin(app, Typing::Group),
            Btn::ToTab => begin(app, Typing::ToTab),
            Btn::Remove => remove(app),
            Btn::AddCommand => open_form(app),
            Btn::AddTab => begin(app, Typing::NewTab),
            Btn::Reset => {
                app.swin.ribbon.confirm = was_confirm;
                reset(app)
            }
            Btn::ShowLabel => switch_size(app, true),
            Btn::Height => switch_size(app, false),
            Btn::Addons => {
                let lines = crate::addons::switch_lines(app);
                app.popup_open_w("addons", lines, Some(260.0));
                say(app, String::from("a click on an add-on switches it on or off (setting addons.<name>; its tab, buttons and commands follow at once)"));
            }
            Btn::TabRows => {
                let words = crate::ribbon_rows::TAB_ROWS.iter().map(|w| w.to_string()).collect();
                app.popup_open_under("tab_rows", words, Some(r.2), r.0, r.1 + r.3);
            }
            Btn::Set => {
                let names = crate::ribbon_sets::names(app);
                app.popup_open_w("ribbon", names, Some(200.0));
            }
        };
    }
    let n = ((sy - g.area_y) / g.row).floor();
    if n < 0.0 || n as usize >= shown_rows(app, &g) {
        return;
    }
    // the list of tabs
    if sx >= g.x + g.pane + 8.0 && sx < g.x + g.pane + 8.0 + gn!(window.ribbon_tabs) {
        if let Some(t) = tabs(app).get(n as usize).cloned() {
            app.swin.ribbon.tab = t;
            app.swin.ribbon.sel = None;
            app.swin.ribbon.top = 0;
        }
        return;
    }
    // the rows of the tab
    if sx >= list_x(&g) {
        let list = rows(app);
        let Some(&i) = list.get(app.swin.ribbon.top + n as usize) else { return };
        if sx < list_x(&g) + 20.0 {
            switch_off(app, i);
        }
        app.swin.ribbon.sel = Some(i);
    }
}

// ---------------------------------------------------------------- the picture

pub(super) fn paint(app: &App, c: &mut Canvas, g: &Geo) {
    let p = &app.swin.ribbon;
    let col = |n: &str| app.set.color(&format!("colors.{n}"));
    let (text, dim, hidden, tree) = (col("text"), col("text_dim"), col("text_hidden"), col("tree"));
    let clip = |s: &str, n: usize| -> String { s.chars().take(n).collect() };
    let (mx, my) = app.mouse;
    let rx = g.x + g.pane + 8.0;
    let side = |x: f64| g.x + g.w - x - 8.0;
    // the form of a new button
    if let Some(f) = &p.form {
        let [ok, cancel] = form_buttons(g);
        app.plate(c, ok, "Add", true, true);
        app.plate(c, cancel, "Cancel", false, true);
        c.letters(rx as isize + 170, g.tool_y as isize + 2, fit("new button with a command   (* = required)", side(rx + 170.0)), text);
        for (n, name) in FORM_FIELDS.iter().enumerate() {
            let y = g.area_y + n as f64 * g.row;
            c.letters(rx as isize, y as isize + 2, name, text);
            app.field(c, (box_x(g) - 2.0, y, box_w() + 4.0, g.row - 1.0), &f.values[n], n == f.focus, text);
        }
        c.letters(rx as isize, (grid_y(g) - 18.0) as isize, &format!("picture: {}", crate::icons::NAMES[f.icon.min(crate::icons::NAMES.len() - 1)]), text);
        for (k, name) in crate::icons::NAMES.iter().enumerate() {
            let r = icon_cell(g, k);
            app.plate(c, r, "", k == f.icon, true);
            crate::icons::draw(c, name, r.0 + 2.0, r.1 + 2.0, if k == f.icon { col("text_on") } else { col("icon") });
        }
        return;
    }
    // the buttons, or the text that is being typed
    if let Some((what, typed)) = &p.typing {
        let name = match what {
            Typing::Label => "label",
            Typing::Group => "group",
            Typing::Icon => "icon",
            Typing::Tip => "tip",
            Typing::Command => "command",
            Typing::ToTab => "to tab",
            Typing::NewTab => "new tab",
        };
        c.letters(rx as isize, g.tool_y as isize + 2, &format!("{name}:"), text);
        let bx = rx + 80.0;
        app.field(c, (bx - 2.0, g.tool_y - 1.0, box_w() + 4.0, g.row), typed, true, text);
    } else {
        let all = buttons(g, p.confirm);
        for (b, r) in all.iter().filter(|(b, _)| *b != Btn::TabRows) {
            let ask = *b == Btn::Reset && p.confirm;
            app.plate(c, *r, b.name(p.confirm), ask, true);
            if ask {
                app.frame_mark(c, *r);
            }
        }
        // the set this page edits
        if let Some((_, r)) = all.iter().find(|b| b.0 == Btn::Height) {
            let x = r.0 + r.2 + 10.0;
            let words = format!("set: {} ({})", app.ribbon.name, crate::ribbon_sets::file_name(&app.ribbon.name));
            c.letters(x as isize, r.1 as isize + 2, fit(&words, side(x)), dim);
        }
    }
    // how tabs that do not fit behave
    for (_, r) in buttons(g, p.confirm).iter().filter(|(b, _)| *b == Btn::TabRows) {
        c.letters(rx as isize, App::line_in(*r), Btn::TabRows.name(false), text);
        app.chooser(c, *r, app.set.s("view.ribbon_tab_rows"), false);
    }
    // the tabs
    let deep = shown_rows(app, g) as f64 * g.row + 4.0;
    app.sunk_in(c, (rx - 4.0, g.area_y - 3.0, gn!(window.ribbon_tabs) + 6.0, deep), tree);
    app.sunk_in(c, (list_x(g) - 4.0, g.area_y - 3.0, g.x + g.w - list_x(g) - 1.0, deep), tree);
    let chosen = tab_name(app);
    let all = tabs(app);
    for (n, t) in all.iter().enumerate().take(shown_rows(app, g)) {
        let y = g.area_y + n as f64 * g.row;
        if *t == chosen || inside(mx, my, (rx, y, gn!(window.ribbon_tabs), g.row)) {
            app.row_bar(c, (rx - 2.0, y, gn!(window.ribbon_tabs) + 2.0, g.row - 1.0), *t == chosen, tree);
        }
        let empty = !app.ribbon.entries.iter().any(|e| e.tab == *t);
        c.letters(rx as isize + 2, y as isize + 2, fit(t, gn!(window.ribbon_tabs) - 4.0), if empty { hidden } else { text });
    }
    // the rows of the chosen tab
    let lx = list_x(g);
    let list = rows(app);
    let macs = macro_lines(app);
    let total = list.len() + macs.len();
    for n in 0..shown_rows(app, g) {
        let idx = p.top + n;
        let y = g.area_y + n as f64 * g.row;
        if idx >= list.len() {
            let Some(m) = macs.get(idx - list.len()) else { break };
            c.letters_columns(lx, y as isize + 1, m, side(lx + 8.0), if idx == list.len() { dim } else { text });
            continue;
        }
        let i = list[idx];
        let e = &app.ribbon.entries[i];
        if p.sel == Some(i) || inside(mx, my, (lx, y, g.x + g.w - lx - 8.0, g.row)) {
            app.row_bar(c, (lx - 2.0, y, g.x + g.w - lx - 14.0, g.row - 1.0), p.sel == Some(i), tree);
        }
        app.tick(c, lx + 1.0, y + 2.0, !e.off, true);
        let line = format!("{:<14} {:<16} {}", clip(&e.group, 14), clip(&label_of(e), 16), what_of(e));
        c.letters_columns(lx + 22.0, y as isize + 1, &line, side(lx + 30.0), if e.off { hidden } else { text });
    }
    if list.is_empty() {
        c.letters(lx as isize, g.area_y as isize + 2, "no button in this tab yet", hidden);
    }
    // the slider
    if total > shown_rows(app, g) {
        let seen = shown_rows(app, g) as f64;
        app.scroll_bar(c, (g.x + g.w - 13.0, g.area_y, 7.0, seen * g.row), seen / total as f64, p.top as f64 / total as f64);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::Settings;

    #[test]
    fn tab_rows_are_chosen_on_the_page_ribbon_of_the_settings() {
        let mut a = App::new(Settings::defaults());
        a.script("size 1255 900; ui look.settings").unwrap();
        a.swin.page = super::super::Page::Ribbon;
        let g = super::super::geo(&a, &a.swin);
        let r = buttons(&g, false).into_iter().find(|b| b.0 == Btn::TabRows).expect("the chooser").1;
        assert!(r.1 + r.3 <= g.area_y, "over the lists");
        a.script(&format!("click {} {}", r.0 + r.2 / 2.0, r.1 + r.3 / 2.0)).unwrap();
        assert_eq!(a.popup.as_ref().map(|p| p.kind), Some("tab_rows"), "{}", a.note);
        a.popup = None;
        a.popup_do("tab_rows", "one row");
        assert_eq!(a.set.s("view.ribbon_tab_rows"), "one row");
        let _ = a.frame();
    }
}
