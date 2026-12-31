//! THE WINDOW ANSWERS A LANGUAGE MODEL IN EVERY STATE. The calls come in over the local port (mcp.rs, `listen`) into a queue; `Desk::serve`
//! answers them before the window sleeps, also while a show plays or its last picture stands, while a project is built, with a panel or a
//! field open. What cannot be done in that state is answered with the state and what to do. When the window itself does not come round (a
//! long command, a file window of the system) the listener answers after time.mcp_look and takes the call back: it is never done later.
//!
//! The tools for the window itself are here too, so that nobody has to sit at the computer: cad_window (a picture of the whole window and
//! its numbers), cad_show (a lesson: start, status, wait, stop, pause, go), cad_key (one key) and cad_log (the end of a log). The commands
//! `lesson ...` and `runlog ...` say the same as cad_show and cad_log.
use crate::app::App;
use crate::mcp::{parse, picture_text, Reply, J};
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::mpsc::{Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

pub(crate) const TOOLS: &str = r#"
{"name":"cad_window","description":"A picture (PNG) of the WHOLE program window as it is now: ribbon, tree, panels, lists, status line, and in a show its cursor and its words; with the numbers of the window: size, work area, screen, scale, set of the ribbon, version, what draws it, what is open. (cad_view is a picture of the model alone.) Answers at once in every state, also while a show plays.","inputSchema":{"type":"object","properties":{"scale":{"type":"number","description":"0.1 to 4; left out: 1, or less so that the picture is at most 1600 pixels wide"},"region":{"type":"array","items":{"type":"number"},"description":"[x, y, width, height] in pixels of the window: only this part"},"picture":{"type":"boolean","description":"false: only the numbers"}}}},
{"name":"cad_show","description":"Plays a show (a lesson: a .cdc file that uses ui) in the open window, and says how it goes. do = start (with file; answers at once), status (playing, paused, STOPPED at step N line L with the message, or finished; the show time; the last 10 steps), wait (answers when the show has ended or after so many seconds, with the status), pause, go, stop (what Esc does: back to the person's project, which a show never changes). When a show has stopped at a step: status, cad_window and cad_log say why.","inputSchema":{"type":"object","properties":{"do":{"type":"string","enum":["start","status","wait","pause","go","stop"]},"file":{"type":"string","description":"for start: the .cdc file"},"seconds":{"type":"number","description":"for wait: at most 100 (30 when left out); many clients give a call up after 60"}},"required":["do"]}},
{"name":"cad_key","description":"Presses one key in the open window as a person would: it goes to what is open (a field, a panel, the command line, a question, a show). key: escape, enter, tab, space, backspace, delete, left, right, up, down, home, end, f1 to f12, a letter, a digit; with ctrl+ or shift+ before it: ctrl+s. In a show only space (pause) and escape (back to the project) do something.","inputSchema":{"type":"object","properties":{"key":{"type":"string"},"times":{"type":"number","description":"1 when left out, at most 50"}},"required":["key"]}},
{"name":"cad_log","description":"The end of the log of the program: every click, key and command with its answer, the size of the window, what draws it, and for a show every step: its number and line, what it does, where it pressed and what lay there, the answer, what is selected, and why it stopped.","inputSchema":{"type":"object","properties":{"lines":{"type":"number","description":"how many lines, 40 when left out, at most 1000"},"run":{"type":"number","description":"0: this run (when left out), 1: the run before, up to 9"}}}}
]"#;

/// the most pixels a picture is wide when no scale is said
const WIDE: f64 = 1600.0;
const LONGEST_WAIT: f64 = 100.0;

// ---------------------------------------------------------------- a call on its way

const WAITS: u8 = 0;
const TAKEN: u8 = 1;
const GIVEN_UP: u8 = 2;

/// a tool call that came in from an --mcp process, and where its answer goes
pub(crate) struct Asked {
    pub line: String,
    answer: Sender<String>,
    state: Arc<AtomicU8>,
}

impl Asked {
    // the window begins with it. false: the listener has given it up, and it must not be done any more
    fn take(&self) -> bool {
        self.state.compare_exchange(WAITS, TAKEN, Ordering::AcqRel, Ordering::Acquire).is_ok()
    }
}

/// the listener's side: hands a line to the window and waits for the answer; when the window has not begun with it after
/// `patience`, the call is taken back and the answer says what the window is doing. None: the window is gone
pub(crate) fn hand_over(line: &str, to_window: &Sender<Asked>, wake: &dyn Fn(), patience: Duration) -> Option<String> {
    let (answer, here) = std::sync::mpsc::channel();
    let state = Arc::new(AtomicU8::new(WAITS));
    to_window.send(Asked { line: line.to_string(), answer, state: state.clone() }).ok()?;
    wake();
    match here.recv_timeout(patience) {
        Ok(reply) => Some(reply),
        Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => None,
        Err(_) if state.compare_exchange(WAITS, GIVEN_UP, Ordering::AcqRel, Ordering::Acquire).is_ok() => Some(Reply::no(not_now(patience)).line()),
        // (it is being done: the answer comes when it is)
        Err(_) => here.recv().ok(),
    }
}

// what the window is doing that keeps it from looking at the queue
static BUSY: Mutex<Vec<(String, Instant)>> = Mutex::new(vec![]);

/// until it is dropped the window does this one thing and nothing else
pub(crate) struct Busy;

pub(crate) fn busy(what: &str) -> Busy {
    BUSY.lock().unwrap_or_else(|e| e.into_inner()).push((what.to_string(), Instant::now()));
    Busy
}

impl Drop for Busy {
    fn drop(&mut self) {
        BUSY.lock().unwrap_or_else(|e| e.into_inner()).pop();
    }
}

fn not_now(patience: Duration) -> String {
    let doing = BUSY.lock().unwrap_or_else(|e| e.into_inner()).last().map(|(w, t)| format!("{w}, for {:.0} s so far", t.elapsed().as_secs_f64()));
    format!("the window is busy and did not look at this call for {:.0} s: {}. This call was NOT done and will not be done later: ask again in a while", patience.as_secs_f64(), doing.unwrap_or_else(|| String::from("a command or a click of the person takes long, or a window of the system stands over it")))
}

// ---------------------------------------------------------------- the window's side

struct Wait {
    until: Instant,
    answer: Sender<String>,
}

pub(crate) struct Desk {
    asked: Receiver<Asked>,
    waits: Vec<Wait>,
}

impl Desk {
    pub(crate) fn new(asked: Receiver<Asked>) -> Desk {
        Desk { asked, waits: vec![] }
    }

    /// answers what came in. The window must be drawn again; look again at the latest then
    pub(crate) fn serve(&mut self, app: &mut App, now: Instant) -> (bool, Option<Instant>) {
        let mut draw = false;
        while let Ok(a) = self.asked.try_recv() {
            if !a.take() {
                continue;
            }
            let short: String = a.line.chars().take(160).collect();
            let _busy = busy(&format!("it works on another call: {short}"));
            let (name, args) = match parse(&a.line) {
                Ok(j) => (j.text("name").unwrap_or("").to_string(), j.get("arguments").cloned().unwrap_or(J::Null)),
                Err(e) => {
                    let _ = a.answer.send(Reply::no(e).line());
                    continue;
                }
            };
            if name == "cad_show" && args.text("do") == Some("wait") {
                let s = args.num("seconds").unwrap_or(30.0).clamp(0.0, LONGEST_WAIT);
                self.waits.push(Wait { until: now + Duration::from_secs_f64(s), answer: a.answer });
                continue;
            }
            let looks = matches!(name.as_str(), "cad_window" | "cad_log" | "cad_help" | "cad_state");
            let was = (app.show.is_none() && !looks).then(|| app.glide_ends());
            let reply = answer(app, &name, &args);
            if let Some(was) = was.filter(|_| app.show.is_none()) {
                app.glide_from(was, true);
            }
            match app.show {
                None => app.record(&format!("mcp: {short}")),
                Some(_) => crate::run_log::say(app, &format!("mcp: {short}")),
            }
            draw |= !looks;
            let _ = a.answer.send(reply.line());
        }
        let over = !crate::show::plays(app);
        self.waits.retain(|w| {
            let done = over || now >= w.until;
            if done {
                let _ = w.answer.send(Reply::ok(crate::show::status(app)).line());
            }
            !done
        });
        // (a show that was asked for just now begins at the next round)
        let soon = (draw && app.theatre.asked.is_some()).then_some(now);
        (draw, self.waits.iter().map(|w| w.until).min().into_iter().chain(soon).min())
    }
}

/// one line: what the window is doing now
pub(crate) fn state_line(app: &App) -> String {
    let status = crate::show::status(app);
    if app.show.is_some() || app.theatre.asked.is_some() {
        return status.lines().take(2).filter(|l| !l.starts_with("the last steps")).collect::<Vec<_>>().join(". ");
    }
    let mut all = vec![];
    if app.building.is_some() {
        all.push(format!("a project is being built ({})", app.note.trim_start_matches("! ")));
    }
    for (open, what) in [(app.swin.open, "the settings window is open"), (app.theatre.news.is_some(), "the window \"What is new\" is open"), (app.popup.is_some(), "a list or a question is open"), (app.cline.open, "the command line is open")] {
        if open {
            all.push(String::from(what));
        }
    }
    if crate::panels::now(app).is_some() {
        all.push(app.open_words());
    }
    if app.typing_name() {
        all.push(String::from("letters go into a field"));
    }
    if all.is_empty() { String::from("nothing is open") } else { all.join("; ") }
}

/// one tool call, in whatever state the window is
pub(crate) fn answer(app: &mut App, name: &str, args: &J) -> Reply {
    match name {
        "cad_window" => return window(app, args),
        "cad_show" => return show(app, args.text("do").unwrap_or(""), args.text("file")),
        "cad_key" => return key(app, args),
        "cad_log" => return log(app, args),
        _ => {}
    }
    if let Some(on) = &app.show {
        let stands = crate::show::stands(app);
        let stage = format!("(this is the stage of the show {}, not your project)\n", on.scene.name);
        // the commands that say the same as cad_show and cad_log
        let words = args.text("commands").filter(|_| name == "cad_command").unwrap_or("").trim().to_string();
        if !words.contains('\n') {
            if let Some(rest) = words.strip_prefix("lesson ") {
                let (what, file) = lesson_words(rest);
                return show(app, &what, file.as_deref());
            }
            if words == "runlog" || words.starts_with("runlog ") {
                let was = std::mem::take(&mut app.note);
                let ok = crate::run_log::command(app, words.trim_start_matches("runlog"));
                let said = std::mem::replace(&mut app.note, was);
                return if ok { Reply::ok(said) } else { Reply::no(said) };
            }
        }
        return match name {
            "cad_help" => crate::mcp::call(app, name, args),
            "cad_state" => Reply::ok(stage + &crate::mcp::state(app)),
            "cad_measure" if args.text("of").is_none() || stands => {
                let was = app.note.clone();
                let mut r = crate::mcp::call(app, name, args);
                app.note = was;
                r.text = stage + &r.text;
                r
            }
            "cad_view" => model(app, args, &stage),
            _ => Reply::no(format!("{name}: not now, nothing was done: {}. cad_show do = stop goes back to your project; meanwhile cad_show, cad_window, cad_key, cad_log, cad_state, cad_view, cad_measure and cad_help answer", state_line(app))),
        };
    }
    if app.building.is_some() && name != "cad_help" {
        return Reply::no(format!("{name}: not now, nothing was done: {}. Ask again when it is built, or cad_key escape stops the building", state_line(app)));
    }
    // (`mcp::call` turns the view by its keys: an open field or the command line would take them as letters)
    if name == "cad_view" && (app.typing_name() || app.popup.is_some() || app.swin.open || app.theatre.news.is_some() || crate::panels::now(app).is_some()) {
        return model(app, args, "");
    }
    crate::mcp::call(app, name, args)
}

/// in the program without a window (`--mcp` alone): the tools for a window say so, the log is there
pub(crate) fn answer_alone(app: &mut App, name: &str, args: &J) -> Reply {
    match name {
        "cad_log" => log(app, args),
        "cad_window" | "cad_show" | "cad_key" => Reply::no(format!("{name}: no window of CADaster is open on this computer (or it does not listen: setting mcp.port); start the program and ask again. The other tools work without a window, on the project of the last session")),
        _ => crate::mcp::call(app, name, args),
    }
}

// ---------------------------------------------------------------- the tools

// start file "x.cdc", status ...: the word, and the file
fn lesson_words(rest: &str) -> (String, Option<String>) {
    let t = crate::pairs::tokens(rest);
    let file = t.iter().skip(1).find(|w| *w != "file").map(|f| f.trim_matches('"').to_string());
    (t.first().cloned().unwrap_or_default(), file)
}

/// the command `lesson start file "x.cdc" | status | stop | pause | go`
pub(crate) fn lesson(app: &mut App, rest: &str) -> bool {
    let (what, file) = lesson_words(rest);
    if app.show.is_some() && what != "status" {
        app.note = String::from("! lesson: a show does not start or stop a show");
        return false;
    }
    let r = show(app, &what, file.as_deref());
    app.note = if r.failed { format!("! {}", r.text) } else { r.text };
    !r.failed
}

fn show(app: &mut App, what: &str, file: Option<&str>) -> Reply {
    use crate::show::{close, paused, pause, plays, status};
    let playing = plays(app);
    match what {
        "status" => Reply::ok(status(app)),
        "start" => match file {
            None => Reply::no(String::from("cad_show start needs file: the .cdc of the lesson")),
            Some(f) => begin(app, f).map_or_else(Reply::no, Reply::ok),
        },
        "stop" => {
            if app.theatre.asked.take().is_some() {
                return Reply::ok(String::from("the show did not begin; your project is as it was"));
            }
            match app.show.is_some() {
                true => {
                    close(app);
                    Reply::ok(app.note.clone())
                }
                false => Reply::ok(format!("nothing to stop: {}", status(app))),
            }
        }
        "pause" | "go" if playing && app.show.is_some() => {
            if paused(app) != (what == "pause") {
                pause(app);
            }
            Reply::ok(status(app))
        }
        "pause" | "go" => Reply::no(format!("{what}: {}", status(app))),
        o => Reply::no(format!("{}: start (with file), status, wait, pause, go, stop", if o.is_empty() { String::from("say what to do") } else { format!("there is no {o}") })),
    }
}

fn begin(app: &mut App, file: &str) -> Result<String, String> {
    use crate::show::{close, is_show, plays, stands, status};
    if !app.theatre.window {
        return Err(String::from("no window is open: a show plays in the window (without one: cadaster --run \"theatre <file>\")"));
    }
    if plays(app) {
        return Err(format!("start: another show is not over: {}. stop ends it", status(app).lines().next().unwrap_or("")));
    }
    if stands(app) {
        close(app);
    }
    // as it is said, else beside the program or in its folder of shows
    let base = app.folder();
    let given = std::path::PathBuf::from(file.trim().trim_matches('"'));
    let places = [given.clone(), base.join(&given), base.join("shows").join(&given)];
    let path = places.iter().find(|p| p.is_file()).ok_or_else(|| format!("start: there is no file {}", given.display()))?;
    let path = std::path::absolute(path).map_err(|e| e.to_string())?;
    if !is_show(&path) {
        return Err(format!("start: {} is no show: that is a .cdc that uses ui:...", path.display()));
    }
    app.show_ask(&path);
    match app.note.strip_prefix("! ") {
        Some(e) => Err(e.to_string()),
        None => Ok(format!("the show {} begins{}. cad_show do = status or wait says how it goes", path.file_name().unwrap_or_default().to_string_lossy(), if app.building.is_some() { " when the project is built" } else { "" })),
    }
}

fn key(app: &mut App, args: &J) -> Reply {
    let words = match args.get("key") {
        Some(J::Str(s)) => s.clone(),
        Some(J::Num(n)) => crate::code::plain(*n),
        _ => return Reply::no(String::from("cad_key needs key: escape, enter, tab, space, f4, a letter ...")),
    };
    let (code, text, mut ctrl, mut shift) = match crate::person_key::named(&words) {
        Ok(k) => k,
        Err(e) => return Reply::no(e),
    };
    ctrl |= args.get("ctrl") == Some(&J::Bool(true));
    shift |= args.get("shift") == Some(&J::Bool(true));
    let before = app.note.clone();
    for _ in 0..args.num("times").unwrap_or(1.0).clamp(1.0, 50.0) as usize {
        if app.show.is_some() {
            crate::person_key::of_show(app, code);
            continue;
        }
        // (held for this key alone, as the window hears it)
        let was = (app.ctrl, app.shift, app.hold);
        (app.ctrl, app.shift) = (ctrl, shift);
        if !crate::person_key::clipboard(app, code) {
            crate::person_key::down(app, code, Some(&text).filter(|t| !t.is_empty() && !ctrl).map(String::as_str), false);
        }
        (app.ctrl, app.shift, app.hold) = was;
    }
    let said = if app.show.is_some() { String::new() } else { format!("{}\n", app.note) };
    Reply { failed: said.starts_with('!') && app.note != before, text: format!("key {words}: {said}now: {}", state_line(app)), picture: None }
}

fn log(app: &App, args: &J) -> Reply {
    let lines = args.num("lines").unwrap_or(gn!(window.log_lines)).clamp(1.0, 1000.0) as usize;
    match args.num("run").unwrap_or(0.0) {
        r if r >= 0.0 && r.fract() == 0.0 => crate::run_log::tail(app, r as usize, lines).map_or_else(Reply::no, Reply::ok),
        r => Reply::no(format!("run {r}: a whole number, 0 (this run) to 9")),
    }
}

// the window as it is drawn, and its numbers
fn window(app: &App, args: &J) -> Reply {
    let (w, h) = app.size;
    let mut text = format!("CADaster {}\n{}\ntitle: {}\nnow: {}", env!("CARGO_PKG_VERSION"), crate::run_log::window_words(app), app.window_title(), state_line(app));
    if !app.note.is_empty() {
        text += &format!("\nstatus line: {}", app.note);
    }
    if args.get("picture") == Some(&J::Bool(false)) {
        return Reply::ok(text);
    }
    let region = match args.get("region") {
        None | Some(J::Null) => [0, 0, w, h],
        Some(J::Arr(a)) if a.len() == 4 && a.iter().all(|v| matches!(v, J::Num(_))) => {
            let v = [0, 1, 2, 3].map(|k| if let J::Num(n) = a[k] { n.clamp(0.0, 1e6).round() as usize } else { 0 });
            let (x, y) = (v[0].min(w), v[1].min(h));
            [x, y, v[2].min(w - x), v[3].min(h - y)]
        }
        _ => return Reply::no(String::from("cad_window: region is [x, y, width, height] in pixels of the window")),
    };
    let [rx, ry, rw, rh] = region;
    if rw == 0 || rh == 0 {
        return Reply::no(format!("cad_window: there is nothing at this region: the window is {w} x {h}"));
    }
    let scale = args.num("scale").map_or((WIDE / rw as f64).min(1.0), |s| s.clamp(0.1, 4.0));
    // (not larger than `unpng` and most readers take)
    let scale = scale.min(4096.0 / rw as f64).min(4096.0 / rh as f64);
    let c = app.frame();
    let mut px = vec![0u32; c.w * c.h];
    crate::soft::paint(&c, &mut px);
    let (wide, high, rgb) = scaled(&px, c.w, region, scale);
    text += &format!("\npicture {wide} x {high}: x {rx} y {ry} width {rw} height {rh} of the window at scale {scale:.3}");
    Reply { text, picture: Some(picture_text(wide, high, &rgb)), failed: false }
}

// a part of a picture, smaller (each point is the mean of what it covers) or larger (points become squares): red green blue
fn scaled(px: &[u32], stride: usize, [x, y, w, h]: [usize; 4], scale: f64) -> (usize, usize, Vec<u8>) {
    let (wide, high) = (((w as f64 * scale).round() as usize).max(1), ((h as f64 * scale).round() as usize).max(1));
    // the pixels that a point covers, and how much of each
    let covers = |n: usize, of: usize, all: usize| -> Vec<(usize, f64)> {
        let (from, to) = (n as f64 * all as f64 / of as f64, (n + 1) as f64 * all as f64 / of as f64);
        if to - from <= 1.0 {
            return vec![((((from + to) / 2.0) as usize).min(all - 1), 1.0)];
        }
        (from as usize..(to.ceil() as usize).min(all)).map(|k| (k, (to.min(k as f64 + 1.0) - from.max(k as f64)).max(0.0))).collect()
    };
    let across: Vec<Vec<(usize, f64)>> = (0..wide).map(|n| covers(n, wide, w)).collect();
    let mut rgb = Vec::with_capacity(wide * high * 3);
    for row in 0..high {
        let down = covers(row, high, h);
        for col in &across {
            let (mut sum, mut of) = ([0.0; 3], 0.0);
            for &(j, a) in &down {
                for &(i, b) in col {
                    let p = px[(y + j) * stride + x + i];
                    for (k, s) in sum.iter_mut().enumerate() {
                        *s += a * b * f64::from((p >> (16 - 8 * k)) & 255);
                    }
                    of += a * b;
                }
            }
            rgb.extend(sum.map(|s| (s / of.max(1e-9)).round() as u8));
        }
    }
    (wide, high, rgb)
}

// cad_view while a show is in the window: nothing of the stage is changed by it, so no key is pressed as in `mcp::call`
fn model(app: &mut App, args: &J, stage: &str) -> Reply {
    use crate::app::Mode;
    let kept = (app.view.clone(), app.size, app.mode, app.fitted, app.fitting.clone(), app.note.clone(), std::mem::take(&mut app.glide));
    app.size = (960, 640);
    match args.text("view") {
        Some("corner") => app.corner(),
        Some("front") => {
            let f = app.sketch_frame();
            app.view.look_at(&f);
        }
        _ => {}
    }
    if args.get("fit") != Some(&J::Bool(false)) {
        app.mode = Mode::Model;
        app.fit();
        app.mode = kept.2;
    }
    let show = app.show.take();
    app.screen_now(&app.view, app.size);
    let c = app.frame();
    app.show = show;
    (app.view, app.size, app.mode, app.fitted, app.fitting, app.note, app.glide) = kept;
    let mut px = vec![0u32; c.w * c.h];
    crate::soft::paint(&c, &mut px);
    let (w, h, rgb) = scaled(&px, c.w, [0, 0, c.w, c.h], 1.0);
    Reply { text: format!("{stage}picture {w} x {h} pixels; {}", crate::mcp::state(app)), picture: Some(picture_text(w, h, &rgb)), failed: false }
}

#[cfg(test)]
#[path = "mcp_window_tests.rs"]
mod tests;
