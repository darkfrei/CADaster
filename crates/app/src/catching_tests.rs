// what the mouse catches: the four faults a person found in 0.0.104 (a to d), Shift, and numbers that are typed
use crate::app::App;
use crate::catching::Caught;
use crate::settings::Settings;

type P = [f64; 2];

fn app(cmds: &str) -> App {
    let mut a = App::new(Settings::defaults());
    a.script(&format!("size 1255 1000; ui sketch.xy; {cmds}; key l")).unwrap();
    assert!(!a.note.starts_with('!'), "{}", a.note);
    a
}

fn at(a: &App, p: P) -> (f64, f64) {
    let q = a.px(p);
    (q[0], q[1])
}

/// what lies under the mouse so many pixels beside a point
fn caught(a: &App, p: P, dx: f64, dy: f64) -> (P, Caught) {
    let q = at(a, p);
    a.catch(q.0 + dx, q.1 + dy).unwrap()
}

fn click(a: &mut App, p: P) {
    let q = at(a, p);
    a.script(&format!("click {} {}", q.0, q.1)).unwrap();
}

fn near(a: P, b: P) -> bool {
    (a[0] - b[0]).hypot(a[1] - b[1]) < 1e-9
}

// a: two helper lines cross in 6.272792 2.8, the last point of the chain lies level with it
#[test]
fn a_crossing_wins_over_a_level_hold_and_the_step() {
    let mut a = app("aux at 0 2.8 dir 1 0; aux at 4.872792 0 dir 1 2");
    a.pending = vec![[30.0, 2.8]];
    let x = [6.272792, 2.8];
    for (dx, dy) in [(0.0, 0.0), (3.0, 0.0), (6.0, 0.0), (-3.0, 2.0), (0.0, -3.0)] {
        let (p, what) = caught(&a, x, dx, dy);
        assert!(near(p, x) && what == Caught::Crossing, "{dx} {dy}: {p:?} {what:?}");
    }
    assert_eq!(a.crossing_words(x), "crossing: helper line 2, helper line 3");
    // the way that is held crosses a slanted line itself: exactly there too
    let mut a = app("line from 10 -5 to 17 12");
    a.pending = vec![[40.0, 8.0]];
    let x = [10.0 + 7.0 * 13.0 / 17.0, 8.0];
    let (p, what) = caught(&a, x, 2.0, 2.0);
    assert!(near(p, x) && what == Caught::OnLine, "{p:?} {what:?}");
}

// b: the first line behind an arc, and a line that crosses its tangent
#[test]
fn a_crossing_on_the_tangent_is_taken_exactly() {
    let mut a = app("chain point 10 0 arc 6 8 around 0 0 left; aux at -20.3 0 dir 0 1");
    a.pending = vec![[6.0, 8.0]];
    let x = [-20.3, 27.725];
    for (dx, dy) in [(0.0, 0.0), (3.0, 1.0), (-2.0, 6.0)] {
        let (p, what) = caught(&a, x, dx, dy);
        assert!(near(p, x), "{dx} {dy}: {p:?} {what:?}");
    }
    // away from it the tangent holds, in whole millimetres along it
    let (p, what) = caught(&a, [-10.0, 20.0], 0.0, 3.0);
    let long = (p[0] - 6.0).hypot(p[1] - 8.0);
    assert!(what == Caught::Tangent && (long - long.round()).abs() < 1e-9, "{p:?} {what:?}");
    // and a crossing of two others beside the tangent is a point: it wins
    let mut a = app("chain point 10 0 arc 6 8 around 0 0 left; aux at -20.3 0 dir 0 1; aux at 0 29.1 dir 1 0");
    a.pending = vec![[6.0, 8.0]];
    let (p, what) = caught(&a, [-20.3, 29.1], 1.0, 1.0);
    assert!(near(p, [-20.3, 29.1]) && what == Caught::Crossing, "{p:?} {what:?}");
}

// c: a body whose corner lies two pixels beside the crossing
#[test]
fn a_crossing_of_the_sketch_wins_over_the_body() {
    let mut a = App::new(Settings::defaults());
    a.script("size 1255 1000; rect from 0 0 to 50 40; extrude height 20; ui sketch.xy; aux at 0 39.7 dir 1 0; aux at 49.6 0 dir 0 1; key l").unwrap();
    let off = at(&a, [50.0, 40.0]).0 - at(&a, [49.6, 39.7]).0;
    assert!(off > 1.0 && off < 9.0, "{off}");
    for (dx, dy) in [(0.0, 0.0), (1.0, -1.0), (off, -off)] {
        let (p, what) = caught(&a, [49.6, 39.7], dx, dy);
        assert!(near(p, [49.6, 39.7]) && what == Caught::Crossing, "{dx} {dy}: {p:?} {what:?}");
    }
    // where the sketch has nothing the corner of the body is caught as before
    assert!(a.run("delete helper 2 3"));
    let (p, what) = caught(&a, [50.0, 40.0], 2.0, 2.0);
    assert!(near(p, [50.0, 40.0]) && what == Caught::Corner, "{p:?} {what:?}");
    // and one that lies on a helper line is caught on it
    let (p, what) = caught(&a, [50.0, 0.0], 3.0, 1.0);
    assert!(near(p, [50.0, 0.0]) && what == Caught::Corner, "{p:?} {what:?}");
}

// d: two crossings a hundredth of a millimetre apart
#[test]
fn of_two_crossings_the_nearer_is_taken_and_named() {
    let a = app("aux at 10 0 dir 0 1; aux at 10.01 0 dir 0 1; aux at 0 5 dir 1 0");
    for (x, n) in [(10.0, 2), (10.01, 3)] {
        let (p, what) = caught(&a, [x, 5.0], 0.0, 0.0);
        assert!(near(p, [x, 5.0]) && what == Caught::Crossing, "{p:?}");
        assert_eq!(a.crossing_words(p), format!("crossing: helper line {n}, helper line 4"));
    }
}

#[test]
fn everything_that_crosses_is_caught_and_nothing_beside_an_end() {
    // a line and a circle, two circles, an arc and a line, a line that only touches a circle
    let a = app("circle at 0 60 radius 10; line from -30 60 to 30 63; circle at 12 60 radius 8; chain point 60 10 arc 50 20 around 50 10 left; line from 45 8 to 70 18; aux at 0 80.5 dir 1 0; circle at -40 70.5 radius 10");
    let far = |p: P, c: P| (p[0] - c[0]).hypot(p[1] - c[1]);
    for (seen, on) in [([-10.0, 61.0], [0.0, 60.0]), ([7.3, 66.8], [0.0, 60.0]), ([7.3, 53.2], [12.0, 60.0])] {
        let (p, what) = caught(&a, seen, 0.0, 0.0);
        let r = if on == [0.0, 60.0] { 10.0 } else { 8.0 };
        assert!(what == Caught::Crossing && (far(p, on) - r).abs() < 1e-9, "{seen:?}: {p:?} {what:?}");
    }
    let (p, what) = caught(&a, [59.28, 13.71], 2.0, 1.0);
    assert!(what == Caught::Crossing && (far(p, [50.0, 10.0]) - 10.0).abs() < 1e-9 && (8.0 + 0.4 * (p[0] - 45.0) - p[1]).abs() < 1e-9, "{p:?} {what:?}");
    // (it touches the circle in its topmost point: a quarter and a crossing on one spot)
    let (p, what) = caught(&a, [-40.0, 80.5], 2.0, 2.0);
    assert!(near(p, [-40.0, 80.5]) && what == Caught::Quarter, "{p:?} {what:?}");
    // two lines that would cross only if they were longer
    let a = app("line from 0 20 to 20 20; line from 23 10 to 23 19");
    assert_ne!(caught(&a, [23.0, 20.0], 6.0, -6.0).1, Caught::Crossing);
}

#[test]
fn while_shift_is_held_the_point_is_where_the_mouse_is() {
    let mut a = app("aux at 0 2.8 dir 1 0; aux at 4.872792 0 dir 1 2");
    let q = at(&a, [6.272792, 2.8]);
    let own = a.on_sketch(q.0 + 3.0, q.1 + 1.0).unwrap();
    a.script("ctrl on").unwrap();
    assert_eq!(a.catch(q.0 + 3.0, q.1 + 1.0).unwrap().1, Caught::Crossing, "Ctrl is for other things");
    a.script("ctrl off; shift on").unwrap();
    let (p, what) = a.catch(q.0 + 3.0, q.1 + 1.0).unwrap();
    assert!(near(p, own) && what == Caught::Free, "{p:?} {own:?}");
    // the point that is clicked, and the rim of a circle
    a.script(&format!("click {} {}", q.0 + 3.0, q.1 + 1.0)).unwrap();
    assert!(near(a.pending[0], own));
    a.script("shift off").unwrap();
    assert_eq!(a.catch(q.0 + 3.0, q.1 + 1.0).unwrap().1, Caught::Crossing);
    a.script("key esc; key c").unwrap();
    click(&mut a, [0.0, 0.0]);
    let q = at(&a, [6.272792, 2.8]);
    // on a crossing the rim runs through it, not beside it by the step of the radius
    a.script(&format!("click {} {}", q.0 + 2.0, q.1)).unwrap();
    let r = a.sketch_doc().circle(0).1;
    assert!((r - 6.272792f64.hypot(2.8)).abs() < 1e-8, "{r} {}", a.note);
}

#[test]
fn an_old_settings_file_follows_to_shift_and_a_chosen_ctrl_stays() {
    let dir = std::env::temp_dir().join(format!("cadaster-hold-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let first = Settings::load(&dir);
    assert_eq!((first.s("mouse.no_snap_while_held"), first.s("keys.smooth_end")), ("shift", "Space"));
    let file = std::fs::read_dir(crate::places::settings(&dir)).unwrap().map(|f| f.unwrap().path()).find(|f| std::fs::read_to_string(f).is_ok_and(|t| t.contains("no_snap_while_held"))).unwrap();
    let new = std::fs::read_to_string(&file).unwrap();
    // the person takes Ctrl again: it stays
    let mine = new.replace("no_snap_while_held = \"shift\"", "no_snap_while_held = \"ctrl\"");
    assert_ne!(mine, new);
    std::fs::write(&file, &mine).unwrap();
    assert_eq!(Settings::load(&dir).s("mouse.no_snap_while_held"), "ctrl");
    // a file of 0.0.104 (it does not know the other key)
    let old: String = mine.lines().filter(|l| !l.contains("smooth_end =")).map(|l| format!("{l}\n")).collect();
    std::fs::write(&file, old).unwrap();
    assert_eq!(Settings::load(&dir).s("mouse.no_snap_while_held"), "shift");
    assert_eq!(Settings::load(&dir).s("mouse.no_snap_while_held"), "shift");
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_typed_number_is_taken_as_typed_and_the_rest_follows_the_mouse() {
    let cross = "aux at 0 17.7 dir 1 0; aux at 30.3 0 dir 0 1";
    let x = [30.3, 17.7];
    // the length: 25 exactly, in the direction of the mouse, which stands beside the crossing
    let mut a = app(cross);
    click(&mut a, [0.0, 0.0]);
    let q = at(&a, x);
    a.script(&format!("move {} {}", q.0 + 4.0, q.1 + 3.0)).unwrap();
    let m = a.on_sketch(q.0 + 4.0, q.1 + 3.0).unwrap();
    "25\n".chars().for_each(|c| a.key(c));
    let l = m[0].hypot(m[1]);
    assert!(near(a.pending[1], [25.0 * m[0] / l, 25.0 * m[1] / l]), "{:?} {m:?}", a.pending);
    // the numbers are used up: the next piece catches again
    assert_eq!(a.catch(q.0 + 4.0, q.1 + 3.0).unwrap().1, Caught::Crossing);
    // the angle alone: the length is the way of the mouse along it, in no step
    let mut a = app(cross);
    click(&mut a, [0.0, 0.0]);
    a.script(&format!("move {} {}", q.0 + 4.0, q.1 + 3.0)).unwrap();
    "\t45\t".chars().for_each(|c| a.key(c));
    assert_eq!(a.catch(a.mouse_at().0, a.mouse_at().1).unwrap().1, Caught::Free);
    let long = (m[0] + m[1]) / 2f64.sqrt();
    a.key('\n');
    assert!(near(a.pending[1], [long / 2f64.sqrt(); 2]), "{:?}", a.pending);
    // X typed: Y is that of the mouse. Typed and taken back: it catches again
    let mut a = app(cross);
    a.set.put_quiet("fields.apply", "each_key");
    click(&mut a, [0.0, 0.0]);
    a.script(&format!("move {} {}", q.0 + 4.0, q.1 + 3.0)).unwrap();
    "\t\t\t\t12.5".chars().for_each(|c| a.key(c));
    let p = a.draw_target(a.catch(a.mouse_at().0, a.mouse_at().1).unwrap().0);
    assert!(near(p, [12.5, m[1]]), "{p:?}");
    (0..4).for_each(|_| a.key('\x08'));
    assert_eq!(a.catch(a.mouse_at().0, a.mouse_at().1).unwrap().1, Caught::Crossing);
    // a rectangle: its width is typed, its height is that of the mouse
    let mut a = app(cross);
    a.set.put_quiet("fields.apply", "each_key");
    a.key('r');
    click(&mut a, [0.0, 0.0]);
    a.script(&format!("move {} {}", q.0 + 4.0, q.1 + 3.0)).unwrap();
    "10\n".chars().for_each(|c| a.key(c));
    assert!(near(a.sketch_doc().line(1).1, [10.0, m[1]]), "{:?} {}", a.sketch_doc().line(1), a.note);
}

// (Ctrl keeps what it was for a drag, Shift does the same there)
#[test]
fn a_drag_goes_without_steps_with_ctrl_and_with_shift() {
    for key in ["ctrl", "shift"] {
        let mut a = app("line from 10.3 10 to 30 20");
        a.key('v');
        // (a quarter of the way along it: the number stands in the middle)
        let p = at(&a, [10.3 + 19.7 / 4.0, 12.5]);
        a.moved(p.0, p.1);
        a.press(p.0, p.1, "left");
        a.script(&format!("{key} on")).unwrap();
        a.moved(p.0 + 30.7, p.1 + 11.3);
        let by = a.carried().unwrap().0;
        assert!((by[0] - by[0].round()).abs() > 1e-3 || (by[1] - by[1].round()).abs() > 1e-3, "{key}: {by:?}");
        a.release("left");
        a.script(&format!("{key} off")).unwrap();
    }
}
