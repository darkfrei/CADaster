// the tables of the sheet add-on for the table lists (tables.rs): the sheet thicknesses with
// their bending numbers (addons\sheet\sheet-steel.lua) and the presets of the flange panel
// (addons\sheet\flange-presets.lua + the built-in ones).
use crate::addons::sheet::presets::{self, Marks, Preset};
use crate::app::App;
use crate::doc::short;
use crate::library_edit::Kind as LKind;
use crate::tables::{field, lib_add, lib_remove, lib_rows, lib_set, num_cell, preferred_of, same_key, Field, Row, Rows, TableImpl};

pub(crate) const TABLES: &[&dyn TableImpl] = &[&Thickness, &FlangePresets];

// ---------------------------------------------------------------------------------------
// sheet thicknesses: the rows of the sheet file belong to the material named in it; the other
// thicknesses a material comes in (library/materials.lua) bend by the rule (radius = thickness,
// K of DIN 6935). Those "rule rows" are shown too; marking or editing one writes it into the
// sheet file first.

pub(crate) struct Thickness;

const THICKNESS_FIELDS: [Field; 4] = [
    field("thickness", true, "mm"),
    field("inside_radius", false, "mm; empty: as thick as the sheet"),
    field("k_factor", false, "auto, or a number up to 1"),
    field("preferred", false, "on or off"),
];

impl Thickness {
    /// the material of the sheet panel, else the one of the sheet file
    fn material(app: &App) -> String {
        if app.sheet_material.is_empty() {
            app.lib.material.clone()
        } else {
            app.sheet_material.clone()
        }
    }

    /// the row of the sheet file with this thickness
    fn index(app: &App, key: &str) -> Option<usize> {
        lib_rows(app, LKind::Sheet).ok()?.iter().position(|r| !r.off && same_key(&num_cell(&r.row, "thickness"), key))
    }

    /// the sheet file holds the bending rows of the material of the panel
    fn own(app: &App) -> Result<(), String> {
        let m = Self::material(app);
        if m != app.lib.material {
            return Err(format!("the bending rows of {} belong to {}; {m} bends by the rule (its thicknesses are set in library/materials.lua, Settings window > Materials)", crate::settings_window::sheet_file(app), app.lib.material));
        }
        Ok(())
    }

    /// a rule row is written into the sheet file (radius = thickness, K auto) with these values
    fn materialize(app: &mut App, key: &str, vals: &[(String, String)]) -> Result<(), String> {
        let mut all: Vec<(String, String)> = vec![(String::from("thickness"), key.to_string()), (String::from("inside_radius"), key.to_string()), (String::from("k_factor"), String::from("auto"))];
        for (n, v) in vals {
            match all.iter_mut().find(|a| &a.0 == n) {
                Some(a) => a.1 = v.clone(),
                None => all.push((n.clone(), v.clone())),
            }
        }
        lib_add(app, LKind::Sheet, &all)
    }
}

impl TableImpl for Thickness {
    fn name(&self) -> &'static str {
        "thickness"
    }
    fn kind(&self) -> &'static str {
        "thickness"
    }
    fn title(&self) -> &'static str {
        "Sheet thickness"
    }
    fn file(&self, app: &App) -> String {
        format!("addons\\sheet\\{}", crate::settings_window::sheet_file(app))
    }
    fn rows(&self, app: &App) -> Result<Rows, String> {
        let m = Self::material(app);
        let mut rows: Vec<(f64, Row)> = vec![];
        if m == app.lib.material {
            for r in lib_rows(app, LKind::Sheet)?.into_iter().filter(|r| !r.off) {
                let Some(t) = r.row.num("thickness").filter(|t| *t > 0.0) else { continue };
                let rad = r.row.num("inside_radius").filter(|x| *x > 0.0).unwrap_or(t);
                let k = r.row.num("k_factor").filter(|k| *k > 0.0 && *k <= 1.0).unwrap_or(crate::library::k_of(rad, t));
                rows.push((t, Row { page: 0, key: short(t), cells: vec![short(t), short(rad), short((k * 10000.0).round() / 10000.0)], preferred: preferred_of(&r.row), standard: !r.added }));
            }
        }
        for t in app.lib.thicknesses(&m) {
            if !rows.iter().any(|r| (r.0 - t).abs() < 1e-9) {
                let k = crate::library::k_of(t, t);
                rows.push((t, Row { page: 0, key: short(t), cells: vec![short(t), short(t), short((k * 10000.0).round() / 10000.0)], preferred: true, standard: true }));
            }
        }
        rows.sort_by(|a, b| a.0.total_cmp(&b.0));
        Ok(Rows { pages: vec![String::from("Sheet")], columns: ["t", "r", "K"].iter().map(|c| c.to_string()).collect(), rows: rows.into_iter().map(|r| r.1).collect() })
    }
    /// a part whose first step is a sheet uses the row of its thickness, when it has no
    /// material of its own or the one the rows belong to
    fn uses(&self, app: &App, d: &crate::doc::Doc) -> Vec<String> {
        let mine = app.project.words_on(d).any(|w| w.material.as_ref().is_none_or(|m| *m == Self::material(app)));
        d.sheet_kept().filter(|_| mine).map(|t| vec![short(t)]).unwrap_or_default()
    }
    fn fields(&self) -> Vec<Field> {
        THICKNESS_FIELDS.to_vec()
    }
    fn values(&self, app: &App, key: &str) -> Vec<String> {
        let rows = self.rows(app).unwrap_or_default();
        let Some(r) = rows.rows.iter().find(|r| same_key(&r.key, key)) else { return vec![String::new(); 4] };
        let file = lib_rows(app, LKind::Sheet).unwrap_or_default();
        let k = file.iter().find(|f| same_key(&num_cell(&f.row, "thickness"), key)).map_or(String::from("auto"), |f| num_cell(&f.row, "k_factor"));
        vec![r.cells[0].clone(), r.cells[1].clone(), if k.is_empty() { String::from("auto") } else { k }, String::from(if r.preferred { "on" } else { "off" })]
    }
    fn prefer(&self, app: &mut App, key: &str, on: bool) -> Result<String, String> {
        Self::own(app)?;
        let val = [(String::from("preferred"), on.to_string())];
        match Self::index(app, key) {
            Some(i) => lib_set(app, LKind::Sheet, i, &val)?,
            None => Self::materialize(app, key, &val)?,
        }
        Ok(format!("{key} mm: {}", if on { "preferred" } else { "not preferred" }))
    }
    fn add(&self, app: &mut App, vals: &[(String, String)]) -> Result<String, String> {
        Self::own(app)?;
        let t = vals.iter().find(|v| v.0 == "thickness").map(|v| v.1.clone()).unwrap_or_default();
        if self.rows(app)?.rows.iter().any(|r| same_key(&r.key, &t)) {
            return Err(format!("the table has {t} mm already: Edit changes it"));
        }
        lib_add(app, LKind::Sheet, vals)?;
        Ok(format!("{t} mm added to {}", self.file(app)))
    }
    fn edit(&self, app: &mut App, key: &str, vals: &[(String, String)]) -> Result<String, String> {
        Self::own(app)?;
        if let Some(new) = vals.iter().find(|v| v.0 == "thickness").map(|v| v.1.clone()) {
            if !same_key(&new, key) && self.rows(app)?.rows.iter().any(|r| same_key(&r.key, &new)) {
                return Err(format!("the table has {new} mm already"));
            }
        }
        match Self::index(app, key) {
            Some(i) => lib_set(app, LKind::Sheet, i, vals)?,
            None => Self::materialize(app, key, vals)?,
        }
        Ok(format!("{key} mm changed in {}", self.file(app)))
    }
    fn remove(&self, app: &mut App, key: &str) -> Result<String, String> {
        let Some(i) = Self::index(app, key).filter(|_| Self::material(app) == app.lib.material) else {
            return Err(format!("{key} mm is not a row of {}: it is a thickness of {} in library/materials.lua (Settings window > Materials)", self.file(app), Self::material(app)));
        };
        lib_remove(app, LKind::Sheet, i)?;
        Ok(format!("{key} mm deleted from {}", self.file(app)))
    }
    fn current(&self, app: &App) -> Option<String> {
        app.pull().and_then(|p| p.sheet).map(|s| short(s.t))
    }
}

// ---------------------------------------------------------------------------------------
// flange presets: tab Mine (the file) and tab Standard (built in, read-only; only its mark is
// kept in the file)

pub(crate) struct FlangePresets;

/// the fields of the row editor and the columns of presets::table they fill
const PRESET_FIELDS: [(Field, &str); 13] = [
    (field("name", true, "the name in the list"), "name"),
    (field("mode", false, "L (plain wall) or Z (wall and rim)"), "mode"),
    (field("angle", false, "deg"), "angle"),
    (field("height", false, "mm over the plate"), "height"),
    (field("length", false, "mm, instead of height"), "length"),
    (field("wall_left", false, "mm shorter at the left"), "wall l"),
    (field("wall_right", false, "mm shorter at the right"), "wall r"),
    (field("rim", false, "mm (Z)"), "rim"),
    (field("rim_left", false, "mm"), "rim l"),
    (field("rim_right", false, "mm"), "rim r"),
    (field("slit", false, "mm"), "slit"),
    (field("gap", false, "mm"), "gap"),
    (field("preferred", false, "on or off"), ""),
];

/// the text of the presets file: the file beside the program, or the memory of a run without files
pub(crate) fn presets_text(app: &App) -> String {
    if app.swin.files {
        return std::fs::read_to_string(crate::places::flange_presets_file(&app.folder())).unwrap_or_default();
    }
    app.pui.memory.iter().find(|m| m.0 == "flange-presets.lua").map(|m| m.1.clone()).unwrap_or_default()
}

fn presets_write(app: &mut App, list: &[Preset], m: &Marks) -> Result<(), String> {
    if app.swin.files {
        presets::save_with(&app.folder(), list, m)?;
    } else {
        let text = presets::text_with(list, m);
        app.pui.memory.retain(|x| x.0 != "flange-presets.lua");
        app.pui.memory.push((String::from("flange-presets.lua"), text));
    }
    // the open flange panel takes the new rows
    if let Some(f) = app.flange_mut() {
        f.presets = list.to_vec();
    }
    Ok(())
}

/// the presets of tab Mine (a bad file: none)
pub(crate) fn mine(app: &App) -> Vec<Preset> {
    presets::read(&presets_text(app)).map(|r| r.0).unwrap_or_default()
}

/// the person's presets are kept in memory in a run without files (Save as preset)
pub(crate) fn keep_in_memory(app: &mut App, list: &[Preset]) {
    let m = presets::marks(&presets_text(app));
    let _ = presets_write(app, list, &m);
}

impl FlangePresets {
    fn preset_of(vals: &[(String, String)], base: Option<&[String]>) -> Result<(Preset, Option<bool>), String> {
        // the cells as presets::table writes them, the given values over those of the row
        let columns = presets::table(&[]).columns;
        let mut cells: Vec<String> = base.map(|b| b.to_vec()).unwrap_or_else(|| vec![String::new(); columns.len()]);
        let mut pref = None;
        for (n, v) in vals {
            let Some((_, col)) = PRESET_FIELDS.iter().find(|f| f.0.name == n) else { return Err(format!("{n} is not a field of the presets")) };
            if n == "preferred" {
                pref = Some(crate::tables::on_off(v).ok_or("preferred: on or off")?);
                continue;
            }
            let v = v.trim();
            if !matches!(n.as_str(), "name" | "mode") && !v.is_empty() && v.replace(',', ".").parse::<f64>().ok().filter(|x| x.is_finite() && *x >= 0.0).is_none() {
                return Err(format!("{n}: \"{v}\" is not a number of 0 or more"));
            }
            if n == "mode" && !v.is_empty() && !v.eq_ignore_ascii_case("l") && !v.eq_ignore_ascii_case("z") {
                return Err(String::from("mode: L or Z"));
            }
            if !v.chars().all(|c| (' '..='~').contains(&c)) {
                return Err(format!("{n}: only plain ASCII letters are possible"));
            }
            if let Some(i) = columns.iter().position(|c| c == col) {
                cells[i] = v.replace(',', ".").replace('"', "'");
            }
        }
        // height and length are one row of the panel: the one given last wins
        let (hi, li) = (columns.iter().position(|c| c == "height").unwrap_or(3), columns.iter().position(|c| c == "length").unwrap_or(4));
        if vals.iter().any(|v| v.0 == "length" && !v.1.trim().is_empty()) {
            cells[hi].clear();
        } else if vals.iter().any(|v| v.0 == "height" && !v.1.trim().is_empty()) {
            cells[li].clear();
        }
        let row: Vec<(String, String)> = columns.iter().cloned().zip(cells).collect();
        let p = Preset::from_row(&row).ok_or("name is required")?;
        if p.vals.is_empty() {
            return Err(String::from("a preset needs at least one value (angle, height ...)"));
        }
        Ok((p, pref))
    }
}

impl TableImpl for FlangePresets {
    fn name(&self) -> &'static str {
        "flange_presets"
    }
    fn kind(&self) -> &'static str {
        "flange_preset"
    }
    fn title(&self) -> &'static str {
        "Flange presets"
    }
    fn file(&self, _app: &App) -> String {
        String::from("addons\\sheet\\flange-presets.lua")
    }
    fn rows(&self, app: &App) -> Result<Rows, String> {
        let text = presets_text(app);
        let m = presets::marks(&text);
        let own = presets::read(&text).map(|r| r.0).unwrap_or_default();
        let table = presets::table(&[]);
        let mut rows = vec![];
        for (page, list, off) in [(0, own, &m.mine_off), (1, presets::defaults(), &m.standard_off)] {
            let t = presets::table(&list);
            for (p, cells) in list.iter().zip(t.rows) {
                rows.push(Row { page, key: p.name.clone(), cells, preferred: !off.contains(&p.name), standard: page == 1 });
            }
        }
        Ok(Rows { pages: vec![String::from("Mine"), String::from("Standard")], columns: table.columns, rows })
    }
    fn first_page(&self, rows: &Rows) -> usize {
        usize::from(!rows.rows.iter().any(|r| r.page == 0))
    }
    /// a flange uses a preset when it has every value the preset sets (and a rim exactly when
    /// the preset is a Z); every flanged side counts once
    fn uses(&self, app: &App, d: &crate::doc::Doc) -> Vec<String> {
        let (asks, gap) = d.flanges_kept();
        if asks.is_empty() {
            return vec![];
        }
        let all: Vec<Preset> = mine(app).into_iter().chain(presets::defaults()).collect();
        let value = |a: &crate::addons::sheet::flange::Ask, row: usize| match row {
            0 => a.angle,
            1 => a.size,
            2 => a.ends[0],
            3 => a.ends[1],
            4 => a.rim,
            5 => a.inset[0],
            6 => a.inset[1],
            7 => a.slit,
            _ => gap,
        };
        asks.iter()
            .flat_map(|a| {
                all.iter()
                    .filter(move |p| p.z == (a.rim > 0.0) && p.by_height == a.by_height && p.vals.iter().all(|(row, v)| (value(a, *row) - v).abs() < 1e-6))
                    .map(|p| p.name.clone())
                    .collect::<Vec<_>>()
            })
            .collect()
    }
    fn fields(&self) -> Vec<Field> {
        PRESET_FIELDS.iter().map(|f| f.0.clone()).collect()
    }
    fn values(&self, app: &App, key: &str) -> Vec<String> {
        let rows = self.rows(app).unwrap_or_default();
        let Some(r) = rows.rows.iter().find(|r| r.key == key) else { return vec![String::new(); PRESET_FIELDS.len()] };
        PRESET_FIELDS
            .iter()
            .map(|(f, col)| match f.name {
                "preferred" => String::from(if r.preferred { "on" } else { "off" }),
                _ => rows.columns.iter().position(|c| c == col).and_then(|i| r.cells.get(i).cloned()).unwrap_or_default(),
            })
            .collect()
    }
    fn prefer(&self, app: &mut App, key: &str, on: bool) -> Result<String, String> {
        let text = presets_text(app);
        let mut m = presets::marks(&text);
        let own = mine(app);
        let list = if own.iter().any(|p| p.name == key) { &mut m.mine_off } else { &mut m.standard_off };
        list.retain(|n| n != key);
        if !on {
            list.push(key.to_string());
        }
        presets_write(app, &own, &m)?;
        Ok(format!("{key}: {}", if on { "preferred" } else { "not preferred" }))
    }
    fn add(&self, app: &mut App, vals: &[(String, String)]) -> Result<String, String> {
        let (p, pref) = Self::preset_of(vals, None)?;
        if self.rows(app)?.rows.iter().any(|r| r.key == p.name) {
            return Err(format!("a preset {} exists already: choose another name", p.name));
        }
        let mut own = mine(app);
        let mut m = presets::marks(&presets_text(app));
        if pref == Some(false) {
            m.mine_off.push(p.name.clone());
        }
        let name = p.name.clone();
        own.push(p);
        presets_write(app, &own, &m)?;
        Ok(format!("preset {name} added (tab Mine)"))
    }
    fn edit(&self, app: &mut App, key: &str, vals: &[(String, String)]) -> Result<String, String> {
        let rows = self.rows(app)?;
        let Some(r) = rows.rows.iter().find(|r| r.key == key && r.page == 0) else {
            return Err(format!("{key} is a built-in preset (tab Standard): Insert a copy under a new name and change that"));
        };
        let (p, pref) = Self::preset_of(vals, Some(&r.cells))?;
        if p.name != key && rows.rows.iter().any(|o| o.key == p.name) {
            return Err(format!("a preset {} exists already", p.name));
        }
        let mut own = mine(app);
        let mut m = presets::marks(&presets_text(app));
        let off = m.mine_off.contains(&key.to_string());
        m.mine_off.retain(|n| n != key);
        if pref.map_or(off, |on| !on) {
            m.mine_off.push(p.name.clone());
        }
        if let Some(o) = own.iter_mut().find(|o| o.name == key) {
            *o = p;
        }
        presets_write(app, &own, &m)?;
        Ok(format!("preset {key} changed"))
    }
    fn remove(&self, app: &mut App, key: &str) -> Result<String, String> {
        let mut own = mine(app);
        if !own.iter().any(|p| p.name == key) {
            return Err(format!("{key} is a built-in preset (tab Standard): it cannot be deleted; switch it to not preferred instead"));
        }
        own.retain(|p| p.name != key);
        let mut m = presets::marks(&presets_text(app));
        m.mine_off.retain(|n| n != key);
        presets_write(app, &own, &m)?;
        Ok(format!("preset {key} deleted"))
    }
    fn current(&self, _app: &App) -> Option<String> {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::Settings;

    fn app() -> App {
        let mut a = App::new(Settings::defaults());
        a.script("size 1000 700").unwrap();
        a
    }

    #[test]
    fn thickness_rows_marks_inserts_and_deletes_go_to_the_sheet_file() {
        let mut a = app();
        let rows = Thickness.rows(&a).unwrap();
        // the rows of the file (1 .. 30) and the other thicknesses of the material (0.5 ...)
        assert!(rows.rows.iter().any(|r| r.key == "4" && r.standard && r.preferred));
        assert!(rows.rows.iter().any(|r| r.key == "0.5"));
        assert!(a.run("table thickness prefer row 4 off"), "{}", a.note);
        let text = crate::settings_window::read_text(&a, LKind::Sheet).unwrap();
        assert!(text.lines().any(|l| l.contains("thickness = 4,") && l.contains("preferred = false")), "{text}");
        assert!(!Thickness.rows(&a).unwrap().rows.iter().find(|r| r.key == "4").unwrap().preferred);
        // a rule row is written into the file when it is marked
        assert!(a.run("table thickness prefer row 0.5 off"), "{}", a.note);
        assert!(Thickness::index(&a, "0.5").is_some());
        // insert, edit, delete
        assert!(a.run("table thickness add thickness 7 inside_radius 9 k_factor 0.4 preferred off"), "{}", a.note);
        let r = Thickness.rows(&a).unwrap().rows.into_iter().find(|r| r.key == "7").unwrap();
        assert_eq!((r.cells.clone(), r.preferred, r.standard), (vec![String::from("7"), String::from("9"), String::from("0.4")], false, false));
        assert!(!a.run("table thickness add thickness 7"), "the same row twice");
        assert!(a.run("table thickness edit row 7 inside_radius 10"), "{}", a.note);
        assert_eq!(Thickness.rows(&a).unwrap().rows.into_iter().find(|r| r.key == "7").unwrap().cells[1], "10");
        assert!(a.lib.sheet.iter().any(|s| s.t == 7.0 && s.r == 10.0), "the library is read again");
        assert!(a.run("table thickness remove row 7"), "{}", a.note);
        assert!(!Thickness.rows(&a).unwrap().rows.iter().any(|r| r.key == "7"));
        assert!(a.project.recipe().is_empty(), "table commands are not steps of the model");
        // a rule row cannot be deleted from the sheet file
        assert!(!a.run("table thickness remove row 0.8"), "{}", a.note);
    }

    #[test]
    fn a_row_used_in_the_project_is_counted_and_refuses_to_be_deleted() {
        let mut a = app();
        a.script("rect from 0 0 to 100 50; sheet.plate thickness 3; part name Second; rect from 0 0 to 10 10; sheet.plate thickness 3").unwrap();
        let used = crate::tables::used(&a, &Thickness);
        assert_eq!(crate::tables::used_of(&used, "3").0, 2, "{used:?}");
        assert!(!a.run("table thickness remove row 3"));
        assert!(a.note.contains("used 2 times") && a.note.contains("Second"), "{}", a.note);
        // the list text shows the count
        assert!(a.run("table thickness list"));
        assert!(a.note.lines().any(|l| l.starts_with("3 3 ") && l.contains("| 2 (")), "{}", a.note);
    }

    #[test]
    fn presets_mine_and_standard_marks_and_edits() {
        let mut a = app();
        assert!(a.run("table flange_presets add name \"My Z\" mode Z angle 80 height 120 rim 20"), "{}", a.note);
        assert!(a.run("table flange_presets prefer row \"L 45/30\" off"), "{}", a.note);
        assert!(a.run("table flange_presets prefer row \"My Z\" off"), "{}", a.note);
        let rows = FlangePresets.rows(&a).unwrap();
        let my = rows.rows.iter().find(|r| r.key == "My Z").unwrap();
        assert_eq!((my.page, my.preferred, my.standard), (0, false, false));
        assert!(!rows.rows.iter().find(|r| r.key == "L 45/30").unwrap().preferred);
        assert!(a.run("table flange_presets edit row \"My Z\" name \"My Z2\" rim 25"), "{}", a.note);
        let rows = FlangePresets.rows(&a).unwrap();
        let my = rows.rows.iter().find(|r| r.key == "My Z2").unwrap();
        assert!(!my.preferred, "the mark goes with the new name");
        assert_eq!(mine(&a)[0].vals, vec![(0, 80.0), (1, 120.0), (4, 25.0)]);
        // the built-in rows are read-only
        assert!(!a.run("table flange_presets remove row \"L 90/50\""));
        assert!(!a.run("table flange_presets edit row \"L 90/50\" angle 80"));
        assert!(a.run("table flange_presets remove row \"My Z2\""), "{}", a.note);
        assert!(mine(&a).is_empty());
    }

    #[test]
    fn a_flange_uses_the_presets_whose_values_it_has_and_only_while_it_is_there() {
        let mut a = app();
        a.script("rect from 0 0 to 400 300; sheet.plate thickness 2; sheet.flange side 0 angle 90 height 50; sheet.flange side 2 angle 60 height 250 rim 50").unwrap();
        let count = |a: &App, k: &str| crate::tables::used_of(&crate::tables::used(a, &FlangePresets), k).0;
        assert_eq!((count(&a, "L 90/50"), count(&a, "Z 60/250/50"), count(&a, "Z 90/250/50")), (1, 1, 0), "{}", a.note);
        assert!(a.run("sheet.flange side 0 off"), "{}", a.note);
        assert_eq!(count(&a, "L 90/50"), 0, "a flange that is gone is not a use");
    }

    #[test]
    fn a_deleted_part_and_an_open_preview_are_not_uses() {
        let mut a = app();
        a.script("rect from 0 0 to 100 50; sheet.plate thickness 3").unwrap();
        let count = |a: &App, k: &str| crate::tables::used_of(&crate::tables::used(a, &Thickness), k).0;
        assert_eq!(count(&a, "3"), 1);
        // the sheet panel shows 5 mm: nothing is accepted yet
        a.script("key j; key 5; key tab").unwrap();
        assert_eq!(a.pull().unwrap().sheet.unwrap().t, 5.0);
        assert_eq!((count(&a, "3"), count(&a, "5")), (1, 0));
        a.script("key enter").unwrap();
        // accepted: a second part; the first one stays as it is
        assert_eq!((count(&a, "3"), count(&a, "5")), (1, 1), "{}", a.note);
        assert!(a.run("delete row \"Part.2\""), "{}", a.note);
        assert_eq!(count(&a, "5"), 0);
    }

    #[test]
    fn the_tables_of_the_add_on_are_not_offered_while_it_is_off() {
        let mut a = app();
        assert!(a.run("set addons.sheet off"));
        assert!(!a.run("table thickness list"));
        assert!(a.note.contains("sheet"), "{}", a.note);
        assert!(!a.run("table flange_presets list"));
        assert!(a.run("table fasteners list"), "{}", a.note);
        assert!(a.run("table"));
        assert!(a.note.contains("thickness (add-on sheet: off)"), "{}", a.note);
        a.open_table_list("thickness");
        assert!(a.popup.is_none() && a.note.starts_with('!'), "{}", a.note);
        assert!(a.run("set addons.sheet on"));
        assert!(a.run("table thickness list"), "{}", a.note);
    }
}
