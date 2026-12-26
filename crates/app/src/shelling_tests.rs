// hollow parts: volumes, the steps they become, what is refused
use crate::app::App;
use crate::settings::Settings;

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
    let was = (a.project.recipe().len(), a.project.list());
    assert!(!a.run(l) && a.note.contains(says), "{l} -> {}", a.note);
    assert_eq!((a.project.recipe().len(), a.project.list()), was);
}
fn volume(a: &App) -> f64 {
    a.part_doc().part.as_ref().unwrap().volume
}
fn is(a: &App, want: f64) {
    assert!((volume(a) - want).abs() < 1e-5 * want, "{} {want}: {}", volume(a), a.note);
}

#[test]
fn a_box_becomes_a_tray() {
    let mut a = app("rect from 0 0 to 40 20; extrude height 15");
    ok(&mut a, "shell thickness 2 open near 20 10 15");
    is(&a, 12000.0 - 36.0 * 16.0 * 13.0);
    assert!(a.project.recipe().last().unwrap().contains("shell row \"Part.1\" thickness 2 open near 20 10 15 side in"));
    let hollow = a.project.recipe().join("\n");
    ok(&mut a, "undo");
    is(&a, 12000.0);
    // closed all round; outwards; two faces open
    ok(&mut a, "shell thickness 2");
    is(&a, 12000.0 - 36.0 * 16.0 * 11.0);
    ok(&mut a, "undo");
    ok(&mut a, "shell thickness 2 open near 20 10 15 side out");
    is(&a, 44.0 * 24.0 * 17.0 - 12000.0);
    ok(&mut a, "undo");
    ok(&mut a, "shell thickness 1 open near 20 10 15 open near 20 10 0");
    is(&a, (800.0 - 38.0 * 18.0) * 15.0);
    // steps after it, and read again
    let mut b = app("");
    b.open_text(&hollow).unwrap();
    is(&b, 12000.0 - 36.0 * 16.0 * 13.0);
    ok(&mut b, "sketch cut origin 20 0 8 x_axis 1 0 0 normal 0 -1 0");
    ok(&mut b, "circle radius 3");
    ok(&mut b, "extrude height 5");
    is(&b, 12000.0 - 36.0 * 16.0 * 13.0 - 9.0 * std::f64::consts::PI * 2.0);
}

#[test]
fn rounds_go_along_and_what_does_not_go_says_why() {
    let mut a = app("rect from 0 0 to 40 20; extrude height 15; fillet radius 4 near 0 0 5 near 40 0 5 near 0 20 5 near 40 20 5");
    ok(&mut a, "shell thickness 1.5 open near 20 10 15");
    let flat = |x: f64, y: f64, r: f64| x * y - (4.0 - std::f64::consts::PI) * r * r;
    is(&a, flat(40.0, 20.0, 4.0) * 15.0 - flat(37.0, 17.0, 2.5) * 13.5);
    ok(&mut a, "undo");
    ok(&mut a, "shell thickness 5 open near 20 10 15");
    assert!(a.note.contains("4 small faces of the part vanish"), "{}", a.note);
    is(&a, flat(40.0, 20.0, 4.0) * 15.0 - 300.0 * 10.0);
    ok(&mut a, "undo");
    no(&mut a, "shell thickness 12", "shell: ");
    no(&mut a, "shell", "thickness is missing");
    no(&mut a, "shell thickness 1 side up", "side is in or out");
    no(&mut a, "shell row \"Sketch.1\" thickness 1", "has no body");
    no(&mut a, "shell thickness 1 open face 99", "99");
    let mut b = app("");
    no(&mut b, "shell thickness 1", "no part is active");
    // the panel
    assert!(a.form_named("tool.shell", "Shell"));
    a.form_set(0, "1.5");
    a.form_set(1, "0 \"Part.1\"");
    let l = a.form_command().unwrap();
    assert_eq!(l, "shell thickness 1.5 open face 0 \"Part.1\"");
    ok(&mut a, &l);
}

#[test]
fn rounds_and_chamfers_go_over_corners_and_short_edges() {
    // all four edges on top of a block: mitred corners
    let mut a = app("rect from 0 0 to 40 20; extrude height 10");
    ok(&mut a, "fillet radius 2 near 20 0 10 near 40 10 10 near 20 20 10 near 0 10 10");
    assert!(a.note.contains("mitred at 4 corners"), "{}", a.note);
    let area = 4.0 * (1.0 - std::f64::consts::PI / 4.0);
    let mid = (4.0 * 1.0 - std::f64::consts::PI * (2.0 - 8.0 / (3.0 * std::f64::consts::PI))) / area;
    is(&a, 8000.0 - area * (120.0 - 8.0 * mid));
    ok(&mut a, "undo");
    // a side drawn in short straight pieces: one of them is named, the others go along
    let mut a = app("poly points 0 0 60 0 60 20 50 21 40 21.6 30 22 20 21.6 10 21 0 20; extrude height 10");
    ok(&mut a, "chamfer size 1 near 35 21.8 10");
    assert!(a.note.contains("goes over short edges"), "{}", a.note);
    ok(&mut a, "undo");
    ok(&mut a, "fillet radius 1.5 near 35 21.8 10");
    assert!(a.note.contains("goes over short edges and corners along 6 edges"), "{}", a.note);
    let text = a.project.recipe().join("\n");
    let v = volume(&a);
    let mut b = app("");
    b.open_text(&text).unwrap();
    is(&b, v);
}
