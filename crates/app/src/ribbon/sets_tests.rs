// tests of the ribbon sets (ribbon_sets.rs, ribbon_direct.rs, ribbon_layout.rs): the move of the
// old file, listing, switching, an unknown name, the sizes of buttons, buttons that are not
// built yet, and the set default exactly as before
use super::*;
use crate::ribbon_layout::{place, Geo, Item};
use crate::settings::Settings;

fn app() -> App {
    let mut a = App::new(Settings::defaults());
    a.script("size 1600 900").unwrap();
    a
}

fn temp(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("cadaster-sets-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn the_old_ribbon_file_becomes_the_set_default_once_and_keeps_the_edits() {
    let dir = temp("migrate");
    std::fs::create_dir_all(dir.join("settings")).unwrap();
    let mut rows = registry().default_entries();
    rows[0].label = String::from("My new");
    let mine = text_of(&rows);
    std::fs::write(dir.join("settings/ribbon.lua"), &mine).unwrap();
    let moved = crate::places::start(&dir);
    assert_eq!(moved, ["settings/ribbon.lua"]);
    let default = crate::places::ribbon_set_file(&dir, "default");
    assert_eq!(std::fs::read_to_string(&default).unwrap(), mine);
    assert!(!dir.join("settings/ribbon.lua").exists());
    // the missing built-in set is written, the person's file is not touched
    assert_eq!(crate::ribbon_sets::write_missing(&dir).unwrap(), ["direct"]);
    assert_eq!(std::fs::read_to_string(&default).unwrap(), mine);
    let direct = std::fs::read_to_string(crate::places::ribbon_set_file(&dir, "direct")).unwrap();
    assert!(direct.contains("captions = \"strip\"") && !direct.contains("\nheight =") && direct.contains("soon = true"), "{direct}");
    // a second start moves nothing and writes nothing
    assert!(crate::places::start(&dir).is_empty());
    assert!(crate::ribbon_sets::write_missing(&dir).unwrap().is_empty());
    assert_eq!(std::fs::read_to_string(&default).unwrap(), mine);
    // an old file that appears again is left where it is, the set is never overwritten
    std::fs::write(dir.join("settings/ribbon.lua"), "old again").unwrap();
    assert!(crate::places::start(&dir).is_empty());
    assert_eq!(std::fs::read_to_string(&default).unwrap(), mine);
    // the edit is read
    let r = read(&mine, registry());
    assert_eq!(r.entries[0].label, "My new");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_sets_are_listed_and_switched_and_nothing_goes_into_the_project_log() {
    let mut a = app();
    assert!(a.run("ribbon"));
    assert_eq!(a.note, "ribbon sets: default (shown), direct; switch with: ribbon set <name>, ribbon next");
    assert_eq!(a.bar_h(), 124.0);
    assert!(a.run("ribbon set direct"), "{}", a.note);
    assert_eq!(a.ribbon.name, "direct");
    assert_eq!(a.set.s("view.ribbon"), "direct");
    // the sheet-metal add-on (on by default) puts its tab right after File
    assert_eq!(a.ribbon.layout.tabs, ["File", "Sheet Metal", "Modeling", "Structure", "Feature", "3D Geometry", "Analysis", "View", "Applications", "Fasteners"]);
    assert!(a.note.starts_with("ribbon set direct is shown: tabs File, Sheet Metal, Modeling, Structure,"), "{}", a.note);
    assert_eq!(a.bar_h(), 124.0);
    assert!(a.run("ribbon") && a.note.contains("default, direct (shown)"), "{}", a.note);
    // next goes round
    assert!(a.run("ribbon next") && a.ribbon.name == "default" && a.bar_h() == 124.0);
    assert!(a.run("ribbon next") && a.ribbon.name == "direct");
    assert!(a.project.recipe().is_empty());
    // the open tab stays by its name when the other set has it
    assert!(a.run("ribbon set default"));
    a.tab = a.ribbon.layout.tabs.iter().position(|t| t == "Structure").unwrap();
    assert!(a.run("ribbon set direct"));
    assert_eq!(a.ribbon.layout.tabs[a.tab_now()], "Structure");
    // the list at the right end of the tabs offers the sets; a choice switches
    let ((bx, by, bw, bh), _) = a.set_box();
    a.script(&format!("click {} {}", bx + bw / 2.0, by + bh / 2.0)).unwrap();
    assert_eq!(a.popup.as_ref().map(|p| p.items.clone()), Some(vec![String::from("default"), String::from("direct")]));
    a.popup = None;
    a.popup_do("ribbon", "default");
    assert_eq!(a.ribbon.name, "default");
}

#[test]
fn an_unknown_set_is_refused_with_the_names() {
    let mut a = app();
    assert!(!a.run("ribbon set nope"));
    assert_eq!(a.note, "! ribbon: there is no set nope; the sets: default, direct");
    assert_eq!(a.ribbon.name, "default");
    assert_eq!(a.set.s("view.ribbon"), "default");
    assert!(!a.run("ribbon set") && a.note.starts_with("! ribbon:"));
    assert!(!a.run("ribbon jump") && a.note.starts_with("! ribbon:"));
    assert!(!a.run("ribbon set ../x"));
}

#[test]
fn small_buttons_stand_three_in_a_column_and_a_large_one_takes_a_column() {
    use Size::{Icon, Large, Row};
    let g = Geo { tabs: 27.0, bar: 124.0, captions: Captions::Strip, min_w: 58.0, icons: [100.0, 100.0], compact: false };
    let it = |group: &'static str, label: &'static str, size: Size| Item { group, label, size, menu: false, corner: false };
    let items = [
        it("A", "Big", Large),
        it("A", "One", Row),
        it("A", "Two", Row),
        it("A", "Three", Row),
        it("A", "Four", Row),
        it("A", "i1", Icon),
        it("A", "i2", Icon),
        it("A", "Last", Large),
        it("B", "x", Icon),
    ];
    let (s, spans) = place(&items, &g);
    let (top, bottom) = g.area();
    let rh = g.row_h();
    assert_eq!((top, bottom, rh), (30.0, 102.0, 24.0));
    // the large button: the full height
    assert_eq!((s[0].x, s[0].y, s[0].h), (8.0, top, bottom - top));
    // three rows in one column, the same x and width, one under the other
    assert!(s[1].x == s[2].x && s[2].x == s[3].x && s[1].w == s[3].w);
    assert_eq!([s[1].y, s[2].y, s[3].y], [top, top + rh, top + 2.0 * rh]);
    assert_eq!(s[1].x, s[0].x + s[0].w + 2.0);
    // the fourth row starts a new column at the top; the width fits the longest label
    assert_eq!((s[4].x, s[4].y), (s[1].x + s[1].w + 2.0, top));
    assert_eq!(s[1].w, crate::ribbon_layout::row_w("Three", &g));
    // icons are a column of their own, then the large one
    assert_eq!((s[5].x, s[5].y, s[6].x, s[6].y), (s[4].x + s[4].w + 2.0, top, s[4].x + s[4].w + 2.0, top + rh));
    assert_eq!(s[7].x, s[5].x + s[5].w + 2.0);
    // group B starts 14 pixels after group A; a group is as wide as its caption at least
    assert_eq!(spans.len(), 2);
    assert_eq!(s[8].x, spans[0].to + 2.0 + 14.0);
    assert!(spans[1].to - spans[1].from >= 8.0 + 12.0);
    // in the window: the Draw group of the set direct
    let mut a = app();
    a.run("ribbon set direct");
    a.tab = a.ribbon.layout.tabs.iter().position(|t| t == "Modeling").unwrap();
    let b = a.buttons();
    let find = |l: &str| b.iter().find(|x| x.label == l).unwrap();
    let (arc, spline, project, circle) = (find("Arc"), find("Spline"), find("Project"), find("Circle"));
    assert!(arc.x == spline.x && spline.x == project.x && arc.y < spline.y && spline.y < project.y);
    assert_eq!((circle.size, circle.y, circle.h), (Size::Large, top, bottom - top));
    assert!(arc.x > circle.x);
    // a click hits the row it is on
    let hit = a.button_at(spline.x + 5.0, spline.y + 5.0).unwrap();
    assert_eq!(hit.label, "Spline");
    a.script(&format!("click {} {}", circle.x + 5.0, circle.y + 5.0)).unwrap();
    assert!(a.tool == crate::app::Tool::Circle);
    // no button lies over another
    for (i, p) in b.iter().enumerate() {
        for q in &b[i + 1..] {
            let apart = p.x + p.w <= q.x || q.x + q.w <= p.x || p.y + p.h <= q.y || q.y + q.h <= p.y;
            assert!(apart, "{} and {}", p.label, q.label);
        }
    }
}

#[test]
fn a_button_that_is_not_built_yet_is_dim_and_only_says_so() {
    let mut a = app();
    a.run("ribbon set direct");
    a.tab = a.ribbon.layout.tabs.iter().position(|t| t == "Modeling").unwrap();
    let trim = a.buttons().into_iter().find(|b| b.label == "Trim").unwrap();
    assert!(trim.soon);
    a.script(&format!("click {} {}", trim.x + 5.0, trim.y + 5.0)).unwrap();
    assert_eq!(a.note, "Trim: not built yet");
    assert!(a.project.recipe().is_empty());
    // in a file: soon = true, no run needed; written and read again the same
    let text = "ribbon = {\n\
        { tab = \"A\", group = \"G\", label = \"Blend\", icon = \"hex\", size = \"row\", soon = true },\n\
        { tab = \"A\", group = \"G\", label = \"X\", run = \"ui file.new\", size = \"huge\" },\n\
    }\n";
    let r = read_with(text, registry(), &[], SetLook::default(), false, "t.lua");
    assert_eq!(r.entries.len(), 1);
    let e = &r.entries[0];
    assert!(e.soon && e.run.is_empty() && e.size == Size::Row && e.tip == "not built yet");
    assert!(r.note().contains("size must be large, row or icon"), "{}", r.note());
    // written with the words of 0.0.44
    assert_eq!(row_text(e), "{ tab = \"A\", group = \"G\", label = \"Blend\", icon = \"hex\", tip = \"not built yet\", soon = true, height = \"third\" },");
    let again = read_with(&text_with(&r.entries, &r.look), registry(), &[], SetLook::default(), false, "t.lua");
    assert_eq!(again.entries, r.entries);
}

#[test]
fn the_set_default_is_the_ribbon_of_before() {
    let pinned = [
        ("File", "New project | Open | Save | Save as | Save part | Insert | Open STEP | Save STEP | Save STL | Save picture | Theme | Settings | What is new"),
        ("Sketch", "XY | XZ | YZ | New | To XY | To YZ | To XZ | Select | Line | Rectangle | Circle | Polygon | Spline | Parallel | Square | At angle | Auxiliary | Mark | Grid | Snap | Extrude | Revolve | Look at | Section | Undo | Clear | Mirror"),
        ("Model", "New | Extrude | Revolve | Chamfer | Fillet | Hole | Fuse | Cut | Common | Mirror | Mirror body | Material | Move | Measure | Measure | Angle | Section | Undo"),
        ("Sheet", "Sheet | From block | Flange L | Flange Z | Flat | Unfold view | Bend Anim | By numbers | Material | Undo"),
        ("Structure", "Part | Assembly | Standard | Bearings | Profiles | Vase | Gear | Pins | Move | Array | Chain | Copy | Negative | End negative | Fix | Join | Place | Properties | Replace"),
        ("Print", "Z is up | Lean | Lean deg | Save STL | All as STL | As placed"),
        ("View", "At sketch | Corner | Fit | Section | Axes | Sizes | Sketches | Aux lines | Holes | Sinks | Chamfers | Lists | Program | Commands"),
    ];
    // the core rows, the rows of the sheet-metal add-on after the tab Model, the button Standard of
    // the fasteners library where it always stood, and the buttons of the libraries bearings and pins
    let mut a = app();
    let d = a.ribbon.entries.clone();
    // (0.0.77: what only a typed command reached has a button; the tabs with many are small ones)
    assert!(d.iter().all(|e| matches!(e.size, Size::Large | Size::Row) && !e.soon));
    for (tab, labels) in pinned {
        let got: Vec<&str> = d.iter().filter(|e| e.tab == tab).map(|e| e.label.as_str()).collect();
        assert_eq!(got.join(" | "), labels, "{tab}");
    }
    // the file of the set default has no line of the fields of other sets (a corner menu may
    // hold a line that is not built yet)
    let text = text_of(&registry().default_entries());
    let text = &text[text.find("]]").unwrap()..];
    assert!(!text.contains("captions =") && !text.contains("show_label"));
    // the places of the buttons: x from 8, the width by the letters of the label and the corner
    // arrow, at least 58, 2 between buttons, 14 between groups, all 68 high under the tabs
    assert_eq!(a.bar_h(), 124.0);
    for tab in 0..a.ribbon.layout.tabs.len() {
        a.tab = tab;
        if a.ribbon.shown(&a, tab).iter().any(|s| s.size != Size::Large) {
            continue;
        }
        let mut x = 8.0;
        let mut last: Option<String> = None;
        for (s, b) in a.ribbon.shown(&a, tab).iter().zip(a.buttons()) {
            if last.as_ref().is_some_and(|g| *g != s.group) {
                x += 14.0;
            }
            let arrow = if s.menu.is_empty() { 0.0 } else { crate::ribbon_layout::ARROW_W };
            let w = (crate::letters::wide(&s.label) + 14.0 + arrow).ceil().max(58.0);
            assert_eq!((b.x, b.w, b.y, b.h), (x, w, 31.0, 68.0), "{}", s.label);
            x += w + 2.0;
            last = Some(s.group.clone());
        }
    }
    // tabs keep their width of 96
    assert_eq!(a.tab_spans()[..2], [(6.0, 96.0), (102.0, 96.0)]);
}

#[test]
fn only_the_set_default_gets_missing_functions_added() {
    let rows: Vec<Entry> = registry().default_entries().into_iter().filter(|e| e.run != "ui model.chamfer").collect();
    let text = text_of(&rows);
    assert_eq!(read(&text, registry()).added.len(), 1);
    let r = read_with(&text, registry(), &crate::ribbon_direct::rows(), crate::ribbon_direct::look(), false, "ribbons/mine.lua");
    assert!(r.added.is_empty() && !r.rewrite);
    assert_eq!(r.entries, rows);
}

#[test]
fn the_set_direct_is_whole_and_reads_back_the_same() {
    let rows = crate::ribbon_direct::rows();
    let look = crate::ribbon_direct::look();
    let r = read_with(&text_with(&rows, &look), registry(), &[], SetLook::default(), false, "ribbons/direct.lua");
    assert!(r.skipped.is_empty() && r.fallback.is_none(), "{}", r.note());
    assert_eq!((r.entries.clone(), r.look), (rows.clone(), look));
    for e in &rows {
        assert!(crate::icons::known(&e.icon), "{}: {}", e.label, e.icon);
        assert!(e.soon || !e.run.is_empty() || e.is_more(), "{}", e.label);
        assert!(unknown_ui(&e.run, registry()).is_none(), "{}", e.run);
    }
    // the groups of the picture on the tab Modeling, in order
    let mut groups: Vec<&str> = vec![];
    for e in rows.iter().filter(|e| e.tab == "Modeling") {
        if groups.last() != Some(&e.group.as_str()) {
            groups.push(&e.group);
        }
    }
    assert_eq!(groups, ["New", "Draw", "Modify 2D", "Model", "Modify 3D", "Engineering", "Utilities", "UI"]);
    // the sheet-metal add-on is off in this set: none of its buttons stands anywhere
    assert!(!rows.iter().any(|e| e.run.starts_with("ui sheet.")));
    assert!(rows.iter().any(|e| e.tab == "Applications"));
    // what is not built yet
    let soon: Vec<&str> = rows.iter().filter(|e| e.soon).map(|e| e.label.as_str()).collect();
    for l in ["Taper", "Trim"] {
        assert!(soon.contains(&l), "{l}");
    }
    // the buttons that run something do it without a refusal on an empty project
    let mut a = app();
    a.run("ribbon set direct");
    // (mirror-copy needs a body: it is tested in tests.rs)
    for e in rows.iter().filter(|e| !e.soon && (e.run.starts_with("macro") && e.run != "macro mirror-copy" || e.run.starts_with("ui sketch.x"))) {
        assert!(a.run(&e.run), "{}: {}", e.run, a.note);
    }
}

#[test]
fn a_set_of_its_own_is_listed_shown_and_edited_in_its_file() {
    let mut a = app();
    a.swin.files = true;
    let name = format!("zz-test-{}", std::process::id());
    let dir = a.folder();
    let _ = std::fs::create_dir_all(crate::places::ribbons(&dir));
    let path = crate::places::ribbon_set_file(&dir, &name);
    std::fs::write(&path, text_with(&crate::ribbon_direct::rows(), &crate::ribbon_direct::look())).unwrap();
    assert!(crate::ribbon_sets::names(&a).contains(&name));
    assert!(a.run(&format!("ribbon set {name}")), "{}", a.note);
    assert_eq!((a.ribbon.name.as_str(), a.bar_h()), (name.as_str(), 124.0));
    // a change (the settings page) is written to the file of the shown set
    let mut rows = a.ribbon.entries.clone();
    rows[0].label = String::from("Fresh");
    change(&mut a, rows).unwrap();
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(text.contains("label = \"Fresh\"") && text.contains("captions = \"strip\""), "{text}");
    assert!(a.run("ribbon set default"));
    let _ = std::fs::remove_file(&path);
    for addon in crate::addons::ADDONS.iter().copied() {
        let _ = std::fs::remove_file(crate::ribbon_addons::file(&dir, addon.name, &name));
    }
    assert!(!crate::ribbon_sets::names(&a).contains(&name));
}
