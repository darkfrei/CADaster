// tests of the profiles: every size as a body, its area and mass against the table; the command
// and what it refuses; switches; a folder of a maker; bars that are cut, saved, copied; the cut
// list; STEP files; the panel.
use super::lists::pieces;
use super::section::{numbers, origin};
use super::tree::{tree, Norm, Size, Tree, OTHER};
use crate::app::App;
use crate::project::Kind;
use crate::settings::Settings;
use std::path::{Path, PathBuf};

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

fn no(a: &mut App, line: &str) -> String {
    let n = a.project.recipe().len();
    assert!(!a.run(line), "{line}: {}", a.note);
    assert_eq!(a.project.recipe().len(), n);
    a.note.clone()
}

fn doc<'a>(a: &'a App, name: &str) -> &'a crate::doc::Doc {
    match &a.project.nodes[a.project.find(name).unwrap_or_else(|e| panic!("{e}"))].kind {
        Kind::Part(d) => d,
        _ => panic!("{name} is no part"),
    }
}

fn volume(a: &App, name: &str) -> f64 {
    doc(a, name).part.as_ref().unwrap().volume
}

fn sizes() -> Vec<(&'static Norm, &'static Size)> {
    tree().norms.iter().flat_map(|n| n.sizes.iter().map(move |s| (n, s))).collect()
}

/// builds these sizes as bars of 50 mm; every one is a closed body with the volume of its area
fn build(some: Vec<(&'static Norm, &'static Size)>) {
    let (start, count) = (std::time::Instant::now(), some.len());
    let mut bad = vec![];
    for (n, s) in some {
        // (a fresh program for each would take longer than the body)
        let mut a = App::new(Settings::defaults());
        if !a.run(&format!("profiles.bar type {} norm \"{}\" size \"{}\" length 50", n.typ, n.name, s.name)) {
            bad.push(format!("{}/{}: {}", n.path(), s.name, a.note));
            continue;
        }
        let p = a.part_of(0).unwrap();
        let area = numbers(&tree().section(n, s).unwrap()).unwrap().area;
        if let Err(e) = p.solid.check() {
            bad.push(format!("{}/{}: not valid: {e:?}", n.path(), s.name));
        }
        if (p.volume / 50.0 / area - 1.0).abs() > 1e-9 {
            bad.push(format!("{}/{}: volume {} for the area {area}", n.path(), s.name, p.volume));
        }
    }
    println!("{count} sizes built in {:.1} s", start.elapsed().as_secs_f64());
    assert!(bad.is_empty(), "{}:\n{}", bad.len(), bad.join("\n"));
}

#[test]
fn five_sizes_of_every_type_build() {
    let mut some = vec![];
    for t in &tree().types {
        let own: Vec<_> = sizes().into_iter().filter(|(n, _)| n.typ == t.word).collect();
        some.extend((0..5).map(|k| own[k * (own.len() - 1) / 4]));
    }
    assert_eq!(some.len(), 50);
    build(some);
}

#[test]
#[ignore]
fn every_size_builds() {
    build(sizes());
}

#[test]
fn the_tree_is_whole_and_every_area_and_mass_is_that_of_its_row() {
    let t = tree();
    assert!(t.problems.is_empty(), "{:?}", t.problems);
    assert_eq!((t.types.len(), t.norms.len(), sizes().len()), (10, 19, 1302));
    // every material is one of the library of the program
    let lib = crate::library::Library::defaults();
    let density = |m: &str| lib.material(&t.mat(m).unwrap().material).unwrap_or_else(|| panic!("{m}")).density * 1000.0;
    t.mats.iter().for_each(|m| assert!(density(&m.name) > 0.0));
    let (mut areas, mut masses) = (vec![], vec![]);
    for (n, s) in sizes() {
        assert!(matches!(s.sources, Some(1.0 | 2.0)), "{}", s.name);
        let v = numbers(&t.section(n, s).unwrap()).unwrap();
        // the box is the printed height and width, its middle at 0 0
        let c = origin(&v, "box_centre");
        assert!(c[0].abs().max(c[1].abs()) < 1e-9, "{}: {c:?}", s.name);
        // half a unit of the last digit in the table is the rounding (a zero at the end of a
        // printed number is lost there, so this may take a rounding for ten times what it was)
        let off = |x: f64, printed: f64| {
            let digits = format!("{printed}").split_once('.').map_or(0, |d| d.1.len()) as i32;
            let half = 0.5 * 10f64.powi(-digits);
            (x / printed - 1.0, (x - printed).abs() / half)
        };
        if let Some(a) = s.area {
            areas.push((format!("{}/{}", n.path(), s.name), off(v.area / 100.0, a)));
        }
        if let Some(m) = s.mass {
            masses.push((format!("{}/{}", n.path(), s.name), off(v.area * n.density.unwrap_or_else(|| density(&n.base)) * 1e-6, m)));
        }
    }
    for (what, list) in [("area", &mut areas), ("mass", &mut masses)] {
        list.sort_by(|a, b| b.1 .0.abs().total_cmp(&a.1 .0.abs()));
        println!("{what}: {} rows, {} outside the rounding of the last digit (above 1.0), {} over 1 %", list.len(), list.iter().filter(|x| x.1 .1 > 1.001).count(), list.iter().filter(|x| x.1 .0.abs() > 0.01).count());
        list.iter().take(8).for_each(|x| println!("  {}: {:+.3} %, {:.2} times the rounding", x.0, x.1 .0 * 100.0, x.1 .1));
        assert!(list.iter().all(|x| x.1 .0.abs() < 0.01), "{what}: {:?}", list[0]);
    }
}

#[test]
fn the_numbers_of_a_section_are_right() {
    // a half round: area, centroid 4r / 3 pi above the flat side, box; and a hole beside the middle
    let half = vec![String::from("poly points -6 0 6 0 arc -6 0 around 0 0 left")];
    let v = numbers(&half).unwrap();
    let pi = std::f64::consts::PI;
    assert!((v.area - 18.0 * pi).abs() < 1e-9 && v.centroid[0].abs() < 1e-9 && (v.centroid[1] - 8.0 / pi).abs() < 1e-9, "{v:?}");
    assert!((v.hi[1] - 6.0).abs() < 1e-9 && v.lo[1].abs() < 1e-9, "{v:?}");
    let v = numbers(&[String::from("rect from 0 0 to 10 4"), String::from("circle at 2 2 radius 1")]).unwrap();
    assert!((v.area - (40.0 - pi)).abs() < 1e-9 && (v.centroid[0] - (200.0 - 2.0 * pi) / (40.0 - pi)).abs() < 1e-9, "{v:?}");
    // a rounded inside corner bends the other way
    let v = numbers(&[String::from("poly points 0 0 10 0 10 4 6 4 arc 4 6 around 6 6 right points 4 10 0 10")]).unwrap();
    assert!((v.area - (64.0 + 4.0 - pi)).abs() < 1e-9, "{v:?}");
    // the printed distance of the centroid: UPN 100 1.55 cm from the web, L 50x50x5 1.40 cm (EN tables)
    for (norm, size, axis, x) in [("DIN 1026-1 UPN", "UPN 100", 0, 15.5), ("EN 10056-1 equal", "L 50x50x5", 1, 14.0)] {
        let (n, s) = sizes().into_iter().find(|(n, s)| n.name == norm && s.name == size).unwrap();
        let v = numbers(&tree().section(n, s).unwrap()).unwrap();
        assert!((v.centroid[axis] - v.lo[axis] - x).abs() < 0.1, "{size}: {v:?}");
    }
}

#[test]
fn the_command_writes_everything_out_and_says_what_it_took() {
    let mut a = app("profiles.bar size \"IPE 200\" length 1500");
    assert!(a.note.contains("new stock part IPE 200 x 1500.1") && a.note.contains("(by default: material S235, origin centroid)"), "{}", a.note);
    let line = a.project.recipe()[0].to_string();
    assert!(line.starts_with("profiles.bar type \"beam\" norm \"EN 10365 IPE\" size \"IPE 200\" length 1500 material \"S235\" origin \"centroid\" outline \"poly points -50 -100 50 -100") && line.ends_with("name \"IPE 200 x 1500\""), "{line}");
    let list = a.project.list();
    assert!(list.contains("stock: IPE 200 x 1500 mm, S235, EN 10365 IPE") && list.contains("material: Steel S235"), "{list}");
    let (m, _) = a.mass_of(0).unwrap();
    assert!((m / 1000.0 / 1.5 - 22.4).abs() < 0.1, "{m}");
    // its colour and its picture
    assert_eq!(a.color_of(0), a.set.color("colors.stock_part"));
    assert_eq!(crate::paint::row_icon(&a.project, 0).0, "tree.part_stock");
    // other letters, a name, the origins
    all(&mut a, "profiles.bar size upn100 length 200 origin box_corner name Rail; profiles.bar size=\"UPN 100\" length=200 origin=box_centre");
    let lo = |a: &App, n: &str| doc(a, n).part.as_ref().unwrap().points.iter().fold([f64::MAX; 3], |m, p| [m[0].min(p[0]), m[1].min(p[1]), m[2].min(p[2])]);
    let near = |a: [f64; 3], b: [f64; 3]| (0..3).all(|k| (a[k] - b[k]).abs() < 1e-6);
    assert!(near(lo(&a, "Rail.1"), [0.0; 3]) && near(lo(&a, "UPN 100 x 200.1"), [-25.0, -50.0, 0.0]));
    // the settings give what is left out
    all(&mut a, "profiles.bar");
    assert!(a.note.contains("size IPE 200") && a.note.contains("length 1000"), "{}", a.note);
    // refused in words
    assert!(no(&mut a, "profiles.bar size \"RHS 100x50x5\" length 100").contains("EN 10210-2 and EN 10219-2: add norm \"EN 10210-2\""), "{}", a.note);
    assert!(no(&mut a, "profiles.bar size \"UPN 105\" length 100").contains("near: UPN 100, UPN 120"), "{}", a.note);
    for (l, say) in [("profiles.bar size \"IPE 200\" length 0", "above 0"), ("profiles.bar size \"IPE 200\" length 5 origin middle", "origin is one of"), ("profiles.bar size \"IPE 200\" norm DIN", "no norm DIN"), ("profiles.bar type pipe size \"IPE 200\"", "there is no type pipe"), ("profiles.bar size \"IPE 200\" material Wood", "no material Wood"), ("profiles.bar length 5 type beam", "size is missing"), ("profiles", "profiles.bar"), ("profiles.cut", "not an operation")] {
        assert!(no(&mut a, l).contains(say), "{l}: {}", a.note);
    }
}

#[test]
fn a_bar_is_cut_like_any_part_saved_copied_and_read_again() {
    let mut a = app("profiles.bar size \"RHS 100x50x5\" norm \"EN 10219-2\" length 300 origin box_centre");
    let bar = "RHS 100x50x5 x 300.1";
    let was = volume(&a, bar);
    // a round hole through both walls: a bolt drills it, and a cylinder cuts it
    all(&mut a, "sketch origin -50 0 100 x_axis 0 1 0 y_axis 0 0 1 normal 1 0 0; circle at 0 0 radius 6; make height 100");
    let tool = a.project.name_of(a.project.part);
    all(&mut a, &format!("cut row \"{bar}\" by {tool}"));
    let gone = was - volume(&a, bar);
    assert!((gone - 2.0 * 5.0 * 36.0 * std::f64::consts::PI).abs() < 1.0, "{gone}: {}", a.note);
    // sawn off: 40 mm from the end
    all(&mut a, "sketch origin 0 0 260; rect from -60 -60 to 60 60; make height 100");
    let saw = a.project.name_of(a.project.part);
    all(&mut a, &format!("cut row \"{bar}\" by {saw}; copy row \"{bar}\"; instance row \"{bar}\"; profiles.bar size \"RHS 100x50x5\" norm \"EN 10219-2\" length 300; mirror plane yz row \"{bar}\""));
    let p = pieces(&a);
    assert_eq!(p.iter().map(|p| (p.size.as_str(), p.count)).collect::<Vec<_>>(), [("RHS 100x50x5", 1), ("RHS 100x50x5", 3)], "{p:?}");
    assert!((p[0].length - 300.0).abs() < 1e-6 && (p[1].length - 260.0).abs() < 1e-6, "{p:?}");
    assert!(a.run("profiles.cutlist") && a.note.contains("4 pieces, 1.08 m") && a.note.contains("| 3 | 0.78 |"), "{}", a.note);
    assert!(a.run("table cutlist list") && a.note.contains("RHS 100x50x5 | EN 10219-2 | S235 | 260 | 3"), "{}", a.note);
    let mass: f64 = p.iter().map(|p| p.mass.unwrap()).sum();
    // saved and opened again, with the library switched off too
    for off in [false, true] {
        let mut b = app("");
        if off {
            assert!(b.run("set addons.profiles off"));
        }
        b.load(&a.project.recipe().join("\n")).unwrap();
        assert_eq!(b.project.list(), a.project.list());
        assert_eq!(pieces(&b), p);
        assert!(b.run("undo"), "{}", b.note);
    }
    // another material: the cut list follows the part
    all(&mut a, "material name \"Steel S355\" row \"RHS 100x50x5 x 300.2\"");
    assert!(pieces(&a).iter().any(|p| p.material == "S355" && p.count == 1), "{:?}", pieces(&a));
    assert!((pieces(&a).iter().map(|p| p.mass.unwrap()).sum::<f64>() - mass).abs() < 1e-6);
}

#[test]
fn a_bar_mirrored_across_its_axis_keeps_its_length() {
    let mut a = app("profiles.bar size \"Flat 50x10\" length 120 name Flat");
    for plane in ["xy", "yz"] {
        all(&mut a, &format!("mirror plane {plane} row Flat"));
        assert!((pieces(&a)[0].length - 120.0).abs() < 1e-6, "{plane}: {:?}", pieces(&a));
        all(&mut a, "mirror off row Flat");
    }
}

#[test]
fn what_is_off_is_not_offered_and_refused_with_the_place() {
    let mut a = app("profiles.bar size \"UPN 100\" length 100");
    // only the material of the norm at first
    let why = no(&mut a, "profiles.bar size \"UPN 100\" length 100 material A2");
    assert!(why.contains("UPN 100 in 1.4301 is switched off in the library"), "{why}");
    all(&mut a, "profiles.switch size \"UPN 100\" material A2 on; profiles.bar size \"UPN 100\" length 100 material A2");
    assert_eq!(a.set.s("profiles.on"), "channel/DIN 1026-1 UPN/UPN 100@1.4301");
    assert!(no(&mut a, "profiles.bar size \"UPN 120\" length 100 material V2A").contains("switched off"));
    // the longest path wins; a material alone is for all
    all(&mut a, "profiles.switch material S355 on; profiles.switch type channel material S355 off; profiles.bar size \"IPE 80\" length 10 material S355");
    assert!(no(&mut a, "profiles.bar size \"UPN 80\" length 10 material S355").contains("your settings, profiles.off: channel@S355"), "{}", a.note);
    all(&mut a, "profiles.switch size \"IPE 80\" material S235 off");
    assert!(no(&mut a, "profiles.bar size \"IPE 80\" length 10").contains("beam/EN 10365 IPE/IPE 80@S235"), "{}", a.note);
    // a size, a norm, a type
    for (sw, path) in [("size \"UPN 100\"", "channel/DIN 1026-1 UPN/UPN 100"), ("norm \"DIN 1026-1 UPN\"", "channel/DIN 1026-1 UPN"), ("type channel", "channel")] {
        all(&mut a, &format!("profiles.switch {sw} off"));
        let why = no(&mut a, "profiles.bar size \"UPN 100\" length 100");
        assert!(why.contains(&format!("is switched off in your settings, profiles.off: {path}")) , "{why}");
        // what was made stays, and a project with it opens
        let text = a.project.recipe().join("\n");
        assert!(a.load(&text).is_ok(), "{}", a.note);
        assert!(a.run("profiles.list norm \"DIN 1026-1 UPN\"") && a.note.contains("OFF in your settings"), "{}", a.note);
        all(&mut a, &format!("profiles.switch {sw} on; profiles.bar size \"UPN 100\" length 100"));
    }
    // one of two norms that have a size: the other one is meant
    all(&mut a, "profiles.switch norm \"EN 10210-2\" type rect_tube off; profiles.bar size \"RHS 100x50x5\" length 100");
    assert!(a.project.recipe().last().unwrap().contains("EN 10219-2"));
    assert!(no(&mut a, "profiles.switch norm \"EN 10210-2\" off").contains("add type or norm"), "{}", a.note);
    assert!(no(&mut a, "profiles.switch size \"IPE 80\"").contains("on or off"), "{}", a.note);
    assert!(no(&mut a, "profiles.switch on").contains("name a type"), "{}", a.note);
    // switching is no step of the project
    assert!(!a.project.recipe().iter().any(|l| l.contains("switch")));
    // everything off
    let types: Vec<String> = tree().types.iter().map(|t| format!("profiles.switch type {} off", t.word)).collect();
    all(&mut a, &types.join("; "));
    a.run("ui profiles.panel");
    assert!(a.bars().is_none() && a.note.contains("all profiles are switched off"), "{}", a.note);
    assert!(!a.run("table profiles list"));
}

fn temp(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("cadaster-profiles-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn the_switches_are_kept_in_the_file_of_the_add_on() {
    let dir = temp("switch");
    let mut s = Settings::load(&dir);
    let path = "channel/DIN 1026-1 UPN/UPN 100@1.4301; beam";
    s.put_checked(&dir, "profiles.off", path).unwrap();
    assert!(std::fs::read_to_string(dir.join("addons/profiles/settings-profiles.lua")).unwrap().contains(path));
    let s = Settings::load(&dir);
    assert_eq!((s.s("profiles.off"), &s.problem), (path, &None));
    let check = |k: &str, v: &str| crate::settings_window::check_value(k, "", v);
    assert!(check("profiles.off", "").is_ok() && check("profiles.off", path).is_ok() && check("profiles.origin", "middle").is_err());
    let _ = std::fs::remove_dir_all(&dir);
}

// a copy of the sample folder under another name
fn maker(addons: &Path, name: &str, change: &dyn Fn(&str, String) -> String) {
    let from = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/profiles-sample");
    std::fs::create_dir_all(addons.join(name)).unwrap();
    for f in ["library.lua", "sample-half-round.lua", "sample-slot.lua"] {
        let text = std::fs::read_to_string(from.join(f)).unwrap().replace("name = \"profiles-sample\"", &format!("name = \"{name}\""));
        std::fs::write(addons.join(name).join(f), change(f, text)).unwrap();
    }
}

fn with(addons: &Path) -> &'static Tree {
    let mut t = Tree::built_in();
    t.add_folders(addons);
    Box::leak(Box::new(t))
}

#[test]
fn the_folder_of_a_maker_joins_the_tree() {
    let dir = temp("maker");
    maker(&dir, "profiles-sample", &|_, t| t);
    let t = with(&dir);
    assert!(t.problems.is_empty(), "{:?}", t.problems);
    assert_eq!((t.types.len(), t.norms.len()), (12, 21));
    OTHER.set(Some(t));
    let mut a = app("profiles.bar size \"Sample 24 light\" length 100; profiles.bar size \"Half round 20\" length 50 origin box_corner");
    assert!((volume(&a, "Sample 24 light x 100.1") / 100.0 - 319.67).abs() < 0.1, "{}", volume(&a, "Sample 24 light x 100.1"));
    assert_eq!(a.project.words_of(a.project.find("Sample 24 light x 100.1").unwrap()).material.as_deref(), Some("Aluminium EN AW-6060"));
    assert_eq!(doc(&a, "Half round 20 x 50.1").bar.as_ref().unwrap().article, "HR-20");
    assert!(a.run("profiles.list type slot") && a.note.contains("Sample 24 | Slot profiles, slot 5, module 24 (series)"), "{}", a.note);
    // every size of it is valid
    for (n, s) in sizes().into_iter().filter(|(n, _)| n.folder == "profiles-sample") {
        all(&mut a, &format!("profiles.bar norm \"{}\" size \"{}\" length 10", n.name, s.name));
        doc(&a, &format!("{} x 10.1", s.name)).part.as_ref().unwrap().solid.check().unwrap();
    }
    // a project with such a bar opens where the folder is not there
    let (log, list) = (a.project.recipe().join("\n"), a.project.list());
    OTHER.set(None);
    let mut b = app("");
    b.load(&log).unwrap();
    assert_eq!(b.project.list(), list);
    assert_eq!(pieces(&b), pieces(&a));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn wrong_folders_are_left_out_with_the_reason() {
    let dir = temp("wrong");
    let base = Tree::built_in().norms.len();
    let why = |change: &dyn Fn(&str, String) -> String| {
        let d = dir.join("one");
        let _ = std::fs::remove_dir_all(&d);
        maker(&d, "profiles-x", change);
        let t = with(&d);
        (t.norms.len() - base, t.problems.join(" | "))
    };
    for (from, to, left, say) in [
        ("name = \"profiles-x\"", "name = \"other\"", 0, "name is not the name of the folder"),
        ("adds_to = \"profiles\"", "", 0, "adds_to"),
        ("{r} {-r / 2} arc", "{q} {-r / 2} arc", 0, "q is not one of the numbers"),
        ("\"poly points {-r}", "\"delete row {-r}", 0, "only poly, rect and circle"),
        ("base = \"S235\"", "base = \"Wood\"", 1, "no material Wood"),
        ("type = \"slot\"", "type = \"slit\"", 1, "no type slit"),
        ("file = \"sample-slot.lua\"", "file = \"../x.lua\"", 0, "not the name of a table"),
        ("name = \"Sample 24\"", "name = \"Sample/24\"", 0, "no / @"),
        ("size = \"Half round 16\", d = 16", "size = \"Half round 16\"", 0, "Half round 16: d is missing"),
        ("Half round 16", "half round10", 0, "there twice"),
        ("circle at 0 0 radius 2.1", "undo", 0, "only poly, rect and circle"),
    ] {
        let hit = std::cell::Cell::new(false);
        let (n, p) = why(&|_, t| {
            hit.set(hit.get() || t.contains(from));
            t.replace(from, to)
        });
        assert!(hit.get() && n == left && p.contains(say), "{from}: {n} {p}");
    }
    // a wrong digit: the area does not fit, that size is not made
    let d = dir.join("digit");
    maker(&d, "profiles-x", &|_, t| t.replace("d = 16", "d = 19").replace("area = 1.571", "area = 1.6"));
    OTHER.set(Some(with(&d)));
    let mut a = app("profiles.bar size \"Half round 20\" length 5");
    assert!(a.note.contains("! Half round 20: the drawn area is 1.571 cm2"), "{}", a.note);
    assert!(no(&mut a, "profiles.bar size \"Half round 16\" length 5").contains("not made"));
    OTHER.set(None);
    // two folders with the same things: neither is used; one that repeats a built-in norm: that stays
    let d = dir.join("two");
    maker(&d, "profiles-a", &|_, t| t);
    maker(&d, "profiles-b", &|_, t| t.replace("name = \"Sample H\"", "name = \"Mine\""));
    maker(&d, "profiles-c", &|_, t| t.replace("types = {", "other = {").replace("shapes = {", "nothing = {").replace("type = \"half_round\", name = \"Sample H\"", "type = \"round_bar\", name = \"EN 10060\"").replace("shape = \"half_round\"", "shape = \"round_bar\"").replace("type = \"slot\", name = \"Sample 24\"", "type = \"flat\", name = \"Sample 25\""));
    let t = with(&d);
    let p = t.problems.join(" | ");
    assert!(p.contains("type slot is in addons/profiles-a and in addons/profiles-b: neither is used") && p.contains("round_bar/EN 10060 is in addons/profiles and in addons/profiles-c: the built-in one is used"), "{p}");
    assert_eq!(t.norms.iter().filter(|n| n.folder != "profiles").map(|n| n.path()).collect::<Vec<_>>(), ["flat/Sample 25"], "{p}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn step_files_of_a_beam_and_a_hollow_section_are_read_back() {
    let dir = temp("step");
    for (line, name) in [("profiles.bar size \"IPE 200\" length 400", "ipe"), ("profiles.bar size \"RHS 100x50x5\" norm \"EN 10210-2\" length 400", "rhs"), ("profiles.bar size \"UPN 100\" length 400", "upn")] {
        let mut a = app(line);
        let file = dir.join(format!("{name}.step"));
        let row = a.project.name_of(0);
        a.script(&format!("step file \"{}\" row {row}", file.display())).unwrap_or_else(|e| panic!("{e}"));
        let text = std::fs::read_to_string(&file).unwrap();
        assert!(text.contains("CYLINDRICAL_SURFACE"));
        let mut b = app("");
        assert!(b.run(&format!("step.open file \"{}\" as part", file.display())), "{}", b.note);
        let (p, q) = (doc(&a, row.trim_matches('"')).part.as_ref().unwrap(), b.part_of(b.project.part).unwrap());
        assert_eq!(p.faces, q.faces, "{name}");
        assert!((p.volume / q.volume - 1.0).abs() < 1e-6, "{name}: {} {}", p.volume, q.volume);
        // for tools/check_step.py: STEPS=<folder> keeps the files
        if let Ok(to) = std::env::var("STEPS") {
            std::fs::copy(&file, Path::new(&to).join(format!("{name}.step"))).unwrap();
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
}

fn click(a: &mut App, what: &str) {
    let (x, y) = super::panel::spot(a, what);
    a.script(&format!("click {x} {y}")).unwrap();
}

#[test]
fn the_panel_lists_follow_each_other_and_ok_makes_the_bar() {
    // a new program has a drawing tool on: the keys are those of the panel all the same
    let mut a = app("ui profiles.panel");
    a.script("key 6; key 0; key enter").unwrap();
    assert!(a.bars().is_none() && a.project.recipe()[0].contains("length 60 "), "{}", a.note);
    all(&mut a, "undo; ui profiles.panel");
    assert_eq!(a.bars().map(|o| (o.norm.as_str(), o.size.as_str(), o.material.as_str())), Some(("EN 10365 IPE", "IPE 200", "S235")));
    click(&mut a, "type");
    assert_eq!(a.popup.as_ref().unwrap().items.len(), 10);
    let choose = |a: &mut App, item: &str| {
        let kind = a.popup.as_ref().unwrap().kind;
        let item = a.popup.as_ref().unwrap().items.iter().find(|i| i.starts_with(item)).unwrap_or_else(|| panic!("no {item}")).clone();
        a.popup = None;
        a.popup_do(kind, &item);
    };
    choose(&mut a, "Angles");
    let o = a.bars().cloned().unwrap();
    assert_eq!((o.norm.as_str(), o.size.as_str()), ("EN 10056-1 equal", "L 20x20x3"));
    click(&mut a, "norm");
    choose(&mut a, "EN 10056-1 unequal");
    // the sizes: the table list of the fasteners, without a bar to edit it
    click(&mut a, "size");
    let p = a.popup.as_ref().unwrap();
    assert_eq!((p.kind, p.items.len(), p.tables[0].columns.join(" ")), ("profile_size", 51, String::from("size a b t r1 kg/m")));
    assert!(p.rows < 51 && !a.list_boxes(p).iter().any(|b| b.4 == "edit") && a.list_boxes(p).iter().any(|b| b.4 == "close"));
    let _ = a.frame();
    a.popup = None;
    assert!(a.run("table profiles apply row \"L 100x50x8\""), "{}", a.note);
    assert_eq!(a.bars().unwrap().size, "L 100x50x8");
    // a material that was switched on is offered
    assert!(a.run("profiles.switch norm \"EN 10056-1 unequal\" material 1.4301 on"));
    click(&mut a, "material");
    assert_eq!(a.popup.as_ref().unwrap().items.len(), 2);
    choose(&mut a, "1.4301");
    click(&mut a, "plus");
    assert_eq!(a.bars().unwrap().length, 1100.0);
    click(&mut a, "origin");
    choose(&mut a, "box_corner");
    a.script("key 7; key 5; key 0; key 1; key back").unwrap();
    let _ = a.frame();
    // Make keeps the panel, Enter closes it
    click(&mut a, "make");
    assert!(a.bars().is_some() && a.note.contains("L 100x50x8 x 750.1"), "{}", a.note);
    a.key('\n');
    assert!(a.bars().is_none() && a.project.nodes.len() == 2, "{}", a.note);
    assert!(a.project.recipe()[1].contains("length 750 material \"1.4301\" origin \"box_corner\""));
    // a switch with the open panel, Cancel, Help, and one panel at a time
    all(&mut a, "ui profiles.panel; profiles.switch type beam off");
    assert_eq!(a.bars().unwrap().typ, "channel");
    click(&mut a, "help");
    assert!(a.pui.help.take().is_some_and(|h| h.lines.iter().any(|l| l.contains("profiles.bar"))));
    a.key('\x1b');
    assert!(a.bars().is_none());
    all(&mut a, "ui profiles.panel; ui fasteners.panel");
    assert!(a.bars().is_none() && a.fast().is_some());
    all(&mut a, "ui profiles.panel");
    assert!(a.bars().is_some() && a.fast().is_none());
    a.key('i');
    assert!(a.bars().is_none() && a.move_open());
    all(&mut a, "ui profiles.panel");
    click(&mut a, "cancel");
    assert!(a.bars().is_none() && a.project.nodes.len() == 2);
    // the cut list as a table
    assert!(a.run("table cutlist open") && a.popup.as_ref().unwrap().tables[0].rows.len() == 1, "{}", a.note);
    let _ = a.frame();
}

#[test]
fn help_names_the_commands() {
    let mut a = app("");
    let ask = |w: &str, a: &App| crate::panel_head::help_lines(a, w).join("\n");
    assert!(ask("profiles.bar", &a).contains("Names of profiles.bar") && ask("profiles.switch", &a).contains("Names of profiles.switch"));
    assert!(a.run("profiles.list") && a.note.lines().count() == 19, "{}", a.note);
}

#[test]
#[ignore]
fn pictures() {
    let out = std::env::var("PICS").unwrap_or_else(|_| String::from("/tmp"));
    let mut a = app("profiles.bar size \"IPE 200\" length 60; profiles.bar size \"UPN 100\" length 60; place dx 95 row \"UPN 100 x 60.1\"; profiles.bar size \"RHS 100x50x5\" norm \"EN 10219-2\" length 60; place dx 160 row \"RHS 100x50x5 x 60.1\"");
    a.script(&format!("size 1600 1000; activate row \"IPE 200 x 60.1\"; view top; view fit; wheel -1; shot {out}/view.ppm")).unwrap();
    a.script("size 1200 800; view corner; view fit; ui profiles.panel").unwrap();
    a.tab = a.ribbon.layout.tabs.iter().position(|t| t == "Structure").unwrap();
    a.script(&format!("shot {out}/panel.ppm")).unwrap();
    let (x, y) = super::panel::spot(&a, "size");
    a.script(&format!("click {x} {y}; shot {out}/panel-sizes.ppm")).unwrap();
    a.script("key esc; key esc").unwrap();
    a.panel.shut();
    a.script(&format!("table cutlist open; shot {out}/cutlist.ppm")).unwrap();
}
