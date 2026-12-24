// what a face or an edge says (face_info.rs, doc_face.rs): every kind of surface and every maker, with its numbers
use crate::app::App;
use crate::settings::Settings;

fn app(script: &str) -> App {
    let mut a = App::new(Settings::defaults());
    a.script(&format!("size 1300 800; {script}")).unwrap();
    assert!(!a.note.starts_with('!'), "{}", a.note);
    a
}

/// the answers for all faces of a row
fn faces(a: &mut App, row: &str) -> Vec<String> {
    let mut out = vec![];
    for n in 0.. {
        let log = a.project.recipe().len();
        if !a.run(&format!("measure face {n} \"{row}\"")) {
            break;
        }
        assert_eq!(a.project.recipe().len(), log, "a question is not logged");
        out.push(a.note.split_once(": ").unwrap().1.to_string());
    }
    assert!(!out.is_empty(), "{}", a.note);
    out
}

#[track_caller]
fn one(all: &[String], said: &str) {
    assert!(all.iter().any(|f| f == said), "\"{said}\" is none of: {all:#?}");
}

#[test]
fn flat_cylinder_and_the_fillet() {
    let mut a = app("rect from 0 0 to 40 30; extrude height 10; fillet radius 3 between 1 top 1 side 0");
    let all = faces(&mut a, "Part.1");
    one(&all, "top of pull, height 10 (step 1); flat, area 1080 mm2, normal 0 0 1");
    one(&all, "bottom of pull, height 10 (step 1); flat, area 1200 mm2, normal 0 0 -1");
    one(&all, "fillet, radius 3 (step 2); cylinder D6 (R3), length 40");
    // the step holds the radius: changed, the words follow
    assert!(a.run("fillet change step 2 radius 4"), "{}", a.note);
    one(&faces(&mut a, "Part.1"), "fillet, radius 4 (step 2); cylinder D8 (R4), length 40");
}

#[test]
fn chamfer_hole_pin_and_thread() {
    let mut a = app("rect from 0 0 to 40 30; circle at 10 10 radius 3; extrude height 10; chamfer size 1 between 1 top 1 side 0");
    let all = faces(&mut a, "Part.1");
    one(&all, "chamfer, size 1 (step 2); flat, area 56.569 mm2, normal 0 -0.707 0.707");
    one(&all, "hole, diameter 6 (step 1: pull, height 10); cylinder D6 (R3), length 10");
    let mut a = app("circle at 0 0 radius 4; extrude height 20; fasteners.thread diameter 8 pitch 1.25 circle 0");
    one(&faces(&mut a, "Part.1"), "round pull, diameter 8, thread M8 x 1.25 (step 1: pull, height 20); cylinder D8 (R4), length 20");
}

#[test]
fn cone_and_leaning_walls() {
    let mut a = app("circle at 0 0 radius 10; extrude height 8 angle 10");
    one(&faces(&mut a, "Part.1"), "round pull, diameter 20 (step 1: pull, height 8, lean 10 deg); cone, half angle 10 deg, radius 8.589 to 10, length 8");
    let mut a = app("rect from 0 0 to 40 30; extrude height 10; sketch cut on 1 face top; rect from 5 5 to 20 20; extrude height 4 angle 5");
    let all = faces(&mut a, "Part.1");
    one(&all, "floor of cut, depth 4 (step 2); flat, area 204.493 mm2, normal 0 0 1");
    one(&all, "cut, depth 4, lean 5 deg (step 2); flat, area 58.824 mm2, normal 0 0.996 0.087");
}

#[test]
fn ball_torus_turned_and_screw() {
    let mut a = app("sketch xz; poly points 0 -5 arc 0 5 around 0 0 left; revolve");
    assert_eq!(faces(&mut a, "Part.1"), ["turned (step 1); ball R5 (D10)"]);
    let mut a = app("sketch xz; circle at 10 0 radius 3; revolve");
    assert_eq!(faces(&mut a, "Part.1"), ["turned (step 1); torus: main radius 10, minor radius 3"]);
    let mut a = app("poly points 5 0 6 0 6 1 5 1; helix pitch 3 turns 2");
    let all = faces(&mut a, "Part.1");
    one(&all, "screw sweep, pitch 3, 2 turns (step 1); screw face, pitch 3, radius 5 to 6");
    one(&all, "screw sweep, pitch 3, 2 turns (step 1); screw face, pitch 3, radius 6");
}

#[test]
fn vase_gear_and_free_form() {
    let mut a = app("vase.make section lobes 6 depth 8 height 100 radius 30 twist 60 name Tulip");
    let all = faces(&mut a, "Tulip.1");
    assert!(all.iter().any(|f| f.starts_with("vase \"Tulip.1\" (section lobes, height 100); free-form (spline) face, ")), "{all:#?}");
    let mut a = app("gears.make teeth 12 module 2 width 5");
    let all = faces(&mut a, "Gear.1");
    assert!(all.iter().all(|f| f.starts_with("gear, 12 teeth, module 2; ")), "{all:#?}");
}

#[test]
fn a_bent_sheet() {
    let mut a = app("chain points 0 0 0 30 40 30 40 0; sheet.profile thickness 2 radius 10 k 0.33 length 50");
    let all = faces(&mut a, "Part.1");
    one(&all, "bend, radius 10 (step 1, sheet 2); cylinder D20 (R10), length 50");
    one(&all, "sheet, thickness 2 (step 1); flat, area 1000 mm2, normal 1 0 0");
}

#[test]
fn holes_of_another_part() {
    let plate = "rect from -20 -20 to 20 20; extrude height 10; sketch xy; circle at 0 0 radius 2; extrude height 10";
    let mut a = app(&format!("{plate}; hole diameter 6 to 10 countersink_diameter 12 countersink_angle 90"));
    let all = faces(&mut a, "Part.1");
    one(&all, "hole, diameter 6, countersink 12 at 90 deg (of another part); cone, half angle 45 deg, radius 3 to 6, length 3");
    one(&all, "hole, diameter 6, countersink 12 at 90 deg (of another part); cylinder D6 (R3), length 7");
    let mut a = app(&format!("{plate}; hole diameter 6 to 10 counterbore_diameter 10 counterbore_depth 4"));
    one(&faces(&mut a, "Part.1"), "hole, diameter 6, counterbore 10 x 4 (of another part); cylinder D6 (R3), length 10");
}

#[test]
fn a_body_of_a_step_file_has_no_maker() {
    let dir = std::env::temp_dir().join(format!("cadaster-faces-{}.step", std::process::id()));
    let mut a = app("rect from 0 0 to 40 30; circle at 10 10 radius 3; extrude height 10");
    a.script(&format!("step file {} row \"Part.1\"", dir.display())).unwrap();
    let mut b = app(&format!("step.open file \"{}\" name read", dir.display()));
    let _ = std::fs::remove_file(&dir);
    let all = faces(&mut b, "read.1");
    one(&all, "cylinder D6 (R3), length 10");
    one(&all, "flat, area 1171.726 mm2, normal 0 0 1");
}

#[test]
fn edges_the_setting_and_the_mouse() {
    let mut a = app("rect from 0 0 to 40 30; circle at 10 10 radius 3; extrude height 10; fillet radius 3 between 1 top 1 side 0");
    let mut said = vec![];
    for n in 0.. {
        if !a.run(&format!("measure edge {n}")) {
            break;
        }
        said.push(a.note.split_once(": ").unwrap().1.to_string());
    }
    one(&said, "line 40 mm");
    one(&said, "circle D6 mm (R3), around 18.85 mm");
    one(&said, "arc R3 mm, 90 deg, length 4.712 mm");
    // the mouse over the middle of the top face
    a.model_select();
    a.fit();
    let q = a.view.at(&[30.0, 20.0, 10.0], a.size.0, a.size.1);
    a.script(&format!("move {} {}", q[0], q[1])).unwrap();
    let short = a.hover_face_words().unwrap();
    assert!(short.starts_with("top of pull, height 10 (step 1); flat, area "), "{short}");
    a.script("set view.hover_info full").unwrap();
    let full = a.hover_face_words().unwrap();
    assert!(full.starts_with("face ") && full.contains(" of Part.1: top of pull") && full.len() > short.len(), "{full}");
    a.script("set view.hover_info off").unwrap();
    assert_eq!(a.hover_face_words(), None);
    let _ = a.script("set view.hover_info loud");
    assert!(a.note.starts_with('!'), "{}", a.note);
}
