use crate::app::App;
use crate::settings::Settings;

fn app(cmds: &str) -> App {
    let mut a = App::new(Settings::defaults());
    a.script(&format!("size 1600 1200; ribbon set direct; {cmds}")).unwrap();
    a
}

fn ok(a: &mut App, cmd: &str) {
    a.note.clear();
    assert!(a.run(cmd), "{cmd}: {}", a.note);
}

#[test]
fn spelling_of_command_words_both_are_read_and_the_new_one_is_written() {
    let mut a = app("sketch xy");
    for old in ["line from 0 0 to 10 0 centre", "line from 0 5 to 10 5", "aux line 1 centre", "circle at 30 30 radius 4 centre", "rect from 40 0 to 50 5 centre", "circle at 60 30 radius 4", "aux circle 1 centre"] {
        ok(&mut a, old);
    }
    let log = a.project.recipe().join("\n");
    assert!(!log.contains("centre") && log.matches("center").count() == 5, "{log}");
    assert_eq!((a.doc().line_state(0), a.doc().line_state(1)), (2, 2));
    // what is written is read back, and so is what an older version wrote
    for text in [log.clone(), log.replace("center", "centre")] {
        let mut b = app("");
        for l in text.lines() {
            ok(&mut b, l);
        }
        assert_eq!(b.project.recipe().join("\n"), log);
    }
}

#[test]
fn spelling_of_settings_and_of_origin_the_old_one_still_works() {
    let mut a = app("set sketch.centre_pattern 9 2 2 2");
    assert_eq!(a.set.s("sketch.center_pattern"), "9 2 2 2", "{}", a.note);
    a.script("set sketch.centre_pattern").unwrap();
    assert!(a.note.contains("sketch.center_pattern") && !a.note.starts_with('!'), "{}", a.note);
    a.script("set profiles.origin box_centre").unwrap();
    assert_eq!(a.set.s("profiles.origin"), "box_center", "{}", a.note);
    // a settings file of an older version
    let dir = std::env::temp_dir().join(format!("cadaster-spelling-{}", std::process::id()));
    std::fs::create_dir_all(crate::places::settings_file(&dir, "settings-interface.lua").parent().unwrap()).unwrap();
    std::fs::write(crate::places::settings_file(&dir, "settings-interface.lua"), "sketch = {\n  centre_pattern = \"7 1 1 1\",\n}\n").unwrap();
    let s = Settings::load(&dir);
    assert_eq!((s.s("sketch.center_pattern"), &s.problem), ("7 1 1 1", &None));
    let _ = std::fs::remove_dir_all(&dir);
    let mut b = app("profiles.bar size \"RHS 100x50x5\" norm \"EN 10219-2\" length 300 origin box_centre");
    let log = b.project.recipe().join("\n");
    assert!(log.contains("origin \"box_center\"") && !log.contains("centre"), "{} {log}", b.note);
    b.script("list").unwrap();
}

#[test]
fn spelling_of_button_names_the_old_one_finds_the_button() {
    let mut a = app("sketch xy");
    for name in ["Centre and corner", "Center and corner", "Modeling | Draw | Rectangle > Centre and corner"] {
        a.note.clear();
        a.script(&format!("where button \"{name}\"")).unwrap();
        assert!(!a.note.contains("there is no"), "{name}: {}", a.note);
    }
    a.script("click button \"Rectangle\"; click tab \"Centre\"").unwrap();
    assert!(!a.note.starts_with('!'), "{}", a.note);
    assert_eq!(a.ways().map(|w| (w.1[w.2], w.2)), Some(("Center", 1)));
    assert!(crate::icons::builtin_strokes("way.rect_centre").is_some());
}

/// plays a lesson of these lines on the stage: the lines it says were skipped, and the commands of the project at its end
fn lesson(name: &str, lines: &str) -> (Vec<String>, Vec<String>) {
    let dir = std::env::temp_dir().join(format!("cadaster-already-{}-{name}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("lesson.cdc");
    std::fs::write(&path, format!("{lines}\nui:press(\"File | Project | Save as\")\nui:type(\"made\")\nui:key(\"enter\")\n")).unwrap();
    let mut a = app("");
    crate::show::start(&mut a, &path).unwrap();
    let ended = loop {
        if let Some(e) = crate::show::advance(&mut a, 0.05) {
            break e;
        }
    };
    assert_eq!(ended.failed, None);
    let saved = std::fs::read_to_string(dir.join("outputs/made.cdf")).unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    (ended.prints.into_iter().filter(|l| l.contains("skipped")).collect(), saved.lines().filter(|l| !l.starts_with('#')).map(String::from).collect())
}

#[test]
fn spelling_lesson_what_is_on_already_is_not_pressed_again() {
    let (skipped, made) = lesson("on", r#"
ui:press("Modeling | New | XY")
ui:tab("Modeling")
ui:press("Modeling | Draw | Rectangle")
ui:press("Modeling | Draw | Rectangle")
ui:click{ tab = "Centre" }
ui:click{ tab = "Centre" }
ui:click{ at = { 0, 0 } }
ui:click{ at = { 20, 10 } }
ui:press("View | Viewing | View Dir > Corner")
ui:press("View | Viewing | View Dir > Corner")
ui:press("View | Viewing | Fit")
ui:press("View | Viewing | Fit")
ui:press("Modeling | Model | Pull")
ui:press("Modeling | Model | Pull")
ui:click{ button = "Whole" }
ui:click{ button = "Whole" }
ui:type("5")
ui:key("enter")
ui:press("Modeling | New | XZ")
ui:press("Modeling | New | XZ")
"#);
    let all = skipped.join("\n");
    for what in ["the tab Modeling", "Rectangle: skipped", "the tab Centre", "View Dir > Corner", "Fit: skipped", "Pull: skipped", "Whole: skipped"] {
        assert!(all.contains(what), "{what} is not in\n{all}");
    }
    // a button that does something each time is pressed each time
    assert!(!all.contains("XZ"), "{all}");
    assert_eq!(made.iter().filter(|l| l.starts_with("sketch ") && l.contains("xz")).count(), 2, "{made:?}");
}

#[test]
fn spelling_lesson_a_switch_and_a_tool_with_something_begun_are_pressed() {
    let (skipped, _) = lesson("switch", r#"
ui:press("Modeling | New | XY")
ui:press("Modeling | Draw | Circle")
ui:click{ at = { 0, 0 } }
ui:press("Modeling | Draw | Circle")
ui:key("g")
"#);
    assert!(skipped.is_empty(), "{skipped:?}");
    let mut a = app("sketch xy");
    let grid = crate::finder::button("Grid").0;
    for _ in 0..2 {
        assert!(!crate::show::already(&mut a, &grid), "a switch is pressed whether it is on or off");
        a.grid = !a.grid;
    }
}
