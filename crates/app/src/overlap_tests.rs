// what a pull begins with where shapes overlap, and what a click on a region does
use crate::app::App;
use crate::doc::Op;
use crate::settings::Settings;
use std::f64::consts::PI;

fn app(text: &str) -> App {
    let mut a = App::new(Settings::defaults());
    a.script(&format!("size 1000 700; {text}")).unwrap();
    assert!(!a.note.starts_with('!'), "{}", a.note);
    a
}
fn area(a: &App) -> f64 {
    a.doc().taken_region_ids().iter().map(|i| a.doc().cell_area(i)).sum()
}
#[track_caller]
fn near(a: f64, b: f64) {
    assert!((a - b).abs() < 1e-6 * b.abs().max(1.0), "{a} and not {b}");
}
const PLATE: &str = "rect from 0 0 to 60 40; make height 6; activate row Part.1; sketch add on 1 face top";
const SLOT: &str = "rect from 20 16 to 40 24; circle at 20 20 radius 4; circle at 40 20 radius 4";
const FULL: f64 = 160.0 + PI * 16.0;

#[test]
fn a_slot_of_a_rectangle_and_two_circles_is_one_slot() {
    let mut a = app(&format!("{PLATE}; {SLOT}; key e"));
    near(area(&a), FULL);
    assert!(a.pull_set(-6.0, Op::Cut), "{}", a.note);
    a.pull_end(true);
    near(a.part_doc().part.as_ref().unwrap().volume, 14400.0 - 6.0 * FULL);
    assert!(a.project.last_step().starts_with("extrude height 6 cut regions at "), "{}", a.project.last_step());
    // drawn on no part: one part of its own, not three
    let mut a = app(&format!("{SLOT}; key e"));
    assert!(a.pull_set(5.0, Op::New), "{}", a.note);
    a.pull_end(true);
    near(a.part_doc().part.as_ref().unwrap().volume, 5.0 * FULL);
    assert_eq!(a.project.nodes.iter().filter(|n| n.name.starts_with("Part")).count(), 1);
    // with Through
    let mut a = app(&format!("{PLATE}; {SLOT}; key e"));
    let p = a.pull().unwrap();
    assert!(a.pull_all_through(p), "{}", a.note);
    a.pull_end(true);
    assert!(a.project.last_step().starts_with("extrude cut through regions at "), "{}", a.project.last_step());
    a.script("edit sketch 1; extrude height 9").unwrap();
    near(a.part_doc().part.as_ref().unwrap().volume, 9.0 * (2400.0 - FULL));
}

#[test]
fn holes_stay_holes_and_lines_of_before_mean_what_they_meant() {
    // a circle in the slot, and the slot in a larger outline: every second shape is a hole
    let a = app(&format!("rect from 0 0 to 60 40; {SLOT}; circle at 30 20 radius 2; key e"));
    near(area(&a), 2400.0 - FULL + PI * 4.0);
    // a circle inside a rectangle crosses nothing: nothing is chosen, no word is written
    let mut a = app("rect from 0 0 to 60 40; circle at 30 20 radius 2; key e");
    assert!(a.doc().chosen_cells().is_none());
    a.pull_set(5.0, Op::New);
    a.pull_end(true);
    assert_eq!(a.project.last_step(), "make height 5");
    // the window of four crossing bars lies in none of them
    let a = app("rect from 0 0 to 40 5; rect from 0 25 to 40 30; rect from 5 -5 to 10 35; rect from 30 -5 to 35 35; key e");
    near(area(&a), 4.0 * 200.0 - 4.0 * 25.0);
    // a typed line that names nothing is as it was (files): on a face every outline by itself, one after the other
    let a = app(&format!("{PLATE}; {SLOT}; extrude height 6 cut"));
    near(a.part_doc().part.as_ref().unwrap().volume, 14400.0 - 6.0 * FULL);
    assert_eq!(a.project.last_step(), "extrude height 6 cut");
}

#[test]
fn a_click_on_a_region_takes_it_or_leaves_it_out() {
    const FULL: f64 = 40.0 * 28.0 + PI * 196.0;
    let mut a = app("rect from 20 6 to 60 34; circle at 20 20 radius 14; circle at 60 20 radius 14; key e");
    // the outer half of the left circle
    let q = a.px([13.0, 20.0]);
    let click = format!("click {} {}", q[0], q[1]);
    a.script(&click).unwrap();
    near(area(&a), PI * 98.0);
    a.script(&click).unwrap();
    near(area(&a), PI * 98.0);
    let click = format!("ctrl on; {click}; ctrl off");
    a.script("key esc; key e").unwrap();
    a.script(&click).unwrap();
    near(area(&a), FULL - PI * 98.0);
    a.script(&click).unwrap();
    near(area(&a), FULL);
    // the regions that are taken are filled with the colour of what is done, the others are not
    let fills = |a: &mut App| {
        let mut c = crate::view::Canvas::new(1000, 700, a.look_for_sheet());
        a.regions_paint(&mut c);
        c.lines.len()
    };
    a.script("move 5 695").unwrap();
    let all = fills(&mut a);
    a.script(&click).unwrap();
    a.script("move 5 695").unwrap();
    assert!(all > 0 && fills(&mut a) < all);
}
