//! WHAT WAS OPEN BEFORE, AND THE START OF THE PROGRAM.
//!
//!   put_away()      the empty start (setting files.start_with): the working project of the last session is not read. Work in it
//!                   that is in no file goes to work/unsaved/<seconds>.cadaster (with its note of saving.rs beside it) and stays
//!                   there until the person opens it or takes its line out; a project that is in a file becomes project-old.cadaster
//!   restore()       such work was opened: it is the working project again, with its name, its file and its star
//!   used()          a file was opened or saved here: a line in work/recent.txt and a small picture in work/recent/, so that the
//!                   list of File > Open (cards.rs) costs nothing and opens no file to draw it
//!   look()          the picture of unsaved work, made with the copy of the bodies (home_copy.rs), for its line after the next start
//!
//! A run that keeps nothing (App::home is None: --run, --open, the stage of a show) reads and writes none of this.
use crate::app::App;
use crate::fullfile::Picture;
use crate::project::Kind;
use std::path::{Path, PathBuf};

/// the kind of what a file holds
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Holds {
    Project,
    Assembly,
    Part,
    Sketch,
    Code,
    Step,
}

const KINDS: [(Holds, &str, &str); 6] = [
    (Holds::Project, "project", "tree.root"),
    (Holds::Assembly, "assembly", "tree.assembly"),
    (Holds::Part, "part", "tree.part"),
    (Holds::Sketch, "sketch", "tree.sketch_free"),
    (Holds::Code, "code", "sys.script"),
    (Holds::Step, "STEP file", "file.import"),
];

impl Holds {
    pub(crate) fn word(self) -> &'static str {
        KINDS.iter().find(|k| k.0 == self).map_or("", |k| k.1)
    }

    pub(crate) fn icon(self) -> &'static str {
        KINDS.iter().find(|k| k.0 == self).map_or("", |k| k.2)
    }

    fn read(word: &str) -> Option<Holds> {
        KINDS.iter().find(|k| k.1 == word).map(|k| k.0)
    }
}

/// a line of work/recent.txt: when, what (None: the line was taken out by hand), which file
#[derive(Clone, Debug)]
pub(crate) struct Line {
    pub time: u64,
    pub holds: Option<Holds>,
    pub path: PathBuf,
}

pub(crate) fn now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

fn list_file(home: &Path) -> PathBuf {
    home.with_file_name("recent.txt")
}

pub(crate) fn picture_file(home: &Path, path: &Path) -> PathBuf {
    home.with_file_name("recent").join(format!("{:016x}.png", crate::ribbon_builtin::fnv(&path.to_string_lossy())))
}

pub(crate) fn unsaved_dir(home: &Path) -> PathBuf {
    home.with_file_name("unsaved")
}

/// the lines, the newest first
pub(crate) fn lines(home: &Path) -> Vec<Line> {
    let text = std::fs::read_to_string(list_file(home)).unwrap_or_default();
    text.lines()
        .filter_map(|l| {
            let mut w = l.splitn(3, '\t');
            let (time, holds, path) = (w.next()?.parse().ok()?, w.next()?, w.next()?);
            Some(Line { time, holds: Holds::read(holds), path: PathBuf::from(path) })
        })
        .collect()
}

// the file is in the list now (first), or is marked as taken out (holds None); what falls off the end goes with its picture
fn put(home: &Path, path: &Path, holds: Option<Holds>, most: usize) {
    let mut all = lines(home);
    all.retain(|l| l.path != path);
    all.insert(0, Line { time: now(), holds, path: path.to_path_buf() });
    let mut shown = 0;
    all.retain(|l| {
        shown += usize::from(l.holds.is_some());
        let stays = l.holds.is_none() || shown <= most;
        if !stays {
            let _ = std::fs::remove_file(picture_file(home, &l.path));
        }
        stays
    });
    let text: String = all.iter().map(|l| format!("{}\t{}\t{}\n", l.time, l.holds.map_or("-", Holds::word), l.path.display())).collect();
    // (a list that cannot be written is no reason to fail what was asked for)
    let _ = crate::keeping::write(list_file(home), text);
}

/// a line is taken out by hand, or its file is gone. The file itself is not touched
pub(crate) fn forget(home: &Path, path: &Path) {
    let _ = std::fs::remove_file(picture_file(home, path));
    put(home, path, None, usize::MAX);
}

/// the line of work that was not saved is taken out by hand: the file gets another ending and stays on the disk
pub(crate) fn throw_away(kept: &Path) -> bool {
    std::fs::rename(kept, kept.with_extension("removed")).is_ok()
}

/// the kind of what the rows from `from` on hold
fn holds_of(app: &App, from: usize) -> Holds {
    let nodes = &app.project.nodes;
    let rows = from.min(nodes.len())..nodes.len();
    if rows.clone().any(|i| matches!(nodes[i].kind, Kind::Assembly)) {
        return Holds::Assembly;
    }
    let tools = app.project.tool_rows();
    let parts = rows.clone().filter(|i| !tools.contains(i) && matches!(nodes[*i].kind, Kind::Part(_) | Kind::Instance(_) | Kind::Sharer(_)) && !app.project.is_sketch(*i)).count();
    match parts {
        0 if rows.clone().any(|i| app.project.is_sketch(i)) => Holds::Sketch,
        0 | 1 => Holds::Part,
        _ => Holds::Project,
    }
}

// the lines of the sketches from row `from` on, dark on white, fitted: all in the coordinates of their own planes
fn sketch_picture(app: &App, from: usize, size: usize) -> Option<Picture> {
    let mut all: Vec<([f64; 2], [f64; 2])> = vec![];
    for i in (from..app.project.nodes.len()).filter(|i| app.project.is_sketch(*i)) {
        let Some(d) = app.project.doc_at(i) else { continue };
        let (_, lines, circles) = d.drawn();
        all.extend(lines);
        for (c, r) in circles {
            const STEPS: usize = 48;
            let at = |k: usize| {
                let a = std::f64::consts::TAU * k as f64 / STEPS as f64;
                [c[0] + r * a.cos(), c[1] + r * a.sin()]
            };
            all.extend((0..STEPS).map(|k| (at(k), at(k + 1))));
        }
    }
    let ends = || all.iter().flat_map(|l| [l.0, l.1]);
    let lo = ends().fold([f64::MAX; 2], |m, p| [m[0].min(p[0]), m[1].min(p[1])]);
    let hi = ends().fold([f64::MIN; 2], |m, p| [m[0].max(p[0]), m[1].max(p[1])]);
    let span = (hi[0] - lo[0]).max(hi[1] - lo[1]);
    if size < 8 || all.is_empty() || span.is_nan() || span <= 0.0 {
        return None;
    }
    let scale = size as f64 * 0.9 / span;
    let middle = [(lo[0] + hi[0]) / 2.0, (lo[1] + hi[1]) / 2.0];
    let place = |p: [f64; 2]| [size as f64 / 2.0 + (p[0] - middle[0]) * scale, size as f64 / 2.0 - (p[1] - middle[1]) * scale];
    let mut rgb = vec![255u8; size * size * 3];
    // (thick enough to stay a line when the picture is shown at a quarter)
    let pen = (size / 80).max(1) as isize;
    for l in &all {
        let (a, b) = (place(l.0), place(l.1));
        let steps = (b[0] - a[0]).abs().max((b[1] - a[1]).abs()).ceil().max(1.0) as usize;
        for k in 0..=steps {
            let t = k as f64 / steps as f64;
            let (x, y) = ((a[0] + (b[0] - a[0]) * t) as isize, (a[1] + (b[1] - a[1]) * t) as isize);
            for (dx, dy) in (-pen..=pen).flat_map(|dx| (-pen..=pen).map(move |dy| (dx, dy))) {
                let (x, y) = (x + dx, y + dy);
                if x >= 0 && y >= 0 && (x as usize) < size && (y as usize) < size {
                    let at = (y as usize * size + x as usize) * 3;
                    rgb[at..at + 3].copy_from_slice(&[40, 44, 52]);
                }
            }
        }
    }
    Some((size, size, rgb))
}

fn picture_size(app: &App) -> usize {
    app.set.n("files.preview_size").clamp(0.0, 1024.0) as usize
}

// the small picture of the rows from `from` on: their bodies, else their sketches
fn picture_of(app: &App, from: usize) -> Option<Picture> {
    let size = picture_size(app);
    let bodies = match from {
        0 => app.preview_picture(size),
        _ => app.preview_rows(size, &|i| i >= from),
    };
    bodies.or_else(|| sketch_picture(app, from, size))
}

// the place of the file in the list, when it is one of the person's: not the program's own working files
fn listed(app: &App, path: &Path) -> Option<(PathBuf, PathBuf)> {
    let home = app.home.clone()?;
    let path = std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf());
    let own = path == home || path.starts_with(unsaved_dir(&home)) || path.file_name().is_some_and(|n| n == crate::opening::BEFORE);
    (!own).then_some((home, path))
}

// the line and the picture of a file
fn enter(app: &App, home: &Path, path: &Path, holds: Holds, picture: Option<Picture>) {
    let to = picture_file(home, path);
    match picture {
        Some(p) => {
            if let Some(d) = to.parent() {
                let _ = std::fs::create_dir_all(d);
            }
            let _ = crate::keeping::write(&to, crate::mcp::png(p.0, p.1, &p.2));
        }
        None => {
            let _ = std::fs::remove_file(&to);
        }
    }
    put(home, path, Some(holds), app.set.n("files.recent_count").max(0.0) as usize);
}

/// a file was opened or saved here; `from`: the first row of the project that is of this file (0: the whole project is the file)
pub(crate) fn used(app: &App, path: &Path, from: usize) {
    let Some((home, path)) = listed(app, path) else { return };
    let name = path.to_string_lossy().to_lowercase();
    let holds = match () {
        _ if crate::code::is_code(&name) => Holds::Code,
        _ if name.ends_with(".step") || name.ends_with(".stp") => Holds::Step,
        _ if name.ends_with(".cadaster-part") => Holds::Part,
        _ => holds_of(app, from),
    };
    // (a full file holds its picture already)
    let own = name.ends_with(".cdg").then(|| crate::fullfile::preview(&path).ok()).flatten();
    enter(app, &home, &path, holds, own.or_else(|| picture_of(app, from)));
}

/// the STEP file of one row was written: the picture is of that row alone
pub(crate) fn used_one(app: &App, path: &Path, row: usize) {
    let Some((home, path)) = listed(app, path) else { return };
    let inside = app.project.parts_in(row);
    let picture = app.preview_rows(picture_size(app), &|i| i == row || inside.contains(&i));
    enter(app, &home, &path, Holds::Step, picture);
}

// ---------------------------------------------------------------- the work that is in no file

fn look_files(home: &Path) -> (PathBuf, PathBuf) {
    (home.with_file_name("project-look.png"), home.with_file_name("project-look.txt"))
}

/// the picture and the kind of work that is in no file, beside the working project
pub(crate) fn look(app: &App) {
    let Some(home) = app.home.as_deref() else { return };
    let (png, txt) = look_files(home);
    let text = std::fs::read_to_string(home).unwrap_or_default();
    if !app.work_unsaved() || text.is_empty() {
        let _ = std::fs::remove_file(png);
        let _ = std::fs::remove_file(txt);
        return;
    }
    match picture_of(app, 0) {
        Some(p) => {
            let _ = crate::keeping::write(&png, crate::mcp::png(p.0, p.1, &p.2));
        }
        None => {
            let _ = std::fs::remove_file(&png);
        }
    }
    let (n, sum) = crate::saving::text_sum(&text);
    let _ = crate::keeping::write(txt, format!("{n} {sum}\n{}\n", holds_of(app, 0).word()));
}

// the kind word of the look, when it is the look of this very text (a crash may have left an older one)
fn look_of(home: &Path, text: &str) -> Option<Holds> {
    let (n, sum) = crate::saving::text_sum(text);
    let look = std::fs::read_to_string(look_files(home).1).ok()?;
    Holds::read(look.strip_prefix(&format!("{n} {sum}\n"))?.trim())
}

/// unsaved work that New or Open threw away was written as the file `to` (keeping.rs): it is in the list
pub(crate) fn thrown_away(app: &App, text: &str, to: &Path) {
    let Some(home) = app.home.as_deref() else { return };
    let to = std::path::absolute(to).unwrap_or_else(|_| to.to_path_buf());
    let holds = look_of(home, text);
    let picture = picture_file(home, &to);
    let _ = match holds {
        Some(_) => std::fs::create_dir_all(home.with_file_name("recent")).and_then(|_| std::fs::copy(look_files(home).0, &picture).map(|_| ())),
        None => std::fs::remove_file(&picture),
    };
    put(home, &to, Some(holds.unwrap_or(Holds::Project)), app.set.n("files.recent_count").max(0.0) as usize);
}

/// a kind, a picture and a name for work that was not saved, as they lie beside it
pub(crate) fn kept_look(kept: &Path) -> (Option<Holds>, String) {
    let holds = std::fs::read_to_string(kept.with_extension("look")).ok().and_then(|t| Holds::read(t.trim()));
    let note = std::fs::read_to_string(kept.with_extension("txt")).unwrap_or_default();
    // (the note of saving.rs: the fourth line is the name)
    (holds, note.lines().nth(3).unwrap_or("").to_string())
}

/// the kept work, the newest first
pub(crate) fn kept_work(home: &Path) -> Vec<(u64, PathBuf)> {
    let mut all: Vec<(u64, PathBuf)> = std::fs::read_dir(unsaved_dir(home))
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == "cadaster"))
        .map(|p| {
            let time = std::fs::metadata(&p).and_then(|m| m.modified()).ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0, |d| d.as_secs());
            (time, p)
        })
        .collect();
    all.sort_by(|a, b| b.cmp(a));
    all
}

/// THE EMPTY START, before anything is read: the working project of the last session is put out of the way, so that the program
/// writes a new one. An error: it could not be done, or the file is not readable; the start reads it then, as ever
pub(crate) fn put_away(app: &mut App, home: &Path) -> Result<(), String> {
    let text = match std::fs::read_to_string(home) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(e.to_string()),
    };
    if let Some(why) = crate::keeping::unreadable(&text) {
        return Err(why);
    }
    let note = home.with_file_name("project-saved.txt");
    let (png, txt) = look_files(home);
    if crate::saving::unsaved_in(home, &text) {
        let dir = unsaved_dir(home);
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let start = now();
        let to = (0..).map(|k| dir.join(format!("{start}-{k}.cadaster"))).find(|p| !p.exists() && !p.with_extension("removed").exists()).ok_or("no name")?;
        std::fs::rename(home, &to).map_err(|e| e.to_string())?;
        let _ = std::fs::rename(&note, to.with_extension("txt"));
        if let Some(holds) = look_of(home, &text) {
            let _ = std::fs::write(to.with_extension("look"), holds.word());
            let _ = std::fs::rename(&png, to.with_extension("png"));
        }
        app.saving.last_kept = Some(to);
        app.note = String::from("the work of the last session was not saved: File > Open lists it first");
    } else {
        // the file it was saved in is in the list, whatever version of the program saved it
        let file = std::fs::read_to_string(&note).ok().and_then(|n| n.lines().nth(4).filter(|f| !f.is_empty()).map(PathBuf::from));
        if let Some(f) = file.filter(|f| f.is_file() && !lines(home).iter().any(|l| l.path == *f)) {
            put(home, &f, Some(Holds::Project), app.set.n("files.recent_count").max(0.0) as usize);
        }
        // (a file without a step of work does not take the place of an older project-old)
        match text.lines().any(|l| !l.trim().is_empty() && !l.starts_with('#') && !l.starts_with("up axis ")) {
            true => std::fs::rename(home, home.with_file_name("project-old.cadaster")),
            false => std::fs::remove_file(home),
        }
        .map_err(|e| e.to_string())?;
        let _ = std::fs::remove_file(&note);
    }
    for f in [png, txt, crate::home_copy::file(home)] {
        let _ = std::fs::remove_file(f);
    }
    Ok(())
}

/// was this file that was just opened (`text` is now the open project) work that was not saved: then it is the working project
/// again, as it was left
pub(crate) fn restore(app: &mut App, path: &Path) -> bool {
    let Some(home) = app.home.clone() else { return false };
    if path.parent() != Some(unsaved_dir(&home).as_path()) {
        return false;
    }
    let Ok(text) = std::fs::read_to_string(path) else { return false };
    (app.project_name, app.saved_as, app.saving.kept) = Default::default();
    crate::saving::adopt_note(app, &path.with_extension("txt"), &text);
    if let Some(f) = app.saving.kept.file.clone() {
        app.is_in_file(&f);
    }
    app.project.meshes_beside(home.parent().unwrap_or(Path::new("")));
    app.keep();
    // (it goes from the list only when it is written as the working project)
    if home.is_file() {
        for e in ["cadaster", "txt", "look", "png"] {
            let _ = std::fs::remove_file(path.with_extension(e));
        }
    }
    true
}

#[cfg(test)]
#[path = "recent_tests.rs"]
mod tests;
