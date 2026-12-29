// body, part, instance: what docs/spec-standard-parts-executions.md says, tried through the program
use crate::app::{App, On};
use crate::project::Kind;
use crate::settings::Settings;
use crate::tree_view::What;

fn app(lines: &str) -> App {
    let mut a = App::new(Settings::defaults());
    a.script("size 1200 800").unwrap();
    for l in lines.lines().map(str::trim).filter(|l| !l.is_empty()) {
        assert!(a.run(l), "{l}: {}", a.note);
    }
    a
}

fn row(a: &App, name: &str) -> usize {
    a.project.find(name).unwrap_or_else(|e| panic!("{e}\n{}", a.project.list()))
}

/// the number of the part of a row
fn part(a: &App, name: &str) -> usize {
    a.project.item_of(row(a, name)).unwrap().number
}

fn holes(a: &App, name: &str) -> usize {
    a.project.doc_at(row(a, name)).unwrap().part.as_ref().unwrap().holes
}

/// the same project from its formula (a file) and from undo give the same state
fn comes_back(a: &App) {
    let text = a.project_text();
    let mut b = App::new(Settings::defaults());
    b.load(&text).unwrap_or_else(|e| panic!("{e}\n{text}"));
    assert_eq!(a.project.list().replace(", active", ""), b.project.list().replace(", active", ""));
    assert_eq!(a.project.inner(), b.project.inner(), "{text}");
    let mut c = App::new(Settings::defaults());
    c.load(&text).unwrap();
    assert!(c.run("rename row 0 to Something") && c.run("undo"), "{}", c.note);
    assert_eq!(a.project.inner(), c.project.inner());
}

const PLATE: &str = "rect from -60 -40 to 60 40\nextrude height 10\n";

#[test]
fn two_bolts_of_different_strength_are_one_body_and_two_parts() {
    let before = crate::doc::rebuilds();
    let mut a = app("fasteners.bolt size M8 length 30 strength 8.8 coating zinc");
    let once = crate::doc::rebuilds() - before;
    let before = crate::doc::rebuilds();
    assert!(a.run("fasteners.bolt size M8 length 30 strength A2-70"), "{}", a.note);
    // the model is there already: nothing is built
    assert!(once > 0 && crate::doc::rebuilds() == before);
    assert_eq!((a.project.bodies().len(), a.project.items.len()), (1, 2), "{}", a.project.list());
    assert_ne!(part(&a, "Bolt M8x30.1"), part(&a, "Bolt M8x30.2"));
    // the same once more is the same part; another length is another body
    assert!(a.run("fasteners.bolt size M8 length 30 strength 8.8 coating zinc") && a.run("fasteners.bolt size M8 length 40 strength 8.8"), "{}", a.note);
    assert_eq!((a.project.bodies().len(), a.project.items.len()), (2, 3));
    assert_eq!(part(&a, "Bolt M8x30.1"), part(&a, "Bolt M8x30.3"));
    // they look different, and the mass is that of each material
    assert_ne!(a.color_of(row(&a, "Bolt M8x30.1")), a.color_of(row(&a, "Bolt M8x30.2")));
    assert_eq!(a.color_of(row(&a, "Bolt M8x30.1")), a.color_of(row(&a, "Bolt M8x30.3")));
    let mass = |n: &str| a.project.mass(row(&a, n)).unwrap();
    assert!((mass("Bolt M8x30.2") / mass("Bolt M8x30.1") - 7.9 / 7.85).abs() < 1e-12);
    comes_back(&a);
}

#[test]
fn the_key_of_a_part_comes_from_its_content() {
    let a = app("fasteners.bolt size M8 length 30 strength 8.8 coating zinc");
    let b = app("rect from 0 0 to 5 5\nextrude height 3\nfasteners.nut size M8\nfasteners.bolt size M8 length 30 coating \"zinc plated\" strength 8.8 name Other\nplace row Other dx 7");
    let key = |a: &App, n: &str| a.project.key_of(row(a, n)).unwrap();
    assert_eq!(key(&a, "Bolt M8x30.1"), key(&b, "Other"));
    // (a change of the fields of the key gives every part of every project another one)
    assert_eq!(key(&a, "Bolt M8x30.1"), "a0ed2501f864d02c");
    let c = app("fasteners.bolt size M8 length 30 strength 10.9");
    assert_ne!(key(&a, "Bolt M8x30.1"), key(&c, "Bolt M8x30.1"));
    // an own part: by its shape. A copy has the same key, a mirror image another one
    let mut d = app("poly points 0 0 20 0 0 7\nextrude height 3\ncopy row Part.1\ncopy row Part.1");
    assert!(d.run("place row Part.2 dx 9 dz 4") && d.run("mirror plane yz row Part.3"), "{}", d.note);
    assert_eq!(key(&d, "Part.1"), key(&d, "Part.2"));
    assert_ne!(key(&d, "Part.1"), key(&d, "Part.3"));
    assert_eq!(d.project.bodies().len(), 3, "own copies are not linked by the program");
}

#[test]
fn what_a_norm_offers_is_a_list_whose_rows_are_switched_off() {
    let mut a = app("");
    assert!(!a.run("fasteners.bolt size M8 length 30 strength 9.8") && a.note.contains("A2-70 stainless plain") && a.note.contains("iso-4017.lua"), "{}", a.note);
    let file = crate::addons::fasteners::tables::OFFER_BOLT;
    let text = file.builtin().replacen("{ strength = \"10.9\"", "{ off = true, strength = \"10.9\"", 2);
    a.lib.take_sizes(file, &text);
    assert!(a.lib.problem.is_none(), "{:?}", a.lib.problem);
    assert!(!a.run("fasteners.bolt size M8 length 30 strength 10.9") && a.note.contains("switched off"), "{}", a.note);
    assert!(a.run("fasteners.bolt size M30 length 100 strength 12.9"), "no table of size against strength: {}", a.note);
    // every norm has its own file; the thick washer another one than the plain one
    assert!(a.run("fasteners.washer size M8 strength 300 HV") && a.note.contains("300 HV, steel, zinc flake"), "{}", a.note);
    assert!(a.run("fasteners.washer size M8 thick material stainless A4"), "{}", a.note);
    assert_eq!(a.project.doc_at(row(&a, "Thick washer M8.1")).unwrap().norm.as_deref(), Some("DIN 7349"));
    assert!(a.run("pins.pin diameter 6 length 20 strength A1") && a.run("pins.pin diameter 6 length 20 material steel"), "{}", a.note);
    assert!(a.run("bearings.ball designation 6204 material stainless") && a.run("bearings.ball designation 6204 material chrome steel 100Cr6"), "{}", a.note);
    // M30 bolt, two washers, a pin, a bearing: five bodies, seven parts
    assert_eq!((a.project.bodies().len(), a.project.items.len()), (5, 7), "{}", a.project.list());
    comes_back(&a);
    // the setting for commands that name none; a norm without it gives none
    let mut b = app("");
    b.set.put_quiet("fasteners.execution", "strength 8.8 coating zinc");
    assert!(b.run("fasteners.bolt size M8 length 30") && b.note.contains("8.8, steel, zinc plated"), "{}", b.note);
    assert!(b.run("fasteners.washer size M8") && !b.note.contains("steel"), "{}", b.note);
}

#[test]
fn part_set_on_some_instances_makes_a_part_on_the_same_model() {
    let mut a = app(&format!("{PLATE}instance row Part.1\nplace row Part.1.1 dx 200\ninstance row Part.1\nplace row Part.1.2 dx 400\npart set row Part.1 material \"Steel S235\""));
    // the first one was split off: the others stay one part
    assert_eq!((a.project.bodies().len(), a.project.items.len()), (1, 2));
    assert_eq!(part(&a, "Part.1.1"), part(&a, "Part.1.2"));
    let before = crate::doc::rebuilds();
    // the word material, given to one instance, does the same; and the log says it in the new form
    assert!(a.run("material name \"Aluminium EN AW-5754\" row Part.1.2"), "{}", a.note);
    assert!(a.note.contains("a part of its own on the same model"), "{}", a.note);
    assert_eq!(a.project.recipe().last().unwrap(), "part set row \"Part.1.2\" material \"Aluminium EN AW-5754\"");
    assert_eq!((a.project.bodies().len(), a.project.items.len(), crate::doc::rebuilds()), (1, 3, before));
    // the same words again: one part again
    assert!(a.run("part set row Part.1.2 Part.1.1 material \"Steel S235\"") || a.run("part set row \"Part.1.2\" \"Part.1.1\" material \"Steel S235\""), "{}", a.note);
    assert_eq!(a.project.items.len(), 1, "{}", a.project.list());
    // the whole part by its number; the log names a row, not the number
    assert!(a.run("part set part 1 article 4711 coating blue"), "{}", a.note);
    assert_eq!(a.project.items.len(), 1);
    assert!(a.project.recipe().last().unwrap().starts_with("part set row \"Part.1\" all "), "{:?}", a.project.recipe().last());
    assert!(a.run("parts") && a.note.contains("3 x Part") && a.note.contains("article 4711"), "{}", a.note);
    // a change of the model changes all three
    assert!(a.run("part set row Part.1.1 material off") && a.run("sketch add on 1 face top") && a.run("circle at 0 0 radius 5") && a.run("extrude height 5"), "{}", a.note);
    for n in ["Part.1", "Part.1.1", "Part.1.2"] {
        assert!((a.project.doc_at(row(&a, n)).unwrap().part.as_ref().unwrap().volume - 96000.0 - 125.0 * std::f64::consts::PI).abs() < 1e-6);
    }
    for bad in ["part set row Part.1", "part set row Part.1 density -3", "part set row Part.1 color red", "part set row Sketch.1 material X", "part set part 99 material X", "part set row Nobody material X"] {
        let was = a.project.inner();
        assert!(!a.run(bad), "{bad}");
        assert_eq!(was, a.project.inner(), "{bad}");
    }
    comes_back(&a);
}

#[test]
fn the_setting_changes_all_instances_and_old_lines_mean_what_they_meant() {
    let text = format!("{PLATE}instance row Part.1\nplace row Part.1.1 dx 200");
    let mut a = app(&text);
    a.set.put_quiet("parts.on_one", "all");
    assert!(a.run("material name \"Steel S235\" row Part.1.1"), "{}", a.note);
    assert_eq!((a.project.items.len(), a.project.words_of(row(&a, "Part.1")).material.as_deref()), (1, Some("Steel S235")));
    // a file of before 0.0.75: the material of an instance is that of its part, whatever the setting says today
    let mut b = App::new(Settings::defaults());
    b.load(&format!("{text}\nmaterial name \"Steel S235\" row \"Part.1.1\"")).unwrap();
    assert_eq!((b.project.items.len(), b.project.words_of(row(&b, "Part.1")).material.as_deref()), (1, Some("Steel S235")));
    comes_back(&b);
}

#[test]
fn bolts_of_an_old_file_share_what_is_the_same_and_can_still_differ() {
    let bolt = "fasteners.bolt diameter 8 pitch 1.25 length 30 across_flats 13 head_height 5.3 hole 9 from M8 name Bolt M8x30";
    let lines = format!("{PLATE}{bolt}\n{bolt}\n{bolt}\n{bolt}\nmaterial name X row \"Bolt M8x30.2\"\nplace row \"Bolt M8x30.1\" dx -30 dy 0 dz 0\nplace row \"Bolt M8x30.2\" dx 0 dy 0 dz 0\nplace row \"Bolt M8x30.3\" dx 30 dy 0 dz 0\ninstance row \"Bolt M8x30.2\"\nplace row \"Bolt M8x30.2.1\" dx 0 dy 25 dz 0");
    let load = |more: &str| {
        let mut a = App::new(Settings::defaults());
        a.load(&format!("{lines}\n{more}")).unwrap_or_else(|e| panic!("{more}: {e}"));
        a
    };
    let a = load("");
    assert_eq!((a.project.bodies().len(), a.project.items.len(), holes(&a, "Part.1")), (2, 3, 4), "{}", a.project.list());
    assert_eq!(part(&a, "Bolt M8x30.2"), part(&a, "Bolt M8x30.2.1"));
    // the row that carries the body goes: the others stay, with their holes; an instance goes with its own row
    let b = load("delete row \"Bolt M8x30.1\"");
    assert_eq!((b.project.bodies().len(), holes(&b, "Part.1")), (2, 3), "{}", b.project.list());
    assert!(b.project.find("Bolt M8x30.2.1").is_ok());
    let c = load("delete row \"Bolt M8x30.2\"");
    assert!(c.project.find("Bolt M8x30.2.1").is_err() && holes(&c, "Part.1") == 3, "{}", c.project.list());
    // a line of before the protection that changed one bolt changes only that one
    let mut d = load("mirror plane xy row \"Bolt M8x30.3\"\nfasteners.threadform angle 90 row \"Bolt M8x30.1\"");
    assert_eq!(d.project.bodies().len(), 4, "{}", d.project.list());
    assert_eq!((d.project.doc_at(row(&d, "Bolt M8x30.1")).unwrap().thread_angle, d.project.doc_at(row(&d, "Bolt M8x30.2")).unwrap().thread_angle), (90.0, 60.0));
    // a pin (an ordinary tool) that shares its body cuts where it stands itself
    let e = "pins.pin diameter 6 length 20 chamfer 1.2 from 6 name Pin 6x20";
    let e = load(&format!("{e}\n{e}\nplace row \"Pin 6x20.2\" dx 45 dy 0 dz -5\ncut row \"Part.1\" by \"Pin 6x20.2\""));
    let at = e.project.doc_at(row(&e, "Part.1")).unwrap().part.as_ref().unwrap();
    assert!(at.points.iter().any(|p| (p[0] - 48.0).abs() < 0.1 && p[1].abs() < 1.0), "the hole stands at 45 0");
    for x in [&a, &b, &c, &d, &e] {
        comes_back(x);
    }
    // copies are parts of their own, as they were
    assert!(d.run("copy row \"Bolt M8x30.2\"") && d.note.contains("a part of your own now"), "{}", d.note);
}

#[test]
fn a_replacement_keeps_the_place_and_changes_the_holes() {
    let four = "fasteners.bolt size M8 length 30 strength 8.8\nplace row \"Bolt M8x30.1\" dx -40\nfasteners.bolt size M8 length 30 strength 8.8\nplace row \"Bolt M8x30.2\" dx -10\nfasteners.bolt size M8 length 30 strength 8.8\nplace row \"Bolt M8x30.3\" dx 20\nfasteners.bolt size M8 length 30 strength A2-70\nplace row \"Bolt M8x30.4\" dx 45";
    let mut a = app(&format!("{PLATE}{four}"));
    let area = |d: f64| 10.0 * std::f64::consts::PI * d * d / 4.0;
    let volume = |a: &App| a.project.doc_at(row(a, "Part.1")).unwrap().part.as_ref().unwrap().volume;
    assert!((volume(&a) - 96000.0 + 4.0 * area(9.0)).abs() < 1e-6);
    // another strength: no geometry is touched
    let before = crate::doc::rebuilds();
    assert!(a.run("replace row \"Bolt M8x30.1\" with fasteners.bolt size M8 strength 10.9"), "{}", a.note);
    assert!(a.run("replace row \"Bolt M8x30.2\" with part 3"), "{}", a.note);
    assert_eq!((crate::doc::rebuilds() - before, a.project.bodies().len()), (0, 2));
    assert_eq!(part(&a, "Bolt M8x30.2"), part(&a, "Bolt M8x30.4"));
    assert!(a.project.recipe().last().unwrap().ends_with("with row \"Bolt M8x30.2\"") || a.project.recipe().last().unwrap().ends_with("with row \"Bolt M8x30.4\""), "{:?}", a.project.recipe().last());
    // another size: another body, its name, its hole; the length is that of the old one
    let pose = a.project.pose_of(row(&a, "Bolt M8x30.1"));
    assert!(a.run("replace row \"Bolt M8x30.1\" with fasteners.bolt size M10 strength 8.8"), "{}", a.note);
    assert_eq!(a.project.pose_of(row(&a, "Bolt M10x30.1")), pose);
    assert!(crate::doc::rebuilds() > before && a.project.bodies().len() == 3);
    assert!((volume(&a) - 96000.0 + 3.0 * area(9.0) + area(11.0)).abs() < 1e-6, "{}", volume(&a));
    // all of a part, all but one
    assert!(a.run(&format!("replace part {} except \"Bolt M8x30.4\" with part {}", part(&a, "Bolt M8x30.2"), part(&a, "Bolt M10x30.1"))), "{}", a.note);
    assert_eq!((a.project.places_of_item(part(&a, "Bolt M10x30.1")).len(), row(&a, "Bolt M8x30.4") > 0), (2, true));
    comes_back(&a);
    for bad in ["replace row \"Bolt M10x30.1\"", "replace row \"Bolt M10x30.1\" with part 77", "replace row \"Bolt M10x30.1\" with fasteners.bolt size M7", "replace row \"Bolt M10x30.1\" with rect", "replace row \"Sketch.1\" with part 1", "replace part 1 except Part.1 with part 1"] {
        let was = a.project.inner();
        assert!(!a.run(bad), "{bad}: {}", a.note);
        assert_eq!(was, a.project.inner(), "{bad}");
    }
    let was = a.project.inner();
    assert!(a.run("replace row \"Bolt M10x30.1\" with fasteners.bolt size M12 length 40") && a.run("undo"), "{}", a.note);
    assert_eq!(was, a.project.inner());
}

#[test]
fn an_array_is_one_part_with_its_first_one() {
    let mut a = app(&format!("{PLATE}fasteners.bolt size M6 length 20 strength 8.8\nplace row \"Bolt M6x20.1\" dx -50\narray row \"Bolt M6x20.1\" line dx 20 dy 0 dz 0 count 6\nfasteners.bolt size M6 length 20 strength 8.8\nplace row \"Bolt M6x20.2\" dy 30"));
    assert_eq!((a.project.places_of_item(part(&a, "Bolt M6x20.1")).len(), holes(&a, "Part.1")), (7, 7));
    assert!(!a.run("part set row \"Bolt M6x20.1.3\" strength 10.9") && a.note.contains("member"), "{}", a.note);
    assert!(a.run("part set row Array.1 strength 10.9"), "{}", a.note);
    assert_eq!(a.project.places_of_item(part(&a, "Bolt M6x20.1")).len(), 6);
    assert!(a.run("replace row Array.1 with fasteners.bolt size M8 length 20 strength 8.8"), "{}", a.note);
    assert_eq!((a.project.places_of_item(part(&a, "Bolt M8x20.1")).len(), holes(&a, "Part.1")), (6, 7), "{}", a.project.list());
    assert!(a.project.find("Bolt M6x20.1.3").is_err() && a.project.array_of(row(&a, "Array.1")).unwrap().source == "Bolt M8x20.1");
    comes_back(&a);
}

#[test]
fn a_part_that_carries_a_cut_model_is_not_taken_from_the_others() {
    let mut a = app(&format!("{PLATE}rect from 0 0 to 10 10\nextrude height 20\nplace row Part.2 dz -5\ncut row Part.1 by Part.2\ninstance row Part.1\nplace row Part.1.1 dx 300\npart set row Part.1.1 material \"Steel S235\""));
    let was = a.project.inner();
    assert!(!a.run("delete row Part.1") && a.note.contains("carries the model"), "{}", a.note);
    assert!(!a.run("replace row Part.1 with fasteners.nut size M8") && a.note.contains("carries the model"), "{}", a.note);
    assert_eq!(was, a.project.inner());
    // the cut taken back: the other row carries the model on
    assert!(a.run("combine row Part.1") && a.run("delete row Part.1"), "{}", a.note);
    assert!(matches!(a.project.nodes[row(&a, "Part.1.1")].kind, Kind::Part(_)));
    comes_back(&a);
}

/// the y of the middle of a line of the tree
fn y_of(a: &App, n: usize) -> f64 {
    a.bar_h() + 8.0 + (n as f64 + 1.5) * a.row_h()
}

fn texts(a: &App) -> Vec<String> {
    a.rows().iter().map(|l| "  ".repeat(l.depth) + &match l.what { What::Row => a.project.nodes[l.row].name.clone(), What::Sketches => String::from("Sketches"), _ => a.line_text(l) }).collect()
}

#[test]
fn the_tree_lays_equal_parts_into_folders() {
    let mut a = app(&format!("{PLATE}fasteners.washer size M6\nfasteners.bolt size M6 length 20 strength 8.8\nplace row \"Bolt M6x20.1\" dx -50\narray row \"Bolt M6x20.1\" line dx 20 dy 0 dz 0 count 6\nfasteners.bolt size M6 length 20 strength 8.8\nplace row \"Bolt M6x20.2\" dy 30\nfasteners.bolt size M6 length 20 strength 10.9"));
    let v = texts(&a);
    assert_eq!(v[0], "Sketch.1");
    assert!(v[1].starts_with("Bolt M6x20  7 x  8.8, steel") && v[2].starts_with("  model 3  ") && v[3] == "  Array.1" && v[4] == "  Bolt M6x20.2", "{v:?}");
    // a part that stands once has no folder; the order is that of the names
    assert_eq!(v[5..], ["Bolt M6x20.3", "Part.1", "Washer M6.1"], "{v:?}");
    // the eye of the folder: all of them
    let click = |a: &mut App, x: f64, n: usize| {
        let y = y_of(a, n);
        a.script(&format!("click {x} {y}")).unwrap();
    };
    click(&mut a, 14.0, 1);
    assert!(!a.project.nodes[row(&a, "Array.1")].shown && !a.project.nodes[row(&a, "Bolt M6x20.2")].shown && a.project.nodes[row(&a, "Bolt M6x20.3")].shown, "{}", a.note);
    click(&mut a, 14.0, 1);
    assert!(a.project.nodes[row(&a, "Array.1")].shown);
    // a click chooses all, the body everything on the model
    click(&mut a, 120.0, 1);
    assert_eq!(a.picks.len(), 2, "{}", a.note);
    click(&mut a, 120.0, 2);
    assert_eq!(a.picks.len(), 3, "{}", a.note);
    // folded, unfolded; a single part has its body in it, an array its members
    let right = a.tree_w() - 12.0;
    click(&mut a, right, 1);
    assert_eq!(texts(&a).len(), 5);
    click(&mut a, right, 1);
    click(&mut a, right, 3);
    assert_eq!(texts(&a).len(), 8 + 6);
    click(&mut a, right, 3);
    click(&mut a, right, 6);
    assert!(texts(&a)[7].starts_with("  model 1  "), "{:?}", texts(&a));
    // nothing is moved by a folder
    let log = a.project.recipe().len();
    a.script(&format!("drag 120 {} 120 {}", y_of(&a, 6), y_of(&a, 1))).unwrap();
    assert!(a.note.contains("nothing is moved") && a.project.recipe().len() == log, "{}", a.note);
    // by body, and without folders
    a.set.put_quiet("tree.group", "body");
    assert!(texts(&a)[1].starts_with("Bolt M6x20  8 x  model 3, 2 parts"), "{:?}", texts(&a));
    a.set.put_quiet("tree.group", "off");
    assert_eq!(a.rows().len(), a.project.nodes.len());
    a.set.put_quiet("tree.group", "part");
    // a large folder starts folded; the row that is chosen is shown by its folder
    for _ in 0..12 {
        assert!(a.run("fasteners.nut size M6"));
    }
    let nuts = texts(&a).iter().position(|t| t.starts_with("Nut M6  12 x")).unwrap();
    assert!(texts(&a)[nuts + 1].starts_with("Part.1"));
    assert_eq!(a.line_of(row(&a, "Nut M6.7")), Some(nuts));
    let l = a.rows()[nuts];
    a.menu_do(On::Rows(l), crate::tree_view::REMOVE);
    assert!(a.project.find("Nut M6.7").is_err(), "{}", a.note);
    let _ = a.frame();
}

#[test]
fn step_has_one_product_per_part_with_its_colour() {
    let a = app("fasteners.bolt size M8 length 30 strength 8.8\nfasteners.bolt size M8 length 30 strength 8.8\nfasteners.bolt size M8 length 30 strength 10.9\ninstance row \"Bolt M8x30.3\"");
    let text = crate::stepasm::write(&a.project, &a.lib, &a.set, None, "all", &crate::project::ID).unwrap();
    assert_eq!((text.matches("MANIFOLD_SOLID_BREP(").count(), text.matches("NEXT_ASSEMBLY_USAGE_OCCURRENCE(").count()), (2, 4));
    let tree = cadaster_kernel::read_step_tree(text.as_bytes()).unwrap();
    assert_ne!(tree.parts[0].colour, tree.parts[1].colour);
}

#[test]
fn the_cover_is_one_model_in_three_materials() {
    let mut a = app("");
    let text = include_str!("../../../examples/cover-three-materials.cdf");
    for l in text.lines().filter(|l| !l.starts_with('#') && !l.trim().is_empty()) {
        assert!(a.run(l), "{l}: {}", a.note);
    }
    assert!(a.run("parts"), "{}", a.note);
    assert!(a.note.starts_with("3 parts on 1 model"), "{}", a.note);
    let mass = |n: &str| a.project.mass(row(&a, n)).unwrap();
    let v = a.project.doc_at(row(&a, "Cover.1")).unwrap().part.as_ref().unwrap().volume / 1000.0;
    for (n, d) in [("Cover.1", 2.67), ("Cover.1.1", 7.85), ("Cover.1.2", 7.9)] {
        assert!((mass(n) - v * d).abs() < 1e-9, "{n}");
    }
    comes_back(&a);
}

#[test]
fn a_saved_part_keeps_its_words() {
    let mut a = app(&format!("{PLATE}part set row Part.1 material \"Steel S235\" coating \"blue paint\" article 0815 color #112233"));
    let lines = a.project.part_lines(row(&a, "Part.1")).unwrap().0;
    assert!(a.run("part name Again"), "{}", a.note);
    for l in &lines {
        assert!(a.run(&format!("history {l}")), "{l}: {}", a.note);
    }
    assert_eq!(a.project.words_of(row(&a, "Again")), a.project.words_of(row(&a, "Part.1")));
    comes_back(&a);
}
