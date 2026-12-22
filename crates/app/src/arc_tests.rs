// arcs in outlines (poly ... arc <x> <y> around <x> <y>) and the bodies made of them
use crate::app::{App, Sel};
use crate::settings::Settings;
use std::f64::consts::{PI, TAU};

fn app(cmds: &str) -> App {
    let mut a = App::new(Settings::defaults());
    a.script("size 1000 700").unwrap();
    a.script(cmds).unwrap();
    a
}

fn vol(a: &App) -> f64 {
    a.part_doc().part.as_ref().map_or(f64::NAN, |p| p.volume)
}

#[track_caller]
fn is(a: &App, want: f64) {
    assert!((vol(a) - want).abs() <= 1e-9 * want, "{} is not {want}: {}", vol(a), a.note);
}

/// the volume of a turned circular segment beside the axis, by Pappus: a quarter disc of
/// radius r whose corner lies at radius x and which bulges away from the axis
fn quarter(x: f64, r: f64) -> f64 {
    TAU * (PI * r * r / 4.0) * (x + 4.0 * r / (3.0 * PI))
}

// a button of radius 5 and height 6, the upper edge rounded with radius 2
const BUTTON: &str = "poly points 0 0 5 0 5 4 arc 3 6 around 3 4 points 0 6";
fn button() -> f64 {
    PI * 25.0 * 4.0 + PI * 9.0 * 2.0 + quarter(3.0, 2.0)
}

#[test]
fn a_rounded_button_is_turned_undone_and_replayed() {
    let mut a = app(&format!("{BUTTON}; revolve"));
    is(&a, button());
    let part = a.part_doc().part.as_ref().unwrap();
    assert_eq!(part.faces, 4);
    assert!(part.step.contains("TOROIDAL_SURFACE") && !part.step.contains("B_SPLINE"));
    // the log writes the side of the arc out and gives the same body
    let log = a.project.recipe().to_vec();
    assert!(log.iter().any(|l| l == "poly points 0 0 5 0 5 4 arc 3 6 around 3 4 left points 0 6"), "{log:?}");
    let b = app(&log.join("; "));
    assert_eq!(vol(&a), vol(&b));
    // undo takes the body back, then the drawing
    a.script("undo").unwrap();
    assert!(a.part_doc().part.is_none());
    assert_eq!(a.doc().line_count(), 5);
    assert!((a.doc().arc_radius(2).unwrap() - 2.0).abs() < 1e-14);
    assert_eq!(a.doc().arc_radius(1), None);
    a.script("revolve").unwrap();
    is(&a, button());
    // a later change of the sketch does not reach the part: it was made of the sketch as it was
    a.script("dia circle 0 diameter 2").unwrap();
    assert!(a.note.starts_with('!'));
    a.script("len line 1 length 5").unwrap();
    assert!(!a.note.starts_with('!'), "{}", a.note);
    is(&a, button());
    // pulled again it gives another part, of its new shape
    a.script("revolve").unwrap();
    assert!(vol(&a) > button() + 1.0, "{} {}", vol(&a), a.note);
    a.script("undo; undo").unwrap();
    is(&a, button());
}

#[test]
fn the_same_from_a_circle_and_lines_by_regions() {
    // the way without an arc command: lines, a whole circle, and the choice of regions
    let base = "chain points 3 6 0 6 0 0 5 0 5 4; circle at 3 4 radius 2";
    let a = app(&format!("{base}; regions"));
    let ids = a.doc().region_ids();
    assert_eq!(ids.len(), 2, "{}", a.note);
    let a = app(&format!("{base}; revolve regions {}", ids.join(",")));
    is(&a, button());
    assert_eq!(a.part_doc().part.as_ref().unwrap().faces, 4);
    // and the regions of an outline with an arc, cut by a line through the arc
    let a = app(&format!("{BUTTON}; line from 4 -1 to 4 7; regions"));
    assert!(a.note.contains("2 regions") && a.note.contains("with arcs"), "{}", a.note);
    let inner = a.doc().region_at([1.0, 1.0]).unwrap();
    let outer = a.doc().region_at([4.5, 1.0]).unwrap();
    let a = app(&format!("{BUTTON}; line from 4 -1 to 4 7; revolve regions {inner}"));
    let b = app(&format!("{BUTTON}; line from 4 -1 to 4 7; revolve regions {outer}"));
    assert!((vol(&a) + vol(&b) - button()).abs() < 1e-9 * button(), "{} {}", vol(&a), vol(&b));
    let log = b.project.recipe().to_vec();
    assert!(log.last().unwrap().starts_with("revolve regions at "), "{log:?}");
    assert_eq!(vol(&app(&log.join("; "))), vol(&b));
}

#[test]
fn ball_ring_cap_and_the_other_side_of_the_axis() {
    // half a circle needs its side
    let a = app("poly points 0 -3 arc 0 3 around 0 0; revolve");
    assert!(a.part_doc().part.is_none());
    let mut a = app("");
    assert!(!a.run("poly points 0 -3 arc 0 3 around 0 0"));
    assert!(a.note.contains("half a circle"), "{}", a.note);
    is(&app("poly points 0 -3 arc 0 3 around 0 0 left; revolve"), 36.0 * PI);
    is(&app("poly points 0 -3 arc 0 3 around 0 0 right; revolve"), 36.0 * PI);
    // a circle beside the axis: a ring
    let a = app("circle at 10 2 radius 3; revolve");
    is(&a, 2.0 * PI * PI * 10.0 * 9.0);
    assert_eq!(a.part_doc().part.as_ref().unwrap().faces, 1);
    // a cap whose numbers were rounded is still a piece of a ball
    let edge = 84f64.sqrt();
    let a = app(&format!("poly points 0 0 {edge:.6} 0 arc 0 6 around 0 -4; revolve"));
    assert!((vol(&a) - PI * 36.0 * (30.0 - 6.0) / 3.0).abs() < 1e-3, "{}", a.note);
    assert!(a.part_doc().part.as_ref().unwrap().step.contains("SPHERICAL_SURFACE"));
    // drawn to the left of the axis: the same button
    is(&app("poly points 0 0 -5 0 -5 4 arc -3 6 around -3 4 points 0 6; revolve"), button());
    // a hollow: the arc turns right into the material
    is(&app("poly points 5 2 arc 5 -2 around 5 0 right points 5 -3 9 -3 9 3 5 3; revolve"), {
        let half = PI * 4.0 / 2.0;
        TAU * (4.0 * 6.0 * 7.0 - half * (5.0 + 4.0 * 2.0 / (3.0 * PI)))
    });
}

#[test]
fn the_other_tools_take_the_outline_too() {
    let slot = "poly points 0 0 20 0 arc 20 10 around 20 5 left points 0 10 arc 0 0 around 0 5 left";
    let area = 200.0 + 25.0 * PI;
    let mut a = app(&format!("{slot}; extrude height 3"));
    is(&a, area * 3.0);
    a.script("moveline line 1 by 5 5").unwrap();
    is(&a, area * 3.0);
    // a longer slot keeps its round ends (the part of before stays, the next pull shows it)
    a.script("len line 0 length 30").unwrap();
    is(&a, area * 3.0);
    a.script("extrude height 3").unwrap();
    is(&a, (300.0 + 25.0 * PI) * 3.0);
    a.script("len line 1 length 30").unwrap();
    assert!(a.note.contains("line 1 is an arc"), "{}", a.note);
    a.script("extrude height 3").unwrap();
    is(&a, (300.0 + 25.0 * PI) * 3.0);
    // as a hole, in a new part, as a plate; an auxiliary one bounds nothing
    is(&app(&format!("rect from -20 -20 to 40 30; {slot}; extrude height 2")), (3000.0 - area) * 2.0);
    let a = app(&format!("newsketch name S; {slot}; make height 4"));
    let made: Vec<f64> = a.project.nodes.iter().filter_map(|n| match &n.kind {
        crate::project::Kind::Part(d) => d.part.as_ref().map(|p| p.volume),
        _ => None,
    }).collect();
    assert!(made.len() == 1 && (made[0] - area * 4.0).abs() < 1e-6, "{made:?} {}", a.note);
    is(&app(&format!("{slot}; sheet.plate thickness 2 radius 2 k 0.33")), area * 2.0);
    is(&app(&format!("rect from -20 -20 to 40 30; {slot} aux; extrude height 2")), 6000.0);
    // the mouse finds the arc where it runs, not on its chord
    let a = app(slot);
    let under = |p: [f64; 2]| {
        let q = a.px(p);
        a.pick_sketch(q[0], q[1])
    };
    assert!(under([25.0, 5.0]) == Sel::Line(1));
    assert!(under([20.0, 5.0]) == Sel::None);
    assert!(under([10.0, 0.0]) == Sel::Line(0));
}

#[test]
fn the_panel_shows_and_takes_it() {
    let mut a = app(BUTTON);
    a.key('d');
    let shown = a.project.preview_doc().part.as_ref().unwrap().volume;
    assert!((shown - button()).abs() <= 1e-9 * button(), "{shown}");
    a.script("key esc").unwrap();
    assert!(a.part_doc().part.is_none() && a.project.preview_doc().part.is_none());
    a.key('d');
    a.script("key enter").unwrap();
    assert_eq!(a.project.recipe().last().map(String::as_str), Some("revolve"));
    is(&a, button());
}

#[test]
fn what_is_refused_says_why() {
    for (cmds, why) in [
        ("poly points 2 -4 9 0 2 4 arc 2 -4 around 2 0 left; revolve", "reaches over the vertical line"),
        ("poly points 4 -4 9 0 4 4 arc 4 -4 around 4 0 left; revolve", "crosses or touches itself, or it touches the axis"),
        ("poly points 0 0 4 0 4 4 arc 0 0 around 4 0; revolve", "runs out along the axis"),
        ("circle at 1 0 radius 3; revolve", "reaches over the vertical line"),
        ("poly points -5 0 5 0 arc -5 0 around 0 0 left; revolve", "axis"),
        ("poly points 0 0 5 0 5 4 arc 3 6 around 3 4.1 points 0 6", "fits no circle"),
        ("poly arc 3 6 around 3 4 points 0 6", "goes on from a point"),
        ("poly points 0 0 5 0 arc 3 6 points 0 6", "around"),
        ("poly points 0 0 5 0 left points 0 6", "belongs behind an arc"),
        ("poly points 0 0 5 0 around 1 1 points 0 6", "belongs behind an arc"),
        ("chain points 0 0 5 0 arc 3 6 around 3 4", "needs a number, not arc"),
        ("poly points 5 0 9 0 9 2 arc 7 2 around 8 2 left points 5 2; helix pitch 5 turns 2", "made of lines"),
        ("rect from 5 0 to 9 9; circle at 7 5 radius 1; revolve", "one closed outline"),
    ] {
        let mut a = app("");
        let _ = a.script(cmds);
        assert!(a.note.contains(why), "{cmds}: {}", a.note);
        assert!(a.part_doc().part.is_none(), "{cmds}");
    }
}
