// tests of the libraries that are data: the sample library pins, formulas, wrong files, and a
// library that exists only as two texts (nothing of it is compiled)
use super::*;
use crate::app::App;
use crate::doc::Doc;
use crate::settings::Settings;

fn app() -> App {
    let mut a = App::new(Settings::defaults());
    a.script("size 1600 900").unwrap();
    a
}
fn part<'a>(a: &'a App, name: &str) -> &'a Doc {
    match &a.project.nodes[a.project.find(name).unwrap()].kind {
        crate::project::Kind::Part(d) => d,
        _ => panic!("{name} is no part"),
    }
}

#[test]
fn a_pin_has_the_volume_of_a_cylinder_with_two_cones() {
    let mut a = app();
    assert!(a.run("pins.pin diameter 6 length 20"), "{}", a.note);
    let (r, c) = (3.0f64, 1.2f64);
    let e = r - c * 15f64.to_radians().tan();
    let pi = std::f64::consts::PI;
    let hand = pi * r * r * (20.0 - 2.0 * c) + 2.0 * pi * c / 3.0 * (r * r + r * e + e * e);
    let v = part(&a, "Pin 6x20.1").part.as_ref().unwrap().volume;
    assert!((v - hand).abs() < 1e-6, "{v} is not {hand}");
    // the log holds every number and the row they came from; a replay needs no table
    assert_eq!(a.project.recipe().last().unwrap().to_string(), "pins.pin diameter 6 length 20 chamfer 1.2 from 6 name Pin 6x20");
    assert_eq!(part(&a, "Pin 6x20.1").name, "Pin 6x20.1");
    assert!(a.project.list().contains("standard: Pin 6x20 (pins 6)"), "{}", a.project.list());
    // every row of the table makes a body
    for d in ["1", "1.5", "2", "2.5", "3", "4", "5", "8", "10", "12", "16", "20"] {
        assert!(a.run(&format!("pins.pin diameter {d} length 30")), "{d}: {}", a.note);
    }
}

#[test]
fn a_dowel_cuts_its_hole_and_wrong_sizes_are_refused() {
    let mut a = app();
    a.script("rect from 0 0 to 40 40; extrude height 10").unwrap();
    assert!(a.run("pins.dowel diameter 8 length 30"));
    assert!(a.run("place dx 20 dy 20 dz -5 row \"Dowel 8x30.1\""), "{}", a.note);
    let v = part(&a, "Part.1").part.as_ref().unwrap().volume;
    assert!((v - (16000.0 - std::f64::consts::PI * 160.0)).abs() < 1e-6, "{v}");
    let count = a.project.recipe().len();
    for (line, why) in [
        ("pins.pin diameter 7 length 20", "not in addons/pins"),
        ("pins.pin diameter 6 length 2", "longer than the pin"),
        ("pins.pin diameter 6 length -5", "above 0"),
        ("pins.pin 6 20", "name value pairs"),
        ("pins.bolt", "pins.dowel"),
        ("pins", "pins.dowel"),
    ] {
        assert!(!a.run(line) && a.note.contains(why), "{line}: {}", a.note);
    }
    assert_eq!(a.project.recipe().len(), count);
}

#[test]
fn the_table_counts_the_used_rows_and_the_panel_makes_pins() {
    let mut a = app();
    a.script("ui pins.panel").unwrap();
    assert_eq!(a.fast_size(), Some(6.0), "{}", a.note);
    let press = |a: &mut App, what: &str| {
        let b = a.fast_boxes().into_iter().find(|b| b.4 == what).unwrap();
        a.script(&format!("click {} {}", b.0 + 4.0, b.1 + 4.0)).unwrap();
    };
    press(&mut a, "splus");
    press(&mut a, "lplus");
    press(&mut a, "part pin");
    assert!(a.project.find("Pin 8x25.1").is_ok(), "{}", a.note);
    press(&mut a, "size");
    assert_eq!(a.popup.as_ref().map(|p| p.kind), Some("pins"));
    assert_eq!(a.list_selected("pins").as_deref(), Some("8"));
    assert!(a.run("table pins list"));
    assert!(a.note.lines().any(|l| l.starts_with("8 1.6 | yes | 1 (Pin 8x25.1)")), "{}", a.note);
    assert!(!a.run("table pins remove row 8") && a.note.contains("used 1 time"));
    assert!(a.run("table pins add diameter 7 chamfer 1.4") && a.run("pins.pin diameter 7 length 20"), "{}", a.note);
    assert!(!a.run("table pins edit row 7 diameter 8") && a.note.contains("already"), "{}", a.note);
}

const SPACERS: &str = r#"
name = "spacers"
title = "spacer sleeves"
about = "sleeves by thread size"
file = "sleeves.lua"
size_word = "size"
prefix = "M"
size = 8
length = 15
panel = { title = "Spacers", size_text = "Size", hint = "choose" }
fields = { { name = "thread", hint = "mm" }, { name = "inside", hint = "mm" }, { name = "outside", hint = "mm" } }
parts = {
  { word = "sleeve", button = "Sleeve", label = "Sleeve {outside}/{inside}x{length}", about = "a sleeve", says = "it stands on z = 0",
    numbers = { "thread", "inside", "outside", "length" },
    checks = { { above_zero = "outside - inside", say = "no wall: {outside} outside, {inside} inside" } },
    lines = { "circle at 0 0 radius {outside / 2}", "circle at 0 0 radius {inside/2}", "extrude height {max(length, 1)}" } },
}
ribbon = { default = { { tab = "Structure", group = "New", label = "Spacers", run = "ui spacers.panel" } } }
"#;
const SLEEVES: &str = "spacers = {\n  { thread = 8, inside = 8.4, outside = 14 },\n  { thread = 5, inside = 5.3, outside = 10 },\n}\n";

#[test]
fn a_new_library_needs_no_rust() {
    let a = build("spacers", SPACERS, SLEEVES, "", '\u{e1ff}').unwrap_or_else(|e| panic!("{e}"));
    let l = a.library.unwrap();
    // the command as typed, the numbers of the table row written in, the text for the project
    let mut lib = crate::library::Library::defaults();
    lib.sizes.push((l.sizes.0.file, crate::library::read_sizes(l.sizes, SLEEVES).unwrap().0));
    let full = library::written_out(&lib, l, a.sample[0]).unwrap().unwrap();
    assert_eq!(full, "spacers.sleeve thread 8 inside 8.4 outside 14 length 15 from M8 name Sleeve 14/8.4x15");
    let args = crate::pairs::tokens(&full);
    let norm = library::normalize(l, &args[0], &args[1..]).unwrap().unwrap();
    assert_eq!(norm.pos, "library.part spacers sleeve \"M8\" 8 8.4 14 15 Sleeve 14/8.4x15");
    // its lines make the body
    let mut d = Doc::new("x", crate::model::WORLD, "Plane XY");
    for line in (l.items[0].lines)(&[8.0, 8.4, 14.0, 15.0]).unwrap() {
        d.run(&line).unwrap();
    }
    let hand = std::f64::consts::PI * (49.0 - 4.2 * 4.2) * 15.0;
    assert!((d.part.unwrap().volume - hand).abs() < 1e-6);
    assert_eq!((l.items[0].lines)(&[8.0, 14.0, 14.0, 15.0]).unwrap_err(), "no wall: 14 outside, 14 inside");
    assert_eq!(a.settings[0], ("spacers.size_mm", "8", a.settings[0].2));
    assert_eq!((a.rows)("direct").len(), 0, "ui spacers.panel is known only to a program that read the library at its start");
}

#[test]
fn a_wrong_library_is_refused_with_the_reason() {
    let why = |from: &str, to: &str| {
        assert!(SPACERS.contains(from), "{from}");
        build("spacers", &SPACERS.replacen(from, to, 1), SLEEVES, "", '\u{e1ff}').err().unwrap_or_else(|| String::from("NO ERROR"))
    };
    for (from, to, say) in [
        ("name = \"spacers\"", "name = \"other\"", "name of its folder"),
        ("title = \"spacer sleeves\"", "", "title"),
        ("file = \"sleeves.lua\"", "file = \"../x.lua\"", "table of sizes"),
        ("{inside/2}", "{insid/2}", "insid is not one of the numbers"),
        ("{inside/2}", "{inside/2", "without its }"),
        ("max(length, 1)", "max(length)", ", is missing"),
        ("outside / 2", "outside / ", "missing"),
        ("numbers = { \"thread\", ", "numbers = { ", "must hold the size"),
        ("\"outside\", \"length\" }", "\"outside\", \"length\", \"wall\" }", "wall is no field"),
        ("ui spacers.panel", "ui nothing", "needs a button"),
        ("word = \"sleeve\"", "word = \"Sleeve 1\"", "is no name"),
    ] {
        assert!(why(from, to).contains(say), "{to}: {}", why(from, to));
    }
    assert!(build("spacers", SPACERS, "spacers = {\n}\n", "", 'x').is_err_and(|e| e.contains("no rows")));
    assert!(build("spacers", "name = ", SLEEVES, "", 'x').is_err());
}

#[test]
fn formulas_count_as_usual() {
    let names = ["a", "b_2"];
    let v = |s: &str| Expr::read(s, &names).map(|e| e.value(&|n| if n == "a" { 10.0 } else { 4.0 })).map_err(|e| e.to_string());
    for (s, x) in [("a - b_2 - 1", 5.0), ("a / b_2 * 2", 5.0), ("-(a + 2) * -.5", 6.0), ("sqrt(b_2) + min(a, b_2) + max(1, 2)", 8.0), ("sin(30) * a", 5.0), ("cos(60)", 0.5), ("tan(45)", 1.0)] {
        assert!((v(s).unwrap() - x).abs() < 1e-12, "{s}: {:?}", v(s));
    }
    for s in ["", "a +", "a b_2 c", "(a", "a)", "1.2.3", "sin 30", "sin()", "c", "a % 2"] {
        assert!(v(s).is_err(), "{s}");
    }
    assert!(v(&"(".repeat(100_000)).is_err() && v(&"-".repeat(100_000)).is_err());
}

#[test]
fn the_built_in_file_is_written_marked_and_an_edited_one_stays() {
    let dir = std::env::temp_dir().join(format!("cadaster-data-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    crate::places::start(&dir);
    let path = dir.join("addons/pins/library.lua");
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(text.contains(crate::ribbon_builtin::MARK) && luaml::read(&text).is_ok());
    // an older built-in one that nobody changed is replaced, an edited one is not
    std::fs::write(&path, crate::ribbon_builtin::marked(&BUILT_IN[0].1.replace("length = 20", "length = 25"))).unwrap();
    crate::places::start(&dir);
    assert_eq!(std::fs::read_to_string(&path).unwrap(), text);
    let mine = text.replace("length = 20", "length = 25");
    std::fs::write(&path, &mine).unwrap();
    crate::places::start(&dir);
    assert_eq!(std::fs::read_to_string(&path).unwrap(), mine);
    let _ = std::fs::remove_dir_all(&dir);
}
