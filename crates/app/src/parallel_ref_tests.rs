// parallel_ref.rs: the reference of "Parallel" is the line clicked last
use crate::app::{App, Mode, Tool};
use crate::doc::off_from;
use crate::settings::Settings;

type P = [f64; 2];

/// a sketch on XY with a level and an upright helper line through the origin (made with it), the tool Parallel open
fn open() -> App {
    let mut a = App::new(Settings::defaults());
    a.script("size 1600 1200; sketch xy origin_lines on; rect from -32 -32 to 32 32").unwrap();
    assert!(a.project.sketch_open(), "{}", a.note);
    a.mode = Mode::Sketch;
    a.key('q');
    assert!(a.tool == Tool::Parallel && a.base.is_none(), "{}", a.note);
    a
}

fn click(a: &mut App, p: P) {
    let q = a.px(p);
    a.script(&format!("click {} {}", q[0], q[1])).unwrap();
}

fn lines(a: &App) -> Vec<(P, P)> {
    a.sketch_doc().helpers().into_iter().map(|h| h.1).collect()
}

/// is there exactly one helper line through both points
fn one_through(a: &App, p: P, q: P) -> bool {
    lines(a).iter().filter(|l| off_from(**l, p).abs() < 1e-6 && off_from(**l, q).abs() < 1e-6).count() == 1
}

fn base_through(a: &App, p: P, q: P) -> bool {
    a.base.is_some_and(|l| off_from(l, p).abs() < 1e-6 && off_from(l, q).abs() < 1e-6)
}

#[test]
fn a_click_on_another_line_takes_it_and_adds_nothing() {
    let mut a = open();
    let before = lines(&a).len();
    click(&mut a, [0.0, -29.0]);
    assert!(base_through(&a, [0.0, 0.0], [0.0, 1.0]), "{:?} {}", a.base, a.note);
    click(&mut a, [8.0, -29.0]);
    assert_eq!(lines(&a).len(), before + 1, "{}", a.note);
    // the fault: this made a second upright line through -29 0
    click(&mut a, [-29.0, 0.0]);
    assert_eq!(lines(&a).len(), before + 1, "{:?} {}", lines(&a), a.note);
    assert!(a.tool == Tool::Parallel && base_through(&a, [0.0, 0.0], [1.0, 0.0]), "{:?}", a.base);
    assert_eq!(a.parallel_of().as_deref(), Some("parallel of the level origin line"));
    // parallels after that belong to the new line
    click(&mut a, [-29.0, 8.0]);
    click(&mut a, [-29.0, 24.0]);
    assert!(one_through(&a, [0.0, 8.0], [5.0, 8.0]) && one_through(&a, [0.0, 24.0], [5.0, 24.0]), "{:?}", lines(&a));
    assert_eq!(lines(&a).len(), before + 3);
    // and back: a parallel made before is a line like any other
    click(&mut a, [8.0, -18.0]);
    assert!(base_through(&a, [8.0, 0.0], [8.0, 1.0]), "{:?} {}", a.base, a.note);
    assert!(a.parallel_of().unwrap().starts_with("parallel of helper line "), "{:?}", a.parallel_of());
    // a drawn line too
    click(&mut a, [32.0, 17.0]);
    assert!(base_through(&a, [32.0, 0.0], [32.0, 1.0]), "{:?} {}", a.base, a.note);
    assert!(a.parallel_of().unwrap().starts_with("parallel of line "), "{:?}", a.parallel_of());
    assert_eq!(lines(&a).len(), before + 3);
}

#[test]
fn a_point_off_the_line_that_is_caught_is_a_point() {
    let mut a = open();
    click(&mut a, [0.0, -18.0]);
    let before = lines(&a).len();
    // the corner of the rectangle: an end, two drawn lines run through it
    click(&mut a, [32.0, 32.0]);
    assert!(lines(&a).len() == before + 1 && one_through(&a, [32.0, 0.0], [32.0, 1.0]), "{:?} {}", lines(&a), a.note);
    assert!(base_through(&a, [0.0, 0.0], [0.0, 1.0]), "{:?}", a.base);
}

#[test]
fn with_a_distance_typed_a_click_says_its_side_also_on_a_line() {
    let mut a = open();
    click(&mut a, [0.0, -18.0]);
    let before = lines(&a).len();
    a.key('7');
    // (on the level line, right of the upright one)
    click(&mut a, [18.0, 0.0]);
    assert!(one_through(&a, [7.0, 0.0], [7.0, 1.0]) && lines(&a).len() == before + 1, "{:?} {}", lines(&a), a.note);
    assert!(base_through(&a, [0.0, 0.0], [0.0, 1.0]), "{:?}", a.base);
    // the number is used up: the next click on that line takes it
    click(&mut a, [18.0, 0.0]);
    assert!(base_through(&a, [0.0, 0.0], [1.0, 0.0]) && lines(&a).len() == before + 1, "{:?} {}", a.base, a.note);
}

#[test]
fn esc_lets_the_line_go_and_then_ends_the_tool() {
    let mut a = open();
    click(&mut a, [0.0, -18.0]);
    a.key('\x1b');
    assert!(a.tool == Tool::Parallel && a.base.is_none(), "{}", a.note);
    a.key('\x1b');
    assert!(a.tool == Tool::Select);
    // a number that is typed goes first
    let mut a = open();
    click(&mut a, [0.0, -18.0]);
    a.key('5');
    a.key('\x1b');
    assert!(a.base.is_some());
}

#[test]
fn another_line_under_the_mouse_is_offered() {
    let mut a = open();
    click(&mut a, [0.0, -18.0]);
    let shot = |a: &mut App, p: P| {
        let q = a.px(p);
        a.script(&format!("move {} {}", q[0], q[1])).unwrap();
        let mut c = crate::view::Canvas::new(a.size.0, a.size.1, a.look_for_sheet());
        a.parallel_offer(&mut c)
    };
    assert!(shot(&mut a, [-18.0, 0.0]));
    assert!(!shot(&mut a, [0.0, -10.0]));
    assert!(!shot(&mut a, [-18.0, 7.0]));
}
