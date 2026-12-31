// a click on a face in the panels Fillet and Chamfer: the plate 4 x 4 of the lesson 2.6, hollow, with nine tubes under its roof
use crate::app::App;
use crate::settings::Settings;

const PLATE: &str = "up axis y
sketch xz origin_lines on
rect from -32 -32 to 32 32
make height 9.6
activate row \"Part.1\"
shell row \"Part.1\" thickness 3.2 open face 1 side in
activate row \"Part.1\"
sketch add origin 0 6.3999999999999995 0 x_axis 1 0 0 y_axis 0 0 1 normal 0 -1 0 origin_lines on
aux at 16 -27 dir 0 1
aux at -27 16 dir 1 0
circle at 0 0 radius 6.5
circle at 0 0 radius 4.8
circle at 16 0 radius 6.5
circle at 16 0 radius 4.8
circle at 0 16 radius 6.5
circle at 0 16 radius 4.8
circle at 16 16 radius 6.5
circle at 16 16 radius 4.8
mirrorpiece circle 2 3 6 7 about helper 1
mirrorpiece circle 4 5 6 7 10 11 about helper 0
extrude height 6.4 add";

// the floor inside, between four tubes
const FLOOR: &str = "click point 8 6.4 8";
// the rim round the open side
const RIM: &str = "click point 30.4 0 5";

fn go(a: &mut App, what: &str) {
    a.script(what).unwrap();
}

// what the lesson adds to it: the four upright edges inside rounded (the floor gets a smooth outline), then the rim of that outline
const UPRIGHTS: &str = "fillet radius 1 chain on edge 56 edge 57 edge 58 edge 59";
const OUTLINE: &str = "fillet radius 0.4 chain on edge 34";

fn app_with(more: &[&str]) -> App {
    let mut a = App::new(Settings::defaults());
    a.load(&[&[PLATE], more].concat().join("\n")).unwrap();
    go(&mut a, "size 1600 1200; view bottom; view fit");
    a
}

fn volume(a: &App) -> f64 {
    a.part_of(a.project.part).unwrap().volume
}

fn ticked(a: &App) -> usize {
    a.rounding().unwrap().on.len()
}

fn made(more: &[&str], tool: &str, word: &str, edges: usize) {
    let mut a = app_with(more);
    let v = volume(&a);
    go(&mut a, &format!("ui {tool}; {FLOOR}"));
    assert_eq!(ticked(&a), edges, "{}", a.note);
    go(&mut a, "key 0; key .; key 3; key enter; key enter");
    assert!(a.rounding().is_none(), "{}", a.note);
    let line = a.project.recipe().last().unwrap().clone();
    assert!(line.starts_with(word), "{line}");
    // the edges are inner ones: material comes in
    assert!(volume(&a) > v + 1.0, "{v} -> {}", volume(&a));
    assert!(a.run("prove") && !a.note.starts_with('!'), "{}", a.note);
    println!("{line}: {v:.3} -> {:.3}; {}", volume(&a), a.note);
}

#[test]
fn a_click_on_the_floor_takes_the_feet_of_nine_tubes_and_the_outline() {
    // the outline is one smooth run of four lines and four arcs
    made(&[UPRIGHTS], "model.fillet", "fillet radius 0.3 ", 17);
    made(&[UPRIGHTS], "model.chamfer", "chamfer size 0.3 ", 17);
}

#[test]
fn on_the_plate_of_the_lesson_the_outline_is_round_already_and_the_nine_feet_are_taken() {
    made(&[UPRIGHTS, OUTLINE], "model.fillet", "fillet radius 0.3 ", 9);
    made(&[UPRIGHTS, OUTLINE], "model.chamfer", "chamfer size 0.3 ", 9);
}

#[test]
fn sharp_corners_of_the_outline_are_refused_in_words_and_the_edges_stay_ticked() {
    let mut a = app_with(&[]);
    go(&mut a, &format!("ui model.fillet; {FLOOR}; key 1; key enter; key enter"));
    assert!(a.rounding().is_some() && ticked(&a) == 13, "{}", a.note);
    assert!(a.note.starts_with("! fillet: edge ") && a.note.contains("in a corner"), "{}", a.note);
}

#[test]
fn a_second_face_adds_its_edges_and_a_taken_face_lets_them_go() {
    let mut a = app_with(&[]);
    go(&mut a, &format!("ui model.fillet; {FLOOR}"));
    a.shift = true;
    go(&mut a, RIM);
    assert_eq!(ticked(&a), 21, "{}", a.note);
    go(&mut a, RIM);
    assert_eq!(ticked(&a), 13, "{}", a.note);
    assert!(a.note.starts_with("- face "), "{}", a.note);
    go(&mut a, FLOOR);
    assert_eq!(ticked(&a), 0, "{}", a.note);
    a.shift = false;
    // a click on nothing takes nothing
    go(&mut a, "click 1000 1150");
    assert_eq!(ticked(&a), 0, "{}", a.note);
}
