// a leaning pull of an outline with round corners goes on above the height where their radius is used up (kernel `leaning_on`)
use crate::app::App;
use crate::settings::Settings;
use std::f64::consts::PI;

fn app(script: &str) -> App {
    let mut a = App::new(Settings::defaults());
    for l in format!("size 1000 700; {script}").split(';') {
        a.script(l.trim()).unwrap();
        assert!(!a.note.starts_with('!'), "{l}: {}", a.note);
    }
    a
}

fn vol(a: &App) -> f64 {
    a.part_doc().part.as_ref().map_or(0.0, |p| p.volume)
}

fn faces(a: &App) -> usize {
    a.part_doc().part.as_ref().map_or(0, |p| p.faces)
}

fn near(a: f64, b: f64) {
    assert!((a - b).abs() <= 1e-7 * (1.0 + b.abs()), "{a} is not {b}");
}

// 20 x 20 with corners 0.2; the lines are 0, 2, 4, 6, the arcs 1, 3, 5, 7
const ROUND: &str = "poly points 0.2 0 19.8 0 arc 20 0.2 around 19.8 0.2 points 20 19.8 arc 19.8 20 around 19.8 19.8 points 0.2 20 arc 0 19.8 around 0.2 19.8 points 0 0.2 arc 0.2 0 around 0.2 0.2";

#[test]
fn a_roof_over_round_corners() {
    let corners = (4.0 - PI) * 0.008 / 3.0;
    let a = app(&format!("{ROUND}; extrude height 5 angle 45"));
    near(vol(&a), 7000.0 / 6.0 - corners);
    assert_eq!(faces(&a), 10);
    // the line that lesson 2.13 could not give, side by side
    let a = app(&format!("{ROUND}; extrude height 5 lean_line 0 45 1 45 2 45 3 45 4 45 5 45 6 45 7 45"));
    near(vol(&a), 7000.0 / 6.0 - corners);
    // up to the point
    let a = app(&format!("{ROUND}; extrude height 25 angle 45"));
    near(vol(&a), 8000.0 / 6.0 - corners);
    assert!(a.note.contains("the sides meet at height 10, below the 25 asked for"), "{}", a.note);
    // to the other side of the sketch, and again from the lines of the project
    let b = app(&format!("{ROUND}; extrude height -5 angle 45"));
    near(vol(&b), 7000.0 / 6.0 - corners);
    near(vol(&app(&b.project.recipe().join("; "))), vol(&b));
}

#[test]
fn single_sides_lean_and_the_corners_go_with_them() {
    let v = 1500.0 - 4.0 * 0.008 * (5.0 / 6.0 - PI / 4.0);
    // two sides named: the corners stand as everything that is not named
    let a = app(&format!("{ROUND}; extrude height 5 lean_line 0 45 4 45"));
    near(vol(&a), v);
    assert!(!a.note.contains("round corners"), "{}", a.note);
    // all lean, two sides are told to stand: the corners beside them stand too, and the answer says so
    let a = app(&format!("{ROUND}; extrude height 5 angle 45 lean_line 2 0 6 0"));
    near(vol(&a), v);
    assert!(a.note.contains("round corners that lean as the side beside them, or the outline would open: line 1 by 0 deg, line 3 by 0 deg, line 5 by 0 deg, line 7 by 0 deg"), "{}", a.note);
}

#[test]
fn holes_and_faces() {
    // a hole with round corners in a plate, both by 45: the hole opens upwards, its corners grow; the plate loses its own
    let hole = "poly points 6 5 14 5 arc 15 6 around 14 6 points 15 14 arc 14 15 around 14 14 points 6 15 arc 5 14 around 6 14 points 5 6 arc 6 5 around 6 6";
    let a = app(&format!("{ROUND}; {hole}; extrude height 2 angle 45"));
    let outer = (8000.0 - 16f64.powi(3)) / 6.0 - (4.0 - PI) * 0.008 / 3.0;
    let inner = (14f64.powi(3) - 1000.0) / 6.0 - (4.0 - PI) * (27.0 - 1.0) / 3.0;
    near(vol(&a), outer - inner);
    // a pocket cut into a face, and a boss on it
    let base = "part name P; rect from -10 -10 to 30 30; extrude height 20";
    let a = app(&format!("{base}; sketch cut on 1; {ROUND}; extrude height 5 cut angle 45"));
    near(vol(&a), 32000.0 - (7000.0 / 6.0 - (4.0 - PI) * 0.008 / 3.0));
    let a = app(&format!("{base}; sketch add on 1; {ROUND}; extrude height 15 add angle 45"));
    near(vol(&a), 32000.0 + 8000.0 / 6.0 - (4.0 - PI) * 0.008 / 3.0);
}

#[test]
fn the_preview_is_the_same_body() {
    let mut a = app(ROUND);
    let make = crate::doc::Make { h: 5.0, op: crate::doc::Op::New, how: crate::model::How::Pull, angle: 45.0, screw: [0.0; 2], sheet: None, anywhere: false, stand: Default::default(), through: false };
    a.project.preview(make).unwrap();
    let (v, f, body) = a.project.preview_doc().part.as_ref().map(|p| (p.volume, p.faces, p.solid.clone())).unwrap();
    a.project.cancel_preview();
    a.script("extrude height 5 angle 45").unwrap();
    assert_eq!((v, f), (vol(&a), faces(&a)));
    assert!(a.part_doc().part.as_ref().unwrap().solid == body);
}

// the three hollows of the brick of lesson 2.13 as the lesson makes them: walls up to the first height, the roof added on them.
// The lines of the first that stand are 2 and 8
const HOLLOWS: [(&str, &str, &str, &str); 3] = [
    ("poly points 0.458578643763 9.03603896932 9.03603896932 0.458578643763 arc 9.17746032556 0.4 around 9.17746032556 0.6 points 10.5723911698 0.4 arc 10.7655763351 0.548236190979 around 10.5723911698 0.6 points 14.4157248397 14.1707758654 arc 14.1707758654 14.4157248397 around 14.2225396744 14.2225396744 points 0.548236190979 10.7655763351 arc 0.4 10.5723911698 around 0.6 10.5723911698 points 0.4 9.17746032556 arc 0.458578643763 9.03603896932 around 0.6 9.17746032556", "13.4", "angle 45 lean_line 2 0 8 0", "lean_line 0 45 4 45 6 45"),
    ("poly points 0.141421356237 -8.22182540695 8.22182540695 -0.141421356237 arc 8.22182540695 0.141421356237 around 8.08040405071 0 points 0.141421356237 8.22182540695 arc -0.141421356237 8.22182540695 around 0 8.08040405071 points -8.22182540695 0.141421356237 arc -8.22182540695 -0.141421356237 around -8.08040405071 0 points -0.141421356237 -8.22182540695 arc 0.141421356237 -8.22182540695 around 0 -8.08040405071", "12.1", "angle 45", "lean_line 0 45 2 45 4 45 6 45"),
    ("poly points 14.7068148347 12.1661758724 11.4607679056 0.0517638090205 arc 11.4607679056 -0.0517638090205 around 11.6539530708 0 points 14.7068148347 -12.1661758724 arc 15.1 -12.1144120634 around 14.9 -12.1144120634 points 15.1 12.1144120634 arc 14.7068148347 12.1661758724 around 14.9 12.1144120634", "16.2", "angle 45", "lean_line 0 45 2 45 4 45"),
];

#[test]
fn angle_and_names_are_two_meanings_at_a_round_corner() {
    let by = ["leans with", "stands upright", "lean with", "stand upright"];
    for (n, (o, low, angle, names)) in HOLLOWS.into_iter().enumerate() {
        let made = [angle, names].map(|w| app(&format!("{o}; extrude height {low}; extrude shift {low} height 7 add {w}")));
        assert_eq!([0, 1].map(|w| faces(&made[w])), [[15, 14], [17, 13], [13, 10]][n], "hollow {n}");
        let v = [0, 1].map(|w| vol(&made[w]));
        assert!(v[0] < v[1] && v[1] - v[0] < 0.01, "hollow {n}: {v:?}");
        // the answer says which it was
        let one = usize::from(n > 0) * 2;
        for w in 0..2 {
            let a = app(&format!("{o}; extrude height 7 {}", [angle, names][w]));
            let count = [1, 4, 3][n];
            assert!(a.note.contains(&format!("; {count} round corner{} between leaning sides {}", if n > 0 { "s" } else { "" }, by[one + w])), "{}", a.note);
            assert!(!a.note.contains(by[one + 1 - w]), "{}", a.note);
        }
    }
}

#[test]
fn a_sharp_outline_ends_in_a_ridge_by_angle_alone() {
    // 20 x 10 at 45 degrees: a ridge at 5, l w h / 2 less the two ends w^2 h / 6
    let hip = |l: f64, w: f64| l * w * w / 4.0 - w * w * w / 12.0;
    let rect = "rect from 5 5 to 25 15";
    for (h, said) in [("9", "the sides meet at height 5, below the 9 asked for"), ("5", "the sides meet at the full height")] {
        let a = app(&format!("{rect}; extrude height {h} angle 45"));
        near(vol(&a), hip(20.0, 10.0));
        assert_eq!(faces(&a), 5);
        assert!(a.note.contains(said), "{}", a.note);
        // as with every side named: there is no round corner between them
        let b = app(&format!("{rect}; extrude height {h} lean_line 0 45 1 45 2 45 3 45"));
        assert_eq!((faces(&b), a.note.contains("round corner")), (5, false));
        near(vol(&b), vol(&a));
        near(vol(&app(&a.project.recipe().join("; "))), vol(&a));
    }
    // below the peak nothing is new
    let a = app(&format!("{rect}; extrude height 4 angle 45"));
    near(vol(&a), 20.0 * 10.0 * 4.0 - 30.0 * 16.0 + 4.0 * 64.0 / 3.0);
    assert!(!a.note.contains("meet"), "{}", a.note);
    // a square: a point; off the sketch, and to the other side
    for pull in ["height 30", "height -30", "shift 3 height 30"] {
        let a = app(&format!("rect from 0 0 to 20 20; extrude {pull} angle 45"));
        near(vol(&a), 4000.0 / 3.0);
        assert!(a.note.contains("the sides meet at height 10, below the 30 asked for"), "{}", a.note);
    }
    // an L with arms of 5: the ridge has a bend
    let a = app("poly points 0 0 20 0 20 5 5 5 5 20 0 20; extrude height 9 angle 45");
    assert!(a.note.contains("the sides meet at height 2.5"), "{}", a.note);
    // on a face and into it
    let base = "part name P; rect from 0 0 to 30 30; extrude height 20";
    for (way, s) in [("add", 1.0), ("cut", -1.0)] {
        let a = app(&format!("{base}; sketch {way} on 1 face top; {rect}; extrude height 9 {way} angle 45"));
        near(vol(&a), 18000.0 + s * hip(20.0, 10.0));
    }
    // the preview
    let mut a = app(rect);
    let make = crate::doc::Make { h: 9.0, op: crate::doc::Op::New, how: crate::model::How::Pull, angle: 45.0, screw: [0.0; 2], sheet: None, anywhere: false, stand: Default::default(), through: false };
    a.project.preview(make).unwrap();
    let body = a.project.preview_doc().part.as_ref().map(|p| p.solid.clone()).unwrap();
    a.project.cancel_preview();
    a.script("extrude height 9 angle 45").unwrap();
    assert!(a.part_doc().part.as_ref().unwrap().solid == body);
}
