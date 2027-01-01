// tests of the ribbon file: the default rows, what is skipped, what is added, the buttons, and
// the commands ui and macro
use super::*;
use crate::settings::Settings;

fn defaults() -> Vec<Entry> {
    registry().default_entries()
}

fn app() -> App {
    let mut a = App::new(Settings::defaults());
    a.script("size 1000 700").unwrap();
    a
}

fn row(tab: &str, group: &str, label: &str, run: &str) -> Entry {
    Entry { tab: tab.into(), group: group.into(), label: label.into(), icon: "hex".into(), tip: "tip".into(), run: run.into(), ..Default::default() }
}

/// the default rows without the one that calls an action, as the text of a file
fn text_without(id: &str) -> String {
    let call = format!("ui {id}");
    let rows: Vec<Entry> = defaults().into_iter().filter(|e| e.run != call).collect();
    text_of(&rows)
}

#[test]
fn default_layout_written_and_read_again_is_the_same() {
    let d = defaults();
    let r = read(&text_of(&d), registry());
    assert_eq!(r.entries, d);
    assert!(r.skipped.is_empty() && r.added.is_empty() && r.fallback.is_none() && !r.rewrite);
    assert_eq!(r.note(), "");
    assert_eq!(text_of(&r.entries), text_of(&d));
}

#[test]
fn every_row_of_the_default_file_spells_out_label_icon_tip_and_run() {
    let text = text_of(&defaults());
    let line = text.lines().find(|l| l.contains("run = \"ui combine.mirror\"")).unwrap();
    assert!(line.starts_with("  { tab = \"Model\", group = \"Combine\", label = \"Mirror\", icon = \"combine.mirror\", tip = \"the selected part becomes"), "{line}");
    assert!(line.contains("run = \"ui combine.mirror\", menu = {"), "{line}");
    assert!(!text.contains("action ="));
    for l in text.lines().filter(|l| l.starts_with("  { tab")) {
        for f in ["tab = ", "group = ", "label = ", "icon = ", "tip = ", "run = "] {
            assert!(l.contains(f), "{l}");
        }
    }
    let mirror_copy = text.lines().find(|l| l.contains("Mirror copy")).unwrap();
    assert!(mirror_copy.contains("run = \"macro mirror-copy\""));
    let e = Entry { off: true, ..row("Model", "Mine", "M8x30", "fasteners.bolt size M8 length 30") };
    assert_eq!(row_text(&e), "{ tab = \"Model\", group = \"Mine\", label = \"M8x30\", icon = \"hex\", tip = \"tip\", run = \"fasteners.bolt size M8 length 30\", off = true },");
}

#[test]
fn the_registry_is_consistent() {
    let reg = registry();
    let mut ids: Vec<&str> = reg.actions.iter().map(|a| a.id).collect();
    let n = ids.len();
    ids.sort();
    ids.dedup();
    assert_eq!(ids.len(), n, "an id is used twice");
    for a in &reg.actions {
        assert!(crate::icons::known(a.icon), "{}: icon {}", a.id, a.icon);
        assert!(a.id.contains('.') && a.id.is_ascii() && !a.label.is_empty() && !a.tip.is_empty());
    }
    for p in &reg.places {
        assert!(p.own.is_some() || reg.action(p.id).is_some(), "place of an unknown action {}", p.id);
        assert!(reg.tab_order().contains(&p.tab), "unknown tab {}", p.tab);
    }
    // every action is called by a default row of the core or of its add-on
    let mut d = defaults();
    for a in crate::addons::ADDONS.iter().copied() {
        d.extend(reg.addon_entries(a.name));
    }
    // (or, since 0.0.45, by a row or a menu line of another built-in set: the set default stays
    // as it was)
    let mut others: Vec<String> = vec![];
    for set in crate::ribbon_sets::BUILT_IN {
        for e in crate::ribbon_sets::builtin(set).unwrap().0 {
            others.push(e.run.clone());
            others.extend(e.menu.iter().map(|m| m.run.clone()));
        }
        for e in crate::addons::ADDONS.iter().flat_map(|a| (a.rows)(set)) {
            others.push(e.run.clone());
        }
    }
    others.extend(d.iter().flat_map(|e| e.menu.iter().map(|m| m.run.clone())));
    for a in &reg.actions {
        let called = d.iter().any(|e| reg.calls(a.id).contains(&e.run)) || others.contains(&format!("ui {}", a.id));
        assert!(called, "{} is called by no default row", a.id);
    }
    let mut spots: Vec<(String, String, String, String)> = d.iter().map(|e| (e.tab.clone(), e.group.clone(), e.label.clone(), e.run.clone())).collect();
    let n = spots.len();
    spots.sort();
    spots.dedup();
    assert_eq!(spots.len(), n);
    // the default macros that the default ribbon calls exist
    for e in &d {
        if let Some(name) = e.run.strip_prefix("macro ") {
            assert!(reg.macros.iter().any(|m| m.0 == name), "{name}");
        }
    }
}

#[test]
fn the_default_tabs_are_the_six_of_before() {
    // the core has six (Print since 0.0.77); the sheet-metal add-on (on by default) brings Sheet after Model
    assert_eq!(State::default().layout.tabs, ["File", "Sketch", "Model", "Structure", "Print", "View"]);
    assert_eq!(app().ribbon.layout.tabs, ["File", "Sheet", "Sketch", "Model", "Structure", "Print", "View"]);
}

#[test]
fn bad_rows_are_skipped_and_the_note_says_which() {
    let text = "ribbon = {\n\
        { tab = \"A\", group = \"G\", label = \"New\", run = \"ui file.new\" },\n\
        { tab = \"A\", group = \"G\", label = \"X\", run = \"ui no.such\" },\n\
        { tab = \"A\", group = \"G\", label = \"X\", icon = \"nope\", run = \"ui file.open\" },\n\
        { group = \"G\", label = \"X\", run = \"ui file.save_as\" },\n\
        { tab = \"A\", label = \"X\", run = \"ui file.save_step\" },\n\
        { tab = \"A\", group = \"G\", run = \"fasteners.bolt size M8 length 30\" },\n\
        { tab = \"A\", group = \"G\", label = \"X\" },\n\
        { tab = \"A\", group = \"G\", label = \"X\", action = \"file.new\" },\n\
        42,\n\
        { tab = \"A\", group = \"G\", label = \"M8\", run = \"fasteners.bolt size M8 length 30\" },\n\
    }\n";
    let r = read(text, registry());
    let ok: Vec<String> = r.entries.iter().filter(|e| e.tab == "A").map(|e| e.run.clone()).collect();
    assert_eq!(ok, ["ui file.new", "fasteners.bolt size M8 length 30"]);
    let note = r.note();
    assert!(note.starts_with("! ribbon.lua: skipped row 2 (unknown ui action \"no.such\"), row 3 (unknown icon \"nope\"), row 4 (no tab), row 5 (no group), row 6 (no label), row 7 (no run) and 2 more;"), "{note}");
    assert_eq!(note.lines().count(), 1);
}

#[test]
fn a_broken_line_is_skipped_and_the_others_are_used() {
    let text = "ribbon = {\n\
        { tab = \"A\", group = \"G\", label = \"1\", run = \"ui file.new\" },\n\
        { tab = \"A\", group = \"G\", label = \"2\", run = \"ui file.open\" ,\n\n\
        { tab = \"A\", group = \"G\", label = \"3\", run = \"ui file.save_as\" },\n\
    }\n";
    let r = read(text, registry());
    let ok: Vec<String> = r.entries.iter().filter(|e| e.tab == "A").map(|e| e.label.clone()).collect();
    assert_eq!(ok, ["1", "3"]);
    let note = r.note();
    assert!(note.starts_with("! ribbon.lua:") && note.contains("line 3") && note.contains("good lines"), "{note}");
    assert!(!r.rewrite);
}

#[test]
fn nothing_usable_gives_the_default_ribbon_and_says_so() {
    for text in ["ribbon = {}\n", "ribbon = {\n { tab = \"A\" },\n}\n", "this is not a table", "", "x = 1\n", "ribbon = {\n { tab = \"A\", group = \"B\", label = \"L\", run = \"ui zz\" },\n"] {
        let r = read(text, registry());
        assert_eq!(r.entries, defaults(), "{text}");
        assert!(r.note().starts_with("! ribbon.lua:") && r.note().contains("built-in ribbon is used"), "{text}: {}", r.note());
        assert_eq!(r.note().lines().count(), 1);
    }
}

#[test]
fn a_ui_function_that_no_row_calls_is_added_to_its_tab_and_group() {
    // (an action that a line of a corner menu calls counts as called: Chamfer is in no menu)
    let text = text_without("model.chamfer");
    let r = read(&text, registry());
    assert_eq!(r.added.len(), 1);
    assert!(r.rewrite);
    let at = r.entries.iter().position(|e| e.run == "ui model.chamfer").unwrap();
    assert_eq!(r.entries[at - 1].run, "ui model.move");
    assert_eq!((r.entries[at].tab.as_str(), r.entries[at].group.as_str()), ("Model", "Model"));
    assert!(r.note().contains("new buttons added") && r.note().contains("model.chamfer (Model / Model)") && r.note().contains("written"), "{}", r.note());
    assert!(!r.note().starts_with('!'));
    assert_eq!(read(&text_of(&r.entries), registry()).entries, r.entries);
    // a whole tab that is gone comes back as a tab at the end
    let rows: Vec<Entry> = defaults().into_iter().filter(|e| e.tab != "View").collect();
    let r = read(&text_of(&rows), registry());
    assert_eq!(r.entries.last().unwrap().tab, "View");
    // Holes, Sinks, Chamfers, Lists, Program, Commands and the three views (Section stands in the tab Model too)
    // (and the four Show switches)
    assert_eq!(r.added.len(), 13, "{:?}", r.added);
    // the actions of an add-on are added only to the add-on's own file, never to the core's
    assert!(r.added.iter().all(|a| !a.starts_with("sheet.")));
    let sheet: Vec<Entry> = registry().addon_entries("sheet").into_iter().filter(|e| e.run != "ui sheet.flat").collect();
    let r = read_owned(&text_of(&sheet), registry(), &[], SetLook::default(), true, "addons/sheet/ribbon-default.lua", Some("sheet"));
    assert_eq!(r.added.len(), 1);
    assert!(r.note().contains("sheet.flat (Sheet / Sheet)"), "{}", r.note());
    // a row that is off still calls the function: nothing is added
    let mut rows = defaults();
    rows[0].off = true;
    assert!(read(&text_of(&rows), registry()).added.is_empty());
    // a function that a row calls inside a longer command line counts as called
    let mut rows = defaults();
    let at = rows.iter().position(|e| e.run == "ui file.new").unwrap();
    rows[at].run = String::from("ui file.new; ui look.settings");
    rows.retain(|e| e.run != "ui look.settings");
    assert!(read(&text_of(&rows), registry()).added.is_empty());
}

#[test]
fn a_macro_row_calls_its_action_so_nothing_is_added() {
    let r = read(&text_of(&defaults()), registry());
    assert!(r.added.is_empty());
    assert!(defaults().iter().any(|e| e.run == "macro new-assembly") && !defaults().iter().any(|e| e.run == "ui new.assembly"));
}

#[test]
fn rows_of_a_tab_stand_together_and_tabs_follow_their_first_row() {
    let text = "ribbon = {\n\
        { tab = \"B\", group = \"G\", label = \"1\", run = \"ui file.new\" },\n\
        { tab = \"A\", group = \"G\", label = \"2\", run = \"ui file.open\" },\n\
        { tab = \"B\", group = \"G\", label = \"3\", run = \"ui file.save_as\" },\n\
    }\n";
    let r = read(text, registry());
    let order: Vec<(String, String)> = r.entries.iter().take(3).map(|e| (e.tab.clone(), e.label.clone())).collect();
    assert_eq!(order, [("B".into(), "1".into()), ("B".into(), "3".into()), ("A".into(), "2".into())]);
}

#[test]
fn off_rows_are_not_in_the_buttons_and_an_all_off_tab_is_not_shown() {
    let mut a = app();
    let n = a.buttons().len();
    assert_eq!(n, 13);
    let mut rows = defaults();
    rows[1].off = true;
    a.ribbon.set(rows.clone());
    assert_eq!(a.buttons().len(), n - 1);
    assert!(a.buttons().iter().all(|b| b.key != '['));
    for e in rows.iter_mut().filter(|e| e.tab == "File") {
        e.off = true;
    }
    a.ribbon.set(rows);
    assert_eq!(a.ribbon.layout.tabs, ["Sketch", "Model", "Structure", "Print", "View"]);
    a.tab = 6;
    assert_eq!(a.tab_now(), 4);
    let all: Vec<Entry> = defaults().into_iter().map(|mut e| {
        e.off = true;
        e
    }).collect();
    a.ribbon.set(all);
    assert_eq!(a.ribbon.layout.tabs.len(), 6);
}

#[test]
fn label_icon_and_tip_of_a_row_are_those_of_the_row() {
    let mut a = app();
    let mut rows = defaults();
    rows[0].label = "Fresh".into();
    rows[0].icon = "hex".into();
    rows[0].tip = "my tip".into();
    a.ribbon.set(rows);
    let shown = a.ribbon.shown(&a, 0);
    let b = &shown[0];
    assert_eq!((b.key, b.label.as_str(), b.icon.as_str(), b.tip.as_str()), ('k', "Fresh", "hex", "my tip"));
}

#[test]
fn a_button_is_lit_when_its_run_is_one_ui_and_that_function_is_lit() {
    let mut a = app();
    a.script("key g").unwrap();
    let grid_on = a.grid;
    a.tab = a.ribbon.layout.tabs.iter().position(|t| t == "Sketch").unwrap();
    let lit = |a: &App| a.ribbon.shown(a, a.ribbon.layout.tabs.iter().position(|t| t == "Sketch").unwrap()).iter().find(|s| s.label == "Grid").unwrap().on;
    assert_eq!(lit(&a), grid_on);
    a.script("key g").unwrap();
    assert_eq!(lit(&a), !grid_on);
    // a row that runs two commands is never lit
    let mut rows = defaults();
    let at = rows.iter().position(|e| e.run == "ui aids.grid").unwrap();
    rows[at].run = "ui aids.grid; ui aids.snap".into();
    a.ribbon.set(rows);
    assert!(!lit(&a));
}

#[test]
fn a_row_with_a_command_line_runs_it_and_commands_may_be_mixed() {
    let mut a = app();
    let mut rows = defaults();
    let at = rows.iter().rposition(|e| e.tab == "Model").unwrap() + 1;
    rows.insert(at, row("Model", "Mine", "M8x30", "fasteners.bolt size M8 length 30; ui sketch.rect; fasteners.nut size M8"));
    a.ribbon.set(rows);
    a.tab = a.ribbon.layout.tabs.iter().position(|t| t == "Model").unwrap();
    let shown = a.ribbon.shown(&a, a.tab);
    let s = shown.iter().find(|s| s.label == "M8x30").expect("the new button");
    let b = a.buttons().into_iter().find(|b| b.key == s.key).unwrap();
    assert_eq!((s.label.as_str(), s.group.as_str(), s.icon.as_str()), ("M8x30", "Mine", "hex"));
    let (cx, cy) = (b.x + b.w / 2.0, a.set.n("layout.tabs_height") + 20.0);
    a.script(&format!("click {cx} {cy}")).unwrap();
    let log = a.project.recipe().join("\n");
    assert!(log.contains("Bolt M8x30") && log.contains("Nut M8"), "{log}");
    assert!(!log.contains("ui ") && !log.contains("macro"), "{log}");
    assert!(!run_key(&mut a, '\u{e7ff}'));
}

#[test]
fn ui_does_what_the_key_did_and_is_not_in_the_project_log() {
    let mut a = app();
    assert!(a.run("ui sketch.circle"));
    assert!(a.tool == crate::app::Tool::Circle);
    assert!(a.run("ui sketch.line"));
    assert!(a.tool == crate::app::Tool::Line);
    assert!(a.project.recipe().is_empty());
    assert!(!a.run("ui no.such") && a.note.starts_with("! ui:"));
    assert!(a.run("ui") && a.note.lines().count() == registry().actions.len());
    assert!(a.note.contains("combine.mirror"));
}

#[test]
fn every_action_id_is_a_ui_command() {
    for act in &registry().actions {
        // some of them open a list, a panel or a question: the command still answers true and
        // leaves the project as the key of the button does
        let (mut a, mut b) = (app(), app());
        assert!(a.run(&format!("ui {}", act.id)), "{}: {}", act.id, a.note);
        b.key(act.key);
        assert_eq!(a.project.recipe(), b.project.recipe(), "{}", act.id);
        assert!(a.project.recipe().iter().all(|l| !l.starts_with("ui")), "{}", act.id);
    }
}

#[test]
fn a_macro_runs_its_commands_and_is_not_logged_itself() {
    let mut a = app();
    a.script("part name A; rect from 0 0 to 30 20; extrude height 10").unwrap();
    let before = a.project.recipe().len();
    assert!(a.run("macro mirror-copy"), "{}", a.note);
    let log = a.project.recipe();
    assert_eq!(log.len(), before + 2);
    assert!(log[before].starts_with("copy row \"A.1\"") && log[before + 1].starts_with("mirror plane xy row \"A.2\""), "{log:?}");
    assert!(log.iter().all(|l| !l.contains("macro") && !l.starts_with("ui")));
    // one undo takes back the last model command of the macro, as if it was typed
    assert!(a.run("undo"));
    assert_eq!(a.project.recipe().len(), before + 1);
}

#[test]
fn a_macro_stops_at_the_first_refusal_and_says_which_line() {
    let mut a = app();
    // no body yet: the copy is made, the mirror is refused (line 3 of the text, the second command)
    a.script("part name A").unwrap();
    let before = a.project.recipe().len();
    let ok = a.run("macro mirror-copy");
    let log = a.project.recipe();
    assert!(!ok);
    assert!(a.note.starts_with("! macro mirror-copy: line 4 (mirror plane xy row \"A.2\") refused"), "{}", a.note);
    assert_eq!(log.len(), before + 1, "{log:?}");
}

#[test]
fn macros_call_macros_but_not_too_deep_and_the_list_has_the_first_comment() {
    let mut a = app();
    assert!(a.run("macro"));
    assert!(a.note.contains("mirror-copy") && a.note.contains("a copy of the selected part"), "{}", a.note);
    assert!(!a.run("macro no-such") && a.note.contains("no macro"));
    assert!(!a.run("macro ../x") && a.note.contains("not a name"));
    assert!(a.run("macro new-assembly"));
    assert!(a.run("rect from 0 0 to 5 5") && a.run("macro clear-sketch"));
}

#[test]
fn text_with_other_letters_is_made_plain() {
    assert_eq!(clean(" a\u{e9}b\n ", 10), "a?b?");
    assert_eq!(clean("abcdef", 3), "abc");
}

#[test]
fn old_files_are_moved_once_and_never_overwritten() {
    let base = std::env::temp_dir().join(format!("cadaster-places-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&base).unwrap();
    std::fs::write(base.join("settings-interface.lua"), "old interface").unwrap();
    std::fs::write(base.join("project.cadaster"), "# project\npart name A\n").unwrap();
    std::fs::write(base.join("cadaster-log.txt"), "log").unwrap();
    // a file that already has its new place is left alone
    std::fs::create_dir_all(base.join("work")).unwrap();
    std::fs::write(base.join("work").join("project-old.cadaster"), "new place").unwrap();
    std::fs::write(base.join("project-old.cadaster"), "old place").unwrap();
    let moved = crate::places::start(&base);
    assert_eq!(moved, ["settings-interface.lua", "project.cadaster", "cadaster-log.txt"]);
    assert_eq!(std::fs::read_to_string(crate::places::settings_file(&base, "settings-interface.lua")).unwrap(), "old interface");
    assert_eq!(std::fs::read_to_string(crate::places::project_file(&base)).unwrap(), "# project\npart name A\n");
    assert_eq!(std::fs::read_to_string(base.join("work").join("project-old.cadaster")).unwrap(), "new place");
    assert!(base.join("project-old.cadaster").exists());
    assert!(crate::places::start(&base).is_empty());
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn changing_a_macro_file_changes_the_next_click_without_a_restart() {
    let mut a = app();
    a.swin.files = true;
    let name = format!("zz-test-{}", std::process::id());
    let path = crate::places::macro_file(&a.folder(), &name);
    let _ = std::fs::create_dir_all(path.parent().unwrap());
    let mut rows = defaults();
    rows.push(row("Model", "Mine", "T", &format!("macro {name}")));
    a.ribbon.set(rows);
    a.tab = a.ribbon.layout.tabs.iter().position(|t| t == "Model").unwrap();
    let click = |a: &mut App| {
        let shown = a.ribbon.shown(a, a.tab);
        let key = shown.iter().find(|s| s.label == "T").unwrap().key;
        a.key(key);
    };
    std::fs::write(&path, "# first\npart name One\n").unwrap();
    click(&mut a);
    std::fs::write(&path, "# second\npart name Two\n").unwrap();
    click(&mut a);
    let _ = std::fs::remove_file(&path);
    let log = a.project.recipe().join("\n");
    assert!(log.contains("part name One"), "{log}");
    assert!(log.contains("Two"), "{log}");
}

/// a file of a set written by an older version keeps its rows; a tip that is wrong by now is not
/// shown any more, one the person wrote is
#[test]
fn an_outdated_tip_in_a_file_gives_way_to_the_one_of_today() {
    let old = include_str!("old/direct-044.lua");
    let row = old.lines().find(|l| l.contains("group = \"Part\", label = \"Save part\"") && l.contains("its sketches")).unwrap();
    let mine = row.replace("save the active part alone (its sketches", "MINE (its sketches");
    for (line, want) in [(row, "the lines of its history"), (mine.as_str(), "MINE")] {
        let table = crate::luaml::read(&format!("rows = {{\n{line}\n}}\n")).unwrap();
        let Some(Value::Table(rows)) = table.get("rows") else { panic!("no rows") };
        let Some(Value::Table(one)) = rows.list.first() else { panic!("no row") };
        let e = entry_fields(one, registry(), "File".into(), "Part".into()).unwrap();
        assert!(e.tip.contains(want), "{}", e.tip);
    }
}

/// the lines of 0.0.65 for the round chamfer and the edge faces do what they did, under the words of today
#[test]
fn stored_lines_of_the_round_chamfer_and_of_angle_are_carried_over() {
    let read_one = |line: &str| {
        let table = crate::luaml::read(&format!("rows = {{\n{line}\n}}\n")).unwrap();
        let Some(Value::Table(rows)) = table.get("rows") else { panic!("no rows") };
        let Some(Value::Table(one)) = rows.list.first() else { panic!("no row") };
        entry_fields(one, registry(), "Model".into(), "Model".into()).unwrap()
    };
    let tip = "round chamfer: the circle sketched on a flat face is the edge of a cone, everything outside it is cut away (or right click a face: Round chamfer)";
    let e = read_one(&format!("{{ label = \"Round chamfer (cone)\", icon = \"model.chamfer\", tip = \"{tip}\", run = \"ui model.round_chamfer\" }},"));
    assert_eq!((e.label.as_str(), e.run.as_str()), ("Cone cut", "ui model.conecut"));
    assert!(e.tip.contains("command conecut"), "{}", e.tip);
    // a label the person wrote stays
    let e = read_one("{ label = \"Bolt head\", run = \"chamfer angle 30\" },");
    assert_eq!((e.label.as_str(), e.run.as_str()), ("Bolt head", "conecut angle 30"));
    assert_eq!(read_one("{ label = \"Edge faces\", run = \"angle edgefaces\" },").run, "measure edgefaces");
}
