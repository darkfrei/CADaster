use crate::app::App;
use crate::ribbon::{read_with, registry, text_of, Entry, SetLook};
use crate::settings::Settings;

/// every row and every line of a corner list of a built-in set, the add-ons with them: (button, line)
fn rows(set: &str) -> Vec<(Entry, Vec<Entry>)> {
    let mut a = App::new(Settings::defaults());
    let (rows, look) = crate::ribbon_sets::builtin(set).unwrap();
    let rows = crate::ribbon_addons::merge(&mut a, set, rows).0;
    rows.into_iter()
        .map(|e| {
            let extra = look.groups.iter().filter(|g| g.group == e.group && (g.tab.is_empty() || g.tab == e.tab)).flat_map(|g| g.menu.iter());
            let lines = e.menu.iter().chain(extra.filter(|_| !e.menu.is_empty())).cloned().collect();
            (e, lines)
        })
        .collect()
}

fn all(set: &str) -> Vec<Entry> {
    rows(set).into_iter().flat_map(|(e, lines)| std::iter::once(e).chain(lines)).filter(|e| !e.soon && !e.run.is_empty()).collect()
}

/// the buttons of the set direct that show a command of the set default under a meaning of their
/// own, or that are one of several ways of a tool (label, command)
const OWN: [(&str, &str); 24] = [
    ("Show", "ui look.settings"),
    ("Add-ons", "ui look.settings"),
    ("Colour", "ui tool.properties"),
    ("Properties", "ui tool.properties"),
    ("Lists", "ui tool.lists"),
    ("Chain of lines", "ui sketch.line; click tab \"Line\""),
    ("Arc (tabs at the right)", "ui sketch.line"),
    ("Arc", "ui sketch.line"),
    ("Three points", "ui sketch.line; click tab \"Arc 3 points\""),
    ("Tangent", "ui sketch.line"),
    ("Center and corner", "ui sketch.rect; click tab \"Center\""),
    ("Two points (diameter)", "ui sketch.circle; click tab \"2 points\""),
    ("Three points", "ui sketch.circle; click tab \"3 points\""),
    ("Boolean", "ui combine.fuse"),
    ("Position", "ui model.move"),
    ("Move a face", "ui sketch.select"),
    ("Offset a face", "ui sketch.select"),
    ("Blend", "ui model.fillet"),
    ("Copies in a row", "ui rows.array"),
    ("Copies in a ring", "ui rows.array"),
    ("Countersunk", "ui model.hole"),
    ("Counterbored", "ui model.hole"),
    ("New", "ui view.section"),
    ("Act/Deact", "ui view.section"),
];

#[test]
fn pictures_the_same_tool_has_the_picture_of_the_set_default_in_direct() {
    let default = all("default");
    let mut wrong = vec![];
    for e in all("direct") {
        let same: Vec<&str> = default.iter().filter(|d| d.run == e.run).map(|d| d.icon.as_str()).collect();
        if !same.is_empty() && !same.contains(&e.icon.as_str()) && !OWN.contains(&(e.label.as_str(), e.run.as_str())) {
            wrong.push(format!("{}: {} shows {}, the set default {same:?}", e.tab, e.label, e.icon));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn pictures_no_two_built_lines_of_a_corner_list_look_the_same() {
    let mut wrong = vec![];
    for set in ["default", "direct"] {
        for (e, lines) in rows(set) {
            let built: Vec<&Entry> = lines.iter().filter(|l| !l.soon).collect();
            for (i, l) in built.iter().enumerate() {
                // (one kind of table for three series of bearings)
                if let Some(o) = built[..i].iter().find(|o| o.icon == l.icon && o.icon != "std.size_table") {
                    wrong.push(format!("{set} {}: {} > {} and {} both show {}", e.tab, e.label, o.label, l.label, l.icon));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn pictures_every_picture_of_both_sets_is_drawn() {
    for set in ["default", "direct"] {
        for (e, lines) in rows(set) {
            for x in std::iter::once(&e).chain(&lines) {
                assert!(crate::icons::builtin_strokes(&x.icon).is_some(), "{set}: {} shows {}", x.label, x.icon);
            }
        }
    }
}

#[test]
fn pictures_of_menu_lines_in_a_set_file_of_before_are_renewed() {
    // a default.lua as 0.0.106 wrote it: the lines of Fit and Fillet with their old pictures
    let now = registry().default_entries();
    let mut old = now.clone();
    for e in &mut old {
        for m in &mut e.menu {
            match m.run.as_str() {
                "view front" | "view flip" => m.icon = String::from("view.corner"),
                "ui tool.edges" => m.icon = String::from("model.edge_fillet"),
                _ => {}
            }
        }
    }
    assert_ne!(old, now);
    let read = read_with(&text_of(&old), registry(), &now, SetLook::default(), true, "ribbons/default.lua");
    assert_eq!(read.entries, now);
    // a picture the person chose stays
    for m in old.iter_mut().flat_map(|e| e.menu.iter_mut()).filter(|m| m.run == "view front") {
        m.icon = String::from("cube");
    }
    let read = read_with(&text_of(&old), registry(), &now, SetLook::default(), true, "ribbons/default.lua");
    assert!(read.entries.iter().flat_map(|e| &e.menu).any(|m| m.run == "view front" && m.icon == "cube"));
}
