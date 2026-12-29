// WHAT THE REAL WINDOW SHOWED about saving, opening and the menu of a row (work "fix4"), one test or more per point, written from the
// steps of the worker who tried it: keys through App::window_key, typed letters through App::typed_letters, as the window sends them.
// New project asks like Open; "save first" asks for a name; the question is modal (Enter, arrows, Esc, click elsewhere); a letter with
// Ctrl is never typed; undo after New; the name Save STEP proposes; a sign for every Save; the menu of the row under the mouse.
use crate::app::{App, Mode};
use crate::opening::BEFORE;
use crate::settings::Settings;
use std::path::PathBuf;

const PLATE: &str = "rect from 0 0 to 40 30; extrude height 10";

/// a folder of the program of this test's own (projects, work)
struct Dir(PathBuf);
impl Dir {
    fn new(name: &str) -> Dir {
        let d = std::env::temp_dir().join(format!("cadaster-fix4-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("work")).unwrap();
        std::fs::create_dir_all(d.join("projects")).unwrap();
        crate::show::JAIL.set(Some(d.clone()));
        Dir(d)
    }
    fn projects(&self) -> Vec<String> {
        let mut v: Vec<String> = std::fs::read_dir(self.0.join("projects")).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
        v.sort();
        v
    }
}
impl Drop for Dir {
    fn drop(&mut self) {
        crate::show::JAIL.set(None);
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// a program as a person starts it, with a working project of its own, and `script` done in it
fn app(d: &Dir, script: &str) -> App {
    let mut a = App::new(Settings::defaults());
    a.script("size 1600 900").unwrap();
    a.open_home(d.0.join("work").join("project.cadaster"));
    a.script(script).unwrap();
    a
}

fn key(a: &mut App, name: &str, fixed: Option<char>) {
    a.window_key(name, fixed, false);
}
fn enter(a: &mut App) {
    key(a, "Enter", Some('\n'));
}
fn esc(a: &mut App) {
    key(a, "Escape", Some('\x1b'));
}
fn ctrl(a: &mut App, name: &str) {
    a.ctrl = true;
    a.window_key(name, None, false);
    a.ctrl = false;
}
fn items(a: &App) -> Vec<String> {
    a.popup.as_ref().map_or(vec![], |p| p.items.clone())
}
fn click(a: &mut App, word: &str, p: (f64, f64)) {
    a.script(&format!("{word} {} {}", p.0, p.1)).unwrap();
}
// the middle of a line of the open list
fn line(a: &App, k: usize) -> (f64, f64) {
    let p = a.popup.as_ref().expect("a list");
    (p.x + 40.0, p.y + (k as f64 + 0.5) * a.row_h())
}

#[test]
fn new_project_with_unsaved_work_asks_as_open_does() {
    let d = Dir::new("new");
    let mut a = app(&d, PLATE);
    let work = a.project.recipe().to_vec();
    // by the key of the window, by the action of the button, by a line of the ribbon
    for way in 0..3 {
        match way {
            0 => key(&mut a, "F2", None),
            1 => a.key('k'),
            _ => assert!(a.run("ui file.new"), "{}", a.note),
        }
        let list = items(&a);
        assert!(list.len() == 3 && list[0] == "Save the open project first, then begin a new project" && list[1] == "Do not save, begin a new project" && list[2] == "Stay: no new project", "{way}: {list:?}");
        assert!(a.note.contains("work that is not saved") && a.note.contains("or stay"), "{}", a.note);
        esc(&mut a);
        assert!(a.popup.is_none() && a.note == "no new project; the open project is as it was" && a.project.recipe() == work && a.has_unsaved_work(), "{}", a.note);
    }
    // thrown away: kept twice, and File > Open lists it first
    key(&mut a, "F2", None);
    let p = line(&a, 1);
    click(&mut a, "click", p);
    assert!(a.project.nodes.is_empty() && a.note.contains("project-old.cadaster") && a.note.ends_with(BEFORE), "{}", a.note);
    assert_eq!(d.projects(), [BEFORE]);
    assert!(std::fs::read_to_string(d.0.join("work").join("project-old.cadaster")).unwrap().contains("extrude height 10"));
    // a second New on the empty project asks nothing and leaves the file as it is
    key(&mut a, "F2", None);
    assert!(a.popup.is_none() && std::fs::read_to_string(d.0.join("projects").join(BEFORE)).unwrap().contains("extrude height 10"), "{}", a.note);
    a.key('[');
    assert_eq!(items(&a)[0], BEFORE);
    let p = line(&a, 0);
    click(&mut a, "click", p);
    assert!(a.project.recipe() == work, "{}", a.note);
    // what is read from it has no name and is in no file of its own: Save asks, New asks
    assert!(a.project_name.is_none() && a.has_unsaved_work() && a.window_title().ends_with("new project *"), "{}", a.window_title());
    ctrl(&mut a, "S");
    assert_eq!(a.asking, Some(("save", String::new())), "{}", a.note);
}

#[test]
fn a_saved_project_and_a_line_are_not_asked() {
    let d = Dir::new("line");
    let mut a = app(&d, PLATE);
    assert!(a.run("save file kept"), "{}", a.note);
    key(&mut a, "F2", None);
    assert!(a.popup.is_none() && a.project.nodes.is_empty() && d.projects() == ["kept.cdf"], "{}", a.note);
    // a line of a script, and of a language model
    a.script(PLATE).unwrap();
    a.script("ui file.new").unwrap();
    assert!(a.popup.is_none() && a.project.nodes.is_empty(), "{}", a.note);
    a.script(PLATE).unwrap();
    let call = r#"{"name":"cad_command","arguments":{"commands":"ui file.new"}}"#;
    let said = crate::mcp::answer(&mut a, call);
    assert!(a.popup.is_none() && a.project.nodes.is_empty() && !a.saving.line, "{said}");
}

#[test]
fn save_first_without_a_name_asks_for_one() {
    let d = Dir::new("first");
    std::fs::write(d.0.join("projects").join("other.cdf"), "rect from 0 0 to 10 10\nextrude height 5\n").unwrap();
    let other = d.0.join("projects").join("other.cdf");
    let mut a = app(&d, PLATE);
    let work = a.project.recipe().to_vec();
    for new in [false, true] {
        // Esc at the name: nothing is opened, nothing is written, nothing is lost
        match new {
            true => key(&mut a, "F2", None),
            false => a.open_any(&other),
        }
        enter(&mut a);
        assert_eq!(a.asking, Some(("save", String::new())), "{}", a.note);
        esc(&mut a);
        let said = if new { "not saved; no new project; the open project is as it was" } else { "not saved; not opened; the open project is as it was" };
        assert!(a.note == said && a.saving.then.is_none() && a.project.recipe() == work && d.projects() == ["other.cdf"], "{}", a.note);
    }
    // a click elsewhere drops the name too
    a.open_any(&other);
    enter(&mut a);
    click(&mut a, "click", (1200.0, 700.0));
    assert!(a.asking.is_none() && a.saving.then.is_none() && a.note.contains("not opened") && a.project.recipe() == work, "{}", a.note);
    // a name, a file that is there, its question, back to the name, another name
    a.open_any(&other);
    enter(&mut a);
    a.typed_letters("other");
    enter(&mut a);
    assert!(a.saving.replace.is_some() && a.saving.then.is_some(), "{}", a.note);
    esc(&mut a);
    a.typed_letters("mine");
    enter(&mut a);
    assert!(a.note.starts_with("other.cdf opened") && a.note.contains("mine.cdf") && a.saving.then.is_none(), "{}", a.note);
    assert_eq!(d.projects(), ["mine.cdf", "other.cdf"]);
    assert!(std::fs::read_to_string(d.0.join("projects").join("mine.cdf")).unwrap().contains("extrude height 10"));
    // the same for New
    a.script("sketch xy; rect from 20 0 to 30 10").unwrap();
    key(&mut a, "F2", None);
    enter(&mut a);
    assert!(a.asking.is_none() && a.project.nodes.is_empty() && a.note.contains("saved: other"), "{}", a.note);
    a.script(PLATE).unwrap();
    key(&mut a, "F2", None);
    enter(&mut a);
    a.typed_letters("second");
    enter(&mut a);
    assert!(a.project.nodes.is_empty() && d.projects() == ["mine.cdf", "other.cdf", "second.cdf"] && a.note.starts_with("new empty project"), "{}", a.note);
}

#[test]
fn the_question_is_modal_and_whole() {
    let d = Dir::new("modal");
    let other = d.0.join("projects").join("a project with a rather long name so that the line of the list is long.cdf");
    std::fs::write(&other, "rect from 0 0 to 10 10\nextrude height 5\n").unwrap();
    let mut a = app(&d, PLATE);
    let work = a.project.recipe().to_vec();
    // (the mouse rests in the lower right corner: the question does not go there)
    a.moved(1590.0, 890.0);
    a.open_any(&other);
    let p = a.popup.as_ref().unwrap();
    assert!(p.w >= crate::letters::widest(&p.items) + 20.0 && p.x >= 0.0 && p.x + p.w <= 1600.0 && p.y + 3.0 * a.row_h() <= 900.0 && p.y >= a.bar_h() + 100.0, "{} {} {} {}", p.x, p.y, p.w, a.bar_h());
    // the arrows mark another line and turn nothing, other keys do nothing
    let view = a.view.clone();
    key(&mut a, "ArrowDown", None);
    key(&mut a, "ArrowDown", None);
    key(&mut a, "R", None);
    ctrl(&mut a, "Z");
    assert!(a.saving.marked == 2 && a.popup.is_some() && a.view.turn == view.turn && a.project.recipe() == work, "{}", a.note);
    enter(&mut a);
    assert!(a.popup.is_none() && a.note == "not opened; the open project is as it was", "{}", a.note);
    // the mouse marks the line it moves over
    a.open_any(&other);
    let second = line(&a, 1);
    a.moved(second.0, second.1);
    assert_eq!(a.saving.marked, 1);
    // a click elsewhere is "stay": no question stays in the status line
    click(&mut a, "click", (1200.0, 700.0));
    assert!(a.popup.is_none() && a.open_which.is_none() && a.note == "not opened; the open project is as it was" && a.project.recipe() == work, "{}", a.note);
    // and a right click
    a.open_any(&other);
    let first = line(&a, 0);
    click(&mut a, "rclick", first);
    assert!(a.open_which.is_none() && a.note.starts_with("not opened"), "{}", a.note);
}

#[test]
fn a_letter_with_ctrl_is_never_typed() {
    let d = Dir::new("ctrl");
    let mut a = app(&d, "");
    key(&mut a, "F4", None);
    assert!(a.cline.open);
    a.typed_letters("q");
    a.ctrl = true;
    for t in ["z", "\u{1a}", "n", "\u{e}", "a", "o", "y", "c", "v", "Z"] {
        a.typed_letters(t);
    }
    assert_eq!(a.cline.text, "q");
    // AltGr (Ctrl and Alt) gives signs that are no letters of a to z: they pass
    a.typed_letters("@");
    assert_eq!(a.cline.text, "q@");
    a.ctrl = false;
    esc(&mut a);
    esc(&mut a);
    // the field of a name
    a.script(PLATE).unwrap();
    ctrl(&mut a, "S");
    a.typed_letters("bracket");
    a.ctrl = true;
    a.typed_letters("n");
    a.ctrl = false;
    assert_eq!(a.asking, Some(("save", String::from("bracket"))));
}

#[test]
fn undo_in_a_new_project_has_nothing_to_undo() {
    let d = Dir::new("undo");
    let mut a = app(&d, "set model.up_axis y");
    key(&mut a, "F2", None);
    assert!(a.popup.is_none() && a.project.up == 'y', "{}", a.note);
    let view = a.view.turn;
    ctrl(&mut a, "Z");
    assert!(a.note == "! nothing to undo" && a.project.up == 'y' && a.view.turn == view, "{}", a.note);
    // a step is undone, then there is nothing again
    a.script(PLATE).unwrap();
    while a.project.recipe().len() > 1 {
        assert!(a.run("undo"), "{}", a.note);
    }
    assert!(!a.run("undo") && a.note == "! nothing to undo" && a.project.up == 'y', "{}", a.note);
    // a person's own turn of the axis is a step
    assert!(a.run("up axis z") && a.run("undo") && a.project.up == 'y', "{}", a.note);
}

#[test]
fn save_step_proposes_the_project_name_for_a_part_with_a_hole() {
    let d = Dir::new("name");
    let mut a = app(&d, &format!("{PLATE}; negative hole diameter 6 at 20 15 10 normal 0 0 1 depth 12 of Part.1"));
    assert!(a.project.find("Hole D6.1").is_ok(), "{}", a.note);
    assert!(a.run("save file \"bracket one\""), "{}", a.note);
    // the key S, the part active or the hole
    a.mode = Mode::Model;
    key(&mut a, "S", None);
    assert_eq!(a.asking, Some(("step", String::from("bracket one"))), "{}", a.note);
    esc(&mut a);
    let part = a.project.find("Part.1").unwrap();
    let hole = a.project.find("Hole D6.1").unwrap();
    assert_eq!(a.step_name(Some(part)), "bracket one");
    // the hole asked for by itself keeps its own name, a second part takes the project name from both
    assert!(a.step_name(Some(hole)).contains("Hole"), "{}", a.step_name(Some(hole)));
    a.script("part; rect from 60 0 to 70 10; extrude height 5").unwrap();
    assert!(a.step_name(Some(part)).starts_with("Part"), "{}", a.step_name(Some(part)));
}

#[test]
fn every_save_gives_a_sign_and_the_replace_question_covers_no_status() {
    let d = Dir::new("sign");
    let mut a = app(&d, PLATE);
    ctrl(&mut a, "S");
    a.typed_letters("bracket one");
    enter(&mut a);
    for _ in 0..2 {
        a.note = String::from("something else");
        ctrl(&mut a, "S");
        assert_eq!(a.note, "saved: bracket one.cdf");
    }
    a.note.clear();
    assert!(a.run("ui file.save") && a.note == "saved: bracket one.cdf", "{}", a.note);
    a.key(']');
    enter(&mut a);
    assert!(a.saving.replace.is_some() && a.replace_boxes()[0].1 >= a.bar_h() + 100.0);
}

// the middle of the row of the tree
fn row(a: &App, name: &str) -> (f64, f64) {
    let at = a.line_of(a.project.find(name).unwrap()).unwrap();
    (60.0, a.bar_h() + 8.0 + (at as f64 + 1.5) * a.row_h() - a.tree_scroll.1)
}

fn selected(a: &App) -> Vec<String> {
    a.picks.iter().map(|&i| a.project.nodes[i].name.clone()).collect()
}

#[test]
fn a_right_click_on_a_row_opens_the_menu_of_that_row() {
    let d = Dir::new("row");
    let mut a = app(&d, &format!("{PLATE}; negative hole diameter 6 at 20 15 10 normal 0 0 1 depth 12 of Part.1"));
    let part = row(&a, "Part.1");
    click(&mut a, "click", part);
    assert_eq!(selected(&a), ["Part.1"]);
    let hole = row(&a, "Hole D6.1");
    click(&mut a, "rclick", hole);
    assert_eq!(selected(&a), ["Hole D6.1"], "{}", a.note);
    // what the menu does, is done to that row
    let h = a.project.find("Hole D6.1").unwrap();
    let on = a.tools_menu.map(|_| a.tool_buttons());
    let buttons = on.expect("the tools");
    assert!(buttons.contains(&crate::app::right_menu::Button::Hide) && !buttons.contains(&crate::app::right_menu::Button::Apply), "{buttons:?}");
    let more = a.tool_boxes().last().unwrap().1;
    click(&mut a, "click", (more[0] + 5.0, more[1] + 5.0));
    assert!(matches!(a.menu, Some((crate::app::On::Node(n), ..)) if n == h), "{}", a.note);
    esc(&mut a);
    a.menu = None;
    // on a selected row the selection stays, on another that one alone is selected
    a.script("select row \"Part.1\" \"Hole D6.1\"").unwrap();
    click(&mut a, "rclick", part);
    assert_eq!(selected(&a).len(), 2);
    a.tools_menu = None;
    a.script("part; rect from 60 0 to 70 10; extrude height 5; select row \"Part.1\" \"Hole D6.1\"").unwrap();
    let other = row(&a, "Part.2");
    click(&mut a, "rclick", other);
    assert_eq!(selected(&a), ["Part.2"]);
}

#[test]
fn a_right_click_in_the_view_follows_the_same_rule_as_the_tree() {
    let d = Dir::new("view");
    let mut a = app(&d, &format!("{PLATE}; part; rect from 60 0 to 90 30; extrude height 10; part; rect from 120 0 to 150 30; extrude height 10; select off; view corner; view fit"));
    let at = |a: &App, p: [f64; 3]| {
        let q = a.view.at(&p, a.size.0, a.size.1);
        (q[0], q[1])
    };
    a.script("select row \"Part.1\" \"Part.2\"").unwrap();
    let on_first = at(&a, [20.0, 15.0, 10.0]);
    click(&mut a, "rclick", on_first);
    assert_eq!(selected(&a), ["Part.1", "Part.2"], "{}", a.note);
    a.tools_menu = None;
    let on_third = at(&a, [135.0, 15.0, 10.0]);
    click(&mut a, "rclick", on_third);
    assert_eq!(selected(&a), ["Part.3"], "{}", a.note);
}

#[test]
fn the_window_names_the_saved_file_without_its_path() {
    let d = Dir::new("short");
    let mut a = app(&d, PLATE);
    let short = |a: &App, name: &str| assert!(a.note.contains(&format!("saved: {name}")) && !a.note.contains('/') && !a.note.contains('\\'), "{}", a.note);
    // Save as, Ctrl+S, the button
    ctrl(&mut a, "S");
    a.typed_letters("brick");
    enter(&mut a);
    short(&a, "brick.cdf");
    ctrl(&mut a, "S");
    short(&a, "brick.cdf");
    a.key(']');
    enter(&mut a);
    enter(&mut a);
    short(&a, "brick.cdf");
    assert!(a.note.ends_with(crate::saving::REPLACED), "{}", a.note);
    // Save STEP and Save part, twice (the second time over the file), and Save STL
    for (letter, name) in [('s', "brick.step"), ('{', "brick.cadaster-part")] {
        for again in [false, true] {
            a.key(letter);
            if letter == '{' {
                a.typed_letters("brick");
            }
            enter(&mut a);
            // (Save part asks no question before it replaces)
            if again && letter == 's' {
                enter(&mut a);
                assert_eq!(a.note.matches("replaced").count(), 1, "{}", a.note);
            }
            short(&a, name);
        }
    }
    let part = a.project.find("Part.1").unwrap();
    a.menu_do(crate::app::On::Node(part), crate::menus::STL);
    short(&a, "Part_1.stl");
    // a typed command keeps the whole path
    let out = d.0.join("elsewhere.cdf");
    assert!(a.run(&format!("save file \"{}\"", out.display())) && a.note.contains(&out.display().to_string()), "{}", a.note);
    a.script(&format!("stepall file {}", d.0.join("t.step").display())).unwrap();
    assert!(a.note.contains(&d.0.join("t.step").display().to_string()), "{}", a.note);
    // in a show the viewer sees names alone
    assert!(a.run("save file brick"), "{}", a.note);
    a.show_short();
    assert!(a.note.starts_with("saved: brick.cdf") && !a.note.contains('/') && !a.note.contains("formula"), "{}", a.note);
}
