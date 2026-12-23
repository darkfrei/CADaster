// The program combines bodies in the general way where the older booleans refuse, and no part is wrong without a word (0.0.71).
// Every volume is compared with a formula that is written here
use crate::app::App;
use crate::project::Kind;
use crate::settings::Settings;
use std::f64::consts::PI;

fn app(text: &str) -> App {
    let mut a = App::new(Settings::defaults());
    ok(&mut a, text);
    a
}
/// every line is taken
#[track_caller]
fn ok(a: &mut App, text: &str) -> String {
    for l in text.split(';').map(str::trim).filter(|l| !l.is_empty()) {
        a.script(l).unwrap();
        assert!(!a.note.starts_with('!'), "{l}: {}", a.note);
    }
    a.note.clone()
}
/// the line is refused and the model is as before
#[track_caller]
fn no(a: &mut App, line: &str) -> String {
    let (was, log) = (a.project.list(), a.project.recipe().len());
    let _ = a.script(line);
    assert!(a.note.starts_with('!'), "{line}: {}", a.note);
    assert_eq!((a.project.list(), a.project.recipe().len()), (was, log), "{line}");
    a.note.clone()
}
fn doc<'a>(a: &'a App, row: &str) -> &'a crate::doc::Doc {
    match &a.project.nodes[a.project.owner(a.project.find(row).unwrap())].kind {
        Kind::Part(d) => d,
        _ => panic!("{row} is no part"),
    }
}
fn volume(a: &App, row: &str) -> f64 {
    doc(a, row).part.as_ref().unwrap().volume
}
#[track_caller]
fn near(v: f64, want: f64, tol: f64) {
    assert!((v - want).abs() < tol, "{v} is not {want}");
}
/// the volume of the triangles of an STL file
fn stl_volume(file: &std::path::Path) -> f64 {
    let b = std::fs::read(file).unwrap();
    b[84..].chunks(50).map(|t| {
        let n = |k: usize| f64::from(f32::from_le_bytes([t[12 + 4 * k], t[13 + 4 * k], t[14 + 4 * k], t[15 + 4 * k]]));
        let p: Vec<f64> = (0..9).map(n).collect();
        (p[0] * (p[4] * p[8] - p[5] * p[7]) - p[1] * (p[3] * p[8] - p[5] * p[6]) + p[2] * (p[3] * p[7] - p[4] * p[6])) / 6.0
    }).sum()
}
fn file(name: &str) -> std::path::PathBuf {
    std::env::temp_dir().join(format!("cadaster-{}-{name}", std::process::id()))
}

// a block 40 x 30 x 30 whose upper half is cut away by a plate
const SPLIT: &str = "part name House; rect from -20 -15 to 20 15; extrude height 30; part name Upper; sketch xy; rect from -50 -50 to 50 50; extrude height 40; place row Upper dz 15; cut row House by Upper";
const DOWEL: &str = "pins.dowel diameter 3 length 12 name Dowel; place row Dowel dx 15 dy 11 dz 9";

#[test]
fn a_dowel_across_a_split_leaves_a_hole_and_no_peg() {
    let want = 40.0 * 30.0 * 15.0 - PI * 1.5 * 1.5 * 6.0;
    let out = file("half.stl");
    // the pin after the split, and the pin before it
    let (block, cut) = SPLIT.split_once("; cut").unwrap();
    for lines in [format!("{SPLIT}; {DOWEL}"), format!("{block}; {DOWEL}; cut{cut}")] {
        let mut a = App::new(Settings::defaults());
        a.script(&lines).unwrap();
        near(volume(&a, "House"), want, 1e-6);
        // the plate is a cutting tool: no fastener drills it
        near(volume(&a, "Upper"), 100.0 * 100.0 * 40.0, 1e-6);
        assert!(a.project.list().contains("a cutting tool: not drilled by fasteners"));
        assert_eq!(doc(&a, "House").drill_problem, None);
        ok(&mut a, &format!("stl file {} row House", out.display()));
        // (its round hole has corners: a little less is taken; the peg would be 85 mm3)
        near(stl_volume(&out), want, 0.5);
        ok(&mut a, "undo");
    }
    let _ = std::fs::remove_file(out);
}

#[test]
fn a_part_takes_its_negative_bodies_along() {
    let want = 1000.0 - PI * 4.0 * 10.0;
    let one = "rect from 0 0 to 10 10; extrude height 10; negative hole diameter 4 depth 11 at 5 5 10";
    let mut a = app(one);
    near(volume(&a, "Part.1"), want, 1e-9);
    ok(&mut a, "place row Part.1 dx 50");
    near(volume(&a, "Part.1"), want, 1e-9);
    assert_eq!(a.project.nodes[a.project.find("Hole D4").unwrap()].shift, [50.0, 0.0, 0.0]);
    assert!(a.project.recipe().last().unwrap().ends_with(" with_negatives"));
    ok(&mut a, "turn row Part.1 axis x angle 90 center 0 0 0; place row Part.1 dy 7");
    near(volume(&a, "Part.1"), want, 1e-6);
    // both in one line, as it had to be written before: once and not twice
    ok(&mut a, "place row Part.1 \"Hole D4\" dz 5");
    near(volume(&a, "Part.1"), want, 1e-6);
    // the hole itself is moved in the part
    ok(&mut a, "place row \"Hole D4\" dx 1");
    near(volume(&a, "Part.1"), want, 1e-6);
    let list = a.project.list();
    // undo and a file give the same
    ok(&mut a, "place row Part.1 dx 3; undo");
    assert_eq!(a.project.list(), list);
    let mut b = App::new(Settings::defaults());
    b.load(&a.project.recipe().join("\n")).unwrap();
    near(volume(&b, "Part.1"), want, 1e-6);
    // a file from before 0.0.71 moves both by itself: the hole does not go twice
    let mut b = App::new(Settings::defaults());
    b.load(&format!("{}\nplace row \"Part.1\" dx 50\nplace row \"Hole D4.1\" dx 50", one.replace("; ", "\n").replace("5 5 10", "5 5 10 of \"Part.1\" normal 0 0 1"))).unwrap();
    near(volume(&b, "Part.1"), want, 1e-9);
    // the switch
    let mut a = app(&format!("{one}; set negative.follow off; place row Part.1 dx 50"));
    near(volume(&a, "Part.1"), 1000.0, 1e-9);
    // the part is said to be less a body that is not there any more: such a part is not written
    assert!(a.project.list().contains("NOT cut: Hole D4.1 cuts nothing out of it"), "{}", a.project.list());
    ok(&mut a, "set export.failed_cut refuse");
    assert!(a.script("stl file /nowhere/a.stl row Part.1").unwrap_err().contains("NOT cut as it should be"));
    ok(&mut a, "place row \"Hole D4\" dx 50");
    near(volume(&a, "Part.1"), want, 1e-9);
}

#[test]
fn an_array_of_holes_follows_and_a_shared_hole_is_said() {
    let mut a = app("rect from 0 0 to 60 10; extrude height 5; negative hole diameter 4 depth 6 at 5 5 5; array row \"Hole D4\" line dx 10 count 5");
    let want = 60.0 * 10.0 * 5.0 - 5.0 * PI * 4.0 * 5.0;
    near(volume(&a, "Part.1"), want, 1e-6);
    let said = ok(&mut a, "place row Part.1 dy 40");
    assert!(said.contains("with its negative body: Array.1"), "{said}");
    near(volume(&a, "Part.1"), want, 1e-6);
    // one hole through two plates, and only one of them is moved
    let mut a = app("rect from 0 0 to 10 10; extrude height 5; sketch xy; rect from 0 0 to 10 10; extrude height 5; place row Part.2 dz 5; negative hole diameter 4 depth 12 at 5 5 11 of Part.1; negative row \"Hole D4\" of Part.2");
    let said = ok(&mut a, "place row Part.2 dx 30");
    assert!(said.contains("stays where it is: it cuts Part.1 and Part.2"), "{said}");
    near(volume(&a, "Part.1"), 500.0 - PI * 20.0, 1e-6);
    assert!(doc(&a, "Part.2").drill_problem.as_ref().unwrap().contains("Hole D4.1 cuts nothing"));
    // a file from before 0.0.71 with a cut that did nothing opens, and the list says it
    let mut b = App::new(Settings::defaults());
    b.load("rect from 0 0 to 10 10\nextrude height 10\nsketch xy\nrect from 50 0 to 60 10\nextrude height 10\ncut row \"Part.1\" by \"Part.2\"").unwrap();
    assert!(b.project.list().contains("NOT cut: Part.2 cuts nothing out of it"), "{}", b.project.list());
}

const HEX: &str = "ngon at 0 0 sides 6 across 20";
// a hexagon of this width across the flats
fn hexagon(across: f64) -> f64 {
    across * across * 3f64.sqrt() / 2.0
}

#[test]
fn common_of_twisted_bodies_is_what_they_share_or_refused() {
    // a wide twisted plate from z 5 to 15 around a twisted bar
    let mut a = app(&format!("{HEX}; extrude height 20 twist 30; sketch xy; ngon at 0 0 sides 6 across 60; extrude height 10 twist 25; place row Part.2 dx 5 dz 5; common row Part.1 with Part.2"));
    near(volume(&a, "Part.1"), hexagon(20.0) * 10.0, 1e-3);
    // what lies wholly in the other one: the whole volume, and it is said that it is the whole
    let said = ok(&mut app("rect from 0 0 to 10 10; extrude height 10; sketch xy; rect from -5 -5 to 20 20; extrude height 20; place row Part.2 dz -5"), "common row Part.1 with Part.2");
    assert!(said.contains("1000.000 mm3") && said.contains("the whole of it"), "{said}");
    // two that have nothing in common
    ok(&mut a, "combine row Part.1; place row Part.2 dx 200");
    assert!(no(&mut a, "common row Part.1 with Part.2").contains("nothing would be left"));
}

#[test]
fn a_cut_or_fuse_that_changes_nothing_is_refused() {
    let mut a = app("rect from 0 0 to 10 10; extrude height 10; sketch xy; rect from 50 0 to 60 10; extrude height 10; sketch xy; rect from 1 1 to 3 3; extrude height 5; place row Part.3 dz 1");
    assert!(no(&mut a, "cut row Part.1 by Part.2").contains("nothing is cut: there is no material of Part.1 where Part.2 stands"));
    no(&mut a, "fuse row Part.1 with Part.2");
    assert!(no(&mut a, "fuse row Part.1 with Part.3").contains("nothing is joined"));
    assert!(no(&mut a, "negative row Part.2 of Part.1").contains("would cut nothing"));
}

#[test]
fn a_part_with_a_failed_cut_is_written_with_a_warning_or_refused() {
    let out = file("failed.stl");
    let step = file("failed.step");
    // a pin that lies wholly inside the block: a closed hollow is not cut
    let mut a = App::new(Settings::defaults());
    a.script("rect from 0 0 to 30 30; extrude height 30; pins.dowel diameter 3 length 12 name Dowel; place row Dowel dx 15 dy 15 dz 9").unwrap();
    assert!(doc(&a, "Part.1").drill_problem.is_some());
    // the default: written, and the answer names the part
    ok(&mut a, &format!("stl file {} row Part.1", out.display()));
    assert!(out.exists() && a.note.contains("! Part.1 is NOT cut as it should be"), "{}", a.note);
    std::fs::remove_file(&out).unwrap();
    ok(&mut a, &format!("stepall file {}", step.display()));
    assert!(step.exists() && a.note.contains("! Part.1 is NOT cut as it should be"), "{}", a.note);
    std::fs::remove_file(&step).unwrap();
    ok(&mut a, "set export.failed_cut refuse");
    for line in [format!("stl file {} row Part.1", out.display()), format!("stlall file {}", out.display()), format!("step file {} row Part.1", step.display()), format!("stepall file {}", step.display())] {
        let e = a.script(&line).unwrap_err();
        assert!(e.contains("Part.1 is NOT cut as it should be") && e.contains("anyway"), "{e}");
        assert!(!out.exists() && !step.exists());
        a.script(&format!("{line} anyway")).unwrap();
        let f = if line.starts_with("stl") { &out } else { &step };
        assert!(f.exists(), "{line}");
        std::fs::remove_file(f).unwrap();
    }
    // the pin alone is whole
    ok(&mut a, &format!("stl file {} row Dowel", out.display()));
    // the switch
    ok(&mut a, &format!("set export.failed_cut warn; stl file {} row Part.1", out.display()));
    assert!(a.note.contains("NOT cut"), "{}", a.note);
    // a tool that is gone: the part is not what its line says any more
    let mut a = app(&format!("{SPLIT}; set export.failed_cut refuse; delete row Upper"));
    assert!(a.script(&format!("stl file {} row House", out.display())).unwrap_err().contains("is gone"));
    let _ = std::fs::remove_file(out);
}

#[test]
fn a_twisted_gear_body_gets_a_shaft_hole_and_two_halves_are_joined() {
    // a hole beside the axis goes through both flat ends and touches no wall
    let mut a = app(&format!("{HEX}; extrude height 20 twist 30; negative hole diameter 6 depth 22 at 2 0 21"));
    near(volume(&a, "Part.1"), (hexagon(20.0) - PI * 9.0) * 20.0, 1e-3);
    // the halves of an arrow gear stand on each other with one whole face
    ok(&mut a, &format!("sketch xy; {HEX}; extrude height 20 twist -30; turn row Part.2 axis z angle 30 center 0 0 0; place row Part.2 dz 20; negative row \"Hole D6\" off; fuse row Part.1 with Part.2"));
    near(volume(&a, "Part.1"), hexagon(20.0) * 40.0, 1e-3);
    ok(&mut a, "negative hole diameter 6 depth 45 at 0 0 41 of Part.1");
    near(volume(&a, "Part.1"), (hexagon(20.0) - PI * 9.0) * 40.0, 1e-3);
    // turned against each other the two only touch: refused, with the reason
    let mut a = app(&format!("{HEX}; extrude height 20 twist 30; sketch xy; {HEX}; extrude height 20 twist -30; turn row Part.2 axis z angle 40 center 0 0 0; place row Part.2 dz 20"));
    assert!(no(&mut a, "fuse row Part.1 with Part.2").contains("touch"), "{}", a.note);
}

// what a round hole of radius r, square to the axis, takes from the wall between two cylinders (Simpson over its width)
fn through_wall(outer: f64, inner: f64, r: f64) -> f64 {
    let n = 4000;
    // y = r sin t
    let f = |t: f64| {
        let (y, w) = (r * t.sin(), 2.0 * (r * t.cos()).powi(2));
        ((outer * outer - y * y).sqrt() - (inner * inner - y * y).sqrt()) * w
    };
    let h = PI / f64::from(n);
    (0..=n).map(|k| f(-PI / 2.0 + f64::from(k) * h) * if k == 0 || k == n { 1.0 } else if k % 2 == 1 { 4.0 } else { 2.0 }).sum::<f64>() * h / 3.0
}

#[test]
fn a_hole_goes_through_the_wall_of_a_vase() {
    let mut a = app("vase.make section circle radius 40 height 100 wall 2 floor 2 name V");
    let whole = volume(&a, "V");
    let one = through_wall(40.0, 38.0, 2.5);
    ok(&mut a, "negative hole diameter 5 depth 12 at 48 0 50 normal 1 0 0");
    near(whole - volume(&a, "V"), one, 1e-3);
    ok(&mut a, "array row \"Hole D5\" around axis z count 8");
    near(whole - volume(&a, "V"), 8.0 * one, 8e-3);
    ok(&mut a, "place row V dx 100");
    near(whole - volume(&a, "V"), 8.0 * one, 8e-3);
    // a member that does not reach the wall
    assert!(no(&mut a, "negative hole diameter 5 depth 2 at 200 0 50 normal 1 0 0 of V").contains("would cut nothing"), "{}", a.note);
    // the pin of a library goes through the wall as well
    let mut a = app("vase.make section circle radius 40 height 100 wall 2 floor 2 name V; pins.dowel diameter 3 length 12 name D; turn row D axis y angle 90 center 0 0 0; place row D dx 33 dz 50");
    near(whole - volume(&a, "V"), through_wall(40.0, 38.0, 1.5), 1e-3);
    assert_eq!(doc(&a, "V").part.as_ref().unwrap().holes, 1);
    // and through a twisted wall
    ok(&mut a, &format!("{HEX}; extrude height 20 twist 30; place row D dx -33 dz -40"));
    let d = doc(&a, "Part.1");
    assert_eq!((d.drill_problem.clone(), d.part.as_ref().unwrap().holes), (None, 1));
    // from the axis to the flat, which lies between 10 mm and 11.547 mm away
    let gone = hexagon(20.0) * 20.0 - volume(&a, "Part.1");
    assert!(gone > PI * 2.25 * 9.9 && gone < PI * 2.25 * 11.6, "{gone}");
}

// ---------------------------------------------------------------- how much is done per command (0.0.74)

/// [bodies made, general booleans, older booleans, results checked, spline faces followed, spline faces filled]
fn done() -> [usize; 6] {
    let [general, older, checks] = crate::combining::WORK.with(|w| w.get());
    let [followed, filled, _] = cadaster_kernel::face_work().map(|n| n as usize);
    [crate::doc::REBUILDS.with(|n| n.get()), general, older, checks, followed, filled]
}
fn since(a: &mut App, line: &str) -> [usize; 6] {
    let was = done();
    ok(a, line);
    let now = done();
    std::array::from_fn(|k| now[k] - was[k])
}

/// calls are counted, not seconds: a command that cuts a vase makes it once, combines once, checks once, and only the
/// faces the cut touches are followed and filled again
#[test]
fn a_cut_of_a_vase_and_of_its_array_does_no_work_twice() {
    cadaster_kernel::forget_faces();
    // eight ribs: many faces, of which a hole touches few
    let mut a = app("vase.make section star 8 radius 34 inner 29 radius_at 0 26 45 34 90 20 120 28 wall 2 floor 2 name V");
    let walls = doc(&a, "V").part.as_ref().unwrap().solid.faces.iter().filter(|f| matches!(f.surface, cadaster_kernel::Surface::Spline(_))).count();
    assert!(walls >= 2);
    let hole = since(&mut a, "negative hole diameter 5 depth 14 at 42 0 45 normal 1 0 0 of V");
    // the hole alone a millimetre higher: the vase is made once more, from the faces that are kept
    let one = since(&mut a, r#"place row "Hole D5" dz 1"#);
    let ring = since(&mut a, r#"array row "Hole D5" around axis z at 0 0 0 count 4"#);
    let up = since(&mut a, r#"place row "Hole D5" dz 1"#);
    println!("{walls} spline faces; hole {hole:?}, moved {one:?}, array {ring:?}, moved {up:?}");
    // the tool and the vase; one boolean, checked once, the older one is not asked
    assert_eq!(hole[..4], [2, 1, 0, 1], "negative hole");
    assert_eq!(ring[1..4], [1, 0, 1], "array: one cut by four tools, not four cuts");
    assert_eq!(up[..4], [1, 1, 0, 1], "place");
    assert!(ring[0] <= 2, "array: the vase is made {} times", ring[0]);
    // moving one hole follows and fills only the faces it touches, not every face at every chord
    assert!(one[..4] == [1, 1, 0, 1] && one[4] <= walls / 2 && one[5] <= walls / 2, "one hole moved: {one:?} with {walls} spline faces");
    assert!(up[4] <= walls + 4 && up[5] <= 2 * walls, "four holes moved: {up:?} with {walls} spline faces");
}
