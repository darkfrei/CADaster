// THE START LOG: work\start.log. Every start of the window writes there what it did and how long each thing took, one line per
// phase, each line given to the system at once: a start that hangs or is ended by hand leaves the lines before, and after
// five seconds in one thing a line says "still ...". The last KEEP starts are kept. It holds no path, no name of a person or a
// machine: file names, the first word of a command, the name of the video card.
//
//   begin(base, t0, args)     at the top of a start of the window; before it every other call here does nothing
//   mark(kind, name, detail)  a phase is over: it took the time since the mark before
//   doing(what)               what takes long now (for the "still" lines)
//   command(n, line)          one command of the project is run again; written when it was slow
//   first_picture(..)         the first frame is on the screen: the total of the start is the time of this
//   tick(app, ..)             after it: the note in the status line (app.start_slow_s), the end of the log
//
// The log of one start lives in a thread-local: the start happens on one thread, and tests that run beside each other do not meet.
use crate::app::App;
use std::cell::RefCell;
use std::io::Write;
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// starts that stay in the file
pub(crate) const KEEP: usize = 10;
/// the first letters of the line that begins a start
const HEAD: &str = "=== start ";
/// a command of the project that takes longer than this has a line of its own
pub(crate) const SLOW_COMMAND: f64 = 0.2;
/// after this long in one thing a "still" line is written, then again after twice as long ...
const STILL: f64 = 5.0;

/// what a phase belongs to: the words of the note in the status line
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Kind {
    Before,
    Files,
    OneWindow,
    Replay,
    Window,
    Video,
    Picture,
}

impl Kind {
    fn words(self) -> &'static str {
        match self {
            Kind::Before => "before the program ran",
            Kind::Files => "reading settings and files",
            Kind::OneWindow => "the one-window check",
            Kind::Replay => "replaying the project",
            Kind::Window => "making the window",
            Kind::Video => "video",
            Kind::Picture => "the first picture",
        }
    }
}

struct Inner {
    file: Option<std::fs::File>,
    t0: Instant,
    /// seconds the process was there before t0
    before: f64,
    /// seconds at the last mark
    last: f64,
    phases: Vec<(Kind, String, f64)>,
    /// the slowest command that was run again: its first word and seconds
    slowest: Option<(String, f64)>,
    /// commands run again: all, their seconds, the slow ones, their seconds
    commands: (usize, f64, usize, f64),
    /// what runs now, since when, and after how many seconds the next "still" line comes
    doing: (String, Instant, f64),
    /// seconds at the first picture
    picture: Option<f64>,
    noted: bool,
    meshes: bool,
    over: bool,
}

impl Inner {
    fn now(&self) -> f64 {
        self.before + self.t0.elapsed().as_secs_f64()
    }

    fn line(&mut self, text: &str) {
        if let Some(f) = &mut self.file {
            // one call of the system for one line: nothing waits in this program
            let _ = f.write_all(format!("{text}\n").as_bytes()).and_then(|_| f.flush());
        }
    }

    fn timed(&mut self, at: f64, took: f64, what: &str) {
        self.line(&format!("{at:9.3} {took:8.3}  {what}"));
    }
}

/// the log of one start
#[derive(Clone)]
pub(crate) struct StartLog(Arc<Mutex<Inner>>);

impl StartLog {
    /// opens the file (the starts before the last KEEP - 1 go) and writes the head of this start. `before`: seconds the process
    /// was there before `t0`; `head`: the date
    pub(crate) fn open(path: &Path, t0: Instant, before: f64, head: &str, first: &str) -> StartLog {
        if let Some(d) = path.parent() {
            let _ = std::fs::create_dir_all(d);
        }
        trim(path);
        let file = std::fs::OpenOptions::new().create(true).append(true).open(path).ok();
        let inner = Inner { file, t0, before, last: before, phases: vec![], slowest: None, commands: (0, 0.0, 0, 0.0), doing: (String::from("the beginning"), Instant::now(), STILL), picture: None, noted: false, meshes: false, over: false };
        let log = StartLog(Arc::new(Mutex::new(inner)));
        log.with(|i| {
            i.line(&format!("{HEAD}{head} ==="));
            i.line("    since     took  (seconds since the process began; seconds of this step)");
            i.timed(before, before, &format!("process begins, the program runs now: {first}"));
            i.phases.push((Kind::Before, String::from("before the program ran"), before));
        });
        // says where a start hangs; it ends with the start
        let weak = Arc::downgrade(&log.0);
        let _ = std::thread::Builder::new().name(String::from("start log")).spawn(move || loop {
            std::thread::sleep(Duration::from_millis(250));
            let Some(inner) = weak.upgrade() else { break };
            if !StartLog(inner).still(Instant::now()) {
                break;
            }
        });
        log
    }

    fn with<T>(&self, f: impl FnOnce(&mut Inner) -> T) -> T {
        f(&mut self.0.lock().unwrap_or_else(|e| e.into_inner()))
    }

    /// the "still" line when one is due; false: the start is over
    pub(crate) fn still(&self, now: Instant) -> bool {
        self.with(|i| {
            let secs = now.saturating_duration_since(i.doing.1).as_secs_f64();
            if !i.over && secs >= i.doing.2 {
                let text = format!("still {}: {secs:.1} s so far", i.doing.0);
                let at = i.now();
                i.timed(at, secs, &text);
                i.doing.2 *= 2.0;
            }
            !i.over
        })
    }

    pub(crate) fn mark(&self, kind: Kind, name: &str, detail: &str) {
        self.with(|i| {
            if i.over {
                return;
            }
            let at = i.now();
            let took = at - i.last;
            i.last = at;
            let text = if detail.is_empty() { name.to_string() } else { format!("{name}: {detail}") };
            i.timed(at, took, &text);
            i.phases.push((kind, name.to_string(), took));
            i.doing = (format!("busy after the step \"{name}\""), Instant::now(), STILL);
        })
    }

    pub(crate) fn doing(&self, what: &str) {
        self.with(|i| i.doing = (what.to_string(), Instant::now(), STILL))
    }

    /// the commands run again so far: all, their seconds, the slow ones, their seconds
    pub(crate) fn commands(&self) -> (usize, f64, usize, f64) {
        self.with(|i| i.commands)
    }

    /// one command of the project was run again: `n` is its number among the commands of the file
    pub(crate) fn command_done(&self, n: usize, word: &str, secs: f64) {
        self.with(|i| {
            i.commands.0 += 1;
            i.commands.1 += secs;
            i.doing = (String::from("replaying the project"), Instant::now(), STILL);
            if i.slowest.as_ref().is_none_or(|s| secs > s.1) {
                i.slowest = Some((word.to_string(), secs));
            }
            if secs > SLOW_COMMAND {
                i.commands.2 += 1;
                i.commands.3 += secs;
                let at = i.now();
                i.timed(at, secs, &format!("    slow: command {n} ({word})"));
            }
        })
    }

    pub(crate) fn picture(&self, detail: &str) {
        if self.with(|i| i.picture.is_some() || i.over) {
            return;
        }
        self.mark(Kind::Picture, "first frame drawn", detail);
        self.with(|i| i.picture = Some(i.last));
    }

    /// seconds to the first picture; without one, to now
    pub(crate) fn total(&self) -> f64 {
        self.with(|i| i.picture.unwrap_or_else(|| i.now()))
    }

    // the two kinds of phases that took the longest, in words
    fn slowest_kinds(&self) -> String {
        self.with(|i| {
            let mut sums: Vec<(Kind, f64)> = vec![];
            for (k, _, s) in &i.phases {
                match sums.iter_mut().find(|x| x.0 == *k) {
                    Some(x) => x.1 += s,
                    None => sums.push((*k, *s)),
                }
            }
            sums.sort_by(|a, b| b.1.total_cmp(&a.1));
            let command = i.slowest.as_ref().filter(|s| s.1 > SLOW_COMMAND);
            sums.iter().take(2).filter(|x| x.1 >= 0.05).map(|(k, s)| {
                let more = command.filter(|_| *k == Kind::Replay).map_or(String::new(), |c| format!(" ({} {:.1} s)", c.0, c.1));
                format!("{s:.1} s {}{more}", k.words())
            }).collect::<Vec<_>>().join(", ")
        })
    }

    /// the total and the slowest, as `about` says it
    pub(crate) fn summary(&self) -> String {
        format!("the start took {:.1} s, slowest: {}", self.total(), self.slowest_kinds())
    }

    /// the note of the status line: only when the start took more than `threshold` seconds (0 or less: never)
    pub(crate) fn note(&self, threshold: f64) -> Option<String> {
        let total = self.total();
        (threshold > 0.0 && total > threshold).then(|| format!("the start took {total:.1} s: {}; see start.log", self.slowest_kinds()))
    }

    /// the last line: the total and the three slowest steps once more
    pub(crate) fn finish(&self, how: &str) {
        let total = self.total();
        self.with(|i| {
            if i.over {
                return;
            }
            let mut all: Vec<&(Kind, String, f64)> = i.phases.iter().collect();
            all.sort_by(|a, b| b.2.total_cmp(&a.2));
            let three = all.iter().take(3).map(|p| format!("{} {:.3} s", p.1, p.2)).collect::<Vec<_>>().join(", ");
            let at = i.now();
            i.line(&format!("{at:9.3}           total {total:.3} s {how}. Slowest three: {three}"));
            i.over = true;
        })
    }
}

/// keeps the last KEEP - 1 starts of the file, for the one that comes
fn trim(path: &Path) {
    let Ok(bytes) = std::fs::read(path) else { return };
    let text = String::from_utf8_lossy(&bytes);
    let starts: Vec<usize> = text.match_indices(HEAD).map(|m| m.0).filter(|p| *p == 0 || text.as_bytes()[p - 1] == b'\n').collect();
    if starts.len() < KEEP {
        return;
    }
    // (a new file that takes the name: a start that is ended here leaves the old one whole)
    let new = path.with_extension(format!("{}.tmp", std::process::id()));
    if std::fs::write(&new, &text[starts[starts.len() - (KEEP - 1)]..]).and_then(|_| std::fs::rename(&new, path)).is_err() {
        let _ = std::fs::remove_file(&new);
    }
}

/// the words of the command line with no folder in them: switches as they are, files by their names, never the commands
pub(crate) fn args_words(args: &[String]) -> String {
    let mut out: Vec<String> = vec![];
    let mut commands = false;
    for a in args.iter().skip(1) {
        out.push(match () {
            _ if commands => String::from("(commands)"),
            _ if a.starts_with("--") => a.clone(),
            _ => file_name(Path::new(a)),
        });
        commands = a == "--run";
    }
    if out.is_empty() { String::from("no arguments") } else { format!("arguments {}", out.join(" ")) }
}

pub(crate) fn file_name(p: &Path) -> String {
    p.file_name().map_or_else(|| String::from("(no name)"), |n| n.to_string_lossy().into_owned())
}

/// seconds this process has existed; the time the system, a virus scanner or the loader took before `main` is in it
fn process_age() -> Option<f64> {
    #[cfg(windows)]
    {
        #[link(name = "kernel32")]
        extern "system" {
            fn GetCurrentProcess() -> isize;
            // (a FILETIME is two 32-bit words, low first: one u64 on this little-endian machine)
            fn GetProcessTimes(process: isize, created: *mut [u32; 2], exited: *mut [u32; 2], kernel: *mut [u32; 2], user: *mut [u32; 2]) -> i32;
        }
        let mut t = [[0u32; 2]; 4];
        let [a, b, c, d] = &mut t;
        // SAFETY: the handle of this process needs no closing; the four pointers are to words of ours
        if unsafe { GetProcessTimes(GetCurrentProcess(), a, b, c, d) } == 0 {
            return None;
        }
        // 100 ns since 1601
        let created = ((u64::from(t[0][1]) << 32) | u64::from(t[0][0])) as f64 * 1e-7 - 11_644_473_600.0;
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).ok()?.as_secs_f64();
        Some(now - created)
    }
    #[cfg(target_os = "linux")]
    {
        let stat = std::fs::read_to_string("/proc/self/stat").ok()?;
        // field 22, counted after the name in brackets: ticks of 1/100 s from the start of the machine
        let born: f64 = stat.rsplit_once(')')?.1.split_whitespace().nth(19)?.parse().ok()?;
        let up: f64 = std::fs::read_to_string("/proc/uptime").ok()?.split_whitespace().next()?.parse().ok()?;
        Some(up - born / 100.0)
    }
    #[cfg(not(any(windows, target_os = "linux")))]
    {
        None
    }
}

/// "2026-12-24 19:11:03 UTC"
fn date_now() -> String {
    let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs()) as i64;
    let day = secs.rem_euclid(86400);
    format!("{} {:02}:{:02}:{:02} UTC", crate::about::date_text(secs.div_euclid(86400)), day / 3600, day / 60 % 60, day % 60)
}

// ---------------------------------------------------------------- the hooks of this thread

thread_local! {
    static NOW: RefCell<Option<StartLog>> = const { RefCell::new(None) };
    static LAST: RefCell<Option<String>> = const { RefCell::new(None) };
}

pub(crate) fn now() -> Option<StartLog> {
    NOW.with(|n| n.borrow().clone())
}

/// is a start being logged on this thread
pub(crate) fn on() -> bool {
    NOW.with(|n| n.borrow().is_some())
}

/// from here on the hooks write. `t0`: taken at the top of main
pub(crate) fn begin(base: &Path, t0: Instant, args: &[String]) {
    let before = process_age().map_or(0.0, |a| (a - t0.elapsed().as_secs_f64()).max(0.0));
    let updated = if std::env::var_os("CADASTER_UPDATED").is_some() { ", started again after an update" } else { "" };
    let first = format!("CADaster {}, fork {}, {}{updated}", env!("CARGO_PKG_VERSION"), crate::about::FORK, args_words(args));
    install(StartLog::open(&crate::places::start_log(base), t0, before, &date_now(), &first));
}

/// makes this log the one of the thread (begin; tests)
pub(crate) fn install(log: StartLog) {
    NOW.with(|n| *n.borrow_mut() = Some(log));
}

pub(crate) fn mark(kind: Kind, name: &str, detail: &str) {
    if let Some(l) = now() {
        l.mark(kind, name, detail);
    }
}

pub(crate) fn doing(what: &str) {
    if let Some(l) = now() {
        l.doing(what);
    }
}

/// one command that is run again; it is timed until this is dropped
pub(crate) struct Command(Option<(StartLog, usize, String, Instant)>);

pub(crate) fn command(n: usize, line: &str) -> Command {
    Command(now().map(|l| {
        let word: String = line.split_whitespace().next().unwrap_or("").chars().take(30).collect();
        l.doing(&format!("replaying command {n} ({word})"));
        (l, n, word, Instant::now())
    }))
}

impl Drop for Command {
    fn drop(&mut self) {
        if let Some((l, n, word, since)) = self.0.take() {
            l.command_done(n, &word, since.elapsed().as_secs_f64());
        }
    }
}

/// all commands of the project are run
pub(crate) fn replayed() {
    if let Some(l) = now() {
        let (n, secs, slow, slow_secs) = l.commands();
        l.mark(Kind::Replay, "project replayed", &format!("{n} commands in {secs:.3} s, {slow} of them over {SLOW_COMMAND} s ({slow_secs:.3} s together)"));
    }
}

/// a frame is on the screen (only the first one counts)
pub(crate) fn first_picture(app: &App, triangles: usize) {
    let Some(l) = now() else { return };
    let p = &app.project;
    let parts = (0..p.nodes.len()).filter(|&i| matches!(p.nodes[i].kind, crate::project::Kind::Part(_) | crate::project::Kind::Instance(_) | crate::project::Kind::Sharer(_)) && !p.is_sketch(i) && p.visible(i)).count();
    l.picture(&format!("parts {parts}, triangles {triangles}"));
}

/// called before the window sleeps. `made`: screen.rs has a finer mesh that was not drawn yet, `busy`: it is not done. The
/// first time after the first picture: the note of a slow start and "ready" (the window answers). The log ends when the
/// finer meshes are there. true: the status line changed
pub(crate) fn tick(app: &mut App, made: bool, busy: bool) -> bool {
    let Some(l) = now() else { return false };
    let (picture, noted) = l.with(|i| (i.picture, i.noted));
    let Some(picture) = picture else { return false };
    let mut draw = false;
    if !noted {
        l.with(|i| {
            i.noted = true;
            let at = i.now();
            i.timed(at, at - i.last, "ready: the window answers");
            i.doing = (String::from("making the finer meshes of the screen"), Instant::now(), STILL);
        });
        if let Some(note) = l.note(app.set.n("app.start_slow_s")) {
            // (a warning stays first: the status line is cut at the right)
            app.note = match () {
                _ if app.note.is_empty() => note,
                _ if app.note.starts_with('!') => format!("{} | {note}", app.note),
                _ => format!("{note} | {}", app.note),
            };
            draw = true;
        }
    }
    l.with(|i| i.meshes |= made);
    if busy {
        return draw;
    }
    l.with(|i| {
        if i.meshes {
            let at = i.now();
            i.timed(at, at - picture, "finer meshes of the screen made (screen.rs), after the first frame");
        }
    });
    end("to the first picture");
    draw
}

/// the end of the log of this start (nothing when it has ended)
pub(crate) fn end(how: &str) {
    if let Some(l) = now() {
        LAST.with(|s| *s.borrow_mut() = Some(l.summary()));
        l.finish(how);
        NOW.with(|n| *n.borrow_mut() = None);
    }
}

/// of the start of this window: the total and the slowest (`about`)
pub(crate) fn summary() -> Option<String> {
    LAST.with(|s| s.borrow().clone())
}

#[cfg(test)]
#[path = "start_log_tests.rs"]
mod tests;
