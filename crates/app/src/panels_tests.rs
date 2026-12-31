// the slot of the tool panel (panels.rs): every ordered pair of panels, other tools, names, undo.
// The panels are taken from PANELS and the registry of the buttons: a new panel is tested here
// without a line of its own.
use crate::app::{App, Mode, Tool};
use crate::panels::{self, PANELS};
use crate::project::Kind;
use crate::settings::Settings;

/// a block; a flat sheet (the flanges need one); a face with a circle (the chamfer needs one)
const SCENES: [&str; 3] = [
    "size 1300 800; rect from 0 0 to 40 30; extrude height 20; view corner; view fit",
    "size 1300 800; rect from 0 0 to 400 300; sheet.plate thickness 2; view corner; view fit",
    "size 1300 800; circle at 0 0 radius 20; extrude height 9; sketch add on 1; circle at 0 0 radius 18",
];

fn at(scene: usize) -> App {
    let mut a = App::new(Settings::defaults());
    a.script(SCENES[scene]).unwrap();
    a
}

/// a `ui` id for every key that opens a panel
fn ids() -> Vec<&'static str> {
    let a = at(0);
    // (one id per key: sketch.extrude is the same button as model.extrude)
    let mut v: Vec<(char, &'static str)> = vec![];
    for x in crate::ribbon::registry().actions.iter().filter(|x| PANELS.iter().any(|p| (p.opens)(&a, x.key))) {
        if v.iter().all(|k| k.0 != x.key) {
            v.push((x.key, x.id));
        }
    }
    v.into_iter().map(|k| k.1).collect()
}

fn ui(a: &mut App, id: &str) {
    assert!(a.run(&format!("ui {id}")), "{id}: {}", a.note);
}

/// the open panel: its name, and the title of what it is now
fn shown(a: &App) -> Option<(&'static str, String)> {
    let lib = a.fast().map(|f| f.lib.name.to_string());
    let how = a.pull().map(|p| format!("{:?}", p.how));
    let z = a.flange().map(|f| format!("z {}", f.z));
    panels::now(a).map(|p| (p.name, lib.or(how).or(z).unwrap_or_default()))
}

/// what the model is: the log, the rows and their bodies
fn model(a: &App) -> (Vec<String>, Vec<(String, Option<cadaster_kernel::Body>)>) {
    let rows = a.project.nodes.iter().map(|n| (n.name.clone(), match &n.kind {
        Kind::Part(d) => d.part.as_ref().map(|p| p.solid.clone()),
        _ => None,
    }));
    (a.project.recipe().to_vec(), rows.collect())
}

/// brings the open panel to work: a typed number that is shown, a chosen side, a ticked edge
fn work(a: &mut App) {
    match panels::now(a).unwrap().name {
        "pull" => a.script("key 7; key tab; key 3").unwrap(),
        "fillet" | "chamfer" => {
            // an edge of the panel that is seen in the view, clicked at its middle
            let rows = a.rounding().unwrap().rows.clone();
            let mids = rows.iter().map(|r| a.view.at(&[0, 1, 2].map(|i| (r.ends[0][i] + r.ends[1][i]) / 2.0), a.size.0, a.size.1));
            let p = mids.into_iter().find(|p| !a.hidden_at(*p) && !panels::over(a, p[0], p[1])).expect("a seen edge");
            a.script(&format!("click {} {}; key 4", p[0], p[1])).unwrap();
            assert!(!a.rounding().unwrap().on.is_empty());
        }
        "flange" => {
            // the first point of the view that lies on a side of the plate
            'found: for sy in (200..800).step_by(6) {
                for sx in (300..1000).step_by(6) {
                    a.press(sx as f64, sy as f64, "left");
                    a.release("left");
                    if a.flange().is_some_and(|f| f.side.is_some()) {
                        break 'found;
                    }
                }
            }
            assert!(a.flange().is_some_and(|f| f.side.is_some() && f.good.is_some()), "{}", a.note);
            a.script("key 8; key 0; key tab").unwrap();
        }
        "profiles" => {
            a.script("key 7; key 5; key 0").unwrap();
            assert_eq!(a.typed, "750");
        }
        _ => {}
    }
}

#[test]
fn a_panel_that_opens_closes_the_one_before_for_every_ordered_pair() {
    let ids = ids();
    assert!(ids.len() >= 13, "{ids:?}");
    // where each opens on its own, and what it is then
    let alone: Vec<Vec<Option<(&str, String)>>> = ids.iter().map(|id| (0..SCENES.len()).map(|s| {
        let mut a = at(s);
        ui(&mut a, id);
        shown(&a)
    }).collect()).collect();
    for (i, x) in ids.iter().enumerate() {
        assert!(alone[i].iter().any(Option::is_some), "{x} opens in none of the scenes");
        for (j, y) in ids.iter().enumerate() {
            let both = |s: &usize| alone[i][*s].is_some() && alone[j][*s].is_some();
            let s = (0..SCENES.len()).find(both).or((0..SCENES.len()).find(|s| alone[i][*s].is_some())).unwrap();
            let mut a = at(s);
            let before = model(&a);
            ui(&mut a, x);
            work(&mut a);
            ui(&mut a, y);
            let name = format!("{x} then {y} (scene {s})");
            match i == j {
                // its own button once more: it closes, or (a pull, Move) nothing changes
                true => assert!(shown(&a).is_none() || shown(&a) == alone[i][s], "{name}: {:?}", shown(&a)),
                false => assert_eq!(shown(&a), alone[j][s], "{name}: {}", a.note),
            }
            assert!(a.typed.is_empty() || i == j, "{name}: a typed number stays: {}", a.typed);
            let _ = a.frame();
            // Esc closes what is open: the model is what it was before both, nothing is in the log
            while panels::now(&a).is_some() {
                a.typed.clear();
                a.key('\x1b');
            }
            assert!(model(&a) == before, "{name}: the model changed: {:?}", a.project.recipe());
        }
    }
}

#[test]
fn another_panel_keeps_what_the_tool_move_has_moved() {
    // every movement is a line of the log already: only Cancel of the tool takes them back
    for id in ids().into_iter().filter(|i| *i != "model.move") {
        let mut a = at(0);
        a.script("click 600 400; ui model.move; key 5; key enter").unwrap();
        a.picked = Some(a.project.part);
        a.picks = vec![a.project.part];
        a.script("key 6; key enter").unwrap();
        let log = a.project.recipe().to_vec();
        assert!(log.last().unwrap().starts_with("place"), "{log:?}");
        ui(&mut a, id);
        assert_eq!(a.project.recipe(), log, "{id}");
        assert!(a.tool != Tool::Move, "{id}");
    }
}

#[test]
fn a_tool_a_name_and_an_undo_while_a_panel_is_open() {
    for id in ids() {
        let s = (0..SCENES.len()).find(|s| {
            let mut a = at(*s);
            ui(&mut a, id);
            shown(&a).is_some()
        }).unwrap();
        let fresh = |busy: bool| {
            let mut a = at(s);
            ui(&mut a, id);
            if busy {
                work(&mut a);
            }
            a
        };
        // the tool Line: a pull keeps the keys for itself, the libraries (and Profiles) stay beside a tool, all
        // others close
        let mut a = fresh(true);
        let kind = shown(&a).unwrap().0;
        let log = a.project.recipe().to_vec();
        a.run("ui sketch.line");
        assert_eq!((shown(&a).is_some(), a.tool == Tool::Line), match kind { "pull" => (true, false), "library" | "profiles" => (true, true), "box" => (true, false), _ => (false, true) }, "{id}: {}", a.note);
        assert_eq!(a.project.recipe(), log, "{id}");
        // a typed undo: the panel is cancelled first, then ONE line is taken back. The libraries
        // and the tool Move do not hang on a body: they stay
        let mut a = fresh(true);
        let n = a.project.recipe().len();
        assert!(a.run("undo"), "{id}: {}", a.note);
        assert_eq!(a.project.recipe().len(), n - 1, "{id}");
        assert_eq!(shown(&a).is_some(), matches!(kind, "library" | "profiles" | "move"), "{id}");
        let _ = a.frame();
        // while a name is typed or asked for, no panel opens and the name stays
        let mut a = at(s);
        a.naming = Some((0, String::from("ab")));
        ui(&mut a, id);
        assert!(shown(&a).is_none() && a.naming.is_some(), "{id}");
        let mut a = at(s);
        a.asking = Some(("save", String::from("ab")));
        ui(&mut a, id);
        assert!(shown(&a).is_none() && a.asking.is_some(), "{id}");
        // the other way round: a rename that begins beside the panel takes Enter first
        let mut a = fresh(false);
        a.naming = Some((0, String::from("ab")));
        a.key('\n');
        assert!(a.naming.is_none(), "{id}");
    }
}

#[test]
fn the_header_buttons_and_a_double_click_belong_to_the_panel() {
    for id in ids() {
        let s = (0..SCENES.len()).rev().find(|s| {
            let mut a = at(*s);
            ui(&mut a, id);
            shown(&a).is_some()
        }).unwrap();
        let mut a = at(s);
        let before = model(&a);
        ui(&mut a, id);
        work(&mut a);
        if id == "sheet.box" {
            // (it is drawn once a face is chosen)
            assert!(!panels::shown(&a));
            continue;
        }
        assert!(panels::shown(&a), "{id}");
        if a.pui.help.is_some() || a.popup.is_some() {
            // (the panels Lists and Program show their first list as soon as they open)
            a.key('\x1b');
            assert!(panels::shown(&a) && a.pui.help.is_none() && a.popup.is_none(), "{id}");
        }
        let (x, y) = panels::corner(&a);
        let head = App::head_boxes(x, y, panels::WIDE - 2.0);
        let mid = |k: usize| (head[k].0 + 10.0, head[k].1 + 10.0);
        a.press(mid(2).0, mid(2).1, "left");
        assert!(a.pui.help.is_some(), "{id}: {}", a.note);
        a.key('\x1b');
        // two fast clicks on the title: nothing behind the panel is touched
        a.mode = Mode::Model;
        a.double(x + 20.0, y + 10.0);
        assert_eq!(a.project.recipe(), before.0, "{id}");
        a.press(mid(1).0, mid(1).1, "left");
        assert!(!panels::shown(&a), "{id}");
        panels::leave(&mut a);
        assert!(model(&a) == before, "{id}: {:?}", a.project.recipe());
    }
}

#[test]
fn a_cancelled_number_is_gone() {
    // before 0.0.61 the 12 stayed typed after Esc, and the next Enter made a body 12 high
    let mut a = at(0);
    let before = model(&a);
    a.script("ui model.extrude; key 1; key 2; key esc; key enter").unwrap();
    assert!(model(&a) == before && a.typed.is_empty(), "{:?}", a.project.recipe());
}

#[test]
fn the_button_remove_takes_the_changed_fillet_away() {
    let mut a = at(0);
    let before = model(&a);
    let spot = |a: &App| a.blend_boxes().into_iter().find(|b| b.0 == crate::fillet_panel::Spot::Remove).map(|(_, b)| (b.0 + b.2 / 2.0, b.1 + b.3 / 2.0));
    // a new fillet has nothing to remove
    ui(&mut a, "model.fillet");
    assert!(spot(&a).is_none() && a.rounding().is_some());
    a.key('\x1b');
    let id = a.part_doc().edge_rows(None).unwrap()[0].id;
    assert!(a.run(&format!("fillet radius 3 edge {id}")), "{}", a.note);
    a.fillet_open(Some(2));
    let _ = a.frame();
    let (x, y) = spot(&a).expect("the button Remove");
    a.press(x, y, "left");
    assert!(a.rounding().is_none(), "{}", a.note);
    assert_eq!(a.project.recipe().last().unwrap(), "fillet remove step 2");
    assert!(model(&a).1 == before.1);
}

#[test]
fn whatever_draws_the_header_of_a_panel_is_registered() {
    // only panels::open can fill the slot (its field is private). This finds a panel that has a
    // field of its own in App again: it draws the common header, but its file has no PANEL
    fn walk(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
        for e in std::fs::read_dir(dir).unwrap().filter_map(|e| e.ok()) {
            match e.path().is_dir() {
                true => walk(&e.path(), out),
                false => out.push(e.path()),
            }
        }
    }
    let mut files = vec![];
    walk(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src"), &mut files);
    // (table_list.rs: the row editor, a window that takes every key while it is open)
    let mut found = 0;
    for f in files.iter().filter(|f| f.extension().is_some_and(|e| e == "rs") && !f.ends_with("panels_tests.rs") && !f.ends_with("table_list.rs")) {
        let text = std::fs::read_to_string(f).unwrap();
        if text.contains(".head_paint(") {
            assert!(text.contains("static PANEL: Panel = Panel {"), "{}: a tool panel without a PANEL (docs/MAP-panels.md)", f.display());
            // (tools of one meaning share a file: a PANEL for each)
            found += text.matches(": Panel = Panel {").count();
        }
    }
    assert_eq!(found, PANELS.len(), "every panel stands in PANELS (panels.rs)");
    let mut names: Vec<_> = PANELS.iter().map(|p| p.name).collect();
    names.sort();
    names.dedup();
    assert_eq!(names.len(), PANELS.len());
}

// (fix2) the button Save as with every tool panel open and at work: the typed name goes to the question, the file is written
// and the panel under it got none of it. Before 0.0.141 a form with a text field took the button's key as a letter, and the
// pull panel swallowed it: nothing was saved and nothing was said
#[test]
fn the_buttons_of_files_work_with_every_panel_open() {
    let mut bad = vec![];
    for (n, id) in ids().into_iter().enumerate() {
        let s = (0..SCENES.len()).find(|s| {
            let mut a = at(*s);
            ui(&mut a, id);
            shown(&a).is_some()
        }).unwrap();
        let open = || {
            let mut a = at(s);
            ui(&mut a, id);
            work(&mut a);
            a.popup = None;
            a
        };
        let mut a = open();
        let name = format!("fix2-{}-{n}", std::process::id());
        let file = crate::places::named(&a.folder(), "projects").join(format!("{name}.cdf"));
        a.button_key(']');
        a.text(&name);
        a.key('\n');
        if !file.is_file() {
            bad.push(format!("{id}: Save as wrote nothing: {}", a.note));
        }
        let _ = std::fs::remove_file(&file);
        // the others ask (a name, a list) or say why not; none does nothing
        for c in ['[', '{', '}', 's', crate::menus::SAVE_FULL_KEY] {
            let mut a = open();
            a.note.clear();
            a.button_key(c);
            if a.asking.is_none() && a.popup.is_none() && a.note.is_empty() {
                bad.push(format!("{id}: the button {:?} did nothing and said nothing", c));
            }
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}
