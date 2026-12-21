// named presets of the flange panel: a row has a name and the values of some rows of the
// panel. Choosing it puts each value into its own row. They live in the text file
// settings\flange-presets.lua (LuaML rows, edited by hand without rebuilding):
//   return {
//     { name = "Z 60/250/50", mode = "Z", angle = 60, height = 250, rim = 50 },
//   }
// Keys: mode ("L" or "Z"), angle, height or length, wall_left, wall_right, rim, rim_left,
// rim_right, slit, gap. Reading the file never panics: a bad file gives the built-in rows
// and a note.
use crate::doc::short;
use crate::luaml::{self, Value};
use std::path::Path;

/// the keys of the rows of the panel (row 1 is height, or length when the preset says so)
pub(crate) const KEYS: [&str; 9] = ["angle", "height", "wall_left", "wall_right", "rim", "rim_left", "rim_right", "slit", "gap"];

#[derive(Clone, Debug, PartialEq)]
pub struct Preset {
    pub name: String,
    /// Flange Z (with a rim) or Flange L
    pub z: bool,
    pub by_height: bool,
    /// the rows it sets: row number (as in the panel) and value
    pub vals: Vec<(usize, f64)>,
}

impl Preset {
    fn new(name: &str, z: bool, vals: &[(usize, f64)]) -> Preset {
        Preset { name: name.to_string(), z, by_height: true, vals: vals.to_vec() }
    }

    /// the text of the row of the list: the name first, then the values
    pub fn item(&self) -> String {
        let v: Vec<String> = self.vals.iter().map(|(_, v)| short(*v)).collect();
        format!("{}  {}", self.name, v.join(" "))
    }
}

pub fn defaults() -> Vec<Preset> {
    vec![
        Preset::new("L 90/50", false, &[(0, 90.0), (1, 50.0)]),
        Preset::new("L 90/100", false, &[(0, 90.0), (1, 100.0)]),
        Preset::new("L 45/30", false, &[(0, 45.0), (1, 30.0)]),
        Preset::new("Z 90/250/50", true, &[(0, 90.0), (1, 250.0), (4, 50.0)]),
        Preset::new("Z 60/250/50", true, &[(0, 60.0), (1, 250.0), (4, 50.0)]),
    ]
}

/// the rows of a file; a row without a name or with a wrong value is skipped with a note
pub fn read(text: &str) -> Result<(Vec<Preset>, Vec<String>), String> {
    let t = luaml::read(text)?;
    let mut out = vec![];
    let mut skipped = vec![];
    for (i, v) in t.list.iter().enumerate() {
        let Value::Table(r) = v else {
            skipped.push(format!("row {}: not a table", i + 1));
            continue;
        };
        let Some(name) = r.text("name").map(str::trim).filter(|n| !n.is_empty()) else {
            skipped.push(format!("row {}: no name", i + 1));
            continue;
        };
        let mut p = Preset { name: name.to_string(), z: r.text("mode").is_some_and(|m| m.trim().eq_ignore_ascii_case("z")), by_height: r.get("length").is_none(), vals: vec![] };
        for (row, key) in KEYS.iter().enumerate() {
            let key = if row == 1 && !p.by_height { "length" } else { key };
            match r.get(key) {
                None | Some(Value::Nil) => {}
                Some(Value::Num(n)) if n.is_finite() => p.vals.push((row, *n)),
                _ => skipped.push(format!("{name}: {key} is not a number")),
            }
        }
        if p.vals.is_empty() {
            skipped.push(format!("{name}: no values"));
            continue;
        }
        out.push(p);
    }
    Ok((out, skipped))
}

pub fn text_of(list: &[Preset]) -> String {
    let mut s = String::from("-- presets of the flange panel: a name and the values it puts into the rows (mode L or Z).\n-- Edit freely; the program reads this file each time the panel opens.\nreturn {\n");
    for p in list {
        let mut row = format!("  {{ name = {}, mode = \"{}\"", luaml::quote(&p.name), if p.z { "Z" } else { "L" });
        for (r, v) in &p.vals {
            let key = if *r == 1 && !p.by_height { "length" } else { KEYS[*r] };
            row += &format!(", {key} = {}", short(*v));
        }
        s += &row;
        s += " },\n";
    }
    s += "}\n";
    s
}

/// the presets of the folder of the program; no file: the built-in ones, and the file is
/// written so that the person can edit it. The note is empty when all is well.
pub fn load(base: &Path) -> (Vec<Preset>, String) {
    let path = crate::places::flange_presets_file(base);
    match std::fs::read_to_string(&path) {
        Ok(text) => match read(&text) {
            Ok((list, skipped)) if !list.is_empty() => (list, skipped.first().map(|s| format!("! flange-presets.lua: {s}")).unwrap_or_default()),
            Ok((_, skipped)) => (defaults(), format!("! flange-presets.lua has no usable row{}; the built-in presets are used", skipped.first().map(|s| format!(" ({s})")).unwrap_or_default())),
            Err(e) => (defaults(), format!("! flange-presets.lua: {e}; the built-in presets are used")),
        },
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            let list = defaults();
            let _ = save(base, &list);
            (list, String::new())
        }
        Err(e) => (defaults(), format!("! flange-presets.lua cannot be read: {e}")),
    }
}

pub fn save(base: &Path, list: &[Preset]) -> Result<(), String> {
    let path = crate::places::flange_presets_file(base);
    if let Some(d) = path.parent() {
        std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
    }
    std::fs::write(&path, text_of(list)).map_err(|e| format!("flange-presets.lua not written: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_file_is_read_back_and_bad_rows_are_skipped() {
        let mut list = defaults();
        list.push(Preset { name: "My \"own\"".into(), z: false, by_height: false, vals: vec![(0, 45.0), (1, 70.0), (2, 5.0)] });
        let (back, skipped) = read(&text_of(&list)).unwrap();
        assert_eq!(back, list);
        assert!(skipped.is_empty());
        let (some, skipped) = read("return { { mode = \"Z\", angle = 5 }, { name = \"x\", angle = \"a\" }, { name = \"ok\", angle = 30 } }").unwrap();
        assert_eq!(some.len(), 1);
        assert_eq!(skipped.len(), 3);
        assert!(read("return { {").is_err());
    }

    #[test]
    fn load_writes_the_defaults_once_and_reads_an_edited_file() {
        let dir = std::env::temp_dir().join(format!("cadaster-presets-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let (list, note) = load(&dir);
        assert_eq!((list, note.as_str()), (defaults(), ""));
        assert!(crate::places::flange_presets_file(&dir).exists());
        let mut more = defaults();
        more.push(Preset::new("Mine", true, &[(0, 30.0), (1, 40.0), (4, 10.0)]));
        save(&dir, &more).unwrap();
        assert_eq!(load(&dir).0, more);
        std::fs::write(crate::places::flange_presets_file(&dir), "return { nonsense").unwrap();
        let (list, note) = load(&dir);
        assert_eq!(list, defaults());
        assert!(note.starts_with('!'));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
