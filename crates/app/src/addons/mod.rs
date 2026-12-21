// add-ons: everything that is not the core of the program (sketch, bodies, tree, files)
// lives in a folder of its own here, one folder per add-on. The core may call an add-on;
// an add-on uses the kernel and the plain types of the core, never the window.
//
//   sheet/    sheet metal: flanges on single sides of a plate (more of the sheet code still
//             lies in doc.rs, model.rs and the panels and will move here step by step)
//
// Text commands of an add-on carry its name: `sheet.plate`, `sheet.box`. The core knows only
// this one hook: a word with a dot (or the bare name of an add-on, or an old word that moved
// into one) goes to `normalize`, which hands it to the add-on. A new add-on adds one line to
// each of the three functions below and a file ops.rs of its own.
pub mod sheet;

use crate::pairs::{Ctx, Norm};

/// the names of the add-ons. A new add-on: a name here, an arm in `owns_word`, `title`,
/// `ribbon_place` and `ribbon_rows` below, and a row addons.<name> in settings.rs DEFAULTS.
/// Nothing else in the program may test for an add-on by its name: ask `is_on`.
pub(crate) const ADDONS: &[&str] = &["sheet"];

/// the setting that switches an add-on on or off
pub(crate) fn key_of(name: &str) -> String {
    format!("addons.{name}")
}

/// is the add-on switched on (the setting addons.<name>; anything but "off" is on)
pub(crate) fn is_on(app: &crate::app::App, name: &str) -> bool {
    on_in(&app.set, name)
}

/// the same from the settings alone
pub(crate) fn on_in(set: &crate::settings::Settings, name: &str) -> bool {
    set.s(&key_of(name)).trim() != "off"
}

/// the tables of an add-on (tables.rs): their list windows, `table <name> ...` and the
/// preferred / used columns. A table of an add-on that is off is not offered.
pub(crate) fn tables(name: &str) -> &'static [&'static dyn crate::tables::TableImpl] {
    match name {
        "sheet" => sheet::tables::TABLES,
        _ => &[],
    }
}

/// the lines of help an add-on has for its commands (the help box of a tool panel)
pub(crate) fn help(name: &str) -> &'static str {
    match name {
        "sheet" => sheet::ops::OPERATIONS,
        _ => "",
    }
}

/// the words of an add-on's command whose form pairs.rs does not know
pub(crate) fn help_words(cmd: &str) -> Option<&'static str> {
    (cmd == "sheet.flange").then_some(sheet::ops::FLANGE_WORDS)
}

/// what the settings window and the notes call an add-on
pub(crate) fn title(name: &str) -> &'static str {
    match name {
        "sheet" => "sheet metal",
        _ => "an add-on",
    }
}

/// the add-on a command word belongs to: `sheet.plate`, the bare name `sheet`, and the old core
/// words that moved into it (`tray`, `box`, `flat`, `clashes`, `flange`)
pub(crate) fn owner_of_word(word: &str) -> Option<&'static str> {
    let head = word.split('.').next().unwrap_or("");
    if let Some(a) = ADDONS.iter().find(|a| **a == head) {
        return Some(a);
    }
    ADDONS.iter().copied().find(|a| owns_word(a, word))
}

// the words of an add-on that carry no dot
fn owns_word(name: &str, word: &str) -> bool {
    match name {
        "sheet" => sheet::ops::moved(word).is_some() || word == "flange",
        _ => false,
    }
}

/// the add-on a `ui <id>` action belongs to (its id starts with the name of the add-on)
pub(crate) fn owner_of_action(id: &str) -> Option<&'static str> {
    let head = id.split('.').next().unwrap_or("");
    ADDONS.iter().copied().find(|a| *a == head)
}

/// the add-on a command line belongs to: its first command that belongs to one
pub(crate) fn owner_of_run(run: &str) -> Option<&'static str> {
    for part in run.split(';') {
        let mut w = part.split_whitespace();
        match w.next() {
            Some("ui") => {
                if let Some(a) = w.next().and_then(owner_of_action) {
                    return Some(a);
                }
            }
            Some(word) => {
                if let Some(a) = owner_of_word(word) {
                    return Some(a);
                }
            }
            None => {}
        }
    }
    None
}

/// the one line that refuses a thing of an add-on that is off
pub(crate) fn off_line(name: &str) -> String {
    format!("! the add-on {name} ({}) is off; switch it on with: set {} on (or the settings window, page Ribbon, Add-ons)", title(name), key_of(name))
}

/// a command typed or clicked NOW (App::run) that belongs to an add-on that is off: the line
/// that refuses it. A project that is read or replayed does not come here (App::load and the
/// undo use run_quiet and the log), so old projects with such commands still open
pub(crate) fn refused(app: &crate::app::App, cmd: &str) -> Option<String> {
    let owner = owner_of_run(cmd)?;
    (!is_on(app, owner)).then(|| off_line(owner))
}

/// a key char of an action of an add-on that is off (a key typed in the window)
pub(crate) fn refused_key(app: &crate::app::App, c: char) -> Option<String> {
    let a = crate::ribbon::registry().actions.iter().find(|a| a.key == c)?;
    let owner = owner_of_action(a.id)?;
    (!is_on(app, owner)).then(|| off_line(owner))
}

/// the lines of the list of the add-ons in the settings window: "sheet: on   (sheet metal)"
pub(crate) fn switch_lines(app: &crate::app::App) -> Vec<String> {
    ADDONS.iter().map(|a| format!("{a}: {}  ({})", if is_on(app, a) { "on" } else { "off" }, title(a))).collect()
}

/// `set addons.<name> on|off`: keeps the setting (in the file when this run uses files) and
/// builds the ribbon again; the model is not touched
pub(crate) fn switch(app: &mut crate::app::App, name: &str, value: &str) -> bool {
    if !ADDONS.contains(&name) {
        app.note = format!("! there is no add-on {name}; add-ons: {}", ADDONS.join(", "));
        return false;
    }
    let on = match value.trim() {
        "on" => true,
        "off" => false,
        _ => {
            app.note = format!("! {}: on or off", key_of(name));
            return false;
        }
    };
    let key = key_of(name);
    let word = if on { "on" } else { "off" };
    if app.swin.files {
        let dir = app.folder();
        if let Err(e) = app.set.put_checked(&dir, &key, word) {
            app.note = format!("! {e}");
            return false;
        }
    } else {
        app.set.put_quiet(&key, word);
    }
    crate::ribbon_addons::rebuild(app);
    if !on {
        close_panels(app, name);
    }
    app.note = format!("the add-on {name} ({}) is {word}; ribbon tabs: {}", title(name), app.ribbon.layout.tabs.join(", "));
    true
}

/// a panel of an add-on that is switched off closes (its tool is gone)
fn close_panels(app: &mut crate::app::App, name: &str) {
    match name {
        "sheet" => {
            app.flange = None;
            app.boxing = None;
        }
        _ => {}
    }
}

/// the actions and default rows of an add-on (ribbon.rs marks them as the add-on's)
pub(crate) fn register(name: &str, r: &mut crate::ribbon::Registry) {
    match name {
        "sheet" => sheet::ribbon::register(r),
        _ => {}
    }
}

/// the place of the tab of an add-on in a ribbon set: its tab and the tab it follows
pub(crate) fn ribbon_place(name: &str, set: &str) -> (&'static str, &'static str) {
    match name {
        "sheet" => sheet::ribbon::place_in(set),
        _ => ("Add-on", "File"),
    }
}

/// a short run of commands that ends with a command of the add-on and works on an empty project
/// (the tests of every combination of add-ons on and off use it)
pub(crate) fn sample(name: &str) -> &'static [&'static str] {
    match name {
        "sheet" => &["part name Plate", "rect from 0 0 to 60 40", "sheet.plate thickness 2 radius 2 k 0.33"],
        _ => &[],
    }
}

/// the built-in rows of an add-on in a ribbon set
pub(crate) fn ribbon_rows(name: &str, set: &str) -> Vec<crate::ribbon::Entry> {
    match name {
        "sheet" => sheet::ribbon::rows_in(set),
        _ => vec![],
    }
}

/// the bare name of an add-on: it does nothing and says what the add-on can do
pub(crate) fn is_addon(word: &str) -> bool {
    ADDONS.contains(&word)
}

/// an old core word that is an operation of an add-on now: the new name
pub(crate) fn moved(word: &str) -> Option<&'static str> {
    sheet::ops::moved(word)
}

/// reads `<addon>.<operation>` (or the bare add-on name, or an old word); the operations of
/// the add-on that run through the core come back as the text the core reads
pub(crate) fn normalize(word: &str, args: &[String], c: &Ctx) -> Result<Norm, String> {
    let addon = word.split('.').next().unwrap_or("");
    match addon {
        "sheet" => sheet::ops::normalize(word, args, c),
        _ if moved(word).is_some() => sheet::ops::normalize(word, args, c),
        _ => Err(format!("{word}: there is no add-on {addon}. Add-ons: {}", ADDONS.join(", "))),
    }
}

#[cfg(test)]
mod tests;
