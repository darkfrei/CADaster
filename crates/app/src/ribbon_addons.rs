// the tabs of the add-ons in a ribbon set. A set file (settings\ribbons\<name>.lua) holds the
// rows of the CORE only; every add-on that is on puts its own rows into the set that is shown:
// from its file addons\<add-on>\ribbon-<set>.lua (written with its built-in rows when missing),
// right after the tab it names (the sheet-metal add-on: "Sheet" after "Model" in the set
// default, "Sheet Metal" after "File" in the set direct). An add-on that is off has no tab, no
// button and no line in a corner menu of any set. The settings window edits the merged rows;
// `split` gives every add-on its rows back and the core the rest, so each file keeps its own.
use crate::app::App;
use crate::addons;
use crate::ribbon::{self, Entry, SetLook};

/// the file of the rows of an add-on in a set
pub(crate) fn file(base: &std::path::Path, addon: &str, set: &str) -> std::path::PathBuf {
    crate::places::addon_dir(base, addon).join(format!("ribbon-{set}.lua"))
}

fn file_name(addon: &str, set: &str) -> String {
    format!("addons/{addon}/ribbon-{set}.lua")
}

/// does a row belong to an add-on in this set: it stands in the add-on's tab, or its own
/// command line belongs to the add-on
pub(crate) fn owns(addon: &str, set: &str, e: &Entry) -> bool {
    e.tab == addons::ribbon_place(addon, set).0 || addons::owner_of_run(&e.run) == Some(addon)
}

/// the owner of a row among all add-ons
fn owner(set: &str, e: &Entry) -> Option<&'static str> {
    addons::ADDONS.iter().copied().find(|a| owns(a, set, e))
}

/// the rows of the core and the rows of each add-on (every add-on of the list, empty ones too)
pub(crate) fn split(set: &str, entries: &[Entry]) -> (Vec<Entry>, Vec<(&'static str, Vec<Entry>)>) {
    let mut core = vec![];
    let mut parts: Vec<(&'static str, Vec<Entry>)> = addons::ADDONS.iter().map(|a| (*a, vec![])).collect();
    for e in entries {
        match owner(set, e).and_then(|a| parts.iter_mut().find(|p| p.0 == a)) {
            Some(p) => p.1.push(e.clone()),
            None => core.push(e.clone()),
        }
    }
    (core, parts)
}

/// the text of the file of an add-on's rows
fn text_of(addon: &str, set: &str, rows: &[Entry]) -> String {
    let (tab, after) = addons::ribbon_place(addon, set);
    let mut s = format!(
        "--[[\n  CADaster: the buttons of the add-on {addon} ({}) in the ribbon set {set}. Format: LuaML,\n  the rows as in settings\\ribbons\\{set}.lua (see the comment at the top of that file). The\n  program puts these rows into the set while the add-on is on (setting addons.{addon}); its tab\n  {tab} stands after the tab {after}. The settings window (page Ribbon) writes this file when\n  you change one of these buttons.\n]]\n\nribbon = {{\n",
        addons::title(addon)
    );
    for e in rows {
        s.push_str("  ");
        s.push_str(&ribbon::row_text(e));
        s.push('\n');
    }
    s.push_str("}\n");
    s
}

/// the rows of an add-on in a set: its file (when this run uses files; written with `start` or
/// the built-in rows when it is missing), else the built-in rows. A note line when the file had
/// trouble
fn rows_of(app: &App, addon: &str, set: &str, start: Vec<Entry>) -> (Vec<Entry>, String) {
    let builtin = addons::ribbon_rows(addon, set);
    if !app.swin.files {
        return (builtin, String::new());
    }
    let path = file(&app.folder(), addon, set);
    match std::fs::read_to_string(&path) {
        Ok(text) => {
            let r = ribbon::read_owned(&text, ribbon::registry(), &builtin, SetLook::default(), set == crate::ribbon_sets::DEFAULT, &file_name(addon, set), Some(addon));
            let mut note = r.note();
            if r.rewrite {
                if let Err(e) = std::fs::write(&path, text_of(addon, set, &r.entries)) {
                    note = format!("! {} not written: {e}", file_name(addon, set));
                }
            }
            (r.entries, note)
        }
        Err(_) => {
            let rows = if start.is_empty() { builtin } else { start };
            let _ = std::fs::create_dir_all(crate::places::addon_dir(&app.folder(), addon));
            let note = match std::fs::write(&path, text_of(addon, set, &rows)) {
                Ok(()) => String::new(),
                Err(e) => format!("! {} not written: {e}", file_name(addon, set)),
            };
            (rows, note)
        }
    }
}

/// the rows that are shown for the core rows of a set: the rows of the add-ons that are off are
/// gone (also from the corner menus), the rows of each add-on that is on stand after its tab.
/// `core` may still hold rows of an add-on (a set file of 0.0.43): they are taken out and, when
/// the add-on has no file of its own yet, become its file. Returns the rows and a note line
pub(crate) fn merge(app: &App, set: &str, core: Vec<Entry>) -> (Vec<Entry>, String) {
    let (core, taken) = split(set, &core);
    let mut notes: Vec<String> = vec![];
    let mut out: Vec<Entry> = core
        .into_iter()
        .map(|mut e| {
            e.menu.retain(|m| addons::owner_of_run(&m.run).is_none_or(|a| addons::is_on(app, a)));
            e
        })
        .collect();
    for (addon, old) in taken {
        if !addons::is_on(app, addon) {
            continue;
        }
        let (rows, note) = rows_of(app, addon, set, old);
        if !note.is_empty() {
            notes.push(note);
        }
        let (_, after) = addons::ribbon_place(addon, set);
        let at = out.iter().rposition(|e| e.tab == after).map_or(out.len(), |p| p + 1);
        out.splice(at..at, rows);
    }
    (out, notes.join(" | "))
}

/// the lines of a list without those of add-ons that are off
pub(crate) fn lines_on(app: &App, lines: Vec<Entry>) -> Vec<Entry> {
    lines.into_iter().filter(|m| addons::owner_of_run(&m.run).is_none_or(|a| addons::is_on(app, a))).collect()
}

/// the built-in rows of a set with the built-in rows of every add-on that is on (Reset of the
/// settings window)
pub(crate) fn builtin_merged(app: &App, set: &str, core: Vec<Entry>) -> Vec<Entry> {
    let (mut out, _) = split(set, &core);
    for addon in addons::ADDONS.iter().filter(|a| addons::is_on(app, a)) {
        let (_, after) = addons::ribbon_place(addon, set);
        let at = out.iter().rposition(|e| e.tab == after).map_or(out.len(), |p| p + 1);
        out.splice(at..at, addons::ribbon_rows(addon, set));
    }
    out
}

/// a set file of 0.0.43 that still holds rows of an add-on (the tab Sheet of the set default):
/// those rows go to the file of the add-on when it has none yet (also when the add-on is off,
/// so nothing the person changed is lost). Returns the core rows when something was taken out
/// (the caller writes the set file again), None when the file held no rows of an add-on
pub(crate) fn migrate(app: &App, set: &str, entries: &[Entry]) -> Option<Vec<Entry>> {
    let (core, parts) = split(set, entries);
    if core.is_empty() || parts.iter().all(|p| p.1.is_empty()) {
        return None;
    }
    for (addon, rows) in parts.into_iter().filter(|p| !p.1.is_empty()) {
        let path = file(&app.folder(), addon, set);
        if !path.exists() {
            let _ = std::fs::create_dir_all(crate::places::addon_dir(&app.folder(), addon));
            std::fs::write(&path, text_of(addon, set, &rows)).ok()?;
        }
    }
    Some(core)
}

/// writes the rows the settings window changed: the core rows to the set file, each add-on's rows
/// to its own file (only add-ons that are on: the rows of one that is off are not shown, so its
/// file stays as it is)
pub(crate) fn write(app: &App, entries: &[Entry]) -> Result<(), String> {
    let set = app.ribbon.name.clone();
    let (core, parts) = split(&set, entries);
    let path = crate::places::ribbon_set_file(&app.folder(), &set);
    std::fs::write(&path, ribbon::text_with(&core, &app.ribbon.look)).map_err(|e| format!("{} could not be written: {e}", crate::ribbon_sets::file_name(&set)))?;
    for (addon, rows) in parts.into_iter().filter(|p| addons::is_on(app, p.0)) {
        let _ = std::fs::create_dir_all(crate::places::addon_dir(&app.folder(), addon));
        std::fs::write(file(&app.folder(), addon, &set), text_of(addon, &set, &rows)).map_err(|e| format!("{} could not be written: {e}", file_name(addon, &set)))?;
    }
    Ok(())
}

/// an add-on was switched: the shown set is built again (the open tab stays when it is still there)
pub(crate) fn rebuild(app: &mut App) {
    let name = app.ribbon.name.clone();
    crate::ribbon_sets::reshow(app, &name);
}
