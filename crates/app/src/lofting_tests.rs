// `loft`: the command, the log, undo, files, refusals (the shapes: kernel tests/loft.rs)
use crate::app::App;
use crate::settings::Settings;

fn app(text: &str) -> App {
    let mut a = App::new(Settings::defaults());
    a.script("size 1300 800").unwrap();
    text.split(';').map(str::trim).filter(|l| !l.is_empty()).for_each(|l| ok(&mut a, l));
    a
}

#[track_caller]
fn ok(a: &mut App, l: &str) {
    if let Err(e) = a.script(l) {
        panic!("{l}: {e}");
    }
    assert!(!a.note.starts_with('!'), "{l}: {}", a.note);
}

fn volume(a: &App, name: &str) -> f64 {
    let i = a.project.nodes.iter().position(|n| n.name == name).unwrap_or_else(|| panic!("no {name}"));
    a.project.doc_at(i).unwrap().part.as_ref().unwrap().volume
}

const TWO: &str = "sketch xy name A; rect from -20 -20 to 20 20; sketch origin 0 0 30 name B; rect from -10 -10 to 10 10";

fn near(a: f64, b: f64) {
    assert!((a / b - 1.0).abs() < 1e-9, "{a} {b}");
}

#[test]
fn a_new_part_and_its_line() {
    let mut a = app(&format!("{TWO}; loft through A B"));
    near(volume(&a, "Part.1"), 28000.0);
    assert!(a.note.contains("smooth, 4 walls") && a.note.contains("6 faces"), "{}", a.note);
    // every choice stands in the line, so another setting does not change the file
    assert_eq!(a.project.recipe().last().unwrap(), "loft through \"A.1\" \"B.1\" smooth match corners");
    ok(&mut a, "set loft.between ruled");
    let b = {
        let mut b = app("");
        b.load(&a.project_text()).unwrap();
        b
    };
    assert_eq!((b.project.list(), volume(&b, "Part.1")), (a.project.list(), volume(&a, "Part.1")));
    a.run("undo");
    assert!(a.project.nodes.len() == 2, "{}", a.note);
    // an empty part that waits is filled and keeps its name; the sketches selected in the tree, in their order
    ok(&mut a, "part name Hood");
    ok(&mut a, "select row \"A.1\" \"B.1\"");
    ok(&mut a, "loft match length");
    near(volume(&a, "Hood.1"), 28000.0);
    assert_eq!(a.project.recipe().last().unwrap(), "loft through \"A.1\" \"B.1\" ruled match length");
    // later steps go on it
    a.run("fillet radius 2 near 10 0 30");
    assert!(!a.note.starts_with('!') && volume(&a, "Hood.1") < 28000.0, "{}", a.note);
}

#[test]
fn a_step_of_a_part() {
    let a = app(&format!("part name Block; rect from -25 -25 to 25 25; extrude height 30; {TWO}; loft row Block cut through A B ruled"));
    near(volume(&a, "Block.1"), 75000.0 - 28000.0);
    assert!(a.project.list().contains("cut by a loft (A.1, B.1)"), "{}", a.project.list());
    let a = app("part name Foot; rect from -20 -20 to 20 20; extrude height 5; sketch origin 0 0 5 name A; rect from -15 -15 to 15 15; sketch origin 0 0 25 name B; circle radius 5; activate row Foot; loft add through A B");
    let v = volume(&a, "Foot.1");
    assert!(v > 8000.0 + 5000.0 && v < 8000.0 + 18000.0, "{v}");
    // the part stands somewhere else, turned: the loft is where its sketches are
    let a = app(&format!("part name Block; rect from -25 -25 to 25 25; extrude height 30; turn row Block axis z angle 90 center 0 0 0; place row Block dx 5; {TWO}; loft row Block cut through A B"));
    near(volume(&a, "Block.1"), 75000.0 - 28000.0);
}

#[test]
fn what_is_refused_and_leaves_all_as_it_was() {
    let mut a = app(&format!("{TWO}; circle at 40 0 radius 3; sketch origin 0 0 50 name C; rect from -9 -9 to 9 9; circle radius 2; sketch origin 0 0 70 name D; line from 0 0 to 5 5; sketch origin 0 0 90 name E; circle radius 4; part name P; rect from 0 0 to 5 5; extrude height 5"));
    for (line, says) in [
        ("loft through A B", "2 closed outlines"),
        ("loft through A C", "has holes in it"),
        ("loft through A D", "no closed outline"),
        ("loft through A", "two or more"),
        ("loft through A A", "named twice"),
        ("loft through A P", "is no sketch"),
        ("loft through A Nowhere", "Nowhere"),
        ("loft through A E tie 1 2 3", "4 numbers, not 3"),
        ("loft through A E tie 0 0 4 0", "beside the outline"),
        ("loft row P through A E", "add or cut"),
        ("loft row P cut through A E sideways", "sideways"),
        ("loft row P add through E D", "no closed outline"),
    ] {
        let was = (a.project.list(), a.project.recipe().len());
        a.run(line);
        assert!(a.note.starts_with('!') && a.note.contains(says), "{line}: {}", a.note);
        assert_eq!(was, (a.project.list(), a.project.recipe().len()), "{line}");
    }
    // nothing there to cut
    let mut a = app("part name P; rect from 0 0 to 5 5; extrude height 5; sketch origin 100 0 0 name F; circle radius 2; sketch origin 100 0 9 name G; circle radius 3");
    a.run("loft row P cut through F G");
    assert!(a.note.starts_with('!') && a.note.contains("nothing is cut"), "{}", a.note);
    near(volume(&a, "P.1"), 125.0);
}

#[test]
fn the_panel_writes_the_line() {
    let mut a = app(TWO);
    assert!(a.form_named("tool.loft", "New part"));
    ok(&mut a, "key esc");
    ok(&mut a, "select row \"A.1\" \"B.1\"");
    assert!(a.form_named("tool.loft", "Selected"));
    ok(&mut a, "key enter");
    assert!(!a.note.starts_with('!'), "{}", a.note);
    near(volume(&a, "Part.1"), 28000.0);
}
