// (fix2) Pull > Turned takes what was chosen in the window; a refused OK stops a lesson; Save as under an open panel.
use crate::app::App;
use crate::panels;
use crate::settings::Settings;
use std::f64::consts::PI;

// the section of a wheel: a rectangle and, inside its right side, the groove
const WHEEL: &str = "size 1600 1200; sketch xy; rect from 2.5 -8.7 to 19 8.7; rect from 16 -7.2 to 19 7.2; view corner; view fit";

fn app(script: &str) -> App {
    let mut a = App::new(Settings::defaults());
    a.script(script).unwrap();
    a
}

fn click(a: &mut App, x: f64, y: f64) {
    let q = a.view.at(&[x, y, 0.0], a.size.0, a.size.1);
    a.moved(q[0], q[1]);
    a.press(q[0], q[1], "left");
    a.release("left");
}

fn ok(a: &mut App) {
    let (x, y) = panels::corner(a);
    let b = App::head_boxes(x, y, panels::WIDE - 2.0)[0];
    a.press(b.0 + 5.0, b.1 + 5.0, "left");
    a.release("left");
}

fn volume(a: &App) -> f64 {
    a.project.doc().part.as_ref().map_or(0.0, |p| p.volume)
}

#[test]
fn turned_makes_the_one_chosen_region_by_enter_and_by_ok() {
    let want = PI * (19.0f64.powi(2) - 2.5f64.powi(2)) * 17.4 - PI * (19.0f64.powi(2) - 16.0f64.powi(2)) * 14.4;
    for by_ok in [false, true] {
        let mut a = app(WHEEL);
        a.script("ui model.revolve").unwrap();
        click(&mut a, 8.0, 0.0);
        let seen = a.project.preview_doc().part.as_ref().map_or(0.0, |p| p.volume);
        assert!((seen - want).abs() < 1.0, "{seen} {want}: {}", a.note);
        if by_ok {
            ok(&mut a);
        } else {
            a.key('\n');
        }
        assert!((volume(&a) - want).abs() < 1.0, "{}: {}", volume(&a), a.note);
        assert!(a.project.recipe().iter().any(|l| l.starts_with("revolve regions at ")), "{:?}", a.project.recipe());
    }
}

#[test]
fn turned_makes_two_chosen_regions_as_one_body() {
    let want = PI * (19.0f64.powi(2) - 2.5f64.powi(2)) * 17.4;
    let mut a = app(WHEEL);
    a.script("ui model.revolve").unwrap();
    click(&mut a, 8.0, 0.0);
    a.ctrl = true;
    click(&mut a, 17.5, 0.0);
    a.ctrl = false;
    let seen = a.project.preview_doc().part.as_ref().map_or(0.0, |p| p.volume);
    assert!((seen - want).abs() < 1.0, "{seen} {want}: {}", a.note);
    ok(&mut a);
    assert!((volume(&a) - want).abs() < 1.0, "{}: {}", volume(&a), a.note);
}

#[test]
fn a_refused_ok_and_a_refused_enter_stop_a_lesson() {
    let dir = std::env::temp_dir().join(format!("cadaster-fix2-stop-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let head = "ui:press(\"Modeling | New | XY\")\nui:click{ at = { 0, 0 } }\nui:click{ at = { 30, 20 } }\nui:press(\"Modeling | Model | Pull\")\n";
    for act in ["ui:click{ button = \"OK\" }", "ui:key(\"enter\")"] {
        let path = dir.join("lesson.cdc");
        std::fs::write(&path, format!("ribbon:choose {{ set = \"direct\" }}\n{head}{act}\n")).unwrap();
        let mut a = app("size 1600 1200");
        let said = crate::show::play_through(&mut a, &path, None);
        assert!(said.as_ref().is_err_and(|e| e.contains("the height is 0")), "{act}: {said:?}");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn chain_closes_after_ok() {
    let mut a = app("size 1600 1200; rect from -9 -4 to 9 4; extrude height 3; rename row Part.1 to Link; hinge row Link a -7 0 0 b 7 0 0; sketch xy; line from 0 0 to 90 0");
    a.script("ui tool.chain").unwrap();
    assert!(a.form_named("tool.chain", "Lay"));
    a.form_fill(&[String::from("Link"), String::from("Sketch.2"), String::new(), String::new(), String::new(), String::from("3")]);
    ok(&mut a);
    assert!(a.filling().is_none() && a.project.recipe().last().unwrap().contains("chain"), "{}: {:?}", a.note, a.project.recipe());
}

#[test]
fn a_save_that_saves_nothing_says_so() {
    let mut a = app("size 1600 1200; rect from 0 0 to 30 20; extrude height 5");
    for end in ["esc", "click"] {
        a.button_key(']');
        assert!(a.asking.is_some(), "{}", a.note);
        a.note.clear();
        match end {
            "esc" => a.key('\x1b'),
            _ => a.script("click 900 700").unwrap(),
        }
        let said = if end == "esc" { &a.note } else { &a.notice };
        assert!(a.asking.is_none() && said.contains("nothing saved"), "{end}: {said}");
    }
}

#[test]
fn a_click_on_save_as_in_the_ribbon_leaves_the_chain_panel_out_of_the_name() {
    let mut a = app("size 1600 1200; rect from 0 0 to 30 20; extrude height 5");
    a.script("ui tool.chain").unwrap();
    assert!(a.form_types(), "a row field is marked");
    let file = a.ribbon.layout.tabs.iter().position(|t| t == "File").unwrap();
    let s = a.tab_spans()[file];
    a.script(&format!("click {} 10", s.0 + s.1 / 2.0)).unwrap();
    let b = a.buttons().into_iter().find(|b| b.label == "Save as").unwrap();
    a.press(b.x + 6.0, b.y + 6.0, "left");
    a.release("left");
    assert!(a.asking.is_some() && a.filling().is_some(), "{}", a.note);
    let name = format!("fix2-click-{}", std::process::id());
    let path = crate::places::named(&a.folder(), "projects").join(format!("{name}.cdf"));
    a.text(&name);
    a.key('\n');
    assert!(path.is_file(), "{}", a.note);
    let _ = std::fs::remove_file(&path);
}
