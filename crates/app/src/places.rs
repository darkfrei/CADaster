// the places of all files of the program. Only cadaster.exe lies in the folder of the program
// (the "base"); every other file has its place in a sub-folder. No other file of the program
// builds a path: it asks one of the functions here.
//
//   settings\   settings-interface.lua, settings-modeling.lua, icons.lua
//   settings\ribbons\  one file per ribbon set: default.lua, direct.lua, and the person's own
//   icons\      icons-set.txt and icons-roles.txt: the built-in pictures and their colours
//   library\    the library table of the core (materials)
//   addons\<name>\  the files of one add-on: for the sheet-metal add-on (addons\sheet\)
//               settings-sheet.lua (every sheet.* setting), sheet-steel.lua (the sheet
//               thicknesses), flange-presets.lua; for the libraries of standard parts
//               (addons\fasteners\, addons\pins\) their settings and tables of sizes
//   macros\     one text file per macro
//   work\       start.log: the last ten starts, step by step with their seconds
//   work\       project.cadaster (the working project), project-old.cadaster; a project
//               file that could not be read: project.cadaster.unreadable-1, -2 ... (keeping.rs)
//   work\running\  the files of the programs that run (free_file.rs)
//   projects\   saved projects (.cdf, .cdg, older .cadaster)      parts\  saved parts      examples\  the examples
//   logs\       cadaster-log.txt (this run), cadaster-log-1.txt ... -9.txt (the runs before)
//   exports\    STEP and STL files the program writes without being given a path
//   imports\    the copies of the STEP files that projects have opened (named by checksum)
//   import-step\  put STEP files here: File > Open STEP lists them
//   docs\       GUIDE.txt and other texts (the program does not write here)
use crate::addons::ADDONS;
use std::path::{Path, PathBuf};

// on the stage of a show what is saved, exported and listed lies in ONE folder, outputs beside the script (show.rs)
fn stage(base: &Path, folder: &str) -> PathBuf {
    crate::show::stage_outputs(base).unwrap_or_else(|| base.join(folder))
}

pub fn settings(base: &Path) -> PathBuf {
    base.join("settings")
}

pub fn library(base: &Path) -> PathBuf {
    base.join("library")
}

pub fn macros(base: &Path) -> PathBuf {
    base.join("macros")
}

pub fn work(base: &Path) -> PathBuf {
    base.join("work")
}

pub fn projects(base: &Path) -> PathBuf {
    stage(base, "projects")
}

pub fn parts(base: &Path) -> PathBuf {
    stage(base, "parts")
}

pub fn examples(base: &Path) -> PathBuf {
    crate::show::stage_examples(base).unwrap_or_else(|| base.join("examples"))
}

pub fn logs(base: &Path) -> PathBuf {
    base.join("logs")
}

/// the project's own copies of the STEP files that were opened (stepin.rs): the logs of all
/// projects name them, so a file here must stay as long as a project uses it
pub fn imports(base: &Path) -> PathBuf {
    base.join("imports")
}

/// the folder whose STEP files File > Open STEP lists
pub fn step_files(base: &Path) -> PathBuf {
    stage(base, "import-step")
}

/// the folder whose STL files File > Mesh for reference lists (underlay.rs)
pub fn stl_files(base: &Path) -> PathBuf {
    stage(base, "import-stl")
}

pub fn exports(base: &Path) -> PathBuf {
    stage(base, "exports")
}

/// a folder by the name the lists of the program use ("projects", "parts", "examples")
pub fn named(base: &Path, folder: &str) -> PathBuf {
    match folder {
        "projects" => projects(base),
        "parts" => parts(base),
        "examples" => examples(base),
        "import-step" => step_files(base),
        "import-stl" => stl_files(base),
        other => base.join(other),
    }
}

/// a settings file (settings-interface.lua ...)
pub fn settings_file(base: &Path, name: &str) -> PathBuf {
    // the settings of an add-on lie in the folder of the add-on
    let own = name.strip_prefix("settings-").and_then(|n| n.strip_suffix(".lua")).and_then(crate::addons::find);
    match own {
        Some(a) => addon_dir(base, a.name).join(name),
        None => settings(base).join(name),
    }
}

/// the folder of an add-on (addons\sheet, ...): its files lie there, none elsewhere
pub fn addon_dir(base: &Path, name: &str) -> PathBuf {
    base.join("addons").join(name)
}

pub fn icons_file(base: &Path) -> PathBuf {
    settings(base).join("icons.lua")
}

/// the drawings of the built-in pictures
pub fn icons_set_file(base: &Path) -> PathBuf {
    base.join("icons").join("icons-set.txt")
}

/// the colour roles of the built-in pictures
pub fn icons_roles_file(base: &Path) -> PathBuf {
    base.join("icons").join("icons-roles.txt")
}

/// the folder of the ribbon sets
pub fn ribbons(base: &Path) -> PathBuf {
    settings(base).join("ribbons")
}

/// the file of one ribbon set
pub fn ribbon_set_file(base: &Path, name: &str) -> PathBuf {
    ribbons(base).join(format!("{name}.lua"))
}

/// the presets of the flange panel (rows of LuaML the person can edit)
pub fn flange_presets_file(base: &Path) -> PathBuf {
    addon_dir(base, "sheet").join("flange-presets.lua")
}

/// a file of rows: in the folder of its add-on, or in the folder library (the core)
pub fn table_file(base: &Path, owner: Option<&str>, name: &str) -> PathBuf {
    match owner {
        Some(a) => addon_dir(base, a).join(name),
        None => library(base).join(name),
    }
}

pub fn macro_file(base: &Path, name: &str) -> PathBuf {
    macros(base).join(format!("{name}.txt"))
}

pub fn project_file(base: &Path) -> PathBuf {
    work(base).join("project.cadaster")
}

pub fn project_broken(base: &Path) -> PathBuf {
    work(base).join("project-broken.cadaster")
}

/// the log of this run (0) or of the run so many before it (run_log.rs)
pub fn log_file(base: &Path, run: usize) -> PathBuf {
    logs(base).join(log_name(run))
}

pub fn log_name(run: usize) -> String {
    if run == 0 { String::from("cadaster-log.txt") } else { format!("cadaster-log-{run}.txt") }
}

/// what every start of the window did and how long it took (start_log.rs)
pub fn start_log(base: &Path) -> PathBuf {
    work(base).join("start.log")
}

/// a file of the OLD layout (beside the program): only the migration and the readers of very
/// old formats use it
pub fn beside(base: &Path, name: &str) -> PathBuf {
    base.join(name)
}

/// a file of the exports folder
pub fn export_file(base: &Path, name: &str) -> PathBuf {
    exports(base).join(name)
}

/// the files of the old layouts and where they go now: the path of the old one under the
/// folder of the program, and the new place
fn moves(base: &Path) -> Vec<(String, PathBuf)> {
    let mut v: Vec<(String, PathBuf)> = [
        ("settings-interface.lua", settings_file(base, "settings-interface.lua")),
        ("settings-modeling.lua", settings_file(base, "settings-modeling.lua")),
        // up to 0.0.42 the ribbon was ONE file; it is the set default now
        ("ribbon.lua", ribbon_set_file(base, "default")),
        ("settings/ribbon.lua", ribbon_set_file(base, "default")),
        ("project.cadaster", project_file(base)),
        ("project-old.cadaster", work(base).join("project-old.cadaster")),
        ("project-broken.cadaster", project_broken(base)),
        ("cadaster-log.txt", log_file(base, 0)),
        ("cadaster-log-old.txt", log_file(base, 1)),
    ]
    .into_iter()
    .map(|(a, b)| (a.to_string(), b))
    .collect();
    // what moved into the folder of an add-on (not while it is off: it writes nothing then)
    for a in ADDONS.iter().filter(|a| crate::addons::on_disk(base, a.name)) {
        v.extend((a.old_files)(base));
    }
    v
}

/// at the start: the missing folders are made; a file of an old layout is moved to its new
/// place when that place is empty (renamed; when that fails it is copied and the old one
/// stays). Nothing is overwritten. Returns the names that were moved.
pub fn start(base: &Path) -> Vec<String> {
    for d in [settings(base), ribbons(base), library(base), macros(base), work(base), projects(base), parts(base), step_files(base), logs(base)] {
        let _ = std::fs::create_dir_all(d);
    }
    for a in ADDONS.iter().filter(|a| crate::addons::on_disk(base, a.name)) {
        let _ = std::fs::create_dir_all(addon_dir(base, a.name));
        crate::addons::data::write_missing(base, a);
    }
    let mut done = vec![];
    for (old, new) in moves(base) {
        let from = base.join(&old);
        if !from.is_file() || new.exists() {
            continue;
        }
        match std::fs::rename(&from, &new) {
            Ok(()) => done.push(old.to_string()),
            Err(_) => {
                if std::fs::read(&from).and_then(|t| crate::keeping::write(&new, t)).is_ok() {
                    done.push(format!("{old} (copied, the old one stays)"));
                }
            }
        }
    }
    done
}

/// the sentence for the note and the log
pub fn moved_note(done: &[String]) -> String {
    match done.is_empty() {
        true => String::new(),
        false => format!("files moved to their folders: {}", done.join(", ")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::Settings;

    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("cadaster-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    // the folder of the program as 0.0.33 left it
    fn old_layout(dir: &Path) {
        for d in ["settings", "library"] {
            std::fs::create_dir_all(dir.join(d)).unwrap();
        }
        std::fs::write(dir.join("library/sheet-steel.lua"), "-- my sheet table\nreturn {}\n").unwrap();
        std::fs::write(dir.join("library/materials.lua"), "-- materials\n").unwrap();
        std::fs::write(dir.join("settings/flange-presets.lua"), "return { { name = \"Mine\", mode = \"L\", angle = 45, height = 30 } }\n").unwrap();
        std::fs::write(dir.join("settings/settings-modeling.lua"), "model = {\n  default_height_mm = 33,\n}\nsheet = {\n  slit = \"2t\",\n  default_thickness_mm = 5,\n  flange_height_mm = 77,\n  flange_often_angle = \"10 20\",\n}\n").unwrap();
        std::fs::write(dir.join("settings/settings-interface.lua"), "sheet = {\n  flange_z_last_angle = \"45 75\",\n}\nview = {\n  theme = \"light\",\n}\n").unwrap();
    }

    #[test]
    fn the_sheet_files_move_into_the_folder_of_the_add_on_once() {
        let dir = temp("migrate");
        old_layout(&dir);
        let moved = start(&dir);
        assert!(moved.contains(&String::from("library/sheet-steel.lua")) && moved.contains(&String::from("settings/flange-presets.lua")), "{moved:?}");
        assert!(addon_dir(&dir, "sheet").join("sheet-steel.lua").is_file() && addon_dir(&dir, "sheet").join("flange-presets.lua").is_file());
        assert!(!dir.join("library/sheet-steel.lua").exists() && !dir.join("settings/flange-presets.lua").exists());
        // general files stay
        assert!(dir.join("library/materials.lua").is_file());
        // the sheet.* keys are carried with their values; the old files lose them
        let s = Settings::load(&dir);
        assert_eq!((s.s("sheet.slit"), s.n("sheet.default_thickness_mm"), s.n("sheet.flange_height_mm"), s.s("sheet.flange_often_angle"), s.s("sheet.flange_z_last_angle")), ("2t", 5.0, 77.0, "10 20", "45 75"));
        assert_eq!((s.n("model.default_height_mm"), s.s("view.theme")), (33.0, "light"));
        let sheet = std::fs::read_to_string(settings_file(&dir, "settings-sheet.lua")).unwrap();
        assert!(settings_file(&dir, "settings-sheet.lua").starts_with(addon_dir(&dir, "sheet")));
        assert!(sheet.contains("slit = \"2t\"") && sheet.contains("default_thickness_mm = 5"), "{sheet}");
        let modeling = std::fs::read_to_string(settings_file(&dir, "settings-modeling.lua")).unwrap();
        let interface = std::fs::read_to_string(settings_file(&dir, "settings-interface.lua")).unwrap();
        assert!(!modeling.contains("slit") && !modeling.contains("sheet") && modeling.contains("default_height_mm = 33"), "{modeling}");
        assert!(!interface.contains("flange_z_last_angle") && interface.contains("theme = \"light\""), "{interface}");
        // the presets are read from the new place
        assert_eq!(crate::addons::sheet::presets::load(&dir).0[0].name, "Mine");
        // a second start moves nothing and changes nothing
        let files = |d: &Path| {
            let mut v = vec![];
            for sub in ["settings", "library", "addons/sheet"] {
                for e in std::fs::read_dir(d.join(sub)).unwrap() {
                    let p = e.unwrap().path();
                    v.push((p.clone(), std::fs::read_to_string(&p).unwrap_or_default()));
                }
            }
            v.sort();
            v
        };
        // (the first load writes numbers like 0.40 in their normal form 0.4 on the next one)
        let _ = Settings::load(&dir);
        let before = files(&dir);
        assert!(start(&dir).is_empty());
        let again = Settings::load(&dir);
        assert_eq!((again.s("sheet.slit"), again.n("sheet.flange_height_mm")), ("2t", 77.0));
        let after = files(&dir);
        for (b, a) in before.iter().zip(&after) {
            let line = b.1.lines().zip(a.1.lines()).find(|(x, y)| x != y);
            assert!(b == a, "{} changed: {:?}", b.0.display(), line);
        }
        assert_eq!(before.len(), after.len());
        // a file that is there already is never overwritten
        std::fs::write(dir.join("library/sheet-steel.lua"), "old again").unwrap();
        assert!(start(&dir).is_empty());
        assert_eq!(std::fs::read_to_string(dir.join("library/sheet-steel.lua")).unwrap(), "old again");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_sheet_setting_lands_in_the_sheet_file_and_survives_a_restart() {
        let dir = temp("setting");
        start(&dir);
        let mut s = Settings::load(&dir);
        s.put_checked(&dir, "sheet.slit", "2t").unwrap();
        let text = std::fs::read_to_string(settings_file(&dir, "settings-sheet.lua")).unwrap();
        assert!(settings_file(&dir, "settings-sheet.lua").starts_with(addon_dir(&dir, "sheet")) && text.contains("slit = \"2t\""), "{text}");
        assert!(!std::fs::read_to_string(settings_file(&dir, "settings-modeling.lua")).unwrap().contains("slit"));
        assert_eq!(Settings::load(&dir).s("sheet.slit"), "2t");
        // the sheet table is found where the add-on keeps it (and made there when missing)
        let lib = crate::library::Library::load(&dir, &Settings::load(&dir));
        assert!(!lib.sheet.is_empty());
        assert!(addon_dir(&dir, "sheet").join("sheet-steel.lua").is_file() && !dir.join("library/sheet-steel.lua").exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_run_without_files_writes_and_moves_nothing() {
        let dir = temp("nofiles");
        old_layout(&dir);
        // Settings::defaults and a script without `files` touch no folder
        let mut a = crate::app::App::new(Settings::defaults());
        a.script("size 1000 700; set sheet.slit 0.5t").unwrap();
        assert_eq!(a.set.s("sheet.slit"), "0.5t");
        assert!(dir.join("library/sheet-steel.lua").is_file() && !addon_dir(&dir, "sheet").exists());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
