//! The panel Parameters of a code as a form: it comes by itself, its rows say what the code says, a switch, the mark and the way back,
//! and after work by hand the question before the run.
use super::{described, Laid};
use crate::app::App;
use crate::code::held;
use crate::plates::Area;
use crate::settings::Settings;
use std::path::PathBuf;

const CODE: &str = "params.long = 60   -- along X, mm -- the long side\nparams.wide = params.long / 6\nparams.lid = false  -- a plate on top\nparams.word = \"a -- b\" -- no comment inside quotes\nparams.bare = 5\nassert(params.long < 500, 'too long for the printer')\nsketch:rect { from = {0, 0}, to = {params.long, params.wide} }\nbody:extrude { height = params.lid and 10 or 5, name = 'Bar' }\nprint('first')\nprint('long side', params.long)\n";

fn folder(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("cadaster-form-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn opened(name: &str, text: &str) -> (App, PathBuf) {
    let d = folder(name);
    let file = d.join("bar.cdc");
    std::fs::write(&file, text).unwrap();
    let mut a = App::new(Settings::defaults());
    a.sized(1400, 900);
    a.open_any(&file);
    (a, d)
}

fn volume(a: &App, cube: f64) -> bool {
    a.project.list().contains(&format!("{cube:.3}"))
}

fn laid(a: &App) -> Laid {
    a.params_laid().expect("the form is open")
}

fn click(a: &mut App, b: Area) {
    let (x, y) = (b.0 + b.2 / 2.0, b.1 + b.3 / 2.0);
    a.moved(x, y);
    a.press(x, y, "left");
    a.release("left");
    let _ = a.frame();
}

fn field(a: &App, name: &str) -> Area {
    laid(a).rows.iter().find(|r| r.p.name == name).unwrap().field
}

fn back(a: &App, name: &str) -> Option<Area> {
    laid(a).rows.iter().find(|r| r.p.name == name).unwrap().back
}

fn press(a: &mut App, name: &str) {
    let b = field(a, name);
    click(a, b);
}

fn typed(a: &mut App, name: &str, text: &str) {
    press(a, name);
    text.chars().for_each(|c| a.key(c));
    a.key('\n');
}

#[test]
fn the_form_comes_with_a_code_that_has_parameters() {
    let (a, d) = opened("comes", CODE);
    assert!(a.params_of_code() && a.code_box().is_none(), "{}", a.note);
    assert!(a.note.contains("bar.cdc: 2 commands"), "{}", a.note);
    // none: the panel Code as before
    let (a, d2) = opened("none", "sketch:rect { from = {0, 0}, to = {10, 10} }\nbody:extrude { height = 5 }\n");
    assert!(!a.params_shown() && a.code_box().is_some(), "{}", a.note);
    // the setting, and a script of --run
    for (word, shows_form, shows_code) in [("parameters", true, false), ("code", false, true), ("both", true, true)] {
        let mut a = App::new(Settings::defaults());
        a.sized(1400, 900);
        a.set.put_quiet("code.open_shows", word);
        a.open_any(&d.join("bar.cdc"));
        assert_eq!((a.params_shown(), a.code_box().is_some()), (shows_form, shows_code), "{word}");
    }
    let mut a = App::new(Settings::defaults());
    a.scripts_stop = true;
    a.code_given(&d.join("bar.cdc")).unwrap();
    assert!(!a.params_shown() && held(&a.code).ui.open);
    // a code with an error is looked at in the panel Code
    let (a, d3) = opened("error", "params.long = 1\nsketch:rect { from = {0, 0}, to = {params.long, five} }\n");
    assert!(!a.params_shown() && a.code_box().is_some(), "{}", a.note);
    for d in [d, d2, d3] {
        let _ = std::fs::remove_dir_all(d);
    }
}

#[test]
fn a_row_says_the_comment_of_its_line() {
    let of = |text: &str, name: &str| described(text, name);
    let s = |a: &str, b: &str| (a.to_string(), b.to_string());
    assert_eq!(of(CODE, "long"), s("along X, mm -- the long side", ""));
    assert_eq!(of(CODE, "wide"), s("", "params.long / 6"));
    assert_eq!(of(CODE, "word"), s("no comment inside quotes", ""));
    assert_eq!(of(CODE, "bare"), s("", ""));
    assert_eq!(of("-- params.a = 9 -- not this\nif params.a == 2 then end\nparams.a = -2 --[[ the a ]]", "a"), s("the a", ""));
    assert_eq!(of("params = {\n  wall = 2, -- thick\n  lid = true, -- with a lid\n  deep = 4 * 2 }\n", "lid"), s("with a lid", ""));
    assert_eq!(of("params = {\n  wall = 2, -- thick\n  deep = 4 * 2 }\n", "deep"), s("", "4 * 2"));
    let (a, d) = opened("rows", CODE);
    let rows = laid(&a).rows;
    assert_eq!(rows.iter().map(|r| r.p.name.as_str()).collect::<Vec<_>>(), ["long", "wide", "lid", "word", "bare"]);
    assert_eq!((rows[0].p.about.as_str(), rows[1].p.formula.as_str()), ("along X, mm -- the long side", "params.long / 6"));
    // (a row without words is lower)
    assert!(rows[4].tall < rows[0].tall);
    // the tip of a row, and one more picture when the mouse has left it
    let mut a = a;
    let top = laid(&a).rows[0].top;
    a.moved(laid(&a).x + 20.0, top + 30.0);
    let _ = a.frame();
    assert!(a.moved(200.0, 500.0));
    // the output: what was printed last
    assert_eq!(laid(&a).out, ["long side    60"]);
    let _ = std::fs::remove_dir_all(d);
}

#[test]
fn a_switch_a_field_the_mark_and_the_way_back() {
    let (mut a, d) = opened("switch", CODE);
    let _ = a.frame();
    assert!(volume(&a, 3000.0) && back(&a, "lid").is_none());
    // one click on the switch changes it and runs the code; the panel stays
    press(&mut a, "lid");
    assert!(volume(&a, 6000.0) && a.params_of_code() && a.code_box().is_none(), "{}", a.note);
    assert!(back(&a, "lid").is_some() && back(&a, "long").is_none());
    typed(&mut a, "long", "120");
    assert!(volume(&a, 24000.0) && back(&a, "long").is_some() && held(&a.code).form.edit.is_none(), "{}", a.note);
    // (the formula follows: it is changed, not marked)
    assert!(back(&a, "wide").is_none());
    assert_eq!(a.params_table()[1], ["wide", "20", "20"].map(String::from));
    // a text keeps its quotes in the command
    typed(&mut a, "word", "M8 x");
    assert_eq!(a.params_table()[3][1], "\"M8 x\"", "{}", a.note);
    // not a number, and a value the code refuses: the project and the table stay, the field keeps what was typed
    typed(&mut a, "long", "abc");
    assert!(a.note.contains("long is a number") && volume(&a, 24000.0), "{}", a.note);
    a.key('\x1b');
    typed(&mut a, "long", "900");
    assert!(a.note.contains("too long") && volume(&a, 24000.0) && a.params_table()[0][1] == "120", "{}", a.note);
    assert!(laid(&a).wrong && laid(&a).out.concat().contains("too long"));
    assert!(held(&a.code).given.iter().any(|g| g.0 == "long" && g.1.to_string() == "120"));
    a.key('\x1b');
    // one back by its button, then all
    let b = back(&a, "long").unwrap();
    click(&mut a, b);
    assert!(volume(&a, 6000.0) && back(&a, "long").is_none() && back(&a, "lid").is_some(), "{}", a.note);
    let b = laid(&a).reset;
    click(&mut a, b);
    assert!(volume(&a, 3000.0) && laid(&a).rows.iter().all(|r| r.back.is_none()), "{}", a.note);
    assert!(a.run("param:reset {}") && a.note.contains("nothing to put back"), "{}", a.note);
    assert!(!a.run("param:reset { parameter = \"lnog\" }") && a.note.contains("is it long?"), "{}", a.note);
    // typed and not entered, then a click into the view: the field keeps it
    press(&mut a, "long");
    "99".chars().for_each(|c| a.key(c));
    a.moved(300.0, 700.0);
    a.press(300.0, 700.0, "left");
    a.release("left");
    assert!(held(&a.code).form.edit.as_ref().unwrap().1 == "99" && volume(&a, 3000.0), "{}", a.note);
    a.key('\x1b');
    // Tab enters and goes on; a switch is no field
    press(&mut a, "long");
    "70".chars().for_each(|c| a.key(c));
    a.key('\t');
    assert!(a.params_table()[0][1] == "70" && held(&a.code).form.edit.as_ref().unwrap().0 == "wide", "{}", a.note);
    a.key('\x1b');
    assert!(a.params_shown());
    a.key('\x1b');
    assert!(!a.params_shown());
    let _ = std::fs::remove_dir_all(d);
}

#[test]
fn after_work_by_hand_it_lists_and_asks_before_it_runs() {
    let (mut a, d) = opened("hand", CODE);
    let _ = a.frame();
    assert!(laid(&a).note.is_empty());
    assert!(a.run("rename row \"Bar.1\" to \"Mine\""), "{}", a.note);
    let l = laid(&a);
    assert_eq!(l.rows.len(), 5);
    assert!(l.note.concat().contains("Worked on by hand") && !l.asking, "{:?}", l.note);
    // the switch: the first click asks, the second runs
    press(&mut a, "lid");
    assert!(a.note.contains("Say it once more") && a.project.list().contains("Mine") && laid(&a).asking, "{}", a.note);
    press(&mut a, "lid");
    assert!(volume(&a, 6000.0) && !a.project.list().contains("Mine") && laid(&a).note.is_empty() && a.params_of_code(), "{}", a.note);
    // a field, by Enter twice; the typed value stays in it meanwhile
    a.run("rename row \"Bar.1\" to \"Mine\"");
    typed(&mut a, "long", "80");
    assert!(a.project.list().contains("Mine") && held(&a.code).form.edit.as_ref().unwrap().1 == "80", "{}", a.note);
    // more work by hand in between: it asks again
    a.run("rename row \"Mine\" to \"Still mine\"");
    a.key('\n');
    assert!(a.project.list().contains("Still mine"), "{}", a.note);
    a.key('\n');
    assert!(!a.project.list().contains("Still mine") && a.params_table()[0][1] == "80", "{}", a.note);
    // the same for the command that puts back
    a.run("rename row \"Bar.1\" to \"Mine\"");
    assert!(!a.run("param:reset {}") && a.project.list().contains("Mine"), "{}", a.note);
    assert!(a.run("param:reset {}") && !a.project.list().contains("Mine") && a.params_table()[0][1] == "60", "{}", a.note);
    // a script of --run is refused as before, without a question
    a.run("rename row \"Bar.1\" to \"Mine\"");
    a.scripts_stop = true;
    assert!(!a.run("param:set { long = 90 }") && !a.run("param:set { long = 90 }") && a.project.list().contains("Mine"), "{}", a.note);
    a.scripts_stop = false;
    // an empty project is not that of the code
    a.key('k');
    assert!(a.note.contains("new empty project") && a.code_form().is_none(), "{}", a.note);
    let _ = std::fs::remove_dir_all(d);
}

#[test]
fn another_project_takes_the_form_away_and_the_file_is_watched() {
    let (mut a, d) = opened("other", CODE);
    let file = d.join("bar.cdc");
    // the panel Code is closed, the file is looked at all the same
    std::fs::write(&file, CODE.replace("or 5,", "or 7,")).unwrap();
    let later = std::fs::metadata(&file).unwrap().modified().unwrap() + std::time::Duration::from_secs(2);
    std::fs::File::options().write(true).open(&file).unwrap().set_modified(later).unwrap();
    let now = std::time::Instant::now();
    crate::code_files::wake(&mut a, now);
    assert!(crate::code_files::wake(&mut a, now).0 && volume(&a, 4200.0) && a.params_of_code() && a.code_box().is_none(), "{}", a.note);
    std::fs::write(d.join("other.cdf"), "sketch:rect { from = {0, 0}, to = {3, 3} }\nbody:extrude { height = 3 }\n").unwrap();
    // added to the project of the code it is work by hand like any other; in its place the form goes
    a.open_beside(&d.join("other.cdf"), "other.cdf");
    assert!(a.code_form().is_some() && !a.code_untouched(), "{}", a.note);
    a.open_in_place(&d.join("other.cdf"), "other.cdf");
    assert!(a.code_form().is_none() && !a.params_shown(), "{}", a.note);
    let _ = std::fs::remove_dir_all(d);
}

#[test]
fn the_generator_of_the_tracks() {
    let file = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/generators/tracks/tracks.cdc");
    let text = std::fs::read_to_string(&file).unwrap();
    let mut a = App::new(Settings::defaults());
    a.sized(1400, 900);
    a.open_any(&file);
    let form = a.code_form().expect("a form");
    assert!(a.params_of_code() && form.len() == 11, "{}", a.note);
    for p in &form {
        let line = text.lines().find(|l| l.starts_with(&format!("params.{} ", p.name))).unwrap();
        assert!(!p.about.is_empty() && line.ends_with(&p.about), "{}: {}", p.name, p.about);
    }
    assert!(laid(&a).out.concat().starts_with("distance between the axles: "), "{:?}", laid(&a).out);
    // in a low window not all rows fit: the wheel brings the others
    a.sized(1000, 600);
    let (first, shown) = (laid(&a).top, laid(&a).rows.len());
    assert!(first == 0 && shown < 11 && laid(&a).y + laid(&a).tall <= 600.0, "{shown}");
    a.moved(laid(&a).x + 40.0, laid(&a).y + 80.0);
    for _ in 0..20 {
        a.wheel(-1.0);
    }
    assert!(laid(&a).rows.last().unwrap().p.name == "hub_past");
}
