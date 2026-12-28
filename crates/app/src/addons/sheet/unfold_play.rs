// the unfolding of a sheet part as the window shows it: the animation (when `sheet.flat` makes
// a flat part, button Bend Anim) and the flat picture of a row (Unfold view). The geometry of a
// picture is in unfold.rs.
//
// Everything here is PICTURE: no body is changed and nothing goes to the project log. The rows
// shown flat are view state (`Play::flat`, labels of rows); the project file keeps them in note
// lines at its end (`# view unfolded "Part.1"`), which every version reads as a comment. Export,
// mass and measures always use the folded body.
//
//   sheet.unfold_view [on|off] [row <row>]   the row (the active part) flat or folded
//   sheet.bend_anim [row <row>]              unfolds and folds the picture once
//   words of a --run script: anim window on|off, anim at <0..1>, anim end, anim bench [n],
//                                            anim paint auto|wire|full|card
use super::unfold::{Place, Unfolder};
use crate::app::{App, Mode};
use crate::model::Part;
use crate::project::Kind as RowKind;
use crate::view::{Canvas, Moving};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use std::time::{Duration, Instant};

/// the starting value of time.unfold_frame (for tests)
#[allow(dead_code)]
const FRAME: Duration = Duration::from_millis(crate::gui_numbers::default::time::unfold_frame as u64);

/// the keys of the two actions
pub(crate) const VIEW_KEY: char = '\u{e050}';
pub(crate) const SHOW_KEY: char = '\u{e051}';
/// how the project file names a row that is shown flat
const NOTE: &str = "# view unfolded ";
/// the time between two pictures
/// Bend Anim stays flat for this part of the time of one way
#[allow(dead_code)]
const REST: f64 = crate::gui_numbers::default::time::unfold_rest;

#[derive(Default)]
pub(crate) struct Play {
    /// the program has a window (main.rs); without one nothing is played
    pub live: bool,
    /// a video card draws the window (main.rs)
    pub card: bool,
    /// scripts: draw a moving part this way, whatever draws the window
    forced: Option<Paint>,
    run: Option<Run>,
    /// the labels of the rows shown flat
    flat: Vec<String>,
    /// when the next picture is due
    due: Option<Instant>,
    cache: RefCell<HashMap<usize, Slot>>,
    /// how many moving pictures were made (tests: none while the animation is off)
    pub made: Cell<usize>,
}

/// how a moving part is drawn (the owner, 2026-12-22): by the processor as its edges only, by the
/// video card filled and coloured. A part that stands still is always drawn as every body
#[derive(Clone, Copy, PartialEq)]
enum Paint {
    Wire,
    /// filled, every picture made by the processor
    Full,
    /// filled, the card has the mesh and gets only the places of the pieces
    Card,
}

#[derive(Clone, Copy, PartialEq)]
enum What {
    /// the row is a new flat part: the folded body of row `of` opens on its way to it
    Place { of: usize, gap: f64 },
    /// the picture of the row opens or closes
    Open,
    Close,
    /// opens, waits a little, closes
    Both,
}

struct Run {
    row: usize,
    what: What,
    /// the time of one way
    seconds: f64,
    clock: Clock,
}

#[derive(Clone, Copy)]
enum Clock {
    /// the first picture starts it
    Waiting,
    Since(Instant),
    /// stands still at this many seconds (scripts)
    At(f64),
}

/// what was made for a row, and from what
struct Slot {
    from: (u64, u64),
    made: Result<Made, String>,
}

struct Made {
    unfolder: Unfolder,
    picture: Rc<Part>,
    /// what the picture shows: the part of the way, one by one, both places
    shows: Option<(f64, bool, Place, Place)>,
    /// the mesh for the video card and its number; made when it is first asked for, and again when an edge face
    /// gets another redness (`dyed`)
    mesh: Option<(u64, Rc<(Vec<f32>, Vec<f32>)>)>,
    /// how red the edge faces in that mesh are
    red: Vec<(u32, f64)>,
}

fn sheet_doc(app: &App, row: usize) -> Option<&crate::doc::Doc> {
    match &app.project.nodes.get(app.project.owner(row))?.kind {
        RowKind::Part(d) => Some(d),
        _ => None,
    }
}

fn seconds(app: &App) -> f64 {
    let s = app.set.n("sheet.unfold_seconds");
    if s.is_finite() { s.clamp(0.1, 10.0) } else { 1.2 }
}

fn one_by_one(app: &App) -> bool {
    app.set.s("sheet.unfold_order").trim() == "one_by_one"
}

fn switched_on(app: &App) -> bool {
    app.set.s("sheet.unfold_animation").trim() != "off"
}

fn here(app: &App) -> bool {
    crate::addons::is_on(app, "sheet")
}

fn pose(app: &App, row: usize) -> Place {
    let (turn, shift) = app.project.pose_of(row);
    Place { turn, shift }
}

// a number for the body of a part as it is now: another body, another number
fn mark(p: &Part) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    let mut eat = |x: u64| h = (h ^ x).wrapping_mul(0x100000001b3).rotate_left(23);
    p.points.iter().flatten().for_each(|x| eat(x.to_bits()));
    eat(p.triangles.len() as u64);
    eat(p.volume.to_bits());
    h
}

/// makes sure the row `of` is taken apart for the picture of `row`, and runs `f` with it
fn with_made<T>(app: &App, row: usize, of: usize, gap: f64, f: impl FnOnce(&mut Made) -> T) -> Result<T, String> {
    let doc = sheet_doc(app, of).ok_or("this row is not a part")?;
    let part = doc.part.as_ref().ok_or("this part has no body")?;
    let from = (mark(part), gap.to_bits());
    let mut cache = app.unfold.cache.borrow_mut();
    if cache.get(&row).is_none_or(|s| s.from != from) {
        let made = doc
            .bent_sheet()
            .ok_or(String::from("this part has no bends: only a bent sheet, a tray or a plate with flanges unfolds"))
            .and_then(|r| Unfolder::new(&r, part, gap))
            .map(|unfolder| Made { picture: Rc::new(unfolder.picture()), unfolder, shows: None, mesh: None, red: vec![] });
        cache.insert(row, Slot { from, made });
    }
    match cache.get_mut(&row).map(|s| &mut s.made) {
        Some(Ok(m)) => Ok(f(m)),
        Some(Err(e)) => Err(e.clone()),
        None => Err(String::from("no picture")),
    }
}

/// can the row be unfolded; the reason when not
fn bends_of(app: &App, row: usize) -> Result<usize, String> {
    with_made(app, row, row, 0.0, |m| m.unfolder.bends()).map_err(|e| format!("{}: {e}", app.project.nodes[row].name))
}

// ---- time

fn whole(r: &Run) -> f64 {
    match r.what {
        What::Both => (2.0 + gn!(time.unfold_rest)) * r.seconds,
        _ => r.seconds,
    }
}

fn passed(r: &Run, now: Instant) -> f64 {
    match r.clock {
        Clock::Waiting => 0.0,
        Clock::Since(t) => now.saturating_duration_since(t).as_secs_f64(),
        Clock::At(s) => s,
    }
}

// the part of the way from folded (0) to flat (1)
fn way(r: &Run, now: Instant) -> f64 {
    let t = passed(r, now) / r.seconds;
    let x = match r.what {
        What::Place { .. } | What::Open => t,
        What::Close => 1.0 - t,
        What::Both => t.min(2.0 + gn!(time.unfold_rest) - t),
    };
    x.clamp(0.0, 1.0)
}

/// starts the clock of a new animation and ends one whose time is over
pub(crate) fn tick(app: &mut App, now: Instant) {
    let Some(r) = &mut app.unfold.run else { return };
    if matches!(r.clock, Clock::Waiting) {
        r.clock = Clock::Since(now);
    }
    if !matches!(r.clock, Clock::At(_)) && passed(r, now) >= whole(r) {
        finish(app);
    }
}

/// the window is about to sleep: must it draw now, and when must it wake up (None: only when
/// something happens, as without an animation)
pub(crate) fn wake(app: &mut App, now: Instant) -> (bool, Option<Instant>) {
    if app.unfold.run.is_none() {
        return (false, None);
    }
    tick(app, now);
    if app.unfold.run.is_none() {
        // the last picture: the end state itself
        return (true, None);
    }
    match app.unfold.due {
        Some(t) if now < t => (false, Some(t)),
        _ => {
            app.unfold.due = Some(now + Duration::from_millis(gn!(time.unfold_frame, u64)));
            (true, app.unfold.due)
        }
    }
}

pub(crate) fn running(app: &App) -> bool {
    app.unfold.run.is_some()
}

/// jumps to the end; true: something was playing
pub(crate) fn finish(app: &mut App) -> bool {
    app.unfold.due = None;
    app.unfold.run.take().is_some()
}

fn start(app: &mut App, row: usize, what: What) -> bool {
    finish(app);
    if !app.unfold.live || !switched_on(app) || !here(app) {
        return false;
    }
    app.unfold.run = Some(Run { row, what, seconds: seconds(app), clock: Clock::Waiting });
    true
}

// ---- pictures

// what a row shows instead of its body now: the row whose body it is, the gap, the way
fn shown_as(app: &App, row: usize) -> Option<(usize, f64, f64, bool)> {
    if app.unfold.run.is_none() && app.unfold.flat.is_empty() || !here(app) {
        return None;
    }
    if let Some(r) = app.unfold.run.as_ref().filter(|r| r.row == row) {
        let x = way(r, Instant::now());
        return Some(match r.what {
            What::Place { of, gap } => (of, gap, x, true),
            _ => (row, 0.0, x, false),
        });
    }
    is_flat(app, row).then_some((row, 0.0, 1.0, false))
}

/// the row whose body is drawn at this row: another one only while a new flat part opens on its way
pub(crate) fn body_of(app: &App, row: usize) -> usize {
    shown_as(app, row).map_or(row, |s| s.0)
}

/// is this row shown flat now. While a sketch is open or a tool that points at the body works,
/// the folded body is shown: that is what they work on
fn is_flat(app: &App, row: usize) -> bool {
    let name = app.project.nodes.get(row).map(|n| n.name.as_str());
    app.unfold.flat.iter().any(|f| Some(f.as_str()) == name) && app.mode == Mode::Model && crate::panels::now(app).is_none_or(|p| p.stays)
}

/// is the row set to be shown flat (the lit button)
pub(crate) fn shown_flat(app: &App, row: usize) -> bool {
    app.project.nodes.get(row).is_some_and(|n| app.unfold.flat.contains(&n.name))
}

/// the picture of a row that is drawn in place of its body; None: the body itself
pub(crate) fn picture(app: &App, row: usize) -> Option<Rc<Part>> {
    let (of, gap, x, travels) = shown_as(app, row)?;
    let single = one_by_one(app);
    with_made(app, row, of, gap, |m| {
        let a = m.unfolder.to_part.then(&pose(app, of));
        let b = if travels { m.unfolder.to_flat.then(&pose(app, row)) } else { a };
        let shows = (x, single, a, b);
        if m.shows.as_ref() != Some(&shows) {
            let o = m.unfolder.opened(x, single);
            let place = m.unfolder.on_the_way(&a, &b, super::unfold::ease(x));
            m.unfolder.pose(&o, &place, Rc::make_mut(&mut m.picture));
            m.shows = Some(shows);
            if app.unfold.run.is_some() {
                app.unfold.made.set(app.unfold.made.get() + 1);
            }
        }
        m.picture.clone()
    })
    .ok()
}

// a row that moves now (not at one of its two ends), and how it is drawn
fn moves(app: &App, row: usize) -> Option<Paint> {
    let r = app.unfold.run.as_ref().filter(|r| r.row == row && here(app))?;
    let x = way(r, Instant::now());
    (x > 0.0 && x < 1.0).then(|| app.unfold.forced.unwrap_or(if app.unfold.card { Paint::Card } else { Paint::Wire }))
}

/// draws a row that moves, when it is not drawn like every body: its edges alone (processor), or
/// as a mesh the card keeps. `marked`: faces in another colour. true: done
pub(crate) fn paint(app: &App, row: usize, c: &mut Canvas, color: u32, edge: u32, marked: &[(u32, u32)]) -> bool {
    match moves(app, row) {
        Some(Paint::Wire) => {
            let Some(p) = picture(app, row) else { return false };
            let pts: Vec<[f64; 3]> = p.points.iter().map(|q| app.view.at(q, c.w, c.h)).collect();
            let lift = Some(c.look.lift);
            for e in &p.edges {
                for s in e.windows(2) {
                    c.line(pts[s[0] as usize], pts[s[1] as usize], edge, lift, false);
                }
            }
            true
        }
        Some(Paint::Card) => match moving(app, row, c, color, edge, marked) {
            Some(m) => {
                c.moving = Some(m);
                true
            }
            None => false,
        },
        _ => false,
    }
}

/// the triangles for the card with the redness of the edge faces: it lies behind the point of the number of the
/// piece (0: no edge face, 0.125 a square one, 0.875 the reddest); gpu_bones.rs reads it back
fn dyed(tri: &mut [f32], red: &[(u32, f64)]) {
    let of: HashMap<u32, f32> = red.iter().map(|(f, r)| ((*f as f32).to_bits(), 0.125 + 0.75 * *r as f32)).collect();
    for v in tri.chunks_exact_mut(crate::gpu_bones::TRI) {
        v[4] = v[4].floor() + of.get(&v[5].to_bits()).copied().unwrap_or(0.0);
    }
}

fn moving(app: &App, row: usize, c: &Canvas, color: u32, edge: u32, marked: &[(u32, u32)]) -> Option<Moving> {
    let (of, gap, x, travels) = shown_as(app, row)?;
    let rgb = |v: u32, w: f32| [((v >> 16) & 255) as f32 / 255.0, ((v >> 8) & 255) as f32 / 255.0, (v & 255) as f32 / 255.0, w];
    let red = app.edge_redness(of);
    let ends = app.edge_ends(row).map(|c| rgb(crate::view::shade(c, app.brightness_of(row)), 0.0));
    with_made(app, row, of, gap, |m| {
        if m.mesh.is_none() || m.red != red {
            static NUMBER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
            let mut mesh = m.unfolder.mesh()?;
            dyed(&mut mesh.0, &red);
            m.mesh = Some((NUMBER.fetch_add(1, std::sync::atomic::Ordering::Relaxed), Rc::new(mesh)));
            m.red = red;
        }
        let (id, mesh) = m.mesh.clone()?;
        let a = m.unfolder.to_part.then(&pose(app, of));
        let b = if travels { m.unfolder.to_flat.then(&pose(app, row)) } else { a };
        let o = m.unfolder.opened(x, one_by_one(app));
        let place = m.unfolder.on_the_way(&a, &b, super::unfold::ease(x));
        let [t, k, all] = m.unfolder.sheet(&o);
        let l = &c.look;
        let per = app.view.scale(c.w, c.h);
        let mark = |i: usize| marked.get(i).map_or([0.0, 0.0, 0.0, -1.0], |x| rgb(x.1, x.0 as f32));
        app.unfold.made.set(app.unfold.made.get() + 1);
        Some(Moving {
            id,
            mesh,
            zones: m.unfolder.bones(&o, &place, &|p| app.view.at(&p, c.w, c.h)),
            look: [
                [c.w as f32, c.h as f32, crate::gpu::DEEP, all],
                [t, k, (l.thin + c.bold) as f32, l.lift as f32],
                // the light in window pixels: y runs down there
                [(l.light[0] / per) as f32, (-l.light[1] / per) as f32, (l.light[2] / per) as f32, l.shadow as f32],
                rgb(color, l.lit as f32),
                rgb(edge, 0.0),
                mark(0),
                mark(1),
                // the layers of a selected or active part (Canvas::glow): over all of it, over one face, the colour there
                c.glow.iter().find(|g| g.face.is_none()).map_or([0.0; 4], |g| rgb(g.color, g.k as f32)),
                c.glow.iter().find_map(|g| Some([g.face? as f32, g.k as f32, 0.0, 0.0])).unwrap_or([-1.0, 0.0, 0.0, 0.0]),
                c.glow.iter().find(|g| g.face.is_some()).map_or([0.0; 4], |g| rgb(g.color, 0.0)),
                ends[0],
                ends[1],
            ],
        })
    })
    .ok()?
}

/// the same for picking with the mouse: the picture, and for each of its triangles the
/// triangle of the real body
pub(crate) fn picked(app: &App, row: usize) -> Option<(Rc<Part>, Vec<u32>)> {
    if !is_flat(app, row) {
        return None;
    }
    let p = picture(app, row)?;
    with_made(app, row, row, 0.0, |m| m.unfolder.from.clone()).ok().map(|f| (p, f))
}

// ---- commands

// the row a command works on: named, else the active part, else (when that has no bends) the
// selected row
fn row_of(app: &App, name: Option<&str>) -> Result<usize, String> {
    let usable = |r: &usize| *r < app.project.nodes.len() && app.project.owner(*r) < app.project.nodes.len();
    if let Some(n) = name {
        let r = app.project.find(n)?;
        return bends_of(app, r).map(|_| r);
    }
    let active = Some(app.project.part).filter(usable);
    let picked = app.picked.filter(usable);
    match active.map(|r| bends_of(app, r).map(|_| r)) {
        Some(Ok(r)) => Ok(r),
        Some(Err(e)) => picked.filter(|p| bends_of(app, *p).is_ok()).ok_or(e),
        None => picked.ok_or(String::from("there is no part")).and_then(|p| bends_of(app, p).map(|_| p)),
    }
}

/// the commands of the picture; None: not one of them. They are interface, not model: not
/// logged, not undone (macros.rs, interface_command)
pub(crate) fn command(app: &mut App, word: &str, rest: &str) -> Option<bool> {
    if !matches!(word, "sheet.unfold_view" | "sheet.bend_anim") {
        return None;
    }
    let done = words(word, rest).and_then(|(on, name)| match word {
        "sheet.bend_anim" => bend_anim(app, name.as_deref()),
        _ => unfold_view(app, on, name.as_deref()),
    });
    Some(match done {
        Ok(note) => {
            app.note = note;
            true
        }
        Err(e) => {
            app.note = format!("! {word}: {e}");
            false
        }
    })
}

fn words(word: &str, rest: &str) -> Result<(Option<bool>, Option<String>), String> {
    let example = if word == "sheet.bend_anim" { "sheet.bend_anim row \"Part.1\"" } else { "sheet.unfold_view on row \"Part.1\"" };
    let t = crate::pairs::tokens(rest);
    let (mut on, mut name, mut i) = (None, None, 0);
    while i < t.len() {
        match t[i].as_str() {
            "on" if word != "sheet.bend_anim" => on = Some(true),
            "off" if word != "sheet.bend_anim" => on = Some(false),
            "row" if i + 1 < t.len() => {
                i += 1;
                name = Some(t[i].trim_matches('"').to_string());
            }
            w => return Err(format!("{w} is not a word of it. Example: {example} (the active part when row is left out)")),
        }
        i += 1;
    }
    Ok((on, name))
}

fn unfold_view(app: &mut App, on: Option<bool>, name: Option<&str>) -> Result<String, String> {
    finish(app);
    let row = row_of(app, name)?;
    let label = app.project.nodes[row].name.clone();
    let was = app.unfold.flat.contains(&label);
    let flat = on.unwrap_or(!was);
    app.unfold.flat.retain(|f| *f != label);
    if flat {
        app.unfold.flat.push(label.clone());
    }
    // the flat picture is for looking at bodies: an open sketch would show the folded one
    if app.mode != Mode::Model {
        app.look_at_bodies();
    }
    if flat != was {
        start(app, row, if flat { What::Open } else { What::Close });
        app.keep();
    }
    // a shape whose flat pattern the kernel refuses can be looked at, but not cut from one sheet
    let warning = match sheet_doc(app, row).and_then(|d| d.tray_flat(0.0)) {
        Some(Err(e)) => format!("   ! {e}"),
        _ => String::new(),
    };
    Ok(match flat {
        true => format!("{label} is SHOWN flat: only the picture. Export, mass and measures use the folded body (sheet.unfold_view off folds it again){warning}"),
        false => format!("{label} is shown folded"),
    })
}

fn bend_anim(app: &mut App, name: Option<&str>) -> Result<String, String> {
    finish(app);
    if !switched_on(app) {
        return Err(String::from("the animation is switched off: set sheet.unfold_animation to on (settings window, page Program)"));
    }
    let row = row_of(app, name)?;
    let bends = bends_of(app, row)?;
    let label = app.project.nodes[row].name.clone();
    if !start(app, row, What::Both) {
        return Ok(format!("{label}: {bends} bends; there is no window, so nothing is played"));
    }
    Ok(format!("{label}: {bends} bends open and close, {} s each way; a click or a key ends it", crate::doc::short(seconds(app))))
}

/// the keys of the buttons; true: the key was one of them
pub(crate) fn key(app: &mut App, c: char) -> bool {
    match c {
        VIEW_KEY => app.run("sheet.unfold_view"),
        SHOW_KEY => app.run("sheet.bend_anim"),
        _ => return false,
    };
    true
}

// ---- around a command of the project

/// before a command runs: a playing animation ends; the names of the rows, to follow a rename
pub(crate) fn before(app: &mut App) -> Vec<String> {
    finish(app);
    match app.unfold.flat.is_empty() {
        true => vec![],
        false => app.project.nodes.iter().map(|n| n.name.clone()).collect(),
    }
}

/// after it: a renamed row stays flat, and a new flat part is shown opening
pub(crate) fn after(app: &mut App, cmd: &str, ok: bool, names: &[String]) {
    if names.len() == app.project.nodes.len() {
        for f in &mut app.unfold.flat {
            if app.project.nodes.iter().all(|n| n.name != *f) {
                if let Some(i) = names.iter().position(|n| n == f) {
                    *f = app.project.nodes[i].name.clone();
                }
            }
        }
    }
    app.unfold.cache.borrow_mut().retain(|row, _| *row < app.project.nodes.len());
    if !ok || cmd.split_whitespace().next() != Some("sheet.flat") || !app.unfold.live {
        return;
    }
    // the log has the command with every name written out
    let line = app.project.recipe().last().cloned().unwrap_or_default();
    let t = crate::pairs::tokens(&line);
    let word = |name: &str| t.iter().position(|w| w == name).and_then(|i| t.get(i + 1)).map(|w| w.trim_matches('"'));
    let Some(of) = word("row").and_then(|n| app.project.find(n).ok()) else { return };
    let gap = word("gap").and_then(|g| g.parse().ok()).unwrap_or(0.0);
    let new = app.project.nodes.len() - 1;
    if with_made(app, new, of, gap, |_| ()).is_ok() {
        start(app, new, What::Place { of, gap });
    }
}

// ---- the project file

/// the note lines of the rows shown flat, for the end of a project file
pub(crate) fn notes(app: &App) -> String {
    app.unfold.flat.iter().filter(|f| app.project.nodes.iter().any(|n| n.name == **f)).map(|f| format!("{NOTE}\"{f}\"\n")).collect()
}

/// reads them back
pub(crate) fn read_notes(app: &mut App, text: &str) {
    for name in crate::verbs_files::old_notes(text).lines().filter_map(|l| l.trim().strip_prefix(NOTE)) {
        let name = name.trim().trim_matches('"').to_string();
        if app.project.nodes.iter().any(|n| n.name == name) && !app.unfold.flat.contains(&name) {
            app.unfold.flat.push(name);
        }
    }
}

/// a new project: nothing is flat
pub(crate) fn clear(app: &mut App) {
    finish(app);
    app.unfold.flat.clear();
    app.unfold.cache.borrow_mut().clear();
}

// ---- scripts (--run)

/// anim window on|off | anim paint auto|wire|full|card | anim at <0..1> | anim end | anim bench [n]
pub(crate) fn script(app: &mut App, w: &[&str]) -> Result<(), String> {
    if !here(app) {
        app.note = crate::addons::off_line("sheet");
        return Ok(());
    }
    match w[1..] {
        ["window", v @ ("on" | "off")] => {
            app.unfold.live = v == "on";
            app.note = format!("animations play as {} a window", if app.unfold.live { "in" } else { "without" });
        }
        ["paint", v @ ("auto" | "wire" | "full" | "card")] => {
            app.unfold.forced = match v {
                "wire" => Some(Paint::Wire),
                "full" => Some(Paint::Full),
                "card" => Some(Paint::Card),
                _ => None,
            };
            app.note = format!("a moving part is drawn: {v}");
        }
        ["at", x] => {
            let x: f64 = x.parse().ok().filter(|x| (0.0..=1.0).contains(x)).ok_or("anim at: a part of the time, 0 to 1")?;
            if app.unfold.run.is_none() {
                let row = row_of(app, None)?;
                app.unfold.run = Some(Run { row, what: What::Open, seconds: seconds(app), clock: Clock::Waiting });
            }
            if let Some(r) = &mut app.unfold.run {
                r.clock = Clock::At(x * whole(r));
                app.note = format!("the animation stands at {x} of its time");
            }
        }
        ["end"] => app.note = String::from(if finish(app) { "the animation is over" } else { "nothing was playing" }),
        ["bench"] | ["bench", _] => {
            let n = w.get(2).and_then(|x| x.parse::<usize>().ok()).unwrap_or(20).clamp(2, 1000);
            bench(app, n)?;
        }
        _ => return Err(String::from("anim window on|off, anim paint auto|wire|full|card, anim at <0..1>, anim end, anim bench [n]")),
    }
    Ok(())
}

// the time of n pictures between folded and flat: moving the sheet, the whole frame as the list
// of triangles, painting it with the processor
fn bench(app: &mut App, n: usize) -> Result<(), String> {
    let began = Instant::now();
    let row = match &app.unfold.run {
        Some(r) => r.row,
        None => row_of(app, None)?,
    };
    let apart = began.elapsed().as_secs_f64() * 1e3;
    let (mut sum, mut most) = ([0.0; 3], 0.0f64);
    let mut size = [0; 2];
    for i in 0..n {
        script(app, &["anim", "at", &format!("{}", i as f64 / (n - 1) as f64)])?;
        let t0 = Instant::now();
        let p = picture(app, row);
        let t1 = Instant::now();
        let c = app.frame();
        let t2 = Instant::now();
        let mut px = vec![0u32; c.w * c.h];
        crate::soft::paint(&c, &mut px);
        let t3 = Instant::now();
        let ms = [t1 - t0, t2 - t1, t3 - t2].map(|d| d.as_secs_f64() * 1e3);
        (0..3).for_each(|k| sum[k] += ms[k]);
        most = most.max(ms.iter().sum());
        size = [p.map_or(0, |p| p.triangles.len()), (c.solid.len() + c.lines.len() + c.over.len()) / 18];
    }
    finish(app);
    let s = sum.map(|x| x / n as f64);
    app.note = format!(
        "{n} pictures {} x {}: taking apart {apart:.2} ms once, then per picture moving {:.2} + frame {:.2} + painting {:.2} = {:.2} ms (slowest {most:.2}); {} triangles of the sheet, {} in the whole picture",
        app.size.0,
        app.size.1,
        s[0],
        s[1],
        s[2],
        s.iter().sum::<f64>(),
        size[0],
        size[1]
    );
    Ok(())
}

#[cfg(test)]
#[path = "unfold_play_tests.rs"]
mod tests;
