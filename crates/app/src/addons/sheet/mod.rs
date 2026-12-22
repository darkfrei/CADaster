// add-on: sheet metal
pub mod boxpanel;
pub mod boxwrap;
pub mod flange;
pub mod ops;
pub mod panel;
pub mod presets;
pub mod tables;
pub mod trim;
mod trim_check;
pub mod unfold;
pub mod unfold_play;
pub mod ribbon;
mod settings;

use crate::addons::{Addon, Place};
use crate::library_edit::Kind;
use crate::model::How;

/// the lines of the right-click menus
pub(crate) const FLAT_LINE: &str = "Flat pattern (a new part beside it)";
pub(crate) const FLANGE_LINE: &str = "Flange on a side";

pub(crate) static ADDON: Addon = Addon {
    name: "sheet",
    title: "sheet metal",
    about: "plates, bent profiles, flanges, boxes and their flat patterns",
    switch: settings::SWITCH,
    settings: settings::SETTINGS,
    files: &[Kind::Sheet],
    old_files,
    tables: tables::TABLES,
    operations: ops::OPERATIONS,
    // its lines of cad_help are still in the text of the core (mcp.rs)
    topics: &["sheet"],
    help_words: |cmd| (cmd == "sheet.flange").then_some(ops::FLANGE_WORDS),
    // `flange` was never given up: it is the word the flange code itself reads
    words: &["flange"],
    old_words: ops::OLD_WORDS,
    normalize: &ops::normalize,
    defaults: ops::window_defaults,
    menu: &[FLAT_LINE, FLANGE_LINE],
    register: &ribbon::register,
    place: &|set| match set {
        "direct" => Place { tab: "Sheet Metal", after: &["File"] },
        _ => Place { tab: "Sheet", after: &["Model"] },
    },
    rows: &ribbon::rows_in,
    close: |app| {
        // an animation of the unfolding ends with the add-on
        unfold_play::finish(app);
        (app.flange, app.boxing) = (None, None);
        if app.pull.is_some_and(|p| p.how == How::Sheet) {
            app.pull_end(false);
        }
    },
    sample: &["part name Plate", "rect from 0 0 to 60 40", "sheet.plate thickness 2 radius 2 k 0.33"],
    ..Addon::NONE
};

// 0.0.33: the presets lay in settings\, the sheet tables in library\
fn old_files(base: &std::path::Path) -> Vec<(String, std::path::PathBuf)> {
    let mut v = vec![(String::from("settings/flange-presets.lua"), crate::places::flange_presets_file(base))];
    if let Ok(d) = std::fs::read_dir(crate::places::library(base)) {
        let mut names: Vec<String> = d.filter_map(|e| e.ok()).filter_map(|e| e.file_name().into_string().ok()).filter(|n| n.starts_with("sheet-") && n.ends_with(".lua")).collect();
        names.sort();
        v.extend(names.into_iter().map(|n| (format!("library/{n}"), crate::places::table_file(base, Some("sheet"), &n))));
    }
    v
}
