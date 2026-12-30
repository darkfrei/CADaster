//! EDGES PICKED BY THE MOUSE (edge_pick.rs, fillet_panel.rs), clicked through App's own mouse functions: a click near an
//! edge takes the edge and away from it the face; Shift+click once, then plain clicks add and take out, Esc and a click on
//! nothing end it; a selection is of one kind; edges picked before the tool are its edges; while the panel is open a click
//! adds or takes out; the panel names the edges in one line; a second click on the same place takes the edge behind; the
//! menu of an edge and of a face; the preview; a right click that
//! selects and shows the menu, but no arrow.
use crate::app::App;
use crate::fillet_panel::Spot;
use crate::app::right_menu::Button;
use crate::settings::Settings;

/// a block 60 x 40 x 14 seen from a corner: three of its upright edges are seen, the fourth is behind it
fn block() -> App {
    let mut a = App::new(Settings::defaults());
    a.script("size 1600 900; rect from 0 0 to 60 40; extrude height 14; view corner; view fit; select off").unwrap();
    a
}

/// the place on the screen of a point of the model
fn at(a: &App, p: [f64; 3]) -> (f64, f64) {
    let q = a.view.at(&p, a.size.0, a.size.1);
    (q[0], q[1])
}

fn click(a: &mut App, p: (f64, f64)) {
    a.moved(p.0, p.1);
    a.press(p.0, p.1, "left");
    a.release("left");
    let _ = a.frame();
}

fn shift_click(a: &mut App, p: (f64, f64)) {
    a.shift = true;
    click(a, p);
    a.shift = false;
}

fn right(a: &mut App, p: (f64, f64)) {
    a.moved(p.0, p.1);
    a.press(p.0, p.1, "right");
    a.release("right");
}

fn press_button(a: &mut App, b: Button) {
    let r = a.tool_boxes().into_iter().find(|x| x.0 == b).unwrap_or_else(|| panic!("{b:?} not in {:?}", a.tool_buttons())).1;
    click(a, (r[0] + r[2] / 2.0, r[1] + r[3] / 2.0));
}

fn panel_click(a: &mut App, s: Spot) {
    let b = a.blend_boxes().into_iter().find(|b| b.0 == s).unwrap_or_else(|| panic!("{s:?} is not shown")).1;
    let p = (b.0 + b.2 / 2.0, b.1 + b.3 / 2.0);
    assert_eq!(a.blend_spot(p.0, p.1), Some(s));
    click(a, p);
}

/// the middles of the four upright edges: the seen ones, and the hidden one
fn uprights(a: &App) -> (Vec<(f64, f64)>, (f64, f64)) {
    let all: Vec<(f64, f64)> = [[0.0, 0.0], [60.0, 0.0], [60.0, 40.0], [0.0, 40.0]].iter().map(|p| at(a, [p[0], p[1], 7.0])).collect();
    let (seen, hidden): (Vec<_>, Vec<_>) = all.into_iter().partition(|p| a.edges_near(p.0, p.1).iter().any(|n| n.seen));
    assert_eq!((seen.len(), hidden.len()), (3, 1), "a corner view");
    (seen, hidden[0])
}

fn last(a: &App) -> String {
    a.project.recipe().last().cloned().unwrap_or_default()
}

fn on(a: &App) -> usize {
    a.rounding().expect("the panel").on.len()
}

#[test]
fn a_click_near_an_edge_takes_the_edge_and_away_from_it_the_face() {
    let mut a = block();
    let (seen, _) = uprights(&a);
    let e = seen[0];
    let near = (e.0 + 4.0, e.1);
    a.moved(near.0, near.1);
    assert!(a.hover_edge.is_some(), "the edge lights up");
    click(&mut a, near);
    assert_eq!((a.picked_edges().len(), a.picks.len(), a.chosen.faces.len()), (1, 0, 0), "{}", a.note);
    assert!(a.note.starts_with("selected: an edge of "), "{}", a.note);
    // the same one clicked again is taken out
    click(&mut a, near);
    assert!(a.picked_edges().is_empty(), "{}", a.note);
    let top = at(&a, [30.0, 20.0, 14.0]);
    click(&mut a, top);
    assert_eq!((a.picked_edges().len(), a.picks.len(), a.chosen.faces.len()), (0, 1, 1), "{}", a.note);
    // the setting is the reach: with 2 pixels the same place is on a face
    click(&mut a, near);
    assert_eq!(a.picked_edges().len(), 1);
    a.script("select off; set mouse.edge_pixels 2").unwrap();
    click(&mut a, near);
    assert!(a.picked_edges().is_empty(), "{}", a.note);
}

#[test]
fn shift_once_then_every_click_adds_or_takes_out() {
    let mut a = block();
    let (seen, _) = uprights(&a);
    shift_click(&mut a, seen[0]);
    click(&mut a, seen[1]);
    click(&mut a, seen[2]);
    assert_eq!(a.picked_edges().len(), 3, "{}", a.note);
    assert_eq!(a.note, "adding to the selection: 3 edges of Part.1; Esc ends".replace("3 edges of Part.1", &a.selected_words()));
    click(&mut a, seen[1]);
    assert_eq!(a.picked_edges().len(), 2, "{}", a.note);
    // another kind is refused, the selection stays
    let top = at(&a, [30.0, 20.0, 14.0]);
    click(&mut a, top);
    assert!(a.note.starts_with("! a face is not added") && a.picked_edges().len() == 2 && a.chosen.faces.is_empty(), "{}", a.note);
    a.key('\x1b');
    assert!(a.picked_edges().is_empty() && !a.pick.adding);
    click(&mut a, seen[0]);
    click(&mut a, seen[1]);
    assert_eq!(a.picked_edges().len(), 1, "after Esc a click selects one again");
    // a click on nothing ends it too
    shift_click(&mut a, seen[0]);
    click(&mut a, (1500.0, 850.0));
    assert!(a.picked_edges().is_empty() && !a.pick.adding, "{}", a.note);
    // and a tool takes the selection
    shift_click(&mut a, seen[0]);
    a.key('m');
    assert!(a.picked_edges().is_empty() && !a.pick.adding);
}

#[test]
fn faces_and_parts_are_collected_among_their_own_kind() {
    let mut a = block();
    let (top, front, (seen, _)) = (at(&a, [30.0, 20.0, 14.0]), at(&a, [30.0, 0.0, 7.0]), uprights(&a));
    let side = if a.pick_front(front.0, front.1).is_some() { front } else { at(&a, [30.0, 40.0, 7.0]) };
    shift_click(&mut a, top);
    click(&mut a, side);
    assert_eq!(a.chosen.faces.len(), 2, "{}", a.note);
    assert!(a.note.contains("2 faces of Part.1"), "{}", a.note);
    click(&mut a, seen[0]);
    assert!(a.note.starts_with("! an edge is not added") && a.chosen.faces.len() == 2, "{}", a.note);
    click(&mut a, top);
    click(&mut a, side);
    assert!(a.chosen.faces.is_empty() && a.picks.is_empty() && a.pick.adding, "{}", a.note);
    // whole parts: rows of the tree, then clicks on the bodies
    a.script("select off; copy row Part.1; place row Part.2 dx 90; view fit").unwrap();
    a.key('\x1b');
    a.script("select row Part.1").unwrap();
    let other = at(&a, [120.0, 20.0, 14.0]);
    shift_click(&mut a, other);
    assert_eq!((a.picks.len(), a.chosen.faces.len()), (2, 0), "{}", a.note);
    let first = at(&a, [30.0, 20.0, 14.0]);
    click(&mut a, first);
    assert_eq!(a.picks.len(), 1, "{}", a.note);
}

#[test]
fn edges_picked_before_the_tool_are_its_edges() {
    for (button, start) in [("ui model.fillet", "fillet radius 5 "), ("ui model.chamfer", "chamfer size 5 ")] {
        let mut a = block();
        let (seen, _) = uprights(&a);
        shift_click(&mut a, seen[0]);
        click(&mut a, seen[2]);
        assert!(a.run(button), "{}", a.note);
        assert_eq!(on(&a), 2, "{}", a.note);
        assert!(a.picked_edges().is_empty() && !a.pick.adding, "the tool took the selection");
        a.key('5');
        a.key('\n');
        assert!(a.rounding().is_none() && last(&a).starts_with(start) && last(&a).matches(" edge ").count() == 2, "{} {}", last(&a), a.note);
    }
}

#[test]
fn while_the_panel_is_open_a_click_adds_and_the_second_takes_the_edge_behind() {
    let mut a = block();
    let (seen, hidden) = uprights(&a);
    assert!(a.run("ui model.fillet"), "{}", a.note);
    assert_eq!(on(&a), 0);
    seen.iter().for_each(|p| click(&mut a, *p));
    assert_eq!(on(&a), 3, "{}", a.note);
    click(&mut a, hidden);
    assert_eq!(on(&a), 3);
    assert!(a.note.contains("click again: the edge behind"), "{}", a.note);
    click(&mut a, hidden);
    assert_eq!(on(&a), 4, "{}", a.note);
    assert!(a.note.contains("(behind)"), "{}", a.note);
    // and round: in front there is nothing, then the edge behind again
    click(&mut a, hidden);
    assert_eq!(on(&a), 3, "{}", a.note);
    click(&mut a, hidden);
    assert_eq!(on(&a), 4);
    // a picked edge clicked again is taken out
    click(&mut a, seen[0]);
    assert_eq!(on(&a), 3, "{}", a.note);
    click(&mut a, seen[0]);
    a.key('5');
    // the preview: the body as it would be, and the model as it was
    let node = a.project.part;
    let faces = a.part_of(node).unwrap().faces;
    let _ = a.frame();
    assert_eq!(a.blend_picture(node).expect("a preview").faces, faces + 4);
    a.key('\n');
    assert!(a.rounding().is_none() && a.part_of(node).unwrap().faces == faces + 4, "{}", a.note);
    assert!(last(&a).starts_with("fillet radius 5 ") && last(&a).matches(" edge ").count() == 4, "{}", last(&a));
}

#[test]
fn a_second_click_on_the_same_place_takes_the_edge_behind() {
    let mut a = block();
    let (_, hidden) = uprights(&a);
    click(&mut a, hidden);
    assert_eq!((a.picked_edges().len(), a.chosen.faces.len()), (0, 1), "{}", a.note);
    assert!(a.note.contains("click again: the edge behind"), "{}", a.note);
    click(&mut a, hidden);
    assert_eq!((a.picked_edges().len(), a.chosen.faces.len()), (1, 0), "{}", a.note);
    assert!(a.note.contains("behind"), "{}", a.note);
    click(&mut a, hidden);
    assert_eq!((a.picked_edges().len(), a.chosen.faces.len()), (0, 1), "{}", a.note);
}

#[test]
fn the_panel_names_the_edges_in_one_line() {
    let mut a = block();
    let (seen, _) = uprights(&a);
    assert!(a.run("ui model.fillet"), "{}", a.note);
    // no list of all edges: the line, and the switch
    assert!(a.blend_boxes().iter().all(|b| !matches!(b.0, Spot::Name(_) | Spot::Cross(_))));
    seen.iter().for_each(|p| click(&mut a, *p));
    panel_click(&mut a, Spot::Edges);
    assert_eq!(a.blend_boxes().iter().filter(|b| matches!(b.0, Spot::Name(_))).count(), 3);
    let second = a.rounding().unwrap().on[1];
    panel_click(&mut a, Spot::Cross(1));
    assert_eq!(on(&a), 2);
    assert!(!a.rounding().unwrap().on.contains(&second));
    panel_click(&mut a, Spot::Edges);
    assert!(a.blend_boxes().iter().all(|b| !matches!(b.0, Spot::Name(_))));
    a.key('\x1b');
    assert!(a.rounding().is_none() && a.project.recipe().len() == 2, "{:?}", a.project.recipe());
}

#[test]
fn follow_smooth_edges_is_a_switch_that_is_said() {
    let mut a = block();
    a.script("fillet radius 6 near 0 0 7 near 60 0 7 near 60 40 7 near 0 40 7; view fit").unwrap();
    assert!(a.project.trouble().is_empty(), "{}", a.note);
    assert!(a.run("ui model.chamfer"), "{}", a.note);
    let rim = at(&a, [30.0, 0.0, 14.0]);
    click(&mut a, rim);
    assert_eq!(on(&a), 8, "{}", a.note);
    click(&mut a, rim);
    assert_eq!(on(&a), 0);
    panel_click(&mut a, Spot::Follow);
    click(&mut a, rim);
    assert_eq!(on(&a), 1, "{}", a.note);
    assert!(a.chamfer_command().unwrap().contains(" chain off edge "), "{}", a.chamfer_command().unwrap());
    panel_click(&mut a, Spot::Follow);
    assert_eq!(on(&a), 8, "on again: the run comes along");
    a.key('1');
    a.key('\n');
    assert!(a.rounding().is_none() && last(&a).matches(" edge ").count() == 1, "{} {}", last(&a), a.note);
}

#[test]
fn the_menu_of_an_edge_and_the_menu_of_a_face() {
    let mut a = block();
    let (seen, _) = uprights(&a);
    right(&mut a, seen[0]);
    assert_eq!(a.picked_edges().len(), 1, "{}", a.note);
    assert_eq!(a.tool_buttons(), [Button::Fillet, Button::Chamfer, Button::Measure, Button::More]);
    press_button(&mut a, Button::Measure);
    assert!(a.note.contains("14"), "{}", a.note);
    right(&mut a, seen[0]);
    press_button(&mut a, Button::Chamfer);
    assert_eq!(on(&a), 1, "{}", a.note);
    a.key('\x1b');
    let top = at(&a, [30.0, 20.0, 14.0]);
    right(&mut a, top);
    let buttons = a.tool_buttons();
    assert!(buttons.contains(&Button::FilletFace) && buttons.contains(&Button::ChamferFace) && !buttons.contains(&Button::Fillet), "{buttons:?}");
    assert_eq!(Button::FilletFace.words().0, "Fillet its edges");
    press_button(&mut a, Button::FilletFace);
    assert_eq!(on(&a), 4, "{}", a.note);
    a.key('\n');
    assert!(a.rounding().is_none() && last(&a).matches(" edge ").count() == 4, "{} {}", last(&a), a.note);
}

#[test]
fn delete_does_not_take_a_part_for_an_edge() {
    let mut a = block();
    let (seen, _) = uprights(&a);
    click(&mut a, seen[0]);
    a.key('\x7f');
    assert!(a.note.starts_with("! an edge is not deleted") && a.project.recipe().len() == 2, "{}", a.note);
}

/// how much of the arrows the picture has (round things like handles: the lists `model` and `ghost`)
fn arrows(a: &App) -> usize {
    let c = a.frame();
    c.model.len() + c.ghost.len()
}

#[test]
fn a_right_click_selects_and_shows_the_menu_but_no_arrow() {
    let mut a = block();
    let top = at(&a, [30.0, 20.0, 14.0]);
    let log = a.project.recipe().len();
    right(&mut a, top);
    assert_eq!((a.chosen.faces.len(), a.tools_menu.is_some()), (1, true), "{}", a.note);
    assert_eq!(arrows(&a), 0, "no arrow under the menu");
    // the menu closed: only the selection is there, and a drag pulls nothing
    a.tools_menu = None;
    assert_eq!(arrows(&a), 0);
    a.moved(top.0, top.1);
    a.press(top.0, top.1, "left");
    a.moved(top.0, top.1 - 80.0);
    a.release("left");
    assert!(a.project.recipe().len() == log && arrows(&a) == 0, "{:?}", a.project.recipe());
    // the left click on it offers the arrow and takes nothing out
    click(&mut a, top);
    assert!(a.chosen.faces.len() == 1 && arrows(&a) > 0, "{}", a.note);
    // and a right click on what is selected changes nothing
    right(&mut a, top);
    assert_eq!(a.chosen.faces.len(), 1);
    assert!(arrows(&a) > 0);
    a.key('\x1b');
    assert!(a.chosen.faces.is_empty() && arrows(&a) == 0 && a.project.recipe().len() == log);
    // another face of the same part: it becomes the selection
    click(&mut a, top);
    let front = at(&a, [30.0, 0.0, 7.0]);
    let side = if a.pick_front(front.0, front.1).is_some() { front } else { at(&a, [30.0, 40.0, 7.0]) };
    let was = a.chosen.faces.clone();
    right(&mut a, side);
    assert!(a.chosen.faces.len() == 1 && a.chosen.faces != was && arrows(&a) == 0, "{}", a.note);
}

// the four inner upright corners of a hollow brick, open below, from ONE view from under it: at most one of them is in
// sight, the others are taken through the walls by a second (third ...) click on the same place
#[test]
fn the_hidden_inner_corners_of_a_hollow_brick_are_taken_from_one_view() {
    let mut a = App::new(Settings::defaults());
    a.script("size 1600 900; rect from -32 -8 to 32 8; extrude height 19.2; shell thickness 3.2 open near 0 0 0; view corner; view flip; view fit; select off").unwrap();
    assert!(a.project.trouble().is_empty() && a.project.recipe().len() == 3, "{}", a.note);
    assert!(a.run("ui model.fillet"), "{}", a.note);
    // the inner upright edges, and the rim of the ceiling (z 16)
    let at_wall = |p: [f64; 3]| (p[0].abs() - 28.8).abs() < 1e-6 && (p[1].abs() - 4.8).abs() < 1e-6;
    let inner: Vec<_> = a.rounding().unwrap().rows.iter().filter(|r| r.ends.iter().all(|p| at_wall(*p)) && (r.ends[0][2] != r.ends[1][2] || r.ends[0][2] > 15.0)).cloned().collect();
    assert_eq!(inner.len(), 8);
    let (upright, rim): (Vec<_>, Vec<_>) = inner.into_iter().partition(|r| r.ends[0][2] != r.ends[1][2]);
    assert_eq!((upright.len(), rim.len()), (4, 4));
    let mut behind = 0;
    // (rounded together they would meet in corners, so the rim is only taken, and left)
    for (k, r) in rim.iter().chain(&upright).enumerate() {
        if k == 4 {
            assert_eq!(on(&a), 4, "{:?}", a.rounding().unwrap().on);
            a.key('\u{1b}');
            assert!(a.run("ui model.fillet"), "{}", a.note);
        }
        // a place along the edge, and how many clicks there it takes
        let mut done = false;
        'place: for part in [0.5, 0.35, 0.65, 0.2, 0.8] {
            let p = at(&a, [0, 1, 2].map(|k| r.ends[0][k] + part * (r.ends[1][k] - r.ends[0][k])));
            let before = a.rounding().unwrap().on.clone();
            a.moved(p.0, p.1);
            let _ = a.frame();
            for n in 1..=5 {
                click(&mut a, p);
                if a.rounding().unwrap().on.contains(&r.id) && before.iter().all(|e| a.rounding().unwrap().on.contains(e)) {
                    behind += (n > 1) as usize;
                    eprintln!("brick edge {} from {:?} to {:?}: at {part} of it, {n} clicks", r.id, r.ends[0], r.ends[1]);
                    done = true;
                    break 'place;
                }
            }
            a.set_ticked(before);
        }
        assert!(done, "edge {} is not reached: {}", r.id, a.note);
    }
    assert!(behind >= 3, "{behind}");
    assert_eq!(on(&a), 4, "{:?}", a.rounding().unwrap().on);
    a.key('0');
    a.key('.');
    a.key('8');
    a.key('\n');
    assert!(a.rounding().is_none() && last(&a).matches(" edge ").count() == 4, "{} {}", last(&a), a.note);
}

// Ctrl adds or takes out one edge and does not start the lasting adding
#[test]
fn ctrl_adds_one_edge_once() {
    let mut a = App::new(Settings::defaults());
    a.script("size 1600 900; rect from 0 0 to 60 40; extrude height 14; view corner; view fit; select off").unwrap();
    let (p, q, r) = (at(&a, [30.0, 0.0, 14.0]), at(&a, [60.0, 20.0, 14.0]), at(&a, [60.0, 0.0, 7.0]));
    click(&mut a, p);
    a.ctrl = true;
    click(&mut a, q);
    assert_eq!(a.picked_edges().len(), 2, "{}", a.note);
    click(&mut a, q);
    assert_eq!(a.picked_edges().len(), 1, "{}", a.note);
    click(&mut a, q);
    a.ctrl = false;
    click(&mut a, r);
    assert_eq!(a.picked_edges().len(), 1, "{}", a.note);
}

// a face that is narrow on the screen is not swallowed by its edges: its middle is the face, the edge itself the edge
#[test]
fn a_narrow_face_stays_in_reach() {
    let mut a = App::new(Settings::defaults());
    a.script("size 1600 900; rect from 0 0 to 60 40; extrude height 14; fillet radius 0.4 near 30 0 14; view top; view fit; select off").unwrap();
    let scale = at(&a, [1.0, 0.0, 14.0]).0 - at(&a, [0.0, 0.0, 14.0]).0;
    assert!(scale * 0.4 < 13.0, "the round face is narrow on the screen: {scale} px");
    let middle = at(&a, [30.0, 0.2, 13.95]);
    click(&mut a, middle);
    assert_eq!((a.chosen.faces.len(), a.picked_edges().len()), (1, 0), "{} {scale}", a.note);
}
