// Ctrl+Shift: the middle of what is under the mouse, and the same in a command
use crate::app::{App, Tool};
use crate::catching::Caught;
use crate::settings::Settings;

// a block 60 x 40 x 20 with a hole of 10 through it at 45 20, and a sketch on its top
fn app() -> App {
    let mut a = App::new(Settings::defaults());
    a.script("size 1255 1000; rect from 0 0 to 60 40; circle at 45 20 radius 5; extrude height 20; sketch add on 1 face top; key l").unwrap();
    assert!(!a.note.starts_with('!') && a.project.sketch_open(), "{}", a.note);
    a
}

fn top(a: &App) -> f64 {
    a.sketch_frame().o[2]
}

fn bottom(a: &App) -> f64 {
    a.part_of(a.project.part).unwrap().points.iter().map(|p| p[2]).fold(f64::MAX, f64::min)
}

fn flat(a: &App, x: f64, y: f64) -> [f64; 2] {
    crate::middle::in_plane(&a.sketch_frame(), [x, y, top(a)]).0
}

fn mouse(a: &mut App, p: [f64; 3]) -> (f64, f64) {
    let q = a.view.at(&p, a.size.0, a.size.1);
    a.script(&format!("move {} {}", q[0], q[1])).unwrap();
    (q[0], q[1])
}

fn near(a: [f64; 2], b: [f64; 2]) -> bool {
    (a[0] - b[0]).hypot(a[1] - b[1]) < 1e-6
}

fn held(a: &mut App) {
    a.script("ctrl on; shift on").unwrap();
}

#[test]
fn an_edge_a_rim_a_face_and_nothing() {
    let mut a = app();
    held(&mut a);
    let z = top(&a);
    // on the front edge, far from its middle
    let s = mouse(&mut a, [8.0, 0.0, z]);
    let m = a.middle_under(s.0, s.1).unwrap();
    assert!(m.word.starts_with("middle of edge ") && near(m.at, flat(&a, 30.0, 0.0)), "{} {:?}", m.word, m.at);
    assert_eq!(a.catch(s.0, s.1).unwrap().1, Caught::Middle);
    // on the rim of the hole
    let s = mouse(&mut a, [50.0, 20.0, z]);
    let m = a.middle_under(s.0, s.1).unwrap();
    assert!(m.word.starts_with("center of edge ") && near(m.at, flat(&a, 45.0, 20.0)), "{} {:?}", m.word, m.at);
    // inside the face
    let s = mouse(&mut a, [17.0, 13.0, z]);
    let m = a.middle_under(s.0, s.1).unwrap();
    assert!(m.word == "middle of the face" && near(m.at, flat(&a, 30.0, 20.0)), "{} {:?}", m.word, m.at);
    // nothing: the click does nothing
    a.script("move 1200 950").unwrap();
    assert!(a.middle_under(1200.0, 950.0).is_none() && a.catch(1200.0, 950.0).is_none());
    a.script("click 1200 950").unwrap();
    assert!(a.pending.is_empty() && a.note == crate::middle::NOTHING, "{}", a.note);
}

#[test]
fn a_click_takes_exactly_that_point_and_an_edge_below_is_projected() {
    let mut a = app();
    held(&mut a);
    let (z, low) = (top(&a), bottom(&a));
    let s = mouse(&mut a, [8.0, 0.0, low]);
    let m = a.middle_under(s.0, s.1).unwrap();
    assert!(m.word.ends_with(", projected") && near(m.at, flat(&a, 30.0, 0.0)), "{} {:?}", m.word, m.at);
    let s = mouse(&mut a, [50.0, 20.0, z]);
    a.script(&format!("click {} {}", s.0, s.1)).unwrap();
    assert!(a.pending.len() == 1 && near(a.pending[0], flat(&a, 45.0, 20.0)), "{:?} {}", a.pending, a.note);
}

#[test]
fn a_circle_of_the_sketch_and_a_line_of_it() {
    let mut a = app();
    let (c, p, q) = (flat(&a, 12.0, 12.0), flat(&a, 5.0, 30.0), flat(&a, 25.0, 34.0));
    a.script(&format!("circle at {} {} radius 4; line from {} {} to {} {}; key c", c[0], c[1], p[0], p[1], q[0], q[1])).unwrap();
    held(&mut a);
    let z = top(&a);
    let s = mouse(&mut a, [16.0, 12.0, z]);
    let m = a.middle_under(s.0, s.1).unwrap();
    assert!(m.word == "center of circle 0" && near(m.at, c), "{} {:?}", m.word, m.at);
    let s = mouse(&mut a, [10.0, 31.0, z]);
    let m = a.middle_under(s.0, s.1).unwrap();
    assert!(m.word == "middle of line 0" && near(m.at, flat(&a, 15.0, 32.0)), "{} {:?}", m.word, m.at);
}

#[test]
fn ctrl_alone_and_shift_alone_are_as_before() {
    let mut a = app();
    let z = top(&a);
    let s = mouse(&mut a, [8.0, 0.0, z]);
    let plain = a.catch(s.0, s.1).unwrap();
    a.script("ctrl on").unwrap();
    assert!(!a.middle_held());
    assert_eq!(a.catch(s.0, s.1).unwrap(), plain);
    a.script("ctrl off; shift on").unwrap();
    assert!(!a.middle_held());
    assert_eq!(a.catch(s.0, s.1).unwrap().1, Caught::Free);
    // with the tool Select nothing asks for a point
    a.script("ctrl on").unwrap();
    a.tool(Tool::Select);
    assert!(!a.middle_held());
}

/// the number the word at the mouse gives the thing at this point
fn number(a: &mut App, p: [f64; 3]) -> String {
    held(a);
    let s = mouse(a, p);
    let word = a.middle_under(s.0, s.1).unwrap().word;
    a.script("ctrl off; shift off").unwrap();
    word.rsplit(' ').next().unwrap().to_string()
}

#[test]
fn a_point_written_by_a_thing_in_a_command() {
    let mut a = app();
    let z = top(&a);
    let (edge, rim) = (number(&mut a, [8.0, 0.0, z]), number(&mut a, [50.0, 20.0, z]));
    assert!(a.run(&format!("line from middle of edge {edge} to centre of edge {rim}")), "{}", a.note);
    let (p, q) = a.sketch_doc().line(0);
    assert!(near(p, flat(&a, 30.0, 0.0)) && near(q, flat(&a, 45.0, 20.0)), "{p:?} {q:?}");
    // the log keeps numbers
    assert!(a.project.recipe().last().unwrap().starts_with("line from ") && !a.project.recipe().last().unwrap().contains("middle"));
    assert!(a.run("circle at middle of line 0 radius 2"), "{}", a.note);
    assert!(near(a.sketch_doc().circle(0).0, [(p[0] + q[0]) / 2.0, (p[1] + q[1]) / 2.0]));
    let face = {
        held(&mut a);
        let s = mouse(&mut a, [17.0, 13.0, z]);
        let f = a.pick_front(s.0, s.1).unwrap();
        a.script("ctrl off; shift off").unwrap();
        a.part_of(f.1).unwrap().face_of[f.2]
    };
    assert!(a.run(&format!("rect from middle of face {face} to centre of circle 0")), "{}", a.note);
    // refusals say what to write
    for (cmd, part) in [(format!("line from middle of edge {rim} to 0 0"), "write center of edge"), (format!("line from centre of edge {edge} to 0 0"), "write middle of edge"), (String::from("line from middle of edge 999 to 0 0"), "no straight or round edge 999")] {
        assert!(!a.run(&cmd) && a.note.contains(part), "{cmd}: {}", a.note);
    }
}
