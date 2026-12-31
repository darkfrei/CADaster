// one selection for faces and parts, dragging it, the handle, and what a pull proposes (moving.rs, shifting.rs, handle.rs, pulling.rs), by
// clicks, drags and keys. CADASTER_SHOTS=<folder> writes pictures.
use crate::app::App;
use crate::doc::Op;
use crate::settings::Settings;
use std::f64::consts::PI;

type V3 = [f64; 3];

fn app(cmds: &str) -> App {
    let mut a = App::new(Settings::defaults());
    a.script("size 1300 800").unwrap();
    ok(&mut a, cmds);
    go(&mut a, "key esc; ui view.corner");
    look(&mut a);
    a
}
/// everything that is there fills the view
fn look(a: &mut App) {
    let all: Vec<V3> = a.project.placed.iter().flatten().flat_map(|p| p.points.iter().copied()).collect();
    let f = |f: fn(f64, f64) -> f64, s: f64| [0, 1, 2].map(|k| all.iter().map(|q| q[k]).fold(s, f));
    let (lo, hi) = (f(f64::min, f64::MAX), f(f64::max, f64::MIN));
    let r = (0..3).map(|k| (hi[k] - lo[k]).powi(2)).sum::<f64>().sqrt() / 2.0;
    a.view.fit([0, 1, 2].map(|k| (lo[k] + hi[k]) / 2.0), r, 0.32, (0.01, 1000.0));
}
fn ok(a: &mut App, cmds: &str) {
    for c in cmds.split(';').map(str::trim).filter(|c| !c.is_empty()) {
        if c.starts_with("set ") || c.starts_with("ui ") {
            go(a, c);
        } else {
            assert!(a.run(c), "{c}: {}", a.note);
        }
    }
}
fn go(a: &mut App, s: &str) {
    a.script(s).unwrap();
}
fn row(a: &App, name: &str) -> usize {
    a.project.find(name).unwrap()
}
fn vol(a: &App, name: &str) -> f64 {
    a.project.doc_at(row(a, name)).unwrap().part.as_ref().unwrap().volume
}
fn holds(a: &App, name: &str, want: f64) {
    assert!((vol(a, name) - want).abs() < 1e-7 * want, "{name}: {} is not {want}: {}", vol(a, name), a.note);
}
/// lowest and highest corner of what is shown of a row
fn bounds(a: &App, name: &str) -> (V3, V3) {
    let p = a.part_of(row(a, name)).unwrap();
    let f = |f: fn(f64, f64) -> f64, s: f64| [0, 1, 2].map(|k| p.points.iter().map(|q| q[k]).fold(s, f));
    (f(f64::min, f64::MAX), f(f64::max, f64::MIN))
}
fn near(a: V3, b: V3) {
    assert!((0..3).all(|k| (a[k] - b[k]).abs() < 1e-6), "{a:?} is not {b:?}");
}
fn seen(a: &App, p: V3) -> (f64, f64) {
    let q = a.view.at(&p, a.size.0, a.size.1);
    (q[0], q[1])
}
fn log(a: &App) -> Vec<String> {
    a.project.recipe().to_vec()
}
fn shot(a: &mut App, name: &str) {
    let _ = a.frame();
    if let Ok(dir) = std::env::var("CADASTER_SHOTS") {
        go(a, &format!("shot {dir}/{name}.ppm"));
    }
}
/// a place of the face nearest to p that the mouse can hit
fn visible(a: &App, name: &str, p: V3) -> V3 {
    let r = row(a, name);
    let b = a.part_of(r).unwrap();
    let mids: Vec<(V3, u32)> = b.triangles.iter().zip(&b.face_of).map(|(t, f)| ([0, 1, 2].map(|k| t.iter().map(|i| b.points[*i as usize][k]).sum::<f64>() / 3.0), *f)).collect();
    let far = |q: &V3| (0..3).map(|k| (q[k] - p[k]).powi(2)).sum::<f64>();
    let face = mids.iter().min_by(|x, y| far(&x.0).total_cmp(&far(&y.0))).unwrap().1;
    let mut all: Vec<V3> = mids.iter().filter(|m| m.1 == face).map(|m| m.0).collect();
    all.sort_by(|x, y| far(x).total_cmp(&far(y)));
    all.into_iter().find(|q| {
        let s = seen(a, *q);
        a.pick_body_pub(s.0, s.1).is_some_and(|(n, t)| n == r && a.part_of(n).unwrap().face_of[t] == face)
    }).unwrap_or_else(|| panic!("the face near {p:?} of {name} is not seen"))
}
fn click(a: &mut App, name: &str, p: V3) -> V3 {
    let q = visible(a, name, p);
    let s = seen(a, q);
    go(a, &format!("click {} {}", s.0, s.1));
    q
}
/// presses at one place of the window and goes to another, without letting go
fn hold(a: &mut App, from: (f64, f64), to: (f64, f64)) {
    a.moved(from.0, from.1);
    a.press(from.0, from.1, "left");
    for k in 1..=8 {
        let t = f64::from(k) / 8.0;
        a.moved(from.0 + (to.0 - from.0) * t, from.1 + (to.1 - from.1) * t);
    }
}
/// drags from a place in space by a way in space (as the view shows both)
fn drag(a: &mut App, from: V3, by: V3) {
    let (s, e) = (seen(a, from), seen(a, [0, 1, 2].map(|k| from[k] + by[k])));
    hold(a, s, e);
}
/// a frame round these points, from left to right or back
fn frame(a: &mut App, points: &[V3], back: bool, name: &str) {
    let q: Vec<(f64, f64)> = points.iter().map(|p| seen(a, *p)).collect();
    let lo = (q.iter().map(|p| p.0).fold(f64::MAX, f64::min) - 4.0, q.iter().map(|p| p.1).fold(f64::MAX, f64::min) - 4.0);
    let hi = (q.iter().map(|p| p.0).fold(f64::MIN, f64::max) + 4.0, q.iter().map(|p| p.1).fold(f64::MIN, f64::max) + 4.0);
    let (s, e) = if back { (hi, lo) } else { (lo, hi) };
    // (a press on something selected would move that)
    if !a.ctrl {
        a.forget();
    }
    hold(a, s, e);
    if !name.is_empty() {
        shot(a, name);
    }
    a.release("left");
}
fn corners(lo: V3, hi: V3) -> Vec<V3> {
    (0..8).map(|k| [0, 1, 2].map(|i| if k >> i & 1 == 0 { lo[i] } else { hi[i] })).collect()
}
fn replays(a: &App) {
    let mut b = App::new(Settings::defaults());
    b.load(&a.project_text()).unwrap();
    for (n, m) in a.project.nodes.iter().zip(&b.project.nodes) {
        assert_eq!(n.name, m.name);
    }
    for i in (0..a.project.nodes.len()).filter(|&i| a.part_of(i).is_some()) {
        let name = a.project.nodes[i].name.clone();
        assert_eq!(vol(a, &name), vol(&b, &name));
        assert_eq!(bounds(a, &name), bounds(&b, &name));
    }
}

const PLATE: &str = "part name Plate; rect from 0 0 to 60 40; extrude height 10; sketch cut on 1 face top; circle at 15 20 radius 4; extrude height 20 cut; sketch cut on 1 face top; rect from 32 10 to 44 30; extrude height 5 cut; \
    delete row Sketch.1; delete row Sketch.2; delete row Sketch.3";
fn plate() -> f64 { 24000.0 - PI * 160.0 - 1200.0 }

#[test]
fn a_face_goes_with_the_mouse() {
    let mut a = app(PLATE);
    let v = plate();
    holds(&a, "Plate", v);
    // the top: the drag begins on the face itself and goes along its normal
    let p = click(&mut a, "Plate", [52.0, 35.0, 10.0]);
    let n = log(&a).len();
    shot(&mut a, "handle-1-plain");
    let (foot, tip) = a.arrow_ends_for_tests(0);
    a.moved((foot.0 + tip.0) / 2.0, (foot.1 + tip.1) / 2.0);
    assert_eq!(a.hand.over, Some(crate::moving::Over::Selection(0)));
    shot(&mut a, "handle-2-under-the-mouse");
    drag(&mut a, p, [0.0, 0.0, 5.0]);
    assert!(a.note.contains("1 face: 5 mm"), "{}", a.note);
    shot(&mut a, "handle-3-held");
    // (nothing is written before the button is let go; the picture shows the new body)
    assert_eq!(log(&a).len(), n);
    assert!((a.hold_picture(row(&a, "Plate")).unwrap().volume - v - 5.0 * (2400.0 - 16.0 * PI - 240.0)).abs() < 1e-6);
    a.release("left");
    holds(&a, "Plate", v + 5.0 * (2400.0 - 16.0 * PI - 240.0));
    assert_eq!(log(&a).len(), n + 1);
    assert!(log(&a)[n].starts_with("move face ") && log(&a)[n].ends_with(" by 0 0 5 row \"Plate.1\""), "{:?}", log(&a));
    // it stays selected and goes on, inwards now, by the arrow and a typed number
    let (foot, tip) = a.arrow_ends_for_tests(0);
    let at = (foot.0 * 0.4 + tip.0 * 0.6, foot.1 * 0.4 + tip.1 * 0.6);
    go(&mut a, &format!("click {} {}", at.0, at.1));
    assert!(a.note.contains("type the way"), "{}", a.note);
    go(&mut a, "key -; key 7; key .; key 5");
    shot(&mut a, "handle-4-typed");
    go(&mut a, "key enter");
    holds(&a, "Plate", v - 2.5 * (2400.0 - 16.0 * PI - 240.0));
    replays(&a);
    // one step back each
    go(&mut a, "key z; key z");
    holds(&a, "Plate", v);
    // Esc while it is held: nothing happens, also when the button is let go afterwards
    let p = click(&mut a, "Plate", [60.0, 20.0, 5.0]);
    drag(&mut a, p, [9.0, 0.0, 0.0]);
    assert!(a.note.contains("9 mm"), "{}", a.note);
    go(&mut a, "key esc");
    a.release("left");
    holds(&a, "Plate", v);
    assert_eq!(log(&a).len(), n);
    // that side goes out and the edges follow
    let p = visible(&a, "Plate", [60.0, 20.0, 5.0]);
    drag(&mut a, p, [9.0, 0.0, 0.0]);
    a.release("left");
    holds(&a, "Plate", v + 9.0 * 400.0);
    near(bounds(&a, "Plate").1, [69.0, 40.0, 10.0]);
}

#[test]
fn a_hole_and_a_pocket_wall_go() {
    let mut a = app(PLATE);
    let v = plate();
    // the hole goes freely in the plane square to its axis
    // (the wall of the hole shows as a narrow crescent beside the rim in front of it: clicked far enough from that
    // rim, where a click takes the face and not the edge)
    let p = [13.36, 23.62, 8.0];
    let s = seen(&a, p);
    go(&mut a, &format!("click {} {}", s.0, s.1));
    assert_eq!(a.chosen.faces.len(), 1, "{}", a.note);
    drag(&mut a, p, [3.0, 10.0, 0.0]);
    a.release("left");
    holds(&a, "Plate", v);
    assert!(a.project.last_step().contains(" by 3 10 0 "), "{:?}", log(&a).last());
    let axis = a.part_of(row(&a, "Plate")).unwrap().solid.faces.iter().find_map(|f| match &f.surface { cadaster_kernel::Surface::Cylinder { origin, .. } => Some(*origin), _ => None }).unwrap();
    assert!((axis[0] - 18.0).abs() < 1e-9 && (axis[1] - 30.0).abs() < 1e-9, "{axis:?}");
    shot(&mut a, "hole-moved");
    // out of the plate it cannot go: the reason is there while it is dragged, and nothing is written
    let n = log(&a).len();
    let p = visible(&a, "Plate", [18.0, 30.0, 5.0]);
    drag(&mut a, p, [0.0, 8.0, 0.0]);
    assert!(a.note.starts_with("! ") && a.note.contains("cannot be moved"), "{}", a.note);
    shot(&mut a, "hole-refused");
    a.release("left");
    assert!(a.note.starts_with("! nothing was moved: "), "{}", a.note);
    assert_eq!(log(&a).len(), n);
    holds(&a, "Plate", v);
    // a wall of the pocket, along its normal: 12 x 20 becomes 16 x 20
    let q = click(&mut a, "Plate", [32.0, 20.0, 7.5]);
    drag(&mut a, q, [-4.0, 0.0, 0.0]);
    a.release("left");
    holds(&a, "Plate", v - 4.0 * 20.0 * 5.0);
    replays(&a);
}

#[test]
fn a_body_from_a_step_file_and_the_files() {
    let dir = std::env::temp_dir().join(format!("cadaster-move-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let (step, full) = (dir.join("plate.step"), dir.join("plate.cdg"));
    let mut a = app(PLATE);
    go(&mut a, &format!("stepall file {}", step.display()));
    let mut a = app(&format!("step.open file \"{}\" name U", step.display()));
    holds(&a, "U", plate());
    let p = click(&mut a, "U", [52.0, 35.0, 10.0]);
    drag(&mut a, p, [0.0, 0.0, -2.0]);
    a.release("left");
    let v = plate() - 2.0 * (2400.0 - 16.0 * PI - 240.0);
    holds(&a, "U", v);
    // the full file keeps the step: opened again it can be taken back
    assert!(a.save_project_to(&full), "{}", a.note);
    let mut b = App::new(Settings::defaults());
    b.open_any(&full);
    holds(&b, "U", v);
    assert!(b.project.doc_at(row(&b, "U")).unwrap().sketches().0.iter().any(|l| l.contains("move 1 face") && l.contains("by 0 0 -2")), "{:?}", b.project.doc_at(row(&b, "U")).unwrap().sketches().0);
    ok(&mut b, "move face near 60 20 3 by 5 0 0 row U");
    holds(&b, "U", v + 5.0 * 40.0 * 8.0);
    ok(&mut a, "undo");
    holds(&a, "U", plate());
    std::fs::remove_dir_all(&dir).unwrap();
}

/// two small blocks beside a plate
const THREE: &str = "part name Plate; rect from 0 0 to 60 40; extrude height 10; part name A; rect from 70 0 to 80 10; extrude height 10; part name B; rect from 70 20 to 80 30; extrude height 10; \
    delete row Sketch.1; delete row Sketch.2; delete row Sketch.3";

#[test]
fn the_frame_takes_parts_and_faces() {
    let mut a = app(THREE);
    let turn = format!("{:?}", a.view.turn);
    // from above: the right side of the plate lies in it as a line, its walls and the two blocks wholly
    let mut points = corners([70.0, 0.0, 0.0], [80.0, 30.0, 10.0]);
    points.extend(corners([60.0, 0.0, 0.0], [60.0, 40.0, 10.0]));
    frame(&mut a, &points, false, "frame-1-drawn");
    assert!(a.note.starts_with("selected: 2 parts, 1 face of Plate.1, wholly inside the frame"), "{}", a.note);
    assert_eq!((a.picks.len(), a.chosen.faces.len()), (3, 1));
    assert_eq!(a.chosen.faces[0].0, row(&a, "Plate"));
    shot(&mut a, "frame-2-two-parts-and-a-face");
    // drawn back it takes the faces it touches too: top, bottom and three sides of the plate
    frame(&mut a, &points, true, "");
    assert!(a.note.starts_with("selected: 2 parts, 5 faces of Plate.1, in or on the frame"), "{}", a.note);
    // Ctrl adds: first one block, then the other
    frame(&mut a, &corners([70.0, 0.0, 0.0], [80.0, 10.0, 10.0]), false, "");
    assert!(a.note.starts_with("selected: 1 part,"), "{}", a.note);
    a.ctrl = true;
    frame(&mut a, &corners([70.0, 20.0, 0.0], [80.0, 30.0, 10.0]), false, "");
    a.ctrl = false;
    assert!(a.note.starts_with("selected: 2 parts,"), "{}", a.note);
    // an empty one empties it
    frame(&mut a, &corners([90.0, 45.0, 0.0], [95.0, 50.0, 1.0]), false, "");
    assert!(a.note.starts_with("nothing selected") && a.picks.is_empty(), "{}", a.note);
    assert_eq!(format!("{:?}", a.view.turn), turn, "the left button turned the view");
    // Delete: parts and faces at once are refused with words, several parts go together
    frame(&mut a, &points, false, "");
    go(&mut a, "key u+7f");
    assert!(a.note.contains("not both at once") && a.project.nodes.len() == 3, "{}", a.note);
    frame(&mut a, &corners([70.0, 0.0, 0.0], [80.0, 30.0, 10.0]), false, "");
    go(&mut a, "key u+7f");
    assert_eq!(a.project.nodes.len(), 1, "{}", a.note);
    ok(&mut a, "undo");
    assert_eq!(a.project.nodes.len(), 3);
}

#[test]
fn faces_and_parts_go_together() {
    let mut a = app(THREE);
    let mut points = corners([70.0, 0.0, 0.0], [80.0, 30.0, 10.0]);
    points.extend(corners([60.0, 0.0, 0.0], [60.0, 40.0, 10.0]));
    frame(&mut a, &points, false, "");
    let n = log(&a).len();
    // held by a block: all go along the normal of the face
    let p = visible(&a, "A", [75.0, 5.0, 10.0]);
    drag(&mut a, p, [15.0, 0.0, 0.0]);
    assert!(a.note.starts_with("2 parts and 1 face: 15 mm"), "{}", a.note);
    shot(&mut a, "mixed-1-dragged");
    a.release("left");
    assert_eq!(a.note, "moved 2 parts and 1 face by 15 0 0");
    holds(&a, "Plate", 75.0 * 400.0);
    near(bounds(&a, "A").0, [85.0, 0.0, 0.0]);
    near(bounds(&a, "B").0, [85.0, 20.0, 0.0]);
    holds(&a, "A", 1000.0);
    holds(&a, "B", 1000.0);
    let l = log(&a);
    assert!(l.len() == n + 2 && l[n].starts_with("place row \"A.1\" \"B.1\" dx 15 dy 0 dz 0") && l[n + 1].starts_with("move face ") && l[n + 1].ends_with("with_before"), "{l:?}");
    replays(&a);
    // one step back takes all of it
    ok(&mut a, "undo");
    assert_eq!(log(&a).len(), n);
    holds(&a, "Plate", 24000.0);
    near(bounds(&a, "A").0, [70.0, 0.0, 0.0]);
    // the face cannot go: the parts stay too
    frame(&mut a, &points, false, "");
    let p = visible(&a, "A", [75.0, 5.0, 10.0]);
    drag(&mut a, p, [-65.0, 0.0, 0.0]);
    assert!(a.note.starts_with("! "), "{}", a.note);
    a.release("left");
    assert!(a.note.starts_with("! nothing was moved"), "{}", a.note);
    assert_eq!(log(&a).len(), n);
    near(bounds(&a, "A").0, [70.0, 0.0, 0.0]);
    holds(&a, "Plate", 24000.0);
}

#[test]
fn whole_parts_go_freely_and_along_the_axes() {
    let mut a = app(THREE);
    // from the front of the drawing: X to the right, Y up
    a.view.turn = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    let two = corners([70.0, 0.0, 0.0], [80.0, 30.0, 10.0]);
    frame(&mut a, &two, false, "");
    assert!(a.note.starts_with("selected: 2 parts,"), "{}", a.note);
    let p = visible(&a, "A", [75.0, 3.0, 10.0]);
    let t = a.view.turn;
    drag(&mut a, p, [7.0, -4.0, 0.0]);
    a.release("left");
    assert_eq!(a.view.turn, t);
    near(bounds(&a, "A").0, [77.0, -4.0, 0.0]);
    near(bounds(&a, "B").0, [77.0, 16.0, 0.0]);
    // the arrow along X, by a number; minus is the other way
    let (foot, tip) = a.arrow_ends_for_tests(0);
    hold(&mut a, ((foot.0 + tip.0) / 2.0, (foot.1 + tip.1) / 2.0), (tip.0 + 60.0, tip.1 + 25.0));
    assert_eq!(bounds(&a, "A").0[1], -4.0, "only along X");
    go(&mut a, "key -; key 7; key enter");
    a.release("left");
    near(bounds(&a, "A").0, [70.0, -4.0, 0.0]);
    assert_eq!(log(&a).iter().filter(|l| l.starts_with("place ")).count(), 2);
    replays(&a);
}

#[test]
fn an_instance_and_a_bought_part() {
    let mut a = app("part name Leg; rect from 0 0 to 10 10; extrude height 30; instance row Leg.1; place dx 40 dy 0 dz 0 row Leg.1.1; turn row Leg.1.1 axis z angle 90 center 45 5 0; delete row Sketch.1");
    // the top of the instance: the model grows, both show it
    let p = click(&mut a, "Leg.1.1", [45.0, 5.0, 30.0]);
    drag(&mut a, p, [0.0, 0.0, 5.0]);
    a.release("left");
    assert_eq!((bounds(&a, "Leg.1").1[2], bounds(&a, "Leg.1.1").1[2]), (35.0, 35.0), "{}", a.note);
    // its side: in the coordinates of the model it is another direction
    let hi = bounds(&a, "Leg.1.1").1;
    let side = if a.view.turn[2][0] > 0.0 { [hi[0], 5.0, 15.0] } else { [bounds(&a, "Leg.1.1").0[0], 5.0, 15.0] };
    let out = if a.view.turn[2][0] > 0.0 { 4.0 } else { -4.0 };
    let p = click(&mut a, "Leg.1.1", side);
    drag(&mut a, p, [out, 0.0, 0.0]);
    a.release("left");
    let (lo, hi) = bounds(&a, "Leg.1.1");
    assert!((hi[0] - lo[0] - 14.0).abs() < 1e-9 && (hi[1] - lo[1] - 10.0).abs() < 1e-9, "{lo:?} {hi:?} {}", a.note);
    let (lo, hi) = bounds(&a, "Leg.1");
    assert!((hi[1] - lo[1] - 14.0).abs() < 1e-9 && (hi[0] - lo[0] - 10.0).abs() < 1e-9, "{lo:?} {hi:?}");
    assert!(matches!(a.project.nodes[row(&a, "Leg.1.1")].kind, crate::project::Kind::Instance(_)));
    replays(&a);
}

#[test]
fn the_left_button_never_turns_the_view() {
    let mut a = app(PLATE);
    ok(&mut a, "sketch xy; rect from 70 0 to 80 10; circle at 100 10 radius 5");
    // every tool, in and out of a sketch, on a body and beside it, also with the keys and the settings of before
    for set in ["left", "ctrl", "shift", "off"] {
        ok(&mut a, &format!("set mouse.frame {set}"));
        for key in ["v", "l", "r", "c", "y", "q", "w", "t", "m", "i", "e", "u+e022", "tab"] {
            go(&mut a, &format!("key esc; key esc; key {key}"));
            let turn = a.view.turn;
            for (x, y) in [(650.0, 420.0), (420.0, 650.0), (900.0, 300.0)] {
                for (ctrl, shift) in [(false, false), (true, false), (false, true)] {
                    (a.ctrl, a.shift) = (ctrl, shift);
                    hold(&mut a, (x, y), (x + 80.0, y + 60.0));
                    a.release("left");
                }
            }
            (a.ctrl, a.shift) = (false, false);
            assert_eq!(a.view.turn, turn, "{set} {key}: the left button turned the view");
        }
    }
    // the middle one does
    let turn = a.view.turn;
    a.press(650.0, 420.0, "middle");
    a.moved(700.0, 440.0);
    a.moved(760.0, 470.0);
    a.release("middle");
    assert_ne!(a.view.turn, turn);
}

fn button(a: &mut App, what: &str) {
    let b = a.pull_boxes().into_iter().find(|b| b.4 == what).unwrap();
    go(a, &format!("click {} {}", b.0 + b.2 / 2.0, b.1 + b.3 / 2.0));
}
/// drags the arrow of the open pull to this height
fn height(a: &mut App, h: f64) {
    let (base, dir) = a.pull_arrow().unwrap();
    let from = a.pull().unwrap().h;
    let at = |h: f64| [0, 1, 2].map(|k| base[k] + dir[k] * h);
    let (s, e) = (seen(a, at(from)), seen(a, at(h)));
    hold(a, s, e);
}

#[test]
fn a_pull_proposes_adding_or_taking_away() {
    // over the plate 5 mm of air, then the material; under the sketch nothing
    let mut a = app("part name Plate; rect from 0 0 to 60 40; extrude height 10; delete row Sketch.1; sketch origin 0 0 -5 normal 0 0 1; circle at 20 20 radius 6");
    go(&mut a, "key e");
    height(&mut a, 4.0);
    let p = a.pull().unwrap();
    assert!(p.h == 4.0 && p.op == Op::New && a.note.contains("proposed: add"), "{} {}", p.h, a.note);
    shot(&mut a, "pull-1-empty-space-add");
    a.release("left");
    // a little material (1 mm of ten) and it takes away
    height(&mut a, 6.0);
    let p = a.pull().unwrap();
    assert!(p.op == Op::Cut && a.note.contains("proposed: take away"), "{} {}", p.h, a.note);
    shot(&mut a, "pull-2-a-little-material-take-away");
    a.release("left");
    // on to the other side of the sketch: air again
    height(&mut a, -6.0);
    assert_eq!(a.pull().unwrap().op, Op::New, "{}", a.note);
    a.release("left");
    height(&mut a, 7.0);
    a.release("left");
    // one click changes it, and that holds: also where there is no material. Add is onto the part (New part: the box)
    button(&mut a, "add");
    assert_eq!((a.pull().unwrap().op, a.pull().unwrap().h), (Op::Add, 7.0), "{}", a.note);
    height(&mut a, 8.0);
    assert_eq!(a.pull().unwrap().op, Op::Add);
    a.release("left");
    button(&mut a, "cut");
    let p = a.pull().unwrap();
    assert_eq!((p.op, p.h), (Op::Cut, 8.0), "{}", a.note);
    go(&mut a, "key enter");
    holds(&a, "Plate", 24000.0 - 36.0 * PI * 3.0);
    assert_eq!(a.project.last_step(), "extrude height 8 cut anywhere row \"Plate.1\"");
    replays(&a);
    // the same sketch keeps the choice, a new one asks again
    // (the pull closed its sketch: it is opened again)
    let used = a.project.nodes.iter().rev().find(|n| n.kind.part().is_some_and(|d| d.free)).unwrap().name.clone();
    ok(&mut a, &format!("activate row \"{used}\""));
    go(&mut a, "key e");
    assert!(a.pui.proposal.held.is_some());
    go(&mut a, "key esc");
    ok(&mut a, "sketch origin 100 0 0 normal 0 0 1; circle at 0 0 radius 6");
    go(&mut a, "key e");
    assert!(a.pui.proposal.held.is_none());
    go(&mut a, "key 5; key enter");
    assert_eq!(a.project.last_step(), "make height 5", "{}", a.note);
}

#[test]
fn holes_through_the_selected_parts() {
    // three plates over each other with gaps, one of them is not selected; a sketch of three circles under them
    let mut a = app("part name A; rect from 0 0 to 60 40; extrude height 5; part name B; sketch origin 0 0 10 normal 0 0 1; rect from 0 0 to 60 40; extrude height 5; part name C; sketch origin 0 0 20 normal 0 0 1; rect from 0 0 to 60 40; extrude height 5; \
        delete row Sketch.1; delete row Sketch.2; delete row Sketch.3; sketch origin 0 0 -8 normal 0 0 1; circle at 15 20 radius 3; circle at 30 20 radius 5; circle at 45 20 radius 3");
    (a.picks, a.picked) = (vec![row(&a, "A"), row(&a, "C")], Some(row(&a, "C")));
    go(&mut a, "key e");
    height(&mut a, 10.0);
    // only A is reached: B is not selected, C is left out
    assert_eq!(a.pull().unwrap().op, Op::Cut, "{}", a.note);
    assert_eq!(a.pui.proposal.rows, Some(vec![row(&a, "A")]));
    a.release("left");
    height(&mut a, 40.0);
    assert!(a.pull().unwrap().op == Op::Cut && a.pui.proposal.rows.is_none(), "{}", a.note);
    shot(&mut a, "pull-3-holes-through-the-selected-parts");
    a.release("left");
    go(&mut a, "key enter");
    let gone = (9.0 * 2.0 + 25.0) * PI * 5.0;
    holds(&a, "A", 12000.0 - gone);
    holds(&a, "B", 12000.0);
    holds(&a, "C", 12000.0 - gone);
    assert_eq!(a.project.last_step(), "extrude height 40 cut anywhere row \"A.1\" \"C.1\"");
    replays(&a);
    ok(&mut a, "undo");
    holds(&a, "C", 12000.0);
}

#[test]
fn a_sketch_on_a_face_and_the_switches() {
    let mut a = app("part name Plate; rect from 0 0 to 60 40; extrude height 10; delete row Sketch.1; sketch add on 1 face top; rect from 10 10 to 20 20");
    go(&mut a, "key e");
    // out of the face there is nothing, into it there is
    height(&mut a, 6.0);
    assert_eq!(a.pull().unwrap().op, Op::Add, "{}", a.note);
    a.release("left");
    height(&mut a, -6.0);
    assert_eq!(a.pull().unwrap().op, Op::Cut, "{}", a.note);
    shot(&mut a, "pull-4-into-a-face-take-away");
    a.release("left");
    // the switch Through and back
    button(&mut a, "through");
    assert_eq!((a.pull().unwrap().h, a.pui.proposal.through.map(|t| t.0)), (-10.0, Some(-6.0)), "{}", a.note);
    button(&mut a, "through");
    assert_eq!((a.pull().unwrap().h, a.pui.proposal.through.map(|t| t.0)), (-6.0, None));
    // Add on that side would do nothing: it goes to the other one
    button(&mut a, "add");
    assert_eq!((a.pull().unwrap().op, a.pull().unwrap().h), (Op::Add, 6.0), "{}", a.note);
    // a new part is not made of a sketch on a face
    button(&mut a, "new");
    assert!(a.note.starts_with("! this sketch lies on a face"), "{}", a.note);
    go(&mut a, "key enter");
    holds(&a, "Plate", 24000.0 + 600.0);
    assert_eq!(a.project.last_step(), "extrude height 6 add");
    // a free sketch: Add makes a part, with New part off it joins the plate
    ok(&mut a, "sketch origin 0 0 -5 normal 0 0 1; rect from 30 10 to 40 20");
    look(&mut a);
    go(&mut a, "key e; key 8; key tab");
    assert_eq!(a.pull().unwrap().op, Op::Cut);
    // (Add is onto the part; a part of its own is the box New part)
    button(&mut a, "add");
    assert_eq!(a.pull().unwrap().op, Op::Add);
    button(&mut a, "new");
    assert_eq!(a.pull().unwrap().op, Op::New, "{}", a.note);
    button(&mut a, "new");
    assert_eq!(a.pull().unwrap().op, Op::Add, "{}", a.note);
    shot(&mut a, "pull-5-added-to-the-part");
    go(&mut a, "key enter");
    holds(&a, "Plate", 24600.0 + 500.0);
    replays(&a);
}

#[test]
fn the_word_anywhere() {
    // a sketch in the middle of a body, both ways, straight and with leaning sides; the end faces are named as ever
    let v = 24000.0;
    let base = "part name Plate; rect from 0 0 to 60 40; extrude height 10; sketch origin 0 0 4 normal 0 0 1; rect from 10 10 to 20 20";
    for (line, want) in [("extrude height 3 cut anywhere", v - 300.0), ("extrude height -3 cut anywhere", v - 300.0), ("extrude height 20 cut anywhere", v - 600.0), ("extrude height -20 cut anywhere", v - 400.0), ("extrude height 20 add anywhere", v + 1400.0)] {
        let mut a = app(base);
        ok(&mut a, line);
        holds(&a, "Plate", want);
        replays(&a);
        ok(&mut a, "undo");
        holds(&a, "Plate", v);
    }
    // an outline in another one is a hole in the pull, one in that a piece again; circles as they are, not as polygons
    let rings = "part name Plate; rect from 0 0 to 60 40; extrude height 10; sketch origin 0 0 -5 normal 0 0 1; rect from 10 10 to 30 30; circle at 20 20 radius 8; circle at 20 20 radius 3; circle at 45 20 radius 4";
    let ring = 400.0 - 64.0 * PI + 9.0 * PI + 16.0 * PI;
    let mut a = app(rings);
    ok(&mut a, "extrude height 9 cut anywhere");
    holds(&a, "Plate", v - 4.0 * ring);
    replays(&a);
    // slanted, through a corner
    let mut a = app("part name Plate; rect from 0 0 to 60 40; extrude height 10; sketch origin 0 20 5 normal 1 0 1; circle at 0 0 radius 1");
    ok(&mut a, "extrude height 30 cut anywhere");
    assert!(vol(&a, "Plate") < v && vol(&a, "Plate") > v - PI * 30.0, "{}", vol(&a, "Plate"));
    // refused: nothing there, and as the first body
    let mut a = app(base);
    assert!(!a.run("extrude height 3 add anywhere") && a.note.contains("adds nothing"), "{}", a.note);
    let mut a = app("sketch xy; rect from 0 0 to 10 10");
    assert!(!a.run("extrude height 3 anywhere"), "{}", a.note);
}
