// nothing the person made is lost: a refused undo, a refused line, a file that cannot be read,
// a file that stops being right half way, a disk that is full
use crate::app::App;
use crate::project::Kind;
use crate::settings::Settings;

const BLOCK: &str = "rect from 0 0 to 40 30; extrude height 10";

fn app(script: &str) -> App {
    let mut a = App::new(Settings::defaults());
    a.script(&format!("size 1000 700; {script}")).unwrap();
    a
}

/// all that a refused line must leave alone
fn state(a: &App) -> String {
    let volumes: Vec<String> = a.project.placed.iter().map(|p| p.as_ref().map_or(String::from("-"), |p| format!("{:.6} {} {:?}", p.volume, p.faces, p.middle))).collect();
    format!("{}\n--\n{}\n--\n{volumes:?}\n{:?}\n{}", a.project.recipe().join("\n"), a.project.list(), (&a.picked, &a.picks), a.project.inner())
}

/// (spiky-amphora.cdf takes half a minute each time: it has a slow test of its own in applying_tests.rs)
fn examples() -> Vec<(String, String)> {
    let base = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples");
    let mut all = vec![];
    for dir in [base.clone(), base.join("sheets")] {
        for e in std::fs::read_dir(dir).unwrap().flatten().filter(|e| e.path().extension().is_some_and(|x| x == "cdf") && e.file_name() != "spiky-amphora.cdf") {
            all.push((e.file_name().to_string_lossy().into_owned(), std::fs::read_to_string(e.path()).unwrap()));
        }
    }
    all.sort();
    assert!(all.len() >= 37, "only {} examples were found", all.len());
    all
}

fn lines(text: &str) -> Vec<&str> {
    text.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')).collect()
}

// ---------------------------------------------------------------- undo

#[test]
fn a_refused_undo_changes_nothing() {
    // only a choice in the log: there is nothing to undo, and the log stays
    let mut a = app("");
    a.project.log_push("activate root");
    let was = state(&a);
    assert!(!a.run("undo") && a.note.contains("nothing to undo"), "{}", a.note);
    assert_eq!(state(&a), was);
    // a line in the log that cannot be run again
    let mut a = app(BLOCK);
    a.project.log_push("fillet radius 1000 edge 1");
    a.project.log_push("place row \"Part.1\" dx 5");
    a.run("select row Part");
    let was = state(&a);
    assert!(!a.run("undo"), "{}", a.note);
    assert_eq!(state(&a), was);
    assert!(a.note.contains("fillet radius 1000 edge 1") && a.note.contains("Nothing is changed"), "{}", a.note);
    // and the project is worked on as before
    assert!(a.run("part name Next") && a.project.recipe().len() == 5, "{}", a.note);
}

#[test]
fn a_refused_undo_inside_a_part_changes_nothing() {
    let mut a = app(BLOCK);
    let part = a.project.part;
    let Kind::Part(d) = &mut a.project.nodes[part].kind else { panic!() };
    let good = d.history().len();
    d.history_push("fillet radius 1000 edge 1");
    d.history_push("material steel");
    let was = (d.history().to_vec(), d.part.as_ref().unwrap().volume, d.sketches().0.len());
    assert!(d.run("undo").is_err());
    assert_eq!((d.history().to_vec(), d.part.as_ref().unwrap().volume, d.sketches().0.len()), was);
    assert!(good + 2 == was.0.len());
}

// ---------------------------------------------------------------- a refused line

/// lines that must be refused, with the rows of the project written in
fn wrong_lines(a: &App) -> Vec<String> {
    let rows = |sketch: bool| -> Vec<String> { (0..a.project.nodes.len()).filter(|&i| matches!(a.project.nodes[i].kind, Kind::Part(_)) && a.project.is_sketch(i) == sketch).map(|i| a.project.name_of(i)).collect() };
    let (parts, sketches) = (rows(false), rows(true));
    let p = parts.first().cloned().unwrap_or(String::from("\"Part.1\""));
    let q = parts.last().cloned().unwrap_or(p.clone());
    let s = sketches.first().cloned().unwrap_or(String::from("\"Sketch.1\""));
    let none = "\"No such row\"";
    [
        "extrude height 0", "extrude height abc", "extrude height 5 angle 95", "rect from 0 0", "circle at 0 0 radius -5", "circle at 0 0 radius 0", "poly points 0 0 1", "poly points 0 0 10 0",
        "ngon center 0 0 sides 2 radius 5", "spline points 0 0 5 5", "spline points 0 0 9 0 9 9 start_along line 999", "ellipse radii 5 5", "parabola vertex 0 0 focus 0 1", "conic from 0 0 to 9 0 apex 5 0", "poly points 0 0 9 0 spline 1", "curves 1 0 0 4 1 2", "len line 999 length 5", "dia circle 999 diameter 5", "moveline line 999 by 1 1", "roundcorner line 999 0 radius 1", "fillet radius 100000 edge 1", "fillet radius 1 edge 99999", "fillet radius -1 edge 1",
        "fillet change step 99 radius 2", "chamfer size 100000 edge 1", "chamfer size 1 edge 99999", "chamfer size -1 edge 1", "chamfer size 1 size2 0 edge 1", "chamfer change step 99 size 2", "chamfer remove step 99", "chamfer edge 1", "fillet remove step 99", "cut row P by P", "cut row P by N", "cut row P by S", "fuse row P with N", "combine row N off", "rename row N to X", "rename row P", "hide row P N", "hide row N", "delete row N", "delete face 99999", "delete face", "delete face near 1 2", "delete face edge 99999", "delete face -1", "move face 99999 by 0 0 1 row P", "move face 0 by 0 0 row P", "move face 0 by 0 0 0 row P", "move face by 0 0 1", "move face near 1 2 by 0 0 1", "move face 0 by 0 0 1 row N", "move face 0 by 0 0 1 row S", "move face 0 1 2 3 4 5 by 0 0 1 row P", "extrude height 0 cut anywhere", "extrude height 5 cut anywhere row N",
        "delete row P N", "show row Q P N", "place row P N dx 5", "place row P dx abc", "turn row P axis q angle 5", "copy row N", "copy row P N", "instance row P S", "move row P to P", "move row Q P to S", "color hex #zzzzzz row P", "color hex #112233 row P N",
        "color hex #112233 row P S N", "material name steel row P N", "part set row P", "part set row P N material steel", "part set row S material steel", "part set row P density 0", "part set row P color red", "part set part 99 article 1", "replace row P", "replace row P with part 99", "replace row P with fasteners.bolt size M7 length 5", "replace row P with rect", "replace row S with fasteners.nut diameter 8 pitch 1.25 across_flats 13 height 6.8", "replace row P except P with fasteners.nut diameter 8 pitch 1.25 across_flats 13 height 6.8", "replace row P N with row Q", "replace row P with row N", "mirror plane ab row P", "mirror plane xy row P N", "mirror plane xy row P P N", "lay plane xy row P N", "join row P mark none to Q to_mark none", "fix row P on Q mark none", "fix row P N off", "eye sketches off row P N",
        "sketch cut on 99 face top", "sketch origin 0 0 0 normal 0 0 0", "make height 10 sketches N", "make height 5 regions 99", "step.open file \"/no/such/file.step\"", "sheet.flange sides 99 angle 90 height 20", "sheet.plate thickness 0 radius 1 k 0.4", "sheet.flat row N", "sheet.box part N base bottom",
        "sheet.tray width 0 depth 10 height 5", "fasteners.bolt size M999 length 10", "hole diameter -1 from 0 to 10", "hole diameter 5 from 5 to 5", "revolve regions 99", "helix pitch 0 turns 2", "chamfer width 100000 angle 45", "edit sketch 99", "history extrude height 0", "up axis x", "activate row N", "aux line 999 on",
        "table nothing", "set no.such.key", "frobnicate 3", "mark name A", "undo 3 4", "measure angle edge 99999", "measure angle face 1", "measure angle edge 1 N", "measure distance edge 99999 face 1 top", "measure distance edge 1 N face 1 top", "measure", "angle edge 1", "chamfer", "chamfer angle 30", "conecut angle 95",
    ]
    .iter()
    .map(|l| l.split(' ').map(|w| match w { "P" => p.as_str(), "Q" => q.as_str(), "S" => s.as_str(), "N" => none, w => w }).collect::<Vec<_>>().join(" "))
    .collect()
}

/// runs an example and feeds it every wrong line; what was not refused, and what changed
fn feed(name: &str, text: &str) -> (usize, Vec<String>) {
    let mut a = app(&lines(text).join("; "));
    let mut bad = vec![];
    let mut refused = 0;
    for l in wrong_lines(&a) {
        let was = state(&a);
        let ok = a.run(&l);
        let now = state(&a);
        if ok {
            // a line this example allows: taken back, so that the next one meets the same project
            println!("allowed in {name}: {l} -> {}", a.note);
            if now != was {
                assert!(a.run("undo"), "{name}: undo of {l}: {}", a.note);
            }
            continue;
        }
        refused += 1;
        if now != was {
            let (x, y): (Vec<&str>, Vec<&str>) = (was.lines().collect(), now.lines().collect());
            let first = x.iter().zip(&y).find(|(x, y)| x != y).map(|(x, y)| format!("{x} => {y}")).unwrap_or(format!("{} lines, now {}", x.len(), y.len()));
            bad.push(format!("{name}: {l} ({}): {}", a.note, first.chars().take(300).collect::<String>()));
            a = app(&lines(text).join("; "));
        }
    }
    (refused, bad)
}

#[test]
fn a_refused_line_changes_nothing_in_every_example() {
    let mut bad = vec![];
    for (name, text) in examples() {
        let t = std::time::Instant::now();
        let (refused, b) = feed(&name, &text);
        println!("{name}: {refused} refused, {:?}", t.elapsed());
        assert!(refused >= 30, "{name}: only {refused} lines were refused");
        bad.extend(b);
    }
    assert!(bad.is_empty(), "{} lines changed something:\n{}", bad.len(), bad.join("\n"));
}

#[test]
fn a_cut_that_meets_nothing_changes_nothing() {
    let mut a = app(&format!("{BLOCK}; sketch xy; rect from 100 0 to 110 10; extrude height 5; part name Empty"));
    let was = state(&a);
    for l in ["cut row Part.1 by Part.2", "common row Part.1 with Part.2", "cut row Part.1 by Empty", "cut row Empty by Part.1"] {
        if !a.run(l) {
            assert_eq!(state(&a), was, "{l}");
        } else {
            println!("allowed: {l} -> {}", a.note);
            assert!(a.run("undo") && state(&a) == was, "{l}: {}", a.note);
        }
    }
}

#[test]
fn a_sketch_plane_without_a_normal_and_undo_with_a_number_are_refused() {
    let mut a = app(BLOCK);
    let was = state(&a);
    for l in ["sketch origin 0 0 0 normal 0 0 0", "undo 3", "delete row \"Part.1\" \"No such row\""] {
        assert!(!a.run(l), "{l}: {}", a.note);
        assert_eq!(state(&a), was, "{l}");
    }
}

// ---------------------------------------------------------------- files

fn folder(name: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("cadaster-safe-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn names_in(d: &std::path::Path) -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(d).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
    v.sort();
    v
}

#[test]
fn a_file_is_written_whole_or_not_at_all() {
    let d = folder("write");
    let f = d.join("a.txt");
    crate::keeping::write(&f, "one").unwrap();
    crate::keeping::write(&f, "two").unwrap();
    assert_eq!((std::fs::read_to_string(&f).unwrap().as_str(), names_in(&d)), ("two", vec![String::from("a.txt")]));
    // the new text cannot be written (its file cannot be made): the old one is there, nothing else
    let long = d.join("x".repeat(250));
    std::fs::write(&long, "old").unwrap();
    assert!(crate::keeping::write(&long, "new").is_err());
    assert_eq!(std::fs::read_to_string(&long).unwrap(), "old");
    // the name cannot be taken (a folder has it): the file with the new text does not stay behind
    std::fs::create_dir(d.join("folder")).unwrap();
    std::fs::write(d.join("folder/in"), "").unwrap();
    assert!(crate::keeping::write(d.join("folder"), "new").is_err());
    let mut p = std::fs::metadata(&f).unwrap().permissions();
    p.set_readonly(true);
    std::fs::set_permissions(&f, p).unwrap();
    assert!(crate::keeping::write(&f, "three").is_err());
    assert_eq!(std::fs::read_to_string(&f).unwrap(), "two");
    assert_eq!(names_in(&d).len(), 3, "{:?}", names_in(&d));
    // the person is told, and the project file is the one before
    let mut a = app("");
    a.home = Some(long.clone());
    assert!(a.run("part name A") && a.note.contains("! the project file was not written, the one before is as it was"), "{}", a.note);
    assert_eq!(std::fs::read_to_string(&long).unwrap(), "old");
    std::fs::remove_dir_all(d).unwrap();
}

#[test]
fn a_working_project_that_cannot_be_read_is_never_written_over() {
    let d = folder("home");
    let home = d.join("project.cadaster");
    let good = format!("{}\npart name Next\n", App::FILE_HEAD);
    let files: [Vec<u8>; 4] = [
        b"# CADaster project, format 1\nrect 0 0 10 10\n".to_vec(),
        b"# CADaster project, format 3\npart name New\n".to_vec(),
        [good.as_bytes(), &[0xff, 0xfe, 0, 1]].concat(),
        b"this is a letter\nand no project\n".to_vec(),
    ];
    for (n, text) in files.iter().enumerate() {
        std::fs::write(&home, text).unwrap();
        let mut a = app("");
        assert!(a.open_home(home.clone()), "{n}");
        let kept = format!("project.cadaster.unreadable-{}", n + 1);
        assert!(a.note.contains(&kept) && a.note.starts_with("! project.cadaster was not opened"), "{}", a.note);
        // the next command writes a project of its own, the old file is whole
        assert!(a.run("part name Mine"), "{}", a.note);
        assert_eq!(&std::fs::read(d.join(kept)).unwrap(), text);
        assert!(std::fs::read_to_string(&home).unwrap().contains("part name Mine"));
    }
    // no file yet: nothing to say; a good one is read
    let mut a = app("");
    assert!(!a.open_home(d.join("none.cadaster")) && a.home.is_some() && a.note.is_empty(), "{}", a.note);
    std::fs::write(&home, &good).unwrap();
    assert!(!a.open_home(home.clone()) && a.note == "project.cadaster read: 1 commands" && a.project.nodes.len() == 1, "{}", a.note);
    assert_eq!(names_in(&d).len(), 5);
    std::fs::remove_dir_all(d).unwrap();
}

#[test]
fn a_file_that_cannot_be_opened_leaves_the_open_project_as_it_was() {
    let d = folder("open");
    let mut a = app(BLOCK);
    a.set.put_quiet("files.open_into", "replace");
    a.home = Some(d.join("project.cadaster"));
    a.keep();
    a.project_name = Some(String::from("Mine"));
    std::fs::write(d.join("project-old.cadaster"), "older").unwrap();
    let (was, text) = (state(&a), std::fs::read_to_string(d.join("project.cadaster")).unwrap());
    for (name, bad) in [("one.cadaster", &b"# CADaster project, format 1\npart\n"[..]), ("two.cadaster", b"# CADaster project, format 9\npart\n"), ("three.txt", b"dear reader\n"), ("four.cadaster", &[0xff, 0xff])] {
        std::fs::write(d.join(name), bad).unwrap();
        a.open_project_file(&d.join(name), name);
        assert!(a.note.starts_with(&format!("! {name} was not opened, the open project is as it was")), "{}", a.note);
        assert!(state(&a) == was && a.project_name.as_deref() == Some("Mine"), "{name}");
        assert_eq!(std::fs::read_to_string(d.join("project.cadaster")).unwrap(), text);
        assert_eq!(std::fs::read_to_string(d.join("project-old.cadaster")).unwrap(), "older");
    }
    // the old project cannot be kept: nothing takes its place
    std::fs::remove_file(d.join("project-old.cadaster")).unwrap();
    std::fs::create_dir_all(d.join("project-old.cadaster/in")).unwrap();
    std::fs::write(d.join("good.cadaster"), "part name Other\n").unwrap();
    a.open_project_file(&d.join("good.cadaster"), "good.cadaster");
    assert!(a.note.contains("could not be kept") && state(&a) == was, "{}", a.note);
    std::fs::remove_dir_all(d.join("project-old.cadaster")).unwrap();
    // a good one
    a.open_project_file(&d.join("good.cadaster"), "good.cadaster");
    assert!(a.note.starts_with("good.cadaster opened: 1 commands") && a.project_name.as_deref() == Some("good"), "{}", a.note);
    assert_eq!(std::fs::read_to_string(d.join("project-old.cadaster")).unwrap(), text);
    assert!(std::fs::read_to_string(d.join("project.cadaster")).unwrap().contains("Other"));
    std::fs::remove_dir_all(d).unwrap();
}

#[test]
fn settings_that_are_not_understood_are_kept_beside() {
    let d = folder("settings");
    let _ = Settings::load(&d);
    let f = crate::places::settings_file(&d, "settings-interface.lua");
    let bad = "view = {\n  theme = \"light\",\n";
    std::fs::write(&f, bad).unwrap();
    let s = Settings::load(&d);
    assert!(s.problem.as_deref().is_some_and(|p| p.contains("settings-interface.lua.unreadable-1")), "{:?}", s.problem);
    assert_eq!(std::fs::read_to_string(f.with_file_name("settings-interface.lua.unreadable-1")).unwrap(), bad);
    // no text at all: left alone
    std::fs::write(&f, [0xff, 0xff]).unwrap();
    let s = Settings::load(&d);
    assert!(s.problem.as_deref().is_some_and(|p| p.contains("cannot be read")), "{:?}", s.problem);
    assert_eq!(std::fs::read(&f).unwrap(), [0xff, 0xff]);
    std::fs::remove_dir_all(d).unwrap();
}

// ---------------------------------------------------------------- a file with refused lines

#[test]
fn a_refused_line_of_a_file_is_kept_and_the_rest_is_read() {
    let d = folder("held");
    let home = d.join("project.cadaster");
    // Part.1 gets a fillet that is too large, and a cut after it; Part.2 and Part.3 have nothing to
    // do with it; then a line on Part.1, one on Part.2
    let text = format!("{}\n{BLOCK1}\nfillet radius 1000 edge 1\nsketch cut on 1 face top\ncircle at 10 10 radius 3\nextrude height 4\nsketch xy\nrect from 100 0 to 110 10\nextrude height 5\nsketch xy\nrect from 200 0 to 210 10\nextrude height 6\ncolor hex #ff0000 row \"Part.1\"\nactivate row \"Part.2\"\nmaterial name Steel row \"Part.2\"\n", App::FILE_HEAD, BLOCK1 = BLOCK.replace("; ", "\n"));
    std::fs::write(&home, &text).unwrap();
    let mut a = app("");
    assert!(a.open_home(home.clone()));
    assert!(a.note.contains("read: 11 commands") && a.note.contains("4 lines were refused") && a.note.contains("fillet radius 1000 edge 1") && a.note.contains("project.cadaster.unreadable-1"), "{}", a.note);
    assert_eq!(std::fs::read_to_string(d.join("project.cadaster.unreadable-1")).unwrap(), text);
    let volume = |a: &App, n: &str| a.project.placed[a.project.find(n).unwrap()].as_ref().unwrap().volume;
    assert_eq!([volume(&a, "Part.1"), volume(&a, "Part.2"), volume(&a, "Part.3")].map(f64::round), [12000.0, 500.0, 600.0]);
    assert!(a.run("refused") && a.note.starts_with("lines refused when the project was opened: 4.") && a.note.contains("\nextrude height 4 -> "), "{}", a.note);
    // every line is still in the file, in its place, and the next opening is the same without a new copy
    assert!(a.run("part name New"), "{}", a.note);
    let now = std::fs::read_to_string(&home).unwrap();
    for l in lines(&text) {
        assert!(now.contains(l), "{l} is gone:\n{now}");
    }
    let mut b = app("");
    assert!(!b.open_home(home.clone()) && b.note.contains("4 lines were refused"), "{}", b.note);
    assert_eq!((b.project_text(), b.project.list(), b.project.inner()), (a.project_text(), a.project.list(), a.project.inner()));
    // undo takes back what was done, never a refused line
    let refused = a.project.refused_lines();
    while a.run("undo") {
        assert_eq!(a.project.refused_lines(), refused);
    }
    assert!(a.note.contains("nothing to undo") && a.project.recipe().len() == 4, "{:?}", a.project.recipe());
    std::fs::remove_dir_all(d).unwrap();
}

/// reads a project and refuses its line `bad`, whatever it is
fn load_but(text: &[&str], bad: usize) -> App {
    let mut a = app("");
    a.project.refuse_at = Some(bad);
    let _ = a.load(&text.join("\n"));
    a.project.refuse_at = None;
    a
}

/// whichever line of an example is refused: the rows that are there and not marked as incomplete
/// are the rows of the whole project, no other
fn hurt(name: &str, text: &str, bad: &mut Vec<String>) -> [usize; 2] {
    let whole = app(&lines(text).join("; "));
    let log: Vec<&str> = whole.project.recipe().iter().map(String::as_str).collect();
    let mut count = [0, 0];
    // (the bearing block takes seconds to open, twice for each line: every seventh of its lines)
    let every = if name.starts_with("bearing-block") { 7 } else { 1 };
    for i in (0..log.len()).step_by(every) {
        let a = load_but(&log, i);
        let kept: Vec<&str> = a.project.recipe().iter().map(|l| l.strip_prefix("# refused: ").map_or(l.as_str(), |l| l.split(" ## ").next().unwrap())).collect();
        if kept != log {
            bad.push(format!("{name} without line {i}: lines are gone"));
        }
        // a row that was not renamed or deleted is there under its old name
        let left = if log[i].starts_with("rename ") || log[i].starts_with("delete row ") { crate::pairs::word_value(log[i], "row").unwrap().trim_matches('"').to_string() } else { String::new() };
        for (k, n) in a.project.nodes.iter().enumerate().filter(|n| n.1.name != left) {
            let Some(j) = whole.project.nodes.iter().position(|m| m.name == n.name) else {
                bad.push(format!("{name} without line {i} ({}): {} is a row the project never had", log[i], n.name));
                continue;
            };
            count[0] += 1;
            if a.project.doubts().contains(&n.name) {
                continue;
            }
            let own = |p: &crate::project::Project, k: usize| match &p.nodes[p.owner(k)].kind {
                // (what other parts do to it is another matter: they may be the ones that are missing)
                Kind::Part(d) if d.untouched() && d.negative.is_none() => Some((d.history().join("; "), d.part.as_ref().map(|p| format!("{:.6}", p.volume)))),
                _ => None,
            };
            let (x, y) = (own(&a.project, k), own(&whole.project, j));
            if x.is_some() && y.is_some() && x != y {
                bad.push(format!("{name} without line {i} ({}): {} is {x:?}, not {y:?}", log[i], n.name));
            }
            count[1] += 1;
        }
        // the marks are the project: read again it is the same
        let mut b = app("");
        b.load(&a.project_text()).unwrap();
        if (b.project_text(), b.project.inner()) != (a.project_text(), a.project.inner()) {
            bad.push(format!("{name} without line {i} ({}): read again it is another project", log[i]));
        }
    }
    count
}

#[test]
#[ignore = "slow"]
fn whatever_line_of_an_example_is_refused_the_other_rows_are_right_or_not_there() {
    let mut bad = vec![];
    for (name, text) in examples() {
        let t = std::time::Instant::now();
        let n = hurt(&name, &text, &mut bad);
        println!("{name}: {} rows, {} complete, {:?}", n[0], n[1], t.elapsed());
    }
    assert!(bad.is_empty(), "{} faults:\n{}", bad.len(), bad.join("\n"));
}

#[test]
fn whatever_line_is_refused_the_other_rows_are_right_or_not_there() {
    let mut bad = vec![];
    // the things the examples do not hold
    let more = "part name A; rect from 0 0 to 10 10; extrude height 5; part; sketch xy; rect from 20 0 to 30 10; rect from 40 0 to 50 10; extrude height 6; sketch cut on 1 face top; circle at 45 5 radius 2; extrude height 2; copy row \"A.1\"; instance row \"A.1\"; assembly name Frame; part; sketch xz; rect from 0 0 to 5 5; extrude height 7; rename row \"A.1\" to B; activate row \"B.1\"; fillet radius 1 edge 1; mirror plane yz row \"B.1\"; activate row \"Part.3\"; sketch xy; rect from 0 80 to 5 85; extrude height 8 regions 1; delete row \"Part.2\"; sketch xy; rect from 0 50 to 5 55; extrude height 3; circle at 100 100 radius 4; extrude height 2; fasteners.bolt size M8 length 30; sheet.tray width 100 depth 80 bend 90 20; pins.pin diameter 6 length 20; place row \"Bolt M8x30.1\" dx 500; place row \"A.2\" dx -5; cut row \"B.1\" by \"A.2\"; sketch xy; rect from 300 0 to 310 10; extrude height 9";
    // (every line of it goes through)
    let mut a = app("");
    for l in more.split("; ") {
        assert!(a.run(l), "{l}: {}", a.note);
    }
    hurt("more", &more.replace("; ", "\n"), &mut bad);
    assert!(bad.is_empty(), "{} faults:\n{}", bad.len(), bad.join("\n"));
}

#[test]
fn a_program_without_a_window_takes_what_the_window_wrote() {
    let d = folder("follow");
    let home = d.join("project.cadaster");
    let mut mcp = app("");
    mcp.open_home(home.clone());
    assert!(mcp.run("part name First"));
    let seen = crate::mcp::on_disk(&mcp);
    assert!(crate::mcp::follow(&mut mcp, &seen).is_none() && mcp.project.nodes.len() == 1);
    // a file with a refused line is read once, not again at every call
    let mut held = app("");
    std::fs::write(d.join("held.cadaster"), "part name A\nfillet radius 1 edge 1\n").unwrap();
    assert!(held.open_home(d.join("held.cadaster")));
    let same = crate::mcp::on_disk(&held);
    assert!(crate::mcp::follow(&mut held, &same).is_none() && names_in(&d).len() == 3, "{:?}", names_in(&d));
    // a window works on the same file, and is closed
    let mut window = app("");
    window.open_home(home.clone());
    assert!(window.run("part name Second"));
    assert!(crate::mcp::follow(&mut mcp, &seen).is_none() && mcp.project.nodes.len() == 2);
    assert!(mcp.run("part name Third"));
    assert!(std::fs::read_to_string(&home).unwrap().contains("Second"));
    // the file is no project any more: said, and not written over
    let seen = crate::mcp::on_disk(&mcp);
    std::fs::write(&home, "# CADaster project, format 7\npart\n").unwrap();
    assert!(crate::mcp::follow(&mut mcp, &seen).is_some_and(|t| t.contains("project.cadaster.unreadable-1") && t.ends_with("goes on")) && mcp.project.nodes.len() == 3);
    std::fs::remove_dir_all(d).unwrap();
}

// ---------------------------------------------------------------- set <key>

#[test]
fn set_with_a_key_alone_says_the_value() {
    let mut a = app(BLOCK);
    let was = state(&a);
    for (key, start, _) in Settings::all() {
        assert!(a.run(&format!("set {key}")), "{key}: {}", a.note);
        let first = if start.is_empty() { "empty" } else { start };
        assert!(a.note.starts_with(&format!("{key} is {first} (the starting value): ")), "{}", a.note);
    }
    a.script("set view.mouse right_turns").unwrap();
    assert!(a.run("set view.mouse") && a.note.starts_with("view.mouse is right_turns (the starting value is middle_turns)"), "{}", a.note);
    assert!(!a.run("set view.mice") && a.note.contains("there is no setting view.mice"), "{}", a.note);
    // with a value, typed: true words, not "there is no part"
    assert!(a.run("set view.mouse middle_turns") && a.note.starts_with("view.mouse: right_turns -> middle_turns"), "{}", a.note);
    assert_eq!(state(&a), was);
}
