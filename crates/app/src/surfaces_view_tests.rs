// mesh.surfaces: the program makes a body, writes it as STL, the numbers of the file are rounded, the file is shown and asked
use crate::app::App;
use crate::settings::Settings;

fn ok(a: &mut App, cmd: &str) {
    assert!(a.run(cmd), "{cmd}: {}", a.note);
}

/// a post on a round plate with a fillet at its foot, as an STL file rounded to a grid
fn file(name: &str, grid: f32) -> std::path::PathBuf {
    let mut a = App::new(Settings::defaults());
    a.script("size 1000 700; circle at 0 0 radius 30; extrude height 5; sketch add on 1 face top; circle at 0 0 radius 10; extrude height 20; fillet radius 4 near 10 0 5");
    assert!(!a.note.starts_with('!') && a.project.list().contains("Part.1") && !a.project.list().contains("Part.2"), "{}", a.project.list());
    let f = std::env::temp_dir().join(format!("cadaster-surfaces-{name}-{}.stl", std::process::id()));
    a.script(&format!("stlall file \"{}\"", f.display()));
    let mut b = std::fs::read(&f).unwrap();
    for t in b[84..].chunks_exact_mut(50) {
        for n in t[12..48].chunks_exact_mut(4) {
            let v = f32::from_le_bytes([n[0], n[1], n[2], n[3]]);
            n.copy_from_slice(&((v / grid).round() * grid).to_le_bytes());
        }
    }
    std::fs::write(&f, b).unwrap();
    f
}

#[test]
fn a_written_part_is_read_back_with_its_surfaces() {
    let f = file("words", 0.002);
    let mut a = App::new(Settings::defaults());
    a.script("size 1000 700");
    ok(&mut a, &format!("stl.open file \"{}\" name Post", f.display()));
    let steps = a.project.recipe().len();
    ok(&mut a, "mesh.surfaces row \"Post.1\"");
    let said = a.note.clone();
    for w in ["3 planes", "2 cylinders", "1 torus", "radius 30", "radius 10", "radii 14 and 4, hollow", "steps of 0.002", "tolerance 0.00"] {
        assert!(said.contains(w), "{w} is missing: {said}");
    }
    assert!(!said.contains("free") && !said.contains("cone") && !said.contains("sphere"), "{said}");
    assert_eq!(a.project.recipe().len(), steps, "a question is no step");
    // straight from the file: the same words, nothing is shown for it
    ok(&mut a, "mesh.surfaces off");
    ok(&mut a, &format!("mesh.surfaces file \"{}\"", f.display()));
    assert!(a.note.contains("1 torus") && a.surfaces_words().is_none(), "{}", a.note);
    let _ = std::fs::remove_file(f);
}

#[test]
fn the_mesh_is_drawn_in_the_colours_of_the_kinds_and_the_mouse_says_the_patch() {
    let f = file("picture", 0.002);
    let mut a = App::new(Settings::defaults());
    a.script("size 1000 700");
    ok(&mut a, &format!("stl.open file \"{}\" name Post", f.display()));
    let i = a.project.find("Post.1").unwrap();
    let mesh = a.project.mesh_shown(i).unwrap().clone();
    assert!(a.surfaces_painted(i, &mesh, 1.0).is_none());
    a.mesh_surfaces_switch(i);
    let (p, colours) = a.surfaces_painted(i, &mesh, 1.0).unwrap();
    let kinds: std::collections::BTreeSet<u32> = p.face_of.iter().copied().collect();
    assert_eq!(kinds, [0, 1, 4].into());
    assert!(colours.len() == 6 && !p.edges.is_empty() && p.triangles == mesh.triangles);
    // from above: the middle of the picture is the top of the post
    a.script("view top; view fit all");
    a.moved(500.0 + a.tree_w() / 2.0, 380.0);
    assert!(a.surfaces_words().is_some_and(|w| w.starts_with("plane")), "{:?}", a.surfaces_words());
    // from the front, a little above the lower edge of what is seen: the plate
    let seen: Vec<String> = (200..690).step_by(4).filter_map(|y| { a.script("view front"); a.moved(500.0 + a.tree_w() / 2.0, f64::from(y)); a.surfaces_words() }).collect();
    assert!(seen.iter().any(|w| w.starts_with("cylinder, radius 30")) && seen.iter().any(|w| w.starts_with("torus, radii 14 and 4")) && seen.iter().any(|w| w.starts_with("cylinder, radius 10")), "{seen:?}");
    a.frame();
    // hidden, moved, taken away
    ok(&mut a, "hide row \"Post.1\"");
    assert!(a.surfaces_words().is_none());
    ok(&mut a, "show row \"Post.1\"");
    a.mesh_surfaces_switch(i);
    assert!(a.surfaces_painted(i, &mesh, 1.0).is_none() && a.note.contains("its own colour again"), "{}", a.note);
    let _ = std::fs::remove_file(f);
}

#[test]
fn a_large_mesh_is_looked_through_beside_the_window() {
    let f = file("beside", 0.002);
    let mut a = App::new(Settings::defaults());
    a.script("size 1000 700");
    ok(&mut a, &format!("stl.open file \"{}\" name Post", f.display()));
    a.builds_beside = true;
    let (net, name, pose, _) = a.project.recognise_net(Some("Post.1"), None, None, "mesh.surfaces").unwrap();
    assert!(a.surfaces_beside(net, name, pose, cadaster_kernel::SurfaceAsk::default()));
    let t = std::time::Instant::now();
    while !super::tick(&mut a).0 {
        assert!(t.elapsed().as_secs() < 60);
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    assert!(a.note.contains("1 torus"), "{}", a.note);
    let _ = std::fs::remove_file(f);
}

#[test]
fn what_it_cannot_do_it_says() {
    let mut a = App::new(Settings::defaults());
    for (cmd, why) in [("mesh.surfaces", "no mesh is shown"), ("mesh.surfaces within 0", "within is a number above 0"), ("mesh.surfaces bend 120", "bend is a number"), ("mesh.surfaces file \"nothing.stl\"", "no file"), ("mesh.surfaces colour red", "mesh.surfaces")] {
        assert!(!a.run(cmd) && a.note.contains(why), "{cmd}: {}", a.note);
    }
}
