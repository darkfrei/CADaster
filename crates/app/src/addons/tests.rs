// every combination of the add-ons on and off (2^n, a loop over the list: a new add-on is covered
// without a new test), in every built-in ribbon set: the program starts, the tabs, buttons and
// menu lines of exactly the add-ons that are on are there, a typed command of an add-on that is
// off is refused with the one line and of one that is on works, a project that holds commands of
// an add-on that is off still replays, switching at run time rebuilds the ribbon and leaves the
// model as it is, and no two buttons overlap.
use super::*;
use crate::app::App;
use crate::settings::Settings;

fn app_with(mask: usize, set: &str) -> App {
    let mut s = Settings::defaults();
    for (i, a) in ADDONS.iter().enumerate() {
        s.put_quiet(&key_of(a), if mask & (1 << i) != 0 { "on" } else { "off" });
    }
    let mut app = App::new(s);
    app.script("size 1600 900").unwrap();
    assert!(app.run(&format!("ribbon set {set}")), "{}", app.note);
    app
}

/// every row and every line of a corner menu of the shown set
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
    for t in 0..app.ribbon.layout.tabs.len() {
        app.tab = t;
        let b = app.buttons();
        for i in 0..b.len() {
            for j in i + 1..b.len() {
                let (p, q) = (&b[i], &b[j]);
                if p.x < q.x + q.w && q.x < p.x + p.w && p.y < q.y + q.h && q.y < p.y + p.h {
                    bad.push(format!("{} / {}: {} and {}", app.ribbon.name, app.ribbon.layout.tabs[t], p.label, q.label));
                }
            }
            if b[i].x + b[i].w > app.size.0 as f64 {
                // a tab wider than the window is allowed to run out at the right; only overlaps count
            }
        }
    }
    app.tab = 0;
    bad
}

#[test]
fn every_combination_of_add_ons_in_every_built_in_set() {
    let n = ADDONS.len();
    let mut report = vec![];
    for mask in 0..(1usize << n) {
        for set in crate::ribbon_sets::BUILT_IN {
            let mut app = app_with(mask, set);
            let on = |a: &str| mask & (1 << ADDONS.iter().position(|x| *x == a).unwrap()) != 0;
            // the tabs and buttons
            for a in ADDONS {
                let (tab, _) = ribbon_place(a, set);
                let has_tab = app.ribbon.layout.tabs.iter().any(|t| t == tab);
                let owned = all_runs(&app).iter().filter(|(t, r)| t == tab || owner_of_run(r) == Some(a)).count();
                match on(a) {
                    true => assert!(has_tab && owned > 0, "{set} {mask:b}: the tab {tab} of {a} is missing"),
                    false => assert!(!has_tab && owned == 0, "{set} {mask:b}: {a} is off but {owned} rows or lines of it are there"),
                }
            }
            assert!(overlaps(&mut app).is_empty(), "{set} {mask:b}: {:?}", overlaps(&mut app));
            // typed commands
            for a in ADDONS {
                let lines = sample(a);
                let mut fresh = app_with(mask, set);
                let (last, first) = lines.split_last().unwrap();
                for l in first {
                    assert!(fresh.run(l), "{set} {mask:b}: {l}: {}", fresh.note);
                }
                let ok = fresh.run(last);
                match on(a) {
                    true => assert!(ok, "{set} {mask:b}: {last}: {}", fresh.note),
                    false => assert!(!ok && fresh.note == off_line(a), "{set} {mask:b}: {last}: {}", fresh.note),
                }
                // a project that holds the commands replays in any case
                let text = lines.join("\n");
                let mut other = app_with(mask, set);
                assert_eq!(other.load(&text), Ok(lines.len()), "{set} {mask:b}: replay of {a}: {}", other.note);
                assert_eq!(other.project.recipe().len(), lines.len());
                // switching at run time: the ribbon follows, the model stays
                let before: Vec<String> = other.project.recipe().iter().map(|s| s.to_string()).collect();
                let tabs_before = other.ribbon.layout.tabs.clone();
                let flip = if on(a) { "off" } else { "on" };
                assert!(other.run(&format!("set addons.{a} {flip}")), "{}", other.note);
                assert_eq!(other.ribbon.layout.tabs.iter().any(|t| t == ribbon_place(a, set).0), !on(a));
                assert!(other.run(&format!("set addons.{a} {}", if on(a) { "on" } else { "off" })));
                assert_eq!(other.ribbon.layout.tabs, tabs_before);
                assert_eq!(other.project.recipe().iter().map(|s| s.to_string()).collect::<Vec<_>>(), before);
                assert!(overlaps(&mut other).is_empty());
            }
            let words: Vec<String> = ADDONS.iter().map(|a| format!("{a} {}", if on(a) { "on" } else { "off" })).collect();
            report.push(format!("{set:8} {}: tabs {}", words.join(", "), app.ribbon.layout.tabs.join(", ")));
        }
    }
    assert_eq!(report.len(), (1 << n) * crate::ribbon_sets::BUILT_IN.len());
    for r in &report {
        println!("combination ok: {r}");
    }
}

#[test]
fn a_key_and_a_ui_of_an_add_on_that_is_off_are_refused_and_the_switch_is_checked() {
    let mut app = app_with(0, "default");
    assert!(!app.run("ui sheet.flat"));
    assert_eq!(app.note, off_line("sheet"));
    app.key('j');
    assert_eq!(app.note, off_line("sheet"));
    assert!(app.flange.is_none() && app.pull.is_none());
    assert!(!app.run("set addons.sheet maybe") && app.note.contains("on or off"));
    assert!(!app.run("set addons.nope on") && app.note.contains("no add-on"));
    // the list of the settings window: a click on a line switches the add-on
    assert_eq!(switch_lines(&app), ["sheet: off  (sheet metal)"]);
    app.popup_do("addons", "sheet: off  (sheet metal)");
    assert!(is_on(&app, "sheet"));
    assert!(app.ribbon.layout.tabs.iter().any(|t| t == "Sheet"));
    assert!(app.run("set addons.sheet on"));
    // nothing of this is a step of the model
    assert!(app.project.recipe().is_empty());
    // every add-on has its setting with the default on
    for a in ADDONS {
        assert_eq!(Settings::defaults().s(&key_of(a)), "on", "{a}");
        assert!(owner_of_run(sample(a).last().unwrap()) == Some(a));
    }
}

#[test]
fn the_rows_of_an_add_on_go_to_its_own_file_and_an_old_set_file_gives_them_up() {
    let dir = std::env::temp_dir().join(format!("cadaster-addons-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let app = app_with(1, "default");
    // the merged rows split again: the core keeps no row of the add-on
    let (core, parts) = crate::ribbon_addons::split("default", &app.ribbon.entries);
    assert!(core.iter().all(|e| e.tab != "Sheet"));
    assert!(parts[0].1.iter().any(|e| e.run == "ui sheet.flat"));
    // a file of 0.0.43 with the tab Sheet in it: merge takes the rows out and puts the add-on's in after Model
    let (rows, _) = crate::ribbon_addons::merge(&app, "default", app.ribbon.entries.clone());
    let tabs: Vec<&str> = rows.iter().map(|e| e.tab.as_str()).fold(vec![], |mut v, t| {
        if v.last() != Some(&t) {
            v.push(t)
        }
        v
    });
    assert_eq!(tabs, ["File", "Sketch", "Model", "Sheet", "Structure", "View"]);
    let _ = std::fs::remove_dir_all(&dir);
}
