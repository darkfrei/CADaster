// named presets of the flange panel: a row has a name and the values of some rows of the
// panel. Choosing it puts each value it has into its own row (an empty cell of the table leaves
// the row as it is). The list of the panel is a TABLE with two tabs: "Standard" (the built-in
// rows, read-only, defaults() below) and "Mine" (the person's own, the text file
// addons\sheet\flange-presets.lua that "Save as preset" writes; LuaML rows, edited by hand):
//   return {
//     { name = "Z 60/250/50", mode = "Z", angle = 60, height = 250, rim = 50 },
//   }
// Keys: mode ("L" or "Z"), angle, height or length, wall_left, wall_right, rim, rim_left,
// rim_right, slit, gap. Reading the file never panics: a bad file gives the built-in rows
// and a note.
use crate::doc::short;
use crate::dropdown::Table;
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

    /// the preset a row of the table stands for (the whole row as the list gives it: column
    /// name and cell); an empty cell sets nothing
    pub fn from_row(row: &[(String, String)]) -> Option<Preset> {
        let cell = |c: &str| row.iter().find(|r| r.0 == c).map(|r| r.1.trim()).filter(|v| !v.is_empty());
        let num = |c: &str| cell(c).and_then(|v| v.parse::<f64>().ok());
        let mut p = Preset { name: cell("name")?.to_string(), z: cell("mode").is_some_and(|m| m.eq_ignore_ascii_case("z")), by_height: num("length").is_none(), vals: vec![] };
        for (row_no, col) in COLUMNS.iter().enumerate() {
            let col = if row_no == 1 && !p.by_height { "length" } else { col };
            if let Some(v) = num(col) {
                p.vals.push((row_no, v));
            }
        }
        Some(p)
    }
}

/// the columns of the table of presets, in the order of the rows of the panel (the second
/// one is height; a preset with a length has its number in the column "length" instead)
const COLUMNS: [&str; 9] = ["angle", "height", "wall l", "wall r", "rim", "rim l", "rim r", "slit", "gap"];

/// the table of a list of presets: name, mode, the rows of the panel; a cell is empty where
/// the preset does not set that row
pub fn table(list: &[Preset]) -> Table {
    let columns: Vec<String> = ["name", "mode", "angle", "height", "length", "wall l", "wall r", "rim", "rim l", "rim r", "slit", "gap"].iter().map(|c| c.to_string()).collect();
    let rows = list
        .iter()
        .map(|p| {
            let mut r = vec![p.name.clone(), String::from(if p.z { "Z" } else { "L" })];
            for row_no in 0..COLUMNS.len() {
                let v = p.vals.iter().find(|v| v.0 == row_no).map(|v| short(v.1)).unwrap_or_default();
                if row_no == 1 {
                    r.push(if p.by_height { v.clone() } else { String::new() });
                    r.push(if p.by_height { String::new() } else { v });
                } else {
                    r.push(v);
                }
            }
            r
        })
        .collect();
    Table { columns, rows }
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

#[allow(dead_code)] // the file text without marks (the tests read it back)
pub fn text_of(list: &[Preset]) -> String {
    text_with(list, &Marks::default())
}

/// the rows that are NOT preferred (the mark of the table lists, tables.rs): rows of Mine carry
/// `preferred = false` in their own line; the built-in rows of Standard are not in the file, so
/// their names stand in the list `standard_not_preferred = { ... }` of the file. Every other
/// row is preferred.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Marks {
    pub mine_off: Vec<String>,
    pub standard_off: Vec<String>,
}

/// the marks of a file text (a file that cannot be read has none)
pub fn marks(text: &str) -> Marks {
    let Ok(t) = luaml::read(text) else { return Marks::default() };
    let mine_off = t.list.iter().filter_map(|v| if let Value::Table(r) = v { Some(r) } else { None }).filter(|r| matches!(r.get("preferred"), Some(Value::Bool(false)))).filter_map(|r| r.text("name").map(|n| n.trim().to_string())).collect();
    let standard_off = t.table("standard_not_preferred").map(|l| l.list.iter().filter_map(|v| if let Value::Str(s) = v { Some(s.clone()) } else { None }).collect()).unwrap_or_default();
    Marks { mine_off, standard_off }
}

/// the file text of the rows of Mine with the marks
pub fn text_with(list: &[Preset], m: &Marks) -> String {
    let mut s = String::from("-- your presets of the flange panel (tab Mine): a name and the values it puts into the rows (mode L or Z).\n-- Edit freely; the program reads this file each time the panel opens. The built-in ones are in tab Standard.\n-- preferred = false: the row is hidden while a list shows only preferred rows.\nreturn {\n");
    for p in list {
        let mut row = format!("  {{ name = {}, mode = \"{}\"", luaml::quote(&p.name), if p.z { "Z" } else { "L" });
        for (r, v) in &p.vals {
            let key = if *r == 1 && !p.by_height { "length" } else { KEYS[*r] };
            row += &format!(", {key} = {}", short(*v));
        }
        if m.mine_off.contains(&p.name) {
            row += ", preferred = false";
        }
        s += &row;
        s += " },\n";
    }
    if !m.standard_off.is_empty() {
        s += &format!("  standard_not_preferred = {{ {} }},\n", m.standard_off.iter().map(|n| luaml::quote(n)).collect::<Vec<_>>().join(", "));
    }
    s += "}\n";
    s
}

/// the person's own presets ("Mine") of the folder of the program. No file: an empty one is
/// written so that the person can edit it. A file of an older version holds the five built-in
/// rows too: those that are still as built in move to the "Standard" tab (the file is written
/// again without them), a changed one stays in Mine. The note is empty when all is well.
pub fn load(base: &Path) -> (Vec<Preset>, String) {
    let path = crate::places::flange_presets_file(base);
    match std::fs::read_to_string(&path) {
        Ok(text) => match read(&text) {
            Ok((list, skipped)) => {
                let std = defaults();
                let mine: Vec<Preset> = list.iter().filter(|p| !std.contains(p)).cloned().collect();
                if mine.len() != list.len() {
                    let _ = save(base, &mine);
                }
                (mine, skipped.first().map(|s| format!("! flange-presets.lua: {s}")).unwrap_or_default())
            }
            Err(e) => (vec![], format!("! flange-presets.lua: {e}; its rows are not used")),
        },
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            let _ = save(base, &[]);
            (vec![], String::new())
        }
        Err(e) => (vec![], format!("! flange-presets.lua cannot be read: {e}")),
    }
}

/// writes the rows of Mine; the marks "not preferred" that the file has are kept (those of
/// rows that are gone are dropped)
pub fn save(base: &Path, list: &[Preset]) -> Result<(), String> {
    let path = crate::places::flange_presets_file(base);
    let mut m = std::fs::read_to_string(&path).map(|t| marks(&t)).unwrap_or_default();
    m.mine_off.retain(|n| list.iter().any(|p| &p.name == n));
    save_with(base, list, &m)
}

pub fn save_with(base: &Path, list: &[Preset], m: &Marks) -> Result<(), String> {
    let path = crate::places::flange_presets_file(base);
    if let Some(d) = path.parent() {
        std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
    }
    // rows that could not be read are not lost with the first new preset
    if std::fs::read_to_string(&path).is_ok_and(|t| read(&t).is_err()) {
        crate::keeping::set_aside(&path).map_err(|e| format!("flange-presets.lua not written: {e}"))?;
    }
    crate::keeping::write(&path, text_with(list, m)).map_err(|e| format!("flange-presets.lua not written: {e}"))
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
    fn load_writes_an_empty_mine_file_once_and_reads_an_edited_one() {
        let dir = std::env::temp_dir().join(format!("cadaster-presets-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let (list, note) = load(&dir);
        assert_eq!((list.len(), note.as_str()), (0, ""));
        assert!(crate::places::flange_presets_file(&dir).exists());
        let more = vec![Preset::new("Mine", true, &[(0, 30.0), (1, 40.0), (4, 10.0)])];
        save(&dir, &more).unwrap();
        assert_eq!(load(&dir).0, more);
        std::fs::write(crate::places::flange_presets_file(&dir), "return { nonsense").unwrap();
        let (list, note) = load(&dir);
        assert!(list.is_empty() && note.starts_with("! flange-presets.lua"), "{note}");
    }

    #[test]
    fn a_file_of_the_old_version_gives_the_built_in_rows_to_standard_and_keeps_the_others() {
        let dir = std::env::temp_dir().join(format!("cadaster-presets-old-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let mut old = defaults();
        old.push(Preset::new("Corner 45", false, &[(0, 45.0), (1, 70.0)]));
        // a built-in name with other numbers is the person's own row
        old[0] = Preset::new("L 90/50", false, &[(0, 90.0), (1, 55.0)]);
        save(&dir, &old).unwrap();
        let (mine, note) = load(&dir);
        assert_eq!(note, "");
        let names: Vec<&str> = mine.iter().map(|p| p.name.as_str()).collect();
        assert_eq!(names, vec!["L 90/50", "Corner 45"]);
        // the file was written again without the four rows that are as built in, and a second load changes nothing
        let (back, _) = read(&std::fs::read_to_string(crate::places::flange_presets_file(&dir)).unwrap()).unwrap();
        assert_eq!(back, mine);
        assert_eq!(load(&dir).0, mine);
    }

    #[test]
    fn marks_not_preferred_are_written_read_and_kept_by_save() {
        let list = vec![Preset::new("Mine A", true, &[(0, 30.0), (1, 40.0), (4, 10.0)]), Preset::new("Mine B", false, &[(0, 45.0), (1, 70.0)])];
        let m = Marks { mine_off: vec![String::from("Mine B")], standard_off: vec![String::from("L 45/30")] };
        let text = text_with(&list, &m);
        assert!(text.contains("preferred = false") && text.contains("standard_not_preferred = { \"L 45/30\" }"), "{text}");
        // the rows read back the same, the marks too
        assert_eq!(read(&text).unwrap().0, list);
        assert_eq!(marks(&text), m);
        // save keeps the marks of rows that stay, and drops those of rows that are gone
        let dir = std::env::temp_dir().join(format!("cadaster-presets-marks-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        save_with(&dir, &list, &m).unwrap();
        save(&dir, &list[..1]).unwrap();
        let back = marks(&std::fs::read_to_string(crate::places::flange_presets_file(&dir)).unwrap());
        assert_eq!(back, Marks { mine_off: vec![], standard_off: vec![String::from("L 45/30")] });
        assert_eq!(load(&dir).0, list[..1].to_vec());
    }

    #[test]
    fn the_table_has_empty_cells_and_a_row_gives_the_preset_back() {
        let t = table(&defaults());
        assert_eq!(t.columns[..5], ["name", "mode", "angle", "height", "length"]);
        let z = t.rows.iter().find(|r| r[0] == "Z 60/250/50").unwrap();
        assert_eq!(z[1..], ["Z", "60", "250", "", "", "", "50", "", "", "", ""]);
        let row: Vec<(String, String)> = t.columns.iter().cloned().zip(z.iter().cloned()).collect();
        assert_eq!(Preset::from_row(&row).unwrap(), defaults().into_iter().find(|p| p.name == "Z 60/250/50").unwrap());
        let own = Preset { name: "Len".into(), z: false, by_height: false, vals: vec![(0, 30.0), (1, 70.0)] };
        let t = table(&[own.clone()]);
        let row: Vec<(String, String)> = t.columns.iter().cloned().zip(t.rows[0].iter().cloned()).collect();
        assert_eq!(Preset::from_row(&row).unwrap(), own);
    }
}
