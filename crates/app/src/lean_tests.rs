// `extrude ... lean_line / reach_line / lean_circle / reach_circle`: the words, what the step keeps, new, add and cut, regions,
// and the joint with the same dovetail in front and behind (dovetail-report.md). The window: app_lean.rs
use crate::app::App;
use crate::settings::Settings;
use std::f64::consts::PI;

fn app(script: &str) -> App {
    let mut a = App::new(Settings::defaults());
    a.script(&format!("size 1000 700; {script}")).unwrap();
    a
}

fn vol(a: &App) -> f64 {
    a.part_doc().part.as_ref().map_or(0.0, |p| p.volume)
}

fn faces(a: &App) -> usize {
    a.part_doc().part.as_ref().map_or(0, |p| p.faces)
}

fn near(a: f64, b: f64) {
    assert!((a - b).abs() <= 1e-6 * (1.0 + b.abs()), "{a} is not {b}");
}

fn refused(a: &mut App, line: &str, words: &str) {
    let (before, log) = (vol(a), a.project.recipe().len());
    a.script(line).unwrap();
    assert!(a.note.starts_with('!') && a.note.contains(words), "{line}: {}", a.note);
    assert!(a.project.recipe().len() == log && vol(a) == before, "{line} changed something");
}

fn deg(v: f64) -> f64 {
    v.to_radians().tan()
}

#[test]
fn the_words_in_any_order_and_what_the_log_keeps() {
    let all = ["extrude height 10 lean_line 0 45", "extrude lean_line 0 45 height 10", "extrude reach_line 0 10 height 10", "extrude height 10 angle 45 lean_line 1 0 2 0 3 0"];
    for line in all {
        let a = app(&format!("rect from 0 0 to 20 20; {line}"));
        near(vol(&a), 3000.0);
        assert_eq!(faces(&a), 6);
    }
    let mut a = app("rect from 0 0 to 20 20; extrude lean_line 3 -10 0 5 height 10 reach_line 1 2");
    assert_eq!(a.project.recipe().last().unwrap(), "extrude height 10 lean_line 3 -10 0 5 reach_line 1 2");
    // the walls that lean are named like any other wall
    a.script("fillet radius 1 between 1 side 0 1 side 1").unwrap();
    assert!(!a.note.starts_with('!'), "{}", a.note);
    // to the other side of the sketch: the same body, looking down
    let b = app("rect from 0 0 to 20 20; extrude height -10 lean_line 0 45");
    near(vol(&b), 3000.0);
    let low = b.part_doc().part.as_ref().unwrap().points.iter().filter(|p| p[2] < -9.0).map(|p| p[1]).fold(f64::MAX, f64::min);
    near(low, 10.0);
}

#[test]
fn a_step_keeps_its_leans_and_is_changed_later() {
    let mut a = app("part name P; rect from 0 0 to 40 40; extrude height 10; sketch add on 1; rect from 10 10 to 30 30; extrude height 8 add lean_line 0 30 2 -10; sketch cut on 1; rect from 2 2 to 8 38; extrude height 5 cut reach_line 1 3");
    let boss = 8.0 * 400.0 - 20.0 * (deg(30.0) - deg(10.0)) * 32.0;
    let cut = 5.0 * 216.0 - 36.0 * 3.0 * 2.5;
    near(vol(&a), 16000.0 + boss - cut);
    a.script("undo").unwrap();
    near(vol(&a), 16000.0 + boss);
    a.script("activate row P; edit sketch 2; extrude height 8 add lean_line 0 45").unwrap();
    near(vol(&a), 16000.0 + 3200.0 - 20.0 * 32.0);
    assert!(a.note.contains("no longer said, so gone: line 2 leans -10 deg"), "{}", a.note);
    a.script("undo").unwrap();
    near(vol(&a), 16000.0 + boss);
    // the whole project from its lines
    let lines = a.project.recipe().join("; ");
    near(vol(&app(&lines)), 16000.0 + boss);
    // a pull that ends in a ridge has no top to sketch on
    let mut a = app("rect from 0 0 to 40 20; extrude height 25 lean_line 0 45 2 45");
    near(vol(&a), 4000.0);
    assert!(a.note.contains("the sides meet at height 10, below the 25 asked for"), "{}", a.note);
    a.script("sketch add on 1 face top").unwrap();
    assert!(a.note.starts_with('!') && a.note.contains("no such flat face"), "{}", a.note);
}

#[test]
fn holes_circles_regions_and_a_body_of_the_general_way() {
    // a hole gets wider where the material gets narrower, as with `angle`
    let a = app("rect from 0 0 to 40 30; circle at 20 15 radius 5; extrude height 10 lean_line 0 20 lean_circle 0 10");
    let k = deg(10.0);
    let hole = PI / 3.0 * ((5.0 + 10.0 * k).powi(3) - 125.0) / k;
    near(vol(&a), 12000.0 - 40.0 * deg(20.0) * 50.0 - hole);
    // the same on a face, cut and added
    let base = "part name P; rect from -30 -30 to 30 30; extrude height 20; sketch cut on 1; rect from 0 0 to 20 15";
    let a = app(&format!("{base}; extrude height 10 cut lean_line 0 20"));
    near(vol(&a), 72000.0 - (3000.0 - 20.0 * deg(20.0) * 50.0));
    // a piece of a circle: a line and an arc that lean differently meet in a hyperbola
    let a = app("circle at 0 0 radius 10; chain points 8 -20 8 20; extrude height 3 regions at -1 0 lean_line 0 10 lean_circle 0 35");
    let area = |z: f64| {
        let (r, c) = (10.0 - deg(35.0) * z, 8.0 - deg(10.0) * z);
        r * r * (PI - (c / r).acos()) + c * (r * r - c * c).sqrt()
    };
    let n = 20000;
    near(vol(&a), (0..n).map(|i| area(3.0 * (f64::from(i) + 0.5) / f64::from(n))).sum::<f64>() * 3.0 / f64::from(n));
    assert_eq!(faces(&a), 4);
    let p = a.part_doc().part.as_ref().unwrap();
    assert!(p.triangles.len() > 20 && p.read.as_ref().is_none_or(|r| r.boxed.is_none()), "drawn as itself");
    // rounded corners lean with their lines (`angle` alone still refuses arcs)
    let mut a = app("poly points 5 0 30 0 30 20 0 20 0 5 arc 5 0 around 5 5; list");
    let sides = a.doc().line_count();
    let same: String = (0..sides).map(|i| format!(" {i} 15")).collect();
    a.script(&format!("extrude height 4 lean_line{same}")).unwrap();
    let f = |z: f64| {
        let d = deg(15.0) * z;
        (30.0 - 2.0 * d) * (20.0 - 2.0 * d) - (1.0 - PI / 4.0) * (5.0 - d).powi(2)
    };
    near(vol(&a), 4.0 / 6.0 * (f(0.0) + 4.0 * f(2.0) + f(4.0)));
}

#[test]
fn refusals_say_the_line_and_the_height() {
    let mut a = app("part name P; rect from -40 -40 to 40 40; extrude height 20; sketch add on 1; poly points 0 0 30 0 30 20 20 20 20 3 10 3 10 20 0 20");
    for (line, words) in [
        ("extrude height 5 lean_line 4 45", "runs into line 0, which is not its neighbour, at height 3"),
        ("extrude height 5 lean_line 9 5", "there is no line 9 in this sketch"),
        ("extrude height 5 lean_circle 0 5", "it has no circles"),
        ("extrude height 5 lean_line 1 90", "line 1 would lean by 89 degrees or more"),
        ("extrude height 5 lean_line 1", "lean_line takes pairs"),
        ("extrude height 5 lean_line 1 5 1 6", "line 1 is given two leans"),
        ("extrude height 5 lean_line 1 5 reach_line 1 6", "line 1 is given two leans"),
        ("extrude height 5 lean_line 1.5 6", "is no number of a line"),
        ("extrude height 5 lean_line 1 x", "needs a number"),
    ] {
        refused(&mut a, line, words);
    }
    let mut a = app("rect from 0 0 to 20 20");
    refused(&mut a, "extrude height 5 twist 20 lean_line 1 5", "together are not there");
    // one straight side drawn as two lines
    let mut a = app("poly points 0 0 10 0 20 0 20 10 0 10");
    refused(&mut a, "extrude height 5 lean_line 0 10", "line 0 and line 1 run into each other without a corner");
    // a round corner told to lean, beside a side that stands: they come apart
    let mut a = app("poly points 5 0 30 0 30 20 0 20 0 5 arc 5 0 around 5 5");
    refused(&mut a, "extrude height 8 lean_line 0 45 4 45", "run into each other without a corner");
    // a line that is no side of what is taken
    let mut a = app("rect from 0 0 to 20 20; rect from 30 0 to 50 20");
    refused(&mut a, "extrude height 5 outline 1 lean_line 5 10", "line 5 has a lean of its own, but it is no side of what this pull takes");
}

const EXAMPLE: &str = include_str!("../../../examples/dovetail-both-faces.cdf");

fn lines(text: &str) -> Vec<&str> {
    text.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')).collect()
}

// the corners of a part that lie in the plane y, as x z, sorted
fn corners(a: &App, row: &str, y: f64) -> Vec<(i64, i64)> {
    let i = a.project.nodes.iter().position(|n| n.name == row).unwrap();
    let p = a.part_of(i).unwrap();
    let mut v: Vec<(i64, i64)> = p.solid.vertices.iter().map(|q| p.base.at(q[0], q[1], q[2])).filter(|q| (q[1] - y).abs() < 1e-6).map(|q| ((q[0] * 1e4).round() as i64, (q[2] * 1e4).round() as i64)).collect();
    v.sort();
    v.dedup();
    v
}

fn part_volume(a: &App, row: &str) -> f64 {
    a.project.nodes.iter().position(|n| n.name == row).and_then(|i| a.part_of(i)).map_or(0.0, |p| p.volume)
}

#[test]
fn the_joint_that_shows_the_same_dovetail_on_both_faces() {
    // the example: with the gap
    let mut a = App::new(Settings::defaults());
    a.script("size 1000 700").unwrap();
    for l in lines(EXAMPLE) {
        a.script(l).unwrap();
        assert!(!a.note.starts_with('!'), "{l}: {}", a.note);
    }
    near(part_volume(&a, "Blue.1"), 26880.0);
    // counted column by column outside the program: 36824.957
    assert!((part_volume(&a, "Yellow.1") - 36824.957).abs() < 0.01, "{}", part_volume(&a, "Yellow.1"));
    assert_eq!(corners(&a, "Yellow.1", -20.0), corners(&a, "Yellow.1", 20.0));
    // gap 0: a whole block cut by Blue itself. Both together are the block
    a.script("activate root; part name Exact; sketch xy; rect from -20 -20 to 20 20; extrude height 40; negative row Blue of Exact").unwrap();
    assert!(!a.note.starts_with('!'), "{}", a.note);
    near(part_volume(&a, "Exact.1"), 37120.0);
    near(part_volume(&a, "Exact.1") + part_volume(&a, "Blue.1"), 40.0 * 40.0 * 40.0);
    // front and back show the same drawing, on both parts
    for row in ["Blue.1", "Exact.1"] {
        let front = corners(&a, row, -20.0);
        assert_eq!(front, corners(&a, row, 20.0), "{row}");
        assert_eq!(front.len(), 8, "{row}: {front:?}");
    }
    // nothing in common, seated and on every step of the way out (0.6 up for every mm back)
    let (exact, blue) = {
        let of = |row: &str| a.project.nodes.iter().position(|n| n.name == row).and_then(|i| a.part_of(i)).unwrap().solid.clone();
        (of("Exact.1"), of("Blue.1"))
    };
    let common = |t: f64, k: f64| {
        let moved = exact.placed([0.0, t, k * t], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]).unwrap();
        cadaster_kernel::combine_any(&moved, &blue, cadaster_kernel::Combine::Common).map(|c| c.body.volume_checked().unwrap()).unwrap_or_else(|e| {
            // (several pieces in common: a clash, too)
            match e.refusal {
                cadaster_kernel::Refusal::Empty => 0.0,
                cadaster_kernel::Refusal::Pieces => f64::MAX,
                _ => panic!("{t} {k}: {}", e.text),
            }
        })
    };
    for t in [0.0, 2.0, 10.0, 18.0] {
        assert_eq!(common(t, 0.6), 0.0, "{t} mm back");
    }
    // straight back it is locked
    assert!(common(2.0, 0.0) > 1.0);
}
