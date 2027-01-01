// tests of the ribbon of 0.0.45: the set direct of the spec (tabs Modeling, Structure, View, the
// group Utilities), the corners of the groups, rows More, buttons of no use now, many tabs that
// scroll, Less, the folded ribbon, the fallback of icons, the view commands, and that every tab of
// both built-in sets fits without overlaps at 1600 and 1000 pixels with the add-ons on and off
use super::*;
use crate::settings::Settings;

fn app_at(w: usize) -> App {
    let mut a = App::new(Settings::defaults());
    a.script(&format!("size {w} 900")).unwrap();
    a
}

fn direct(tab: &str) -> App {
    let mut a = app_at(1600);
    assert!(a.run("ribbon set direct"), "{}", a.note);
    let i = a.ribbon.layout.tabs.iter().position(|t| t == tab).unwrap();
    a.show_tab(i);
    a
}

fn labels(a: &App) -> Vec<String> {
    a.buttons().iter().map(|b| b.label.clone()).collect()
}

fn groups(a: &App) -> Vec<String> {
    a.ribbon_now().1.iter().map(|s| s.name.clone()).collect()
}

#[test]
fn the_tabs_of_the_spec_stand_in_order_with_their_groups_sizes_and_menus() {
    let a = direct("Modeling");
    assert_eq!(groups(&a), ["New", "Draw", "Modify 2D", "Model", "Modify 3D", "Engineering", "Utilities", "UI"]);
    let b = a.buttons();
    let find = |l: &str| b.iter().find(|x| x.label == l).unwrap_or_else(|| panic!("{l}"));
    // full height: Line/Arc, Rectangle, Circle, Move/Stretch, Pull, Modify, Less
    for l in ["Line/Arc", "Rectangle", "Circle", "Move/Stretch", "Pull", "Modify", "Less"] {
        assert_eq!(find(l).size, Size::Large, "{l}");
    }
    // a third with a label, the helpers without
    for l in ["XY", "XZ", "YZ", "Part", "Assembly", "Arc", "Spline", "Project", "Fillet", "Equidistance", "Overdraw", "Radius", "Trim", "Remove", "Boolean", "Imprint", "Shell", "Position", "Cut", "Copy", "Paste", "Align", "Blend", "Chamfer", "Taper"] {
        assert_eq!(find(l).size, Size::Row, "{l}");
    }
    for l in ["Helper line", "Helper circle", "Helper point"] {
        assert_eq!(find(l).size, Size::Icon, "{l}");
    }
    // the menus of the table (v)
    for l in ["Line/Arc", "Rectangle", "Circle", "Arc", "Spline", "Project", "Fillet", "Helper line", "Trim", "Pull", "Remove", "Boolean", "Imprint", "Shell", "Position", "Modify", "Blend", "Chamfer"] {
        assert!(!find(l).menu.is_empty(), "{l} has no menu");
    }
    // the columns: Arc, Spline, Project one under the other; More rows in Modify 2D, Model, Modify 3D
    let (arc, spline, project) = (find("Arc"), find("Spline"), find("Project"));
    assert!(arc.x == spline.x && spline.x == project.x && arc.y < spline.y && spline.y < project.y);
    assert_eq!(b.iter().filter(|x| x.more).count(), 3);
    // Utilities: 12 icons in 4 columns of 3, the first column with menus
    let u: Vec<&crate::paint::Button> = b.iter().filter(|x| x.size == Size::Icon && x.x > find("Taper").x).collect();
    assert_eq!(u.len(), 12);
    // (and Fit, whose menu has Fit all)
    assert!(u[..3].iter().all(|x| !x.menu.is_empty()) && u[3..].iter().all(|x| x.menu.is_empty() != (x.label == "Fit")));
    let mut xs: Vec<i64> = u.iter().map(|x| x.x as i64).collect();
    xs.dedup();
    assert_eq!(xs.len(), 4);
    // Structure and View
    let a = direct("Structure");
    assert_eq!(groups(&a), ["Part & Assembly", "Sketch", "Configurations", "Coordinate System", "Utilities"]);
    for l in ["New Part", "New Assembly", "Copy", "XY", "XZ", "YZ", "Mirror", "Position", "More", "Selective", "Version", "Inseparable", "Stock/Finish", "Add Image", "Position Image", "Remove Image", "Act/Deact", "Explode", "Hold", "Rename"] {
        assert!(labels(&a).iter().any(|x| x == l), "Structure: {l}");
    }
    // the other ways to make a sketch stand in the menu of the first base sketch
    assert!(a.buttons().iter().any(|x| x.label == "XY" && x.menu.len() == 5));
    let a = direct("View");
    assert_eq!(groups(&a), ["Screen", "Viewing", "Window", "Realism", "Clipping", "Show"]);
    for l in ["Full Screen", "Fit", "Last", "Flip", "Pan", "Rotate", "Zoom", "Window", "View by", "View Dir", "Edit Camera", "Center Mode", "Set Center", "Switch Windows", "Toolbars", "Enhanced", "Render", "Act/Deact"] {
        assert!(labels(&a).iter().any(|x| x == l), "View: {l}");
    }
    // the View tab ends with Show, every other tab of the set (but File) with Utilities
    let a = direct("View");
    for (i, t) in a.ribbon.layout.tabs.iter().enumerate() {
        let mut b = direct("View");
        b.show_tab(i);
        let last = groups(&b).last().cloned().unwrap_or_default();
        match t.as_str() {
            "View" => assert_eq!(last, "Show"),
            "File" => {}
            "Modeling" => assert_eq!(last, "UI"),
            _ => assert_eq!(last, "Utilities", "{t}"),
        }
    }
    // lit: Enhanced always, Grid and Snap of Show while on
    let mut a = direct("View");
    let lit = |a: &App, l: &str| a.buttons().iter().find(|x| x.label == l).unwrap().on;
    assert!(lit(&a, "Enhanced"));
    let g = lit(&a, "Grid");
    a.key('g');
    assert_ne!(lit(&a, "Grid"), g);
}

#[test]
fn the_corner_of_a_group_opens_the_list_of_all_its_tools() {
    let mut a = direct("Modeling");
    let g = a.ribbon_geo();
    let (_, spans) = a.ribbon_now();
    // every group but Utilities and UI has a corner, at the right end of its caption
    for s in &spans {
        assert_eq!(crate::ribbon_layout::corner_box(s, &g).is_some(), !["Utilities", "UI"].contains(&s.name.as_str()), "{}", s.name);
    }
    let draw = spans.iter().find(|s| s.name == "Draw").unwrap().clone();
    let (x, y, w, h) = crate::ribbon_layout::corner_box(&draw, &g).unwrap();
    assert!(x + w <= draw.to + 2.01 && x > draw.from && y >= g.bar - crate::ribbon_layout::CAPTION_H - 0.01 && y + h <= g.bar);
    // the hit area: the box (and a pixel round it), not the caption left of it
    assert_eq!(a.corner_at(x + w / 2.0, y + h / 2.0).as_deref(), Some("Draw"));
    assert_eq!(a.corner_at(draw.from + 4.0, y + h / 2.0), None);
    assert_eq!(a.corner_at(x + w / 2.0, g.tabs + 10.0), None);
    // the list: every row of the group, every line of their menus, then the extra lines
    let lines = a.ribbon.group_lines(a.tab_now(), "Draw");
    let names: Vec<&str> = lines.iter().map(|l| l.label.as_str()).collect();
    for l in ["Line/Arc", "Rectangle", "Turned (3 points)", "Circle", "Center, start, end", "Spline", "By control points", "Project", "Fillet", "Equidistance", "Overdraw", "Helper line", "Bisector", "Helper circle", "Helper point", "Polygon", "Slot"] {
        assert!(names.contains(&l), "{l} is not in {names:?}");
    }
    // the same command twice is listed once (Line/Arc and its line Line)
    assert_eq!(lines.iter().filter(|l| l.run == "ui sketch.line").count(), 1);
    assert!(lines.iter().all(|l| crate::icons::known(&l.icon)));
    // a click opens it under the ribbon, each line with its picture; a line runs, a line not built yet says so
    a.script(&format!("click {} {}", x + w / 2.0, y + h / 2.0)).unwrap();
    let p = a.popup.as_ref().expect("the list is open");
    assert_eq!(p.kind, "ribbon_menu");
    assert_eq!(p.items.len(), lines.len());
    assert_eq!(p.icons.len(), lines.len());
    assert!(p.y >= a.bar_h());
    a.popup_do("ribbon_menu", "Polygon");
    assert_eq!(a.tool, crate::app::Tool::Hex);
    a.ribbon_menu = lines.clone();
    a.popup_do("ribbon_menu", &menu_item(lines.iter().find(|l| l.label == "Slot").unwrap()));
    assert_eq!(a.note, "Slot: not built yet");
    // a row More lists its lines only; the Utilities have no corner
    let m2 = a.ribbon.group_lines(a.tab_now(), "Modify 2D");
    assert!(m2.iter().any(|l| l.label == "Clear the sketch") && !m2.iter().any(|l| l.label == "More"));
    // the set default has no corners
    let mut d = app_at(1600);
    let g = d.ribbon_geo();
    assert!(d.ribbon_now().1.iter().all(|s| crate::ribbon_layout::corner_box(s, &g).is_none()));
    d.tab = 1;
    assert!(d.ribbon_now().1.iter().all(|s| !s.corner));
    // the words of a set file: group_corners and groups are written and read again
    let look = crate::ribbon_direct::look();
    let text = text_with(&crate::ribbon_direct::rows(), &look);
    assert!(text.contains("group_corners = true") && text.contains("corner = false"));
    let r = read_with(&text, registry(), &[], SetLook::default(), false, "direct.lua");
    assert!(r.skipped.is_empty(), "{:?}", r.skipped);
    assert_eq!(r.look, look);
    let bad = read_with("group_corners = 3\ngroups = { { tab = \"A\" } }\nribbon = { { tab = \"A\", group = \"G\", label = \"x\", run = \"ui file.new\" } }", registry(), &[], SetLook::default(), false, "t.lua");
    assert!(bad.note().contains("group_corners") && bad.note().contains("groups line 1"), "{}", bad.note());
}

#[test]
fn a_row_more_opens_its_list_wherever_it_is_clicked() {
    let mut a = direct("Modeling");
    let b = a.buttons();
    let more = b.iter().find(|x| x.more && x.x > b.iter().find(|y| y.label == "Pull").unwrap().x).unwrap();
    assert_eq!(more.label, "More");
    assert!(a.on_arrow(more, more.x + 3.0, more.y + 3.0));
    let recipe = a.project.recipe().len();
    a.script(&format!("click {} {}", more.x + 3.0, more.y + 3.0)).unwrap();
    let p = a.popup.as_ref().expect("the list is open");
    assert_eq!(p.items, more.menu.iter().map(menu_item).collect::<Vec<_>>());
    assert_eq!(a.project.recipe().len(), recipe);
    // in a file: a row with a menu and no run is a row More; without a menu it is refused
    let text = "ribbon = {\n\
        { tab = \"A\", group = \"G\", label = \"More\", icon = \"cube\", height = \"third\", menu = { { label = \"Fit\", run = \"ui view.fit\" } } },\n\
        { tab = \"A\", group = \"G\", label = \"Nothing\", icon = \"cube\" },\n\
    }\n";
    let r = read_with(text, registry(), &[], SetLook::default(), false, "t.lua");
    assert_eq!(r.entries.len(), 1);
    assert!(r.entries[0].is_more() && r.entries[0].tip.starts_with("more tools"));
    assert!(r.note().contains("no run"));
    let again = read_with(&text_with(&r.entries, &r.look), registry(), &[], SetLook::default(), false, "t.lua");
    assert_eq!(again.entries, r.entries);
    let text = row_text(&r.entries[0]);
    assert!(!text[..text.find("menu =").unwrap()].contains("run ="), "{text}");
}

#[test]
fn a_button_of_no_use_now_is_dim_and_a_click_says_why() {
    let mut a = direct("Modeling");
    // a new project is empty: nothing to pull
    let pull = a.buttons().into_iter().find(|x| x.label == "Pull").unwrap();
    assert_eq!(pull.why, Some("no sketch is open: draw one first"));
    a.script(&format!("click {} {}", pull.x + 6.0, pull.y + 6.0)).unwrap();
    assert_eq!(a.note, "Pull: no sketch is open: draw one first");
    assert!(a.pull().is_none());
    // the Boolean needs two parts selected
    let boolean = a.buttons().into_iter().find(|x| x.label == "Boolean").unwrap();
    assert!(boolean.why.is_some());
    a.script("part name A; rect from 0 0 to 20 20; extrude height 5; part name B; rect from 10 10 to 30 30; extrude height 5").unwrap();
    let pull = a.buttons().into_iter().find(|x| x.label == "Pull").unwrap();
    assert_eq!(pull.why, None);
    a.script("select row \"A\" \"B\"").unwrap();
    assert_eq!(a.buttons().into_iter().find(|x| x.label == "Boolean").unwrap().why, None);
    // a line of a menu of no use now says why too
    a.script("select off").unwrap();
    let delete = crate::ribbon_direct::ui_line("Delete", "edit.delete");
    a.picked = None;
    assert!(line_why(&a, &delete).is_some());
    assert!(!run_line(&mut a, &delete));
    assert!(a.note.starts_with("Delete: click"), "{}", a.note);
    // the function is one per action: the registry holds it
    for id in ["model.extrude", "model.revolve", "combine.fuse", "combine.cut", "combine.common", "edit.delete", "rows.copy", "rows.hide"] {
        assert!(registry().action(id).unwrap().usable.is_some(), "{id}");
    }
}

#[test]
fn sixteen_tabs_scroll_and_the_shown_tab_is_in_view() {
    let mut a = app_at(1000);
    // a set of its own with 16 tabs (only in memory: no files in this run)
    let mut rows = vec![];
    for i in 0..16 {
        rows.push(Entry { tab: format!("Assistant {i:02}"), group: String::from("G"), label: String::from("Fit"), icon: String::from("view.fit"), tip: String::from("t"), run: String::from("ui view.fit"), ..Default::default() });
    }
    a.ribbon.show("many", rows, crate::ribbon_direct::look());
    assert_eq!(a.ribbon.layout.tabs.len(), 16);
    // (the one row that scrolls is one of three ways since 0.0.107; ribbon_rows_tests.rs has the rows)
    assert!(a.run("set view.ribbon_tab_rows one row"), "{}", a.note);
    let (left, right) = a.strip_arrows().expect("the tabs do not fit: arrows");
    assert!(left.0 >= 0.0 && right.0 + right.2 <= a.set_box().0 .0);
    assert!(a.tab_in_view(0) && !a.tab_in_view(15));
    // tabs are as wide as their names
    let spans = a.tab_spans();
    assert!((spans[0].1 - (crate::letters::wide("Assistant 00").ceil() + 18.0)).abs() < 0.01);
    // the shown tab is scrolled into view
    a.show_tab(15);
    assert!(a.tab_in_view(15) && !a.tab_in_view(0));
    a.show_tab(0);
    assert!(a.tab_in_view(0));
    // an arrow scrolls, the wheel over the strip too
    let before = a.tab_offset();
    a.script(&format!("click {} {}", right.0 + 3.0, right.1 + 3.0)).unwrap();
    assert!(a.tab_offset() > before);
    // (the wheel changes the tab, one a notch; the strip follows the shown tab)
    a.show_tab(0);
    a.script("move 300 10; wheel -1").unwrap();
    assert_eq!(a.tab_now(), 1);
    a.script("move 300 10; wheel -50").unwrap();
    assert!(a.tab_now() == 15 && a.tab_in_view(15));
    // a click on a tab shows it; a click on the set list still opens the list
    let (x, w) = a.tab_spans()[14];
    a.script(&format!("click {} 10", x + w / 2.0)).unwrap();
    assert_eq!(a.tab_now(), 14);
    let ((bx, by, ..), _) = a.set_box();
    a.script(&format!("click {} {}", bx + 4.0, by + 4.0)).unwrap();
    assert_eq!(a.popup.as_ref().map(|p| p.kind), Some("ribbon"));
    a.popup = None;
    let _ = a.frame();
    // the set default at 1600: no arrows, tabs as before
    let d = app_at(1600);
    assert!(d.strip_arrows().is_none());
}

#[test]
fn less_shows_the_main_tools_and_the_button_reads_more() {
    let mut a = direct("Modeling");
    let all = a.buttons().len();
    let less = a.buttons().into_iter().find(|x| x.label == "Less").unwrap();
    a.script(&format!("click {} {}", less.x + 5.0, less.y + 5.0)).unwrap();
    assert!(a.ribbon_less());
    assert_eq!(a.set.s("view.ribbon_less"), "on");
    let b = a.buttons();
    assert!(b.len() < all);
    assert!(b.iter().all(|x| x.size.full() || ["XY", "Part", "Remove", "Boolean", "Blend", "Chamfer", "Measure distance", "Undo", "Fit"].contains(&x.label.as_str())), "{:?}", labels(&a));
    let more = b.iter().find(|x| x.label == "More" && x.size.full()).expect("the button reads More");
    assert!(more.on);
    // no overlaps with less, and the command
    let _ = a.frame();
    assert!(a.run("ribbon less off") && !a.ribbon_less());
    assert_eq!(a.buttons().len(), all);
    assert!(a.run("ribbon less switch") && a.ribbon_less());
    assert!(!a.run("ribbon less maybe"));
    // interface: not in the project log
    assert!(a.project.recipe().is_empty());
    // a row with level = "main" is written and read back
    let e = Entry { main: true, size: Size::Row, ..a.ribbon.entries[0].clone() };
    assert!(row_text(&e).contains("level = \"main\""));
}

#[test]
fn a_folded_ribbon_shows_a_tab_over_the_view_until_a_tool_is_chosen() {
    let mut a = direct("Modeling");
    let full = a.bar_h();
    let shift = a.view.shift;
    let fold = a.fold_box();
    a.script(&format!("click {} {}", fold.0 + 4.0, fold.1 + 4.0)).unwrap();
    assert!(a.ribbon_folded());
    let tabs = a.set.n("layout.tabs_height");
    assert_eq!(a.bar_h(), tabs);
    // the view keeps the model at its place in the larger room
    assert!((a.view.shift[1] - (shift[1] + (tabs - full) / 2.0)).abs() < 1e-9);
    // a click under the tabs goes to the view now (no button there)
    assert!(a.button_at(100.0, tabs + 20.0).is_some(), "the layout stays: hit tests ask the drawn height");
    assert!(!a.in_ribbon(100.0, tabs + 20.0));
    // a click on a tab shows its buttons over the view
    let (x, w) = a.tab_spans()[a.tab_now()];
    a.script(&format!("click {} 10", x + w / 2.0)).unwrap();
    assert!(a.ribbon_pop);
    assert_eq!(a.ribbon_drawn_h(), full);
    assert!(a.in_ribbon(100.0, tabs + 20.0));
    let _ = a.frame();
    // a tool chosen: the buttons go away
    let circle = a.buttons().into_iter().find(|b| b.label == "Circle").unwrap();
    a.script(&format!("click {} {}", circle.x + 6.0, circle.y + 6.0)).unwrap();
    assert_eq!(a.tool, crate::app::Tool::Circle);
    assert!(!a.ribbon_pop);
    // a click elsewhere hides them too
    a.script(&format!("click {} 10", x + w / 2.0)).unwrap();
    assert!(a.ribbon_pop);
    a.script("click 800 600").unwrap();
    assert!(!a.ribbon_pop);
    // the command and the setting
    assert!(a.run("ribbon fold off") && !a.ribbon_folded() && a.bar_h() == full);
    assert!((a.view.shift[1] - shift[1]).abs() < 1e-9);
    assert!(a.run("ribbon fold switch") && a.set.s("view.ribbon_folded") == "on");
    // full screen: folded and the tree hidden
    assert!(a.run("ribbon fold off"));
    assert!(a.run("view full on"));
    assert!(a.ribbon_folded() && a.tree_w() == 0.0);
    let _ = a.frame();
    assert!(a.run("view full off") && !a.ribbon_folded() && a.tree_w() > 0.0);
    assert!(a.project.recipe().is_empty());
}

#[test]
fn the_view_commands_turn_the_view_and_go_back() {
    let mut a = app_at(1000);
    // a new project has Z up: from the front X runs to the right, Z up, -Y towards the person
    assert_eq!(a.project.up, 'z');
    assert!(a.run("view front"));
    assert_eq!(a.view.turn, [[1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [0.0, -1.0, 0.0]]);
    assert!(a.run("view top"));
    // from above: X to the right, Y up the screen, Z towards the person
    assert_eq!(a.view.turn, [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]);
    assert!(a.run("view last"));
    assert_eq!(a.view.turn[2], [0.0, -1.0, 0.0]);
    assert!(a.run("view right"));
    assert_eq!(a.view.turn[2], [1.0, 0.0, 0.0]);
    assert!(a.run("view flip"));
    assert_eq!(a.view.turn[2], [-1.0, 0.0, 0.0]);
    for w in ["back", "left", "bottom", "corner", "fit"] {
        assert!(a.run(&format!("view {w}")), "{w}");
        // a proper turn: rows of length 1, square to each other, right-handed
        let t = a.view.turn;
        let cross = [t[0][1] * t[1][2] - t[0][2] * t[1][1], t[0][2] * t[1][0] - t[0][0] * t[1][2], t[0][0] * t[1][1] - t[0][1] * t[1][0]];
        assert!((0..3).all(|i| (cross[i] - t[2][i]).abs() < 1e-9), "{w}: {t:?}");
    }
    assert!(a.run("view tree off") && a.tree_w() == 0.0);
    assert!(a.run("view tree on") && a.tree_w() > 0.0);
    assert!(!a.run("view sideways"));
    assert!(a.project.recipe().is_empty());
}

#[test]
fn a_missing_icon_falls_back_and_never_costs_a_row() {
    assert_eq!(crate::ribbon_more::icon_or("no.such.picture", "view.fit"), "view.fit");
    assert_eq!(crate::ribbon_more::icon_or("no.such.picture", "no.such.either"), "cube");
    assert_eq!(crate::ribbon_more::icon_or("model.extrude", "cube"), "model.extrude");
    // every row and line of the set has a picture the program knows, and nothing is skipped
    let (rows, look) = crate::ribbon_sets::builtin("direct").unwrap();
    let r = read_with(&text_with(&rows, &look), registry(), &[], SetLook::default(), false, "direct.lua");
    assert!(r.skipped.is_empty() && r.fallback.is_none(), "{}", r.note());
    assert_eq!(r.entries.len(), rows.len());
    for e in &rows {
        assert!(crate::icons::known(&e.icon), "{}: {}", e.label, e.icon);
        assert!(e.menu.iter().all(|m| crate::icons::known(&m.icon)), "{}", e.label);
    }
    // rows whose wanted picture is not drawn yet are there all the same (with a picture of today)
    let tab_rows = |t: &str| rows.iter().filter(|e| e.tab == t).count();
    assert!(tab_rows("Modeling") >= 40 && tab_rows("Structure") >= 30 && tab_rows("View") >= 30);
}

#[test]
fn every_tab_of_both_sets_fits_without_overlaps_at_1600_and_1000() {
    for width in [1600usize, 1000] {
        for addon in ["on", "off"] {
            for set in crate::ribbon_sets::BUILT_IN {
                let mut s = Settings::defaults();
                crate::addons::ADDONS.iter().for_each(|a| s.put_quiet(&crate::addons::key_of(a.name), addon));
                s.put_quiet("view.theme", "light");
                let mut a = App::new(s);
                a.script(&format!("size {width} 900")).unwrap();
                assert!(a.run(&format!("ribbon set {set}")));
                let g = a.ribbon_geo();
                for t in 0..a.ribbon.layout.tabs.len() {
                    a.show_tab(t);
                    let name = a.ribbon.layout.tabs[t].clone();
                    let (b, spans) = a.ribbon_now();
                    for (i, p) in b.iter().enumerate() {
                        for q in &b[i + 1..] {
                            let hit = p.x < q.x + q.w && q.x < p.x + p.w && p.y < q.y + q.h && q.y < p.y + p.h;
                            assert!(!hit, "{set} {width} {addon} / {name}: {} and {}", p.label, q.label);
                        }
                        if p.size == Size::Row {
                            // the label fits in its button
                            let (ix, _, side) = crate::ribbon_layout::icon_box(&p.spot(), p.size, &g, !p.menu.is_empty());
                            let arrow = if p.menu.is_empty() { 0.0 } else { g.arrow_w() };
                            assert!(ix + side + 3.0 + crate::letters::wide(&p.label) <= p.x + p.w - arrow + 0.01, "{set} / {name}: label of {} is cut", p.label);
                        }
                    }
                    // groups do not overlap, a caption fits its group
                    for w in spans.windows(2) {
                        assert!(w[0].to < w[1].from, "{set} / {name}: {} and {}", w[0].name, w[1].name);
                    }
                    // the tabs of the set direct fit into 1600 pixels
                    if width == 1600 && set == "direct" {
                        let end = spans.last().map_or(0.0, |s| s.to);
                        assert!(end <= 1600.0 - 4.0, "{name} is {end} wide");
                    }
                    let _ = a.frame();
                }
            }
        }
    }
}

#[test]
fn ribbon_reset_keeps_the_old_file_and_writes_the_built_in_one() {
    let mut a = app_at(1000);
    a.swin.files = true;
    // a folder of its own: the set file of a test may not touch the others
    let dir = a.folder();
    let path = crate::places::ribbon_set_file(&dir, "direct");
    let had = std::fs::read_to_string(&path).ok();
    let _ = std::fs::create_dir_all(crate::places::ribbons(&dir));
    let (rows, look) = crate::ribbon_sets::builtin("direct").unwrap();
    // an old built-in file nobody changed: replaced silently when the set is shown
    std::fs::write(&path, include_str!("old/direct-044.lua")).unwrap();
    assert!(a.run("ribbon set direct"), "{}", a.note);
    assert_eq!(std::fs::read_to_string(&path).unwrap(), crate::ribbon_builtin::text(&rows, &look));
    assert!(!a.note.contains("newer"), "{}", a.note);
    // a changed one is kept with one line, and reset keeps it as direct.old.lua
    let changed = include_str!("old/direct-044.lua").replacen("label = \"Pull\"", "label = \"Push\"", 1);
    std::fs::write(&path, &changed).unwrap();
    let own = crate::ribbon_addons::file(&dir, "fasteners", "direct");
    let _ = std::fs::remove_file(&own);
    assert!(a.run("ribbon set direct"));
    assert!(a.note.contains("a newer built-in layout of the set direct exists: ribbon reset direct"), "{}", a.note);
    assert!(a.ribbon.entries.iter().any(|e| e.label == "Push"));
    // a file a person changed gets the order of the tabs of now too: the place of a tab of an add-on is in no file
    assert_eq!(a.ribbon.layout.tabs, ["File", "Sheet Metal", "Modeling", "Structure", "Feature", "3D Geometry", "Analysis", "View", "Applications", "Fasteners"]);
    assert!(a.run("ribbon reset direct"), "{}", a.note);
    let old = path.with_file_name("direct.old.lua");
    // (the old button Standard of the tab Modeling went to the file of the fasteners library when
    // the set was shown, beside the rows of its new tab; everything else is as it was)
    let kept = std::fs::read_to_string(&old).unwrap();
    assert!(changed.contains("ui new.standard") && !kept.contains("new.standard") && kept.contains("label = \"Push\""));
    let text = std::fs::read_to_string(&own).unwrap();
    assert!(text.contains("tab = \"Modeling\"") && text.contains("tab = \"Fasteners\"") && !text.contains("new.standard"), "{text}");
    for addon in crate::addons::ADDONS.iter().copied() {
        let _ = std::fs::remove_file(crate::ribbon_addons::file(&dir, addon.name, "direct"));
    }
    assert!(!a.ribbon.entries.iter().any(|e| e.label == "Push"));
    assert!(!crate::ribbon_sets::names(&a).contains(&String::from("direct.old")));
    assert!(!a.run("ribbon reset nothing"));
    assert!(a.project.recipe().is_empty());
    let _ = std::fs::remove_file(&old);
    match had {
        Some(t) => std::fs::write(&path, t).unwrap(),
        None => {
            let _ = std::fs::remove_file(&path);
        }
    }
    assert!(a.run("ribbon set default"));
}
