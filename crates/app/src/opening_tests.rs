// Open opens in place and asks, Insert adds, and a typed line does what it did
use crate::app::App;
use crate::settings::Settings;
use std::path::PathBuf;

struct Dir(PathBuf);
impl Dir {
    fn new(name: &str) -> Dir {
        let d = std::env::temp_dir().join(format!("cadaster-opening-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        Dir(d)
    }
    fn file(&self, name: &str, text: &str) -> PathBuf {
        std::fs::write(self.0.join(name), text).unwrap();
        self.0.join(name)
    }
}
impl Drop for Dir {
    fn drop(&mut self) {
        crate::show::JAIL.set(None);
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

const BOX: &str = "rect from 0 0 to 10 10\nextrude height 5\n";

fn app(d: &Dir, text: &str) -> App {
    // (the folder of the program is that of the test programs: this thread has one of its own)
    crate::show::JAIL.set(Some(d.0.clone()));
    let mut a = App::new(Settings::defaults());
    a.script(text).unwrap();
    a
}

// (a click on the line closes the list first)
fn answer(a: &mut App, item: &str) {
    a.popup = None;
    a.popup_do("open_over", item);
}

fn parts(a: &App) -> usize {
    a.project.nodes.iter().filter(|n| n.name.starts_with("Part")).count()
}

#[test]
fn open_takes_the_place_and_asks_when_work_is_not_saved() {
    let d = Dir::new("place");
    let two = d.file("two.cdf", BOX);
    let mut a = app(&d, "rect from 0 0 to 20 20; make height 3");
    a.open_any(&two);
    let items = a.popup.as_ref().expect("a question").items.clone();
    assert!(items.len() == 3 && items[0].starts_with("Save the open project first") && items[1].starts_with("Do not save") && items[2].starts_with("Stay"), "{items:?}");
    assert!(a.note.contains("not saved"), "{}", a.note);
    // stay
    answer(&mut a, &items[2]);
    assert!(a.note.contains("not opened") && a.project.recipe().len() == 2, "{}", a.note);
    // save: a project that has no file is asked for its name, then the file is there alone
    a.open_any(&two);
    answer(&mut a, &items[0]);
    assert!(a.asking.is_some(), "{}", a.note);
    a.text("Project");
    a.key('\n');
    let saved = crate::places::projects(&d.0).join("Project.cdf");
    assert!(saved.exists() && a.note.contains("two.cdf opened") && a.note.contains("Project.cdf"), "{}", a.note);
    assert_eq!((parts(&a), a.project.recipe().len()), (1, 2));
    // nothing was changed since it was opened, and which row is active is no work: no question
    let _ = a.script("activate row Part.1");
    a.open_any(&saved);
    assert!(a.popup.is_none() && a.note.contains("Project.cdf opened"), "{}", a.note);
    // changed: the question; saved into the file it came from
    a.script("sketch xy; circle at 0 0 radius 3; make height 9").unwrap();
    a.open_any(&two);
    answer(&mut a, &items[0]);
    assert!(std::fs::read_to_string(&saved).unwrap().contains("make height 9"));
    assert!(!crate::places::projects(&d.0).join("Project-2.cdf").exists() && parts(&a) == 1);
    // undone back to what the file says: no question
    a.script("rect from 0 0 to 1 1; undo").unwrap();
    assert!(!a.work_unsaved());
    // go on without
    a.script("sketch xy; rect from 0 0 to 1 1").unwrap();
    a.open_any(&saved);
    answer(&mut a, &items[1]);
    assert!(a.note.contains("Project.cdf opened") && parts(&a) == 2, "{}", a.note);
    // a new project is empty: nothing to ask
    a.empty_project();
    a.open_any(&two);
    assert!(a.popup.is_none() && parts(&a) == 1);
    // a file that is not there, and one that is no project: all stays
    a.script("sketch xy; rect from 0 0 to 1 1").unwrap();
    let n = a.project.recipe().len();
    a.open_any(&d.0.join("gone.cdf"));
    assert!(a.note.starts_with("! gone.cdf was not opened") && a.popup.is_none() && a.project.recipe().len() == n, "{}", a.note);
}

#[test]
fn a_typed_line_adds_and_the_word_replace_does_not() {
    let d = Dir::new("typed");
    let two = d.file("two.cdf", BOX);
    let mut a = app(&d, "rect from 0 0 to 20 20; make height 3");
    a.script(&format!("open file \"{}\"", two.display())).unwrap();
    assert!(a.note.starts_with("added to the project from two.cdf: 1 part"), "{}", a.note);
    assert_eq!(parts(&a), 2);
    a.script(&format!("open file \"{}\" replace", two.display())).unwrap();
    assert!(a.popup.is_none() && a.note.contains("two.cdf opened") && parts(&a) == 1, "{}", a.note);
    // a file whose name is that word
    let odd = d.file("replace", BOX);
    let _ = a.script(&format!("open file {}", odd.display()));
    assert!(a.note.starts_with('!'), "{}", a.note);
    // the setting does it for every line
    a.set.put_quiet("files.open_into", "replace");
    a.script(&format!("open file \"{}\"", two.display())).unwrap();
    assert_eq!(parts(&a), 1);
}

#[test]
fn insert_adds_parts_and_projects() {
    let d = Dir::new("insert");
    let mut a = app(&d, "rect from 0 0 to 20 20; make height 3");
    let folder = |n: &str| { let p = crate::places::named(&d.0, n); std::fs::create_dir_all(&p).unwrap(); p };
    std::fs::write(folder("projects").join("two.cdf"), BOX).unwrap();
    std::fs::write(folder("parts").join("one.cadaster-part"), BOX).unwrap();
    assert_eq!(a.insert_list(), ["one.cadaster-part", "projects: two.cdf"]);
    a.popup_do("insert", "projects: two.cdf");
    assert!(a.note.starts_with("added to the project from two.cdf") && parts(&a) == 2, "{}", a.note);
    a.popup_do("insert", "one.cadaster-part");
    assert!(a.note.contains("added to the project"), "{}", a.note);
    // one undo takes the project away again
    let n = a.project.nodes.len();
    a.script("undo; undo; undo; undo").unwrap();
    assert!(a.project.nodes.len() < n, "{}", a.note);
}
