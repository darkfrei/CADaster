// the settings window: a window over the drawing area with a list of pages at its left and
// the rows of the chosen page at its right. The pages: the files of rows (materials, and the
// tables of every add-on that is on: sheet thicknesses, threads, fastener sizes ...: a check box
// switches a row on or off, "Add row" opens a form for a new one), the program settings (a click
// on a value lets you type a new one), the ribbon, the look, the add-ons with their switches, and
// the settings of the add-ons that ask for a page of their own. Every change is written to its
// file at once and takes effect at once.
// The writing of the files of rows is in library_edit.rs; the picture is drawn by our own
// canvas, ascii only, like the popup lists of app.rs.
use crate::app::App;
use crate::library::Library;
use crate::library_edit::{self as edit, Kind};
use crate::settings::Settings;
use crate::letters::{fit, wide};
use crate::plates::Plate;
use crate::view::Canvas;

mod look_page;
mod ribbon_page;

/// a page of the window
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Page {
    /// a file of rows
    Table(Kind),
    Program,
    /// the settings of the STL export
    Stl,
    /// ribbon_page.rs
    Ribbon,
    /// the tint and the background (look_page.rs)
    Look,
    /// the switches of the add-ons
    Addons,
    /// the magic numbers of the geometry (numbers_file.rs)
    Numbers,
    /// the numbers of the interface (gui_numbers.rs)
    Interface,
    /// the settings of one add-on
    Addon(&'static str),
}

/// the pages that are shown: nothing of an add-on that is off
pub(crate) fn pages(app: &App) -> Vec<Page> {
    let on = || crate::addons::all_on(app);
    let mut v = vec![Page::Table(Kind::Materials)];
    // (the files of executions, one per norm, stand at the end: they are many)
    let offers = crate::addons::library::is_offers;
    v.extend(on().flat_map(|a| a.files.iter().filter(|k| !offers(k)).map(|k| Page::Table(*k))));
    v.extend([Page::Program, Page::Stl, Page::Ribbon, Page::Look, Page::Addons, Page::Numbers, Page::Interface]);
    v.extend(on().filter(|a| a.settings_page.is_some()).map(|a| Page::Addon(a.name)));
    v.extend(on().flat_map(|a| a.files.iter().filter(|k| offers(k)).map(|k| Page::Table(*k))));
    v
}

/// how many names of pages fit under each other, and the first one that is seen (the wheel over the list slides it)
fn pages_seen(app: &App, g: &Geo) -> (usize, usize) {
    let fit = (((g.h - TITLE - 12.0) / (g.row + 6.0)).floor().max(1.0)) as usize;
    (fit, app.swin.first_page.min(pages(app).len().saturating_sub(fit)))
}

#[derive(Clone, PartialEq)]
enum Id {
    None,
    /// the number of the row in its table
    Row(usize),
    Key(String),
    /// the switch of an add-on
    Addon(&'static str),
    /// .cdf and .cdg open with this program (associate.rs)
    Associate,
    Thumbnails,
}

/// one line of the page
#[derive(Clone)]
struct Line {
    text: String,
    /// a heading of a group
    head: bool,
    /// the check box: Some(true) = the row is on
    check: Option<bool>,
    id: Id,
    /// a row the person added: it has a Remove button
    removable: bool,
    /// the color of a color setting
    swatch: Option<u32>,
}

/// the form for a new row
struct Form {
    kind: Kind,
    values: Vec<String>,
    focus: usize,
    top: usize,
}

pub struct SWin {
    pub open: bool,
    /// the files beside the program are read and written; without it (a run of the script
    /// runner) the library texts live in memory and nothing is written
    pub files: bool,
    memory: Vec<(String, String)>,
    x: f64,
    y: f64,
    w: f64,
    h: f64,
    /// 1: the window is dragged, 2: its size
    drag: u8,
    pub(crate) page: Page,
    top: usize,
    /// the first page of the list at the left that is seen
    first_page: usize,
    msg: String,
    lines: Vec<Line>,
    /// the setting that is being typed: its key and the text so far
    pub(crate) edit: Option<(String, String)>,
    form: Option<Form>,
    ribbon: ribbon_page::Page,
    look: look_page::Page,
    /// the person's own presets of the look in a run without files
    look_mine: Vec<crate::look::Preset>,
}

impl Default for SWin {
    fn default() -> SWin {
        SWin {
            open: false,
            files: false,
            memory: vec![],
            x: 0.0,
            y: 0.0,
            w: 0.0,
            h: 0.0,
            drag: 0,
            page: Page::Table(Kind::Materials),
            top: 0,
            first_page: 0,
            msg: String::new(),
            lines: vec![],
            edit: None,
            form: None,
            ribbon: Default::default(),
            look: Default::default(),
            look_mine: vec![],
        }
    }
}

impl SWin {
    /// the text goes to the window (and not to a name of the tree)
    pub fn typing(&self) -> bool {
        self.open
    }

    /// the settings and switches the open page shows (tests)
    #[cfg(test)]
    pub(crate) fn keys(&self) -> Vec<String> {
        let key = |l: &Line| match &l.id {
            Id::Key(k) => Some(k.clone()),
            Id::Addon(a) => Some(crate::addons::key_of(a)),
            _ => None,
        };
        self.lines.iter().filter_map(key).collect()
    }
}

struct Geo {
    x: f64,
    y: f64,
    w: f64,
    h: f64,
    pane: f64,
    row: f64,
    /// the top of the toolbar line, of the rows
    tool_y: f64,
    area_y: f64,
    rows: usize,
}

const TITLE: f64 = 24.0;

fn geo(app: &App, s: &SWin) -> Geo {
    let (sw, sh) = (app.size.0 as f64, app.size.1 as f64);
    let (w, h) = (s.w.clamp(480.0, (sw - 8.0).max(480.0)), s.h.clamp(260.0, (sh - 8.0).max(260.0)));
    let x = s.x.clamp(0.0, (sw - w).max(0.0));
    let y = s.y.clamp(app.bar_h().min(sh * 0.5) + 2.0, (sh - h).max(app.bar_h() + 2.0));
    let row = app.row_h();
    let tool_y = y + TITLE + 4.0;
    // (the page Ribbon has a third line over its lists: how tabs that do not fit behave)
    let area_y = tool_y + row * 2.0 + 6.0 + if s.page == Page::Ribbon { row + 4.0 } else { 0.0 };
    let rows = (((y + h - 22.0 - area_y) / row).floor().max(1.0)) as usize;
    Geo { x, y, w, h, pane: gn!(window.settings_pages), row, tool_y, area_y, rows }
}

pub(crate) fn page_name(page: Page) -> &'static str {
    match page {
        Page::Table(k) => k.label(),
        Page::Program => "Program",
        Page::Stl => "STL",
        Page::Ribbon => "Ribbon",
        Page::Look => "Look",
        Page::Addons => "Add-ons",
        Page::Numbers => "Numbers",
        Page::Interface => "Interface numbers",
        Page::Addon(name) => crate::addons::find(name).and_then(|a| a.settings_page).unwrap_or(name),
    }
}

/// an add-on was switched: a page of it that is gone gives way to the page of the switches
pub(crate) fn addon_switched(app: &mut App) {
    if !pages(app).contains(&app.swin.page) {
        (app.swin.page, app.swin.top, app.swin.edit, app.swin.form) = (Page::Addons, 0, None, None);
    }
    refresh(app);
}

pub(crate) fn dir_of(app: &App) -> std::path::PathBuf {
    app.folder()
}

pub(crate) fn sheet_file(app: &App) -> String {
    app.set.s("sheet.library_file").to_string()
}

// the text of a library file: from the disk, or from memory in a run without files
pub(crate) fn read_text(app: &App, kind: Kind) -> Result<String, String> {
    let name = kind.file(&app.set);
    if !app.swin.files {
        let held = app.swin.memory.iter().find(|m| m.0 == name).map(|m| m.1.clone());
        return Ok(held.unwrap_or_else(|| kind.builtin().to_string()));
    }
    let path = crate::places::table_file(&dir_of(app), kind.0.owner, &name);
    match std::fs::read_to_string(&path) {
        Ok(t) => Ok(t),
        // not written yet: the program writes the built-in text
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(kind.builtin().to_string()),
        Err(e) => Err(format!("{name} cannot be read: {e}")),
    }
}

// writes a library file; when that fails nothing has changed
pub(crate) fn write_text(app: &mut App, kind: Kind, text: &str) -> Result<(), String> {
    let name = kind.file(&app.set);
    if !app.swin.files {
        app.swin.memory.retain(|m| m.0 != name);
        app.swin.memory.push((name, text.to_string()));
        return Ok(());
    }
    let path = crate::places::table_file(&dir_of(app), kind.0.owner, &name);
    let folder = path.parent().map(std::path::Path::to_path_buf).unwrap_or_default();
    std::fs::create_dir_all(&folder).and_then(|_| crate::keeping::write(&path, text)).map_err(|e| format!("{} could not be written: {e}", path.display()))
}

// the program takes the library again, so that a change is usable at once
pub(crate) fn reload(app: &mut App) {
    let lib = if app.swin.files {
        Library::load(&dir_of(app), &app.set)
    } else {
        Library::from_texts(&|k: Kind| read_text(app, k).unwrap_or_else(|_| k.builtin().to_string()))
    };
    app.lib = lib;
    // the open panel of a library points into its size table
    app.fast_settle();
}

fn clip(s: &str, n: usize) -> String {
    s.chars().take(n).collect()
}

// the lines of the open page
pub(crate) fn refresh(app: &mut App) {
    let page = app.swin.page;
    let lines = match page {
        Page::Table(kind) => library_lines(app, kind),
        Page::Ribbon | Page::Look => vec![],
        Page::Program => program_lines(app, None),
        Page::Stl => stl_lines(app),
        Page::Addons => addon_lines(app),
        Page::Numbers => number_lines(app),
        Page::Interface => interface_lines(app),
        Page::Addon(name) => program_lines(app, Some(name)),
    };
    let most = lines.len().saturating_sub(1);
    app.swin.lines = lines;
    app.swin.top = app.swin.top.min(most);
}

fn library_lines(app: &App, kind: Kind) -> Vec<Line> {
    let one = |text: String| vec![Line { text, head: false, check: None, id: Id::None, removable: false, swatch: None }];
    let text = match read_text(app, kind) {
        Ok(t) => t,
        Err(e) => return one(format!("! {e}")),
    };
    let rows = match edit::rows(kind, &text) {
        Ok(r) => r,
        Err(e) => return one(format!("! {}: {e}", kind.place(&app.set))),
    };
    rows.iter()
        .enumerate()
        .map(|(i, r)| Line { text: (kind.0.line)(&r.row), head: false, check: Some(!r.off), id: Id::Row(i), removable: r.added, swatch: None })
        .collect()
}

fn group_of(key: &str) -> &str {
    key.split('.').next().unwrap_or(key)
}

// what an STL file is made with: the group stl of the Program page, on a page of its own
fn stl_lines(app: &App) -> Vec<Line> {
    program_lines(app, None).into_iter().skip_while(|l| !(l.head && l.text.starts_with("stl "))).enumerate().take_while(|(i, l)| *i == 0 || !l.head).map(|x| x.1).collect()
}

// one line per add-on: its switch, and what it is
fn addon_lines(app: &App) -> Vec<Line> {
    let line = |a: &&'static crate::addons::Addon| Line { text: format!("{:<11} {}: {}", a.name, a.title, a.about), head: false, check: Some(crate::addons::is_on(app, a.name)), id: Id::Addon(a.name), removable: false, swatch: None };
    crate::addons::ADDONS.iter().map(line).collect()
}

// the settings of the core and of the add-ons without a page of their own, or (only) those of
// one add-on; nothing of an add-on that is off
fn program_lines(app: &App, only: Option<&str>) -> Vec<Line> {
    let here = |k: &str| match crate::addons::owner_of_setting(k) {
        None => only.is_none(),
        Some(a) => crate::addons::is_on(app, a) && only.map_or(crate::addons::find(a).is_some_and(|x| x.settings_page.is_none()), |o| o == a),
    };
    let mut out = vec![];
    let mut groups: Vec<&str> = vec![];
    for (k, _, _) in Settings::all() {
        // the program writes the places of its windows itself
        if !k.starts_with("windows.") && here(k) && !groups.contains(&group_of(k)) {
            groups.push(group_of(k));
        }
    }
    // on top of the page: it is a switch, no value of a file (associate.rs)
    if only.is_none() {
        out.push(Line { text: String::from("open .cdf and .cdg files with this program by a double click (Windows)"), head: false, check: Some(crate::associate::is_on()), id: Id::Associate, removable: false, swatch: None });
        out.push(Line { text: String::from("show previews of .cdg in the explorer (Windows)"), head: false, check: Some(crate::thumbnails::is_on()), id: Id::Thumbnails, removable: false, swatch: None });
    }
    for g in groups {
        let file = Settings::all().find(|d| group_of(d.0) == g).map_or(0, |d| crate::settings::file_index(d.0));
        out.push(Line { text: format!("{g}   ({})", crate::settings::files()[file]), head: true, check: None, id: Id::None, removable: false, swatch: None });
        for (k, _, about) in Settings::all().filter(|d| group_of(d.0) == g && !d.0.starts_with("windows.")) {
            let name = k.split_once('.').map_or(k, |p| p.1);
            let editing = app.swin.edit.as_ref().filter(|e| e.0 == k);
            let value = match editing {
                Some((_, typed)) => format!("{typed}_"),
                None => app.set.s(k).to_string(),
            };
            let swatch = k.starts_with("colors.").then(|| app.set.color(k));
            out.push(Line { text: format!("{:<30} {:<14} {}", clip(name, 30), clip(&value, 14), about), head: false, check: None, id: Id::Key(k.to_string()), removable: false, swatch });
        }
    }
    out
}

// the numbers of the interface under their areas: a line for every number, and one for what it is for
fn interface_lines(app: &App) -> Vec<Line> {
    let plain = |text: String, head: bool| Line { text, head, check: None, id: Id::None, removable: false, swatch: None };
    let mut out = vec![];
    for (area, about) in crate::gui_numbers::AREAS {
        out.push(plain(format!("{area}: {about}"), true));
        for e in crate::gui_numbers::ENTRIES.iter().filter(|e| e.name.split('.').next() == Some(*area)) {
            let key = format!("{}{}", crate::gui_numbers::PREFIX, e.name);
            let value = match app.swin.edit.as_ref().filter(|x| x.0 == key) {
                Some((_, typed)) => format!("{typed}_"),
                None => crate::gui_numbers::shown(e, e.now()),
            };
            let range = format!("{}, {} to {}", e.unit, crate::gui_numbers::shown(e, e.least), crate::gui_numbers::shown(e, e.most));
            let name = e.name.split('.').nth(1).unwrap_or("");
            out.push(Line { text: format!("    {:<28} {:<12} {range}", clip(name, 28), clip(&value, 12)), head: false, check: None, id: Id::Key(key), removable: false, swatch: None });
            out.push(plain(format!("      {}", e.about), false));
        }
    }
    out
}

// the tree of the magic numbers: a line for a class, one for a meaning with what it is for, one for every number
fn number_lines(app: &App) -> Vec<Line> {
    let plain = |text: String, head: bool| Line { text, head, check: None, id: Id::None, removable: false, swatch: None };
    let width = (geo(app, &app.swin).w - geo(app, &app.swin).pane - 40.0).max(240.0) - 28.0;
    let mut out = vec![];
    let (mut class, mut meaning) = ("", "");
    for e in cadaster_kernel::numbers::ENTRIES {
        let mut part = e.name.split('.');
        let (c, m, p) = (part.next().unwrap_or(""), part.next().unwrap_or(""), part.next().unwrap_or(""));
        if c != class {
            out.push(plain(format!("{c}: {}", cadaster_kernel::numbers::class_about(c)), true));
            meaning = "";
        }
        if m != meaning {
            out.push(plain(format!("  {m} ({})", e.unit), true));
            // what the numbers of this meaning are for, broken into lines that fit
            let mut line = String::new();
            for word in e.about.split(' ') {
                if !line.is_empty() && wide(&line) + wide(word) + 4.0 > width {
                    out.push(plain(format!("    {line}"), false));
                    line.clear();
                }
                line = if line.is_empty() { word.to_string() } else { format!("{line} {word}") };
            }
            out.push(plain(format!("    {line}"), false));
        }
        (class, meaning) = (c, m);
        let key = format!("{}{}", crate::numbers_file::PREFIX, e.name);
        let value = match app.swin.edit.as_ref().filter(|x| x.0 == key) {
            Some((_, typed)) => format!("{typed}_"),
            None => crate::numbers_file::shown(e.now()),
        };
        out.push(Line { text: format!("    {:<28} {:<12} {}", clip(p, 28), clip(&value, 12), format!("{}{}", e.place, crate::numbers_file::from_zero(e.name))), head: false, check: None, id: Id::Key(key), removable: false, swatch: None });
    }
    out
}

// what may be typed for a setting; the text that is written, or why not
pub(crate) fn check_value(key: &str, default: &str, typed: &str) -> Result<String, String> {
    let v = typed.trim();
    if let Some(r) = crate::picture_export::check(key, typed) {
        return r;
    }
    if let Some(r) = crate::look::check(key, typed) {
        return r;
    }
    if default.parse::<f64>().is_ok() {
        let x = v.replace(',', ".");
        return match x.parse::<f64>() {
            Ok(n) if key.ends_with("_edge_pixels") && !(0.0..=20.0).contains(&n) => Err(format!("{key}: pixels, 0 to 20 (0: one more than other edges)")),
            Ok(n) if key.ends_with("_outline_pixels") && !(1.0..=20.0).contains(&n) => Err(format!("{key}: pixels, 1 to 20")),
            Ok(n) if key.ends_with("_edge_brightness") && !(0.0..=1.0).contains(&n) => Err(format!("{key}: a part, 0 to 1")),
            Ok(n) if matches!(key, "view.zoom_seconds" | "view.glide_seconds") && !(0.0..=10.0).contains(&n) => Err(format!("{key}: seconds, 0 to 10 (0: at once)")),
            Ok(n) if key == "view.fit_fill" && !(0.1..=1.0).contains(&n) => Err(format!("{key}: a part, 0.1 to 1")),
            Ok(n) if key == "show.text_scale" && !(0.5..=4.0).contains(&n) => Err(String::from("show.text_scale: times the size of the program's text, 0.5 to 4")),
            Ok(n) if key == "start.whats_new" && n != 0.0 && n != 1.0 => Err(format!("{key}: 1 (at the first start of a new version) or 0 (never)")),
            Ok(n) if key == "show.end_seconds" && !(0.0..=600.0).contains(&n) => Err(String::from("show.end_seconds: seconds, 0 to 600")),
            Ok(n) if key == "sheet.unfold_seconds" && !(0.1..=10.0).contains(&n) => Err(format!("{key}: seconds, 0.1 to 10")),
            Ok(n) if matches!(key, "sheet.edge_lighten" | "sheet.slanted_start") && !(0.0..=1.0).contains(&n) => Err(format!("{key}: a part, 0 to 1")),
            Ok(n) if key == "sheet.square_tolerance_deg" && !(0.0..=45.0).contains(&n) => Err(format!("{key}: degrees, 0 to 45")),
            Ok(n) if key == "sheet.slanted_full_deg" && !(n > 0.0 && n <= 90.0) => Err(format!("{key}: degrees, above 0, 90 at most")),
            Ok(n) if key == "text.stroke" && !(n > 0.0 && n <= 0.5) => Err(String::from("text.stroke: in heights of a capital, above 0, 0.5 at most")),
            Ok(n) if key == "text.spacing" && !(-0.2..=2.0).contains(&n) => Err(String::from("text.spacing: in heights of a capital, -0.2 to 2")),
            Ok(n) if matches!(key, "mesh.within_mm" | "recognise.within_mm" | "measure.compare_within_mm" | "measure.compare_chord_mm") && !(n > 0.0 && n <= 100.0) => Err(format!("{key}: mm, above 0, 100 at most")),
            Ok(n) if key == "recognise.angle_deg" && !(n > 0.0 && n < 45.0) => Err(format!("{key}: degrees, above 0, below 45")),
            Ok(n) if key == "measure.angle_digits" && (n.fract() != 0.0 || !(0.0..=12.0).contains(&n)) => Err(format!("{key}: a whole number, 0 to 12")),
            Ok(n) if key == "files.preview_size" && (n.fract() != 0.0 || !(0.0..=1024.0).contains(&n)) => Err(format!("{key}: whole pixels, 0 to 1024")),
            Ok(n) if key == "files.recent_count" && (n.fract() != 0.0 || !(0.0..=100.0).contains(&n)) => Err(format!("{key}: a whole number, 0 to 100")),
            Ok(n) if key == "layout.tree_width" && n < gn!(window.tree_least) => Err(format!("{key}: pixels, {} or more", gn!(window.tree_least))),
            Ok(n) if key.starts_with("move.") && !(1.0..=100.0).contains(&n) => Err(format!("{key}: pixels, 1 to 100")),
            Ok(n) if n.is_finite() => Ok(x),
            _ => Err(format!("{key}: \"{v}\" is not a number")),
        };
    }
    let one_of = |list: &[&str]| match list.contains(&v) {
        true => Ok(v.to_string()),
        false => Err(format!("{key}: one of {}", list.join(", "))),
    };
    match key {
        k if k.starts_with("colors.") => {
            let h = v.trim_start_matches('#');
            match h.len() == 6 && h.chars().all(|c| c.is_ascii_hexdigit()) {
                true => Ok(format!("#{}", h.to_ascii_lowercase())),
                false => Err(format!("{key}: a color looks like #a0b0c0")),
            }
        }
        "profiles.origin" => match crate::spelling::american(v).as_ref() {
            w if crate::addons::profiles::section::ORIGINS.contains(&w) => Ok(w.to_string()),
            _ => one_of(crate::addons::profiles::section::ORIGINS),
        },
        // lists of paths that may be empty
        "profiles.off" | "profiles.on" if v.is_empty() => Ok(String::new()),
        "view.theme" => one_of(&["dark", "light"]),
        "view.seams" | "view.active_outline" => one_of(&["on", "off"]),
        "view.show_axes" | "view.show_sizes" | "view.show_sketches" | "view.show_aux" => one_of(&["on", "off"]),
        "mouse.tab_wheel" => one_of(&["normal", "inverted"]),
        "view.right_menu" => one_of(&["tools", "list"]),
        "view.ribbon_tab_rows" => one_of(&crate::ribbon_rows::TAB_ROWS),
        "view.active_and_selected" => one_of(&["both", "selected", "active"]),
        "sketch.through" | "sketch.origin_lines" | "sketch.look_at_new" | "delete.takes_whole_band" | "model.keep_tool" | "negative.follow" | "start.first_sketch" | "sketch.hide_after_pull" | "view.fit_after_build" => one_of(&["on", "off"]),
        "sketch.after_pull" => one_of(&["close", "stay"]),
        "sketch.select_kind" => one_of(&["all", "real", "helper"]),
        "sketch.tool_at_start" => one_of(&["none", "rect"]),
        "sketch.inner_outlines" => one_of(&["holes", "ignore"]),
        "pull.way" => one_of(&["along", "against", "two", "whole", "each"]),
        "model.delete_repeated" => one_of(&["refuse", "apart"]),
        "export.tools" => one_of(&["off", "on"]),
        "stl.mesh" => one_of(&["regular", "faces"]),
        "stl.vase_mesh" => one_of(&["regular", "faces"]),
        "stl.flat_faces" => one_of(&["even", "plain"]),
        "sketch.over_edge" => one_of(&["cut", "refuse"]),
        "cut.keeps" => one_of(&["applied", "live"]),
        "loft.between" => one_of(&["smooth", "ruled"]),
        "loft.match" => one_of(&["corners", "length"]),
        "sweep.seat" => one_of(&["drawn", "zero"]),
        "sweep.keep" => one_of(&["square", "upright"]),
        "sketch.direction_axes" => one_of(&["nearest", "horizontal"]),
        "run.refused" => one_of(&["fail", "ignore", "stop"]),
        "code.keep_on_error" | "code.write_anywhere" | "code.reload" => one_of(&["on", "off"]),
        "code.open_shows" => one_of(&["parameters", "code", "both"]),
        "offset.corners" => one_of(&["round", "sharp"]),
        "shell.side" => one_of(&["in", "out"]),
        "mirror.way" => one_of(&crate::project::mirror_join::WAYS),
        "mirror.others" => one_of(&crate::mirror_panel::OTHERS_SAID),
        "mesh.path" => one_of(&["relative", "full", "name"]),
        "recognise.kinds" => one_of(crate::project::recognising::KIND_NAMES),
        "recognise.several" => one_of(&["refuse", "all"]),
        "mesh.fit" => one_of(&["arcs", "lines", "spline"]),
        "boolean.way" => one_of(&["many", "one"]),
        "boolean.proof" => one_of(&["near", "whole"]),
        "boolean.proof_behind" => one_of(&["on", "off"]),
        "boolean.zero_between" => one_of(&["coarser", "finer", "part"]),
        "model.precision_zero" => match v.replace(',', ".").parse::<f64>() {
            Ok(z) => crate::built_with::allowed(z).map(|_| crate::built_with::mm(z)).map_err(|e| format!("{key}: {e}")),
            Err(_) => Err(format!("{key}: a length in mm, such as 0.00001")),
        },
        "export.failed_cut" => one_of(&["warn", "refuse"]),
        "move.cut" => one_of(&["release", "live"]),
        "section.side" => one_of(&["towards_viewer", "normal", "against"]),
        "names.number" => one_of(&["always", "on_clash"]),
        "files.dialog" => one_of(&["system", "typed"]),
        "files.start_with" => one_of(&["empty", "last"]),
        "files.default_kind" => one_of(&["cdf", "cdg"]),
        "files.handles" => one_of(&["on", "off"]),
        "files.commands" => one_of(&["luaml", "old"]),
        k if k.starts_with("addons.") => one_of(&["on", "off"]),
        "model.up_axis" => one_of(&["y", "z"]),
        "model.fillet_tolerance" => match v.parse::<f64>() {
            Ok(t) if t > 0.0 && t <= num!(iterate.integral.model_fillet_coarsest) => Ok(v.to_string()),
            _ => Err(format!("{key}: a distance in mm above 0, {} at most", num!(iterate.integral.model_fillet_coarsest))),
        },
        "export.up_axis" => one_of(&["same", "y", "z"]),
        "view.mesh_lines" => one_of(&["off", "stl", "screen"]),
        "stl.pose" => one_of(&["own", "project"]),
        "fields.apply" => one_of(&["confirm", "each_key"]),
        "sketch.circle_typed" => one_of(&["diameter", "radius"]),
        "sketch.typed_angle" => one_of(&["axis", "last"]),
        "measure.angle_unit" => one_of(&["deg", "deg_min_sec", "rad"]),
        "view.mouse" => one_of(&["middle_turns", "right_turns"]),
        "view.hover_info" => one_of(&["off", "short", "full"]),
        "mouse.frame" => one_of(&["ctrl", "shift", "left", "off"]),
        "mouse.frame_rule" => one_of(&["direction", "inside"]),
        "mouse.no_snap_while_held" => one_of(&["shift", "alt", "ctrl"]),
        "sheet.unfold_animation" | "sheet.edge_colors" => one_of(&["on", "off"]),
        "sheet.unfold_order" => one_of(&["together", "one_by_one"]),
        "sheet.library_file" => match !v.is_empty() && v.ends_with(".lua") && !v.contains(['/', '\\', ':']) {
            true => Ok(v.to_string()),
            false => Err(format!("{key}: a file name ending in .lua, from the folder library")),
        },
        k if k.starts_with("keys.") => match !v.is_empty() && v.len() <= 8 && v.chars().all(|c| c.is_ascii_alphanumeric()) {
            true => Ok(v.to_string()),
            false => Err(format!("{key}: a letter or a key name such as F5, Tab, Home")),
        },
        _ => match v.is_empty() || !v.chars().all(|c| (' '..='~').contains(&c)) || v.contains('"') {
            true => Err(format!("{key}: plain ASCII text without quotes")),
            false => Ok(v.to_string()),
        },
    }
}

pub fn open(app: &mut App) {
    let size = app.size;
    let kept: Vec<f64> = app.set.s("windows.settings").split_whitespace().filter_map(|v| v.parse().ok()).collect();
    let (x, y) = (app.tree_w() + 16.0, app.bar_h() + 44.0);
    let s = &mut app.swin;
    (s.x, s.y, s.w, s.h) = match kept[..] {
        [x, y, w, h] => (x, y, w, h),
        _ => (x, y, (size.0 as f64 - x - 16.0).min(960.0), size.1 as f64 - y - 16.0),
    };
    s.open = true;
    s.drag = 0;
    s.top = 0;
    s.edit = None;
    s.form = None;
    s.ribbon = Default::default();
    s.look = Default::default();
    s.msg = String::from("a check box switches a row on or off; the change is written to its file at once");
    refresh(app);
}

fn close(app: &mut App) {
    app.swin.open = false;
    app.swin.edit = None;
    app.swin.form = None;
    app.note = String::new();
}

// the place and size of the window are kept for the next time
fn keep_place(app: &mut App) {
    let g = geo(app, &app.swin);
    let value = format!("{} {} {} {}", g.x.round(), g.y.round(), g.w.round(), g.h.round());
    let dir = dir_of(app);
    let res = match app.swin.files {
        true => app.set.put_checked(&dir, "windows.settings", &value),
        false => Ok(app.set.put_quiet("windows.settings", &value)),
    };
    if let Err(e) = res {
        say(app, format!("! {e}"));
    }
}

fn say(app: &mut App, msg: String) {
    app.note = msg.clone();
    app.swin.msg = msg;
}

fn switch(app: &mut App, kind: Kind, index: usize) {
    let result = (|| {
        let text = read_text(app, kind)?;
        let rows = edit::rows(kind, &text)?;
        let now_off = rows.get(index).ok_or("no such row")?.off;
        let new = edit::set_off(kind, &text, index, !now_off)?;
        write_text(app, kind, &new)?;
        Ok::<bool, String>(!now_off)
    })();
    match result {
        Ok(off) => {
            reload(app);
            refresh(app);
            let what = if off { "switched off (not offered any more)" } else { "switched on" };
            let note = match app.lib.problem.clone() {
                Some(p) => format!("! {p}"),
                None => format!("{} row {}: {what}; written to {}", kind.label(), index + 1, kind.place(&app.set)),
            };
            say(app, note);
        }
        Err(e) => say(app, format!("! {e}")),
    }
}

fn remove(app: &mut App, kind: Kind, index: usize) {
    let result = (|| {
        let text = read_text(app, kind)?;
        let rows = edit::rows(kind, &text)?;
        if !rows.get(index).ok_or("no such row")?.added {
            return Err(String::from("a row of the built-in table is only switched off, not removed"));
        }
        let new = edit::remove_row(kind, &text, index)?;
        write_text(app, kind, &new)
    })();
    match result {
        Ok(()) => {
            reload(app);
            refresh(app);
            say(app, format!("row removed from {}", kind.place(&app.set)));
        }
        Err(e) => say(app, format!("! {e}")),
    }
}

fn submit_form(app: &mut App) {
    let Some(form) = app.swin.form.take() else { return };
    let result = (|| {
        let text = read_text(app, form.kind)?;
        let body = edit::build_row(form.kind, &form.values, &text)?;
        let new = edit::add_row(form.kind, &text, &body)?;
        edit::check_added(form.kind, &text, &new)?;
        write_text(app, form.kind, &new)
    })();
    match result {
        Ok(()) => {
            reload(app);
            let n = edit::rows(form.kind, &read_text(app, form.kind).unwrap_or_default()).map_or(0, |r| r.len());
            refresh(app);
            // the new row is the last one: show it
            let rows = app.swin.lines.len();
            app.swin.top = rows.saturating_sub(geo(app, &app.swin).rows);
            say(app, format!("row added to {}: it is row {n}, usable at once", form.kind.place(&app.set)));
        }
        Err(e) => {
            // a missing required value: the cursor goes there
            let missing = e.strip_suffix(" is required").and_then(|n| form.kind.fields().iter().position(|f| f.name == n));
            say(app, format!("! {e}"));
            app.swin.form = Some(form);
            if let Some(at) = missing {
                form_focus(app, at);
            }
        }
    }
}

fn commit_edit(app: &mut App) {
    let Some((key, typed)) = app.swin.edit.take() else { return };
    if key.starts_with("numbers.") {
        let (dir, keep) = (dir_of(app), app.swin.files);
        let stored = match key.starts_with(crate::gui_numbers::PREFIX) {
            true => crate::gui_numbers::store(&dir, &key, &typed, keep),
            false => crate::numbers_file::store(&dir, &key, &typed, keep),
        };
        match stored {
            Ok(()) => {
                crate::built_with::typed(app, &key);
                say(app, format!("{key} = {} {}; counts for what is made from now on", typed.trim(), if keep { "written" } else { "set" }))
            }
            Err(e) => {
                // the person may correct it
                app.swin.edit = Some((key, typed));
                say(app, format!("! {e}"));
            }
        }
        return refresh(app);
    }
    let default = Settings::all().find(|d| d.0 == key).map_or("", |d| d.1);
    let value = match check_value(&key, default, &typed) {
        Ok(v) => v,
        Err(e) => {
            // the person may correct it
            app.swin.edit = Some((key, typed));
            refresh(app);
            return say(app, format!("! {e}"));
        }
    };
    let dir = dir_of(app);
    let res = match app.swin.files {
        true => app.set.put_checked(&dir, &key, &value),
        false => Ok(app.set.put_quiet(&key, &value)),
    };
    match res {
        Ok(()) => {
            if key == crate::select_way::SETTING {
                app.take_changed();
            }
            // a few values are copied into the project when the program starts
            if key.starts_with("detail.") {
                app.project.detail = crate::doc::Detail { holes: app.set.n("detail.holes") != 0.0, sinks: app.set.n("detail.countersinks") != 0.0, chamfer: app.set.n("detail.hole_chamfer_mm").max(0.0) };
            }
            if let Some(a) = key.strip_prefix("addons.").and_then(crate::addons::find) {
                crate::addons::after_switch(app, a);
            }
            if key.starts_with("model.chord") {
                app.project.quality = [app.set.n("model.chord_part_of_size"), app.set.n("model.chord_min_mm")];
            }
            app.project.fillet_tolerance = app.set.fillet_tolerance();
            let late = ["window.", "gpu.", "mcp."].iter().any(|p| key.starts_with(p)) || ["model.default_height_mm", "model.up_axis", "sketch.show_grid", "sketch.snap"].contains(&key.as_str());
            say(app, format!("{key} = {value} written{}", if late { " (taken at the next start)" } else { "; in effect now" }));
        }
        Err(e) => say(app, format!("! {e}")),
    }
    refresh(app);
}

fn new_form(app: &mut App, kind: Kind) {
    app.swin.edit = None;
    app.swin.form = Some(Form { kind, values: vec![String::new(); kind.fields().len()], focus: 0, top: 0 });
    say(app, format!("new row of {}: type the values (* = required), Tab goes on, Enter adds, Esc cancels", kind.label()));
}

// the lines of the form that fit, and the focused field in view
fn form_rows(app: &App) -> usize {
    geo(app, &app.swin).rows.saturating_sub(1).max(1)
}

fn form_focus(app: &mut App, to: usize) {
    let most = form_rows(app);
    if let Some(f) = &mut app.swin.form {
        f.focus = to.min(f.values.len() - 1);
        if f.focus < f.top {
            f.top = f.focus;
        } else if f.focus >= f.top + most {
            f.top = f.focus + 1 - most;
        }
    }
}

/// a key: Enter '\n', Esc '\x1b', Backspace '\x08', Tab '\t', anything else is a letter
pub fn key(app: &mut App, c: char) {
    if app.swin.page == Page::Ribbon && ribbon_page::key(app, c) {
        return;
    }
    if app.swin.page == Page::Look && look_page::key(app, c) {
        return;
    }
    if let Some((key, mut typed)) = app.swin.edit.clone() {
        match c {
            '\n' => commit_edit(app),
            '\x1b' => {
                app.swin.edit = None;
                refresh(app);
                say(app, String::from("cancelled"));
            }
            _ => {
                match c {
                    '\x08' => {
                        typed.pop();
                    }
                    c if (' '..='~').contains(&c) && typed.len() < 40 => typed.push(c),
                    _ => {}
                }
                app.swin.edit = Some((key, typed));
                refresh(app);
            }
        }
        return;
    }
    if app.swin.form.is_some() {
        match c {
            '\n' => submit_form(app),
            '\x1b' => {
                app.swin.form = None;
                say(app, String::from("cancelled"));
            }
            '\t' => {
                let (f, n) = app.swin.form.as_ref().map_or((0, 1), |f| (f.focus, f.values.len()));
                form_focus(app, (f + 1) % n);
            }
            _ => {
                if let Some(f) = &mut app.swin.form {
                    let at = f.focus;
                    match c {
                        '\x08' => {
                            f.values[at].pop();
                        }
                        c if (' '..='~').contains(&c) && f.values[at].len() < 60 => f.values[at].push(c),
                        _ => {}
                    }
                }
            }
        }
        return;
    }
    if c == '\x1b' {
        close(app);
    }
}

/// typed letters (Tab moves to the next field of a form)
pub fn text(app: &mut App, s: &str) {
    for c in s.chars() {
        match c {
            '\t' | '\n' | '\x08' | '\x1b' => key(app, c),
            c if (' '..='~').contains(&c) => key(app, c),
            _ => {}
        }
    }
}

pub fn wheel(app: &mut App, notches: f64) {
    let g = geo(app, &app.swin);
    if app.mouse.0 >= g.x && app.mouse.0 < g.x + g.pane && app.mouse.1 >= g.y + TITLE && app.mouse.1 < g.y + g.h {
        let (fit, first) = pages_seen(app, &g);
        let most = pages(app).len().saturating_sub(fit);
        app.swin.first_page = (first as f64 - notches * 3.0).clamp(0.0, most as f64) as usize;
        return;
    }
    if app.swin.page == Page::Ribbon {
        return ribbon_page::wheel(app, notches);
    }
    if app.swin.page == Page::Look {
        return;
    }
    let g = geo(app, &app.swin);
    if let Some(f) = &mut app.swin.form {
        let most = f.values.len().saturating_sub(g.rows.saturating_sub(1).max(1));
        f.top = (f.top as f64 - notches * 3.0).clamp(0.0, most as f64) as usize;
        return;
    }
    let most = app.swin.lines.len().saturating_sub(g.rows);
    app.swin.top = (app.swin.top as f64 - notches * 3.0).clamp(0.0, most as f64) as usize;
}

pub fn moved(app: &mut App, sx: f64, sy: f64) {
    let (dx, dy) = (sx - app.mouse.0, sy - app.mouse.1);
    app.mouse = (sx, sy);
    let size = app.size;
    let g = geo(app, &app.swin);
    match app.swin.drag {
        1 => {
            app.swin.x = g.x + dx;
            app.swin.y = g.y + dy;
        }
        2 => {
            app.swin.w = (sx - g.x).clamp(480.0, size.0 as f64 - g.x);
            app.swin.h = (sy - g.y).clamp(260.0, size.1 as f64 - g.y);
        }
        _ => {}
    }
}

pub fn release(app: &mut App, _button: &str) {
    if app.swin.drag != 0 {
        // the place that is shown now is kept, not the one before the drag
        let g = geo(app, &app.swin);
        (app.swin.x, app.swin.y, app.swin.w, app.swin.h) = (g.x, g.y, g.w, g.h);
        app.swin.drag = 0;
        keep_place(app);
    }
}

fn inside(x: f64, y: f64, rect: (f64, f64, f64, f64)) -> bool {
    x >= rect.0 && x < rect.0 + rect.2 && y >= rect.1 && y < rect.1 + rect.3
}

// where the buttons stand
fn close_button(g: &Geo) -> (f64, f64, f64, f64) {
    (g.x + g.w - 74.0, g.y + 2.0, 70.0, TITLE - 4.0)
}

fn add_button(g: &Geo) -> (f64, f64, f64, f64) {
    (g.x + g.pane + 8.0, g.tool_y, 88.0, g.row)
}

fn form_buttons(g: &Geo) -> [(f64, f64, f64, f64); 2] {
    [(g.x + g.pane + 8.0, g.tool_y, 56.0, g.row), (g.x + g.pane + 72.0, g.tool_y, 80.0, g.row)]
}

fn remove_button(g: &Geo, y: f64) -> (f64, f64, f64, f64) {
    (g.x + g.w - 86.0, y, 80.0, g.row)
}

pub fn press(app: &mut App, sx: f64, sy: f64, button: &str) {
    app.mouse = (sx, sy);
    // the middle button accepts what is being typed, like Enter; else there is nothing to accept
    let s = &app.swin;
    if button == "middle" && (s.edit.is_some() || s.form.is_some() || ribbon_page::typing(app) || look_page::typing(app)) {
        return key(app, '\n');
    }
    if button != "left" {
        return;
    }
    let g = geo(app, &app.swin);
    if !inside(sx, sy, (g.x, g.y, g.w, g.h)) {
        return;
    }
    if inside(sx, sy, (g.x + g.w - 14.0, g.y + g.h - 14.0, 14.0, 14.0)) {
        app.swin.drag = 2;
        return;
    }
    if inside(sx, sy, close_button(&g)) {
        return close(app);
    }
    if sy < g.y + TITLE {
        app.swin.drag = 1;
        return;
    }
    // the pages
    if sx < g.x + g.pane {
        let n = ((sy - (g.y + TITLE + 8.0)) / (g.row + 6.0)).floor();
        let (fit, first) = pages_seen(app, &g);
        let chosen = if n >= 0.0 && (n as usize) < fit { pages(app).get(first + n as usize).copied() } else { None };
        if let Some(page) = chosen.filter(|p| *p != app.swin.page) {
            app.swin.page = page;
            app.swin.top = 0;
            app.swin.edit = None;
            app.swin.form = None;
            app.swin.ribbon = Default::default();
            app.swin.look = Default::default();
            refresh(app);
            app.note = String::new();
            app.swin.msg = String::new();
        }
        return;
    }
    if app.swin.page == Page::Ribbon {
        return ribbon_page::press(app, sx, sy);
    }
    if app.swin.page == Page::Look {
        return look_page::press(app, sx, sy);
    }
    // the form
    if let Some(form) = &app.swin.form {
        let [ok, cancel] = form_buttons(&g);
        if inside(sx, sy, ok) {
            return submit_form(app);
        }
        if inside(sx, sy, cancel) {
            app.swin.form = None;
            return say(app, String::from("cancelled"));
        }
        let n = ((sy - g.area_y) / g.row).floor();
        if n >= 0.0 && (n as usize) < form_rows(app) && form.top + (n as usize) < form.values.len() {
            let at = form.top + n as usize;
            form_focus(app, at);
        }
        return;
    }
    if let (Page::Table(kind), true) = (app.swin.page, inside(sx, sy, add_button(&g))) {
        // a file that cannot be read gets no new rows from here
        if let Some(l) = app.swin.lines.first().filter(|l| l.id == Id::None && l.text.starts_with('!')) {
            let why = l.text.clone();
            return say(app, why);
        }
        return new_form(app, kind);
    }
    // the rows
    let n = ((sy - g.area_y) / g.row).floor();
    if n < 0.0 || n as usize >= g.rows {
        return;
    }
    let Some(line) = app.swin.lines.get(app.swin.top + n as usize).cloned() else { return };
    let row_y = g.area_y + n * g.row;
    match (&line.id, app.swin.page) {
        (Id::Addon(name), _) => {
            let word = if crate::addons::is_on(app, name) { "off" } else { "on" };
            crate::addons::switch(app, name, word);
            let said = app.note.clone();
            say(app, said);
        }
        (Id::Associate, _) => {
            crate::associate::command(app, if line.check == Some(true) { "off" } else { "on" });
            refresh(app);
            let said = app.note.clone();
            say(app, said);
        }
        (Id::Thumbnails, _) => {
            crate::thumbnails::command(app, if line.check == Some(true) { "off" } else { "on" });
            refresh(app);
            let said = app.note.clone();
            say(app, said);
        }
        (Id::Row(i), Page::Table(kind)) => {
            if line.removable && inside(sx, sy, remove_button(&g, row_y)) {
                remove(app, kind, *i);
            } else {
                switch(app, kind, *i);
            }
        }
        (Id::Key(k), _) => {
            let value = match k.strip_prefix(crate::numbers_file::PREFIX) {
                Some(name) => cadaster_kernel::numbers::find(name).map_or_else(String::new, |e| crate::numbers_file::shown(e.now())),
                None => match k.strip_prefix(crate::gui_numbers::PREFIX) {
                    Some(name) => crate::gui_numbers::find(name).map_or_else(String::new, |e| crate::gui_numbers::shown(e, e.now())),
                    None => app.set.s(k).to_string(),
                },
            };
            app.swin.edit = Some((k.clone(), value));
            refresh(app);
            say(app, format!("{k}: type the new value, Enter writes it, Esc cancels"));
        }
        _ => {}
    }
}

/// the window is drawn over everything
/// a small field of a colour
pub(crate) fn swatch(app: &App, c: &mut Canvas, (x, y, w, h): (f64, f64, f64, f64), rgb: u32) {
    let r = gn!(look.tick_radius);
    c.round(x, y, w, h, r, crate::icons_paint::mix(app.col("panel"), 0, app.relief().line()));
    c.round(x + 1.0, y + 1.0, w - 2.0, h - 2.0, r - 1.0, rgb);
}

/// the corner that sizes a window: three slanted lines
pub(crate) fn grip(app: &App, c: &mut Canvas, x: f64, y: f64) {
    for k in 1..4 {
        let d = 1.0 + 3.5 * k as f64;
        app.stroke(c, [x - d, y - 2.0], [x - 2.0, y - d], 1.2, app.col("text_dim"));
    }
}

pub fn paint(app: &App, c: &mut Canvas) {
    let s = &app.swin;
    if !s.open {
        return;
    }
    let g = geo(app, s);
    let col = |n: &str| app.set.color(&format!("colors.{n}"));
    let (text, dim, hidden, panel, warn) = (col("text"), col("text_dim"), col("text_hidden"), col("panel"), col("warning"));
    let (mx, my) = app.mouse;
    // the frame, the title, the pages
    app.window_box(c, (g.x, g.y, g.w, g.h), TITLE);
    let line = g.y as isize + ((TITLE - 16.0) / 2.0) as isize;
    c.letters_bold(g.x as isize + 10, line, "Settings", text);
    c.letters(g.x as isize + 80, line, "(drag the title to move, the corner to size, Esc closes)", dim);
    let cb = close_button(&g);
    app.plate_word(c, cb, "Close", app.plate_of(cb, false, true), col("strip"));
    app.sunk_in(c, (g.x + 4.0, g.y + TITLE + 3.0, g.pane - 6.0, g.h - TITLE - 7.0), col("tree"));
    let (shown, first) = pages_seen(app, &g);
    let all = pages(app);
    if all.len() > first + shown {
        c.letters((g.x + g.pane - 60.0) as isize, (g.y + 3.0 + g.h - 22.0) as isize, "more", dim);
        app.wedge(c, g.x + g.pane - 16.0, g.y + g.h - 11.0, 3.5, 'v', dim);
    }
    for (n, p) in all.into_iter().skip(first).take(shown).enumerate() {
        let y = g.y + TITLE + 8.0 + n as f64 * (g.row + 6.0);
        let bar = (g.x + 5.0, y - 2.0, g.pane - 8.0, g.row + 4.0);
        if p == s.page || inside(mx, my, bar) {
            app.row_bar(c, bar, p == s.page, col("tree"));
        }
        c.letters(g.x as isize + 12, y as isize + 2, fit(page_name(p), g.pane - 20.0), text);
    }
    let rx = g.x + g.pane + 8.0;
    let width = g.x + g.w - rx - 12.0;
    // the message line
    if !s.msg.is_empty() {
        c.letters(rx as isize, (g.y + g.h - 19.0) as isize, fit(&s.msg, width - 12.0), if s.msg.starts_with('!') { warn } else { dim });
    }
    // the grip
    grip(app, c, g.x + g.w, g.y + g.h);
    if s.page == Page::Ribbon {
        return ribbon_page::paint(app, c, &g);
    }
    if s.page == Page::Look {
        return look_page::paint(app, c, &g);
    }
    // the form
    if let Some(f) = &s.form {
        let [ok, cancel] = form_buttons(&g);
        app.plate(c, ok, "Add", true, true);
        app.plate(c, cancel, "Cancel", false, true);
        c.letters(rx as isize + 170, g.tool_y as isize + 2, fit(&format!("new row of {}   (* = required)", f.kind.label()), g.x + g.w - rx - 178.0), text);
        let (box_x, box_w) = (rx + 200.0, 288.0);
        for n in 0..form_rows(app) {
            let Some(fld) = f.kind.fields().get(f.top + n) else { break };
            let y = g.area_y + n as f64 * g.row;
            let at = f.top + n;
            let label = format!("{}{}", fld.name, if fld.required { " *" } else { "" });
            c.letters(rx as isize, y as isize + 2, fit(&label, 194.0), if fld.required { text } else { dim });
            app.field(c, (box_x - 2.0, y, box_w + 4.0, g.row - 1.0), &f.values[at], at == f.focus, text);
            let hint_x = box_x + box_w + 10.0;
            c.letters(hint_x as isize, y as isize + 2, fit(fld.hint, g.x + g.w - hint_x - 8.0), hidden);
        }
        if f.values.len() > form_rows(app) {
            c.letters((g.x + g.w - 160.0) as isize, g.tool_y as isize + 2, &format!("{}-{} of {}", f.top + 1, (f.top + form_rows(app)).min(f.values.len()), f.values.len()), dim);
        }
        return;
    }
    // the toolbar and the heading of the columns
    let (head, info) = match s.page {
        Page::Table(k) => {
            let b = add_button(&g);
            app.plate(c, b, "Add row", false, true);
            let (on, off) = (s.lines.iter().filter(|l| l.check == Some(true)).count(), s.lines.iter().filter(|l| l.check == Some(false)).count());
            (k.0.head.to_string(), format!("{on} on, {off} off   ({})", k.place(&app.set)))
        }
        Page::Numbers => (format!("   {:<28} {:<12} {}", "number", "value", "where it is read"), String::from("click a value, type (2e-5), Enter writes it, Esc cancels; counts for what is made from now on")),
        Page::Interface => (format!("   {:<28} {:<12} {}", "number", "value", "unit, range"), String::from("click a value, type, Enter writes it, Esc cancels; counts at once")),
        Page::Addons => (String::from("   add-on      what it is"), String::from("a click switches an add-on; its buttons, pages, tables and commands follow at once")),
        _ => (format!("   {:<30} {:<14} {}", "setting", "value", "what it does"), String::from("click a value, type, Enter writes it, Esc cancels")),
    };
    let info_x = if matches!(s.page, Page::Table(_)) { rx + 112.0 } else { rx };
    c.letters(info_x as isize, g.tool_y as isize + 2, fit(&info, g.x + g.w - info_x - 8.0), dim);
    c.letters_columns(rx, (g.tool_y + g.row + 3.0) as isize, &head, width, dim);
    app.sunk_in(c, (rx - 4.0, g.area_y - 3.0, g.x + g.w - rx - 1.0, g.rows as f64 * g.row + 5.0), col("tree"));
    // the rows
    for n in 0..g.rows {
        let Some(l) = s.lines.get(s.top + n) else { break };
        let y = g.area_y + n as f64 * g.row;
        if l.head {
            c.fall(rx - 2.0, y, g.x + g.w - rx - 12.0, g.row - 1.0, [2.0; 4], panel, col("strip"));
            c.letters_bold(rx as isize + 4, y as isize + 1, fit(&l.text, width - 30.0), text);
            continue;
        }
        if inside(mx, my, (rx, y, g.x + g.w - rx - 8.0, g.row)) && s.drag == 0 && l.id != Id::None {
            app.row_bar(c, (rx - 2.0, y, g.x + g.w - rx - 12.0, g.row - 1.0), false, col("tree"));
        }
        let editing = matches!((&l.id, &s.edit), (Id::Key(k), Some(e)) if *k == e.0);
        if editing {
            app.row_bar(c, (rx - 2.0, y, g.x + g.w - rx - 12.0, g.row - 1.0), true, col("tree"));
        }
        let mut x = rx;
        if let Some(on) = l.check {
            app.tick(c, x + 2.0, y + 2.0, on, true);
            x += 22.0;
        } else if matches!(l.id, Id::Key(_)) {
            if let Some(rgb) = l.swatch {
                swatch(app, c, (x + 2.0, y + 2.0, 14.0, 14.0), rgb);
            }
            x += 22.0;
        }
        let used = if l.removable { 90.0 } else { 0.0 };
        let color = if l.check == Some(false) { hidden } else { text };
        c.letters_columns(x + 2.0, y as isize + 1, &l.text, g.x + g.w - x - 14.0 - used, color);
        if l.removable {
            let b = remove_button(&g, y);
            let b = (b.0, b.1, b.2 - 8.0, b.3 - 1.0);
            app.plate_word(c, b, "Remove", if inside(mx, my, b) { Plate::Over } else { Plate::Plain }, col("tree"));
        }
    }
    // the slider
    if s.lines.len() > g.rows {
        app.scroll_bar(c, (g.x + g.w - 13.0, g.area_y, 7.0, g.rows as f64 * g.row), g.rows as f64 / s.lines.len() as f64, s.top as f64 / s.lines.len() as f64);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_a_code_shows_is_set_on_the_page_program() {
        let mut a = App::new(Settings::defaults());
        a.sized(1400, 900);
        open(&mut a);
        a.swin.page = Page::Program;
        refresh(&mut a);
        let at = a.swin.lines.iter().position(|l| l.id == Id::Key(String::from("code.open_shows"))).expect("a line of its own");
        let head = a.swin.lines[..at].iter().rev().find(|l| l.head).unwrap();
        assert!(head.text.starts_with("code "), "{}", head.text);
        for (word, taken) in [("both", true), ("panel", false)] {
            a.swin.top = at;
            let g = geo(&a, &a.swin);
            press(&mut a, g.x + g.pane + 60.0, g.area_y + g.row / 2.0, "left");
            assert_eq!(a.swin.edit.as_ref().map(|e| e.0.as_str()), Some("code.open_shows"), "{}", a.note);
            (0..20).for_each(|_| key(&mut a, '\x08'));
            word.chars().for_each(|c| key(&mut a, c));
            key(&mut a, '\n');
            assert_eq!(a.set.s("code.open_shows"), "both");
            assert_eq!(a.swin.edit.is_none(), taken, "{}", a.note);
        }
        assert!(a.note.contains("one of parameters, code, both"), "{}", a.note);
    }

    #[test]
    fn values_are_checked() {
        assert_eq!(check_value("mouse.edge_pixels", "7", "9").unwrap(), "9");
        assert_eq!(check_value("mouse.edge_pixels", "7", " 8,5 ").unwrap(), "8.5");
        assert!(check_value("mouse.edge_pixels", "7", "abc").is_err());
        assert!(check_value("mouse.edge_pixels", "7", "").is_err());
        assert!(check_value("mouse.edge_pixels", "7", "inf").is_err());
        assert_eq!(check_value("colors.text", "#d8dde4", "#FFAA00").unwrap(), "#ffaa00");
        assert!(check_value("colors.text", "#d8dde4", "red").is_err());
        assert!(check_value("view.theme", "dark", "blue").is_err());
        assert_eq!(check_value("sheet.square_tolerance_deg", "1e-9", "1e-7").unwrap(), "1e-7");
        assert!(check_value("sheet.square_tolerance_deg", "1e-9", "-1").is_err() && check_value("sheet.square_tolerance_deg", "1e-9", "0").is_ok());
        assert!(check_value("sheet.edge_lighten", "0.25", "1.5").is_err() && check_value("sheet.slanted_start", "0.45", "1").is_ok());
        assert!(check_value("sheet.slanted_full_deg", "45", "0").is_err() && check_value("sheet.edge_colors", "on", "red").is_err());
        assert!(check_value("sheet.library_file", "sheet-steel.lua", "../x.lua").is_err());
        assert!(check_value("keys.line", "L", "").is_err());
    }

    #[test]
    fn a_row_added_in_the_settings_window_is_in_the_table_lists_without_a_restart() {
        let mut a = App::new(Settings::defaults());
        a.script("size 1000 700; rect from 0 0 to 200 100").unwrap();
        a.key('\t');
        a.key('j');
        // the rows of the thickness list (tables.rs)
        let thick = |a: &App| crate::tables::find("thickness").unwrap().0.rows(a).unwrap().rows.into_iter().map(|r| r.cells).collect::<Vec<_>>();
        assert!(thick(&a).iter().all(|r| r[0] != "7.5"));
        // a new material with its own thicknesses: its table has them at once (a thickness added to
        // the sheet file shows for a material when the thickness list of that material has it)
        new_form(&mut a, Kind::Materials);
        let form = a.swin.form.as_mut().unwrap();
        (form.values[0], form.values[1], form.values[4]) = (String::from("Test alloy"), String::from("3.5"), String::from("1 2 7.5"));
        submit_form(&mut a);
        assert!(a.swin.form.is_none(), "{}", a.note);
        a.sheet_material = String::from("Test alloy");
        let t = thick(&a);
        assert_eq!(t.iter().map(|r| r[0].clone()).collect::<Vec<_>>(), vec!["1", "2", "7.5"]);
        // and a row of the sheet file: its radius and K are in the table row of that thickness
        new_form(&mut a, Kind::Sheet);
        let form = a.swin.form.as_mut().unwrap();
        (form.values[0], form.values[1], form.values[2]) = (String::from("7.5"), String::from("12"), String::from("0.4"));
        submit_form(&mut a);
        assert!(a.swin.form.is_none(), "{}", a.note);
        a.sheet_material = a.lib.material.clone();
        let row = a.lib.row(7.5);
        assert_eq!((row.r, row.k), (12.0, Some(0.4)));
    }
}
