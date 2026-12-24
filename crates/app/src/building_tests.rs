// a project is built beside the window (building.rs): what may be done meanwhile, how it ends, how it is stopped
use super::*;
use crate::settings::Settings;

struct Dir(PathBuf);

impl Dir {
    fn new(name: &str) -> Dir {
        let d = std::env::temp_dir().join(format!("cadaster-beside-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        Dir(d)
    }
    fn at(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }
}

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn window() -> App {
    let mut a = App::new(Settings::defaults());
    a.builds_beside = true;
    a.sized(1000, 700);
    a
}

/// a project that takes some seconds: a vase, and holes in it
fn slow(seed: f64) -> String {
    let mut t = format!("# CADaster project, format 2\nvase.make section polygon 4 radius {seed} height 90 twist 60 wall 2 floor 2 name \"Vase\" exact_name\n");
    for k in 0..12 {
        t += &format!("negative hole diameter 3 depth 14 at {} 0 {} normal 1 0 0 of \"Vase\"\n", seed + 3.0, 12 + 6 * k);
    }
    t
}

fn wait(a: &mut App) {
    let end = Instant::now() + Duration::from_secs(300);
    while a.building.is_some() {
        assert!(Instant::now() < end);
        tick(a);
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn plain(text: &str) -> App {
    let mut b = App::new(Settings::defaults());
    b.read_project(text).unwrap();
    b
}

#[test]
fn while_a_project_is_built_only_the_view_can_be_changed() {
    let d = Dir::new("guard");
    let text = slow(31.25);
    std::fs::write(d.at("v.cdf"), &text).unwrap();
    let mut a = window();
    std::fs::write(d.at("project.cadaster"), "# CADaster project, format 2\npart name \"Mine\"\n").unwrap();
    a.home = Some(d.at("project.cadaster"));
    assert!(a.open_in_place(&d.at("v.cdf"), "v.cdf") && a.building.is_some(), "{}", a.note);
    assert!(a.note.starts_with("building v.cdf: command ") && a.note.contains(" of 13, ") && a.note.contains("Esc stops it"), "{}", a.note);
    let rows = a.project.nodes.len();
    let refused = |a: &mut App, what: &str| {
        assert!(a.note.starts_with("! not now: v.cdf is being built"), "{what}: {}", a.note);
        a.note.clear();
    };
    assert!(!a.run("part name \"Other\""));
    refused(&mut a, "run");
    assert!(!a.run("undo"));
    refused(&mut a, "undo");
    a.press(500.0, 20.0, "left");
    refused(&mut a, "ribbon");
    a.press(20.0, 300.0, "right");
    refused(&mut a, "menu of the tree");
    a.double(500.0, 400.0);
    refused(&mut a, "double");
    a.key('e');
    refused(&mut a, "key");
    a.text("x");
    refused(&mut a, "text");
    a.open_any(&d.at("v.cdf"));
    refused(&mut a, "another file");
    assert!(!a.open_in_place(&d.at("v.cdf"), "v.cdf") && !a.save_project_to(&d.at("out.cdf")) && !d.at("out.cdf").exists());
    refused(&mut a, "save");
    assert!(a.project.nodes.len() == rows && a.building.is_some());
    // the view turns
    let turn = a.view.turn;
    a.press(600.0, 400.0, "middle");
    a.moved(650.0, 430.0);
    a.release("middle");
    assert!(a.view.turn != turn && a.building.is_some());
    let _ = a.frame();
    // nothing was written, the working project of before lies there
    assert!(std::fs::read_to_string(d.at("project.cadaster")).unwrap().contains("Mine"));
    wait(&mut a);
    assert!(a.note.starts_with("v.cdf opened: 13 commands; it is the working project now"), "{}", a.note);
    let b = plain(&text);
    assert_eq!((a.project.list(), a.project.inner(), a.project.recipe()), (b.project.list(), b.project.inner(), b.project.recipe()));
    assert!(std::fs::read_to_string(d.at("project.cadaster")).unwrap().contains("vase.make"));
    assert!(std::fs::read_to_string(d.at("project-old.cadaster")).unwrap().contains("Mine"));
    // it is a project as every other: and the thread handed over what it knows, an undo makes no boolean again
    let was = crate::combining::WORK.with(|w| w.get()[0]);
    assert!(a.run("undo"), "{}", a.note);
    assert_eq!(crate::combining::WORK.with(|w| w.get()[0]), was);
}

#[test]
fn escape_gives_back_what_was_open() {
    let d = Dir::new("stop");
    std::fs::write(d.at("v.cdf"), slow(32.5)).unwrap();
    let mut a = window();
    a.home = Some(d.at("project.cadaster"));
    for l in ["part name Mine", "sketch xy", "rect from 0 0 to 5 5", "extrude height 5"] {
        assert!(a.run(l), "{}", a.note);
    }
    let (list, view, file) = (a.project.list(), a.view.clone(), std::fs::read(d.at("project.cadaster")).unwrap());
    assert!(a.open_in_place(&d.at("v.cdf"), "v.cdf") && a.building.is_some());
    a.key('\x1b');
    assert!(a.building.is_none() && a.note.starts_with("v.cdf: stopped at command ") && a.note.ends_with("the open project is as it was"), "{}", a.note);
    assert_eq!(a.project.list(), list);
    assert!(same_view(&a.view, &view) && std::fs::read(d.at("project.cadaster")).unwrap() == file && !d.at("project-old.cadaster").exists());
    assert!(a.run("undo") && a.home.is_some());
}

#[test]
fn the_working_project_is_built_at_a_start_and_a_stop_loses_nothing() {
    let d = Dir::new("home");
    let (home, text) = (d.at("project.cadaster"), slow(33.75));
    std::fs::write(&home, &text).unwrap();
    let mut a = window();
    assert!(!a.open_home(home.clone()) && a.building.is_some());
    assert!(a.note.starts_with("building the working project: command "), "{}", a.note);
    a.building_says("a word of before");
    a.key('\x1b');
    assert!(a.note.contains("the project is empty now") && a.project.nodes.is_empty(), "{}", a.note);
    assert_eq!(std::fs::read_to_string(d.at("project-old.cadaster")).unwrap(), text);
    assert_eq!(std::fs::read_to_string(&home).unwrap(), text);
    // the next start does it to the end, and the one after it has nothing to do
    let mut a = window();
    a.open_home(home.clone());
    a.building_says("a word of before");
    wait(&mut a);
    assert_eq!(a.note, "project.cadaster read: 13 commands | a word of before");
    assert_eq!(a.home, Some(home.clone()));
    crate::home_copy::finish(&mut a);
    let list = a.project.list();
    let mut a = window();
    a.open_home(home);
    assert!(a.building.is_none() && a.replayed == 0, "{}", a.note);
    assert_eq!(a.project.list(), list);
}

#[test]
fn a_file_given_at_the_start_that_is_stopped_leaves_the_working_project() {
    let d = Dir::new("first");
    std::fs::write(d.at("v.cdf"), slow(34.25)).unwrap();
    std::fs::write(d.at("project.cadaster"), "# CADaster project, format 2\npart name \"Mine\"\n").unwrap();
    let mut a = window();
    a.home = Some(d.at("project.cadaster"));
    a.open_first(&d.at("v.cdf"));
    assert!(a.building.is_some());
    a.key('\x1b');
    assert!(a.building.is_none() && a.project.list().contains("Mine") && a.project.recipe().len() == 1 && a.home.is_some(), "{} {:?}", a.note, a.project.recipe());
}

#[test]
fn what_is_quick_or_cannot_be_read_is_as_without_a_window() {
    let d = Dir::new("quick");
    let mut a = window();
    std::fs::write(d.at("q.cdf"), "# CADaster project, format 2\npart name \"P\"\nsketch xy\nrect from 0 0 to 5 5\nextrude height 5\n").unwrap();
    assert!(a.open_in_place(&d.at("q.cdf"), "q.cdf"));
    wait(&mut a);
    assert!(a.note.starts_with("q.cdf opened: 4 commands") && a.project.list().contains("125.000 mm3"), "{}", a.note);
    let list = a.project.list();
    for bad in ["# CADaster project, format 9\npart name \"P\"\n", "what is this\n"] {
        std::fs::write(d.at("b.cdf"), bad).unwrap();
        a.open_in_place(&d.at("b.cdf"), "b.cdf");
        wait(&mut a);
        assert!(a.note.starts_with("! b.cdf was not opened, the open project is as it was: "), "{}", a.note);
        assert_eq!(a.project.list(), list);
    }
}
