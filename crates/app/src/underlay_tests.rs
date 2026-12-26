// a mesh under the model: the row, what stays in the project, the section as sketch elements
use crate::app::App;
use crate::settings::Settings;

fn app() -> App {
    App::new(Settings::defaults())
}
fn ok(a: &mut App, l: &str) {
    assert!(a.run(l), "{l} -> {}", a.note);
}
fn no(a: &mut App, l: &str, says: &str) {
    let log = a.project.recipe().len();
    assert!(!a.run(l) && a.note.contains(says), "{l} -> {}", a.note);
    assert_eq!(a.project.recipe().len(), log, "{l}");
}

/// a flange with a rounded outline and holes, as an STL file
fn file(name: &str) -> std::path::PathBuf {
    let f = std::env::temp_dir().join(format!("cadaster-{}-{name}.stl", std::process::id()));
    let mut b = app();
    b.script("poly points 15 -10 arc 20 -5 around 15 -5 points 20 5 arc 15 10 around 15 5 points -15 10 arc -20 5 around -15 5 points -20 -5 arc -15 -10 around -15 -5; circle at 0 0 radius 6; circle at 14 0 radius 1.5; extrude height 8").unwrap();
    b.script(&format!("stl file \"{}\" row \"Part.1\"", f.display())).unwrap();
    assert!(f.is_file(), "{}", b.note);
    f
}

#[test]
fn a_mesh_is_a_row_and_no_part() {
    let f = file("row");
    let mut a = app();
    ok(&mut a, &format!("stl.open file \"{}\" name Flange", f.display()));
    assert!(a.note.contains("Flange.1: mesh for reference, no part") && a.note.contains("40 x 20 x 8 mm, closed"), "{}", a.note);
    let i = a.project.find("Flange.1").unwrap();
    assert!(a.project.mesh_shown(i).is_some() && a.part_of(i).is_none() && !a.project.has_part());
    // drawn, and gone with its eye
    a.size = (900, 700);
    let full = a.frame().solid.len();
    ok(&mut a, "hide row \"Flange.1\"");
    assert!(a.frame().solid.len() < full);
    ok(&mut a, "show row \"Flange.1\"");
    // it moves, turns, is named, copied; the triangles go along
    ok(&mut a, "place row \"Flange.1\" dx 5 dy 0 dz 1");
    ok(&mut a, "measure box row \"Flange.1\"");
    assert!(a.note.contains("from -15 -10 1 to 25 10 9"), "{}", a.note);
    ok(&mut a, "turn row \"Flange.1\" axis z angle 90");
    ok(&mut a, "rename row \"Flange.1\" to Old");
    ok(&mut a, "copy row \"Old.1\"");
    assert!(a.project.list().matches("mesh for reference").count() == 2, "{}", a.project.list());
    // whatever wants a body refuses it, and nothing breaks
    ok(&mut a, "rect from 0 0 to 10 10");
    ok(&mut a, "extrude height 5");
    for l in ["cut row \"Part.1\" by \"Old.1\"", "cut row \"Part.1\" by \"Old.1\" apply", "fuse row \"Old.1\" with \"Part.1\"", "activate row \"Old.1\"", "instance row \"Old.1\"", "material row \"Old.1\" name steel", "make height 5 sketches \"Old.1\"", "own row \"Old.1\"", "array row \"Old.1\" grid x 3 dx 20", "mirror row \"Old.1\" plane xy", "negative row \"Old.1\" of \"Part.1\"", "measure size row \"Old.1\"", "replace row \"Old.1\" with row \"Part.1\"", "prove row \"Old.1\"", "sketch.flat row \"Old.1\"", "sweep profile \"Old.1\" along \"Sketch.1\""] {
        assert!(!a.run(l), "{l} -> {}", a.note);
    }
    // it is not exported, not in the parts list
    let g = f.with_extension("step");
    a.script(&format!("stepall file \"{}\"", g.display())).unwrap();
    assert_eq!(std::fs::read_to_string(&g).unwrap().matches("MANIFOLD_SOLID_BREP(").count(), 1);
    ok(&mut a, "parts");
    assert!(!a.note.contains("Old"), "{}", a.note);
    ok(&mut a, "delete row \"Old.1\"");
    ok(&mut a, "undo");
    assert!(a.project.find("Old.1").is_ok());
    for p in [f, g] { let _ = std::fs::remove_file(p); }
}

#[test]
fn only_the_path_is_kept_and_a_missing_file_costs_nothing_else() {
    let f = file("path");
    let mut a = app();
    ok(&mut a, &format!("stl.open file \"{}\" name Ref scale 2", f.display()));
    ok(&mut a, "sketch origin 0 0 3");
    ok(&mut a, "mesh.section row \"Ref.1\"");
    assert!(a.note.contains("3 outlines of 10 elements"), "{}", a.note);
    ok(&mut a, "extrude height 4");
    let (volume, lines) = (a.part_doc().part.as_ref().unwrap().volume, a.project.recipe().to_vec());
    let want = (800.0 - 100.0 + 25.0 * std::f64::consts::PI - 38.25 * std::f64::consts::PI) * 4.0 * 4.0;
    assert!((volume - want).abs() < 1e-3 * want, "{volume} {want}");
    let text = lines.join("\n");
    assert!(text.len() < 1500 && text.contains(&*f.display().to_string()), "{text}");
    let full = a.full_bytes();
    assert!(full.len() < 200_000);
    // the file is gone: the row stands without triangles, the model is the same
    std::fs::remove_file(&f).unwrap();
    let mut b = app();
    let n = b.open_text(&text).unwrap();
    assert_eq!(n, lines.len());
    assert!((b.part_doc().part.as_ref().unwrap().volume - volume).abs() < 1e-9, "{}", b.note);
    let i = b.project.find("Ref.1").unwrap();
    assert!(b.project.mesh_shown(i).is_none() && b.project.list().contains("there is no file"), "{}", b.project.list());
    no(&mut b, "measure box row \"Ref.1\"", "has no triangles");
    no(&mut b, "stl.open file nowhere.stl", "there is no file nowhere.stl");
    ok(&mut b, "undo");
}

#[test]
fn the_section_is_lines_arcs_and_circles_with_their_own_sizes() {
    let f = file("section");
    let mut a = app();
    ok(&mut a, &format!("stl.open file \"{}\" name Ref", f.display()));
    no(&mut a, "mesh.section", "no sketch is open");
    ok(&mut a, "sketch origin 0 0 20");
    no(&mut a, "mesh.section", "does not cut Ref.1");
    ok(&mut a, "sketch origin 0 0 2");
    ok(&mut a, "mesh.section");
    let l = a.project.recipe().last().unwrap().clone();
    assert!(l.starts_with("mesh.section row \"Ref.1\" fit arcs within 0.02 as ") && l.contains("circle 0 0 6") && l.contains("circle 14 0 1.5"), "{l}");
    // eight sides: four lines, four arcs of 5
    let d = a.sketch_doc();
    assert_eq!((d.line_count(), d.circle_count()), (8, 2));
    // an upright plane: the cut through the middle
    ok(&mut a, "sketch xz");
    ok(&mut a, "mesh.section fit lines within 0.1");
    assert_eq!(a.sketch_doc().line_count(), 12, "{}", a.note);
    // helpers, the smallest left out, one of them only, curves
    ok(&mut a, "sketch origin 0 0 2");
    ok(&mut a, "mesh.section aux least 5");
    assert!(a.sketch_doc().circle_count() == 1 && a.note.contains("1 smaller ones left out") && a.note.contains("auxiliary"), "{}", a.note);
    ok(&mut a, "sketch origin 0 0 2");
    ok(&mut a, "mesh.section near 14 2 fit spline");
    assert_eq!((a.sketch_doc().line_count(), a.sketch_doc().circle_count()), (0, 1), "{}", a.note);
    no(&mut a, "mesh.section fit round", "fit is lines, arcs or spline");
    no(&mut a, "mesh.section least 500", "are smaller than 500");
    // the plane in the floor of the mesh
    ok(&mut a, "sketch xy");
    ok(&mut a, "mesh.section");
    assert_eq!(a.sketch_doc().circle_count(), 2);
    // run again from its lines it is the same
    let text = a.project.recipe().join("\n");
    let mut b = app();
    b.open_text(&text).unwrap();
    assert_eq!(b.project.list(), a.project.list());
    let _ = std::fs::remove_file(f);
}

#[test]
fn the_panels_write_the_same_lines() {
    let f = file("panel");
    let mut a = app();
    a.open_any(&f);
    assert!(a.note.contains("mesh for reference"), "{}", a.note);
    ok(&mut a, "sketch origin 0 0 2");
    assert!(a.form_named("tool.mesh", "Section"));
    a.form_set(1, "2");
    let l = a.form_command().unwrap();
    assert!(l.starts_with("mesh.section") && l.contains("fit lines"), "{l}");
    assert!(a.form_named("tool.distance", "Two points"));
    for (k, v) in ["0", "0", "0", "3", "4", "0"].iter().enumerate() { a.form_set(k, v); }
    let l = a.form_command().unwrap();
    ok(&mut a, &l);
    assert!(a.note.contains("smallest distance 5 mm"), "{l}: {}", a.note);
    let _ = std::fs::remove_file(f);
}
