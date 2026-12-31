// every button reaches its own tool: the faults found by the check of all ribbons (docs/ribbons-check.md)
use super::*;
use crate::settings::Settings;

fn app(cmds: &str) -> App {
    let mut a = App::new(Settings::defaults());
    a.script("size 1600 900").unwrap();
    for c in cmds.split(';').map(str::trim).filter(|c| !c.is_empty()) {
        assert!(a.run(c), "{c}: {}", a.note);
    }
    a
}

#[test]
fn the_button_of_every_form_tool_opens_the_panel_of_that_tool() {
    for t in crate::forms_core::TOOLS.iter() {
        let mut a = app("");
        a.key(t.key);
        let lit = registry().action(t.id).and_then(|x| x.lit).unwrap_or_else(|| panic!("{}", t.id));
        assert!(lit(&a), "{}: its button opens another panel ({})", t.id, a.note);
    }
}

#[test]
fn part_from_a_mesh_of_a_file_asks_for_the_file_and_not_for_points() {
    let mut a = app("ui tool.recognise");
    a.key('\u{e0ca}');
    let along = registry().action("tool.along").and_then(|x| x.lit).unwrap();
    assert!(!along(&a), "the panel Point to point opened: {}", a.note);
}

#[test]
fn the_lines_of_the_set_direct_for_tools_that_are_built_run_them() {
    let a = app("ribbon set direct");
    let all: Vec<Entry> = a.ribbon.entries.iter().flat_map(|e| std::iter::once(e.clone()).chain(e.menu.clone())).collect();
    for (label, run) in [
        ("Command line", "ui sys.command_line"),
        ("Colour", "ui tool.properties"),
        ("Measure size", "measure box"),
        ("Volume", "list"),
        ("Mass", "parts"),
        ("Hole", "ui model.hole"),
        ("Countersunk", "ui model.hole"),
        ("Arc", "ui sketch.line"),
        ("Three points", "ui sketch.line; click tab \"Arc 3 points\""),
        ("Level, upright, center lines", "ui tool.helper"),
        ("Move a face", "ui sketch.select"),
        ("Remove faces", "ui edit.delete"),
        ("Copies in a ring", "ui rows.array"),
        ("Picture to a file", "ui file.save_picture"),
    ] {
        assert!(all.iter().any(|e| e.label == label && e.run == run && !e.soon), "{label}: no live line runs {run}");
    }
}
