use super::{finish, wake};
use crate::app::App;
use crate::settings::Settings;
use crate::view::View;
use std::time::{Duration, Instant};

const AT: (f64, f64) = (640.0, 430.0);

fn app() -> App {
    let mut a = App::new(Settings::defaults());
    run(&mut a, "size 1000 700");
    run(&mut a, "move 640 430");
    a
}

fn run(a: &mut App, line: &str) {
    a.script(line).unwrap();
}

// the view after so many notches as it was before the glide: each a jump
fn jumped(a: &App, notches: &[((f64, f64), f64)]) -> View {
    let mut v = a.view.clone();
    let percent = 1.0 + a.set.n("view.zoom_percent") / 100.0;
    for (at, n) in notches {
        v.zoom_by(percent.powf(*n), a.limits(), Some(*at), a.size.0, a.size.1);
    }
    v
}

// the point of the world (in the plane through the middle) that is shown at a pixel
fn under(a: &App, at: (f64, f64)) -> [f64; 3] {
    let (w, h) = a.size;
    let k = a.view.scale(w, h);
    let (x, y) = ((at.0 - w as f64 / 2.0 - a.view.shift[0]) / k, -(at.1 - h as f64 / 2.0 - a.view.shift[1]) / k);
    [0, 1, 2].map(|i| a.view.middle[i] + a.view.turn[0][i] * x + a.view.turn[1][i] * y)
}

fn off(a: &App, p: &[f64; 3], at: (f64, f64)) -> f64 {
    let s = a.view.at(p, a.size.0, a.size.1);
    (s[0] - at.0).hypot(s[1] - at.1)
}

fn near(a: &View, b: &View) -> bool {
    (a.zoom - b.zoom).abs() < 1e-12 * b.zoom && (0..3).all(|i| (a.middle[i] - b.middle[i]).abs() < 1e-9)
}

#[test]
fn glide_one_notch_ends_as_the_jump_did_and_is_between_on_the_way() {
    let mut a = app();
    a.corner();
    run(&mut a, "anim window on");
    let (from, to) = (a.view.zoom, jumped(&a, &[(AT, 1.0)]));
    run(&mut a, "wheel 1");
    assert_eq!(a.view.zoom, from);
    run(&mut a, "tick 0.1");
    // quick at first: in half the time more than half of the way, not all of it
    assert!(a.view.zoom > (from * to.zoom).sqrt() && a.view.zoom < to.zoom, "{}", a.view.zoom);
    run(&mut a, "tick 0.1");
    assert_eq!((a.view.zoom, a.view.middle), (to.zoom, to.middle));
    let end = a.view.middle;
    run(&mut a, "tick 1");
    assert_eq!((a.view.zoom, a.view.middle), (to.zoom, end));
}

#[test]
fn glide_keeps_the_place_under_the_mouse_all_the_way() {
    let mut a = app();
    a.corner();
    run(&mut a, "anim window on");
    let p = under(&a, AT);
    run(&mut a, "wheel 4");
    for _ in 0..25 {
        run(&mut a, "tick 0.01");
        assert!(off(&a, &p, AT) < 0.5, "{}", off(&a, &p, AT));
    }
    // the mouse has moved before the next notch: what is SHOWN there then stays there
    run(&mut a, "wheel -2");
    run(&mut a, "tick 0.05");
    run(&mut a, "move 500 300");
    let p = under(&a, (500.0, 300.0));
    run(&mut a, "wheel -3");
    for _ in 0..25 {
        run(&mut a, "tick 0.01");
        assert!(off(&a, &p, (500.0, 300.0)) < 0.5, "{}", off(&a, &p, (500.0, 300.0)));
    }
}

#[test]
fn glide_notches_on_the_way_add_up_and_the_picture_does_not_stand() {
    let mut a = app();
    run(&mut a, "anim window on");
    let to = jumped(&a, &[(AT, 1.0), (AT, 1.0), (AT, 1.0)]);
    let mut seen = vec![a.view.zoom];
    for _ in 0..3 {
        run(&mut a, "wheel 1");
        for _ in 0..3 {
            run(&mut a, "tick 0.01");
            seen.push(a.view.zoom);
        }
    }
    assert!(seen.windows(2).all(|z| z[1] > z[0]), "{seen:?}");
    run(&mut a, "tick 0.2");
    assert!(near(&a.view, &to), "{} {}", a.view.zoom, to.zoom);
}

#[test]
fn glide_of_0_seconds_is_the_jump() {
    let mut a = app();
    a.set.put_quiet("view.zoom_seconds", "0");
    run(&mut a, "anim window on");
    a.glide.hand = true;
    let to = jumped(&a, &[(AT, 2.0)]);
    a.wheel(2.0);
    assert_eq!((a.view.zoom, a.view.middle), (to.zoom, to.middle));
    assert_eq!(wake(&mut a, Instant::now()), (false, None));
}

#[test]
fn glide_is_not_waited_for_by_a_script() {
    let mut a = app();
    let to = jumped(&a, &[(AT, 3.0)]);
    let file = std::env::temp_dir().join("cadaster-glide-test.ppm");
    run(&mut a, &format!("wheel 3; shot {}", file.display()));
    assert_eq!((a.view.zoom, a.view.middle), (to.zoom, to.middle));
    assert_eq!(wake(&mut a, Instant::now()), (false, None));
    // a wheel of the mouse that is on its way: shot shows the goal
    let to = jumped(&a, &[(AT, 1.0)]);
    a.glide.hand = true;
    a.wheel(1.0);
    a.glide.hand = false;
    assert!(a.view.zoom < to.zoom);
    run(&mut a, &format!("shot {}", file.display()));
    assert_eq!(a.view.zoom, to.zoom);
    let _ = std::fs::remove_file(file);
}

#[test]
fn glide_of_a_hand_asks_for_frames_until_the_goal_and_then_for_none() {
    let mut a = app();
    let from = a.view.zoom;
    let to = jumped(&a, &[(AT, 1.0), (AT, 1.0)]);
    a.glide.hand = true;
    a.wheel(1.0);
    std::thread::sleep(Duration::from_millis(20));
    // a second notch before any picture was drawn: the view has gone on by itself
    a.wheel(1.0);
    a.glide.hand = false;
    assert!(a.view.zoom > from && a.view.zoom < to.zoom);
    let now = Instant::now();
    let (draw, next) = wake(&mut a, now);
    assert!(draw && next.is_some());
    // before the next frame is due: nothing to draw
    assert_eq!(wake(&mut a, now), (false, next));
    assert_eq!(wake(&mut a, now + Duration::from_millis(400)), (true, None));
    assert!(near(&a.view, &to));
    assert_eq!(wake(&mut a, now + Duration::from_millis(500)), (false, None));
}

#[test]
fn glide_ends_before_a_press_and_the_press_is_handled_at_the_goal() {
    let mut a = app();
    for line in ["sketch xy", "rect from -10 -10 to 10 10", "extrude height 5"] {
        run(&mut a, line);
    }
    let o = a.view.at(&[0.0; 3], a.size.0, a.size.1);
    run(&mut a, &format!("move {} {}", o[0], o[1]));
    run(&mut a, "anim window on");
    let k = a.view.scale(a.size.0, a.size.1);
    // outside the body now, on it after three notches
    let x = o[0] + 15.0 * k;
    a.picks.clear();
    a.picked = None;
    a.face = None;
    run(&mut a, "wheel 3");
    let to = jumped(&a, &[((o[0], o[1]), 3.0)]);
    run(&mut a, "tick 0.02");
    assert!(a.view.zoom < 1.5 * to.zoom / 1.953125);
    run(&mut a, &format!("click {x} {}", o[1]));
    assert_eq!(a.view.zoom, to.zoom);
    assert!(a.face.is_some(), "the click missed the body: {}", a.note);
    for press in ["key l", "dclick 990 690", "type a"] {
        run(&mut a, "key esc");
        run(&mut a, "wheel -1");
        let from = a.view.zoom;
        run(&mut a, press);
        assert!(a.view.zoom < from, "{press}");
        assert!(!finish(&mut a), "{press}");
    }
}

#[test]
fn glide_is_dropped_when_something_else_changes_the_view() {
    let mut a = app();
    run(&mut a, "anim window on");
    run(&mut a, "wheel 3");
    run(&mut a, "tick 0.02");
    a.view.fit([1.0, 2.0, 3.0], 40.0, 0.5, a.limits());
    let fitted = a.view.clone();
    run(&mut a, "tick 1");
    assert_eq!((a.view.zoom, a.view.middle), (fitted.zoom, fitted.middle));
    // and at the limit of the zoom there is no way to go
    a.view.zoom = a.limits().1;
    run(&mut a, "wheel 1");
    assert!(!finish(&mut a));
}

// ---------------------------------------------------------------- what the program itself changes (view.glide_seconds)

fn same(a: &View, b: &View) -> bool {
    super::same(a, b)
}

// the rows are square to each other and of length 1
fn is_turn(t: &[[f64; 3]; 3]) -> bool {
    (0..3).all(|i| (0..3).all(|j| ((0..3).map(|k| t[i][k] * t[j][k]).sum::<f64>() - if i == j { 1.0 } else { 0.0 }).abs() < 1e-9))
}

fn block() -> App {
    let mut a = app();
    run(&mut a, "rect from 0 0 to 50 40; extrude height 20");
    a.view.drag(0.3, 0.2);
    a.view.pan(40.0, 10.0, 1000, 700);
    a
}

#[test]
fn glide_every_change_the_program_makes_goes_there_from_the_view_of_before() {
    for line in ["view top", "view front", "view corner", "view flip", "view fit", "ui sketch.xz", "ui view.at_sketch"] {
        // without a window: at once
        let mut a = block();
        run(&mut a, line);
        let goal = a.view.clone();
        let mut a = block();
        run(&mut a, "anim window on");
        let was = a.view.clone();
        run(&mut a, line);
        assert!(same(&a.view, &was) && a.glide.run.is_some(), "{line}: it begins where it was");
        run(&mut a, "tick 0.15");
        assert!(!same(&a.view, &was) && !same(&a.view, &goal) && is_turn(&a.view.turn), "{line}: on its way");
        run(&mut a, "tick 0.15");
        assert!(same(&a.view, &goal) && a.glide.run.is_none(), "{line}: at the goal after 0.3 seconds");
    }
}

#[test]
fn glide_of_the_program_ends_at_its_goal_before_a_key_and_a_click() {
    for next in ["key g", "click 900 650", "view top"] {
        let mut a = block();
        run(&mut a, "view top");
        let goal = a.view.clone();
        let mut a = block();
        run(&mut a, "anim window on; view top; tick 0.1");
        run(&mut a, next);
        assert!(same(&a.view, &goal) && a.glide.run.is_none(), "{next}");
    }
}

// the window itself: glide_ends before an event, glide_from after it, then the clock of the machine
#[test]
fn glide_of_the_program_runs_by_the_clock_in_a_window() {
    let mut a = block();
    let was = a.glide_ends();
    a.key('\u{e03b}');
    let goal = a.view.clone();
    a.glide_from(was.clone(), true);
    assert!(same(&a.view, &was) && !a.glide.hand);
    let t = Instant::now();
    assert!(wake(&mut a, t + Duration::from_millis(100)).0 && !same(&a.view, &goal) && !same(&a.view, &was));
    assert_eq!((wake(&mut a, t + Duration::from_millis(400)), same(&a.view, &goal)), ((true, None), true));
}

#[test]
fn glide_half_a_turn_and_a_mirror_image() {
    let mut a = View::front();
    let mut b = View::front();
    b.turn = [[-1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, -1.0]];
    let m = super::between(&a, &b, 0.5);
    assert!(is_turn(&m.turn) && (m.turn[1][1] - 1.0).abs() < 1e-9);
    a.turn[0][0] = -1.0;
    assert_eq!(super::between(&a, &b, 0.5).turn, b.turn);
}

#[test]
fn glide_seconds_0_jumps_and_the_number_is_the_time() {
    let mut a = block();
    run(&mut a, "view top");
    let goal = a.view.clone();
    let mut a = block();
    run(&mut a, "anim window on; set view.glide_seconds 0; view top");
    assert!(same(&a.view, &goal) && a.glide.run.is_none());
    let mut a = block();
    run(&mut a, "anim window on; set view.glide_seconds 1; view top; tick 0.9");
    assert!(!same(&a.view, &goal));
    run(&mut a, "tick 0.1");
    assert!(same(&a.view, &goal));
}
