// tests of the vases: every form of the commands, volumes by hand and by the formula of the kernel, changing, saving,
// refusals in words, lean, the panel, and the examples with their STL files
use super::panel::{spot, Field, Hit};
use super::*;
use crate::doc::Doc;
use crate::settings::Settings;
use std::collections::HashMap;
use std::f64::consts::PI;

fn app() -> App {
    let mut a = App::new(Settings::defaults());
    a.script("size 1300 900").unwrap();
    a
}
fn ok(a: &mut App, line: &str) {
    assert!(a.run(line), "{line}: {}", a.note);
}
fn no(a: &mut App, line: &str, why: &str) {
    let was = (a.project.recipe().to_vec(), a.project.list());
    assert!(!a.run(line) && a.note.starts_with('!') && a.note.contains(why), "{line}: {}", a.note);
    assert_eq!((a.project.recipe().to_vec(), a.project.list()), was, "{line}");
}
fn part<'a>(a: &'a App, name: &str) -> &'a Doc {
    match &a.project.nodes[a.project.find(name).unwrap()].kind {
        Kind::Part(d) => d,
        _ => panic!("{name} is no part"),
    }
}
fn volume(a: &App, name: &str) -> f64 {
    part(a, name).part.as_ref().unwrap().volume
}
fn near(a: f64, b: f64, by: f64) {
    assert!((a - b).abs() <= by, "{a} is not {b}");
}
fn last(a: &App) -> &str {
    a.project.recipe().last().unwrap()
}
/// a piece of a cone
fn cone(h: f64, a: f64, b: f64) -> f64 {
    PI * h / 3.0 * (a * a + a * b + b * b)
}

#[test]
fn cones_by_hand() {
    let mut a = app();
    ok(&mut a, "vase.make section circle radius_at 0 20 40 30 100 10 between straight");
    near(volume(&a, "Vase.1"), cone(40.0, 20.0, 30.0) + cone(60.0, 30.0, 10.0), 1e-6);
    // the wall is measured level: inside stand cones whose radius is 2 less, over the floor
    ok(&mut a, "vase.make section circle radius_at 0 20 40 30 100 10 between straight wall 2 floor 4");
    near(volume(&a, "Vase.2"), cone(40.0, 20.0, 30.0) + cone(60.0, 30.0, 10.0) - cone(36.0, 19.0, 28.0) - cone(60.0, 28.0, 8.0), 1e-6);
    // the same radius everywhere: a cylinder, a prism, a tube; an even twist changes no volume and takes cuts like every vase
    ok(&mut a, "vase.make section circle height 50 radius 10");
    near(volume(&a, "Vase.3"), PI * 100.0 * 50.0, 1e-6);
    ok(&mut a, "vase.make section polygon 4 height 50 radius 10 wall 1 floor 0");
    near(volume(&a, "Vase.4"), 50.0 * (200.0 - (200f64.sqrt() - 2.0).powi(2)), 1e-6);
    ok(&mut a, "vase.make section polygon 4 height 50 radius 10 twist 60");
    near(volume(&a, "Vase.5"), 200.0 * 50.0, 1e-3);
    let solid = &part(&a, "Vase.5").part.as_ref().unwrap().solid;
    assert!(!solid.faces.iter().any(|f| matches!(f.surface, kernel::Surface::Screw { .. })), "an even twist has no screw faces");
    ok(&mut a, "sketch cut on 1 face top");
    ok(&mut a, "circle at 0 0 radius 4");
    ok(&mut a, "extrude height 20 cut");
    near(volume(&a, "Vase.5"), 200.0 * 50.0 - PI * 16.0 * 20.0, 1e-3);
}

#[test]
fn the_forms_and_what_the_log_keeps() {
    let full = "vase.make section lobes 6 depth 8 height 60 radius_at 0 20 25 30 60 22 twist 40 between smooth name \"Vase.1\" exact_name";
    let mut volumes = vec![];
    for line in [
        "vase.make section lobes 6 depth 8 height 60 radius_at 0 20 25 30 60 22 twist 40 name Vase",
        // three ways to write the pairs; the height is that of the last point
        "vase.make section lobes depth 8 radius_at 0 20, 25 30, 60 22 twist=40 name Vase",
        "vase.make section lobes 6 depth 8 radius_at 0 20 radius_at 25 30 radius_at 60 22 twist 40 between smooth name Vase",
        full,
    ] {
        let mut a = app();
        ok(&mut a, line);
        assert_eq!(a.project.recipe(), [full], "{line}");
        volumes.push(volume(&a, "Vase.1"));
        let k = kept_at(&a.project, 0).unwrap();
        let b = build(k, a.project.quality).unwrap();
        near(volumes[0], b.formula, 1e-9 * b.formula + 1e-3);
        near(volumes[0], volume(&a, "Vase.1"), 0.0);
        // and the kernel asked without the add-on
        let o = kernel::scaled(&kernel::lobes(6, 20.0, 8.0).unwrap(), 1.0);
        let m = kernel::vase(&o, &kernel::Vase { height: 60.0, radius: vec![[0.0, 20.0], [25.0, 30.0], [60.0, 22.0]], twist: vec![[0.0, 0.0], [60.0, 40.0]], between: Between::Smooth, wall: None, tolerance: 1e-6 }).unwrap();
        near(m.volume, volumes[0], 1e-3);
    }
    // nothing said: the settings, and all of it is written down
    let mut a = app();
    a.script("set vase.height_mm 30; set vase.radius_mm 12; set vase.section star; set vase.wall_mm 1; set vase.floor_mm 3; set vase.between straight").unwrap();
    ok(&mut a, "vase.make");
    assert_eq!(last(&a), "vase.make section star 12 radius 12 inner 9.6 height 30 between straight wall 1 floor 3");
    assert!(a.note.contains("by default: section star, height 30, radius 12, wall 1, floor 3, inner 9.6"), "{}", a.note);
    // other settings later change nothing that is there
    let (text, was) = (a.project_text(), volume(&a, "Vase.1"));
    let mut b = app();
    b.load(&text).unwrap();
    assert_eq!((volume(&b, "Vase.1"), b.project.recipe()), (was, a.project.recipe()));
    // a radius beside radius_at: the numbers of the section are meant at that radius
    let mut a = app();
    ok(&mut a, "vase.make section star 5 radius 40 inner 20 radius_at 0 20 30 20");
    ok(&mut a, "vase.make section star 5 radius 20 inner 10 height 30");
    near(volume(&a, "Vase.1"), volume(&a, "Vase.2"), 1e-6);
    // there and back
    ok(&mut a, "vase.make section polygon 6 round 3 radius 20 height 40 twist_at 0 0 20 30 40 0");
    assert!(last(&a).contains("twist_at 0 0 20 30 40 0"), "{}", last(&a));
    near(volume(&a, "Vase.3"), kernel_area(&kernel::rounded(&hexagon(20.0), 3.0).unwrap(), 20.0) * 40.0, 1e-3);
}

fn hexagon(r: f64) -> Vec<[f64; 2]> {
    (0..6).map(|i| [r * (PI * i as f64 / 3.0).cos(), r * (PI * i as f64 / 3.0).sin()]).collect()
}
/// the area of an outline brought to this largest radius, measured on a prism 1 mm high
fn kernel_area(o: &Outline, r: f64) -> f64 {
    kernel::prism(&kernel::scaled(o, r / kernel::reach(o)), &[], 1.0).unwrap().volume_checked().unwrap()
}

#[test]
fn a_sketch_becomes_a_vase_and_a_profile_its_radius() {
    let mut a = app();
    a.script("sketch xz; poly points 10 -10 10 10 -10 10 -10 -10; vase.make section sketch height 30").unwrap();
    near(volume(&a, "Vase.1"), 12000.0, 1e-6);
    // it stands on the plane of the sketch, upright where Y is up; its own coordinates have Z up
    assert_eq!(last(&a), "vase.make section sketch height 30 between smooth");
    let p = a.part_of(a.project.find("Vase.1").unwrap()).unwrap();
    let y = p.points.iter().fold([f64::MAX, f64::MIN], |m, q| [m[0].min(q[1]), m[1].max(q[1])]);
    assert!((y[1] - y[0] - 30.0).abs() < 1e-9, "{y:?}");
    let own = part(&a, "Vase.1").part.as_ref().unwrap();
    assert!(own.points.iter().all(|q| (-1e-9..=30.0 + 1e-9).contains(&q[2])));
    // the outline is kept: the sketch may go
    ok(&mut a, "delete row \"Sketch.1\"");
    ok(&mut a, "vase.change row Vase.1 radius 20 height 10");
    near(volume(&a, "Vase.1"), 8000.0, 1e-6);
    no(&mut a, "vase.make section sketch", "needs an open sketch");
    a.script("sketch xy; circle at 0 0 radius 5; circle at 20 0 radius 5").unwrap();
    no(&mut a, "vase.make section sketch", "more than one closed outline");
    // a drawn profile: a chain, or the outline of a turned body whose axis and level lines are left out
    let mut a = app();
    a.script("sketch xy; chain points 20 0 30 40 10 100").unwrap();
    ok(&mut a, "vase.make section circle radius_from sketch \"Sketch.1\" between straight");
    near(volume(&a, "Vase.1"), cone(40.0, 20.0, 30.0) + cone(60.0, 30.0, 10.0), 1e-6);
    assert!(last(&a).contains("radius_at 0 20 40 30 100 10") && !last(&a).contains("radius_from"), "{}", last(&a));
    a.script("sketch xy; poly points 0 5 20 5 30 45 10 105 0 105").unwrap();
    ok(&mut a, "vase.change row Vase.1 radius_from \"Sketch.2\"");
    near(volume(&a, "Vase.1"), cone(40.0, 20.0, 30.0) + cone(60.0, 30.0, 10.0), 1e-6);
    a.script("sketch xy; chain points 20 0 30 0 10 50").unwrap();
    no(&mut a, "vase.change row Vase.1 radius_from \"Sketch.3\"", "two radii at the height 0");
    no(&mut a, "vase.change row Vase.1 radius_from Vase.1", "is no sketch");
}

#[test]
fn a_change_keeps_the_place_the_name_and_the_steps_on_top() {
    let mut a = app();
    for l in [
        "vase.make section lobes 5 depth 6 radius_at 0 20 40 30 80 24 name Tall",
        "place row Tall dx 100",
        "color hex 3366aa row Tall",
        "sketch cut on 1 face top",
        "circle at 0 0 radius 5",
        "extrude height 10 cut",
        "vase.change row Tall height 120 twist 30",
    ] {
        ok(&mut a, l);
    }
    assert_eq!(last(&a), "vase.change row \"Tall\" height 120 twist 30");
    let i = a.project.find("Tall.1").unwrap();
    assert_eq!((a.project.nodes[i].shift, a.project.words_of(i).color), ([100.0, 0.0, 0.0], Some(0x3366aa)));
    let k = kept_at(&a.project, i).unwrap().clone();
    assert_eq!((k.radius.clone(), k.twist.clone()), (vec![[0.0, 20.0], [60.0, 30.0], [120.0, 24.0]], vec![[0.0, 0.0], [120.0, 30.0]]));
    // the pocket went up with the top
    near(volume(&a, "Tall.1"), build(&k, a.project.quality).unwrap().volume - PI * 250.0, 1e-3);
    assert!(a.project.list().contains("vase: 5 lobes, 6 deep, height 120, radius 20 at 0, 30 at 60, 24 at 120, twist 30 deg, solid; step 2 extrude 10 cut"), "{}", a.project.list());
    // the whole vase wider; a wall the pocket has no room in: refused, nothing changes
    ok(&mut a, "vase.change row Tall radius 40");
    let k = kept_at(&a.project, i).unwrap().clone();
    assert_eq!((k.radius[1][1], k.depth), (60.0, 12.0));
    no(&mut a, "vase.change row Tall wall 2", "a later step of Tall.1 does not fit");
    no(&mut a, "vase.change row Tall", "nothing to change");
    // undo gives the numbers before; a copy has its own
    ok(&mut a, "undo");
    assert_eq!(kept_at(&a.project, i).unwrap().foot(), 20.0);
    ok(&mut a, "copy row Tall.1");
    ok(&mut a, "vase.change row Tall.2 twist 0 radius 10");
    assert!(kept_at(&a.project, a.project.find("Tall.2").unwrap()).unwrap().twist.is_empty() && !kept_at(&a.project, i).unwrap().twist.is_empty());
    // saved and opened: the same bodies
    let mut b = app();
    b.load(&a.project_text()).unwrap();
    assert_eq!((b.project.list(), b.project.recipe()), (a.project.list(), a.project.recipe()));
    // other sections in place
    ok(&mut a, "vase.make section lobes 6 radius 20 height 40 wall 2");
    assert!(last(&a).ends_with("wall 2 floor 2"), "{}", last(&a));
    ok(&mut a, "vase.change row Vase.1 section polygon 4 round 0 wall 0");
    near(volume(&a, "Vase.1"), 800.0 * 40.0, 1e-6);
    ok(&mut a, "vase.change row Vase.1 wall 1");
    assert!(last(&a).ends_with("wall 1 floor 2"), "{}", last(&a));
    ok(&mut a, "vase.list");
    assert!(a.note.contains("Tall.1: volume") && a.note.contains("vase.make section polygon 4 radius 20 height 40 between smooth wall 1 floor 2"), "{}", a.note);
    // the line of the list makes the same body
    let line = a.note.lines().last().unwrap().trim().to_string();
    let was = volume(&a, "Vase.1");
    ok(&mut a, &line);
    assert_eq!(volume(&a, "Vase.2"), was);
}

#[test]
fn what_cannot_be_is_said_with_the_height_and_a_way_out() {
    let mut a = app();
    for (line, why) in [
        ("vase.make radius_at 1 30 60 20", "begin at 0, rise from point to point and end at the height of the vase; this does not hold at the height 1 mm"),
        ("vase.make height 70 radius_at 0 30 60 20", "The vase is 70 mm high: the first point at 0, the last one at 70"),
        ("vase.make height 60 twist_at 0 0 40 20 30 10 60 0", "at the height 30 mm"),
        ("vase.make radius_at 0 30 60 0 120 20", "the radius goes down to 0 at the height 60 mm"),
        ("vase.make radius_at 0 60 50 2 70 2 120 60", "A smooth curve swings a little past its points"),
        ("vase.make height 100 twist 100000", "too fast"),
        ("vase.make radius_at 0 30 50 40 90 10 120 20 wall 5", "the thickest wall that fits is "),
        ("vase.make section star 12 inner 30 round 20", "the round corners do not fit"),
        ("vase.make section oval", "section is one of lobes, star, polygon, circle, sketch, not oval"),
        ("vase.make section circle 3", "takes no number"),
        ("vase.make section lobes 6.5", "whole"),
        ("vase.make section lobes 1", "2 to 200"),
        ("vase.make section circle depth 3", "depth belongs to section lobes, not to circle"),
        ("vase.make section lobes round 3", "Lobes are round already"),
        ("vase.make radius 20 depth 20", "do not fit into a radius of 20"),
        ("vase.make section star inner 50", "larger than its radius"),
        ("vase.make radius_at 0 30 60", "3 numbers are not pairs"),
        ("vase.make height 0", "above 0"),
        ("vase.make floor 3", "a floor needs a wall"),
        ("vase.make height 10 wall 1 floor 10", "as thick as the vase is high"),
        ("vase.make twist 3 twist_at 0 0 150 3", "give one of them"),
        ("vase.make between round", "smooth or straight"),
        ("vase.make 30", "is not a name"),
        ("vase.turn", "vase.change"),
        ("vase", "name the operation"),
        ("vase.change twist 3", "nothing is selected"),
    ] {
        no(&mut a, line, why);
    }
    // a wall that is too thick: the wall the answer names does fit
    let line = "vase.make section lobes 6 radius_at 0 30 50 40 90 10 120 20 wall ";
    no(&mut a, &format!("{line}5"), "at the height 94.7");
    let most: f64 = a.note.split("the thickest wall that fits is ").nth(1).unwrap().split(' ').next().unwrap().parse().unwrap();
    ok(&mut a, &format!("{line}{}", most - 0.001));
}

#[test]
fn a_wall_and_a_sharp_corner_of_an_arc() {
    let mut a = app();
    a.script("sketch xy; poly points -20 0 20 0 arc -20 0 around 0 0 left").unwrap();
    no(&mut a, "vase.make section sketch radius_at 0 20 40 30 wall 1", "Round that corner");
    // the size stays: the wall can follow
    ok(&mut a, "vase.make section sketch height 40 wall 1");
}

#[test]
fn every_refusal_only_a_vase_has_has_words_of_its_own() {
    // the list is the one of the kernel, from LawPoints on (behind them stand those of the booleans that touch, 0.0.76)
    let text = include_str!("../../../../kernel/src/refusal.rs");
    let all = &text[text.find("pub enum Refusal {").unwrap()..];
    let kinds: Vec<&str> = all[..all.find("\n}").unwrap()].lines().map(str::trim).filter(|l| !l.starts_with("//") && l.ends_with(',')).map(|l| l.trim_end_matches(',')).skip_while(|l| *l != "LawPoints").take_while(|l| *l != "LineContact").collect();
    assert_eq!(kinds, WORDS.iter().map(|w| w.0.to_string()).collect::<Vec<_>>(), "a kind of the kernel is missing here, and has no words");
    let k = Kept::new(&Ask::default(), None).unwrap();
    let mut seen = vec![];
    for w in WORDS {
        let said = k.refusal(&VaseRefusal { why: w.0, z: Some(12.5), text: String::from("a wall: 1.234 mm is the most") });
        assert!(said.starts_with("vase: ") && said.contains("at the height 12.5 mm") && said.len() > 80 && !said.contains(&w.0.to_string()) && !said.contains('{'), "{said}");
        assert_eq!(said.contains("1.234 mm"), w.0 == Refusal::WallTooThick, "{said}");
        assert!(!seen.contains(&said));
        seen.push(said);
    }
}

#[test]
fn how_far_walls_lean() {
    let mut a = app();
    // a cone that goes 30 mm out over 60: atan 0.5
    ok(&mut a, "vase.make section circle radius_at 0 20 60 50 between straight");
    assert!(a.note.contains("largest lean of the wall 26.57 degrees outwards") && !a.note.contains("overhang"), "{}", a.note);
    ok(&mut a, "measure lean");
    assert!(a.note.contains("26.57 degrees outwards") && a.note.contains("within 45 degrees") && a.note.contains("by the formula"), "{}", a.note);
    let n = a.project.recipe().len();
    // steeper: made, with a warning
    ok(&mut a, "vase.make section circle radius_at 0 20 30 60 between straight");
    assert!(a.note.contains("! prints with overhang: the wall leans 53.13 degrees outwards"), "{}", a.note);
    a.script("set vase.lean_limit_deg 60").unwrap();
    ok(&mut a, "vase.change row Vase.2 radius_at 0 20 30 61");
    assert!(!a.note.contains("overhang"), "{}", a.note);
    // any other part by its triangles: a pull with a draft of 10 degrees leans inwards; up x sees flat walls
    a.script("set vase.lean_limit_deg 45; sketch xy; rect from 0 0 to 40 40; extrude height 20 angle 10").unwrap();
    let log = a.project.recipe().len();
    assert!(log > n + 2);
    ok(&mut a, "measure lean row Part.1");
    assert!(a.note.contains("inwards 10.00 degrees") && a.note.contains("outwards (overhang) 0"), "{}", a.note);
    ok(&mut a, "measure lean row Part.1 up x");
    assert!(a.note.contains("80.00 degrees at") || a.note.contains("10.00 degrees at"), "{}", a.note);
    no(&mut a, "measure lean row Part.1 up w", "up is x, y or z");
    // a lying cone has a ceiling: a table
    a.script("sketch xy; rect from 0 0 to 5 5; extrude height 10; sketch add on 1 face top; rect from 1 1 to 2 2; extrude height 3 add").unwrap();
    ok(&mut a, "measure lean");
    assert!(a.note.contains("all walls are upright") && !a.note.contains("ceilings"), "{}", a.note);
    assert!(a.run("measure nothing") || a.note.contains("measure lean"), "{}", a.note);
}

/// the colours of the corners of all faces of the picture
fn colours(a: &App) -> std::collections::HashSet<[u8; 3]> {
    a.frame().solid.chunks(6).map(|c| [c[3], c[4], c[5]].map(|v| (v * 255.0).round() as u8)).collect()
}

#[test]
fn the_view_shows_the_lean_corner_by_corner() {
    let mut a = app();
    ok(&mut a, "vase.make section circle radius_at 0 20 20 22 60 60 between smooth");
    assert!(a.note.contains("prints with overhang"), "{}", a.note);
    // (a wall that hangs over is in the shade, under a thin layer of the green of the active part)
    let red = |c: &[u8; 3]| c[0] > 40 && c[1] < c[0] / 2 && c[2] < c[0] / 2;
    // (the part is blue: more red than blue is the warm colour)
    let warm = |c: &[u8; 3]| c[0] > c[2] && c[1] > c[2] && c[1] > c[0] / 3;
    a.look_at_bodies();
    let plain = colours(&a);
    assert!(!plain.iter().any(red));
    ok(&mut a, "view.lean on");
    let seen = colours(&a);
    // many shades: the lean goes over from corner to corner
    assert!(seen.iter().any(red), "{} colours, none red", seen.len());
    let shades = |s: &std::collections::HashSet<[u8; 3]>| s.iter().filter(|c| warm(c)).count();
    assert!(shades(&seen) > shades(&plain) + 5, "{} warm colours of {}", shades(&seen), seen.len());
    // with a high limit nothing is red
    a.script("set vase.lean_limit_deg 80").unwrap();
    assert!(!colours(&a).iter().any(red));
    // only the active part, only while it is on; nothing of it is in the log
    ok(&mut a, "view.lean off");
    assert_eq!(colours(&a), plain);
    assert_eq!(a.project.recipe().len(), 1);
    no(&mut a, "view.lean", "on or off");
    ok(&mut a, "set addons.vase off");
    assert!(!a.run("view.lean on") && a.note == crate::addons::off_line("vase"), "{}", a.note);
}

fn click(a: &mut App, hit: Hit) {
    let (x, y) = spot(a, hit);
    a.script(&format!("click {x} {y}")).unwrap();
}
fn put(a: &mut App, f: Field, digits: &str) {
    click(a, Hit::Field(f));
    digits.chars().for_each(|c| a.key(c));
}

#[test]
fn the_panel_makes_a_vase_and_changes_it() {
    let mut a = app();
    ok(&mut a, "ui vase.panel");
    assert!(a.vasing().is_some_and(|o| o.shown.is_ok() && o.rows.len() == 4), "{}", a.note);
    let first = a.vasing().unwrap().shown.as_ref().unwrap().volume;
    // it is drawn before it is made
    assert!(a.frame().solid.len() > 1000 && a.project.nodes.is_empty());
    // a key alone makes nothing anew; Enter takes the number, the panel stays
    put(&mut a, Field::Height, "120");
    assert_eq!(a.vasing().unwrap().shown.as_ref().unwrap().volume, first);
    a.key('\n');
    let o = a.vasing().unwrap();
    assert!(o.shown.as_ref().unwrap().volume < first && o.rows[3][0] == "120" && o.rows[1][0] == "40", "{:?}", o.rows);
    // Tab goes on, a click elsewhere takes the number too; rows are added and taken away
    put(&mut a, Field::Cell(1, 1), "44");
    a.key('\t');
    assert_eq!(a.vasing().unwrap().rows[1], ["40", "44", ""]);
    click(&mut a, Hit::Add);
    assert_eq!(a.vasing().unwrap().rows.len(), 5);
    put(&mut a, Field::Cell(2, 0), "60");
    click(&mut a, Hit::Remove(2));
    assert_eq!(a.vasing().unwrap().rows.len(), 4);
    put(&mut a, Field::Wall, "1.2");
    a.key('\n');
    let _ = a.frame();
    let shown = a.vasing().unwrap().shown.as_ref().unwrap().volume;
    // OK: one line, the same volume, the panel is closed
    a.key('\n');
    assert!(a.vasing().is_none(), "{}", a.note);
    assert_eq!(a.project.recipe().len(), 1);
    assert!(last(&a).starts_with("vase.make section lobes 6 depth 6 height 120 radius_at 0 30 40 44 ") && last(&a).ends_with("twist 90 between smooth wall 1.2 floor 2"), "{}", last(&a));
    near(volume(&a, "Vase.1"), shown, 0.0);
    // the menu of the row opens the same panel with its numbers
    let i = a.project.find("Vase.1").unwrap();
    assert_eq!(a.menu_items(crate::app::On::Node(i))[0], CHANGE);
    a.menu_do(crate::app::On::Node(i), CHANGE);
    let o = a.vasing().unwrap();
    assert_eq!((o.row.as_deref(), o.rows.len()), (Some("Vase.1"), 4));
    near(o.shown.as_ref().unwrap().volume, shown, 0.0);
    put(&mut a, Field::Cell(3, 2), "-45");
    a.key('\n');
    // shown in place of the old one, the model waits for OK
    assert!(panel::picture(&a, i).is_some() && a.project.recipe().len() == 1);
    let _ = a.frame();
    a.key('\n');
    assert!(a.vasing().is_none() && last(&a).starts_with("vase.change row \"Vase.1\" section lobes 6 "), "{}", a.note);
    assert_eq!(kept_at(&a.project, i).unwrap().twist, [[0.0, 0.0], [120.0, -45.0]]);
    // Esc leaves everything as it was: first the typed number, then the panel
    a.menu_do(crate::app::On::Node(i), CHANGE);
    put(&mut a, Field::Floor, "9");
    a.key('\x1b');
    assert!(a.vasing().is_some());
    a.key('\x1b');
    assert!(a.vasing().is_none() && a.project.recipe().len() == 2);
}

#[test]
fn the_panel_says_what_is_wrong_and_makes_nothing() {
    let mut a = app();
    ok(&mut a, "ui vase.panel");
    put(&mut a, Field::Wall, "30");
    a.key('\n');
    assert!(a.vasing().unwrap().shown.as_ref().is_err_and(|e| e.contains("the thickest wall that fits")));
    let _ = a.frame();
    a.key('\n');
    assert!(a.vasing().is_some() && a.note.starts_with("! vase: a wall this thick") && a.project.recipe().is_empty(), "{}", a.note);
    // Backspace and Enter empty the field: solid again
    click(&mut a, Hit::Field(Field::Wall));
    a.key('\x08');
    a.key('\n');
    assert!(a.vasing().unwrap().shown.is_ok());
    // another section from the list; the sketch has to be there
    click(&mut a, Hit::Kind);
    assert_eq!(a.popup.as_ref().map(|p| p.kind), Some("vase_section"));
    a.popup = None;
    assert!(panel::pick(&mut a, "vase_section", &[(String::from("item"), String::from("star"))]));
    assert!(a.vasing().unwrap().shown.is_ok());
    let _ = a.frame();
    panel::pick(&mut a, "vase_section", &[(String::from("item"), String::from("sketch (the open one)"))]);
    assert!(a.vasing().unwrap().shown.as_ref().is_err_and(|e| e.contains("needs an open sketch")));
    // every section keeps its lines apart
    for k in KINDS {
        panel::pick(&mut a, "vase_section", &[(String::from("item"), k.to_string())]);
        let b: Vec<_> = panel::boxes_of(&a);
        for i in 0..b.len() {
            for j in i + 1..b.len() {
                let (p, q) = (&b[i], &b[j]);
                assert!(p.0 >= q.0 + q.2 || q.0 >= p.0 + p.2 || p.1 >= q.1 + q.3 || q.1 >= p.1 + p.3, "{k}: {:?} and {:?}", p.4, q.4);
            }
        }
    }
    ok(&mut a, "set addons.vase off");
    assert!(a.vasing().is_none());
}

// ---------------------------------------------------------------- the regular net in STL files

/// writes the row as STL: its bytes and the answer
fn written_stl(a: &mut App, row: &str) -> (Vec<u8>, String) {
    let to = std::env::temp_dir().join(format!("cadaster-net-{}-{}.stl", std::process::id(), row.replace(' ', "-")));
    assert!(a.save_stl(Some(a.project.find(row).unwrap()), to.to_str(), false), "{}", a.note);
    let bytes = std::fs::read(&to).unwrap();
    let _ = std::fs::remove_file(&to);
    (bytes, a.note.clone())
}
fn corners(bytes: &[u8]) -> Vec<[f64; 3]> {
    let f = |at: usize| f64::from(f32::from_le_bytes(bytes[at..at + 4].try_into().unwrap()));
    (0..(bytes.len() - 84) / 50).flat_map(|k| (0..3).map(move |c| 84 + 50 * k + 12 + 12 * c)).map(|at| [f(at), f(at + 4), f(at + 8)]).collect()
}
fn spans(p: &[[f64; 3]]) -> [[f64; 2]; 3] {
    [0, 1, 2].map(|i| p.iter().fold([f64::MAX, f64::MIN], |m, q| [m[0].min(q[i]), m[1].max(q[i])]))
}

#[test]
fn the_stl_of_a_vase_is_a_regular_net() {
    let mut a = app();
    ok(&mut a, "up axis z");
    a.set.put_quiet("stl.chord_mm", "0.1");
    ok(&mut a, "vase.make section star 5 inner 20 round 2 height 60 radius_at 0 28 30 34 60 24 twist 70 name Pot");
    let exact = volume(&a, "Pot.1");
    let (net, said) = written_stl(&mut a, "Pot.1");
    assert!(said.contains("Pot.1: a regular net, ") && said.contains(" rings of "), "{said}");
    let (_, v, closed) = stl(&net);
    assert!(closed && (v / exact - 1.0).abs() < 1e-3, "{v} of {exact}");
    // the edge wished
    a.set.put_quiet("stl.edge_mm", "2.5");
    let wide = written_stl(&mut a, "Pot.1").0;
    assert!(wide.len() < net.len() / 3);
    a.set.put_quiet("stl.edge_mm", "0");
    // the way before, on demand
    a.set.put_quiet("stl.vase_mesh", "faces");
    a.set.put_quiet("stl.flat_faces", "plain");
    let (faces, said) = written_stl(&mut a, "Pot.1");
    assert!(!said.contains("a regular net") && stl(&faces).2, "{said}");
    assert!(!a.run("set stl.vase_mesh wrong") && a.note.starts_with('!'), "{}", a.note);
    // a mirrored one, one on another plane: the same places as the triangles of the faces
    ok(&mut a, "copy row Pot.1");
    let copy = a.project.nodes.iter().rev().find(|n| matches!(&n.kind, Kind::Part(_) | Kind::Instance(_) | Kind::Sharer(_))).unwrap().name.clone();
    ok(&mut a, &format!("mirror row \"{copy}\" plane yz"));
    ok(&mut a, "sketch yz");
    ok(&mut a, "poly points -10 -8 12 -8 0 14");
    ok(&mut a, "vase.make section sketch height 40 radius_at 0 14 40 20 twist 30 name Side");
    for row in [copy.as_str(), "Side.1"] {
        a.set.put_quiet("stl.vase_mesh", "faces");
        let was = written_stl(&mut a, row).0;
        a.set.put_quiet("stl.vase_mesh", "regular");
        let (now, said) = written_stl(&mut a, row);
        assert!(said.contains("a regular net"), "{said}");
        let ((_, v, closed), (_, w, _)) = (stl(&now), stl(&was));
        assert!(closed && v > 0.0 && (v / w - 1.0).abs() < 2e-2, "{row}: {v} and {w}");
        for (p, q) in spans(&corners(&now)).iter().flatten().zip(spans(&corners(&was)).iter().flatten()) {
            near(*p, *q, 0.2);
        }
    }
}

#[test]
fn a_cut_vase_keeps_the_net_or_the_answer_says_why_not() {
    let mut a = app();
    ok(&mut a, "up axis z");
    a.set.put_quiet("stl.chord_mm", "0.1");
    ok(&mut a, "vase.make section circle radius_at 0 26 45 34 90 20 wall 2 floor 2 name Pot");
    ok(&mut a, "negative hole diameter 6 depth 14 at 42 0 45 normal 1 0 0 of Pot.1");
    let exact = volume(&a, "Pot.1");
    let (net, said) = written_stl(&mut a, "Pot.1");
    assert!(said.contains("joined to 2 cuts"), "{said}");
    let (_, v, closed) = stl(&net);
    assert!(closed && (v / exact - 1.0).abs() < 3e-3, "{v} of {exact}");
    // through the rim: no net of rings, but regular nets on the faces, and the answer says so
    ok(&mut a, "negative hole diameter 6 depth 14 at 30 0 89 normal 1 0 0 of Pot.1");
    let exact = volume(&a, "Pot.1");
    let (faces, said) = written_stl(&mut a, "Pot.1");
    assert!(said.contains("not as one net of rings: a cut reaches a rim"), "{said}");
    let (_, v, closed) = stl(&faces);
    assert!(closed && (v / exact - 1.0).abs() < 1e-2, "{v} of {exact}");
    // the old way for every body
    a.set.put_quiet("stl.mesh", "faces");
    let (faces, said) = written_stl(&mut a, "Pot.1");
    assert!(said.contains("not as a regular net: a cut reaches a rim"), "{said}");
    assert!(stl(&faces).2);
}

#[test]
fn flat_faces_of_any_part_are_filled_evenly() {
    let mut a = app();
    a.set.put_quiet("stl.chord_mm", "0.05");
    a.set.put_quiet("stl.mesh", "faces");
    a.script("part name Disc; circle at 0 0 radius 30; circle at 12 0 radius 5; extrude height 4").unwrap();
    let (even, _) = written_stl(&mut a, "Disc");
    a.set.put_quiet("stl.flat_faces", "plain");
    let (plain, _) = written_stl(&mut a, "Disc");
    let ((n, v, closed), (m, w, _)) = (stl(&even), stl(&plain));
    assert!(closed && n > m && (v - w).abs() < 1e-3 * w, "{n} {m} {v} {w}");
}

// ---------------------------------------------------------------- the examples

fn example(name: &str) -> (App, f64) {
    let text = std::fs::read_to_string(format!("{}/../../examples/{name}.cdf", env!("CARGO_MANIFEST_DIR"))).unwrap();
    let mut a = app();
    let t = std::time::Instant::now();
    a.load(&text).unwrap_or_else(|e| panic!("{name}: {e}"));
    println!("{name}: made in {:.1} s", t.elapsed().as_secs_f64());
    assert!(a.project.trouble().is_empty(), "{name}: {:?}", a.project.trouble());
    (a, text.lines().find_map(|l| l.strip_prefix("# Volume ")).unwrap().split_whitespace().next().unwrap().parse().unwrap())
}

/// the triangles of a binary STL: how many, their volume, and whether every edge is walked once each way
fn stl(bytes: &[u8]) -> (usize, f64, bool) {
    let n = u32::from_le_bytes(bytes[80..84].try_into().unwrap()) as usize;
    assert_eq!(bytes.len(), 84 + 50 * n);
    let f = |at: usize| f32::from_le_bytes(bytes[at..at + 4].try_into().unwrap());
    let (mut six, mut edges) = (0.0, HashMap::new());
    for k in 0..n {
        let p = [0, 1, 2].map(|c| [0, 1, 2].map(|i| f(84 + 50 * k + 12 + 12 * c + 4 * i)));
        let [a, b, c] = p.map(|q| q.map(f64::from));
        six += a[0] * (b[1] * c[2] - b[2] * c[1]) - a[1] * (b[0] * c[2] - b[2] * c[0]) + a[2] * (b[0] * c[1] - b[1] * c[0]);
        let id = |q: [f32; 3]| q.map(|v| if v == 0.0 { 0 } else { v.to_bits() });
        for i in 0..3 {
            let (u, v) = (id(p[i]), id(p[(i + 1) % 3]));
            *edges.entry((u.min(v), u.max(v))).or_insert(0i64) += if u < v { 1 } else { -1 };
        }
    }
    (n, six / 6.0, edges.values().all(|e| *e == 0))
}

/// makes the examples and writes each as STL with this chord (mm)
fn examples(chord: f64) {
    for (name, row, high) in [("vase-six-lobes", "Lobed vase", 180.0), ("vase-star-turn-back", "Star vase", 180.0), ("vase-ribs", "Ribbed vase", 180.0), ("vase-ornament", "Ornament vase", 120.0)] {
        let (a, said) = example(name);
        near(volume(&a, row), said, 2e-3);
        let t = std::time::Instant::now();
        let (bytes, count, _) = crate::stl::write(&a.project, Some(a.project.find(row).unwrap()), &crate::stl::Options { chord, ..a.stl_options() }).unwrap();
        let (n, v, closed) = stl(&bytes);
        println!("{name}: {n} triangles at {chord} mm in {:.1} s, volume {v:.1} of {said}", t.elapsed().as_secs_f64());
        assert!(n == count && closed, "{name}: {n} triangles, closed {closed}");
        assert!((v / said - 1.0).abs() < 1e-2, "{name}: {v} of {said}");
        let z = (0..n).flat_map(|k| (0..3).map(move |c| 84 + 50 * k + 12 + 12 * c + 8)).map(|at| f32::from_le_bytes(bytes[at..at + 4].try_into().unwrap())).fold([f32::MAX, f32::MIN], |m, z| [m[0].min(z), m[1].max(z)]);
        // (a corner that a cut made in the floor may lie a rounding off it)
        assert!((z[0].abs() as f64) < 1e-9 && z[1] == high, "{name}: {z:?}");
    }
}

#[test]
fn the_examples_have_their_volumes_and_a_closed_stl_that_stands_upright() {
    examples(0.1);
}

/// the same as the program writes it, with the chord of the settings
#[test]
#[ignore = "slow"]
fn the_examples_as_the_program_writes_their_stl() {
    examples(Settings::defaults().n("stl.deviation_mm"));
}

#[test]
fn a_section_with_curves() {
    // an ellipse, straight up and turning, with a belly and a wall; the last with a hole through its wall
    let mut a = app();
    a.script("sketch xy; ellipse at 0 0 radii 30 20; vase.make section sketch height 100").unwrap();
    let want = PI * 600.0 * 100.0;
    assert!((volume(&a, "Vase.1") / want - 1.0).abs() < 1e-9);
    a.script("activate row Sketch.1; vase.make section sketch radius_at 0 30 60 46 100 30 twist 90 wall 2 floor 2").unwrap();
    assert!(a.note.contains("7 faces") && volume(&a, "Vase.2") > 40_000.0, "{}", a.note);
    // the lines of the file make the same bodies again
    let text = a.project_text();
    let mut b = app();
    b.load(&text).unwrap();
    assert_eq!((volume(&b, "Vase.1"), volume(&b, "Vase.2")), (volume(&a, "Vase.1"), volume(&a, "Vase.2")));
    // lines, an arc and a spline, turned; other numbers later
    a.script("sketch xy; poly points -20 -20 20 -20 spline 36 0 20 20 smooth start points -20 20 arc -20 -20 around -20 0 left; vase.make section sketch height 80 twist 45").unwrap();
    let solid = volume(&a, "Vase.3");
    ok(&mut a, "vase.change row Vase.3 twist 120");
    assert!((volume(&a, "Vase.3") / solid - 1.0).abs() < 1e-6);
    // a wall beside its two corners with the spline and the arc: not when the radius changes
    no(&mut a, "vase.change row Vase.3 radius_at 0 40 80 50 wall 1.5", "ound that corner");
    ok(&mut a, "vase.change row Vase.3 wall 1.5 floor 2");
}
