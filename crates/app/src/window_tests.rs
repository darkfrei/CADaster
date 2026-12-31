// what a person does at the window, by clicks on buttons and in the view, keys and typed numbers (App::script), compared with the
// same thing made by typed commands: the gaps of the report of 0.0.74 closed in 0.0.77. The buttons are found by their label in
// the ribbon as it is drawn, points by where the view shows them. CADASTER_SHOTS=<folder> writes the pictures of the panels.
use crate::app::{App, Mode, Tool};
use crate::drawing::Value;
use crate::panels;
use crate::project::Kind;
use crate::settings::Settings;
use std::f64::consts::PI;

fn app() -> App {
    let mut a = App::new(Settings::defaults());
    a.script("size 1300 800").unwrap();
    a
}

/// the same by commands alone
fn by_commands(text: &str) -> App {
    let mut a = App::new(Settings::defaults());
    for l in text.split(';').map(str::trim).filter(|l| !l.is_empty()) {
        assert!(a.run(l), "{l}: {}", a.note);
    }
    a
}

fn vols(a: &App) -> Vec<f64> {
    a.project.nodes.iter().filter(|n| matches!(&n.kind, Kind::Part(d) if !d.free)).filter_map(|n| n.kind.part()?.part.as_ref().map(|p| p.volume)).collect()
}

fn vol(a: &App, name: &str) -> f64 {
    let i = a.project.find(name).unwrap();
    a.project.nodes[i].kind.part().unwrap().part.as_ref().unwrap().volume
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-7 * (1.0 + b.abs())
}

fn same(a: &App, b: &App) {
    let (mut v, mut w) = (vols(a), vols(b));
    v.sort_by(f64::total_cmp);
    w.sort_by(f64::total_cmp);
    assert!(v.len() == w.len() && !v.is_empty() && v.iter().zip(&w).all(|(x, y)| near(*x, *y)), "{v:?}\n{w:?}\n{}\n{}", a.project.recipe().join("\n"), a.note);
}

fn go(a: &mut App, script: &str) {
    a.script(script).unwrap();
}

/// a click on a button of the ribbon, in the tab with this name
fn button(a: &mut App, tab: &str, label: &str) {
    let i = a.ribbon.layout.tabs.iter().position(|t| t == tab).unwrap_or_else(|| panic!("no tab {tab}: {:?}", a.ribbon.layout.tabs));
    let s = a.tab_spans()[i];
    go(a, &format!("click {} 10", s.0 + s.1 / 2.0));
    assert_eq!(a.tab_now(), i, "{tab}");
    let b = a.buttons().into_iter().find(|b| b.label == label).unwrap_or_else(|| panic!("no button {label} in {tab}: {:?}", a.buttons().iter().map(|b| b.label.clone()).collect::<Vec<_>>()));
    let (x, y) = (b.x + 6.0, b.y + 6.0);
    assert!(x < a.size.0 as f64, "{label} lies outside of the window");
    go(a, &format!("click {x} {y}"));
}

#[test]
fn every_button_of_the_default_set_fits_the_window_it_opens_with() {
    // the settings open a window of 1200: a button past its edge cannot be clicked
    let mut a = App::new(Settings::defaults());
    let w = a.set.n("window.width");
    go(&mut a, &format!("size {w} 800"));
    for (i, name) in a.ribbon.layout.tabs.clone().iter().enumerate() {
        a.tab = i;
        let last = a.buttons().iter().map(|b| (b.x + b.w, b.label.clone())).fold((0.0, String::new()), |m, b| if b.0 > m.0 { b } else { m });
        println!("{name}: {} ({})", last.0, last.1);
        assert!(last.0 <= w, "{name}: {} ends at {}", last.1, last.0);
        shot(&mut a, &format!("00-tab-{}", name.to_lowercase()));
    }
}

/// a click at a point of the open sketch
fn at(a: &mut App, x: f64, y: f64) {
    let q = a.px([x, y]);
    go(a, &format!("click {} {}", q[0], q[1]));
}

/// a click on a tab of the modes of the open panel
fn tab(a: &mut App, name: &str) {
    let (x, y) = panels::corner(a);
    let names: Vec<&str> = match (a.filling(), a.arraying()) {
        (Some(f), _) => f.tool.modes.iter().map(|m| m.name).collect(),
        (_, Some(_)) => vec!["Line", "Grid", "Around", "Helix", "Along"],
        _ => match a.tool {
            Tool::Line => crate::chain::LINE_WAYS.iter().map(|w| w.name).collect(),
            Tool::Rect => vec!["2 corners", "Center"],
            _ => vec!["Center", "2 points", "3 points"],
        },
    };
    let top = if a.filling().is_some() || a.arraying().is_some() { 30.0 } else { 26.0 };
    let k = names.iter().position(|n| *n == name).unwrap_or_else(|| panic!("no tab {name} in {names:?}"));
    let b = crate::forms::mode_tabs(x, y + top, &names).0[k];
    go(a, &format!("click {} {}", b.0 + b.2 / 2.0, b.1 + 10.0));
}

/// field k of the open form: a click on it, then what is typed
fn fill(a: &mut App, label: &str, text: &str) {
    let k = {
        let f = a.filling().expect("a form is open");
        f.tool.modes[f.mode].fields.iter().position(|d| d.label == label).unwrap_or_else(|| panic!("no field {label}"))
    };
    let b = a.form_box(k);
    go(a, &format!("click {} {}", b.0 + 10.0, b.1 + 10.0));
    if a.popup.is_some() {
        return pick(a, text);
    }
    if a.typing_name() { a.text(text) } else { keys(a, text) }
}

fn seen(a: &App, p: [f64; 3]) -> [f64; 3] {
    a.view.at(&p, a.size.0, a.size.1)
}

/// a click at a point in space
fn click(a: &mut App, p: [f64; 3]) {
    let q = seen(a, p);
    go(a, &format!("click {} {}", q[0], q[1]));
}

/// a typed number or word: key after key
fn keys(a: &mut App, text: &str) {
    for c in text.chars() {
        go(a, &format!("key {c}"));
    }
}

fn number(a: &mut App, text: &str) {
    keys(a, text);
    go(a, "key tab");
}

fn enter(a: &mut App, text: &str) {
    keys(a, text);
    go(a, "key enter");
}

/// a click on the line of the open list menu that fits
fn click_line(a: &mut App, fits: &dyn Fn(&str) -> bool) {
    let boxes = a.menu_boxes();
    let r = boxes.iter().find(|x| fits(&x.0)).unwrap_or_else(|| panic!("no such line: {boxes:?}")).1;
    go(a, &format!("click {} {}", r[0] + 20.0, r[1] + r[3] / 2.0));
}

/// a right click at a point in space or on a row, then the line with this label
fn menu(a: &mut App, line: &str) {
    // (the menu of tools holds these lines under More)
    if let Some((_, r)) = a.tool_boxes().into_iter().find(|x| x.0 == crate::app::right_menu::Button::More) {
        go(a, &format!("click {} {}", r[0] + 20.0, r[1] + 10.0));
    }
    let (on, ..) = a.menu.unwrap_or_else(|| panic!("no menu is open for {line}: {}", a.note));
    // (a step or a way of saving stands in the list its group line opens)
    let named = |l: &str| crate::app::right_menu::context_menu::words(l).0 == line || App::menu_words(l).0 == line;
    let items = a.menu_shown(on);
    if !items.iter().any(|l| named(l)) {
        if let Some(group) = items.iter().find(|g| a.menu_side(on, g).iter().any(|l| named(l))) {
            click_line(a, &|l| l == group);
        }
    }
    click_line(a, &named);
}

fn row_y(a: &App, name: &str) -> f64 {
    let i = a.project.find(name).unwrap();
    a.bar_h() + 8.0 + (a.line_of(i).unwrap() as f64 + 1.5) * a.row_h()
}

fn row(a: &mut App, name: &str, word: &str) {
    let y = row_y(a, name);
    go(a, &format!("{word} 90 {y}"));
}

fn pick(a: &mut App, item: &str) {
    let kind = a.popup.as_ref().unwrap_or_else(|| panic!("no list is open: {}", a.note)).kind;
    let items = a.popup.as_ref().unwrap().items.clone();
    let i = items.iter().find(|i| i.contains(item)).unwrap_or_else(|| panic!("{item} is not in {items:?}")).clone();
    a.popup = None;
    a.popup_do(kind, &i);
}

fn shot(a: &mut App, name: &str) {
    let _ = a.frame();
    if let Ok(dir) = std::env::var("CADASTER_SHOTS") {
        go(a, &format!("shot {dir}/{name}.ppm"));
    }
}

fn good(a: &App) {
    assert!(!a.note.starts_with('!'), "{}\n{}", a.note, a.project.recipe().join("\n"));
}

/// the log alone, run again, gives the same bodies; so does the project file and the full file's own check
fn replays(a: &App) {
    let mut b = App::new(Settings::defaults());
    b.load(&a.project_text()).unwrap();
    same(&b, a);
}

// ---------------------------------------------------------------- 1. typed while drawing

#[test]
fn numbers_typed_while_drawing_make_the_exact_shape() {
    // a rectangle: the first corner by a click and then typed, width and height typed
    let mut a = app();
    button(&mut a, "Sketch", "XY");
    button(&mut a, "Sketch", "Rectangle");
    at(&mut a, 10.0, 10.0);
    go(&mut a, "move 700 420");
    keys(&mut a, "80.5");
    shot(&mut a, "01-rectangle-typed");
    go(&mut a, "key tab");
    number(&mut a, "50");
    number(&mut a, "3.25");
    enter(&mut a, "-4");
    good(&a);
    assert_eq!(a.project.last_step(), "rect from 3.25 -4 to 83.75 46");
    // circles: the diameter alone, and with a typed centre
    button(&mut a, "Sketch", "Circle");
    at(&mut a, 20.0, 20.0);
    enter(&mut a, "8.5");
    good(&a);
    assert_eq!(a.project.last_step(), "circle at 20 20 radius 4.25");
    at(&mut a, 60.0, 20.0);
    number(&mut a, "6");
    number(&mut a, "61.3");
    enter(&mut a, "22.7");
    assert_eq!(a.project.last_step(), "circle at 61.3 22.7 radius 3");
    // nothing was pulled by the numbers (the fault of 0.0.74)
    assert!(vols(&a).is_empty(), "{:?}", a.project.recipe());
    button(&mut a, "Sketch", "Extrude");
    enter(&mut a, "8");
    good(&a);
    same(&a, &by_commands("rect from 3.25 -4 to 83.75 46; circle at 20 20 diameter 8.5; circle at 61.3 22.7 diameter 6; extrude height 8"));
    replays(&a);
}

#[test]
fn a_line_with_typed_lengths_angles_and_points() {
    let mut a = app();
    button(&mut a, "Sketch", "XY");
    button(&mut a, "Sketch", "Line");
    // the first point typed as well: X, Tab, Y, Enter
    number(&mut a, "5");
    enter(&mut a, "2.5");
    assert_eq!(a.pending, [[5.0, 2.5]]);
    // a length in the direction of the mouse (it snaps to level)
    let q = a.px([40.0, 2.5]);
    go(&mut a, &format!("move {} {}", q[0], q[1]));
    enter(&mut a, "30");
    // a length and an angle
    keys(&mut a, "20");
    go(&mut a, "key tab");
    enter(&mut a, "90");
    shot(&mut a, "01-line-typed");
    assert_eq!(a.pending, [[5.0, 2.5], [35.0, 2.5], [35.0, 22.5]]);
    // the fields of a line: length, angle, the way from the start in X and in Y, the place in the sketch (X, Y: one row on top)
    assert_eq!(a.draw_fields(), [Value::Length, Value::Angle, Value::Dx, Value::Dy, Value::X, Value::Y]);
    // Tab past length and angle: the way from the point before (35 22.5), so -30 and -10 lead to 5 12.5
    go(&mut a, "key tab; key tab");
    number(&mut a, "-30");
    enter(&mut a, "-10");
    assert_eq!(a.pending.last(), Some(&[5.0, 12.5]));
    // a place in X with a way in Y: each direction comes from what was typed for it (X 20; 7.5 up from 12.5)
    go(&mut a, "key tab; key tab; key tab; key tab");
    number(&mut a, "20");
    go(&mut a, "key tab; key tab; key tab; key tab");
    enter(&mut a, "7.5");
    assert_eq!(a.pending.last(), Some(&[20.0, 20.0]));
    go(&mut a, "key back");
    assert_eq!(a.pending.len(), 4);
    // four Tabs: the place itself. Backspace takes a point back, the key Close closes the outline
    go(&mut a, "key tab; key tab; key tab; key tab");
    number(&mut a, "1");
    enter(&mut a, "1");
    assert_eq!(a.pending.last(), Some(&[1.0, 1.0]));
    go(&mut a, "key back");
    assert_eq!(a.pending.len(), 4);
    go(&mut a, "key u+e0d9");
    good(&a);
    assert_eq!(a.project.last_step(), "poly points 5 2.5 35 2.5 35 22.5 5 12.5");
    // a typed length and a click: the click gives the direction
    let mut a = app();
    go(&mut a, "key l");
    at(&mut a, 0.0, 0.0);
    keys(&mut a, "12.5");
    at(&mut a, 40.0, 0.0);
    assert_eq!(a.pending, [[0.0, 0.0], [12.5, 0.0]]);
    // an angle from the line before (setting)
    a.set.put_quiet("sketch.typed_angle", "last");
    number(&mut a, "10");
    enter(&mut a, "90");
    enter(&mut a, "10");
    number(&mut a, "");
    assert_eq!(a.pending[2], [12.5, 10.0]);
    // Esc with nothing typed ends the chain open, as before
    go(&mut a, "key esc");
    assert!(a.project.last_step().starts_with("chain points 0 0 12.5 0 12.5 10"), "{:?} {}", a.project.recipe(), a.note);
}

#[test]
fn a_polygon_with_typed_numbers_and_wrong_ones() {
    let mut a = app();
    go(&mut a, "key y");
    at(&mut a, 10.0, 0.0);
    enter(&mut a, "30");
    // across alone: as before 0.0.77
    assert_eq!(a.project.last_step(), "ngon at 10 0 sides 6 across 30 turn 30");
    at(&mut a, 60.0, 0.0);
    number(&mut a, "20");
    number(&mut a, "0");
    shot(&mut a, "01-polygon-typed");
    enter(&mut a, "8");
    assert_eq!(a.project.last_step(), "ngon at 60 0 sides 8 across 20 turn 0");
    // a size of 0, too few sides: said, nothing is drawn, the shape waits
    let n = a.project.recipe().len();
    go(&mut a, "key c");
    at(&mut a, 0.0, 50.0);
    enter(&mut a, "0");
    assert!(a.note.starts_with("! Diameter"), "{}", a.note);
    assert!(a.project.recipe().len() == n && a.pending.len() == 1);
    // a radius (setting)
    a.set.put_quiet("sketch.circle_typed", "radius");
    enter(&mut a, "7");
    assert_eq!(a.project.last_step(), "circle at 0 50 radius 7");
    // a rectangle without a height, the mouse on the first corner: said
    go(&mut a, "key r");
    at(&mut a, 0.0, 0.0);
    enter(&mut a, "10");
    assert!(a.note.contains("height is missing"), "{}", a.note);
    // a number and Enter with nothing begun pulls nothing; with Extrude on it does
    let mut b = app();
    go(&mut b, "rect from 0 0 to 10 10; key r; key 5; key enter");
    assert!(vols(&b).is_empty() && b.note.contains("press Extrude first"), "{}", b.note);
    go(&mut b, "key e; key 5; key enter");
    assert!(near(vols(&b)[0], 500.0), "{}", b.note);
}

// ---------------------------------------------------------------- 2. holes

fn plate() -> App {
    let mut a = app();
    go(&mut a, "rect from 0 0 to 80 50; extrude height 8; key esc; view corner; view fit");
    a
}

/// the panel field with this label takes the typing after a click on it
fn field(a: &mut App, label: &str, text: &str) {
    for _ in 0..12 {
        if a.hole_now() == label {
            break;
        }
        go(a, "key tab");
    }
    assert_eq!(a.hole_now(), label);
    keys(a, text);
}

#[test]
fn a_hole_by_a_click_and_typed_distances() {
    for (mouth, words, fields) in [
        ("Plain", "", vec![]),
        ("Countersink", " countersink_diameter 12.4 countersink_angle 90", vec![("Sink diameter", "12.4"), ("Sink angle", "90")]),
        ("Counterbore", " counterbore_diameter 11 counterbore_depth 4.5", vec![("Bore diameter", "11"), ("Bore depth", "4.5")]),
        ("Round", " mouth fillet 1.5", vec![("Mouth radius", "1.5")]),
        ("Chamfer", " mouth chamfer 1.25", vec![("Mouth chamfer", "1.25")]),
    ] {
        let mut a = plate();
        button(&mut a, "Model", "Hole");
        assert_eq!(panels::now(&a).unwrap().name, "hole", "{}", a.note);
        click(&mut a, [11.0, 13.0, 8.0]);
        good(&a);
        let (x, y) = a.hole_box(mouth);
        go(&mut a, &format!("click {x} {y}"));
        assert_eq!(a.hole_mouth(), mouth);
        field(&mut a, "Diameter", "6.6");
        for (f, v) in fields {
            field(&mut a, f, v);
        }
        // the two nearest edges: the short one at x = 0 and the long one at y = 0
        field(&mut a, "From edge 1", "10");
        field(&mut a, "From edge 2", "12.5");
        shot(&mut a, &format!("02-hole-{}", mouth.to_lowercase()));
        go(&mut a, "key enter");
        good(&a);
        assert!(panels::now(&a).is_none());
        let line = a.project.last_step().to_string();
        assert!(line.starts_with("negative hole name \"Hole D6,6.1\" exact_name diameter 6.6 through"), "{line}");
        let b = by_commands(&format!("rect from 0 0 to 80 50; extrude height 8; negative hole diameter 6.6 through{words} at 10 12.5 8 normal 0 0 1 of Part.1"));
        same(&a, &b);
        // the volume by hand
        let r = 3.3f64;
        let cone = |s: f64, big: f64| PI * s / 3.0 * (big * big + big * r + r * r) - PI * r * r * s;
        let extra = match mouth {
            "Countersink" => cone(6.2 - r, 6.2),
            "Counterbore" => PI * (5.5 * 5.5 - r * r) * 4.5,
            "Round" => {
                let s = 1.5f64;
                // the corner between a square and a quarter circle, turned around the axis (Pappus)
                let (square, quarter) = (s * s, PI * s * s / 4.0);
                2.0 * PI * (square * (r + s / 2.0) - quarter * (r + s - 4.0 * s / (3.0 * PI)))
            }
            "Chamfer" => cone(1.25, r + 1.25),
            _ => 0.0,
        };
        let want = 32000.0 - PI * r * r * 8.0 - extra;
        assert!((vol(&a, "Part.1") - want).abs() < 1e-4, "{mouth}: {} != {want}", vol(&a, "Part.1"));
        replays(&a);
    }
}

#[test]
fn a_blind_hole_from_the_menu_of_a_face_and_a_hole_in_the_middle_of_a_round_one() {
    let mut a = plate();
    let q = seen(&a, [40.0, 25.0, 8.0]);
    go(&mut a, &format!("rclick {} {}", q[0], q[1]));
    menu(&mut a, "Hole");
    good(&a);
    let (x, y) = a.hole_box("Through");
    go(&mut a, &format!("click {x} {y}"));
    field(&mut a, "Diameter", "10");
    field(&mut a, "Depth", "5");
    go(&mut a, "key enter");
    good(&a);
    assert!(near(vol(&a, "Part.1"), 32000.0 - PI * 25.0 * 5.0), "{}", a.note);
    // a disc has no straight edges: a click near its middle goes into it
    let mut a = app();
    go(&mut a, "circle at 5 5 radius 20; extrude height 10; key esc; view corner; view fit");
    button(&mut a, "Model", "Hole");
    click(&mut a, [5.2, 5.1, 10.0]);
    field(&mut a, "Diameter", "8");
    go(&mut a, "key enter");
    good(&a);
    assert!((vol(&a, "Part.1") - PI * (400.0 - 16.0) * 10.0).abs() < 1e-4, "{} {}", a.note, a.project.recipe().join("\n"));
    // nothing chosen: said, the panel stays
    button(&mut a, "Model", "Hole");
    go(&mut a, "key enter");
    assert!(a.note.contains("click its place") && a.holing().is_some(), "{}", a.note);
    // a round face is refused in words
    click(&mut a, [5.0 + 20.0 * 0.6, 5.0 - 20.0 * 0.8, 5.0]);
    assert!(a.note.contains("round"), "{}", a.note);
}

#[test]
fn a_hole_the_part_carries_into_others() {
    let mut a = app();
    go(&mut a, "part name Pin; circle at 0 0 radius 3; extrude height 20; view corner; view fit");
    button(&mut a, "Model", "Hole");
    let (x, y) = a.hole_box("Into others");
    go(&mut a, &format!("click {x} {y}"));
    field(&mut a, "Diameter", "6.4");
    field(&mut a, "From", "-1");
    field(&mut a, "To", "21");
    shot(&mut a, "02-hole-into-others");
    go(&mut a, "key enter");
    good(&a);
    assert_eq!(a.project.last_step(), "hole diameter 6.4 from -1 to 21");
    button(&mut a, "Model", "Hole");
    let (x, y) = a.hole_box("Into others");
    go(&mut a, &format!("click {x} {y}"));
    let (x, y) = a.hole_box("No hole any more");
    go(&mut a, &format!("click {x} {y}"));
    assert_eq!(a.project.last_step(), "hole off");
}

#[test]
fn a_cut_right_through_from_the_panel_extrude() {
    // typed: exactly as deep as the plate, then deeper than it
    for depth in ["8", "20"] {
        let mut a = plate();
        // (Fit fills 0.8 of the work area: this test clicks beside or round the body, so it asks for less)
        go(&mut a, "set view.fit_fill 0.5; view fit");
        click(&mut a, [40.0, 25.0, 8.0]);
        let q = seen(&a, [40.0, 25.0, 8.0]);
        go(&mut a, &format!("rclick {} {}", q[0], q[1]));
        menu(&mut a, "Cut");
        go(&mut a, "key c; view top");
        at(&mut a, 20.0, 20.0);
        enter(&mut a, "10");
        go(&mut a, "key r");
        at(&mut a, 50.0, 10.0);
        number(&mut a, "12");
        enter(&mut a, "20");
        button(&mut a, "Model", "Extrude");
        enter(&mut a, &format!("-{depth}"));
        good(&a);
        assert!((vol(&a, "Part.1") - (32000.0 - 25.0 * PI * 8.0 - 240.0 * 8.0)).abs() < 1e-6, "{depth}: {} {}", vol(&a, "Part.1"), a.note);
        assert_eq!(a.project.last_step(), &format!("extrude height {depth} cut"));
        replays(&a);
    }
    // the button Through
    let mut a = plate();
    go(&mut a, "sketch cut on 1; circle at 20 20 radius 5");
    button(&mut a, "Model", "Extrude");
    let b = a.pull_boxes().into_iter().find(|b| b.4 == "through").unwrap();
    go(&mut a, &format!("click {} {}", b.0 + 10.0, b.1 + 10.0));
    good(&a);
    shot(&mut a, "02-extrude-through");
    go(&mut a, "key enter");
    good(&a);
    assert!((vol(&a, "Part.1") - (32000.0 - 200.0 * PI)).abs() < 1e-6, "{}", a.note);
    // exactly as deep as was said: material from 0 to 8, a gap from 8 to 12, material from 12 to 30. A cut of 18 from the top ends
    // in the gap, one of 25 goes 3 into what lies under it, one of 40 through all of it
    for (depth, gone) in [(18.0, 18.0), (20.0, 18.0), (25.0, 21.0), (30.0, 26.0), (40.0, 26.0)] {
        let mut b = app();
        go(&mut b, "part name Fork; sketch xz; poly points 0 0 40 0 40 30 0 30 0 12 30 12 30 8 0 8; extrude height 60; key esc; view corner; view fit");
        // the top of the fork as it stands in space, and a sketch on it
        let p = b.part_doc().part.as_ref().unwrap();
        let (lo, hi) = p.points.iter().fold(([f64::MAX; 3], [f64::MIN; 3]), |m, q| ([0, 1, 2].map(|k| m.0[k].min(q[k])), [0, 1, 2].map(|k| m.1[k].max(q[k]))));
        assert!(near(hi[2] - lo[2], 30.0), "{lo:?} {hi:?}");
        let (y, z) = ((lo[1] + hi[1]) / 2.0, hi[2]);
        go(&mut b, &format!("sketch cut origin 15 {y} {z} normal 0 0 1; circle at 0 0 radius 5; extrude height {depth} cut"));
        let whole = 60.0 * (1200.0 - 120.0);
        good(&b);
        assert!((whole - vol(&b, "Fork") - gone * 25.0 * PI).abs() < 1e-5, "{depth}: {} {}", vol(&b, "Fork"), b.note);
    }
    // the same with the gap across the pull of the part itself: a plate with a pocket from below under one half of the cut
    let mut c = app();
    go(&mut c, "rect from 0 0 to 40 40; extrude height 20; sketch cut on 1 face bottom; rect from 5 -5 to 20 -35; extrude height 12 cut; sketch cut on 1 face top; rect from 10 10 to 30 30; extrude height 8 cut");
    // (8 deep: through on the left, into the material on the right)
    let whole = 32000.0 - 450.0 * 12.0;
    println!("half through: {} {}", vol(&c, "Part.1"), c.note);
    assert!(near(vol(&c, "Part.1"), whole - 400.0 * 8.0) || (c.note.starts_with('!') && near(vol(&c, "Part.1"), whole)), "{} {}", vol(&c, "Part.1"), c.note);
}

// ---------------------------------------------------------------- 3. arrays and negative bodies

fn plate_and_pin() -> App {
    let mut a = app();
    go(&mut a, "part name Plate; rect from 0 0 to 100 80; extrude height 10; sketch xy; circle at 10 10 radius 4; extrude height 14; rename row Part.1 to Pin; place row Pin dz -2; view corner; view fit; key esc; key esc");
    a
}

#[test]
fn a_negative_body_and_its_array_from_the_default_ribbon() {
    let mut a = plate_and_pin();
    assert_eq!(a.set.s("view.ribbon"), "default");
    row(&mut a, "Pin", "rclick");
    shot(&mut a, "03-row-menu");
    menu(&mut a, "Make negative of ..");
    good(&a);
    let one = 80000.0 - PI * 160.0;
    assert!(near(vol(&a, "Plate"), one), "{}", a.note);
    // the button Array of the tab Structure: a grid
    row(&mut a, "Pin", "click");
    button(&mut a, "Structure", "Array");
    tab(&mut a, "Grid");
    for v in ["4", "20", "0", "0", "3", "0", "20", "0"] {
        number(&mut a, v);
    }
    shot(&mut a, "03-array-grid");
    go(&mut a, "key enter");
    good(&a);
    assert!((vol(&a, "Plate") - (80000.0 - 12.0 * PI * 160.0)).abs() < 1e-6, "{}", a.note);
    let b = by_commands("part name Plate; rect from 0 0 to 100 80; extrude height 10; sketch xy; circle at 10 10 radius 4; extrude height 14; rename row Part.1 to Pin; place row Pin dz -2; negative row Pin of Plate; array row Pin line dx 20 count 4 line2 dy 20 count2 3");
    same(&a, &b);
    replays(&a);
    // it ends again, by its menu
    row(&mut a, "Array.1", "rclick");
    menu(&mut a, "End negative");
    good(&a);
    assert!(near(vol(&a, "Plate"), 80000.0), "{}", a.note);
}

#[test]
fn an_array_along_a_clicked_edge_and_an_array_of_an_array() {
    let mut a = app();
    go(&mut a, "part name Plate; rect from 0 0 to 100 80; extrude height 10; sketch xy; circle at 0 0 radius 2; extrude height 4; rename row Part.1 to Peg; view corner; view fit; key esc; key esc");
    row(&mut a, "Peg", "click");
    button(&mut a, "Structure", "Array");
    tab(&mut a, "Along");
    assert_eq!(a.arraying().unwrap().kind, 3);
    go(&mut a, "key enter");
    assert!(a.note.contains("click the edge"), "{}", a.note);
    // the edge at the front of the top
    click(&mut a, [70.0, 0.0, 10.0]);
    good(&a);
    let edge = a.arraying().unwrap().edge.clone().unwrap();
    assert_eq!(edge.0, "Plate.1");
    keys(&mut a, "5");
    go(&mut a, "key tab");
    number(&mut a, "0.1");
    number(&mut a, "0.9");
    shot(&mut a, "03-array-along");
    go(&mut a, "key enter");
    good(&a);
    let b = by_commands(&format!("part name Plate; rect from 0 0 to 100 80; extrude height 10; sketch xy; circle at 0 0 radius 2; extrude height 4; rename row Part.1 to Peg; array row Peg along edge {} of Plate count 5 from 0.1 to 0.9", edge.1));
    let places = |a: &App| (0..a.project.nodes.len()).filter(|i| matches!(a.project.nodes[*i].kind, Kind::Instance(_))).map(|i| a.project.pose_of(i).1).collect::<Vec<_>>();
    assert_eq!(places(&a).len(), 4);
    assert!(places(&a).iter().zip(places(&b)).all(|(p, q)| (0..3).all(|k| near(p[k], q[k]))));
    // the first one stands on that edge
    assert!(places(&a).iter().all(|p| near(p[1], 0.0) && near(p[2], 10.0)), "{:?}", places(&a));
    // all of it once more: an array of the array
    let mut c = plate_and_pin();
    go(&mut c, "array row Pin line dx 20 count 4");
    let n = c.project.nodes.len();
    row(&mut c, "Array.1", "rclick");
    menu(&mut c, "Array again");
    tab(&mut c, "Line");
    for v in ["3", "0", "20"] {
        number(&mut c, v);
    }
    go(&mut c, "key enter");
    good(&c);
    assert!(c.project.nodes.len() > n + 2, "{}", c.project.list());
    assert!(c.project.recipe().last().unwrap().starts_with("array row \"Array.1\" line"), "{:?}", c.project.recipe().last());
}

#[test]
fn the_button_negative_with_two_selected_and_with_a_list() {
    let mut a = plate_and_pin();
    row(&mut a, "Plate", "click");
    go(&mut a, "shift on");
    row(&mut a, "Pin", "click");
    go(&mut a, "shift off");
    button(&mut a, "Structure", "Negative");
    good(&a);
    assert!(near(vol(&a, "Plate"), 80000.0 - PI * 160.0), "{}", a.note);
    // three parts: a list asks which one
    let mut a = plate_and_pin();
    go(&mut a, "sketch xy; rect from 0 0 to 5 5; extrude height 3; key esc; key esc");
    row(&mut a, "Pin", "click");
    button(&mut a, "Structure", "Negative");
    pick(&mut a, "Plate");
    good(&a);
    assert!(near(vol(&a, "Plate"), 80000.0 - PI * 160.0), "{}", a.note);
    // (it is still the selected row)
    button(&mut a, "Structure", "End negative");
    good(&a);
    assert!(near(vol(&a, "Plate"), 80000.0));
}

// ---------------------------------------------------------------- 4. STL

/// the box and the number of triangles of a binary STL
fn stl_box(path: &std::path::Path) -> ([f64; 3], usize) {
    let b = std::fs::read(path).unwrap();
    let n = u32::from_le_bytes(b[80..84].try_into().unwrap()) as usize;
    assert_eq!(b.len(), 84 + 50 * n);
    let (mut lo, mut hi) = ([f64::MAX; 3], [f64::MIN; 3]);
    for t in 0..n {
        for p in 0..3 {
            for k in 0..3 {
                let o = 84 + 50 * t + 12 + 12 * p + 4 * k;
                let v = f32::from_le_bytes(b[o..o + 4].try_into().unwrap()) as f64;
                (lo[k], hi[k]) = (lo[k].min(v), hi[k].max(v));
            }
        }
    }
    ([0, 1, 2].map(|k| ((hi[k] - lo[k]) * 1000.0).round() / 1000.0), n)
}

#[test]
fn stl_of_a_turned_part_and_of_everything() {
    let dir = std::env::temp_dir().join(format!("cadaster-window-stl-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let mut a = app();
    go(&mut a, "rect from 0 0 to 40 20; extrude height 10; turn row Part.1 axis x angle 90; view corner; view fit; key esc; key esc");
    row(&mut a, "Part.1", "click");
    let f = dir.join("a.stl");
    let f = f.as_path();
    let file = |p: &std::path::Path| format!("\"{}\"", p.display());
    // the default: its own coordinates, and the answer says so
    assert!(a.run_typed(&format!("stl file {}", file(f))), "{}", a.note);
    assert_eq!(stl_box(f).0, [40.0, 20.0, 10.0]);
    assert!(a.note.contains("own coordinates") && a.note.contains("stl.pose"), "{}", a.note);
    // the word for one file
    assert!(a.run_typed(&format!("stl file {} pose project", file(f))), "{}", a.note);
    assert_eq!(stl_box(f).0, [40.0, 10.0, 20.0]);
    assert!(a.note.contains("as it stands in the project"), "{}", a.note);
    assert!(!a.run_typed(&format!("stl file {} pose sideways", file(f))) && a.note.contains("pose is own"), "{}", a.note);
    // the button of the tab Print switches the setting; it is lit then
    button(&mut a, "Print", "As placed");
    good(&a);
    assert!(a.stl_placed() && a.buttons().iter().any(|b| b.label == "As placed" && b.on), "{}", a.note);
    shot(&mut a, "04-print-tab");
    assert!(a.run_typed(&format!("stl file {}", file(f))));
    assert_eq!(stl_box(f).0, [40.0, 10.0, 20.0]);
    button(&mut a, "Print", "As placed");
    assert!(!a.stl_placed());
    // the word in a script
    go(&mut a, &format!("stl file {} pose project", file(f)));
    assert_eq!(stl_box(f).0, [40.0, 10.0, 20.0]);
    // everything: the button (its file lies in the folder exports beside the program) and the word give the same triangles
    go(&mut a, "sketch xy; rect from 100 0 to 110 10; extrude height 5; key esc; key esc");
    button(&mut a, "Print", "All as STL");
    good(&a);
    let made = crate::places::export_file(&a.folder(), "Project.stl");
    let all = dir.join("all.stl");
    assert!(a.run_typed(&format!("stlall file {}", file(&all))), "{}", a.note);
    assert_eq!(stl_box(&made), stl_box(&all));
    // (flat faces have some points inside; with stl.mesh faces it would be 24 triangles)
    let (size, count) = stl_box(&all);
    assert!(size == [110.0, 20.0, 20.0] && (24..2000).contains(&count), "{size:?} {count}");
    let _ = std::fs::remove_file(&made);
    // the menus have both ways
    row(&mut a, "Part.1", "rclick");
    menu(&mut a, "STL as it stands");
    good(&a);
    let made = crate::places::export_file(&a.folder(), "Part_1.stl");
    assert_eq!(stl_box(&made).0, [40.0, 10.0, 20.0], "{}", a.note);
    let _ = std::fs::remove_file(&made);
    let _ = std::fs::remove_dir_all(&dir);
}

// ---------------------------------------------------------------- 5. revolve

#[test]
fn revolve_of_a_chosen_outline() {
    // three touching rectangles: the shaft of the report; each alone, then the region of one
    let mut a = app();
    go(&mut a, "rect from 10 0 to 20 10; rect from 30 0 to 40 10");
    button(&mut a, "Model", "Revolve");
    assert!(a.pull().is_some() && a.note.contains("ONE outline"), "{}", a.note);
    shot(&mut a, "05-revolve-choose");
    // by the list of the panel: the second outline
    let rows = a.take_rows().len();
    assert_eq!(rows, 4);
    let y = a.bar_h() + 10.0 + a.pull_tall() + a.lean_tall() + 38.0 + 30.0;
    let x = a.size.0 as f64 - 262.0 + 16.0;
    go(&mut a, &format!("click {x} {y}"));
    good(&a);
    go(&mut a, "key enter");
    good(&a);
    assert!((vols(&a)[0] - PI * (1600.0 - 900.0) * 10.0).abs() < 1e-6, "{} {:?}", a.note, a.project.recipe());
    replays(&a);
    // by a click into the sketch
    let mut a = app();
    go(&mut a, "rect from 10 0 to 20 10; rect from 30 0 to 40 10; view front; view fit");
    let f = a.sketch_frame();
    a.view.look_at(&f);
    button(&mut a, "Model", "Revolve");
    let q = a.px([12.0, 4.0]);
    go(&mut a, &format!("click {} {}; key enter", q[0], q[1]));
    good(&a);
    assert!((vols(&a)[0] - PI * 300.0 * 10.0).abs() < 1e-6, "{} {:?}", a.note, a.project.recipe());
}

#[test]
fn revolve_cuts_into_a_part_and_adds_to_one() {
    // a shaft D40 x 60 (axis y of the sketch), a groove of 4 x 3 mm and a collar
    let shaft = "part name Shaft; rect from 0 0 to 20 60; revolve; sketch xy";
    for (op, sketch, want) in [
        ("cut", "rect from 17 20 to 25 24", PI * 400.0 * 60.0 - PI * (400.0 - 289.0) * 4.0),
        ("add", "rect from 15 20 to 25 24", PI * 400.0 * 60.0 + PI * (625.0 - 400.0) * 4.0),
        // a groove with a round bottom
        ("cut", "circle at 20 30 radius 2", f64::NAN),
    ] {
        let mut a = app();
        go(&mut a, &format!("{shaft}; {sketch}"));
        button(&mut a, "Model", "Revolve");
        good(&a);
        let b = a.pull_boxes().into_iter().find(|b| b.4 == op).unwrap();
        go(&mut a, &format!("click {} {}", b.0 + 10.0, b.1 + 10.0));
        good(&a);
        shot(&mut a, &format!("05-revolve-{op}{}", if want.is_nan() { "-round" } else { "" }));
        go(&mut a, "key enter");
        good(&a);
        assert_eq!(a.project.last_step(), &format!("revolve {op}"));
        assert_eq!(vols(&a).len(), 1, "no part more: {:?}", vols(&a));
        let v = vol(&a, "Shaft");
        match want.is_nan() {
            false => assert!((v - want).abs() < 1e-6, "{op}: {v} != {want}"),
            // half a ring less: Pappus with the half of the circle inside of the shaft
            true => {
                let half = 2.0 * PI * 2.0;
                let gone = half * (20.0 - 8.0 / (3.0 * PI)) * PI;
                assert!((PI * 24000.0 - v - gone).abs() < 1e-3, "{v}: {} != {gone}", PI * 24000.0 - v);
            }
        }
        same(&a, &by_commands(&format!("{shaft}; {sketch}; revolve {op}")));
        replays(&a);
        // Undo takes it back whole, and the same step can be changed through its panel
        let mut c = a;
        go(&mut c, "undo");
        assert!((vol(&c, "Shaft") - PI * 24000.0).abs() < 1e-6);
    }
}

#[test]
fn revolve_into_a_block_and_what_is_refused() {
    // a dish turned into the top of a block: the sketch stands on a plane of its own through the axis
    let mut a = app();
    go(&mut a, "part name Block; rect from -30 -30 to 30 30; extrude height 20; sketch xz; rect from 0 15 to 10 25");
    let f = a.sketch_frame();
    // (up in the sketch is up in space, whichever way XZ lies)
    let up = f.v[2];
    assert!(up.abs() > 0.99, "{:?}", f.v);
    if up < 0.0 {
        go(&mut a, "clear; rect from 0 -15 to 10 -25");
    }
    go(&mut a, "revolve cut");
    good(&a);
    assert!((vol(&a, "Block") - (72000.0 - PI * 100.0 * 5.0)).abs() < 1e-6, "{} {}", vol(&a, "Block"), a.note);
    replays(&a);
    // later steps go on: a hole through it from the panel Hole
    let n = a.project.recipe().len();
    for (line, why) in [("revolve cut", "nothing"), ("revolve add cut", "together")] {
        go(&mut a, &format!("{line}"));
        assert!(a.note.starts_with('!') && a.project.recipe().len() == n, "{line}: {} {why}", a.note);
    }
    // no part to cut
    let mut b = app();
    go(&mut b, "rect from 5 0 to 10 10; revolve cut");
    assert!(b.note.contains("no part with a body is active"), "{}", b.note);
    // two outlines at once
    let mut c = app();
    go(&mut c, "part name A; circle at 0 0 radius 20; extrude height 20; sketch xz; rect from 15 2 to 25 5; rect from 15 8 to 25 10; revolve cut");
    assert!(c.note.starts_with('!'), "{}", c.note);
}

// ---------------------------------------------------------------- 6. the print check

#[test]
fn the_lean_colours_go_on_and_off_and_the_up_axis_is_a_button() {
    let mut a = app();
    go(&mut a, "rect from 0 0 to 40 40; extrude height 20 angle 30; view corner; view fit");
    let plain = a.frame();
    button(&mut a, "Print", "Lean");
    good(&a);
    assert!(a.buttons().iter().any(|b| b.label == "Lean" && b.on));
    shot(&mut a, "06-lean-colours");
    let _ = plain;
    assert!(crate::addons::vase::tint_of(&a, a.project.part, 1.0).is_some());
    button(&mut a, "Print", "Lean deg");
    good(&a);
    assert!(a.note.contains("inwards 30"), "{}", a.note);
    button(&mut a, "Print", "Lean");
    assert!(crate::addons::vase::tint_of(&a, a.project.part, 1.0).is_none());
    let was = a.project.up;
    button(&mut a, "Print", "Z is up");
    good(&a);
    assert!(a.project.up != was && a.project.last_step().starts_with("up axis"), "{}", a.note);
    button(&mut a, "Print", "Z is up");
    assert_eq!(a.project.up, was);
}

// ---------------------------------------------------------------- 7. marks, fix, join, measure, files

#[test]
fn marks_fix_and_join_by_clicks() {
    let mut a = app();
    button(&mut a, "Structure", "Part");
    go(&mut a, "rect from 0 0 to 60 40");
    button(&mut a, "Sketch", "Mark");
    at(&mut a, 15.0, 20.0);
    good(&a);
    assert_eq!(a.project.last_step(), "mark name M1 at 15 20");
    shot(&mut a, "07-mark");
    go(&mut a, "extrude height 10; part name Cover; rect from 0 0 to 60 40; ui sketch.mark");
    at(&mut a, 45.0, 20.0);
    go(&mut a, "extrude height 5; fasteners.bolt size M8 length 30; view corner; view fit; key esc; key esc");
    row(&mut a, "Bolt M8x30.1", "rclick");
    menu(&mut a, "Fix on a mark ...");
    shot(&mut a, "07-fix-list");
    pick(&mut a, "Part.1: M1");
    good(&a);
    row(&mut a, "Cover", "click");
    button(&mut a, "Structure", "Join");
    pick(&mut a, "Part.1: M1");
    good(&a);
    let b = by_commands("part; rect from 0 0 to 60 40; mark name M1 at 15 20; extrude height 10; part name Cover; rect from 0 0 to 60 40; mark name M1 at 45 20; extrude height 5; fasteners.bolt size M8 length 30; fix row \"Bolt M8x30.1\" on Part.1 mark M1; join row Cover mark M1 to Part.1 to_mark M1");
    for n in ["Bolt M8x30.1", "Cover"] {
        let pose = |a: &App| a.project.pose_of(a.project.find(n).unwrap());
        assert_eq!(pose(&a), pose(&b), "{n}");
    }
    same(&a, &b);
    row(&mut a, "Cover", "rclick");
    menu(&mut a, "Join off");
    good(&a);
    row(&mut a, "Bolt M8x30.1", "click");
    button(&mut a, "Structure", "Fix");
    assert!(a.project.last_step().ends_with("off"), "{:?}", a.project.recipe().last());
}

#[test]
fn a_full_file_from_the_menu_of_save_as() {
    let mut a = app();
    go(&mut a, "rect from 0 0 to 10 10; extrude height 5");
    go(&mut a, "ui file.save_full");
    go(&mut a, "type window-test-full");
    shot(&mut a, "07-save-full");
    go(&mut a, "key enter");
    good(&a);
    let f = crate::places::named(&a.folder(), "projects").join("window-test-full.cdg");
    assert!(f.exists(), "{}", a.note);
    let mut b = app();
    b.open_any(&f);
    same(&b, &a);
    let _ = std::fs::remove_file(&f);
}

// ---------------------------------------------------------------- 8. the two faults

#[test]
fn a_ribbon_button_keeps_its_answer_and_the_picked_face() {
    let mut a = plate();
    // (out of the sketch the typed lines left open: in an open sketch a click inside a region picks the region)
    go(&mut a, "key tab");
    click(&mut a, [40.0, 25.0, 8.0]);
    assert!(a.face.is_some() && a.mode == Mode::Model);
    button(&mut a, "Model", "Section");
    assert!(a.note.contains("section") && a.face.is_some(), "{}", a.note);
    // a refusal is read: Flat on a part that is no sheet
    let mut a = plate();
    click(&mut a, [40.0, 25.0, 8.0]);
    button(&mut a, "Sheet", "Flat");
    assert!(a.note.starts_with('!'), "{}", a.note);
}

#[test]
fn a_helix_by_its_first_press_and_by_typed_numbers() {
    let outline = "poly points 5 0 7 0 7 2 5 2";
    let mut a = app();
    go(&mut a, outline);
    button(&mut a, "Model", "Revolve");
    let b = a.pull_boxes().into_iter().find(|b| b.4 == "pplus").unwrap();
    go(&mut a, &format!("click {} {}", b.0 + 10.0, b.1 + 10.0));
    good(&a);
    assert_eq!(a.pull().unwrap().screw, [2.5, 1.0]);
    let mut a = app();
    go(&mut a, outline);
    button(&mut a, "Model", "Revolve");
    number(&mut a, "3.5");
    good(&a);
    keys(&mut a, "4.25");
    shot(&mut a, "08-helix-typed");
    go(&mut a, "key enter");
    good(&a);
    assert_eq!(a.project.last_step(), "helix pitch 3.5 turns 4.25");
    same(&a, &by_commands(&format!("{outline}; helix pitch 3.5 turns 4.25")));
    // turns first: the pitch comes by itself
    let mut a = app();
    go(&mut a, outline);
    button(&mut a, "Model", "Revolve");
    go(&mut a, "key tab");
    enter(&mut a, "3");
    assert_eq!(a.project.last_step(), "helix pitch 2.5 turns 3", "{}", a.note);
}

// ---------------------------------------------------------------- 9. the command line

#[test]
fn a_command_is_typed_in_the_window() {
    let mut a = app();
    // its place under the view opens it
    go(&mut a, "click 760 788");
    assert!(a.cline.open && a.typing_name());
    go(&mut a, "type rect from 0 0 to 40 30; key enter");
    good(&a);
    assert_eq!(a.project.recipe(), ["rect from 0 0 to 40 30"]);
    go(&mut a, "type extrude height 12; key enter");
    good(&a);
    assert!(near(vols(&a)[0], 14400.0) && a.cline.open);
    // a refusal is read in the status line and changes nothing
    go(&mut a, "type fillet radius 500 edge 0; key enter");
    assert!(a.note.starts_with('!'), "{}", a.note);
    // the lines before, with the arrows; Left and Backspace in the middle of a line
    go(&mut a, "key up; key up");
    assert_eq!(a.cline.text, "extrude height 12");
    go(&mut a, "key down; key down");
    assert_eq!(a.cline.text, "");
    go(&mut a, "type lisst; key left; key back");
    assert_eq!(a.cline.text, "list");
    go(&mut a, "key enter");
    assert!(a.pui.help.is_some() || a.note.contains("Part.1"), "{}", a.note);
    shot(&mut a, "09-command-line");
    // letters are text while it is open, no tools; Esc closes
    let tool = a.tool;
    a.pui.help = None;
    go(&mut a, "key l; key c");
    assert!(a.tool == tool && a.cline.text == "lc");
    go(&mut a, "key esc; key esc");
    assert!(!a.cline.open);
    go(&mut a, "key l");
    assert!(a.tool == Tool::Line);
    // several commands in one line stop at the first that is refused
    a.cline_open();
    a.text("sketch xy; circle at 0 0 radius 5; nonsense; circle at 9 9 radius 1");
    let n = a.project.recipe().len();
    go(&mut a, "key enter");
    assert!(a.note.contains("command 3 of 4"), "{}", a.note);
    assert_eq!(a.project.recipe().len(), n + 2);
}

// ---------------------------------------------------------------- the sides of a block

#[test]
fn a_sketch_on_the_side_of_a_block_cuts_and_adds() {
    // (until 0.0.76 a pull worked only on faces parallel to the first sketch)
    for (word, want) in [("Cut", 80.0 * 50.0 * 20.0 - PI * 25.0 * 50.0), ("Add", 80.0 * 50.0 * 20.0 + PI * 25.0 * 12.0)] {
        let mut a = app();
        go(&mut a, "rect from 0 0 to 80 50; extrude height 20; key esc; view corner; view fit");
        let q = seen(&a, [40.0, 0.0, 10.0]);
        go(&mut a, &format!("rclick {} {}", q[0], q[1]));
        match word {
            // (a new sketch on a face that adds is the button, so More has no line for it)
            "Add" => {
                let r = a.tool_boxes().into_iter().find(|x| x.0 == crate::app::right_menu::Button::Sketch).unwrap().1;
                go(&mut a, &format!("click {} {}", r[0] + 20.0, r[1] + 10.0));
            }
            _ => menu(&mut a, word),
        }
        good(&a);
        // the sketch as it lies: the point 40 0 10 of space in it
        let f = a.sketch_frame();
        let d = [40.0 - f.o[0], -f.o[1], 10.0 - f.o[2]];
        let on = |v: [f64; 3]| (0..3).map(|k| d[k] * v[k]).sum::<f64>();
        let (x, y) = (on(f.u), on(f.v));
        go(&mut a, "key c");
        a.view.look_at(&f);
        at(&mut a, x, y);
        number(&mut a, "10");
        number(&mut a, &format!("{x}"));
        enter(&mut a, &format!("{y}"));
        button(&mut a, "Model", "Extrude");
        match word {
            "Cut" => {
                let b = a.pull_boxes().into_iter().find(|b| b.4 == "through").unwrap();
                go(&mut a, &format!("click {} {}", b.0 + 10.0, b.1 + 10.0));
            }
            _ => keys(&mut a, "12"),
        }
        shot(&mut a, &format!("02-side-{}", word.to_lowercase()));
        go(&mut a, "key enter");
        good(&a);
        assert!((vol(&a, "Part.1") - want).abs() < 1e-5, "{word}: {} != {want} {}", vol(&a, "Part.1"), a.note);
        replays(&a);
        // a fillet and a hole afterwards still find their edges and faces
        let edges = a.part_doc().edge_rows(None).unwrap();
        let e = edges.iter().find(|e| !e.points.is_empty() && e.points.iter().all(|p| near(p[0], 0.0) && near(p[1], 50.0))).map(|e| e.id).unwrap();
        go(&mut a, &format!("fillet radius 5 edge {e}"));
        good(&a);
        assert!((vol(&a, "Part.1") - (want - (25.0 - 25.0 * PI / 4.0) * 20.0)).abs() < 1e-5, "{word}: {}", a.note);
    }
}

// ---------------------------------------------------------------- the five models of the report, by clicks and typed numbers

#[test]
fn model_1_a_plate_with_holes_and_fillets() {
    let mut a = app();
    // (Fit fills 0.8 of the work area: this test clicks beside or round the body, so it asks for less)
    go(&mut a, "set view.fit_fill 0.5");
    button(&mut a, "Sketch", "XY");
    button(&mut a, "Sketch", "Rectangle");
    at(&mut a, 0.0, 0.0);
    number(&mut a, "80");
    enter(&mut a, "50");
    button(&mut a, "Sketch", "Circle");
    for (x, y) in [(10, 10), (70, 10), (10, 40), (70, 40)] {
        at(&mut a, x as f64, y as f64);
        enter(&mut a, "8");
    }
    button(&mut a, "Model", "Extrude");
    enter(&mut a, "8");
    good(&a);
    button(&mut a, "Model", "Fillet");
    // the four upright edges, by clicks on them in the view (seen from above they are seen end on: click again for what lies behind)
    let rows: Vec<_> = a.rounding().unwrap().rows.iter().filter(|r| r.round.is_none() && near(r.ends[0][0], r.ends[1][0]) && near(r.ends[0][1], r.ends[1][1])).cloned().collect();
    assert_eq!(rows.len(), 4);
    for r in rows {
        let p = a.view.at(&[0, 1, 2].map(|i| (r.ends[0][i] + r.ends[1][i]) / 2.0), a.size.0, a.size.1);
        for _ in 0..4 {
            go(&mut a, &format!("click {} {}", p[0], p[1]));
            if a.rounding().unwrap().on.contains(&r.id) {
                break;
            }
        }
    }
    assert_eq!(a.rounding().unwrap().on.len(), 4, "{:?}", a.rounding().unwrap().on);
    enter(&mut a, "5");
    good(&a);
    assert!((vols(&a)[0] - 30219.823).abs() < 1e-3, "{:?} {}", vols(&a), a.note);
    shot(&mut a, "10-model-1-plate");
    replays(&a);
}

#[test]
fn model_2_a_turned_shaft() {
    let mut a = app();
    button(&mut a, "Sketch", "XY");
    button(&mut a, "Sketch", "Line");
    // D30 x 20, D20 x 25, D16 x 15 with a chamfer of 1 at the end: the half of it to the right of the axis
    at(&mut a, 0.0, 0.0);
    for (x, y) in [("15", "0"), ("15", "20"), ("10", "20"), ("10", "45"), ("8", "45"), ("8", "59"), ("7", "60"), ("0", "60")] {
        // (four Tabs: past length, angle and the two ways, to the place X Y)
        go(&mut a, "key tab; key tab; key tab; key tab");
        number(&mut a, x);
        enter(&mut a, y);
    }
    shot(&mut a, "10-model-2-profile");
    go(&mut a, "key u+e0d9");
    good(&a);
    assert_eq!(a.project.last_step(), "poly points 0 0 15 0 15 20 10 20 10 45 8 45 8 59 7 60 0 60");
    button(&mut a, "Model", "Revolve");
    go(&mut a, "key enter");
    good(&a);
    let want = PI * (225.0 * 20.0 + 100.0 * 25.0 + 64.0 * 14.0 + (64.0 + 56.0 + 49.0) / 3.0);
    assert!((vols(&a)[0] - want).abs() < 1e-6, "{} != {want}", vols(&a)[0]);
    // the body the panel showed is not left in the sketch, on top of the part
    assert!(a.project.nodes.iter().all(|n| !matches!(&n.kind, Kind::Part(d) if d.free && d.part.is_some())));
    // a groove for a ring, cut by a revolve of its own
    button(&mut a, "Sketch", "XY");
    button(&mut a, "Sketch", "Rectangle");
    at(&mut a, 20.0, 40.0);
    for v in ["-11", "1.3", "20"] {
        number(&mut a, v);
    }
    enter(&mut a, "40");
    button(&mut a, "Model", "Revolve");
    let b = a.pull_boxes().into_iter().find(|b| b.4 == "cut").unwrap();
    go(&mut a, &format!("click {} {}; key enter", b.0 + 10.0, b.1 + 10.0));
    good(&a);
    assert!((vols(&a)[0] - (want - PI * 19.0 * 1.3)).abs() < 1e-6, "{} {}", vols(&a)[0], a.note);
    go(&mut a, "view fit");
    shot(&mut a, "10-model-2-shaft");
    replays(&a);
}

#[test]
fn model_3_a_vase() {
    let mut a = app();
    button(&mut a, "Structure", "Vase");
    good(&a);
    assert!(a.vasing().is_some());
    // the last row of the table: its twist 120 (the field is found by its value, as the panel shows it)
    for _ in 0..40 {
        if a.vase_field_now() == ("twist", true) {
            break;
        }
        go(&mut a, "key tab");
    }
    assert_eq!(a.vase_field_now(), ("twist", true));
    enter(&mut a, "120");
    if a.vasing().is_some() {
        go(&mut a, "key enter");
    }
    good(&a);
    let v = vols(&a)[0];
    assert!((v - 403717.030).abs() < 1e-2, "{v} {:?}", a.project.recipe());
    go(&mut a, "view fit");
    button(&mut a, "Print", "Lean");
    shot(&mut a, "10-model-3-vase");
    button(&mut a, "Print", "Save STL");
    good(&a);
    let f = crate::places::export_file(&a.folder(), &format!("{}.stl", crate::app::plain_file_name(&a.project.nodes[a.project.part].name)));
    assert!((stl_box(&f).0[2] - 150.0).abs() < 1e-3, "it stands upright: {:?}", stl_box(&f));
    let _ = std::fs::remove_file(&f);
}

#[test]
fn model_4_a_pair_of_gears() {
    let mut a = app();
    button(&mut a, "Structure", "Gear");
    good(&a);
    for _ in 0..40 {
        if a.gear_field_now() == "Partner" {
            break;
        }
        go(&mut a, "key tab");
    }
    assert_eq!(a.gear_field_now(), "Partner");
    enter(&mut a, "35");
    if a.gearing().is_some() {
        go(&mut a, "key enter");
    }
    good(&a);
    let mut v = vols(&a);
    v.sort_by(f64::total_cmp);
    assert!(v.len() == 2 && (v[0] - 12320.424).abs() < 1e-2 && (v[1] - 38098.378).abs() < 1e-2, "{v:?} {:?}", a.project.recipe());
    go(&mut a, "view fit");
    shot(&mut a, "10-model-4-gears");
}

#[test]
fn model_5_a_sheet_part_and_its_flat_pattern() {
    let mut a = app();
    button(&mut a, "Sketch", "XY");
    button(&mut a, "Sketch", "Rectangle");
    at(&mut a, 0.0, 0.0);
    number(&mut a, "100");
    enter(&mut a, "60");
    button(&mut a, "Sheet", "Sheet");
    go(&mut a, "key enter");
    good(&a);
    go(&mut a, "view corner; view fit; key esc; key esc");
    // two opposite long sides, 30 high each
    for y in [0.0, 60.0] {
        button(&mut a, "Sheet", "Flange L");
        let t = a.project.preview_doc().sheet().map_or(1.0, |s| s.0.t);
        // the side is taken where it is seen: its upper edge
        'found: for z in [t / 2.0, t, 0.0] {
            for x in [50.0, 30.0, 70.0] {
                click(&mut a, [x, y, z]);
                if a.flange().is_some_and(|f| f.side.is_some()) {
                    break 'found;
                }
            }
        }
        assert!(a.flange().is_some_and(|f| f.side.is_some()), "side {y}: {}", a.note);
        for _ in 0..12 {
            if a.flange_field_now() == "height" {
                break;
            }
            go(&mut a, "key tab");
        }
        enter(&mut a, "30");
        good(&a);
        go(&mut a, "key esc");
    }
    assert!((vols(&a)[0] - 24284.956).abs() < 1e-2, "{:?} {:?}", vols(&a), a.project.recipe());
    // Flat with the sketch still selected said nothing before 0.0.77; now it says why, and with the part it works
    row(&mut a, "Part.1", "click");
    button(&mut a, "Sheet", "Flat");
    good(&a);
    assert_eq!(vols(&a).len(), 2, "{}", a.note);
    assert!((vols(&a)[1] - 24065.044).abs() < 1e-2, "{:?}", vols(&a));
    go(&mut a, "view fit");
    shot(&mut a, "10-model-5-sheet");
    replays(&a);
}

// ---------------------------------------------------------------- modes: arcs, centres, forms

#[test]
fn arcs_are_drawn_by_clicks() {
    // a slot: a line, an arc that goes on, a line, an arc back to the first point
    let mut a = app();
    button(&mut a, "Sketch", "XY");
    button(&mut a, "Sketch", "Line");
    at(&mut a, 0.0, 0.0);
    at(&mut a, 40.0, 0.0);
    tab(&mut a, "Arc");
    at(&mut a, 40.0, 20.0);
    shot(&mut a, "11-arc-on");
    tab(&mut a, "Line");
    at(&mut a, 0.0, 20.0);
    tab(&mut a, "Arc 3 points");
    at(&mut a, 0.0, 0.0);
    at(&mut a, -10.0, 10.0);
    good(&a);
    assert_eq!(a.project.last_step(), "poly points 0 0 40 0 arc 40 20 around 40 10 left points 0 20 arc 0 0 around 0 10 left");
    button(&mut a, "Model", "Extrude");
    enter(&mut a, "5");
    good(&a);
    assert!((vols(&a)[0] - 5.0 * (800.0 + 100.0 * PI)).abs() < 1e-6, "{:?}", vols(&a));
    replays(&a);
    // Backspace takes an arc back
    let mut b = app();
    go(&mut b, "key l");
    at(&mut b, 0.0, 0.0);
    at(&mut b, 20.0, 0.0);
    tab(&mut b, "Arc");
    at(&mut b, 20.0, 20.0);
    go(&mut b, "key back; key esc");
    assert_eq!(b.project.recipe().last().unwrap(), "chain points 0 0 20 0");
    // an open chain holds arcs
    at(&mut b, 0.0, 50.0);
    at(&mut b, 20.0, 50.0);
    tab(&mut b, "Arc");
    at(&mut b, 20.0, 70.0);
    go(&mut b, "key esc");
    assert_eq!(b.project.recipe().last().unwrap(), "chain points 0 50 20 50 arc 20 70 around 20 60 left");
}

#[test]
fn rectangles_from_the_centre_and_circles_by_points() {
    let mut a = app();
    button(&mut a, "Sketch", "XY");
    button(&mut a, "Sketch", "Rectangle");
    tab(&mut a, "Center");
    at(&mut a, 10.0, 10.0);
    number(&mut a, "30");
    enter(&mut a, "20");
    assert_eq!(a.project.last_step(), "rect from -5 0 to 25 20");
    button(&mut a, "Sketch", "Circle");
    tab(&mut a, "2 points");
    at(&mut a, 40.0, 0.0);
    at(&mut a, 60.0, 0.0);
    assert_eq!(a.project.last_step(), "circle at 50 0 radius 10");
    tab(&mut a, "3 points");
    at(&mut a, 0.0, 40.0);
    at(&mut a, 20.0, 40.0);
    shot(&mut a, "11-circle-3-points");
    at(&mut a, 10.0, 50.0);
    assert_eq!(a.project.last_step(), "circle at 10 40 radius 10", "{}", a.note);
}

#[test]
fn every_mode_of_every_tool_opens_and_is_read_by_its_command() {
    // each mode with something in every field gives a line whose WORDS the command knows: no "there is no", "does not belong"
    let mut wrong = vec![];
    for t in crate::forms_core::TOOLS.iter() {
        for (k, m) in t.modes.iter().enumerate() {
            let mut a = app();
            go(&mut a, "rect from 0 0 to 20 20; extrude height 5; key esc; key esc; view fit");
            a.form_open(t, k);
            let _ = a.frame();
            assert!(m.at_once || a.filling().is_some(), "{} {}", t.id, m.name);
            if m.go.is_some() || m.at_once {
                continue;
            }
            for (i, d) in m.fields.iter().enumerate() {
                use crate::forms::Kind;
                let v = match d.kind {
                    Kind::Pick(l) => (l.len() - 1).to_string(),
                    Kind::Flag => String::from("1"),
                    Kind::Row(_) => String::from("Part.1"),
                    Kind::Edge | Kind::EdgeToo | Kind::Face | Kind::FaceToo => String::from("1 \"Part.1\""),
                    Kind::OwnFace => String::from("face 1"),
                    Kind::Text(_) | Kind::Letters => String::from("abc"),
                    // (a bearing has a designation, the threaded ones a size, a dowel a diameter)
                    Kind::Raw(_) if d.label == "Size" && m.name == "By a library part" => String::new(),
                    Kind::Num(_) if matches!(d.word, "diameter" | "length") && m.name == "By a library part" => String::new(),
                    Kind::Raw(_) if d.word == "designation" => String::from("6204"),
                    Kind::Raw(v) if !v.is_empty() => v.to_string(),
                    // (two points are not one, a tube has a wall)
                    _ if t.id == "tool.along" && matches!(d.word, "diameter" | "to") || d.word == "towards" => String::from("6"),
                    _ if d.word == "tolerance" && t.id == "tool.edges" => String::from("0.005"),
                    _ if t.id == "tool.gears" && d.word == "teeth" => String::from("20"),
                    _ if t.id == "tool.gears" && matches!(d.word, "round" | "endangle" | "endchamfer") => String::new(),
                    Kind::Raw(_) => continue,
                    // three directions that are square to each other
                    Kind::Space if d.word == "normal" => String::from(["0", "0", "1"][i % 3]),
                    Kind::Space if d.word == "x_axis" => String::from(["1", "0", "0"][i % 3]),
                    Kind::Space if d.word == "y_axis" => String::from(["0", "1", "0"][i % 3]),
                    _ => String::from("1"),
                };
                a.form_set(i, &v);
            }
            let cmd = a.form_command().unwrap();
            a.run(&cmd);
            println!("FORM {}: {} | {cmd} -> {}", t.title, m.name, a.note.lines().next().unwrap_or(""));
            // (two sizes that exclude each other stand beside each other in these: one of them is left empty)
            let choice = m.fields.iter().any(|d| d.word == "size2") || matches!(m.name, "Flange" | "Change");
            if !choice && ["Names of", "old form", "It is:", "there is no command", "is no number", "is missing"].iter().any(|b| a.note.contains(b)) {
                wrong.push(format!("{} {}: {cmd}\n    {}", t.id, m.name, a.note));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn forms_by_clicks_do_what_the_commands_do() {
    // turn about a corner that is clicked
    let mut a = app();
    go(&mut a, "rect from 0 0 to 40 20; extrude height 10; key esc; key esc; view corner; view fit");
    row(&mut a, "Part.1", "click");
    button(&mut a, "Structure", "Place");
    tab(&mut a, "Turn");
    fill(&mut a, "Angle deg", "90");
    fill(&mut a, "Point X", "");
    click(&mut a, [40.0, 0.0, 10.0]);
    shot(&mut a, "12-place-turn");
    go(&mut a, "key enter");
    good(&a);
    let i = a.project.find("Part.1").unwrap();
    let b = by_commands("rect from 0 0 to 40 20; extrude height 10; turn row Part.1 axis z angle 90 center 40 0 10");
    assert_eq!(a.project.pose_of(i), b.project.pose_of(b.project.find("Part.1").unwrap()), "{:?}", a.project.recipe());
    // a colour from the list
    button(&mut a, "Structure", "Properties");
    fill(&mut a, "Colour", "green");
    shot(&mut a, "12-properties");
    go(&mut a, "key enter");
    good(&a);
    assert!(a.project.last_step().contains("#3a9a4a"), "{:?}", a.project.recipe());
    // a fillet between two faces, clicked
    let mut a = app();
    go(&mut a, "rect from 0 0 to 40 20; extrude height 10; key esc; key esc; view corner; view fit");
    assert!(a.form_named("tool.edges", "Fillet between"));
    fill(&mut a, "Radius", "3");
    fill(&mut a, "Face 1", "");
    click(&mut a, [20.0, 10.0, 10.0]);
    click(&mut a, [20.0, 0.0, 5.0]);
    shot(&mut a, "12-fillet-between");
    go(&mut a, "key enter");
    good(&a);
    assert!((vols(&a)[0] - (8000.0 - (9.0 - 9.0 * PI / 4.0) * 40.0)).abs() < 1e-6, "{:?} {:?}", vols(&a), a.project.recipe());
    // the angle of two clicked faces
    let mut a = app();
    go(&mut a, "rect from 0 0 to 40 20; extrude height 10; key esc; key esc; view corner; view fit");
    button(&mut a, "Model", "Measure");
    tab(&mut a, "2 faces");
    click(&mut a, [20.0, 10.0, 10.0]);
    click(&mut a, [20.0, 0.0, 5.0]);
    go(&mut a, "key enter");
    assert!(a.note.contains("90"), "{}", a.note);
    shot(&mut a, "12-measure");
    // the lists open their box
    button(&mut a, "View", "Lists");
    assert!(a.pui.help.is_some(), "{}", a.note);
    shot(&mut a, "12-lists");
    // sheet metal without a sketch: a tray by numbers
    let mut a = app();
    button(&mut a, "Sheet", "By numbers");
    tab(&mut a, "Tray");
    fill(&mut a, "Rim angle", "90");
    fill(&mut a, "Rim length", "15");
    shot(&mut a, "12-tray");
    go(&mut a, "key enter");
    good(&a);
    same(&a, &by_commands("sheet.tray width 200 depth 120 thickness 2 bend 90 50 bend 90 15"));
    // a sketch on a plane by numbers; its name typed as text
    let mut a = app();
    assert!(a.form_named("tool.plane", "Free plane"));
    for (l, v) in [("Origin X", "0"), ("Origin Y", "0"), ("Origin Z", "25"), ("Name", "Roof")] {
        fill(&mut a, l, v);
    }
    go(&mut a, "key enter");
    good(&a);
    assert!(a.project.last_step().starts_with("sketch origin 0 0 25") && a.project.find("Roof").is_ok(), "{:?}", a.project.recipe());
}

#[test]
fn an_outline_is_a_hole_by_a_second_click_in_the_list() {
    let mut a = app();
    go(&mut a, "rect from 0 0 to 40 30; rect from 20 10 to 70 50");
    button(&mut a, "Model", "Extrude");
    let (x, y) = (a.size.0 as f64 - 262.0 + 16.0, a.bar_h() + 10.0 + a.pull_tall() + a.lean_tall() + 38.0);
    // outline 1 taken, outline 2 taken, then a hole
    for k in [0.5, 1.5, 1.5] {
        go(&mut a, &format!("click {x} {}", y + k * 20.0));
    }
    shot(&mut a, "05-outline-as-hole");
    enter(&mut a, "10");
    good(&a);
    assert!((vols(&a)[0] - 8000.0).abs() < 1e-6, "{:?} {:?}", vols(&a), a.project.recipe());
}
