// the LOOK of the program: what may be written into the keys of the tint, the accent and the
// background (one place for `set <key> <value>` and for the settings window), and the PRESETS:
// named rows that set all these keys at once. The built-in rows are here (tab Standard of the
// list); the person's own are in the text file settings\look-presets.lua (tab Mine), LuaML rows
// that "Save as preset" writes and that can be edited by hand; the file is read each time the
// list opens.
use crate::backdrop;
use crate::dropdown::Table;
use crate::luaml::{self, Value};
use crate::settings::Settings;
use crate::tint::{hex, parse_hex};
use std::path::{Path, PathBuf};

/// the keys a preset sets, with the name of their column
pub const KEYS: [(&str, &str); 8] = [
    ("view.theme", "theme"),
    ("view.tint_hue", "hue"),
    ("view.tint_strength", "strength"),
    ("view.accent", "accent"),
    ("view.background", "background"),
    ("view.background_middle", "middle"),
    ("view.background_angle", "angle"),
    ("view.lines", "lines"),
];

fn number(key: &str, typed: &str, lo: f64, hi: f64) -> Result<String, String> {
    let v = typed.trim().replace(',', ".");
    match v.parse::<f64>() {
        Ok(n) if n.is_finite() && n >= lo && n <= hi => Ok(if n.fract() == 0.0 { format!("{}", n as i64) } else { format!("{}", (n * 1000.0).round() / 1000.0) }),
        Ok(n) if n.is_finite() => Err(format!("{key}: a number from {lo} to {hi}, not {typed}")),
        _ => Err(format!("{key}: \"{}\" is not a number", typed.trim())),
    }
}

/// the text to write for a key of the look, or why not; None: not a key of the look
pub fn check(key: &str, typed: &str) -> Option<Result<String, String>> {
    Some(match key {
        "view.theme" => match typed.trim() {
            v @ ("dark" | "light") => Ok(v.to_string()),
            _ => Err(String::from("view.theme: dark or light")),
        },
        "view.tint_hue" => number(key, typed, 0.0, 360.0),
        "view.tint_strength" => number(key, typed, 0.0, 100.0),
        "view.background_middle" => number(key, typed, 0.0, 100.0),
        "view.background_angle" => number(key, typed, 0.0, 360.0),
        "look.ground_gradient" => match typed.trim() {
            v @ ("on" | "off") => Ok(v.to_string()),
            _ => Err(String::from("look.ground_gradient: on or off")),
        },
        "look.ground_middle_at" => number(key, typed, 0.0, 1.0),
        "view.lines" => match typed.trim() {
            t if t.eq_ignore_ascii_case("theme") => Ok(String::from("theme")),
            t => parse_hex(t).map(hex).ok_or_else(|| format!("view.lines: theme, or a color like #000000, not \"{t}\"")),
        },
        "view.accent" => parse_hex(typed).map(hex).ok_or_else(|| format!("view.accent: \"{}\" is not a color like #ffb020", typed.trim())),
        "view.accent_custom" => {
            let list: Vec<&str> = typed.split_whitespace().collect();
            match list.iter().all(|w| parse_hex(w).is_some()) && list.len() <= 24 {
                true => Ok(list.iter().filter_map(|w| parse_hex(w)).map(hex).collect::<Vec<_>>().join(" ")),
                false => Err(String::from("view.accent_custom: up to 24 colors like #ffb020")),
            }
        }
        "view.background" => backdrop::parse(typed).map(|c| c.map_or_else(|| String::from("theme"), |c| backdrop::text_of(&c))),
        _ => return None,
    })
}

#[derive(Clone, Debug, PartialEq)]
pub struct Preset {
    pub name: String,
    /// (key, value) for every key it sets
    pub values: Vec<(&'static str, String)>,
}

fn row(name: &str, v: [&str; 8]) -> Preset {
    Preset { name: name.to_string(), values: KEYS.iter().zip(v).map(|(k, v)| (k.0, v.to_string())).collect() }
}

/// the built-in rows (tab Standard)
pub fn builtin() -> Vec<Preset> {
    vec![
        row("Dark (start)", ["dark", "218", "50", "#ffb020", "theme", "50", "0", "theme"]),
        row("Light (start)", ["light", "218", "50", "#ffb020", "theme", "50", "0", "theme"]),
        row("Graphite", ["dark", "218", "0", "#ffb020", "#17191c #2b2f35", "50", "0", "theme"]),
        row("Blue steel", ["dark", "210", "70", "#5aa9ff", "#0e1620 #25405f #0b1118", "45", "0", "theme"]),
        row("Warm paper", ["light", "40", "45", "#b3541e", "#fbf7ee #ece1cc", "50", "0", "theme"]),
        row("Forest", ["dark", "150", "55", "#7bd88f", "#0f1a14 #22382b", "50", "0", "theme"]),
        row("Dusk", ["dark", "270", "60", "#ff8ad8", "#1a1226 #3a2a5a #120c1c", "55", "0", "theme"]),
        row("High contrast", ["dark", "218", "0", "#ffe600", "#000000", "50", "0", "theme"]),
        row("Print (white)", ["light", "218", "0", "#000000", "#ffffff", "50", "0", "#000000"]),
    ]
}

/// the colors of the standard list of accents: name, color
pub const ACCENTS: [(&str, &str); 12] = [
    ("Orange", "#ffb020"),
    ("Amber", "#ffd24a"),
    ("Red", "#ff5555"),
    ("Pink", "#ff66cc"),
    ("Purple", "#b07cff"),
    ("Blue", "#4f8cff"),
    ("Sky", "#66ccff"),
    ("Teal", "#2ec4b6"),
    ("Green", "#55dd55"),
    ("Lime", "#b6e04a"),
    ("White", "#ffffff"),
    ("Black", "#000000"),
];

pub fn accent_tables(set: &Settings) -> Vec<(String, Table)> {
    let columns = vec![String::from("name"), String::from("color")];
    let standard = Table { columns: columns.clone(), rows: ACCENTS.iter().map(|a| vec![a.0.to_string(), a.1.to_string()]).collect() };
    let own: Vec<String> = set.s("view.accent_custom").split_whitespace().map(String::from).collect();
    let custom = Table { columns, rows: own.iter().map(|c| vec![c.clone(), c.clone()]).collect() };
    vec![(String::from("Standard"), standard), (String::from("Custom"), custom)]
}

/// a typed accent joins the custom list (newest first, no doubles, at most 12)
pub fn remember_accent(set: &Settings, color: &str) -> String {
    let mut list: Vec<String> = set.s("view.accent_custom").split_whitespace().map(String::from).filter(|c| c != color).collect();
    if !ACCENTS.iter().any(|a| a.1 == color) {
        list.insert(0, color.to_string());
    }
    list.truncate(12);
    list.join(" ")
}

pub fn table(list: &[Preset]) -> Table {
    let mut columns = vec![String::from("name")];
    columns.extend(KEYS.iter().map(|k| k.1.to_string()));
    let rows = list
        .iter()
        .map(|p| {
            let mut r = vec![p.name.clone()];
            r.extend(KEYS.iter().map(|k| p.values.iter().find(|v| v.0 == k.0).map(|v| v.1.clone()).unwrap_or_default()));
            r
        })
        .collect();
    Table { columns, rows }
}

/// the preset a row of the list stands for; a cell that is empty sets nothing; a value that is
/// wrong refuses the whole row
pub fn from_row(row: &[(String, String)]) -> Result<Preset, String> {
    let name = row.iter().find(|r| r.0 == "name").map(|r| r.1.trim()).filter(|n| !n.is_empty()).ok_or("a preset needs a name")?;
    let mut p = Preset { name: name.to_string(), values: vec![] };
    for (key, col) in KEYS {
        if let Some(cell) = row.iter().find(|r| r.0 == col).map(|r| r.1.trim()).filter(|v| !v.is_empty()) {
            let v = check(key, cell).ok_or("not a key of the look")??;
            p.values.push((key, v));
        }
    }
    Ok(p)
}

/// the values the program has now, as a preset
pub fn current(set: &Settings, name: &str) -> Preset {
    Preset { name: name.to_string(), values: KEYS.iter().map(|k| (k.0, set.s(k.0).to_string())).collect() }
}

pub fn file(base: &Path) -> PathBuf {
    crate::places::settings(base).join("look-presets.lua")
}

pub fn text_of(list: &[Preset]) -> String {
    let mut s = String::from("-- your presets of the look (tab Mine of the list in the Look page): a name and the values it sets.\n-- Edit freely; the program reads this file each time the list opens. The built-in ones are in tab Standard.\n-- theme dark|light, hue 0..360, strength 0..100, accent #rrggbb, background \"theme\" or one to three colors, middle 0..100, angle 0..360\nreturn {\n");
    for p in list {
        let mut r = format!("  {{ name = {}", luaml::quote(&p.name));
        for (key, col) in KEYS {
            if let Some(v) = p.values.iter().find(|v| v.0 == key) {
                match matches!(col, "hue" | "strength" | "middle" | "angle") {
                    true => r += &format!(", {col} = {}", v.1),
                    false => r += &format!(", {col} = {}", luaml::quote(&v.1)),
                }
            }
        }
        s += &r;
        s += " },\n";
    }
    s += "}\n";
    s
}

/// the rows of a text; a row without a name or with a wrong value is skipped with a note
pub fn read(text: &str) -> Result<(Vec<Preset>, Vec<String>), String> {
    let t = luaml::read(text)?;
    let (mut out, mut notes) = (vec![], vec![]);
    for (i, v) in t.list.iter().enumerate() {
        let Value::Table(r) = v else {
            notes.push(format!("row {}: not a table", i + 1));
            continue;
        };
        let cells: Vec<(String, String)> = std::iter::once("name").chain(KEYS.iter().map(|k| k.1)).map(|c| {
            let text = match r.get(c) {
                Some(Value::Num(n)) => format!("{n}"),
                Some(Value::Str(s)) => s.clone(),
                _ => String::new(),
            };
            (c.to_string(), text)
        }).collect();
        match from_row(&cells) {
            Ok(p) => out.push(p),
            Err(e) => notes.push(format!("row {}: {e}", i + 1)),
        }
    }
    Ok((out, notes))
}

/// the person's own presets; no file: an empty one is written for editing. The note is empty
/// when all is well
pub fn load(base: &Path) -> (Vec<Preset>, String) {
    match std::fs::read_to_string(file(base)) {
        Ok(text) => match read(&text) {
            Ok((list, notes)) => (list, notes.first().map(|n| format!("! look-presets.lua: {n}")).unwrap_or_default()),
            Err(e) => (vec![], format!("! look-presets.lua: {e}; its rows are not used")),
        },
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            let _ = save(base, &[]);
            (vec![], String::new())
        }
        Err(e) => (vec![], format!("! look-presets.lua cannot be read: {e}")),
    }
}

pub fn save(base: &Path, list: &[Preset]) -> Result<(), String> {
    let path = file(base);
    if let Some(d) = path.parent() {
        std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
    }
    // rows that could not be read are not lost with the first new preset
    if std::fs::read_to_string(&path).is_ok_and(|t| read(&t).is_err()) {
        crate::keeping::set_aside(&path).map_err(|e| format!("look-presets.lua not written: {e}"))?;
    }
    crate::keeping::write(&path, text_of(list)).map_err(|e| format!("look-presets.lua not written: {e}"))
}

/// a preset into the list of the person's own (a row of the same name is replaced)
pub fn with(mut list: Vec<Preset>, p: Preset) -> Vec<Preset> {
    list.retain(|q| q.name != p.name);
    list.push(p);
    list
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::App;

    #[test]
    fn what_may_be_written() {
        assert_eq!(check("view.tint_hue", "30").unwrap().unwrap(), "30");
        assert_eq!(check("view.tint_hue", "30,5").unwrap().unwrap(), "30.5");
        assert!(check("view.tint_hue", "361").unwrap().is_err());
        assert!(check("view.tint_strength", "-1").unwrap().is_err());
        assert!(check("view.tint_strength", "lots").unwrap().is_err());
        assert_eq!(check("view.accent", "30C0FF").unwrap().unwrap(), "#30c0ff");
        assert!(check("view.accent", "orange").unwrap().is_err());
        assert_eq!(check("view.background", "#1C2028").unwrap().unwrap(), "#1c2028");
        assert_eq!(check("view.background", "#101418   #2a3340").unwrap().unwrap(), "#101418 #2a3340");
        assert_eq!(check("view.background", "#101418 #2a3340 #0c0e12").unwrap().unwrap(), "#101418 #2a3340 #0c0e12");
        assert!(check("view.background", "#101418 #2a3340 #0c0e12 #ffffff").unwrap().is_err());
        assert!(check("view.background", "dark blue").unwrap().is_err());
        assert!(check("view.theme", "blue").unwrap().is_err());
        assert!(check("mouse.edge_pixels", "7").is_none());
    }

    #[test]
    fn set_refuses_plainly_and_keeps_the_old_value() {
        let mut a = App::new(Settings::defaults());
        a.script("size 800 600; set view.background #101418 #2a3340").unwrap();
        assert_eq!(a.set.s("view.background"), "#101418 #2a3340");
        let e = a.script("set view.background nonsense").unwrap_err();
        assert!(e.contains("not a color"), "{e}");
        assert_eq!(a.set.s("view.background"), "#101418 #2a3340");
        assert!(a.script("set view.tint_hue 400").is_err());
        assert!(a.script("set view.accent red").is_err());
        assert_eq!(a.set.s("view.tint_hue"), "218");
        a.script("set view.background_angle 90; set view.background_middle 30; set view.background #101418 #2a3340 #0c0e12").unwrap();
        let b = a.set.backdrop();
        assert_eq!((b.colors.len(), b.angle, b.middle), (3, 90.0, 0.3));
        a.script("set view.background theme").unwrap();
        assert_eq!(a.set.backdrop().colors.len(), 3);
        a.script("set look.ground_gradient off").unwrap();
        assert_eq!(a.set.backdrop().colors, vec![0x0e1118]);
        assert!(a.script("set look.ground_gradient maybe").is_err());
        assert!(a.script("set look.ground_middle_at 2").is_err());
    }

    #[test]
    fn the_background_follows_the_theme_until_it_is_set() {
        let mut s = Settings::defaults();
        assert_eq!(s.backdrop().colors, vec![0x1e293b, 0x13222c, 0x0b1117]);
        s.put_quiet("view.theme", "light");
        assert_eq!(s.backdrop().colors, vec![0xe1e8f2, 0xf4f6f9, 0xe3e7ed]);
        s.put_quiet("view.theme", "dark");
        s.put_quiet("look.ground_gradient", "off");
        assert_eq!(s.backdrop().single(), Some(0x0e1118));
        s.put_quiet("view.theme", "light");
        assert_eq!(s.backdrop().single(), Some(0xe9edf2));
        s.put_quiet("view.background", "#ffffff");
        assert_eq!(s.backdrop().single(), Some(0xffffff));
    }

    #[test]
    fn a_preset_sets_all_its_keys_and_the_file_is_read_back() {
        for p in builtin() {
            assert_eq!(p.values.len(), 8, "{}", p.name);
            for (k, v) in &p.values {
                assert_eq!(check(k, v).unwrap().unwrap(), *v, "{} {k}", p.name);
            }
        }
        let mut a = App::new(Settings::defaults());
        a.script("size 800 600").unwrap();
        let table = table(&builtin());
        let blue = table.rows.iter().position(|r| r[0] == "Blue steel").unwrap();
        a.look_apply(&from_row(&table.row_of(blue)).unwrap()).unwrap();
        for (k, v) in &builtin().iter().find(|p| p.name == "Blue steel").unwrap().values {
            assert_eq!(a.set.s(k), v, "{k}");
        }
        assert_eq!(a.set.backdrop().colors.len(), 3);
        // the person's own rows survive the file
        let mine = vec![Preset { name: "My \"own\" one".into(), values: current(&a.set, "x").values }];
        let (back, notes) = read(&text_of(&mine)).unwrap();
        assert_eq!(back, mine, "{notes:?}");
        let (some, notes) = read("return { { theme = \"dark\" }, { name = \"bad\", hue = 999 }, { name = \"ok\", hue = 30, background = \"#101418 #2a3340\" } }").unwrap();
        assert_eq!((some.len(), notes.len()), (1, 2));
        assert_eq!(some[0].values, vec![("view.tint_hue", String::from("30")), ("view.background", String::from("#101418 #2a3340"))]);
        let dir = std::env::temp_dir().join(format!("cadaster-look-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(load(&dir), (vec![], String::new()));
        assert!(file(&dir).exists());
        save(&dir, &mine).unwrap();
        assert_eq!(load(&dir).0, mine);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_print_preset_is_white_with_black_lines() {
        let mut a = App::new(Settings::defaults());
        a.script("size 800 600").unwrap();
        let t = table(&builtin());
        let i = t.rows.iter().position(|r| r[0] == "Print (white)").unwrap();
        a.look_apply(&from_row(&t.row_of(i)).unwrap()).unwrap();
        assert_eq!(a.set.backdrop().single(), Some(0xffffff));
        for k in crate::tint::LINES {
            assert_eq!(a.set.color(k), 0, "{k}");
        }
        // the axes and the bodies keep their colors; a line colored by hand wins
        assert_eq!(a.set.color("colors.axis_x"), 0xd02020);
        a.set.put_quiet("colors.edge", "#123456");
        assert_eq!(a.set.color("colors.edge"), 0x123456);
        // back to the start: the lines are the theme's again
        let j = t.rows.iter().position(|r| r[0] == "Light (start)").unwrap();
        a.look_apply(&from_row(&t.row_of(j)).unwrap()).unwrap();
        assert_eq!(a.set.color("colors.sketch"), 0xc05a00);
    }

    #[test]
    fn a_wrong_row_changes_nothing() {
        let mut a = App::new(Settings::defaults());
        a.script("size 800 600").unwrap();
        let bad = vec![(String::from("name"), String::from("x")), (String::from("hue"), String::from("500"))];
        assert!(from_row(&bad).is_err());
        assert_eq!(a.set.s("view.tint_hue"), "218");
        let p = Preset { name: "y".into(), values: vec![("view.tint_hue", "40".into()), ("view.accent", "oops".into())] };
        assert!(a.look_apply(&p).is_err());
        assert_eq!(a.set.s("view.tint_hue"), "218");
    }
}
