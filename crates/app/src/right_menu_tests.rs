// the menu of tools of the right click (0.0.91), by clicks and keys
use crate::app::right_menu::context_menu::{picture, words};
use crate::app::right_menu::Button;
use crate::app::{App, Tool};
use crate::settings::Settings;

fn app() -> App {
    let mut a = App::new(Settings::defaults());
    a.script("size 1300 800").unwrap();
    a
}

fn run(a: &mut App, line: &str) {
    assert!(a.run(line), "{line}: {}", a.note);
}

fn place(a: &App, p: [f64; 3]) -> (f64, f64) {
    let q = a.view.at(&p, a.size.0, a.size.1);
    (q[0], q[1])
}

fn click(a: &mut App, word: &str, p: (f64, f64)) {
    a.script(&format!("{word} {} {}", p.0, p.1)).unwrap();
}

fn press(a: &mut App, b: Button) {
    let r = a.tool_boxes().into_iter().find(|x| x.0 == b).unwrap_or_else(|| panic!("no button {b:?}: {:?}", a.tool_buttons())).1;
    click(a, "click", (r[0] + r[2] / 2.0, r[1] + r[3] / 2.0));
}

fn volumes(a: &App) -> Vec<f64> {
    a.project.nodes.iter().filter(|n| n.kind.part().is_some_and(|d| !d.free)).filter_map(|n| n.kind.part()?.part.as_ref().map(|p| p.volume)).collect()
}

/// a plate 40 x 30 x 10, and nothing selected
fn plate(a: &mut App) {
    run(a, "rect from 0 0 to 40 30");
    run(a, "extrude height 10");
    a.script("select off").unwrap();
    a.script("view corner").unwrap();
    a.script("view fit").unwrap();
}

#[test]
fn a_right_click_on_a_face_opens_the_tools_of_that_face() {
    let mut a = app();
    plate(&mut a);
    let top = place(&a, [12.0, 17.0, 10.0]);
    click(&mut a, "rclick", top);
    assert_eq!(a.tool_buttons(), [Button::Cut, Button::MoveFace, Button::Pull, Button::Sketch, Button::FilletFace, Button::ChamferFace, Button::Measure, Button::More], "{}", a.note);
    assert_eq!(Button::Cut.words().0, "Cut");
    press(&mut a, Button::Measure);
    assert!(a.note.contains("flat"), "{}", a.note);
    assert!(a.tool_buttons().is_empty());
}

#[test]
fn the_tools_work_on_the_selection_and_not_on_what_is_under_the_mouse() {
    let mut a = app();
    plate(&mut a);
    let top = place(&a, [12.0, 17.0, 10.0]);
    click(&mut a, "click", top);
    let chosen = a.chosen.faces.clone();
    let side = place(&a, [20.0, 0.0, 4.0]);
    // on another face, which is not in the selection: that face becomes the selection
    click(&mut a, "rclick", side);
    assert!(a.chosen.faces.len() == 1 && a.chosen.faces != chosen, "{}", a.note);
    a.key('\x1b');
    // on a face that is selected: the selection stays, the tool is for it
    click(&mut a, "click", top);
    click(&mut a, "rclick", top);
    assert_eq!(a.chosen.faces, chosen);
    press(&mut a, Button::Pull);
    for c in "5\n".chars() {
        a.key(c);
    }
    assert!((volumes(&a)[0] - 40.0 * 30.0 * 15.0).abs() < 1e-3, "{:?} {}", volumes(&a), a.note);
}

#[test]
fn cut_does_what_the_key_delete_does() {
    let mut a = app();
    plate(&mut a);
    let top = place(&a, [12.0, 17.0, 10.0]);
    click(&mut a, "click", top);
    a.key('\x7f');
    let refusal = a.note.clone();
    click(&mut a, "rclick", top);
    press(&mut a, Button::Cut);
    assert_eq!(a.note, refusal);
}

#[test]
fn an_edge_under_the_mouse_offers_fillet_with_that_edge_ticked() {
    let mut a = app();
    plate(&mut a);
    let edge = place(&a, [13.0, 0.0, 10.0]);
    click(&mut a, "rclick", edge);
    press(&mut a, Button::Fillet);
    let cmd = a.fillet_command().unwrap();
    assert!(cmd.starts_with("fillet radius ") && cmd.matches(" edge ").count() == 1, "{cmd} {}", a.note);
}

#[test]
fn two_parts_get_the_tools_of_parts_and_cut_takes_both() {
    let mut a = app();
    plate(&mut a);
    run(&mut a, "copy row Part.1");
    run(&mut a, "place row Part.2 dx 60");
    a.script("select off").unwrap();
    a.script("view fit").unwrap();
    a.picks = (0..a.project.nodes.len()).filter(|&i| a.project.nodes[i].name.starts_with("Part.")).collect();
    a.picked = a.picks.last().copied();
    let on = place(&a, [12.0, 17.0, 10.0]);
    click(&mut a, "rclick", on);
    assert_eq!(a.tool_buttons(), [Button::Cut, Button::Place, Button::Hide, Button::Properties, Button::More], "{}", a.note);
    press(&mut a, Button::Cut);
    assert!(volumes(&a).is_empty(), "{}", a.note);
}

#[test]
fn a_face_of_one_part_and_another_part_are_a_mix() {
    let mut a = app();
    plate(&mut a);
    run(&mut a, "copy row Part.1");
    run(&mut a, "place row Part.2 dx 60");
    a.script("select off").unwrap();
    a.script("view fit").unwrap();
    let first = place(&a, [12.0, 17.0, 10.0]);
    click(&mut a, "click", first);
    let second = a.project.nodes.iter().position(|n| n.name == "Part.2").unwrap();
    a.picks.push(second);
    a.picked = Some(second);
    click(&mut a, "rclick", first);
    assert_eq!(a.tool_buttons(), [Button::Cut, Button::Place, Button::Hide, Button::Measure, Button::More], "{}", a.note);
    press(&mut a, Button::Cut);
    assert!(a.note.contains("not both at once"), "{}", a.note);
}

#[test]
fn more_holds_the_rest_and_the_setting_keeps_the_old_menu() {
    let mut a = app();
    plate(&mut a);
    let top = place(&a, [12.0, 17.0, 10.0]);
    click(&mut a, "rclick", top);
    press(&mut a, Button::More);
    let on = a.menu.unwrap().0;
    let rest = a.menu_shown(on);
    // (the lines of the face: nothing of the whole part, and nothing a button does)
    assert!(rest.iter().any(|l| l == crate::hole_panel::HERE) && !rest.iter().any(|l| l.contains("Activate") || l.contains("Delete")), "{rest:?}");
    a.key('\x1b');
    run(&mut a, "set view.right_menu list");
    click(&mut a, "rclick", top);
    assert!(a.tool_buttons().is_empty() && a.menu.is_some_and(|m| a.menu_shown(m.0).iter().any(|l| l == "Delete this part")));
}

#[test]
fn a_right_click_on_the_empty_view_offers_what_belongs_to_the_project() {
    let mut a = app();
    plate(&mut a);
    a.mode = crate::app::Mode::Model;
    click(&mut a, "rclick", (1200.0, 700.0));
    assert!(a.tool_buttons().is_empty() && a.tool == Tool::Select);
    let on = a.menu.unwrap().0;
    assert_eq!(a.menu_shown(on), ["New sketch on XY", "New sketch on XZ", "New sketch on YZ", "New part", "New assembly", "Export"]);
    assert_eq!(a.menu_side(on, "Export"), ["Save STEP of the whole project (one file)", crate::menus::STL_ALL]);
    every_line_has_a_picture(&a);
    // (from inside an open sketch too: the right click leaves the drawing, as it did)
    a.key('\x1b');
    a.mode = crate::app::Mode::Sketch;
    click(&mut a, "rclick", (1200.0, 700.0));
    assert!(a.menu.is_some_and(|m| m.0 == crate::app::On::Root), "{}", a.note);
    // (the menu of words of before had none there)
    a.key('\x1b');
    run(&mut a, "set view.right_menu list");
    click(&mut a, "rclick", (1200.0, 700.0));
    assert!(a.menu.is_none());
}

#[test]
fn the_edges_of_the_active_and_the_selected_part_follow_their_settings() {
    let mut a = app();
    plate(&mut a);
    a.mode = crate::app::Mode::Model;
    let dir = std::env::temp_dir().join(format!("cadaster-edges-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let mut n = 0;
    let mut shot = |a: &mut App| {
        a.note.clear();
        n += 1;
        let file = dir.join(format!("{n}.ppm"));
        a.script(&format!("shot {}", file.display())).unwrap();
        std::fs::read(file).unwrap()
    };
    for (kind, first) in [("active", "select off"), ("selected", "select off")] {
        a.script(first).unwrap();
        if kind == "selected" {
            a.picks = (0..a.project.nodes.len()).filter(|&i| a.project.nodes[i].name == "Part.1").collect();
            a.picked = a.picks.last().copied();
        }
        let before = shot(&mut a);
        for (key, value, back) in [("edge_pixels", "6", "0"), ("edge_brightness", "0", "1")] {
            run(&mut a, &format!("set view.{kind}_{key} {value}"));
            assert!(shot(&mut a) != before, "{kind} {key} changes nothing");
            run(&mut a, &format!("set view.{kind}_{key} {back}"));
            assert!(shot(&mut a) == before, "{kind} {key} back");
        }
    }
    assert!(!a.run("set view.active_edge_brightness 2"));
    std::fs::remove_dir_all(dir).ok();
}

// every line of the open list menu, the lines beside too: once, and with a picture that exists
fn every_line_has_a_picture(a: &App) {
    let on = a.menu.expect("a menu").0;
    let mut lines = a.menu_shown(on);
    lines.extend(["History", "Export"].iter().flat_map(|g| a.menu_side(on, g)));
    for (k, l) in lines.iter().enumerate() {
        assert!(!lines[..k].contains(l), "twice: {l} in {lines:?}");
        assert!(picture(l).is_some_and(crate::icons::known), "no picture: {l}");
    }
}

/// a click on the line of the open menu that starts so
fn line(a: &mut App, start: &str) {
    let boxes = a.menu_boxes();
    let r = boxes.iter().find(|x| x.0.starts_with(start)).unwrap_or_else(|| panic!("no line {start}: {boxes:?}")).1;
    click(a, "click", (r[0] + 20.0, r[1] + r[3] / 2.0));
}

fn labels(a: &App, group: &str) -> Vec<String> {
    a.menu_side(a.menu.unwrap().0, group).iter().map(|l| words(l).0).collect()
}

/// the plate with its upright edge at the far corner chamfered, seen from the corner
fn chamfered(a: &mut App) {
    plate(a);
    let edge = place(a, [40.0, 0.0, 5.0]);
    click(a, "rclick", edge);
    press(a, Button::Chamfer);
    for c in "3\n".chars() {
        a.key(c);
    }
    assert!(a.project.nodes.iter().filter_map(|n| n.kind.part()).any(|d| d.sketches().0.len() == 2), "{}", a.note);
    a.script("select off").unwrap();
    a.mode = crate::app::Mode::Model;
}

#[test]
fn more_of_a_face_holds_what_is_done_on_it_and_the_history() {
    let mut a = app();
    chamfered(&mut a);
    let top = place(&a, [12.0, 17.0, 10.0]);
    click(&mut a, "rclick", top);
    press(&mut a, Button::More);
    let on = a.menu.unwrap().0;
    let mut want = vec!["History", "Cut material here (sketch)", "Cone cut on this face", "New part on this face (sketch)", crate::hole_panel::HERE];
    want.retain(|l| crate::model::CONES || !l.starts_with("Cone"));
    assert_eq!(a.menu_shown(on), want);
    every_line_has_a_picture(&a);
    // each step is named; the one that made the face is first and marked
    assert_eq!(labels(&a, "History"), ["Step 1: extrude 10 new", "Step 2: chamfer 3"]);
    assert!(a.menu_side(on, "History").iter().map(|l| a.is_made(l)).eq([true, false]));
    assert_eq!(a.menu_boxes().len(), want.len());
    line(&mut a, "History");
    assert_eq!(a.menu_boxes().len(), want.len() + 2, "the steps beside");
    line(&mut a, "History");
    assert_eq!(a.menu_boxes().len(), want.len(), "and shut again");
    line(&mut a, "History");
    line(&mut a, "Change step 1 ");
    assert!(a.menu.is_none() && a.pull().is_some(), "{}", a.note);
}

#[test]
fn the_step_that_made_the_face_stands_first() {
    let mut a = app();
    chamfered(&mut a);
    // the flat face the chamfer left
    let cut = place(&a, [38.5, 1.5, 5.0]);
    click(&mut a, "rclick", cut);
    press(&mut a, Button::More);
    assert_eq!(labels(&a, "History"), ["Step 2: chamfer 3", "Step 1: extrude 10 new"], "{}", a.note);
}

#[test]
fn more_of_a_part_holds_what_is_done_with_it_and_more_of_an_edge_the_history() {
    let mut a = app();
    plate(&mut a);
    a.mode = crate::app::Mode::Model;
    let y = a.bar_h() + 8.0 + (a.line_of(a.project.find("Part.1").unwrap()).unwrap() as f64 + 1.5) * a.row_h();
    click(&mut a, "rclick", (90.0, y));
    press(&mut a, Button::More);
    let on = a.menu.unwrap().0;
    assert_eq!(a.menu_shown(on), ["History", "Activate (make it the active part)", "Copy (a part of its own)", "Instance (the same part once more)", crate::menus::ARRAY, "Rename", "Export"]);
    assert_eq!(a.menu_side(on, "Export"), [crate::menus::STL, crate::menus::STL_PLACED, "Save STEP"]);
    every_line_has_a_picture(&a);
    a.key('\x1b');
    // the row of the tree while a face of the part is selected: the lines of the part
    let top = place(&a, [12.0, 17.0, 10.0]);
    click(&mut a, "click", top);
    click(&mut a, "rclick", (90.0, y));
    press(&mut a, Button::More);
    let on = a.menu.unwrap().0;
    assert!(a.menu_shown(on).iter().any(|l| l == "Rename") && !a.menu_shown(on).iter().any(|l| l == crate::hole_panel::HERE), "{:?}", a.menu_shown(on));
    a.key('\x1b');
    a.script("select off").unwrap();
    let edge = place(&a, [13.0, 0.0, 10.0]);
    click(&mut a, "rclick", edge);
    press(&mut a, Button::More);
    assert_eq!(a.menu_shown(a.menu.unwrap().0), ["History"]);
}

#[test]
fn the_rows_that_keep_their_own_menu_have_pictures_too() {
    let mut a = app();
    plate(&mut a);
    run(&mut a, "rect from 100 0 to 110 10");
    for i in 0..a.project.nodes.len() {
        a.menu = Some((crate::app::On::Node(i), 100.0, 100.0));
        every_line_has_a_picture(&a);
    }
}

// no column and no row of an open menu leaves the window
fn all_inside(a: &App, how: &str) {
    let (w, h) = (a.size.0 as f64, a.size.1 as f64);
    let mut boxes: Vec<[f64; 4]> = a.menu_columns().iter().map(|(c, _)| [c.x, c.y, c.w, c.h]).collect();
    boxes.extend(a.menu_boxes().iter().map(|b| b.1));
    boxes.extend(a.tool_boxes().iter().map(|b| b.1));
    assert!(!boxes.is_empty(), "{how}");
    for r in boxes {
        assert!(r[0] >= 0.0 && r[1] >= 0.0 && r[0] + r[2] <= w && r[1] + r[3] <= h, "{how}: {r:?} in {w} x {h}");
    }
}

#[test]
fn no_menu_leaves_the_window_wherever_it_is_opened() {
    for size in ["size 1600 1200", "size 800 600", "size 800 240"] {
        let mut a = app();
        chamfered(&mut a);
        a.script(size).unwrap();
        a.script("view fit").unwrap();
        let top = place(&a, [12.0, 17.0, 10.0]);
        click(&mut a, "click", top);
        let (w, h) = (a.size.0 as f64 - 1.0, a.size.1 as f64 - 1.0);
        for at in [(0.0, 0.0), (w, 0.0), (0.0, h), (w, h), (w / 2.0, h / 2.0)] {
            assert!(a.tools_open(at, None), "{}", a.note);
            all_inside(&a, &format!("{size} tools {at:?}"));
            a.tools_menu = None;
            for list in ["tools", "list"] {
                run(&mut a, &format!("set view.right_menu {list}"));
                a.menu_more = Default::default();
                let part = a.project.find("Part.1").unwrap();
                a.menu = Some((crate::app::On::Node(part), at.0, at.1));
                all_inside(&a, &format!("{size} {list} {at:?}"));
                if list == "tools" {
                    for group in ["History", "Export"] {
                        // (in a low window the line may first have to be turned to)
                        for _ in 0..20 {
                            if a.menu_boxes().iter().any(|b| b.0 == group) {
                                break;
                            }
                            a.wheel(-1.0);
                        }
                        line(&mut a, group);
                        assert_eq!(a.menu_columns().len(), 2, "{size} {at:?} {group}");
                        all_inside(&a, &format!("{size} {group} beside {at:?}"));
                        line(&mut a, group);
                    }
                }
                a.menu = None;
            }
            run(&mut a, "set view.right_menu tools");
        }
    }
}

#[test]
fn a_menu_higher_than_the_window_turns_with_the_wheel() {
    let mut a = app();
    plate(&mut a);
    a.script("size 800 200").unwrap();
    let part = a.project.find("Part.1").unwrap();
    for list in ["tools", "list"] {
        run(&mut a, &format!("set view.right_menu {list}"));
        a.menu = Some((crate::app::On::Node(part), 300.0, 100.0));
        a.menu_more = Default::default();
        let all = a.menu_shown(crate::app::On::Node(part));
        let first = a.menu_boxes()[0].0.clone();
        assert!(a.menu_boxes().len() < all.len() && first == all[0], "{list}: {:?}", a.menu_boxes());
        for _ in 0..40 {
            a.wheel(-1.0);
        }
        assert_eq!(a.menu_boxes().last().unwrap().0, *all.last().unwrap(), "{list}");
        for _ in 0..40 {
            a.wheel(1.0);
        }
        assert_eq!(a.menu_boxes()[0].0, first, "{list}");
        // the mark under the rows turns it too
        let col = a.menu_columns()[0].0;
        click(&mut a, "click", (col.x + col.w / 2.0, col.y + col.h - 8.0));
        assert!(a.menu.is_some() && a.menu_boxes()[0].0 == all[1], "{list}: {:?}", a.menu_boxes());
        a.menu = None;
    }
}

/// four sketches, three of them pulled; the rows and a picture with them
fn sketches() -> App {
    let mut a = app();
    a.script("ribbon set direct").unwrap();
    for (k, pull) in [(1, true), (2, true), (3, true), (4, false)] {
        run(&mut a, &format!("sketch origin 0 {} 0 normal 0 1 0", 40 * k));
        run(&mut a, "rect from 0 0 to 30 20");
        if pull {
            run(&mut a, "make height 5");
        }
    }
    a.mode = crate::app::Mode::Model;
    a.script("select off; view corner; view fit").unwrap();
    a
}

fn drawn(a: &App) -> Vec<String> {
    a.sketch_lines().iter().map(|l| a.project.nodes[l.0].name.clone()).collect::<std::collections::BTreeSet<_>>().into_iter().collect()
}

/// how many pixels of the picture would change if these rows were not there at all
fn pixels_of(a: &mut App, names: &[&str]) -> usize {
    let paint = |a: &App| {
        let c = a.frame();
        let mut out = vec![0; c.w * c.h];
        crate::soft::paint(&c, &mut out);
        out
    };
    let with = paint(a);
    let was: Vec<(usize, bool)> = names.iter().map(|n| a.project.find(n).unwrap()).map(|i| (i, a.project.nodes[i].shown)).collect();
    let free = a.set.s("view.show_sketches").to_string();
    a.set.put_quiet("view.show_sketches", "off");
    let without = paint(a);
    a.set.put_quiet("view.show_sketches", &free);
    assert!(was.iter().all(|(i, s)| a.project.nodes[*i].shown == *s));
    let t = a.tree_w() as usize;
    (0..with.len()).filter(|i| i % a.size.0 > t && with[*i] != without[*i]).count()
}

fn menu(a: &mut App, row: &str, line: &str) {
    a.script(&format!("rclick row \"{row}\"")).unwrap();
    let (on, ..) = a.menu.take().unwrap_or_else(|| panic!("no menu on {row}: {}", a.note));
    assert!(a.menu_items(on.clone()).iter().any(|l| l == line), "{:?}", a.menu_items(on));
    a.menu_do(on, line);
}

#[test]
fn hide_show_and_delete_act_on_every_selected_row_in_one_step() {
    let mut a = sketches();
    assert_eq!(drawn(&a), ["Sketch.1", "Sketch.2", "Sketch.3", "Sketch.4"]);
    a.script("click row \"Sketch.1\"; ctrl; click row \"Sketch.2\"; click row \"Sketch.4\"; ctrl off").unwrap();
    let n = a.project.recipe().len();
    menu(&mut a, "Sketch.2", "Hide");
    assert_eq!(drawn(&a), ["Sketch.3"], "{}", a.note);
    assert_eq!(a.project.recipe().len(), n + 1, "one line, one undo");
    // the selection stays; the same rows come back
    menu(&mut a, "Sketch.4", "Show");
    assert_eq!(drawn(&a).len(), 4);
    run(&mut a, "undo");
    assert_eq!(drawn(&a), ["Sketch.3"]);
    run(&mut a, "undo");
    assert_eq!(drawn(&a).len(), 4);
    // a row outside the selection: that row alone
    a.script("click row \"Sketch.1\"; ctrl; click row \"Sketch.2\"; ctrl off").unwrap();
    menu(&mut a, "Sketch.3", "Hide");
    assert_eq!(drawn(&a), ["Sketch.1", "Sketch.2", "Sketch.4"]);
    // Delete: all of them, one undo
    let count = a.project.nodes.len();
    a.script("click row \"Sketch.1\"; ctrl; click row \"Sketch.4\"; ctrl off").unwrap();
    menu(&mut a, "Sketch.1", "Delete");
    assert_eq!((a.project.nodes.len(), drawn(&a)), (count - 2, vec![String::from("Sketch.2")]), "{}", a.note);
    run(&mut a, "undo");
    assert_eq!(a.project.nodes.len(), count);
    // Rename is for the row that was clicked
    a.script("click row \"Sketch.1\"; ctrl; click row \"Sketch.2\"; ctrl off").unwrap();
    menu(&mut a, "Sketch.2", "Rename");
    assert_eq!(a.naming.as_ref().map(|n| n.0), a.project.find("Sketch.2").ok());
}

#[test]
fn nothing_is_left_of_a_hidden_used_sketch() {
    let mut a = sketches();
    let all = ["Sketch.1", "Sketch.2", "Sketch.3", "Sketch.4"];
    assert!(pixels_of(&mut a, &all) > 0);
    a.script("click row \"Sketch.1\"; shift; click row \"Sketch.4\"; shift off").unwrap();
    menu(&mut a, "Sketch.3", "Hide");
    // still selected, and with the last one open for drawing: not its frame, its fill, its name nor its lines
    assert!(a.frames_shown().is_empty(), "{:?}", a.frames_shown().iter().map(|s| s.name.clone()).collect::<Vec<_>>());
    assert_eq!(pixels_of(&mut a, &all), 0);
    a.script("select off").unwrap();
    assert_eq!(pixels_of(&mut a, &all), 0);
    a.mode = crate::app::Mode::Sketch;
    assert!(a.project.sketch_open() && a.frames_shown().is_empty(), "{}", a.frames_shown().len());
    let c = a.frame();
    assert!(c.sheet.is_none());
}
