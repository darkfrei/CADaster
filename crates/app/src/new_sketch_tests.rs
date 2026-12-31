// the panel of the button New: every way with its picks, what is picked before the button, and that the view goes there
use super::*;
use crate::app::Mode;
use crate::settings::Settings;

const BLOCK: &str = "rect from 0 0 to 50 40; extrude height 20; key v";

fn app(cmds: &str) -> App {
    let mut a = App::new(Settings::defaults());
    a.script(&format!("size 1255 1000; {cmds}")).unwrap();
    a.mode = Mode::Model;
    a.script("view corner; view fit").unwrap();
    a
}

fn spot(a: &App, p: V3) -> (f64, f64) {
    let q = a.view.at(&p, a.size.0, a.size.1);
    (q[0], q[1])
}

fn click(a: &mut App, p: V3) {
    let q = spot(a, p);
    a.script(&format!("click {} {}", q.0, q.1)).unwrap();
}

fn last(a: &App) -> String {
    a.project.recipe().last().cloned().unwrap_or_default()
}

fn way(a: &mut App, k: usize) {
    a.script("ui sketch.new").unwrap();
    assert!(a.form_named(TOOL, WAYS[k]), "{}", a.note);
    assert_eq!(a.new_sketch_way(), Some(k));
}

// the new sketch is open, empty, with its two helper lines; the panel is gone, the tool draws and the view looks straight at it
fn made(a: &App, o: V3, n: V3) {
    let f = a.sketch_frame();
    let near = |a: V3, b: V3| (0..3).all(|k| (a[k] - b[k]).abs() < 1e-6);
    assert!(near(f.o, o) && near(f.n, n), "{:?} {:?}: {} {} {:?}", f.o, f.n, last(a), a.note, (0..9).map(|k| a.new_value(k)).collect::<Vec<_>>());
    assert!(a.project.sketch_open() && a.sketch_doc().aux().len() == 2 && a.new_sketch_way().is_none(), "{}", a.note);
    assert_eq!((a.mode, a.tool), (Mode::Sketch, Tool::Rect));
    assert!((0..3).all(|k| (a.view.turn[2][k] - n[k]).abs() < 1e-6), "the view looks at it: {:?}", a.view.turn);
}

#[test]
fn new_opens_the_ways_and_makes_nothing_by_itself() {
    for set in ["default", "direct"] {
        let mut a = app(&format!("ribbon set {set}"));
        let n = a.project.recipe().len();
        a.script("ui sketch.new").unwrap();
        assert_eq!((a.new_sketch_way(), a.project.recipe().len()), (Some(0), n), "{set}: {}", a.note);
        a.frame();
        a.key('\x1b');
        assert!(a.new_sketch_way().is_none() && a.project.recipe().len() == n);
    }
}

#[test]
fn on_a_plane_of_the_origin() {
    // (a place on each that no other plane hides: every plane reaches past the origin)
    for (name, n) in [("XY", [0.0, 0.0, 1.0]), ("XZ", [0.0, -1.0, 0.0]), ("YZ", [1.0, 0.0, 0.0])] {
        let mut a = app("");
        way(&mut a, 0);
        let shown = a.planes_shown().into_iter().find(|p| p.name == name).unwrap();
        let at = (0..400).map(|k| [(k % 20) as f64, (k / 20) as f64].map(|v| (v / 9.5 - 1.0) * shown.piece[2] * 0.95)).map(|p| shown.frame.at(p[0], p[1], 0.0)).find(|p| {
            let q = spot(&a, *p);
            !a.in_panel(q.0, q.1) && !crate::panels::over(&a, q.0, q.1) && a.plane_under(q.0, q.1).as_deref() == Ok(name)
        }).expect(name);
        a.frame();
        click(&mut a, at);
        assert_eq!(last(&a), format!("sketch {} origin_lines on", name.to_lowercase()), "{}", a.note);
        made(&a, [0.0; 3], n);
        // one command, one step back
        assert!(a.run("undo") && a.project.nodes.is_empty());
    }
}

#[test]
fn on_a_flat_face_clicked_after_the_button_or_picked_before() {
    let top = [25.0, 20.0, 20.0];
    let mut a = app(BLOCK);
    way(&mut a, 0);
    click(&mut a, top);
    assert_eq!(last(&a), "sketch add on 1 face top origin_lines on", "{}", a.note);
    made(&a, a.sketch_frame().o, [0.0, 0.0, 1.0]);
    // picked first: it stands in the field, Enter makes the sketch
    let mut a = app(BLOCK);
    click(&mut a, top);
    a.script("ui sketch.new").unwrap();
    assert!(a.new_value(0).starts_with("face ") && a.note.contains("Enter makes it"), "{} {}", a.new_value(0), a.note);
    a.form_set(1, "1");
    a.frame();
    a.script("key enter").unwrap();
    assert_eq!(last(&a), "sketch cut on 1 face top origin_lines on", "{}", a.note);
    // a plane of its own in the same place: what is pulled is a part of its own
    let mut a = app(BLOCK);
    way(&mut a, 0);
    a.form_set(1, "2");
    click(&mut a, top);
    assert!(last(&a).starts_with("sketch origin 25 20 20 "), "{} {}", last(&a), a.note);
    // a sketch, picked in the tree or by its plane
    let mut a = app("sketch origin 0 0 30 normal 0 0 1 name Top; select row \"Top.1\"");
    a.script("ui sketch.new; key enter").unwrap();
    assert!(last(&a).starts_with("sketch origin 0 0 30 "), "{} {}", last(&a), a.note);
}

#[test]
fn a_round_face_is_refused_and_its_axis_is_a_way() {
    let mut a = app("circle at 0 0 radius 20; extrude height 30; key v");
    way(&mut a, 0);
    let q = spot(&a, [0.0, 0.0, 15.0]);
    assert!(a.plane_under(q.0, q.1).unwrap_err().contains("round"));
    let n = a.project.recipe().len();
    a.script(&format!("click {} {}; key esc; click {} {}", q.0, q.1, q.0, q.1)).unwrap();
    assert!(a.project.recipe().len() == n && a.face.is_some(), "{}", a.note);
    // the round face is picked: the way through its axis makes the sketch at once
    a.script("ui sketch.new").unwrap();
    a.form_named(TOOL, WAYS[5]);
    assert!(a.project.recipe().len() > n && a.section && a.sketch_frame().n[2].abs() < 1e-9, "{}", a.note);
}

#[test]
fn at_a_distance_from_a_plane() {
    for (typed, z) in [("12", 32.0), ("-5", 15.0)] {
        let mut a = app(BLOCK);
        way(&mut a, 1);
        click(&mut a, [25.0, 20.0, 20.0]);
        assert!(a.new_plane().is_err() && a.note.starts_with("From: face"), "{}", a.note);
        typed.chars().for_each(|c| a.key(c));
        // (0.0.130: a typed number waits for its confirmation: the field shows it, the form does not hold it yet)
        assert!(a.new_value(1).is_empty() && a.pui.entry.shown(true, "") == typed, "{:?}", a.pui.entry.text);
        a.frame();
        a.script("key enter").unwrap();
        made(&a, [25.0, 20.0, z], [0.0, 0.0, 1.0]);
        let mut b = App::new(Settings::defaults());
        b.load(&a.project_text()).unwrap();
        assert_eq!(b.project.recipe(), a.project.recipe());
    }
}

#[test]
fn by_a_point_and_a_direction() {
    // a second point: square to the diagonal
    let mut a = app(BLOCK);
    way(&mut a, 2);
    click(&mut a, [50.0, 0.0, 20.0]);
    assert_eq!((0..3).map(|k| a.new_value(k)).collect::<Vec<_>>(), ["50", "0", "20"], "{}", a.note);
    click(&mut a, [0.0, 40.0, 20.0]);
    let l = 50.0f64.hypot(40.0);
    made(&a, [50.0, 0.0, 20.0], [-50.0 / l, 40.0 / l, 0.0]);
    // an edge: the sketch stands square to it
    let mut a = app(BLOCK);
    way(&mut a, 2);
    click(&mut a, [50.0, 0.0, 20.0]);
    click(&mut a, [25.0, 0.0, 20.0]);
    assert!(a.sketch_frame().n[0].abs() > 0.999, "{} {}", last(&a), a.note);
    // a flat face: its normal
    let mut a = app(BLOCK);
    way(&mut a, 2);
    click(&mut a, [50.0, 0.0, 20.0]);
    click(&mut a, [25.0, 20.0, 20.0]);
    made(&a, [50.0, 0.0, 20.0], [0.0, 0.0, 1.0]);
}

#[test]
fn through_three_points() {
    let mut a = app(BLOCK);
    // (Fit fills 0.8 of the work area: this test clicks beside or round the body, so it asks for less)
    a.script("set view.fit_fill 0.5; view fit").unwrap();
    way(&mut a, 3);
    for (k, p) in [[0.0, 0.0, 20.0], [50.0, 0.0, 20.0], [0.0, 40.0, 20.0]].into_iter().enumerate() {
        assert_eq!(a.project.recipe().len(), 2, "{k}: {}", a.note);
        let q = spot(&a, p);
        assert!(!a.in_panel(q.0, q.1) && !crate::panels::over(&a, q.0, q.1), "{k}: {q:?} lies under the panel");
        click(&mut a, p);
    }
    made(&a, [0.0, 0.0, 20.0], [0.0, 0.0, 1.0]);
    assert_eq!(last(&a), "sketch origin 0 0 20 x_axis 1 0 0 y_axis 0 1 0 normal 0 0 1 origin_lines on");
    assert!(through([0.0; 3], [1.0, 0.0, 0.0], [2.0, 0.0, 0.0]).is_err_and(|e| e.contains("one line")));
    assert!(through([0.0; 3], [0.0; 3], [2.0, 0.0, 0.0]).is_err_and(|e| e.contains("first one")));
    // typed, and the ends of a sketch line and the origin as points
    let mut a = app("set view.fit_fill 0.5; sketch xz; line from 10 0 to 30 25; key v");
    a.mode = Mode::Model;
    way(&mut a, 3);
    click(&mut a, [10.0, 0.0, 0.0]);
    click(&mut a, [30.0, 0.0, 25.0]);
    assert_eq!((3..6).map(|k| a.new_value(k)).collect::<Vec<_>>(), ["30", "0", "25"], "{}", a.note);
    ["0", "10", "0"].iter().enumerate().for_each(|(k, v)| a.form_set(6 + k, v));
    a.script("key enter").unwrap();
    assert!(a.project.nodes.len() == 2 && last(&a).starts_with("sketch origin 10 0 0 "), "{} {}", last(&a), a.note);
}

#[test]
fn by_numbers_is_the_form_that_was_there() {
    let mut a = app("");
    way(&mut a, 0);
    a.form_named(TOOL, WAYS[4]);
    assert!(a.filling().is_some_and(|f| f.tool.id == "tool.plane"));
    // a number that is missing is named, no sketch comes on XY instead, and the click after it draws nothing
    let n = a.project.recipe().len();
    for (way, given, why) in [("Free plane", &[][..], "the origin"), ("Free plane", &[(0, "1"), (2, "5")], "is missing"), ("Direction", &[(0, "0"), (1, "0"), (2, "10")], "the direction"), ("Direction", &[], "the point"), ("Towards", &[(0, "0"), (1, "0"), (2, "10")], "looks to")] {
        assert!(a.form_named("tool.plane", way));
        (0..7).for_each(|k| a.form_set(k, given.iter().find(|g| g.0 == k).map_or("", |g| g.1)));
        a.script("key enter").unwrap();
        assert!(a.note.starts_with('!') && a.note.contains(why) && a.note.contains("missing"), "{way}: {}", a.note);
        a.script("key esc; click 640 500; click 700 560").unwrap();
        assert!(a.project.recipe().len() == n && a.project.nodes.is_empty(), "{way}: {:?}", a.project.recipe());
    }
    a.form_named("tool.plane", "Direction");
    ["0", "0", "10", "0", "0", "1"].iter().enumerate().for_each(|(k, v)| a.form_set(k, v));
    a.script("key enter").unwrap();
    made(&a, [0.0, 0.0, 10.0], [0.0, 0.0, 1.0]);
}
