// the places of all files of the program. Only cadaster.exe lies in the folder of the program
// (the "base"); every other file has its place in a sub-folder. No other file of the program
// builds a path: it asks one of the functions here.
//
//   settings\   settings-interface.lua, settings-modeling.lua, ribbon.lua
//   library\    the library tables
//   macros\     one text file per macro
//   work\       project.cadaster (the working project), project-old.cadaster, project-broken.cadaster
//   projects\   saved projects      parts\  saved parts      examples\  the examples
//   logs\       cadaster-log.txt and cadaster-log-old.txt
//   exports\    STEP and STL files the program writes without being given a path
//   docs\       READ-ME.txt and other texts (the program does not write here)
use std::path::{Path, PathBuf};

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
    base.join("projects")
}

pub fn parts(base: &Path) -> PathBuf {
    base.join("parts")
}

pub fn examples(base: &Path) -> PathBuf {
    base.join("examples")
}

pub fn logs(base: &Path) -> PathBuf {
    base.join("logs")
}

pub fn exports(base: &Path) -> PathBuf {
    base.join("exports")
}

/// a folder by the name the lists of the program use ("projects", "parts", "examples")
pub fn named(base: &Path, folder: &str) -> PathBuf {
    match folder {
        "projects" => projects(base),
        "parts" => parts(base),
        "examples" => examples(base),
        other => base.join(other),
    }
}

/// a settings file (settings-interface.lua ...)
pub fn settings_file(base: &Path, name: &str) -> PathBuf {
    settings(base).join(name)
}

pub fn ribbon_file(base: &Path) -> PathBuf {
    settings(base).join("ribbon.lua")
}

/// the presets of the flange panel (rows of LuaML the person can edit)
pub fn flange_presets_file(base: &Path) -> PathBuf {
    settings(base).join("flange-presets.lua")
}

pub fn library_file(base: &Path, name: &str) -> PathBuf {
    library(base).join(name)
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

pub fn log_file(base: &Path) -> PathBuf {
    logs(base).join("cadaster-log.txt")
}

pub fn log_old(base: &Path) -> PathBuf {
    logs(base).join("cadaster-log-old.txt")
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

/// the files of the old layout and where they go now
fn moves(base: &Path) -> Vec<(&'static str, PathBuf)> {
    vec![
        ("settings-interface.lua", settings_file(base, "settings-interface.lua")),
        ("settings-modeling.lua", settings_file(base, "settings-modeling.lua")),
        ("ribbon.lua", ribbon_file(base)),
        ("project.cadaster", project_file(base)),
        ("project-old.cadaster", work(base).join("project-old.cadaster")),
        ("project-broken.cadaster", project_broken(base)),
        ("cadaster-log.txt", log_file(base)),
        ("cadaster-log-old.txt", log_old(base)),
    ]
}

/// at the start: the missing folders are made; a file of the old layout that lies beside the
/// program is moved to its new place when that place is empty (renamed; when that fails it is
/// copied and the old one stays). Nothing is overwritten. Returns the names that were moved.
pub fn start(base: &Path) -> Vec<String> {
    for d in [settings(base), library(base), macros(base), work(base), projects(base), parts(base), logs(base)] {
        let _ = std::fs::create_dir_all(d);
    }
    let mut done = vec![];
    for (old, new) in moves(base) {
        let from = beside(base, old);
        if !from.is_file() || new.exists() {
            continue;
        }
        match std::fs::rename(&from, &new) {
            Ok(()) => done.push(old.to_string()),
            Err(_) => {
                if std::fs::copy(&from, &new).is_ok() {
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
