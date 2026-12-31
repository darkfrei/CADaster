// the frame of a sketch: helper lines are drawn only inside it (sketch_border.rs)
use crate::app::{App, Mode, Sel, Tool};
use crate::settings::Settings;

type P = [f64; 2];

fn app(cmds: &str) -> App {
    let mut a = App::new(Settings::defaults());
    a.script(&format!("size 1400 900; ui sketch.xy; {cmds}; key v")).unwrap();
    assert!(!a.note.starts_with('!'), "{}", a.note);
    a
}

/// the places of the sketch where this colour is painted
fn painted(a: &App, color: u32) -> Vec<P> {
    let c = a.frame();
    let mut px = vec![0; c.w * c.h];
    crate::soft::paint(&c, &mut px);
    (0..px.len()).filter(|&i| px[i] == color).filter_map(|i| a.on_sketch((i % c.w) as f64 + 0.5, (i / c.w) as f64 + 0.5)).collect()
}

const MARK: u32 = 0x12fe34;

#[test]
fn a_helper_line_is_drawn_from_edge_to_edge_of_the_frame_and_not_outside_it() {
    // a slanted line: nothing else has its colour
    let mut a = app("rect from 0 0 to 40 30; aux at 0 0 dir 2 1");
    a.set.put_quiet("colors.helper_line", "#12fe34");
    let b = a.shown_border();
    assert_eq!(b, [-10.0, -10.0, 50.0, 40.0]);
    let seen = painted(&a, MARK);
    assert!(seen.len() > 100, "{}", seen.len());
    for p in &seen {
        assert!(p[0] > b[0] - 1.0 && p[0] < b[2] + 1.0 && p[1] > b[1] - 1.0 && p[1] < b[3] + 1.0, "drawn outside: {p:?}");
    }
    // ... and it reaches both edges: y = x / 2 leaves the frame at -10 -5 and at 50 25
    assert!(seen.iter().any(|p| p[0] < -7.0) && seen.iter().any(|p| p[0] > 47.0));
    // the line under the mouse and picked is cut the same way
    a.sel = Sel::Helper(2);
    a.set.put_quiet("colors.helper_selected", "#12fe34");
    a.set.put_quiet("colors.helper_line", "#6f86b3");
    let lit = painted(&a, MARK);
    assert!(lit.len() > 100 && lit.iter().all(|p| p[0] > -11.0 && p[0] < 51.0), "{}", lit.len());
}

#[test]
fn level_and_upright_lines_make_the_frame_reach_them_and_a_slanted_one_does_not() {
    let a = app("rect from 0 0 to 40 30; aux at 0 0 dir 1 1; aux at 500 500 dir 1 -1");
    assert_eq!(a.shown_border(), [-10.0, -10.0, 50.0, 40.0]);
    // a crossing far out: a level and an upright line bring the frame to it
    let a = app("rect from 0 0 to 40 30; aux at 7 300 dir 1 0; aux at 400 9 dir 0 1");
    assert_eq!(a.shown_border(), [-10.0, -10.0, 410.0, 310.0]);
    let a = app("rect from 0 0 to 40 30; aux at 0 -80 dir 1 0");
    assert_eq!(a.shown_border(), [-10.0, -90.0, 50.0, 40.0]);
    // an empty sketch: the empty plane, reached out the same way; its two axes end at it
    let a = app("aux at 0 250 dir 1 0");
    assert_eq!(a.shown_border(), [-10.0, -10.0, 100.0, 260.0]);
    let a = app("");
    assert_eq!(a.shown_border(), [-10.0, -10.0, 100.0, 100.0]);
    assert_eq!(a.helper_run(&([0.0, 0.0], [1.0, 0.0])), [[-10.0, 0.0], [100.0, 0.0]]);
    assert_eq!(a.helper_run(&([0.0, 0.0], [0.0, 1.0])), [[0.0, -10.0], [0.0, 100.0]]);
}

#[test]
fn a_click_and_a_snap_on_the_undrawn_run_of_a_line_still_work() {
    let mut a = app("rect from 0 0 to 40 30; aux at 0 0 dir 2 1; aux at 70 35 dir 1 -1");
    a.script("view fit").unwrap();
    // (further away: there is room outside the frame)
    a.view.zoom *= 0.35;
    assert_eq!(a.shown_border(), [-10.0, -10.0, 50.0, 40.0]);
    // 90 45 lies on line 2, far outside the frame
    let q = a.px([90.0, 45.0]);
    let area = a.work_area();
    assert!(q[0] > area[0] && q[0] < area[2] && q[1] > area[1] && q[1] < area[3], "{q:?} {area:?}");
    assert_eq!(a.helper_under(q[0], q[1]), Some(2));
    assert!(a.base_under(q[0], q[1]).is_some());
    a.script(&format!("click {} {}", q[0], q[1])).unwrap();
    assert_eq!(a.sel, Sel::Helper(2));
    a.script("ui sketch.line").unwrap();
    assert_eq!(a.catch(q[0], q[1] + 3.0).unwrap().1, crate::catching::Caught::Helper);
    // two lines that cross out there are caught at their crossing, and a line drawn from it makes the frame hold it
    let x = a.px([70.0, 35.0]);
    let (p, what) = a.catch(x[0] + 2.0, x[1] + 2.0).unwrap();
    assert!(what == crate::catching::Caught::Crossing && (p[0] - 70.0).abs() < 1e-9 && (p[1] - 35.0).abs() < 1e-9, "{p:?} {what:?}");
    a.script(&format!("click {} {}", x[0], x[1])).unwrap();
    let y = a.px([90.0, 10.0]);
    a.script(&format!("click {} {}; key v", y[0], y[1])).unwrap();
    assert!(a.shown_border()[2] > 99.9 && a.shown_border()[3] > 44.9, "{:?}: {}", a.shown_border(), a.note);
}

#[test]
fn the_frame_does_not_get_smaller_while_a_tool_is_taken() {
    let mut a = app("rect from 0 0 to 40 30; circle at 200 0 diameter 20");
    let wide = a.shown_border();
    assert_eq!(wide[2], 220.0);
    a.script("ui sketch.line").unwrap();
    assert_eq!(a.tool, Tool::Line);
    assert_eq!(a.shown_border(), wide);
    a.script("delete circle 0").unwrap();
    assert_eq!(a.sketch_doc().circles_there().count(), 0, "{}", a.note);
    assert_eq!(a.shown_border(), wide, "it shrank under the hand");
    // a finished line sets it anew
    a.script("line from 0 30 to 60 30").unwrap();
    assert_eq!(a.shown_border(), [-10.0, -10.0, 70.0, 40.0]);
    // and with the tool put away it is what is drawn
    a.script("undo; key v").unwrap();
    assert_eq!(a.mode, Mode::Sketch);
    assert_eq!(a.shown_border(), [-10.0, -10.0, 50.0, 40.0]);
}
