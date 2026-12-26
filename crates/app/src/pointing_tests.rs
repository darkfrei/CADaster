// a plane by a point and a direction, rods and holes from point to point
use super::axes;
use crate::app::App;
use crate::settings::Settings;
use std::f64::consts::PI;

fn app(s: &str) -> App {
    let mut a = App::new(Settings::defaults());
    a.script(s).unwrap();
    assert!(!a.note.starts_with('!'), "{}", a.note);
    a
}
fn ok(a: &mut App, l: &str) {
    assert!(a.run(l), "{l} -> {}", a.note);
}
fn no(a: &mut App, l: &str, says: &str) {
    let log = a.project.recipe().len();
    assert!(!a.run(l) && a.note.contains(says), "{l} -> {}", a.note);
    assert_eq!(a.project.recipe().len(), log);
}
fn volume(a: &App) -> f64 {
    a.part_doc().part.as_ref().unwrap().volume
}

#[test]
fn one_axis_is_level_upright_or_frontal() {
    let unit = |v: [f64; 3]| { let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt(); v.map(|x| x / l) };
    let near = |a: [f64; 3], b: [f64; 3]| assert!((0..3).all(|i| (a[i] - b[i]).abs() < 1e-12), "{a:?} {b:?}");
    let dot = |a: [f64; 3], b: [f64; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    let r = 0.5f64.sqrt();
    // the planes of the project themselves
    for (n, u, v) in [
        ([0.0, 0.0, 1.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
        ([0.0, 0.0, -1.0], [1.0, 0.0, 0.0], [0.0, -1.0, 0.0]),
        ([0.0, -1.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]),
        ([1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]),
        // tilted about Y: Y lies in the plane
        ([r, 0.0, r], [0.0, 1.0, 0.0], [-r, 0.0, r]),
    ] {
        let [a, b] = axes(n, 2, false);
        near(a, u);
        near(b, v);
    }
    for n in [[1.0, 2.0, 3.0], [-3.0, 0.2, 1.0], [0.1, -0.9, 5.0], [1.0, 1.0, 0.9], [2.0, -5.0, -0.3]].map(unit) {
        for up in 0..3 {
            for level in [false, true] {
                let [u, v] = axes(n, up, level);
                assert!(dot(u, v).abs() < 1e-12 && dot(u, n).abs() < 1e-12 && dot(v, n).abs() < 1e-12 && (dot(u, u) - 1.0).abs() < 1e-12);
                let w = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
                near(w, n);
                assert!(v[up] >= -1e-12, "{n:?} {up} {v:?}");
                // one of them lies in a plane of the project, the one square to the nearest axis; level: U in the horizontal one
                let k = (0..3).min_by(|a, b| n[*a].abs().total_cmp(&n[*b].abs())).unwrap();
                if level { assert!(u[up].abs() < 1e-12) } else { assert!(u[k].abs() < 1e-12 || v[k].abs() < 1e-12, "{n:?} {u:?} {v:?}") }
            }
        }
    }
}

#[test]
fn a_sketch_looks_that_way() {
    let mut a = app("");
    ok(&mut a, "sketch at 10 0 5 towards 40 0 5 name Side");
    assert_eq!(a.project.recipe().last().unwrap(), "sketch origin 10 0 5 x_axis 0 1 0 y_axis 0 0 1 normal 1 0 0 name Side.1 exact_name");
    assert!(a.note.contains("the axes: X 0 1 0 (level)"), "{}", a.note);
    ok(&mut a, "sketch at 0 0 0 direction 1 2 3");
    ok(&mut a, "circle at 0 0 radius 2");
    ok(&mut a, "extrude height 5");
    assert!((volume(&a) - 20.0 * PI).abs() < 1e-9);
    let text = a.project.recipe().join("\n");
    let mut b = app("");
    b.open_text(&text).unwrap();
    assert_eq!(b.project.list(), a.project.list());
    a.run("set sketch.direction_axes horizontal");
    ok(&mut a, "sketch at 0 0 0 direction 1 0.3 2");
    let l = a.project.recipe().last().unwrap().clone();
    assert!(l.split_whitespace().nth(8) == Some("0"), "x is level: {l}");
    no(&mut a, "sketch at 1 1 1 towards 1 1 1", "the two points are one");
    no(&mut a, "sketch direction 0 0 1", "the point is missing");
    no(&mut a, "sketch at 0 0 0 direction 0 0 1 normal 1 0 0", "normal does not go with it");
    no(&mut a, "sketch at 0 0 0 direction 0 0", "needs three numbers");
}

#[test]
fn rods_and_tubes_go_from_point_to_point() {
    let mut a = app("");
    ok(&mut a, "cylinder from 0 0 0 to 30 0 40 diameter 10");
    assert!((volume(&a) - 1250.0 * PI).abs() < 1e-6 && a.note.contains("50 mm long") && a.note.contains("Cylinder"), "{} {}", volume(&a), a.note);
    ok(&mut a, "cylinder from 0 20 0 to 0 20 -10 diameter 10 inner 6 name Rail");
    assert!((volume(&a) - 160.0 * PI).abs() < 1e-6, "{}", volume(&a));
    assert!(a.project.find("Rail.1").is_ok(), "{}", a.project.list());
    assert_eq!(a.project.recipe().len(), 2);
    let text = a.project.recipe().join("\n");
    let mut b = app("");
    b.open_text(&text).unwrap();
    assert_eq!(b.project.list(), a.project.list());
    ok(&mut a, "undo");
    assert!(a.project.find("Rail.1").is_err());
    no(&mut a, "cylinder from 0 0 0 to 0 0 0 diameter 10", "the two points are one");
    no(&mut a, "cylinder from 0 0 0 to 0 0 9 diameter 10 inner 10", "no wall is left");
    no(&mut a, "cylinder from 0 0 0 to 0 0 9", "diameter is missing");
    no(&mut a, "cylinder from 0 0 0 to 0 0 9 radius 4", "radius is not understood");
}

#[test]
fn a_hole_goes_that_way() {
    let mut a = app("rect from 0 0 to 40 30; extrude height 20");
    ok(&mut a, "negative hole diameter 6 at 10 10 20 direction 0 0 -1 depth 8 of Part.1");
    assert!(a.project.recipe().last().unwrap().contains("normal 0 0 1"), "{:?}", a.project.recipe());
    let left = |a: &App| a.part_doc().part.as_ref().unwrap().volume;
    assert!((left(&a) - (24000.0 - 72.0 * PI)).abs() < 1e-6 || a.project.list().contains("cut by"), "{}", a.project.list());
    // from the left side to the right one
    ok(&mut a, "negative hole diameter 4 at 0 20 10 towards 40 20 10 of Part.1");
    let l = a.project.recipe().last().unwrap().clone();
    assert!(l.contains("depth 40") && l.contains("normal -1 0 0"), "{l}");
    no(&mut a, "negative hole diameter 4 at 0 20 10 direction 1 0 0 of Part.1", "depth <mm> or through is missing");
}
