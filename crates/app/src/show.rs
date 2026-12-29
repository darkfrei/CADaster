//! THE SHOW: a .cdc that uses the space `ui` PLAYS the window. A drawn cursor glides to a tab, a button, a field, a point of the
//! sketch; the button is drawn pressed; values are typed letter by letter; the part grows. No click of the system is sent: the
//! program does at the cursor what a click there does.
//!
//!   the script    a coroutine of Lua (code_show.rs): it runs until it wants a command or a call of `ui`, and waits
//!   the clock     `tick` (window) and `play_through` (no screen, `theatre <file>`) move it on in small steps; the window
//!                 paints in between, nothing sleeps
//!   the calls     show_calls.rs: what `ui:...` means, where a place is, what is done there
//!   the picture   show_paint.rs: the cursor, the words, the line of the script
//!   the stage     a second App in the place of the person's one; that one is kept whole and comes back. Whatever is written
//!                 while a show plays goes into the folder <name of the script>-show beside it (`placed`), nowhere else
use crate::app::App;
use crate::code::played::{uses_ui, Played, Wants};
use crate::code::{self, held, Job};
use std::cell::RefCell;
use std::collections::VecDeque;
use std::path::{Component, Path, PathBuf};
use std::time::{Duration, Instant};

#[path = "show_calls.rs"]
mod calls;
#[path = "show_paint.rs"]
mod paint;
pub(crate) use calls::Act;

/// the steps of the clock without a screen, and the longest step in the window (a heavy command does not make the cursor jump)
const STEP: f64 = 1.0 / 30.0;
/// a show without a screen ends after so many seconds of show time
const LONGEST: f64 = 3600.0;

// ---------------------------------------------------------------- where a show may write

thread_local!(pub(crate) static JAIL: RefCell<Option<PathBuf>> = const { RefCell::new(None) });

/// the folder of the show that is being played on this thread
pub(crate) fn jail() -> Option<PathBuf> {
    JAIL.with(|j| j.borrow().clone())
}

/// where a file that is to be written goes. With no show: where it is named. In a show: a name is in the show's folder, and
/// whatever lies outside that folder is refused. EVERY write of a file of the person asks here (keeping.rs and the exports)
pub(crate) fn placed(path: impl AsRef<Path>) -> std::io::Result<PathBuf> {
    let path = path.as_ref();
    let Some(jail) = jail() else { return Ok(path.to_path_buf()) };
    let no = || std::io::Error::new(std::io::ErrorKind::PermissionDenied, format!("a show writes only into its own folder {}", jail.display()));
    let to = if path.is_absolute() { path.to_path_buf() } else { jail.join(path) };
    let Ok(below) = to.strip_prefix(&jail) else { return Err(no()) };
    if below.components().any(|c| !matches!(c, Component::Normal(_) | Component::CurDir)) {
        return Err(no());
    }
    // (a link in the folder would lead out of it)
    let mut at = jail.clone();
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

/// std::fs::write through `placed`
pub(crate) fn write(path: impl AsRef<Path>, bytes: impl AsRef<[u8]>) -> std::io::Result<()> {
    std::fs::write(placed(path)?, bytes)
}

// the folders of the show's folder that stayed empty go again
fn sweep(dir: &Path) {
    for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        if e.file_type().is_ok_and(|t| t.is_dir()) {
            sweep(&e.path());
        }
    }
    // (only an empty folder can be removed this way)
    let _ = std::fs::remove_dir(dir);
}

// ---------------------------------------------------------------- the show

/// what the program knows about its window and about a show that is asked for
#[derive(Default)]
pub(crate) struct Theatre {
    /// there is a window
    pub window: bool,
    /// `size w h`: main.rs does it
    pub size_asked: Option<(u32, u32)>,
    /// a show that is to begin: at the next tick
    pub asked: Option<PathBuf>,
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
    last: Option<Instant>,
    numbers: (Vec<f64>, Vec<(&'static str, f64)>),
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

/// the show begins: the stage takes the place of the person's program
pub(crate) fn start(app: &mut App, path: &Path) -> Result<(), String> {
    if app.show.is_some() {
        return Err(String::from("a show is playing"));
    }
    if crate::building::busy(app) {
        return Err(app.note.trim_start_matches("! ").to_string());
    }
    let path = std::path::absolute(path).map_err(|e| e.to_string())?;
    let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let text = std::fs::read_to_string(&path).map_err(|e| format!("{name}: {e}"))?;
    let text = text.trim_start_matches('\u{feff}').to_string();
    let folder = path.with_file_name(format!("{}-show", path.file_stem().unwrap_or_default().to_string_lossy()));
    if std::fs::symlink_metadata(&folder).is_ok_and(|m| !m.is_dir()) {
        return Err(format!("{}: the folder of the show is a link or a file; it must be a folder or nothing", folder.display()));
    }
    let job = Job { path: path.clone(), text: text.clone(), given: app.params.clone(), aloud: !app.theatre.window };
    let script = Played::new(&job, folder.clone(), app.set.n("code.memory_mb"))?;
    let numbers = (crate::gui_numbers::kept(), crate::numbers_file::kept());
    JAIL.with(|j| *j.borrow_mut() = Some(folder.clone()));
    let mut stage = App::new(app.set.same());
    stage.lib = app.lib.clone();
    stage.theatre.window = app.theatre.window;
    stage.painter = app.painter.clone();
    (stage.unfold.live, stage.unfold.card) = (app.unfold.live, app.unfold.card);
    crate::ribbon_sets::load_files(&mut stage);
    stage.up_from_settings();
    stage.sized(app.size.0, app.size.1);
    crate::glide::on_show_clock(&mut stage);
    stage.note = format!("{name}: Space pauses, Esc stops");
    {
        let mut c = held(&stage.code);
        (c.path, c.text) = (path, text.clone());
    }
    let cursor = [app.size.0 as f64 * 0.55, app.size.1 as f64 * 0.6];
    let kept = std::mem::replace(app, stage);
    let scene = Scene { cursor, flash: None, pressed: None, words: None, seen: Seen::Line, line: 0, name, text, paused: false };
    app.show = Some(Box::new(Show { kept: Box::new(kept), script, folder, scene, pace: 1.0, held: None, clock: 0.0, acts: VecDeque::new(), spent: 0.0, calling: false, over: false, last: None, numbers }));
    app.moved(cursor[0], cursor[1]);
    Ok(())
}

/// the show is over or stopped: the person's program comes back as it was, and `said` stands in its status line
pub(crate) fn stop(app: &mut App, said: &str) {
    let Some(show) = app.show.take() else { return };
    let Show { mut kept, folder, numbers, .. } = *show;
    std::mem::swap(app, &mut kept);
    // (the stage goes while its writes are still held in its folder)
    drop(kept);
    JAIL.with(|j| *j.borrow_mut() = None);
    crate::gui_numbers::put_back(&numbers.0);
    crate::numbers_file::put_back(&numbers.1);
    sweep(&folder);
    app.note = said.to_string();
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

/// the clock goes on by `dt` seconds. Some: the show ended just now, and the person's program is back
pub(crate) fn advance(app: &mut App, dt: f64) -> Option<Ended> {
    let mut show = app.show.take()?;
    let end = show.advance(app, dt);
    let (seconds, commands, prints) = (show.clock, show.script.commands(), show.script.prints());
    let name = show.scene.name.clone();
    app.show = Some(show);
    let failed = end?;
    let said = match &failed {
        Some(why) => format!("! {why}. The show ended there; your project is as it was"),
        None => format!("the show {name} is over ({seconds:.0} s); your project is as it was"),
    };
    stop(app, &said);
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
        let mut asked = false;
        // (what takes no time is done at once; the step ends where the window is to paint)
        for _ in 0..1000 {
            if self.acts.is_empty() {
                // (the next call finds its places in a view that has landed)
                if crate::glide::runs(app) {
                    return None;
                }
                if std::mem::take(&mut self.calling) {
                    self.script.answer_call(Ok(()));
                }
                if self.over {
                    return Some(None);
                }
                if std::mem::replace(&mut asked, true) {
                    return None;
                }
                let was = app.view.clone();
                let wants = self.script.next(app);
                app.glide_from(was, false);
                match wants {
                    Wants::Command { line } => {
                        app.show_short();
                        self.scene.line = line;
                        self.acts.push_back(Act::Wait(gn!(show.after_command)));
                    }
                    Wants::Call { name, a, line } => {
                        self.scene.line = line;
                        self.calling = true;
                        match calls::acts(app, &name, &a) {
                            Ok(all) => self.acts = all,
                            Err(e) => {
                                self.calling = false;
                                self.script.answer_call(Err(e));
                                asked = false;
                            }
                        }
                    }
                    Wants::Done => {
                        self.over = true;
                        self.acts.push_back(Act::Wait(gn!(show.end_seconds)));
                    }
                    Wants::Failed(line, why) => {
                        self.scene.line = line;
                        return Some(Some(why));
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
                    // the call is refused: the script gets the words as an error at its line
                    self.acts.clear();
                    self.calling = false;
                    self.script.answer_call(Err(e));
                    self.spent = 0.0;
                    return None;
                }
            }
        }
        None
    }
}

/// the window's turn: a show that was asked for begins, a show that plays goes on. Draw again; look again when
pub(crate) fn tick(app: &mut App, now: Instant) -> (bool, Option<Instant>) {
    let mut draw = false;
    if app.building.is_none() {
        if let Some(path) = app.theatre.asked.take() {
            if let Err(e) = start(app, &path) {
                app.note = format!("! {e}");
                eprintln!("! {e}");
            }
            draw = true;
        }
    }
    let Some(show) = &mut app.show else { return (draw, None) };
    if show.scene.paused {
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
    if let Some((_, folder)) = &every {
        std::fs::create_dir_all(folder).map_err(|e| format!("{}: {e}", folder.display()))?;
    }
    start(app, path)?;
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
