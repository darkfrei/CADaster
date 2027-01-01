// Saving as a person expects it, and the small things of the view that came with it.
use crate::app::{App, Mode, Tool};
use crate::saving::{SaveNow, REPLACED};
use crate::settings::Settings;
use std::path::PathBuf;

/// a folder of the test's own, and names of its own in the folders of the program (projects, exports, examples), which all
/// tests share: what was written there goes with it
struct Own {
    dir: PathBuf,
    name: String,
}

impl Own {
    fn new(name: &str) -> Own {
        let name = format!("sav{}{name}", std::process::id());
        let dir = std::env::temp_dir().join(format!("cadaster-{name}"));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Own { dir, name }
    }

    fn in_program(&self, folder: &str, ending: &str) -> PathBuf {
        let dir = crate::places::named(&App::new(Settings::defaults()).folder(), folder);
        std::fs::create_dir_all(&dir).unwrap();
        dir.join(format!("{}{ending}", self.name))
    }
}

impl Drop for Own {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
        for folder in ["projects", "exports", "examples"] {
            for ending in [".cdf", ".step", ".txt", "-lid.cdf"] {
                let _ = std::fs::remove_file(self.in_program(folder, ending));
            }
        }
    }
}

const PLATE: &str = "rect from 0 0 to 60 40; extrude height 6";

fn app(script: &str) -> App {
    let mut a = App::new(Settings::defaults());
    a.script("size 1600 900").unwrap();
    a.script(script).unwrap();
    a
}

/// a program whose working project is kept in the test's folder
fn started(own: &Own) -> App {
    let mut a = app("");
    a.open_home(own.dir.join("project.cadaster"));
    a
}

fn typed(a: &mut App, name: &str) {
    a.text(name);
    a.key('\n');
}

/// Ctrl+S as the window hands a pressed key on
fn ctrl_s(a: &mut App) {
    a.ctrl = true;
    assert!(a.window_key("S", None, false));
    a.ctrl = false;
}

#[test]
fn unsaved_work_is_what_was_done_since_the_last_save() {
    let own = Own::new("unsaved");
    let mut a = app("");
    assert!(!a.has_unsaved_work() && !a.window_title().ends_with('*'), "{}", a.window_title());
    a.key('k');
    assert!(!a.has_unsaved_work(), "a new project");
    a.script(PLATE).unwrap();
    assert!(a.has_unsaved_work() && a.window_title().ends_with("new project *"), "{}", a.window_title());
    assert!(a.run(&format!("save file {}", own.name)), "{}", a.note);
    assert!(!a.has_unsaved_work() && a.window_title().ends_with(&format!(" - {}", own.name)) && a.head_name() == own.name, "{}", a.window_title());
    // choosing is no work
    a.script("select row Part.1; activate row Part.1").unwrap();
    assert!(!a.has_unsaved_work(), "{:?}", a.project.recipe());
    a.script("rect from 80 0 to 90 10").unwrap();
    assert!(a.has_unsaved_work() && a.head_name().ends_with(" *") && a.window_title().ends_with(" *"));
    // and back to what was saved
    while a.has_unsaved_work() {
        assert!(a.run("undo"), "never back to what was saved: {:?}", a.project.recipe());
    }
    assert!(a.run("undo") && a.has_unsaved_work(), "{}", a.note);
}

#[test]
fn ctrl_s_saves_the_project_and_asks_when_it_has_no_file() {
    let own = Own::new("ctrls");
    let mut a = app(PLATE);
    ctrl_s(&mut a);
    assert_eq!(a.asking, Some(("save", String::new())), "{}", a.note);
    typed(&mut a, &own.name);
    let file = own.in_program("projects", ".cdf");
    assert!(file.is_file() && a.note.contains(&own.name), "{}", a.note);
    a.script("rect from 80 0 to 90 10; extrude height 3").unwrap();
    ctrl_s(&mut a);
    assert!(a.asking.is_none() && !a.has_unsaved_work() && a.note == format!("saved: {}.cdf", own.name), "{}", a.note);
    assert!(std::fs::read_to_string(&file).unwrap().contains("90"));
    // S alone stays Save STEP (it asks for the name), Ctrl+Z stays undo
    assert!(a.window_key("S", None, false) && matches!(a.asking, Some(("step", _))), "{}", a.note);
    a.key('\x1b');
    a.ctrl = true;
    assert!(a.window_key("Z", None, false) && a.has_unsaved_work(), "{}", a.note);
    a.ctrl = false;
    assert_eq!(a.save_project(), SaveNow::Saved);
}

#[test]
fn the_button_save_is_in_both_sets() {
    let own = Own::new("button");
    let mut a = app(PLATE);
    assert!(a.run(&format!("save file \"{}\"", own.dir.join("a.cdf").display())), "{}", a.note);
    a.script("rect from 80 0 to 90 10; extrude height 3").unwrap();
    assert!(a.run("ui file.save") && !a.has_unsaved_work(), "{}", a.note);
    for set in ["default", "direct"] {
        assert!(a.run(&format!("ribbon set {set}")), "{}", a.note);
        a.run("ribbon list");
        assert!(a.note.lines().any(|l| l.contains("File") && l.trim_end().split('|').any(|w| w.trim() == "Save" || w.trim().starts_with("Save ("))), "{set}: {}", a.note);
    }
}

#[test]
fn a_file_that_is_there_is_replaced_only_after_a_question() {
    let own = Own::new("replace");
    let mut a = app(PLATE);
    let file = own.in_program("projects", ".cdf");
    std::fs::write(&file, "another").unwrap();
    a.key(']');
    typed(&mut a, &own.name);
    assert!(a.saving.replace.is_some() && a.note.contains(".cdf") && std::fs::read_to_string(&file).unwrap() == "another", "{}", a.note);
    // Esc: the name stands there again
    a.key('\x1b');
    assert!(a.saving.replace.is_none() && a.asking == Some(("save", own.name.clone())) && a.saving.fresh);
    a.key('\n');
    a.key('\n');
    assert!(a.note.ends_with(REPLACED) && std::fs::read_to_string(&file).unwrap() != "another", "{}", a.note);
    // Save as holds the name; Backspace takes one letter, a typed letter takes the place of the whole
    a.key(']');
    assert_eq!(a.asking, Some(("save", own.name.clone())));
    a.key('\x08');
    assert_eq!(a.asking.as_ref().unwrap().1, own.name[..own.name.len() - 1]);
    a.key('\x1b');
    a.key(']');
    a.text("lid");
    assert_eq!(a.asking.as_ref().unwrap().1, "lid");
    a.key('\x1b');
    // the buttons of the box
    a.key(']');
    a.key('\n');
    let [_, yes, no] = a.replace_boxes();
    a.script(&format!("click {} {}", no.0 + 3.0, no.1 + 3.0)).unwrap();
    assert!(a.saving.replace.is_none() && a.asking.is_some(), "{}", a.note);
    a.key('\n');
    a.script(&format!("click {} {}", yes.0 + 3.0, yes.1 + 3.0)).unwrap();
    assert!(a.note.ends_with(REPLACED), "{}", a.note);
    // by command: no question, and the answer says it
    assert!(a.run(&format!("save file {}", own.name)) && a.saving.replace.is_none() && a.note.ends_with(REPLACED), "{}", a.note);
    assert!(a.run(&format!("save file {}-lid", own.name)) && !a.note.contains("replaced"), "{}", a.note);
}

#[test]
fn save_step_proposes_a_name_and_asks_before_it_replaces() {
    let own = Own::new("step");
    let mut a = app(PLATE);
    assert!(a.run(&format!("rename row Part.1 to {}", own.name)), "{}", a.note);
    let row = a.project.nodes.iter().position(|n| n.name.starts_with(&own.name)).unwrap();
    let proposed = crate::app::plain_file_name(&a.project.nodes[row].name);
    let (step, lines) = (own.in_program("exports", "").with_file_name(format!("{proposed}.step")), own.in_program("exports", "").with_file_name(format!("{proposed}.txt")));
    let _ = (std::fs::remove_file(&step), std::fs::remove_file(&lines));
    a.key('s');
    assert_eq!(a.asking, Some(("step", proposed.clone())));
    a.key('\n');
    assert!(step.is_file() && lines.is_file() && a.note.starts_with(&format!("saved: {proposed}.step")), "{}", a.note);
    a.key('s');
    a.key('\n');
    assert!(a.saving.replace.is_some() && a.note.contains(".step"), "{}", a.note);
    a.key('\n');
    assert!(a.note.ends_with(REPLACED), "{}", a.note);
    let _ = (std::fs::remove_file(&step), std::fs::remove_file(&lines));
    // a project with a name and one part: the name of the project is proposed
    assert!(a.run(&format!("save file {}", own.name)), "{}", a.note);
    a.key('s');
    assert_eq!(a.asking, Some(("step", own.name.clone())));
    a.key('\x1b');
    // the whole project, from the menu of the tree
    a.save_step_of(None);
    a.key('\n');
    let all = own.in_program("exports", ".step");
    assert!(all.is_file() && a.note.contains(".step"), "{}", a.note);
    // by command nothing is asked
    a.script(&format!("stepall file {}", all.display())).unwrap();
    assert!(a.saving.replace.is_none() && a.note.ends_with(REPLACED), "{}", a.note);
}

#[test]
fn what_the_project_is_saved_as_is_there_after_a_restart() {
    let own = Own::new("restart");
    let file = own.dir.join("cover.cdf");
    let mut a = started(&own);
    a.script(PLATE).unwrap();
    assert!(a.run(&format!("save file \"{}\"", file.display())), "{}", a.note);
    let b = started(&own);
    assert!(!b.has_unsaved_work() && b.project_name.as_deref() == Some("cover") && b.saving.kept.file.as_deref() == Some(file.as_path()), "{:?} {}", b.saving.kept, b.note);
    a.script("rect from 80 0 to 90 10; extrude height 3").unwrap();
    let mut b = started(&own);
    assert!(b.has_unsaved_work() && b.saving.kept.file.is_some(), "{:?} {}", b.saving.kept, b.note);
    assert_eq!(b.save_project(), SaveNow::Saved);
    // a working project that is not the one the note was written with takes no name from it
    let home = own.dir.join("project.cadaster");
    let text = std::fs::read_to_string(&home).unwrap();
    std::fs::write(&home, text + "-- more\n").unwrap();
    let c = started(&own);
    assert!(c.saving.kept.file.is_none() && c.project_name.is_none(), "{:?}", c.saving.kept);
}

#[test]
fn an_opened_file_is_the_one_save_writes_but_an_example_is_not() {
    let own = Own::new("open");
    let mut a = app(PLATE);
    let out = own.dir.join("elsewhere.cdf");
    assert!(a.run(&format!("save file \"{}\"", out.display())), "{}", a.note);
    std::fs::copy(&out, own.in_program("examples", ".cdf")).unwrap();
    a.key('k');
    assert!(!a.has_unsaved_work() && a.saving.kept == Default::default() && a.project_name.is_none());
    assert!(a.run(&format!("open file \"{}\"", out.display())), "{}", a.note);
    assert!(!a.has_unsaved_work() && a.saving.kept.file.as_deref() == Some(out.as_path()), "{:?} {}", a.saving.kept, a.note);
    a.key('k');
    assert!(a.run(&format!("open file {}", own.name)), "{}", a.note);
    assert!(!a.has_unsaved_work() && a.saving.kept.file.is_none() && a.project_name.as_deref() == Some(own.name.as_str()), "{:?}", a.saving.kept);
    assert_eq!(a.save_project(), SaveNow::Asking);
    assert_eq!(a.asking, Some(("save", own.name.clone())));
}

#[test]
fn every_key_that_changes_the_view_asks_for_a_new_picture() {
    let own = Own::new("keys");
    let file = own.dir.join("picture.ppm");
    // the picture as it would be drawn now
    let picture = |a: &mut App| {
        a.script(&format!("shot {}", file.display())).unwrap();
        std::fs::read(&file).unwrap()
    };
    let mut a = app(PLATE);
    for name in ["ArrowLeft", "ArrowRight", "ArrowUp", "ArrowDown"] {
        let before = picture(&mut a);
        assert!(a.window_key(name, None, false), "{name}: not drawn anew");
        assert!(picture(&mut a) != before, "{name}: the same picture");
        // held down it goes on turning
        let before = a.view.turn;
        assert!(a.window_key(name, None, true) && a.view.turn != before, "{name} held");
    }
    // every key of the table: where it changes the view, the window is drawn anew
    let keys: Vec<(&str, String)> = Settings::all().filter(|s| s.0.starts_with("keys.")).map(|s| (s.0, a.set.s(s.0).to_string())).collect();
    let mut changed = vec![];
    for (action, key) in keys {
        a.key('\x1b');
        a.key('\x1b');
        a.script("view corner; view fit; wheel 3; rdrag 800 400 850 430; mdrag 800 400 870 450").unwrap();
        let was = (a.view.turn, a.view.middle, a.view.zoom);
        let drawn = a.window_key(&key, None, false);
        if (a.view.turn, a.view.middle, a.view.zoom) != was {
            assert!(drawn, "{action} {key}");
            changed.push(action);
        }
    }
    for k in ["keys.view_front", "keys.view_corner", "keys.view_fit"] {
        assert!(changed.contains(&k), "{k} did not change the view: {changed:?}");
    }
}

// where a point of space is on the screen
fn on_screen(a: &App, p: [f64; 3]) -> (f64, f64) {
    let q = a.view.at(&p, a.size.0, a.size.1);
    (q[0], q[1])
}

#[test]
fn what_measure_drew_goes_with_the_tool_and_the_panel() {
    let mut a = app(PLATE);
    let measure = "measure distance point 0 0 0 point 60 0 0";
    for leave in ["esc", "another tool", "panel"] {
        match leave {
            "panel" => {
                a.script("ui tool.distance").unwrap();
            }
            _ => a.key('m'),
        }
        assert!(a.run(measure) && a.measured.is_some(), "{}", a.note);
        a.key(if leave == "another tool" { 'v' } else { '\x1b' });
        assert!(a.measured.is_none(), "{leave}: still drawn, {} {:?}", a.note, a.tool);
    }
    assert_eq!(a.tool, Tool::Select);
    // a command alone keeps drawing it
    assert!(a.run(measure) && a.measured.is_some(), "{}", a.note);
}

#[test]
fn the_mark_under_the_mouse_goes_when_the_model_changes() {
    let mut a = app(PLATE);
    a.script("view corner; view fit").unwrap();
    let (x, y) = on_screen(&a, [30.0, 40.0, 6.0]);
    a.script(&format!("move {x} {y}")).unwrap();
    assert!(a.hover_edge.is_some() && a.hover_edge_words().is_some(), "{:?}", a.hover);
    assert!(a.run("chamfer size 1 near 30 40 6"), "{}", a.note);
    assert!(a.hover_edge.is_none() && a.hover.is_none());
}

#[test]
fn a_used_sketch_is_not_drawn_over_the_body() {
    let mut a = app("set sketch.hide_after_pull on; rect from 0 0 to 60 40");
    let sketch = a.project.open;
    assert!(a.sketch_lines().iter().any(|l| l.0 == sketch));
    a.script("extrude height 6").unwrap();
    assert!(a.project.sketch_used(sketch), "{}", a.note);
    a.mode = Mode::Model;
    a.script("select off").unwrap();
    assert!(a.sketch_lines().iter().all(|l| l.0 != sketch) && !a.open_sketch_seen());
    // drawn in again: seen
    a.mode = Mode::Sketch;
    assert!(a.open_sketch_seen());
    a.mode = Mode::Model;
    // chosen in the tree: seen
    a.script("select row Sketch.1").unwrap();
    assert!(a.sketch_lines().iter().any(|l| l.0 == sketch), "{}", a.note);
    a.script("select off").unwrap();
    // `make` (parts of their own) uses the sketch too
    let mut b = app("set sketch.hide_after_pull on; rect from 0 0 to 60 40; make height 6");
    assert!(b.project.sketch_used(b.project.open), "{}", b.note);
    b.look_at_bodies();
    assert!(b.sketch_lines().is_empty(), "{}", b.note);
    // a copy of the sketch is a new one that nothing was pulled from: drawn
    assert!(a.run("copy row Sketch.1"), "{}", a.note);
    let copy = a.project.nodes.len() - 1;
    assert!(a.project.is_sketch(copy) && !a.project.sketch_used(copy), "{}", a.note);
    assert!(a.run("undo"), "{}", a.note);
    // `show row` draws it again, undo takes that back and then the use
    assert!(a.run("show row Sketch.1") && !a.project.sketch_used(sketch), "{}", a.note);
    assert!(a.run("undo") && a.project.sketch_used(sketch), "{}", a.note);
    assert!(a.run("undo") && !a.project.sketch_used(sketch), "{}", a.note);
}

#[test]
fn a_sketch_begun_on_a_face_turns_the_view_to_it() {
    let straight = |a: &App| {
        let n = a.sketch_frame().n;
        (0..3).all(|k| (a.view.turn[2][k] - n[k]).abs() < 1e-9)
    };
    let seen = |a: &mut App| {
        // on the bodies, with the tool Select, as after a pull in the window
        a.look_at_bodies();
        a.script("view corner; view fit").unwrap();
        on_screen(a, [30.0, 20.0, 6.0])
    };
    // the double click
    let mut a = app(PLATE);
    let (x, y) = seen(&mut a);
    a.script(&format!("move {x} {y}")).unwrap();
    a.double(x, y);
    assert!(a.mode == Mode::Sketch && straight(&a), "{} {:?}", a.note, a.view.turn);
    assert!((a.view.middle[0] - 30.0).abs() < 1e-6 && (a.view.middle[1] - 20.0).abs() < 1e-6, "{:?}", a.view.middle);
    // in the window it glides there: the key O on a picked face
    let mut a = app(PLATE);
    let (x, y) = seen(&mut a);
    a.script(&format!("anim window on; click {x} {y}")).unwrap();
    let was = a.glide_ends();
    a.sketch_on_face();
    let goal = a.view.turn;
    a.glide_from(was.clone(), false);
    assert!(a.view.turn == was.turn && goal != was.turn, "{}", a.note);
    // the tool New sketch: a face that adds, and a face that makes parts of its own
    for how in ["0", "2"] {
        let mut a = app(PLATE);
        let (x, y) = seen(&mut a);
        a.script(&format!("click {x} {y}; ui sketch.new")).unwrap();
        a.form_set(1, how);
        a.script("key enter").unwrap();
        assert!(a.mode == Mode::Sketch && straight(&a), "{how}: {} {:?}", a.note, a.view.turn);
    }
}
