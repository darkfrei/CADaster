// the tool Move: steps, panel, accept and cancel (move_tool.rs); the middle button in every
// tool; which button turns the view (view.mouse)
use crate::app::{App, Drag, Mode, Tool};
use crate::move_tool::{shift_step, snap, turn_step};
use crate::settings::Settings;

fn app() -> App {
    let mut a = App::new(Settings::defaults());
    a.script("size 1200 760; rect from 0 0 to 40 30; extrude height 20; select row \"Part.1\"; ui model.move").unwrap();
    assert!(a.move_open(), "{}", a.note);
    a
}

/// straight at the plane XY (Z towards the person), so the ball "turn Z" runs round on the screen
fn front(a: &mut App) {
    a.view.turn = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
}

fn handle(a: &App, k: usize) -> (f64, f64) {
    let (mid, len) = a.mover().unwrap();
    let p = a.view.at(&App::handle(mid, len, k), a.size.0, a.size.1);
    (p[0], p[1])
}

fn pivot(a: &App) -> (f64, f64) {
    let p = a.view.at(&a.mover().unwrap().0, a.size.0, a.size.1);
    (p[0], p[1])
}

fn spot(a: &App, what: &str) -> (f64, f64) {
    let b = a.move_boxes().into_iter().find(|b| b.4 == what).unwrap();
    (b.0 + b.2 / 2.0, b.1 + b.3 / 2.0)
}

fn click(a: &mut App, p: (f64, f64), button: &str) {
    a.moved(p.0, p.1);
    a.press(p.0, p.1, button);
    a.release(button);
}

fn log(a: &App) -> Vec<String> {
    a.project.recipe().to_vec()
}

fn angle_of(line: &str) -> f64 {
    line.split(" angle ").nth(1).unwrap().split(' ').next().unwrap().parse().unwrap()
}

#[test]
fn the_step_of_a_turn_follows_the_lever() {
    for (lever, step) in [(0.0, 15.0), (22.0, 15.0), (68.0, 15.0), (69.0, 5.0), (343.0, 5.0), (344.0, 1.0), (687.0, 1.0), (688.0, 0.5), (3437.0, 0.5), (3438.0, 0.1)] {
        assert_eq!(turn_step(lever, 6.0), step, "{lever}");
    }
    assert_eq!(turn_step(460.0, 4.0), 0.5);
    // never less way than asked for, but for the coarsest step
    for i in 23..4000 {
        assert!(f64::from(i) * turn_step(f64::from(i), 6.0).to_radians() >= 6.0);
    }
}

#[test]
fn the_step_of_a_shift_follows_the_zoom() {
    for (scale, step) in [(0.01, 100.0), (0.08, 100.0), (0.1, 100.0), (0.16, 50.0), (0.8, 10.0), (1.6, 5.0), (7.9, 5.0), (8.0, 1.0), (13.5, 1.0), (16.0, 0.5), (80.0, 0.1), (160.0, 0.05), (800.0, 0.01), (9000.0, 0.01)] {
        assert_eq!(shift_step(scale, 8.0), step, "{scale}");
    }
    assert_eq!(format!("{} {} {}", snap(0.31, 0.1), snap(-0.2, 0.5), snap(37.6, 0.5)), "0.3 0 37.5");
}

#[test]
fn a_drag_with_a_short_lever_turns_by_15_and_with_a_long_one_by_half_a_degree() {
    let mut a = app();
    front(&mut a);
    let (from, c) = (handle(&a, 5), pivot(&a));
    let n = log(&a).len();
    // the mouse ends at this distance and this angle from the pivot (the ball is at 45 degrees)
    let at = |r: f64, deg: f64| (c.0 + r * deg.to_radians().cos(), c.1 - r * deg.to_radians().sin());
    let to = at(40.0, 45.0 + 28.0);
    a.script(&format!("drag {} {} {} {}", from.0, from.1, to.0, to.1)).unwrap();
    assert_eq!(angle_of(&log(&a)[n]), 30.0, "{:?}", log(&a));
    let to = at(700.0, 45.0 + 37.6);
    a.moved(from.0, from.1);
    a.press(from.0, from.1, "left");
    a.moved(to.0, to.1);
    assert!(a.note.contains("37.5 deg, step 0.5"), "{}", a.note);
    assert_eq!(a.move_label(5), "turn Z 37.5 deg, step 0.5");
    a.release("left");
    assert_eq!(angle_of(&log(&a)[n + 1]), 37.5, "{:?}", log(&a));
    assert_eq!(log(&a).len(), n + 2);
    assert_eq!(a.move_total(5), 67.5);
    // the no-snap key: exact
    a.hold = true;
    let to = at(300.0, 45.0 + 12.34);
    a.script(&format!("drag {} {} {} {}", from.0, from.1, to.0, to.1)).unwrap();
    assert!((angle_of(&log(&a)[n + 2]) - 12.34).abs() < 1e-5);
    // seen from behind the parts still follow the mouse
    a.hold = false;
    a.view.turn = [[-1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, -1.0]];
    let (from, c) = (handle(&a, 5), pivot(&a));
    let to = (c.0 - 40.0 * 73f64.to_radians().cos(), c.1 - 40.0 * 73f64.to_radians().sin());
    a.script(&format!("drag {} {} {} {}", from.0, from.1, to.0, to.1)).unwrap();
    assert_eq!(angle_of(&log(&a)[n + 3]), 30.0);
}

#[test]
fn a_circle_seen_from_its_edge_turns_with_the_way_of_the_mouse() {
    let mut a = app();
    front(&mut a);
    let from = handle(&a, 3);
    let n = log(&a).len();
    a.script(&format!("drag {} {} {} {}", from.0, from.1, from.0, from.1 + 50.0)).unwrap();
    // down: the front goes down, Y towards Z
    assert!(log(&a)[n].contains(" axis x ") && angle_of(&log(&a)[n]) > 20.0, "{:?}", log(&a));
}

#[test]
fn a_shift_snaps_by_the_zoom_of_the_moment() {
    let mut a = app();
    front(&mut a);
    let n = log(&a).len();
    for (scale, step) in [(4.0, 5.0), (20.0, 0.5)] {
        a.view.zoom *= scale / a.view.scale(a.size.0, a.size.1);
        let from = handle(&a, 0);
        a.script(&format!("drag {} {} {} {}", from.0, from.1, from.0 + 53.0, from.1)).unwrap();
        let line = log(&a).last().unwrap().clone();
        let dx: f64 = line.split("dx ").nth(1).unwrap().split(' ').next().unwrap().parse().unwrap();
        assert_eq!(dx, snap(53.0 / scale, step), "{line}");
    }
    assert_eq!(log(&a).len(), n + 2);
    // the wheel in the middle of a drag: the step and the place change at once
    a.view.zoom *= 4.0 / a.view.scale(a.size.0, a.size.1);
    let from = handle(&a, 1);
    a.moved(from.0, from.1);
    a.press(from.0, from.1, "left");
    a.moved(from.0, from.1 - 29.0);
    assert!(a.note.contains("5 mm, step 5"), "{}", a.note);
    a.wheel(8.0);
    assert!(a.view.scale(a.size.0, a.size.1) > 16.0);
    assert!(a.note.contains("7.5 mm, step 0.5") || a.note.contains("7 mm, step 0.5"), "{}", a.note);
    a.release("left");
    assert_eq!(a.move_total(1) % 0.5, 0.0);
}

#[test]
fn the_panel_shows_the_drag_and_takes_numbers() {
    let mut a = app();
    front(&mut a);
    let n = log(&a).len();
    let from = handle(&a, 0);
    a.script(&format!("drag {} {} {} {}", from.0, from.1, from.0 + 60.0, from.1)).unwrap();
    let dx = a.move_total(0);
    assert!(dx > 0.0);
    // a typed number is what the field shows then; the tool stays
    let f = spot(&a, "f0");
    a.script(&format!("click {} {}; key 1; key 2; key .; key 5; key enter", f.0, f.1)).unwrap();
    assert!(a.move_open());
    assert_eq!(a.move_total(0), 12.5);
    // Tab: the next field; the turn round Z by a number; the switch snap
    a.script("key tab; key tab; key tab; key tab; key tab; key 3; key 0; key enter").unwrap();
    assert_eq!((a.move_total(5), log(&a).len()), (30.0, n + 3));
    let s = spot(&a, "snap");
    click(&mut a, s, "left");
    assert_eq!(a.move_step(0), 0.0);
    click(&mut a, s, "left");
    // Enter with nothing typed: done, and no line more
    a.script("key enter").unwrap();
    assert!(!a.move_open() && log(&a).len() == n + 3, "{:?}", log(&a));
}

#[test]
fn a_middle_click_accepts_and_esc_or_a_right_click_puts_all_back() {
    for how in ["middle", "ok", "esc", "right", "cancel"] {
        let mut a = app();
        front(&mut a);
        let (before, poses) = (log(&a), a.project.poses());
        let from = handle(&a, 0);
        a.script(&format!("drag {} {} {} {}", from.0, from.1, from.0 + 60.0, from.1)).unwrap();
        let from = handle(&a, 5);
        a.script(&format!("drag {} {} {} {}", from.0, from.1, from.0 - 60.0, from.1)).unwrap();
        assert_eq!(log(&a).len(), before.len() + 2);
        a.script("key 7").unwrap();
        match how {
            "middle" | "right" => click(&mut a, (500.0, 600.0), how),
            // (the first Esc takes back the typed 7, the second cancels)
            "esc" => {
                a.key('\x1b');
                assert!(a.typed.is_empty() && a.move_open(), "{}", a.note);
                a.key('\x1b');
            }
            b => {
                let p = spot(&a, b);
                click(&mut a, p, "left");
            }
        }
        assert!(a.tool == Tool::Select && a.menu.is_none(), "{how}: {}", a.note);
        match how {
            // the typed 7 degrees were taken too
            "middle" | "ok" => assert_eq!(log(&a).len(), before.len() + 3, "{how}"),
            _ => assert!(log(&a) == before && a.project.poses() == poses, "{how}: {:?}", log(&a)),
        }
        assert_eq!(a.picks.len(), 1, "{how}: the part stays selected");
    }
}

#[test]
fn cancel_in_a_drag_after_an_undo_and_after_another_command() {
    let mut a = app();
    front(&mut a);
    let (before, poses) = (log(&a), a.project.poses());
    // Esc while the arrow is held
    let from = handle(&a, 0);
    a.moved(from.0, from.1);
    a.press(from.0, from.1, "left");
    a.moved(from.0 + 80.0, from.1);
    a.key('\x1b');
    a.release("left");
    assert!(log(&a) == before && a.project.poses() == poses);
    // an undo in between takes one of the two away, Cancel the other
    a.script("ui model.move; key 5; key enter; key 9; key enter").unwrap();
    assert_eq!((log(&a).len(), a.move_total(0)), (before.len() + 2, 9.0));
    a.run("undo");
    assert_eq!(a.move_total(0), 5.0);
    a.key('\x1b');
    assert!(log(&a) == before && a.project.poses() == poses);
    // a command of another kind stays, and so does what was before it
    a.script("ui model.move; key 5; key enter; color hex #ff0000 row \"Part.1\"; key tab; key 3; key enter").unwrap();
    let n = log(&a).len();
    assert_eq!(n, before.len() + 3, "{}", a.note);
    a.key('\x1b');
    assert_eq!(log(&a).len(), n - 1);
    assert!((a.project.poses()[a.project.find("Part.1").unwrap()].1[0] - poses[a.project.find("Part.1").unwrap()].1[0] - 5.0).abs() < 1e-9);
}

// ---------------------------------------------------- the middle button in the other tools

const FREE: (f64, f64) = (420.0, 640.0);

fn plain(script: &str) -> App {
    let mut a = App::new(Settings::defaults());
    a.script(&format!("size 1200 760; {script}")).unwrap();
    a
}

#[test]
fn a_middle_click_accepts_the_panels_of_the_other_tools() {
    // the panels of a pull
    for (script, word) in [
        ("rect from 10 0 to 40 30; key e; key 9", "make height 9"),
        ("rect from 10 0 to 40 30; key d", "revolve"),
        ("rect from 10 0 to 40 30; key j", "sheet.plate"),
        ("circle at 0 0 radius 20; extrude height 9; sketch add on 1; circle at 0 0 radius 18; key u", "conecut"),
    ] {
        let mut a = plain(script);
        assert!(a.pull().is_some(), "{script}: {}", a.note);
        click(&mut a, FREE, "middle");
        assert!(a.pull().is_none() && log(&a).iter().any(|l| l.starts_with(word)), "{word}: {} {:?}", a.note, log(&a));
    }
    // a name that is typed
    let mut a = plain("rect from 0 0 to 40 30; extrude height 20");
    a.naming = Some((a.project.find("Part.1").unwrap(), String::from("Leg")));
    click(&mut a, FREE, "middle");
    assert!(a.project.find("Leg.1").is_ok(), "{}", a.note);
    // the panel of the standard parts has nothing pending: it closes, as with its OK
    crate::addons::library::toggle(&mut a, crate::addons::ADDONS.iter().find_map(|x| x.library).unwrap());
    assert!(a.fast().is_some());
    let n = log(&a).len();
    click(&mut a, FREE, "middle");
    assert!(a.fast().is_none() && log(&a).len() == n);
}

#[test]
fn a_middle_click_on_a_list_or_menu_does_not_accept_the_panel_under_it() {
    let mut a = plain("rect from 0 0 to 40 30; key j");
    let n = log(&a).len();
    a.popup_open("material", vec![String::from("a"), String::from("b")]);
    click(&mut a, FREE, "middle");
    assert!(a.popup.is_none() && a.pull().is_some() && log(&a).len() == n);
    // a table list with a row selected by a right click: that row is taken
    a.open_table_list("thickness");
    let p = a.popup.as_ref().unwrap();
    let kind = p.kind;
    let item = p.items.last().unwrap().clone();
    a.list_chosen(kind, &item, true);
    let before = a.pull().unwrap().sheet.unwrap().t;
    click(&mut a, FREE, "middle");
    assert!(a.popup.is_none() && a.pull().is_some_and(|p| p.sheet.unwrap().t != before), "{}", a.note);
}

#[test]
fn a_middle_click_accepts_a_typed_setting() {
    let mut a = plain("");
    crate::settings_window::open(&mut a);
    a.swin.edit = Some((String::from("move.turn_step_px"), String::from("7")));
    click(&mut a, FREE, "middle");
    assert!(a.swin.edit.is_none() && a.swin.open);
    assert_eq!(a.set.s("move.turn_step_px"), "7", "{}", a.note);
    // nothing typed: nothing happens, the window stays
    click(&mut a, FREE, "middle");
    assert!(a.swin.open);
}

// ------------------------------------------------------------------ which button turns

#[test]
fn view_mouse_says_which_button_turns_the_view_and_clicks_stay_clicks() {
    for (value, turns, pans) in [("middle_turns", "mdrag", "rdrag"), ("right_turns", "rdrag", "mdrag")] {
        let mut a = plain("rect from 0 0 to 40 30; extrude height 20");
        assert_eq!(a.set.s("view.mouse"), "middle_turns");
        a.set.put_quiet("view.mouse", value);
        a.mode = Mode::Model;
        let (t, m) = (a.view.turn, a.view.middle);
        a.script(&format!("{pans} 500 500 560 530")).unwrap();
        assert!(a.view.turn == t && a.view.middle != m, "{value}: {pans} moves");
        let m = a.view.middle;
        a.script(&format!("{turns} 500 500 560 530")).unwrap();
        assert!(a.view.turn != t && a.view.middle == m, "{value}: {turns} turns");
        assert!(a.menu.is_none() && a.drag == Drag::None);
        // on one spot, with the hand shaking by 3 pixels: accept and menu, the view stands still
        let (t, m) = (a.view.turn, a.view.middle);
        a.script("select off; ui model.move; mdrag 500 500 503 500").unwrap();
        assert!(!a.move_open(), "{value}: {}", a.note);
        let p = a.project.find("Part.1").unwrap();
        let b = a.part_of(p).unwrap().middle;
        let q = a.view.at(&b, a.size.0, a.size.1);
        a.script(&format!("rdrag {} {} {} {}", q[0], q[1], q[0] + 3.0, q[1])).unwrap();
        assert!(!a.tool_buttons().is_empty(), "{value}: {}", a.note);
        // the menu is closed by a middle click, nothing else happens
        let n = log(&a).len();
        click(&mut a, FREE, "middle");
        assert!(a.menu.is_none() && a.tool_buttons().is_empty() && log(&a).len() == n);
        assert!(a.view.turn == t && a.view.middle == m, "{value}");
        // a drag that comes back is no click: the tool stays on
        a.script("ui model.move").unwrap();
        a.press(500.0, 500.0, "middle");
        a.moved(560.0, 500.0);
        a.moved(500.0, 500.0);
        a.release("middle");
        assert!(a.move_open(), "{value}");
    }
}

// ------------------------------------------------------------------ the border of the tree

#[test]
fn the_border_of_the_tree_is_dragged() {
    let mut a = plain("rect from 0 0 to 40 30; extrude height 20; select off");
    a.mode = Mode::Model;
    let (w, x) = (a.tree_w(), a.view.shift[0]);
    assert_eq!(w, 250.0);
    a.moved(w, 500.0);
    assert!(a.on_tree_edge(w - 3.0, 500.0) && a.on_tree_edge(w + 1.0, 500.0) && !a.on_tree_edge(w + 2.0, 500.0) && !a.on_tree_edge(w, 50.0));
    a.script("drag 250 500 330 520").unwrap();
    assert_eq!((a.tree_w(), a.set.s("layout.tree_width"), a.view.shift[0]), (330.0, "330", x + 40.0));
    // the limits: 80 pixels and half of the window
    a.script("drag 330 500 3 500").unwrap();
    assert_eq!(a.tree_w(), 80.0);
    a.frame();
    a.script("drag 80 500 1100 500").unwrap();
    assert_eq!(a.tree_w(), 600.0);
    // a smaller window keeps half for the view
    a.sized(900, 700);
    assert_eq!(a.tree_w(), 450.0);
    a.sized(1200, 760);
    a.script("dclick 600 500").unwrap();
    assert_eq!((a.tree_w(), a.view.shift[0]), (250.0, x));
    // hidden: there is no border; shown again: the width of before
    a.script("drag 250 500 300 500; view tree off").unwrap();
    assert!(a.tree_w() == 0.0 && !a.on_tree_edge(0.0, 500.0));
    a.script("view tree on").unwrap();
    assert_eq!(a.tree_w(), 300.0);
    // a click just beside the border picks in the view
    let p = a.view.at(&[1.0, 15.0, 10.0], a.size.0, a.size.1);
    a.view.shift[0] -= p[0] - 303.0;
    a.script(&format!("click 303 {}", p[1])).unwrap();
    assert_eq!(a.picks, vec![a.project.find("Part.1").unwrap()], "{}", a.note);
}

#[test]
fn names_and_the_section_switch_follow_the_width_of_the_tree() {
    let mut a = plain("rect from 0 0 to 40 30; rename row \"Sketch.1\" to \"A sketch with a rather long name here\"");
    for wide in [80.0, 140.0, 420.0] {
        a.script(&format!("dclick {} 500; drag 250 500 {wide} 500", a.tree_w())).unwrap();
        assert_eq!(a.tree_w(), wide);
        a.frame();
        // the switch of the first row stays at the right edge
        let (y, was) = (a.bar_h() + 8.0 + 1.5 * a.row_h(), a.section);
        a.script(&format!("click {} {y}", wide - 12.0)).unwrap();
        assert!(a.section != was, "{wide}: {}", a.note);
    }
}

#[test]
fn the_row_editor_accepts_a_middle_click_but_the_question_delete_does_not() {
    let mut a = plain("rect from 0 0 to 40 30; key j");
    a.open_table_list("thickness");
    let p = a.popup.as_ref().unwrap();
    let (kind, item) = (p.kind, p.items.last().unwrap().clone());
    a.list_chosen(kind, &item, true);
    let press = |a: &mut App, what: &str| {
        let b = a.list_boxes(a.popup.as_ref().unwrap()).into_iter().find(|b| b.4 == what).unwrap();
        click(a, (b.0 + b.2 / 2.0, b.1 + b.3 / 2.0), "left");
    };
    press(&mut a, "delete");
    assert!(a.pui.confirm.is_some(), "{}", a.note);
    click(&mut a, FREE, "middle");
    assert!(a.pui.confirm.is_some());
    a.key('\x1b');
    press(&mut a, "edit");
    assert!(a.pui.editor.is_some(), "{}", a.note);
    click(&mut a, FREE, "middle");
    assert!(a.pui.editor.is_none() && a.popup.is_some(), "{}", a.note);
}

/// while a handle is dragged nothing is cut anew (setting move.cut release): the body is made once, at the drop, and it is
/// the one that the typed command makes. With move.cut live it is made at every step (0.0.74)
#[test]
fn a_drag_of_a_negative_body_cuts_once_at_the_drop() {
    let made = || crate::doc::REBUILDS.with(|n| n.get());
    let start = "size 1200 760; rect from 0 0 to 40 30; extrude height 10; negative hole diameter 6 depth 5 at 10 10 10 normal 0 0 1 of Part.1";
    let volume = |a: &App| match &a.project.nodes[a.project.find("Part.1").unwrap()].kind {
        crate::project::Kind::Part(d) => (d.part.as_ref().unwrap().volume, d.part.as_ref().unwrap().middle),
        _ => panic!("no part"),
    };
    for (how, while_dragged) in [("release", 0), ("live", 2)] {
        let mut a = App::new(Settings::defaults());
        a.script(&format!("{start}; set move.cut {how}; select row \"Hole D6\"; ui model.move")).unwrap();
        assert!(a.move_open(), "{}", a.note);
        front(&mut a);
        let from = handle(&a, 0);
        let (n, before) = (log(&a).len(), made());
        a.moved(from.0, from.1);
        a.press(from.0, from.1, "left");
        a.moved(from.0 + 60.0, from.1);
        a.moved(from.0 + 120.0, from.1);
        assert_eq!(made() - before, while_dragged, "{how}: {}", a.note);
        assert_eq!(a.note.contains("the cuts follow then"), how == "release", "{}", a.note);
        a.release("left");
        assert_eq!(log(&a).len(), n + 1, "{how}: {}", a.note);
        // one more for the drop (with live: the places of before are put back first)
        assert_eq!(made() - before, while_dragged + if how == "live" { 2 } else { 1 }, "{how}: {:?}", log(&a));
        let mut typed = App::new(Settings::defaults());
        typed.script(&format!("{start}; {}", log(&a)[n].trim())).unwrap();
        assert_eq!(volume(&a), volume(&typed), "{how}: {}", log(&a)[n]);
    }
}
