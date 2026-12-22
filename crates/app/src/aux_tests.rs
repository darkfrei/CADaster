// auxiliary lines and circles: a flag on a drawn thing, never part of an outline
use crate::app::{App, Mode, Sel};
use crate::settings::Settings;

fn app() -> App {
    let mut a = App::new(Settings::defaults());
    a.script("size 1000 700").unwrap();
    a
}

fn vol(a: &App) -> f64 {
    a.part_doc().part.as_ref().map_or(f64::NAN, |p| p.volume)
}

#[test]
fn a_rectangle_with_an_auxiliary_side_is_no_outline() {
    let mut a = app();
    assert!(a.run("rect from 0 0 to 40 20"));
    assert!(a.run("aux line 2"));
    assert!(a.doc().line_aux(2) && !a.doc().line_aux(1));
    assert!(!a.run("extrude height 10"), "{}", a.note);
    assert!(a.note.contains("line 2 is auxiliary"), "{}", a.note);
    assert!(a.run("aux line 2 off"));
    assert!(a.run("extrude height 10"), "{}", a.note);
    assert!((vol(&a) - 8000.0).abs() < 1e-6);
    // after the extrude the sketch is free: a side turns auxiliary, the part stays, and the next
    // pull is refused with the reason
    assert!(a.run("aux line 0"), "{}", a.note);
    assert!(a.doc().line_aux(0));
    assert!((vol(&a) - 8000.0).abs() < 1e-6);
    assert!(!a.run("extrude height 10") && a.note.contains("line 0 is auxiliary"), "{}", a.note);
    assert!((vol(&a) - 8000.0).abs() < 1e-6);
}

#[test]
fn an_auxiliary_diagonal_changes_nothing_of_the_body() {
    let mut a = app();
    assert!(a.run("rect from 0 0 to 40 20"));
    assert!(a.run("line from 0 0 to 40 20 aux"), "{}", a.note);
    assert_eq!(a.doc().line_count(), 5);
    assert!(a.doc().line_aux(4));
    assert!(a.run("extrude height 10"), "{}", a.note);
    assert!((vol(&a) - 8000.0).abs() < 1e-6, "{}", vol(&a));
    // the diagonal can be made real and auxiliary again
    assert!(a.run("aux line 4 off") && !a.doc().line_aux(4));
    assert!(a.run("aux line 4") && a.doc().line_aux(4));
}

#[test]
fn an_auxiliary_circle_makes_no_hole() {
    let mut a = app();
    assert!(a.run("rect from 0 0 to 100 100"));
    assert!(a.run("circle at 50 50 radius 10 aux"));
    assert!(a.doc().circle_aux(0));
    assert!(a.run("extrude height 10"), "{}", a.note);
    assert!((vol(&a) - 100_000.0).abs() < 1e-6, "{}", vol(&a));
    // real again: a hole, in the part that is pulled next
    assert!(a.run("aux circle 0 off"));
    assert!((vol(&a) - 100_000.0).abs() < 1e-6, "{}", vol(&a));
    assert!(a.run("extrude height 10"), "{}", a.note);
    let hole = 100_000.0 - std::f64::consts::PI * 100.0 * 10.0;
    assert!((vol(&a) - hole).abs() < 0.5, "{}", vol(&a));
    assert!(a.run("aux circles 0") && a.run("extrude height 10"));
    assert!((vol(&a) - 100_000.0).abs() < 1e-6);
}

#[test]
fn numbers_of_lines_never_shift() {
    // an auxiliary line first, then a rectangle: lines 1..4 are the sides, whatever the flags
    let mut a = app();
    assert!(a.run("line from 0 0 to 5 5 aux"));
    assert!(a.run("rect from 0 0 to 40 20"));
    assert_eq!(a.doc().line_count(), 5);
    let before: Vec<_> = (0..5).map(|i| a.doc().line(i)).collect();
    assert!(a.run("aux line 0 off"));
    assert!(a.run("aux line 0"));
    assert!(a.run("aux lines 0,2-3"));
    assert!(a.run("aux lines 0,2-3 off"));
    let after: Vec<_> = (0..5).map(|i| a.doc().line(i)).collect();
    assert_eq!(before, after);
    assert_eq!(a.doc().line_count(), 5);
    // `len line 1` is the first side of the rectangle, the line after the auxiliary one
    assert!(a.run("len line 1 length 50"), "{}", a.note);
    let (p, q) = a.doc().line(1);
    assert!((((q[0] - p[0]).powi(2) + (q[1] - p[1]).powi(2)).sqrt() - 50.0).abs() < 1e-6);
}

#[test]
fn the_sides_of_a_plate_keep_their_numbers() {
    // the same plate with and without an auxiliary line drawn first, and a flange on side 1
    let plate = |first: &str| {
        let mut a = app();
        if !first.is_empty() {
            assert!(a.run(first), "{}", a.note);
        }
        for c in ["rect from 0 0 to 200 100", "sheet.plate thickness 2 radius 2 k 0.33", "sheet.flange side 1 angle 90 height 30"] {
            assert!(a.run(c), "{c}: {}", a.note);
        }
        // a second flange on the side that is the last one, side 3
        assert!(a.run("sheet.flange side 3 angle 90 height 20"), "{}", a.note);
        vol(&a)
    };
    let plain = plate("");
    let with = plate("line from 10 10 to 50 50 aux");
    let with_circle = plate("circle at 100 50 radius 10 aux");
    assert!((plain - with).abs() < 1e-6, "{plain} {with}");
    assert!((plain - with_circle).abs() < 1e-6, "{plain} {with_circle}");
    // a side of the sketch that becomes auxiliary afterwards: the plate and its flanges stay, and
    // the sketch gives no plate any more
    let mut a = app();
    for c in ["rect from 0 0 to 200 100", "sheet.plate thickness 2 radius 2 k 0.33", "sheet.flange side 1 angle 90 height 30"] {
        assert!(a.run(c));
    }
    let v = vol(&a);
    assert!(a.run("aux line 1"), "{}", a.note);
    assert!((vol(&a) - v).abs() < 1e-9);
    assert!(!a.run("sheet.plate thickness 2 radius 2 k 0.33"), "{}", a.note);
    assert!(a.note.contains("line 1 is auxiliary"), "{}", a.note);
    assert!((vol(&a) - v).abs() < 1e-9);
}

#[test]
fn undo_keeps_the_property() {
    let mut a = app();
    for c in ["rect from 0 0 to 40 20", "aux lines 0,2", "circle at 10 10 radius 3", "aux circle 0", "circle at 20 10 radius 2"] {
        assert!(a.run(c), "{c}: {}", a.note);
    }
    assert!(a.run("undo"));
    assert!(a.doc().circle_aux(0) && a.doc().line_aux(0) && a.doc().line_aux(2));
    assert_eq!(a.doc().circle_count(), 1);
    assert!(a.run("undo"));
    assert!(!a.doc().circle_aux(0) && a.doc().line_aux(0));
    assert!(a.run("undo") && a.run("undo"));
    assert!(!a.doc().line_aux(0) && !a.doc().line_aux(2));
}

#[test]
fn the_drawing_mode_is_not_logged_and_old_lines_stay_as_they_are() {
    let mut a = app();
    assert!(a.run("rect from 0 0 to 10 10"));
    let n = a.project.recipe().len();
    assert!(a.run("aux mode on"));
    assert!(a.aux_mode);
    assert_eq!(a.project.recipe().len(), n, "the mode is not a step of the model");
    assert!(a.run("circle at 5 5 radius 2"));
    assert!(a.doc().circle_aux(0));
    // the log keeps the flag, so a replay does not depend on the mode
    assert_eq!(a.project.recipe().last().unwrap(), "circle at 5 5 radius 2 aux");
    assert!(a.run("aux mode off"));
    assert!(a.run("circle at 6 6 radius 1"));
    assert!(!a.doc().circle_aux(1));
    assert_eq!(a.project.recipe().last().unwrap(), "circle at 6 6 radius 1");
    assert_eq!(a.project.recipe()[n - 1], "rect from 0 0 to 10 10");
    assert!(!a.run("aux mode maybe"));
}

#[test]
fn helper_lines_are_listed_and_removed() {
    let mut a = app();
    assert!(a.run("rect from 0 0 to 10 10"));
    assert!(a.run("aux at 0 0 dir 1 1"));
    assert!(a.run("aux at 5 5 dir 0 1"));
    assert!(a.run("list"));
    assert!(a.note.contains("helper lines 0:") && a.note.contains("; 1:"), "{}", a.note);
    assert!(!a.run("aux helper 1"), "{}", a.note);
    assert!(a.run("aux helper 0 off"), "{}", a.note);
    assert_eq!(a.doc().aux().len(), 1);
    assert!(a.doc().aux()[0].1[0].abs() < 1e-9);
    assert!(!a.run("aux helper 3 off"));
}

#[test]
fn the_key_and_the_button_toggle_the_selected_or_the_mode() {
    let mut a = app();
    a.mode = Mode::Sketch;
    assert!(a.run("rect from 0 0 to 40 20"));
    // nothing selected: the mode
    a.key('\u{e020}');
    assert!(a.aux_mode);
    a.key('\u{e020}');
    assert!(!a.aux_mode);
    // two lines selected (Shift adds): both become auxiliary, then real again
    a.sel = Sel::Line(0);
    a.sel_more = vec![Sel::Line(2)];
    a.key('\u{e020}');
    assert!(a.doc().line_aux(0) && a.doc().line_aux(2) && !a.doc().line_aux(1));
    assert!(!a.aux_mode);
    a.key('\u{e020}');
    assert!(!a.doc().line_aux(0) && !a.doc().line_aux(2));
    // the settings name the key
    assert_eq!(a.set.key_of('\u{e020}'), "X");
}

#[test]
fn a_chain_with_an_auxiliary_line_in_the_middle_keeps_the_first_real_run() {
    let mut a = app();
    assert!(a.run("chain points 0 0 0 20 30 20 30 0"));
    assert!(a.doc().has_profile());
    assert!(a.run("aux line 1"));
    // the real run is line 0 alone
    assert!(a.doc().has_profile());
    assert!(a.run("aux lines 0-2"));
    assert!(!a.doc().has_profile());
}

#[test]
fn a_centre_line_is_a_second_state_and_also_no_outline() {
    let mut a = app();
    assert!(a.run("rect from 0 0 to 40 20"));
    assert!(a.run("line from 20 -5 to 20 25 centre"), "{}", a.note);
    assert_eq!(a.doc().line_state(4), 2);
    assert!(a.run("aux line 4"));
    assert_eq!(a.doc().line_state(4), 1);
    assert!(a.run("aux line 4 centre") && a.doc().line_state(4) == 2);
    assert!(a.run("extrude height 10"), "{}", a.note);
    assert!((vol(&a) - 8000.0).abs() < 1e-6);
    assert!(a.run("aux line 1 centre") && !a.run("extrude height 10"), "{}", a.note);
    assert!(a.note.contains("line 1 is a centre line"), "{}", a.note);
    assert!(!a.run("rect from 0 0 to 1 1 aux centre"));
    assert_eq!(a.project.recipe().iter().filter(|c| c.ends_with("centre")).count(), 3);
}
