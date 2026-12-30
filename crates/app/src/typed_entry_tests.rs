// a typed number counts only when it is confirmed (typed_entry.rs), the step of the arrow and of the points (arrow_value.rs)
use crate::app::App;
use crate::drawing::Value;
use crate::settings::Settings;

fn app(cmds: &str) -> App {
    let mut a = App::new(Settings::defaults());
    a.script(&format!("size 1255 1000; {cmds}")).unwrap();
    assert!(!a.note.starts_with('!'), "{}", a.note);
    a
}

fn typed(a: &mut App, text: &str) {
    text.chars().for_each(|c| a.key(c));
}

fn click(a: &mut App, b: (f64, f64, f64, f64)) {
    a.script(&format!("click {} {}", b.0 + b.2 / 2.0, b.1 + b.3 / 2.0)).unwrap();
}

fn volume(a: &App) -> f64 {
    let p = (0..a.project.nodes.len()).filter(|&i| !a.project.is_sketch(i)).find_map(|i| a.part_of(i)).unwrap();
    p.volume
}

const PLATE: &str = "ui sketch.xy; rect from 0 0 to 40 30; view corner; view fit; key e";
const SOLID: &str = "ribbon set direct; rect from -20 -15 to 20 15; extrude height 12; view corner; view fit";

#[test]
fn a_pull_waits_for_the_confirmation() {
    let mut a = app(PLATE);
    let (h, note, log) = (a.pull().unwrap().h, a.note.clone(), a.project.recipe().len());
    for c in "123".chars() {
        a.key(c);
        assert_eq!((a.pull().unwrap().h, a.note.clone(), a.project.recipe().len()), (h, note.clone(), log));
    }
    assert_eq!(a.typed, "123");
    // Esc takes the typing back, the panel stays; the next Esc closes it
    a.key('\x1b');
    assert!(a.pull().is_some_and(|p| p.h == h) && a.typed.is_empty());
    a.key('\x1b');
    assert!(a.pull().is_none());
    // Tab confirms
    let mut a = app(PLATE);
    typed(&mut a, "25\t");
    assert_eq!(a.pull().unwrap().h, 25.0);
    // what cannot be read changes nothing and stays, marked; Enter does not accept the pull then
    typed(&mut a, "\t\t12,\n");
    assert!(a.pull().is_some_and(|p| p.h == 25.0) && a.typed == "12," && a.pui.entry.refused && a.note.starts_with('!'), "{} {}", a.typed, a.note);
    a.key('\x1b');
    assert!(a.pull().is_some() && a.typed.is_empty() && !a.pui.entry.refused);
    // a button of the panel confirms first: 20 typed, then "-" of the height
    let mut a = app(PLATE);
    typed(&mut a, "20");
    let b = a.pull_boxes().into_iter().find(|b| b.4 == "minus").unwrap();
    click(&mut a, (b.0, b.1, b.2, b.3));
    assert_eq!(a.pull().unwrap().h, 19.0, "{}", a.note);
    // Enter: once, and the pull is made
    typed(&mut a, "7\n");
    assert!(a.pull().is_none() && (volume(&a) - 40.0 * 30.0 * 7.0).abs() < 1e-6, "{}", a.note);
}

#[test]
fn a_form_an_array_and_a_drawn_size_wait_too() {
    let mut a = app(SOLID);
    assert!(a.form_named("tool.shell", "Shell"));
    typed(&mut a, "3");
    assert!(a.shell_arrow().unwrap().value == 2.0 && a.pui.entry.text.as_deref() == Some("3"));
    a.key('\x1b');
    assert!(a.pui.entry.text.is_none() && a.shell_arrow().unwrap().value == 2.0);
    typed(&mut a, "3\t");
    assert!(a.shell_arrow().unwrap().value == 3.0 && a.pui.entry.text.is_none());
    let mut a = app(SOLID);
    a.script("click point 0 0 12; key \u{e0c8}").ok();
    assert!(a.form_named("tool.shell", "Shell"));
    typed(&mut a, "1.");
    a.key('\n');
    assert!(a.pui.entry.refused && a.filling().is_some() && a.note.starts_with('!'), "{}", a.note);
    // the size of a rectangle: the shape takes it with Tab, not with the digits
    let mut a = app("ui sketch.xy; view top; view fit; key r");
    let at = a.px([0.0, 0.0]);
    a.script(&format!("click {} {}", at[0], at[1])).unwrap();
    typed(&mut a, "30");
    assert_eq!(a.draw_value(Value::Width), None);
    a.key('\t');
    assert_eq!(a.draw_value(Value::Width), Some(30.0));
}

#[test]
fn a_dragged_height_lands_on_the_step_of_the_panel() {
    let mut a = app(PLATE);
    let (x, y) = crate::panels::corner(&a);
    let boxes = crate::arrow_value::step_boxes(x, y + a.pull_tall() - crate::arrow_value::STEP_ROW - 2.0);
    let b = boxes.into_iter().find(|b| b.4 == "step02").unwrap();
    click(&mut a, (b.0, b.1, b.2, b.3));
    assert_eq!(a.set.n("model.drag_round_mm"), 0.2);
    let h = a.pull_handle().unwrap();
    let tip = h.ends(&a.view, a.size).1;
    // the way of one pixel upwards, in mm
    let up = h.along(&a.view, a.size, 0.0, -1.0);
    let pixels = (19.23 - a.pull().unwrap().h) / up;
    a.script(&format!("drag {} {} {} {}", tip[0], tip[1], tip[0], tip[1] - pixels)).unwrap();
    assert_eq!(crate::doc::short(a.pull().unwrap().h), "19.2", "{}", a.note);
    assert_eq!(a.pull().unwrap().h, 19.2);
}

#[test]
fn a_dragged_circle_lands_on_the_step_of_points() {
    let mut a = app("ui sketch.xy; view top; view fit; key c");
    let names = a.ways().unwrap().1;
    let (x, y, tall) = a.way_box(&names);
    let b = crate::arrow_value::step_boxes(x, y + tall - crate::arrow_value::STEP_ROW - 2.0).into_iter().find(|b| b.4 == "step02").unwrap();
    click(&mut a, (b.0, b.1, b.2, b.3));
    assert_eq!(a.set.n("sketch.point_step_mm"), 0.2);
    let k = a.view.scale(a.size.0, a.size.1);
    assert!(k * 4.8 > 20.0, "too far out: {k} pixels to a mm");
    let at = a.px([0.0, 0.0]);
    a.script(&format!("click {} {}", at[0], at[1])).unwrap();
    let to = a.px([3.01, 3.79]);
    a.script(&format!("click {} {}", to[0], to[1])).unwrap();
    let last = a.project.recipe().last().cloned().unwrap_or_default();
    assert!(last.contains("radius 4.8") && !last.contains("4.80"), "{last} | {}", a.note);
}

#[test]
fn each_key_is_the_old_way() {
    let mut a = app(SOLID);
    a.set.put_quiet("fields.apply", "each_key");
    assert!(a.form_named("tool.shell", "Shell"));
    typed(&mut a, "12");
    assert_eq!(a.shell_arrow().unwrap().value, 12.0, "{}", a.note);
}
