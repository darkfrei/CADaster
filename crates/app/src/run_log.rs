//! THE LOG OF A RUN: logs\cadaster-log.txt holds this run, cadaster-log-1.txt the run before, up to -9. App::record writes a line for every
//! click, key and command; here is what stands around them: which file is which, the line that says what the window is (its size, the work
//! area, the screen, the set of the ribbon, what draws it) at the start and whenever one of them has changed, and the end of a log as text
//! (`runlog`, the tool cad_log). The steps of a show are written by show_log.rs.
use crate::app::App;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// runs that are kept: this one and nine before it
pub(crate) const KEEP: usize = 10;

/// a new run begins: the logs of the runs before move on by one, the oldest goes. The file of this run
pub(crate) fn rotate(base: &Path) -> PathBuf {
    let file = |k: usize| crate::places::log_file(base, k);
    // (a program closed before 0.0.152 left its run before as cadaster-log-old.txt: it takes the first free place)
    let old = file(0).with_file_name("cadaster-log-old.txt");
    if old.is_file() && !file(1).exists() {
        let _ = std::fs::rename(&old, file(1));
    }
    for k in (0..KEEP - 1).rev() {
        if file(k).is_file() {
            let _ = std::fs::rename(file(k), file(k + 1));
        }
    }
    file(0)
}

// the file this program writes its log into; while a show plays it is that of the person's program
fn file_of(app: &App) -> Option<&PathBuf> {
    crate::show::person(app).log.as_ref()
}

/// a line with the seconds of this run in front, straight into its log
pub(crate) fn say(app: &App, text: &str) {
    if let Some(path) = file_of(app) {
        write(path, crate::show::person(app).started, text);
    }
}

pub(crate) fn write(path: &Path, since: Instant, text: &str) {
    use std::io::Write;
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
        let _ = f.write_all(format!("{:8.2}s  {text}\n", since.elapsed().as_secs_f64()).as_bytes());
    }
}

/// "window 1800 x 1220, work area 1546 x 1040 at 250 124, ...": what a lesson that stops here and not there depends on
pub(crate) fn window_words(app: &App) -> String {
    let [x0, y0, x1, y1] = app.work_area();
    let screen = app.theatre.screen.map_or_else(|| String::from("screen unknown"), |(w, h)| format!("screen {w} x {h}"));
    let scale = app.theatre.scale.map_or_else(|| String::from("scale unknown"), |s| format!("scale {}", crate::code::plain(s)));
    format!("window {} x {}, work area {:.0} x {:.0} at {x0:.0} {y0:.0}, {screen}, {scale}, ribbon set {}, drawn by: {}", app.size.0, app.size.1, x1 - x0, y1 - y0, app.set.s("view.ribbon"), app.painter)
}

/// what the log has said last about the window
#[derive(Default)]
pub(crate) struct Told {
    words: String,
    /// other words, and since when: a window that is being drawn larger is said once it rests
    next: Option<(String, Instant)>,
}

impl Told {
    /// before the window sleeps: the line when the window is another one than was said. Look again then
    pub(crate) fn tick(&mut self, app: &App, now: Instant) -> Option<Instant> {
        // (the work area follows every panel: that is no change of the window)
        let key = format!("{:?} {:?} {:?} {} {}", app.size, app.theatre.screen, app.theatre.scale, app.set.s("view.ribbon"), app.painter);
        if key == self.words {
            self.next = None;
            return None;
        }
        let rest = Duration::from_millis(gn!(time.log_window, u64));
        let since = match &self.next {
            Some((k, t)) if *k == key => *t,
            _ => now,
        };
        if !self.words.is_empty() && now.saturating_duration_since(since) < rest {
            self.next = Some((key, since));
            return Some(since + rest);
        }
        say(app, &window_words(app));
        (self.words, self.next) = (key, None);
        None
    }
}

/// settings of the mouse, the sketch and the model that are not the built-in ones: "mouse.frame = ctrl (built in: left)"
pub(crate) fn settings_words(app: &App) -> String {
    let all: Vec<String> = crate::settings::Settings::all()
        .filter(|(k, _, _)| ["mouse.", "sketch.", "model.", "view.mouse", "view.fit", "keys."].iter().any(|p| k.starts_with(p)))
        .filter(|(k, start, _)| app.set.s(k) != *start)
        .map(|(k, start, _)| format!("{k} = {} (built in: {})", app.set.s(k), if start.is_empty() { "nothing" } else { start }))
        .collect();
    if all.is_empty() { String::from("all built in") } else { all.join(", ") }
}

/// the last `lines` lines of this run (0) or of the run so many before it
pub(crate) fn tail(app: &App, run: usize, lines: usize) -> Result<String, String> {
    if run >= KEEP {
        return Err(format!("run is 0 (this run) to {} (so many runs before it): {KEEP} runs are kept", KEEP - 1));
    }
    let person = crate::show::person(app);
    let path = match &person.log {
        Some(p) if run == 0 => p.clone(),
        Some(p) => p.with_file_name(crate::places::log_name(run)),
        // (the program without a window writes no log: that of the last window)
        None if app.show.is_some() => return Err(String::from("this run writes no log")),
        None => crate::places::log_file(&person.folder(), run),
    };
    let name = crate::places::log_name(run);
    let bytes = std::fs::read(&path).map_err(|e| match e.kind() {
        std::io::ErrorKind::NotFound => format!("there is no {name}: {}", if run == 0 { "no window has written a log here" } else { "there were not so many runs" }),
        _ => format!("{name}: {e}"),
    })?;
    let text = String::from_utf8_lossy(&bytes);
    let all: Vec<&str> = text.lines().collect();
    let from = all.len().saturating_sub(lines);
    Ok(format!("{name}, lines {} to {} of {}:\n{}", (from + 1).min(all.len()), all.len(), all.len(), all[from..].join("\n")))
}

/// `runlog [lines <n>] [run <k>]`
pub(crate) fn command(app: &mut App, rest: &str) -> bool {
    let (mut lines, mut run) = (gn!(window.log_lines, usize), 0);
    let words: Vec<&str> = rest.split_whitespace().collect();
    let mut said = Ok(());
    for w in words.chunks(2) {
        match (w[0], w.get(1).and_then(|v| v.parse::<usize>().ok())) {
            ("lines", Some(n)) if n > 0 => lines = n,
            ("run", Some(k)) => run = k,
            _ => said = Err(String::from("it is: runlog lines 40 run 0   (run 0: this run, 1: the run before, up to 9)")),
        }
    }
    let done = said.and_then(|()| tail(app, run, lines));
    let ok = done.is_ok();
    app.note = done.unwrap_or_else(|e| format!("! runlog: {e}"));
    ok
}

#[cfg(test)]
#[path = "run_log_tests.rs"]
mod tests;
