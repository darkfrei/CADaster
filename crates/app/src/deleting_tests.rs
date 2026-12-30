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
    // (after Shift every click goes on adding, until Esc)
    go(&mut a, "key esc");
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

// ---------------------------------------------------------------- the ledge between two slabs that stand on each other

fn tan(d: f64) -> f64 {
    d.to_radians().tan()
}

/// slabs 10 high on each other, from below: the half sides at the bottom of the first one, then for each slab its lean and how far its foot stands
/// inside of the top of the one before (y low, x high, y high, x low; below 0: it stands out). `leans` are inwards
fn slabs(first: [f64; 4], l: &[(f64, [f64; 4])]) -> String {
    let mut at = first;
    let mut out = String::new();
    for (i, (lean, step)) in l.iter().enumerate() {
        for k in 0..4 {
            at[k] -= step[k];
        }
        if i > 0 {
            out += "sketch add on 1 face top; ".replace(" 1 ", &format!(" {i} ")).as_str();
        }
        out += &format!("rect from {} {} to {} {}; extrude height 10 {}angle {lean}; ", -at[3], -at[0], at[1], at[2], if i > 0 { "add " } else { "" });
        for x in &mut at {
            *x -= 10.0 * tan(*lean);
        }
    }
    // (an open sketch would take the clicks)
    for i in 1..=l.len() {
        out += &format!("delete row Sketch.{i}; ");
    }
    out
}

/// two slabs of 40 x 30 at the joint and the volume without the ledge: it goes where the walls meet, d under the joint
fn two(w: f64) -> (String, f64) {
    let (a, b) = (5.0, 20.0);
    let (x, y) = (20.0 + 10.0 * tan(a), 15.0 + 10.0 * tan(a));
    let d = w / (tan(b) - tan(a));
    // (the lower one ends at 10 - d, the upper one begins there)
    let part = |x: f64, y: f64, k: f64, h: f64| { let f = |z: f64| 4.0 * (x - k * z) * (y - k * z); h / 6.0 * (f(0.0) + 4.0 * f(h / 2.0) + f(h)) };
    let low = part(x, y, tan(a), 10.0 - d);
    let r = (10.0 - d) * tan(a);
    (slabs([y, x, y, x], &[(a, [0.0; 4]), (b, [w; 4])]), low + part(x - r, y - r, tan(b), 10.0 + d))
}

#[test]
fn a_ledge_goes_by_a_click_a_frame_and_the_scissors() {
    use crate::app::right_menu::Button;
    for w in [0.5, 0.05, 0.005] {
        let (cmds, want) = two(w);
        let mut a = app(&cmds);
        let was = vol(&a);
        assert!((was - want).abs() > 1e-4);
        go(&mut a, "key esc; select off; ui view.fit");
        let node = a.project.nodes.iter().position(|n| n.kind.part().is_some_and(|d| d.part.is_some())).unwrap();
        // the middle of the strip, near enough to hit it
        let p = [2.0, -(15.0 - w / 2.0), 10.0];
        if w > 0.1 {
            // (the first click takes the part, the second one the face)
            click(&mut a, [0.0, 0.0, 20.0]);
            click(&mut a, p);
        } else {
            // (too thin for the mouse from here: a frame round the joint, seen from the front)
            go(&mut a, "view front");
            frame(&mut a, &[[-20.1, -15.0, 9.99], [20.1, 15.0, 10.01]], false, "ledge-frame");
        }
        shot(&mut a, &format!("ledge-chosen-{w}"));
        assert_eq!(a.chosen_faces(node).len(), 1, "{w}: {} {:?}", a.note, seen(&a, p));
        // (the scissors of the menu, by a right click on the chosen face itself: on another face it would take that one)
        if w == 0.5 {
            let q = seen(&a, p);
            go(&mut a, &format!("rclick {} {}", q[0], q[1]));
            let r = a.tool_boxes().into_iter().find(|x| x.0 == Button::Cut).unwrap().1;
            go(&mut a, &format!("click {} {}", r[0] + r[2] / 2.0, r[1] + r[3] / 2.0));
        } else {
            go(&mut a, DELETE);
        }
        assert!(a.note.contains("deleted 1 face"), "{w}: {}", a.note);
        holds(&a, want);
        shot(&mut a, &format!("ledge-gone-{w}"));
        replays(&a);
        ok(&mut a, "undo");
        holds(&a, was);
    }
}

#[test]
fn a_piece_of_a_ledge_takes_the_whole_band() {
    // the upper slab stands in on two sides and out on the other two: two pieces, one looks up and one down
    let cmds = slabs([15.0, 20.0, 15.0, 20.0], &[(3.0, [0.0; 4]), (12.0, [0.5, 0.5, -0.5, -0.5])]);
    let pieces = |a: &App| a.project.part_doc().part.as_ref().map_or(0, |p| p.faces);
    for (set, left, text) in [("on", 10, "1 more piece of the same ledge went with it"), ("off", 11, "deleted 1 face")] {
        let mut a = app(&cmds);
        assert_eq!(pieces(&a), 12);
        ok(&mut a, &format!("set delete.takes_whole_band {set}"));
        go(&mut a, "key esc; select off; ui view.fit");
        let y = -(15.0 - 10.0 * tan(3.0) - 0.25);
        click(&mut a, [0.0, 0.0, 20.0]);
        click(&mut a, [2.0, y, 10.0]);
        go(&mut a, DELETE);
        assert!(a.note.contains(text), "{}", a.note);
        assert_eq!(pieces(&a), left);
        replays(&a);
    }
}

#[test]
fn all_ledges_of_a_hull_in_one_step_and_walls_that_never_meet() {
    // 26 slabs, each leans a little more than the one under it
    let leans: Vec<(f64, [f64; 4])> = (0..26).map(|i| (f64::from(i) * 1.5 - 20.0, if i == 0 { [0.0; 4] } else { [0.03; 4] })).collect();
    let mut a = app(&slabs([60.0, 100.0, 60.0, 100.0], &leans));
    assert_eq!(a.project.part_doc().part.as_ref().unwrap().faces, 26 * 4 + 2 + 25);
    let solid = a.project.part_doc().part.as_ref().unwrap().solid.clone();
    let level: Vec<String> = (0..solid.faces.len()).filter(|f| matches!(&solid.faces[*f].surface, cadaster_kernel::Surface::Plane { origin, normal } if normal[2].abs() > 0.999 && origin[2] > 1.0 && origin[2] < 259.0)).map(|f| f.to_string()).collect();
    assert_eq!(level.len(), 25);
    let steps = a.project.recipe().len();
    let now = std::time::Instant::now();
    ok(&mut a, &format!("delete face {}", level.join(" ")));
    eprintln!("25 ledges: {:?}", now.elapsed());
    assert_eq!(a.project.recipe().len(), steps + 1);
    assert_eq!(a.project.part_doc().part.as_ref().unwrap().faces, 26 * 4 + 2);
    let v = vol(&a);
    // the other order: the same body
    ok(&mut a, "undo");
    let back: Vec<String> = level.iter().rev().cloned().collect();
    ok(&mut a, &format!("delete face {}", back.join(" ")));
    assert!((vol(&a) - v).abs() < 1e-6, "{} {v}", vol(&a));
    // walls of one lean stay apart: which ones, and how far
    let mut a = app(&slabs([15.0, 20.0, 15.0, 20.0], &[(5.0, [0.0; 4]), (5.0, [0.5; 4])]));
    no(&mut a, "delete face near 0 -13.9 10", "run beside each other, 0.498 apart");
}

/// what a cut made is measured before it is kept: a body that runs away and a cut that takes nothing are no answers
#[test]
fn a_wrong_cut_changes_nothing_and_says_what_it_would_be() {
    let mut a = app("circle at 0 0 radius 10; extrude height 100; chamfer size 1 edge 0; chamfer size 1 edge 1");
    let v = vol(&a);
    no(&mut a, "delete face 2", "the part would be 118 mm long in one direction where it is 20 now");
    assert!(a.note.contains("The part stays as it was"), "{}", a.note);
    holds(&a, v);
    // one chamfer alone is cut as before
    let cone = |a: &App| a.project.part_doc().part.as_ref().unwrap().solid.faces.iter().position(|f| matches!(f.surface, cadaster_kernel::Surface::Cone { .. })).unwrap();
    let f = cone(&a);
    ok(&mut a, &format!("delete face {f}"));
    assert!(a.note.contains("sharp again"), "{}", a.note);
    assert!(vol(&a) > v, "{}", vol(&a));
}

/// a wall that a file holds in pieces is one wall for a person: one piece is named, all go, and the answer says so
#[test]
fn a_piece_of_a_split_wall_takes_the_others_with_it() {
    // (as files of other programs have it: written by the kernel and read back)
    let p = |k: f64| { let a = k * 2.0 * PI / 3.0; [20.0 + 4.0 * a.cos(), 15.0 + 4.0 * a.sin()] };
    let to = |k: f64| cadaster_kernel::Side::Arc { to: p(k), center: [20.0, 15.0], ccw: true };
    let hole = cadaster_kernel::Outline::Bent { start: p(0.0), sides: vec![to(1.0), to(2.0), cadaster_kernel::Side::Arc { to: p(0.0), center: [20.0, 15.0], ccw: true }] };
    let b = cadaster_kernel::prism(&cadaster_kernel::Outline::Path(vec![[0.0, 0.0], [40.0, 0.0], [40.0, 30.0], [0.0, 30.0]]), &[hole], 10.0).unwrap();
    let file = std::env::temp_dir().join(format!("cut2-{}.step", std::process::id()));
    std::fs::write(&file, cadaster_kernel::write_step(std::slice::from_ref(&b), "x", 1e-7)).unwrap();
    let mut a = App::new(Settings::defaults());
    ok(&mut a, &format!("step.open file \"{}\" name P", file.display()));
    let _ = std::fs::remove_file(&file);
    holds(&a, 12000.0 - PI * 160.0);
    ok(&mut a, "delete face near 24 15 5");
    assert!(a.note.contains("2 more pieces of the same surface went with it"), "{}", a.note);
    holds(&a, 12000.0);
}

/// one piece out of a chain of chamfers goes alone, and a refusal says what can go instead or that nothing can
#[test]
fn one_chamfer_out_of_a_chain() {
    let mut a = app("rect from 0 0 to 40 30; extrude height 10");
    // (the edge with its middle here)
    let edge = |a: &App, p: [f64; 3]| -> usize {
        let b = &a.project.part_doc().part.as_ref().unwrap().solid;
        (0..b.edges.len()).find(|e| {
            let (x, y) = b.edge_ends(cadaster_kernel::EdgeId(*e as u32), false);
            (0..3).all(|k| ((b.vertices[x.0 as usize][k] + b.vertices[y.0 as usize][k]) / 2.0 - p[k]).abs() < 1e-6)
        }).unwrap()
    };
    let e = edge(&a, [0.0, 0.0, 5.0]);
    ok(&mut a, &format!("fillet radius 8 edge {e}"));
    let e = edge(&a, [24.0, 0.0, 10.0]);
    ok(&mut a, &format!("chamfer size 2 edge {e}"));
    let cones = |a: &App| -> Vec<usize> { let s = &a.project.part_doc().part.as_ref().unwrap().solid; (0..s.faces.len()).filter(|f| matches!(s.faces[*f].surface, cadaster_kernel::Surface::Cone { .. })).collect() };
    let (c, v) = (cones(&a), vol(&a));
    assert_eq!(c.len(), 1);
    ok(&mut a, &format!("delete face {}", c[0]));
    assert!(cones(&a).is_empty() && vol(&a) > v && vol(&a) < v + 20.0, "{} {v}: {}", vol(&a), a.note);
    replays(&a);
    let mut b = app("rect from 0 0 to 40 30; extrude height 10");
    no(&mut b, "delete face near 20 15 10", "can be deleted as a whole either");
}
