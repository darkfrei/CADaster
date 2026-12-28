// what stood in the way of the first users of 0.0.89 (0.0.91): each fault by clicks and keys, as they met it
use crate::app::{App, Tool};
use crate::settings::Settings;

fn app() -> App {
    let mut a = App::new(Settings::defaults());
    a.script("size 1300 800").unwrap();
    a
}

fn run(a: &mut App, line: &str) {
    assert!(a.run(line), "{line}: {}", a.note);
}

fn keys(a: &mut App, text: &str) {
    for c in text.chars() {
        a.key(c);
    }
}

/// a click where the view shows this point of the model
fn click3(a: &mut App, p: [f64; 3]) {
    let q = a.view.at(&p, a.size.0, a.size.1);
    a.script(&format!("click {} {}", q[0], q[1])).unwrap();
}

fn bodies(a: &App) -> Vec<f64> {
    a.project.nodes.iter().filter(|n| n.kind.part().is_some_and(|d| !d.free)).filter_map(|n| n.kind.part()?.part.as_ref().map(|p| p.volume)).collect()
}

/// a plate 40 x 30 x 10 pulled in the window (Extrude, a typed height, Enter)
fn plate(a: &mut App) {
    run(a, "rect from 0 0 to 40 30");
    keys(a, "e10\n");
    assert_eq!(bodies(a).len(), 1, "{}", a.note);
    keys(a, "h");
}

#[test]
fn a_typed_number_moves_a_clicked_face_once_its_arrow_is_taken() {
    let mut a = app();
    plate(&mut a);
    assert!(!a.project.sketch_open(), "the sketch stays open after Extrude");
    click3(&mut a, [8.0, 6.0, 10.0]);
    assert_eq!(a.chosen.faces.len(), 1, "{}", a.note);
    // the face alone is no pull: nothing happens, and the line at the bottom says what to do
    let n = a.project.recipe().len();
    keys(&mut a, "5\n");
    assert!(a.project.recipe().len() == n && a.note.contains("click the arrow"), "{}", a.note);
    // (what the button Pull of the right click does)
    a.take_the_arrow();
    keys(&mut a, "5\n");
    let v = bodies(&a);
    assert!(v.len() == 1 && (v[0] - 18000.0).abs() < 1e-6, "{v:?} {}", a.note);
    // one undo takes the move back, the next one the pull
    keys(&mut a, "z");
    assert!((bodies(&a)[0] - 12000.0).abs() < 1e-6, "{}", a.note);
    keys(&mut a, "z");
    assert!(bodies(&a).is_empty(), "{:?} {}", bodies(&a), a.note);
}

#[test]
fn a_number_with_nothing_open_changes_no_old_sketch() {
    let mut a = app();
    plate(&mut a);
    a.key('\x1b');
    let log = a.project.recipe().len();
    keys(&mut a, "5\n");
    assert_eq!(a.project.recipe().len(), log, "{}", a.note);
    assert!(a.note.starts_with('!'), "{}", a.note);
}

#[test]
fn a_second_rectangle_after_a_pull_is_a_sketch_of_its_own() {
    let mut a = app();
    plate(&mut a);
    a.key('r');
    for p in [[60.0, 0.0], [80.0, 20.0]] {
        click3(&mut a, [p[0], p[1], 0.0]);
    }
    keys(&mut a, "e5\n");
    let v = bodies(&a);
    assert!(v.len() == 2 && (v[1] - 2000.0).abs() < 1.0, "{v:?} {}\n{}", a.note, a.project.recipe().join("\n"));
}

#[test]
fn add_and_take_away_keep_the_typed_height() {
    for op in ["add", "cut"] {
        let mut a = app();
        run(&mut a, "rect from 0 0 to 40 30");
        keys(&mut a, "h");
        keys(&mut a, "e7");
        let b = a.pull_boxes().into_iter().find(|b| b.4 == op).unwrap();
        a.script(&format!("click {} {}", b.0 + 5.0, b.1 + 5.0)).unwrap();
        assert_eq!(a.pull().map(|p| p.h.abs()), Some(7.0), "{op}: {}", a.note);
        a.key('\n');
        assert!(!bodies(&a).is_empty() || op == "cut", "{op}: {}", a.note);
    }
}

#[test]
fn what_is_made_new_is_selected() {
    let mut a = app();
    plate(&mut a);
    click3(&mut a, [20.0, 15.0, 10.0]);
    for line in ["fasteners.bolt size M8 length 30", "fasteners.nut size M8", "vase.make", "part"] {
        run(&mut a, line);
        let made = a.project.nodes[a.project.part].name.clone();
        assert_eq!(a.selected_labels(), vec![made], "{line}: {}", a.note);
        assert!(a.chosen.faces.is_empty());
    }
}

#[test]
fn ctrl_click_adds_a_face_of_the_same_and_of_another_part() {
    let mut a = app();
    plate(&mut a);
    a.key('\x1b');
    click3(&mut a, [8.0, 6.0, 10.0]);
    a.script("ctrl on").unwrap();
    click3(&mut a, [40.0, 6.0, 3.0]);
    assert_eq!(a.chosen.faces.len(), 2, "{}", a.note);
    a.script("ctrl off").unwrap();
    a.key('\x1b');
    run(&mut a, "rect from 60 0 to 80 20");
    keys(&mut a, "e10\n");
    run(&mut a, "view corner");
    a.key('\x1b');
    click3(&mut a, [8.0, 6.0, 10.0]);
    assert_eq!((a.picks.len(), a.chosen.faces.len()), (1, 1), "{} {:?}", a.note, a.size);
    a.script("ctrl on").unwrap();
    click3(&mut a, [63.0, 4.0, 10.0]);
    assert_eq!((a.picks.len(), a.chosen.faces.len()), (2, 2), "{}", a.note);
}

#[test]
fn ctrl_click_in_the_tree_adds_rows() {
    let mut a = app();
    run(&mut a, "part name A");
    run(&mut a, "part name B");
    a.key('\x1b');
    let lines = a.rows();
    let row = |name: &str| lines.iter().position(|l| a.project.nodes.get(l.row).is_some_and(|n| n.name == name) && l.what == crate::tree_view::What::Row).unwrap();
    let y: Vec<f64> = ["A.1", "B.1"].iter().map(|n| (0..800).map(f64::from).find(|&y| a.tree_at(y).is_some_and(|l| l == lines[row(n)])).unwrap() + 3.0).collect();
    a.script(&format!("click 60 {}; ctrl on; click 60 {}", y[0], y[1])).unwrap();
    assert_eq!(a.picks.len(), 2, "{}", a.note);
}

#[test]
fn an_empty_click_selects_nothing() {
    let mut a = app();
    run(&mut a, "rect from 0 0 to 40 30");
    run(&mut a, "rect from 60 0 to 80 20");
    keys(&mut a, "e10\nh");
    assert_eq!(a.picks.len(), 2, "{}", a.note);
    a.script("click 1200 700").unwrap();
    assert!(a.picks.is_empty() && a.note == "nothing selected", "{:?} {}", a.picks, a.note);
}

#[test]
fn no_drawing_tool_is_on_that_nobody_chose() {
    let mut a = app();
    assert_eq!(a.tool, Tool::Select, "at the start");
    a.script("rect from 0 0 to 40 30; extrude height 5").unwrap();
    assert_eq!(a.tool, Tool::Select, "after a script");
    for line in ["vase.make", "delete row Vase.1", "part"] {
        run(&mut a, line);
        assert_eq!(a.tool, Tool::Select, "{line}");
    }
}

#[test]
fn a_tool_that_cuts_is_out_of_sight_and_so_is_its_array() {
    let mut a = app();
    a.script("rect from 0 0 to 60 40; extrude height 5; negative hole diameter 6 at 10 20 5 normal 0 0 1 depth 9 of Part.1").unwrap();
    let shown = |a: &App, n: &str| a.project.visible(a.project.find(n).unwrap());
    assert!(!shown(&a, "Hole D6.1"), "{}", a.note);
    run(&mut a, "array row \"Hole D6.1\" line dx 20 count 3");
    assert!(!shown(&a, "Array.1") && a.note.contains("show row \"Array.1\""), "{}", a.note);
    let v = bodies(&a)[0];
    assert!((v - (12000.0 - 3.0 * std::f64::consts::PI * 9.0 * 5.0)).abs() < 1.0, "{v}");
    run(&mut a, "show row \"Array.1\"");
    assert!(shown(&a, "Array.1") && shown(&a, "Hole D6.1"));
    // the log says it: run again it is the same, whatever the setting is then
    let text = a.project.recipe().join("\n");
    assert!(text.contains("hide_tool"), "{text}");
}

#[test]
fn a_cut_that_opens_the_wall_of_a_vase_is_said() {
    let warned = |a: &App| a.note.contains("the wall of Vase.1 is open here: the vase mode of a slicer breaks");
    // (the outside of this vase is 40 mm from the axis, the wall is 2 mm)
    let mut a = app();
    run(&mut a, "vase.make section circle radius 40 height 100 wall 2 floor 2");
    assert!(!warned(&a), "{}", a.note);
    run(&mut a, "negative hole diameter 6 depth 1 at 40 0 50 normal 1 0 0 of Vase.1");
    assert!(!warned(&a), "a blind hole: {}", a.note);
    run(&mut a, "undo");
    run(&mut a, "negative hole diameter 6 depth 6 at 41 0 50 normal 1 0 0 of Vase.1");
    assert!(warned(&a), "{}", a.note);
    run(&mut a, "array row \"Hole D6.1\" around axis z count 4");
    assert!(warned(&a), "{}", a.note);
    run(&mut a, "color hex #336699 row Vase.1");
    assert!(!warned(&a), "said by what opens, not again and again: {}", a.note);
    // a solid vase has no wall
    let mut a = app();
    run(&mut a, "vase.make section circle radius 40 height 100");
    run(&mut a, "negative hole diameter 6 through at 41 0 50 normal 1 0 0 of Vase.1");
    assert!(!a.note.contains("is open here"), "{}", a.note);
}

#[test]
fn every_tool_that_reaches_nothing_is_named_with_the_line_that_is_taken() {
    let mut a = app();
    run(&mut a, "rect from 0 0 to 60 40");
    run(&mut a, "extrude height 5");
    for x in [10, 100, 200] {
        run(&mut a, "sketch xy");
        run(&mut a, &format!("circle at {x} 20 radius 2"));
        run(&mut a, "extrude height 9");
    }
    let rows = a.project.list();
    assert!(!a.run("negative row \"Part.2\" \"Part.3\" \"Part.4\" of \"Part.1\""), "{}", a.note);
    assert!(a.note.contains("Part.3 cuts nothing") && a.note.contains("Part.4 cuts nothing"), "{}", a.note);
    assert!(a.note.ends_with("This line is taken: negative row \"Part.2\" of \"Part.1\""), "{}", a.note);
    assert_eq!(a.project.list(), rows);
    run(&mut a, "negative row \"Part.2\" of \"Part.1\"");
}

#[test]
fn an_array_names_all_members_that_miss_and_its_line_is_taken() {
    let mut a = app();
    run(&mut a, "rect from 0 0 to 60 40");
    run(&mut a, "extrude height 5");
    run(&mut a, "negative hole diameter 4 at 10 20 5 normal 0 0 1 depth 9 of Part.1");
    assert!(!a.run("array row \"Hole D4.1\" line dx 20 count 6"), "{}", a.note);
    assert!(a.note.contains("member 4 (") && a.note.contains("member 6 ("), "{}", a.note);
    let line = a.note.split("This line is taken: ").nth(1).unwrap().to_string();
    run(&mut a, &line);
}
