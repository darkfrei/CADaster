// the file of a part holds every step of it, or is not written (part_file.rs); and the other faults that building twenty parts showed. The
// file old_faults.cdf was written by 0.0.111
use crate::app::App;
use crate::settings::Settings;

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
fn row(a: &App, name: &str) -> usize {
    a.project.find(name).unwrap()
}
/// volume, faces, and the middle of the box
fn body(a: &App, i: usize) -> (f64, usize, [f64; 3]) {
    let p = a.part_of(i).unwrap_or_else(|| panic!("no body: {}", a.note));
    (p.volume, p.faces, p.middle)
}
#[track_caller]
fn same(a: (f64, usize, [f64; 3]), b: (f64, usize, [f64; 3]), what: &str) {
    assert!((a.0 - b.0).abs() <= 1e-9 * a.0 && a.1 == b.1, "{what}: {a:?} {b:?}");
    assert!((0..3).all(|k| (a.2[k] - b.2[k]).abs() < 0.02), "{what}: {a:?} {b:?}");
}
fn volume(a: &App, name: &str) -> f64 {
    body(a, row(a, name)).0
}
fn active(a: &App) -> String {
    a.project.nodes[a.project.part].name.clone()
}
/// the project from its lines alone is the same
#[track_caller]
fn replays(a: &App) {
    let mut b = App::new(Settings::defaults());
    b.load(&a.project_text()).unwrap();
    assert_eq!(b.project.list(), a.project.list());
    assert_eq!(b.project.recipe(), a.project.recipe());
    assert_eq!(b.project.inner(), a.project.inner());
}

/// the active part is written into a file, and the file opened in an empty project; what the answer says
#[track_caller]
fn there_and_back(a: &mut App, what: &str) -> String {
    let file = std::env::temp_dir().join(format!("cadaster-part-{}-{}.cadaster-part", std::process::id(), what.replace(' ', "-")));
    a.write_native("part", &file);
    let said = a.note.clone();
    assert!(said.starts_with("saved "), "{what}: {said}");
    let want = body(a, a.project.part);
    let mut b = app("");
    b.insert_part_file(&file, "Back.cadaster-part");
    let _ = std::fs::remove_file(&file);
    assert!(b.note.contains("inserted as a new part"), "{what}: {}", b.note);
    same(want, body(&b, b.project.part), what);
    // and the project it came into is one that opens again
    replays(&b);
    // into a project that has parts, and once more from what came back
    ok(&mut b, "undo");
    said
}

const BOX: &str = "sketch xy; rect from 0 0 to 32 32; extrude height 19.2";
const STUD: &str = "sketch xy; circle at 8 8 radius 4.8; make height 3.6 shift 19.2";

#[test]
fn a_part_file_holds_every_step() {
    let mut wrong = vec![];
    for (what, lines) in [
        ("shell", format!("{BOX}; shell row Part.1 thickness 3.2 open near 16 16 0")),
        ("shell outwards", format!("{BOX}; shell row Part.1 thickness 2 open near 16 16 0 side out")),
        ("fuse applied", format!("{BOX}; {STUD}; fuse row Part.1 with Part.2 apply")),
        ("cut applied at places", format!("{BOX}; sketch xy; circle at 0 0 radius 3; make height 30; cut row Part.1 by Part.2 at 8 8 -5 at 24 24 -5 apply")),
        ("common applied", format!("{BOX}; sketch xy; circle at 16 16 radius 18; make height 30; common row Part.1 with Part.2 apply")),
        ("array applied", format!("{BOX}; shell row Part.1 thickness 3.2 open near 16 16 0; {STUD}; array row Part.2 line count 2 dx 16 dy 0 dz 0 line2 count2 2 dx 0 dy 16 dz 0; fuse row Part.1 with Array.1 apply; delete row Array.1; delete row Part.2")),
        ("live fuse", format!("{BOX}; {STUD}; fuse row Part.1 with Part.2")),
        ("live array", format!("{BOX}; {STUD}; array row Part.2 line count 2 dx 16 dy 0 dz 0; fuse row Part.1 with Array.1")),
        ("holes", format!("{BOX}; negative hole diameter 9.6 depth 4 at 16 16 19.2 normal 0 0 1 of Part.1; negative hole diameter 5 through at 0 16 10 normal -1 0 0 of Part.1")),
        ("rounds and chamfers", format!("{BOX}; chamfer size 1.2 edge 4 edge 5; fillet radius 2 edge 9")),
        ("after a shell", format!("{BOX}; shell row Part.1 thickness 3.2 open near 16 16 0; chamfer size 1 near 16 0 19.2; sketch add on 1 face top; circle at 16 16 radius 4; extrude height 5 add")),
        ("moved face", format!("{BOX}; chamfer size 1.2 edge 4; move face near 16 16 19.2 by 0 0 5; move face near 32 16 10 by 3 0 0")),
        ("mirrored", format!("{BOX}; chamfer size 5 edge 4; fillet radius 3 edge 9; mirror row Part.1 plane yz; {STUD}; place row Part.2 dx -16; fuse row Part.1 with Part.2 apply")),
        ("mirrored copy", format!("{BOX}; chamfer size 5 edge 4; mirror row Part.1 plane yz copy; activate row Part.2")),
        ("begun on another plane", String::from("sketch xz; rect from 0 0 to 40 20; extrude height 10; sketch origin 20 0 20 x_axis 1 0 0 y_axis 0 1 0 normal 0 0 1; circle at 0 -5 radius 3; extrude height 4 cut row Part.1")),
        ("placed and turned", format!("{BOX}; shell row Part.1 thickness 3.2 open near 16 16 0; sketch xy; circle at 0 0 radius 4; make height 100; place row Part.1 dx 100 dy 5 dz 1; turn row Part.1 axis x angle 30; turn row Part.1 axis z angle 40; cut row Part.1 by Part.2 at 80 84 -40 turn 10 apply")),
        ("turned", String::from("sketch xz; rect from 10 0 to 20 20; revolve")),
        ("loft cut", format!("{BOX}; sketch xy name Low; rect from 8 8 to 24 24; sketch origin 0 0 25 normal 0 0 1 name High; circle at 16 16 radius 5; loft row Part.1 cut through Low High ruled")),
        ("rod", String::from("cylinder from 1 2 3 to 0 50 10 diameter 9.6")),
        ("letters", String::from("sketch xy; text \"AB\" at 0 0 height 10; extrude height 3 outline 1")),
        ("offset", String::from("sketch xy; rect from 0 0 to 30 20; offset distance 3; extrude height 5 outline 1")),
        ("tray", String::from("sheet.tray width 200 depth 120 thickness 4 radius 10 k 0.4 bend 60 50")),
        ("sheet", String::from("sketch xy; rect from 0 0 to 100 80; sheet.plate thickness 2 radius 3 k 0.4; sheet.flange side 0 angle 90 height 30")),
        ("threaded", format!("{BOX}; sketch add on 1 face top; circle at 16 16 radius 5; extrude height 10 add; fasteners.thread circle 0 diameter 10 pitch 1.5")),
        ("a bar", String::from("profiles.bar size \"IPE 100\" length 300.5; sketch xy; rect from -60 -60 to 60 0; make height 20; cut row \"IPE 100 x 300,5.1\" by Part.1 apply")),
        ("drilled by a bolt", format!("{BOX}; fasteners.bolt size M8 length 30; place row \"Bolt M8x30.1\" dx 16 dy 16")),
        ("precision", format!("{BOX}; precision 0.0001 row Part.1; {STUD}; fuse row Part.1 with Part.2 apply")),
    ] {
        let one = std::panic::catch_unwind(|| {
        let mut a = app(&lines);
        if !what.contains("copy") && !matches!(what, "rod" | "a bar") {
            ok(&mut a, "activate row Part.1");
        }
        if what == "a bar" {
            ok(&mut a, "activate row \"IPE 100 x 300,5.1\"");
        }
        let said = there_and_back(&mut a, what);
        println!("{what}: {said}");
        match what {
            "live fuse" => assert!(said.contains("kept as applied steps, for no other row is in the file: \"Part.2\""), "{said}"),
            "drilled by a bolt" => assert!(said.contains("the holes of fasteners"), "{said}"),
            _ => {}
        }
        replays(&a);
        });
        if one.is_err() {
            wrong.push(what);
        }
    }
    assert!(wrong.is_empty(), "{wrong:?}");
}

#[test]
fn a_part_that_cannot_be_kept_is_refused() {
    // no sketch at its beginning, a body lost on the way: no file, and the answer says what to do
    for (lines, why) in [
        ("vase.make section lobes 5 depth 6 height 100 radius_at 0 30 50 40 100 28 twist 60", "it is a vase"),
        ("gears.make teeth 20 module 2 width 10", "it is a gear"),
        ("sketch xy name Low; rect from 0 0 to 10 10; sketch origin 0 0 25 normal 0 0 1 name High; circle at 5 5 radius 3; loft through Low High ruled", "its first step is a loft"),
        ("bearings.ball designation 6204 detail full", "bodies"),
    ] {
        let mut a = app(lines);
        let file = std::env::temp_dir().join(format!("cadaster-no-part-{}.cadaster-part", std::process::id()));
        a.write_native("part", &file);
        assert!(a.note.starts_with('!') && a.note.contains(why) && a.note.contains("Nothing is written") && a.note.contains("save file"), "{}", a.note);
        assert!(!file.exists());
        a.run("ui file.save_part");
        assert!(a.note.starts_with('!') || a.asking.take().is_some(), "{}", a.note);
    }
    // a history that does not make the body
    let mut a = app(BOX);
    a.project.part_doc_mut().history_push("chamfer size 1 edge 4");
    let e = a.project.part_text(a.project.part).unwrap_err();
    assert!(e.contains("7 faces") && e.contains("and 6") && e.contains("Nothing is written"), "{e}");
    a.project.part_doc_mut().history_push("nonsense 3");
    let e = a.project.part_text(a.project.part).unwrap_err();
    assert!(e.contains("\"nonsense 3\" cannot be done again by itself"), "{e}");
}

#[test]
fn a_part_file_of_before_opens() {
    let file = std::env::temp_dir().join(format!("cadaster-old-part-{}.cadaster-part", std::process::id()));
    std::fs::write(&file, "# CADaster part Part.1: the commands that make it\nrect from 0 0 to 32 32\nextrude height 19.2\nchamfer size 1.2 chain on edge 4 edge 5\nmaterial \"Steel S235\"\n").unwrap();
    let mut a = app("");
    a.insert_part_file(&file, "Old.cadaster-part");
    let _ = std::fs::remove_file(&file);
    assert!(a.note.contains("inserted as a new part"), "{}", a.note);
    assert_eq!(body(&a, row(&a, "Old")).1, 8);
}

#[test]
fn a_height_above_zero_cuts_into_the_material() {
    // the box stands behind the plane XZ: its normal points away from it
    let make = |lines: &str| app(&format!("{BOX}; {lines}"));
    let sketch = "sketch xz; circle at 16 8 radius 5";
    let full = 32.0 * 32.0 * 19.2;
    let round = std::f64::consts::PI * 25.0;
    for line in ["extrude height 16 cut row Part.1", "extrude height 16 cut row Part.1 anywhere", "extrude height 16 cut anywhere", "extrude height -16 cut row Part.1 anywhere"] {
        let mut a = make(sketch);
        ok(&mut a, line);
        assert!((volume(&a, "Part.1") - full + 16.0 * round).abs() < 1e-6 * full, "{line}: {}", a.note);
        replays(&a);
        if line.contains("anywhere") {
            assert_eq!(a.project.last_step(), "extrude height -16 cut anywhere row \"Part.1\"");
        }
    }
    // the normal points into the box, on its face and from a distance: as ever
    for (origin, deep) in [("0 32 0", 16.0), ("0 40 0", 8.0)] {
        let mut a = make(&format!("sketch origin {origin} x_axis 1 0 0 y_axis 0 0 1 normal 0 -1 0; circle at 16 8 radius 5; extrude height 16 cut anywhere row Part.1"));
        assert!((volume(&a, "Part.1") - full + deep * round).abs() < 1e-6 * full, "{}", a.note);
        assert_eq!(a.project.last_step(), "extrude height 16 cut anywhere row \"Part.1\"");
        let e = { ok(&mut a, "undo"); no(&mut a, "extrude height -16 cut anywhere row Part.1") };
        assert!(e.contains("takes nothing away") && e.contains("against the normal of the sketch (0 -1 0)") && e.contains("height 16 goes the other way"), "{e}");
    }
    // material on both sides: a height above 0 goes along the normal, below 0 against it
    let mut a = make("sketch origin 0 0 9 normal 0 0 1; circle at 16 16 radius 5; extrude height 30 cut anywhere row Part.1");
    assert!((volume(&a, "Part.1") - full + 10.2 * round).abs() < 1e-6 * full, "{}", a.note);
    ok(&mut a, "undo; extrude height -30 cut anywhere row Part.1");
    assert!((volume(&a, "Part.1") - full + 9.0 * round).abs() < 1e-6 * full, "{}", a.note);
    // too short: it says which way it went and what helps
    let mut a = make("sketch origin 0 -10 0 x_axis 1 0 0 y_axis 0 0 1 normal 0 -1 0; circle at 16 8 radius 5");
    let e = no(&mut a, "extrude height 5 cut anywhere row Part.1");
    assert!(e.contains("against the normal") && e.contains("the side where the material is") && e.contains("larger height"), "{e}");
    ok(&mut a, "extrude height 15 cut anywhere row Part.1");
    assert!((volume(&a, "Part.1") - full + 5.0 * round).abs() < 1e-6 * full, "{}", a.note);
    // the form on a face: below 0 is refused, and says so
    let mut a = make(sketch);
    let e = no(&mut a, "extrude height -16 cut row Part.1");
    assert!(e.contains("height 16") && e.contains("anywhere"), "{e}");
    // an outline beside the material
    let mut a = make("sketch xz; circle at 100 8 radius 5");
    let e = no(&mut a, "extrude height 16 cut row Part.1 anywhere");
    assert!(e.contains("along the normal of the sketch (0 -1 0); height -16 goes the other way"), "{e}");
    // the numbers of a step that is there
    let mut a = make(&format!("{sketch}; extrude height 16 cut anywhere row Part.1; activate row Part.1; extrude height 8 cut anywhere"));
    assert!((volume(&a, "Part.1") - full + 8.0 * round).abs() < 1e-6 * full, "{}", a.note);
    ok(&mut a, "undo");
}

#[test]
fn a_tool_that_is_needed_stays() {
    let two = format!("{BOX}; {STUD}; rename row Part.2 to Stud; rename row Part.1 to Brick");
    let mut a = app(&format!("{two}; fuse row Brick with Stud"));
    let e = no(&mut a, "delete row Stud");
    assert!(e.contains("Stud.1 is the tool of the fuse of Brick.1: nothing is deleted") && e.contains("apply row \"Brick.1\"") && e.contains("combine row \"Brick.1\""), "{e}");
    // both together go, and so does the part alone; applied, the tool is free
    ok(&mut a, "delete row \"Stud.1\" \"Brick.1\"; undo; delete row Brick; undo; apply row Brick; delete row Stud");
    // the step is taken back
    let mut a = app(&format!("{two}; fuse row Brick with Stud; combine row Brick; delete row Stud"));
    replays(&a);
    ok(&mut a, "undo");
    for (word, by, step) in [("cut", "by", "the cut of"), ("common", "with", "the common of")] {
        let mut a = app(&format!("{two}; place row Stud dz -2; {word} row Brick {by} Stud"));
        assert!(no(&mut a, "delete row Stud").contains(step), "{}", a.note);
    }
    // in an array and in an assembly
    let mut a = app(&format!("{two}; array row Stud line count 2 dx 16 dy 0 dz 0; fuse row Brick with Array.1"));
    let e = no(&mut a, "delete row Array.1");
    assert!(e.contains("one of the 2 bodies of the tool of the fuse of Brick.1"), "{e}");
    ok(&mut a, "apply row Brick; delete row Array.1");
    let mut a = app(&format!("{two}; assembly name Set; move row Stud to Set; fuse row Brick with Set"));
    for l in ["delete row Set", "delete row Stud"] {
        assert!(no(&mut a, l).contains("the tool of the fuse of Brick.1"), "{}", a.note);
    }
    // a hole is taken away by deleting it, as ever
    let mut a = app(&format!("{BOX}; negative hole diameter 5 through at 16 16 19.2 normal 0 0 1 of Part.1; delete row \"Hole D5\""));
    assert_eq!(body(&a, row(&a, "Part.1")).1, 6);
    ok(&mut a, "undo");
}

#[test]
fn what_was_changed_is_active() {
    for (word, by) in [("cut", "by"), ("fuse", "with"), ("common", "with")] {
        for end in ["", " apply"] {
            let mut a = app(&format!("{BOX}; {STUD}; place row Part.2 dz -2"));
            assert_eq!(active(&a), "Part.2");
            ok(&mut a, &format!("{word} row Part.1 {by} Part.2{end}"));
            assert_eq!(active(&a), "Part.1", "{word}{end}");
            assert!(a.project.last_step().ends_with(" make_active"), "{}", &a.project.last_step()[..60]);
            replays(&a);
            ok(&mut a, "undo");
            assert_eq!(active(&a), "Part.2", "{word}{end}");
            // it is the active one already: no word more
            ok(&mut a, &format!("activate row Part.1; {word} row Part.1 {by} Part.2{end}"));
            assert!(active(&a) == "Part.1" && !a.project.last_step().contains("make_active"));
        }
    }
    // the button, and a click on a row selects it and leaves the active part as it is
    let mut a = app(&format!("{BOX}; {STUD}; array row Part.2 line count 2 dx 16 dy 0 dz 0"));
    (a.picks, a.picked) = (vec![row(&a, "Part.1"), row(&a, "Array.1")], Some(row(&a, "Array.1")));
    a.run("ui combine.fuse");
    assert!(active(&a) == "Part.1" && a.project.last_step().contains("make_active"), "{} {}", active(&a), a.note);
    replays(&a);
    ok(&mut a, "select row Part.2");
    assert_eq!(active(&a), "Part.1");
}

#[test]
fn made_names_have_a_comma_in_their_numbers() {
    let mut a = app(&format!("{BOX}; negative hole diameter 9.6 depth 4 at 16 16 19.2 normal 0 0 1 of Part.1; negative hole diameter 9.6 depth 4 at 8 8 0 normal 0 0 -1 of Part.1; negative hole diameter 5 depth 4 at 26 26 19.2 normal 0 0 1 of Part.1; \
        fasteners.stud size M8 length 12.5; pins.pin diameter 2.5 length 12.5; profiles.bar size \"IPE 100\" length 300.5; fasteners.bolt size M8 length 30"));
    for n in ["Hole D9,6.1", "Hole D9,6.2", "Hole D5.1", "Weld stud M8x12,5.1", "Pin 2,5x12,5.1", "IPE 100 x 300,5.1", "Bolt M8x30.1"] {
        let i = a.project.nodes.iter().position(|x| x.name == n).unwrap_or_else(|| panic!("{n}: {}", a.project.list()));
        assert_eq!(a.project.split(i).0, n.rsplit_once('.').unwrap().0);
    }
    replays(&a);
    // the name of before finds it, and an instance is called after it
    ok(&mut a, "place row \"Hole D9.6.2\" dx 1; instance row \"Pin 2,5x12,5.1\"");
    assert!(a.project.nodes.iter().any(|n| n.name == "Pin 2,5x12,5.1.1"), "{}", a.project.list());
    // another part in its place
    ok(&mut a, "replace row \"Weld stud M8x12,5.1\" with fasteners.stud size M8 length 16.5");
    assert!(a.project.nodes.iter().any(|n| n.name == "Weld stud M8x16,5.1") && a.project.last_step().ends_with(" comma_names"), "{}", a.project.list());
    ok(&mut a, "negative hole diameter 2.5 depth 4 at 4 26 19.2 normal 0 0 1 name Vent of Part.1");
    assert!(a.project.nodes.iter().any(|n| n.name == "Vent.1"), "{}", a.project.list());
    replays(&a);
    ok(&mut a, "undo; undo; undo; undo");
    replays(&a);
    // added to a project that has the same names
    let text = a.project_text();
    let dir = std::env::temp_dir().join(format!("cadaster-names-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("more.cdf"), text).unwrap();
    ok(&mut a, &format!("open file \"{}\"", dir.join("more.cdf").display()));
    let _ = std::fs::remove_dir_all(&dir);
    assert!(a.project.nodes.iter().any(|n| n.name == "Hole D9,6.3"), "{}", a.project.list());
    assert!(a.project.nodes.iter().all(|n| !n.name.contains("D9.6") && !n.name.contains("D9,6.1.")), "{}", a.project.list());
}

#[test]
fn a_project_of_before_opens_as_it_was() {
    // a cut with the old sign, a chamfer of the part that was active after a fuse, names with dots, a deleted tool
    let mut a = App::new(Settings::defaults());
    a.load(include_str!("old_faults.cdf")).unwrap();
    let r = |n: &str| a.project.nodes.iter().position(|x| x.name == n).unwrap_or_else(|| panic!("{n}: {}", a.project.list()));
    for (n, v, f) in [("Part.1", 17118.573, 12), ("Part.2", 256.937, 4), ("Hole D9.6.1", 361.911, 3), ("Weld stud M8x12.5.1", 717.097, 6)] {
        let b = body(&a, r(n));
        assert!((b.0 - v).abs() < 0.001 && b.1 == f, "{n}: {b:?}");
    }
    // (the active part was deleted at the end, and the last one is active then)
    assert_eq!(active(&a), "Weld stud M8x12.5.1");
    replays(&a);
}

#[test]
fn a_picture_and_a_measure_hold_what_an_assembly_holds() {
    let mut a = app(&format!("part name Wheel; {BOX}; assembly name Cart; move row Wheel to Cart; instance row Wheel; place row Wheel.1.1 dx 100; array row Wheel.1 line count 3 dx 0 dy 100 dz 0; activate root; assembly name Other; part name Far; sketch xy; rect from 500 0 to 510 10; extrude height 10; activate root; assembly name Empty"));
    let one = 32.0 * 32.0 * 19.2;
    let n = a.things_in(row(&a, "Cart")).unwrap().len();
    assert_eq!(n, 4, "{}", a.project.list());
    let said = ok(&mut a, "measure volume row Cart");
    assert!(said.contains(&format!("volume {:.3} mm3, the sum of 4 things", 4.0 * one)), "{said}");
    let said = ok(&mut a, "measure box row Cart");
    assert!(said.contains("box of Cart, 4 things: from 0 0 0 to 132 232 19.2"), "{said}");
    let said = ok(&mut a, "measure volume row Array.1");
    assert!(said.contains("the sum of 3 things"), "{said}");
    // a hidden one is not there, as in the files; one that is named twice counts once
    ok(&mut a, "hide row Wheel.1.1");
    assert!(ok(&mut a, "measure volume row Cart row Array.1").contains("the sum of 3 things"));
    ok(&mut a, "show row Wheel.1.1");
    let said = ok(&mut a, "measure volume row Far");
    assert!(said.contains("volume 1000.000 mm3") && !said.contains("thing"), "{said}");
    assert!(no(&mut a, "measure volume row Empty").contains("holds no body"));
    let dir = std::env::temp_dir().join(format!("cadaster-picture-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = |n: &str| dir.join(n).display().to_string();
    assert!(ok(&mut a, &format!("picture file \"{}\" row Cart size 200", file("a.png"))).contains(", 4 things,"), "{}", a.note);
    assert!(ok(&mut a, &format!("picture file \"{}\" row Array.1 size 200", file("b.png"))).contains(", 3 things,"), "{}", a.note);
    assert!(ok(&mut a, &format!("picture atlas file \"{}\" row Cart size 100", file("c.png"))).contains("1 part,"), "{}", a.note);
    let step = ok(&mut a, &format!("step file \"{}\" row Cart", file("a.step")));
    assert!(step.contains('4'), "{step}");
    let _ = std::fs::remove_dir_all(&dir);
}
