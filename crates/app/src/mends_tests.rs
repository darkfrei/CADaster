use super::*;
use crate::app::Tool;
use crate::settings::Settings;

fn app() -> App {
    let mut a = App::new(Settings::defaults());
    a.size = (1400, 900);
    a
}

fn go(a: &mut App, text: &str) {
    for c in text.split(';').map(str::trim) {
        a.script(c).unwrap_or_else(|e| panic!("{c}: {e}"));
        assert!(!a.note.starts_with('!'), "{c}: {}", a.note);
    }
}

#[test]
fn mends_the_list_of_sets_opens_under_its_button() {
    let mut a = app();
    let ((x, y, w, h), _) = a.set_box();
    a.press(x + w / 2.0, y + h / 2.0, "left");
    a.release("left");
    let p = a.popup.as_ref().expect("the list");
    assert!((p.x - x).abs() < 1.0 && (p.y - (y + h)).abs() < 1.0, "{} {} under {x} {y} {w} {h}", p.x, p.y);
    // it can be moved up to the top of the window and down below its button
    a.popup.as_mut().expect("the list").drag = 1;
    a.popup_moved(0.0, 0.0, -5000.0, -5000.0);
    let p = a.popup.as_ref().expect("the list");
    assert!(p.x == 0.0 && p.y < h, "{} {}", p.x, p.y);
    a.popup_moved(0.0, 0.0, 0.0, 5000.0);
    assert!(a.popup.as_ref().expect("the list").y > 800.0);
}

#[test]
fn mends_a_middle_click_ends_the_chain_of_the_line_tool_open() {
    let mut a = app();
    go(&mut a, "sketch xy");
    a.tool(Tool::Line);
    for p in [(500.0, 400.0), (700.0, 400.0), (700.0, 500.0)] {
        a.press(p.0, p.1, "left");
        a.release("left");
    }
    assert_eq!(a.pending.len(), 3, "{}", a.note);
    a.press(720.0, 520.0, "middle");
    a.release("middle");
    assert!(a.pending.is_empty() && !a.note.starts_with('!'), "{}", a.note);
    assert!(a.sketch_doc().line_count() == 2 && a.sketch_doc().region_ids().is_empty(), "two lines, open: {}", a.sketch_doc().line_count());
}

#[test]
fn mends_a_new_line_starts_on_the_way_line_and_arc_waits_for_a_piece() {
    let mut a = app();
    go(&mut a, "sketch xy");
    a.tool(Tool::Line);
    a.press(500.0, 400.0, "left");
    a.release("left");
    // one point, no piece: grey, and it says why
    a.line_way_take(1);
    assert!(a.note.starts_with("! an Arc goes on from a piece") && a.way.line == 0, "{}", a.note);
    a.press(700.0, 400.0, "left");
    a.release("left");
    a.line_way_take(1);
    assert_eq!(a.way.line, 1);
    a.tool(Tool::Rect);
    a.tool(Tool::Line);
    assert_eq!(a.way.line, 0);
}

#[test]
fn mends_move_takes_a_sketch_clicked_in_the_view() {
    let mut a = app();
    go(&mut a, "sketch xy; rect from 0 0 to 40 30; extrude height 5; sketch xz name Side; line from 0 20 to 30 40");
    go(&mut a, "activate row Part.1; select off; ui model.move");
    let side = a.project.find("Side.1").expect("row");
    let (_, p, q) = a.sketch_lines().into_iter().find(|l| l.0 == side).expect("the line of Side is drawn");
    let m = a.view.at(&[(p[0] + q[0]) / 2.0, (p[1] + q[1]) / 2.0, (p[2] + q[2]) / 2.0], a.size.0, a.size.1);
    a.press(m[0], m[1], "left");
    a.release("left");
    assert_eq!(a.picked, Some(side), "{}", a.note);
}

#[test]
fn mends_the_four_show_switches() {
    let mut a = app();
    go(&mut a, "sketch xy; rect from 0 0 to 40 30; extrude height 5; sketch xz name Side; line from 0 20 to 30 40; line from 0 10 to 30 10 aux; activate row Part.1");
    let all = a.sketch_lines().len();
    assert!(all >= 2, "{all}");
    for (id, key) in [("view.show_axes", SHOW_AXES), ("view.show_sizes", SHOW_SIZES), ("view.show_sketches", SHOW_SKETCHES), ("view.show_aux", SHOW_AUX)] {
        assert!(a.shows(key), "{key} is on at the start");
        go(&mut a, &format!("ui {id}"));
        assert!(!a.shows(key), "{key}: {}", a.note);
        go(&mut a, &format!("set {key} on"));
        assert!(a.shows(key));
        for set in ["default", "direct"] {
            go(&mut a, &format!("ribbon set {set}"));
            assert!(a.ribbon.entries.iter().any(|e| e.run == format!("ui {id}") && !e.soon), "{set} {id}");
        }
    }
    go(&mut a, "set view.show_aux off");
    assert_eq!(a.sketch_lines().len(), all - 1);
    go(&mut a, "set view.show_sketches off");
    assert!(a.sketch_lines().is_empty());
}

#[test]
fn mends_the_set_direct_has_new_sketch_in_group_new() {
    let mut a = app();
    go(&mut a, "ribbon set direct");
    assert!(a.ribbon.entries.iter().any(|e| e.group == "New" && e.label == "Sketch" && e.run == "ui sketch.new"));
    go(&mut a, "ui sketch.new");
    assert_eq!(a.new_sketch_way(), Some(0), "the panel of the ways: {}", a.note);
}

#[test]
fn mends_an_export_says_first_what_became_of_a_thread() {
    let mut a = app();
    a.swin.files = false;
    go(&mut a, "fasteners.bolt size M6 length 30");
    let out = std::env::temp_dir().join(format!("cadaster-mends-{}", std::process::id()));
    std::fs::create_dir_all(&out).expect("folder");
    go(&mut a, &format!("stl file \"{}\" row \"Bolt M6x30.1\"", out.join("b.stl").display()));
    assert!(a.note.starts_with("real thread written: 1 part."), "{}", a.note);
    assert!(a.notice.starts_with("real thread written"));
    go(&mut a, &format!("step file \"{}\" row \"Bolt M6x30.1\"", out.join("b.step").display()));
    assert!(a.note.starts_with("the thread is NOT written: STEP gets the smooth bolt"), "{}", a.note);
    go(&mut a, "set stl.fastener_threads 0");
    go(&mut a, &format!("stl file \"{}\" row \"Bolt M6x30.1\"", out.join("b.stl").display()));
    assert!(a.note.starts_with("the thread is NOT written"), "{}", a.note);
    let _ = std::fs::remove_dir_all(&out);
}

#[test]
fn mends_delete_takes_a_line_and_leaves_the_rest_open() {
    let mut a = app();
    go(&mut a, "sketch xy; rect from 0 0 to 40 30; circle at 60 0 radius 5; len line 0 length 50; dia circle 0 diameter 12");
    assert_eq!(a.sketch_doc().lines_there().count(), 4);
    go(&mut a, "delete line 0");
    assert_eq!((a.sketch_doc().lines_there().count(), a.sketch_doc().circles_there().count()), (3, 1), "{}", a.note);
    assert!(a.note.contains("its size went with it") && a.note.contains("open now"), "{}", a.note);
    // a pull now finds the circle alone
    assert_eq!(a.sketch_doc().region_ids().len(), 1);
    go(&mut a, "undo");
    assert_eq!((a.sketch_doc().lines_there().count(), a.sketch_doc().region_ids().len()), (4, 2), "{}", a.note);
    go(&mut a, "delete line 1 3 circle 0");
    assert_eq!((a.sketch_doc().lines_there().count(), a.sketch_doc().circles_there().count()), (2, 0), "{}", a.note);
    // the file plays again
    let again = a.project.recipe();
    assert!(again.iter().any(|l| l.contains("delete line 1 3 circle 0")), "{again:?}");
    assert!(!a.run("delete line 7") && a.note.contains("there is no line 7"), "{}", a.note);
}

#[test]
fn mends_the_key_delete_takes_what_is_selected_in_the_sketch() {
    let mut a = app();
    go(&mut a, "sketch xy; rect from 0 0 to 40 30");
    a.sel = Sel::Line(2);
    a.sel_more = vec![Sel::Line(0)];
    a.key('\x7f');
    assert_eq!(a.sketch_doc().lines_there().count(), 2, "{}", a.note);
    assert!(a.sel == Sel::None && a.sel_more.is_empty());
}

#[test]
fn mends_a_row_chosen_after_a_line_takes_the_key_delete() {
    let mut a = app();
    go(&mut a, "sketch xy; rect from 0 0 to 40 30");
    a.sel = Sel::Line(2);
    let row = a.project.find("Sketch.1").expect("row");
    let line = a.rows().into_iter().find(|l| l.row == row).expect("its line in the tree");
    a.tree_choose(&line, "left");
    assert!(a.sel == Sel::None, "{}", a.note);
}

#[test]
fn mends_ribbon_list_names_every_button() {
    let mut a = app();
    for set in ["default", "direct"] {
        go(&mut a, &format!("ribbon list {set}"));
        assert!(a.note.contains("| ui sketch.line | built"), "{}", &a.note[..a.note.len().min(2000)]);
    }
    assert!(a.note.contains("| not built") && a.note.contains("grey: "));
    assert!(a.note.contains("Modeling | New | Sketch | ui sketch.new | built"));
    assert!(!a.run("ribbon list nosuch") && a.note.contains("there is no set nosuch"));
}

#[test]
fn mends_the_wheel_over_the_tabs_changes_the_tab() {
    let mut a = app();
    go(&mut a, "ribbon set direct");
    let first = a.tab_now();
    go(&mut a, "move 300 10; wheel -1");
    assert_eq!(a.tab_now(), first + 1);
    go(&mut a, "wheel 1");
    assert_eq!(a.tab_now(), first);
    go(&mut a, "set mouse.tab_wheel inverted; wheel 1");
    assert_eq!(a.tab_now(), first + 1);
    // where the tabs do not fit, the wheel still reaches the last one
    a.size = (500, 700);
    go(&mut a, "set mouse.tab_wheel normal; wheel -30");
    assert_eq!(a.tab_now(), a.ribbon.layout.tabs.len() - 1);
}
