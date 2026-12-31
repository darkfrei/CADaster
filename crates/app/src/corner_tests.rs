use crate::app::{App, Sel, Tool};
use crate::settings::Settings;

fn app(script: &str) -> App {
    let mut a = App::new(Settings::defaults());
    a.script(&format!("size 1600 1200; sketch xy origin_lines on; ui sketch.xy; {script}")).unwrap();
    a
}

fn click(a: &mut App, p: [f64; 2]) {
    let q = a.px(p);
    a.script(&format!("click {} {}", q[0], q[1])).unwrap();
}

fn last(a: &App) -> String {
    a.project.recipe().last().cloned().unwrap_or_default()
}

fn typed(a: &mut App, s: &str) {
    s.chars().for_each(|c| a.key(c));
}

// the radii of the cylinder faces of the part that is active
fn cylinders(a: &App) -> Vec<f64> {
    use cadaster_kernel::Surface;
    a.project.part_doc().part.as_ref().unwrap().solid.faces.iter().filter_map(|f| match f.surface { Surface::Cylinder { radius, .. } => Some(radius), _ => None }).collect()
}

#[test]
fn fillet_of_a_sketch_corner_is_a_true_arc_and_a_cylinder_of_the_body() {
    let mut a = app("rect from 0 0 to 40 30");
    a.script("ui sketch.round").unwrap();
    assert!(a.tool == Tool::Round && a.note.starts_with("Type the radius"), "{}", a.note);
    typed(&mut a, "5\n");
    click(&mut a, [40.0, 30.0]);
    assert_eq!(last(&a), "roundcorner line 1 2 radius 5", "{}", a.note);
    let d = a.sketch_doc();
    assert_eq!((d.line(1), d.line(2), d.line(4)), (([40.0, 0.0], [40.0, 25.0]), ([35.0, 30.0], [0.0, 30.0]), ([40.0, 25.0], [35.0, 30.0])), "{}", a.note);
    assert!(!d.is_straight(4));
    a.script("extrude height 10").unwrap();
    assert_eq!(cylinders(&a), [5.0], "{}", a.note);
    let v = a.project.part_doc().part.as_ref().unwrap().volume;
    let want = (40.0 * 30.0 - 25.0 * (1.0 - std::f64::consts::FRAC_PI_4)) * 10.0;
    assert!((v - want).abs() < want * 1e-3, "{v} {want}");
}

#[test]
fn fillet_three_corners_in_a_row_with_one_radius() {
    let mut a = app("rect from 0 0 to 40 30; ui sketch.round");
    typed(&mut a, "4\n");
    for p in [[0.0, 0.0], [40.0, 0.0], [40.0, 30.0]] {
        click(&mut a, p);
        assert!(a.tool == Tool::Round && !a.note.starts_with('!'), "{}", a.note);
    }
    let made: Vec<String> = a.project.recipe().into_iter().filter(|l| l.starts_with("roundcorner")).map(|l| l.to_string()).collect();
    assert_eq!(made, ["roundcorner line 0 3 radius 4", "roundcorner line 0 1 radius 4", "roundcorner line 1 2 radius 4"]);
    a.script("extrude height 5").unwrap();
    assert_eq!(cylinders(&a), [4.0, 4.0, 4.0], "{}", a.note);
    // one undo takes one corner back (and the pull is one step of its own)
    a.script("undo; undo").unwrap();
    assert_eq!(a.project.recipe().iter().filter(|l| l.starts_with("roundcorner")).count(), 2);
}

#[test]
fn fillet_refusals_change_nothing() {
    let mut a = app("rect from 0 0 to 40 10; line from 60 0 to 80 0; line from 0 40 to 20 40; line from 0 40 to 0 60; line from 0 40 to 20 60");
    let n = a.project.recipe().len();
    for (line, why) in [
        ("roundcorner line 0 1 radius 10", "too large for the shorter side"),
        ("roundcorner line 0 2 radius 1", "do not meet"),
        ("roundcorner line 0 0 radius 1", "two lines"),
        ("roundcorner line 0 1 radius 0", "above 0"),
        ("roundcorner line 0 99 radius 1", "there is no line 99"),
        ("roundcorner line 5 6 radius 1", "ends in this corner too"),
        ("roundcorner line 0 1", "radius"),
    ] {
        assert!(!a.run(line) && a.note.contains(why), "{line}: {}", a.note);
    }
    assert_eq!(a.project.recipe().len(), n);
    a.script("ui sketch.round").unwrap();
    click(&mut a, [40.0, 0.0]);
    assert!(a.note.starts_with("! type the radius first"), "{}", a.note);
    typed(&mut a, "20\n");
    click(&mut a, [40.0, 0.0]);
    assert!(a.note.contains("too large for the shorter side"), "{}", a.note);
    for (p, why) in [([60.0, 0.0], "one line ends here"), ([50.0, 25.0], "no corner lies here"), ([0.0, 40.0], "more than two lines")] {
        click(&mut a, p);
        assert!(a.note.contains(why), "{p:?}: {}", a.note);
    }
    assert_eq!(a.project.recipe().len(), n);
    // a corner that was rounded is no corner of two straight lines any more
    typed(&mut a, "2\n");
    click(&mut a, [40.0, 0.0]);
    let arc = a.sketch_doc().line(8).0;
    click(&mut a, arc);
    assert!(a.note.contains("straight lines"), "{}", a.note);
}

#[test]
fn fillet_keeps_a_set_size_and_takes_what_was_picked_first() {
    let mut a = app("rect from 0 0 to 40 30; len line 0 length 40");
    a.script("ui sketch.select").unwrap();
    click(&mut a, [40.0, 30.0]);
    assert!(matches!(a.sel, Sel::End(..)), "{:?}", a.sel);
    a.script("ui sketch.round").unwrap();
    typed(&mut a, "6\n");
    assert_eq!(last(&a), "roundcorner line 1 2 radius 6", "{}", a.note);
    // the corner at the sized line: the size takes the new length
    click(&mut a, [40.0, 0.0]);
    assert!(a.sketch_doc().line_sized(0), "{}", a.note);
    assert_eq!(a.sketch_doc().line(0), ([0.0, 0.0], [34.0, 0.0]));
    // two lines that were drawn apart
    let mut a = app("line from 0 0 to 20 0; line from 20 20 to 20 0");
    a.script("roundcorner line 0 1 radius 3").unwrap();
    assert_eq!((a.sketch_doc().line(0).1, a.sketch_doc().line(1).1), ([17.0, 0.0], [20.0, 3.0]), "{}", a.note);
}

#[test]
fn fillet_half_outline_with_a_round_corner_closes_with_its_image() {
    let mut a = app("chain points 0 0 20 0 20 10 0 10; roundcorner line 0 1 radius 3");
    a.script("mirrorpiece line 0 1 2 3 about helper 1; extrude height 5").unwrap();
    assert_eq!(cylinders(&a), [3.0, 3.0], "{}", a.note);
}

#[test]
fn mirror_by_an_origin_line_is_mirror_by_a_line_drawn_over_it() {
    for (at, over, helper) in [([0.0, 45.0], "aux at 0 0 dir 0 1", 1), ([45.0, 0.0], "aux at 0 0 dir 1 0", 0)] {
        let drawn = "rect from 5 5 to 20 15; circle at 30 20 radius 4";
        let mut a = app(drawn);
        a.script("ui sketch.mirror").unwrap();
        click(&mut a, [12.0, 5.0]);
        click(&mut a, [34.0, 20.0]);
        a.key('\n');
        let q = a.px(at);
        a.script(&format!("move {} {}", q[0], q[1])).unwrap();
        assert_eq!(a.hover_sel, Sel::Helper(helper));
        click(&mut a, at);
        assert_eq!(last(&a), format!("mirrorpiece line 0 circle 0 about helper {helper}"), "{}", a.note);
        // the same without origin lines, by a helper line that is drawn there
        let mut b = App::new(Settings::defaults());
        b.script(&format!("size 1600 1200; sketch xy; {drawn}; {over}; mirrorpiece line 0 circle 0 about helper 0")).unwrap();
        let (d, e) = (a.sketch_doc(), b.sketch_doc());
        assert_eq!((d.line(4), d.circle(1)), (e.line(4), e.circle(1)));
    }
}

#[test]
fn fillet_menu_lines_that_name_a_way_choose_it() {
    for (button, line, way) in [("Rectangle", "Center and corner", "Center"), ("Rectangle", "Two corners", "2 corners"), ("Circle", "Two points (diameter)", "2 points"), ("Circle", "Three points", "3 points"), ("Circle", "Center and radius", "Center"), ("Arc", "Three points", "Arc 3 points"), ("Line/Arc", "At angle", "At angle"), ("Line/Arc", "Chain of lines", "Line"), ("Line/Arc", "Line", "Line")] {
        let mut a = app("ribbon set direct");
        // (the tool was left in another way before)
        if button == "Rectangle" && way == "2 corners" {
            a.script("ui sketch.rect; click tab \"Center\"").unwrap();
        }
        a.script(&format!("click button \"Modeling | Draw | {button} > {line}\"")).unwrap();
        assert_eq!(a.ways().map(|w| w.1[w.2]), Some(way), "{button} > {line}: {}", a.note);
    }
    let mut a = app("ribbon set direct");
    a.script("click button \"Modeling | Draw | Rectangle > Center and corner\"").unwrap();
    click(&mut a, [10.0, 10.0]);
    click(&mut a, [14.0, 13.0]);
    assert_eq!(last(&a), "rect from 6 7 to 14 13", "{}", a.note);
}
