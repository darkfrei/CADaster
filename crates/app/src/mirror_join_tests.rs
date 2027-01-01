use crate::app::App;
use crate::settings::Settings;

fn app(lines: &str) -> App {
    let mut a = App::new(Settings::defaults());
    for l in lines.split(';').map(str::trim).filter(|l| !l.is_empty()) {
        ok(&mut a, l);
    }
    a
}

fn ok(a: &mut App, line: &str) {
    assert!(a.run(line), "{line}: {}", a.note);
}

/// volume and faces of a row
fn body(a: &App, row: &str) -> (f64, usize) {
    let i = a.project.find(row).unwrap();
    let p = a.project.doc_at(i).unwrap().part.as_ref().unwrap();
    assert!(p.solid.check().is_ok());
    (p.volume, p.faces)
}

fn is(a: &App, row: &str, volume: f64, faces: usize) {
    let b = body(a, row);
    assert!((b.0 - volume).abs() < 1e-6 * volume && b.1 == faces, "{b:?}, wanted {volume} and {faces}: {}", a.note);
}

fn rows(a: &App) -> usize {
    a.project.nodes.len()
}

fn history(a: &App, row: &str) -> Vec<String> {
    a.project.doc_at(a.project.find(row).unwrap()).unwrap().history().to_vec()
}

#[test]
fn a_quarter_becomes_the_whole_in_two_lines() {
    // a quarter of a block 40 x 20 x 10 with a hole of 8 in its middle
    let mut a = app("sketch xy; rect from 0 0 to 20 10; extrude height 10; sketch add on 1 face top; circle at 0 0 radius 4; extrude cut through");
    let quarter = body(&a, "Part.1");
    let (n, lines) = (rows(&a), history(&a, "Part.1").len());
    ok(&mut a, "mirror join about plane yz");
    ok(&mut a, "mirror join about plane xz");
    assert_eq!((rows(&a), history(&a, "Part.1").len()), (n, lines + 2));
    assert_eq!(history(&a, "Part.1").last().unwrap(), "mirror join about plane xz at 0");
    // six sides and ONE round wall: as if it had been drawn whole
    is(&a, "Part.1", 4.0 * quarter.0, 7);
    assert_eq!(a.project.recipe().last().unwrap(), "mirror join row \"Part.1\" about plane xz at 0");
    // once more: it is its own image
    assert!(!a.run("mirror join about plane xz") && a.note.contains("its own mirror image"), "{}", a.note);
    // one undo each
    ok(&mut a, "undo");
    is(&a, "Part.1", 2.0 * quarter.0, 8);
    ok(&mut a, "undo");
    is(&a, "Part.1", quarter.0, quarter.1);
}

#[test]
fn an_eighth_goes_over_its_slanted_face() {
    let (r, h) = (4.0f64, 10.0);
    let mut a = app("sketch xy; poly points 0 0 20 0 20 20; extrude height 10; sketch add on 1 face top; circle at 0 0 radius 4; extrude cut through");
    ok(&mut a, "mirror join about face near 10 10 5");
    assert!(history(&a, "Part.1").last().unwrap().starts_with("mirror join about through "), "{:?}", history(&a, "Part.1"));
    ok(&mut a, "mirror join about plane xz");
    ok(&mut a, "mirror join about plane yz");
    is(&a, "Part.1", 1600.0 * h - std::f64::consts::PI * r * r * h, 7);
}

#[test]
fn a_plane_off_the_origin_a_moved_part_and_an_instance() {
    let mut a = app("sketch xy; rect from 0 0 to 20 10; extrude height 5; place row Part.1 dx 100 dz 7; turn row Part.1 axis z angle 90 center 100 0 0");
    // (the part lies from x 90 to 100, y 0 to 20)
    ok(&mut a, "mirror join about plane yz at 100");
    is(&a, "Part.1", 2000.0, 6);
    ok(&mut a, "mirror join about face near 95 20 9.5 at 0");
    is(&a, "Part.1", 4000.0, 6);
    ok(&mut a, "instance row Part.1");
    ok(&mut a, "place row Part.1.1 dx 300");
    ok(&mut a, "mirror join row Part.1.1 about face near 400 10 12");
    is(&a, "Part.1", 8000.0, 6);
}

#[test]
fn halves_that_do_not_touch_are_refused_and_nothing_is_changed() {
    let mut a = app("sketch xy; rect from 5 0 to 20 10; extrude height 10");
    let was = (a.project.recipe().len(), body(&a, "Part.1"), history(&a, "Part.1"));
    assert!(!a.run("mirror join about plane yz") && a.note.contains("do not touch") && a.note.contains("New part"), "{}", a.note);
    assert_eq!((a.project.recipe().len(), body(&a, "Part.1"), history(&a, "Part.1")), was);
    // along an edge only
    assert!(!a.run("mirror join about through 5 0 0 normal 1 1 0"), "{}", a.note);
    ok(&mut a, "mirror part about plane yz");
    is(&a, "Part.2", 1500.0, 6);
}

#[test]
fn replace_gives_two_holes_or_none_by_the_side_that_is_kept() {
    let make = "sketch xy; rect from -20 -10 to 20 10; extrude height 10; sketch add on 1 face top; circle at 12 0 radius 3; extrude cut through";
    let hole = std::f64::consts::PI * 9.0 * 10.0;
    let mut a = app(make);
    ok(&mut a, "mirror replace about plane yz keep 1 0 0");
    is(&a, "Part.1", 8000.0 - 2.0 * hole, 8);
    assert_eq!(history(&a, "Part.1").last().unwrap(), "mirror replace about plane yz at 0 keep 1 0 0");
    ok(&mut a, "undo");
    is(&a, "Part.1", 8000.0 - hole, 7);
    ok(&mut a, "mirror replace about plane yz keep -5 3 2");
    is(&a, "Part.1", 8000.0, 6);
    // through the hole, and a plane at an angle
    let mut a = app(make);
    ok(&mut a, "mirror replace about plane yz at 12 keep 0 0 0");
    is(&a, "Part.1", 64.0 * 20.0 * 10.0 - hole, 7);
    let mut a = app(make);
    ok(&mut a, "mirror replace about through 0 0 0 normal 1 1 0 keep -1 -1 0");
    assert!(body(&a, "Part.1").0 > 0.0);
    // nothing there to keep
    assert!(!a.run("mirror replace about plane yz at 100 keep 200 0 0") && a.note.contains("keep the other side"), "{}", a.note);
}

#[test]
fn the_image_follows_an_earlier_sketch_and_the_files_keep_the_step() {
    let mut a = app("sketch xy; rect from 0 0 to 20 10; extrude height 10; mirror join about plane yz; mirror replace about plane xz at 5 keep 0 0 0");
    is(&a, "Part.1", 4000.0, 6);
    let text = a.project.recipe().join("\n");
    let mut b = App::new(Settings::defaults());
    for l in text.lines() {
        ok(&mut b, l);
    }
    assert_eq!(body(&a, "Part.1"), body(&b, "Part.1"));
    // the file of the part alone
    let (lines, _) = a.project.part_text(a.project.part).unwrap();
    assert!(lines.contains("mirror join about plane yz at 0"), "{lines}");
    // another height reaches both halves
    ok(&mut a, "activate row Part.1");
    ok(&mut a, "edit sketch 1");
    ok(&mut a, "extrude height 30");
    is(&a, "Part.1", 12000.0, 6);
    assert!(!a.run("edit sketch 2") && a.note.contains("mirror join about YZ"), "{}", a.note);
}

#[test]
fn live_cuts_become_steps_first_and_the_line_says_so() {
    let mut a = app("sketch xy; rect from 0 0 to 20 10; extrude height 10; part name Pin; sketch xy; circle at 10 5 radius 2; extrude height 30; cut row Part.1 by Pin.1");
    let one = body(&a, "Part.1");
    ok(&mut a, "mirror join row Part.1 about plane yz");
    assert!(a.project.recipe().last().unwrap().ends_with(" apply_tools"), "{:?}", a.project.recipe().last());
    is(&a, "Part.1", 2.0 * one.0, 8);
    ok(&mut a, "undo");
    is(&a, "Part.1", one.0, one.1);
}

#[test]
fn a_part_that_is_an_image_itself_is_mirrored_again() {
    let mut a = app("sketch xy; poly points 0 0 20 0 20 10 0 4; extrude height 10; mirror plane yz row Part.1; mirror join about plane yz");
    is(&a, "Part.1", 2800.0, 7);
    // (the older words for the whole part still work on it)
    ok(&mut a, "mirror off row Part.1");
    is(&a, "Part.1", 2800.0, 7);
    ok(&mut a, "mirror part row Part.1 about through 0 0 0 normal 1 2 3");
    is(&a, "Part.2", 2800.0, 7);
}

#[test]
fn a_line_that_is_not_understood_says_what_it_should_be() {
    let mut a = app("sketch xy; rect from 0 0 to 20 10; extrude height 10");
    for (line, why) in [("mirror join", "the plane is missing"), ("mirror join about plane zz", "plane is xy, xz or yz"), ("mirror join about plane xy keep 1 2 3", "keep belongs to mirror replace"), ("mirror join about through 0 0 0 normal 0 0 0", "not 0 0 0"), ("mirror replace about plane xy keep 4 4 0", "lies on the plane")] {
        assert!(!a.run(line) && a.note.contains(why), "{line}: {}", a.note);
    }
}

/// the quarter of a tile for printing (7 pockets, 36 rounds of 0.2, chamfers): its three mirrors give what the whole tile has
#[test]
fn the_quarter_and_the_eighth_of_a_tile_give_the_whole_tile() {
    let mut a = app("");
    for l in include_str!("fixtures/tile-quarter.cdf").lines().filter(|l| !l.trim().is_empty()) {
        ok(&mut a, l);
    }
    let quarter = body(&a, "Part.1");
    assert!((quarter.0 - 2836.841).abs() < 0.001 && quarter.1 == 210, "{quarter:?}");
    let whole = |a: &mut App| {
        ok(a, "mirror join row Part.1 about plane xy");
        ok(a, "mirror join row Part.1 about plane yz");
        let b = body(a, "Part.1");
        assert!((b.0 - 11347.365).abs() < 0.002 && b.1 == 794, "{b:?}");
    };
    whole(&mut a);
    ok(&mut a, "undo");
    ok(&mut a, "undo");
    assert_eq!(body(&a, "Part.1"), quarter);
    // cut down to an eighth and mirrored back over the diagonal
    ok(&mut a, "mirror replace row Part.1 about through 0 0 0 normal 1 0 1");
    assert_eq!(body(&a, "Part.1").1, 210);
    whole(&mut a);
}
