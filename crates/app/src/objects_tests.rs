// the three kinds of objects: assembly, part, sketch. They are independent: a pull takes a frozen
// copy of a sketch, nothing is hidden by the program, a sketch can be moved into a part or an
// assembly (docs/spec-sketches-in-the-tree.md)
use crate::tree_view::What;
use crate::app::App;
use crate::project::{Kind, NONE};
use crate::settings::Settings;

fn app(script: &str) -> App {
    let mut a = App::new(Settings::defaults());
    a.script(&format!("size 1000 700; {script}")).unwrap();
    assert!(!a.note.starts_with('!'), "{script}: {}", a.note);
    a
}

fn ok(a: &mut App, lines: &[&str]) {
    for l in lines {
        assert!(a.run(l), "{l}: {}", a.note);
    }
}

fn row(a: &App, name: &str) -> usize {
    a.project.find(name).unwrap()
}

fn volume(a: &App, name: &str) -> f64 {
    match &a.project.nodes[row(a, name)].kind {
        Kind::Part(d) => d.part.as_ref().map_or(f64::NAN, |p| p.volume),
        _ => f64::NAN,
    }
}

fn near(x: f64, y: f64) -> bool {
    (x - y).abs() < 1e-6 * (1.0 + y.abs())
}

/// the tree as the window lists it: the depth and the name, a folder as "Sketches"
fn tree(a: &App) -> Vec<String> {
    a.rows().iter().map(|l| format!("{}{}", "  ".repeat(l.depth), match l.what { What::Sketches => String::from("Sketches"), What::Row => a.project.nodes[l.row].name.clone(), _ => a.line_text(l) })).collect()
}

/// a point of a sketch in space: the end of its first line
fn corner(a: &App, name: &str) -> [f64; 3] {
    let i = row(a, name);
    a.sketch_lines().iter().find(|l| l.0 == i).unwrap_or_else(|| panic!("{name} is not drawn")).2
}

fn drawn(a: &App, name: &str) -> bool {
    let i = row(a, name);
    a.sketch_lines().iter().any(|l| l.0 == i)
}

#[track_caller]
fn at(p: [f64; 3], q: [f64; 3]) {
    assert!((0..3).all(|k| (p[k] - q[k]).abs() < 1e-9), "{p:?} is not {q:?}");
}

fn again(a: &App) -> App {
    let mut b = App::new(Settings::defaults());
    b.load(&a.project_text()).unwrap();
    b
}

/// everything there is to see of a project: the list, and the bodies in space
fn all(a: &App) -> String {
    format!("{}\n{:?}", a.project.list(), a.project.placed.iter().map(|p| p.as_ref().map(|p| (p.volume, p.points.clone()))).collect::<Vec<_>>())
}

const BOX: &str = "rect from 0 0 to 20 10; extrude height 5";

#[test]
fn a_new_project_is_empty_and_drawing_starts_a_sketch_on_xy() {
    let a = app("");
    assert!(a.project.nodes.is_empty() && a.project.recipe().is_empty());
    assert_eq!((a.project.part, a.project.open), (NONE, NONE));
    let _ = a.frame();
    // two lines of a script are a body
    let a = app("poly points 0 0 5 0 5 4 0 4; revolve");
    assert_eq!(tree(&a), ["Sketch.1", "Part.1"]);
    assert!(a.project.list().starts_with("\"Sketch.1\": sketch on XY, 1 closed outline(s), open\n\"Part.1\": part, "), "{}", a.project.list());
    assert!(near(volume(&a, "Part"), std::f64::consts::PI * 100.0));
    assert_eq!(a.project.recipe().len(), 2);
    // a line that is refused leaves no sketch behind
    let mut a = app("");
    assert!(!a.run("rect from 0 0 to 0 5"));
    assert!(a.project.nodes.is_empty() && !a.project.sketch_open());
    ok(&mut a, &["rect from 0 0 to 5 5"]);
    assert_eq!(tree(&a), ["Sketch.1"]);
}

#[test]
fn the_three_base_sketches() {
    let mut a = app("sketch xy; rect from 1 2 to 3 5; sketch xz name Front; rect from 1 2 to 3 5; sketch yz; rect from 1 2 to 3 5; newsketch");
    assert_eq!(tree(&a), ["Front.1", "Sketch.1", "Sketch.2", "Sketch.3"]);
    at(corner(&a, "Sketch.1"), [3.0, 2.0, 0.0]);
    at(corner(&a, "Front"), [3.0, 0.0, 2.0]);
    at(corner(&a, "Sketch.2"), [0.0, 3.0, 2.0]);
    let list = a.project.list();
    for l in ["\"Front.1\": sketch on XZ", "\"Sketch.2\": sketch on YZ", "\"Sketch.3\": sketch on XY"] {
        assert!(list.contains(l), "{list}");
    }
    // the three buttons of the ribbon do the same, and say whether helper lines go through the origin
    for (id, line) in [("sketch.xy", "sketch xy"), ("sketch.xz", "sketch xz"), ("sketch.yz", "sketch yz")] {
        assert!(a.run(&format!("ui {id}")), "{}", a.note);
        assert_eq!(a.project.last_step(), format!("{line} origin_lines on"));
    }
    // a plane of its own; there is no other word for a plane
    ok(&mut a, &["sketch origin 0 0 7 name Top", "rect from 0 0 to 4 4"]);
    at(corner(&a, "Top"), [4.0, 0.0, 7.0]);
    assert!(!a.run("plane origin 0 0 7") && a.note.contains("It is: sketch origin 0 0 7"), "{}", a.note);
}

#[test]
fn a_pull_leaves_the_sketch_a_row_that_is_shown_and_the_part_draws_none() {
    for pull in ["extrude height 5", "make height 5", "revolve", "helix pitch 12 turns 2", "sheet.plate thickness 2 radius 2 k 0.33"] {
        let a = app(&format!("rect from 5 0 to 20 10; {pull}"));
        assert_eq!(tree(&a), ["Sketch.1", "Part.1"], "{pull}");
        // (the row is shown and so are its lines; set to hide after a pull they are not, until `show row` asks for them)
        assert!(a.project.nodes.iter().all(|n| n.shown) && drawn(&a, "Sketch"), "{pull}");
        let mut a = a;
        ok(&mut a, &["set sketch.hide_after_pull on"]);
        assert!(!drawn(&a, "Sketch"), "{pull}");
        ok(&mut a, &["show row Sketch"]);
        assert!(drawn(&a, "Sketch"), "{pull}");
        // only the sketch has lines to draw, and the part names its history, no sketch
        let s = row(&a, "Sketch");
        assert!(a.sketch_lines().iter().all(|l| l.0 == s), "{pull}");
        let list = a.project.list();
        assert!(list.contains("; history: 1 ") && !list.contains("sketches:"), "{list}");
    }
    let mut a = app("chain points 0 0 0 30 40 30; sheet.profile thickness 2 radius 2 k 0.33 length 50");
    assert_eq!(tree(&a), ["Sketch.1", "Part.1"]);
    // hidden by the person: then it is not drawn, and only then
    ok(&mut a, &["show row Sketch"]);
    assert!(drawn(&a, "Sketch"));
    ok(&mut a, &["hide row Sketch"]);
    assert!(!drawn(&a, "Sketch"));
}

#[test]
fn a_part_does_not_change_when_its_sketch_is_edited_moved_or_deleted() {
    let mut a = app(&format!("{BOX}; sketch cut on 1 face top; circle at 5 5 radius 2; extrude height 1 cut"));
    let was = volume(&a, "Part");
    assert!(near(was, 1000.0 - 4.0 * std::f64::consts::PI));
    let points = a.project.placed[row(&a, "Part")].as_ref().unwrap().points.clone();
    for l in ["activate row Sketch.1", "len line 0 length 50", "moveline line 1 by 3 3", "circle at 40 5 radius 1", "place row Sketch.1 dx 100", "turn row Sketch.1 axis x angle 30", "clear", "lay plane yz row Sketch.1", "rename row Sketch.1 to Outline", "delete row Outline", "place row Sketch.2 dz 9", "activate row Sketch.2", "dia circle 0 diameter 3", "delete row Sketch.2"] {
        ok(&mut a, &[l]);
        assert_eq!(volume(&a, "Part"), was, "{l}");
        assert_eq!(a.project.placed[row(&a, "Part")].as_ref().unwrap().points, points, "{l}");
    }
    assert_eq!(tree(&a), ["Part.1"]);
    // and the other way round: the part goes, a sketch stays, free of it
    let mut a = app(&format!("{BOX}; sketch cut on 1 face top; circle at 5 5 radius 2; delete row Part"));
    assert_eq!(tree(&a), ["Sketch.1", "Sketch.2"]);
    ok(&mut a, &["extrude height 3"]);
    assert!(near(volume(&a, "Part.2"), 12.0 * std::f64::consts::PI));
}

#[test]
fn which_part_a_pull_goes_into() {
    // the empty active part takes the body, with what was said of it before
    let mut a = app("part name Leg; color hex #ff0000 row Leg; rect from 0 0 to 10 10; extrude height 5");
    assert_eq!(tree(&a), ["Sketch.1", "Leg.1"]);
    assert_eq!(a.project.words_of(a.project.part).color, Some(0xff0000));
    // it has one now: the next pull of the open sketch is a part of its own, and the active one
    ok(&mut a, &["extrude height 8"]);
    assert!(near(volume(&a, "Leg"), 500.0) && near(volume(&a, "Part"), 800.0));
    assert_eq!((a.part_doc().name.as_str(), a.doc().name.as_str()), ("Part.1", "Sketch.1"));
    // every separate outline is a part; holes stay holes
    let a = app("rect from 0 0 to 10 10; circle at 5 5 radius 2; rect from 20 0 to 25 5; extrude height 2");
    assert_eq!(tree(&a), ["Sketch.1", "Part.1", "Part.2"]);
    assert!(near(volume(&a, "Part.1"), 200.0 - 8.0 * std::f64::consts::PI) && near(volume(&a, "Part.2"), 50.0));
    // a new part goes into the active assembly, and lies where the sketch lies
    let a = app("assembly name Frame; place row Frame dx 100; rect from 0 0 to 10 10; extrude height 2");
    assert_eq!(tree(&a), ["Sketch.1", "Frame.1", "  Part.1"]);
    assert!(a.project.placed[row(&a, "Part")].as_ref().unwrap().points.iter().all(|p| p[0] <= 10.0));
    // a sketch on a face changes the part of that face, also when another part is active. What is SELECTED comes first (0.0.85, the
    // owner's rule): a part without a body cannot take it, and that is said
    let mut a = app(&format!("{BOX}; sketch add on 1 face top; rect from 1 1 to 6 6; part name Other; select row Other; activate row Sketch.2"));
    assert!(!a.run("extrude height 4") && a.note.contains("Other.1 is selected or active and has no body"), "{}", a.note);
    ok(&mut a, &["select off", "extrude height 4"]);
    assert!(near(volume(&a, "Part"), 1100.0), "{}", a.project.list());
    assert_eq!(a.part_doc().name, "Part.1");
    // with no sketch open a pull changes the numbers of the last step of the active part
    ok(&mut a, &["activate row Part", "extrude height 6 add"]);
    assert!(near(volume(&a, "Part"), 1150.0));
    assert!(!a.run("len line 0 length 7") && a.note.contains("no sketch is open"), "{}", a.note);
    // empty and without a sketch: refused
    let mut a = app("part name Leg");
    assert!(!a.run("extrude height 5") && a.note.contains("no sketch is open"), "{}", a.note);
}

#[test]
fn a_moved_part_takes_the_step_of_a_sketch_on_its_face_where_it_stands() {
    let mut a = app(&format!("{BOX}; turn row Part axis x angle 90; place row Part dx 7; sketch add on 1 face top; rect from 1 1 to 6 6; extrude height 4; show row Sketch.2"));
    assert!(near(volume(&a, "Part"), 1100.0));
    // Z of the part points along -Y now: the top of the box lies at y = -5
    at(corner(&a, "Sketch.2"), [13.0, -5.0, 1.0]);
    // the sketch moved away from the face: the step is made where the sketch lies now
    ok(&mut a, &["place row Sketch.2 dx 10", "extrude height 4"]);
    assert!(near(volume(&a, "Part"), 1200.0));
}

#[test]
fn a_replay_and_undo_give_the_same_tree_and_volumes() {
    let script = format!("{BOX}; len line 0 length 30; extrude height 2; sketch xz; circle at 0 20 radius 3; revolve regions 1; sketch cut on 1 face top; circle at 5 5 radius 1; extrude height 1; move row Sketch.1 to Part.2; assembly; move row Sketch.2 to Assembly; eye sketches off row Part.2; place row Part.2 dx 5; copy row Part.1; instance row Part.1; copy row Sketch.3");
    // (a circle that runs over the axis cannot be turned: the line is refused and leaves nothing)
    let mut a = App::new(Settings::defaults());
    a.script(&format!("size 1000 700; {script}")).unwrap();
    let steps = a.project.recipe().len();
    let b = again(&a);
    assert_eq!(all(&a), all(&b));
    assert_eq!(a.project_text(), b.project_text());
    // undo over every step: at each one it is the project of the log up to there
    for left in (0..steps).rev() {
        assert!(a.run("undo"), "{}", a.note);
        // (activate goes together with the step before it)
        assert_eq!(a.project.recipe().len(), left);
        assert_eq!(all(&a), all(&again(&a)), "{left}");
    }
    assert!(a.project.nodes.is_empty());
    // undo of a pull: the part goes, the sketch stays open as it was
    let mut a = app(BOX);
    ok(&mut a, &["undo"]);
    assert_eq!(tree(&a), ["Sketch.1"]);
    assert!(a.project.sketch_open() && a.doc().line_count() == 4 && !a.project.has_part());
}

#[test]
fn the_folder_sketches_and_the_eyes() {
    let mut a = app("sketch xy name A; rect from 0 0 to 5 5; sketch xy name B; rect from 0 0 to 6 6; extrude height 2; show row B; assembly name Frame");
    assert_eq!(tree(&a), ["A.1", "B.1", "Frame.1", "Part.1"]);
    assert!(!a.run("eye sketches off row Part") && a.note.contains("no sketch lies in Part.1"), "{}", a.note);
    ok(&mut a, &["move row A to Part", "move row B to Part"]);
    assert_eq!(tree(&a), ["Frame.1", "Part.1", "  Sketches", "    A.1", "    B.1"]);
    assert!(a.project.list().contains("\n  Sketches: 2\n    \"A.1\": sketch on XY"), "{}", a.project.list());
    // one of them, then the folder, then the folder again: the one stays hidden
    ok(&mut a, &["hide row A"]);
    assert!(!drawn(&a, "A") && drawn(&a, "B"));
    ok(&mut a, &["eye sketches off row Part"]);
    assert!(!drawn(&a, "A") && !drawn(&a, "B") && a.project.visible(row(&a, "Part")));
    assert!(a.project.list().contains("Sketches: 2, hidden"));
    ok(&mut a, &["eye sketches on row Part"]);
    assert!(!drawn(&a, "A") && drawn(&a, "B"));
    // the eyes of the tree: a click on the folder, a click on a sketch
    let click = |a: &mut App, n: usize| {
        let y = a.bar_h() + 8.0 + (n as f64 + 1.5) * a.row_h();
        a.script(&format!("click 12 {y}")).unwrap();
        a.project.last_step().to_string()
    };
    assert_eq!(click(&mut a, 2), "eye sketches off row \"Part.1\"");
    assert_eq!(click(&mut a, 2), "eye sketches on row \"Part.1\"");
    assert_eq!(click(&mut a, 3), "show row \"A.1\"");
    let _ = a.frame();
    // the folder is there only while a sketch is in it; an assembly has one too
    ok(&mut a, &["move row A to Frame", "move row B to root"]);
    assert_eq!(tree(&a), ["B.1", "Frame.1", "  Sketches", "    A.1", "Part.1"]);
    // what cannot hold a sketch, and what only an assembly holds
    assert!(!a.run("move row A to B") && a.note.contains("a sketch goes into a part"), "{}", a.note);
    assert!(!a.run("move row Frame to Part") && a.note.contains("a part holds sketches only"), "{}", a.note);
    // the part goes with what lies in it
    ok(&mut a, &["move row B to Part", "delete row Part"]);
    assert_eq!(tree(&a), ["Frame.1", "  Sketches", "    A.1"]);
}

#[test]
fn a_sketch_in_a_part_moves_and_turns_with_it() {
    let mut a = app(&format!("{BOX}; show row Sketch; turn row Part axis z angle 90; place row Part dx 100"));
    let was = corner(&a, "Sketch");
    at(was, [20.0, 0.0, 0.0]);
    // moving it in does not move it in space, though the part is turned
    ok(&mut a, &["move row Sketch to Part"]);
    at(corner(&a, "Sketch"), was);
    ok(&mut a, &["turn row Part axis z angle 90", "place row Part dz 3"]);
    at(corner(&a, "Sketch"), [0.0, 20.0, 3.0]);
    // out again: it stays where it is, and the part goes alone
    ok(&mut a, &["move row Sketch to root"]);
    at(corner(&a, "Sketch"), [0.0, 20.0, 3.0]);
    ok(&mut a, &["place row Part dx 50"]);
    at(corner(&a, "Sketch"), [0.0, 20.0, 3.0]);
    // and what is pulled from it now lies where the sketch lies
    ok(&mut a, &["extrude height 1", "show row Sketch"]);
    let p = &a.project.placed[row(&a, "Part.2")].as_ref().unwrap().points;
    assert!(p.iter().any(|q| (0..3).all(|k| (q[k] - [0.0, 20.0, 3.0][k]).abs() < 1e-9)), "{p:?}");
    // the same in an assembly
    ok(&mut a, &["assembly name Frame", "move row Sketch to Frame", "place row Frame dy 1"]);
    at(corner(&a, "Sketch"), [0.0, 21.0, 3.0]);
}

#[test]
fn a_copy_takes_the_next_number_and_an_instance_the_second() {
    let mut a = app("part name Leg; rect from 0 0 to 5 5; extrude height 2; copy row Leg; instance row Leg.1; instance row Leg.1; copy row Leg.2; instance row Leg.2");
    let names: Vec<&str> = a.project.nodes.iter().filter(|n| n.name.starts_with("Leg")).map(|n| n.name.as_str()).collect();
    assert_eq!(names, ["Leg.1", "Leg.2", "Leg.1.1", "Leg.1.2", "Leg.3", "Leg.2.1"]);
    assert!(matches!(a.project.nodes[row(&a, "Leg.1.2")].kind, Kind::Instance(p) if p == row(&a, "Leg.1")));
    // a number a person gave is passed over; a copy of a sketch is a sketch
    ok(&mut a, &["show row Sketch", "part name Leg.4", "copy row Leg.1", "copy row Sketch", "place row Sketch.2 dx 9"]);
    assert!(row(&a, "Leg.5") > 0 && a.project.is_sketch(row(&a, "Sketch.2")));
    at(corner(&a, "Sketch.1"), [5.0, 0.0, 0.0]);
    at(corner(&a, "Sketch.2"), [14.0, 0.0, 0.0]);
    assert!(!a.run("instance row Sketch.1") && a.note.contains("copy it"), "{}", a.note);
    // a flat pattern takes the number of its sheet when it is free
    let a = app("chain points 0 0 0 30 40 30; sheet.profile thickness 2 radius 2 k 0.33 length 50; copy row Part; sheet.flat row Part.2; sheet.flat row Part.2; sheet.flat row Part.1");
    let names: Vec<&str> = a.project.nodes.iter().map(|n| n.name.as_str()).collect();
    assert_eq!(names, ["Sketch.1", "Part.1", "Part.2", "Part flat.2", "Part flat.3", "Part flat.1"]);
}

#[test]
fn the_window_shows_a_pull_on_a_face_and_takes_it_back() {
    let mut a = app(&format!("{BOX}; sketch add on 1 face top; rect from 1 1 to 6 6; key e"));
    let (log, part) = (a.project.recipe().to_vec(), row(&a, "Part"));
    assert!(a.pull().is_some() && !a.pull_first());
    // typed 4: the part shows the step, the log does not have it
    a.script("key 4; key tab").unwrap();
    assert!(near(a.project.preview_doc().part.as_ref().unwrap().volume, 1100.0), "{}", a.note);
    assert!(near(volume(&a, "Part"), 1100.0));
    let _ = a.frame();
    a.script("key esc").unwrap();
    assert!(near(volume(&a, "Part"), 1000.0) && a.project.recipe() == log);
    // accepted: one line; the sketch stays
    a.script("key e; key 4; key enter").unwrap();
    assert_eq!(a.project.last_step(), "extrude height 4 add");
    assert!(near(a.project.placed[part].as_ref().unwrap().volume, 1100.0) && drawn(&a, "Sketch.2"));
    // a step of the history from the menu of the part: its panel has its numbers
    let on = crate::app::On::Node(part);
    let line = a.menu_items(on).into_iter().find(|m| m.starts_with("Change step 2")).unwrap();
    a.menu_do(on, &line);
    assert_eq!(a.pull().map(|p| p.h), Some(4.0), "{}", a.note);
    a.script("key esc").unwrap();
    assert!(near(volume(&a, "Part"), 1100.0));
}

#[test]
fn a_saved_part_comes_back_without_sketches() {
    let mut a = app(&format!("part name Leg; {BOX}; sketch cut on 1 face top; circle at 5 5 radius 2; extrude height 1"));
    let lines: Vec<String> = a.part_doc().history().to_vec();
    assert_eq!(lines, ["rect from 0 0 to 20 10", "extrude height 5", "sketch cut on 1 face top", "circle at 5 5 radius 2", "extrude height 1"]);
    let was = volume(&a, "Leg.1");
    ok(&mut a, &["part name Leg"]);
    for l in &lines {
        ok(&mut a, &[&format!("history {l}")]);
    }
    assert_eq!(volume(&a, "Leg.2"), was);
    assert_eq!(tree(&a), ["Sketch.1", "Sketch.2", "Leg.1", "Leg.2"]);
    assert_eq!(all(&again(&a)), all(&a));
}

#[test]
fn a_project_of_before_is_refused_in_plain_words() {
    let mut a = App::new(Settings::defaults());
    let e = a.load("# CADaster project, format 1\nrect from 0 0 to 10 10\n").unwrap_err();
    assert!(e.contains("before 0.0.52"), "{e}");
    assert!(a.project.nodes.is_empty());
}
