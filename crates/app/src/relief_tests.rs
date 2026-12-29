// a relief made of elements: up the wall of a turned body (array along wall), mirrored copies, one fuse with an array or an assembly, rows
// of many bodies in one file, everything shown in the window
use crate::app::App;
use crate::project::Kind;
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

/// the line is refused with all these words and changes nothing
#[track_caller]
fn refused(a: &mut App, line: &str, words: &[&str]) {
    let before = (a.project_text(), a.project.inner(), a.project.list());
    assert!(!a.run(line), "{line} went through: {}", a.note);
    words.iter().for_each(|w| assert!(a.note.contains(w), "{line}: no \"{w}\" in: {}", a.note));
    assert_eq!((a.project_text(), a.project.inner(), a.project.list()), before, "{line}");
}

fn row(a: &App, name: &str) -> usize {
    a.project.at_label(name).unwrap_or_else(|| panic!("no row {name}:\n{}", a.project.list()))
}

fn volume(a: &App, name: &str) -> f64 {
    a.project.placed[row(a, name)].as_ref().unwrap_or_else(|| panic!("{name} has no body")).volume
}

#[track_caller]
fn near(x: f64, y: f64, part: f64) {
    assert!((x - y).abs() < part * (1.0 + y.abs()), "{x} is not {y}");
}

/// X, Y, Z of a row in space, and where it stands
fn axes(a: &App, name: &str) -> [[f64; 3]; 4] {
    let (t, s) = a.project.pose_of(row(a, name));
    [[t[0][0], t[1][0], t[2][0]], [t[0][1], t[1][1], t[2][1]], [t[0][2], t[1][2], t[2][2]], s]
}

#[track_caller]
fn same(p: [f64; 3], q: [f64; 3]) {
    assert!((0..3).all(|i| (p[i] - q[i]).abs() < 1e-7), "{p:?} is not {q:?}");
}

/// the project written and read into a new program is the same project
#[track_caller]
fn opens_again(a: &App) {
    let mut b = App::new(Settings::defaults());
    b.set.put_quiet("names.number", "on_clash");
    b.load(&a.project_text()).unwrap();
    assert_eq!(b.project.list(), a.project.list(), "{}", b.note);
    assert_eq!(b.project.inner(), a.project.inner());
}

/// where the triangles of a body lie: their middle weighed by volume, and the volume
fn weighed(a: &App, name: &str) -> (f64, [f64; 3]) {
    let p = a.project.placed[row(a, name)].as_ref().unwrap();
    let (mut v, mut m) = (0.0, [0.0; 3]);
    for t in &p.triangles {
        let [x, y, z] = t.map(|i| p.points[i as usize]);
        let one = (x[0] * (y[1] * z[2] - y[2] * z[1]) - x[1] * (y[0] * z[2] - y[2] * z[0]) + x[2] * (y[0] * z[1] - y[1] * z[0])) / 6.0;
        v += one;
        (0..3).for_each(|k| m[k] += one * (x[k] + y[k] + z[k]) / 4.0);
    }
    (v, m.map(|x| x / v))
}

/// a solid pot whose wall leans outwards: radius 30 at the foot, 40 at the height of 60
const POT: &str = "part name Pot; sketch xz; poly points 0 0 30 0 40 60 0 60; revolve";
/// half a drop: a wedge on one side of the plane xz, 1.5 mm of its height below its zero point
const HALF: &str = "assembly name Pair; part name Half; sketch xy; poly points 1 0 9 0 4 3; extrude height 4; place row Half dz -1.5";

#[test]
fn a_relief_from_half_an_element_in_one_fuse() {
    let mut a = app(&format!("{POT}; activate root; {HALF}"));
    let (pot, half) = (volume(&a, "Pot.1"), volume(&a, "Half.1"));
    near(pot, PI * 60.0 / 3.0 * (900.0 + 1200.0 + 1600.0), 1e-9);
    near(half, 12.0 * 4.0, 1e-9);
    let said = ok(&mut a, "mirror plane xz row Half copy");
    assert!(said.contains("Half.2 is the mirror image of Half.1") && said.contains("does not reach it"), "{said}");
    near(volume(&a, "Half.2"), half, 1e-9);
    let ((_, m), (_, n)) = (weighed(&a, "Half.1"), weighed(&a, "Half.2"));
    same(n, [m[0], -m[1], m[2]]);

    // up the wall with no helper: 4 between a tenth and four fifths of its length, then 8 round
    let said = ok(&mut a, "array row Pair along wall of Pot count 4 from 0.1 to 0.8");
    assert!(said.contains("along the wall of Pot.1") && said.contains("orient normal, piece 1)"), "{said}");
    let long = 60.0f64.hypot(10.0);
    let (up, out) = ([10.0 / long, 0.0, 60.0 / long], [60.0 / long, 0.0, -10.0 / long]);
    for (k, name) in ["Pair.1", "Pair.1.1", "Pair.1.2", "Pair.1.3"].iter().enumerate() {
        let [x, _, z, p] = axes(&a, name);
        let far = (0.1 + 0.7 * k as f64 / 3.0) * long;
        same(x, up);
        same(z, out);
        same(p, [30.0 + up[0] * far, 0.0, up[2] * far]);
    }
    ok(&mut a, "array row Array.1 around axis z count 8");

    // how much of one element lies in the pot at each of the four heights (the wall is rounder at the foot), by one element alone
    let out_of_it: f64 = (0..4).map(|k| {
        let mut b = app(&format!("{POT}; activate root; {HALF}; array row Pair along wall of Pot count 1 from {}", 0.1 + 0.7 * k as f64 / 3.0));
        ok(&mut b, "common row Half with Pot");
        let sunk = volume(&b, "Half.1");
        assert!(sunk > 10.0 && sunk < half);
        half - sunk
    }).sum();

    let before = a.project_text();
    let said = ok(&mut a, "fuse row Pot with Array.2");
    assert!(said.contains("fused with the 64 bodies of Array.2") && said.contains("Array.2 stays an array and is hidden"), "{said}");
    near(volume(&a, "Pot.1"), pot + 16.0 * out_of_it, 1e-7);
    let d = a.project.doc_at(row(&a, "Pot.1")).unwrap();
    assert_eq!((d.body_count(), d.drill_problem.clone()), (1, None));
    assert_eq!(cadaster_kernel::separate(&d.part.as_ref().unwrap().solid).len(), 1);
    let list = a.project.list();
    assert!(list.contains("fused with \"Half.1\" and its 31 repeats; fused with \"Half.2\" and its 31 repeats (the 64 bodies of Array.2)"), "{list}");
    assert!(!a.project.visible(row(&a, "Half.1")) && a.project.nodes[row(&a, "Half.1")].shown);
    opens_again(&a);
    // one step back, and forth
    ok(&mut a, "undo");
    assert_eq!(a.project_text(), before);
    near(volume(&a, "Pot.1"), pot, 1e-9);
}

#[test]
fn the_wall_line_and_its_pieces() {
    const PEG: &str = "activate root; sketch xy; circle at 0 0 radius 1; extrude height 3; rename row Part.1 to Peg";
    // a belly of two arcs that run on into each other is one line: up from the foot, equal steps of its length
    let mut a = app(&format!("part name Pot; sketch xz; poly points 0 0 20 0 arc 24.142135623731 10 around 10 10 left arc 20 20 around 10 10 left points 0 20; revolve; {PEG}"));
    let said = ok(&mut a, "array row Peg along wall of Pot count 5");
    assert!(said.contains("piece 1"), "{said}");
    for (k, n) in ["Peg.1", "Peg.1.1", "Peg.1.2", "Peg.1.3", "Peg.1.4"].iter().enumerate() {
        let ((sin, cos), r) = (((k as f64 / 4.0 - 0.5) * PI / 2.0).sin_cos(), 200.0f64.sqrt());
        let [x, _, z, p] = axes(&a, n);
        same(p, [10.0 + r * cos, 0.0, 10.0 + r * sin]);
        same(z, [cos, 0.0, sin]);
        same(x, [-sin, 0.0, cos]);
    }
    // the other arc is the same line
    ok(&mut a, "array row Array.1 piece 2");
    same(axes(&a, "Peg.1.4")[3], [20.0, 0.0, 20.0]);
    // the first one moves all, each in its own direction
    ok(&mut a, "place row Peg dz -1");
    let z = axes(&a, "Peg.1")[2];
    assert!((z[2] + 0.5f64.sqrt()).abs() < 1e-7);
    // turned as it is; a part of the line
    ok(&mut a, "array row Array.1 orient keep from 0.25 to 0.75 count 3");
    same(axes(&a, "Peg.1.1")[2], [0.0, 0.0, 1.0]);
    opens_again(&a);
    refused(&mut a, "place row Array.1 dz 5", &["hangs on the wall of Pot.1"]);
    refused(&mut a, "delete row Pot", &["stands on"]);
    refused(&mut a, "array row Array.1 edge 3", &["stands on the wall line of Pot.1"]);
    refused(&mut a, "array row Array.1 piece 9", &["piece 9 is no line of the wall of Pot.1", "piece 0", "piece 1 or 2"]);
    // the part is moved: they follow
    ok(&mut a, "place row Pot dx 7");
    let own = 0.5f64.sqrt();
    same(axes(&a, "Peg.1.1")[3], [17.0 + 200.0f64.sqrt() - own, 0.0, 10.0 + own]);

    // corners: the wall is said, or the lines are listed
    let mut a = app(&format!("part name Cup; sketch xz; poly points 0 0 20 0 30 40 26 40 17 4 0 4; revolve; {PEG}"));
    refused(&mut a, "array row Peg along wall of Cup count 4", &["has corners", "piece 0 (from 0 0 to 20 0)", "piece 1 (from 20 0 to 30 40)", "piece 2 (from 26 40 to 30 40)", "piece 3 (from 17 4 to 26 40)"]);
    let said = ok(&mut a, "array row Peg along wall of Cup piece 3 count 2");
    assert!(said.contains("along the wall of Cup.1, piece 3"), "{said}");
    // the inner wall: out of the material is towards the axis
    let [x, _, z, p] = axes(&a, "Peg.1");
    same(p, [17.0, 0.0, 4.0]);
    let l = 36.0f64.hypot(9.0);
    same(x, [9.0 / l, 0.0, 36.0 / l]);
    same(z, [-36.0 / l, 0.0, 9.0 / l]);
    // the body changes under them (its outline itself is changed by no line today: a parameter runs all lines again): they follow
    same(axes(&a, "Peg.1.1")[3], [26.0, 0.0, 40.0]);
    ok(&mut a, "mirror plane xy row Cup");
    same(axes(&a, "Peg.1.1")[3], [26.0, 0.0, -40.0]);
    same(axes(&a, "Peg.1.1")[2], [-36.0 / l, 0.0, -9.0 / l]);
    ok(&mut a, "mirror off row Cup");
    ok(&mut a, "turn row Cup axis x angle 90");
    same(axes(&a, "Peg.1.1")[3], [26.0, -40.0, 0.0]);

    // what is no turned body, and words that do not go together
    let mut a = app(&format!("part name Block; rect from 0 0 to 60 40; extrude height 10; {PEG}"));
    refused(&mut a, "array row Peg along wall of Block count 4", &["Block.1 is no turned body (revolve)", "along edge"]);
    refused(&mut a, "array row Peg along edge 2 piece 1 of Block count 4", &["piece is a line of the wall"]);
    refused(&mut a, "array row Peg along wall edge 2 of Block count 4", &["give one of them"]);
    let mut a = app(&format!("part name Ring; sketch xz; circle at 20 0 radius 5; revolve; {PEG}"));
    refused(&mut a, "array row Peg along wall of Ring count 4", &["no line off its axis"]);
    // a mirrored body has its wall on the other side
    let mut a = app(&format!("part name Pot; sketch xz; poly points 0 0 30 0 40 60 0 60; revolve; mirror plane xy row Pot; {PEG}; array row Peg along wall of Pot count 2"));
    same(axes(&a, "Peg.1.1")[3], [40.0, 0.0, -60.0]);
    ok(&mut a, "undo");
}

/// a plate 60 x 40 x 10 and a pin D6 that begins 2 mm inside it
const PLATE: &str = "part name Plate; rect from 0 0 to 60 40; extrude height 10; activate root; sketch xy; circle at 10 10 radius 3; extrude height 12; rename row Part.1 to Pin; place row Pin dz 8";

#[test]
fn an_array_and_an_assembly_are_tools() {
    let (plate, base) = (24000.0, PI * 9.0);
    let mut a = app(&format!("{PLATE}; array row Pin line dx 20 count 3 line2 dy 20 count2 2"));
    let said = ok(&mut a, "fuse row Plate with Array.1");
    assert!(said.contains("fused with the 6 bodies of Array.1"), "{said}");
    near(volume(&a, "Plate.1"), plate + 6.0 * base * 10.0, 1e-9);
    // it follows: another count, and the first one moved
    ok(&mut a, "array row Array.1 count 2");
    near(volume(&a, "Plate.1"), plate + 4.0 * base * 10.0, 1e-9);
    refused(&mut a, "array row Array.1 count 4", &["member 4 (Pin.1.", "separate pieces"]);
    refused(&mut a, "fuse row Plate with Array.1", &["fused with Pin.1 already"]);
    opens_again(&a);
    ok(&mut a, "combine row Plate");
    near(volume(&a, "Plate.1"), plate, 1e-12);
    let said = ok(&mut a, "cut row Plate by Array.1");
    assert!(said.contains("cut by the 4 bodies of Array.1"), "{said}");
    near(volume(&a, "Plate.1"), plate - 4.0 * base * 2.0, 1e-9);
    ok(&mut a, "combine row Plate");
    // the tool by the name of the first one takes its repeats along, and says so
    let said = ok(&mut a, "fuse row Plate with Pin");
    assert!(said.contains("fused with Pin.1 and its 3 repeats"), "{said}");
    assert!(a.project.list().contains("fused with \"Pin.1\" and its 3 repeats (the 4 bodies of Array.1)"), "{}", a.project.list());

    // refused whole: one that hangs in the air, one that adds nothing, one that cuts nothing
    let mut a = app(&format!("{PLATE}; array row Pin line dx 20 count 4"));
    refused(&mut a, "fuse row Plate with Array.1", &["member 4 (Pin.1.3) cannot be joined", "Nothing is changed"]);
    refused(&mut a, "cut row Plate by Array.1", &["member 4 (Pin.1.3)", "Nothing is changed"]);
    refused(&mut a, "common row Plate with Array.1", &["member 4 (Pin.1.3)", "nothing in common"]);
    refused(&mut a, "fuse row Array.1 with Plate", &["part"]);
    ok(&mut a, "array row Array.1 count 3");
    refused(&mut a, "common row Plate with Array.1", &["do not hang together"]);
    let mut a = app(&format!("{PLATE}; place row Pin dz -10; array row Pin line dz 9 count 2; place row Pin dz 1"));
    let _ = a.run("list");
    ok(&mut a, "array row Array.1 dz 0 dx 20");
    let mut b = app("part name Plate; rect from 0 0 to 60 40; extrude height 10; activate root; sketch xy; circle at 10 10 radius 3; extrude height 4; rename row Part.1 to Pin; place row Pin dz 8; array row Pin line dx 20 dz -3 count 2");
    refused(&mut b, "fuse row Plate with Array.1", &["member 2 (Pin.1.1) would add nothing", "wholly inside"]);

    // an assembly: every part in it, with repeats; common with all of it together
    let mut a = app("part name Plate; rect from 0 0 to 60 40; extrude height 10; activate root; assembly name Pair; part name Bar; sketch xy; rect from 5 5 to 35 15; extrude height 20; activate row Pair; part name Rail; sketch xy; rect from 25 5 to 35 35; extrude height 20");
    let said = ok(&mut a, "common row Plate with Pair");
    assert!(said.contains("in common with the 2 bodies of Pair.1") && said.contains("stays an assembly"), "{said}");
    near(volume(&a, "Plate.1"), (300.0 + 200.0) * 10.0, 1e-9);
    assert!(a.project.list().contains("common with the 2 bodies of \"Pair.1\""), "{}", a.project.list());
    opens_again(&a);
    ok(&mut a, "place row Pair dz 4");
    near(volume(&a, "Plate.1"), 500.0 * 6.0, 1e-9);
    ok(&mut a, "undo");
    ok(&mut a, "undo");
    near(volume(&a, "Plate.1"), 24000.0, 1e-12);
    let said = ok(&mut a, "fuse row Plate with Pair");
    assert!(said.contains("the 2 bodies of Pair.1"), "{said}");
    near(volume(&a, "Plate.1"), 24000.0 + 500.0 * 10.0, 1e-9);
    refused(&mut a, "fuse row Bar with Pair", &["lies in Pair.1 itself"]);

    // applied: steps of the part, the tools are free
    for (word, v) in [("fuse row Plate with", 24000.0 + 5000.0), ("common row Plate with", 5000.0), ("cut row Plate by", 24000.0 - 5000.0)] {
        ok(&mut a, "combine row Plate");
        ok(&mut a, &format!("{word} Pair apply"));
        near(volume(&a, "Plate.1"), v, 1e-9);
        ok(&mut a, "place row Pair dz 50");
        near(volume(&a, "Plate.1"), v, 1e-9);
        opens_again(&a);
        ok(&mut a, "undo");
        ok(&mut a, "undo");
    }
    // the live ones become steps
    ok(&mut a, "common row Plate with Pair");
    ok(&mut a, "apply row Plate");
    ok(&mut a, "place row Pair dz 50");
    near(volume(&a, "Plate.1"), 5000.0, 1e-9);
}

#[test]
fn a_mirrored_copy_of_a_part_an_instance_and_an_assembly() {
    // a part that stands moved and turned: the image lies where the plane puts it
    let block = "part name A; poly points 0 0 30 0 0 20; extrude height 10; place row A dx 5 dy 7 dz 3; turn row A axis z angle 25; turn row A axis x angle 40";
    for (plane, k) in [("xy", 2), ("xz", 1), ("yz", 0)] {
        let mut a = app(block);
        ok(&mut a, &format!("mirror plane {plane} row A copy"));
        let ((v, m), (w, mut n)) = (weighed(&a, "A.1"), weighed(&a, "A.2"));
        near(v, 3000.0, 1e-9);
        near(w, v, 1e-9);
        n[k] = -n[k];
        same(m, n);
        // the image of the image is the thing itself
        ok(&mut a, &format!("mirror plane {plane} row A.2 copy"));
        same(weighed(&a, "A.3").1, m);
        opens_again(&a);
    }
    // no tie: the original changes, the copy stays; and one step back
    let mut a = app(block);
    let said = ok(&mut a, "mirror plane xz row A copy");
    assert!(said.contains("a later change of A.1 does not reach it"), "{said}");
    ok(&mut a, "undo");
    assert_eq!(a.project.nodes.iter().filter(|n| matches!(n.kind, Kind::Part(_))).count(), 1 + a.project.nodes.iter().filter(|n| matches!(&n.kind, Kind::Part(d) if d.free)).count());

    // an assembly: a part twice, an instance of a part outside, a cut by a tool in it
    let mut a = app("part name Out; poly points 0 0 6 0 0 4; extrude height 5; assembly name Set; part name Leg; poly points 0 0 30 0 0 20; extrude height 10; place row Leg dx 10 dy 5; activate row Set; part name Tool; rect from 12 6 to 16 9; extrude height 30; cut row Leg by Tool; instance row Leg; place row Leg.1.1 dx 40 dz 9; turn row Leg.1.1 axis y angle 30; instance row Out; move row Out.1.1 to Set; place row Out.1.1 dy 50 dx 3; turn row Set axis z angle 20; place row Set dy 3");
    let said = ok(&mut a, "mirror plane xz row Set copy");
    assert!(said.contains("Set.2 is the mirror image of Set.1") && said.contains("4 bodies in it"), "{said}");
    let top = row(&a, "Set.2");
    let new: Vec<String> = a.project.bodies_in(top).into_iter().map(|i| a.project.nodes[i].name.clone()).collect();
    let old: Vec<String> = a.project.bodies_in(row(&a, "Set.1")).into_iter().map(|i| a.project.nodes[i].name.clone()).collect();
    let mut seen: Vec<(f64, [f64; 3])> = new.iter().map(|n| weighed(&a, n)).collect();
    for o in &old {
        let (v, m) = weighed(&a, o);
        let k = seen.iter().position(|(w, n)| (v - w).abs() < 1e-6 && (m[0] - n[0]).abs() < 1e-7 && (m[1] + n[1]).abs() < 1e-7 && (m[2] - n[2]).abs() < 1e-7).unwrap_or_else(|| panic!("no image of {o} {v} {m:?} in {seen:?}"));
        seen.remove(k);
    }
    // what was one part twice is one mirrored part twice
    assert!(new.iter().any(|n| matches!(a.project.nodes[row(&a, n)].kind, Kind::Instance(_))), "{new:?}");
    opens_again(&a);

    let mut a = app(&format!("{PLATE}; negative row Pin of Plate"));
    refused(&mut a, "mirror plane xz row Plate copy", &["Plate.1 is changed by Pin.1", "apply row \"Plate.1\""]);
    ok(&mut a, "negative row Pin off");
    ok(&mut a, "array row Pin line dx 20 count 2");
    refused(&mut a, "mirror plane xz row Array.1 copy", &["Array.1 is an array", "row \"Pin.1\" copy"]);
    refused(&mut a, "mirror off row Pin copy", &["copy"]);
}

#[test]
fn rows_of_many_bodies_in_one_file_and_everything_in_the_window() {
    let dir = std::env::temp_dir().join(format!("cadaster-relief-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let (step, stl) = (dir.join("a.step"), dir.join("a.stl"));
    let mut a = app(&format!("{PLATE}; array row Pin line dx 20 count 3; assembly name Box; move row Array.1 to Box; move row Plate to Box; place row Box dx 100"));
    let middle = |f: &std::path::Path| {
        let b = std::fs::read(f).unwrap();
        let (mut v, mut m) = (0.0, [0.0; 3]);
        for t in b[84..].chunks_exact(50) {
            let p: Vec<f64> = t[12..48].chunks_exact(4).map(|x| f64::from(f32::from_le_bytes(x.try_into().unwrap()))).collect();
            let one = (p[0] * (p[4] * p[8] - p[5] * p[7]) - p[1] * (p[3] * p[8] - p[5] * p[6]) + p[2] * (p[3] * p[7] - p[4] * p[6])) / 6.0;
            v += one;
            (0..3).for_each(|k| m[k] += one * (p[k] + p[3 + k] + p[6 + k]) / 4.0);
        }
        (v, m.map(|x| x / v))
    };
    for (name, things, shapes, x) in [("Array.1", 3, 1, 130.0), ("Box.1", 4, 2, 130.0)] {
        a.script(&format!("step file {} row {name}; ", step.display())).unwrap();
        let words = format!("{things} things ({shapes} different shape{})", if shapes == 1 { "" } else { "s" });
        assert!(a.note.contains(&words), "{}", a.note);
        // read back: so many bodies, at their places in the project
        let read = cadaster_kernel::read_step(&std::fs::read(&step).unwrap()).unwrap();
        assert_eq!(read.solids.len(), things, "{name}");
        a.script(&format!("stl file {} row {name}", stl.display())).unwrap();
        let (v, m) = middle(&stl);
        let whole: f64 = a.project.bodies_in(row(&a, name)).iter().map(|&i| a.project.placed[i].as_ref().unwrap().volume).sum();
        assert!((v - whole).abs() < 0.01 * whole && (m[0] - x).abs() < 0.05, "{name}: {v} {whole} {m:?}");
        let mut b = App::new(Settings::defaults());
        assert!(b.run(&format!("step.open file \"{}\"", step.display())), "{}", b.note);
        let (mut w, mut c) = (0.0, 0.0);
        for i in 0..b.project.nodes.len() {
            if let (Kind::Part(_) | Kind::Instance(_), Some(p)) = (&b.project.nodes[i].kind, b.project.placed[i].as_ref()) {
                w += p.volume;
                c += p.volume * weighed(&b, &b.project.nodes[i].name).1[0];
            }
        }
        near(w, whole, 1e-6);
        assert!((c / w - x).abs() < 0.05, "{name}: {}", c / w);
    }
    a.script(&format!("stepall file {}", step.display())).unwrap();
    assert!(a.note.contains("4 things (2 different shapes)"), "{}", a.note);
    // a hidden array, a tool: named by hand it is written
    ok(&mut a, "cut row Plate by Array.1");
    a.script(&format!("step file {} row Array.1", step.display())).unwrap();
    assert!(a.note.contains("3 things"), "{}", a.note);
    a.script(&format!("stl file {} row Array.1", stl.display())).unwrap();
    assert!(!a.note.starts_with('!'), "{}", a.note);
    let _ = std::fs::remove_dir_all(dir);

    // the view: plain fit shows the active part, fit all what is shown
    let mut a = app("part name Near; rect from 0 0 to 10 10; extrude height 10; part name Far; rect from 190 0 to 200 10; extrude height 10");
    a.script("view fit").unwrap();
    same(a.view.middle, [195.0, 5.0, 5.0]);
    let zoom = a.view.zoom;
    a.script("view fit all").unwrap();
    same(a.view.middle, [100.0, 5.0, 5.0]);
    assert!(a.view.zoom < zoom / 5.0);
    a.script("hide row Far; view fit all").unwrap();
    same(a.view.middle, [5.0, 5.0, 5.0]);
    let _ = a.script("hide row Near; view fit all");
    assert!(a.note.contains("no body is shown"), "{}", a.note);
}

#[test]
fn the_new_words_as_commands() {
    // a script: the mirrored copy is what the command gives back, with the name it was given
    let mut a = app("part name A; rect from 5 5 to 20 15; extrude height 10");
    let mut said = vec![];
    a.run_commands("twin = row:mirror { row = \"A.1\", plane = \"xz\", copy = true, name = \"Left\" } row:place { row = twin, by = {0, 0, 5} }", &mut |a, l| a.run_typed(l), &mut |a, _| { said.push(a.note.clone()); !a.note.starts_with('!') });
    assert!(!said.iter().any(|s| s.starts_with('!')), "{said:?}");
    same(weighed(&a, "Left.1").1, [12.5, -10.0, 10.0]);
    for (new, old) in [
        ("array:along { row = \"Peg.1\", wall = true, piece = 1, of = \"Pot.1\", count = 5, cover = {0.1, 0.8} }", "array row \"Peg.1\" along wall piece 1 of Pot.1 count 5 from 0.1 to 0.8"),
        ("row:mirror { plane = \"xz\", row = \"A.1\", copy = true }", "mirror plane xz row \"A.1\" copy"),
        ("view:fit { all = true }", "view fit all"),
    ] {
        let p = crate::luaml::read_commands(new).unwrap();
        let crate::luaml::Piece::Command(c) = &p[0] else { panic!("{new}") };
        assert_eq!(crate::verbs::to_lines(c).unwrap_or_else(|f| panic!("{f}")), vec![old.to_string()]);
        assert_eq!(crate::verbs::command_of(old).unwrap().to_string(), new);
    }
    let bad = crate::luaml::read_commands("array:along { row = \"Peg.1\", count = 5 }").unwrap();
    let crate::luaml::Piece::Command(c) = &bad[0] else { panic!() };
    assert!(crate::verbs::to_lines(c).is_err());
}
