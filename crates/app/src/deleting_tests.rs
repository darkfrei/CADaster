// deleting faces in the program (deleting.rs, doc_delete.rs): the command, the history, the files, bodies from STEP files, and the window: clicks,
// the frame, the key Delete, the menu. CADASTER_SHOTS=<folder> writes pictures.
use crate::app::App;
use crate::settings::Settings;
use std::f64::consts::PI;

fn app(cmds: &str) -> App {
    let mut a = App::new(Settings::defaults());
    a.script("size 1300 800").unwrap();
    ok(&mut a, cmds);
    a
}
fn ok(a: &mut App, cmds: &str) {
    for c in cmds.split(';').map(str::trim).filter(|c| !c.is_empty()) {
        assert!(a.run(c), "{c}: {}", a.note);
    }
}
fn no(a: &mut App, cmd: &str, part: &str) {
    let (was, log) = (vol(a), a.project.recipe().len());
    assert!(!a.run(cmd) && a.note.contains(part), "{cmd}: {}", a.note);
    assert_eq!((vol(a), a.project.recipe().len()), (was, log), "{cmd}");
}
fn vol(a: &App) -> f64 {
    a.project.nodes.iter().filter_map(|n| n.kind.part()).filter_map(|d| d.part.as_ref()).map(|p| p.volume).next().unwrap_or(0.0)
}
fn holds(a: &App, want: f64) {
    assert!((vol(a) - want).abs() < 1e-7 * want, "{} is not {want}: {}", vol(a), a.note);
}
fn go(a: &mut App, s: &str) {
    a.script(s).unwrap();
}
fn seen(a: &App, p: [f64; 3]) -> [f64; 3] {
    a.view.at(&p, a.size.0, a.size.1)
}
fn click(a: &mut App, p: [f64; 3]) {
    let q = seen(a, p);
    go(a, &format!("click {} {}", q[0], q[1]));
}
const DELETE: &str = "key u+7f";

fn shot(a: &mut App, name: &str) {
    let _ = a.frame();
    if let Ok(dir) = std::env::var("CADASTER_SHOTS") {
        go(a, &format!("shot {dir}/{name}.ppm"));
    }
}
/// a frame round these points, drawn from the left top to the right bottom (or the other way), beside what was selected
fn frame(a: &mut App, points: &[[f64; 3]], back: bool, name: &str) {
    let q: Vec<[f64; 3]> = points.iter().map(|p| seen(a, *p)).collect();
    let (lo, hi) = ([0, 1].map(|k| q.iter().map(|p| p[k]).fold(f64::MAX, f64::min) - 4.0), [0, 1].map(|k| q.iter().map(|p| p[k]).fold(f64::MIN, f64::max) + 4.0));
    let (s, e) = if back { (hi, lo) } else { (lo, hi) };
    a.forget();
    a.moved(s[0], s[1]);
    a.press(s[0], s[1], "left");
    a.moved((s[0] + e[0]) / 2.0, (s[1] + e[1]) / 2.0);
    a.moved(e[0], e[1]);
    if !name.is_empty() {
        shot(a, name);
    }
    a.release("left");
}
fn replays(a: &App) {
    let mut b = App::new(Settings::defaults());
    b.load(&a.project_text()).unwrap();
    assert_eq!(vol(&b), vol(a));
}

/// 60 x 40 x 12, a hole of 8 with a counterbore of 14 x 4, a pocket 12 x 20 x 5, a fillet of 2 on the front edge of the top
const PLATE: &str = "rect from 0 0 to 60 40; extrude height 12; sketch cut on 1 face top; circle at 15 20 radius 7; extrude height 4 cut; sketch cut on 2 face top; circle at 15 20 radius 4; extrude height 20 cut; \
    sketch cut on 1 face top; rect from 32 10 to 44 30; extrude height 5 cut; fillet radius 2 between 1 top 1 side 0; \
    delete row Sketch.1; delete row Sketch.2; delete row Sketch.3; delete row Sketch.4";
const WHOLE: f64 = 28800.0;
fn hole() -> f64 { PI * (49.0 * 4.0 + 16.0 * 8.0) }
const POCKET: f64 = 1200.0;
fn fillet() -> f64 { 60.0 * (4.0 - PI) }

#[test]
fn a_step_that_deletes_faces() {
    let mut a = app(PLATE);
    let v = WHOLE - hole() - POCKET - fillet();
    holds(&a, v);
    ok(&mut a, "delete face near 19 20 3");
    assert!(a.note.contains("the hole of diameter 8; its counterbore stays as a pocket of diameter 14, depth 4"), "{}", a.note);
    holds(&a, v + PI * 16.0 * 8.0);
    assert!(a.project.list().contains("6 delete 1 face (the hole of diameter 8)"), "{}", a.project.list());
    replays(&a);
    // undo takes the step away, and only it
    ok(&mut a, "undo");
    holds(&a, v);
    // an edge: the fillet that it borders; a sharp one is refused
    let rows = a.project.part_doc().edge_rows(None).unwrap();
    let on = |y: f64, z: f64| rows.iter().find(|r| r.points.iter().all(|p| (p[1] - y).abs() < 1e-6 && (p[2] - z).abs() < 1e-6)).unwrap().id;
    let (soft, sharp) = (on(2.0, 12.0), on(40.0, 12.0));
    no(&mut a, &format!("delete face edge {sharp}"), "a sharp edge cannot be deleted");
    ok(&mut a, &format!("delete face edge {soft}"));
    holds(&a, v + fillet());
    // the numbers that the first one had are gone; the faces round it can still be named
    no(&mut a, "delete face 99", "there is no face 99");
    no(&mut a, "delete face", "which faces");
    no(&mut a, "delete face x", "no number of a face");
    no(&mut a, "delete face near 1 2", "near needs a point");
    no(&mut a, "delete face near 0 20 6", "the faces round it do not meet");
    // `delete` alone is still the word for rows
    ok(&mut a, "delete row \"Part.1\"");
    assert_eq!(vol(&a), 0.0);
}

#[test]
fn an_earlier_step_changed_later_finds_the_faces_again() {
    let mut a = app("rect from 0 0 to 60 40; extrude height 12; sketch cut on 1 face top; circle at 15 20 radius 4; extrude height 5 cut; sketch cut on 1 face top; circle at 40 20 radius 4; extrude height 6 cut; \
        delete row Sketch.1; delete row Sketch.2; delete row Sketch.3; delete face near 19 20 9 near 15 20 7");
    holds(&a, WHOLE - PI * 16.0 * 6.0);
    // the plate gets thicker: the hole that is deleted stands higher now, and it is still that hole
    ok(&mut a, "edit sketch 1; extrude height 14");
    holds(&a, 60.0 * 40.0 * 14.0 - PI * 16.0 * 6.0);
    // deeper: its floor lies lower
    ok(&mut a, "edit sketch 2; extrude height 7 cut");
    holds(&a, 60.0 * 40.0 * 14.0 - PI * 16.0 * 6.0);
    replays(&a);
}

#[test]
fn a_body_from_a_step_file_loses_its_faces_too() {
    let dir = std::env::temp_dir().join(format!("cadaster-delete-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("plate.step");
    let mut a = app(PLATE);
    go(&mut a, &format!("stepall file {}", file.display()));
    let mut a = app(&format!("step.open file \"{}\" name U", file.display()));
    let v = WHOLE - hole() - POCKET - fillet();
    holds(&a, v);
    go(&mut a, "ui view.fit");
    shot(&mut a, "step-1-read");
    // the floor of the counterbore: a hole of its diameter
    click(&mut a, [15.0, 25.5, 8.0]);
    go(&mut a, DELETE);
    assert!(a.note.contains("it is a hole of diameter 14 now, through"), "{}", a.note);
    holds(&a, WHOLE - PI * 49.0 * 12.0 - POCKET - fillet());
    shot(&mut a, "step-2-floor-of-the-counterbore-deleted");
    // the pocket, by a frame round it, and the hole and the fillet with a click each
    let rim = [[32.0, 10.0, 12.0], [44.0, 10.0, 12.0], [44.0, 30.0, 12.0], [32.0, 30.0, 12.0], [32.0, 10.0, 7.0], [44.0, 10.0, 7.0], [44.0, 30.0, 7.0], [32.0, 30.0, 7.0]];
    frame(&mut a, &rim, false, "step-3-frame-round-the-pocket");
    assert!(a.note.contains("selected: 5 faces of U"), "{}", a.note);
    a.ctrl = true;
    click(&mut a, [30.0, 0.6, 11.4]);
    assert_eq!(a.chosen.faces.len(), 6, "{}", a.note);
    a.ctrl = false;
    shot(&mut a, "step-4-six-faces-selected");
    go(&mut a, DELETE);
    assert!(a.note.contains("deleted 6 faces") && a.note.contains("a pocket of 5 faces") && a.note.contains("the fillet of radius 2"), "{}", a.note);
    holds(&a, WHOLE - PI * 49.0 * 12.0);
    shot(&mut a, "step-5-pocket-and-fillet-deleted");
    // a step of the read part like any other: undo, and the log again
    let log = a.project.recipe();
    assert!(log.last().unwrap().starts_with("delete face "), "{log:?}");
    ok(&mut a, "undo; undo");
    holds(&a, v);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn delete_on_a_clicked_face() {
    let mut a = app(PLATE);
    let v = WHOLE - hole() - POCKET - fillet();
    go(&mut a, "key esc; ui view.fit");
    shot(&mut a, "plate-1-before");
    // nothing selected: nothing happens, and the line says what to do
    a.forget();
    let log = a.project.recipe().len();
    go(&mut a, DELETE);
    assert!(a.note.starts_with("! nothing is selected: click a face"), "{}", a.note);
    assert_eq!(a.project.recipe().len(), log);
    // the owner's case: the part is selected already (a click on it before), then a click on its fillet. Up to 0.0.81 that click took the part
    // out of the selection and Delete found nothing
    click(&mut a, [50.0, 35.0, 12.0]);
    assert!(!a.picks.is_empty());
    click(&mut a, [30.0, 0.6, 11.4]);
    assert_eq!((a.picks.len(), a.chosen.faces.len()), (1, 1), "{}", a.note);
    shot(&mut a, "plate-2-fillet-selected");
    go(&mut a, DELETE);
    assert!(a.note.contains("deleted 1 face: the fillet of radius 2; the edge is sharp again"), "{}", a.note);
    holds(&a, v + fillet());
    // a second click on the same face lets it go, and Delete does nothing
    click(&mut a, [50.0, 35.0, 12.0]);
    click(&mut a, [50.0, 35.0, 12.0]);
    assert!(a.chosen.faces.is_empty() && a.picks.is_empty(), "{}", a.note);
    // Shift adds a face as Ctrl does, and takes it out
    click(&mut a, [15.0, 25.5, 8.0]);
    a.shift = true;
    click(&mut a, [50.0, 35.0, 12.0]);
    assert_eq!(a.chosen.faces.len(), 2);
    click(&mut a, [50.0, 35.0, 12.0]);
    a.shift = false;
    assert_eq!((a.chosen.faces.len(), a.picks.len()), (1, 1));
    // what cannot go is refused and nothing changes
    let was = vol(&a);
    click(&mut a, [50.0, 0.0, 5.0]);
    go(&mut a, DELETE);
    assert!(a.note.starts_with('!') && a.note.contains("do not meet") && a.note.contains("The part stays as it was"), "{}", a.note);
    assert_eq!(vol(&a), was);
    // the menu of a face (the list of words)
    a.set.put_quiet("view.right_menu", "list");
    let q = seen(&a, [15.0, 25.5, 8.0]);
    go(&mut a, &format!("rclick {} {}", q[0], q[1]));
    let (on, ..) = a.menu.unwrap();
    assert!(a.menu_items(on).iter().any(|m| m == crate::deleting::MENU));
    a.menu = None;
    a.menu_do(on, crate::deleting::MENU);
    holds(&a, WHOLE - PI * 49.0 * 12.0 - POCKET);
    // the part itself, picked in the tree: Delete is what it was
    let node = a.project.find("Part.1").unwrap();
    let row = (0..60).map(|k| a.bar_h() + 6.0 + 10.0 * f64::from(k)).find(|y| a.tree_row(*y) == Some(Some(node))).unwrap();
    go(&mut a, &format!("click 120 {row}"));
    assert!(a.chosen.faces.is_empty() && a.picked == Some(node), "{}", a.note);
    go(&mut a, DELETE);
    assert!(a.note.contains("Part.1 deleted"), "{}", a.note);
}

#[test]
fn a_frame_takes_the_faces_in_it() {
    let mut a = app(PLATE);
    go(&mut a, "key esc; ui view.fit");
    let rim = [[32.0, 10.0, 12.0], [44.0, 10.0, 12.0], [44.0, 30.0, 12.0], [32.0, 30.0, 12.0], [32.0, 10.0, 7.0], [44.0, 10.0, 7.0], [44.0, 30.0, 7.0], [32.0, 30.0, 7.0]];
    // from left to right: wholly inside, also what lies behind (the walls that look away)
    frame(&mut a, &rim, false, "plate-3-frame");
    assert_eq!(a.chosen.faces.len(), 5, "{}", a.note);
    assert!(a.note.contains("wholly inside the frame"), "{}", a.note);
    let view = a.view.clone();
    // from right to left: also what it only touches (the top, the bottom, ...)
    frame(&mut a, &rim, true, "");
    assert!(a.chosen.faces.len() > 5 && a.note.contains("in or on the frame"), "{}", a.note);
    // the setting: wholly inside always
    a.script("set mouse.frame_rule inside").unwrap();
    frame(&mut a, &rim, true, "");
    assert_eq!(a.chosen.faces.len(), 5);
    assert_eq!(format!("{:?}", a.view.turn), format!("{:?}", view.turn), "the view did not turn");
    go(&mut a, DELETE);
    holds(&a, WHOLE - hole() - fillet());
    shot(&mut a, "plate-4-pocket-deleted");
    // an empty frame, and a frame that is switched off
    frame(&mut a, &[[50.0, 35.0, 12.0], [52.0, 37.0, 12.0]], false, "");
    assert!(a.note.contains("nothing selected"), "{}", a.note);
    a.script("set mouse.frame off").unwrap();
    frame(&mut a, &rim, false, "");
    assert!(a.chosen.from.is_none());
    // a plain drag never turns the view (up to 0.0.87 it did with this setting)
    a.script("set mouse.frame ctrl").unwrap();
    let was = format!("{:?}", a.view.turn);
    go(&mut a, "drag 700 400 800 450");
    assert_eq!(format!("{:?}", a.view.turn), was);
    replays(&a);
}

#[test]
fn a_shaft_with_a_groove_and_fillets() {
    let mut a = app("sketch xz; poly points 0 0 12 0 12 20 9 20 9 26 12 26 12 60 0 60; revolve");
    let v = vol(&a);
    let rows = a.project.part_doc().edge_rows(None).unwrap();
    // both rims of the shaft
    let rims: Vec<String> = rows.iter().filter(|r| r.round.is_some_and(|(c, x)| (x - 12.0).abs() < 1e-9 && (c[2].abs() < 1e-9 || (c[2] - 60.0).abs() < 1e-9))).map(|r| r.id.to_string()).collect();
    assert_eq!(rims.len(), 2);
    ok(&mut a, &format!("fillet radius 2 edge {}; delete row Sketch.1", rims.join(" ")));
    go(&mut a, "key esc; ui view.fit");
    shot(&mut a, "shaft-1-before");
    let rounded = vol(&a);
    // the groove by a frame round it, the upper fillet by a click more
    let r = 12.0;
    let ring: Vec<[f64; 3]> = [20.0, 26.0].iter().flat_map(|z| (0..24).map(move |k| { let t = f64::from(k) * PI / 12.0; [r * t.cos(), r * t.sin(), *z] })).collect();
    frame(&mut a, &ring, false, "shaft-2-frame");
    assert_eq!(a.chosen.faces.len(), 3, "{}", a.note);
    go(&mut a, DELETE);
    assert!(a.note.contains("the groove down to diameter 18"), "{}", a.note);
    holds(&a, rounded + PI * (144.0 - 81.0) * 6.0);
    shot(&mut a, "shaft-3-groove-deleted");
    let e = 0.5f64.sqrt() * (10.0 + 2.0 * 0.5f64.sqrt());
    // the side that is seen
    let t = &a.view.turn[2];
    let (x, y) = (t[0] / t[0].hypot(t[1]), t[1] / t[0].hypot(t[1]));
    let out = e * 2f64.sqrt();
    click(&mut a, [out * x, out * y, 58.0 + 2f64.sqrt()]);
    go(&mut a, DELETE);
    assert!(a.note.contains("the fillet of radius 2; the edge is sharp again"), "{}", a.note);
    shot(&mut a, "shaft-4-upper-fillet-deleted");
    ok(&mut a, "delete face near 11.4 0 0.6");
    holds(&a, PI * 144.0 * 60.0);
    assert!(vol(&a) > v);
    replays(&a);
}

#[test]
fn mirrored_parts_and_faces_of_other_parts() {
    // a mirror: the face that is clicked is found in the body of the steps
    let mut a = app(&format!("{PLATE}; mirror plane yz row \"Part.1\""));
    go(&mut a, "key esc; ui view.fit");
    click(&mut a, [-30.0, 0.6, 11.4]);
    go(&mut a, DELETE);
    assert!(a.note.contains("the fillet of radius 2"), "{}", a.note);
    holds(&a, WHOLE - hole() - POCKET);
    // a hole that another part cuts is no face of this one
    let mut a = app("part name Plate; rect from 0 0 to 60 40; extrude height 12; part name Pin; sketch origin 0 0 -5 normal 0 0 1; circle at 30 20 radius 5; extrude height 30; cut row \"Plate.1\" by \"Pin.1\"; hide row \"Pin.1\"");
    let was = vol(&a);
    holds(&a, WHOLE - PI * 25.0 * 12.0);
    go(&mut a, "key esc; ui view.fit");
    let (node, tri) = a.project.nodes.iter().enumerate().find_map(|(i, n)| {
        let p = n.kind.part()?.part.as_ref()?;
        (n.name == "Plate.1").then(|| (i, p.triangles.iter().position(|t| t.iter().all(|k| { let q = p.points[*k as usize]; ((q[0] - 30.0).hypot(q[1] - 20.0) - 5.0).abs() < 1e-3 })).unwrap()))
    }).unwrap();
    let f = a.part_of(node).unwrap().face_of[tri];
    (a.picks, a.chosen.faces) = (vec![node], vec![(node, f)]);
    go(&mut a, DELETE);
    assert!(a.note.contains("made by another part"), "{}", a.note);
    assert_eq!(vol(&a), was);
}
