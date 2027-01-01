//! THE SHOW: a .cdc that uses the space `ui` PLAYS the window. A drawn cursor glides to a tab, a button, a field, a point of the
//! sketch; the button is drawn pressed; values are typed letter by letter; the part grows. No click of the system is sent: the
//! program does at the cursor what a click there does.
//!
//!   the script    a coroutine of Lua (code_show.rs): it runs until it wants a command or a call of `ui`, and waits
//!   the clock     `tick` (window) and `play_through` (no screen, `theatre <file>`) move it on in small steps; the window
//!                 paints in between, nothing sleeps
//!   the calls     show_calls.rs: what `ui:...` means, where a place is, what is done there
//!   the picture   show_paint.rs: the cursor, the words, the line of the script
//!   the log       show_log.rs: a line for every step
//!   the stage     a second App in the place of the person's one; that one is kept whole and comes back. What it saves or
//!                 exports goes into the folder `outputs` beside the script (`placed`) and stays there; what it needs to live
//!                 is in a folder of its own in the system's temporary folder and goes with the show
use crate::app::App;
use crate::code::played::{uses_ui, Played, Wants};
use crate::code::{self, held, Job};
use std::cell::RefCell;
use std::collections::VecDeque;
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

#[path = "show_calls.rs"]
mod calls;
#[cfg(test)]
pub(crate) fn already(app: &mut App, place: &crate::finder::Place) -> bool {
    calls::already::already(app, place, None)
}
#[path = "show_paint.rs"]
mod paint;
#[path = "show_log.rs"]
mod log;
pub(crate) use log::ShowLog;
pub(crate) use calls::Act;

/// the steps of the clock without a screen, and the longest step in the window (a heavy command does not make the cursor jump)
const STEP: f64 = 1.0 / 30.0;
/// a show without a screen ends after so many seconds of show time
const LONGEST: f64 = 3600.0;

// ---------------------------------------------------------------- where a show may write

// the folder of the stage in the system's temporary folder, and the folder `outputs` beside the script
thread_local!(pub(crate) static JAIL: RefCell<Option<PathBuf>> = const { RefCell::new(None) });
thread_local!(static OUTPUTS: RefCell<Option<PathBuf>> = const { RefCell::new(None) });
// lessons of 0.0.118 that need a file beside them have it in <name of the script>-show/examples: it is read there
thread_local!(static EXAMPLES: RefCell<Option<PathBuf>> = const { RefCell::new(None) });

/// for places.rs: the folder of examples of the stage whose folder is `base`, when the lesson brings one
pub(crate) fn stage_examples(base: &Path) -> Option<PathBuf> {
    EXAMPLES.with(|e| e.borrow().clone()).filter(|_| jail().as_deref() == Some(base))
}

/// the own folder of the stage of the show that is being played on this thread: its working project, settings and log.
/// It is what `App::folder` answers there, and it goes when the show ends
pub(crate) fn jail() -> Option<PathBuf> {
    JAIL.with(|j| j.borrow().clone())
}

/// a show is being played on this thread: its stage has its folder AND its folder `outputs`. (The folder alone is also
/// given to a program by tests that want a folder of their own: that is no stage, and there a save asks before it replaces)
pub(crate) fn on_stage() -> bool {
    jail().is_some() && OUTPUTS.with(|o| o.borrow().is_some())
}

/// for places.rs: the folder that stands for projects, parts and exports of the stage whose folder is `base`
pub(crate) fn stage_outputs(base: &Path) -> Option<PathBuf> {
    OUTPUTS.with(|o| o.borrow().clone()).filter(|_| jail().as_deref() == Some(base))
}

/// where a file that is to be written goes. With no show: where it is named. In a show: a name is in the folder `outputs`
/// beside the script; whatever lies outside that folder and the stage's own is refused. EVERY write of a file of the person
/// asks here (keeping.rs and the exports)
pub(crate) fn placed(path: impl AsRef<Path>) -> std::io::Result<PathBuf> {
    let path = path.as_ref();
    let Some(home) = jail() else { return Ok(path.to_path_buf()) };
    let out = OUTPUTS.with(|o| o.borrow().clone()).unwrap_or_else(|| home.clone());
    let no = || std::io::Error::new(std::io::ErrorKind::PermissionDenied, format!("a show writes only into the folder {}", out.display()));
    let to = if path.is_absolute() { path.to_path_buf() } else { out.join(path) };
    let Some((root, below)) = [&out, &home].into_iter().find_map(|r| Some((r, to.strip_prefix(r).ok()?))) else { return Err(no()) };
    if below.components().any(|c| !matches!(c, Component::Normal(_) | Component::CurDir)) {
        return Err(no());
    }
    // (a link in the folder would lead out of it)
    let mut at = root.clone();
    for part in std::iter::once(None).chain(below.components().map(Some)) {
        if let Some(p) = part {
            at.push(p);
        }
        if std::fs::symlink_metadata(&at).is_ok_and(|m| m.file_type().is_symlink()) {
            return Err(no());
        }
    }
    if let Some(d) = to.parent() {
        std::fs::create_dir_all(d)?;
    }
    Ok(to)
}

/// after a save or an export: on the stage the note is short, the name of the file alone and what warns (the folder there
/// is always outputs beside the script, and a long path covers the picture)
pub(crate) fn said_saved(app: &mut App, file: &Path, warning: &str) {
    if on_stage() && !app.note.starts_with('!') {
        app.note = format!("saved: {}{warning}", file.file_name().unwrap_or_default().to_string_lossy());
    }
}

// a new folder of its own for a stage, in the system's temporary folder
fn stage_folder() -> Result<PathBuf, String> {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    loop {
        let dir = std::env::temp_dir().join(format!("cadaster-stage-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
        // (only a folder that this call made is taken, and later removed)
        match std::fs::create_dir(&dir) {
            Ok(()) => return Ok(dir),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(e) => return Err(format!("{}: {e}", dir.display())),
        }
    }
}

/// std::fs::write through `placed`
pub(crate) fn write(path: impl AsRef<Path>, bytes: impl AsRef<[u8]>) -> std::io::Result<()> {
    std::fs::write(placed(path)?, bytes)
}

// ---------------------------------------------------------------- the show

/// what the program knows about its window and about a show that is asked for
#[derive(Default)]
pub(crate) struct Theatre {
    /// there is a window
    pub window: bool,
    /// this is the stage of a lesson that was made before Fit changed: it plays with the ways of then (old_lesson.rs)
    pub old_ways: bool,
    /// `size w h`: main.rs does it
    pub size_asked: Option<(u32, u32)>,
    /// a show that is to begin: at the next tick
    pub asked: Option<PathBuf>,
    /// the pixels of the screen the window stands on, when the system says them
    pub screen: Option<(u32, u32)>,
    /// pixels of the screen for one of its units (100 % is 1), when the system says it
    pub scale: Option<f64>,
    /// the last show that was played, or could not begin (`lesson status`)
    pub last: Option<Box<ShowLog>>,
    /// the window "What is new" while it is open (whats_new.rs)
    pub news: Option<crate::whats_new::News>,
}

/// how much of the script is seen while it plays
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Seen {
    /// the line that runs, with one before and one after
    Line,
    /// the panel Code
    Panel,
    Nothing,
}

/// where the words of `ui:say` stand
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Spot {
    Cursor,
    Top,
    Bottom,
}

pub(crate) struct Words {
    pub text: String,
    pub at: Spot,
    /// seconds it still stands
    pub left: f64,
}

/// a press or a turn of the wheel, as it is shown at the cursor
pub(crate) struct Flash {
    pub words: String,
    /// 'l', 'm', 'r'; '^', 'v' the wheel; 'k' a key
    pub kind: char,
    pub age: f64,
    /// where it was pressed: the ring stays there when the cursor goes on
    pub at: [f64; 2],
}

/// the drawn part of a show: what show_paint.rs needs
pub(crate) struct Scene {
    pub cursor: [f64; 2],
    pub flash: Option<Flash>,
    /// the button that is drawn pressed (x, y, w, h), and for how long
    pub pressed: Option<([f64; 4], f64)>,
    pub words: Option<Words>,
    pub seen: Seen,
    pub line: usize,
    pub name: String,
    pub text: String,
    pub paused: bool,
}

pub(crate) struct Show {
    /// the program of the person, whole: it comes back when the show is over
    kept: Box<App>,
    script: Played,
    /// the stage's own folder
    folder: PathBuf,
    pub scene: Scene,
    pub pace: f64,
    /// the button of the mouse that is down
    held: Option<&'static str>,
    /// seconds of the show so far
    clock: f64,
    /// what is left of the call that is worked on, and the time spent in the first of it
    acts: VecDeque<Act>,
    spent: f64,
    /// a call of `ui` waits for its answer
    calling: bool,
    /// the script is over: the last seconds
    over: bool,
    /// the window plays it (`tick`): after a good end the last picture stays
    live: bool,
    /// the last picture stands, until Esc
    stands: bool,
    /// the last thing the script did was to say something: those are its words of the end
    closing: bool,
    /// the steps of the lesson so far: its commands and calls
    step: usize,
    /// it ended at a step that did not do what it says
    stopped: bool,
    /// ui:expect_refusal(): the next step must be refused; the step that runs now is that one
    wanted: bool,
    testing: bool,
    /// the window this lesson needs and does not have yet, and the seconds it is waited for
    need: Option<((usize, usize), f64)>,
    /// the size the window of the person had, when the lesson changed it
    resized: Option<(usize, usize)>,
    last: Option<Instant>,
    log: ShowLog,
    numbers: (Vec<f64>, Vec<(&'static str, f64)>),
}

/// what decides what a press, a drag and a held key of the mouse do. A lesson is written for the built-in hand (`mouse.frame = ctrl`:
/// a plain drag of a lesson would draw no frame and nothing would say so), so on a stage these are the built-in ones. How the view is
/// turned (view.mouse) stays the person's: ui:turn takes the right button by itself. What a selection takes (select_way.rs) is one of them
const HAND: [&str; 6] = ["mouse.frame", "mouse.frame_rule", "mouse.click_pixels", "mouse.edge_pixels", "mouse.no_snap_while_held", crate::select_way::SETTING];

// the built-in hand for a stage; what was another one, in words
fn built_in_hand(set: &mut crate::settings::Settings) -> Vec<String> {
    let mut other = vec![];
    for (key, start, _) in crate::settings::Settings::all().filter(|s| HAND.contains(&s.0)) {
        let now = set.s(key).to_string();
        if now != start {
            other.push(format!("{key} = {start}, not {now}"));
            set.put_quiet(key, start);
        }
    }
    other
}

/// the program of the person, also while a show plays
pub(crate) fn person(app: &App) -> &App {
    app.show.as_ref().map_or(app, |s| &s.kept)
}

/// is this file a show
pub(crate) fn is_show(path: &Path) -> bool {
    code::is_code(&path.to_string_lossy()) && std::fs::read_to_string(path).is_ok_and(|t| uses_ui(&t))
}

impl App {
    /// a file that is a show is not opened as a project: it is asked for and begins at the next tick. false: it is none
    pub(crate) fn show_ask(&mut self, path: &Path) -> bool {
        if !is_show(path) {
            return false;
        }
        if !self.theatre.window {
            self.note = format!("! {0} is a show: theatre {0} plays it without a screen", path.display());
        } else if self.show.is_some() {
            self.note = String::from("! a show is playing: Esc stops it");
        } else {
            self.theatre.asked = Some(path.to_path_buf());
            self.note = format!("the show {} begins; Space pauses, Esc stops", path.file_name().unwrap_or_default().to_string_lossy());
        }
        true
    }

    /// `theatre <file.cdc> [every <seconds> into <folder>]`: with a window the show begins, without one it is played through
    pub(crate) fn theatre_word(&mut self, cmd: &str) -> bool {
        let t = crate::pairs::tokens(cmd);
        let bare = |s: &str| s.trim_matches('"').to_string();
        let usage = "! theatre: theatre lesson.cdc   (without a screen also: every 2 into pictures)";
        let every = match t.len() {
            2 => None,
            6 if t[2] == "every" && t[4] == "into" => match t[3].parse::<f64>() {
                Ok(s) if s > 0.0 => Some((s, PathBuf::from(bare(&t[5])))),
                _ => {
                    self.note = String::from(usage);
                    return false;
                }
            },
            _ => {
                self.note = String::from(usage);
                return false;
            }
        };
        let path = PathBuf::from(bare(&t[1]));
        if self.show.is_some() {
            self.note = String::from("! theatre: a show does not start a show");
            return false;
        }
        if !is_show(&path) {
            self.note = format!("! theatre: {} is no show: a .cdc that uses ui:...", path.display());
            return false;
        }
        if self.theatre.window {
            return self.show_ask(&path);
        }
        match play_through(self, &path, every) {
            Ok(said) => {
                self.note = said;
                true
            }
            Err(e) => {
                self.note = format!("! {e}");
                false
            }
        }
    }
}

impl App {
    /// a show that is the file the program was started with (--open): begins with the window, or is played through at once
    pub(crate) fn show_given(&mut self, path: &Path) -> Result<(), String> {
        if self.show_ask(path) && self.theatre.window {
            return Ok(());
        }
        let said = play_through(self, path, None)?;
        println!("{said}");
        self.note = said;
        Ok(())
    }
}

/// the window a lesson was made for: `ui:window{ 1920, 1080 }` in it; a lesson that clicks `screen` pixels and says none was
/// made for 1920 x 1080. None: it names no pixel and plays in every window
pub(crate) fn made_for(text: &str) -> Result<Option<(usize, usize)>, String> {
    let code: String = text.lines().map(|l| l.split("--").next().unwrap_or("")).collect::<Vec<_>>().join("\n");
    if let Some((_, rest)) = code.split_once("ui:window") {
        let inner = rest.trim_start().strip_prefix(['{', '(']).and_then(|r| r.split(['}', ')']).next()).unwrap_or("");
        let v: Vec<usize> = inner.split(',').filter_map(|n| n.trim().parse().ok()).collect();
        return match v[..] {
            [w, h] if (640..=16000).contains(&w) && (480..=16000).contains(&h) => Ok(Some((w, h))),
            _ => Err(String::from("ui:window{ 1920, 1080 }: the width and the height of the window the lesson was made for, two whole numbers")),
        };
    }
    let pixels = code.match_indices("screen").any(|(at, _)| {
        let before = code[..at].chars().next_back();
        !before.is_some_and(|c| c.is_alphanumeric() || c == '_') && code[at + 6..].trim_start().starts_with('=')
    });
    Ok(pixels.then_some((1920, 1080)))
}

/// the show begins: the stage takes the place of the person's program
pub(crate) fn start(app: &mut App, path: &Path) -> Result<(), String> {
    if app.show.is_some() {
        return Err(String::from("a show is playing"));
    }
    if crate::building::busy(app) {
        return Err(app.note.trim_start_matches("! ").to_string());
    }
    // (a lesson must not be covered)
    app.theatre.news = None;
    let path = std::path::absolute(path).map_err(|e| e.to_string())?;
    let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let text = std::fs::read_to_string(&path).map_err(|e| format!("{name}: {e}"))?;
    let text = text.trim_start_matches('\u{feff}').to_string();
    // a lesson that clicks pixels plays in the window it was made for, or not at all
    let need = made_for(&text).map_err(|e| format!("{name}: {e}"))?.filter(|n| *n != app.size);
    if let (Some((w, h)), true, Some((sw, sh))) = (need, app.theatre.window, app.theatre.screen) {
        if w > sw as usize || h > sh as usize {
            return Err(format!("{name} was made for a window of {w} x {h} and clicks its pixels; this screen is {sw} x {sh} and cannot give that window, so it is not played"));
        }
    }
    let made_by = crate::old_lesson::written_by(&text).map_err(|e| format!("{name}: {e}"))?;
    let outputs = path.with_file_name("outputs");
    if std::fs::symlink_metadata(&outputs).is_ok_and(|m| !m.is_dir()) {
        return Err(format!("{}: the folder for what shows save is a link or a file; it must be a folder or nothing", outputs.display()));
    }
    let job = Job { path: path.clone(), text: text.clone(), given: app.params.clone(), aloud: !app.theatre.window };
    let script = Played::new(&job, outputs.clone(), app.set.n("code.memory_mb"))?;
    let folder = stage_folder()?;
    let numbers = (crate::gui_numbers::kept(), crate::numbers_file::kept());
    JAIL.with(|j| *j.borrow_mut() = Some(folder.clone()));
    OUTPUTS.with(|o| *o.borrow_mut() = Some(outputs));
    let old = path.with_file_name(format!("{}-show", path.file_stem().unwrap_or_default().to_string_lossy())).join("examples");
    EXAMPLES.with(|e| *e.borrow_mut() = Some(old).filter(|d| d.is_dir()));
    let mut stage = App::new(app.set.same());
    stage.lib = app.lib.clone();
    (stage.theatre.window, stage.theatre.screen, stage.theatre.scale) = (app.theatre.window, app.theatre.screen, app.theatre.scale);
    stage.painter = app.painter.clone();
    (stage.unfold.live, stage.unfold.card) = (app.unfold.live, app.unfold.card);
    // (before anything on the stage is fitted; the person's program keeps its own ways)
    stage.theatre.old_ways = made_by.old();
    crate::ribbon_sets::load_files(&mut stage);
    stage.up_from_settings();
    // the switches of the view that are only looks are as the person has them now (the grid, key G). Snap is no look: it
    // decides where a click lands, so a lesson begins with it on
    (stage.grid, stage.snapping) = (app.grid, true);
    // (a sketch that is made on a stage does not turn the view to itself: a lesson that wants that says so)
    stage.set.put_quiet("sketch.look_at_new", "off");
    made_by.set_stage(&mut stage.set);
    let other = built_in_hand(&mut stage.set);
    let size = need.unwrap_or(app.size);
    let resized = need.map(|_| app.size);
    let need = need.filter(|_| app.theatre.window).map(|n| (n, 0.0));
    if let Some(((w, h), _)) = need {
        stage.theatre.size_asked = Some((w as u32, h as u32));
    }
    stage.sized(if need.is_some() { app.size.0 } else { size.0 }, if need.is_some() { app.size.1 } else { size.1 });
    crate::glide::on_show_clock(&mut stage);
    stage.note = match resized {
        Some(_) => format!("{name}: the window is {} x {} for this lesson; Space pauses, Esc stops", size.0, size.1),
        None => format!("{name}: Space pauses, Esc stops"),
    };
    {
        let mut c = held(&stage.code);
        (c.path, c.text) = (path, text.clone());
    }
    let cursor = [size.0 as f64 * 0.55, size.1 as f64 * 0.6];
    let log = ShowLog::begin(app, &stage, &name, &other, &made_by.words());
    let kept = std::mem::replace(app, stage);
    let scene = Scene { cursor, flash: None, pressed: None, words: None, seen: Seen::Line, line: 0, name, text, paused: false };
    app.show = Some(Box::new(Show { kept: Box::new(kept), script, folder, scene, pace: 1.0, held: None, clock: 0.0, acts: VecDeque::new(), spent: 0.0, calling: false, over: false, live: false, stands: false, closing: false, step: 0, stopped: false, wanted: false, testing: false, need, resized, last: None, log, numbers }));
    app.moved(cursor[0], cursor[1]);
    Ok(())
}

/// the show is over or stopped: the person's program comes back as it was, and `said` stands in its status line
pub(crate) fn stop(app: &mut App, said: &str) {
    let Some(mut show) = app.show.take() else { return };
    let (n, line) = (show.step, show.scene.line);
    show.log.ends(app, format!("was stopped at step {n}, line {line}"), false);
    let Show { mut kept, folder, numbers, resized, log, .. } = *show;
    std::mem::swap(app, &mut kept);
    let screen = (kept.theatre.screen, kept.theatre.scale);
    if let Some((w, h)) = resized.filter(|_| app.theatre.window) {
        app.theatre.size_asked = Some((w as u32, h as u32));
    }
    // (the stage goes while its writes are still held in its folder)
    drop(kept);
    JAIL.with(|j| *j.borrow_mut() = None);
    OUTPUTS.with(|o| *o.borrow_mut() = None);
    EXAMPLES.with(|e| *e.borrow_mut() = None);
    crate::gui_numbers::put_back(&numbers.0);
    crate::numbers_file::put_back(&numbers.1);
    let _ = std::fs::remove_dir_all(&folder);
    // (the window may stand on another screen by now; after the swap `kept` was the stage)
    (app.theatre.screen, app.theatre.scale) = screen;
    app.theatre.last = Some(Box::new(log));
    app.note = said.to_string();
}

/// the script is over and its last picture stands in the window
pub(crate) fn stands(app: &App) -> bool {
    app.show.as_ref().is_some_and(|s| s.stands)
}

/// what the title of the window says while the last picture stands
pub(crate) fn title_words(app: &App) -> Option<&'static str> {
    app.show.as_ref().filter(|s| s.stands).map(|s| if s.stopped { "the lesson stopped: Esc goes back to your project" } else { "the lesson has ended: Esc goes back to your project" })
}

/// Esc: the stage goes and the person's program is back
pub(crate) fn close(app: &mut App) {
    let said = match &app.show {
        Some(s) if s.over => over_words(&s.scene.name, s.clock),
        _ => String::from("the show was stopped; your project is as it was"),
    };
    stop(app, &said);
}

/// another key after the script's last line: the pause before the last picture stays is over
pub(crate) fn skip_pause(app: &mut App) -> bool {
    let Some(s) = app.show.as_mut().filter(|s| s.over && !s.stands) else { return false };
    s.acts.clear();
    true
}

/// a button of the mouse while the last picture stands. true: the event goes on, to the stage (the buttons that turn and
/// move the view) or, for a left press on the row of tabs (File), to the person's program, which is back first
pub(crate) fn standing_button(app: &mut App, name: &str, pressed: bool) -> bool {
    if !stands(app) {
        return false;
    }
    let (turns, moves) = app.view_buttons();
    if name == turns || name == moves {
        return true;
    }
    let (x, y) = app.mouse_at();
    if name != "left" || !pressed || y >= app.strip_h() {
        return false;
    }
    close(app);
    app.moved(x, y);
    true
}

fn over_words(name: &str, seconds: f64) -> String {
    format!("the show {name} is over ({seconds:.0} s); your project is as it was")
}

/// `lesson status`: is a show playing, where it is, how it ended, its last steps
pub(crate) fn status(app: &App) -> String {
    let steps = |l: &ShowLog| match l.last(gn!(show.steps_said, usize)) {
        s if s.is_empty() => String::new(),
        s => format!("\nthe last steps:\n{s}"),
    };
    match (&app.show, &app.theatre.asked, &app.theatre.last) {
        (Some(s), _, _) => {
            let lines = s.scene.text.lines().count();
            let how = match &s.log.end {
                Some(e) => format!("{e}\nThe last picture stands; stop (Esc) goes back to your project"),
                None if s.over => String::from("the script is over, its last words stand"),
                None if s.need.is_some() => String::from("waits for the size of the window it was made for"),
                None => format!("{} at step {}, line {} of {lines}, {:.1} s of show time", if s.scene.paused { "PAUSED" } else { "PLAYING" }, s.step, s.scene.line, s.clock),
            };
            format!("show {}: {how}{}", s.scene.name, steps(&s.log))
        }
        (_, Some(p), _) => format!("show {}: it begins{}", p.file_name().unwrap_or_default().to_string_lossy(), if app.building.is_some() { " when the project is built" } else { " now" }),
        (_, _, Some(l)) => format!("no show is playing. The last one, {}: {}{}", l.name, l.end.as_deref().unwrap_or("it was stopped"), steps(l)),
        _ => String::from("no show is playing, and none was played since the program started"),
    }
}

/// a show plays (or is asked for) and has not come to its end
pub(crate) fn plays(app: &App) -> bool {
    app.theatre.asked.is_some() || app.show.as_ref().is_some_and(|s| s.log.end.is_none())
}

/// is it paused
pub(crate) fn paused(app: &App) -> bool {
    app.show.as_ref().is_some_and(|s| s.scene.paused)
}

/// Space
pub(crate) fn pause(app: &mut App) {
    if let Some(s) = &mut app.show {
        s.scene.paused = !s.scene.paused;
    }
}

/// what ended a show
pub(crate) struct Ended {
    pub seconds: f64,
    pub commands: usize,
    /// the words of the refusal that ended it
    pub failed: Option<String>,
    pub prints: Vec<String>,
}

/// the clock goes on by `dt` seconds. Some: the script ended just now; the person's program is back, or, after a good end
/// in the window, the last picture stands
pub(crate) fn advance(app: &mut App, dt: f64) -> Option<Ended> {
    let mut show = app.show.take_if(|s| !s.stands)?;
    let end = show.advance(app, dt);
    let (seconds, commands, prints) = (show.clock, show.script.commands(), show.script.prints());
    let name = show.scene.name.clone();
    if let Some(failed) = &end {
        let how = match failed {
            Some(why) => format!("STOPPED at step {}, line {}: {}", show.step, show.scene.line, why.strip_prefix(&show.stopped_at("")).unwrap_or(why)),
            None => format!("finished: {} steps, {commands} commands, {seconds:.1} s of show time", show.step),
        };
        show.log.ends(app, how, failed.is_some());
    }
    app.show = Some(show);
    let failed = end?;
    let said = match &failed {
        Some(why) => format!("! {why}. The show ended there; your project is as it was"),
        None => over_words(&name, seconds),
    };
    match app.show.as_mut().filter(|s| s.live) {
        Some(s) => {
            (s.stands, s.scene.flash, s.scene.pressed) = (true, None, None);
            // (the words of a stop stay with the picture)
            s.stopped = failed.is_some();
            s.scene.words = failed.as_ref().map(|why| Words { text: why.clone(), at: Spot::Top, left: f64::MAX });
            // (the person turns and zooms: the view glides on the window's clock again)
            crate::glide::on_window_clock(app);
            app.notice.clear();
            // (nothing is written over the picture: the title of the window says how to leave, window_title)
            app.note.clear();
        }
        None => stop(app, &said),
    }
    Some(Ended { seconds, commands, failed, prints })
}

impl Show {
    // Some: the end (Some(Some): with a refusal)
    fn advance(&mut self, app: &mut App, dt: f64) -> Option<Option<String>> {
        if self.scene.paused {
            return None;
        }
        self.clock += dt;
        let passed = dt * self.pace;
        // a view on its way (the wheel) moves in the time of the show: one clock
        crate::glide::advance(app, passed);
        if let Some(f) = &mut self.scene.flash {
            f.age += passed;
            if f.age > gn!(show.flash_seconds) {
                self.scene.flash = None;
            }
        }
        if let Some(p) = &mut self.scene.pressed {
            p.1 -= passed;
            if p.1 <= 0.0 {
                self.scene.pressed = None;
            }
        }
        if let Some(w) = &mut self.scene.words {
            w.left -= passed;
            if w.left <= 0.0 {
                self.scene.words = None;
            }
        }
        // (the window the lesson needs: the script waits for it)
        if let Some((size, waited)) = &mut self.need {
            *waited += dt;
            if app.size == *size {
                self.need = None;
            } else if *waited > 5.0 {
                let (w, h) = *size;
                return Some(Some(format!("the lesson did not start: it was made for a window of {w} x {h} and the system gives {} x {}", app.size.0, app.size.1)));
            } else {
                return None;
            }
        }
        let mut asked = false;
        // (what takes no time is done at once; the step ends where the window is to paint)
        for _ in 0..1000 {
            if self.acts.is_empty() {
                // (the next call finds its places in a view that has landed)
                if crate::glide::runs(app) {
                    return None;
                }
                if std::mem::take(&mut self.calling) {
                    self.log.done(app, None);
                    if std::mem::take(&mut self.testing) {
                        return Some(Some(self.stopped_at("a refusal was wanted here (ui:expect_refusal) and none came")));
                    }
                    self.script.answer_call(Ok(()));
                }
                if self.over {
                    return Some(None);
                }
                if std::mem::replace(&mut asked, true) {
                    return None;
                }
                let was = app.view.clone();
                self.log.before(app);
                let wants = self.script.next(app);
                app.glide_from(was, false);
                match wants {
                    Wants::Command { line, what } => {
                        self.log.step(self.step + 1, line, self.clock, &what);
                        self.log.done(app, None);
                        app.show_short();
                        self.scene.line = line;
                        self.closing = false;
                        self.step += 1;
                        self.acts.push_back(Act::Wait(gn!(show.after_command)));
                    }
                    Wants::Call { name, a, line } => {
                        self.scene.line = line;
                        self.calling = true;
                        self.step += 1;
                        self.log.step(self.step, line, self.clock, &log::call_words(&name, &a));
                        if !matches!(name.as_str(), "wait" | "pace" | "say" | "code" | "expect_refusal") {
                            self.testing = std::mem::take(&mut self.wanted);
                        }
                        if !matches!(name.as_str(), "wait" | "pace") {
                            self.closing = name == "say";
                        }
                        match calls::acts(app, &name, &a) {
                            Ok(all) => self.acts = all,
                            Err(e) => {
                                self.refused(app, e);
                                asked = false;
                            }
                        }
                    }
                    Wants::Done => {
                        self.over = true;
                        // (show.end_seconds are seconds of the person, whatever pace the script chose)
                        self.pace = 1.0;
                        // the words of the end: the script's own last say, else the standard ones; they go like every caption
                        if !self.closing {
                            self.scene.words = Some(Words { text: String::from("The lesson has ended."), at: Spot::Top, left: app.set.n("show.end_seconds") });
                        }
                        self.acts.push_back(Act::Wait(self.scene.words.as_ref().map_or(0.0, |w| w.left)));
                    }
                    Wants::Failed(line, why) => {
                        self.scene.line = line;
                        return Some(Some(self.stopped_at(&why)));
                    }
                }
                self.spent = 0.0;
                continue;
            }
            // the panel Code (ui:code("panel")) shows the line that runs
            if self.scene.seen == Seen::Panel && held(&app.code).ui.playing != self.scene.line {
                let mut c = held(&app.code);
                (c.ui.playing, c.ui.top) = (self.scene.line, self.scene.line.saturating_sub(4));
            }
            // what a press or a key does to the view glides on the clock of the show (the wheel and the arrow keys go their own way)
            let was = self.acts.front().is_some_and(Act::presses).then(|| app.glide_ends());
            let done = calls::step(self, app, passed);
            if let Some(was) = was {
                app.glide_from(was, false);
            }
            match done {
                Ok(true) => continue,
                Ok(false) => return None,
                Err(e) => {
                    self.refused(app, e);
                    self.spent = 0.0;
                    return None;
                }
            }
        }
        None
    }
}

impl Show {
    // a line of the lesson's log
    fn skipped(&mut self, what: &str) {
        self.log.did(String::from("skipped, it is so already"));
        let line = format!("step {}: {what}: skipped, it is so already", self.step);
        if self.live {
            println!("{line}");
        }
        self.script.say(line);
    }

    fn stopped_at(&self, why: &str) -> String {
        format!("the lesson stopped at step {}: {why}", self.step.max(1))
    }

    // a call is refused: the script gets the words as an error at its line; a refusal that was wanted is swallowed
    fn refused(&mut self, app: &App, why: String) {
        self.log.done(app, Some(&why));
        self.acts.clear();
        self.calling = false;
        self.script.answer_call(if std::mem::take(&mut self.testing) { Ok(()) } else { Err(why) });
    }
}

/// the window's turn: a show that was asked for begins, a show that plays goes on. Draw again; look again when
pub(crate) fn tick(app: &mut App, now: Instant) -> (bool, Option<Instant>) {
    let mut draw = false;
    if app.building.is_none() {
        if let Some(path) = app.theatre.asked.take() {
            if let Err(e) = start(app, &path) {
                log::never_began(app, path.file_name().unwrap_or_default().to_string_lossy().into_owned(), &e);
                app.note = format!("! {e}");
                eprintln!("! {e}");
            }
            draw = true;
        }
    }
    let Some(show) = &mut app.show else { return (draw, None) };
    show.live = true;
    if show.scene.paused || show.stands {
        show.last = None;
        return (draw, None);
    }
    let dt = show.last.map_or(0.0, |t| now.duration_since(t).as_secs_f64());
    if show.last.is_some() && dt < STEP * 0.5 {
        return (draw, Some(now + Duration::from_secs_f64(STEP * 0.5)));
    }
    show.last = Some(now);
    let ended = advance(app, dt.min(STEP * 3.0));
    if let Some(e) = &ended {
        if let Some(why) = &e.failed {
            eprintln!("! {why}");
        }
    }
    (true, ended.is_none().then(|| now + Duration::from_secs_f64(STEP * 0.5)))
}

/// without a screen: the whole show on a stepped clock, with a picture every so often
pub(crate) fn play_through(app: &mut App, path: &Path, every: Option<(f64, PathBuf)>) -> Result<String, String> {
    start(app, path)?;
    // (made after the start: the pictures may go into the folder of the show, which the start empties)
    if let Some((_, folder)) = &every {
        if let Err(e) = std::fs::create_dir_all(folder) {
            stop(app, "");
            return Err(format!("{}: {e}", folder.display()));
        }
    }
    let (mut clock, mut next, mut pictures) = (0.0, 0.0, 0);
    let ended = loop {
        if let Some(e) = advance(app, STEP) {
            break e;
        }
        clock += STEP;
        if let Some((s, folder)) = &every {
            if clock >= next {
                next += s;
                pictures += 1;
                picture(app, &folder.join(format!("show-{pictures:03}.ppm")))?;
            }
        }
        if clock > LONGEST {
            stop(app, "");
            return Err(format!("the show did not end in {LONGEST} s of show time"));
        }
    };
    for l in &ended.prints {
        println!("{l}");
    }
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    match ended.failed {
        Some(why) => Err(why),
        None => Ok(format!("show {name}: {:.1} s of show time, {} commands{}", ended.seconds, ended.commands, if pictures > 0 { format!(", {pictures} pictures") } else { String::new() })),
    }
}

// (the pictures of a run without a screen are not files of the show: they go where the run says)
fn picture(app: &mut App, file: &Path) -> Result<(), String> {
    app.screen_now(&app.view, app.size);
    let c = app.frame();
    let mut px = vec![0u32; c.w * c.h];
    crate::soft::paint(&c, &mut px);
    let mut out = format!("P6 {} {} 255\n", c.w, c.h).into_bytes();
    px.iter().for_each(|p| out.extend_from_slice(&[(p >> 16) as u8, (p >> 8) as u8, *p as u8]));
    std::fs::write(file, out).map_err(|e| format!("{}: {e}", file.display()))
}

#[cfg(test)]
#[path = "show_tests.rs"]
mod tests;
#[cfg(test)]
#[path = "show2_tests.rs"]
mod tests_of_the_stage;
#[cfg(test)]
#[path = "show3_tests.rs"]
mod tests_of_every_window;
