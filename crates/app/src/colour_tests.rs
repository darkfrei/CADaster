// COLOURS BELONG TO PARTS AND FACES, never to a place in a list (the owner's rule):
// deleting a part of the project leaves every other part its colour; changing a part read from
// a STEP file leaves every remaining face its colour.
use crate::app::App;
use crate::project::Kind;
use crate::settings::Settings;
use cadaster_kernel as kernel;

fn app() -> App {
    let mut a = App::new(Settings::defaults());
    a.script("size 1000 700").unwrap();
    a
}

fn ok(a: &mut App, lines: &[&str]) {
    for l in lines {
        assert!(a.run(l), "{l}: {}", a.note);
    }
}

/// the colour every part and instance is drawn in, by its name
fn colours(a: &App) -> Vec<(String, u32)> {
    let p = &a.project;
    (0..p.nodes.len()).filter(|i| matches!(&p.nodes[*i].kind, Kind::Part(d) if !d.free) || matches!(p.nodes[*i].kind, Kind::Instance(_))).map(|i| (p.nodes[i].name.clone(), a.color_of(i))).collect()
}

fn without(list: &[(String, u32)], gone: &[&str]) -> Vec<(String, u32)> {
    list.iter().filter(|c| !gone.contains(&c.0.as_str())).cloned().collect()
}

#[test]
fn deleting_a_part_leaves_every_other_part_its_colour() {
    let mut a = app();
    let block = ["rect from 0 0 to 10 10", "extrude height 5"];
    ok(&mut a, &block);
    ok(&mut a, &["part name B"]);
    ok(&mut a, &block);
    ok(&mut a, &["part name C"]);
    ok(&mut a, &block);
    ok(&mut a, &["part name D"]);
    ok(&mut a, &block);
    ok(&mut a, &["color hex #ff0000 row D", "material name Steel S235 row C", "instance row C", "instance row Part.1", "copy row B"]);
    let before = colours(&a);
    assert_eq!(before.len(), 7, "{before:?}");
    // parts without a colour of their own differ; an instance has the colour of its part
    let of = |list: &[(String, u32)], n: &str| list.iter().find(|c| c.0 == n).unwrap_or_else(|| panic!("no {n} in {list:?}")).1;
    assert_ne!(of(&before, "Part.1"), of(&before, "B.1"));
    let same: Vec<_> = before.iter().filter(|c| c.1 == of(&before, "Part.1")).collect();
    assert_eq!(same.len(), 2, "the part and its instance: {before:?}");

    ok(&mut a, &["delete row B.1"]);
    assert_eq!(colours(&a), without(&before, &["B.1"]), "after deleting a part in the middle");
    ok(&mut a, &["undo"]);
    assert_eq!(colours(&a), before, "after undo");
    ok(&mut a, &["delete row B.1", "hide row C.1", "hide row Part.1"]);
    let after = colours(&a);
    assert_eq!(after, without(&before, &["B.1"]), "hidden parts keep theirs too");
    ok(&mut a, &["show row C.1"]);
    assert_eq!(colours(&a), after);
    // saved and opened again (the file of a project is its commands)
    let mut again = app();
    again.load(&a.project.recipe().join("\n")).unwrap();
    assert_eq!(colours(&again), after, "after saving and opening");
    // a new part takes a colour of its own, the old ones stay
    ok(&mut a, &["part name E"]);
    ok(&mut a, &block);
    assert_eq!(without(&colours(&a), &["E.1"]), after);
}

// a prism over this outline (x, y), 20 mm along z, as a part read from a STEP file, with these
// colours on the flat faces whose outward normal is +y at these heights and x places
fn coloured_file(name: &str, outline: &[[f64; 2]], paint: &[([f64; 2], u32)]) -> std::path::PathBuf {
    let body = kernel::prism(&kernel::Outline::Path(outline.to_vec()), &[], 20.0).unwrap();
    let faces: Vec<Option<u32>> = body
        .faces
        .iter()
        .map(|f| {
            let kernel::Surface::Plane { normal, .. } = f.surface else { return None };
            // the start of every side, walking round the face
            let points: Vec<[f64; 3]> = f.outer.iter().map(|&(e, back)| match &body.edges[e.0 as usize] {
                kernel::Edge::Line { from, to } => body.vertices[if back { to.0 } else { from.0 } as usize],
                _ => [0.0; 3],
            }).collect();
            let middle = points.iter().map(|p| p[0]).sum::<f64>() / points.len() as f64;
            paint.iter().find(|c| normal[1] > 0.9 && points.iter().all(|p| (p[1] - c.0[1]).abs() < 1e-9) && (middle - c.0[0]).abs() < 1.0).map(|c| c.1)
        })
        .collect();
    assert_eq!(faces.iter().flatten().count(), paint.len(), "{name}");
    let text = crate::step_paint::painted(&kernel::write_step(&[body], name, 1e-6), Some(0x808080), &faces);
    let file = std::env::temp_dir().join(format!("cadaster-colour-{name}-{}.step", std::process::id()));
    std::fs::write(&file, text).unwrap();
    file
}

/// for every coloured face of a part: its colour and the middle of its triangles
fn painted_faces(a: &App, name: &str) -> Vec<(u32, [i64; 3])> {
    let node = a.project.find(name).unwrap();
    let p = a.part_of(node).unwrap_or_else(|| panic!("no body: {}\n{}", a.note, a.project.recipe().join("\n")));
    let paint = &p.read.as_ref().unwrap().paint;
    let mut out: Vec<(u32, [i64; 3])> = paint
        .iter()
        .enumerate()
        .filter_map(|(f, c)| {
            let points: Vec<[f64; 3]> = p.triangles.iter().zip(&p.face_of).filter(|t| *t.1 as usize == f).flat_map(|t| t.0.map(|i| p.points[i as usize])).collect();
            let n = points.len() as f64;
            c.map(|c| (c, [0, 1, 2].map(|k| (points.iter().map(|q| q[k]).sum::<f64>() / n).round() as i64)))
        })
        .collect();
    out.sort();
    out
}

// a sketch on the plane y = height and a pocket of this depth in the square x from..to
fn pocket(a: &mut App, height: f64, x: [f64; 2], depth: f64) {
    ok(a, &[
        &format!("sketch cut origin 0 {height} 0 x_axis 1 0 0 y_axis 0 0 -1 normal 0 1 0"),
        &format!("rect from {} -12 to {} -8", x[0], x[1]),
        &format!("extrude height {depth} cut"),
    ]);
}

#[test]
fn faces_on_one_surface_keep_their_own_colours_through_a_change() {
    // a U: two tops level with each other, red and green
    let u = [[0.0, 0.0], [30.0, 0.0], [30.0, 10.0], [20.0, 10.0], [20.0, 4.0], [10.0, 4.0], [10.0, 10.0], [0.0, 10.0]];
    let file = coloured_file("u", &u, &[([5.0, 10.0], 0xff0000), ([25.0, 10.0], 0x00ff00)]);
    let mut a = app();
    a.script(&format!("step.open file \"{}\" name U", file.display())).unwrap();
    let before = painted_faces(&a, "U");
    assert_eq!(before.iter().map(|f| f.0).collect::<Vec<_>>(), [0x00ff00, 0xff0000], "{}", a.note);
    pocket(&mut a, 10.0, [2.0, 6.0], 3.0);
    let after = painted_faces(&a, "U");
    assert_eq!(after.iter().map(|f| f.0).collect::<Vec<_>>(), [0x00ff00, 0xff0000], "each top keeps its own: {after:?}");
    assert_eq!((after[0].1[0], after[1].1[0] < 10), (before[0].1[0], true), "{after:?}");
    ok(&mut a, &["undo"]);
    assert_eq!(painted_faces(&a, "U"), before, "after undo");
    let _ = std::fs::remove_file(file);
}

#[test]
fn a_new_face_level_with_a_coloured_one_takes_no_colour() {
    // a step: the upper top at y = 10, the ledge at y = 5 (blue)
    let l = [[0.0, 0.0], [30.0, 0.0], [30.0, 5.0], [15.0, 5.0], [15.0, 10.0], [0.0, 10.0]];
    let file = coloured_file("l", &l, &[([22.0, 5.0], 0x0000ff), ([7.0, 10.0], 0xff0000)]);
    let mut a = app();
    a.script(&format!("step.open file \"{}\" name L", file.display())).unwrap();
    let before = painted_faces(&a, "L");
    // a pocket whose floor lies on the plane of the ledge
    pocket(&mut a, 10.0, [4.0, 9.0], 5.0);
    let after = painted_faces(&a, "L");
    assert_eq!(after.len(), 2, "the floor of the pocket is a new face: {after:?}");
    assert_eq!(after[0], before[0], "blue stays on the ledge");
    assert_eq!(after[1].0, 0xff0000);
    // and with the part mirrored, the faces that are there keep theirs
    ok(&mut a, &["undo", "undo", "undo", "mirror plane yz row L"]);
    let mirrored = painted_faces(&a, "L");
    assert_eq!(mirrored.iter().map(|f| f.0).collect::<Vec<_>>(), [0x0000ff, 0xff0000], "{}", a.note);
    // and a cut in the mirrored part (its sketch is given as the part stood before the mirror)
    pocket(&mut a, 10.0, [4.0, 9.0], 5.0);
    let cut = painted_faces(&a, "L");
    assert_eq!(cut.iter().map(|f| f.0).collect::<Vec<_>>(), [0x0000ff, 0xff0000], "{cut:?}");
    assert_eq!(cut[0], mirrored[0]);
    let _ = std::fs::remove_file(file);
}

// a part with face colours while OTHER parts come, go and are hidden, and after saving and
// opening the project
#[test]
fn face_colours_stay_while_other_parts_are_deleted_hidden_and_the_project_is_opened_again() {
    let l = [[0.0, 0.0], [30.0, 0.0], [30.0, 5.0], [15.0, 5.0], [15.0, 10.0], [0.0, 10.0]];
    let file = coloured_file("kept", &l, &[([22.0, 5.0], 0x0000ff), ([7.0, 10.0], 0xff0000)]);
    let mut a = app();
    ok(&mut a, &["rect from 0 0 to 10 10", "extrude height 5"]);
    a.script(&format!("step.open file \"{}\" name L", file.display())).unwrap();
    ok(&mut a, &["instance row L"]);
    let (faces, parts) = (painted_faces(&a, "L.1"), colours(&a));
    assert_eq!(faces.len(), 2, "{}", a.note);
    ok(&mut a, &["delete row Part.1", "hide row L.1", "show row L.1"]);
    assert_eq!(painted_faces(&a, "L.1"), faces);
    assert_eq!(colours(&a), without(&parts, &["Part.1"]));
    // a script keeps no copy of a STEP file: the store of this run is handed over
    let mut again = app();
    again.project.imports = a.project.imports.clone();
    again.load(&a.project.recipe().join("\n")).unwrap();
    assert_eq!(painted_faces(&again, "L.1"), faces);
    assert_eq!(colours(&again), colours(&a));
    ok(&mut a, &["undo", "undo", "undo"]);
    assert_eq!((painted_faces(&a, "L.1"), colours(&a)), (faces, parts));
    let _ = std::fs::remove_file(file);
}
