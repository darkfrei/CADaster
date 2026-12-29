// arrays of rows (line, grid, around, helix, along an edge), and bodies that take material away: every member cuts,
// the volumes are those of the formulas; what is refused changes nothing; a project opens again as it was
use crate::app::App;
use crate::project::{apply, Kind};
use crate::settings::Settings;
use std::f64::consts::PI;

fn app(script: &str) -> App {
    let mut a = App::new(Settings::defaults());
    a.script(&format!("size 1000 700; {script}")).unwrap();
    assert!(!a.note.starts_with('!'), "{script}: {}", a.note);
    a
}

#[track_caller]
fn ok(a: &mut App, line: &str) -> String {
    assert!(a.run(line), "{line}: {}", a.note);
    assert!(!a.note.contains(" ! "), "{line}: {}", a.note);
    a.note.clone()
}

/// the line is refused with these words and changes nothing
#[track_caller]
fn refused(a: &mut App, line: &str, word: &str) {
    let before = (a.project_text(), a.project.inner(), bodies(a));
    assert!(!a.run(line), "{line} went through: {}", a.note);
    assert!(a.note.contains(word), "{line}: {}", a.note);
    assert_eq!((a.project_text(), a.project.inner(), bodies(a)), before, "{line}");
}

fn row(a: &App, name: &str) -> usize {
    a.project.at_label(name).unwrap_or_else(|| panic!("no row {name}:\n{}", a.project.list()))
}

fn volume(a: &App, name: &str) -> f64 {
    a.project.placed[row(a, name)].as_ref().unwrap_or_else(|| panic!("{name} has no body")).volume
}

#[track_caller]
fn near(x: f64, y: f64) {
    assert!((x - y).abs() < 1e-7 * (1.0 + y.abs()), "{x} is not {y}");
}

/// every row with its place in space and its volume
fn bodies(a: &App) -> Vec<String> {
    (0..a.project.nodes.len()).map(|i| {
        let (t, s) = a.project.pose_of(i);
        let v = a.project.placed[i].as_ref().map_or(0.0, |p| p.volume);
        format!("{} {t:.9?} {s:.9?} {v:.9}", a.project.nodes[i].name)
    }).collect()
}

/// the project written, and read into a new program: the same rows, places and bodies; one undo after another too
#[track_caller]
fn opens_again(a: &App) {
    let mut b = App::new(Settings::defaults());
    b.set.put_quiet("names.number", "on_clash");
    b.load(&a.project_text()).unwrap();
    assert_eq!((b.project.list(), bodies(&b)), (a.project.list(), bodies(a)), "{}", b.note);
    assert_eq!(b.project.inner(), a.project.inner());
}

fn members(a: &App, array: &str) -> Vec<String> {
    let i = row(a, array);
    let mut v: Vec<(usize, String)> = (0..a.project.nodes.len()).filter(|k| a.project.nodes[*k].parent == Some(i)).filter_map(|k| Some((a.project.member_of(k)?.1, a.project.nodes[k].name.clone()))).collect();
    v.sort();
    v.into_iter().map(|m| m.1).collect()
}

/// a round plate R 50, 10 thick, and a pin D8 through it at 35 from its middle
const DISC: &str = "part name Plate; circle at 0 0 radius 50; extrude height 10; sketch xy; circle at 35 0 radius 4; extrude height 14; place row Part.1 dz -2; rename row Part.1 to Pin";

fn holes(n: f64) -> f64 {
    PI * 2500.0 * 10.0 - n * PI * 16.0 * 10.0
}

#[test]
fn a_hole_around_an_axis_is_changed_by_one_number() {
    let mut a = app(&format!("{DISC}; cut row Plate by Pin"));
    near(volume(&a, "Plate.1"), holes(1.0));
    let said = ok(&mut a, "array row Pin around count 6");
    assert!(said.contains("60 deg apart") && said.contains("Plate.1, which it cuts") && said.contains("by default"), "{said}");
    near(volume(&a, "Plate.1"), holes(6.0));
    assert_eq!(members(&a, "Array.1"), ["Pin.1.1", "Pin.1.2", "Pin.1.3", "Pin.1.4", "Pin.1.5"]);
    assert!(a.project.recipe().last().unwrap().starts_with("array row \"Pin\" around count 6 axis z at 0 0 0 angle 360"), "{:?}", a.project.recipe());
    // the same names for those that stay
    ok(&mut a, "array row Array.1 count 8");
    near(volume(&a, "Plate.1"), holes(8.0));
    assert_eq!(members(&a, "Array.1")[..5], ["Pin.1.1", "Pin.1.2", "Pin.1.3", "Pin.1.4", "Pin.1.5"]);
    ok(&mut a, "array row Array.1 skip 3");
    near(volume(&a, "Plate.1"), holes(7.0));
    assert_eq!(members(&a, "Array.1"), ["Pin.1.1", "Pin.1.3", "Pin.1.4", "Pin.1.5", "Pin.1.6", "Pin.1.7"]);
    opens_again(&a);
    ok(&mut a, "array row Array.1 skip off");
    assert_eq!(members(&a, "Array.1")[1], "Pin.1.2");
    // a part of the circle: the last one stands at the angle; a step goes from one to the next
    ok(&mut a, "array row Array.1 count 4 angle 90");
    let at = a.project.pose_of(row(&a, "Pin.1.3"));
    let p = apply(&at.0, [35.0, 0.0, 0.0]);
    assert!((p[0]).abs() < 1e-9 && (p[1] - 35.0).abs() < 1e-9, "{p:?}");
    ok(&mut a, "array row Array.1 step 45");
    near(volume(&a, "Plate.1"), holes(4.0));
    // every step taken back
    for n in [4.0, 8.0, 7.0, 8.0, 6.0, 1.0] {
        ok(&mut a, "undo");
        near(volume(&a, "Plate.1"), holes(n));
        opens_again(&a);
    }
}

#[test]
fn the_source_and_the_row_of_the_array_change_all_cuts() {
    let mut a = app(&format!("{DISC}; negative row Pin of Plate; array row Pin around count 6"));
    // the source is moved: all follow
    ok(&mut a, "place row Pin.1 dx -10");
    near(volume(&a, "Plate.1"), holes(6.0));
    let p = a.project.placed[row(&a, "Pin.1.3")].as_ref().unwrap().middle;
    assert!((p[0] + 25.0).abs() < 1e-6 && p[1].abs() < 1e-6, "{p:?}");
    // the source is changed: a boss on its lower face makes it no wider in the plate; the pin itself gets a hole
    ok(&mut a, "activate row Pin.1");
    ok(&mut a, "sketch cut on 1 face top");
    ok(&mut a, "circle at 35 0 radius 2");
    assert!(a.run("extrude height 10 cut"), "{}", a.note);
    near(volume(&a, "Pin.1.4"), PI * (16.0 * 14.0 - 40.0));
    assert!(a.project.trouble().iter().any(|t| t.contains("Plate.1")), "a piece falls out of the plate: {:?}", a.project.trouble());
    a.run("undo");
    near(volume(&a, "Plate.1"), holes(6.0));
    for _ in 0..2 {
        a.run("undo");
    }
    // the row itself is moved
    ok(&mut a, "place row Array.1 dy 5");
    near(volume(&a, "Plate.1"), holes(6.0));
    assert!(a.run("place row Array.1 dy 200") && a.note.contains("! Plate.1: Pin.1 cuts nothing out of it"), "{}", a.note);
    near(volume(&a, "Plate.1"), holes(0.0));
    ok(&mut a, "undo");
    // hidden things still cut (that is how the cut is seen)
    ok(&mut a, "hide row Pin.1.2");
    ok(&mut a, "hide row Array.1");
    assert!(!a.project.visible(row(&a, "Pin.1.4")));
    near(volume(&a, "Plate.1"), holes(6.0));
    opens_again(&a);
    // the array goes, its first one stays with its cut
    ok(&mut a, "delete row Array.1");
    near(volume(&a, "Plate.1"), holes(1.0));
    assert_eq!(a.project.nodes[row(&a, "Pin.1")].parent, None);
    assert!(a.project.at_label("Pin.1.1").is_none());
    opens_again(&a);
    ok(&mut a, "undo");
    near(volume(&a, "Plate.1"), holes(6.0));
}

#[test]
fn what_an_array_repeats_is_not_deleted_or_the_array_comes_apart() {
    let mut a = app(&format!("{DISC}; negative row Pin of Plate; array row Pin around count 6"));
    refused(&mut a, "delete row Pin.1", "is what Array.1 repeats");
    // (a negative body goes with its hole; the tool of a cut row .. by is refused: part_file_tests.rs)
    assert!(a.run("delete row Pin.1 apart"), "{}", a.note);
    near(volume(&a, "Plate.1"), holes(5.0));
    assert!(a.project.at_label("Array.1").is_none() && a.project.at_label("Pin.6").is_some());
    opens_again(&a);
    ok(&mut a, "undo");
    // the setting; the line says it, so the file does not depend on it
    ok(&mut a, "set model.delete_repeated apart");
    assert!(a.run("delete row Pin.1"), "{}", a.note);
    assert!(a.project.recipe().last().unwrap().ends_with(" apart"));
    near(volume(&a, "Plate.1"), holes(5.0));
    opens_again(&a);
    ok(&mut a, "undo");
    // taken apart by itself: ordinary parts that cut what they cut
    ok(&mut a, "array row Array.1 apart");
    near(volume(&a, "Plate.1"), holes(6.0));
    assert!((1..=6).all(|n| matches!(a.project.nodes[row(&a, &format!("Pin.{n}"))].kind, Kind::Part(_))));
    assert!(a.run("delete row Pin.4"), "{}", a.note);
    near(volume(&a, "Plate.1"), holes(5.0));
}

#[test]
fn a_grid_of_pockets_and_an_array_of_an_array() {
    // a plate 100 x 80 x 10; a block 10 x 6 that reaches 3 mm into it
    let plate = "part name Plate; rect from 0 0 to 100 80; extrude height 10; sketch xy; rect from 5 5 to 15 11; extrude height 8; place row Part.1 dz 7; rename row Part.1 to Tool";
    let left = |n: f64| 100.0 * 80.0 * 10.0 - n * 10.0 * 6.0 * 3.0;
    let mut a = app(&format!("{plate}; negative row Tool of Plate"));
    near(volume(&a, "Plate.1"), left(1.0));
    ok(&mut a, "array row Tool line dx 20 count 4 line2 dy 20 count2 3");
    near(volume(&a, "Plate.1"), left(12.0));
    assert!(a.project.list().contains("4 x 3, in a line, step 20 0 0 and step 0 20 0"), "{}", a.project.list());
    // the numbers of members run along the first way
    ok(&mut a, "array row Array.1 skip 6 12");
    near(volume(&a, "Plate.1"), left(10.0));
    ok(&mut a, "array row Array.1 count 3");
    // (6 was the second of the second row and still is off; 12 was the fourth of the third: gone)
    near(volume(&a, "Plate.1"), left(8.0));
    ok(&mut a, "array row Array.1 count2 2 dx 22");
    near(volume(&a, "Plate.1"), left(5.0));
    opens_again(&a);
    // a row of a row; the inner count changes all
    let mut a = app(&format!("{plate}; negative row Tool of Plate; array row Tool line to 60 0 0 count 4; array row Array.1 line dy 20 count 3"));
    near(volume(&a, "Plate.1"), left(12.0));
    ok(&mut a, "array row Array.1 count 3");
    near(volume(&a, "Plate.1"), left(9.0));
    ok(&mut a, "array row Array.1 skip 2");
    near(volume(&a, "Plate.1"), left(6.0));
    ok(&mut a, "place row Tool dx 1 dy 2");
    near(volume(&a, "Plate.1"), left(6.0));
    opens_again(&a);
    ok(&mut a, "array row Array.2 apart");
    near(volume(&a, "Plate.1"), left(6.0));
    opens_again(&a);
}

#[test]
fn negative_is_a_cut_that_is_said_from_the_side_of_the_tool() {
    let mut a = app(DISC);
    ok(&mut a, "array row Pin around count 6");
    near(volume(&a, "Plate.1"), holes(0.0));
    ok(&mut a, "negative row Array.1 of Plate");
    near(volume(&a, "Plate.1"), holes(6.0));
    assert!(a.project.list().contains("less the negative body \"Pin.1\""), "{}", a.project.list());
    // a bolt that stands in the pin does not drill it (it is no material), but the plate
    ok(&mut a, "fasteners.bolt size M5 length 20");
    ok(&mut a, "place row \"Bolt M5x20.1\" dx 35 dz -5");
    near(volume(&a, "Pin.1"), PI * 16.0 * 14.0);
    near(volume(&a, "Plate.1"), holes(6.0));
    a.run("undo");
    a.run("undo");
    refused(&mut a, "negative row Array.1 of Plate", "cuts Plate.1 already");
    refused(&mut a, "negative row Pin.1.2 of Plate", "is member 3 of Array.1");
    refused(&mut a, "negative row Plate of Plate", "from itself");
    ok(&mut a, "negative row Array.1 off");
    near(volume(&a, "Plate.1"), holes(0.0));
    refused(&mut a, "negative row Array.1 off", "cuts no part");
    // the same bodies as with the word cut
    ok(&mut a, "cut row Plate by Pin.1");
    near(volume(&a, "Plate.1"), holes(6.0));
    opens_again(&a);
    // only a part of the cuts is taken back, unlike combine
    ok(&mut a, "sketch xy");
    ok(&mut a, "circle at 0 0 radius 5");
    ok(&mut a, "extrude height 20");
    ok(&mut a, "place row Part.2 dz -5");
    ok(&mut a, "negative row Part.2 of Plate");
    near(volume(&a, "Plate.1"), holes(6.0) - PI * 250.0);
    ok(&mut a, "negative row Array.1 off");
    near(volume(&a, "Plate.1"), holes(0.0) - PI * 250.0);
}

#[test]
fn bolts_in_a_circle_take_their_holes_along() {
    let mut a = app("part name Plate; circle at 0 0 radius 50; extrude height 10; fasteners.bolt size M8 length 30; place row \"Bolt M8x30.1\" dx 35");
    let one = volume(&a, "Plate.1");
    let hole = PI * 2500.0 * 10.0 - one;
    assert!(hole > PI * 160.0, "{hole}");
    ok(&mut a, "array row \"Bolt M8x30.1\" around count 6");
    near(volume(&a, "Plate.1"), PI * 25000.0 - 6.0 * hole);
    // the table of sizes counts six bolts
    let (t, _) = crate::tables::all().into_iter().find(|t| crate::tables::used(&a, t.0).iter().any(|u| u.1 == 6)).expect("no table counts them");
    assert!(crate::tables::used(&a, t).iter().any(|u| u.2.contains(&String::from("Bolt M8x30.1.5"))));
    ok(&mut a, "array row Array.1 count 5");
    near(volume(&a, "Plate.1"), PI * 25000.0 - 5.0 * hole);
    // the copy repeats the same bolt: another five holes when it is turned
    ok(&mut a, "copy row Array.1");
    ok(&mut a, "turn row Array.2 axis z angle 20");
    near(volume(&a, "Plate.1"), PI * 25000.0 - 10.0 * hole);
    opens_again(&a);
    // apart: bolts stay bolts
    ok(&mut a, "array row Array.1 apart");
    near(volume(&a, "Plate.1"), PI * 25000.0 - 10.0 * hole);
    // the word hole: a part with a negative body of its own
    let mut a = app("part name Plate; circle at 0 0 radius 50; extrude height 10; sketch xy; circle at 0 0 radius 4; extrude height 3; hole diameter 6 from -12 to 1; place row Part.1 dx 35 dz 10");
    let one = PI * 25000.0 - volume(&a, "Plate.1");
    near(one, PI * 90.0);
    ok(&mut a, "array row Part.1 around count 6");
    near(volume(&a, "Plate.1"), PI * 25000.0 - 6.0 * one);
}

#[test]
fn pins_on_a_helix_and_dimples_in_a_boss() {
    // pins that stand out of a cylinder R 20: bodies, and the way of the helix
    let mut a = app("part name Boss; circle at 0 0 radius 20; extrude height 60; sketch xy; circle at 0 0 radius 2; extrude height 6; turn row Part.1 axis y angle 90 center 0 0 0; place row Part.1 dx 18 dz 5; rename row Part.1 to Pin");
    ok(&mut a, "array row Pin helix axis z count 24 step 20 rise 2");
    for (k, name) in std::iter::once(String::from("Pin.1")).chain(members(&a, "Array.1")).enumerate() {
        let p = a.project.placed[row(&a, &name)].as_ref().unwrap().middle;
        let t = (20.0 * k as f64).to_radians();
        let q = [21.0 * t.cos(), 21.0 * t.sin(), 5.0 + 2.0 * k as f64];
        assert!((0..3).all(|i| (p[i] - q[i]).abs() < 1e-6), "{name}: {p:?} {q:?}");
        near(volume(&a, &name), PI * 24.0);
    }
    // and as dimples: n times what one takes
    ok(&mut a, "array row Array.1 count 6 step 60");
    let whole = volume(&a, "Boss.1");
    ok(&mut a, "negative row Array.1 of Boss");
    // the pin goes from x = 18 to the round wall: over its circle the height sqrt(400 - y y) - 18
    let n = 20000;
    let one: f64 = (0..n).map(|i| {
        let y = -2.0 + 4.0 * (i as f64 + 0.5) / n as f64;
        2.0 * (4.0 - y * y).sqrt() * ((400.0 - y * y).sqrt() - 18.0) * 4.0 / n as f64
    }).sum();
    assert!((whole - volume(&a, "Boss.1") - 6.0 * one).abs() < 1e-3, "{} {}", whole - volume(&a, "Boss.1"), 6.0 * one);
    opens_again(&a);
    // fused on instead
    ok(&mut a, "negative row Array.1 off");
    ok(&mut a, "fuse row Boss with Pin.1");
    assert!((volume(&a, "Boss.1") - whole - 6.0 * (PI * 24.0 - one)).abs() < 1e-3);
}

#[test]
fn an_assembly_and_what_changes_in_it() {
    let mut a = app("part name Plate; rect from 0 0 to 200 40; extrude height 5; assembly name Stand; part name Foot; rect from 5 5 to 15 15; extrude height 20; part name Post; circle at 10 10 radius 3; extrude height 50; activate root; array row Stand line dx 30 count 5");
    assert_eq!(members(&a, "Array.1"), ["Stand.1.1", "Stand.1.2", "Stand.1.3", "Stand.1.4"]);
    let count = |a: &App| a.project.nodes.iter().filter(|n| matches!(n.kind, Kind::Instance(_))).count();
    assert_eq!(count(&a), 8);
    // a part more in it: every member has it; a part less too
    ok(&mut a, "instance row Post.1");
    ok(&mut a, "place row Post.1.5 dz 50");
    assert_eq!(count(&a), 13);
    let i = row(&a, "Stand.1.4");
    assert_eq!(a.project.pose_of(i).1, [120.0, 0.0, 0.0]);
    ok(&mut a, "delete row Post.1.5");
    assert_eq!(count(&a), 8);
    opens_again(&a);
    // every part in it cuts the plate when it is said
    let whole = volume(&a, "Plate.1");
    ok(&mut a, "negative row Array.1 of Plate");
    near(volume(&a, "Plate.1"), whole - 5.0 * 500.0);
    opens_again(&a);
    // an array in an assembly, turned, copied with it
    let mut a = app(&format!("assembly name Frame; {DISC}; cut row Plate by Pin; activate root"));
    a.script("move row Pin to Frame; move row Plate to Frame").unwrap();
    ok(&mut a, "place row Frame dx 100");
    ok(&mut a, "turn row Frame axis x angle 90 center 0 0 0");
    ok(&mut a, "array row Pin around axis y at 100 0 0 count 6");
    near(volume(&a, "Plate.1"), holes(6.0));
    assert!(a.project.nodes[row(&a, "Array.1")].parent == Some(row(&a, "Frame.1")));
    ok(&mut a, "copy row Frame parts copies");
    near(volume(&a, "Plate.2"), holes(6.0));
    ok(&mut a, "array row Array.2 count 3");
    near(volume(&a, "Plate.2"), holes(3.0));
    near(volume(&a, "Plate.1"), holes(6.0));
    ok(&mut a, "copy row Frame.1");
    near(volume(&a, "Plate.1.1"), holes(6.0));
    opens_again(&a);
}

#[test]
fn a_plate_with_its_own_tool_is_repeated_whole() {
    // the plate and its pin are both repeated: each plate has its own hole and no other
    let mut a = app(&format!("assembly name Set; {DISC}; cut row Plate by Pin; activate root"));
    a.script("move row Pin to Set; move row Plate to Set").unwrap();
    ok(&mut a, "array row Set line dx 10 count 3");
    near(volume(&a, "Plate.1"), holes(1.0));
    opens_again(&a);
}

#[test]
fn a_copy_of_an_array_has_a_first_one_of_its_own() {
    let mut a = app(&format!("{DISC}; cut row Plate by Pin; array row Pin around count 6; array row Array.1 skip 2"));
    let said = ok(&mut a, "copy row Array.1");
    assert!(said.contains("copy of the array Array.1") && said.contains("Pin.2"), "{said}");
    assert_eq!((members(&a, "Array.2").len(), members(&a, "Array.1").len()), (4, 4));
    // a copy of a tool cuts nothing until it is said
    ok(&mut a, "turn row Array.2 axis z angle 30");
    near(volume(&a, "Plate.1"), holes(5.0));
    ok(&mut a, "negative row Array.2 of Plate");
    near(volume(&a, "Plate.1"), holes(10.0));
    ok(&mut a, "array row Array.2 count 1");
    near(volume(&a, "Plate.1"), holes(6.0));
    // a copy or an instance of the first one stands beside the array
    ok(&mut a, "instance row Pin.1");
    ok(&mut a, "copy row Pin.1");
    assert!(["Pin.1.6", "Pin.3"].iter().all(|n| a.project.nodes[row(&a, n)].parent.is_none()));
    opens_again(&a);
    ok(&mut a, "rename row Pin.1 to Bore");
    ok(&mut a, "rename row Pin.1.2 to Special");
    ok(&mut a, "array row Array.1 count 7");
    near(volume(&a, "Plate.1"), holes(7.0));
    assert!(a.project.at_label("Special.1").is_some());
    opens_again(&a);
}

#[test]
fn what_is_refused_changes_nothing() {
    let mut a = app(&format!("{DISC}; cut row Plate by Pin; array row Pin around count 6"));
    for (line, word) in [
        ("array row Array.1 count 0", "whole number from 1"),
        ("array row Array.1 count 2.5", "whole number from 1"),
        ("array row Array.1 rise 5", "does not go with an array of the kind around"),
        ("array row Array.1 skip 9", "1 to 6"),
        ("array row Array.1 skip 1", "member 1 is"),
        ("array row Array.1 step 360", "not 0 or a full turn"),
        ("array row Array.1 at 60 0 0", "would cut nothing"),
        ("array row Array.1 at 40 0 0", "is refused"),
        ("array row Pin.1 around count 3", "repeated by Array.1 already"),
        ("array row Pin.1.2 around count 3", "is member 3 of Array.1"),
        ("array row Plate line count 3", "stand in one place"),
        ("array row Plate count 3", "is no array yet"),
        ("array row Plate line around count 3", "one of them"),
        ("array row Plate helix count 3 step 5", "rise is missing"),
        ("array row Plate line dx 200", "count is missing"),
        ("array row Sketch.1 line dx 5 count 3", "is a sketch"),
        ("array Array.1 count 3", "It is: array row Array.1 count 3"),
        ("place row Pin.1.2 dx 5", "is member 3 of Array.1"),
        ("turn row Pin.1.2 axis z angle 5", "is member 3 of Array.1"),
        ("delete row Pin.1.2", "skip 3"),
        ("move row Pin.1 to root", "stays in it"),
        ("instance row Array.1", "has no instances"),
        ("negative row Sketch.1 of Plate", "is a sketch"),
        ("negative hole diameter 5 depth 4 of Plate", "where?"),
    ] {
        // (a sketch is open after the script: closed for the last one)
        a.run("activate row Plate");
        refused(&mut a, line, word);
    }
    // the first member that does not reach the part is named
    assert!(!a.run("array row Array.1 at 60 0 0") && a.note.contains("Pin.1."), "{}", a.note);
}

#[test]
fn an_array_cuts_a_twisted_wall() {
    let mut a = app("part name Vase; ngon at 0 0 sides 6 across 60; extrude height 60 twist 60; sketch xy; rect from -2 -2 to 2 2; extrude height 8; place row Part.1 dx 29 dz 20; rename row Part.1 to Tool");
    ok(&mut a, "array row Tool helix count 5 step 72 rise 4");
    assert_eq!(members(&a, "Array.1").len(), 4);
    ok(&mut a, "negative row Array.1 of Vase");
    // what the boxes (x 27 to 31, y -2 to 2, 8 high) hold of the hexagon, which turns 1 degree for every mm: counted on a grid
    let (n, mut held) = (120, 0);
    for k in 0..5 {
        for (i, j, l) in (0..n * n * n).map(|c| (c % n, c / n % n, c / n / n)) {
            let at = |c: i32| (f64::from(c) + 0.5) / f64::from(n);
            let (x, y, z) = (27.0 + 4.0 * at(i), -2.0 + 4.0 * at(j), 20.0 + 4.0 * f64::from(k) + 8.0 * at(l));
            let turn = (72.0 * f64::from(k) - z).to_radians() + y.atan2(x);
            // the corners lie at 0, 60 ... degrees, the sides 30 mm from the axis
            held += i32::from((0..6).all(|s| x.hypot(y) * (turn - (30.0 + 60.0 * f64::from(s)).to_radians()).cos() < 30.0));
        }
    }
    let gone = f64::from(held) * 4.0 * 4.0 * 8.0 / f64::from(n * n * n);
    let whole = 60.0 * 60.0 * 3f64.sqrt() / 2.0 * 60.0;
    let v = volume(&a, "Vase.1");
    assert!((whole - v - gone).abs() < 1.0 && gone > 300.0, "{whole} - {v} is not {gone}");
}

// ---------------------------------------------------------------- holes made of numbers

/// the ring a rounded mouth takes away beside the hole: the corner square less the quarter circle, turned (Pappus)
fn collar(r: f64, f: f64) -> f64 {
    let square = f * f * (r + f / 2.0);
    let quarter = PI * f * f / 4.0 * (r + f - 4.0 * f / (3.0 * PI));
    2.0 * PI * (square - quarter)
}

/// one rounded hole through a tilted block, made face by face and by the fillet of the kernel: the same body
fn tool_and_plate() -> (bool, f64) {
    use cadaster_kernel as kernel;
    let block = kernel::prism(&kernel::Outline::Path(vec![[0.0, 0.0], [30.0, 0.0], [30.0, 20.0], [0.0, 20.0]]), &[], 10.0).unwrap();
    let start = [0.0, -11.0];
    let sides = vec![[3.0, -11.0], [3.0, -2.0]].into_iter().map(kernel::Side::Line).chain([kernel::Side::Arc { to: [5.0, 0.0], center: [5.0, -2.0], ccw: false }]).chain([[5.0, 1.0], [0.0, 1.0], start].map(kernel::Side::Line)).collect();
    let tool = kernel::revolve_outline(&kernel::Outline::Bent { start, sides }).unwrap();
    let put = |b: &kernel::Body, o: [f64; 3]| b.placed(o, [0.6, 0.0, 0.8], [0.0, 1.0, 0.0], [-0.8, 0.0, 0.6]).unwrap();
    // (the middle of the mouth in the block: 12 9 10)
    let at = [12.0 * 0.6 - 10.0 * 0.8, 9.0, 12.0 * 0.8 + 10.0 * 0.6];
    let (block, tool) = (put(&block, [0.0; 3]), put(&tool, at));
    let made = crate::project::cut_rounded(&block, &tool, kernel::GENERAL_TOLERANCE).unwrap().unwrap();
    let hole = kernel::revolve(&[[0.0, -11.0], [3.0, -11.0], [3.0, 1.0], [0.0, 1.0]]).unwrap();
    let cut = kernel::combine(&block, &put(&hole, at), kernel::Combine::Cut).unwrap();
    let e = cut.edges.iter().position(|e| matches!(e, kernel::Edge::Circle { center, .. } if (0..3).all(|k| (center[k] - at[k]).abs() < 1e-9))).unwrap();
    let other = kernel::fillet_edges(&cut, &[kernel::EdgeId(e as u32)], 2.0).unwrap().body;
    let same = (made.volume() - other.volume()).abs() < 1e-9 && (made.area() - other.area()).abs() < 1e-9 && made.faces.len() == other.faces.len();
    // its triangles close, as those of the other one
    let mesh = |b: &kernel::Body| b.mesh_checked(0.02).unwrap().triangles.len();
    (same && mesh(&made) > 0 && mesh(&other) > 0, made.volume())
}

#[test]
fn a_hole_with_a_rounded_mouth_is_one_tool() {
    let disc = "part name Plate; circle at 0 0 radius 50; extrude height 10";
    let mut a = app(disc);
    let said = ok(&mut a, "negative hole diameter 6 depth 12 mouth fillet 2 at 35 0 10");
    assert!(said.contains("Hole D6.1") && said.contains("normal 0 0 1"), "{said}");
    let one = PI * 90.0 + collar(3.0, 2.0);
    near(volume(&a, "Plate.1"), PI * 25000.0 - one);
    // the part is still the active one; the tool is an ordinary part
    assert_eq!(a.project.part, row(&a, "Plate.1"));
    ok(&mut a, "array row \"Hole D6.1\" around count 8");
    near(volume(&a, "Plate.1"), PI * 25000.0 - 8.0 * one);
    // the mouths made face by face are those the fillet of the kernel makes
    let (now, _) = tool_and_plate();
    assert!(now);
    let round = a.project.placed[row(&a, "Plate.1")].as_ref().unwrap().solid.faces.iter().filter(|f| matches!(f.surface, cadaster_kernel::Surface::Torus { .. })).count();
    assert_eq!(round, 8);
    opens_again(&a);
    // mouths that run into each other (their walls are tangent to each other where the rims cross; the holes stay apart), 0.0.98: the plate
    // less 30 holes and 30 mouths, and once more what two neighbours share, integrated over the height
    let mut b = app(disc);
    ok(&mut b, "negative hole diameter 6 depth 12 mouth fillet 2 at 35 0 10");
    ok(&mut b, "array row \"Hole D6.1\" around count 30");
    assert!((volume(&b, "Plate.1") - 69539.0746).abs() < 1e-2, "{}", volume(&b, "Plate.1"));
    refused(&mut a, "place row Array.1 dz 500 dz 1", "given twice");
    // blind, chamfered, with the tip of a drill; the mouth in a mark of the open sketch
    let mut a = app(&format!("{disc}; sketch origin 0 0 10 normal 0 0 1; mark name A at 10 5"));
    ok(&mut a, "negative hole diameter 6 depth 5 mouth chamfer 1 bottom cone 90");
    let one = PI * 9.0 * 4.0 + PI / 3.0 * (9.0 + 12.0 + 16.0) + PI * 9.0 * 3.0 / 3.0;
    near(volume(&a, "Plate.1"), PI * 25000.0 - one);
    assert!(a.project.recipe().last().unwrap().contains("at 10 5 10 normal 0 0 1"), "{:?}", a.project.recipe());
    ok(&mut a, "negative hole diameter 4 depth 3 at -10 0 0 normal 0 0 -1 mouth fillet 1 bottom cone 118");
    near(volume(&a, "Plate.1"), PI * 25000.0 - one - PI * 12.0 - collar(2.0, 1.0) - PI * 4.0 * 2.0 / 59f64.to_radians().tan() / 3.0);
    opens_again(&a);
}

// ---------------------------------------------------------------- along an edge

/// the number of the edge that goes through (or right beside) this point
fn edge_at(a: &App, p: [f64; 3]) -> u32 {
    let rows = a.project.part_doc().edge_rows(None).unwrap();
    rows.iter().min_by(|x, y| x.away(p).total_cmp(&y.away(p))).unwrap().id
}

fn axes(a: &App, name: &str) -> [[f64; 3]; 4] {
    let (t, s) = a.project.pose_of(row(a, name));
    [[t[0][0], t[1][0], t[2][0]], [t[0][1], t[1][1], t[2][1]], [t[0][2], t[1][2], t[2][2]], s]
}

#[track_caller]
fn same(p: [f64; 3], q: [f64; 3], tol: f64) {
    assert!((0..3).all(|i| (p[i] - q[i]).abs() < tol), "{p:?} is not {q:?}");
}

const PEG: &str = "sketch xy; circle at 0 0 radius 1; extrude height 3; rename row Part.1 to Peg";

#[test]
fn along_a_straight_edge_an_arc_and_a_rim() {
    let mut a = app(&format!("part name Block; rect from 0 0 to 60 40; extrude height 10; {PEG}; activate row Block"));
    let e = edge_at(&a, [30.0, 0.0, 10.0]);
    let said = ok(&mut a, &format!("array row Peg along edge {e} of Block count 5 face 1 top"));
    assert!(said.contains("along edge"), "{said}");
    let names = [vec![String::from("Peg.1")], members(&a, "Array.1")].concat();
    let xs: Vec<f64> = names.iter().map(|n| axes(&a, n)[3][0]).collect();
    for (k, n) in names.iter().enumerate() {
        let [x, _, z, p] = axes(&a, n);
        same([p[1], p[2], 0.0], [0.0, 10.0, 0.0], 1e-9);
        assert!((xs[k] - xs[0]).abs() - 15.0 * k as f64 <= 1e-9);
        same(z, [0.0, 0.0, 1.0], 1e-9);
        assert!((x[0].abs() - 1.0).abs() < 1e-9);
    }
    // a part of the edge; turned as it is; the other face
    ok(&mut a, "array row Array.1 from 0.25 to 0.75 count 3 face 1 side 0");
    let [_, _, z, p] = axes(&a, "Peg.1.1");
    same(z, [0.0, -1.0, 0.0], 1e-9);
    same(p, [30.0, 0.0, 10.0], 1e-9);
    // all move with the first one: 1 mm along its own way out
    ok(&mut a, "place row Peg dy -1");
    same(axes(&a, "Peg.1.2")[3], [axes(&a, "Peg.1.2")[3][0], -1.0, 10.0], 1e-9);
    // the part is moved and changed: they follow
    ok(&mut a, "place row Block dz 5");
    same(axes(&a, "Peg.1.1")[3], [30.0, -1.0, 15.0], 1e-9);
    refused(&mut a, "place row Array.1 dz 5", "hangs on an edge");
    refused(&mut a, "delete row Block", "stands on");
    opens_again(&a);
    ok(&mut a, "array row Array.1 orient keep");
    same(axes(&a, "Peg.1.1")[2], [0.0, 0.0, 1.0], 1e-9);

    // a rectangle with round corners: its rim is one closed curve, equal steps of its length
    let rim = "poly points 8 0 72 0 arc 80 8 around 72 8 left points 80 42 arc 72 50 around 72 42 left points 8 50 arc 0 42 around 8 42 left points 0 8 arc 8 0 around 8 8 left";
    let mut a = app(&format!("part name Tray; {rim}; extrude height 10; {PEG}; activate row Tray"));
    let e = edge_at(&a, [40.0, 0.0, 10.0]);
    ok(&mut a, &format!("array row Peg along edge {e} count 40 face 1 top"));
    let long = 2.0 * (64.0 + 34.0) + 2.0 * PI * 8.0;
    let names = [vec![String::from("Peg.1")], members(&a, "Array.1")].concat();
    let ps: Vec<[f64; 3]> = names.iter().map(|n| axes(&a, n)[3]).collect();
    // where a point lies along the rim, from the corner (8, 0), counter-clockwise
    let along = |p: [f64; 3]| {
        let corner = |c: [f64; 2], from: f64, before: f64| {
            let (x, y) = (p[0] - c[0], p[1] - c[1]);
            assert!((x.hypot(y) - 8.0).abs() < 1e-9, "{p:?}");
            before + 8.0 * (y.atan2(x) - from).rem_euclid(2.0 * PI)
        };
        let q = PI * 4.0;
        match (p[0] < 8.0 - 1e-9, p[0] > 72.0 + 1e-9, p[1] < 8.0 - 1e-9, p[1] > 42.0 + 1e-9) {
            (_, true, true, _) => corner([72.0, 8.0], -PI / 2.0, 64.0),
            (_, true, _, true) => corner([72.0, 42.0], 0.0, 64.0 + q + 34.0),
            (true, _, _, true) => corner([8.0, 42.0], PI / 2.0, 128.0 + 2.0 * q + 34.0),
            (true, _, true, _) => corner([8.0, 8.0], PI, 128.0 + 3.0 * q + 68.0),
            (_, true, _, _) => 64.0 + q + p[1] - 8.0,
            (true, _, _, _) => 128.0 + 3.0 * q + 34.0 + 42.0 - p[1],
            (_, _, true, _) => p[0] - 8.0,
            _ => 64.0 + 2.0 * q + 34.0 + 72.0 - p[0],
        }
    };
    let steps: Vec<f64> = (0..40).map(|k| (along(ps[(k + 1) % 40]) - along(ps[k])).rem_euclid(long)).collect();
    let one = long / 40.0;
    assert!(steps.iter().all(|s| (s - one).abs() < 1e-9) || steps.iter().all(|s| (s - (long - one)).abs() < 1e-9), "{steps:?}");
    assert!(ps.iter().all(|p| (p[2] - 10.0).abs() < 1e-9));
    // the walls beside the rim: the way out turns round the corners
    let wall = ok(&mut a, "array row Array.1 face 1 side 0");
    assert!(wall.contains("Array.1"));
    for n in members(&a, "Array.1") {
        let [x, y, z, p] = axes(&a, &n);
        let c = [p[0].clamp(8.0, 72.0), p[1].clamp(8.0, 42.0)];
        let d = [p[0] - c[0], p[1] - c[1]];
        let l = d[0].hypot(d[1]);
        same(z, [d[0] / l, d[1] / l, 0.0], 1e-9);
        // a right-handed place, its X along the rim
        assert!(x[2].abs() < 1e-9 && (y[2].abs() - 1.0).abs() < 1e-9);
    }
    // cuts into walls the kernel can cut: pegs of 3 mm from 1 mm inside the flat top
    ok(&mut a, "array row Array.1 face 1 top count 10 from 0.02");
    ok(&mut a, "place row Peg dz -1");
    opens_again(&a);

    // a round wall: 6 holes square to it, along its rim
    let mut a = app("part name Boss; circle at 0 0 radius 20; extrude height 40; sketch xy; circle at 0 0 radius 2; extrude height 6; rename row Part.1 to Peg; activate row Boss");
    let e = edge_at(&a, [20.0, 0.0, 40.0]);
    ok(&mut a, &format!("array row Peg along edge {e} count 6 face 1 circle 0"));
    // moved along the first one's own ways: 10 down from the rim, 2 into the wall
    let [_, _, z, p] = axes(&a, "Peg.1");
    ok(&mut a, &format!("place row Peg dx {} dy {} dz -10", -2.0 * z[0], -2.0 * z[1]));
    assert!((p[0].hypot(p[1]) - 20.0).abs() < 1e-9);
    let whole = volume(&a, "Boss.1");
    ok(&mut a, "negative row Array.1 of Boss");
    let n = 20000;
    let one: f64 = (0..n).map(|i| {
        let y = -2.0 + 4.0 * (i as f64 + 0.5) / n as f64;
        2.0 * (4.0 - y * y).sqrt() * ((400.0 - y * y).sqrt() - 18.0) * 4.0 / n as f64
    }).sum();
    assert!((whole - volume(&a, "Boss.1") - 6.0 * one).abs() < 1e-3);
    opens_again(&a);
}

#[test]
fn along_the_ridge_of_a_twisted_prism() {
    let (h, deg) = (120.0, 90.0f64);
    let mut a = app(&format!("part name Vase; ngon at 0 0 sides 6 across 60; extrude height {h} twist {deg}; {PEG}; activate row Vase"));
    let r = 30.0 / (PI / 6.0).cos();
    // the ridge that begins in the corner (r, 0)
    let e = a.project.part_doc().edge_rows(None).unwrap().iter().find(|e| e.kind == "curve" && e.ends[0][2] == 0.0 && (e.ends[0][0] - r).abs() < 1e-9).unwrap().id;
    ok(&mut a, &format!("array row Peg along edge {e} of Vase count 25"));
    let names = [vec![String::from("Peg.1")], members(&a, "Array.1")].concat();
    assert_eq!(names.len(), 25);
    for (k, n) in names.iter().enumerate() {
        let s = k as f64 / 24.0;
        let t = (deg * s).to_radians();
        let [x, _, z, p] = axes(&a, n);
        // a screw line is walked evenly
        same(p, [r * t.cos(), r * t.sin(), h * s], 1e-9);
        // the wall that begins on the side between the corners 0 and 1, or on that between 5 and 0: the way out is
        // square to the side turned by t and to the screw line
        let w = deg.to_radians() / h;
        let climb = [-p[1] * w, p[0] * w, 1.0];
        let fits = [2.0 * PI / 3.0, PI / 3.0].iter().any(|side| {
            let along = [(side + t).cos(), (side + t).sin(), 0.0];
            let dot = |a: [f64; 3], b: [f64; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
            dot(z, along).abs() < 1e-6 && dot(z, climb).abs() < 1e-6 && dot(z, [p[0], p[1], 0.0]) > 0.0
        });
        assert!(fits, "{n}: {z:?}");
        let l = climb.iter().map(|v| v * v).sum::<f64>().sqrt();
        same(x.map(|v| v * x[2].signum()), climb.map(|v| v / l), 1e-9);
    }
    // the bodies stand on the wall with their first face on the ridge itself, which only touches that face. Most of the 25 can be cut
    // since 0.0.98 (kernel tests/crossing.rs); at some heights the slices, 0.001 mm3 each, cannot be meshed: refused, and nothing is changed
    refused(&mut a, "negative row Array.1 of Vase", "the cut of Vase.1 is refused");
    ok(&mut a, "array row Array.1 count 40 from 0.1 to 0.9");
    assert_eq!(members(&a, "Array.1").len(), 39);
    opens_again(&a);
}

// ---------------------------------------------------------------- the panel and the files of the examples

#[test]
fn the_panel_sends_one_command() {
    let mut a = app(&format!("{DISC}; cut row Plate by Pin; select row Pin; ui rows.array"));
    let n = a.project.recipe().len();
    assert_eq!(a.array_command().unwrap(), "array row \"Pin.1\" around axis z count 6 angle 360 at 0 0 0");
    a.script("key 8").unwrap();
    assert!(a.array_command().unwrap().contains("count 8"));
    let lines = a.frame().over.len();
    // the third tick: member 4 off
    let (x, y) = crate::panels::corner(&a);
    let head = 58.0 + 8.0 * 24.0 + 22.0;
    a.script(&format!("click {} {}", x + 40.0, y + head + 2.0 * 18.0 + 5.0)).unwrap();
    assert_eq!(a.arraying().unwrap().skip, [4]);
    assert!(lines > 0 && a.project.recipe().len() == n);
    a.script("key enter").unwrap();
    assert!(a.arraying().is_none(), "{}", a.note);
    assert_eq!(a.project.recipe().len(), n + 1);
    near(volume(&a, "Plate.1"), holes(7.0));
    // changed: from the menu of the row, with the numbers it has; its kind stays
    a.array_open(Some(row(&a, "Array.1")));
    assert_eq!(a.array_command().unwrap(), "array row \"Array.1\" axis z count 8 angle 360 at 0 0 0 skip 4");
    a.script("key 5; key enter").unwrap();
    near(volume(&a, "Plate.1"), holes(4.0));
    // a member is switched off from its own menu
    a.array_skip_one(row(&a, "Pin.1.1"));
    near(volume(&a, "Plate.1"), holes(3.0));
    // a refused command leaves the panel open
    a.array_open(Some(row(&a, "Array.1")));
    a.script("key 0; key enter").unwrap();
    assert!(a.note.starts_with('!') && a.arraying().is_some(), "{}", a.note);
    a.script("key esc").unwrap();
    // a line, with rows
    let mut a = app("part name Tool; rect from 0 0 to 10 6; extrude height 5; ui rows.array");
    let (x, y) = crate::panels::corner(&a);
    a.script(&format!("click {} {}", x + 20.0, y + 40.0)).unwrap();
    assert_eq!(a.array_command().unwrap(), "array row \"Tool.1\" line count 4 dx 15 dy 0 dz 0");
    // the second line has a tab of its own since 0.0.77: Grid
    let g = crate::forms::mode_tabs(x, y + 30.0, &["Line", "Grid", "Around", "Helix", "Along"]).0[1];
    a.script(&format!("click {} {}", g.0 + 5.0, g.1 + 5.0)).unwrap();
    a.script("key tab; key tab; key tab; key tab; key 3; key enter").unwrap();
    assert_eq!(members(&a, "Array.1").len(), 11, "{}", a.note);
    a.array_open(Some(row(&a, "Tool.1.3")));
    assert_eq!(a.array_command().unwrap(), "array row \"Array.1\" count 4 dx 15 dy 0 dz 0 line2 count2 3 dx 0 dy 15 dz 0 skip off");
}

fn example(name: &str) -> String {
    let path = format!("{}/../../examples/{name}.cdf", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(path).unwrap()
}

#[test]
fn the_examples_of_arrays_have_their_volumes() {
    for (name, part) in [("flange-with-bolt-circle", "Flange"), ("ornament-plate", "Ornament plate")] {
        let text = example(name);
        let mut a = App::new(Settings::defaults());
        a.load(&text).unwrap();
        assert_eq!(a.project.refused_now(), 0, "{name}: {}", a.note);
        assert!(a.project.trouble().is_empty(), "{name}: {:?}", a.project.trouble());
        let said: f64 = text.lines().find_map(|l| l.strip_prefix("# Volume ")).unwrap().split_whitespace().next().unwrap().parse().unwrap();
        assert!((volume(&a, part) - said).abs() < 1e-3, "{name}: {} and not {said}", volume(&a, part));
    }
    // the ornament is changed by one number
    let mut a = App::new(Settings::defaults());
    a.load(&example("ornament-plate")).unwrap();
    let before = volume(&a, "Ornament plate");
    ok(&mut a, "array row Grooves count 7");
    near(before - volume(&a, "Ornament plate"), -(8.0 - 7.0) * 3.0 * 30.0 * 1.5);
}

/// holes in a plate by an array: run with --ignored --nocapture
#[test]
#[ignore = "slow"]
fn the_time_of_many_holes() {
    for (n, m) in [(4, 3), (10, 5), (20, 10)] {
        let mut a = app(&format!("part name Plate; rect from 0 0 to {} {}; extrude height 10; sketch xy; circle at 5 5 radius 3; extrude height 20; place row Part.1 dz -5; negative row Part.1 of Plate", n * 10, m * 10));
        let time = |a: &mut App, line: &str| {
            let t = std::time::Instant::now();
            ok(a, line);
            t.elapsed().as_secs_f64() * 1e3
        };
        let made = time(&mut a, &format!("array row Part.1 line dx 10 count {n} line2 dy 10 count2 {m}"));
        near(volume(&a, "Plate.1"), (n * m) as f64 * (1000.0 - PI * 90.0));
        let less = time(&mut a, &format!("array row Array.1 count {}", n - 1));
        let more = time(&mut a, &format!("array row Array.1 count {n}"));
        let moved = time(&mut a, "place row Array.1 dx 0.5");
        let text = a.project_text();
        let mut b = App::new(Settings::defaults());
        let t = std::time::Instant::now();
        b.load(&text).unwrap();
        println!("{} holes: made {made:.0} ms, count {less:.0} and {more:.0} ms, moved {moved:.0} ms, opened {:.0} ms", n * m, t.elapsed().as_secs_f64() * 1e3);
    }
}
