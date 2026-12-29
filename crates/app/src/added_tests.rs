// a file opened into a project that is not empty is added (project_added.rs): nothing is lost, the log makes the same thing again,
// one undo takes it away
use crate::app::App;
use crate::project::Kind;
use crate::settings::Settings;
use std::path::PathBuf;

struct Dir(PathBuf);

impl Dir {
    fn new(name: &str) -> Dir {
        let d = std::env::temp_dir().join(format!("cadaster-added-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        Dir(d)
    }
    fn file(&self, name: &str, text: &str) -> PathBuf {
        let f = self.0.join(name);
        std::fs::write(&f, text).unwrap();
        f
    }
}

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn app(script: &str) -> App {
    let mut a = App::new(Settings::defaults());
    for l in script.lines().filter(|l| !l.trim().is_empty()) {
        assert!(a.run(l), "{l}: {}", a.note);
    }
    a
}

impl App {
    // the button Insert with this file
    fn add_file(&mut self, file: &std::path::Path) {
        self.insert_file(file, &file.file_name().unwrap().to_string_lossy());
    }
}

// everything a project is: the rows with their places, names, numbers and histories, the parts list, and the bodies
fn whole(a: &App) -> String {
    let bodies: Vec<String> = a.project.placed.iter().map(|p| p.as_ref().map_or(String::from("-"), |p| format!("{:?} {} {:?} {:?}", p.volume, p.faces, p.middle, p.not_cut))).collect();
    format!("{}\n{}\n{}\n{:?}", a.project.inner(), a.project.list(), bodies.join("\n"), a.project.trouble())
}

#[track_caller]
fn same(a: &str, b: &str, what: &str) {
    if let Some((x, y)) = a.lines().zip(b.lines()).find(|(x, y)| x != y) {
        let k = x.bytes().zip(y.bytes()).take_while(|(p, q)| p == q).count().saturating_sub(80);
        panic!("{what}:\n{}\n{}", String::from_utf8_lossy(&x.as_bytes()[k..x.len().min(k + 400)]), String::from_utf8_lossy(&y.as_bytes()[k..y.len().min(k + 400)]));
    }
    assert_eq!(a.lines().count(), b.lines().count(), "{what}");
}

fn volume(a: &App) -> f64 {
    a.project.placed.iter().flatten().map(|p| p.volume).sum()
}

// the text of the project opened anew gives the same project (`on_clash`: with another setting for names)
fn same_again(a: &App, on_clash: bool) {
    let mut b = App::new(Settings::defaults());
    if on_clash {
        b.set.put_quiet("names.number", "on_clash");
    }
    b.project.imports = a.project.imports.clone();
    b.load(&a.project_text()).unwrap();
    same(&whole(a), &whole(&b), "read again");
    assert_eq!(a.project.recipe(), b.project.recipe());
    assert_eq!(a.project_text(), b.project_text());
}

const PLATE: &str = "rect from 0 0 to 60 40\nextrude height 10\nsketch add on 1 face top\ncircle at 20 20 radius 5\nextrude height 4 add\nsketch xy\nrect from 0 0 to 5 5\nmake height 3\ninstance row \"Part.1\"\nplace row \"Part.1.1\" dx 100\nfasteners.bolt size M8 length 30\nplace row \"Part.1\" dx 0 dy 1 dz 0\ncut row \"Part.1\" by \"Part.2\"\nmaterial name \"Steel S235\" row \"Part.1\"\narray row \"Part.2\" line dx 10 count 3";

#[test]
fn names_that_clash_get_the_next_number_and_all_that_names_them_follows() {
    let d = Dir::new("names");
    let first = app(PLATE);
    let (cdf, cdg) = (d.0.join("plate.cdf"), d.0.join("plate.cdg"));
    let mut a = app(PLATE);
    assert!(a.save_project_to(&cdf) && a.save_project_to(&cdg));
    let (before, v, rows) = (whole(&a), volume(&a), a.project.nodes.len());
    a.add_file(&cdf);
    assert!(a.note.starts_with("added ") && a.note.contains("from plate.cdf"), "{}", a.note);
    assert_eq!(a.project.nodes.len(), 2 * rows, "{}", a.project.list());
    assert!((volume(&a) - 2.0 * v).abs() < 1e-6 * v, "{} {v}\n{}", volume(&a), a.project.list());
    let mut names: Vec<&String> = a.project.nodes.iter().map(|n| &n.name).collect();
    names.sort();
    names.dedup();
    assert_eq!(names.len(), 2 * rows);
    // the second plate is cut by the second tool, not by the first
    let tools: Vec<&String> = a.project.nodes.iter().filter_map(|n| if let Kind::Part(d) = &n.kind { d.combined.first().map(|c| &c.1) } else { None }).collect();
    assert!(tools.len() == 2 && tools[0] != tools[1], "{tools:?}");
    let entry = a.project.recipe().last().unwrap().clone();
    assert!(crate::project::is_added(&entry) && entry.lines().count() == 1 + first.project.recipe().len(), "{entry}");
    same_again(&a, false);
    same_again(&a, true);
    // the full file, without building anything: the same
    let mut b = app(PLATE);
    b.add_file(&cdg);
    assert!(b.note.starts_with("added ") && !b.note.contains("built anew"), "{}", b.note);
    same(&whole(&a), &whole(&b), "from the full file");
    // work goes on behind it, with the new names; then all of it is taken back
    assert!(a.run("color hex #c04020 row \"Part.1\"") && a.run("rect from 200 0 to 210 10") && a.run("extrude height 5"), "{}", a.note);
    same_again(&a, false);
    // the project with an added file is a file too: it is added, and its full file holds it
    let both = d.0.join("both.cdg");
    assert!(a.save_project_to(&both));
    let mut c = app(PLATE);
    c.add_file(&both);
    assert!(c.note.starts_with("added ") && !c.note.contains("built anew"), "{}", c.note);
    assert_eq!(c.project.nodes.len(), 3 * rows + 2, "{}", c.project.list());
    same_again(&c, false);
    let mut e = App::new(Settings::defaults());
    e.open_any(&both);
    assert!(e.note.contains(" opened: ") && !e.note.contains("built"), "{}", e.note);
    same(&whole(&a), &whole(&e), "project");
    for _ in 0..3 {
        assert!(a.run("undo"), "{}", a.note);
    }
    assert!(a.project.recipe().last().unwrap() == &entry && a.run("undo"), "{}", a.note);
    same(&whole(&a), &before, "undone");
}

#[test]
fn what_opens_where() {
    let d = Dir::new("where");
    let two = d.file("two.txt", "rect from 0 0 to 10 10\nextrude height 5\nsketch xy\ncircle at 0 0 radius 3\n");
    // an empty project is replaced; what was deleted counts as nothing
    let mut a = app("rect from 0 0 to 10 10\ndelete row \"Sketch.1\"");
    a.open_any(&two);
    assert!(a.note.contains("two.txt opened: 4 commands") && a.project.recipe().len() == 4, "{}", a.note);
    a.add_file(&two);
    assert!(a.note.starts_with("added to the project from two.txt: 1 part, 2 sketches: "), "{}", a.note);
    assert!(a.note.contains("Part.2 (in the file Part.1)"), "{}", a.note);
    assert_eq!(a.project.part_doc().name, "Part.2");
    // a sketch alone
    let line = d.file("line.cdf", "line from 0 0 to 10 0\n");
    a.add_file(&line);
    assert!(a.note.starts_with("added to the project from line.cdf: 1 sketch: Sketch.5"), "{}", a.note);
    assert_eq!(a.project.part_doc().name, "Part.2");
    // no project, and nothing in it: all stays
    let was = whole(&a);
    let bad = [d.file("bad.cdf", "nonsense 1 2\n"), d.file("empty.cdf", "# only a note\n"), d.file("not.cdg", "text"), d.file("new.cdf", "# CADaster project, format 9\nrect from 0 0 to 1 1\n"), d.0.join("gone.cdf")];
    for f in &bad {
        a.add_file(f);
        assert!(a.note.starts_with("! ") && a.note.contains("was not added, the open project is as it was"), "{}", a.note);
        same(&whole(&a), &was, "after a refusal");
    }
    // a line that is refused is kept, marked, in the entry
    let part = d.file("part.cdf", "rect from 0 0 to 10 10\nextrude height 5\nfillet edges 99 radius 1\ncolor hex #c04020 row \"Part.1\"\n");
    a.add_file(&part);
    assert!(a.note.starts_with("! added to the project from part.cdf: 1 part") && a.note.contains("1 line was of it refused") || a.note.contains("refused and kept"), "{}", a.note);
    assert!(a.project.recipe().last().unwrap().contains("\n| # refused: fillet"), "{:?}", a.project.recipe().last());
    same_again(&a, false);
    // the setting: in its place, or a question
    a.set.put_quiet("files.open_into", "ask");
    let n = a.project.nodes.len();
    a.open_any(&two);
    let items = a.popup.as_ref().unwrap().items.clone();
    assert!(a.project.nodes.len() == n && items.len() == 3, "{items:?}");
    a.popup_do("open_into", &items[2]);
    assert!(a.project.nodes.len() == n && a.note.starts_with("not opened"));
    a.open_any(&two);
    a.popup_do("open_into", &items[0]);
    assert_eq!(a.project.nodes.len(), n + 3, "{}", a.note);
    a.open_any(&two);
    a.popup = None;
    a.popup_do("open_into", &items[1]);
    // (in place: what is not saved is asked for)
    let items = a.popup.as_ref().unwrap().items.clone();
    a.popup_do("open_over", &items[1]);
    assert_eq!(a.project.nodes.len(), 3, "{}", a.note);
    a.set.put_quiet("files.open_into", "replace");
    a.open_any(&line);
    assert_eq!(a.project.nodes.len(), 1, "{}", a.note);
    // the line of the log is no command for a person
    assert!(!a.run("file.add file \"x.cdf\"") && a.note.contains("open file <name>"), "{}", a.note);
}

// every example is added to itself: all its names are taken. (without the vases and gears that take minutes)
#[test]
#[ignore = "slow"]
fn every_example_is_added_to_itself() {
    let mut count = 0;
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../examples");
    let mut files: Vec<PathBuf> = [root.clone(), root.join("sheets")].iter().flat_map(|d| std::fs::read_dir(d).unwrap().flatten().map(|e| e.path())).filter(|p| p.extension().is_some_and(|e| e == "cdf")).collect();
    files.sort();
    for f in files {
        let name = f.file_name().unwrap().to_string_lossy().into_owned();
        if ["vase-beads", "vase-ornament", "vase-ribs", "vase-with-holes", "gear-h", "gear-pair", "spiky-amphora"].iter().any(|n| name.starts_with(n)) {
            continue;
        }
        let mut a = App::new(Settings::defaults());
        a.open_any(&f);
        assert!(a.note.contains(" opened: "), "{}", a.note);
        let (v, rows, before) = (volume(&a), a.project.nodes.len(), whole(&a));
        a.add_file(&f);
        assert!(a.note.starts_with("added "), "{name}: {}", a.note);
        assert_eq!(a.project.nodes.len(), 2 * rows, "{name}");
        println!("{name}: {rows} rows, volume {v:.3} and {:.3}", volume(&a));
        let mut b = App::new(Settings::defaults());
        b.load(&a.project_text()).unwrap();
        same(&whole(&a), &whole(&b), &name);
        assert!(a.run("undo"), "{}", a.note);
        same(&whole(&a), &before, &name);
        count += 1;
    }
    assert!(count > 20);
}
