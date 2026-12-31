// THE VIEW THAT GLIDES. A change of the view may take a time: `app.view` is always what is SHOWN (painting, picking and catching read it)
// and goes to a GOAL, quick at first with a soft landing: the wheel (view.zoom_seconds), and
// what the program itself changes (view.glide_seconds): a sketch that is looked at, a side view, the corner, fit. The second is found by comparing the view before and after a key, a click or a command
// (`glide_ends`, `glide_from`). A drag of the mouse and the arrow keys are at once.
//
//   who glides   the hand in a window (the wheel of the mouse), and a script that said `anim window on`. Everything else, and `shot`,
//                are at the goal at once
//   clock        the wheel of the mouse: the clock of the machine; a script: only `tick <seconds>`; a show: its own clock (show.rs),
//                which also pauses and goes at its pace
//   ends         at its goal before a press of a mouse button or of a key. It is dropped, the view staying as it is, when something else
//                has changed the view (fit, a side view)
use crate::app::App;
use crate::view::View;
use std::time::{Duration, Instant};

#[derive(Default)]
pub(crate) struct Glide {
    /// set while the window handles the wheel of the mouse itself
    pub(crate) hand: bool,
    /// `anim window on`: the wheel of a script glides too, and `tick` moves it
    scripted: bool,
    run: Option<Run>,
}

struct Run {
    /// the view at a part of the way, 0..1, eased already
    path: Box<dyn Fn(f64) -> View>,
    goal: View,
    /// what was put into app.view last, and the size of the window then
    shown: View,
    size: (usize, usize),
    seconds: f64,
    passed: f64,
    /// the moment `passed` belongs to; None: the clock of a script
    since: Option<Instant>,
    /// when the next picture is due
    due: Option<Instant>,
}

fn same(a: &View, b: &View) -> bool {
    a.zoom == b.zoom && a.middle == b.middle && a.shift == b.shift && a.turn == b.turn && a.span == b.span
}

/// the view goes along `path` (part of the way 0..1 -> view; 0 = the view as it is now) within so many seconds. It is at the end at
/// once when the time is 0 or when nobody watches. A way that runs already is replaced, from where the view is
pub(crate) fn start(app: &mut App, seconds: f64, path: impl Fn(f64) -> View + 'static) {
    let goal = path(1.0);
    app.glide.run = None;
    let watched = app.glide.hand || app.glide.scripted;
    if seconds <= 0.0 || !watched || same(&goal, &app.view) {
        app.view = goal;
        return;
    }
    let since = app.glide.hand.then(Instant::now);
    app.glide.run = Some(Run { path: Box::new(path), goal, shown: app.view.clone(), size: app.size, seconds, passed: 0.0, since, due: None });
}

/// is a view on its way
pub(crate) fn runs(app: &App) -> bool {
    app.glide.run.as_ref().is_some_and(|r| same(&app.view, &r.shown))
}

/// the view as it will be: the goal of one that is on its way
pub(crate) fn goal(app: &App) -> &crate::view::View {
    app.glide.run.as_ref().filter(|r| same(&app.view, &r.shown)).map_or(&app.view, |r| &r.goal)
}

/// the view is at its goal at once. true: it was on its way, a new picture is needed
pub(crate) fn finish(app: &mut App) -> bool {
    match app.glide.run.take() {
        Some(r) if same(&app.view, &r.shown) => {
            app.view = r.goal;
            true
        }
        _ => false,
    }
}

/// so many seconds further (tick, and the clock of a show)
pub(crate) fn advance(app: &mut App, seconds: f64) {
    let Some(r) = &mut app.glide.run else { return };
    if !same(&app.view, &r.shown) {
        app.glide.run = None;
        return;
    }
    r.passed += seconds;
    // (the path was made for the size the window had; a sum of ticks may be a last bit short of the whole)
    if app.size != r.size || r.passed >= r.seconds * (1.0 - 4.0 * f64::EPSILON) {
        finish(app);
        return;
    }
    let left = 1.0 - r.passed / r.seconds;
    app.view = (r.path)(1.0 - left * left * left);
    r.shown = app.view.clone();
}

// up to this moment, when the clock of the machine counts
fn catch_up(app: &mut App, now: Instant) {
    let Some(r) = &mut app.glide.run else { return };
    let Some(since) = r.since else { return };
    r.since = Some(now);
    advance(app, now.saturating_duration_since(since).as_secs_f64());
}

/// the window is about to sleep: must it draw now, and when must it wake up (None: only when something happens, as without a glide)
pub(crate) fn wake(app: &mut App, now: Instant) -> (bool, Option<Instant>) {
    match &app.glide.run {
        // (a script's clock: there is nothing to wait for)
        None | Some(Run { since: None, .. }) => return (false, None),
        Some(Run { due: Some(t), .. }) if now < *t => return (false, Some(*t)),
        Some(_) => {}
    }
    catch_up(app, now);
    // (no finer meshes for the sizes on the way: screen.rs waits for a rest)
    app.screen_touched();
    let due = app.glide.run.as_mut().map(|r| {
        let t = now + Duration::from_millis(gn!(time.glide_frame, u64));
        r.due = Some(t);
        t
    });
    (true, due)
}

/// the wheel zooms by a factor towards the cursor (None: towards the middle). Notches that come on the way add up at the goal; the
/// place under the cursor, as it is SHOWN when the notch comes, stays under it all the way
pub(crate) fn wheel(app: &mut App, factor: f64, cursor: Option<(f64, f64)>) {
    catch_up(app, Instant::now());
    let limits = app.limits();
    let (w, h) = app.size;
    let goal = app.glide.run.as_ref().filter(|r| same(&app.view, &r.shown)).map_or(app.view.zoom, |r| r.goal.zoom);
    let to = (goal * factor).clamp(limits.0, limits.1);
    let from = app.view.clone();
    // (the step of a drag of Move follows the zoom at once)
    let seconds = if app.mv.drag { 0.0 } else { app.set.n("view.zoom_seconds") };
    start(app, seconds, move |part| {
        let mut v = from.clone();
        // (equal steps of the part are equal factors of the zoom)
        let zoom = if part >= 1.0 { to } else { from.zoom * (to / from.zoom).powf(part) };
        v.zoom_to(zoom, cursor, w, h);
        v
    });
    if app.mv.drag {
        app.move_drag(app.mouse_at());
    }
}

/// the view of a show glides on the clock of the show, as after `anim window on`: the show moves it (`advance`)
pub(crate) fn on_show_clock(app: &mut App) {
    app.glide.scripted = true;
}

/// and on the window's clock again: the last picture of a show is turned by the person
pub(crate) fn on_window_clock(app: &mut App) {
    finish(app);
    app.glide.scripted = false;
}

/// tick <seconds>: the clock of a gliding view goes on (scripts and tests)
pub(crate) fn tick(app: &mut App, seconds: f64) {
    if !(seconds >= 0.0) {
        app.note = String::from("! tick takes seconds, 0 or more, such as tick 0.1");
        return;
    }
    advance(app, seconds);
    app.note = match &app.glide.run {
        Some(r) => format!("the view is on its way, zoom {:.4} of {:.4}", app.view.zoom, r.goal.zoom),
        None => format!("the view stands, zoom {:.4}", app.view.zoom),
    };
}

/// anim window on|off is for the gliding view as for the unfolding; the other words of anim are the unfolding's
pub(crate) fn anim(app: &mut App, w: &[&str]) -> Result<(), String> {
    let ["anim", "window", v @ ("on" | "off")] = w else {
        return crate::addons::sheet::unfold_play::script(app, w);
    };
    let on = *v == "on";
    if !on {
        finish(app);
    }
    (app.glide.scripted, app.unfold.live) = (on, on);
    app.note = format!("animations play as {} a window", if on { "in" } else { "without" });
    Ok(())
}

/// a picture by a command shows the goal; a script that plays animations sees the way
pub(crate) fn before_picture(app: &mut App) {
    if !app.glide.scripted {
        finish(app);
    }
}

type Turn = [[f64; 3]; 3];

// the part e of the shortest turn from a to b. None: one of them is a mirror image of the other
fn turned(a: &Turn, b: &Turn, e: f64) -> Option<Turn> {
    // what takes a to b
    let r: Turn = [0, 1, 2].map(|i| [0, 1, 2].map(|j| (0..3).map(|k| b[i][k] * a[j][k]).sum()));
    let det = r[0][0] * (r[1][1] * r[2][2] - r[1][2] * r[2][1]) - r[0][1] * (r[1][0] * r[2][2] - r[1][2] * r[2][0]) + r[0][2] * (r[1][0] * r[2][1] - r[1][1] * r[2][0]);
    if det < 0.0 {
        return None;
    }
    // as four numbers: one for the angle, three for the axis (the largest of them is found first)
    let trace = r[0][0] + r[1][1] + r[2][2];
    let k = (0..3).fold(0, |k, i| if r[i][i] > r[k][k] { i } else { k });
    let q = if trace > r[k][k] {
        [1.0 + trace, r[2][1] - r[1][2], r[0][2] - r[2][0], r[1][0] - r[0][1]]
    } else {
        let (i, j) = ((k + 1) % 3, (k + 2) % 3);
        let mut q = [r[j][i] - r[i][j], 0.0, 0.0, 0.0];
        q[1 + k] = 1.0 + r[k][k] - r[i][i] - r[j][j];
        q[1 + i] = r[i][k] + r[k][i];
        q[1 + j] = r[j][k] + r[k][j];
        q
    };
    let q = if q[0] < 0.0 { q.map(|v| 0.0 - v) } else { q };
    let side = (q[1] * q[1] + q[2] * q[2] + q[3] * q[3]).sqrt();
    if side <= num!(guard.division.window) * q[0] {
        return Some(*b);
    }
    let n = [q[1] / side, q[2] / side, q[3] / side];
    let (s, c) = (2.0 * side.atan2(q[0]) * e).sin_cos();
    let m: Turn = [
        [c + n[0] * n[0] * (1.0 - c), n[0] * n[1] * (1.0 - c) - n[2] * s, n[0] * n[2] * (1.0 - c) + n[1] * s],
        [n[1] * n[0] * (1.0 - c) + n[2] * s, c + n[1] * n[1] * (1.0 - c), n[1] * n[2] * (1.0 - c) - n[0] * s],
        [n[2] * n[0] * (1.0 - c) - n[1] * s, n[2] * n[1] * (1.0 - c) + n[0] * s, c + n[2] * n[2] * (1.0 - c)],
    ];
    Some([0, 1, 2].map(|i| [0, 1, 2].map(|j| (0..3).map(|k| m[i][k] * a[k][j]).sum())))
}

/// the view at the part e (0 to 1) of the way from a to b: the shortest turn, the zoom by equal factors
pub(crate) fn between(a: &View, b: &View, e: f64) -> View {
    if e >= 1.0 {
        return b.clone();
    }
    let mix = |p: f64, q: f64| p + (q - p) * e;
    View {
        turn: turned(&a.turn, &b.turn, e).unwrap_or(b.turn),
        zoom: a.zoom * (b.zoom / a.zoom).powf(e),
        middle: [0, 1, 2].map(|k| mix(a.middle[k], b.middle[k])),
        shift: [0, 1].map(|k| mix(a.shift[k], b.shift[k])),
        span: mix(a.span, b.span),
    }
}

/// a script that said `anim window on`: the view before a command that may put it elsewhere. The hands of a script on the view (the
/// wheel, a drag) and what only looks are not among them
pub(crate) fn before_command(app: &mut App, cmd: &str) -> Option<View> {
    let word = cmd.split_whitespace().next().unwrap_or("");
    let looks = matches!(word, "wheel" | "tick" | "anim" | "shot" | "size" | "move" | "drag" | "rdrag" | "mdrag" | "log");
    (app.glide.scripted && !looks).then(|| app.glide_ends())
}

impl App {
    /// a key, a click or a command begins: a way that runs is at its goal. The view as it is now, for `glide_from`
    pub(crate) fn glide_ends(&mut self) -> View {
        finish(self);
        self.view.clone()
    }

    /// ... and is done: when it put the view elsewhere, the view goes there from where it was (view.glide_seconds). So nothing that
    /// changes the view has to know of this. `hand`: in the window, by the clock of the machine; else a script with `anim window on`
    pub(crate) fn glide_from(&mut self, was: View, hand: bool) {
        // (what was done may have opened or closed a panel: an untouched Fit is made again, and the view glides there)
        self.area_follows();
        if self.glide.run.is_some() || same(&was, &self.view) {
            return;
        }
        let goal = std::mem::replace(&mut self.view, was.clone());
        let seconds = self.set.n("view.glide_seconds");
        let before = std::mem::replace(&mut self.glide.hand, hand);
        start(self, seconds, move |part| between(&was, &goal, part));
        self.glide.hand = before;
    }

    /// turns the view by degrees (the arrow keys)
    pub fn turn(&mut self, right: f64, down: f64) {
        finish(self);
        self.view.drag(right.to_radians(), down.to_radians());
    }
}

#[cfg(test)]
#[path = "glide_tests.rs"]
mod tests;
