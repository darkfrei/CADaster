// add-ons: everything that is not the core of the program (sketch, bodies, tree, files)
// lives in a folder of its own here, one folder per add-on. The core may call an add-on;
// an add-on uses the kernel and the plain types of the core.
//
//   sheet/      sheet metal
//   fasteners/  the first library of standard parts: bolts, nuts, washers, studs, threads
//   profiles/   structural profiles as bars of any length (stock, not protected), their cut list
//   library.rs  what every library of standard parts shares: sizes, parts, panel, tables
//   data.rs     a library that is only DATA: the files library.lua and its size table in the
//               folder of the add-on, read at the start; nothing is compiled for it
//   bearings/   rolling bearings: a library in Rust, because its parts have several bodies, its
//               sizes lie in several tables (series) and its numbers follow from a rule
//   gears/      gears and rings: spur, helical, herringbone; the form of the teeth stays a parameter of the part
//   vase/       vases: a section pulled up while it turns and changes its size; the lean of walls
//   pins/       the SAMPLE of such a library: parallel pins and dowels (two .lua files, no Rust)
//
// THE RULE: an add-on is one `Addon` below: a `static ADDON` in addons/<name>/mod.rs with an
// entry in `ADDONS`, or, for a library that data can describe, a file library.lua and no Rust. The rest of the program never tests for an add-on by its name: it walks
// ADDONS, takes what it needs from the description, and asks `is_on`. What an add-on that is
// off does NOT do: write files, show settings pages, tables, panels, ribbon rows or menu
// lines, take keys or typed commands. What still works: a project that holds its commands
// (reading and undo never come through App::run).
pub mod bearings;
pub mod data;
pub mod fasteners;
pub mod gears;
pub mod library;
pub mod profiles;
pub mod sheet;
pub mod vase;

use crate::app::App;
use crate::library_edit::Kind;
use crate::pairs::{Ctx, Form, Norm};
use crate::ribbon::{Entry, Registry};
use crate::tables::TableImpl;
use std::path::{Path, PathBuf};

/// a setting: section.name, starting value, what it means
pub(crate) type Setting = (&'static str, &'static str, &'static str);

/// where the ribbon rows of an add-on stand in a set
pub(crate) struct Place {
    /// its tab; with an empty `after` a tab of the core, in which every row stands at the end
    /// of its group
    pub tab: &'static str,
    /// the add-on brings the tab: it stands after the first of these that is there
    pub after: &'static [&'static str],
}

/// everything the program needs to know of an add-on, in one place
pub(crate) struct Addon {
    /// the first word of its commands and the name of its folder: addons\<name>
    pub name: &'static str,
    pub title: &'static str,
    /// one line for the page Add-ons of the settings window
    pub about: &'static str,
    /// the setting addons.<name>, its starting value (on) and its comment in the file
    pub switch: Setting,
    /// its settings, all named <name>.<something>: they lie in addons\<name>\settings-<name>.lua
    pub settings: &'static [Setting],
    /// the settings window: a page of its own for these settings (None: groups of the page Program)
    pub settings_page: Option<&'static str>,
    /// its files of rows (each is a page of the settings window)
    pub files: &'static [Kind],
    /// files of older versions: the path under the folder of the program, and the new place
    pub old_files: fn(&Path) -> Vec<(String, PathBuf)>,
    /// settings of older versions: the old name and the new one
    pub old_settings: &'static [(&'static str, &'static str)],
    /// its tables (list windows and the command `table`)
    pub tables: &'static [&'static dyn TableImpl],
    /// its operations, one per line (a bare name of the add-on and the help box show them)
    pub operations: &'static str,
    /// its topics of cad_help: "# topic" lines with the text under them
    pub help: &'static str,
    /// topics of the core text that belong to it
    pub topics: &'static [&'static str],
    /// the words of a command whose form pairs.rs cannot tell
    pub help_words: fn(&str) -> Option<&'static str>,
    /// words without a dot that are its commands
    pub words: &'static [&'static str],
    /// words of the core of older versions, and the operation they are now: refused with the
    /// new form in the answer, rewritten in ribbon rows
    pub old_words: &'static [(&'static str, &'static str)],
    /// a line with an old word in the new form (the word and what stands after it)
    pub old_line: fn(&str, &[String]) -> Option<String>,
    /// `ui` ids of older versions and the new ones (rewritten in ribbon rows)
    pub old_actions: &'static [(&'static str, &'static str)],
    /// reads `<name>.<operation>`, the bare name and its old words
    pub normalize: &'static (dyn Fn(&str, &[String], &Ctx) -> Result<Norm, String> + Sync),
    /// the forms of its commands that act on rows (`row <name>`, several rows at once)
    pub row_form: fn(&str) -> Option<&'static Form>,
    /// the command with the values only the window knows; None: nothing to do with it
    pub defaults: fn(&App, &str) -> Option<(String, Vec<String>)>,
    /// the form of a command that makes a part and names it (a library has its own)
    pub form: fn(&str) -> Option<&'static Form>,
    /// such a command with everything its tables know written out; None: nothing to do with it
    pub written: fn(&App, &str) -> Option<Result<profiles::bar::Full, String>>,
    /// commands that change no project (a list, a switch): done here, not logged
    pub interface: fn(&mut App, &str, &str) -> Option<bool>,
    /// a line or a row of one of its lists was chosen; true: it was its list
    pub pick: fn(&mut App, &str, &[(String, String)]) -> bool,
    /// what the parts of an add-on without a `library` are (stock, protected)
    pub parts: Option<library::PartKind>,
    /// a library of standard parts (library.rs)
    pub library: Option<&'static library::PartLibrary>,
    /// its lines in the right-click menus
    pub menu: &'static [&'static str],
    /// its buttons: actions and default rows
    pub register: &'static (dyn Fn(&mut Registry) + Sync),
    pub place: &'static (dyn Fn(&str) -> Place + Sync),
    /// its built-in rows in a ribbon set
    pub rows: &'static (dyn Fn(&str) -> Vec<Entry> + Sync),
    /// a key of one of its actions that the core does not know; true: done
    pub key: fn(&mut App, char) -> bool,
    /// ends what it is doing (it was switched off; its open panel is closed by panels.rs)
    pub close: fn(&mut App),
    /// a short run that ends with a command of the add-on and works on an empty project (the
    /// test of every combination uses it)
    #[cfg_attr(not(test), allow(dead_code))]
    pub sample: &'static [&'static str],
    /// a library that is data: the text of its built-in library.lua (written beside its sizes)
    pub source: &'static str,
    /// the folder of its translated texts, to come (docs/spec-locale-and-standard-parts.md)
    #[allow(dead_code)]
    pub locale: &'static str,
}

impl Addon {
    /// the start of every description: `static ADDON: Addon = Addon { name: .., ..Addon::NONE }`
    pub(crate) const NONE: Addon = Addon {
        name: "",
        title: "",
        about: "",
        switch: ("", "on", ""),
        settings: &[],
        settings_page: None,
        files: &[],
        old_files: |_| vec![],
        old_settings: &[],
        tables: &[],
        operations: "",
        help: "",
        topics: &[],
        help_words: |_| None,
        words: &[],
        old_words: &[],
        old_line: |_, _| None,
        old_actions: &[],
        normalize: &|w, _, _| Err(format!("{w}: this add-on has no commands")),
        row_form: |_| None,
        defaults: |_, _| None,
        form: |_| None,
        written: |_, _| None,
        interface: |_, _, _| None,
        pick: |_, _, _| false,
        parts: None,
        library: None,
        menu: &[],
        register: &|_| {},
        place: &|_| Place { tab: "", after: &[] },
        rows: &|_| vec![],
        key: |_, _| false,
        close: |_| {},
        sample: &[],
        source: "",
        locale: "locale",
    };
}

/// the add-ons, in the order of their tabs: those written in Rust, then the libraries that are
/// data (the built-in ones and those in the folder of the program, see data.rs). Made once, at
/// the first use: data::read_from must be called before that
pub(crate) static ADDONS: std::sync::LazyLock<Vec<&'static Addon>> = std::sync::LazyLock::new(|| {
    let rust: [&'static Addon; 6] = [&sheet::ADDON, &fasteners::ADDON, &bearings::ADDON, &profiles::ADDON, &vase::ADDON, &gears::ADDON];
    let taken: Vec<&str> = rust.iter().map(|a| a.name).collect();
    rust.iter().copied().chain(data::libraries(&taken)).collect()
});

/// an add-on by its name
pub(crate) fn find(name: &str) -> Option<&'static Addon> {
    let found = ADDONS.iter().copied().find(|a| a.name == name);
    #[cfg(test)]
    let found = found.or_else(|| EXTRA.with(|e| e.borrow().iter().copied().find(|a| a.name == name)));
    found
}

#[cfg(test)]
thread_local! {
    /// libraries only this test knows (find gives them, so their full commands run)
    pub(crate) static EXTRA: std::cell::RefCell<Vec<&'static Addon>> = const { std::cell::RefCell::new(vec![]) };
}

fn names() -> String {
    ADDONS.iter().map(|a| a.name).collect::<Vec<_>>().join(", ")
}

/// the setting that switches an add-on on or off
pub(crate) fn key_of(name: &str) -> String {
    format!("addons.{name}")
}

/// is the add-on switched on (the setting addons.<name>; anything but "off" is on)
pub(crate) fn is_on(app: &App, name: &str) -> bool {
    on_in(&app.set, name)
}

/// the same from the settings alone
pub(crate) fn on_in(set: &crate::settings::Settings, name: &str) -> bool {
    set.s(&key_of(name)).trim() != "off"
}

/// the add-ons that are on
pub(crate) fn all_on(app: &App) -> impl Iterator<Item = &'static Addon> + '_ {
    ADDONS.iter().copied().filter(|a| is_on(app, a.name))
}

/// is the add-on on in the settings file of this folder: asked before the settings are read
/// (places::start makes folders and moves files only for add-ons that are on)
pub(crate) fn on_disk(base: &Path, name: &str) -> bool {
    let read = |p: PathBuf| std::fs::read_to_string(p).ok();
    let file = crate::settings::files()[0];
    let Some(text) = read(crate::places::settings_file(base, file)).or_else(|| read(crate::places::beside(base, file))) else { return true };
    let off = |root: crate::luaml::Table| root.table("addons").and_then(|t| t.text(name)).is_some_and(|v| v.trim() == "off");
    !crate::luaml::read(&text).is_ok_and(off)
}

/// the files of sizes of all add-ons (on or off: a project may need them)
pub(crate) fn size_files() -> Vec<Kind> {
    ADDONS.iter().flat_map(|a| a.files.iter().copied()).filter(|k| k.0.count.is_none()).collect()
}

/// what the settings window and the notes call an add-on
pub(crate) fn title(name: &str) -> &'static str {
    find(name).map_or("an add-on", |a| a.title)
}

/// the words of an add-on's command whose form pairs.rs does not know
pub(crate) fn help_words(cmd: &str) -> Option<&'static str> {
    ADDONS.iter().find_map(|a| (a.help_words)(cmd))
}

/// the add-on a command word belongs to: `sheet.plate`, the bare name `sheet`, and its words
/// without a dot (old words of the core too)
pub(crate) fn owner_of_word(word: &str) -> Option<&'static str> {
    let head = word.split('.').next().unwrap_or("");
    let own = |a: &&Addon| a.words.contains(&word) || a.old_words.iter().any(|w| w.0 == word);
    find(head).or_else(|| ADDONS.iter().copied().find(own)).map(|a| a.name)
}

/// the add-on a `ui <id>` action belongs to (its id starts with the name of the add-on)
pub(crate) fn owner_of_action(id: &str) -> Option<&'static str> {
    let old = |a: &&Addon| a.old_actions.iter().any(|o| o.0 == id);
    find(id.split('.').next().unwrap_or("")).or_else(|| ADDONS.iter().copied().find(old)).map(|a| a.name)
}

/// the add-on a command line belongs to: its first command that belongs to one
pub(crate) fn owner_of_run(run: &str) -> Option<&'static str> {
    run.split(';').find_map(|part| {
        let mut w = part.split_whitespace();
        match w.next()? {
            "ui" => w.next().and_then(owner_of_action),
            "table" => w.next().and_then(crate::tables::find).and_then(|t| t.1),
            word => owner_of_word(word),
        }
    })
}

/// the add-on a setting belongs to: its first part is the name of the add-on
pub(crate) fn owner_of_setting(key: &str) -> Option<&'static str> {
    key.split_once('.').and_then(|k| find(k.0)).map(|a| a.name)
}

/// the new name of a setting that moved into an add-on
pub(crate) fn new_setting(old: &str) -> Option<&'static str> {
    ADDONS.iter().find_map(|a| a.old_settings.iter().find(|o| o.0 == old)).map(|o| o.1)
}

/// the one line that refuses a thing of an add-on that is off
pub(crate) fn off_line(name: &str) -> String {
    format!("! the add-on {name} ({}) is off; switch it on with: set {} on (or the settings window, page Add-ons)", title(name), key_of(name))
}

/// off_line when this owner is an add-on that is off
fn refusal(app: &App, owner: Option<&str>) -> Option<String> {
    owner.filter(|a| !is_on(app, a)).map(off_line)
}

/// a command typed or clicked NOW (App::run) that belongs to an add-on that is off: the line
/// that refuses it. A project that is read or replayed does not come here (App::load and the
/// undo use run_quiet and the log), so old projects with such commands still open
pub(crate) fn refused(app: &App, cmd: &str) -> Option<String> {
    refusal(app, owner_of_run(cmd))
}

/// commands of an add-on that only change what is seen: not logged, not undone (macros.rs)
pub(crate) fn interface_command(app: &mut crate::app::App, word: &str, rest: &str) -> Option<bool> {
    sheet::unfold_play::command(app, word, rest).or_else(|| ADDONS.iter().find_map(|a| (a.interface)(app, word, rest)))
}

/// a key char of an action of an add-on that is off (a key typed in the window)
pub(crate) fn refused_key(app: &App, c: char) -> Option<String> {
    let a = crate::ribbon::registry().actions.iter().find(|a| a.key == c)?;
    refusal(app, owner_of_action(a.id))
}

/// `set <key> ...` of an add-on that is off, or of a setting that has a new name
pub(crate) fn refused_setting(app: &App, key: &str) -> Option<String> {
    if let Some(new) = new_setting(key) {
        return Some(format!("! {key}: this setting has a new name. It is: {new}"));
    }
    refusal(app, owner_of_setting(key))
}

/// a line of a right-click menu is offered: it is no line of an add-on that is off
pub(crate) fn menu_on(app: &App, line: &str) -> bool {
    ADDONS.iter().all(|a| !a.menu.contains(&line) || is_on(app, a.name))
}

/// a key char of an action of an add-on; true: the add-on took it (the buttons that open a
/// panel are taken before: panels.rs)
pub(crate) fn key(app: &mut App, c: char) -> bool {
    ADDONS.iter().any(|a| (a.key)(app, c))
}

/// the lines of the list of the add-ons: "sheet: on   (sheet metal)"
pub(crate) fn switch_lines(app: &App) -> Vec<String> {
    ADDONS.iter().map(|a| format!("{}: {}  ({})", a.name, if is_on(app, a.name) { "on" } else { "off" }, a.title)).collect()
}

/// `set addons.<name> on|off`: keeps the setting (in the file when this run uses files) and
/// builds the ribbon again; the model is not touched
pub(crate) fn switch(app: &mut App, name: &str, value: &str) -> bool {
    let Some(a) = find(name) else {
        app.note = format!("! there is no add-on {name}; add-ons: {}", names());
        return false;
    };
    let word = match value.trim() {
        w @ ("on" | "off") => w,
        _ => {
            app.note = format!("! {}: on or off", key_of(name));
            return false;
        }
    };
    let key = key_of(name);
    if app.swin.files {
        let dir = app.folder();
        if let Err(e) = app.set.put_checked(&dir, &key, word) {
            app.note = format!("! {e}");
            return false;
        }
    } else {
        app.set.put_quiet(&key, word);
    }
    after_switch(app, a);
    app.note = format!("the add-on {name} ({}) is {word}; ribbon tabs: {}", a.title, app.ribbon.layout.tabs.join(", "));
    true
}

/// what follows a change of addons.<name>, however it was made: the ribbon and the settings
/// window are built again; an add-on that is on now writes the files it lacks, the panels and
/// lists of one that is off close
pub(crate) fn after_switch(app: &mut App, a: &'static Addon) {
    if is_on(app, a.name) {
        if app.swin.files {
            // the start did not touch its folder while it was off
            let dir = app.folder();
            crate::places::start(&dir);
            app.set.write_addon(&dir, a.name);
            crate::settings_window::reload(app);
        }
    } else {
        (a.close)(app);
        crate::panels::leave_of(app, a.name);
        let own = |name: &str| a.tables.iter().any(|t| t.name() == name || t.kind() == name);
        if app.pui.list.as_ref().is_some_and(|l| own(l.table)) {
            (app.popup, app.pui.list, app.pui.editor, app.pui.confirm) = (None, None, None, None);
        }
        app.pui.help = None;
    }
    crate::ribbon_addons::rebuild(app);
    crate::settings_window::addon_switched(app);
}

/// an old core word that is an operation of an add-on now: the new name
pub(crate) fn moved(word: &str) -> Option<&'static str> {
    ADDONS.iter().find_map(|a| a.old_words.iter().find(|w| w.0 == word)).map(|w| w.1)
}

/// a line of a ribbon row or a macro with an old word of the core or an old `ui` id, in the
/// words of the add-on; None: nothing old in it. (The old words of the sheet add-on had another
/// form: pairs.rs `migrate_run_noted` knows them.)
pub(crate) fn new_line(word: &str, args: &[String]) -> Option<String> {
    if word == "ui" {
        let id = args.first()?;
        return ADDONS.iter().find_map(|a| a.old_actions.iter().find(|o| o.0 == id)).map(|o| format!("ui {}", o.1));
    }
    ADDONS.iter().find_map(|a| (a.old_line)(word, args))
}

/// is this the bare name of an add-on (it does nothing and says what the add-on can do)
pub(crate) fn is_addon(word: &str) -> bool {
    find(word).is_some()
}

/// the form of a command of an add-on that acts on rows
pub(crate) fn row_form(cmd: &str) -> Option<&'static Form> {
    ADDONS.iter().find_map(|a| (a.row_form)(cmd))
}

/// reads `<addon>.<operation>` (or the bare add-on name, or an old word); the operations of
/// the add-on that run through the core come back as the text the core reads
pub(crate) fn normalize(word: &str, args: &[String], c: &Ctx) -> Result<Norm, String> {
    match owner_of_word(word).and_then(find) {
        Some(a) => (a.normalize)(word, args, c),
        None => Err(format!("{word}: there is no add-on {}. Add-ons: {}", word.split('.').next().unwrap_or(""), names())),
    }
}

/// the command with the values only the window knows (settings, sheet table) written in
pub(crate) fn window_defaults(app: &App, cmd: &str) -> (String, Vec<String>) {
    let of = |a: &&Addon| a.library.and_then(|l| library::window_defaults(app, l, cmd)).or_else(|| (a.defaults)(app, cmd));
    ADDONS.iter().find_map(of).unwrap_or((cmd.to_string(), vec![]))
}

/// the form of a command that makes a standard part: the line gives a name to a row
pub(crate) fn form_words(cmd: &str) -> Option<&'static Form> {
    ADDONS.iter().find_map(|a| a.library.and_then(|l| library::form_of(l, cmd)).or_else(|| (a.form)(cmd)))
}

pub(crate) fn makes_row(cmd: &str) -> bool {
    form_words(cmd).is_some()
}

/// a standard part named by its size, with every number of the size table written out, as the
/// project keeps it; None: not such a command
pub(crate) fn written_out(lib: &crate::library::Library, cmd: &str) -> Option<Result<String, String>> {
    ADDONS.iter().filter_map(|a| a.library).find_map(|l| library::written_out(lib, l, cmd))
}

/// the same for an add-on that asks more than its size table (what is switched on, settings);
/// with what was filled in and a warning
pub(crate) fn filled(app: &App, cmd: &str) -> Option<Result<profiles::bar::Full, String>> {
    ADDONS.iter().find_map(|a| (a.written)(app, cmd))
}

/// a line or a row of a list was chosen that belongs to an add-on
pub(crate) fn picked(app: &mut App, kind: &str, row: &[(String, String)]) -> bool {
    ADDONS.iter().any(|a| (a.pick)(app, kind, row))
}

#[cfg(test)]
mod tests;
