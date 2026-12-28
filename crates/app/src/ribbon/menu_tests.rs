// tests of the two parameters of a button (show_label, height; the size word of 0.0.43), the
// corner menus (reading, writing, the arrow, the list, a line that runs, a line not built yet),
// and the layout of every tab of every built-in set without overlaps
use super::*;
use crate::settings::Settings;

fn app() -> App {
    let mut a = App::new(Settings::defaults());
    a.script("size 1600 900").unwrap();
    a
}

fn one(text: &str) -> Result<Entry, String> {
    let t = luaml::read(&format!("r = {text}")).unwrap();
    entry_of(t.table("r").unwrap(), registry())
}

#[test]
fn the_size_words_of_before_and_the_two_parameters_are_read_and_the_new_ones_written() {
    let base = "{ tab = \"T\", group = \"G\", label = \"Fuse\", run = \"ui combine.fuse\"";
    let size = |more: &str| one(&format!("{base}{more} }}")).map(|e| e.size);
    assert_eq!(size(""), Ok(Size::Large));
    assert_eq!(size(", size = \"large\""), Ok(Size::Large));
    assert_eq!(size(", size = \"row\""), Ok(Size::Row));
    assert_eq!(size(", size = \"icon\""), Ok(Size::Icon));
    assert_eq!(size(", height = \"third\""), Ok(Size::Row));
    assert_eq!(size(", height = \"third\", show_label = false"), Ok(Size::Icon));
    assert_eq!(size(", height = \"full\", show_label = false"), Ok(Size::Tall));
    assert_eq!(size(", show_label = false"), Ok(Size::Tall));
    // the new words win over the old one
    assert_eq!(size(", size = \"icon\", height = \"full\""), Ok(Size::Tall));
    assert_eq!(size(", size = \"icon\", show_label = true"), Ok(Size::Row));
    assert!(size(", height = \"half\"").is_err());
    assert!(size(", show_label = \"no\"").is_err());
    assert!(size(", size = \"huge\"").is_err());
    // written: the new words only, read again the same
    for s in [Size::Large, Size::Tall, Size::Row, Size::Icon] {
        let e = Entry { size: s, ..one(&format!("{base} }}")).unwrap() };
        let text = row_text(&e);
        assert!(!text.contains("size ="), "{text}");
        assert_eq!(text.contains("height = \"third\""), !s.full());
        assert_eq!(text.contains("show_label = false"), !s.label());
        assert_eq!(one(text.trim_end_matches(',')).unwrap(), e);
    }
}

#[test]
fn a_menu_is_read_written_and_read_again_and_a_bad_line_refuses_the_row() {
    let text = "{ tab = \"T\", group = \"G\", label = \"Pull\", run = \"ui model.extrude\", menu = { { label = \"Cut\", icon = \"model.extrude_cut\", run = \"ui combine.cut\" }, { label = \"Twist\", icon = \"model.extrude_twist\", soon = true } } }";
    let e = one(text).unwrap();
    assert_eq!(e.menu.len(), 2);
    assert_eq!((e.menu[0].label.as_str(), e.menu[0].run.as_str(), e.menu[0].tab.as_str()), ("Cut", "ui combine.cut", "T"));
    assert!(e.menu[1].soon && e.menu[1].run.is_empty() && e.menu[1].tip == "not built yet");
    let again = one(row_text(&e).trim_end_matches(',')).unwrap();
    assert_eq!(again, e);
    assert!(one("{ tab = \"T\", group = \"G\", label = \"P\", run = \"ui model.extrude\", menu = { { label = \"x\" } } }").unwrap_err().contains("menu line 1"));
    assert!(one("{ tab = \"T\", group = \"G\", label = \"P\", run = \"ui model.extrude\", menu = { { label = \"x\", run = \"ui nope.nope\" } } }").is_err());
    assert!(one("{ tab = \"T\", group = \"G\", label = \"P\", run = \"ui model.extrude\", menu = 3 }").is_err());
    // the set direct holds menus and reads back the same from its file
    let (rows, look) = crate::ribbon_sets::builtin("direct").unwrap();
    assert!(rows.iter().filter(|e| !e.menu.is_empty()).count() >= 10);
    let r = read_with(&text_with(&rows, &look), registry(), &rows, look, false, "direct.lua");
    assert!(r.skipped.is_empty(), "{:?}", r.skipped);
    assert_eq!(r.entries, rows);
}

#[test]
fn the_corner_arrow_opens_the_list_a_line_runs_and_a_line_not_built_yet_only_says_so() {
    let mut a = app();
    assert!(a.run("ribbon set direct"));
    a.tab = a.ribbon.layout.tabs.iter().position(|t| t == "Modeling").unwrap();
    let b = a.buttons();
    let pull = b.iter().find(|x| x.label == "Pull").unwrap();
    assert!(!pull.menu.is_empty());
    let g = a.ribbon_geo();
    let (ax, ay, aw, ah) = crate::ribbon_layout::arrow_box(&pull.spot(), pull.size, &g);
    // the arrow is inside the button, at its bottom right; the rest of the button is not the arrow
    assert!(ax > pull.x && ax + aw <= pull.x + pull.w + 0.01 && ay + ah <= pull.y + pull.h + 0.01);
    assert!(a.on_arrow(pull, ax + aw / 2.0, ay + ah / 2.0));
    assert!(!a.on_arrow(pull, pull.x + 4.0, pull.y + 4.0));
    assert!(crate::ribbon_layout::arrow_hit(&pull.spot(), pull.size, &g, ax + 2.0, g.bar - 1.0));
    // a click on the main part runs the button: the extrude tool (nothing to pull: a note)
    let recipe = a.project.recipe().len();
    a.script(&format!("click {} {}", pull.x + 6.0, pull.y + 6.0)).unwrap();
    assert!(a.popup.is_none());
    // a click on the arrow opens the list with the lines and their pictures
    a.script(&format!("click {} {}", ax + aw / 2.0, ay + ah / 2.0)).unwrap();
    let p = a.popup.as_ref().expect("the list is open");
    assert_eq!(p.kind, "ribbon_menu");
    assert_eq!(p.items, pull.menu.iter().map(menu_item).collect::<Vec<_>>());
    assert_eq!(p.icons.len(), p.items.len());
    assert!(p.y >= a.bar_h());
    // a third-height button: the arrow at its right end
    let fuse = b.iter().find(|x| x.label == "Boolean").unwrap();
    let (fx, _, fw, _) = crate::ribbon_layout::arrow_box(&fuse.spot(), fuse.size, &g);
    assert!((fx + fw - (fuse.x + fuse.w)).abs() < 0.01);
    // a line runs: Revolve is the revolve tool (a key, nothing in the log)
    a.popup = None;
    a.ribbon_menu = pull.menu.clone();
    a.popup_do("ribbon_menu", "Turned (revolve)");
    assert_eq!(a.project.recipe().len(), recipe);
    // a line not built yet only says so
    let rect = b.iter().find(|x| x.label == "Rectangle").unwrap();
    let soon = rect.menu.iter().find(|l| l.soon).unwrap().clone();
    a.ribbon_menu = rect.menu.clone();
    a.popup_do("ribbon_menu", &menu_item(&soon));
    assert_eq!(a.note, format!("{}: not built yet", soon.label));
    assert!(!run_line(&mut a, &soon));
    // a line with model commands runs them: Fuse of the Boolean menu with nothing selected is refused by fuse itself
    let fuse_line = fuse.menu.iter().find(|l| l.label == "Cut").unwrap().clone();
    assert_eq!(fuse_line.run, "ui combine.cut");
}

#[test]
fn no_two_buttons_overlap_in_any_tab_of_any_set_and_labels_and_icons_stay_inside() {
    for theme in ["dark", "light"] {
        let mut a = app();
        a.set.put_quiet("view.theme", theme);
        for set in crate::ribbon_sets::BUILT_IN {
            assert!(a.run(&format!("ribbon set {set}")));
            let g = a.ribbon_geo();
            let (top, bottom) = g.area();
            for t in 0..a.ribbon.layout.tabs.len() {
                a.tab = t;
                let b = a.buttons();
                for (i, p) in b.iter().enumerate() {
                    assert!(p.y >= top - 0.01 && p.y + p.h <= bottom + 0.01, "{set}: {}", p.label);
                    let (ix, iy, s) = crate::ribbon_layout::icon_box(&p.spot(), p.size, &g, !p.menu.is_empty());
                    assert!(ix >= p.x && ix + s <= p.x + p.w + 0.01 && iy >= p.y && iy + s <= p.y + p.h + 0.01, "{set}: icon of {}", p.label);
                    if p.size == Size::Large {
                        // the label under the icon, inside the button, above the caption
                        assert!(iy + s <= p.y + p.h - crate::ribbon_layout::LETTER_H + 0.01, "{set}: {}", p.label);
                    }
                    for q in &b[i + 1..] {
                        let hit = p.x < q.x + q.w && q.x < p.x + p.w && p.y < q.y + q.h && q.y < p.y + p.h;
                        assert!(!hit, "{set} / {}: {} and {}", a.ribbon.layout.tabs[t], p.label, q.label);
                    }
                }
                // a picture of every tab: nothing panics
                let _ = a.frame();
            }
        }
    }
}

#[test]
fn icons_take_the_room_of_their_buttons() {
    let mut a = app();
    assert!(a.run("ribbon set direct"));
    let g = a.ribbon_geo();
    // the big icon of a button with a label: the band minus the label and a small padding, up to the setting
    let (top, bottom) = g.area();
    let most = a.set.n("layout.icon_large_most");
    assert_eq!(g.big_icon(true), (bottom - top - crate::ribbon_layout::LETTER_H - 6.0).min(most));
    assert!(g.big_icon(false) >= bottom - top - 4.0);
    assert_eq!(g.small_icon(), (g.row_h() - 2.0).min(a.set.n("layout.icon_small_most")));
    // without the limits they take all the room there is
    a.set.put_quiet("layout.icon_large_most", "200");
    a.set.put_quiet("layout.icon_small_most", "200");
    let g = a.ribbon_geo();
    assert!(g.big_icon(true) >= 48.0 && g.small_icon() == g.row_h() - 2.0, "{}", g.big_icon(true));
}
