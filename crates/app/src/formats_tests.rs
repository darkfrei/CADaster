// the two file formats of a project (fullfile.rs, inner.rs): what is saved comes back, without building it when it
// is a .cdg; a damaged file is refused or built from its formula, never a wrong body and never a panic
use crate::app::App;
use crate::fullfile::{pack, preview, read_section, table};
use crate::settings::Settings;
use std::path::{Path, PathBuf};
use std::time::Instant;

struct Dir(PathBuf);

impl Dir {
    fn new(name: &str) -> Dir {
        let d = std::env::temp_dir().join(format!("cadaster-formats-{name}-{}", std::process::id()));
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

fn app(cmds: &str) -> App {
    let mut a = App::new(Settings::defaults());
    a.script("size 1000 700").unwrap();
    for c in cmds.split("; ").filter(|c| !c.is_empty()) {
        assert!(a.run(c), "{c}: {}", a.note);
    }
    a
}

/// (spiky-amphora.cdf takes half a minute each time: it has a slow test of its own in applying_tests.rs)
fn examples() -> Vec<(String, String)> {
    let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples");
    let mut all: Vec<(String, String)> = [base.clone(), base.join("sheets")].iter().flat_map(|d| std::fs::read_dir(d).unwrap().flatten()).filter(|e| e.path().extension().is_some_and(|x| x == "cdf") && e.file_name() != "spiky-amphora.cdf").map(|e| (e.file_name().to_string_lossy().into_owned(), std::fs::read_to_string(e.path()).unwrap())).collect();
    all.sort();
    assert!(all.len() >= 37, "{}", all.len());
    all
}

/// everything the rows are, their bodies by volume, faces, triangles
fn state(a: &App) -> String {
    let bodies: Vec<String> = a.project.placed.iter().map(|p| p.as_ref().map_or(String::from("-"), |p| format!("{:?} {} {} {} {:?} {}", p.volume, p.faces, p.triangles.len(), p.holes, p.middle, p.step.len()))).collect();
    format!("{}\n{}\n{}\n{}", a.project.recipe().join("\n"), a.project.list(), bodies.join("\n"), a.project.inner())
}

fn save(a: &mut App, path: &Path) {
    assert!(a.run(&format!("save file {}", path.display())) && a.note.starts_with("saved "), "{}", a.note);
}

/// opens it in a new program: the program, how often a body was made, milliseconds
fn open(path: &Path) -> (App, usize, f64) {
    let mut b = app("");
    let (n, t) = (crate::doc::rebuilds(), Instant::now());
    b.open_any(path);
    let ms = t.elapsed().as_secs_f64() * 1e3;
    (b, crate::doc::rebuilds() - n, ms)
}

const BLOCK: &str = "part name Block; rect from 0 0 to 40 30; extrude height 20; circle at 20 15 radius 5";

fn block() -> App {
    app("part name Block; sketch xy; rect from 0 0 to 40 30; extrude height 20; fillet radius 2 edge 1; sketch xy; circle at 60 0 radius 5; extrude height 30; copy row \"Part.1\"; place row \"Part.2\" dx 30")
}

#[test]
fn every_example_comes_back_from_both_kinds() {
    let d = Dir::new("examples");
    let mut sum = [0.0; 4];
    println!("{:<34} {:>9} {:>9} {:>9} {:>9} {:>6}", "example", "cdf KB", "cdg KB", "cdf ms", "cdg ms", "built");
    for (name, text) in examples() {
        let mut a = app("");
        a.load(&text).unwrap();
        let (cdf, cdg) = (d.at("a.cdf"), d.at("a.cdg"));
        save(&mut a, &cdf);
        save(&mut a, &cdg);
        let (b, built, slow) = open(&cdf);
        let (mut c, none, fast) = open(&cdg);
        assert!(c.note.contains("commands; it is the working project now"), "{name}: {}", c.note);
        assert_eq!(none, 0, "{name}: opening the .cdg made bodies");
        assert!(built > 0, "{name}");
        assert_eq!(state(&b), state(&a), "{name}: .cdf");
        assert_eq!(state(&c), state(&a), "{name}: .cdg");
        // to the last bit, all that is kept of it: saved again it is the same file
        assert!(std::fs::read(&cdg).unwrap() == c.full_bytes(), "{name}: saved again it is another file");
        let kb = |p: &Path| std::fs::metadata(p).unwrap().len() as f64 / 1e3;
        println!("{name:<34} {:>9.1} {:>9.1} {slow:>9.1} {fast:>9.1} {built:>6}", kb(&cdf), kb(&cdg));
        for (s, v) in sum.iter_mut().zip([kb(&cdf), kb(&cdg), slow, fast]) {
            *s += v;
        }
    }
    println!("{:<34} {:>9.1} {:>9.1} {:>9.1} {:>9.1}", "all", sum[0], sum[1], sum[2], sum[3]);
}

#[test]
fn what_is_done_after_opening_a_full_file_is_what_would_have_been_done_before() {
    let d = Dir::new("after");
    let lines = ["hide row {}", "copy row {}", "place row {} dx 3", "part name Tool", "sketch xy", "rect from -7 -7 to 7 7", "extrude height 4", "cut row {} by \"Tool.1\"", "activate row {}", "fillet radius 0.3 edge 1", "rename row {} to Other", "undo", "undo", "undo", "assembly name Frame", "undo", "undo"];
    for (name, text) in examples().into_iter().filter(|e| ["bolted-plates.cdf", "ornament-plate.cdf", "flanged-plate.cdf", "vase-ribs.cdf", "filleted-block.cdf", "s3_nest_bolted.cdf", "m20-bolt-set.cdf", "two-plates-from-one-sketch.cdf"].contains(&e.0.as_str())) {
        let mut a = app("");
        a.load(&text).unwrap();
        let f = d.at("a.cdg");
        save(&mut a, &f);
        let mut b = open(&f).0;
        let row = (0..a.project.nodes.len()).find(|i| a.part_of(*i).is_some()).map(|i| a.project.name_of(i)).unwrap();
        for l in lines {
            let l = l.replace("{}", &row);
            assert_eq!((a.run(&l), &a.note), (b.run(&l), &b.note), "{name}: {l}");
            assert_eq!(state(&b), state(&a), "{name}: {l}");
        }
    }
}

#[test]
fn a_part_from_a_step_file_needs_no_step_file_any_more() {
    let d = Dir::new("step");
    let mut a = block();
    a.script(&format!("step file {} row \"Block.1\"", d.at("b.step").display())).unwrap();
    let mut b = app("");
    assert!(b.run(&format!("step.open file \"{}\" as part name Read", d.at("b.step").display())), "{}", b.note);
    assert!(b.run("sketch xy") && b.run("circle at 100 100 radius 3") && b.run("extrude height 3") && b.run("cut row \"Read.1\" by \"Part.1\"") || b.note.starts_with('!'), "{}", b.note);
    save(&mut b, &d.at("r.cdg"));
    // (in a script the copy of the STEP file lives in the memory of that program only)
    let (mut c, built, _) = open(&d.at("r.cdg"));
    assert_eq!((built, c.note.contains("built anew")), (0, false), "{}", c.note);
    assert_eq!(state(&c), state(&b));
    assert!(std::fs::read(d.at("r.cdg")).unwrap() == c.full_bytes());
    // the body stands in it once: the base of the part, the part as it was read, the part as it is
    let bodies = read_section(&d.at("r.cdg"), "bodies").unwrap();
    println!("STEP {} bytes, bodies {}", std::fs::metadata(d.at("b.step")).unwrap().len(), bodies.len());
}

#[test]
fn old_files_go_on_opening() {
    let d = Dir::new("old");
    let mut a = block();
    let text = a.project_text();
    for name in ["old.cadaster", "example.txt", "new.cdf", "LARGE.CDF"] {
        std::fs::write(d.at(name), &text).unwrap();
        let b = open(&d.at(name)).0;
        assert!(b.note.starts_with(&format!("{name} opened: ")) && b.project_text() == text, "{name}: {}", b.note);
    }
    // as the editor of Windows writes it: a mark first, lines that end with two signs
    std::fs::write(d.at("edited.cdf"), format!("\u{feff}{}", text.replace('\n', "\r\n"))).unwrap();
    let b = open(&d.at("edited.cdf")).0;
    assert!(b.note.starts_with("edited.cdf opened") && b.project_text() == text, "{}", b.note);
    // the first bytes say what a file is: a full file under another name opens too
    save(&mut a, &d.at("a.cdg"));
    std::fs::rename(d.at("a.cdg"), d.at("a.cdf")).unwrap();
    let (b, built, _) = open(&d.at("a.cdf"));
    assert!(built == 0 && state(&b) == state(&a), "{}", b.note);
    // and a text under the name of a full one is refused
    std::fs::write(d.at("text.cdg"), &text).unwrap();
    let b = open(&d.at("text.cdg")).0;
    assert!(b.note.starts_with("! text.cdg was not opened, the open project is as it was: it is not a full CADaster file (.cdg)"), "{}", b.note);
}

/// the sections of a full file
fn sections(b: &[u8]) -> Vec<(String, u64, Vec<u8>)> {
    table(b).unwrap().0.iter().map(|e| (e.name.clone(), 0, b[e.from as usize..(e.from + e.len) as usize].to_vec())).collect()
}

fn packed(s: &[(String, u64, Vec<u8>)]) -> Vec<u8> {
    pack(&s.iter().map(|x| (x.0.as_str(), x.1, x.2.clone())).collect::<Vec<_>>())
}

#[test]
fn a_file_whose_bodies_do_not_fit_is_built_from_its_formula_and_says_why() {
    let d = Dir::new("fit");
    let mut a = block();
    let good = a.full_bytes();
    assert_eq!(table(&good).unwrap().0.iter().map(|e| e.name.as_str()).collect::<Vec<_>>(), ["info", "preview", "formula", "state", "bodies", "numbers"]);
    let try_it = |change: &dyn Fn(&mut Vec<(String, u64, Vec<u8>)>)| {
        let mut s = sections(&good);
        change(&mut s);
        std::fs::write(d.at("x.cdg"), packed(&s)).unwrap();
        open(&d.at("x.cdg"))
    };
    let info = |s: &mut Vec<(String, u64, Vec<u8>)>, from: &str, to: &str| {
        let t = String::from_utf8(s[0].2.clone()).unwrap();
        let old = t.lines().find(|l| l.starts_with(from)).unwrap().to_string();
        s[0].2 = t.replace(&old, to).into_bytes();
    };
    // nothing changed, and a section this program does not know
    for n in [0, 1] {
        let (b, built, _) = try_it(&|s| if n == 1 { s.insert(1, (String::from("drawings"), 0, vec![1, 2, 3])) });
        assert!(built == 0 && state(&b) == state(&a) && !b.note.contains("anew"), "{}", b.note);
    }
    // another formula: another height in the text, all checksums right
    let (b, built, _) = try_it(&|s| s[2].2 = String::from_utf8(s[2].2.clone()).unwrap().replace("height 30", "height 31").into_bytes());
    assert!(built > 0 && b.note.starts_with("! x.cdg opened: ") && b.note.contains("built anew from the formula in it: its bodies belong to another formula"), "{}", b.note);
    let v = |a: &App, n: &str| a.part_of(a.project.find(n).unwrap()).unwrap().volume;
    assert!((v(&b, "Part.1") / v(&a, "Part.1") - 31.0 / 30.0).abs() < 1e-12);
    for (from, to, bad, words) in [
        ("formula", "formula 0123456789abcdef", true, "its bodies belong to another formula"),
        ("form", "form 99", false, "wrote its bodies in form 99, and this program ("),
        ("settings", "settings chord 1.0", false, "it was made with other settings"),
    ] {
        let (b, built, _) = try_it(&|s| info(s, from, to));
        assert!(built > 0 && b.note.starts_with('!') == bad && b.note.contains(words) && state(&b) == state(&a), "{}", b.note);
    }
    // another version of the program is no reason (0.0.87): its bodies are taken, and the note says whose they are
    let (b, built, _) = try_it(&|s| info(s, "program", "program 0.0.1"));
    assert!(built == 0 && state(&b) == state(&a) && b.note.contains(" with the bodies version 0.0.1 made; it is the working project now"), "{}", b.note);
    for (n, words) in [(3, "it holds no bodies"), (4, "it holds no bodies"), (0, "it holds no bodies")] {
        let (b, built, _) = try_it(&|s| drop(s.remove(n)));
        assert!(built > 0 && b.note.contains(words) && state(&b) == state(&a), "{}", b.note);
    }
    // the state of another project under the right hash
    let other = app(&format!("{BLOCK}; extrude height 9")).full_bytes();
    let (b, built, _) = try_it(&|s| s[3] = sections(&other)[3].clone());
    assert!(built > 0 && b.note.starts_with("! ") && b.note.contains("its bodies cannot be read: "), "{}", b.note);
    assert_eq!(state(&b), state(&a));
    // refused: no formula, a section that is needed and unknown, a layout of a later program
    let was = state(&app(""));
    let (b, ..) = try_it(&|s| drop(s.remove(2)));
    assert!(b.note.ends_with("it holds no formula") && b.note.starts_with("! x.cdg was not opened") && state(&b) == was, "{}", b.note);
    let (b, ..) = try_it(&|s| s.push((String::from("lock"), 1, vec![])));
    assert!(b.note.contains("its section lock is needed and this program does not know it") && state(&b) == was, "{}", b.note);
    let mut later = good.clone();
    later[8] = 2;
    std::fs::write(d.at("x.cdg"), later).unwrap();
    let (b, ..) = open(&d.at("x.cdg"));
    assert!(b.note.contains("a full file of layout 2") && state(&b) == was, "{}", b.note);
}

#[test]
fn a_damaged_or_cut_off_file_never_gives_a_wrong_body() {
    let d = Dir::new("damaged");
    let mut a = app("part name Block; sketch xy; rect from 0 0 to 40 30; extrude height 20; fillet radius 2 edge 1");
    a.set.put_quiet("files.preview_size", "32");
    let good = a.full_bytes();
    let right = state(&a);
    let mut b = app("part name Mine; rect from 0 0 to 5 5; extrude height 5");
    b.set.put_quiet("files.open_into", "replace");
    let mine = b.project_text();
    let mut seen = [0; 3];
    let mut feed = |bytes: &[u8], what: String| {
        std::fs::write(d.at("x.cdg"), bytes).unwrap();
        let ok = b.open_file(&d.at("x.cdg"), "x.cdg");
        assert_eq!(ok, b.note.contains(" opened: "), "{what}: {}", b.note);
        match ok {
            true => {
                assert!(state(&b) == right, "{what}: {}", b.note);
                seen[if b.note.contains("built anew") { 1 } else { 2 }] += 1;
                assert!(b.open_text(&mine).is_ok());
            }
            false => {
                assert!(b.project_text() == mine && b.note.starts_with("! x.cdg was not opened, the open project is as it was: "), "{what}: {}", b.note);
                seen[0] += 1;
            }
        }
    };
    let mut r = 12345u64;
    let mut dice = |n: usize| {
        r = r.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (r >> 33) as usize % n
    };
    for k in 0..150 {
        let n = if k < 40 { k * 12 } else { dice(good.len()) };
        feed(&good[..n], format!("cut off at {n}"));
        let (at, bit) = (if k < 60 { k * 5 } else { dice(good.len()) }, dice(8));
        let mut x = good.clone();
        x[at] ^= 1 << bit;
        feed(&x, format!("bit {bit} of byte {at}"));
        // a piece written over with zeros
        let mut x = good.clone();
        let (from, len) = (dice(good.len()), 1 + dice(600));
        x.iter_mut().skip(from).take(len).for_each(|v| *v = 0);
        if x != good {
            feed(&x, format!("{len} zeros from {from}"));
        }
    }
    println!("refused {}, built from the formula {}, opened as it is (the picture was hurt) {}", seen[0], seen[1], seen[2]);
    assert!(seen.iter().all(|n| *n > 0));
}

#[test]
fn a_state_that_is_hurt_behind_right_checksums_is_no_panic() {
    // what a checksum cannot catch: another program wrote nonsense. The rows and bodies are looked over
    let d = Dir::new("nonsense");
    let mut a = block();
    a.set.put_quiet("files.preview_size", "0");
    let good = a.full_bytes();
    let mut r = 99u64;
    let mut refused = 0;
    for _ in 0..300 {
        r = r.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let mut s = sections(&good);
        let k = 2 + (r >> 60) as usize % 2;
        let at = (r >> 20) as usize % s[k].2.len();
        s[k].2[at] ^= 1 << (r >> 50 & 7);
        std::fs::write(d.at("x.cdg"), packed(&s)).unwrap();
        let (b, ..) = open(&d.at("x.cdg"));
        refused += usize::from(b.note.contains("built anew"));
        let _ = b.frame();
    }
    println!("{refused} of 300 were built from the formula");
    assert!(refused > 50);
}

#[test]
fn the_picture_is_read_alone() {
    let d = Dir::new("picture");
    let mut a = block();
    save(&mut a, &d.at("a.cdg"));
    let (w, h, rgb) = preview(&d.at("a.cdg")).unwrap();
    assert_eq!((w, h, rgb.len()), (256, 256, 256 * 256 * 3));
    let many: std::collections::BTreeSet<&[u8]> = rgb.chunks(3).collect();
    assert!(many.len() > 10, "{}", many.len());
    // the bodies fill it and do not touch its border
    let back = &rgb[..3];
    let row = |y: usize| rgb[y * w * 3..(y + 1) * w * 3].chunks(3).all(|p| p == back);
    assert!(row(0) && row(h - 1) && !row(h / 2));
    // the rest of the file may be missing
    let b = std::fs::read(d.at("a.cdg")).unwrap();
    let end = table(&b).unwrap().0.iter().find(|e| e.name == "preview").map(|e| (e.from + e.len) as usize).unwrap();
    std::fs::write(d.at("short.cdg"), &b[..end]).unwrap();
    assert_eq!(preview(&d.at("short.cdg")).unwrap().2, rgb);
    if let Ok(to) = std::env::var("CADASTER_PICTURE") {
        std::fs::write(to, read_section(&d.at("a.cdg"), "preview").unwrap()).unwrap();
    }
    // none is wanted; nothing is there to show
    a.script("set files.preview_size 0").unwrap();
    save(&mut a, &d.at("none.cdg"));
    assert!(preview(&d.at("none.cdg")).unwrap_err().contains("no section preview"));
    save(&mut app(""), &d.at("empty.cdg"));
    let (b, built, _) = open(&d.at("empty.cdg"));
    assert!(built == 0 && b.note.starts_with("empty.cdg opened: 0 commands"), "{}", b.note);
}

#[test]
fn a_picture_comes_back_from_png() {
    let (w, h) = (37, 23);
    let rgb: Vec<u8> = (0..w * h * 3).map(|i| if i % 700 < 300 { (i / 90) as u8 } else { (i * i * 31 >> 3) as u8 }).collect();
    let b = crate::mcp::png(w, h, &rgb);
    assert_eq!(crate::mcp::unpng(&b), Some((w, h, rgb)));
    for n in 0..b.len() {
        let _ = crate::mcp::unpng(&b[..n]);
        let mut x = b.clone();
        x[n] ^= 0x55;
        let _ = crate::mcp::unpng(&x);
    }
}

#[test]
fn a_panel_that_only_shows_something_is_not_saved() {
    let d = Dir::new("panel");
    let mut a = app("sketch xy; rect from 0 0 to 20 10; extrude height 5; sketch xy; rect from 50 0 to 60 10");
    let was = state(&a);
    a.key('e');
    a.project.preview(crate::doc::Make { h: 12.0, op: crate::doc::Op::New, how: crate::model::How::Pull, angle: 0.0, screw: [0.0; 2], sheet: None, anywhere: false, stand: Default::default(), through: false }).unwrap();
    a.project.settle();
    // (the body that is only shown is there now)
    assert!(a.pull().is_some() && state(&a) != was, "{}", a.note);
    save(&mut a, &d.at("a.cdg"));
    let (b, built, _) = open(&d.at("a.cdg"));
    assert_eq!((state(&b), built), (was, 0), "{}", b.note);
}

#[test]
fn the_commands_save_and_open() {
    let d = Dir::new("words");
    let mut a = block();
    let text = a.project_text();
    let p = |n: &str| d.at(n).display().to_string();
    // the kind follows the ending; none: the setting
    for (kind, ending) in [("cdf", "cdf"), ("cdg", "cdg")] {
        a.script(&format!("set files.default_kind {kind}")).unwrap();
        assert!(a.run(&format!("save file \"{}\"", p("Cover.2"))) && d.at(&format!("Cover.2.{ending}")).is_file(), "{}", a.note);
    }
    assert_eq!(std::fs::read_to_string(d.at("Cover.2.cdf")).unwrap(), text);
    assert!(std::fs::read(d.at("Cover.2.cdg")).unwrap().starts_with(b"\x89CDG\r\n\x1a\n"));
    assert_eq!(a.project_name.as_deref(), Some("Cover.2"));
    // it is no step of the project, and opening finds a name without its ending
    assert_eq!(a.project_text(), text);
    let mut b = app("");
    b.set.put_quiet("files.open_into", "replace");
    assert!(b.run(&format!("open file {}", p("Cover.2"))) && b.project_text() == text, "{}", b.note);
    assert!(b.run(&format!("open file={}", p("Cover.2.cdg"))) && b.project_text() == text, "{}", b.note);
    for (line, words) in [
        ("save", "! save: the name of the file is missing. It is: save file cover.cdg"),
        ("save cover.cdg", "! save: the name of the file is missing"),
        ("open file", "! open: the name of the file is missing"),
        ("save file a.step", "! save: .step is not a project file"),
        ("save file a.txt", "! save: .txt is not a project file"),
        ("open file no-such-file.cdf", "! open: there is no file no-such-file.cdf in the folders projects and examples"),
        ("save file /no/such/folder/a.cdf", "! not saved: "),
    ] {
        assert!(!b.run(line) && b.note.starts_with(words), "{line}: {}", b.note);
        assert_eq!(b.project_text(), text);
    }
    // a wrong value of the settings is refused
    for (k, v) in [("files.default_kind", "step"), ("files.preview_size", "5000"), ("files.preview_size", "1.5")] {
        assert!(crate::settings_window::check_value(k, Settings::all().find(|s| s.0 == k).unwrap().1, v).is_err(), "{k} {v}");
    }
    // a file dropped on the window: both kinds, and one that is none
    for name in ["Cover.2.cdf", "Cover.2.cdg"] {
        let b = open(&d.at(name)).0;
        assert!(b.project_text() == text, "{}", b.note);
    }
    let b = open(&d.at("thing.doc")).0;
    assert!(b.note.starts_with("! thing.doc is not a project (.cdf, .cdg, .cadaster, .txt) or a STEP file"), "{}", b.note);
}

// the list File > Open of the program shows the picture of the file under the mouse
#[test]
fn the_list_shows_the_picture() {
    let mut a = block();
    a.script("size 1000 700; set files.dialog typed").unwrap();
    let name = format!("list-picture-{}", std::process::id());
    assert!(a.run(&format!("save file {name}.cdg")), "{}", a.note);
    let file = crate::places::projects(&a.folder()).join(format!("{name}.cdg"));
    a.key('[');
    let (at, row) = {
        let p = a.popup.as_ref().unwrap();
        let n = p.items.iter().position(|i| *i == format!("{name}.cdg")).unwrap();
        ((p.x + 20.0, p.y + 5.0 + (n - p.top) as f64 * a.row_h()), n)
    };
    let without = a.frame().over.len();
    a.moved(at.0, at.1);
    let with = a.frame().over.len();
    let _ = std::fs::remove_file(&file);
    assert!(with > without + 36 * 160, "row {row}: {without} {with}");
}

/// a large file of the owner or any other: CADASTER_FORMAT_FILE=<file.cdf or .step>
#[test]
#[ignore = "slow"]
fn times_of_a_large_file() {
    let d = Dir::new("large");
    let Ok(all) = std::env::var("CADASTER_FORMAT_FILE") else { return };
    for file in all.split(':') {
        let mut a = app("");
        let t = Instant::now();
        a.open_any(Path::new(file));
        let first = t.elapsed().as_secs_f64() * 1e3;
        let rows = a.project.placed.iter().flatten().count();
        if rows == 0 {
            println!("{file}: {}", a.note);
            continue;
        }
        let t = Instant::now();
        save(&mut a, &d.at("a.cdg"));
        let saved = t.elapsed().as_secs_f64() * 1e3;
        let (c, built, fast) = open(&d.at("a.cdg"));
        assert!(state(&c) == state(&a) && built == 0, "{}", c.note);
        println!("{file}: {:.1} MB, {rows} bodies, opened in {first:.0} ms; .cdg {:.1} MB, saved in {saved:.0} ms, opened in {fast:.0} ms", std::fs::metadata(file).unwrap().len() as f64 / 1e6, std::fs::metadata(d.at("a.cdg")).unwrap().len() as f64 / 1e6);
    }
}

/// why the bodies are bytes and not STEP text: exact or not, how large, how long. The bodies of all examples, and of the
/// files in CADASTER_FORMAT_FILE
#[test]
#[ignore = "slow"]
fn a_body_as_step_text_or_as_bytes() {
    use crate::inner::{In, Inner, Out};
    let row = |name: &str, a: &App| {
        let (mut n, mut same, mut refused, mut size, mut ms) = (0, 0, 0, [0usize; 2], [0.0; 4]);
        for d in a.project.nodes.iter().filter_map(|n| if let crate::project::Kind::Part(d) = &n.kind { d.part.as_ref() } else { None }) {
            n += 1;
            let since = |t: Instant| t.elapsed().as_secs_f64() * 1e3;
            let t = Instant::now();
            let text = cadaster_kernel::write_step(std::slice::from_ref(&d.solid), "part", d.read.as_ref().map_or(1e-7, |r| r.uncertainty));
            ms[0] += since(t);
            let t = Instant::now();
            match cadaster_kernel::read_step(text.as_bytes()) {
                Ok(m) => same += usize::from(m.solids.len() == 1 && m.solids[0].body == d.solid),
                Err(_) => refused += 1,
            }
            ms[1] += since(t);
            let t = Instant::now();
            let mut w = Out::default();
            d.solid.put(&mut w);
            ms[2] += since(t);
            let t = Instant::now();
            let back = cadaster_kernel::Body::take(&mut In::new(&w.bytes, w.blobs.iter().map(Vec::as_slice).collect())).unwrap();
            ms[3] += since(t);
            assert!(back == d.solid);
            size = [size[0] + text.len(), size[1] + w.blobs[0].len()];
        }
        println!("{name}: {n} bodies. STEP text {} KB, written {:.1} ms, read {:.1} ms, the same body again {same}, refused {refused}. Bytes {} KB, written {:.2} ms, read {:.2} ms, the same {n}", size[0] / 1000, ms[0], ms[1], size[1] / 1000, ms[2], ms[3]);
    };
    let mut all = app("");
    for (_, text) in examples() {
        let mut a = app("");
        a.load(&text).unwrap();
        all.project.nodes.extend(a.project.nodes);
    }
    row("all examples", &all);
    for file in std::env::var("CADASTER_FORMAT_FILE").unwrap_or_default().split(':').filter(|f| !f.is_empty()) {
        let mut a = app("");
        a.open_any(Path::new(file));
        row(file, &a);
    }
}

// what 0.0.71 added to a part (the body before its holes, a failed cut) and to a project (where a part with a negative body
// stood) is there again after a full file is opened: the hole goes on following its part, and nothing is built for that
#[test]
fn a_negative_body_follows_its_part_after_a_full_file_is_opened() {
    let dir = Dir::new("follow");
    let mut a = app("rect from 0 0 to 10 10; extrude height 10; negative hole diameter 4 depth 10 at 5 5 10");
    let before = state(&a);
    save(&mut a, &dir.at("p.cdg"));
    let (mut b, built, _) = open(&dir.at("p.cdg"));
    assert_eq!(built, 0, "a full file is not built again");
    assert_eq!(state(&b), before);
    assert!(b.run("place row Part.1 dx 50"), "{}", b.note);
    assert!(b.note.contains("with its negative body"), "{}", b.note);
    assert!(a.run("place row Part.1 dx 50"), "{}", a.note);
    assert_eq!(state(&b), state(&a), "the same after the same command, opened or not");
}

// a gear keeps the blank under its teeth only in memory. Since 0.0.87 the numbers of the gear give it again: a full file with a gear
// opens without building, and what is done to the gear afterwards is what would have been done before
#[test]
fn a_full_file_with_a_gear_opens_without_building() {
    let dir = Dir::new("gear");
    for (k, make) in ["gears.make teeth 12 module 2 width 8 bore 6", "gears.make teeth 14 module 1.5 width 8 bore 6 helix 15 endchamfer 0.4", "gears.make teeth 40 module 1 width 6 inner on", "gears.make teeth 12 module 2 width 8 bore 6 teeth_off"].into_iter().enumerate() {
        let mut a = app("");
        if !a.run(make) {
            // (the word for a blank without teeth is one of `change`)
            assert_eq!(k, 3, "{}", a.note);
            assert!(a.run("gears.make teeth 12 module 2 width 8 bore 6") && a.run("gears.change row \"Gear.1\" teeth off"), "{}", a.note);
        }
        save(&mut a, &dir.at("g.cdg"));
        let (mut b, built, _) = open(&dir.at("g.cdg"));
        assert!(built == 0 && !b.note.contains("anew"), "{make}: {}", b.note);
        assert_eq!(state(&b), state(&a), "{make}");
        // a hole beside the teeth (it is cut into the blank), a move, other numbers
        for l in ["negative hole diameter 1 depth 30 at 4.7 0 8 normal 0 0 1", "place row \"Gear.1\" dx 3", "gears.change row \"Gear.1\" teeth 17"] {
            assert_eq!((a.run(l), &a.note), (b.run(l), &b.note), "{make}: {l}");
            assert_eq!(state(&b), state(&a), "{make}: {l}");
        }
    }
}

#[test]
fn a_path_with_blanks_works_in_every_command_with_a_file() {
    let d = Dir::new("blanks and more");
    let mut a = app("rect from 0 0 to 10 10; extrude height 5");
    a.set.put_quiet("files.open_into", "replace");
    let p = |n: &str| d.at(n).display().to_string();
    let files = ["a b.ppm", "a b.step", "all b.step", "a b.stl", "all b.stl", "semi;colon.step", "icons b.lua", "pro b.cdf", "full b.cdg"];
    let words = ["shot", "step row Part.1 file", "stepall file", "stl row Part.1 file", "stlall file", "stepall file", "icons dump", "save file", "save file"];
    for (w, f) in words.iter().zip(files) {
        a.script(&format!("{w} \"{}\"", p(f))).unwrap();
        assert!(d.at(f).is_file() && !a.note.starts_with('!'), "{w}: {}", a.note);
    }
    // nothing else was written: no file cut off at the blank
    assert_eq!(std::fs::read_dir(&d.0).unwrap().count(), files.len());
    for f in ["pro b.cdf", "full b.cdg"] {
        a.script(&format!("open file \"{}\"", p(f))).unwrap();
        assert!(a.note.contains("opened: 2 commands"), "{}", a.note);
    }
    a.script(&format!("step.open file \"{}\"", p("a b.step"))).unwrap();
    assert!(a.note.contains("1 part, 6 faces"), "{}", a.note);
    // without quotes: refused with the line that is right, nothing written
    let e = a.script(&format!("shot {}", p("x y.ppm"))).unwrap_err();
    assert!(e.contains("stands in quotes"), "{e}");
    assert!(a.script("shot").is_err() && a.script("shot \"x").is_err() && a.script("shot \"\"").is_err());
    assert_eq!(std::fs::read_dir(&d.0).unwrap().count(), files.len());
    assert_eq!(crate::pairs::commands_of("a \"1;2\" b; c; d \"e; f"), ["a \"1;2\" b", " c", " d \"e", " f"]);
}

#[test]
fn open_and_run_go_together() {
    let w = |s: &[&str]| crate::words(std::iter::once("cadaster").chain(s.iter().copied()).map(String::from).collect());
    let want = ["cadaster", "--run", "list", "a b.cdf"].map(String::from).to_vec();
    assert_eq!(w(&["--open", "a b.cdf", "--run", "list"]), Ok(want.clone()));
    assert_eq!(w(&["--run", "list", "--open", "a b.cdf"]), Ok(want));
    assert_eq!(w(&["--run", "list"]).unwrap().len(), 3);
    assert_eq!(w(&["--open", "x"]).unwrap()[1..], ["--open", "x"]);
    // what other starts look like is not touched
    for s in [&[][..], &["part.cdf"], &["--mcp"]] {
        assert_eq!(w(s).unwrap().len(), s.len() + 1);
    }
    assert!(w(&["--open", "x", "list"]).is_err() && w(&["--open", "x", "--open", "y"]).is_err() && w(&["--open"]).is_err());
    // the commands run on the file
    let d = Dir::new("openrun");
    std::fs::write(d.at("f 1.cdf"), "# a note\nrect from 0 0 to 10 10\nextrude height 5\n").unwrap();
    let mut a = App::new(Settings::defaults());
    crate::open_given(&mut a, &d.at("f 1.cdf").display().to_string(), &d.0).unwrap();
    save(&mut a, &d.at("f.cdg"));
    let mut b = App::new(Settings::defaults());
    crate::open_given(&mut b, &d.at("f.cdg").display().to_string(), &d.0).unwrap();
    for a in [&a, &b] {
        assert_eq!(a.project.placed.iter().flatten().map(|p| p.volume).sum::<f64>(), 500.0);
    }
    assert!(crate::open_given(&mut a, "no such.cdf", &d.0).is_err());
}

/// files people have: written by the programs of these versions (0.0.76 and 0.0.80: before the form had a number), and the first one of form
/// 1. They open without building as long as FORM is what it is: a file of this list never goes out of it
#[test]
fn files_of_older_versions_open_without_building() {
    let d = Dir::new("versions");
    for (name, file, rows) in [("a.cdg", &include_bytes!("fixtures/form-0-by-0.0.76.cdg")[..], 2), ("b.cdg", &include_bytes!("fixtures/form-0-by-0.0.80.cdg")[..], 3), ("c.cdg", &include_bytes!("fixtures/form-1.cdg")[..], 2), ("d.cdg", &include_bytes!("fixtures/form-1-by-0.0.89.cdg")[..], 3)] {
        std::fs::write(d.at(name), file).unwrap();
        let (mut a, built, _) = open(&d.at(name));
        assert!(built == 0 && a.note.contains(" opened: ") && !a.note.contains("anew"), "{name}: {}", a.note);
        let mut b = app("");
        b.load(crate::fullfile::formula_of(file).unwrap()).unwrap();
        assert_eq!(a.project.list(), b.project.list(), "{name}");
        let volumes = |a: &App| a.project.placed.iter().flatten().map(|p| p.volume).collect::<Vec<_>>();
        assert_eq!(volumes(&a).len(), rows, "{name}");
        assert!(volumes(&a).iter().zip(volumes(&b)).all(|(v, w)| (v / w - 1.0).abs() < 1e-12), "{name}");
        // it can be worked on, and saved it is a file of today
        for l in ["activate row \"Plate\"", "fillet radius 0.5 edge 0"] {
            assert_eq!((a.run(l), &a.note), (b.run(l), &b.note), "{name}: {l}");
        }
        assert_eq!(a.project.list(), b.project.list(), "{name}");
        save(&mut a, &d.at("again.cdg"));
        assert_eq!(open(&d.at("again.cdg")).1, 0, "{name}");
    }
}

/// the lines of the inner form as they stand in the source: `inner_fields!(..)` and `inner_enum!(..)`, blanks made one
fn form_lines() -> Vec<String> {
    fn walk(d: &Path, out: &mut Vec<String>) {
        for e in std::fs::read_dir(d).unwrap().flatten() {
            let p = e.path();
            if p.is_dir() {
                walk(&p, out);
            } else if p.extension().is_some_and(|x| x == "rs") {
                let text: String = std::fs::read_to_string(&p).unwrap().lines().filter(|l| !l.trim_start().starts_with("//")).collect::<Vec<_>>().join("\n");
                for start in ["inner_fields!(", "inner_enum!("] {
                    out.extend(text.match_indices(start).filter_map(|(i, _)| {
                        let line = &text[i..i + text[i..].find(");")?];
                        line.contains('{').then(|| line.split_whitespace().collect::<Vec<_>>().join(" "))
                    }));
                }
            }
        }
    }
    let mut all = vec![];
    walk(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src"), &mut all);
    all.retain(|l| !l.contains("filter_map"));
    all.sort();
    all
}

/// what of a line lies in the files: the fields in their order (not those after the ;), or the variants
fn kept(line: &str) -> (String, Vec<String>) {
    let (name, rest) = line.split_once('(').unwrap().1.split_once('{').unwrap();
    let enumed = line.starts_with("inner_enum");
    let body = match enumed {
        true => rest.trim_end_matches('}').to_string(),
        false => {
            let (first, more) = rest.split_once('}').unwrap();
            let added = more.split_once('+').map_or("", |m| m.1.split(" was ").next().unwrap());
            let added: Vec<&str> = added.split(['{', '}', ',']).filter_map(|f| f.split_once(" = ").map(|f| f.0.trim())).collect();
            format!("{}, {}", first.split(';').next().unwrap(), added.join(", "))
        }
    };
    let list = match enumed {
        // (a variant begins with its number)
        true => {
            let words: Vec<&str> = body.split(' ').collect();
            let starts: Vec<usize> = (0..words.len()).filter(|i| words[*i].parse::<u8>().is_ok()).collect();
            starts.iter().enumerate().map(|(k, i)| words[*i..starts.get(k + 1).copied().unwrap_or(words.len())].join(" ").trim_end_matches([',', ' ']).to_string()).collect()
        }
        false => body.split(',').map(|f| f.trim().to_string()).filter(|f| !f.is_empty()).collect(),
    };
    (name.trim().to_string(), list)
}

/// A FIELD CAN ONLY BE ADDED AT THE END. frozen_form.txt holds the lines as they are in the files of people. When this fails for a line that
/// was only added to (a field behind the plus, a variant with the next number) or for a new type, write the new line into the
/// file: `CADASTER_FREEZE=1 cargo test --profile work the_form_of_the_files`. When it says "changed", the old files cannot be read any
/// more: do it another way, or raise inner::FORM
#[test]
fn the_form_of_the_files_is_the_frozen_one() {
    let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/frozen_form.txt");
    let now = form_lines();
    assert!(now.len() > 50, "{}", now.len());
    let head = format!("form {}", crate::inner::FORM);
    let old = std::fs::read_to_string(&file).unwrap_or_default();
    let old: Vec<&str> = old.lines().collect();
    if old.first() == Some(&head.as_str()) {
        for o in &old[1..] {
            let (name, had) = kept(o);
            let kind = &o[..o.find('(').unwrap()];
            // (two modules may have a type of the same name)
            let has: Vec<Vec<String>> = now.iter().filter(|l| l.starts_with(kind)).map(|l| kept(l)).filter(|k| k.0 == name).map(|k| k.1).collect();
            assert!(has.iter().any(|h| h.starts_with(&had)), "changed: files hold {name} as {had:?}, the program has {has:?}");
        }
    }
    let text = format!("{head}\n{}\n", now.join("\n"));
    if std::env::var_os("CADASTER_FREEZE").is_some() {
        std::fs::write(&file, &text).unwrap();
        return;
    }
    assert!(old.join("\n") + "\n" == text, "the lines of the inner form are not those of frozen_form.txt: added to is fine, write them down with CADASTER_FREEZE=1");
}
