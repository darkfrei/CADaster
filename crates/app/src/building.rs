// A PROJECT IS BUILT BESIDE THE WINDOW. When the commands of a file must be run (a .cdf, a full file whose bodies do not serve, the working
// project without its copy), a thread does it, in a program of its own without a window (an App that nobody sees). The window is there
// at once: it shows a picture of the project as far as it is (the tree and the bodies that are finished) and a line that says what runs.
//
//   the guard    while it is built `App::building` is set. The window can turn, move and zoom the view, be made larger and be closed; Esc
//                stops the building. Everything else is refused in `App::run`, `press`, `double`, `key`, `text`, `open_any`,
//                `open_in_place`, `save_project_to`, whoever asks; language models and files of other starts wait in their queues (main.rs).
//                What the window shows is a picture only: it is thrown away, never saved, and `home` is None, so nothing is written
//   the end      the finished project comes over as a whole and goes the way of every opened file (`open_by`)
//   stopped      a file given at the start: the working project is read. A file opened later: the open project is as before. The working
//                project itself: an empty project, project.cadaster stays as it is until something is done, a copy lies in project-old.cadaster
//   closed       nothing was written: the next start begins again
//
// A command that runs cannot be broken off: the thread that was stopped ends behind the command it is in, and nobody listens to it.
// A project that is ready within WAIT is not shown half: the window does not flicker.
use crate::app::App;
use crate::fullfile::Aside;
use crate::project::Project;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

/// the starting value of time.building_picture (for tests)
#[allow(dead_code)]
const PICTURE: Duration = Duration::from_millis(crate::gui_numbers::default::time::building_picture as u64);

/// the starting value of time.building_look (for tests)
#[allow(dead_code)]
const LOOK: Duration = Duration::from_millis(crate::gui_numbers::default::time::building_look as u64);

/// the starting value of time.building_wait (for tests)
#[allow(dead_code)]
const WAIT: Duration = Duration::from_millis(crate::gui_numbers::default::time::building_wait as u64);

/// how often the window looks how far it is
/// a new picture of the project at most so often, and never more than a part of the time goes into them
#[allow(dead_code)]
const SPARE: u32 = crate::gui_numbers::default::time::building_picture_spare as u32;

/// what is built, and where it goes
pub(crate) enum For {
    /// the working project, read at a start
    Home(PathBuf),
    /// a project file that takes the place of the open project; `why`: its bodies were not taken. `first`: given at the start
    File { path: PathBuf, name: String, why: Option<Aside>, first: bool },
}

/// between the thread that builds and the window
pub(crate) struct Watch {
    stop: AtomicBool,
    shared: Mutex<Shared>,
}

#[derive(Default)]
struct Shared {
    /// the command that runs, and its first word
    number: usize,
    word: String,
    picture: Option<Project>,
    drawn: Option<Instant>,
    cost: Duration,
    done: Option<Result<Done, String>>,
}

struct Done {
    project: Project,
    count: usize,
    answers: crate::once::Answers,
}

/// the building as the window knows it
pub(crate) struct Building {
    watch: Arc<Watch>,
    thread: Option<std::thread::JoinHandle<()>>,
    what: For,
    name: String,
    text: String,
    total: usize,
    since: Instant,
    /// the program before it
    before: Before,
    home: Option<PathBuf>,
    /// the view as the program laid it: while it is that, it follows the project that grows
    laid: Option<crate::view::View>,
    /// what else the status line has to say at the end
    said: String,
}

/// what `open_by` puts back when a file cannot be opened
struct Before {
    project: Project,
    view: crate::view::View,
    mode: crate::app::Mode,
    tool: crate::app::Tool,
    name: Option<String>,
    kept: crate::saving::Kept,
    unfold: crate::addons::sheet::unfold_play::Play,
    cut: (bool, Option<(usize, String)>, Option<f64>),
}

impl Watch {
    fn shared(&self) -> MutexGuard<'_, Shared> {
        self.shared.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// it shall stop (a loop of a script asks, code.rs)
    pub(crate) fn stopped(&self) -> bool {
        self.stop.load(Ordering::Acquire)
    }

    /// the thread is about to run a command: false: it shall stop
    pub(crate) fn before(&self, project: &Project, number: usize, line: &str) -> bool {
        if self.stop.load(Ordering::Acquire) {
            return false;
        }
        let now = Instant::now();
        let mut s = self.shared();
        s.number = number;
        s.word = line.split_whitespace().next().unwrap_or("").chars().take(30).collect();
        // (the first picture waits like the others: what is quick is not shown in halves)
        let since = *s.drawn.get_or_insert(now);
        if now.duration_since(since) >= Duration::from_millis(gn!(time.building_picture, u64)).max(s.cost * gn!(time.building_picture_spare, u32)) && s.picture.is_none() {
            drop(s);
            let picture = project.picture();
            let mut s = self.shared();
            (s.picture, s.drawn, s.cost) = (Some(picture), Some(Instant::now()), now.elapsed());
        }
        true
    }
}

fn same_view(a: &crate::view::View, b: &crate::view::View) -> bool {
    (a.turn, a.zoom, a.middle) == (b.turn, b.zoom, b.middle)
}

/// has the text commands at all (an empty project is read at once)
pub(crate) fn worth(text: &str) -> bool {
    if crate::code::is_text(text) {
        return true;
    }
    crate::keeping::unreadable(text).is_none() && commands(text) > 0
}

fn commands(text: &str) -> usize {
    // (how many commands a script has is known when it is over)
    if crate::code::is_text(text) {
        return 0;
    }
    crate::project::entries(text).iter().filter(|l| !l.starts_with('#')).count()
}

impl App {
    /// is something built beside the window that has the file of the project meanwhile (App::home is None then)
    pub(crate) fn building_keeps(&self) -> bool {
        self.building.as_ref().is_some_and(|b| b.home.is_some())
    }
}

/// something else than looking was asked for while a project is built: it is refused (the line of the building says so, the note too)
pub(crate) fn busy(app: &mut App) -> bool {
    if let Some(b) = &app.building {
        app.note = format!("! not now: {} is being built; wait, or press Esc to stop it", b.name);
    }
    app.building.is_some()
}

/// a mouse button in the window while a project is built: true: it does nothing. Only turning and moving the view go on
pub(crate) fn blocks(app: &mut App, sx: f64, sy: f64, button: &str) -> bool {
    let view = button != "left" && sx > app.tree_w() && sy > app.bar_h();
    app.building.is_some() && (!view && busy(app))
}

/// a key: true: it was taken here
pub(crate) fn key(app: &mut App, c: char) -> bool {
    match c {
        _ if app.building.is_none() => false,
        '\x1b' => {
            stop(app);
            true
        }
        // (the middle button let go on one spot comes as Enter)
        '\n' => true,
        _ => busy(app),
    }
}

impl App {
    /// runs the commands of `text` beside the window. When it is over `what` says where the project goes
    pub(crate) fn build_beside(&mut self, text: String, what: For) {
        let home = self.home.take();
        let before = Before {
            project: std::mem::replace(&mut self.project, Project::new()),
            view: self.view.clone(),
            mode: self.mode,
            tool: self.tool,
            name: self.project_name.clone(),
            kept: self.saving.kept.clone(),
            unfold: std::mem::take(&mut self.unfold),
            cut: (self.section, self.section_by.clone(), self.section_side),
        };
        self.project.take_program(&before.project);
        self.empty_project();
        (self.menu, self.popup) = (None, None);
        (self.unfold.live, self.unfold.card) = (before.unfold.live, before.unfold.card);
        self.project.up = before.project.up;
        let name = match &what {
            For::Home(_) => String::from("the working project"),
            For::File { name, .. } => name.clone(),
        };
        let watch = Arc::new(Watch { stop: AtomicBool::new(false), shared: Default::default() });
        // all that the other program needs
        let mut fresh = Project::new();
        fresh.take_program(&before.project);
        let (set, lib, files, job, of, log) = (self.set.same(), self.lib.clone(), self.swin.files, text.clone(), watch.clone(), crate::start_log::now());
        let code = self.code.clone();
        let work = move || {
            if let Some(l) = log {
                crate::start_log::install(l);
            }
            let mut app = App::new(set);
            (app.project, app.lib, app.swin.files, app.watch) = (fresh, lib, files, Some(of.clone()));
            app.code = code;
            let read = app.read_project(&job);
            let done = read.map(|count| Done { project: std::mem::replace(&mut app.project, Project::new()), count, answers: crate::once::take() });
            of.shared().done = Some(done);
        };
        // (the kernel goes deep in some places: as much room as the first thread of a program has, and more)
        let thread = std::thread::Builder::new().name(String::from("project")).stack_size(64 << 20).spawn(work);
        let total = commands(&text);
        match thread {
            Ok(t) => {
                self.building = Some(Box::new(Building { watch, thread: Some(t), what, name, text, total, since: Instant::now(), before, home, laid: None, said: String::new() }));
                let end = Instant::now() + Duration::from_millis(gn!(time.building_wait, u64));
                while Instant::now() < end && !self.built() {
                    std::thread::sleep(Duration::from_millis(3));
                }
                tick(self);
            }
            // no thread to be had: as it was always done
            Err(_) => {
                put_back(self, before);
                self.home = home;
                let read = self.open_text(&text);
                goes(self, what, &text, read);
            }
        }
    }

    // is the thread over
    fn built(&self) -> bool {
        self.building.as_ref().is_some_and(|b| b.watch.shared().done.is_some() || b.thread.as_ref().is_none_or(|t| t.is_finished()))
    }

    /// what is still to be said when the project is there
    pub(crate) fn building_says(&mut self, more: &str) {
        if let Some(b) = self.building.as_mut().filter(|_| !more.is_empty()) {
            b.said = if b.said.is_empty() { more.to_string() } else { format!("{} | {more}", b.said) };
        }
    }
}

fn put_back(app: &mut App, b: Before) {
    // (the window may have been made or made larger meanwhile)
    let (live, card, shift) = (app.unfold.live, app.unfold.card, app.view.shift);
    app.project = b.project;
    app.forget();
    app.tool(b.tool);
    (app.view, app.mode, app.tool, app.project_name, app.unfold) = (b.view, b.mode, b.tool, b.name, b.unfold);
    (app.section, app.section_by, app.section_side) = b.cut;
    app.saving.kept = b.kept;
    (app.unfold.live, app.unfold.card, app.view.shift) = (live, card, shift);
}

/// where the project goes that was read (`read`: as `open_text` gives it)
fn goes(app: &mut App, what: For, text: &str, read: Result<usize, String>) {
    match what {
        For::Home(home) => {
            app.home_read(home, text, read);
        }
        For::File { path, name, why, .. } => {
            app.opened_in_place(&path, &name, read.map(|n| (n, why)));
        }
    }
}

/// called whenever the window is about to sleep: takes what the thread has. Whether to draw again, and when to look again
pub(crate) fn tick(app: &mut App) -> (bool, Option<Instant>) {
    if app.building.is_none() {
        return (false, None);
    }
    if app.built() {
        finish(app);
        return (true, app.building.as_ref().map(|_| Instant::now() + Duration::from_millis(gn!(time.building_look, u64))));
    }
    let Some(mut b) = app.building.take() else { return (false, None) };
    let was = std::mem::take(&mut app.note);
    let (picture, number, word) = {
        let mut s = b.watch.shared();
        (s.picture.take(), s.number, s.word.clone())
    };
    let grown = picture.is_some();
    if let Some(p) = picture {
        let up = app.project.up;
        app.project = p;
        app.forget();
        app.corner_follows(up);
        if app.project.placed.iter().any(Option::is_some) {
            app.look_at_bodies();
            if b.laid.as_ref().is_none_or(|v| same_view(v, &app.view)) {
                app.fit();
                b.laid = Some(app.view.clone());
            }
        }
    }
    (app.menu, app.popup) = (None, None);
    app.note = format!("building {}: command {number}{}, {word}, {:.0} s  (Esc stops it; the view can be turned, all else waits)", b.name, of(b.total), b.since.elapsed().as_secs_f64());
    app.building = Some(b);
    // (drawing takes the time of the thread on a small machine: only when there is something new)
    (grown || app.note != was, Some(Instant::now() + Duration::from_millis(gn!(time.building_look, u64))))
}

// the thread is over: its project takes the place of the one before
fn finish(app: &mut App) {
    let Some(mut b) = app.building.take() else { return };
    let done = b.watch.shared().done.take();
    if let Some(t) = b.thread.take() {
        let _ = t.join();
    }
    let done = done.unwrap_or_else(|| Err(String::from("the program could not build it (a fault of the program)")));
    // (a view the person turned meanwhile stays)
    let view = b.laid.as_ref().filter(|v| !same_view(v, &app.view)).map(|_| app.view.clone());
    put_back(app, b.before);
    app.home = b.home;
    let read = match done {
        Err(e) => Err(e),
        Ok(d) => {
            crate::once::give(d.answers);
            let mut project = Some(d.project);
            app.open_by(&mut |app| {
                let up = app.project.up;
                if let Some(p) = project.take() {
                    app.project = p;
                }
                app.corner_follows(up);
                app.after_reading(&b.text);
                Ok(d.count)
            })
        }
    };
    let good = read.is_ok();
    goes(app, b.what, &b.text, read);
    if let Some(v) = view.filter(|_| good) {
        app.view = v;
    }
    if !b.said.is_empty() {
        app.note = format!("{} | {}", app.note, b.said);
    }
    crate::home_copy::changed(app);
    app.record("built beside the window");
}

fn of(total: usize) -> String {
    if total == 0 { String::new() } else { format!(" of {total}") }
}

/// Esc: the building is given up
pub(crate) fn stop(app: &mut App) {
    let Some(b) = app.building.take() else { return };
    let number = {
        b.watch.stop.store(true, Ordering::Release);
        b.watch.shared().number
    };
    put_back(app, b.before);
    app.home = b.home;
    crate::code::held(&app.code).again = None;
    let how = format!("stopped at command {number}{}", of(b.total));
    match b.what {
        For::Home(home) => {
            app.home = Some(home);
            app.note = match app.keep_old() {
                Ok(()) => format!("{how}: the project is empty now. The one that was not built is kept as project-old.cadaster; until you do something here, the next start builds it again"),
                Err(e) => {
                    app.home = None;
                    format!("! {how}: {e}. What you do now is NOT kept, use Save as")
                }
            };
        }
        For::File { name, first: true, .. } => {
            // (as when the given file cannot be opened: the working project)
            if let Some(home) = app.home.take() {
                app.open_home(home);
            }
            let said = format!("{name}: {how}");
            match app.building.is_some() {
                true => app.building_says(&said),
                false => app.note = format!("{said} | {}", app.note),
            }
        }
        For::File { name, .. } => app.note = format!("{name}: {how}; the open project is as it was"),
    }
    app.record("building stopped");
}

#[cfg(test)]
#[path = "building_tests.rs"]
mod tests;
