// holes that hold (work fix2): through stays through, a deleted hole leaves nothing behind, other numbers for a hole that is there
use crate::app::App;
use crate::settings::Settings;
use std::f64::consts::PI;

fn app(text: &str) -> App {
    let mut a = App::new(Settings::defaults());
    a.script("size 1300 800").unwrap();
    ok(&mut a, text);
    a
}
#[track_caller]
fn ok(a: &mut App, text: &str) -> String {
    for l in text.split(';').map(str::trim).filter(|l| !l.is_empty()) {
        if let Err(e) = a.script(l) {
            panic!("{l}: {e}");
        }
        assert!(!a.note.starts_with('!'), "{l}: {}", a.note);
    }
    a.note.clone()
}
/// refused, and nothing is changed
#[track_caller]
fn no(a: &mut App, line: &str) -> String {
    let (was, log) = (a.project.list(), a.project.recipe().len());
    let _ = a.script(line);
    assert!(a.note.starts_with('!'), "{line}: {}", a.note);
    assert_eq!((a.project.list(), a.project.recipe().len()), (was, log), "{line}");
    a.note.clone()
}
#[track_caller]
fn row(a: &App, name: &str) -> usize {
    a.project.nodes.iter().position(|n| n.name == name).unwrap_or_else(|| panic!("no {name}: {}", a.project.list()))
}
#[track_caller]
fn volume(a: &App, name: &str) -> f64 {
    a.part_of(row(a, name)).unwrap_or_else(|| panic!("no body: {}", a.note)).volume
}
#[track_caller]
fn near(a: f64, b: f64) {
    assert!((a - b).abs() < 1e-6 * b.abs().max(1.0), "{a} and not {b}");
}
/// the project is the same after its file was read again, as text and with its bodies, and nothing is wrong with it
#[track_caller]
fn replays(a: &App) {
    assert_eq!(a.project.trouble(), Vec::<String>::new());
    let mut b = App::new(Settings::defaults());
    b.load(&a.project_text()).unwrap();
    assert_eq!(b.project.list(), a.project.list());
    assert_eq!(b.project.recipe(), a.project.recipe());
    assert_eq!(b.project.inner(), a.project.inner());
}
fn disc(d: f64, h: f64) -> f64 {
    PI * d * d / 4.0 * h
}

const PLATE: &str = "rect from 0 0 to 60 40; make height 6; activate row Part.1";
const TWO: &str = "negative hole diameter 6 through at 12 12 6 normal 0 0 1 of Part.1; negative hole diameter 6 through at 48 12 6 normal 0 0 1 of Part.1; activate row Part.1";
const THICK: &str = "activate row Part.1; edit sketch 1; extrude height";

// ---------------------------------------------------------------- through

#[test]
fn a_cut_through_is_a_word_and_stays_through() {
    let mut a = app(&format!("{PLATE}; sketch add on 1 face top; circle at 12 12 radius 3; circle at 48 12 radius 3; extrude cut through"));
    near(volume(&a, "Part.1"), 14400.0 - 2.0 * disc(6.0, 6.0));
    assert_eq!(a.project.last_step(), "extrude cut through");
    assert!(a.project.list().contains("2 extrude cut through"), "{}", a.project.list());
    for h in [8.0, 30.0, 3.0, 6.0] {
        ok(&mut a, &format!("{THICK} {h}"));
        near(volume(&a, "Part.1"), 2400.0 * h - 2.0 * disc(6.0, h));
    }
    replays(&a);
    // a length that is as large as the plate stays a length, as in every file of before
    let mut a = app(&format!("{PLATE}; sketch add on 1 face top; circle at 12 12 radius 3; extrude height 6 cut; {THICK} 8"));
    near(volume(&a, "Part.1"), 19200.0 - disc(6.0, 6.0));
    // the step gets the word, and a height again
    ok(&mut a, "edit sketch 2; extrude cut through");
    near(volume(&a, "Part.1"), 19200.0 - disc(6.0, 8.0));
    ok(&mut a, "edit sketch 2; extrude height 4 cut");
    near(volume(&a, "Part.1"), 19200.0 - disc(6.0, 4.0));
    replays(&a);
}

#[test]
fn a_cut_through_that_begins_anywhere() {
    // from a plane in the middle one way, the other way, and both; the plate gets thicker on both of its sides
    let begin = "rect from 0 0 to 60 40; make height 10; activate row Part.1; sketch origin 0 0 5 x_axis 1 0 0 y_axis 0 1 0 normal 0 0 1; circle at 12 12 radius 3";
    for (line, deep, then) in [("extrude height 5 cut anywhere through", 5.0, 9.0), ("extrude height -5 cut anywhere through", 5.0, 5.0), ("extrude height 5 back 5 cut through", 10.0, 14.0), ("extrude height 10 symmetric cut through", 10.0, 14.0), ("extrude height 5 each_side cut through", 10.0, 14.0)] {
        let mut a = app(&format!("{begin}; {line} row Part.1"));
        near(volume(&a, "Part.1"), 24000.0 - disc(6.0, deep));
        assert!(a.project.last_step().contains(" through"), "{}", a.project.last_step());
        ok(&mut a, &format!("{THICK} 14"));
        near(volume(&a, "Part.1"), 2400.0 * 14.0 - disc(6.0, then));
        replays(&a);
    }
    // walls that lean: the opening on the sketch stays, the floor is where the plate ends
    let mut a = app(&format!("{PLATE}; sketch add on 1 face top; circle at 30 20 radius 10; extrude cut through angle 10"));
    ok(&mut a, &format!("{THICK} 12"));
    let r = 10.0 - 12.0 * 10f64.to_radians().tan();
    near(volume(&a, "Part.1"), 28800.0 - PI * 12.0 / 3.0 * (100.0 + 10.0 * r + r * r));
}

#[test]
fn what_through_does_not_go_with() {
    let mut a = app(&format!("{PLATE}; sketch add on 1 face top; circle at 12 12 radius 3"));
    for (line, why) in [
        ("extrude height 6 cut through", "height and through together"),
        ("extrude add through", "through is for a cut"),
        ("extrude through", "is for a cut"),
        ("extrude cut through symmetric", "needs a height beside it"),
        ("extrude cut through reach_circle 0 1", "lean_circle"),
        ("extrude height 6 symmetric cut through angle 5", "both sides"),
    ] {
        let e = no(&mut a, line);
        assert!(e.contains(why), "{line}: {e}");
    }
}

#[test]
fn a_hole_through_stays_through_whatever_changes_the_part() {
    let whole = |a: &App, v: f64, h: f64| near(volume(a, "Part.1"), v - 2.0 * disc(6.0, h));
    // the height of the first step, up and down
    let mut a = app(&format!("{PLATE}; {TWO}"));
    whole(&a, 14400.0, 6.0);
    for h in [8.0, 6.4, 30.0, 2.0, 6.0] {
        ok(&mut a, &format!("{THICK} {h}"));
        whole(&a, 2400.0 * h, h);
    }
    replays(&a);
    // a moved face, over and under it
    let mut a = app(&format!("{PLATE}; {TWO}; move face near 30 20 6 by 0 0 2"));
    whole(&a, 19200.0, 8.0);
    ok(&mut a, "move face near 30 20 0 by 0 0 -5");
    whole(&a, 2400.0 * 13.0, 13.0);
    replays(&a);
    // material under the plate, and over the mouth
    let mut a = app(&format!("{PLATE}; {TWO}; sketch add on 1 face bottom; rect from 0 0 to 60 -40; extrude height 4 add"));
    whole(&a, 24000.0, 10.0);
    ok(&mut a, "activate row Part.1; sketch add on 1 face top; rect from 0 0 to 60 40; extrude height 7 add");
    whole(&a, 2400.0 * 17.0, 17.0);
    replays(&a);
    // the part is moved, turned and changed; an array of the hole
    let mut a = app(&format!("{PLATE}; negative hole diameter 6 through at 12 12 6 normal 0 0 1 of Part.1; array row \"Hole D6.1\" line dx 12 count 4; place row Part.1 dx 5 dz 9; turn row Part.1 axis x angle 35; {THICK} 20"));
    near(volume(&a, "Part.1"), 48000.0 - 4.0 * disc(6.0, 20.0));
    replays(&a);
    // it is hidden as before, and taken back with one undo
    ok(&mut a, "undo");
    near(volume(&a, "Part.1"), 14400.0 - 4.0 * disc(6.0, 6.0));
}

#[test]
fn an_applied_hole_through_stays_through() {
    for line in ["apply row Part.1", "negative row \"Hole D6.1\" \"Hole D6.2\" off; cut row Part.1 by \"Hole D6.1\" at 0 0 0 at 36 0 0 apply"] {
        let mut a = app(&format!("{PLATE}; {TWO}; {line}"));
        near(volume(&a, "Part.1"), 14400.0 - 2.0 * disc(6.0, 6.0));
        ok(&mut a, &format!("{THICK} 9"));
        near(volume(&a, "Part.1"), 21600.0 - 2.0 * disc(6.0, 9.0));
        replays(&a);
    }
    // a file of before has no such word behind the body: the step is the body as it is
    let mut a = app(&format!("{PLATE}; {TWO}; apply row Part.1"));
    let text = a.project_text();
    let old: String = text.lines().map(|l| { let mut t: Vec<&str> = l.split(' ').collect(); while let Some(k) = t.iter().position(|w| *w == "through").filter(|_| l.starts_with("apply ")) { t.drain(k..k + 2); } t.join(" ") + "\n" }).collect();
    assert_ne!(old, text);
    let mut b = App::new(Settings::defaults());
    b.load(&old).unwrap();
    near(volume(&b, "Part.1"), 14400.0 - 2.0 * disc(6.0, 6.0));
    // the file of the part alone
    let file = std::env::temp_dir().join(format!("cadaster-holes-{}.cadaster-part", std::process::id()));
    a.write_native("part", &file);
    assert!(a.note.starts_with("saved "), "{}", a.note);
    let mut c = App::new(Settings::defaults());
    c.insert_file(&file, "p.cadaster-part");
    let _ = std::fs::remove_file(&file);
    assert!(c.note.contains("added to the project"), "{}", c.note);
    ok(&mut c, "edit sketch 1; extrude height 8");
    near(c.part_of(c.project.part).unwrap().volume, 19200.0 - 2.0 * disc(6.0, 8.0));
}

#[test]
fn a_mouth_stays_on_its_face() {
    // a countersink D12 90 deg over D6 takes this much more than the hole
    let more = PI * 3.0 / 3.0 * (36.0 + 18.0 + 9.0) - PI * 9.0 * 3.0;
    let mut a = app(&format!("{PLATE}; negative hole diameter 6 through countersink_diameter 12 countersink_angle 90 at 30 20 6 normal 0 0 1 of Part.1"));
    for h in [6.0, 8.0, 4.0, 25.0, 6.0] {
        ok(&mut a, &format!("{THICK} {h}"));
        near(volume(&a, "Part.1"), 2400.0 * h - disc(6.0, h) - more);
    }
    replays(&a);
    // applied, and in the mirror image of the part (it lies under the plane then)
    let mut a = app(&format!("{PLATE}; negative hole diameter 2 through counterbore_diameter 4 counterbore_depth 3 at 30 20 6 normal 0 0 1 of Part.1; apply row Part.1; mirror plane xy row Part.1; activate row Part.1"));
    near(volume(&a, "Part.1"), 14400.0 - disc(2.0, 3.0) - disc(4.0, 3.0));
    ok(&mut a, &format!("{THICK} 9"));
    near(volume(&a, "Part.1"), 21600.0 - disc(2.0, 6.0) - disc(4.0, 3.0));
    replays(&a);
    // live in the mirror image, from the side
    let mut a = app(&format!("{PLATE}; mirror plane xy row Part.1; negative hole diameter 2 through counterbore_diameter 4 counterbore_depth 3 at 30 20 0 normal 0 0 1 of Part.1; activate row Part.1; {THICK} 9"));
    near(volume(&a, "Part.1"), 21600.0 - disc(2.0, 6.0) - disc(4.0, 3.0));
    ok(&mut a, "negative hole diameter 2 through at 60 5 -3 normal 1 0 0 of Part.1; activate row Part.1");
    near(volume(&a, "Part.1"), 21600.0 - disc(2.0, 6.0) - disc(4.0, 3.0) - disc(2.0, 60.0));
    replays(&a);
    // a hole with a depth has a length and stays where it is
    let a = app(&format!("{PLATE}; negative hole diameter 6 depth 4 at 30 20 6 normal 0 0 1 of Part.1; move face near 10 20 0 by 0 0 -2"));
    near(volume(&a, "Part.1"), 19200.0 - disc(6.0, 4.0));
}

#[test]
fn a_hole_through_two_parts() {
    // the same hole is taken from a second plate under the first one: right through both, whichever gets thicker
    let mut a = app("part name Low; rect from 0 0 to 30 30; extrude height 5; part name Top; sketch origin 0 0 5 x_axis 1 0 0 y_axis 0 1 0 normal 0 0 1; rect from 0 0 to 30 30; extrude height 5; negative hole diameter 4 through countersink_diameter 8 countersink_angle 90 at 15 15 10 normal 0 0 1 of Top.1; negative row \"Hole D4.1\" of Low.1");
    near(volume(&a, "Low.1"), 4500.0 - disc(4.0, 5.0));
    ok(&mut a, "activate row Low.1; move face near 3 3 0 by 0 0 -7");
    near(volume(&a, "Low.1"), 900.0 * 12.0 - disc(4.0, 12.0));
    replays(&a);
}

// ---------------------------------------------------------------- a hole is deleted

#[test]
fn a_deleted_hole_leaves_no_claim() {
    let mut a = app(&format!("{PLATE}; {TWO}"));
    let said = ok(&mut a, "delete row \"Hole D6.1\"");
    assert!(said.contains("whole again there: Part.1"), "{said}");
    near(volume(&a, "Part.1"), 14400.0 - disc(6.0, 6.0));
    replays(&a);
    // the name is free, and the new hole is no second claim of the old one
    ok(&mut a, "delete row \"Hole D6.2\"; negative hole diameter 7 through at 12 12 6 normal 0 0 1 of Part.1");
    near(volume(&a, "Part.1"), 14400.0 - disc(7.0, 6.0));
    assert!(a.project.failed_cuts(None, &[]).is_empty() && a.export_gate(None, false).is_ok());
    replays(&a);
    // an array of a hole, and the assembly it lies in
    let mut a = app(&format!("{PLATE}; negative hole diameter 6 through at 12 12 6 normal 0 0 1 of Part.1; array row \"Hole D6.1\" line dx 12 count 4; delete row Array.1; delete row \"Hole D6.1\""));
    near(volume(&a, "Part.1"), 14400.0);
    replays(&a);
    ok(&mut a, "undo");
    near(volume(&a, "Part.1"), 14400.0 - disc(6.0, 6.0));
    // a tool that is no hole is kept from being deleted, as before
    let mut a = app(&format!("{PLATE}; part name Pin; circle at 30 20 radius 4; extrude height 9; cut row Part.1 by Pin.1"));
    assert!(no(&mut a, "delete row Pin.1").contains("nothing is deleted"));
}

#[test]
fn the_files_of_the_bracket() {
    let open = |text: &str| {
        let mut a = App::new(Settings::defaults());
        a.load(text).unwrap();
        a
    };
    let mut a = open(include_str!("old_bracket.cdf"));
    assert_eq!(a.project.trouble(), Vec::<String>::new());
    near(volume(&a, "Part.1"), 24251.017923);
    // step 8 of the report: the plate 8 thick, its holes through; then D7
    ok(&mut a, &format!("{THICK} 8"));
    let block = 28774.557655 + 2.0 * disc(7.0, 8.0);
    near(volume(&a, "Part.1"), block - 2.0 * disc(6.0, 8.0));
    ok(&mut a, "negative change row \"Hole D6.1\" diameter 7; negative change row \"Hole D6.2\" diameter 7");
    near(volume(&a, "Part.1"), block - 2.0 * disc(7.0, 8.0));
    replays(&a);
    // the file that was saved with the false alarm
    let b = open(include_str!("old_bracket8.cdf"));
    assert_eq!(b.project.trouble(), Vec::<String>::new());
    near(volume(&b, "Part.1"), 28774.557655);
    replays(&b);
}

/// a full file that keeps the bodies of its holes and not their numbers, as every version before 0.0.116 wrote it: the numbers come out of its log
#[test]
fn a_full_file_of_before_knows_its_holes() {
    let mut a = app(&format!("{PLATE}; {TWO}; negative hole diameter 5 depth 3 bottom cone 118 at 30 30 6 normal 0 0 1 of Part.1; negative hole diameter 4 through countersink_diameter 8 countersink_angle 90 at 30 10 6 normal 0 0 1 of Part.1; array row \"Hole D6.1\" line dy 20 count 2; activate row Part.1"));
    let had: Vec<_> = a.project.nodes.iter().map(|n| n.kind.part().and_then(|d| d.bore.clone())).collect();
    for n in &mut a.project.nodes {
        if let crate::project::Kind::Part(d) = &mut n.kind {
            d.bore = None;
        }
    }
    a.project.holes_known();
    let now: Vec<_> = a.project.nodes.iter().map(|n| n.kind.part().and_then(|d| d.bore.clone())).collect();
    assert!(had.iter().flatten().count() == 4 && had == now, "{had:?}\n{now:?}");
    // through the file: nothing is built, and what is changed then holds
    let file = std::env::temp_dir().join(format!("cadaster-holes-{}.cdg", std::process::id()));
    assert!(a.save_project_to(&file), "{}", a.note);
    let v = volume(&a, "Part.1");
    let mut b = App::new(Settings::defaults());
    assert!(b.open_in_place(&file, "holes.cdg") && !b.note.contains("built anew"), "{}", b.note);
    let _ = std::fs::remove_file(&file);
    assert_eq!(volume(&b, "Part.1").to_bits(), v.to_bits());
    ok(&mut b, &format!("{THICK} 8"));
    // (the hole with a depth stays where it is, as in every file of before: it is a hollow inside now, with the 1 mm it goes on over its mouth)
    near(volume(&b, "Part.1"), v + 4800.0 - 3.0 * disc(6.0, 2.0) - disc(4.0, 2.0) - disc(5.0, 1.0));
}

// ---------------------------------------------------------------- other numbers

#[test]
fn a_hole_gets_other_numbers_where_it_is() {
    let mut a = app(&format!("{PLATE}; {TWO}"));
    let said = ok(&mut a, "negative change row \"Hole D6.1\" diameter 7");
    assert!(said.contains("Hole D7.1 (it was Hole D6.1): D7 through now, it was D6 through") && said.contains("Part.1: "), "{said}");
    assert_eq!(a.project.last_step(), "negative change name \"Hole D7.1\" exact_name row \"Hole D6.1\" diameter 7");
    near(volume(&a, "Part.1"), 14400.0 - disc(7.0, 6.0) - disc(6.0, 6.0));
    let at = a.project.bore_now(row(&a, "Hole D7.1")).unwrap().frame.o;
    assert_eq!(at, [12.0, 12.0, 6.0]);
    // it is still a hole that goes through, and a row that is moved
    ok(&mut a, &format!("{THICK} 9; place row \"Hole D7.1\" dx 3"));
    near(volume(&a, "Part.1"), 21600.0 - disc(7.0, 9.0) - disc(6.0, 9.0));
    // depth, bottom, mouth, place: each alone, the others stay
    ok(&mut a, "negative change row \"Hole D7.1\" depth 5 at 30 30 9");
    near(volume(&a, "Part.1"), 21600.0 - disc(7.0, 5.0) - disc(6.0, 9.0));
    ok(&mut a, "negative change row \"Hole D7.1\" bottom cone 90");
    near(volume(&a, "Part.1"), 21600.0 - disc(7.0, 5.0) - disc(7.0, 3.5) / 3.0 - disc(6.0, 9.0));
    ok(&mut a, "negative change row \"Hole D7.1\" through counterbore_diameter 10 counterbore_depth 2");
    near(volume(&a, "Part.1"), 21600.0 - disc(7.0, 7.0) - disc(10.0, 2.0) - disc(6.0, 9.0));
    ok(&mut a, "negative change row \"Hole D7.1\" counterbore_depth 4");
    near(volume(&a, "Part.1"), 21600.0 - disc(7.0, 5.0) - disc(10.0, 4.0) - disc(6.0, 9.0));
    ok(&mut a, "negative change row \"Hole D7.1\" mouth plain");
    near(volume(&a, "Part.1"), 21600.0 - disc(7.0, 9.0) - disc(6.0, 9.0));
    replays(&a);
    // a fraction has its comma, a name of a person stays
    ok(&mut a, "negative change row \"Hole D7.1\" diameter 6.5; rename row \"Hole D6.2\" to Vent; negative change row Vent.1 diameter 5");
    assert!(a.project.nodes.iter().any(|n| n.name == "Hole D6,5.1") && a.project.nodes.iter().any(|n| n.name == "Vent.1"), "{}", a.project.list());
    replays(&a);
    ok(&mut a, "undo; undo; undo");
    near(volume(&a, "Part.1"), 21600.0 - disc(7.0, 9.0) - disc(6.0, 9.0));
    // all members of an array have the numbers of the first one
    let a = app(&format!("{PLATE}; negative hole diameter 6 through at 12 12 6 normal 0 0 1 of Part.1; array row \"Hole D6.1\" line dx 12 count 4; negative change row \"Hole D6.1\" diameter 5"));
    near(volume(&a, "Part.1"), 14400.0 - 4.0 * disc(5.0, 6.0));
    replays(&a);
}

#[test]
fn what_a_change_of_a_hole_refuses() {
    let mut a = app(&format!("{PLATE}; {TWO}"));
    for (line, why) in [
        ("negative change row \"Hole D6.1\"", "say what"),
        ("negative change row \"Hole D6.1\" diameter 6", "nothing is changed"),
        ("negative change row \"Hole D6.1\" diameter 0", "above 0"),
        ("negative change row \"Hole D6.1\" depth 3 through", "give one of them"),
        ("negative change row \"Hole D6.1\" mouth square 3", "mouth plain"),
        ("negative change row \"Hole D6.1\" countersink_diameter 12", "countersink_angle is missing"),
        ("negative change row \"Hole D6.1\" countersink_diameter 5 countersink_angle 90", "larger than the diameter"),
        ("negative change row \"Hole D6.1\" bottom cone 118", "no bottom"),
        ("negative change row \"Hole D6.1\" diameter 7 of Part.1", "stays in its part"),
        ("negative change row Part.1 diameter 7", "is no hole"),
        ("negative change row \"Hole D6.1\" at 200 200 6", ""),
        ("negative hole row \"Hole D6.1\" diameter 7", "negative change row"),
    ] {
        let e = no(&mut a, line);
        assert!(e.contains(why), "{line}: {e}");
    }
    replays(&a);
    // a hole whose body was changed by hand is an ordinary body from there on, and that is said
    let said = ok(&mut a, "activate row \"Hole D6.1\"; chamfer size 0.5 edge 0");
    assert!(said.contains("ordinary body now"), "{said}");
}

#[test]
fn the_step_of_a_hole_opens_the_panel_hole() {
    let mut a = app(&format!("{PLATE}; {TWO}; {THICK} 8"));
    let i = row(&a, "Hole D6.1");
    let line = a.menu_items(crate::app::On::Node(i)).into_iter().find(|l| l.starts_with("Change step 1 ")).expect("a step");
    assert!(line.contains("hole D6 through"), "{line}");
    a.menu_do(crate::app::On::Node(i), &line);
    let h = a.holing().expect("the panel Hole");
    // where the face is now, not where it was
    assert!(h.through && h.spot.as_ref().unwrap().at == [12.0, 12.0, 8.0], "{h:?}");
    let shown: Vec<&str> = a.hole_fields_seen().iter().map(|f| f.0).collect();
    assert_eq!(shown, ["Diameter", "From edge 1", "From edge 2"]);
    // Enter with nothing changed says so and changes nothing
    let was = a.project.recipe().len();
    a.script("key enter").unwrap();
    assert!(a.note.contains("nothing is changed") && a.project.recipe().len() == was, "{}", a.note);
    a.script("key 7; key enter").unwrap();
    assert!(a.project.last_step().ends_with("row \"Hole D6.1\" diameter 7") && a.holing().is_none(), "{}: {}", a.project.last_step(), a.note);
    near(volume(&a, "Part.1"), 19200.0 - disc(7.0, 8.0) - disc(6.0, 8.0));
    // its place by the two edges
    a.menu_do(crate::app::On::Node(row(&a, "Hole D7.1")), "Change step 1 (hole D7 through)");
    a.script("key tab; key 2; key 0; key enter").unwrap();
    assert!(a.project.last_step().starts_with("negative change row \"Hole D7.1\" at "), "{}: {}", a.project.last_step(), a.note);
    let at = a.project.bore_now(row(&a, "Hole D7.1")).unwrap().frame.o;
    assert!(at == [20.0, 12.0, 8.0] || at == [12.0, 20.0, 8.0], "{at:?}");
    // a mouth, by its tab
    a.menu_do(crate::app::On::Node(row(&a, "Hole D7.1")), "Change step 1 (hole D7 through)");
    let (x, y) = a.hole_box("Countersink");
    a.script(&format!("click {x} {y}; key enter")).unwrap();
    assert!(a.project.last_step().ends_with("countersink_diameter 14 countersink_angle 90"), "{}: {}", a.project.last_step(), a.note);
    replays(&a);
}

#[test]
fn the_code_form_of_these_lines() {
    for (old, new) in [
        ("extrude cut through", "body:extrude { mode = \"cut\", through = true }"),
        ("negative change row \"Hole D6.1\" diameter 7 mouth plain", "negative:change { tool = \"Hole D6.1\", diameter = 7, mouth = \"plain\" }"),
        ("open file \"cover.cdf\" replace", "file:open { file = \"cover.cdf\", replace = true }"),
    ] {
        assert_eq!(crate::verbs::command_of(old).expect(old).to_string(), new);
        assert_eq!(crate::verbs_files::old_text(new).expect(new).lines().last().unwrap(), old);
    }
}
