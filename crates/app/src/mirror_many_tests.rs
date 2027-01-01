use crate::app::App;
use crate::settings::Settings;

// three blocks, 10 wide in y and high: A.1 crosses the plane yz, B.1 stands wholly on the side x > 0, "C 2.1" wholly on x < 0
const THREE: &str = "part name A; sketch xy; rect from -5 0 to 10 10; extrude height 10; part name B; sketch xy; rect from 20 20 to 30 30; extrude height 10; part name \"C 2\"; sketch xy; rect from -30 40 to -20 50; extrude height 10";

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

/// the volumes of all parts, by name
fn all(a: &App) -> Vec<(String, f64)> {
    let p = &a.project;
    (0..p.nodes.len()).filter(|&i| !p.is_sketch(i)).filter_map(|i| Some((p.nodes[i].name.clone(), (p.doc_at(i)?.part.as_ref()?.volume * 1e3).round() / 1e3))).collect()
}

fn are(a: &App, wanted: &[(&str, f64)]) {
    let got = all(a);
    assert_eq!(got.iter().map(|g| (g.0.as_str(), g.1)).collect::<Vec<_>>(), wanted, "{}", a.note);
}

const AS_MADE: [(&str, f64); 3] = [("A.1", 1500.0), ("B.1", 1000.0), ("C 2.1", 1000.0)];

#[test]
fn several_parts_join_and_those_that_are_not_one_body_stay() {
    let mut a = app(THREE);
    are(&a, &AS_MADE);
    let (rows, log) = (a.project.nodes.len(), a.project.recipe().len());
    ok(&mut a, "mirror join row A.1 B.1 \"C 2.1\" about plane yz");
    assert!(a.note.contains("A.1: joined with its mirror image, 2000.000 mm3") && a.note.contains("B.1 does not reach the plane (it would be two bodies): it stays") && a.note.contains("C 2.1 does not reach"), "{}", a.note);
    are(&a, &[("A.1", 2000.0), ("B.1", 1000.0), ("C 2.1", 1000.0)]);
    assert_eq!((a.project.nodes.len(), a.project.recipe().len()), (rows, log + 1));
    assert_eq!(a.project.recipe().last().unwrap(), "mirror join row \"A.1\" \"B.1\" \"C 2.1\" about plane yz at 0");
    // one undo for all
    ok(&mut a, "undo");
    are(&a, &AS_MADE);
}

#[test]
fn several_parts_replace_and_the_others_as_new_parts() {
    let mut a = app(THREE);
    let rows = a.project.nodes.len();
    ok(&mut a, "mirror replace row A.1 B.1 \"C 2.1\" about plane yz keep 1 0 0");
    assert!(a.note.contains("A.1: its other half replaced") && a.note.contains("C 2.1 lies on the side that goes"), "{}", a.note);
    are(&a, &[("A.1", 2000.0), ("B.1", 1000.0), ("C 2.1", 1000.0)]);
    assert_eq!(a.project.nodes.len(), rows);
    ok(&mut a, "undo");
    ok(&mut a, "mirror replace row A.1 B.1 \"C 2.1\" about plane yz keep 1 0 0 others new");
    assert!(a.note.contains("its mirror image is the new part B.2") && a.note.contains("C 2.2"), "{}", a.note);
    are(&a, &[("A.1", 2000.0), ("B.1", 1000.0), ("C 2.1", 1000.0), ("B.2", 1000.0), ("C 2.2", 1000.0)]);
    assert_eq!(a.project.recipe().last().unwrap(), "mirror replace row \"A.1\" \"B.1\" \"C 2.1\" about plane yz at 0 keep 1 0 0 others new");
    ok(&mut a, "undo");
    are(&a, &AS_MADE);
    assert_eq!(a.project.nodes.len(), rows);
}

#[test]
fn several_parts_join_with_new_parts_and_the_project_reads_again() {
    let mut a = app(THREE);
    ok(&mut a, "mirror join row A.1 B.1 \"C 2.1\" about plane yz others new");
    let wanted = [("A.1", 2000.0), ("B.1", 1000.0), ("C 2.1", 1000.0), ("B.2", 1000.0), ("C 2.2", 1000.0)];
    are(&a, &wanted);
    // its own image now: nothing, and no copy on top of it; of Replace too
    ok(&mut a, "mirror join row A.1 B.1 about plane yz others new");
    assert!(a.note.contains("A.1 is its own mirror image already: it stays") && a.note.contains("B.3"), "{}", a.note);
    ok(&mut a, "undo");
    assert!(!a.run("mirror replace row A.1 \"C 2.1\" about plane yz keep 1 0 0") && a.note.contains("nothing is done") && a.note.contains("A.1 is its own mirror image"), "{}", a.note);
    are(&a, &wanted);
    // the lines of the project, read again
    let mut b = App::new(Settings::defaults());
    for l in a.project.recipe().to_vec() {
        ok(&mut b, &l);
    }
    assert_eq!(all(&a), all(&b));
    // a saved project
    let file = std::env::temp_dir().join(format!("mirror-many-{}.cdg", std::process::id()));
    ok(&mut a, &format!("save file \"{}\"", file.display()));
    let mut c = App::new(Settings::defaults());
    ok(&mut c, &format!("open file \"{}\"", file.display()));
    std::fs::remove_file(&file).ok();
    assert_eq!(all(&a), all(&c), "{}", c.note);
}

#[test]
fn new_parts_of_several_and_what_cannot_be() {
    let mut a = app(THREE);
    ok(&mut a, "mirror part row A.1 B.1 about plane yz at 40");
    are(&a, &[AS_MADE[0], AS_MADE[1], AS_MADE[2], ("A.2", 1500.0), ("B.2", 1000.0)]);
    ok(&mut a, "undo");
    // an empty part among them is named, the others are done
    ok(&mut a, "part name Empty");
    ok(&mut a, "mirror join row Empty.1 A.1 about plane yz");
    assert!(a.note.contains("Empty.1 stays as it is: ") && a.note.contains("has no body"), "{}", a.note);
    // a name that is not there refuses the whole line
    assert!(!a.run("mirror join row A.1 Nobody about plane yz") && a.note.contains("Nobody"), "{}", a.note);
    assert!(!a.run("mirror part row A.1 B.1 about plane yz others new") && a.note.contains("others belongs"), "{}", a.note);
    // the same part twice, by an instance of it
    ok(&mut a, "instance row B.1");
    ok(&mut a, "mirror join row B.1 B.1.1 about plane yz at 20");
    assert!(a.note.contains("B.1.1: the same part as B.1, done once"), "{}", a.note);
}

#[test]
fn a_face_near_a_point_is_looked_for_on_all_rows_and_a_live_cut_becomes_a_step() {
    let mut a = app(THREE);
    // (the face x = 20 of the second row)
    ok(&mut a, "mirror join row A.1 B.1 about face near 20 25 5");
    assert!(a.project.recipe().last().unwrap().contains("about plane yz at 20"), "{:?}", a.project.recipe().last());
    are(&a, &[("A.1", 1500.0), ("B.1", 2000.0), AS_MADE[2]]);
    let mut a = app("part name Plate; sketch xy; rect from 0 0 to 20 10; extrude height 10; part name Pin; sketch xy; circle at 10 5 radius 2; extrude height 30; cut row Plate.1 by Pin.1");
    let one = all(&a)[0].1;
    ok(&mut a, "mirror join row Pin.1 Plate.1 about plane yz");
    assert!(a.project.recipe().last().unwrap().ends_with(" apply_tools"), "{:?}", a.project.recipe().last());
    assert!((all(&a)[0].1 - 2.0 * one).abs() < 0.01, "{:?} {}", all(&a), a.note);
}

// ---------------------------------------------------------------- the panel

fn go(a: &mut App, line: &str) {
    a.script(line).unwrap_or_else(|e| panic!("{line}: {e}"));
    crate::glide::finish(a);
}

#[test]
fn the_panel_lists_the_parts_and_says_of_each_before_ok() {
    let mut a = app(THREE);
    go(&mut a, "size 1800 1220; ribbon set direct; select row A.1 B.1 \"C 2.1\"; view corner; view fit; key \u{e0e5}");
    assert!(a.mirroring().is_some(), "{}", a.note);
    let n = a.project.recipe().len();
    go(&mut a, "click button YZ");
    let lines = a.mirror_panel_lines();
    for w in ["Parts: 3", "A.1, B.1, C 2.1", "one body: A.1", "does not reach the plane: B.1, C 2.1", "(would be two bodies)"] {
        assert!(lines.contains(w), "{w}: {lines}");
    }
    assert_eq!(a.project.recipe().len(), n, "nothing is made before OK");
    assert!(a.frame().solid.len() > 0);
    go(&mut a, "click button \"The others as new parts\"");
    assert_eq!(a.set.s("mirror.others"), "new");
    assert!(a.mirror_panel_lines().contains("image: a new part"), "{}", a.mirror_panel_lines());
    assert!(a.mirror_command().unwrap().ends_with(" others new"));
    go(&mut a, "click button \"Only those that make one body\"; click tab \"Replace half\"");
    let lines = a.mirror_panel_lines();
    assert!(lines.contains("on the side that goes: ") || lines.contains("does not reach the plane: "), "{lines}");
    // only the part that gets the step loses its other half in the picture
    assert_eq!(a.mirror_halves(), 1);
    go(&mut a, "click tab Join; key enter");
    assert!(a.mirroring().is_none(), "{}", a.note);
    are(&a, &[("A.1", 2000.0), ("B.1", 1000.0), ("C 2.1", 1000.0)]);
    assert_eq!(a.project.recipe().len(), n + 1);
}

#[test]
fn parts_are_added_and_taken_out_with_ctrl_while_the_panel_is_open() {
    let mut a = app(THREE);
    go(&mut a, "size 1800 1220; ribbon set direct; select off; view corner; view fit; activate row A.1; key \u{e0e5}; click button YZ");
    assert!(a.mirror_panel_lines().contains("Part: A.1"), "{}", a.mirror_panel_lines());
    let at = a.view.at(&[25.0, 25.0, 10.0], 1800, 1220);
    assert!(a.pick_body_pub(at[0], at[1]).is_some(), "{at:?}");
    a.ctrl = true;
    assert!(a.mirror_press_for_test(at[0], at[1]));
    assert!(a.mirror_panel_lines().contains("Parts: 2"), "{}", a.mirror_panel_lines());
    assert_eq!(a.picks.len(), 2);
    assert!(a.mirror_press_for_test(at[0], at[1]));
    assert!(a.mirror_panel_lines().contains("Part: A.1"), "{}", a.mirror_panel_lines());
}
