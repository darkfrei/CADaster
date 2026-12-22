// what can be tested without Windows: the texts, the way to the window, what is done with the
// chosen path, and that nothing but the person's hand opens a window
use super::*;
use crate::settings::Settings;

const PLATE: &str = "size 1000 700; part name \"Wall hook\"; rect from 0 0 to 40 30; extrude height 20";

fn app(script: &str) -> App {
    let mut a = App::new(Settings::defaults());
    a.script(script).unwrap();
    a
}

// an app in a window that has file windows, in the middle of a click
fn by_hand(script: &str) -> App {
    let mut a = app(script);
    a.script("set files.dialog system").unwrap();
    a.file_windows = true;
    a
}

// a folder of its own for one test, removed at the end
struct Dir(PathBuf);
impl Dir {
    fn new(name: &str) -> Dir {
        let d = std::env::temp_dir().join(format!("cadaster-dialog-{}-{name}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        Dir(d)
    }
}
impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn paths_go_to_windows_and_back() {
    let long = format!("C:\\{}\\x.step", "a".repeat(300));
    for p in ["C:\\Program Files\\my parts\\Wall hook.1.cadaster-part", "D:\\Größe\\Übermaß äöüß.step", "E:\\Проекты\\Деталь 1.cadaster", long.as_str(), ""] {
        let w = wide(p);
        assert_eq!(w.last(), Some(&0));
        assert_eq!(from_wide(&w).unwrap(), p);
        // the buffer is longer than the path; what lies behind the first NUL does not count
        let mut buf = vec![0x41u16; 32768];
        buf[..w.len()].copy_from_slice(&w);
        assert_eq!(from_wide(&buf).unwrap(), p);
    }
    assert!(from_wide(&[0xd800, 0x41, 0]).is_err());
}

#[test]
fn the_list_of_file_types_has_whole_pairs_and_two_nuls_at_the_end() {
    let t = filter_text(&[("CADaster project (*.cadaster)", "*.cadaster"), ALL]);
    assert_eq!(String::from_utf16(&t).unwrap(), "CADaster project (*.cadaster)\0*.cadaster\0All files\0*.*\0\0");
    let a = app(PLATE);
    for what in [What::SaveProject, What::SavePart, What::SaveStep(None), What::SaveStl(None), What::Open, What::OpenStep, What::Insert] {
        let t = filter_text(a.file_ask(what).filter);
        assert!(t.ends_with(&[0, 0]) && !t[..t.len() - 1].ends_with(&[0, 0]));
        let parts: Vec<&[u16]> = t[..t.len() - 2].split(|c| *c == 0).collect();
        assert!(parts.len() % 2 == 0 && parts.iter().all(|p| !p.is_empty()));
    }
}

#[test]
fn a_saved_file_always_has_its_ending() {
    let end = |p: &str, e: &[&str]| with_ending(Path::new(p), e).to_string_lossy().into_owned();
    let part = [".cadaster-part"];
    assert_eq!(end("/a/Part.1", &part), "/a/Part.1.cadaster-part");
    assert_eq!(end("/a/Part.1.cad", &part), "/a/Part.1.cadaster-part");
    assert_eq!(end("/a/Part.CADASTER-PART", &part), "/a/Part.CADASTER-PART");
    assert_eq!(end("/a.b/Größe", &part), "/a.b/Größe.cadaster-part");
    assert_eq!(end("/a/ж", &part), "/a/ж.cadaster-part");
    let step = [".step", ".stp"];
    assert_eq!(end("/a/x.stp", &step), "/a/x.stp");
    assert_eq!(end("/a/x.ste", &step), "/a/x.step");
}

#[test]
fn the_setting() {
    let mut a = app("");
    assert_eq!(a.set.s("files.dialog"), if cfg!(windows) { "system" } else { "typed" });
    a.script("set files.dialog system").unwrap();
    assert_eq!(a.set.s("files.dialog"), "system");
    a.script("set files.dialog sometimes").unwrap();
    assert!(a.note.contains("one of system, typed") && a.set.s("files.dialog") == "system", "{}", a.note);
    // typed: no window, also by hand
    a.script("set files.dialog typed").unwrap();
    a.file_windows = true;
    a.key(']');
    assert!(a.file_window.is_none() && a.asking.is_some());
}

#[test]
fn a_script_and_a_macro_never_open_a_window() {
    let mut a = app(PLATE);
    let name = format!("dialog-test-{}", std::process::id());
    a.script(&format!("set files.dialog system; ui file.save_part; type {name}; key enter")).unwrap();
    assert!(a.file_window.is_none() && a.note.starts_with("saved "), "{}", a.note);
    let file = crate::places::parts(&a.folder()).join(format!("{name}.cadaster-part"));
    let text = std::fs::read_to_string(&file).unwrap();
    let _ = std::fs::remove_file(&file);
    assert!(text.starts_with("# CADaster part Wall hook.1"), "{text}");
    for id in ["file.save_as", "file.save_part"] {
        assert!(a.run(&format!("ui {id}")) && a.asking.take().is_some() && a.file_window.is_none());
    }
    // a macro started by a click: its lines run on without the person
    let file = crate::places::macro_file(&a.folder(), &name);
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(&file, "ui file.save_as\n").unwrap();
    (a.swin.files, a.file_windows) = (true, true);
    let ok = a.run(&format!("macro {name}"));
    let _ = std::fs::remove_file(&file);
    assert!(ok && a.asking.is_some() && a.file_window.is_none() && a.file_windows, "{}", a.note);
}

#[test]
fn a_click_asks_for_the_window_and_the_name_is_suggested() {
    let mut a = by_hand(PLATE);
    let mut ask_of = |id: &str| {
        a.run(&format!("ui {id}"));
        let what = a.file_window.take().unwrap_or_else(|| panic!("{id}: {}", a.note));
        assert!(a.asking.is_none() && a.popup.is_none());
        let k = a.file_ask(what);
        (k.save, k.folder.file_name().unwrap().to_string_lossy().into_owned(), k.name)
    };
    let s = String::from;
    assert_eq!(ask_of("file.save_as"), (true, s("projects"), s("Project.cadaster")));
    assert_eq!(ask_of("file.save_part"), (true, s("parts"), s("Wall hook.1.cadaster-part")));
    assert_eq!(ask_of("file.save_step"), (true, s("exports"), s("Wall_hook_1.step")));
    assert_eq!(ask_of("file.save_stl"), (true, s("exports"), s("Wall_hook_1.stl")));
    assert_eq!(ask_of("file.open"), (false, s("projects"), s("")));
    assert_eq!(ask_of("file.open_step"), (false, s("import-step"), s("")));
    assert_eq!(ask_of("file.insert_part"), (false, s("parts"), s("")));
    // no body: no window, the answer of before
    let mut a = by_hand("size 1000 700; part name Empty");
    a.run("ui file.save_step");
    assert!(a.file_window.is_none() && a.note.starts_with('!'), "{}", a.note);
}

#[test]
fn cancel_changes_nothing() {
    let mut a = by_hand(PLATE);
    let before = a.project_text();
    ask(&mut a, What::SavePart, &mut |_| Ok(None));
    assert_eq!(a.note, "nothing saved");
    ask(&mut a, What::Open, &mut |_| Ok(None));
    assert_eq!(a.note, "nothing opened");
    ask(&mut a, What::Open, &mut |_| Err(String::from("error 1")));
    assert!(a.note.starts_with("! error 1"));
    assert_eq!(a.project_text(), before);
}

#[test]
fn files_go_where_the_person_says_and_come_back() {
    let d = Dir::new("round");
    let mut a = by_hand(PLATE);
    let mut save = |what, name: &str| {
        let to = d.0.join(name);
        ask(&mut a, what, &mut |_| Ok(Some(to.clone())));
        assert!(a.note.starts_with("saved ") && a.note.is_ascii(), "{}", a.note);
    };
    save(What::SaveProject, "Größe 1");
    save(What::SavePart, "Деталь Haken.1");
    save(What::SaveStep(Some(0)), "h.stp");
    save(What::SaveStep(None), "all.step");
    save(What::SaveStl(Some(0)), "h.stl");
    assert_eq!(a.file_ask(What::SaveProject).name, "Größe 1.cadaster");
    let mut names: Vec<String> = std::fs::read_dir(&d.0).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
    names.sort();
    assert_eq!(names, ["all.step", "h.stl", "h.stp", "Größe 1.cadaster", "Деталь Haken.1.cadaster-part"].map(String::from).iter().cloned().collect::<std::collections::BTreeSet<_>>().into_iter().collect::<Vec<_>>());

    let mut b = by_hand("size 1000 700");
    let open = |b: &mut App, what, name: &str| ask(b, what, &mut |_| Ok(Some(d.0.join(name))));
    open(&mut b, What::Open, "Größe 1.cadaster");
    assert!(b.note.contains("opened"), "{}", b.note);
    // (a new project takes the up axis of the settings first)
    assert_eq!(b.project_text().replace("up axis y\n", ""), a.project_text());
    assert_eq!(b.file_ask(What::SaveProject).name, "Größe 1.cadaster");
    let rows = b.project.nodes.len();
    open(&mut b, What::Insert, "Деталь Haken.1.cadaster-part");
    assert!(b.note.contains("inserted") && b.project.nodes.len() == rows + 1, "{}", b.note);
    assert!(b.project.nodes[rows].name.ends_with("Haken.1"), "{}", b.project.nodes[rows].name);
    open(&mut b, What::OpenStep, "h.stp");
    assert!(b.project.nodes.len() > rows + 1, "{}", b.note);
    // a file of another kind does not cost the open project
    let text = b.project_text();
    open(&mut b, What::Open, "all.step");
    assert!(b.note.starts_with("! ") && b.project_text() == text, "{}", b.note);
}

#[test]
fn a_file_that_is_there_is_asked_about_under_its_whole_name() {
    let d = Dir::new("there");
    let mut a = by_hand(PLATE);
    let full = d.0.join("x.cadaster-part");
    std::fs::write(&full, "old").unwrap();
    let mut asks = vec![];
    ask(&mut a, What::SavePart, &mut |k| {
        asks.push((k.folder.clone(), k.name.clone()));
        Ok(if asks.len() == 1 { Some(d.0.join("x")) } else { None })
    });
    assert_eq!(asks[1], (d.0.clone(), String::from("x.cadaster-part")));
    assert_eq!((a.note.as_str(), std::fs::read_to_string(&full).unwrap().as_str()), ("nothing saved", "old"));
}

// the typed way: letters reach the field in the real window too, and the field is seen
#[test]
fn a_typed_name_has_a_framed_field() {
    let mut a = app(PLATE);
    let picture = |a: &mut App| {
        let c = a.frame();
        let mut px = vec![0u32; c.w * c.h];
        crate::soft::paint(&c, &mut px);
        let (x, y) = (a.tree_w() as usize, a.bar_h() as usize);
        let mark = a.col("active_mark");
        let framed = (y..y + 56).flat_map(|r| px[r * c.w + x..(r + 1) * c.w].to_vec()).filter(|p| *p == mark).count();
        (framed, px)
    };
    let none = picture(&mut a).0;
    assert!(!a.typing_name());
    a.script("ui file.save_part").unwrap();
    assert!(a.typing_name());
    let empty = picture(&mut a);
    assert!(empty.0 > none + 1000, "{} {none}", empty.0);
    a.text("Hook");
    assert!(picture(&mut a).1 != empty.1);
    a.text(&"long name ".repeat(9));
    picture(&mut a);
    a.key('\x1b');
    assert!(!a.typing_name() && picture(&mut a).0 == none);
}
