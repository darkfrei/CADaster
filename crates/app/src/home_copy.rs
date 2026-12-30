// THE WORKING PROJECT IS NOT RUN AGAIN AT A START. Beside project.cadaster lies project-bodies.cdg: the same project as a full file
// (fullfile.rs), with its bodies. The commands in project.cadaster stay the truth; the copy only saves the work of running them.
//
//   when it is written   REST after the last change, not while a panel is open or the mouse drags (then REST later); at the end of the
//                        program, when something changed since. project.cadaster itself is written after every command, as ever. The bytes
//                        are made in the window (some ten milliseconds for a heavy part; when it takes longer the rest is longer:
//                        SPARE times what it cost), a thread brings them to the disk
//   when it is taken     its commands must be the first commands of project.cadaster, letter for letter (project_name, dates and notes do
//                        not count), its settings those of now, its checksums right. After a crash the copy is behind by what was done
//                        last: those commands alone are run on it
//   else                 (another project, an undo that was not written any more, damage) it is not used, the commands are run
//
// It also holds the answers of once.rs: without them the first change after a start would make every step of the part again.
use crate::app::App;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

const REST: Duration = Duration::from_secs(3);
/// after a copy that took long the next one waits this many times as long
const SPARE: u32 = 50;

/// what the App keeps of it
#[derive(Default)]
pub(crate) struct State {
    /// something changed since the copy was written
    changed: Option<Instant>,
    /// what making the last one cost
    cost: Duration,
    writer: Option<std::thread::JoinHandle<()>>,
    /// the text the project was read from, until the program writes project.cadaster itself: lines of a file that was made by hand or by
    /// an older version may be spelled in another way than the program keeps them
    pub(crate) source: Option<String>,
}

pub(crate) fn file(home: &Path) -> PathBuf {
    home.with_file_name("project-bodies.cdg")
}

/// the project was changed or built
pub(crate) fn changed(app: &mut App) {
    app.copy.changed = Some(Instant::now());
}

/// the working project from its copy, into the open project (`open_by`): how many commands it has; None: the copy does not serve
pub(crate) fn open(app: &mut App, text: &str, home: &Path) -> Option<usize> {
    use crate::start_log::{mark, Kind::Files};
    let bytes = std::fs::read(file(home)).ok()?;
    let was = app.replayed;
    let mut why = String::new();
    let read = app.open_by(&mut |app| app.take_copy(&bytes, text).inspect_err(|e| why = e.clone()));
    match read {
        Ok(n) => {
            let more = app.replayed - was;
            mark(Files, "the project with its bodies read", &format!("{} bytes, {more} later command{} run", bytes.len(), if more == 1 { "" } else { "s" }));
            app.copy.changed = (more > 0).then(Instant::now);
            Some(n)
        }
        Err(e) => {
            // (the reason is the program's own words about a file: no name, no path)
            mark(Files, "the copy with the bodies is not used", if why.is_empty() { &e } else { &why });
            None
        }
    }
}

/// may the project be written now: nothing is only shown or half done
fn quiet(app: &App) -> bool {
    app.building.is_none() && crate::panels::none_open(app) && !app.project.cuts_wait
}

/// called whenever the window is about to sleep; when to look again
pub(crate) fn wake(app: &mut App, now: Instant) -> Option<Instant> {
    let since = app.copy.changed.filter(|_| app.home.is_some())?;
    let due = since + REST.max(app.copy.cost * SPARE);
    if now < due {
        return Some(due);
    }
    if !quiet(app) || app.copy.writer.as_ref().is_some_and(|w| !w.is_finished()) {
        return Some(now + REST);
    }
    write(app);
    None
}

/// the program ends (or `--mcp` does): what is not written yet is written now
pub(crate) fn finish(app: &mut App) {
    if app.copy.changed.is_some() && app.home.is_some() && app.building.is_none() {
        crate::panels::leave_bodies(app);
        app.project.cancel_preview();
        write(app);
    }
    if let Some(w) = app.copy.writer.take() {
        let _ = w.join();
    }
}

fn write(app: &mut App) {
    let Some(to) = app.home.as_ref().map(|h| file(h)) else { return };
    crate::recent::look(app);
    let since = Instant::now();
    app.copy.changed = None;
    if let Some(w) = app.copy.writer.take() {
        let _ = w.join();
    }
    // a STEP file that is missing may come back: then the commands must run again. And an empty project needs no copy
    if app.project.waits_for_files() || app.project.nodes.is_empty() {
        let _ = std::fs::remove_file(to);
        return;
    }
    let bytes = app.copy_bytes();
    app.copy.cost = since.elapsed();
    app.copy.writer = std::thread::Builder::new().name(String::from("copy")).spawn(move || {
        // (it can be made again at any time: no word when the disk does not take it, and no old one that seems to be of today)
        if crate::keeping::write(&to, bytes).is_err() {
            let _ = std::fs::remove_file(&to);
        }
    }).ok();
}

#[cfg(test)]
#[path = "home_copy_tests.rs"]
mod tests;
