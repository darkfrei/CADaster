use crate::app::{App, Tool};
use crate::settings::Settings;

fn fresh() -> App {
    let mut a = App::new(Settings::defaults());
    a.script("size 1000 700; ui file.new").unwrap();
    a
}

/// the same with no starting sketch: what a new project was before
fn bare() -> App {
    let mut a = App::new(Settings::defaults());
    a.script("size 1000 700; set start.first_sketch off; ui file.new").unwrap();
    a
}

/// the steps of the work: the up axis of the settings is none
fn steps(a: &App) -> Vec<String> {
    a.project.recipe().iter().filter(|l| !l.starts_with("up axis ")).cloned().collect()
}

fn names(a: &App) -> Vec<String> {
    a.project.nodes.iter().map(|n| n.name.clone()).collect()
}

#[test]
fn a_new_project_holds_one_empty_open_sketch() {
    let a = fresh();
    assert_eq!(names(&a), ["Sketch.1"]);
    assert!(a.project.sketch_open() && a.project.is_sketch(0) && a.project.start_untouched());
    assert!(steps(&a).is_empty(), "{:?}", a.project.recipe());
    assert!(!a.has_unsaved_work() && !a.work_unsaved());
    assert!(!a.project_text().contains("sketch"), "{}", a.project_text());
}

#[test]
fn delete_makes_the_project_empty_and_undo_brings_the_sketch_back_untouched() {
    let mut a = fresh();
    a.tool(Tool::Rect);
    a.script("delete row Sketch.1").unwrap();
    assert!(a.project.nodes.is_empty() && !a.work_unsaved());
    assert!(a.tool == Tool::Select && !a.origin_lines_wait());
    // the file keeps that it was deleted: the next start reads an empty project
    assert!(!a.project.can_begin() && a.project_text().contains("delete"));
    a.script("undo").unwrap();
    assert_eq!(names(&a), ["Sketch.1"]);
    assert!(a.project.start_untouched() && steps(&a).is_empty(), "{:?}", a.project.recipe());
}

#[test]
fn a_command_that_makes_a_sketch_gets_the_same_name_as_on_an_empty_project() {
    for line in ["sketch xy", "sketch xz", "sketch xy name Base", "part name Plate", "assembly"] {
        let mut new = fresh();
        let mut bare = bare();
        new.script(line).unwrap();
        bare.script(line).unwrap();
        assert_eq!(names(&new), names(&bare), "{line}");
        assert_eq!(new.project.list(), bare.project.list(), "{line}");
        assert_eq!(new.project.recipe(), bare.project.recipe(), "{line}");
        new.script("undo").unwrap();
        assert!(new.project.start_untouched(), "{line}: {:?}", new.project.recipe());
    }
    // also after the untouched sketch was deleted
    let mut a = fresh();
    a.script("delete row Sketch.1; sketch xz").unwrap();
    assert_eq!(names(&a), ["Sketch.1"]);
    assert_eq!(steps(&a).len(), 1, "{:?}", a.project.recipe());
}

#[test]
fn drawing_goes_into_the_starting_sketch_and_the_file_reads_the_same() {
    let mut a = fresh();
    a.script("rect from 0 0 to 20 10; extrude height 5").unwrap();
    assert_eq!(names(&a), ["Sketch.1", "Part.1"]);
    assert!(steps(&a)[0].starts_with("sketch xy") && a.work_unsaved(), "{:?}", a.project.recipe());
    let text = a.project_text();
    let mut b = App::new(Settings::defaults());
    b.load(&text).unwrap();
    assert_eq!(a.project.list(), b.project.list(), "{text}");
    // undo all of it: untouched again
    a.script("undo; undo").unwrap();
    assert!(a.project.start_untouched() && !a.work_unsaved(), "{:?}", a.project.recipe());
}

#[test]
fn rename_and_hide_make_it_an_ordinary_sketch_and_choosing_does_not() {
    let mut a = fresh();
    a.script("activate row Sketch.1").unwrap();
    assert!(a.project.start_untouched() && steps(&a).is_empty(), "{:?}", a.project.recipe());
    a.script("rename row Sketch.1 to Base").unwrap();
    assert!(!a.project.start_untouched() && a.work_unsaved());
    let mut b = App::new(Settings::defaults());
    b.load(&a.project_text()).unwrap();
    assert_eq!(a.project.list(), b.project.list());
    let mut c = fresh();
    c.script("hide row Sketch.1; sketch xy").unwrap();
    assert_eq!(names(&c), ["Sketch.1", "Sketch.2"]);
}

#[test]
fn an_untouched_new_project_saves_as_an_empty_one_and_a_file_takes_its_place() {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("target/first_sketch_test");
    std::fs::create_dir_all(&folder).unwrap();
    let mut a = fresh();
    for name in ["untouched.cdf", "untouched.cdg"] {
        let path = folder.join(name);
        assert!(a.save_project_to(&path), "{}", a.note);
        let mut b = App::new(Settings::defaults());
        assert!(b.open_in_place(&path, name) || b.project.nodes.is_empty(), "{}", b.note);
        assert!(b.project.nodes.is_empty() && !b.note.starts_with('!'), "{name}: {} {:?}", b.note, names(&b));
        assert!(a.project.start_untouched() && !a.has_unsaved_work(), "{name}");
    }
    let other = folder.join("other.cdf");
    let mut c = App::new(Settings::defaults());
    c.script("sketch xy; rect from 0 0 to 5 5").unwrap();
    assert!(c.save_project_to(&other));
    assert!(a.open_beside(&other, "other.cdf"), "{}", a.note);
    assert_eq!(names(&a), ["Sketch.1"]);
    assert!(!steps(&a).is_empty());
}

#[test]
fn the_setting_takes_it_away() {
    let mut a = App::new(Settings::defaults());
    a.script("set start.first_sketch off; ui file.new").unwrap();
    assert!(a.project.nodes.is_empty());
    a.script("set start.first_sketch on; ui file.new").unwrap();
    assert_eq!(names(&a), ["Sketch.1"]);
}

#[test]
fn a_command_file_in_the_written_form_binds_its_handles_on_a_new_project() {
    let text = "s = sketch:new { on = \"xz\" }\nsketch:rect { from = {0, 0}, to = {20, 10} }\nrow:rename { row = s, name = \"Base\" }";
    let mut a = fresh();
    let mut bare = bare();
    for app in [&mut a, &mut bare] {
        assert!(app.run_new(text), "{}", app.note);
    }
    assert_eq!(names(&a), names(&bare));
    assert_eq!(a.project.list(), bare.project.list());
    assert_eq!(a.project_text().lines().filter(|l| l.contains("sketch:")).collect::<Vec<_>>(), bare.project_text().lines().filter(|l| l.contains("sketch:")).collect::<Vec<_>>());
    // and what draws into the starting sketch takes its line with it into the file
    let mut c = fresh();
    assert!(c.run_new("sketch:rect { from = {0, 0}, to = {20, 10} }"), "{}", c.note);
    let mut d = App::new(Settings::defaults());
    d.load(&c.project_text()).unwrap();
    assert_eq!(c.project.list(), d.project.list(), "{}", c.project_text());
}
