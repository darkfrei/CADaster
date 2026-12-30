// WHAT WAS OPEN BEFORE AND THE START: the start is empty by default and as before with `last`; work of the last session that is
// in no file is the first line of File > Open, opens with its star and goes only by the person's word; the list after open, save
// and a restart; a file that is gone; the kind of each sort of file; the picture is made at a save and not by showing the list;
// a show leaves the list alone
use super::{kept_work, lines, picture_file, put_away, Holds};
use crate::app::App;
use crate::cards::{Act, LIST};
use crate::settings::Settings;
use std::path::PathBuf;

struct Dir(PathBuf);
impl Dir {
    fn new(name: &str) -> Dir {
        let d = std::env::temp_dir().join(format!("cadaster-recent-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("work")).unwrap();
        std::fs::create_dir_all(d.join("projects")).unwrap();
        Dir(d)
    }
    fn home(&self) -> PathBuf {
        self.0.join("work").join("project.cadaster")
    }
}
impl Drop for Dir {
    fn drop(&mut self) {
        crate::show::JAIL.set(None);
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

const BOX: &str = "rect from 0 0 to 10 10; extrude height 5";

/// a start of the program, as main.rs makes it
fn start(d: &Dir, with: &str) -> App {
    // (the folder of the program is that of the test programs: this thread has one of its own)
    crate::show::JAIL.set(Some(d.0.clone()));
    let mut a = App::new(Settings::defaults());
    a.sized(1600, 900);
    a.set.put_quiet("files.start_with", with);
    if a.set.s("files.start_with") != "last" {
        put_away(&mut a, &d.home()).unwrap();
    }
    a.open_home(d.home());
    if a.project.recipe().is_empty() {
        a.up_from_settings();
    }
    a
}

fn open_list(a: &mut App) -> Vec<String> {
    a.popup = None;
    a.key('[');
    let p = a.popup.as_ref().expect("a list");
    assert_eq!(p.kind, LIST);
    p.items.clone()
}

fn face<'a>(a: &'a App, item: &str) -> &'a crate::cards::Face {
    a.saving.cards.iter().find(|c| c.item == item).and_then(|c| c.face.as_ref()).unwrap_or_else(|| panic!("no card {item}"))
}

// a click in the middle of the line, or on its cross
fn click(a: &mut App, item: &str, button: &str, cross: bool) {
    let p = a.popup.as_ref().expect("a list").clone();
    let at = p.items.iter().position(|i| i == item).unwrap_or_else(|| panic!("{item} is not in {:?}", p.items));
    let (_, (x, y, w, h)) = a.card_boxes(&p).into_iter().find(|b| b.0 == at).expect("seen");
    let place = if cross { (x + w - 17.0, y + 15.0) } else { (x + w / 2.0, y + h / 2.0) };
    a.moved(place.0, place.1);
    a.press(place.0, place.1, button);
}

fn walk(d: &std::path::Path) -> Vec<String> {
    std::fs::read_dir(d).into_iter().flatten().flatten().flat_map(|e| if e.path().is_dir() { walk(&e.path()) } else { vec![e.path().display().to_string()] }).collect()
}

#[test]
fn the_start_is_empty_by_default_and_as_before_with_last() {
    let d = Dir::new("start");
    let mut a = start(&d, "empty");
    a.script(BOX).unwrap();
    a.script("save file kept").unwrap();
    drop(a);
    let b = start(&d, "empty");
    assert!(b.project.nodes.is_empty() && b.project_name.is_none() && !b.has_unsaved_work(), "{}", b.note);
    // saved work is in its file: no line of unsaved work; the file before is kept beside
    assert!(kept_work(&d.home()).is_empty() && d.0.join("work").join("project-old.cadaster").is_file());
    drop(b);
    let mut c = start(&d, "last");
    assert!(c.project.nodes.is_empty());
    c.script(BOX).unwrap();
    drop(c);
    let e = start(&d, "last");
    assert!(!e.project.nodes.is_empty() && e.has_unsaved_work() && kept_work(&d.home()).is_empty(), "{}", e.note);
    assert_eq!(Settings::defaults().s("files.start_with"), "empty");
}

#[test]
fn unsaved_work_is_the_first_line_and_goes_only_by_the_person() {
    let d = Dir::new("unsaved");
    let mut a = start(&d, "empty");
    a.script(BOX).unwrap();
    a.script("save file bracket").unwrap();
    a.script("sketch xy; circle at 3 3 radius 1").unwrap();
    let work = a.project.recipe().to_vec();
    // (what the window does a moment after the last change)
    super::look(&a);
    // (no end of the program is asked for: a crash leaves the same)
    drop(a);
    let mut b = start(&d, "empty");
    assert!(b.project.nodes.is_empty() && b.note.contains("File > Open lists it first"), "{}", b.note);
    let items = open_list(&mut b);
    assert_eq!(items[0], "the work of the last session, not saved", "{items:?}");
    assert!(face(&b, &items[0]).small.is_some() && face(&b, &items[0]).detail.starts_with("part  -  "), "{}", face(&b, &items[0]).detail);
    assert!(face(&b, &items[0]).detail.contains("bracket") && face(&b, &items[0]).detail.contains("just now"), "{}", face(&b, &items[0]).detail);
    // another session that does nothing: the line stays
    drop(b);
    let mut c = start(&d, "empty");
    let items = open_list(&mut c);
    assert_eq!(items[0], "work of an earlier session, not saved", "{items:?}");
    click(&mut c, &items[0], "left", false);
    assert!(c.project.recipe() == work && c.has_unsaved_work() && c.project_name.as_deref() == Some("bracket") && c.window_title().ends_with("bracket *"), "{} {}", c.window_title(), c.note);
    assert!(kept_work(&d.home()).is_empty());
    // Save writes the file it had
    c.script("set files.dialog typed; ui file.save").unwrap();
    assert!(!c.has_unsaved_work() && std::fs::read_to_string(d.0.join("projects").join("bracket.cdf")).unwrap().contains("radius 1"), "{}", c.note);
    // two sessions with unsaved work: two lines, none goes by itself
    c.script("sketch xy; rect from 0 0 to 1 1").unwrap();
    drop(c);
    let mut e = start(&d, "empty");
    e.script(BOX).unwrap();
    drop(e);
    let mut f = start(&d, "empty");
    let items = open_list(&mut f);
    assert_eq!(&items[..2], ["the work of the last session, not saved", "work of an earlier session, not saved"], "{items:?}");
    // the cross throws one away by the person's word; the file stays with another ending
    click(&mut f, &items[1], "left", true);
    assert!(f.note.starts_with("thrown away:") && kept_work(&d.home()).len() == 1 && f.popup.is_some(), "{}", f.note);
    assert!(std::fs::read_dir(d.0.join("work").join("unsaved")).unwrap().flatten().any(|e| e.path().extension().is_some_and(|x| x == "removed")));
    // with work in the open project the question of Open comes first
    f.script(BOX).unwrap();
    let items = open_list(&mut f);
    click(&mut f, &items[0], "left", false);
    assert!(f.popup.as_ref().is_some_and(|p| p.kind == "open_over") && kept_work(&d.home()).len() == 1, "{}", f.note);
    f.key('\x1b');
    assert!(kept_work(&d.home()).len() == 1);
}

#[test]
fn the_list_after_open_and_save_and_a_restart_with_the_kind_of_each_file() {
    let d = Dir::new("kinds");
    let mut a = start(&d, "empty");
    let mut kind = |a: &mut App, script: &str, file: &str, holds: Holds| {
        a.empty_project();
        a.script(script).unwrap();
        a.script(&format!("save file {file}")).unwrap();
        let l = lines(&d.home())[0].clone();
        assert!(l.path.ends_with(file) && l.holds == Some(holds), "{file}: {:?}", l);
        picture_file(&d.home(), &l.path)
    };
    let one = kind(&mut a, BOX, "one.cdf", Holds::Part);
    let two = kind(&mut a, "rect from 0 0 to 10 10; extrude height 5; sketch xy; rect from 20 0 to 30 10; extrude height 5", "two.cdf", Holds::Project);
    let flat = kind(&mut a, "rect from 0 0 to 10 10; circle at 5 5 radius 2", "flat.cdf", Holds::Sketch);
    let full = kind(&mut a, "rect from 0 0 to 10 10; extrude height 5; assembly name Frame", "frame.cdg", Holds::Assembly);
    for p in [&one, &two, &flat, &full] {
        assert!(crate::mcp::unpng(&std::fs::read(p).unwrap()).is_some(), "{}", p.display());
    }
    // a saved part, a STEP file written and read, a code
    a.empty_project();
    a.script(BOX).unwrap();
    let part = d.0.join("parts").join("peg.cadaster-part");
    std::fs::create_dir_all(part.parent().unwrap()).unwrap();
    a.write_native("part", &part);
    assert_eq!(lines(&d.home())[0].holds, Some(Holds::Part), "{}", a.note);
    let step = d.0.join("out.step");
    a.script(&format!("step file {} row Part.1", step.display())).unwrap();
    assert_eq!(lines(&d.home())[0].holds, Some(Holds::Step), "{}", a.note);
    a.empty_project();
    a.script(&format!("step.open file \"{}\"", step.display())).unwrap();
    assert!(lines(&d.home())[0].path == step && lines(&d.home())[0].holds == Some(Holds::Step), "{}", a.note);
    let code = d.0.join("projects").join("cube.cdc");
    std::fs::write(&code, "sketch:rect { from = {0, 0}, to = {4, 4} }\nbody:extrude { height = 4 }\n").unwrap();
    a.empty_project();
    a.script(&format!("open file {}", code.display())).unwrap();
    assert_eq!(lines(&d.home())[0].holds, Some(Holds::Code), "{}", a.note);
    // a restart: the same files, the newest first; the list is not longer than the setting
    drop(a);
    let mut b = start(&d, "empty");
    let items = open_list(&mut b);
    // (the code took the place of unsaved work: that is a line too)
    assert_eq!(&items[..8], ["cube.cdc", crate::opening::BEFORE, "out.step", "peg.cadaster-part", "frame.cdg", "flat.cdf", "two.cdf", "one.cdf"], "{items:?}");
    assert_eq!(items[8], "Other file ...");
    assert!(face(&b, "frame.cdg").detail.starts_with("assembly  -  projects") && face(&b, "flat.cdf").small.is_some());
    b.set.put_quiet("files.recent_count", "2");
    let items = open_list(&mut b);
    assert_eq!(&items[..3], ["cube.cdc", crate::opening::BEFORE, "Other file ..."]);
    // a click opens by the rules of Open
    b.set.put_quiet("files.recent_count", "12");
    open_list(&mut b);
    click(&mut b, "two.cdf", "left", false);
    assert!(b.popup.is_none() && b.project_name.as_deref() == Some("two") && b.project.nodes.len() >= 2, "{}", b.note);
    assert_eq!(open_list(&mut b)[0], "two.cdf");
    // the other way to any file
    click(&mut b, "Other file ...", "left", false);
    assert!(b.popup.as_ref().is_some_and(|p| p.kind == "open" && p.items.contains(&String::from("one.cdf"))), "{}", b.note);
}

#[test]
fn a_file_that_is_gone_is_pale_and_leaves_and_the_list_draws_no_file() {
    let d = Dir::new("gone");
    let mut a = start(&d, "empty");
    for name in ["a", "b"] {
        a.empty_project();
        a.script(BOX).unwrap();
        a.script(&format!("save file {name}")).unwrap();
    }
    let file = |n: &str| d.0.join("projects").join(n);
    let picture = picture_file(&d.home(), &lines(&d.home())[0].path);
    let before = std::fs::metadata(&picture).unwrap().modified().unwrap();
    std::fs::remove_file(file("a.cdf")).unwrap();
    let items = open_list(&mut a);
    assert!(face(&a, "a.cdf").gone && face(&a, "a.cdf").detail.contains("not there any more") && !face(&a, "b.cdf").gone);
    // showing the list made nothing anew
    assert_eq!(std::fs::metadata(&picture).unwrap().modified().unwrap(), before);
    let _ = a.frame();
    click(&mut a, "a.cdf", "left", false);
    assert!(a.note.starts_with("! a.cdf is not there any more") && !lines(&d.home()).iter().any(|l| l.path.ends_with("a.cdf") && l.holds.is_some()), "{}", a.note);
    assert_eq!(items.len() - 1, open_list(&mut a).len());
    // a right click takes a line out, the file stays
    click(&mut a, "b.cdf", "right", false);
    assert!(a.note.contains("out of the list") && file("b.cdf").is_file() && a.popup.as_ref().is_some_and(|p| !p.items.contains(&String::from("b.cdf"))), "{}", a.note);
    assert!(!open_list(&mut a).contains(&String::from("b.cdf")));
}

#[test]
fn a_show_and_a_run_that_keeps_nothing_leave_the_list_alone() {
    let d = Dir::new("show");
    let mut a = start(&d, "empty");
    a.script(BOX).unwrap();
    a.script("save file mine").unwrap();
    let list = std::fs::read_to_string(d.0.join("work").join("recent.txt")).unwrap();
    let show = d.0.join("lesson.cdc");
    std::fs::write(&show, "ui:say(\"hello\")\nsketch:rect { from = {0, 0}, to = {4, 4} }\nbody:extrude { height = 4 }\nfile:save { file = \"staged.cdf\" }\n").unwrap();
    crate::show::JAIL.set(None);
    crate::show::play_through(&mut a, &show, None).unwrap();
    crate::show::JAIL.set(Some(d.0.clone()));
    // (what a show saves lies in the folder outputs beside the lesson since 0.0.122)
    assert!(d.0.join("outputs").join("staged.cdf").is_file(), "{:?}", walk(&d.0));
    assert_eq!(std::fs::read_to_string(d.0.join("work").join("recent.txt")).unwrap(), list);
    // the person is where he was
    assert_eq!(a.project_name.as_deref(), Some("mine"));
    // without a working project (--run, --open) the button shows the plain list of files
    a.home = None;
    a.popup = None;
    a.key('[');
    assert!(a.popup.as_ref().is_some_and(|p| p.kind == "open"), "{}", a.note);
}

#[test]
fn the_corner_list_of_open_holds_the_cards_and_the_other_lines() {
    let d = Dir::new("corner");
    let mut a = start(&d, "empty");
    a.script(BOX).unwrap();
    a.script("save file mine").unwrap();
    let _ = a.frame();
    let button = a.buttons().into_iter().find(|b| b.menu.iter().any(|l| l.run == "ui file.open")).expect("the button Open");
    a.open_ribbon_menu(&button);
    let items = a.popup.as_ref().expect("a list").items.clone();
    assert!(items[0] == "mine.cdf" && items[1] == "Other file ..." && items.iter().any(|i| i.starts_with("Code")), "{items:?}");
    assert!(a.saving.cards.iter().any(|c| matches!(c.act, Act::Line(_))));
    // the mouse going to another entry draws the list again, inside one it does not
    let boxes = a.card_boxes(&a.popup.clone().unwrap());
    let middle = |i: usize| (boxes[i].1 .0 + 60.0, boxes[i].1 .1 + boxes[i].1 .3 / 2.0);
    a.moved(middle(1).0, middle(1).1);
    assert!(a.moved(middle(0).0, middle(0).1));
    assert!(!a.cards_moved(middle(0), (middle(0).0 + 2.0, middle(0).1)));
    // inside the window, whatever its size
    let p = a.popup.clone().unwrap();
    assert!(p.x >= 0.0 && p.x + p.w <= 1600.0 && a.card_boxes(&p).iter().all(|b| b.1 .1 >= 0.0 && b.1 .1 + b.1 .3 <= 900.0));
}
