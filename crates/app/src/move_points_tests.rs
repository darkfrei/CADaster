// Move from a point to a point, by command and by clicks; and a parallel helper line at a typed distance
use crate::app::{App, Mode, Sel, Tool};
use crate::settings::Settings;

type P = [f64; 2];

fn app(cmds: &str) -> App {
    let mut a = App::new(Settings::defaults());
    a.script(&format!("size 1255 1000; ui sketch.xy; {cmds}; key v")).unwrap();
    assert!(!a.note.starts_with('!'), "{}", a.note);
    a
}

fn go(a: &mut App, what: &str, p: P) {
    let q = a.px(p);
    a.script(&format!("{what} {} {}", q[0], q[1])).unwrap();
}

fn typed(a: &mut App, text: &str) {
    text.chars().for_each(|c| a.key(c));
}

fn last(a: &App) -> String {
    a.project.recipe().last().cloned().unwrap_or_default()
}

fn line(a: &App, i: usize) -> (P, P) {
    a.sketch_doc().line(i)
}

#[test]
fn from_a_point_to_a_point_by_command() {
    let mut a = app("rect from 0 0 to 40 30; circle at 20 15 radius 4");
    assert!(a.run("movepiece line 2 circle 0 helper 1 from 40 30 to 45 42.5"), "{}", a.note);
    assert_eq!(last(&a), "movepiece line 2 circle 0 helper 1 from 40 30 to 45 42.5");
    // what moves keeps its size, what hangs on it changes its own
    assert_eq!((line(&a, 2), line(&a, 1), line(&a, 0)), (([45.0, 42.5], [5.0, 42.5]), ([40.0, 0.0], [45.0, 42.5]), ([0.0, 0.0], [40.0, 0.0])));
    assert_eq!((a.sketch_doc().circle(0).0, a.sketch_doc().helper(1).unwrap().0), ([25.0, 27.5], [5.0, 12.5]));
    let mut b = App::new(Settings::defaults());
    b.load(&a.project_text()).unwrap();
    assert_eq!((line(&b, 1), b.project.recipe()), (line(&a, 1), a.project.recipe()));
    assert!(a.run("undo") && line(&a, 2) == ([40.0, 30.0], [0.0, 30.0]));
    for (text, why) in [("movepiece line 2 from 0 0", "go together"), ("movepiece line 2 to 0 0", "go together"), ("movepiece line 2", "the way is missing"), ("movepiece line 2 by 1 1 from 0 0 to 1 1", "either by")] {
        assert!(!a.run(text) && a.note.contains(why), "{text}: {}", a.note);
    }
}

#[test]
fn two_clicks_move_what_is_picked() {
    let mut a = app("rect from 0 0 to 40 30; circle at 80 50 radius 6");
    go(&mut a, "click", [20.0, 30.0]);
    a.script("key i").unwrap();
    // the button of the panel
    let b = a.move_boxes().into_iter().find(|b| b.4 == "points").unwrap();
    a.script(&format!("click {} {}", b.0 + 9.0, b.1 + 9.0)).unwrap();
    assert!(a.move_two() && a.note.contains("start from"), "{}", a.note);
    a.frame();
    // from the end of the line (beside it: it is caught) to the centre of the circle
    let near = a.px([40.0, 30.0]);
    a.script(&format!("click {} {}", near[0] + 4.0, near[1] - 3.0)).unwrap();
    assert_eq!(a.mv.two, Some(Some([40.0, 30.0])), "{}", a.note);
    let q = a.px([80.0, 50.0]);
    a.script(&format!("move {} {}", q[0] + 3.0, q[1])).unwrap();
    assert_eq!(a.piece_way(), [40.0, 20.0]);
    a.frame();
    a.script(&format!("click {} {}", q[0] + 3.0, q[1])).unwrap();
    assert_eq!(last(&a), "movepiece line 2 from 40 30 to 80 50", "{}", a.note);
    assert_eq!((line(&a, 2), a.move_total(0), a.move_total(1)), (([80.0, 50.0], [40.0, 50.0]), 40.0, 20.0));
    // once more; Esc lets the start go first, a typed number is the typed way again
    go(&mut a, "click", [0.0, 0.0]);
    a.key('\x1b');
    assert!(a.move_two() && a.mv.two == Some(None) && a.tool == Tool::Move);
    typed(&mut a, "50\n");
    assert_eq!((last(&a).as_str(), a.move_two()), ("movepiece line 2 by 10 0", false), "{}", a.note);
    // Cancel takes both back, each once
    a.key('\x1b');
    assert_eq!((line(&a, 2), a.tool), (([40.0, 30.0], [0.0, 30.0]), Tool::Select), "{}", a.note);
    // by the menu of the piece, done with Enter
    go(&mut a, "click", [20.0, 30.0]);
    a.piece_menu_do(crate::move_points::MENU_POINTS);
    go(&mut a, "click", [0.0, 30.0]);
    go(&mut a, "click", [0.0, 45.0]);
    a.key('\n');
    assert_eq!((last(&a).as_str(), a.tool), ("movepiece line 2 from 0 30 to 0 45", Tool::Select), "{}", a.note);
}

#[test]
fn a_parallel_at_a_typed_distance_touches_the_circle() {
    // a line through the centre of a circle at an angle, and one beside it by the radius
    let mut a = app("circle at 30 20 radius 10; aux at 30 20 dir 3 4");
    a.key('q');
    go(&mut a, "click", [45.0, 40.0]);
    assert!(a.base.is_some() && a.note.contains("type its distance"), "{}", a.note);
    go(&mut a, "move", [60.0, 20.0]);
    a.frame();
    typed(&mut a, "10");
    assert_eq!(a.typed, "10");
    a.frame();
    a.key('\n');
    let h = a.sketch_doc().helper(3).unwrap();
    // on the side of the mouse: right of the line, by the normal 4 -3 / 5
    assert!((h.0[0] - 38.0).abs() < 1e-9 && (h.0[1] - 14.0).abs() < 1e-9 && h.1 == [0.6, 0.8], "{h:?} {}", last(&a));
    // the tool stays on this line: the other side, taken by a click
    go(&mut a, "move", [0.0, 40.0]);
    typed(&mut a, "10");
    go(&mut a, "click", [0.0, 40.0]);
    let h = a.sketch_doc().helper(4).unwrap();
    assert!((h.0[0] - 22.0).abs() < 1e-9 && (h.0[1] - 26.0).abs() < 1e-9, "{h:?}");
    // through a point as before, and Undo is still about what was made
    go(&mut a, "click", [30.0, 60.0]);
    assert!(last(&a).starts_with("aux at 30 60 dir "), "{}", last(&a));
    a.key('z');
    assert_eq!(a.sketch_doc().helpers().len(), 5);
    typed(&mut a, "0\n");
    assert!(a.note.contains("above 0") && a.sketch_doc().helpers().len() == 5, "{}", a.note);
}

#[test]
fn the_line_of_a_parallel_may_be_picked_first() {
    for (p, m, want) in [([20.0, 0.0], [20.0, 50.0], "aux at 0 12 dir 1 0"), ([40.0, 15.0], [90.0, 15.0], "aux at 52 0 dir 0 1")] {
        let mut a = app("rect from 0 0 to 40 30; delete helper 0 1");
        go(&mut a, "click", p);
        assert!(matches!(a.sel, Sel::Line(_)));
        a.key('q');
        assert!(a.base.is_some() && a.mode == Mode::Sketch, "{}", a.note);
        go(&mut a, "move", m);
        typed(&mut a, "12\n");
        assert_eq!(last(&a), want, "{}", a.note);
    }
}

#[test]
fn no_number_of_a_helper_tool_goes_to_the_pull() {
    // (an outline is there: a pull would work)
    for (key, clicks) in [('q', 0), ('w', 0), ('w', 1), ('t', 0), ('t', 1)] {
        let mut a = app("rect from 10 10 to 40 30");
        a.key(key);
        if clicks > 0 {
            go(&mut a, "click", [70.0, 0.0]);
            assert!(a.base.is_some());
        }
        let n = a.project.recipe().len();
        typed(&mut a, "2.8");
        assert!(a.typed.is_empty() && a.note.contains("click the") && a.note.contains("no number belongs here yet"), "{key} {clicks}: {}", a.note);
        a.frame();
        a.key('\n');
        assert_eq!(a.project.recipe().len(), n, "{key} {clicks}: {}", a.note);
    }
    // a parallel with its line: the distance, never the height
    let mut a = app("rect from 10 10 to 40 30");
    a.key('q');
    go(&mut a, "click", [70.0, 0.0]);
    go(&mut a, "move", [70.0, 20.0]);
    typed(&mut a, "2.8\n");
    assert_eq!(last(&a), "aux at 0 2.8 dir 1 0", "{}", a.note);
}

#[test]
fn the_angle_of_a_helper_line_takes_a_minus() {
    let mut a = app("");
    a.key('t');
    go(&mut a, "click", [40.0, 0.0]);
    go(&mut a, "click", [20.0, 10.0]);
    typed(&mut a, "-45");
    assert_eq!(a.typed, "-45", "{}", a.note);
    a.frame();
    a.key('\n');
    let h = a.sketch_doc().helper(2).unwrap();
    assert!(h.0 == [20.0, 10.0] && (h.1[0] + h.1[1]).abs() < 1e-12, "{h:?} {}", last(&a));
}
