//! The calls of `ui`: what they mean, where the place is that is named, and what is done there, as a row of small acts. The
//! program does at the cursor what a click there does (`press`, `release`, `wheel`, `key`, `text`): no click of the system.
use super::{Flash, Seen, Show, Spot, Words};
use crate::app::App;
use crate::finder::{seek, Place, Seek};
use mlua::{Table, Value};
use std::collections::VecDeque;

#[path = "show_turn.rs"]
mod turn;
#[path = "show_already.rs"]
pub(super) mod already;

/// the calls there are
const CALLS: &[&str] = &["tab", "press", "move", "click", "hold", "release", "drag", "wheel", "type", "key", "wait", "say", "pace", "code", "turn", "window", "expect_refusal", "made_for"];

/// one small thing of a call
pub(crate) enum Act {
    /// is what the acts behind this one ask for there already (show_already.rs): then so many of them are left out
    Asks(Place, Option<String>, usize),
    /// find the place (the screen may have changed since the call), then glide there and do what follows
    Go(Target),
    Glide { from: [f64; 2], to: [f64; 2], long: f64 },
    /// the thing under the cursor is drawn pressed
    Lit([f64; 4]),
    Down(&'static str),
    Up(&'static str),
    /// the button that is held goes up
    LetGo,
    Double,
    Wheel(f64),
    Letter(char),
    Key(char, String),
    /// a button of the program is pressed (its key): not a letter of a field
    Button(char),
    Arrow(f64, f64),
    Say(Words),
    Pace(f64),
    Code(Seen),
    /// the last target was a point of the model: something must be there to be clicked
    There([f64; 3]),
    /// the view is turned straight at the open sketch
    Straight,
    /// the next step of the lesson must be refused
    Wanted,
    /// a frame is dragged round these rows of the tree with this button
    Frame(Vec<String>, &'static str),
    /// a point of the sketch is taken as it is, not to the grid
    Hold(bool),
    /// Shift and Ctrl are held down, or let go: `ui:click{ ..., shift = true }`
    Keys(bool, bool),
    Wait(f64),
    /// the turning button goes down, and the view is turned by so many degrees (show_turn.rs)
    TurnDown(f64, f64),
    Turning(Box<turn::Turning>),
}

impl Act {
    /// a press or a key: what it does to the view glides (glide.rs)
    pub(super) fn presses(&self) -> bool {
        matches!(self, Act::Up(_) | Act::LetGo | Act::Double | Act::Letter(_) | Act::Key(..) | Act::Button(_))
    }
}

/// what a press at a place is for
#[derive(Clone)]
pub(crate) enum Target {
    /// only the cursor goes there
    Stay(Place),
    Click(Place, &'static str, bool),
}

fn number(v: &Value) -> Option<f64> {
    match v {
        Value::Integer(i) => Some(*i as f64),
        Value::Number(f) => Some(*f),
        _ => None,
    }
    .filter(|f| f.is_finite())
}

fn word(v: &Value) -> Option<String> {
    v.as_string().map(|s| s.to_string_lossy())
}

fn field(t: &Table, k: &str) -> Value {
    t.raw_get(k).unwrap_or(Value::Nil)
}

fn text_field(t: &Table, k: &str) -> Result<Option<String>, String> {
    match field(t, k) {
        Value::Nil => Ok(None),
        v => word(&v).map(Some).ok_or_else(|| format!("ui: {k} is a word in quotes")),
    }
}

// {1, 2} or {u = 1, v = 2}
fn numbers<const N: usize>(v: &Value, names: [&str; N]) -> Result<[f64; N], String> {
    let want = || format!("ui: here stands {{{}}}", names.join(", "));
    let Value::Table(t) = v else { return Err(want()) };
    let mut out = [0.0; N];
    for (k, o) in out.iter_mut().enumerate() {
        let v = match field(t, names[k]) {
            Value::Nil => t.raw_get(k + 1).unwrap_or(Value::Nil),
            v => v,
        };
        *o = number(&v).ok_or_else(want)?;
    }
    Ok(out)
}

/// the place a table names; None: it names none
fn place(v: &Value) -> Result<Option<Place>, String> {
    let t = match v {
        Value::Table(t) => t,
        _ => return Ok(None),
    };
    let (tab, group) = (text_field(t, "tab")?, text_field(t, "group")?);
    let line = text_field(t, "line")?;
    let part = text_field(t, "part")?;
    let numbered = |k: &str| -> Result<Option<usize>, String> {
        match field(t, k) {
            Value::Nil => Ok(None),
            v => number(&v).filter(|n| *n >= 0.0 && n.fract() == 0.0).map(|n| Some(n as usize)).ok_or_else(|| format!("ui: {k} is a whole number, as the program lists them")),
        }
    };
    Ok(Some(if let Some(n) = numbered("face")? {
        Place::Face(n as u32, part)
    } else if let Some(n) = numbered("edge")? {
        Place::Edge(n as u32, part)
    } else if let Some(h) = text_field(t, "handle")? {
        Place::Handle(h)
    } else if let Some(label) = text_field(t, "button")? {
        Place::Button { tab, group, label }
    } else if let Some(l) = line {
        Place::Line(l)
    } else if let Some(f) = text_field(t, "field")? {
        Place::Field(f)
    } else if let Some(r) = text_field(t, "row")? {
        Place::Row(r)
    } else if !field(t, "at").is_nil() {
        let [u, v] = numbers(&field(t, "at"), ["u", "v"])?;
        Place::Sketch(u, v)
    } else if !field(t, "point").is_nil() {
        Place::Point(numbers(&field(t, "point"), ["x", "y", "z"])?)
    } else if !field(t, "screen").is_nil() {
        let [x, y] = numbers(&field(t, "screen"), ["x", "y"])?;
        Place::Screen(x, y)
    } else if field(t, "empty").as_boolean() == Some(true) {
        Place::Empty
    } else if field(t, "view").as_boolean() == Some(true) {
        Place::View
    } else if let Some(t) = tab {
        Place::Tab(t)
    } else {
        return Ok(None);
    }))
}

fn mouse(v: &Value) -> Result<&'static str, String> {
    let name = match v {
        Value::Table(t) => text_field(t, "mouse")?,
        _ => None,
    };
    match name.as_deref() {
        None | Some("left") => Ok("left"),
        Some("middle") => Ok("middle"),
        Some("right") => Ok("right"),
        Some(o) => Err(format!("ui: mouse is left, middle or right, not {o}")),
    }
}

// is the key held that takes a point as it is (setting mouse.no_snap_while_held)
fn holds(app: &App) -> bool {
    match app.set.s("mouse.no_snap_while_held") {
        "alt" => false,
        "shift" => app.shift,
        _ => app.ctrl,
    }
}

// glide, press, let go: what every click is
fn click_acts(button: &'static str, double: bool, lit: Option<[f64; 4]>) -> Vec<Act> {
    let mut v: Vec<Act> = lit.map(Act::Lit).into_iter().collect();
    v.push(Act::Wait(gn!(show.before_press)));
    if double {
        v.push(Act::Double);
    } else {
        v.extend([Act::Down(button), Act::Wait(gn!(show.press_seconds)), Act::Up(button)]);
    }
    v.push(Act::Wait(gn!(show.after_press)));
    v
}

/// what a call of `ui` is made of
pub(super) fn acts(app: &App, name: &str, a: &Value) -> Result<VecDeque<Act>, String> {
    let mut v: Vec<Act> = vec![];
    let need = |what: &str| format!("ui:{name}: {what}");
    // the mouse words take `shift = true` and `ctrl = true`: the keys are held while the mouse does its work
    let held = |k: &str| matches!(name, "click" | "move" | "drag") && matches!(a, Value::Table(t) if field(t, k).as_boolean() == Some(true));
    let keys = (held("shift"), held("ctrl"));
    if keys != (false, false) {
        v.push(Act::Keys(keys.0, keys.1));
    }
    match name {
        "tab" => {
            let tab = word(a).or_else(|| match a {
                Value::Table(t) => word(&field(t, "name")),
                _ => None,
            });
            let at = Place::Tab(tab.ok_or_else(|| need("ui:tab(\"Modeling\")"))?);
            v.extend([Act::Asks(at.clone(), None, 1), Act::Go(Target::Click(at, "left", false))]);
        }
        "press" => {
            let usage = || need("ui:press(\"Rectangle\"), ui:press(\"Modeling | Draw | Rectangle\") or ui:press{button = \"Remove\", line = \"Hole\"}");
            let (at, line) = match word(a) {
                Some(named) => crate::finder::button(&named),
                None => (
                    place(a)?.ok_or_else(usage)?,
                    match a {
                        Value::Table(t) => text_field(t, "line")?,
                        _ => None,
                    },
                ),
            };
            let button = mouse(a)?;
            match (at, line) {
                (Place::Button { tab, group, label }, Some(line)) => {
                    if button == "left" {
                        v.push(Act::Asks(Place::Button { tab: tab.clone(), group: group.clone(), label: label.clone() }, Some(line.clone()), 2));
                    }
                    v.push(Act::Go(Target::Click(Place::Arrow { tab, group, label }, button, false)));
                    v.push(Act::Go(Target::Click(Place::Line(line), "left", false)));
                }
                (at, _) => {
                    if button == "left" {
                        v.push(Act::Asks(at.clone(), None, 1));
                    }
                    v.push(Act::Go(Target::Click(at, button, false)));
                }
            }
        }
        "move" => v.push(Act::Go(Target::Stay(place(a)?.ok_or_else(|| need("ui:move{at = {0, 0}}, {button = ...}, {field = ...}, {row = ...}, {point = {x, y, z}}"))?))),
        "click" => {
            let double = matches!(a, Value::Table(t) if field(t, "double").as_boolean() == Some(true));
            let button = mouse(a)?;
            match place(a)? {
                Some(at) => {
                    let sketch = matches!(at, Place::Sketch(..));
                    if matches!(at, Place::Tab(_) | Place::Button { .. }) && button == "left" && !double && keys == (false, false) {
                        v.push(Act::Asks(at.clone(), None, 3));
                    }
                    v.push(Act::Hold(sketch));
                    v.push(Act::Go(Target::Click(at, button, double)));
                    v.push(Act::Hold(false));
                }
                // where the cursor is
                None => v.extend(click_acts(button, double, None)),
            }
        }
        // a button stays down until ui:release: between them the cursor moves
        "hold" => {
            let button = mouse(a)?;
            if let Some(at) = place(a)? {
                v.extend([Act::Hold(matches!(at, Place::Sketch(..))), Act::Go(Target::Stay(at))]);
            }
            v.extend([Act::Wait(gn!(show.before_press)), Act::Down(button), Act::Wait(gn!(show.after_press))]);
        }
        "release" => {
            if let Some(at) = place(a)? {
                v.extend([Act::Hold(matches!(at, Place::Sketch(..))), Act::Go(Target::Stay(at))]);
            }
            v.extend([Act::LetGo, Act::Hold(false), Act::Wait(gn!(show.after_press))]);
        }
        "drag" if matches!(a, Value::Table(t) if !field(t, "frame").is_nil()) => {
            let want = || need("ui:drag{ frame = {\"Part.1\", \"Part.2\"} }: the rows of the parts the frame takes");
            let Value::Table(t) = a else { return Err(want()) };
            let Value::Table(rows) = field(t, "frame") else { return Err(want()) };
            let rows: Vec<String> = rows.sequence_values::<String>().collect::<Result<_, _>>().map_err(|_| want())?;
            v.push(Act::Frame(rows, mouse(a)?));
        }
        "drag" => {
            let want = || need("ui:drag{from = {at = {0, 0}}, to = {at = {10, 0}}, mouse = \"middle\"}");
            let Value::Table(t) = a else { return Err(want()) };
            let (from, to) = (place(&field(t, "from"))?.ok_or_else(want)?, place(&field(t, "to"))?.ok_or_else(want)?);
            let button = mouse(a)?;
            v.extend([Act::Hold(matches!(from, Place::Sketch(..))), Act::Go(Target::Stay(from)), Act::Wait(gn!(show.before_press)), Act::Down(button)]);
            v.extend([Act::Hold(matches!(to, Place::Sketch(..))), Act::Go(Target::Stay(to)), Act::Up(button), Act::Hold(false), Act::Wait(gn!(show.after_press))]);
        }
        "wheel" => {
            let turns = number(a).or_else(|| match a {
                Value::Table(t) => number(&field(t, "turns")),
                _ => None,
            });
            let turns = turns.filter(|t| t.abs() <= 100.0 && *t != 0.0).ok_or_else(|| need("ui:wheel(3) away from you, ui:wheel(-3) towards you"))?;
            if let Some(at) = place(a)? {
                v.push(Act::Go(Target::Stay(at)));
            }
            for _ in 0..turns.abs().ceil() as usize {
                v.extend([Act::Wheel(turns.signum()), Act::Wait(gn!(show.letter_seconds))]);
            }
            // (the view lands before the next call: a press would end the way at once)
            v.push(Act::Wait(gn!(show.after_press)));
        }
        "type" => {
            let text = word(a).or_else(|| number(a).map(|n| format!("{n}"))).ok_or_else(|| need("ui:type(\"120\")"))?;
            if text.chars().count() > 500 {
                return Err(need("at most 500 letters at once"));
            }
            for c in text.chars() {
                v.extend([Act::Wait(gn!(show.letter_seconds)), Act::Letter(c)]);
            }
            v.push(Act::Wait(gn!(show.after_press)));
        }
        "key" => {
            let k = word(a).ok_or_else(|| need("ui:key(\"enter\")"))?;
            let shown = k.clone();
            let act = match k.to_ascii_lowercase().as_str() {
                "enter" => Act::Key('\n', shown),
                "tab" => Act::Key('\t', shown),
                "esc" | "escape" => Act::Key('\x1b', shown),
                "back" | "backspace" => Act::Key('\x08', shown),
                "delete" => Act::Key('\x7f', shown),
                "f1" => Act::Key(crate::panel_head::HELP_KEY, shown),
                "left" => Act::Arrow(-1.0, 0.0),
                "right" => Act::Arrow(1.0, 0.0),
                "up" => Act::Arrow(0.0, -1.0),
                "down" => Act::Arrow(0.0, 1.0),
                _ => Act::Key(app.set.action(&k).ok_or_else(|| need(&format!("there is no key {k}: enter, tab, esc, back, delete, f1, left, right, up, down, or a key of the settings (F, H, L ...)")))?, shown),
            };
            v.extend([act, Act::Wait(gn!(show.after_press))]);
        }
        "wait" => {
            let s = number(a).filter(|s| (0.0..=600.0).contains(s)).ok_or_else(|| need("ui:wait(1.5), seconds"))?;
            v.push(Act::Wait(s));
        }
        "say" => {
            let (text, at, seconds, hold) = match a {
                Value::Table(t) => {
                    let at = match text_field(t, "at")?.as_deref() {
                        None | Some("cursor") => Spot::Cursor,
                        Some("top") => Spot::Top,
                        Some("bottom") => Spot::Bottom,
                        Some(o) => return Err(need(&format!("at is \"cursor\", \"top\" or \"bottom\", not {o}"))),
                    };
                    (text_field(t, "text")?.or_else(|| word(&t.raw_get(1).unwrap_or(Value::Nil))), at, number(&field(t, "seconds")), field(t, "wait").as_boolean() != Some(false))
                }
                _ => (word(a), Spot::Cursor, None, true),
            };
            let text = text.ok_or_else(|| need("ui:say(\"Draw a rectangle\")"))?;
            let seconds = seconds.unwrap_or(gn!(show.say_least) + gn!(show.say_letter) * text.chars().count() as f64).clamp(0.0, 600.0);
            v.push(Act::Say(Words { text, at, left: seconds }));
            if hold {
                v.push(Act::Wait(seconds));
            }
        }
        "turn" if matches!(a, Value::Table(t) if field(t, "straight").as_boolean() == Some(true)) => v.extend([Act::Straight, Act::Wait(gn!(show.after_press))]),
        // (the size was seen to before the first step: show.rs made_for)
        // (read from the text before the lesson begins: old_lesson.rs)
        "made_for" if word(a).is_none_or(|v| crate::old_lesson::version(&v).is_none()) => return Err(need("ui:made_for(\"0.0.154\"): the version of the program the lesson was made with")),
        "made_for" => {}
        "window" => {
            let [w, h] = numbers(a, ["width", "height"])?;
            if (w as usize, h as usize) != app.size {
                return Err(need(&format!("the lesson needs a window of {w} x {h}, this one is {} x {}; write ui:window with plain numbers at the head of the lesson", app.size.0, app.size.1)));
            }
        }
        // (a block handed to it would never run)
        "expect_refusal" if !matches!(a, Value::Nil) => return Err(need("it takes nothing: write it on a line of its own before the step that is to be refused")),
        "expect_refusal" => v.push(Act::Wanted),
        "turn" => {
            let (right, up) = turn::degrees(a)?;
            v.extend([Act::Go(Target::Stay(Place::Empty)), Act::Wait(gn!(show.before_press)), Act::TurnDown(right, up), Act::Wait(gn!(show.after_press))]);
        }
        "pace" => v.push(Act::Pace(number(a).filter(|p| (0.25..=8.0).contains(p)).ok_or_else(|| need("ui:pace(1.5), from 0.25 to 8"))?)),
        "code" => v.push(Act::Code(match word(a).as_deref() {
            Some("line") => Seen::Line,
            Some("panel") => Seen::Panel,
            Some("off") => Seen::Nothing,
            _ => return Err(need("ui:code(\"line\"), \"panel\" or \"off\"")),
        })),
        _ => {
            let near = crate::verbs::nearest(name, CALLS.iter().copied()).map(|n| format!(" Did you mean ui:{n}?")).unwrap_or_default();
            return Err(format!("there is no ui:{name}.{near} There are: {}", CALLS.join(", ")));
        }
    }
    if keys != (false, false) {
        v.push(Act::Keys(false, false));
    }
    Ok(v.into())
}

// ---------------------------------------------------------------- what is done

fn ease(t: f64) -> f64 {
    t * t * (3.0 - 2.0 * t)
}

fn flash(show: &mut Show, words: &str, kind: char) {
    show.scene.flash = Some(Flash { words: words.to_string(), kind, age: 0.0, at: show.scene.cursor });
}

// a click at a point of the model with nothing there does not do what it says
fn there(app: &App, q: [f64; 3], x: f64, y: f64) -> Result<(), String> {
    // (Fillet and Chamfer take an edge that lies behind the body too, by the second click on its place: edge_pick.rs)
    if app.rounding().is_some() && app.mode == crate::app::Mode::Model {
        // (a held arrow is carried to any point)
        if app.blend_arrow_held() {
            return Ok(());
        }
        // (a face gives all its edges: blend_face.rs)
        return match app.edges_near(x, y).is_empty() && app.pick_body_pub(x, y).is_none() {
            false => Ok(()),
            true => Err(String::from("there is no edge at this point, and no face (name it: edge = <number>, part = \"name\")")),
        };
    }
    if app.hidden_point(&q) {
        return Err(crate::finder::hidden(&q));
    }
    if app.mode != crate::app::Mode::Model || app.tool != crate::app::Tool::Select {
        return Ok(());
    }
    let none = crate::panels::now(app).is_none() && app.pick_edge(x, y).is_none() && app.pick_front(x, y).is_none() && app.pick_piece(x, y) == crate::app::Sel::None && app.region_under(x, y).is_none();
    match none {
        true => Err(String::from("there is nothing at this point (a click on nothing is said with empty = true)")),
        false => Ok(()),
    }
}

/// the first act gets `passed` seconds. Ok(true): it is done and the next may come at once. A press or a key that the program
/// answers with a refusal is a step that did not do what it says
pub(super) fn step(show: &mut Show, app: &mut App, passed: f64) -> Result<bool, String> {
    let [cx, cy] = show.scene.cursor;
    // (OK of a panel and the lines of a list act when the mouse goes DOWN, not when it is let go)
    let presses = match show.acts.front() {
        Some(Act::Down(_)) => crate::panels::acts_on_press(app, cx, cy),
        a => matches!(a, Some(Act::Up(_) | Act::LetGo | Act::Double | Act::Key(..) | Act::Button(_) | Act::Letter(_))),
    };
    let was = presses.then(|| std::mem::take(&mut app.note));
    let done = one(show, app, passed);
    if let Some(was) = was {
        match app.note.strip_prefix("! ") {
            Some(why) if !why.contains("saved: ") => return Err(why.to_string()),
            _ if app.note.is_empty() => app.note = was,
            _ => {}
        }
    }
    done
}

fn one(show: &mut Show, app: &mut App, passed: f64) -> Result<bool, String> {
    let Some(act) = show.acts.pop_front() else { return Ok(true) };
    let [cx, cy] = show.scene.cursor;
    match act {
        Act::Wait(s) => {
            if s <= 0.0 {
                return Ok(true);
            }
            show.spent += passed;
            if show.spent < s {
                show.acts.push_front(Act::Wait(s));
            } else {
                show.spent = 0.0;
            }
            return Ok(false);
        }
        Act::Glide { from, to, long } => {
            show.spent += passed;
            let t = if long > 0.0 { (show.spent / long).min(1.0) } else { 1.0 };
            let k = ease(t);
            let at = if t >= 1.0 { to } else { [from[0] + (to[0] - from[0]) * k, from[1] + (to[1] - from[1]) * k] };
            show.scene.cursor = at;
            app.moved(at[0], at[1]);
            if t < 1.0 {
                show.acts.push_front(Act::Glide { from, to, long });
            } else {
                show.spent = 0.0;
            }
            return Ok(false);
        }
        Act::Go(target) => {
            let (at_place, then) = match &target {
                Target::Stay(p) => (p, None),
                Target::Click(p, b, d) => (p, Some((*b, *d))),
            };
            match seek(app, at_place, true)? {
                Seek::OtherTab(tab) => {
                    show.acts.push_front(Act::Go(target.clone()));
                    show.acts.push_front(Act::Go(Target::Click(Place::Tab(tab), "left", false)));
                }
                Seek::Menu(of) => {
                    let Place::Button { label: line, .. } = at_place else { return Err(String::from("ui: the menu does not open")) };
                    let (line, button) = (line.clone(), then.map_or("left", |t| t.0));
                    show.acts.push_front(Act::Go(Target::Click(Place::Line(line), button, false)));
                    show.acts.push_front(Act::Go(Target::Click(of, "left", false)));
                }
                Seek::Here(f) => {
                    if let (Some(key), Some(_)) = (f.key, then) {
                        let pressed = [Act::Wait(gn!(show.before_press)), Act::Button(key), Act::Wait(gn!(show.after_press))];
                        for a in f.lit.map(Act::Lit).into_iter().chain(pressed).collect::<Vec<_>>().into_iter().rev() {
                            show.acts.push_front(a);
                        }
                    } else if let Some((button, double)) = then {
                        for a in click_acts(button, double, f.lit).into_iter().rev() {
                            show.acts.push_front(a);
                        }
                        if let Place::Point(q) = at_place {
                            show.acts.push_front(Act::There(*q));
                        }
                    }
                    let far = (f.at[0] - cx).hypot(f.at[1] - cy);
                    let long = if far < 1.0 { 0.0 } else { (far / gn!(show.speed)).clamp(gn!(show.glide_least), gn!(show.glide_most)) };
                    show.acts.push_front(Act::Glide { from: [cx, cy], to: f.at, long });
                }
            }
        }
        // (a step that is to be refused is made as it is written)
        Act::Asks(place, line, acts) => {
            if !show.testing && already::already(app, &place, line.as_deref()) {
                show.acts.drain(..acts.min(show.acts.len()));
                let named = match &place {
                    Place::Tab(t) => format!("the tab {t}"),
                    Place::Button { label, .. } => line.map_or_else(|| label.clone(), |l| format!("{label} > {l}")),
                    _ => String::new(),
                };
                show.skipped(&named);
            }
        }
        Act::There(q) => there(app, q, cx, cy)?,
        Act::Straight => {
            if app.mode != crate::app::Mode::Sketch {
                return Err(String::from("ui:turn{straight = true}: no sketch is open"));
            }
            if !show.testing && already::straight(app) {
                show.acts.pop_front();
                show.skipped("the view straight at the sketch");
                return Ok(true);
            }
            let (f, was) = (app.sketch_frame(), app.view.clone());
            app.view.look_at(&f);
            app.glide_from(was, false);
        }
        Act::Wanted => show.wanted = true,
        Act::Frame(rows, button) => {
            let [a, b] = app.frame_places(&rows)?;
            for act in [Act::Glide { from: [cx, cy], to: a, long: gn!(show.glide_least) }, Act::Wait(gn!(show.before_press)), Act::Down(button), Act::Glide { from: a, to: b, long: gn!(show.glide_most) }, Act::Up(button), Act::Wait(gn!(show.after_press))].into_iter().rev() {
                show.acts.push_front(act);
            }
        }
        Act::Lit(r) => show.scene.pressed = Some((r, gn!(show.before_press) + gn!(show.press_seconds) + gn!(show.after_press))),
        Act::Down(button) => {
            let keys = if app.shift { "Shift + " } else if app.ctrl { "Ctrl + " } else { "" };
            flash(show, &format!("{keys}{button} button"), button.chars().next().unwrap_or('l'));
            show.log.press(app, [cx, cy], &format!("{keys}{button} button"));
            app.press(cx, cy, button);
            show.log.pressed(app);
            show.held = Some(button);
        }
        Act::Up(button) => {
            show.log.up(app, [cx, cy], button);
            app.release(button);
            show.held = None;
        }
        Act::LetGo => match show.held.take() {
            Some(button) => {
                show.log.up(app, [cx, cy], button);
                app.release(button);
            }
            None => return Err(String::from("ui:release: no button of the mouse is held (ui:hold)")),
        },
        Act::Double => {
            flash(show, "double click", 'l');
            show.log.press(app, [cx, cy], "double click");
            app.double(cx, cy);
        }
        Act::Wheel(n) => {
            flash(show, if n > 0.0 { "wheel up" } else { "wheel down" }, if n > 0.0 { '^' } else { 'v' });
            app.wheel(n);
        }
        Act::Letter(c) => {
            if app.typing_name() {
                app.text(&c.to_string());
            } else if c.is_ascii_digit() || ".,-+*/()".contains(c) {
                app.key(if c == ',' { '.' } else { c });
            } else {
                return Err(format!("ui:type: no field takes the letter {c} now (a number is typed into what is drawn or into an open panel)"));
            }
        }
        Act::Key(c, name) => {
            flash(show, &format!("key {name}"), 'k');
            app.key(c);
        }
        Act::Button(c) => {
            flash(show, "key of the button", 'k');
            show.log.did(String::from("pressed by its key: the window is too narrow for the button"));
            app.button_key(c);
        }
        Act::Arrow(right, down) => {
            flash(show, "arrow key", 'k');
            if app.cline.open {
                app.key(match (right as i8, down as i8) {
                    (-1, _) => crate::command_line::LEFT,
                    (1, _) => crate::command_line::RIGHT,
                    (_, -1) => crate::command_line::UP,
                    _ => crate::command_line::DOWN,
                });
            } else {
                let step = app.set.n("view.arrow_degrees");
                app.turn(right * step, down * step);
            }
        }
        Act::Say(w) => show.scene.words = Some(w),
        Act::Pace(p) => show.pace = p,
        Act::Code(seen) => {
            show.scene.seen = seen;
            crate::code::held(&app.code).ui.open = seen == Seen::Panel;
        }
        Act::Hold(on) => app.hold = on || holds(app),
        // as the window does when a modifier goes down or up
        Act::Keys(shift, ctrl) => {
            (app.shift, app.ctrl) = (shift, ctrl);
            app.hold = holds(app);
        }
        Act::TurnDown(right, up) => turn::down(show, app, right, up),
        Act::Turning(t) => {
            turn::turning(show, app, t, passed);
            return Ok(false);
        }
    }
    Ok(true)
}
