//! Regions are chosen in the picture: a click takes one alone, Ctrl + click adds or drops, a double click takes the outline.
use crate::app::{App, Mode};
use crate::model::How;
use crate::settings::Settings;

fn app(script: &str) -> App {
    let mut a = App::new(Settings::defaults());
    a.corner_y();
    a.script(&format!("size 1000 700; {script}")).unwrap();
    a
}

// what the mouse does at a point of the sketch: "click" or "dclick", with Ctrl or not
fn at(a: &mut App, what: &str, ctrl: bool, p: [f64; 2]) {
    let q = a.px(p);
    let on = if ctrl { "ctrl on; " } else { "" };
    a.script(&format!("{on}{what} {} {}; ctrl off", q[0], q[1])).unwrap();
}

fn taken(a: &App) -> Vec<String> {
    let mut v = a.doc().taken_region_ids();
    v.sort();
    v
}

#[test]
fn a_click_in_a_used_sketch_picks_the_region_and_the_sketch_stays_open() {
    let mut a = app("rect from 0 0 to 40 30; circle at 60 15 radius 8");
    at(&mut a, "click", false, [8.0, 8.0]);
    a.script("key e; key 2; key enter").unwrap();
    assert!(a.project.last_step().starts_with("make height 2 regions at"), "{} {}", a.project.last_step(), a.note);
    a.script("dclick row Sketch.1").unwrap();
    assert!(a.mode == Mode::Sketch && a.project.sketch_open() && a.project.sketch_used(a.project.open), "{}", a.note);
    at(&mut a, "click", false, [60.0, 15.0]);
    assert!(a.mode == Mode::Sketch && a.regions_picked() == ["2"], "{:?} {}", a.regions_picked(), a.note);
    a.script("key e").unwrap();
    assert_eq!(taken(&a), ["2"], "{}", a.note);
}

#[test]
fn the_same_on_a_face_in_the_pocket_the_sketch_cut() {
    let mut a = app("rect from 0 0 to 40 30; extrude height 5; sketch cut on 1; circle at 10 15 radius 5; circle at 30 15 radius 5; extrude height 2 cut regions 1");
    a.script("key esc; dclick row Sketch.2; view fit").unwrap();
    assert!(a.project.sketch_used(a.project.open), "{}", a.note);
    at(&mut a, "click", false, [10.0, 15.0]);
    assert!(a.mode == Mode::Sketch && a.regions_picked() == ["1"], "{:?} {}", a.regions_picked(), a.note);
}

#[test]
fn a_frame_may_still_begin_inside_a_region() {
    let mut a = app("rect from 0 0 to 40 30; key esc");
    a.script("dclick row Sketch.1").unwrap();
    let (p, q) = (a.px([20.0, 15.0]), a.px([60.0, 45.0]));
    a.script(&format!("drag {} {} {} {}", p[0], p[1], q[0], q[1])).unwrap();
    assert!(a.regions_picked().is_empty(), "{}", a.note);
}

const TWO: &str = "rect from 0 0 to 100 60; circle at 30 30 radius 10; circle at 70 30 radius 10";

#[test]
fn pull_click_alone_ctrl_adds_double_takes_the_outline() {
    let mut a = app(&format!("{TWO}; key e"));
    assert_eq!(taken(&a), ["1"], "nothing was picked: the old rule");
    at(&mut a, "click", false, [30.0, 30.0]);
    assert_eq!(taken(&a), ["2"]);
    at(&mut a, "click", true, [70.0, 30.0]);
    assert_eq!(taken(&a), ["2", "3"]);
    at(&mut a, "click", true, [30.0, 30.0]);
    assert_eq!(taken(&a), ["3"]);
    at(&mut a, "click", false, [30.0, 30.0]);
    assert_eq!(taken(&a), ["2"], "a click without Ctrl: that one alone");
    // a double click in the ring: the whole rectangle; in a circle: the circle
    at(&mut a, "dclick", false, [8.0, 8.0]);
    assert_eq!(taken(&a), ["1", "2", "3"], "{}", a.note);
    at(&mut a, "dclick", false, [70.0, 30.0]);
    assert_eq!(taken(&a), ["3"]);
    // Ctrl + double click adds; as the window does it: the first click comes before the double
    at(&mut a, "click", true, [30.0, 30.0]);
    at(&mut a, "dclick", true, [30.0, 30.0]);
    assert_eq!(taken(&a), ["2", "3"]);
    // the same words as ever for the same choice
    a.script("key 5; key enter").unwrap();
    assert!(a.project.last_step().starts_with("make height 5 regions at "), "{}", a.project.last_step());
    let b = app(&a.project.recipe().join("; "));
    assert_eq!(b.project.recipe(), a.project.recipe());
}

// a rectangle cut by two level lines' worth of crossing lines into 7 regions, and a rectangle beside it
const SEVEN: &str = "rect from 0 0 to 120 60; line from -5 30 to 125 30; line from 40 -5 to 40 65; line from 80 -5 to 80 65; line from -5 40 to 25 70; rect from 0 -30 to 20 -10";

#[test]
fn one_double_click_takes_the_seven_regions_of_an_outline() {
    let mut a = app(&format!("{SEVEN}; key e"));
    assert_eq!(a.doc().region_ids().len(), 8, "{:?}", a.doc().region_ids());
    at(&mut a, "click", false, [10.0, -20.0]);
    assert_eq!(taken(&a).len(), 1);
    at(&mut a, "dclick", false, [60.0, 15.0]);
    assert_eq!(taken(&a).len(), 7, "{}", a.note);
    let area: f64 = a.doc().taken_region_ids().iter().map(|i| a.doc().cell_area(i)).sum();
    assert!((area - 7200.0).abs() < 1e-6, "{area}");
}

const CUT: &str = "rect from 10 0 to 40 30; line from 25 -5 to 25 35; line from 5 15 to 45 15; rect from 60 0 to 70 10";

#[test]
fn turned_takes_regions_by_the_same_rule() {
    let mut a = app(CUT);
    a.pull_open(How::Turn);
    assert!(a.region_tool(), "{}", a.note);
    at(&mut a, "click", false, [18.0, 8.0]);
    assert_eq!(taken(&a).len(), 1, "{}", a.note);
    at(&mut a, "click", true, [33.0, 8.0]);
    assert_eq!(taken(&a).len(), 2, "{}", a.note);
    at(&mut a, "click", true, [33.0, 8.0]);
    assert_eq!(taken(&a).len(), 1);
    at(&mut a, "dclick", false, [18.0, 8.0]);
    assert_eq!(taken(&a).len(), 4, "{}", a.note);
    at(&mut a, "click", false, [65.0, 5.0]);
    assert_eq!(taken(&a).len(), 1);
    at(&mut a, "dclick", true, [18.0, 22.0]);
    // (revolve turns one outline: two apart are taken and said to be refused)
    assert_eq!(taken(&a).len(), 5, "{}", a.note);
    assert!(a.note.starts_with('!') && a.note.contains("2 separate pieces"), "{}", a.note);
    at(&mut a, "dclick", false, [18.0, 22.0]);
    a.script("key enter").unwrap();
    assert!(!a.note.starts_with('!') && a.project.last_step().starts_with("revolve"), "{} {}", a.project.last_step(), a.note);
}

#[test]
fn a_point_of_the_sketch_is_clicked_while_a_panel_takes_regions() {
    let mut a = app(&format!("{TWO}; key e"));
    a.script("click at 30 30").unwrap();
    assert_eq!(taken(&a), ["2"], "{}", a.note);
    a.script("ctrl on; click at 70 30; ctrl off").unwrap();
    assert_eq!(taken(&a), ["2", "3"], "{}", a.note);
    a.script("dclick at 8 8").unwrap();
    assert_eq!(taken(&a), ["1", "2", "3"], "{}", a.note);
    // a point that a body hides is refused as a point of the model is
    let mut a = app("size 1400 900; rect from 0 0 to 40 30; extrude height 30; sketch xy; circle at 20 15 radius 5; circle at 50 15 radius 5; view fit; key e");
    a.script("click at 50 15").unwrap();
    assert_eq!(taken(&a), ["2"], "{}", a.note);
    let said = a.script("click at 20 15").map_or_else(|e| e, |_| a.note.clone());
    assert!(said.contains("is hidden behind a body in this view"), "{said}");
    assert_eq!(taken(&a), ["2"]);
}

#[test]
fn the_double_click_of_a_lesson_is_the_same() {
    let dir = std::env::temp_dir().join(format!("cadaster-region-lesson-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("lesson.cdc");
    std::fs::write(&path, "ribbon:choose { set = \"direct\" }\nsketch:rect { from = {0, 0}, to = {100, 60} }\nsketch:circle { at = {30, 30}, radius = 10 }\nsketch:circle { at = {70, 30}, radius = 10 }\nui:press(\"Modeling | Model | Pull\")\nui:click{ at = {30, 30} }\nui:click{ at = {70, 30}, ctrl = true }\nui:click{ at = {8, 8}, double = true }\nui:click{ at = {70, 30} }\nui:click{ at = {30, 30}, double = true, ctrl = true }\nui:type(\"5\")\nui:key(\"enter\")\nfile:save { file = \"got.cdf\" }\n").unwrap();
    let mut a = app("");
    crate::show::play_through(&mut a, &path, None).unwrap();
    // (a lesson leaves the project as it was: what it saved is looked at)
    let mut b = app("");
    b.script(&format!("open file \"{}\"", dir.join("outputs/got.cdf").display())).unwrap();
    let made: Vec<f64> = (0..b.project.nodes.len()).filter_map(|i| b.part_of(i)).map(|p| p.volume).collect();
    let one = std::f64::consts::PI * 100.0 * 5.0;
    assert!(made.len() == 2 && made.iter().all(|v| (v - one).abs() < 1e-6), "{made:?} {}", b.note);
    let _ = std::fs::remove_dir_all(&dir);
}
