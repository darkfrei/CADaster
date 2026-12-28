// curves in sketches: the commands, the outlines they close with lines and arcs, the bodies, the file, the window
use crate::app::App;
use crate::settings::Settings;

fn app() -> App {
    App::new(Settings::defaults())
}

// every line is taken; the answers
fn go(a: &mut App, text: &str) -> Vec<String> {
    text.split(';').map(str::trim).filter(|l| !l.is_empty()).map(|l| {
        a.run(l);
        assert!(!a.note.starts_with('!'), "{l} -> {}", a.note);
        a.note.clone()
    }).collect()
}

fn no(a: &mut App, line: &str) -> String {
    let before = a.project.recipe().join("\n");
    a.run(line);
    assert!(a.note.starts_with('!'), "{line} was taken: {}", a.note);
    assert_eq!(a.project.recipe().join("\n"), before, "{line} left something behind");
    a.note.clone()
}

/// the newest part with a body
fn body(a: &App) -> &crate::model::Part {
    a.project.nodes.iter().rev().find_map(|n| if let crate::project::Kind::Part(d) = &n.kind { d.part.as_ref() } else { None }).expect("a body")
}

fn volume(a: &App) -> f64 {
    body(a).volume
}

fn near(a: f64, b: f64, rel: f64) {
    assert!((a - b).abs() <= rel * b.abs(), "{a} is not {b}");
}

use std::f64::consts::PI;

#[test]
fn an_ellipse_a_parabola_and_a_conic_by_command() {
    let mut a = app();
    go(&mut a, "ellipse at 3 4 radii 20 8 angle 30; extrude height 5");
    near(volume(&a), PI * 160.0 * 5.0, 1e-10);
    // a hole in it that is an ellipse too
    let mut a = app();
    go(&mut a, "ellipse radii 20 8; ellipse radii 5 2; extrude height 3");
    near(volume(&a), PI * 150.0 * 3.0, 1e-10);
    // a parabola and the line over it: two thirds of the box; by vertex and focus, by three points, as a side of poly
    for draw in ["parabola vertex 0 0 focus 0 3 height 12; line from -12 12 to 12 12", "parabola through -12 12 6 3 12 12; line from 12 12 to -12 12", "conic from -12 12 to 12 12 apex 0 -12; line from 12 12 to -12 12"] {
        let mut a = app();
        go(&mut a, draw);
        assert!(no(&mut a, "extrude height 2").contains("enclose region 1"), "{}", a.note);
        go(&mut a, "extrude height 2 regions 1");
        near(volume(&a), 24.0 * 12.0 * 2.0 / 3.0 * 2.0, 1e-10);
    }
    let mut a = app();
    go(&mut a, "poly points -12 12 parabola 12 12 apex 0 -12; extrude height 2");
    near(volume(&a), 24.0 * 12.0 * 2.0 / 3.0 * 2.0, 1e-10);
    // half a disc under an ellipse, on a line of its own
    let mut a = app();
    go(&mut a, "poly points 10 0 ellipse -10 0 around 0 0 radii 10 6 left; extrude height 4");
    near(volume(&a), PI * 60.0 / 2.0 * 4.0, 1e-10);
}

#[test]
fn a_paraboloid_is_turned_and_cuts() {
    let mut a = app();
    go(&mut a, "up axis z; part name Tool; sketch xz; poly points 0 0 parabola 48.989794855663561 200 apex 24.494897427831781 0 points 0 200; revolve");
    near(volume(&a), PI * 2400.0 * 100.0, 1e-10);
    assert_eq!(body(&a).faces, 2);
    go(&mut a, "part name Block; sketch xy; rect from -40 -40 to 40 40; extrude height 30; cut row Block by Tool at 0 0 20 at 200 0 0 apply");
    near(volume(&a), 6400.0 * 30.0 - PI * 120.0 * 10.0 / 2.0, 1e-9);
}

#[test]
fn a_spline_closes_with_lines_and_arcs() {
    let mut a = app();
    go(&mut a, "poly points 0 0 30 0 spline 34 6 28 14 30 20 smooth start points 10 20 arc 0 10 around 10 10 left; extrude height 5");
    let whole = volume(&a);
    // a spline that is one wall, and the same outline drawn thing by thing
    assert_eq!(body(&a).faces, 7);
    let mut b = app();
    go(&mut b, "line from 0 0 to 30 0; spline points 30 0 34 6 28 14 30 20 start_along line 0; line from 30 20 to 10 20; line from 0 10 to 0 0; circle at 10 10 radius 10; regions");
    // (the circle is cut by the lines: the piece between its left half and the lines, and the rest)
    let ids = b.sketch_doc().region_ids();
    go(&mut b, &format!("extrude height 5 regions {}", ids.join(",")));
    near(volume(&b), whole, 1e-10);
    // a closed spline is smooth everywhere: two halves
    let mut a = app();
    go(&mut a, "spline points 0 0 30 0 30 20 0 20 closed; extrude height 5; fillet radius 1 near 15 -4 5; chamfer size 1 near 15 -4 0");
    assert_eq!(body(&a).faces, 8);
}

#[test]
fn a_line_cuts_a_curve_and_the_pieces_add_up() {
    let mut a = app();
    go(&mut a, "ellipse radii 20 8 angle 20; line from -30 -3 to 30 4; spline points -5 -30 2 0 -5 30");
    let d = a.sketch_doc();
    assert_eq!(d.region_ids().len(), 4);
    let ids = d.region_ids().join(",");
    go(&mut a, &format!("extrude height 2 regions {ids}"));
    near(volume(&a), PI * 160.0 * 2.0, 1e-9);
    let one = {
        let mut sum = 0.0;
        for id in ids.split(',') {
            let mut b = app();
            go(&mut b, "ellipse radii 20 8 angle 20; line from -30 -3 to 30 4; spline points -5 -30 2 0 -5 30");
            go(&mut b, &format!("extrude height 2 regions {id}"));
            sum += volume(&b);
        }
        sum
    };
    near(one, PI * 160.0 * 2.0, 1e-9);
}

#[test]
fn pulls_on_faces_with_curves() {
    let mut a = app();
    go(&mut a, "rect from 0 0 to 60 40; extrude height 10; sketch add on 1 face top; ellipse at 20 20 radii 10 5 angle 30; extrude height 4 add");
    near(volume(&a), 24000.0 + PI * 50.0 * 4.0, 1e-9);
    go(&mut a, "sketch cut on 1 face top; ellipse at 45 20 radii 6 4; extrude height 3 cut");
    near(volume(&a), 24000.0 + PI * 200.0 - PI * 24.0 * 3.0, 1e-9);
    // right through, and deeper than it is
    go(&mut a, "sketch cut on 1 face top; ellipse at 45 20 radii 3 2; extrude height 10 cut");
    near(volume(&a), 24000.0 + PI * 200.0 - PI * 24.0 * 3.0 - PI * 6.0 * 7.0, 1e-9);
    // on the lid over a curve the border of the face is one of curves: the rest of the face can be taken
    let mut a = app();
    go(&mut a, "ellipse radii 20 8; extrude height 5; sketch cut on 1 face top; ellipse radii 10 4");
    assert!(a.sketch_doc().region_ids().contains(&String::from("rest")));
    // (its walls would run along those of the body: refused, not wrong)
    assert!(no(&mut a, "extrude height 1 cut regions rest").contains("runs exactly along another one"));
    go(&mut a, "extrude height 1 cut");
    near(volume(&a), PI * 160.0 * 5.0 - PI * 40.0, 1e-9);
    // a height below 0, a mirror
    let mut a = app();
    go(&mut a, "poly points 0 0 20 0 spline 24 8 20 16; extrude height -5");
    let v = volume(&a);
    go(&mut a, "mirror plane yz row Part.1");
    near(volume(&a), v, 1e-12);
}

#[test]
fn what_is_refused_says_why() {
    let mut a = app();
    for (line, word) in [
        ("spline points 0 0 5 5", "at least 3 points"),
        ("spline points 0 0 5 5 5 5 9 9", "one spot"),
        ("spline points 0 0 5", "pairs x y"),
        ("spline points 0 0 9 0 9 9 closed start_angle 4", "no ends"),
        ("spline points 0 0 9 0 9 9 start_along line 7", "it has none"),
        ("spline points 0 0 9 0 9 9 spacing wide", "chord or centripetal"),
        ("ellipse radii 5 5", "is a circle"),
        ("ellipse radii 5 0", "above 0"),
        ("ellipse at 0 0 radii 5 2 from_angle 10", "both"),
        ("parabola vertex 0 0 focus 0 0 height 5", "focus"),
        ("parabola vertex 0 0 focus 0 1", "how far it goes"),
        ("parabola through 0 0 5 5 10 10", "one line"),
        ("conic from 0 0 to 10 0 apex 5 5 rho 1", "rho"),
        ("poly points 0 0 10 0 parabola 0 10", "apex"),
        ("poly points 0 0 10 0 ellipse 0 10 around 0 0 radii 10 9 left", "beside that ellipse"),
        ("poly spline 0 0 5 5", "goes on from a point"),
    ] {
        let t = no(&mut a, line);
        assert!(t.contains(word), "{line} -> {t}");
    }
    // walls over curves do not lean, sizes do not bend them
    go(&mut a, "poly points 0 0 20 0 spline 24 8 20 16; extrude height 5");
    assert!(no(&mut a, "extrude height 5 angle 5").contains("cannot lean"));
    assert!(no(&mut a, "extrude height 5 twist 20").contains("twist"));
    assert!(no(&mut a, "len line 1 length 9").contains("piece of a curve"));
    // over the axis, along the axis
    let mut a = app();
    go(&mut a, "poly points 5 0 parabola 5 20 apex -9 10");
    assert!(no(&mut a, "revolve").contains("axis"));
}

#[test]
fn curves_move_as_a_whole_and_keep_their_shape() {
    let mut a = app();
    go(&mut a, "poly points 0 0 20 0 spline 24 8 20 16; extrude height 5");
    let v = volume(&a);
    go(&mut a, "moveline line 0 by 7.3 -2.1; moveline line 1 by 0.1 0.2");
    near(volume(&a), v, 1e-12);
    // auxiliary: no outline any more, and back
    go(&mut a, "aux line 1 on");
}

/// saved and read back, as commands and as a full file: the same body
#[test]
fn the_files_keep_curves() {
    let mut a = app();
    go(&mut a, "poly points 0 0 20 0 spline 24 8 20 16 smooth both parabola 0 0 apex 0 16; extrude height 5; sketch add on 1 face top; ellipse at 12 6 radii 5 3 angle 11; extrude height 2 add");
    let v = volume(&a);
    let mut b = app();
    for l in a.project.recipe() {
        b.run(l);
        assert!(!b.note.starts_with('!'), "{l} -> {}", b.note);
    }
    near(volume(&b), v, 1e-14);
    let dir = std::env::temp_dir().join(format!("cadaster-curves-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let full = dir.join("c.cdg");
    assert!(a.save_project_to(&full), "{}", a.note);
    let mut c = app();
    c.open_any(&full);
    near(volume(&c), v, 1e-14);
    let _ = std::fs::remove_dir_all(&dir);
}

/// the tool Spline of the window: points, closing, a smooth start by its key
#[test]
fn the_tool_spline_draws() {
    let mut a = app();
    a.script("size 1000 700; sketch xy; line from 0 0 to 40 0; view top; ui sketch.spline");
    let at = |a: &App, p: [f64; 2]| a.px(p);
    let click = |a: &mut App, p: [f64; 2], smooth: bool| {
        let q = at(a, p);
        match smooth {
            true => {
                a.script(&format!("move {} {}", q[0], q[1]));
                let key = a.drawing_action("Space").unwrap();
                a.key(key);
            }
            false => {
                a.script(&format!("click {} {}", q[0], q[1]));
            }
        }
    };
    click(&mut a, [40.0, 0.0], true);
    click(&mut a, [50.0, 20.0], false);
    click(&mut a, [30.0, 30.0], false);
    a.script("key enter");
    assert_eq!(a.project.recipe().last().unwrap(), "spline points 40 0 50 20 30 30 start_along line 0", "{}", a.note);
    a.script("ui sketch.spline");
    for p in [[-20.0, 0.0], [-10.0, 10.0], [-20.0, 20.0], [-20.0, 0.0]] {
        click(&mut a, p, false);
    }
    assert_eq!(a.project.recipe().last().unwrap(), "spline points -20 0 -10 10 -20 20 closed", "{}", a.note);
}
