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

// a folder of its own with a mesh in it: projects saved there find it again, wherever the folder goes
#[test]
fn the_path_of_a_mesh_is_kept_as_the_setting_says() {
    let root = std::env::temp_dir().join(format!("cadaster-{}-meshpath", std::process::id()));
    let (a_dir, b_dir) = (root.join("a"), root.join("b"));
    std::fs::create_dir_all(a_dir.join("meshes")).unwrap();
    let f = file("meshpath");
    let mesh = a_dir.join("meshes").join("ref.stl");
    std::fs::rename(&f, &mesh).unwrap();
    for ending in ["cdf", "cdg"] {
        for (how, inside, outside) in [("relative", "\"meshes/ref.stl\"", &*mesh.display().to_string()), ("full", &*mesh.display().to_string(), &*mesh.display().to_string()), ("name", "\"ref.stl\"", "\"ref.stl\"")] {
            let mut a = app();
            ok(&mut a, &format!("set mesh.path {how}"));
            ok(&mut a, &format!("stl.open file \"{}\" name Ref", mesh.display()));
            ok(&mut a, "rect from 0 0 to 5 5");
            ok(&mut a, "extrude height 5");
            let before = a.project_text();
            let (here, there) = (a_dir.join(format!("p.{ending}")), root.join("a").join("sub").join(format!("p.{ending}")));
            std::fs::create_dir_all(there.parent().unwrap()).unwrap();
            assert!(a.save_project_to(&here) && a.save_project_to(&there), "{}", a.note);
            // what is open keeps the whole path
            assert_eq!(a.project_text(), before);
            let said = |p: &std::path::Path| String::from_utf8_lossy(&std::fs::read(p).unwrap()).into_owned();
            assert!(said(&here).contains(inside), "{how} {ending}: {inside}");
            assert!(said(&there).contains(outside), "{how} {ending}: {outside}");
            // the folder is somewhere else now (another computer): from its own folder, or by the name beside the project file
            let _ = std::fs::remove_dir_all(&b_dir);
            std::fs::rename(&a_dir, &b_dir).unwrap();
            if how != "relative" {
                std::fs::copy(b_dir.join("meshes").join("ref.stl"), b_dir.join("ref.stl")).unwrap();
            }
            let mut b = app();
            assert!(b.open_in_place(&b_dir.join(format!("p.{ending}")), &format!("p.{ending}")), "{}", b.note);
            let i = b.project.find("Ref.1").unwrap();
            assert!(b.project.mesh_shown(i).is_some(), "{how} {ending}: {}", b.project.list());
            // the path is whole again, and undo finds the file too
            let line = b.project.recipe()[0].clone();
            assert!(line.contains(&b_dir.display().to_string()), "{line}");
            ok(&mut b, "undo");
            assert!(b.project.mesh_shown(b.project.find("Ref.1").unwrap()).is_some());
            // added to an open project it finds its mesh as well
            let mut c = app();
            ok(&mut c, "rect from 0 0 to 5 5");
            assert!(c.open_beside(&b_dir.join(format!("p.{ending}")), &format!("p.{ending}")), "{}", c.note);
            assert!(!c.project.list().contains("not shown"), "{}", c.project.list());
            let _ = std::fs::remove_file(b_dir.join("ref.stl"));
            std::fs::rename(&b_dir, &a_dir).unwrap();
        }
    }
    assert!(!app().run("set mesh.path here"));
    let _ = std::fs::remove_dir_all(root);
}
