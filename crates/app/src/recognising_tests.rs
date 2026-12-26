// a closed mesh becomes a part: the round trip, what the line keeps, the refusals, the window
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
fn temp(name: &str) -> std::path::PathBuf {
    std::env::temp_dir().join(format!("cadaster-rc-{}-{name}", std::process::id()))
}

/// what a script makes, as an STL file
fn file(name: &str, script: &str) -> std::path::PathBuf {
    let f = temp(&format!("{name}.stl"));
    let mut b = app();
    b.script(script).unwrap();
    b.script(&format!("stlall file \"{}\"", f.display())).unwrap();
    assert!(f.is_file(), "{}", b.note);
    f
}

/// a text file of these triangles
fn text(name: &str, t: &[[[f64; 3]; 3]]) -> std::path::PathBuf {
    let f = temp(&format!("{name}.stl"));
    let lines: String = t.iter().map(|t| format!("facet normal 0 0 0\nouter loop\n{}endloop\nendfacet\n", t.iter().map(|p| format!("vertex {} {} {}\n", p[0], p[1], p[2])).collect::<String>())).collect();
    std::fs::write(&f, format!("solid x\n{lines}endsolid x\n")).unwrap();
    f
}

fn block(lo: [f64; 3], hi: [f64; 3]) -> Vec<[[f64; 3]; 3]> {
    let p = |k: usize| [0, 1, 2].map(|i| if k >> i & 1 == 1 { hi[i] } else { lo[i] });
    [[0, 2, 3, 1], [4, 5, 7, 6], [0, 1, 5, 4], [2, 6, 7, 3], [0, 4, 6, 2], [1, 3, 7, 5]].iter().flat_map(|q| [[p(q[0]), p(q[1]), p(q[2])], [p(q[0]), p(q[2]), p(q[3])]]).collect()
}

/// faces and volume, to the ninth place (the sum over the faces is a last digit off)
fn body(a: &App, name: &str) -> (usize, f64) {
    let p = a.part_of(a.project.find(name).unwrap()).unwrap();
    (p.faces, (p.volume * 1e9).round() / 1e9)
}

const L: &str = "poly points 0 0 50 0 50 8 8 8 8 40 0 40; ngon at 30 4 sides 6 across 5; ngon at 4 25 sides 6 across 4; extrude height 12";

#[test]
fn an_angle_comes_back_and_works_like_a_part() {
    let f = file("angle", L);
    let mut a = app();
    ok(&mut a, &format!("stl.open file \"{}\" name Angle", f.display()));
    ok(&mut a, "mesh.recognise");
    assert!(a.note.contains("new part Angle.2: 20 flat faces") && a.note.contains("Angle.1 is hidden") && a.note.contains("kinds flat"), "{}", a.note);
    let (faces, v) = body(&a, "Angle.2");
    let mut b = app();
    b.script(L).unwrap();
    let was = body(&b, "Part.1");
    // (the corners of the six-sided holes have 7 digits in the file)
    assert!(faces == was.0 && (v / was.1 - 1.0).abs() < 1e-7, "{v} {was:?}");
    let i = a.project.find("Angle.1").unwrap();
    assert!(!a.project.nodes[i].shown && a.project.mesh_row(i).is_some());
    // the line needs neither the file nor the mesh
    let line = a.project.recipe().last().unwrap().clone();
    assert!(line.starts_with("mesh.recognise row \"Angle.1\" kinds flat angle 0.1 within 0.001 as "), "{line}");
    let _ = std::fs::remove_file(&f);
    let mut c = app();
    ok(&mut c, &line);
    assert_eq!(body(&c, "Angle.1"), (faces, v));
    // a hole, a round, a face pulled out; and all of it once more from the lines
    ok(&mut c, "fillet radius 2 near 50 8 6");
    ok(&mut c, "sketch origin 0 0 12");
    ok(&mut c, "circle at 4 34 radius 2");
    ok(&mut c, "extrude cut height 5");
    ok(&mut c, "color hex #c04020 row \"Angle.1\"");
    let now = body(&c, "Angle.1");
    assert!(now.1 < v - 60.0, "{now:?}");
    let text = c.project.recipe().join("\n");
    let mut d = app();
    d.script(&text.replace('\n', "; ")).unwrap();
    assert_eq!(body(&d, "Angle.1"), now);
    ok(&mut d, "undo");
    let step = temp("angle.step");
    d.script(&format!("step file \"{}\" row \"Angle.1\"", step.display())).unwrap();
    assert!(std::fs::read_to_string(&step).unwrap().contains("MANIFOLD_SOLID_BREP("));
    let _ = std::fs::remove_file(&step);
    // a line that was damaged is refused
    let bad = line.replacen("as ", "as Q", 1);
    no(&mut d, &bad, "damaged");
}

#[test]
fn it_stands_where_the_mesh_stands() {
    let f = file("place", "rect from 0 0 to 20 10; extrude height 5");
    let mut a = app();
    ok(&mut a, &format!("stl.open file \"{}\" name M scale 2", f.display()));
    ok(&mut a, "turn row \"M.1\" axis z angle 90");
    ok(&mut a, "place row \"M.1\" dx 5 dy 0 dz 1");
    ok(&mut a, "measure box row \"M.1\"");
    let was = a.note.split("from").nth(1).unwrap().to_string();
    ok(&mut a, "mesh.recognise row \"M.1\" name Body");
    assert!((body(&a, "Body.1").1 - 8000.0).abs() < 1e-9);
    ok(&mut a, "measure box row \"Body.1\"");
    assert_eq!(a.note.split("from").nth(1).unwrap(), was);
    let line = a.project.recipe().iter().find(|l| l.starts_with("mesh.recognise")).unwrap().clone();
    assert!(line.contains("name \"Body.1\" exact_name pose "), "{line}");
    ok(&mut a, "undo");
    assert!(a.project.find("Body.1").is_err() && a.project.nodes[a.project.find("M.1").unwrap()].shown);
    // straight from the file, without a row for the mesh; the line keeps only the name of the file
    ok(&mut a, &format!("mesh.recognise file \"{}\" scale 2", f.display()));
    let line = a.project.recipe().last().unwrap().clone();
    assert!(line.starts_with("mesh.recognise file \"cadaster-rc-") && line.contains(" scale 2 kinds flat"), "{line}");
    let _ = std::fs::remove_file(f);
}

#[test]
fn a_hollow_part_and_a_round_one() {
    let f = file("hollow", "rect from 0 0 to 40 30; extrude height 20; shell thickness 3");
    let mut a = app();
    ok(&mut a, &format!("mesh.recognise file \"{}\" name Box", f.display()));
    let (n, v) = body(&a, "Box.1");
    assert!(n == 12 && (v - (24000.0 - 34.0 * 24.0 * 14.0)).abs() < 1e-6, "{n} {v}");
    let _ = std::fs::remove_file(f);
    let f = file("round", "circle at 0 0 radius 10; extrude height 20");
    ok(&mut a, &format!("mesh.recognise file \"{}\" name Pin", f.display()));
    let (n, v) = body(&a, "Pin.1");
    assert!(n > 14 && v < 6283.2 && v > 6100.0, "{n} {v}");
    let _ = std::fs::remove_file(f);
}

#[test]
fn what_is_refused_says_where() {
    let mut a = app();
    let mut t = block([0.0; 3], [10.0, 20.0, 30.0]);
    t.remove(0);
    let open = text("open", &t);
    let o = format!("file \"{}\"", open.display());
    no(&mut a, &format!("mesh.recognise {o}"), "it is not closed: 1 hole (3 sides, 10 x 20 x 0 mm, at ");
    assert!(a.note.contains("must be closed first") && a.note.contains("mesh.holes"), "{}", a.note);
    ok(&mut a, &format!("mesh.holes {o}"));
    assert!(a.note.contains("1 hole, 0 sides with") && a.note.contains("\nhole 1: 3 sides, size 10 20 0, at "), "{}", a.note);
    assert!(a.project.recipe().is_empty());
    let mut t = block([0.0; 3], [10.0; 3]);
    t.extend(block([20.0, 0.0, 0.0], [30.0, 10.0, 5.0]));
    let two = text("two", &t);
    let w = format!("file \"{}\"", two.display());
    no(&mut a, &format!("mesh.recognise {w}"), "2 separate bodies (1000, 500 mm3)");
    no(&mut a, &format!("mesh.recognise {w} shell 3"), "there is no body 3");
    ok(&mut a, &format!("mesh.recognise {w} shell 2 name One"));
    assert_eq!(body(&a, "One.1").1, 500.0);
    ok(&mut a, &format!("mesh.recognise {w} shell all name Both"));
    assert_eq!((body(&a, "Both.1").1, body(&a, "Both.2").1), (1000.0, 500.0));
    ok(&mut a, "set recognise.several all");
    ok(&mut a, &format!("mesh.recognise {w}"));
    // (one undo takes all of them)
    ok(&mut a, "undo");
    assert_eq!(a.project.nodes.len(), 3);
    ok(&mut a, &format!("mesh.holes {w}"));
    assert!(a.note.contains("closed, no holes"), "{}", a.note);
    // one box stuck through the other
    let mut t = block([0.0; 3], [10.0; 3]);
    t.extend(block([5.0, 5.0, 5.0], [15.0, 15.0, 15.0]));
    let cross = text("cross", &t);
    ok(&mut a, &format!("mesh.holes file \"{}\"", cross.display()));
    assert!(a.note.contains("\ncrossing 1: at "), "{}", a.note);
    for (l, says) in [("mesh.recognise", "no mesh is shown"), ("mesh.recognise row \"One.1\"", "is no mesh"), ("mesh.recognise kinds round", "kinds: flat, not round"), ("mesh.recognise file x.stl angle 60", "below 45"), ("mesh.recognise within", "within needs"), ("mesh.recognise file nowhere.stl", "no file nowhere.stl"), ("mesh.recognise row A file b", "not both"), ("mesh.recognise loose", "not understood")] {
        no(&mut a, l, says);
    }
    for (l, says) in [("set recognise.kinds round", ""), ("set recognise.angle_deg 0", "above 0"), ("set recognise.within_mm -1", "above 0")] {
        assert!(!a.run(l) && a.note.contains(says), "{l} -> {}", a.note);
    }
    for f in [open, two, cross] { let _ = std::fs::remove_file(f); }
}

#[test]
fn the_window_offers_it() {
    let f = file("window", "rect from 0 0 to 20 10; extrude height 5");
    let mut a = app();
    a.script("size 1300 800").unwrap();
    ok(&mut a, &format!("stl.open file \"{}\" name M", f.display()));
    let i = a.project.find("M.1").unwrap();
    (a.picked, a.picks) = (Some(i), vec![i]);
    assert!(a.tools_open((300.0, 300.0), (300.0, 300.0), None, None));
    let b = crate::app::right_menu::Button::Recognise;
    let r = a.tool_boxes().into_iter().find(|x| x.0 == b).unwrap().1;
    assert!(a.tools_press(r[0] + 5.0, r[1] + 5.0, "left"));
    assert_eq!(body(&a, "M.2"), (6, 1000.0));
    // the panel (the undo of the window, which lets go of what is selected)
    a.key('z');
    assert!(a.form_named("tool.recognise", "Of a mesh"));
    let _ = a.frame();
    // the full file keeps the body too
    ok(&mut a, "mesh.recognise row \"M.1\"");
    let g = temp("window.cdg");
    a.script(&format!("save file \"{}\"", g.display())).unwrap();
    let mut b = app();
    b.script(&format!("open file \"{}\"", g.display())).unwrap();
    assert_eq!(body(&b, "M.2"), (6, 1000.0), "{}", b.note);
    for p in [f, g] { let _ = std::fs::remove_file(p); }
}
