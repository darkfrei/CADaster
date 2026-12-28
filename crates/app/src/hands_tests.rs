// tests of the log that keeps commands as they were written (hands.rs), of handles and of parameters: files, undo, added files, full files
use crate::app::App;
use crate::project::Kind;
use crate::settings::Settings;

fn app() -> App {
    let mut a = App::new(Settings::defaults());
    assert!(a.run("set files.commands luaml"));
    a
}

fn ok(a: &mut App, text: &str) {
    assert!(a.run(text), "{text}\n{}", a.note);
}

fn no(a: &mut App, text: &str, why: &str) {
    let was = (bodies(a), a.project.recipe().to_vec());
    assert!(!a.run(text) && a.note.contains(why), "{text}\n{}", a.note);
    assert_eq!((bodies(a), a.project.recipe().to_vec()), was, "{text}");
}

fn bodies(a: &App) -> Vec<(String, f64)> {
    a.project.nodes.iter().filter_map(|n| if let Kind::Part(d) = &n.kind { d.part.as_ref().map(|p| (n.name.clone(), p.volume)) } else { None }).collect()
}

/// the commands of the file, without its notes
fn text(a: &App) -> String {
    a.project_text().lines().filter(|l| !l.starts_with("--") && !l.starts_with('#')).map(|l| format!("{l}\n")).collect()
}

/// written, read, written again: the same file and the same bodies; and once more as a full file with its bodies
fn round(a: &mut App) {
    let t = a.project_text();
    let mut b = app();
    b.load(&t).unwrap_or_else(|e| panic!("{e}\n{t}"));
    assert_eq!(text(&b), text(a));
    assert_eq!(bodies(&b), bodies(a), "{t}");
    let d = std::env::temp_dir().join(format!("cadaster-hands-{}-{:?}.cdg", std::process::id(), std::thread::current().id()));
    std::fs::write(&d, a.full_bytes()).unwrap();
    let mut c = app();
    assert!(c.open_in_place(&d, "a.cdg") && !c.note.contains("built anew"), "{}", c.note);
    let _ = std::fs::remove_file(&d);
    assert_eq!((text(&c), bodies(&c), c.project.recipe()), (text(a), bodies(a), a.project.recipe()));
    // and it goes on in the same way: undo runs the commands again
    if a.project.recipe().len() > 1 {
        assert!(c.run("undo") && a.run("undo"), "{} {}", c.note, a.note);
        assert_eq!((text(&c), bodies(&c)), (text(a), bodies(a)));
    }
}

const BOX: &str = "params.wall = 2
params.width = 80
params.depth = 50
params.height = {\"mul\", \"wall\", 10}
outer = sketch:new { on = \"xy\", name = \"Outer\" }
sketch:rect { from = {0, 0}, to = {\"width\", params.depth} }
box = body:extrude { height = params.height, name = \"Box\" }
sketch:new { on = {\"top\", of = box}, mode = \"cut\" }
sketch:rect { from = {\"wall\", \"wall\"}, to = {{\"sub\", \"width\", \"wall\"}, {\"sub\", \"depth\", \"wall\"}} }
hollow = body:extrude { height = {\"sub\", \"height\", \"wall\"}, mode = \"cut\" }
rounding = body:fillet { radius = \"wall\", between = {{\"side\", of = box, line = 0}, {\"side\", of = box, line = 1}} }
body:change_fillet { step = rounding, radius = {\"mul\", \"wall\", 1.5} }
row:rename { row = box, name = \"Back Wall\" }
lid = row:copy { row = box, name = \"Lid\" }
row:place { row = lid, by = {0, 0, {\"add\", \"height\", 5}} }";

fn box_volume(wall: f64) -> f64 {
    let (h, r) = (10.0 * wall, 1.5 * wall);
    80.0 * 50.0 * h - (80.0 - 2.0 * wall) * (50.0 - 2.0 * wall) * (h - wall) - r * r * (1.0 - std::f64::consts::FRAC_PI_4) * h
}

#[test]
fn a_box_by_handles_and_parameters() {
    let mut a = app();
    ok(&mut a, BOX);
    assert_eq!(bodies(&a).iter().map(|b| b.0.as_str()).collect::<Vec<_>>(), ["Back Wall.1", "Lid.1"]);
    assert!(bodies(&a).iter().all(|b| (b.1 - box_volume(2.0)).abs() < 1e-6), "{:?} {}", bodies(&a), box_volume(2.0));
    let t = text(&a);
    for l in ["params.height = {\"mul\", \"wall\", 10}\n", "to = {\"width\", \"depth\"}", "box = body:extrude { height = \"height\", name = \"Box.1\"", "hollow = body:extrude", "step = rounding, radius = {\"mul\", \"wall\", 1.5}", "row = lid, by = {0, 0, {\"add\", \"height\", 5}}"] {
        assert!(t.contains(l), "{l} is not in\n{t}");
    }
    round(&mut a);
    // another value: all of it follows, one undo takes it back
    ok(&mut a, "param:set { wall = 3 }");
    assert!(bodies(&a).iter().all(|b| (b.1 - box_volume(3.0)).abs() < 1e-6), "{:?} {}", bodies(&a), box_volume(3.0));
    assert!(text(&a).contains("10}\nparam:set { wall = 3 }\nouter ="), "{}", text(&a));
    let mut b = app();
    b.load(&a.project_text()).unwrap();
    assert_eq!((bodies(&b), text(&b)), (bodies(&a), text(&a)));
    ok(&mut a, "undo");
    assert!(bodies(&a).iter().all(|b| (b.1 - box_volume(2.0)).abs() < 1e-6) && !text(&a).contains("param:set"));
    // the handles are bound after it as before
    ok(&mut a, "row:hide { row = lid }");
}

#[test]
fn all_or_nothing() {
    let mut a = app();
    ok(&mut a, BOX);
    no(&mut a, "param:set { wall = 25 }", "stays as it was");
    no(&mut a, "param:set { wal = 3 }", "is it wall?");
    no(&mut a, "param:set { wall = {\"mul\", \"height\", 2} }", "height -> wall");
    no(&mut a, "params.wall = 5", "is declared already");
    no(&mut a, "body:extrude { height = \"hight\" }", "is it height?");
    no(&mut a, "body:extrude { height = box }", "that is a handle");
    ok(&mut a, "param:set { wall = 2 }");
    assert!(a.note.contains("already"), "{}", a.note);
}

#[test]
fn handles_are_checked_before_anything_is_run() {
    let mut a = app();
    for (t, w) in [
        ("part:new { name = \"A\" }\nrow:hide { row = b }\nb = part:new {}", "line 2, column 18: b is used before it is bound; it is bound in line 3"),
        ("a = part:new {}\na = part:new {}", "line 2, column 1: a is bound already in line 1"),
        ("nut = part:new {}\nrow:hide { row = nux }", "nux stands without quotes and is no handle; is it nut?"),
        ("x = row:hide { row = \"A\" }", "row:hide makes nothing that could be called x"),
        ("sketch:circle { radius = r }", "r stands without quotes and is no handle"),
        ("r = 5", "params.r = 5"),
    ] {
        no(&mut a, t, w);
    }
    ok(&mut a, "nut = part:new { name = \"Nut\" }");
    no(&mut a, "nut = part:new {}", "bound already in this project");
    // undo frees the handle; what was deleted says so
    ok(&mut a, "undo");
    ok(&mut a, "nut = part:new {} row:delete { row = nut }");
    no(&mut a, "row:hide { row = nut }", "was deleted");
}

#[test]
fn several_things_and_one_of_them() {
    let mut a = app();
    ok(&mut a, "sketch:circle { radius = 3 } sketch:circle { at = {10, 0}, radius = 3 } sketch:circle { at = {20, 0}, radius = 3 }\npegs = body:extrude_each { height = 5, name = \"Peg\" }\nrow:place { row = pegs, by = {0, 0, 1} }\nrow:rename { row = {\"item\", of = pegs, id = 2}, name = \"Middle\" }");
    assert_eq!(bodies(&a).iter().map(|b| b.0.as_str()).collect::<Vec<_>>(), ["Peg.1", "Middle.1", "Peg.3"]);
    no(&mut a, "row:hide { row = {\"item\", of = pegs, id = 4} }", "pegs has 3 things");
    no(&mut a, "row:rename { row = pegs, name = \"X\" }", "stands for 3 rows");
    round(&mut a);
    let mut b = app();
    ok(&mut b, "sketch:circle { radius = 3 } sketch:circle { at = {10, 0}, radius = 3 } one, two = body:extrude_each { height = 5 } row:hide { row = two }");
    assert!(!b.run("sketch:new {} sketch:circle { radius = 1 } p, q = body:extrude { mode = \"new\", height = 1 }") && b.note.contains("2 handles (p, q) and 1 things"), "{}", b.note);
}

#[test]
fn every_maker_takes_a_name() {
    let mut a = app();
    ok(&mut a, "sketch:rect { from = {0, 0}, to = {5, 5} } body:extrude { height = 12, name = \"Plate\" } row:instance { row = \"Plate.1\", name = \"Twin\" } row:copy { row = \"Plate.1\", name = \"Second\" } part:new { name = \"Empty\" } sketch:new {} sketch:circle { radius = 2 } body:extrude { height = 3, name = \"Full\" }");
    let names: Vec<&str> = a.project.nodes.iter().map(|n| n.name.as_str()).collect();
    assert_eq!(names, ["Sketch.1", "Plate.1", "Twin.1", "Second.1", "Full.1", "Sketch.2"]);
    round(&mut a);
    for v in crate::verbs::VERBS.iter().filter(|v| matches!(v.makes, crate::verbs::Makes::Part | crate::verbs::Makes::Row | crate::verbs::Makes::Sketch)) {
        assert!(v.names.iter().any(|n| n.name == "name"), "{}:{} makes a thing and takes no name", v.space, v.verb);
    }
}

#[test]
fn what_the_window_makes_gets_a_handle_when_it_is_spoken_of() {
    let mut a = app();
    for l in ["part name Plate", "rect from 0 0 to 60 40", "extrude height 10", "sketch xy", "circle at 20 20 radius 5", "extrude new height 30", "rename row Part.1 to \"Стержень\"", "cut row Plate.1 by \"Стержень\"", "copy row Plate.1", "sketch xz name Unused"] {
        assert!(a.run(l), "{l}: {}", a.note);
    }
    let t = text(&a);
    for l in ["part_1 = part:new {", "part_4 = body:extrude { height = 30, mode = \"new\" }", "row:rename { row = part_4, name = \"Стержень.1\"", "body:cut { row = part_1, tool = part_4", "row:copy { row = part_1 }", "\nsketch:new { on = \"xz\", name = \"Unused.1\""] {
        assert!(t.contains(l), "{l} is not in\n{t}");
    }
    round(&mut a);
    // the setting: labels as before
    assert!(a.run("set files.handles off"));
    assert!(!text(&a).contains("part_1"), "{}", text(&a));
}

#[test]
fn an_undo_in_the_middle_and_old_lines_beside_commands() {
    let mut a = app();
    ok(&mut a, "a = part:new { name = \"A\" } s = sketch:new { on = \"xy\" } sketch:rect { sketch = s, from = {0, 0}, to = {10, 10} }");
    let t = text(&a);
    ok(&mut a, "body:extrude { sketch = s, height = 5 }");
    ok(&mut a, "undo");
    assert_eq!(text(&a), t);
    ok(&mut a, "extrude height 5");
    ok(&mut a, "row:instance { row = a, name = \"B\" }");
    // three lines inside, one step
    let n = a.project.nodes.len();
    ok(&mut a, "undo");
    assert_eq!(a.project.nodes.len(), n - 1);
    round(&mut a);
}

#[test]
fn an_added_file_keeps_its_handles_and_parameters_to_itself() {
    let d = std::env::temp_dir().join(format!("cadaster-add-{}.cdf", std::process::id()));
    let mut a = app();
    ok(&mut a, BOX);
    ok(&mut a, "param:set { wall = 3 }");
    std::fs::write(&d, a.project_text()).unwrap();
    let mut b = app();
    ok(&mut b, "params.wall = 7 box = part:new { name = \"Box\" } sketch:circle { radius = \"wall\" } body:extrude { height = 1 }");
    assert!(b.open_file(&d, "box.cdf"), "{}", b.note);
    let _ = std::fs::remove_file(&d);
    let v = bodies(&b);
    assert!(v.len() == 3 && (v[1].1 - box_volume(3.0)).abs() < 1e-6, "{v:?} {}", b.note);
    ok(&mut b, "row:hide { row = box }");
    round(&mut b);
}

#[test]
fn a_refused_command_with_handles_in_a_file() {
    let mut a = app();
    a.read_project("params.r = 3\nsketch:rect { from = {0, 0}, to = {20, 20} }\nbox = body:extrude { height = 5 }\nbad = body:fillet { row = box, radius = {\"mul\", \"r\", 100}, edges = {4} }\nrow:color { row = box, color = \"#102030\" }\n").unwrap();
    assert_eq!(a.project.refused_lines().len(), 1, "{:?}", a.project.refused_lines());
    let t = a.project_text();
    assert!(t.contains("-- refused: bad = body:fillet { row = box, radius = {\"mul\", \"r\", 100}, edges = {4} } --[[ line 4, column 49 ]] ## "), "{t}");
    let mut b = app();
    b.read_project(&t).unwrap();
    assert_eq!((text(&b), bodies(&b)), (text(&a), bodies(&a)));
}
