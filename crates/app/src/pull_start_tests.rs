//! What Pull takes when it opens (app_regions.rs `pull_starts_empty`).
use crate::app::App;
use crate::settings::Settings;

fn app(script: &str) -> App {
    let mut a = App::new(Settings::defaults());
    a.corner_y();
    a.script(&format!("size 1600 1000; {script}")).unwrap();
    a
}

fn at(a: &mut App, p: [f64; 2], how: &str) {
    let q = a.px(p);
    a.script(&format!("{how} {} {}", q[0], q[1])).unwrap();
}

// two squares apart, on a sketch of its own
const TWO: &str = "newsketch name S; rect from 0 0 to 10 10; rect from 30 0 to 40 10";

#[test]
fn a_fresh_sketch_is_taken_whole_and_the_status_line_says_it() {
    let a = app("newsketch name S; rect from 0 0 to 40 20; circle at 20 10 radius 5; key e");
    assert!(!a.pull_nothing());
    assert_eq!(a.doc().taken_region_ids().len(), 1, "{}", a.note);
    assert!(a.note.starts_with("taken: 1 region, 721.46 mm2 (every outline, holes as holes); height 0"), "{}", a.note);
}

#[test]
fn a_used_sketch_opens_with_nothing_taken_and_no_refusal() {
    let mut a = app(&format!("{TWO}; key e; key 5; key enter"));
    let parts = a.project.nodes.len();
    a.script("activate row S; key e").unwrap();
    assert!(a.pull_nothing(), "{}", a.note);
    assert!(a.doc().taken_region_ids().is_empty());
    assert_eq!(a.note, "nothing taken: click inside a region (Ctrl + click: more, double click: the whole outline)");
    assert_eq!(a.take_words(), "nothing taken yet");
    // Enter and OK do nothing and refuse nothing; a typed height is kept for the choice to come
    a.script("key enter").unwrap();
    assert!(a.pull().is_some() && !a.note.starts_with('!'), "{}", a.note);
    a.script("key 7; key enter").unwrap();
    assert_eq!(a.pull().map(|p| p.h), Some(7.0));
    assert!(a.note.starts_with("nothing taken:") && a.project.nodes.len() == parts, "{}", a.note);
    let _ = a.frame();
    // a click inside a region takes it, and OK acts
    at(&mut a, [5.0, 5.0], "click");
    assert!(!a.pull_nothing());
    assert_eq!(a.doc().taken_region_ids().len(), 1, "{}", a.note);
    a.script("key enter").unwrap();
    assert!(a.pull().is_none() && !a.note.starts_with('!'), "{}", a.note);
    assert!(a.project.last_step().starts_with("make height 7 regions at "), "{}", a.project.last_step());
}

#[test]
fn regions_picked_before_pull_are_taken_from_a_used_sketch_too() {
    let mut a = app(&format!("{TWO}; key e; key 5; key enter; hide row \"Part.1\" \"Part.2\"; activate row S"));
    a.mode = crate::app::Mode::Sketch;
    at(&mut a, [35.0, 5.0], "click");
    assert_eq!(a.regions_picked().len(), 1, "{}", a.note);
    a.script("key e").unwrap();
    assert!(!a.pull_nothing());
    assert_eq!(a.doc().taken_region_ids().len(), 1, "{}", a.note);
    assert!(a.note.starts_with("regions taken: 2 "), "{}", a.note);
}

#[test]
fn a_refusal_of_a_choice_the_person_made_stays() {
    let mut a = app(&format!("{TWO}; key e; key 5; key enter; activate row S; key e"));
    let add = a.pull_boxes().into_iter().find(|b| b.4 == "add").unwrap();
    a.script(&format!("click {} {}", add.0 + add.2 / 2.0, add.1 + add.3 / 2.0)).unwrap();
    assert!(a.pull_nothing() && !a.note.starts_with('!'), "{}", a.note);
    at(&mut a, [5.0, 5.0], "click");
    a.ctrl = true;
    at(&mut a, [35.0, 5.0], "click");
    a.ctrl = false;
    assert!(a.note.starts_with('!') && a.note.contains("2 separate pieces"), "{}", a.note);
}

#[test]
fn a_choice_that_would_be_refused_is_not_made_by_the_program() {
    // a sketch nothing was made of, but "Add" holds from the pull that was cancelled: two pieces would be one part
    let mut a = app("newsketch name A; rect from 100 0 to 110 10; key e; key 5; key enter; newsketch name S; rect from 0 0 to 10 10; rect from 30 0 to 40 10; key e");
    assert!(!a.pull_nothing(), "{}", a.note);
    let add = a.pull_boxes().into_iter().find(|b| b.4 == "add").unwrap();
    a.script(&format!("click {} {}; key esc; key e", add.0 + add.2 / 2.0, add.1 + add.3 / 2.0)).unwrap();
    assert!(a.pull_nothing() && !a.note.starts_with('!'), "{}", a.note);
}

#[test]
fn a_typed_pull_means_what_it_meant() {
    let a = app(&format!("{TWO}; key e; key 5; key enter; activate row S; extrude height 2"));
    assert!(!a.note.starts_with('!'), "{}", a.note);
    assert_eq!(a.project.last_step(), "extrude height 2");
}

#[test]
fn a_lesson_made_before_keeps_the_old_start() {
    let mut a = app(&format!("{TWO}; key e; key 5; key enter"));
    a.theatre.old_ways = true;
    a.script("activate row S; key e").unwrap();
    assert!(!a.pull_nothing(), "{}", a.note);
    assert_eq!(a.doc().taken_region_ids().len(), 2);
}

#[test]
fn a_face_over_the_region_does_not_keep_the_first_click() {
    let mut a = app(&format!("{TWO}; key e; key 5; key enter; activate row S; key e; click point 5 5 5"));
    assert!(!a.pull_nothing(), "{}", a.note);
    assert_eq!(a.doc().taken_region_ids().len(), 1, "{}", a.note);
    assert_eq!(a.pull().map(|p| p.h), Some(0.0), "{}", a.note);
    a.script("key esc").unwrap();
    assert!(a.pull().is_none());
}
