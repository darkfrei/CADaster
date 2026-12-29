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
    a.script("ui file.new").unwrap();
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

// (a short comment, one of two lines, one of more than three, none at all, a formula, a switch; twice, so that not all fit a low window)
fn uneven() -> String {
    let long = "this comment is so long that three lines of the narrow panel cannot hold it, and it goes on about the wall, the floor, the lid and everything else that there is to say about them";
    let mut t = String::new();
    for k in ["a", "b"] {
        t += &format!("params.{k}short = 1 -- mm\nparams.{k}two = 2 -- the second one has a comment that needs two lines\nparams.{k}long = 3 -- {long}\nparams.{k}bare = 4\nparams.{k}made = params.{k}two * 2\nparams.{k}on = true -- a switch with a comment of more than one line of letters\n");
    }
    t + "sketch:rect { from = {0, 0}, to = {10, 10} }\nbody:extrude { height = 5 }\n"
}

// every row that is shown: under the one before it, inside the panel, its words inside its height; a click on its field
// takes it, the tip over its last line is its own
fn rows_are_hit(a: &mut App) {
    let l = laid(a);
    let names: Vec<String> = l.rows.iter().map(|r| r.p.name.clone()).collect();
    assert!(l.y + l.tall <= a.size.1 as f64, "{} {} {}", l.y, l.tall, a.size.1);
    for w in l.rows.windows(2) {
        assert!((w[0].top + w[0].tall - w[1].top).abs() < 1e-9);
    }
    assert!(l.rows.last().unwrap().top + l.rows.last().unwrap().tall <= l.reset.1);
    for name in names {
        let l = laid(a);
        let r = l.rows.iter().find(|r| r.p.name == name).unwrap();
        assert!(r.about.len() <= 3 && r.tall >= gn!(panel.field_row) + r.about.len() as f64 * 16.0, "{name}");
        assert!(r.about.iter().all(|t| crate::letters::wide(t) <= gn!(panel.width) - 22.0 + 0.5), "{name}: {:?}", r.about);
        let tip = a.params_tip_text(&l, l.x + 20.0, r.top + r.tall - 6.0).unwrap();
        assert!(tip == name || tip.starts_with(&format!("{name}: ")) || tip.starts_with(&format!("{name}\n")), "{name}: {tip}");
        if r.about.last().is_some_and(|t| t.ends_with("...")) {
            assert!(tip.contains("say about them"), "{tip}");
        }
        // (a switch, and a list without a text of one's own, are not typed into)
        if super::is_flag(&r.p) || !r.p.rule.choices.is_empty() && !r.p.rule.other {
            continue;
        }
        press(a, &name);
        assert_eq!(held(&a.code).form.edit.as_ref().map(|e| e.0.clone()), Some(name));
        a.key('\x1b');
    }
}

#[test]
fn rows_of_different_heights() {
    let (mut a, d) = opened("uneven", &uneven());
    a.sized(1400, 2000);
    let l = laid(&a);
    let lines: Vec<usize> = l.rows.iter().map(|r| r.about.len()).collect();
    assert_eq!((l.rows.len(), &lines[..4]), (12, &[1, 2, 3, 0][..]), "{lines:?}");
    assert!(l.rows[2].about[2].ends_with("..."), "{:?}", l.rows[2].about);
    // (broken between words: the lines are the comment)
    assert_eq!(l.rows[1].about.join(" "), l.rows[1].p.about);
    rows_are_hit(&mut a);
    // a low window: every place of the wheel
    a.sized(1400, 620);
    let _ = a.frame();
    let mut seen = vec![];
    for _ in 0..13 {
        assert!(laid(&a).rows.len() < 12);
        rows_are_hit(&mut a);
        seen.extend(laid(&a).rows.iter().map(|r| r.p.name.clone()));
        a.moved(laid(&a).x + 40.0, laid(&a).y + 60.0);
        a.wheel(-1.0);
    }
    assert!(seen.contains(&String::from("ashort")) && seen.contains(&String::from("bon")));
    assert_eq!(laid(&a).rows.last().unwrap().p.name, "bon");
    for _ in 0..13 {
        a.wheel(1.0);
    }
    assert_eq!(laid(&a).top, 0);
    // Tab goes from field to field and brings each into sight, both ways round
    let fields = ["ashort", "atwo", "along", "abare", "amade", "bshort", "btwo", "blong", "bbare", "bmade", "ashort"];
    for (shift, order) in [(false, fields.to_vec()), (true, fields.iter().rev().skip(1).copied().collect())] {
        a.shift = shift;
        for name in order {
            a.key('\t');
            assert_eq!(held(&a.code).form.edit.as_ref().map(|e| e.0.as_str()), Some(name), "{}", a.note);
            assert!(laid(&a).rows.iter().any(|r| r.p.name == name), "{name} is not in sight");
        }
    }
    let _ = std::fs::remove_dir_all(d);
}

#[test]
fn the_descriptions_of_the_tracks_stand_whole() {
    let file = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/generators/tracks/tracks.cdc");
    let mut a = App::new(Settings::defaults());
    a.sized(1400, 2000);
    a.open_any(&file);
    let l = laid(&a);
    assert_eq!(l.rows.len(), 11);
    for r in &l.rows {
        assert_eq!(r.about.join(" "), r.p.about.split_whitespace().collect::<Vec<_>>().join(" "), "{}", r.p.name);
    }
    for (w, h) in [(1400, 1080), (1400, 800)] {
        a.sized(w, h);
        rows_are_hit(&mut a);
    }
}

#[test]
fn the_title_of_a_long_file_name() {
    let d = folder("title");
    let name = "a_generator_of_tracks_and_their_wheels_with_a_very_long_name_indeed.cdc";
    std::fs::write(d.join(name), CODE).unwrap();
    std::fs::write(d.join("bar.cdc"), CODE).unwrap();
    let mut a = App::new(Settings::defaults());
    a.sized(1400, 900);
    a.open_any(&d.join("bar.cdc"));
    assert_eq!(a.params_form_head().unwrap().0, "Parameters: bar.cdc");
    let (plain, top) = (laid(&a).name.len(), laid(&a).rows[0].top);
    assert_eq!(plain, 0);
    a.open_any(&d.join(name));
    let l = laid(&a);
    assert_eq!(a.params_form_head().unwrap().0, "Parameters");
    assert!(l.name.len() > 1 && l.name.concat() == name, "{:?}", l.name);
    assert!(l.name.iter().all(|t| crate::letters::wide(t) <= gn!(panel.width) - 22.0 + 0.5));
    assert!((l.rows[0].top - (top + l.name.len() as f64 * 16.0 + 4.0)).abs() < 1e-9);
    let _ = a.frame();
    press(&mut a, "long");
    assert_eq!(held(&a.code).form.edit.as_ref().unwrap().0, "long");
    let _ = std::fs::remove_dir_all(d);
}

#[test]
fn the_message_does_not_repeat_the_form() {
    let (mut a, d) = opened("said", CODE);
    let list = "; parameters: long = ";
    assert!(a.params_of_code() && a.note.contains("bar.cdc: 2 commands") && !a.note.contains("parameters:"), "{}", a.note);
    typed(&mut a, "long", "80");
    assert!(a.note.contains("bar.cdc: 2 commands") && !a.note.contains("parameters:"), "{}", a.note);
    assert!(a.code_said(false).contains("parameters: long = 80 (in the code 60), "), "{}", a.code_said(false));
    // the panel Code alone: as before
    let mut b = App::new(Settings::defaults());
    b.sized(1400, 900);
    b.set.put_quiet("code.open_shows", "code");
    b.open_any(&d.join("bar.cdc"));
    assert!(b.note.contains(list), "{}", b.note);
    assert!(b.run("param:set { long = 70 }") && b.note.contains("long = 70 (in the code 60)"), "{}", b.note);
    // --run
    let mut b = App::new(Settings::defaults());
    b.scripts_stop = true;
    b.code_given(&d.join("bar.cdc")).unwrap();
    assert!(b.note.contains(list), "{}", b.note);
    // cad_code: the answer has the list (it closes the form of before, as it did)
    let mut b = App::new(Settings::defaults());
    b.sized(1400, 900);
    let answer = b.code_text(CODE, vec![], false).unwrap();
    assert!(answer.contains(list), "{answer}");
    b.open_any(&d.join("bar.cdc"));
    let answer = b.code_text(CODE, vec![], false).unwrap();
    assert!(answer.contains(list) && !b.params_shown(), "{answer}");
    let _ = std::fs::remove_dir_all(d);
}

#[test]
fn run_again_says_truly_where_the_work_by_hand_goes() {
    for kept in [true, false] {
        let (mut a, d) = opened(if kept { "kept" } else { "lost" }, CODE);
        let home = d.join("project.cadaster");
        a.home = kept.then(|| home.clone());
        a.run("rename row \"Bar.1\" to \"Mine\"");
        let (says, not) = if kept { ("project-old.cadaster keeps it", "lost") } else { ("no project file is written in this run: it is lost", "project-old") };
        // the form, the command, and the panel Code
        assert!(laid(&a).note.join(" ").contains(says), "{:?}", laid(&a).note);
        assert!(!a.run("param:set { long = 90 }") && a.note.contains(says) && !a.note.contains(not), "{}", a.note);
        assert!(!a.code_again() && a.note.contains(says) && !a.note.contains(not) && a.note.contains("Run it once more"), "{}", a.note);
        assert!(a.code_again() && !a.project.list().contains("Mine"), "{}", a.note);
        // and it is true
        let old = std::fs::read_to_string(d.join("project-old.cadaster"));
        assert_eq!(old.is_ok_and(|t| t.contains("Mine")), kept);
        assert_eq!(home.exists(), kept);
        let _ = std::fs::remove_dir_all(d);
    }
}

#[test]
fn what_a_code_shows_is_kept_over_a_restart() {
    let (_, d) = opened("restart", CODE);
    let mut set = Settings::load(&d);
    assert_eq!(set.s("code.open_shows"), "parameters");
    set.put_checked(&d, "code.open_shows", "code").unwrap();
    // the next start
    let mut a = App::new(Settings::load(&d));
    a.sized(1400, 900);
    assert_eq!(a.set.s("code.open_shows"), "code");
    a.open_any(&d.join("bar.cdc"));
    assert!(!a.params_shown() && a.code_box().is_some());
    let _ = std::fs::remove_dir_all(d);
}

#[test]
fn the_form_is_not_lost() {
    let (mut a, d) = opened("lost", CODE);
    let _ = a.frame();
    // the panel Code and its closing leave the form
    assert!(a.run("ui code.panel"), "{}", a.note);
    assert!(a.params_of_code() && a.code_box().is_some(), "{}", a.note);
    assert!(a.run("ui code.panel") && a.params_of_code() && a.code_box().is_none(), "{}", a.note);
    // closed by its X or Esc, the button Parameters brings the form, also after work by hand
    a.key('\x1b');
    assert!(!a.params_shown());
    assert!(a.run("ui tool.parameters") && a.params_of_code(), "{}", a.note);
    assert_eq!(laid(&a).rows.len(), 5);
    a.key('\x1b');
    a.run("rename row \"Bar.1\" to \"Mine\"");
    assert!(a.run("ui tool.parameters") && a.params_of_code() && !laid(&a).note.is_empty(), "{}", a.note);
    // and the panel Code has a button for it
    a.key('\x1b');
    a.run("ui code.panel");
    let _ = a.frame();
    let c = a.code_box().unwrap();
    click(&mut a, (c.0 + c.2 - 270.0, c.1 + 6.0, 96.0, 22.0));
    assert!(a.params_of_code() && a.code_box().is_some(), "{}", a.note);
    let _ = std::fs::remove_dir_all(d);
}

#[test]
fn a_refused_value_leaves_the_form_free() {
    let (mut a, d) = opened("free", CODE);
    let _ = a.frame();
    // refused by the code, by Enter: the field shows the model again, the reason stands under the rows
    typed(&mut a, "long", "900");
    assert!(held(&a.code).form.edit.is_none() && volume(&a, 3000.0) && a.params_table()[0][1] == "60", "{}", a.note);
    assert!(a.note.starts_with("! long = 900 is not taken") && a.note.contains("too long") && !a.note.contains("not opened"), "{}", a.note);
    assert!(laid(&a).wrong && laid(&a).out.concat().contains("too long"));
    // the next click works at once, and takes the message away
    press(&mut a, "bare");
    assert_eq!(held(&a.code).form.edit.as_ref().unwrap().0, "bare");
    assert!(!laid(&a).wrong && !a.note.contains("too long"), "{}", a.note);
    // refused by a click elsewhere: that click is not lost
    a.key('\x1b');
    press(&mut a, "long");
    "900".chars().for_each(|c| a.key(c));
    press(&mut a, "lid");
    assert!(volume(&a, 6000.0) && !laid(&a).wrong && !a.note.contains("too long"), "{}", a.note);
    assert!(!a.note.contains("ordinary"), "{}", a.note);
    // by Tab: on to the next field, the reason stands until something succeeds
    press(&mut a, "long");
    "abc".chars().for_each(|c| a.key(c));
    a.key('\t');
    assert_eq!(held(&a.code).form.edit.as_ref().unwrap().0, "wide");
    assert!(laid(&a).out.concat().contains("is a number"), "{:?}", laid(&a).out);
    a.key('\t');
    assert!(!laid(&a).wrong && !a.note.contains("is a number"), "{}", a.note);
    a.key('\x1b');
    // Esc takes a refusal away and keeps the form; a later good run too
    typed(&mut a, "long", "900");
    a.key('\x1b');
    assert!(a.params_shown() && !laid(&a).wrong && !a.note.contains("too long"), "{}", a.note);
    typed(&mut a, "long", "900");
    typed(&mut a, "long", "80");
    assert!(!laid(&a).wrong && a.params_table()[0][1] == "80", "{}", a.note);
    let _ = std::fs::remove_dir_all(d);
}

#[test]
fn the_question_moves_nothing_and_a_run_keeps_the_view() {
    let (mut a, d) = opened("still", CODE);
    let _ = a.frame();
    a.run("rename row \"Bar.1\" to \"Mine\"");
    let places = |a: &App| laid(a).rows.iter().map(|r| (r.p.name.clone(), r.top, r.field)).collect::<Vec<_>>();
    let (before, at) = (places(&a), field(&a, "lid"));
    a.view.pan(31.0, 17.0, 1400, 900);
    let view = a.view.clone();
    click(&mut a, at);
    assert!(laid(&a).asking && places(&a) == before, "{}", a.note);
    // no: Esc, nothing runs and the red line goes
    a.key('\x1b');
    assert!(a.params_shown() && !laid(&a).asking && a.project.list().contains("Mine") && !a.note.contains("once more"), "{}", a.note);
    assert_eq!(places(&a), before);
    // yes: the same place twice
    click(&mut a, at);
    click(&mut a, at);
    assert!(volume(&a, 6000.0) && !a.project.list().contains("Mine"), "{}", a.note);
    assert!((a.view.turn, a.view.zoom, a.view.middle, a.view.shift) == (view.turn, view.zoom, view.middle, view.shift), "the run moved the view");
    // a typed value that is asked about is not confirmed by a click elsewhere
    a.run("rename row \"Bar.1\" to \"Mine\"");
    typed(&mut a, "long", "80");
    press(&mut a, "bare");
    assert!(a.project.list().contains("Mine") && a.params_table()[0][1] == "60" && !laid(&a).asking, "{}", a.note);
    assert_eq!(held(&a.code).form.edit.as_ref().unwrap().0, "bare");
    let _ = std::fs::remove_dir_all(d);
}
