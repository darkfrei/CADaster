// offset in a sketch: what is drawn, what the line keeps, pulling it
use crate::app::App;
use crate::settings::Settings;
use std::f64::consts::PI;

fn app(s: &str) -> App {
    let mut a = App::new(Settings::defaults());
    a.script(s).unwrap();
    assert!(!a.note.starts_with('!'), "{}", a.note);
    a
}
fn ok(a: &mut App, l: &str) {
    assert!(a.run(l), "{l} -> {}", a.note);
}
fn no(a: &mut App, l: &str, says: &str) {
    let log = a.project.recipe().len();
    assert!(!a.run(l) && a.note.contains(says), "{l} -> {}", a.note);
    assert_eq!(a.project.recipe().len(), log);
}
fn volume(a: &App) -> f64 {
    a.part_doc().part.as_ref().unwrap().volume
}

#[test]
fn the_outline_of_a_stroke_is_pulled() {
    // an F: an upright and two level strokes
    let mut a = app("line from 0 0 to 0 20; line from 0 20 to 5 20; line from 5 10 to 0 10");
    ok(&mut a, "offset distance 1");
    assert!(a.note.contains("auxiliary now") && a.note.contains("by default: side around, corners round, source aux"), "{}", a.note);
    let l = a.project.recipe().last().unwrap().clone();
    assert!(l.starts_with("offset distance 1 side around corners round source aux line 0 line 1 line 2 as curves 1 "), "{l}");
    ok(&mut a, "extrude height 2");
    // upright 40, top 10 less the common 1, bar 8; a quarter round at the corner, three round ends
    let want = 2.0 * (57.0 + 1.75 * PI);
    assert!((volume(&a) - want).abs() < 1e-5, "{} {want}", volume(&a));
    // read again it is the same
    let text = a.project.recipe().join("\n");
    let mut b = app("");
    b.open_text(&text).unwrap();
    assert_eq!(b.project.list(), a.project.list());
}

#[test]
fn an_outline_goes_out_and_in() {
    let mut a = app("rect from 0 0 to 40 20");
    ok(&mut a, "offset distance 3 side in");
    ok(&mut a, "extrude height 2");
    // a frame
    assert!((volume(&a) - 2.0 * (800.0 - 34.0 * 14.0)).abs() < 1e-6, "{}", volume(&a));
    let mut a = app("rect from 0 0 to 40 20; circle at 20 10 radius 5");
    ok(&mut a, "offset distance 2 circle 0 source aux");
    assert_eq!((a.sketch_doc().line_count(), a.sketch_doc().circle_count(), a.sketch_doc().circle(1).1), (4, 2, 7.0));
    ok(&mut a, "offset distance 2 line 1 corners sharp");
    assert_eq!(a.sketch_doc().line_count(), 8);
    ok(&mut a, "offset distance 2 line 1");
    assert_eq!(a.sketch_doc().line_count(), 16, "four sides, four arcs");
    no(&mut a, "offset distance 11 side in line 0", "narrower than twice that");
    no(&mut a, "offset distance 1 line 99", "no line 99");
    no(&mut a, "offset distance 1 circle 0", "circle 0 is a helper");
    no(&mut a, "offset distance -1", "above 0");
    no(&mut a, "offset side out", "distance is missing");
    let mut a = app("chain points 0 0 10 0 10 10");
    no(&mut a, "offset distance 1 side out", "is open");
    ok(&mut a, "offset distance 1 side left");
    assert_eq!(a.sketch_doc().line_count(), 4);
    let mut a = app("ellipse at 0 0 radii 20 8");
    no(&mut a, "offset distance 1", "draw it with arcs");
    let mut a = app("");
    no(&mut a, "offset distance 1", "no sketch is open");
}

#[test]
fn the_panel_writes_it() {
    let mut a = app("rect from 0 0 to 40 20");
    assert!(a.form_named("tool.offset", "Outline"));
    a.form_set(0, "1.5");
    let l = a.form_command().unwrap();
    assert_eq!(l, "offset distance 1.5 side out");
    ok(&mut a, &l);
}
