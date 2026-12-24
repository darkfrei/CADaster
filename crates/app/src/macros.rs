// the text commands of the interface: `ui <id>` does what a ribbon button does (it sends the key
// of the action), `macro <name>` runs the commands of the file macros/<name>.txt, `ribbon ...`
// lists and switches the ribbon sets (ribbon_sets.rs). All are
// interface, not model: they are not written to the project log and undo does not replay them
// (the model commands INSIDE a macro are logged one by one, as if they were typed).
//
// A macro file holds one text command per line; # starts a comment (at the start of a line or
// after a space). The macro stops at the first refusal and says which line refused. A macro may
// call `ui` commands and other macros (to a depth of 8). In a line two words are filled in:
//   {selected}  the name of the selected row, else of the active part
//   {last}      the name of the newest row of the project (the copy that `copy` just made)
use crate::app::App;
use crate::ribbon::registry;
use std::path::Path;

/// how deep macros may call macros
const DEPTH: usize = 8;

/// `ui ...` and `macro ...` are taken here; None: the command is something else
pub(crate) fn interface_command(app: &mut App, cmd: &str) -> Option<bool> {
    let t = cmd.trim();
    let (word, rest) = t.split_once(char::is_whitespace).unwrap_or((t, ""));
    match word {
        "ui" => Some(ui(app, rest.trim())),
        "macro" => Some(run_macro(app, rest.trim(), 0)),
        "ribbon" => Some(crate::ribbon_sets::command(app, rest.trim())),
        "view" => Some(app.view_command(rest.trim())),
        // the project as a file of its own, and back (fullfile.rs)
        "save" | "open" => Some(app.file_command(word, rest.trim())),
        // files associate on|off: a double click on .cdf and .cdg opens this program (associate.rs)
        "files" if rest.split_whitespace().next() == Some("associate") => Some(crate::associate::command(app, rest.split_whitespace().nth(1).unwrap_or(""))),
        // the lines of the project file that were refused when it was opened (keeping.rs)
        "refused" if rest.trim().is_empty() => {
            app.note = app.refused_list();
            Some(true)
        }
        // set <key> without a value says the value (settings.rs)
        "set" if rest.split_whitespace().count() == 1 => Some(app.setting_word(rest.trim())),
        // the drawings of the buttons are read again from their files
        "icons" if rest.trim() == "reload" => Some(crate::icons::reload(app)),
        // set view.seams on|off: kept with the settings (interface, not logged)
        "set" if rest.split_whitespace().next() == Some("view.seams") => {
            let w: Vec<&str> = rest.split_whitespace().collect();
            Some(app.seams_word(match w[..] {
                [_, value] => value,
                _ => "",
            }))
        }
        // set names.number always|on_clash: how a given name is numbered (kept with the
        // settings, not logged: the log holds the names themselves)
        "set" if rest.split_whitespace().next() == Some("names.number") => Some(names_word(app, rest.trim_start().trim_start_matches("names.number"))),
        // section [row <sketch>] on|off|switch|flip: the bodies are shown cut (section.rs)
        "section" => Some(app.section_command(rest.trim())),
        // set sketch.through|section.side|model.keep_tool <value> (section.rs)
        "set" if rest.split_whitespace().next().is_some_and(|k| crate::section::SWITCHES.contains(&k)) => {
            let (key, value) = rest.trim().split_once(char::is_whitespace).unwrap_or((rest.trim(), ""));
            Some(app.switch_setting(key, value.trim()))
        }
        // table <name> ...: the tables of the lists (tables.rs)
        "table" => Some(crate::tables::command(app, rest.trim())),
        // set addons.<name> on|off: an add-on is switched (interface, not logged)
        "set" if rest.trim_start().starts_with("addons.") => {
            let w: Vec<&str> = rest.split_whitespace().collect();
            Some(match w[..] {
                [key, value] => crate::addons::switch(app, key.trim_start_matches("addons."), value),
                _ => {
                    app.note = String::from("! set addons.<name> on|off");
                    false
                }
            })
        }
        // every other setting: the core would look for a part to set
        "set" if crate::settings::Settings::all().any(|s| rest.split_whitespace().next() == Some(s.0)) => {
            let key = rest.split_whitespace().next().unwrap_or("");
            app.note = format!("! set {key} <value> is a word of scripts (--run) only; here the settings window changes it (set {key} alone says its value)");
            Some(false)
        }
        // the pictures of an add-on (the unfolding of the sheet add-on)
        _ => crate::addons::interface_command(app, word, rest.trim()),
    }
}

impl App {
    /// `set <key>`: the value of a setting now, its starting value and what it does
    fn setting_word(&mut self, key: &str) -> bool {
        if let Some(line) = crate::addons::refused_setting(self, key) {
            self.note = line;
            return false;
        }
        let quoted = |v: &str| if v.is_empty() { String::from("empty") } else { v.to_string() };
        match crate::settings::Settings::all().find(|s| s.0 == key) {
            Some((_, start, what)) => {
                let now = self.set.s(key);
                let start = if now == start { String::from("the starting value") } else { format!("the starting value is {}", quoted(start)) };
                self.note = format!("{key} is {} ({start}): {what}", quoted(now));
                true
            }
            None => {
                self.note = format!("! set: there is no setting {key} (the settings window lists them all)");
                false
            }
        }
    }
}

fn names_word(app: &mut App, value: &str) -> bool {
    let done = crate::settings_window::check_value("names.number", "always", value).and_then(|v| app.store_setting("names.number", &v).map(|_| v));
    app.note = match &done {
        Ok(v) if v == "always" => String::from("a name you give gets a number: \"Base\" makes Base.1 (rows that are there keep their names)"),
        Ok(_) => String::from("a name you give stays as it is; a number is added only when it is taken (rows that are there keep their names)"),
        Err(e) => format!("! {e}"),
    };
    done.is_ok()
}

fn ui(app: &mut App, id: &str) -> bool {
    let reg = registry();
    if id.is_empty() {
        let lines: Vec<String> = reg.actions.iter().map(|a| format!("{:<18} {}: {}", a.id, a.label, a.tip.chars().take(70).collect::<String>())).collect();
        app.note = lines.join("\n");
        return true;
    }
    match reg.action(id) {
        None => {
            app.note = match crate::addons::new_line("ui", &[id.to_string()]).or((id == crate::pairs::OLD_ACTION.0).then(|| format!("ui {}", crate::pairs::OLD_ACTION.1))) {
                Some(new) => format!("! ui: {id} has a new name. It is: {new}"),
                None => format!("! ui: there is no function {id} (the command ui alone lists them)"),
            };
            false
        }
        Some(a) if a.cones && !crate::model::CONES => {
            app.note = format!("! ui: {id} needs the cone code of the kernel, which this program was built without");
            false
        }
        Some(a) => {
            // (a panel with a field of text open: a button is a button there, not a letter of the text)
            app.form_yield(a.key);
            app.key(a.key);
            true
        }
    }
}

fn valid_name(name: &str) -> bool {
    !name.is_empty() && name.len() <= 40 && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

/// the text of a macro: from the file; a run without files knows the default macros only
fn text_of(app: &App, name: &str) -> Result<String, String> {
    if !app.swin.files {
        return registry().macros.iter().find(|m| m.0 == name).map(|m| m.1.to_string()).ok_or(format!("there is no macro {name}"));
    }
    std::fs::read_to_string(crate::places::macro_file(&app.folder(), name)).map_err(|_| format!("there is no macro {name} (file macros/{name}.txt)"))
}

/// the macros: name and the first comment line of its file
pub(crate) fn list(app: &App) -> Vec<(String, String)> {
    let mut names: Vec<String> = vec![];
    if app.swin.files {
        if let Ok(d) = std::fs::read_dir(crate::places::macros(&app.folder())) {
            names = d.flatten().filter_map(|e| e.file_name().into_string().ok()).filter_map(|n| n.strip_suffix(".txt").map(String::from)).filter(|n| valid_name(n)).collect();
        }
    } else {
        names = registry().macros.iter().map(|m| m.0.to_string()).collect();
    }
    names.sort();
    names
        .into_iter()
        .map(|n| {
            let first = text_of(app, &n).ok().and_then(|t| t.lines().map(str::trim).find(|l| l.starts_with('#')).map(|l| l.trim_start_matches('#').trim().to_string())).unwrap_or_default();
            (n, first)
        })
        .collect()
}

/// a line without its comment
fn code_of(line: &str) -> &str {
    let t = line.trim();
    if t.starts_with('#') {
        return "";
    }
    match t.find(" #") {
        Some(at) => t[..at].trim(),
        None => t,
    }
}

/// the words {selected} and {last} of a line
fn fill(app: &App, line: &str) -> Result<String, String> {
    let mut out = line.to_string();
    let p = &app.project;
    if out.contains("{selected}") {
        let n = app.picked.or(Some(p.part)).filter(|n| *n < p.nodes.len()).ok_or("there is no selected row or part")?;
        out = out.replace("{selected}", &p.name_of(n));
    }
    if out.contains("{last}") {
        let n = p.nodes.len().checked_sub(1).ok_or("the project has no row")?;
        out = out.replace("{last}", &p.name_of(n));
    }
    Ok(out)
}

fn run_macro(app: &mut App, name: &str, depth: usize) -> bool {
    if name.is_empty() {
        let all = list(app);
        app.note = match all.is_empty() {
            true => String::from("no macros (text files in the folder macros)"),
            false => all.iter().map(|(n, c)| format!("{n:<18} {c}")).collect::<Vec<_>>().join("\n"),
        };
        return true;
    }
    if depth >= DEPTH {
        app.note = format!("! macro {name}: macros call each other deeper than {DEPTH} (does a macro call itself?)");
        return false;
    }
    if !valid_name(name) {
        app.note = format!("! macro: \"{name}\" is not a name (letters, digits, - and _)");
        return false;
    }
    let text = match text_of(app, name) {
        Ok(t) => t,
        Err(e) => {
            app.note = format!("! macro: {e}");
            return false;
        }
    };
    let mut done = 0;
    for (n, raw) in text.lines().enumerate() {
        let code = code_of(raw);
        if code.is_empty() {
            continue;
        }
        let line = match fill(app, code) {
            Ok(l) => l,
            Err(e) => {
                app.note = format!("! macro {name}: line {} ({code}) refused: {e}", n + 1);
                return false;
            }
        };
        let (word, rest) = line.split_once(char::is_whitespace).unwrap_or((line.as_str(), ""));
        let ok = match word {
            "macro" => run_macro(app, rest.trim(), depth + 1),
            // a macro runs on without the person: no window of the system opens for its lines
            _ => {
                let windows = std::mem::take(&mut app.file_windows);
                let ok = app.run(&line);
                app.file_windows = windows;
                ok
            }
        };
        if !ok {
            app.note = format!("! macro {name}: line {} ({line}) refused: {}", n + 1, app.note.trim_start_matches("! "));
            return false;
        }
        done += 1;
    }
    app.note = format!("macro {name}: {done} commands done; {}", app.note);
    true
}

/// writes the default macros that the macros folder does not have (never overwrites)
pub(crate) fn write_defaults(base: &Path) {
    let _ = std::fs::create_dir_all(crate::places::macros(base));
    for (name, text) in &registry().macros {
        let path = crate::places::macro_file(base, name);
        if !path.exists() {
            let _ = crate::keeping::write(path, text);
        }
    }
}
