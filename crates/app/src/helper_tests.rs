// the endless helper lines handled like any other piece (doc_helpers.rs, helper_tool.rs): every test on a line a person made AND on a line
// that came with the sketch (origin_lines on)
use crate::app::{App, Mode, Sel, Tool};
use crate::settings::Settings;

type P = [f64; 2];

// helper lines 0 and 1 came with the sketch (along U and V), 2 is level through 0 30, 3 is upright through 60 0
const LINES: &str = "aux at 0 30 dir 1 0; aux at 60 0 dir 0 1";

fn app(cmds: &str) -> App {
    let mut a = App::new(Settings::defaults());
    a.script(&format!("size 1400 900; ui sketch.xy; {cmds}; key v")).unwrap();
    assert!(!a.note.starts_with('!'), "{}", a.note);
    a
}

fn spot(a: &App, p: P) -> (f64, f64) {
    let q = a.px(p);
    (q[0], q[1])
}

fn click(a: &mut App, p: P) {
    let q = spot(a, p);
    a.script(&format!("click {} {}", q.0, q.1)).unwrap();
}

fn drag(a: &mut App, p: P, q: P) {
    let (p, q) = (spot(a, p), spot(a, q));
    a.script(&format!("drag {} {} {} {}", p.0, p.1, q.0, q.1)).unwrap();
}

fn typed(a: &mut App, text: &str) {
    text.chars().for_each(|c| a.key(c));
}

fn last(a: &App) -> String {
    a.project.recipe().last().cloned().unwrap_or_default()
}

fn near(a: P, b: P) -> bool {
    (0..2).all(|k| (a[k] - b[k]).abs() < 1e-6)
}

/// the text of the project and its full file give the same helper lines with the same numbers
fn stays(a: &mut App, what: &str) {
    let want = a.sketch_doc().helpers();
    let mut b = App::new(Settings::defaults());
    b.load(&a.project_text()).unwrap();
    assert_eq!(b.sketch_doc().helpers(), want, "{what}: the text");
    let dir = std::env::temp_dir().join(format!("cadaster-helper-{what}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("h.cdg");
    a.script(&format!("save file \"{}\"", file.display())).unwrap();
    let mut b = App::new(Settings::defaults());
    b.script(&format!("open file \"{}\"", file.display())).unwrap();
    assert_eq!(b.sketch_doc().helpers(), want, "{what}: the full file: {}", b.note);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_helper_line_is_picked_by_a_click_a_frame_and_ctrl() {
    // (a place on each where no other line lies)
    for (n, p) in [(0, [35.0, 0.0]), (1, [0.0, 15.0]), (2, [35.0, 30.0]), (3, [60.0, 15.0])] {
        let mut a = app(LINES);
        click(&mut a, p);
        assert_eq!((a.sel, a.mode), (Sel::Helper(n), Mode::Sketch), "{n}: {}", a.note);
        // beside it: nothing
        click(&mut a, [p[0] + 12.0, p[1] + 9.0]);
        assert_eq!(a.sel, Sel::None);
        // a frame from right to left takes what runs through it, one from left to right nothing: the line has no end
        drag(&mut a, [p[0] + 4.0, p[1] + 5.0], [p[0] - 6.0, p[1] - 5.0]);
        assert_eq!(a.selected_things(), [Sel::Helper(n)], "{}", a.note);
        click(&mut a, [p[0] + 12.0, p[1] + 9.0]);
        drag(&mut a, [p[0] - 6.0, p[1] - 5.0], [p[0] + 4.0, p[1] + 5.0]);
        assert!(a.selected_things().is_empty());
    }
    // Ctrl adds and lets go, together with drawn lines
    let mut a = app(&format!("{LINES}; rect from 10 5 to 50 25"));
    click(&mut a, [30.0, 5.0]);
    a.ctrl = true;
    click(&mut a, [35.0, 0.0]);
    click(&mut a, [35.0, 30.0]);
    assert_eq!(a.selected_things(), [Sel::Line(0), Sel::Helper(0), Sel::Helper(2)]);
    click(&mut a, [35.0, 0.0]);
    assert_eq!(a.selected_things(), [Sel::Line(0), Sel::Helper(2)]);
    // a drawn line that lies on a helper line is taken first
    let mut a = app("line from 10 0 to 50 0");
    click(&mut a, [30.0, 0.0]);
    assert_eq!(a.sel, Sel::Line(0));
    // not shown: not picked
    assert!(a.run("set view.show_aux off"));
    click(&mut a, [80.0, 0.0]);
    assert_eq!(a.sel, Sel::None);
}

#[test]
fn a_helper_line_is_deleted_and_the_numbers_of_the_others_stay() {
    for (n, p) in [(0, [35.0, 0.0]), (2, [35.0, 30.0])] {
        let mut a = app(LINES);
        let all = a.sketch_doc().helpers();
        click(&mut a, p);
        a.key('\x7f');
        assert_eq!(last(&a), format!("delete helper {n}"), "{}", a.note);
        let left: Vec<_> = all.iter().filter(|h| h.0 != n).copied().collect();
        assert_eq!(a.sketch_doc().helpers(), left);
        assert!(!a.run(&format!("delete helper {n}")) && a.note.contains("any more: it was deleted"), "{}", a.note);
        stays(&mut a, "deleted");
        assert!(a.run("undo") && a.sketch_doc().helpers() == all);
        // the menu of a right click
        let q = spot(&a, p);
        a.script(&format!("rclick {} {}", q.0, q.1)).unwrap();
        assert!(a.menu.is_some_and(|m| m.0 == crate::app::On::Pieces) && a.piece_menu()[0] == "Delete", "{:?}", a.piece_menu());
        a.piece_menu_do("Delete");
        assert_eq!(a.sketch_doc().helpers(), left);
    }
    // with lines and circles in one command: one step back
    let mut a = app(&format!("{LINES}; rect from 10 5 to 50 25; circle at 30 15 radius 4"));
    assert!(a.run("delete line 1 circle 0 helper 1 3"), "{}", a.note);
    assert_eq!(a.sketch_doc().helpers().iter().map(|h| h.0).collect::<Vec<_>>(), [0, 2]);
    // the next one gets a number that was never given
    assert!(a.run("aux at 5 5 dir 1 1") && a.sketch_doc().helper(4).is_some() && a.sketch_doc().helper(1).is_none());
    assert!(a.run("list") && a.note.contains("2: through 0 30") && a.note.contains("4: through 5 5") && !a.note.contains("1: through"), "{}", a.note);
    assert!(a.run("undo") && a.run("undo") && a.sketch_doc().helpers().len() == 4);
}

#[test]
fn a_file_of_before_counted_the_lines_that_were_left() {
    let mut a = App::new(Settings::defaults());
    a.load("# CADaster project, format 2\nsketch xy origin_lines on\naux at 0 30 dir 1 0\naux at 0 40 dir 1 0\naux helper 0 off\naux helper 1 off").unwrap();
    assert_eq!(a.sketch_doc().helpers().iter().map(|h| h.0).collect::<Vec<_>>(), [1, 3]);
    assert_eq!(a.project.recipe()[3..], ["delete helper 0", "delete helper 2"]);
    // typed now the number is the lasting one
    assert!(a.run("aux helper 3 off") && last(&a) == "delete helper 3" && !a.run("aux helper 0 off"));
    assert!(a.run("undo") && a.sketch_doc().helpers().len() == 2);
}

#[test]
fn a_drag_moves_a_helper_line_sideways() {
    for (n, from, to, want) in [(0, [35.0, 0.0], [48.0, 12.0], [0.0, 12.0]), (1, [0.0, 15.0], [-20.0, 24.0], [-20.0, 0.0]), (2, [35.0, 30.0], [20.0, 45.0], [0.0, 15.0]), (3, [60.0, 15.0], [75.0, 10.0], [15.0, 0.0])] {
        let mut a = app(LINES);
        let was = a.sketch_doc().helper(n).unwrap();
        drag(&mut a, from, to);
        assert_eq!(last(&a), format!("movepiece helper {n} by {} {}", want[0], want[1]), "{}", a.note);
        let now = a.sketch_doc().helper(n).unwrap();
        assert!(now.1 == was.1 && near(now.0, [was.0[0] + want[0], was.0[1] + want[1]]));
        assert_eq!(a.sel, Sel::Helper(n));
        stays(&mut a, "dragged");
        assert!(a.run("undo") && a.sketch_doc().helper(n) == Some(was));
    }
    // a slanted one goes square to itself; an end on its way is caught
    let mut a = app("aux at 0 0 dir 1 1; rect from 30.3 5 to 50 25");
    drag(&mut a, [-20.0, -20.0], [-6.9, -32.6]);
    let l = a.sketch_doc().helper(2).unwrap();
    assert!((l.0[0] - l.0[1] - 25.3).abs() < 1e-6, "through the corner 30.3 5: {l:?} {}", last(&a));
    // with drawn pieces, and by the arrows of Move
    assert!(a.run("movepiece line 0 helper 1 by 5 5"), "{}", a.note);
    assert!(near(a.sketch_doc().helper(1).unwrap().0, [5.0, 5.0]));
    click(&mut a, [5.0, -20.0]);
    a.key('i');
    typed(&mut a, "7\n");
    assert_eq!(last(&a), "movepiece helper 1 by 7 0", "{}", a.note);
    assert!(!a.run("movepiece helper 9 by 1 0") && a.note.contains("they are 0 to 2"), "{}", a.note);
}

#[test]
fn a_helper_line_is_turned_about_a_clicked_point() {
    for (n, p, at) in [(0, [35.0, 0.0], [20.0, 0.0]), (2, [35.0, 30.0], [20.0, 30.0])] {
        // the degrees are typed
        let mut a = app(LINES);
        let was = a.sketch_doc().helper(n).unwrap();
        click(&mut a, p);
        a.piece_menu_do("Turn about a point");
        assert!(a.tool == Tool::TurnLine, "{:?}", a.piece_menu());
        click(&mut a, at);
        typed(&mut a, "30\n");
        assert_eq!(last(&a), format!("aux helper {n} turn 30 about {} {}", at[0], at[1]), "{}", a.note);
        let l = a.sketch_doc().helper(n).unwrap();
        let on = |q: P| ((q[0] - l.0[0]) * l.1[1] - (q[1] - l.0[1]) * l.1[0]).abs() < 1e-6;
        assert!((l.1[1] - 0.5).abs() < 1e-9 && on(at));
        assert_eq!((a.tool, a.sel), (Tool::Select, Sel::Helper(n)));
        stays(&mut a, "turned");
        assert!(a.run("undo") && a.sketch_doc().helper(n) == Some(was));
        // two clicks, then a press and a drag: the same line
        let to = [at[0] + 25.0, at[1] + 25.2];
        for dragged in [false, true] {
            a.helper_turn_start(n);
            if dragged {
                drag(&mut a, at, to);
            } else {
                click(&mut a, at);
                click(&mut a, to);
            }
            assert_eq!(last(&a), format!("aux helper {n} turn 45 about {} {}", at[0], at[1]), "{}", a.note);
            assert!(a.run("undo"));
        }
        // Esc ends it and changes nothing
        a.helper_turn_start(n);
        click(&mut a, at);
        a.key('\x1b');
        assert!(a.tool == Tool::Select && a.sketch_doc().helper(n) == Some(was));
    }
}

#[test]
fn a_typed_number_shifts_the_line_and_is_no_size() {
    // (through 0 30, up; upright, to the right; slanted, up)
    for (n, p, text, want) in [(2, [35.0, 30.0], "12", [0.0, 12.0]), (2, [35.0, 30.0], "-5", [0.0, -5.0]), (0, [35.0, 0.0], "7", [0.0, 7.0]), (3, [60.0, 15.0], "4", [4.0, 0.0])] {
        let mut a = app(LINES);
        let was = a.sketch_doc().helper(n).unwrap();
        click(&mut a, p);
        typed(&mut a, text);
        assert!(a.helper_typed_words().is_some_and(|w| w.contains("sideways")));
        a.frame();
        a.key('\n');
        assert_eq!(last(&a), format!("movepiece helper {n} by {} {}", want[0], want[1]), "{}", a.note);
        let now = a.sketch_doc().helper(n).unwrap();
        assert!(now.1 == was.1 && near(now.0, [was.0[0] + want[0], was.0[1] + want[1]]));
        // the same number again: once more that far
        typed(&mut a, text);
        a.key('\n');
        assert!(near(a.sketch_doc().helper(n).unwrap().0, [was.0[0] + 2.0 * want[0], was.0[1] + 2.0 * want[1]]), "{}", a.note);
        stays(&mut a, "shifted");
        assert!(a.run("undo") && a.run("undo") && a.sketch_doc().helper(n) == Some(was));
    }
    let mut a = app(LINES);
    for (line, why) in [("aux helper 0 turn 5", "about"), ("aux helper 0 angle 45", "angle"), ("aux helper 8 turn 6 about 0 0", "0 to 3")] {
        assert!(!a.run(line) && a.note.contains(why), "{line}: {}", a.note);
    }
}

#[test]
fn the_panel_does_it_with_the_line_clicked_after_the_tool_or_before() {
    let mut a = app(LINES);
    // the tool first
    assert!(a.form_named("tool.helper", "Turn"));
    click(&mut a, [35.0, 30.0]);
    typed(&mut a, "20\t0\t30\n");
    assert_eq!(last(&a), "aux helper 2 turn 20 about 0 30", "{}", a.note);
    // the line first
    let mut a = app(LINES);
    click(&mut a, [35.0, 30.0]);
    assert!(a.form_named("tool.helper", "Take away"));
    a.script("key enter").unwrap();
    assert_eq!(last(&a), "delete helper 2", "{}", a.note);
}
