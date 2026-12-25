// `sweep`: the command, the log, undo, files, refusals (the shapes: kernel tests/sweep.rs)
use crate::app::App;
use crate::settings::Settings;
use std::f64::consts::PI;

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

#[track_caller]
fn near(a: f64, b: f64) {
    assert!((a / b - 1.0).abs() < 1e-9, "{a} {b}");
}

// a closed path 60 x 40 with a round end, and a profile on a plane across its first line
const TWO: &str = "sketch xy name Path; poly points 0 0 60 0 arc 60 40 around 60 20 left points 0 40; sketch origin 20 0 0 normal 1 0 0 x_axis 0 1 0 name Bar; rect from -2 -1 to 2 1";

#[test]
fn a_new_part_and_its_line() {
    let mut a = app(&format!("{TWO}; sweep profile Bar along Path"));
    let want = 8.0 * (60.0 + 60.0 + 40.0 + 20.0 * PI);
    near(volume(&a, "Part.1"), want);
    assert!(a.note.contains("closed path") && a.note.contains("2 sharp corners"), "{}", a.note);
    assert_eq!(a.project.recipe().last().unwrap(), "sweep profile \"Bar.1\" along \"Path.1\" seat drawn keep square");
    let mut b = app("");
    b.load(&a.project_text()).unwrap();
    assert_eq!((b.project.list(), volume(&b, "Part.1")), (a.project.list(), volume(&a, "Part.1")));
    ok(&mut a, "undo");
    assert_eq!(a.project.nodes.len(), 2);
    // by its zero point: the profile lies wherever it was drawn
    ok(&mut a, "sketch xy name Tube; circle radius 3; circle radius 2");
    ok(&mut a, "sketch xy name Way; chain points 0 0 50 0 50 40");
    ok(&mut a, "sweep profile Tube along Way seat zero round 10");
    near(volume(&a, "Part.1"), 5.0 * PI * (90.0 - 20.0 + 5.0 * PI));
}

#[test]
fn along_edges_and_round_a_face() {
    // a block with a window; the frame round the window, added
    let block = "part name Wall; rect from -30 -20 to 30 20; extrude height 6; sketch cut on 1 face top; poly points -12 -8 12 -8 arc 15 -5 around 12 -5 left points 15 5 arc 12 8 around 12 5 left points -12 8 arc -15 5 around -12 5 left points -15 -5 arc -12 -8 around -12 -5 left; extrude height 6 cut";
    let l = 2.0 * (24.0 + 10.0) + 6.0 * PI;
    // the profile: 2 outside the edge of the window, 1 inside, from 1 below to 2 above the face
    let bead = "sketch origin 0 -8 6 normal 1 0 0 x_axis 0 1 0 name Bead; rect from -2 -1 to 1 2";
    let mut a = app(&format!("{block}; {bead}; activate row Wall; sweep add profile Bead along near 0 -8 6 of Wall"));
    let (base, made) = (2400.0 * 6.0 - (30.0 * 16.0 - (4.0 - PI) * 9.0) * 6.0, volume(&a, "Wall.1"));
    // what stands out of the wall: 3 x 2 above it all round, 1 x 1 inside the window (their middles 0.5 outside, 0.5 inside)
    near(made, base + 6.0 * (l + PI) + (l - PI));
    assert!(a.project.recipe().last().unwrap().ends_with("along near 0 -8 6 of \"Wall.1\" chain on seat drawn keep square"), "{:?}", a.project.recipe().last());
    let text = a.project_text();
    ok(&mut a, "undo");
    near(volume(&a, "Wall.1"), base);
    // the same edges as the first hole of the face
    ok(&mut a, "sweep row Wall add profile Bead along face near -25 0 6 hole 1 of Wall");
    near(volume(&a, "Wall.1"), made);
    let mut b = app("");
    b.load(&text).unwrap();
    near(volume(&b, "Wall.1"), made);
    // a groove along the outer edge, the profile by its zero point: right of the path is outside
    ok(&mut a, "sketch xy name Groove; rect from -1 -1 to 2 2");
    ok(&mut a, "sweep row Wall cut profile Groove along face near -25 0 6 of Wall seat zero");
    assert!(volume(&a, "Wall.1") < made && a.note.contains("4 sharp corners"), "{}", a.note);
}

#[test]
fn what_is_refused_and_leaves_all_as_it_was() {
    let mut a = app(&format!("{TWO}; sketch xy name Fork; line from 0 0 to 10 0; line from 10 0 to 20 0; line from 10 0 to 10 9; sketch origin 0 0 5 name Flat; circle radius 1; sketch xy name Gap; line from 0 0 to 10 0; line from 12 0 to 20 0; part name P; rect from 0 0 to 5 5; extrude height 5"));
    for (line, says) in [
        ("sweep profile Bar", "the path is missing"),
        ("sweep along Path", "the profile is missing"),
        ("sweep profile Bar along Bar", "is the profile and the path"),
        ("sweep profile Bar along Fork", "branches there"),
        ("sweep profile Flat along Gap seat zero", "do not hang together"),
        ("sweep profile Flat along Path", "does not go squarely"),
        ("sweep profile Bar along edge 99 of P", "has no edge 99"),
        ("sweep profile Bar along near 0 0 0 of P", "equally near"),
        ("sweep profile Bar along face 1 hole 1 of P", "there is no hole 1"),
        ("sweep profile Bar along Path round 50", "do not fit"),
        ("sweep profile Bar along Path keep sideways", "square or upright"),
        ("sweep row P profile Bar along Path", "add or cut"),
        ("sweep profile Path along Path", "is the profile and the path"),
    ] {
        let was = (a.project.list(), a.project.recipe().len());
        a.run(line);
        assert!(a.note.starts_with('!') && a.note.contains(says), "{line}: {}", a.note);
        assert_eq!(was, (a.project.list(), a.project.recipe().len()), "{line}");
    }
}

#[test]
fn the_panel_writes_the_line() {
    let mut a = app(TWO);
    assert!(a.form_named("tool.sweep", "Along a sketch"));
    a.form_set(0, "Bar.1");
    a.form_set(1, "Path.1");
    assert_eq!(a.form_command().unwrap(), "sweep profile \"Bar.1\" along \"Path.1\"");
    ok(&mut a, "key enter");
    assert!(volume(&a, "Part.1") > 0.0);
}
