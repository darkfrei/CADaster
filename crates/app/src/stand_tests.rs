// a pull off its sketch and to both sides: the same bodies as with a sketch that lies elsewhere, and a sketch that never moved
use crate::app::App;
use crate::settings::Settings;

fn app(cmds: &str) -> App {
    let mut a = App::new(Settings::defaults());
    a.scripts_stop = true;
    a.script(cmds).unwrap_or_else(|e| panic!("{cmds}: {e}"));
    a
}

/// every body of the project where it stands: volume, number of faces, its corners in one order
fn bodies(a: &App) -> Vec<(f64, usize, Vec<[f64; 3]>)> {
    (0..a.project.nodes.len()).filter(|&i| !a.project.is_sketch(i)).filter_map(|i| a.part_of(i)).map(|p| {
        let mut q = p.points.clone();
        q.sort_by(|a, b| (0..3).map(|k| if (a[k] - b[k]).abs() < 1e-7 { std::cmp::Ordering::Equal } else { a[k].total_cmp(&b[k]) }).find(|o| o.is_ne()).unwrap_or(std::cmp::Ordering::Equal));
        (p.volume, p.faces, q)
    }).collect()
}

fn same(a: &App, b: &App, what: &str) {
    let (a, b) = (bodies(a), bodies(b));
    assert!(!a.is_empty() && a.len() == b.len(), "{what}: {} and {} bodies", a.len(), b.len());
    for ((v, f, p), (w, g, q)) in a.iter().zip(&b) {
        assert!((v - w).abs() < 1e-9 * v.abs().max(1.0) && f == g && p.len() == q.len(), "{what}: {v} {f} {} / {w} {g} {}", p.len(), q.len());
        assert!(p.iter().zip(q).all(|(p, q)| (0..3).all(|k| (p[k] - q[k]).abs() < 1e-7)), "{what}: a corner lies elsewhere");
    }
}

const DRAWN: &str = "rect from 0 0 to 40 30; circle at 20 15 radius 6; rect from 60 0 to 70 10";

/// from the text of the project and from its full file come the same bodies
fn stays(a: &mut App, what: &str) {
    let mut b = App::new(Settings::defaults());
    b.load(&a.project_text()).unwrap();
    same(a, &b, &format!("{what}, the text"));
    let dir = std::env::temp_dir().join(format!("cadaster-stand-{}-{}", what.len(), std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("s.cdg");
    a.script(&format!("save file \"{}\"", file.display())).unwrap();
    let mut b = App::new(Settings::defaults());
    b.script(&format!("open file \"{}\"", file.display())).unwrap();
    same(a, &b, &format!("{what}, the full file"));
    assert_eq!(b.project.recipe(), a.project.recipe());
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_shifted_pull_is_the_pull_of_a_moved_sketch() {
    for (pull, moved, plain) in [
        ("extrude shift 11.8 height 2.2", 11.8, "extrude height 2.2"),
        ("extrude shift -4 height -3", -4.0, "extrude height -3"),
        ("extrude shift 5 height 10 angle 4", 5.0, "extrude height 10 angle 4"),
        ("extrude height 14 symmetric", -7.0, "extrude height 14"),
        ("extrude height 7 each_side", -7.0, "extrude height 14"),
        ("extrude shift 3 height 2 each_side angle 3", 1.0, "extrude height 4 angle 3"),
        ("extrude height 5 back 3", -3.0, "extrude height 8"),
        ("extrude shift 20 height 5 back 3", 17.0, "extrude height 8"),
        ("extrude shift 2 height 0 back 3", -1.0, "extrude height 3"),
        ("extrude shift 2 height 6 outline 1", 2.0, "extrude height 6 outline 1"),
    ] {
        let mut a = app(&format!("sketch xy; {DRAWN}; {pull}"));
        let b = app(&format!("sketch origin 0 0 {moved} normal 0 0 1; {DRAWN}; {plain}"));
        same(&a, &b, pull);
        // the sketch never moved
        let f = a.project.doc().frame();
        assert_eq!((f.o, a.project.pose_of(a.project.open).1), ([0.0; 3], [0.0; 3]), "{pull}");
        stays(&mut a, pull);
        // one step back takes the pull and nothing else
        let n = a.project.recipe().len();
        assert!(a.run("undo") && bodies(&a).is_empty() && a.project.recipe().len() == n - 1 && a.sketch_doc().lines_there().count() == 8, "{pull}");
    }
    // the same said both ways
    for (p, q) in [("extrude height 14 symmetric", "extrude shift -7 height 14"), ("extrude height 7 each_side", "extrude height 14 symmetric"), ("extrude height 5 back 3", "extrude shift -3 height 8")] {
        same(&app(&format!("sketch xy; {DRAWN}; {p}")), &app(&format!("sketch xy; {DRAWN}; {q}")), p);
    }
}

// a part of three pieces out of ONE sketch: with the shift, and by moving the sketch as it had to be done before
#[test]
fn one_sketch_makes_a_whole_part() {
    let sketch = "sketch xy; rect from 0 0 to 40 30; circle at 20 15 radius 6; circle at 8 8 radius 2; ";
    let a = app(&format!("{sketch} extrude height 5 outline 1 inner ignore; extrude shift 5 height 9 add anywhere outline 2 row Part.1; extrude shift 14 height -14 cut anywhere outline 3 row Part.1; extrude shift 14 height 2 symmetric cut anywhere outline 2 row Part.1"));
    let b = app(&format!("{sketch} extrude height 5 outline 1 inner ignore; place row Sketch.1 dz 5; extrude height 9 add anywhere outline 2 row Part.1; place row Sketch.1 dz 9; extrude height -14 cut anywhere outline 3 row Part.1; place row Sketch.1 dz -1; extrude height 2 cut anywhere outline 2 row Part.1"));
    same(&a, &b, "the part");
    let pi = std::f64::consts::PI;
    let want = 40.0 * 30.0 * 5.0 + pi * 36.0 * (9.0 - 1.0) - pi * 4.0 * 5.0;
    assert!((bodies(&a)[0].0 - want).abs() < 1e-6 * want, "{} {want}", bodies(&a)[0].0);
}

#[test]
fn on_a_part_it_counts_along_the_normal() {
    let block = "rect from 0 0 to 50 40; extrude height 20; ";
    let v = |a: &App| bodies(a)[0].0;
    // a sketch on the top: a pocket that does not reach the top, a boss through it to both sides, a cut to both sides
    let a = app(&format!("{block} sketch add on 1 face top; rect from 10 10 to 20 20; extrude shift -10 height 5 cut"));
    assert!((v(&a) - 39500.0).abs() < 1e-6, "{}", v(&a));
    let a = app(&format!("{block} sketch add on 1 face top; rect from 10 10 to 20 20; extrude height 7 back 3 add"));
    assert!((v(&a) - 40700.0).abs() < 1e-6, "{}", v(&a));
    let mut a = app(&format!("{block} sketch cut on 1 face top; rect from 10 10 to 20 20; extrude height 8 symmetric cut"));
    assert!((v(&a) - 39600.0).abs() < 1e-6, "{}", v(&a));
    stays(&mut a, "both sides");
    // a sketch on the floor of that cut follows it
    let b = app(&format!("{block} sketch add on 1 face top; rect from 10 10 to 20 20; extrude height 7 back 3 add; sketch add on 2 face top; circle at 15 15 radius 2; extrude height 4 add"));
    assert!((v(&b) - 40700.0 - std::f64::consts::PI * 16.0).abs() < 1e-3, "{}", v(&b));
    // regions and a lean
    let a = app(&format!("{block} sketch add on 1 face top; rect from 10 10 to 20 20; rect from 15 10 to 30 20; extrude shift 0 height 4 back 2 cut regions at 12 12"));
    assert!((v(&a) - (40000.0 - 5.0 * 10.0 * 2.0)).abs() < 1e-6, "{}", v(&a));
    let a = app("rect from 0 0 to 40 40; extrude height 6 back 4 lean_line 0 10");
    let b = app("sketch origin 0 0 -4 normal 0 0 1; rect from 0 0 to 40 40; extrude height 10 lean_line 0 10");
    same(&a, &b, "a lean of one side");
}

#[test]
fn what_cannot_be_says_why() {
    let mut a = App::new(Settings::defaults());
    a.script("sketch xy; rect from 0 0 to 40 30").unwrap();
    let n = a.project.recipe().len();
    for (line, why) in [
        ("extrude height -5 back 3", "0 or more"),
        ("extrude height -5 symmetric", "whole thickness"),
        ("extrude height 5 back -3", "above 0"),
        ("extrude height 5 back 3 symmetric", "ONE height"),
        ("extrude height 5 back 3 each_side", "ONE height"),
        ("extrude height 0 each_side", "of each side, above 0"),
        ("extrude height 5 symmetric each_side", "Give one of them"),
        ("extrude height 5 shift", "shift needs 1 value"),
    ] {
        assert!(!a.run(line) && a.note.contains(why), "{line}: {}", a.note);
        assert_eq!(a.project.recipe().len(), n);
    }
    // what says nothing is not kept
    assert!(a.run("extrude shift 0 height 5 back 0") && a.project.recipe().last().unwrap() == "extrude height 5", "{:?}", a.project.recipe());
}
