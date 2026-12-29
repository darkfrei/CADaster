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
        near(stl_volume(&out), want, 1.0);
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
    // a tool that is gone, as a file of before 0.0.112 may have it: the part is not what its line says any more
    let text = format!("{}\ndelete row \"Upper.1\"\n", app(SPLIT).project_text());
    let mut a = App::new(Settings::defaults());
    a.load(&text).unwrap();
    ok(&mut a, "set export.failed_cut refuse");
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
    // turned against each other they share a part of the face each (refused up to 0.0.75): two ends, twelve walls, twelve corners that stand over
    let mut a = app(&format!("{HEX}; extrude height 20 twist 30; sketch xy; {HEX}; extrude height 20 twist -30; turn row Part.2 axis z angle 40 center 0 0 0; place row Part.2 dz 20"));
    ok(&mut a, "fuse row Part.1 with Part.2");
    near(volume(&a, "Part.1"), hexagon(20.0) * 40.0, 1e-3);
    assert_eq!(doc(&a, "Part.1").part.as_ref().unwrap().solid.faces.len(), 26);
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

// ---------------------------------------------------------------- bodies that touch (0.0.76)

#[test]
fn bodies_that_touch_are_joined_and_cut() {
    // half a ring of round wire and a bar at its end: the end faces lie on each other (the refusal that kept an S hook in five pieces)
    let half = "sketch xz; circle at 10 0 radius 2; revolve; turn row Part.1 axis z angle 77; sketch origin 0 0 -3 normal 0 0 1; rect from -20 -20 to 20 0; extrude height 6; cut row Part.1 by Part.2; hide row Part.2";
    let a = app(&format!("{half}; sketch xz; circle at 10 0 radius 2; extrude height 5"));
    let (ring, bar) = (PI * PI * 40.0, PI * 20.0);
    near(volume(&a, "Part.1"), ring, 1e-6);
    // (the sketch plane xz looks along -y or +y: the bar is laid to the side where the cut half was)
    let c = app(&format!("{half}; sketch xz; circle at 10 0 radius 2; extrude height 5; place row Part.3 dy 5"));
    let mut joined = 0;
    for mut x in [a, c] {
        let _ = x.script("fuse row Part.1 with Part.3");
        joined += usize::from(!x.note.starts_with('!') && (volume(&x, "Part.1") - ring - bar).abs() < 1e-5);
    }
    assert_eq!(joined, 1);
    // a slot whose side is the side of the part, and one with a wall that only touches a round one
    let mut a = app("sketch xy; rect from 0 0 to 10 10; extrude height 10; sketch origin 0 0 6 normal 0 0 1; rect from 0 3 to 4 7; extrude height 6; cut row Part.1 by Part.2");
    near(volume(&a, "Part.1"), 936.0, 1e-9);
    assert_eq!(doc(&a, "Part.1").part.as_ref().unwrap().solid.faces.len(), 10);
    ok(&mut a, "sketch origin 0 0 6 normal 0 0 1; circle at 4 5 radius 2; extrude height 4; cut row Part.1 by Part.3");
    near(volume(&a, "Part.1"), 936.0 - PI * 2.0 * 4.0, 1e-9);
}

#[test]
fn bodies_joined_along_a_line_are_refused_in_words() {
    let mut a = app("sketch xy; rect from 0 0 to 20 20; extrude height 5; sketch origin 5 0 8 x_axis 0 1 0 y_axis 0 0 1 normal 1 0 0; circle at 10 0 radius 3; extrude height 10");
    let said = no(&mut a, "fuse row Part.1 with Part.2");
    assert!(said.contains("only along a line") && !said.contains("move one a little"), "{said}");
    // a cut by it takes nothing: said as for every tool that does not reach the part
    let _ = a.script("cut row Part.1 by Part.2");
    near(volume(&a, "Part.1"), 2000.0, 1e-9);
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

// ---------------------------------------------------------------- a pull does what its words say, or is refused (0.0.74)

/// 20 x 15 x 60 = 18000 mm3; its top is the face from -10 0 to 10 15
const COLUMN: &str = "sketch xy; rect from -10 0 to 10 15; extrude height 60";

fn column(sketch: &str) -> App {
    app(&format!("{COLUMN}; {sketch}"))
}

#[test]
fn a_plane_from_a_normal_alone_is_square_to_it() {
    // the found cases: 10 x 10 pulled 5 is 500 mm3, on the screen as in the file. (Before: the screen was skewed, corner
    // (0, 10, 5); its volume would have been 433)
    let mut a = app("sketch origin 0 0 5 normal 0 -0.5 0.8660254; rect from 0 0 to 10 10; extrude height 5");
    let p = doc(&a, "Part.1").part.as_ref().unwrap();
    let (s, c) = (0.5, 0.75f64.sqrt());
    for want in [[0.0, 0.0, 5.0], [10.0, 0.0, 5.0], [0.0, 10.0 * c, 5.0 + 10.0 * s], [10.0, 10.0 * c - 5.0 * s, 5.0 + 10.0 * s + 5.0 * c]] {
        assert!(p.points.iter().any(|q| (0..3).all(|k| (q[k] - want[k]).abs() < 1e-6)), "{want:?} is no corner");
    }
    let out = file("tilted.stl");
    ok(&mut a, &format!("stlall file {}", out.display()));
    near(stl_volume(&out), 500.0, 1e-3);
    let _ = std::fs::remove_file(out);
    // the rule, for every way to leave axes out: x cross y is the normal, all of length 1
    let v = |s: &str| -> Vec<f64> { s.split(' ').map(|x| x.parse().unwrap()).collect() };
    for (given, x, y, n) in [
        ("normal 0 -1 0", "1 0 0", "0 0 1", "0 -1 0"),
        ("normal 1 0 0", "0 1 0", "0 0 1", "1 0 0"),
        ("normal 0 0 -2", "1 0 0", "0 -1 0", "0 0 -1"),
        ("x_axis 0 1 0", "0 1 0", "-1 0 0", "0 0 1"),
        ("x_axis 0 0 1", "0 0 1", "1 0 0", "0 1 0"),
        ("y_axis 0 0 1", "-1 0 0", "0 0 1", "0 1 0"),
        ("x_axis 0 1 0 y_axis 0 0 1", "0 1 0", "0 0 1", "1 0 0"),
        ("y_axis 0 0 1 normal 0 -1 0", "1 0 0", "0 0 1", "0 -1 0"),
    ] {
        let a = app(&format!("sketch origin 1 2 3 {given}"));
        let f = a.project.doc().frame();
        for (got, want) in [(f.u, x), (f.v, y), (f.n, n)] {
            assert!(got.iter().zip(v(want)).all(|(a, b)| (a - b).abs() < 1e-12), "{given}: {f:?}");
        }
    }
}

#[test]
fn axes_that_are_not_square_are_refused_with_the_numbers() {
    let mut a = app(COLUMN);
    let said = no(&mut a, "sketch origin 0 0 5 x_axis 1 0 0 y_axis 0 1 0 normal 0 -0.5 0.8660254");
    assert!(said.contains("y_axis 0 1 0 and normal 0 -0.5 0.8660254 are not square") && said.contains("120.000 degrees"), "{said}");
    assert!(no(&mut a, "sketch cut origin 0 0 60 x_axis 1 0 0 y_axis 1 1 0").contains("45.000 degrees"));
    assert!(no(&mut a, "sketch origin 0 0 0 x_axis 1 0 0 y_axis 0 -1 0 normal 0 0 1").contains("left-handed"));
    assert!(no(&mut a, "sketch origin 0 0 0 normal 0 0 0").contains("no length"));
    // numbers with few places are squared up
    let b = app("sketch origin 0 0 0 x_axis 0.70711 0.70711 0 normal 0.40825 -0.40825 0.8165; rect from 0 0 to 10 10; extrude height 5");
    let f = doc(&b, "Sketch.1").frame();
    for (p, q, want) in [(f.u, f.v, 0.0), (f.u, f.n, 0.0), (f.v, f.n, 0.0), (f.u, f.u, 1.0), (f.v, f.v, 1.0), (f.n, f.n, 1.0)] {
        near((0..3).map(|k| p[k] * q[k]).sum(), want, 1e-12);
    }
    // a file from before that holds such a plane: that line is refused with the reason, what stands before it is there
    let old = format!("{}\nsketch origin 0 0 5 x_axis 1 0 0 y_axis 0 1 0 normal 0 -0.5 0.8660254\nrect from 0 0 to 10 10\nextrude height 5", COLUMN.replace("; ", "\n"));
    let mut c = App::new(Settings::defaults());
    c.read_project(&old).unwrap();
    near(volume(&c, "Part.1"), 18000.0, 1e-9);
    assert!(c.project.find("Part.2").is_err());
    let refused = c.project.refused_lines();
    assert!(refused[0].0.starts_with("sketch origin 0 0 5") && refused[0].1.contains("are not square"), "{refused:?}");
    // the lines of a log give the same planes again
    let text = b.project_text();
    let mut d = App::new(Settings::defaults());
    d.load(&text).unwrap();
    assert_eq!((d.project_text(), d.project.inner()), (text, b.project.inner()));
}

#[test]
fn a_pull_that_changes_nothing_is_refused() {
    for (sketch, pull) in [
        // beside the face, along its edge
        ("sketch cut on 1 face top; rect from 10 0 to 20 10", "extrude height 5 cut outline 1"),
        ("sketch cut on 1 face top; rect from 10 0 to 20 10", "extrude height 5 cut regions 1"),
        ("sketch cut on 1 face top; rect from 10 0 to 20 10", "extrude height 5 cut"),
        ("sketch add on 1 face top; rect from 10 0 to 20 10", "extrude height 5 add outline 1"),
        ("sketch add on 1 face top; rect from 10 0 to 20 10", "extrude height 5 add"),
        // clear of it
        ("sketch cut on 1 face top; rect from 30 0 to 40 10", "extrude height 5 cut outline 1"),
        ("sketch cut on 1 face top; rect from 30 0 to 40 10", "extrude height 5 cut"),
        ("sketch add on 1 face top; rect from 30 0 to 40 10", "extrude height 5 add"),
        // one of two does nothing
        ("sketch cut on 1 face top; rect from 0 5 to 5 10; rect from 30 0 to 40 10", "extrude height 5 cut"),
        ("sketch cut on 1 face top; rect from 0 5 to 5 10; rect from 10 0 to 20 10", "extrude height 5 cut outline 1 outline 2"),
        ("sketch cut on 1 face top; rect from 0 5 to 5 10; rect from 10 0 to 20 10", "extrude height 5 cut regions 1,2"),
        // the cone cut
        ("sketch cut on 1 face top; circle at 0 7 radius 40", "conecut angle 30"),
    ] {
        let mut a = column(sketch);
        let said = no(&mut a, pull);
        near(volume(&a, "Part.1"), 18000.0, 1e-9);
        if pull.contains("cut outline") || pull.contains("regions") {
            assert!(said.contains("takes nothing away"), "{sketch}: {said}");
        }
    }
    // material that is there already: a boss 5 high on the top, then the same place again on the old top
    let mut a = column("sketch add on 1 face top; rect from 0 5 to 5 10; extrude height 5 add; sketch add on 1 face top; rect from 0 5 to 5 10");
    let said = no(&mut a, "extrude height 3 add outline 1");
    assert!(said.contains("adds nothing") || said.contains("touch"), "{said}");
    near(volume(&a, "Part.1"), 18125.0, 1e-9);
    // a sheet
    let mut a = app("rect from 0 0 to 200 100; sheet.plate thickness 2; sketch cut on 1 face top; rect from 200 0 to 220 50");
    assert!(no(&mut a, "extrude height 2 cut outline 1").contains("takes nothing away"));
}

#[test]
fn a_file_with_a_pull_that_did_nothing_still_opens() {
    let old = format!("{COLUMN}; sketch cut on 1 face top; rect from 10 0 to 20 10; extrude height 5 cut outline line 0 inner holes; sketch cut on 1 face top; rect from 0 5 to 5 10; extrude height 5 cut").replace("; ", "\n");
    let mut a = App::new(Settings::defaults());
    a.load(&old).unwrap();
    near(volume(&a, "Part.1"), 18000.0 - 125.0, 1e-6);
    // the old step is no news for the lines that come now, also after a full file
    ok(&mut a, "sketch cut on 1 face top; rect from -8 5 to -3 10; extrude height 5 cut");
    near(volume(&a, "Part.1"), 18000.0 - 250.0, 1e-6);
    let full = file("idle.cdg");
    ok(&mut a, &format!("save file {}", full.display()));
    let mut b = App::new(Settings::defaults());
    b.open_any(&full);
    ok(&mut b, "material name Steel row Part.1; undo; color hex #c04020 row Part.1");
    near(volume(&b, "Part.1"), 18000.0 - 250.0, 1e-6);
    ok(&mut a, "undo");
    near(volume(&a, "Part.1"), 18000.0 - 125.0, 1e-6);
    let _ = std::fs::remove_file(full);
}

#[test]
fn an_outline_over_the_edge_of_its_face_has_one_answer() {
    // the part of a circle of radius 3 inside a line through its middle; a cone of 10 degrees narrows it to the floor
    let r1 = 3.0 - 5.0 * 10f64.to_radians().tan();
    let cone = PI * 5.0 / 3.0 * (9.0 + 3.0 * r1 + r1 * r1) / 2.0;
    // the triangle 5 16, -5 16, 0 5 below y = 15
    let triangle = 100.0 / 11.0 * 10.0 / 2.0;
    for (draw, pull, cut, add) in [
        ("rect from 5 5 to 20 10", "height 5", 125.0, 375.0),
        ("rect from 0 0 to 10 10", "height 5", 500.0, 500.0),
        ("circle at 10 5 radius 3", "height 5", PI * 4.5 * 5.0, PI * 9.0 * 5.0),
        ("circle at 10 5 radius 3", "height 5 angle 10", cone, cone * 2.0),
        ("poly points 5 16 -5 16 0 5", "height 58", triangle * 58.0, 55.0 * 58.0),
    ] {
        for (word, change) in [("cut", -cut), ("add", add)] {
            for named in ["", " outline 1"] {
                let mut a = column(&format!("sketch {word} on 1 face top; {draw}; extrude {pull} {word}{named}"));
                near(volume(&a, "Part.1"), 18000.0 + change, 1e-6);
                // the setting for those who want the old refusal; a file is not asked
                ok(&mut a, "undo; set sketch.over_edge refuse");
                let said = no(&mut a, &format!("extrude {pull} {word}{named}"));
                assert!(said.contains("touches an edge of the face or reaches over it"), "{said}");
            }
        }
    }
    // the same on a body of a STEP file
    let step = file("column.step");
    let mut a = app(COLUMN);
    ok(&mut a, &format!("step file {} row Part.1; new", step.display()).replace("; new", ""));
    let mut b = app(&format!("step.open file \"{}\" name Read", step.display()));
    ok(&mut b, "sketch cut origin 0 0 60 normal 0 0 1; rect from 5 5 to 20 10; extrude height 5 cut");
    near(volume(&b, "Read"), 17875.0, 1e-6);
    ok(&mut b, "undo; undo; rect from 10 0 to 20 10");
    assert!(no(&mut b, "extrude height 5 cut").contains("takes nothing away"));
    let _ = std::fs::remove_file(step);
    // a plane that holds no face of the part is still refused
    let mut a = column("sketch cut origin 0 0 30 normal 0 0 1; rect from 0 5 to 5 10");
    assert!(no(&mut a, "extrude height 5 cut").contains("does not lie on a flat face"));
}

#[test]
fn the_tools_are_not_exported_with_the_project() {
    let solids = |f: &std::path::Path| std::fs::read_to_string(f).unwrap().matches("MANIFOLD_SOLID_BREP(").count();
    let (step, stl) = (file("tools.step"), file("tools.stl"));
    // a plate 40 x 30 x 4 with a negative hole D5, and a block cut by a bar
    // (the tool of a hole is out of sight by itself now: here it stays shown, for the setting export.tools to have something to do)
    let mut a = app("set model.keep_tool on; rect from 0 0 to 40 30; extrude height 4; negative hole diameter 5 depth 10 at 20 15 4 normal 0 0 1 of Part.1");
    let plate = 40.0 * 30.0 * 4.0 - PI * 6.25 * 4.0;
    // (the body of the hole is a little longer than the hole: it goes past the face)
    let bar = volume(&a, "Hole D5.1");
    assert!(bar >= PI * 6.25 * 10.0);
    let both = format!("stepall file {}; stlall file {}", step.display(), stl.display());
    for setting in ["off", "on", "off"] {
        ok(&mut a, &format!("set export.tools {setting}; set stl.chord_mm 0.0005; {both}"));
        let hole = if setting == "on" { bar } else { 0.0 };
        assert_eq!(solids(&step), if setting == "on" { 2 } else { 1 });
        near(stl_volume(&stl), plate + hole, 0.1);
        assert_eq!(a.note.contains("left out") && a.note.contains("Hole D5.1"), setting == "off", "{}", a.note);
    }
    // on purpose it is written
    ok(&mut a, &format!("stl file {} row \"Hole D5.1\"", stl.display()));
    near(stl_volume(&stl), bar, 0.1);
    // the tool of a cut; with a material it is a part, and it is written
    let mut a = app(&format!("set model.keep_tool on; {COLUMN}; part name Bar; sketch xy; rect from 0 0 to 5 5; extrude height 80; cut row Part.1 by Bar.1; {both}"));
    near(stl_volume(&stl), 18000.0 - 1500.0, 1e-2);
    assert!(a.note.contains("left out") && a.note.contains("Bar.1"), "{}", a.note);
    ok(&mut a, &format!("material name Steel row Bar.1; {both}"));
    near(stl_volume(&stl), 18000.0 - 1500.0 + 2000.0, 1e-2);
    assert!(!a.note.contains("left out"), "{}", a.note);
    // nothing but tools: said, not an empty file
    ok(&mut a, "material off row Bar.1; hide row Part.1");
    assert!(a.script(&format!("stepall file {}", step.display())).unwrap_err().contains("left out"));
    let _ = (std::fs::remove_file(step), std::fs::remove_file(stl));
}
