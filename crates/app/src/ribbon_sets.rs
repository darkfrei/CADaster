// ribbon SETS: one person may keep several ribbons and switch between them. Every file *.lua in
// the folder settings/ribbons is a set (places::ribbons); the setting view.ribbon names the one
// that is shown. Two sets are built in: "default" (the ribbon of before; its file was
// settings/ribbon.lua up to 0.0.42, places.rs moves it once) and "direct" (laid out like a
// direct-modeling CAD: ribbon_direct.rs). The file of a built-in set is written with its rows
// when it is missing; a file that is there is never overwritten by this.
//
// The text command `ribbon` (interface, not in the project log, like `ui`):
//   ribbon             lists the sets and marks the one shown
//   ribbon set <name>  shows that set (and keeps it in view.ribbon)
//   ribbon next        shows the next set of the list
use crate::app::App;
use crate::ribbon::{self, Entry, Read, SetLook};

/// the set that is shown when nothing else is asked for
pub(crate) const DEFAULT: &str = "default";
/// the sets the program brings
pub(crate) const BUILT_IN: [&str; 2] = [DEFAULT, "direct"];

/// the rows and the look of a built-in set
pub(crate) fn builtin(name: &str) -> Option<(Vec<Entry>, SetLook)> {
    match name {
        DEFAULT => Some((ribbon::registry().default_entries(), SetLook::default())),
        "direct" => Some((crate::ribbon_direct::rows(), crate::ribbon_direct::look())),
        _ => None,
    }
}

/// a name of a set: letters, digits, - and _ (it is the name of a file)
pub(crate) fn valid_name(name: &str) -> bool {
    !name.is_empty() && name.len() <= 40 && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

/// the name of the file of a set as the notes write it
pub(crate) fn file_name(name: &str) -> String {
    format!("ribbons/{name}.lua")
}

/// every set: the built-in ones and (when this run uses files) every *.lua of the folder, sorted
pub(crate) fn names(app: &App) -> Vec<String> {
    let mut out: Vec<String> = BUILT_IN.iter().map(|s| s.to_string()).collect();
    if app.swin.files {
        if let Ok(d) = std::fs::read_dir(crate::places::ribbons(&app.folder())) {
            out.extend(d.flatten().filter(|e| e.path().is_file()).filter_map(|e| e.file_name().into_string().ok()).filter_map(|n| n.strip_suffix(".lua").map(String::from)).filter(|n| valid_name(n)));
        }
    }
    out.sort();
    out.dedup();
    out
}

/// the files of the built-in sets that are missing are written with their rows; returns the
/// sets written
pub(crate) fn write_missing(base: &std::path::Path) -> Result<Vec<String>, String> {
    let _ = std::fs::create_dir_all(crate::places::ribbons(base));
    let mut done = vec![];
    for name in BUILT_IN {
        let path = crate::places::ribbon_set_file(base, name);
        if path.exists() {
            continue;
        }
        let Some((rows, look)) = builtin(name) else { continue };
        crate::keeping::write(&path, builtin_text(name, &rows, &look)).map_err(|e| format!("{} not written: {e}", file_name(name)))?;
        done.push(name.to_string());
    }
    Ok(done)
}

/// the text of the file of a built-in set: the set default as before, the others with the mark
/// line of an untouched built-in layout (ribbon_builtin.rs)
fn builtin_text(name: &str, rows: &[Entry], look: &SetLook) -> String {
    match name {
        DEFAULT => ribbon::text_with(rows, look),
        _ => crate::ribbon_builtin::text(rows, look),
    }
}

fn plain(rows: Vec<Entry>, look: SetLook, name: &str) -> Read {
    Read { entries: rows, skipped: vec![], added: vec![], fallback: None, rewrite: false, look, file: file_name(name), newer: None }
}

/// the rows of a set: from its file (when this run uses files), else the built-in ones
fn read_set(app: &App, name: &str) -> Result<Read, String> {
    let built = builtin(name);
    let (rows, look) = built.clone().unwrap_or_else(|| (ribbon::registry().default_entries(), SetLook::default()));
    if !app.swin.files {
        return built.map(|(r, l)| plain(r, l, name)).ok_or(format!("there is no set {name}"));
    }
    let path = crate::places::ribbon_set_file(&app.folder(), name);
    match std::fs::read_to_string(&path) {
        Ok(text) => {
            // a built-in layout of before that nobody changed gives way to the one of now; a
            // changed one is kept (a note when a newer built-in layout exists)
            let mut newer = None;
            if built.is_some() && name != DEFAULT {
                let now = builtin_text(name, &rows, &look);
                match crate::ribbon_builtin::judge(&text, &now, name) {
                    crate::ribbon_builtin::Verdict::Replace => {
                        crate::keeping::write(&path, &now).map_err(|e| format!("{} not written: {e}", file_name(name)))?;
                        return Ok(plain(rows, look, name));
                    }
                    crate::ribbon_builtin::Verdict::Kept { older: true } => newer = Some(crate::ribbon_builtin::newer_note(name)),
                    _ => {}
                }
            }
            let mut r = ribbon::read_with(&text, ribbon::registry(), &rows, look, name == DEFAULT, &file_name(name));
            r.newer = newer;
            // a file of 0.0.43 with the rows of an add-on: they move to the add-on's own file
            if r.fallback.is_none() {
                if let Some(core) = crate::ribbon_addons::migrate(app, name, &r.entries) {
                    r.entries = core;
                    r.rewrite = true;
                }
            }
            if r.rewrite {
                crate::keeping::write(&path, ribbon::text_with(&r.entries, &r.look)).map_err(|e| format!("{} not written: {e}", file_name(name)))?;
            }
            Ok(r)
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound && built.is_some() => {
            let _ = std::fs::create_dir_all(crate::places::ribbons(&app.folder()));
            crate::keeping::write(&path, builtin_text(name, &rows, &look)).map_err(|e| format!("{} not written: {e}", file_name(name)))?;
            Ok(plain(rows, look, name))
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Err(format!("there is no set {name} ({} is missing)", file_name(name))),
        Err(e) => Err(format!("{} cannot be read: {e}", file_name(name))),
    }
}

/// shows a set; the open tab stays when the new set has a tab of its name, and the 3D view
/// keeps its place in the room under the ribbon. The note of the reading is added.
fn show(app: &mut App, name: &str) -> Result<(), String> {
    let r = read_set(app, name)?;
    let mut note = r.note();
    // the add-ons that are on put in their tabs
    let (rows, more) = crate::ribbon_addons::merge(app, name, r.entries);
    if !more.is_empty() {
        note = if note.is_empty() { more } else { format!("{note} | {more}") };
    }
    let tab = app.ribbon.layout.tabs.get(app.tab_now()).cloned();
    let was = app.bar_h();
    app.ribbon.show(name, rows, r.look);
    app.view.shift[1] += (app.bar_h() - was) / 2.0;
    app.tab_scroll = 0.0;
    ribbon::keep_tab(app, tab);
    ribbon::add_note(app, note);
    Ok(())
}

/// at the start (and by the script word files): the built-in files that are missing are written,
/// the set of view.ribbon is shown (the set default when that one is gone)
pub(crate) fn load_files(app: &mut App) {
    if app.swin.files {
        if let Err(e) = write_missing(&app.folder()) {
            ribbon::add_note(app, format!("! {e}"));
        }
    }
    let mut name = app.set.s("view.ribbon").trim().to_string();
    if !names(app).contains(&name) {
        if !name.is_empty() {
            ribbon::add_note(app, format!("! the ribbon set {name} is not there ({}); the set {DEFAULT} is shown", file_name(&name)));
        }
        name = DEFAULT.to_string();
    }
    if let Err(e) = show(app, &name) {
        ribbon::add_note(app, format!("! {e}; the set {DEFAULT} is shown"));
        let (rows, look) = builtin(DEFAULT).unwrap_or_default();
        let (rows, _) = crate::ribbon_addons::merge(app, DEFAULT, rows);
        app.ribbon.show(DEFAULT, rows, look);
    }
    // the tab that is open at the start (setting start.tab); a name that no tab has: the first one
    let want = app.set.s("start.tab").trim().to_string();
    let at = app.ribbon.layout.tabs.iter().position(|t| t.eq_ignore_ascii_case(&want)).unwrap_or(0);
    app.show_tab(at);
}

/// shows the same set again (an add-on was switched): what it had read is read again
pub(crate) fn reshow(app: &mut App, name: &str) {
    if let Err(e) = show(app, name) {
        ribbon::add_note(app, format!("! {e}"));
    }
}

/// keeps the name of the shown set in view.ribbon (in the file when this run uses files)
fn store(app: &mut App, name: &str) {
    if !app.swin.files {
        app.set.put_quiet("view.ribbon", name);
        return;
    }
    let dir = app.folder();
    if let Err(e) = app.set.put_checked(&dir, "view.ribbon", name) {
        app.set.put_quiet("view.ribbon", name);
        app.note = format!("{}   ! {e}", app.note);
    }
}

/// the list of the sets as one line, the shown one marked
fn listing(app: &App) -> String {
    let shown = &app.ribbon.name;
    let all: Vec<String> = names(app).into_iter().map(|n| if n == *shown { format!("{n} (shown)") } else { n }).collect();
    format!("ribbon sets: {}; switch with: ribbon set <name>, ribbon next", all.join(", "))
}

/// shows the set of this name and keeps it; false when there is no such set
pub(crate) fn switch(app: &mut App, name: &str) -> bool {
    let all = names(app);
    if !all.iter().any(|n| n == name) {
        app.note = format!("! ribbon: there is no set {name}; the sets: {}", all.join(", "));
        return false;
    }
    app.note = String::new();
    if let Err(e) = show(app, name) {
        app.note = format!("! ribbon: {e}");
        return false;
    }
    let read = std::mem::take(&mut app.note);
    app.note = format!("ribbon set {name} is shown: tabs {}", app.ribbon.layout.tabs.join(", "));
    if !read.is_empty() {
        app.note = format!("{} | {read}", app.note);
    }
    store(app, name);
    true
}

/// the text command `ribbon ...`
pub(crate) fn command(app: &mut App, rest: &str) -> bool {
    let w: Vec<&str> = rest.split_whitespace().collect();
    match w[..] {
        [] => {
            app.note = listing(app);
            true
        }
        ["set", name] => switch(app, name),
        ["list"] => buttons(app, None),
        ["list", name] => buttons(app, Some(name)),
        ["less", word] => app.ribbon_less_word(word),
        ["fold", word] => app.ribbon_fold_word(word),
        ["reset", name] => reset(app, name),
        ["tab", ref name @ ..] => tab(app, &name.join(" ")),
        ["next"] => {
            let all = names(app);
            let at = all.iter().position(|n| *n == app.ribbon.name).map_or(0, |p| (p + 1) % all.len().max(1));
            match all.get(at).cloned() {
                Some(n) => switch(app, &n),
                None => false,
            }
        }
        _ => {
            app.note = String::from("! ribbon: ribbon (the list), ribbon set <name>, ribbon next, ribbon less on|off|switch, ribbon fold on|off|switch, ribbon tab [<name>], ribbon reset <built-in set>, ribbon list [<set>]");
            false
        }
    }
}

/// `ribbon list [<set>]`: every button of a set (the one shown): tab | group | label | what it sends | state. The lines of a
/// corner menu stand under their button as "button > line"
fn buttons(app: &mut App, name: Option<&str>) -> bool {
    let name = name.map_or_else(|| app.ribbon.name.clone(), String::from);
    let rows = if name == app.ribbon.name {
        app.ribbon.entries.clone()
    } else if names(app).contains(&name) {
        match read_set(app, &name) {
            Ok(read) => crate::ribbon_addons::merge(app, &name, read.entries).0,
            Err(e) => {
                app.note = format!("! ribbon list: {e}");
                return false;
            }
        }
    } else {
        app.note = format!("! ribbon list: there is no set {name}; the sets: {}", names(app).join(", "));
        return false;
    };
    let state = |e: &Entry| match ribbon::line_why(app, e) {
        _ if e.soon => String::from("not built"),
        _ if e.is_more() => String::from("opens a list"),
        Some(why) => format!("grey: {why}"),
        None => String::from("built"),
    };
    let line = |e: &Entry, label: &str, x: &Entry| format!("{} | {} | {label} | {} | {}", e.tab, e.group, if x.run.trim().is_empty() { "-" } else { x.run.trim() }, state(x));
    let mut out = vec![];
    for e in rows.iter().filter(|e| !e.off) {
        out.push(line(e, &e.label, e));
        for m in crate::ribbon_addons::lines_on(app, e.menu.clone()) {
            out.push(line(e, &format!("{} > {}", e.label, m.label), &m));
        }
    }
    app.note = format!("buttons of the set {name} (tab | group | label | sends | state), {} lines:\n{}", out.len(), out.join("\n"));
    true
}

/// `ribbon tab` says which tab is open; `ribbon tab <name>` opens one
fn tab(app: &mut App, name: &str) -> bool {
    let tabs = app.ribbon.layout.tabs.clone();
    let now = app.tab_now();
    let all = tabs.join(", ");
    if name.is_empty() {
        app.note = format!("open tab: {} (the tabs: {all})", tabs.get(now).map_or("none", String::as_str));
        return true;
    }
    match tabs.iter().position(|t| t.eq_ignore_ascii_case(name.trim_matches('"'))) {
        Some(i) => {
            app.tab = i;
            app.note = format!("open tab: {}", tabs[i]);
            true
        }
        None => {
            app.note = format!("! ribbon tab: there is no tab {name}; the tabs: {all}");
            false
        }
    }
}

/// `ribbon reset <name>`: the file of a built-in set gets the built-in layout of this version;
/// the file that was there is kept as <name>.old.lua (one older copy; the one before goes)
fn reset(app: &mut App, name: &str) -> bool {
    let Some((rows, look)) = builtin(name) else {
        app.note = format!("! ribbon reset: {name} is no built-in set; the built-in sets: {}", BUILT_IN.join(", "));
        return false;
    };
    let mut kept = String::new();
    if app.swin.files {
        let path = crate::places::ribbon_set_file(&app.folder(), name);
        let _ = std::fs::create_dir_all(crate::places::ribbons(&app.folder()));
        if path.exists() {
            let old = path.with_file_name(format!("{name}.old.lua"));
            if let Err(e) = std::fs::rename(&path, &old) {
                app.note = format!("! ribbon reset: {} could not be kept as {name}.old.lua: {e}", file_name(name));
                return false;
            }
            kept = format!("; the file before is kept as ribbons/{name}.old.lua");
        }
        if let Err(e) = crate::keeping::write(&path, builtin_text(name, &rows, &look)) {
            app.note = format!("! ribbon reset: {} not written: {e}", file_name(name));
            return false;
        }
    }
    if app.ribbon.name == name {
        reshow(app, name);
    }
    app.note = format!("ribbon reset {name}: the built-in layout of the set {name} is written{kept}");
    true
}
