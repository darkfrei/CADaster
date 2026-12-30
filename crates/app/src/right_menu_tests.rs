// the menu of tools of the right click (0.0.91), by clicks and keys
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
    assert!(rest.iter().any(|l| l == "Activate this part") && rest.iter().any(|l| l == "Delete this part") && !rest.iter().any(|l| l == crate::deleting::MENU), "{rest:?}");
    a.key('\x1b');
    run(&mut a, "set view.right_menu list");
    click(&mut a, "rclick", top);
    assert!(a.tool_buttons().is_empty() && a.menu.is_some_and(|m| a.menu_shown(m.0).iter().any(|l| l == "Delete this part")));
}

#[test]
fn a_right_click_on_the_empty_view_is_as_before() {
    let mut a = app();
    plate(&mut a);
    click(&mut a, "rclick", (1200.0, 700.0));
    assert!(a.tool_buttons().is_empty() && a.menu.is_none() && a.tool == Tool::Select);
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
