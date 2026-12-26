// every combination of the add-ons on and off (2^n, a loop over ADDONS: a new add-on is covered
// without a new test), in every built-in ribbon set: the program starts and draws; exactly the
// tabs, rows, menu lines, settings pages and tables of the add-ons that are on are there; a typed
// command, a key, a panel, a table and a setting of an add-on that is off are refused with the one
// line; a project that holds commands of an add-on that is off replays; switching at run time
// rebuilds the ribbon and leaves the model as it is; no two buttons overlap, at 1600 and 1000 px.
// And on the disk: an add-on that is off writes no file and moves none.
use super::*;
use crate::app::{App, On};
use crate::settings::Settings;
use crate::settings_window::{page_name, pages};

fn on(mask: usize, name: &str) -> bool {
    mask & (1 << ADDONS.iter().position(|a| a.name == name).unwrap()) != 0
}

fn app_with(mask: usize, set: &str) -> App {
    let mut s = Settings::defaults();
    for a in ADDONS.iter().copied() {
        s.put_quiet(&key_of(a.name), if on(mask, a.name) { "on" } else { "off" });
    }
    let mut app = App::new(s);
    app.script("size 1600 900").unwrap();
    assert!(app.run(&format!("ribbon set {set}")), "{}", app.note);
    app
}

/// what every row and every line of a corner menu of the shown set runs, with its tab
fn all_runs(app: &App) -> Vec<(String, String)> {
    let mut out = vec![];
    for e in &app.ribbon.entries {
        out.push((e.tab.clone(), e.run.clone()));
        out.extend(e.menu.iter().map(|m| (e.tab.clone(), m.run.clone())));
    }
    out
}

fn overlaps(app: &mut App) -> Vec<String> {
    let mut bad = vec![];
    for width in [1000, 1600] {
        app.script(&format!("size {width} 900")).unwrap();
        for t in 0..app.ribbon.layout.tabs.len() {
            app.tab = t;
            let b = app.buttons();
            for i in 0..b.len() {
                for j in i + 1..b.len() {
                    let (p, q) = (&b[i], &b[j]);
                    if p.x < q.x + q.w && q.x < p.x + p.w && p.y < q.y + q.h && q.y < p.y + p.h {
                        bad.push(format!("{width} {} / {}: {} and {}", app.ribbon.name, app.ribbon.layout.tabs[t], p.label, q.label));
                    }
                }
            }
        }
    }
    app.tab = 0;
    bad
}

fn log(app: &App) -> Vec<String> {
    app.project.recipe().iter().map(|s| s.to_string()).collect()
}

#[test]
#[ignore = "slow"]
fn every_combination_of_add_ons_in_every_built_in_set() {
    let n = ADDONS.len();
    let start = std::time::Instant::now();
    for mask in 0..(1usize << n) {
        for set in crate::ribbon_sets::BUILT_IN {
            let (at, one) = (format!("{set} {mask:b}"), std::time::Instant::now());
            let mut app = app_with(mask, set);
            let _ = app.frame();
            tabs_and_rows(&app, mask, set, &at);
            let bad = overlaps(&mut app);
            assert!(bad.is_empty(), "{at}: {bad:?}");
            windows(&mut app, mask, &at);
            for a in ADDONS.iter().copied() {
                commands(a, on(mask, a.name), mask, set, &at);
            }
            let words: Vec<String> = ADDONS.iter().map(|a| format!("{} {}", a.name, if on(mask, a.name) { "on" } else { "off" })).collect();
            println!("combination ok ({:.2} s): {set:8} {}: tabs {}", one.elapsed().as_secs_f64(), words.join(", "), app.ribbon.layout.tabs.join(", "));
        }
    }
    println!("{} combinations x {} sets: {:.1} s", 1 << n, crate::ribbon_sets::BUILT_IN.len(), start.elapsed().as_secs_f64());
}

fn tabs_and_rows(app: &App, mask: usize, set: &str, at: &str) {
    // the tabs: those of the core in their order, and those of the add-ons that are on
    let core: Vec<String> = crate::ribbon_sets::builtin(set).unwrap().0.iter().fold(vec![], |mut v, e| {
        if !v.contains(&e.tab) {
            v.push(e.tab.clone())
        }
        v
    });
    let brought: Vec<&str> = ADDONS.iter().filter(|a| on(mask, a.name)).map(|a| (a.place)(set)).filter(|p| !p.after.is_empty()).map(|p| p.tab).collect();
    let tabs = &app.ribbon.layout.tabs;
    assert_eq!(tabs.iter().filter(|t| !brought.contains(&t.as_str())).cloned().collect::<Vec<_>>(), core, "{at}");
    assert_eq!(tabs.len(), core.len() + brought.len(), "{at}: {tabs:?}");
    // the rows: exactly the built-in ones of the core and of the add-ons that are on
    let mut want: Vec<(String, String)> = crate::ribbon_sets::builtin(set).unwrap().0.into_iter().chain(ADDONS.iter().filter(|a| on(mask, a.name)).flat_map(|a| (a.rows)(set))).map(|e| (e.tab, e.run)).collect();
    let mut have: Vec<(String, String)> = app.ribbon.entries.iter().map(|e| (e.tab.clone(), e.run.clone())).collect();
    want.sort();
    have.sort();
    assert_eq!(have, want, "{at}");
    for a in ADDONS.iter().copied() {
        let owned = all_runs(app).iter().filter(|(_, r)| owner_of_run(r) == Some(a.name)).count();
        assert_eq!(owned > 0, on(mask, a.name), "{at}: {} has {owned} rows and lines", a.name);
    }
}

// the settings window, the tables, the help topics, the right-click menus
fn windows(app: &mut App, mask: usize, at: &str) {
    let mut want = vec!["Materials"];
    let files = |offers: bool| ADDONS.iter().filter(move |a| on(mask, a.name)).flat_map(|a| a.files.iter()).filter(move |k| super::library::is_offers(k) == offers).map(|k| k.label());
    want.extend(files(false));
    want.extend(["Program", "STL", "Ribbon", "Look", "Add-ons", "Numbers", "Interface numbers"]);
    want.extend(ADDONS.iter().filter(|a| on(mask, a.name)).filter_map(|a| a.settings_page));
    // (the executions, a file per norm, stand at the end)
    want.extend(files(true));
    let shown = pages(app);
    assert_eq!(shown.iter().map(|p| page_name(*p)).collect::<Vec<_>>(), want, "{at}");
    crate::settings_window::open(app);
    let mut keys: Vec<String> = vec![];
    for p in shown {
        app.swin.page = p;
        crate::settings_window::refresh(app);
        let _ = app.frame();
        keys.extend(app.swin.keys());
    }
    app.key('\x1b');
    for a in ADDONS.iter().copied() {
        let mine = a.settings.iter().filter(|s| owner_of_setting(s.0) == Some(a.name)).count();
        let there = keys.iter().filter(|k| owner_of_setting(k) == Some(a.name)).count();
        assert_eq!(there, if on(mask, a.name) { mine } else { 0 }, "{at}: settings of {}", a.name);
        assert!(keys.contains(&key_of(a.name)), "{at}: the switch of {}", a.name);
        for line in a.menu {
            assert_eq!(menu_on(app, line), on(mask, a.name), "{at}: {line}");
        }
        for t in a.tables {
            app.popup = None;
            assert_eq!(app.run(&format!("table {} list", t.name())), on(mask, a.name), "{at}: {}", app.note);
            assert_eq!(app.run(&format!("table {} open", t.name())), on(mask, a.name), "{at}: {}", app.note);
            app.open_table_list(t.name());
            assert_eq!(app.popup.is_some(), on(mask, a.name), "{at}: the list {}", t.name());
            if !on(mask, a.name) {
                assert_eq!(app.note, off_line(a.name), "{at}");
            }
        }
        (app.popup, app.pui.list) = (None, None);
        if let Some(l) = a.library {
            app.key(l.key);
            assert_eq!(app.fast().is_some(), on(mask, a.name), "{at}: the panel {}", l.title);
            let _ = app.frame();
            app.panel.shut();
        }
    }
}

fn commands(a: &'static Addon, is: bool, mask: usize, set: &str, at: &str) {
    let mut fresh = app_with(mask, set);
    let (last, first) = a.sample.split_last().unwrap();
    for l in first {
        assert!(fresh.run(l), "{at}: {l}: {}", fresh.note);
    }
    let ok = fresh.run(last);
    match is {
        true => assert!(ok, "{at}: {last}: {}", fresh.note),
        false => assert!(!ok && fresh.note == off_line(a.name), "{at}: {last}: {}", fresh.note),
    }
    // a project that holds the commands replays in any case
    let mut other = app_with(mask, set);
    assert_eq!(other.load(&a.sample.join("\n")), Ok(a.sample.len()), "{at}: replay of {}: {}", a.name, other.note);
    assert_eq!(other.project.recipe().len(), a.sample.len());
    // and so does what it wrote into the log, and the undo
    let mut again = app_with(mask, set);
    assert_eq!(again.load(&log(&other).join("\n")), Ok(a.sample.len()), "{at}: {}", again.note);
    assert_eq!(again.project.list(), other.project.list(), "{at}");
    assert!(again.run("part name Extra") && again.run("undo"), "{at}: {}", again.note);
    assert_eq!(log(&again), log(&other), "{at}");
    // switching at run time: the ribbon follows, the model stays
    let (before, model, rows) = (log(&other), other.project.list(), other.ribbon.entries.clone());
    let (now, flip) = if is { ("on", "off") } else { ("off", "on") };
    assert!(other.run(&format!("set addons.{} {flip}", a.name)), "{}", other.note);
    assert_eq!(all_runs(&other).iter().any(|r| owner_of_run(&r.1) == Some(a.name)), !is, "{at}");
    assert_eq!((log(&other), other.project.list()), (before.clone(), model.clone()), "{at}");
    assert!(other.run(&format!("set addons.{} {now}", a.name)));
    assert_eq!(other.ribbon.entries, rows, "{at}");
    assert_eq!((log(&other), other.project.list()), (before, model), "{at}");
}

#[test]
fn a_key_a_ui_and_a_setting_of_an_add_on_that_is_off_are_refused_and_the_switch_is_checked() {
    let mut app = app_with(0, "default");
    assert!(!app.run("ui sheet.flat"));
    assert_eq!(app.note, off_line("sheet"));
    app.key('j');
    assert_eq!(app.note, off_line("sheet"));
    assert!(app.flange().is_none() && app.pull().is_none());
    // the old words belong to their add-on too, and so do its settings
    assert!(!app.run("bolt size M8") && app.note == off_line("fasteners"));
    app.script("set fasteners.size_mm 12").unwrap();
    assert_eq!((app.note.as_str(), app.set.s("fasteners.size_mm")), (off_line("fasteners").as_str(), "8"));
    app.script("set standard.size_mm 12").unwrap();
    assert!(app.note.ends_with("It is: fasteners.size_mm"), "{}", app.note);
    assert!(!app.run("set addons.sheet maybe") && app.note.contains("on or off"));
    assert!(!app.run("set addons.nope on") && app.note.contains("no add-on"));
    // the list of the ribbon page: a click on a line switches the add-on
    assert_eq!(switch_lines(&app)[0], "sheet: off  (sheet metal)");
    app.popup_do("addons", "sheet: off  (sheet metal)");
    assert!(is_on(&app, "sheet"));
    assert!(app.ribbon.layout.tabs.iter().any(|t| t == "Sheet"));
    assert!(app.run("set addons.sheet on"));
    // nothing of this is a step of the model
    assert!(app.project.recipe().is_empty());
    // every add-on is described completely, with the default on
    for a in ADDONS.iter().copied() {
        assert_eq!((a.switch.0, Settings::defaults().s(&key_of(a.name))), (key_of(a.name).as_str(), "on"));
        assert_eq!(owner_of_run(a.sample.last().unwrap()), Some(a.name));
        assert!(!a.title.is_empty() && !a.about.is_empty() && a.operations.contains(&format!("{}.", a.name)));
        assert!(a.files.iter().all(|k| k.0.owner == Some(a.name)), "{}", a.name);
        for s in a.settings {
            assert!(owner_of_setting(s.0) == Some(a.name) || s.0.starts_with("windows."), "{}", s.0);
        }
    }
}

#[test]
fn switching_off_closes_what_is_open_and_the_menus_lose_their_lines() {
    let mut a = app_with(usize::MAX, "default");
    a.script("circle at 0 0 radius 4; extrude height 20; key h").unwrap();
    // a triangle of the round face
    let node = a.project.part;
    let tri = (0..a.part_of(node).unwrap().triangles.len()).find(|t| a.thread_at(node, *t).is_some()).expect("a round face");
    let has = |a: &App, line: &str| a.menu_items(On::Face(node, tri)).iter().any(|l| l == line);
    assert!(has(&a, fasteners::TAG));
    a.face = Some((node, tri));
    assert!(a.run("ui fasteners.tag") && a.note.contains("thread tag M8"), "{}", a.note);
    assert!(has(&a, fasteners::UNTAG));
    assert_eq!(a.project.recipe()[2], "activate row \"Part.1\"");
    assert!(log(&a).contains(&String::from("fasteners.thread circle 0 diameter 8 pitch 1.25")), "{:?}", log(&a));
    assert!(a.run("ui fasteners.panel") && a.run("table fasteners open") && a.popup.is_some());
    crate::settings_window::open(&mut a);
    a.swin.page = crate::settings_window::Page::Addon("fasteners");
    assert!(a.run("set addons.fasteners off"));
    assert!(a.fast().is_none() && a.popup.is_none() && a.pui.list.is_none());
    assert_eq!(page_name(a.swin.page), "Add-ons");
    a.swin.open = false;
    assert!(!has(&a, fasteners::TAG) && !has(&a, fasteners::UNTAG));
    // the sheet panel goes without a step in the log
    let mut a = app_with(usize::MAX, "default");
    a.script("rect from 0 0 to 60 40; key tab; key j").unwrap();
    assert!(a.pull().is_some(), "{}", a.note);
    assert!(a.run("set addons.sheet off") && a.pull().is_none());
    assert_eq!(log(&a).len(), 1, "{:?}", log(&a));
}

#[test]
fn the_rows_of_an_add_on_go_to_its_own_file_and_an_old_set_file_gives_them_up() {
    let app = app_with(usize::MAX, "default");
    // the merged rows split again: the core keeps no row of an add-on
    let (core, parts) = crate::ribbon_addons::split("default", &app.ribbon.entries);
    assert!(core.iter().all(|e| e.tab != "Sheet" && owner_of_run(&e.run).is_none()));
    assert!(core.iter().any(|e| e.tab == "Structure"), "a tab of the core stays with the core");
    assert!(parts[0].1.iter().any(|e| e.run == "ui sheet.flat") && parts[0].1.iter().any(|e| e.run == "ui edit.undo"));
    assert_eq!(parts[1].1.iter().map(|e| e.run.as_str()).collect::<Vec<_>>(), ["ui fasteners.panel"]);
    // a file of an older version with their rows in it: merge takes them out and puts them back
    let (rows, _) = crate::ribbon_addons::merge(&app, "default", app.ribbon.entries.clone());
    assert_eq!(rows, app.ribbon.entries);
    // the row of 0.0.47 for the panel is read as the new one
    let old = "ribbon = {\n  { tab = \"Structure\", group = \"New\", label = \"My parts\", run = \"ui new.standard\" },\n  { tab = \"Structure\", group = \"New\", label = \"M8\", run = \"bolt size M8 length 30\" },\n}\n";
    let r = crate::ribbon::read_with(old, crate::ribbon::registry(), &[], Default::default(), false, "t.lua");
    assert_eq!(r.entries.iter().map(|e| e.run.as_str()).collect::<Vec<_>>(), ["ui fasteners.panel", "fasteners.bolt size M8 length 30"], "{}", r.note());
    assert_eq!(crate::ribbon_addons::split("default", &r.entries).1[1].1.len(), 2);
}

fn temp(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("cadaster-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn files_of(dir: &Path) -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(dir).map_or(vec![], |d| d.flatten().filter_map(|e| e.file_name().into_string().ok()).collect());
    v.sort();
    v
}

#[test]
fn an_add_on_that_is_off_writes_no_file_in_any_combination() {
    for mask in 0..(1usize << ADDONS.len()) {
        let dir = temp(&format!("off-{mask}"));
        std::fs::create_dir_all(dir.join("settings")).unwrap();
        let words: String = ADDONS.iter().map(|a| format!("  {} = \"{}\",\n", a.name, if on(mask, a.name) { "on" } else { "off" })).collect();
        std::fs::write(dir.join("settings/settings-interface.lua"), format!("addons = {{\n{words}}}\n")).unwrap();
        // a file of its own that is there already, and one of an older version
        std::fs::create_dir_all(dir.join("addons/pins")).unwrap();
        std::fs::write(dir.join("addons/pins/pins-parallel.lua"), "pins = {\n  { diameter = 6, chamfer = 1 },\n}\n").unwrap();
        std::fs::create_dir_all(dir.join("library")).unwrap();
        std::fs::write(dir.join("library/thread-metric.lua"), "threads = {\n  { diameter = 8, pitch = 1 },\n}\n").unwrap();
        for _ in 0..2 {
            crate::places::start(&dir);
            let set = Settings::load(&dir);
            let lib = crate::library::Library::load(&dir, &set);
            assert!(set.problem.is_none() && lib.problem.is_none(), "{mask:b}: {:?} {:?}", set.problem, lib.problem);
            for a in ADDONS.iter().copied() {
                assert_eq!(on_in(&set, a.name), on(mask, a.name));
                let have = files_of(&crate::places::addon_dir(&dir, a.name));
                match on(mask, a.name) {
                    true => assert!(have.contains(&format!("settings-{}.lua", a.name)) && a.files.iter().all(|k| have.contains(&k.file(&set))), "{mask:b} {}: {have:?}", a.name),
                    false => assert_eq!(have, if a.name == "pins" { vec!["pins-parallel.lua"] } else { vec![] }, "{mask:b} {}", a.name),
                }
            }
            // the person's rows are used, and the old file moved only for an add-on that is on
            assert_eq!(lib.sizes(find("pins").unwrap().files[0]).iter().map(|r| r.n("chamfer")).collect::<Vec<_>>(), [1.0]);
            assert_eq!(dir.join("library/thread-metric.lua").exists(), !on(mask, "fasteners"));
            assert_eq!(fasteners::tables::pitch_of(&lib, 8.0), Ok(if on(mask, "fasteners") { 1.0 } else { 1.25 }));
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
}

#[test]
fn the_fastener_files_and_settings_move_once_and_keep_the_edits() {
    let dir = temp("fasteners-move");
    for d in ["settings", "library"] {
        std::fs::create_dir_all(dir.join(d)).unwrap();
    }
    // the folder as 0.0.47 left it, with an edited row, a row switched off and changed settings
    let sizes = fasteners::tables::SIZES.builtin().replacen("head_height = 5.3", "head_height = 5.5", 1).replacen("{ size = 30,", "{ off = true, size = 30,", 1);
    std::fs::write(dir.join("library/fasteners-metric.lua"), &sizes).unwrap();
    std::fs::write(dir.join("library/thread-metric.lua"), fasteners::tables::THREADS.builtin()).unwrap();
    std::fs::write(dir.join("settings/settings-modeling.lua"), "standard = {\n  size_mm = 10,\n  bolt_length_mm = 45,\n}\nstl = {\n  thread_clearance_mm = 0.2,\n}\n").unwrap();
    let moved = crate::places::start(&dir);
    assert_eq!(moved, ["library/fasteners-metric.lua", "library/thread-metric.lua"]);
    let set = Settings::load(&dir);
    assert!(set.problem.is_none(), "{:?}", set.problem);
    assert_eq!((set.s("fasteners.size_mm"), set.s("fasteners.length_mm"), set.s("stl.thread_clearance_mm")), ("10", "45", "0.2"));
    let modeling = std::fs::read_to_string(dir.join("settings/settings-modeling.lua")).unwrap();
    assert!(!modeling.contains("standard = {") && modeling.contains("thread_clearance_mm = 0.2"), "{modeling}");
    let lib = crate::library::Library::load(&dir, &set);
    let full = written_out(&lib, "fasteners.bolt size M8 length 30").unwrap().unwrap();
    assert_eq!(full, "fasteners.bolt diameter 8 pitch 1.25 length 30 across_flats 13 head_height 5.5 hole 9 from M8 name Bolt M8x30");
    assert!(written_out(&lib, "fasteners.nut size M30").unwrap().unwrap_err().contains("switched off"));
    assert_eq!(std::fs::read_to_string(dir.join("addons/fasteners/fasteners-metric.lua")).unwrap(), sizes);
    assert_eq!(files_of(&dir.join("library")), ["materials.lua"]);
    // a second start changes nothing; an old file that appears again is left alone
    let _ = Settings::load(&dir);
    let text = |n: &str| std::fs::read_to_string(dir.join(n)).unwrap();
    let before = (text("addons/fasteners/settings-fasteners.lua"), text("settings/settings-modeling.lua"));
    std::fs::write(dir.join("library/fasteners-metric.lua"), "old again").unwrap();
    assert!(crate::places::start(&dir).is_empty());
    assert_eq!(Settings::load(&dir).s("fasteners.size_mm"), "10");
    assert_eq!((text("addons/fasteners/settings-fasteners.lua"), text("settings/settings-modeling.lua")), before);
    assert_eq!((text("library/fasteners-metric.lua"), text("addons/fasteners/fasteners-metric.lua")), (String::from("old again"), sizes));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_project_with_the_old_words_keeps_them_and_shows_the_new_form() {
    let mut a = app_with(usize::MAX, "default");
    let e = a.load("part name Plate\nrect from 0 0 to 60 40\nextrude height 10\nbolt diameter 8 pitch 1.25 length 30 across_flats 13 head_height 5.3 hole 9 name Bolt M8x30\nhide row Plate").unwrap_err();
    assert!(e.contains("It is: fasteners.bolt diameter 8 pitch 1.25 length 30 across_flats 13 head_height 5.3 hole 9 name Bolt M8x30"), "{e}");
    // the line is kept in the project with a mark, and the lines after it are read
    let l = log(&a);
    assert!(l.len() == 5 && l[3].starts_with("# refused: bolt diameter 8 ") && l[4] == "hide row \"Plate\"", "{l:?}");
}

#[test]
fn a_bolt_remembers_its_table_row() {
    let mut a = app_with(usize::MAX, "default");
    a.script("fasteners.washer size M8 thick; fasteners.stud size M6 length 20 pt; fasteners.bolt diameter 8 pitch 1.25 length 30 across_flats 13 head_height 5.3 hole 9").unwrap();
    let list = a.project.list();
    assert!(list.contains("standard: Washer 8.4x21x4 (fasteners M8)") && list.contains("Weld stud M6x20 (fasteners M6)") && list.contains("standard: Bolt M8x30;"), "{list}");
    let used = |t: &str, a: &App| crate::tables::used(a, crate::tables::find(t).unwrap().0).into_iter().map(|u| (u.0, u.1)).collect::<Vec<_>>();
    // typed numbers still count by the name of the part, a washer by its row
    let mut sizes = used("fasteners", &a);
    sizes.sort();
    assert_eq!(sizes, [(String::from("M6"), 1), (String::from("M8"), 2)]);
    assert!(used("threads", &a).contains(&(String::from("M8x1.25"), 1)), "{:?}", used("threads", &a));
    assert!(!a.run("table threads remove row M8x1.25") && a.note.contains("used"), "{}", a.note);
}
