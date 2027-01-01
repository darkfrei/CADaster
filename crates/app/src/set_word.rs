// `set <key> <value>` (0.0.91): every setting can be set from the command line of the window and from a script, and the answer
// says the setting with its old and its new value. In the window the value is kept in the settings file; a script without the
// word `files` keeps it for its run only. (`set <key>` alone says the value: macros.rs.)
use crate::app::App;
use crate::settings::Settings;

fn shown(v: &str) -> String {
    if v.is_empty() { String::from("empty") } else { v.to_string() }
}

/// `set <key> <value...>`; `rest` is what follows the word set
pub(crate) fn set(app: &mut App, rest: &str) -> bool {
    let (key, value) = rest.split_once(char::is_whitespace).unwrap_or((rest, ""));
    let value = value.trim();
    if key.starts_with(crate::gui_numbers::PREFIX) {
        return crate::gui_numbers::word(app, key, value);
    }
    if key.starts_with("numbers.") {
        return crate::numbers_file::word(app, key, value);
    }
    // (the old name of the deviation; what is set under it is set under the new one)
    if key == "stl.chord_mm" {
        let ok = set(app, &format!("stl.deviation_mm {value}"));
        app.note = format!("{} (stl.chord_mm is the old name of stl.deviation_mm)", app.note);
        return ok;
    }
    let key = crate::settings::renamed(key);
    if let Some(line) = crate::addons::refused_setting(app, key) {
        app.note = line;
        return false;
    }
    // (an add-on that is not there is refused by the switch itself, with the add-ons there are)
    if key.starts_with("addons.") && Settings::all().all(|s| s.0 != key) {
        return crate::addons::switch(app, &key["addons.".len()..], value);
    }
    let Some((_, start, _)) = Settings::all().find(|s| s.0 == key) else {
        app.note = format!("! set: there is no setting {key} (the settings window lists them all)");
        return false;
    };
    let old = app.set.s(key).to_string();
    // the few that do more than keep a value answer with words of their own
    let special = if key == "view.seams" {
        Some(app.seams_word(value))
    } else if key == "names.number" {
        Some(crate::macros::names_word(app, value))
    } else if crate::section::SWITCHES.contains(&key) {
        Some(app.switch_setting(key, value))
    } else {
        key.strip_prefix("addons.").map(|name| crate::addons::switch(app, name, value))
    };
    let (ok, more) = match special {
        Some(ok) => (ok, std::mem::take(&mut app.note)),
        None => match store(app, key, start, value) {
            Ok(more) => (true, more),
            Err(e) => (false, format!("! {e}")),
        },
    };
    app.note = match ok {
        true => {
            let said = format!("{key}: {} -> {}", shown(&old), shown(app.set.s(key)));
            if more.is_empty() { said } else { format!("{said} ({more})") }
        }
        false => more,
    };
    ok
}

// a plain setting: checked like in the settings window, stored, and copied where the program holds a copy
fn store(app: &mut App, key: &str, start: &str, value: &str) -> Result<String, String> {
    let value = match crate::look::check(key, value) {
        Some(v) => v?,
        None => crate::settings_window::check_value(key, start, value)?,
    };
    match app.scripted {
        true if crate::look::check(key, "").is_none() => app.set.put_quiet(key, &value),
        _ => app.store_setting(key, &value)?,
    }
    if key == crate::select_way::SETTING {
        app.take_changed();
    }
    if key.starts_with("detail.") {
        app.project.detail = crate::doc::Detail { holes: app.set.n("detail.holes") != 0.0, sinks: app.set.n("detail.countersinks") != 0.0, chamfer: app.set.n("detail.hole_chamfer_mm").max(0.0) };
    }
    if key == "stl.deviation_mm" {
        app.set.put_quiet("stl.chord_mm", "0");
    }
    if key.starts_with("model.chord") {
        app.project.quality = [app.set.n("model.chord_part_of_size"), app.set.n("model.chord_min_mm")];
    }
    if key == "model.fillet_tolerance" {
        app.project.fillet_tolerance = app.set.fillet_tolerance();
    }
    let late = ["window.", "gpu.", "mcp."].iter().any(|p| key.starts_with(p)) || ["model.default_height_mm", "model.up_axis", "sketch.show_grid", "sketch.snap"].contains(&key);
    if key == "view.fit_part_of_window" {
        return Ok(String::from("Fit of what is drawn does not read it any more: view.fit_fill took its place; only an empty sketch plane is still shown by it"));
    }
    Ok(String::from(if late { "taken at the next start" } else { "" }))
}
