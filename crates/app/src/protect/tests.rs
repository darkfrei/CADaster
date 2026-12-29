// tests of standard parts: their colour and picture, what is refused and what is not, copies
// and instances, the tables; and a stock library (profiles) that only these tests have
use crate::addons::library::{kind_of, PartKind};
use crate::app::App;
use crate::doc::Doc;
use crate::project::Kind;
use crate::settings::Settings;

fn app(lines: &str) -> App {
    let mut a = App::new(Settings::defaults());
    a.script("size 1200 800").unwrap();
    all(&mut a, lines);
    a
}

fn all(a: &mut App, lines: &str) {
    for l in lines.split(';').map(str::trim).filter(|l| !l.is_empty()) {
        assert!(a.run(l), "{l}: {}", a.note);
    }
}

fn row(a: &App, name: &str) -> usize {
    a.project.find(name).unwrap_or_else(|e| panic!("{e}"))
}

fn doc<'a>(a: &'a App, name: &str) -> &'a Doc {
    match &a.project.nodes[row(a, name)].kind {
        Kind::Part(d) => d,
        _ => panic!("{name} is no part"),
    }
}

fn volume(a: &App, name: &str) -> f64 {
    doc(a, name).part.as_ref().unwrap().volume
}

fn icon(a: &App, name: &str) -> (&'static str, bool) {
    crate::paint::row_icon(&a.project, row(a, name))
}

const BARS: &str = r#"
name = "bars"
title = "square bars"
about = "bars by the metre"
file = "sizes.lua"
size_word = "side"
prefix = ""
size = 20
length = 100
kind = "stock"
panel = { title = "Bars", size_text = "Side", hint = "choose" }
fields = { { name = "side", hint = "mm" } }
parts = {
  { word = "square", button = "Square", label = "Square {side}x{length}", about = "a square bar", says = "it stands on z = 0",
    numbers = { "side", "length" },
    lines = { "rect from 0 0 to {side} {side}", "extrude height {length}" } },
}
ribbon = { default = { { tab = "Structure", group = "New", label = "Bars", run = "ui bars.panel" } } }
"#;

/// the library is known to `find` in this test, as if the program had read it at its start
fn bars(text: &str) {
    let a = crate::addons::data::build("bars", text, "bars = {\n  { side = 20 },\n}\n", "", '\u{e1fe}').unwrap_or_else(|e| panic!("{e}"));
    crate::addons::EXTRA.with(|x| x.borrow_mut().push(a));
}

const BAR: &str = "bars.square side 20 length 100";
const BLOCK: &str = "part name Block; rect from 0 0 to 40 40; extrude height 10";

#[test]
fn the_colour_of_a_part_says_what_it_is() {
    bars(BARS);
    let mut a = app(&format!("{BLOCK}; fasteners.bolt size M8 length 30; pins.pin diameter 6 length 20; {BAR}; instance row \"Bolt M8x30.1\""));
    let of = |a: &App, n: &str| a.color_of(row(a, n));
    let set = |a: &App, k: &str| a.set.color(&format!("colors.{k}"));
    let (bought, stock) = (set(&a, "standard_part"), set(&a, "stock_part"));
    assert_ne!(bought, stock);
    assert!((1..=6).all(|n| ![bought, stock].contains(&set(&a, &format!("part_{n}")))));
    assert_eq!([of(&a, "Bolt M8x30.1"), of(&a, "Bolt M8x30.1.1"), of(&a, "Pin 6x20.1"), of(&a, "Square 20x100.1")], [bought, bought, bought, stock]);
    assert_eq!(of(&a, "Block.1"), a.set.part_color(0));
    // the own colour wins, and a material does not hide what a stock part is
    all(&mut a, "color hex #123456 row \"Bolt M8x30.1\" \"Bolt M8x30.1.1\"; material name Steel S235 row \"Square 20x100.1\"");
    assert_eq!((of(&a, "Bolt M8x30.1.1"), of(&a, "Square 20x100.1")), (0x123456, stock));
    all(&mut a, "color off row \"Bolt M8x30.1\" \"Bolt M8x30.1.1\"");
    assert_eq!(of(&a, "Bolt M8x30.1"), bought);
    // the STEP file has the colours that are drawn, and none for a colour of the palette
    let text = crate::stepasm::write(&a.project, &a.lib, &a.set, None, "all", &a.export_turn()).unwrap();
    let tree = cadaster_kernel::read_step_tree(text.as_bytes()).unwrap();
    let mut seen: Vec<Option<u32>> = tree.parts.iter().map(|p| p.colour.map(|c| c.iter().fold(0, |s, v| s << 8 | (v * 255.0).round() as u32))).collect();
    seen.sort();
    let mut want = vec![None, Some(bought), Some(bought), Some(stock)];
    want.sort();
    assert_eq!(seen, want);
    // the look settings, and the light theme has its own
    a.set.put_quiet("colors.standard_part", "#112233");
    assert_eq!(of(&a, "Pin 6x20.1"), 0x112233);
    let light = App::new({
        let mut s = Settings::defaults();
        s.put_quiet("view.theme", "light");
        s
    });
    assert_ne!(set(&light, "standard_part"), bought);
}

#[test]
fn a_library_may_have_its_own_colour_and_a_wrong_kind_is_refused() {
    let with = |line: &str| BARS.replace("kind = \"stock\"", line);
    bars(&with("kind = \"stock\"\ncolor = \"#a0b0c0\""));
    let a = app(BAR);
    assert_eq!(a.color_of(row(&a, "Square 20x100.1")), 0xa0b0c0);
    let build = |text: &str| crate::addons::data::build("bars", text, "bars = {\n  { side = 20 },\n}\n", "", 'x');
    assert_eq!(build(&with("")).unwrap().library.unwrap().kind, PartKind::Protected, "the default");
    assert!(build(&with("kind = \"soft\"")).err().unwrap().contains("protected"));
    assert!(build(&with("color = \"red\"")).err().unwrap().contains("#rrggbb"));
}

#[test]
fn every_kind_of_part_has_its_picture_in_the_tree() {
    bars(BARS);
    let mut a = app(&format!("{BLOCK}; fasteners.bolt size M8 length 30; {BAR}"));
    all(&mut a, "sketch xy; rect from 0 0 to 100 60; sheet.plate thickness 2 radius 2 k 0.33"); // Part.1
    all(&mut a, "sketch xy; chain points 0 0 40 0 40 30; sheet.profile thickness 2 radius 2 k 0.33 length 50"); // Part.2
    all(&mut a, "sheet.tray width 100 depth 80 thickness 2 radius 2 k 0.33 bend 90 20"); // Part.3
    for n in ["Part.1", "Part.2", "Part.3"] {
        assert_eq!(icon(&a, n), ("tree.part_sheet", false), "{n}");
    }
    all(&mut a, "activate row Part.1; sheet.flange side 0 angle 90 height 30");
    assert_eq!(icon(&a, "Part.1"), ("tree.part_sheet", false), "with a flange");
    let count = a.project.nodes.len();
    all(&mut a, "sheet.box part Block.1 base bottom thickness 1 radius 1 k 0.33");
    assert_eq!(crate::paint::row_icon(&a.project, count), ("tree.part_sheet", false), "a box folded round a block: {}", a.note);
    all(&mut a, "instance row Block.1; instance row \"Bolt M8x30.1\"; instance row \"Square 20x100.1\"; instance row Part.1");
    for (n, want) in [
        ("Block.1", ("tree.part", false)),
        ("Block.1.1", ("tree.instance", false)),
        ("Bolt M8x30.1", ("tree.part_standard", false)),
        ("Bolt M8x30.1.1", ("tree.part_standard", true)),
        ("Square 20x100.1", ("tree.part_stock", false)),
        ("Square 20x100.1.1", ("tree.part_stock", true)),
        ("Part.1.1", ("tree.part_sheet", true)),
    ] {
        assert_eq!(icon(&a, n), want, "{n}");
    }
}

#[test]
fn what_would_change_a_standard_part_is_refused_and_names_the_way_out() {
    let mut a = app(&format!("{BLOCK}; place dx 100 row Block.1; fasteners.bolt size M8 length 30; instance row \"Bolt M8x30.1\"; activate row \"Bolt M8x30.1\""));
    let (was, list) = (volume(&a, "Bolt M8x30.1"), a.project.list());
    let log = a.project.recipe().len();
    for line in [
        "sketch add on 1 face top",
        "sketch cut origin 0 0 30 x_axis 1 0 0 y_axis 0 1 0 normal 0 0 1",
        "extrude height 50",
        "revolve",
        "helix pitch 2 turns 3",
        "conecut angle 45",
        "sheet.plate thickness 2 radius 2 k 0.33",
        "cut row \"Bolt M8x30.1\" by Block.1",
        "cut row \"Bolt M8x30.1.1\" by Block.1",
        "fuse row \"Bolt M8x30.1\" with Block.1",
        "common row \"Bolt M8x30.1\" with Block.1",
        "mirror plane xy row \"Bolt M8x30.1\"",
        "hole diameter 5 from 0 to 10",
        "hole off",
        "fasteners.thread circle 0 diameter 8 pitch 1",
        "fasteners.thread circle 0 off",
        "fasteners.standard off row \"Bolt M8x30.1\"",
        "fasteners.standard name Mine row \"Bolt M8x30.1\"",
        "history circle at 0 0 radius 1",
        "edit sketch 1",
    ] {
        assert!(!a.run(line), "{line}: {}", a.note);
        assert!(a.note.contains("Bolt M8x30.1 is a standard part and is not changed; make a copy (copy row \"Bolt M8x30.1\")"), "{line}: {}", a.note);
    }
    // several rows: the ordinary one is not changed either
    assert!(!a.run("mirror plane xy row Block.1 \"Bolt M8x30.1\""));
    assert_eq!((volume(&a, "Bolt M8x30.1"), a.project.list(), a.project.recipe().len()), (was, list, log));
    // the panels do not open
    a.script("key E").unwrap();
    assert!(a.pull().is_none() && a.note.contains("is a standard part"), "{}", a.note);
    // nor does a menu offer the change of a step
    let on = crate::app::On::Node(row(&a, "Bolt M8x30.1"));
    assert!(!a.menu_items(on).iter().any(|l| l.starts_with("Change step")), "{:?}", a.menu_items(on));
}

#[test]
fn what_leaves_the_body_alone_is_allowed() {
    let mut a = app(&format!("{BLOCK}; fasteners.bolt size M8 length 30; assembly name Set"));
    let was = volume(&a, "Bolt M8x30.1");
    all(&mut a, "place dx 20 dy 20 dz -5 row \"Bolt M8x30.1\"; turn row \"Bolt M8x30.1\" axis z angle 30; hide row \"Bolt M8x30.1\"; show row \"Bolt M8x30.1\"; move row \"Bolt M8x30.1\" to Set");
    all(&mut a, "color hex #ff0000 row \"Bolt M8x30.1\"; fasteners.threadform angle 90 row \"Bolt M8x30.1\"; select row \"Bolt M8x30.1\"; activate row \"Bolt M8x30.1\"; lay plane xz row \"Bolt M8x30.1\"; lay plane xy row \"Bolt M8x30.1\"");
    all(&mut a, "rename row \"Bolt M8x30.1\" to Screw; copy row Screw.1; instance row Screw.1");
    assert!((volume(&a, "Screw.1") - was).abs() < 1e-6);
    // as a tool; and what is drawn free makes parts of its own while a bolt is the active part
    all(&mut a, "cut row Block.1 by Screw.1; activate row Screw.1; sketch xy; circle at 0 0 radius 3; extrude height 5; delete row Screw.1.1; combine row Block.1; delete row Screw.1");
}

#[test]
fn a_part_marked_by_hand_is_protected_until_the_mark_is_off() {
    let mut a = app(&format!("{BLOCK}; fasteners.standard name Bearing row Block.1"));
    assert_eq!((kind_of(doc(&a, "Block.1")), icon(&a, "Block.1").0), (Some(PartKind::Protected), "tree.part_standard"));
    assert!(!a.run("sketch cut on 1 face top") && a.note.contains("fasteners.standard off row \"Block.1\""), "{}", a.note);
    all(&mut a, "fasteners.standard off row Block.1; sketch cut on 1 face top");
    assert_eq!(icon(&a, "Block.1").0, "tree.part");
}

#[test]
fn a_file_of_an_older_version_with_a_changed_bolt_opens_as_it_was() {
    let old = "fasteners.bolt size M8 length 30; activate row \"Bolt M8x30.1\"";
    let mut a = app(old);
    let mut lines = a.project.recipe().to_vec();
    lines.extend(["hole off", "copy row \"Bolt M8x30.1\"", "mirror plane xy row \"Bolt M8x30.1\"", "material name Steel S235 row \"Bolt M8x30.1\""].map(String::from));
    a = app("");
    a.load(&lines.join("\n")).unwrap();
    assert!(doc(&a, "Bolt M8x30.1").negative.is_none() && a.project.words_of(a.project.find("Bolt M8x30.1").unwrap()).material.is_some(), "{}", a.note);
    assert!(doc(&a, "Bolt M8x30.2").standard.is_some(), "the old line copied the mark too");
    // undo runs the lines again; what was done can be taken back
    all(&mut a, "mirror off row \"Bolt M8x30.1\"; undo");
    // the material belongs to the part, not to the protected model (0.0.75): it may change
    assert!(a.run("material off row \"Bolt M8x30.1\""), "{}", a.note);
    assert!(!a.run("mirror plane xy row \"Bolt M8x30.2\""), "{}", a.note);
}

#[test]
fn a_copy_is_an_ordinary_part_and_an_instance_is_not() {
    let mut a = app("fasteners.bolt size M8 length 30; instance row \"Bolt M8x30.1\"; copy row \"Bolt M8x30.1\"");
    assert!(a.note.starts_with("Bolt M8x30.2 is a part of your own now, not a standard part"), "{}", a.note);
    assert_eq!(a.project.recipe().last().unwrap(), "copy row \"Bolt M8x30.1\" own_part");
    let (bolt, copy) = (row(&a, "Bolt M8x30.1"), row(&a, "Bolt M8x30.2"));
    assert_eq!((kind_of(doc(&a, "Bolt M8x30.2")), icon(&a, "Bolt M8x30.2")), (None, ("tree.part", false)));
    let tint = doc(&a, "Bolt M8x30.2").tint.unwrap();
    assert_eq!(a.color_of(copy), a.set.part_color(tint));
    assert_ne!(a.color_of(copy), a.color_of(bolt));
    // the table counts the bolt and its instance, not the copy
    assert!(a.run("table fasteners list"));
    let line = a.note.lines().find(|l| l.starts_with("M8 ")).unwrap().to_string();
    assert!(line.contains("2 (Bolt M8x30.1, Bolt M8x30.1.1)"), "{line}");
    // the copy can be changed; an STL file then has the body as it is, not the mesh of the bolt
    let was = volume(&a, "Bolt M8x30.2");
    let stl = |a: &App, n: &str| crate::stl::write(&a.project, Some(row(a, n)), &crate::stl::Options { placed: false, chord: 0.05, angle: 0.0, threads: true, clearance: 0.1, turn: a.export_turn(), without: vec![], ..a.stl_options() }).unwrap().2;
    assert_eq!((stl(&a, "Bolt M8x30.1"), stl(&a, "Bolt M8x30.2")), (1, 1));
    all(&mut a, "activate row \"Bolt M8x30.2\"; sketch cut on 1 face top; circle at 0 0 radius 2; extrude height 3 cut");
    assert!(volume(&a, "Bolt M8x30.2") < was - 1.0, "{}", a.note);
    assert_eq!((stl(&a, "Bolt M8x30.1"), stl(&a, "Bolt M8x30.2")), (1, 0));
    // saved and opened again, and after undo
    let mut again = app("");
    again.load(&a.project.recipe().join("\n")).unwrap();
    assert_eq!(again.project.list(), a.project.list());
    all(&mut a, "undo");
    assert!(doc(&a, "Bolt M8x30.2").standard.is_none());
}

#[test]
fn the_parts_of_a_copied_assembly_follow_the_same_rule() {
    let mut a = app("assembly name Set; fasteners.bolt size M8 length 30; fasteners.nut size M8");
    all(&mut a, "copy row Set.1");
    assert!(!a.project.recipe().last().unwrap().contains("own_part"), "instances stay what they are");
    all(&mut a, "copy row Set.1 parts copies");
    assert!(a.note.contains("2 copies of standard parts are ordinary parts now"), "{}", a.note);
    assert_eq!((kind_of(doc(&a, "Bolt M8x30.2")), kind_of(doc(&a, "Nut M8.2"))), (None, None));
    all(&mut a, "copy row Set.1 parts instances own \"Nut M8.1\"");
    assert_eq!(kind_of(doc(&a, "Nut M8.3")), None, "{}", a.note);
}

#[test]
fn stock_is_cut_like_any_part_and_its_copy_is_stock() {
    bars(BARS);
    let mut a = app(&format!("{BLOCK}; {BAR}"));
    assert!(a.project.list().contains("stock: Square 20x100"), "{}", a.project.list());
    all(&mut a, "copy row \"Square 20x100.1\"");
    assert_eq!((kind_of(doc(&a, "Square 20x100.2")), icon(&a, "Square 20x100.2").0), (Some(PartKind::Stock), "tree.part_stock"));
    assert!(!a.project.recipe().last().unwrap().contains("own_part"));
    let bar = "Square 20x100.1";
    all(&mut a, &format!("activate row \"{bar}\"; sketch cut on 1 face top; rect from 5 5 to 15 15; extrude height 20 cut; cut row \"{bar}\" by Block.1; material name Steel S235 row \"{bar}\""));
    assert!((volume(&a, bar) - (40000.0 - 2000.0 - 4000.0)).abs() < 1e-6, "{}", volume(&a, bar));
    all(&mut a, &format!("mirror plane yz row \"{bar}\""));
    // a bolt drills it
    all(&mut a, "fasteners.bolt size M8 length 30; place dx 10 dy 10 dz 80 row \"Bolt M8x30.1\"");
    let hole = std::f64::consts::PI * 4.5 * 4.5 * 20.0;
    assert!((volume(&a, "Square 20x100.2") - (40000.0 - hole)).abs() < 1.0, "{}", volume(&a, "Square 20x100.2"));
}

#[test]
fn two_libraries_may_give_their_table_of_sizes_the_same_file_name() {
    let one = |name: &str, sizes: &str| crate::addons::data::build(name, &BARS.replace("bars", name), sizes, "", 'x').unwrap_or_else(|e| panic!("{e}")).library.unwrap();
    let (a, b) = (one("rods", "rods = {\n  { side = 7 },\n}\n"), one("rails", "rails = {\n  { side = 9 },\n  { side = 11 },\n}\n"));
    assert_eq!(a.sizes.0.file, b.sizes.0.file);
    let mut lib = crate::library::Library::defaults();
    for l in [a, b] {
        lib.take_sizes(l.sizes, l.sizes.builtin());
    }
    let sides = |l: &crate::addons::library::PartLibrary| lib.sizes(l.sizes).iter().map(|r| r.n("side")).collect::<Vec<_>>();
    assert_eq!((sides(a), sides(b)), (vec![7.0], vec![9.0, 11.0]));
}
