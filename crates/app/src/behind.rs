// THE WHOLE PROOF RUNS BEHIND THE WINDOW (0.0.90). After a cut only what it made is proved (setting boolean.proof near), and the person goes on at once. With a
// window the whole body is proved then in a thread, while everything else goes on. When it passes nothing is said. When it does not the part is
// marked in the tree and the status line says what is wrong, where, and which step was the last; nothing is undone.
//
//   one thread at a time, and at most one body per part waits: a part that was changed again takes the place of its older body in the
//   queue, and a proof of a body that no part has any more is told to stop. A proof reads a copy of the body: nothing has to be locked, and
//   the project may change as it likes (another way than building.rs, where the thread makes the project and the window waits for it).
//
// The answers are kept with their bodies (`known`): an export asks them first (combining.rs `unproved`), and waits for the thread when it
// proves that very body. Without a window (--run, tests, --mcp) nothing runs behind; the command `prove [row X]` proves at once everywhere.
use crate::app::App;
use crate::project::{Kind, Project};
use cadaster_kernel::{self as kernel, Body, Unsound};
use std::cell::RefCell;
use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// the starting value of time.behind_look (for tests)
#[allow(dead_code)]
const LOOK: Duration = Duration::from_millis(crate::gui_numbers::default::time::behind_look as u64);

/// how often the window looks whether a proof is over
/// answers that are kept
const KEPT: usize = 16;

/// what the whole proof said of a body; None: it is sound
type Said = Option<Unsound>;

thread_local! {
    static KNOWN: RefCell<Vec<(Arc<Body>, Said)>> = const { RefCell::new(vec![]) };
}

/// what is known of this body
pub(crate) fn known(b: &Body) -> Option<Said> {
    KNOWN.with_borrow(|l| l.iter().find(|x| *x.0 == *b).map(|x| x.1.clone()))
}

fn keep(b: Arc<Body>, said: Said) {
    KNOWN.with_borrow_mut(|l| {
        l.retain(|x| *x.0 != *b);
        l.insert(0, (b, said));
        l.truncate(KEPT);
    });
}

/// the whole proof of a body, now, unless it is known
pub(crate) fn proved(b: &Body) -> Said {
    known(b).unwrap_or_else(|| {
        let said = crate::times::of("whole proof", || kernel::proved_whole_unless(b, &|| false)).and_then(Result::err);
        keep(Arc::new(b.clone()), said.clone());
        said
    })
}

/// "an edge leaves its face, near 12 3 40" (in the coordinates of the part)
pub(crate) fn words(u: &Unsound, p: &crate::model::Part) -> String {
    let at = u.at.map(|q| p.base.at(q[0], q[1], q[2]).map(crate::doc::short).join(" "));
    format!("{}{}", u.stop.text, at.map_or(String::new(), |a| format!(", near {a}")))
}

/// a proof that runs
struct Run {
    part: String,
    body: Arc<Body>,
    stop: Arc<AtomicBool>,
    #[allow(clippy::type_complexity)]
    said: Arc<Mutex<Option<Option<Said>>>>,
    thread: std::thread::JoinHandle<()>,
}

/// what goes on behind the window
#[derive(Default)]
pub(crate) struct Behind {
    /// the project as it was looked at last
    seen: Option<u64>,
    waits: VecDeque<(String, Arc<Body>)>,
    run: Option<Run>,
    /// the parts whose body is not sound
    pub bad: Vec<String>,
    #[cfg(test)]
    pub begun: usize,
}

/// is this a part that was cut, joined or crossed by other bodies: only what each of them made was proved then
pub(crate) fn wants_proof(d: &crate::doc::Doc) -> Option<&crate::model::Part> {
    d.part.as_ref().filter(|_| (!d.combined.is_empty() || d.has_applied()) && d.body_count() == 1)
}

fn state(p: &Project) -> u64 {
    p.recipe().iter().fold(p.recipe().len() as u64, |h, l| (h ^ crate::inner::checksum(l.as_bytes())).wrapping_mul(0x100_0000_01b3))
}

impl Behind {
    /// how many proofs run and wait
    #[cfg(test)]
    pub(crate) fn open(&self) -> usize {
        usize::from(self.run.is_some()) + self.waits.len()
    }

    /// looks at the project anew though no line was run
    #[cfg(test)]
    pub(crate) fn look_again(&mut self) {
        self.seen = None;
    }

    fn begin(&mut self) {
        let Some((part, body)) = self.waits.pop_front() else { return };
        let (stop, said) = (Arc::new(AtomicBool::new(false)), Arc::new(Mutex::new(None)));
        let (b, s, out) = (body.clone(), stop.clone(), said.clone());
        let work = move || {
            let answer = kernel::proved_whole_unless(&b, &|| s.load(Ordering::Acquire)).map(Result::err);
            *out.lock().unwrap_or_else(|e| e.into_inner()) = Some(answer);
        };
        // (no thread to be had: the export proves it)
        if let Ok(thread) = std::thread::Builder::new().name(String::from("proof")).stack_size(64 << 20).spawn(work) {
            self.run = Some(Run { part, body, stop, said, thread });
            #[cfg(test)]
            {
                self.begun += 1;
            }
        }
    }

    /// takes the answer of the thread when it is over (`wait`: until it is)
    fn end(&mut self, wait: bool) -> bool {
        if !self.run.as_ref().is_some_and(|r| wait || r.thread.is_finished()) {
            return false;
        }
        let Some(r) = self.run.take() else { return false };
        let _ = r.thread.join();
        let said = r.said.lock().unwrap_or_else(|e| e.into_inner()).take();
        // (nothing in it: it was told to stop, or the thread broke off; an export asks once more)
        if let Some(Some(s)) = said {
            keep(r.body, s);
        }
        true
    }
}

fn on(app: &App) -> bool {
    app.builds_beside && app.set.s("boolean.proof_behind").trim() != "off" && app.set.s("boolean.proof").trim() != "whole"
}

/// called whenever the window is about to sleep: whether to draw again, and when to look again
pub(crate) fn tick(app: &mut App) -> (bool, Option<Instant>) {
    let next = |app: &App| app.behind.run.as_ref().map(|_| Instant::now() + Duration::from_millis(gn!(time.behind_look, u64)));
    // (what is shown while a project is built is a picture)
    if app.building.is_some() {
        return (false, next(app));
    }
    let ended = app.behind.end(false);
    if !on(app) {
        let had = !app.behind.bad.is_empty();
        if let Some(r) = &app.behind.run {
            r.stop.store(true, Ordering::Release);
        }
        app.behind.waits.clear();
        (app.behind.bad, app.behind.seen) = (vec![], None);
        return (had, next(app));
    }
    let now = state(&app.project);
    let mut drawn = false;
    if ended || app.behind.seen != Some(now) {
        app.behind.seen = Some(now);
        drawn = look(app);
    }
    if app.behind.run.is_none() {
        app.behind.begin();
    }
    (drawn, next(app))
}

// which parts are known, which must be proved. true: a mark in the tree changed
fn look(app: &mut App) -> bool {
    let (mut bad, mut waits, mut news) = (vec![], VecDeque::new(), None);
    let mut runs_for_nothing = true;
    for n in &app.project.nodes {
        let Kind::Part(d) = &n.kind else { continue };
        let Some(p) = wants_proof(d) else { continue };
        match known(&p.solid) {
            Some(None) => {}
            Some(Some(u)) => {
                if !app.behind.bad.contains(&n.name) {
                    let last = d.combined.last().map(|c| format!("the live cut by {}", c.1)).or_else(|| { let (s, _) = d.sketches(); s.last().map(|l| format!("step {}: {l}", s.len())) }).unwrap_or_default();
                    news = Some(format!("! {} is not sound: {} (the last step: {last}). Nothing was changed: undo takes the step back; no STEP or STL of it is written", n.name, words(&u, p)));
                }
                bad.push(n.name.clone());
            }
            None if app.behind.run.as_ref().is_some_and(|r| *r.body == p.solid && !r.stop.load(Ordering::Acquire)) => runs_for_nothing = false,
            None => {
                // (a body that waits already keeps its place)
                let same = app.behind.waits.iter().find(|w| *w.1 == p.solid).map(|w| w.1.clone());
                waits.push_back((n.name.clone(), same.unwrap_or_else(|| Arc::new(p.solid.clone()))));
            }
        }
    }
    if let Some(r) = app.behind.run.as_ref().filter(|_| runs_for_nothing) {
        r.stop.store(true, Ordering::Release);
    }
    let changed = bad != app.behind.bad;
    (app.behind.bad, app.behind.waits) = (bad, waits);
    if let Some(n) = news {
        app.note = n;
        app.record("the whole proof behind the window");
        return true;
    }
    changed
}

/// an export is about to ask: a proof that runs for one of the bodies of the project is waited for, not begun a second time
pub(crate) fn settle(app: &mut App) {
    let of_now = |b: &Body| app.project.nodes.iter().filter_map(|n| n.kind.part()).filter_map(wants_proof).any(|p| p.solid == *b);
    if app.behind.run.as_ref().is_some_and(|r| !r.stop.load(Ordering::Acquire) && of_now(&r.body)) {
        app.behind.end(true);
    }
}

/// `prove [row X] ...`: the whole proof on request; without a row of every part. It changes nothing and is not logged. None: another command
pub(crate) fn command(app: &mut App, cmd: &str) -> Option<bool> {
    let w = crate::pairs::tokens(cmd);
    if w.first().map(String::as_str) != Some("prove") {
        return None;
    }
    let said = asked(app, &w[1..]);
    let ok = said.is_ok();
    app.note = said.unwrap_or_else(|e| format!("! {e}"));
    Some(ok)
}

fn asked(app: &mut App, w: &[String]) -> Result<String, String> {
    let rows: Vec<usize> = match w {
        [] => (0..app.project.nodes.len()).filter(|&i| matches!(&app.project.nodes[i].kind, Kind::Part(d) if d.part.is_some())).collect(),
        [row, names @ ..] if row == "row" && !names.is_empty() => names.iter().map(|n| app.project.find(n.trim_matches('"')).map(|i| app.project.owner(i))).collect::<Result<_, _>>()?,
        _ => return Err(String::from("prove: the whole proof of a body: every face and edge measured, two closed meshes, the volume. It is: prove   or   prove row \"Plate.1\"   (all parts when row is left out)")),
    };
    settle(app);
    let (mut good, mut bad) = (0, vec![]);
    for i in rows {
        let Some((name, p)) = app.project.nodes[i].kind.part().and_then(|d| Some((app.project.nodes[i].name.clone(), d.part.as_ref()?))) else {
            return Err(format!("prove: {} has no body", app.project.nodes[i].name));
        };
        match proved(&p.solid) {
            None => good += 1,
            Some(u) => bad.push(format!("{name} is not sound: {}", words(&u, p))),
        }
    }
    app.behind.seen = None;
    match bad.is_empty() {
        true if good == 0 => Err(String::from("prove: there is no body")),
        true => Ok(format!("proved as a whole: {good} {}, sound", if good == 1 { "body" } else { "bodies" })),
        false => Err(bad.join("; ")),
    }
}

#[cfg(test)]
#[path = "behind_tests.rs"]
mod tests;
