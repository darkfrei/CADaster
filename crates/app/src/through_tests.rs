// a tool works through the rows that are chosen (through.rs, through_panel.rs), and `own`: the owner's test of 2026-12-24 in its three
// rows (a plate 200 x 200 x 10, a circle D50 at its centre pulled as a cut, an instance moved by 20 mm), by commands and by clicks
use crate::app::{App, Mode};
use crate::project::Kind;
use crate::settings::Settings;
use std::f64::consts::PI;

const PLATE: &str = "part name Plate; rect from -100 -100 to 100 100; extrude height 10";
/// the plate, the sketch on its top, and the instance 20 mm aside
const OWNER: &str = "part name Plate; rect from -100 -100 to 100 100; extrude height 10; sketch cut on 1 face top; circle at 0 0 radius 25; instance row Plate.1; place dx 20 row Plate.1.1";
const FULL: f64 = 400000.0;

fn one() -> f64 {
    FULL - PI * 625.0 * 10.0
}

/// two holes D50 whose centres are 20 mm apart: both discs less the lens they share
fn two() -> f64 {
    let (r, d) = (25.0f64, 20.0f64);
    let lens = 2.0 * r * r * (d / (2.0 * r)).acos() - d / 2.0 * (4.0 * r * r - d * d).sqrt();
    FULL - 10.0 * (2.0 * PI * r * r - lens)
}

fn app(text: &str) -> App {
    let mut a = App::new(Settings::defaults());
    a.script("size 1300 800").unwrap();
    go(&mut a, text);
    a
}

/// lines one after the other, none may be refused
fn go(a: &mut App, text: &str) {
    for l in text.split(';').map(str::trim).filter(|l| !l.is_empty()) {
        a.script(l).unwrap();
        assert!(!a.note.starts_with('!'), "{l}: {}", a.note);
    }
}

fn no(a: &mut App, line: &str, why: &str) {
    let log = a.project.recipe().to_vec();
    let was = a.project.inner();
    assert!(!a.run(line) && a.note.contains(why), "{line}: {}", a.note);
    assert_eq!(log, a.project.recipe(), "{line}");
    assert_eq!(was, a.project.inner(), "{line}");
}

fn row(a: &App, name: &str) -> usize {
    a.project.at_label(name).unwrap_or_else(|| panic!("no row {name}: {}", a.project.list()))
}

fn vol(a: &App, name: &str) -> f64 {
    a.project.doc_at(row(a, name)).unwrap().part.as_ref().unwrap().volume
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-3
}

/// is there a hole D50 through the shown body of this row with its axis at x, 0 (its rim is there, and no material inside)
fn hole_at(a: &App, name: &str, x: f64) -> bool {
    let p = a.project.placed[row(a, name)].as_ref().unwrap();
    let far = |q: &[f64; 3]| (q[0] - x).hypot(q[1]);
    p.points.iter().filter(|q| (far(q) - 25.0).abs() < 1e-6).count() > 6 && p.points.iter().all(|q| far(q) > 25.0 - 1e-6)
}

fn last(a: &App) -> &str {
    a.project.last_step()
}

/// the project made again from its log is the same
fn again(a: &App) {
    let mut b = App::new(Settings::defaults());
    b.load(&a.project_text()).unwrap();
    assert_eq!(a.project.inner(), b.project.inner());
}

/// one undo, and it is as it was
fn undone(a: &mut App, was: &str) {
    go(a, "undo");
    assert_eq!(a.project.inner(), was);
}

// ---------------------------------------------------------------- the owner's three rows, typed

#[test]
fn nothing_selected_the_first_active_as_ever() {
    let mut a = app(OWNER);
    go(&mut a, "select off; extrude height 10 cut");
    assert!(near(one(), 380365.046) && near(vol(&a, "Plate.1"), one()), "{}", a.note);
    assert!(hole_at(&a, "Plate.1", 0.0) && hole_at(&a, "Plate.1.1", 20.0));
    // the line of the log is that of before
    assert_eq!(last(&a), "extrude height 10 cut");
    again(&a);
}

#[test]
fn the_second_selected_the_sketch_is_taken_in_its_place() {
    let mut a = app(OWNER);
    let was = a.project.inner();
    go(&mut a, "select row Plate.1.1; extrude height 10 cut");
    assert!(near(vol(&a, "Plate.1"), one()), "{}", a.note);
    // under the sketch at the second, 20 mm aside at the first
    assert!(hole_at(&a, "Plate.1.1", 0.0) && hole_at(&a, "Plate.1", -20.0));
    assert_eq!(last(&a), "extrude height 10 cut row \"Plate.1.1\"");
    assert!(a.note.contains("cut into the model Plate, once: under the sketch at Plate.1.1; shown on 2 instances"), "{}", a.note);
    // it is an instance as before: one model
    assert!(matches!(a.project.nodes[row(&a, "Plate.1.1")].kind, Kind::Instance(s) if s == row(&a, "Plate.1")));
    again(&a);
    undone(&mut a, &was);
}

#[test]
fn the_second_active_is_the_same() {
    let mut a = app(OWNER);
    go(&mut a, "select off; activate row Plate.1.1");
    assert!(a.note.contains("active: Plate.1.1, an instance of Plate.1: what is done here is done to the model and shows on 2 instances"), "{}", a.note);
    assert_eq!(a.project.part, row(&a, "Plate.1.1"));
    go(&mut a, "activate row Sketch.2; select off; extrude height 10 cut");
    assert!(near(vol(&a, "Plate.1"), one()) && hole_at(&a, "Plate.1.1", 0.0) && hole_at(&a, "Plate.1", -20.0), "{}", a.note);
    assert_eq!(a.project.part, row(&a, "Plate.1.1"), "it stays the active one");
    again(&a);
}

#[test]
fn both_selected_two_holes_in_the_model() {
    let mut a = app(OWNER);
    let was = a.project.inner();
    go(&mut a, "select row \"Plate.1\" \"Plate.1.1\"; extrude height 10 cut");
    assert!(near(vol(&a, "Plate.1"), two()), "{} {} {}", vol(&a, "Plate.1"), two(), a.note);
    assert_eq!(vol(&a, "Plate.1"), vol(&a, "Plate.1.1"));
    assert_eq!(last(&a), "extrude height 10 cut row \"Plate.1\" \"Plate.1.1\"");
    assert!(a.note.contains("cut into the model Plate, twice: under the sketch at Plate.1 and Plate.1.1; shown on 2 instances"), "{}", a.note);
    assert_eq!(a.project.doc_at(row(&a, "Plate.1")).unwrap().sketches().0.len(), 3);
    again(&a);
    undone(&mut a, &was);
}

// ---------------------------------------------------------------- the same with a sketch that lies on no part

const FREE: &str = "part name Plate; rect from -100 -100 to 100 100; extrude height 10; instance row Plate.1; place dx 20 row Plate.1.1; sketch origin 0 0 10 normal 0 0 1; circle at 0 0 radius 25; select off";

#[test]
fn a_free_sketch_changes_what_is_selected_or_active() {
    for (before, x, v) in [("", 0.0, one()), ("activate row Plate.1.1; activate row Sketch.2; select off", -20.0, one()), ("select row Plate.1.1", -20.0, one())] {
        let mut a = app(FREE);
        go(&mut a, before);
        go(&mut a, "extrude height 10 cut");
        assert!(near(vol(&a, "Plate.1"), v) && hole_at(&a, "Plate.1", x), "{before}: {}", a.note);
        again(&a);
    }
    let mut a = app(FREE);
    go(&mut a, "select row \"Plate.1\" \"Plate.1.1\"; extrude height 10 cut");
    assert!(near(vol(&a, "Plate.1"), two()), "{}", a.note);
    // added: a pin on each, the second one inside the first body's outline
    let mut a = app(FREE);
    go(&mut a, "select row Plate.1.1; extrude height 5 add");
    assert!(near(vol(&a, "Plate.1"), FULL + PI * 625.0 * 5.0), "{}", a.note);
    // without add and cut a new part is made, and the selected one is not passed over in silence
    let mut a = app(FREE);
    go(&mut a, "select row Plate.1.1; extrude height 5");
    assert!(a.note.contains("the selected Plate.1.1 is not changed (add or cut does that)") && near(vol(&a, "Plate.1"), FULL), "{}", a.note);
    // from below, on the lower face
    let mut a = app(PLATE);
    go(&mut a, "sketch xy; circle at 0 0 radius 25; extrude height 4 cut");
    assert!(near(vol(&a, "Plate.1"), FULL - PI * 625.0 * 4.0), "{}", a.note);
}

#[test]
fn an_instance_that_is_turned() {
    // a hole 50 aside; the instance turned by 90 degrees about Z: the sketch at x = 50 lies at y = -50 of the model
    let mut a = app("part name Plate; rect from -100 -100 to 100 100; extrude height 10; instance row Plate.1; turn row Plate.1.1 axis z angle 90 center 0 0 0; place dx 300 row Plate.1.1; sketch origin 300 0 10 normal 0 0 1; circle at 50 0 radius 25; select row Plate.1.1; extrude height 10 cut");
    assert!(near(vol(&a, "Plate.1"), one()) && hole_at(&a, "Plate.1.1", 350.0), "{}", a.note);
    let p = a.project.placed[row(&a, "Plate.1")].as_ref().unwrap();
    assert!(p.points.iter().all(|q| (q[0]).hypot(q[1] + 50.0) > 25.0 - 1e-6));
    again(&a);
    // both selected and the tool in their common middle: the same place of the model once more, one step
    let mut a = app("part name Plate; rect from -100 -100 to 100 100; extrude height 10; instance row Plate.1; turn row Plate.1.1 axis z angle 90 center 0 0 0; sketch origin 0 0 10 normal 0 0 1; circle at 0 0 radius 25; select row \"Plate.1\" \"Plate.1.1\"; extrude height 10 cut");
    assert!(near(vol(&a, "Plate.1"), one()) && a.note.contains("nothing was left to do"), "{}", a.note);
    assert_eq!(a.project.doc_at(row(&a, "Plate.1")).unwrap().sketches().0.len(), 2);
    again(&a);
}

#[test]
fn parts_of_different_models_each_where_it_lies() {
    let mut a = app("part name Plate; rect from -100 -100 to 100 100; extrude height 10; copy row Plate.1; place dx 20 row Plate.2; sketch origin 0 0 10 normal 0 0 1; circle at 0 0 radius 25; select row \"Plate.1\" \"Plate.2\"");
    let was = a.project.inner();
    go(&mut a, "extrude height 10 cut");
    assert!(near(vol(&a, "Plate.1"), one()) && near(vol(&a, "Plate.2"), one()) && hole_at(&a, "Plate.1", 0.0) && hole_at(&a, "Plate.2", 0.0), "{}", a.note);
    again(&a);
    undone(&mut a, &was);
    // one of them cannot take it: nothing is changed
    go(&mut a, "place dz 3 row Plate.2; select row \"Plate.1\" \"Plate.2\"");
    no(&mut a, "extrude height 10 cut", "at Plate.2");
}

#[test]
fn what_cannot_be_is_refused_in_words() {
    let mut a = app(FREE);
    no(&mut a, "extrude height 5 row Plate.1.1", "say add or cut");
    no(&mut a, "extrude height 5 cut row Sketch.2", "is no part");
    no(&mut a, "extrude height 5 cut row Nothing", "no row named");
    let mut a = app("sketch xy; circle at 0 0 radius 25; select off");
    no(&mut a, "extrude height 5 cut", "nothing is selected or active");
    // an array: which of its members?
    let mut a = app(PLATE);
    go(&mut a, "array row Plate.1 line dx 300 count 3; sketch origin 0 0 10 normal 0 0 1; circle at 0 0 radius 25; select row Array.1");
    no(&mut a, "extrude height 10 cut", "is an array");
    // a member of it says where the tool stands
    let member = a.project.nodes.iter().position(|n| matches!(n.kind, Kind::Instance(_))).unwrap();
    let name = a.project.nodes[member].name.clone();
    go(&mut a, "sketch origin 300 0 10 normal 0 0 1; circle at 0 0 radius 25");
    go(&mut a, &format!("select row {name}; extrude height 10 cut"));
    assert!(near(vol(&a, "Plate.1"), one()) && hole_at(&a, "Plate.1", 0.0), "{}", a.note);
    // a bought part stays as it is
    let mut a = app("fasteners.bolt size M8 length 30; sketch xy; circle at 0 0 radius 2; select row \"Bolt M8x30.1\"");
    no(&mut a, "extrude height 5 cut", "standard part");
}

#[test]
fn an_older_file_means_what_it_meant() {
    // the word as_instance and `row` are new: without them the lines give the model of 0.0.84
    let text = app(OWNER).project_text();
    let mut b = App::new(Settings::defaults());
    b.load(&format!("{text}\nactivate row \"Plate.1.1\"\nactivate row \"Sketch.2\"\nextrude height 10 cut\n")).unwrap();
    assert_eq!(b.project.part, row(&b, "Plate.1"));
    assert!(hole_at(&b, "Plate.1", 0.0), "{}", b.note);
}

// ---------------------------------------------------------------- at the window

fn tree_click(a: &mut App, name: &str, word: &str) {
    let k = a.line_of(row(a, name)).unwrap();
    let y = (0..).map(|p| a.bar_h() + p as f64).find(|y| a.tree_at(*y).is_some_and(|l| a.rows().iter().position(|m| *m == l) == Some(k))).unwrap() + 4.0;
    a.script(&format!("{word} 100 {y}")).unwrap();
}

fn typed(a: &mut App, text: &str) {
    for c in text.chars() {
        a.script(&format!("key {c}")).unwrap();
    }
}

#[test]
fn the_three_rows_by_clicks() {
    for (rows, x, v) in [(vec![], 0.0, one()), (vec!["Plate.1.1"], -20.0, one()), (vec!["Plate.1", "Plate.1.1"], f64::NAN, two())] {
        let mut a = app(OWNER);
        go(&mut a, "select off; view corner; view fit");
        a.mode = Mode::Model;
        for (k, r) in rows.iter().enumerate() {
            a.shift = k > 0;
            tree_click(&mut a, r, "click");
        }
        a.shift = false;
        assert_eq!(a.picks.len(), rows.len(), "{}", a.note);
        a.script("key e").unwrap();
        assert!(a.pull().is_some(), "{}", a.note);
        // the outline is there before a height is typed, at both places for every step
        assert_eq!(a.project.outlines_through(&a.pull_places(), 0.0).len(), 48 * 2 * rows.len().max(1));
        typed(&mut a, "-10");
        let log = a.project.recipe().len();
        // (Tab takes the number: it is shown, nothing is written yet)
        a.script("key tab").unwrap();
        assert!(near(vol(&a, "Plate.1"), v) && a.project.recipe().len() == log, "{rows:?}: {}", a.note);
        assert!(a.note.contains("shown on 2 instances"), "{}", a.note);
        a.script("key enter").unwrap();
        assert!(near(vol(&a, "Plate.1"), v) && a.project.recipe().len() == log + 2, "{rows:?}: {}", a.note);
        assert!(x.is_nan() || hole_at(&a, "Plate.1", x), "{rows:?}");
        again(&a);
        // Esc leaves nothing behind
        a.script("undo").unwrap();
        assert!(near(vol(&a, "Plate.1"), FULL));
        a.script("key e").unwrap();
        typed(&mut a, "-10");
        a.script("key tab").unwrap();
        a.script("key esc").unwrap();
        assert!(near(vol(&a, "Plate.1"), FULL) && a.pull().is_none() && a.project.recipe().len() == log, "{}", a.note);
    }
}

#[test]
fn another_row_is_chosen_while_the_panel_is_open() {
    let mut a = app(OWNER);
    go(&mut a, "select off");
    a.mode = Mode::Model;
    a.script("key e").unwrap();
    typed(&mut a, "-10");
    a.script("key tab").unwrap();
    assert!(hole_at(&a, "Plate.1", 0.0));
    tree_click(&mut a, "Plate.1.1", "click");
    assert!(hole_at(&a, "Plate.1", -20.0), "{}", a.note);
    a.script("key enter").unwrap();
    assert!(last(&a).ends_with("row \"Plate.1.1\"") && hole_at(&a, "Plate.1", -20.0), "{}", a.note);
}

fn press(a: &mut App, what: &str) {
    let b = a.pull_boxes().into_iter().find(|b| b.4 == what).unwrap_or_else(|| panic!("no button {what}"));
    a.script(&format!("click {} {}", b.0 + 5.0, b.1 + 5.0)).unwrap();
}

#[test]
fn add_and_cut_in_the_panel_of_a_free_sketch() {
    let mut a = app(FREE);
    a.mode = Mode::Model;
    tree_click(&mut a, "Plate.1.1", "click");
    a.script("key e").unwrap();
    typed(&mut a, "10");
    a.script("key tab").unwrap();
    // a new part first; Cut takes the selected instance
    assert!(near(vol(&a, "Plate.1"), FULL));
    press(&mut a, "cut");
    assert!(near(vol(&a, "Plate.1"), one()) && hole_at(&a, "Plate.1.1", 0.0), "{}", a.note);
    // and back
    press(&mut a, "new");
    assert!(near(vol(&a, "Plate.1"), FULL), "{}", a.note);
    press(&mut a, "cut");
    a.script("key enter").unwrap();
    assert_eq!(last(&a), "extrude height 10 cut row \"Plate.1.1\"", "{}", a.note);
    assert!(near(vol(&a, "Plate.1"), one()));
    again(&a);
}

#[test]
fn a_double_click_on_a_face_of_the_instance_works_there() {
    let mut a = app("part name Plate; rect from -100 -100 to 100 100; extrude height 10; instance row Plate.1; place dx 300 row Plate.1.1; select off; view top; view fit");
    a.mode = Mode::Model;
    let q = a.view.at(&[330.0, 20.0, 10.0], a.size.0, a.size.1);
    a.script(&format!("dclick {} {}", q[0], q[1])).unwrap();
    assert!(a.project.sketch_open() && a.project.part == row(&a, "Plate.1.1"), "{}", a.note);
    assert_eq!(a.project.tied(a.project.open), Some(row(&a, "Plate.1.1")));
    // the sketch lies where the instance stands
    assert!((a.sketch_frame().o[0] - 300.0).abs() < 1e-9 || a.sketch_frame().o[0] >= 200.0, "{:?}", a.sketch_frame().o);
    let f = a.sketch_frame();
    go(&mut a, &format!("circle at {} {} radius 25; extrude height 10 cut", 300.0 * f.u[0] - f.o[0] * f.u[0], -f.o[1] * f.v[1]));
    assert!(near(vol(&a, "Plate.1"), one()) && hole_at(&a, "Plate.1", 0.0) && hole_at(&a, "Plate.1.1", 300.0), "{}", a.note);
    again(&a);
}

#[test]
fn a_fillet_goes_to_the_selected_part() {
    let two = "part name A; rect from 0 0 to 10 10; extrude height 5; part name B; rect from 20 0 to 40 10; extrude height 5; instance row A.1; place dy 30 row A.1.1; activate row B.1";
    let mut a = app(two);
    go(&mut a, "select row A.1.1; fillet radius 1 edge 1");
    assert!(vol(&a, "A.1") < 500.0 && near(vol(&a, "B.1"), 1000.0), "{}", a.note);
    again(&a);
    // the panel too
    let mut a = app(two);
    go(&mut a, "select row A.1.1");
    a.fillet_open(None);
    assert!(a.rounding().is_some() && a.project.part == row(&a, "A.1.1"), "{}", a.note);
    let mut a = app(two);
    go(&mut a, "select row \"A.1\" \"B.1\"");
    no(&mut a, "fillet radius 1 edge 1", "two models");
}

// ---------------------------------------------------------------- a part of its own

#[test]
fn an_instance_becomes_a_part_of_its_own() {
    let mut a = app(OWNER);
    go(&mut a, "extrude height 10 cut row Plate.1; part set row Plate.1 all material \"Steel S235\" coating zinc article 77 strength 8.8; instance row Plate.1; place dx 500 row Plate.1.2");
    let parts = a.project.parts_text(false);
    assert!(parts.starts_with("1 part on 1 model") && parts.contains("3 x Plate"), "{parts}");
    let was = a.project.inner();
    go(&mut a, "own row Plate.1.1");
    assert!(a.note.contains("Plate.2 is a part of its own now (it was Plate.1.1)") && a.note.contains("stands on 2 instances"), "{}", a.note);
    let i = row(&a, "Plate.2");
    assert!(matches!(a.project.nodes[i].kind, Kind::Part(_)) && a.project.nodes[i].shift == [20.0, 0.0, 0.0]);
    let parts = a.project.parts_text(false);
    assert!(parts.starts_with("2 parts on 2 models") && parts.contains("2 x Plate") && parts.contains("1 x Plate"), "{parts}");
    let w = a.project.words_of(i);
    assert_eq!((w.material.as_deref(), w.coating.as_deref(), w.article.as_deref(), w.strength.as_deref()), (Some("Steel S235"), Some("zinc"), Some("77"), Some("8.8")));
    // its history is there, and it goes its own way
    assert_eq!(a.project.doc_at(i).unwrap().history(), a.project.doc_at(row(&a, "Plate.1")).unwrap().history());
    again(&a);
    go(&mut a, "activate row Plate.2; select off; fillet radius 1 edge 1");
    assert!(vol(&a, "Plate.2") < one() - 0.1 && near(vol(&a, "Plate.1"), one()), "{}", a.note);
    go(&mut a, "undo");
    undone(&mut a, &was);
}

#[test]
fn own_with_a_name_sketches_and_several_rows() {
    let mut a = app(OWNER);
    go(&mut a, "move row Sketch.2 to Plate.1; own row Plate.1.1 sketches name Cover");
    assert!(a.project.at_label("Cover.1").is_some() && a.note.contains("with 1 sketch"), "{}", a.note);
    let i = row(&a, "Cover.1");
    let s = a.project.sketches_in(i);
    assert!(s.len() == 1 && a.project.pose_of(s[0]).1[0] == 20.0, "{}", a.project.list());
    assert_eq!(last(&a), "own row \"Plate.1.1\" sketches name Cover.1 exact_name");
    again(&a);
    // the copied sketch pulls into the new part
    let name = a.project.name_of(s[0]);
    go(&mut a, &format!("activate row {name}; select off; extrude height 10 cut"));
    assert!(near(vol(&a, "Cover.1"), one()) && near(vol(&a, "Plate.1"), FULL), "{}", a.note);
    // several: each of its own; the instances of an assembly
    let mut a = app(PLATE);
    go(&mut a, "assembly name Frame; move row Plate.1 to Frame; copy row Frame; own row Frame.2; instance row Plate.1; instance row Plate.1");
    assert!(matches!(a.project.nodes[row(&a, "Plate.2")].kind, Kind::Part(_)) && a.project.nodes[row(&a, "Plate.2")].parent == Some(row(&a, "Frame.2")), "{}", a.project.list());
    let (x, y) = (a.project.nodes.len() - 2, a.project.nodes.len() - 1);
    let was = a.project.inner();
    let line = format!("own row {} {}", a.project.name_of(x), a.project.name_of(y));
    go(&mut a, &line);
    assert!([x, y].iter().all(|&i| matches!(a.project.nodes[i].kind, Kind::Part(_))), "{}", a.project.list());
    again(&a);
    undone(&mut a, &was);
    no(&mut a, "own row Plate.1", "carries the model itself");
    no(&mut a, "own row Plate.2", "a part of its own already");
}

#[test]
fn own_of_a_part_that_a_tool_cuts() {
    // the tool stands at the first one: the new part keeps its hole, an instance of the tool stands at it
    let mut a = app(PLATE);
    go(&mut a, "part name Pin; circle at 0 0 radius 25; extrude height 10; cut row Plate.1 by Pin.1; instance row Plate.1; place dx 300 row Plate.1.1; own row Plate.1.1");
    assert!(near(vol(&a, "Plate.2"), one()) && hole_at(&a, "Plate.2", 300.0), "{}", a.note);
    assert!(near(vol(&a, "Plate.1"), one()));
    again(&a);
    // a bought part becomes an ordinary one
    let mut a = app("fasteners.bolt size M8 length 30; instance row \"Bolt M8x30.1\"; own row \"Bolt M8x30.1.1\"");
    assert!(a.note.contains("not a standard part any more"), "{}", a.note);
    again(&a);
    // a member of an array is refused
    let mut a = app(PLATE);
    go(&mut a, "array row Plate.1 line dx 300 count 3");
    let member = a.project.nodes.iter().position(|n| matches!(n.kind, Kind::Instance(_))).unwrap();
    let name = a.project.name_of(member);
    no(&mut a, &format!("own row {name}"), "is member");
}

#[test]
fn own_and_the_active_instance_in_a_full_file() {
    let mut a = app(OWNER);
    go(&mut a, "select row \"Plate.1\" \"Plate.1.1\"; extrude height 10 cut; instance row Plate.1; place dx 600 row Plate.1.2; own row Plate.1.1; activate row Plate.1.2");
    let dir = std::env::temp_dir().join(format!("cadaster-own-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("own.cdg");
    assert!(a.run(&format!("save file {}", file.display())), "{}", a.note);
    let mut b = App::new(Settings::defaults());
    b.open_any(&file);
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(a.project.inner(), b.project.inner(), "{}", b.note);
    assert!(near(vol(&b, "Plate.2"), two()) && b.project.part == row(&b, "Plate.1.2"), "{}", b.note);
}

#[test]
fn make_own_in_the_window() {
    // the panel Copy, its tab Make own: the selected row and the coming name are shown before OK
    let mut a = app(PLATE);
    go(&mut a, "instance row Plate.1; place dx 300 row Plate.1.1; select row Plate.1.1");
    a.mode = Mode::Model;
    assert!(a.form_named("tool.copy", "Make own"));
    assert_eq!(a.form_stands_for("own", "row", "").as_deref(), Some("Plate.1.1"));
    assert_eq!(a.form_stands_for("own", "name", "").as_deref(), Some("Plate.2"));
    a.script("key enter").unwrap();
    assert!(a.project.at_label("Plate.2").is_some() && a.filling().is_none(), "{}", a.note);
    assert_eq!(last(&a), "own row \"Plate.1.1\"");
    // the menu of the row, in the tree and in the view; a part has no such line
    for view in [false, true] {
        let mut a = app(PLATE);
        go(&mut a, "instance row Plate.1; place dx 300 row Plate.1.1; select off; view top; view fit");
        a.mode = Mode::Model;
        match view {
            true => {
                let q = a.view.at(&[330.0, 20.0, 10.0], a.size.0, a.size.1);
                a.script(&format!("rclick {} {}", q[0], q[1])).unwrap();
            }
            false => tree_click(&mut a, "Plate.1.1", "rclick"),
        }
        // (a part selected as a whole has the button; a face has no such line under More)
        let find = |a: &App, b| a.tool_boxes().into_iter().find(|x| x.0 == b).map(|x| x.1);
        use crate::app::right_menu::Button;
        if let Some(r) = find(&a, Button::Own) {
            a.script(&format!("click {} {}", r[0] + 20.0, r[1] + 10.0)).unwrap();
        } else {
            let r = find(&a, Button::More).unwrap_or_else(|| panic!("{}", a.note));
            a.script(&format!("click {} {}", r[0] + 20.0, r[1] + 10.0)).unwrap();
            let on = a.menu.unwrap().0;
            assert!(!a.menu_shown(on).iter().any(|l| l == crate::through_panel::OWN), "{:?}", a.menu_shown(on));
            // (the row of the part in the tree has the button)
            a.key('\x1b');
            a.script("select off").unwrap();
            tree_click(&mut a, "Plate.1.1", "rclick");
            let r = find(&a, Button::Own).unwrap_or_else(|| panic!("{:?} {}", a.tool_buttons(), a.note));
            a.script(&format!("click {} {}", r[0] + 20.0, r[1] + 10.0)).unwrap();
        }
        assert!(a.project.at_label("Plate.2").is_some(), "{}", a.note);
        assert!(!a.menu_items(crate::app::On::Node(row(&a, "Plate.2"))).iter().any(|l| l == crate::through_panel::OWN));
    }
}

// ---------------------------------------------------------------- several rows of the tree: Ctrl and Shift

fn chosen(a: &App) -> Vec<String> {
    let mut v: Vec<String> = a.picks.iter().map(|&i| a.project.nodes[i].name.clone()).collect();
    v.sort();
    v
}

/// a click on a row with these keys held
fn held(a: &mut App, keys: &str, name: &str) {
    for k in ["ctrl", "shift"] {
        a.script(&format!("{k} {}", if keys.contains(k) { "on" } else { "off" })).unwrap();
    }
    tree_click(a, name, "click");
    a.script("ctrl off; shift off").unwrap();
}

const FIVE: &str = "part name A; rect from 0 0 to 10 10; extrude height 5; part name B; rect from 20 0 to 30 10; extrude height 5; part name C; rect from 40 0 to 50 10; extrude height 5; part name D; rect from 60 0 to 70 10; extrude height 5; part name E; rect from 80 0 to 90 10; extrude height 5; hide row C.1; select off";

#[test]
fn ctrl_adds_one_row_and_shift_a_range() {
    let mut a = app(FIVE);
    a.mode = Mode::Model;
    held(&mut a, "", "B.1");
    assert_eq!(chosen(&a), ["B.1"]);
    // plain: this row alone, also when several are selected, also when it is selected itself
    held(&mut a, "ctrl", "D.1");
    assert_eq!(chosen(&a), ["B.1", "D.1"]);
    held(&mut a, "ctrl", "E.1");
    assert_eq!(chosen(&a), ["B.1", "D.1", "E.1"]);
    held(&mut a, "ctrl", "D.1");
    assert_eq!(chosen(&a), ["B.1", "E.1"]);
    held(&mut a, "", "B.1");
    assert_eq!(chosen(&a), ["B.1"]);
    held(&mut a, "", "B.1");
    assert_eq!(chosen(&a), ["B.1"]);
    // the first and the last: all between them, the hidden one too
    held(&mut a, "shift", "D.1");
    assert_eq!(chosen(&a), ["B.1", "C.1", "D.1"], "{}", a.note);
    // the first one stays the first: another last one takes the place of the range, upward too
    held(&mut a, "shift", "A.1");
    assert_eq!(chosen(&a), ["A.1", "B.1"]);
    // Ctrl sets the first one; Ctrl + Shift adds the range to what is selected
    held(&mut a, "ctrl", "D.1");
    held(&mut a, "ctrl shift", "E.1");
    assert_eq!(chosen(&a), ["A.1", "B.1", "D.1", "E.1"]);
    held(&mut a, "shift", "E.1");
    assert_eq!(chosen(&a), ["D.1", "E.1"]);
    // it is the selection the commands act on, and what the view outlines
    assert!((0..a.project.nodes.len()).filter(|&i| a.marks_of(i).selected).count() == 2);
    go(&mut a, "hide");
    assert_eq!(last(&a), "hide row \"D.1\" \"E.1\"");
    // the right button keeps what is selected, on any row: the tools work on the selection (0.0.91)
    tree_click(&mut a, "D.1", "rclick");
    assert_eq!(chosen(&a), ["D.1", "E.1"]);
    a.menu = None;
    tree_click(&mut a, "A.1", "rclick");
    assert_eq!(chosen(&a), ["D.1", "E.1"]);
}

#[test]
fn a_folded_folder_in_a_range_stands_for_its_rows() {
    use crate::tree_view::What;
    let mut a = app(FIVE);
    go(&mut a, "instance row B.1; instance row B.1; select off");
    a.mode = Mode::Model;
    let folder = |a: &App| a.rows().into_iter().find(|l| matches!(l.what, What::Folder(_))).unwrap();
    let l = folder(&a);
    if !a.is_unfolded(&l) {
        a.fold(&l);
    }
    // open: only the rows that lie in the range
    held(&mut a, "", "A.1");
    held(&mut a, "shift", "B.1");
    assert_eq!(chosen(&a), ["A.1", "B.1"], "{}", a.note);
    held(&mut a, "shift", "B.1.2");
    assert_eq!(chosen(&a), ["A.1", "B.1", "B.1.1", "B.1.2"]);
    // folded: all of it
    a.fold(&l);
    held(&mut a, "", "A.1");
    held(&mut a, "shift", "C.1");
    assert_eq!(chosen(&a), ["A.1", "B.1", "B.1.1", "B.1.2", "C.1"]);
}

#[test]
fn a_range_of_the_tree_is_cut_each_where_it_lies() {
    let mut a = app(FREE);
    a.mode = Mode::Model;
    held(&mut a, "", "Plate.1");
    held(&mut a, "shift", "Plate.1.1");
    go(&mut a, "extrude height 10 cut");
    assert!(near(vol(&a, "Plate.1"), two()), "{}", a.note);
}
