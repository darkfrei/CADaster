// a click ties an open pull to a face, an edge or a vertex; a new part is active and not selected; no grid in an open sketch
use crate::app::{App, On, Tool};
use crate::settings::Settings;

fn app() -> App {
    let mut a = App::new(Settings::defaults());
    a.script("size 1300 800").unwrap();
    a
}

fn run(a: &mut App, line: &str) {
    assert!(a.run(line), "{line}: {}", a.note);
}

fn keys(a: &mut App, text: &str) {
    for c in text.chars() {
        a.key(c);
    }
}

fn spot(a: &App, p: [f64; 3]) -> [f64; 3] {
    a.view.at(&p, a.size.0, a.size.1)
}

fn click3(a: &mut App, p: [f64; 3]) {
    let q = spot(a, p);
    a.script(&format!("click {} {}", q[0], q[1])).unwrap();
}

fn hover3(a: &mut App, p: [f64; 3]) {
    let q = spot(a, p);
    a.moved(q[0], q[1]);
}

fn height(a: &App) -> f64 {
    a.pull().expect("no pull is open").h
}

fn last(a: &App) -> String {
    a.project.recipe().into_iter().rfind(|l| !l.starts_with("activate")).map(|l| l.to_string()).unwrap_or_default()
}

fn volumes(a: &App) -> Vec<f64> {
    a.project.nodes.iter().filter(|n| n.kind.part().is_some_and(|d| !d.free)).filter_map(|n| n.kind.part()?.part.as_ref().map(|p| (p.volume * 1000.0).round() / 1000.0)).collect()
}

fn nothing_selected(a: &App, what: &str) {
    assert!(a.selected_labels().is_empty() && a.face.is_none() && a.chosen.faces.is_empty(), "{what}: {:?} {}", a.selected_labels(), a.note);
}

fn active(a: &App) -> String {
    a.project.nodes[a.project.part].name.clone()
}

/// a plate 40 x 30 x 10, then a rectangle beside it whose Extrude is open, seen from the corner
fn beside() -> App {
    let mut a = app();
    run(&mut a, "rect from 0 0 to 40 30");
    keys(&mut a, "e10\n");
    run(&mut a, "rect from 60 0 to 80 20");
    run(&mut a, "view corner");
    run(&mut a, "view fit all");
    keys(&mut a, "e");
    assert!(a.pull().is_some(), "{}", a.note);
    a
}

#[test]
fn the_first_pull_leaves_the_part_active_and_nothing_selected() {
    let mut a = app();
    run(&mut a, "rect from 0 0 to 40 30");
    keys(&mut a, "e10\n");
    assert_eq!(active(&a), "Part.1");
    nothing_selected(&a, "extrude");
    // several outlines at once: parts of their own, the last one active
    run(&mut a, "rect from 60 0 to 80 20");
    run(&mut a, "rect from 90 0 to 95 20");
    keys(&mut a, "e5\n");
    assert_eq!(volumes(&a).len(), 3, "{}", a.note);
    assert_eq!(active(&a), "Part.3");
    nothing_selected(&a, "two outlines");
}

#[test]
fn every_way_a_part_is_made_leaves_it_active_and_nothing_selected() {
    let mut a = app();
    run(&mut a, "rect from 0 0 to 40 30");
    keys(&mut a, "e10\n");
    // New part by its key (the menu line and the button press it)
    run(&mut a, "select row Part.1");
    keys(&mut a, "p");
    assert_eq!(active(&a), "Part.2");
    nothing_selected(&a, "New part");
    // the first body of that empty part
    run(&mut a, "rect from 60 0 to 80 20");
    keys(&mut a, "e5\n");
    assert_eq!((active(&a).as_str(), volumes(&a).len()), ("Part.2", 2), "{}", a.note);
    nothing_selected(&a, "into the empty part");
    // generators, with a row selected before
    for line in ["fasteners.bolt size M8 length 30", "vase.make", "gears.make teeth 12"] {
        run(&mut a, "select row Part.1");
        let n = a.project.nodes.len();
        run(&mut a, line);
        assert!(a.project.nodes.len() > n && a.project.part >= n, "{line}: {}", a.note);
        nothing_selected(&a, line);
    }
}

#[test]
fn a_revolve_makes_an_active_part_that_is_not_selected() {
    let mut a = app();
    run(&mut a, "sketch xz");
    run(&mut a, "rect from 10 0 to 20 20");
    a.pull_open(crate::model::How::Turn);
    a.key('\n');
    assert_eq!((active(&a).as_str(), volumes(&a).len()), ("Part.1", 1), "{}", a.note);
    nothing_selected(&a, "revolve");
}

#[test]
fn a_copy_is_the_active_part_and_move_still_takes_it() {
    let mut a = app();
    run(&mut a, "rect from 0 0 to 40 30");
    keys(&mut a, "e10\n");
    // the button and its key
    run(&mut a, "select row Part.1");
    keys(&mut a, "\u{e030}");
    assert_eq!(active(&a), "Part.2", "{}", a.note);
    nothing_selected(&a, "copy");
    assert!(last(&a).contains("copy") && a.project.recipe().last().is_some_and(|l| l.ends_with("make_active")), "{:?}", a.project.recipe());
    keys(&mut a, "i");
    assert_eq!(a.movers(), vec![a.project.find("Part.2").unwrap()], "{}", a.note);
    // the line of the menu: the arrows come up at once, a drag writes a line for the copy
    a.key('\x1b');
    a.menu_do(On::Node(a.project.find("Part.1").unwrap()), "Copy (a part of its own)");
    assert_eq!((active(&a).as_str(), a.tool), ("Part.3", Tool::Move), "{}", a.note);
    nothing_selected(&a, "menu copy");
    assert_eq!(a.movers(), vec![a.project.find("Part.3").unwrap()]);
    a.key('\x1b');
    // an instance is no new part: it is selected, as before
    a.menu_do(On::Node(a.project.find("Part.1").unwrap()), "Instance (the same part once more)");
    assert_eq!(a.selected_labels().len(), 1, "{}", a.note);
    // the log run again says the same
    let log = a.project.recipe().join("\n");
    let mut b = app();
    b.load(&format!("{}\n{log}\n", App::FILE_HEAD)).unwrap();
    assert_eq!(active(&b), active(&a), "{log}");
}

#[test]
fn a_click_ties_the_pull_to_a_face_an_edge_or_a_vertex() {
    for (what, at) in [("face", [20.0, 15.0, 10.0]), ("edge", [20.0, 0.0, 10.0]), ("vertex", [40.0, 0.0, 10.0])] {
        let mut a = beside();
        hover3(&mut a, at);
        let said = a.tie_at(a.mouse_at().0, a.mouse_at().1).and_then(|t| t.take.ok()).map(|t| t.1);
        assert_eq!(said.as_deref(), Some(format!("to the upper {what}: 10 mm").as_str()));
        click3(&mut a, at);
        assert_eq!(height(&a), 10.0, "{what}: {}", a.note);
        // nothing is made before it is confirmed
        assert!(volumes(&a).len() == 1 && a.note.starts_with(&format!("to the upper {what}: 10 mm")), "{what}: {}", a.note);
        nothing_selected(&a, what);
        a.key('\n');
        assert_eq!(volumes(&a), vec![12000.0, 4000.0], "{what}: {}", a.note);
        assert_eq!(last(&a), "make height 10", "{what}");
    }
}

#[test]
fn shift_frees_the_click_and_a_skew_thing_takes_nothing() {
    let mut a = beside();
    a.script("shift on").unwrap();
    hover3(&mut a, [20.0, 15.0, 10.0]);
    assert!(a.tie_at(a.mouse_at().0, a.mouse_at().1).is_none());
    click3(&mut a, [20.0, 15.0, 10.0]);
    a.script("shift off").unwrap();
    assert_eq!(height(&a), 0.0, "{}", a.note);
    // the side of the plate, and an upright edge of it
    for (at, why) in [([20.0, 0.0, 5.0], "this face is not parallel"), ([40.0, 0.0, 5.0], "this edge runs askew")] {
        click3(&mut a, at);
        assert!(height(&a) == 0.0 && a.note.starts_with(&format!("! {why}")), "{}", a.note);
    }
    // the typed number is untouched by all of it, and a tie replaces it
    keys(&mut a, "7");
    click3(&mut a, [40.0, 0.0, 10.0]);
    assert_eq!(height(&a), 10.0, "{}", a.note);
    run(&mut a, "set sketch.tie_click 0");
    keys(&mut a, "7\n");
    assert_eq!(volumes(&a)[1], 2800.0, "{}", a.note);
}

#[test]
fn a_cut_is_tied_to_the_lower_edge() {
    let mut a = app();
    run(&mut a, "rect from 0 0 to 40 30");
    keys(&mut a, "e10\n");
    run(&mut a, "sketch add origin 0 0 10 x_axis 1 0 0 y_axis 0 1 0 normal 0 0 1");
    run(&mut a, "rect from 10 10 to 20 20");
    run(&mut a, "view corner");
    run(&mut a, "view fit all");
    keys(&mut a, "e");
    click3(&mut a, [30.0, 0.0, 0.0]);
    assert_eq!(height(&a), -10.0, "{}", a.note);
    a.key('\n');
    assert_eq!(volumes(&a), vec![11000.0], "{}", a.note);
    assert!(last(&a).starts_with("extrude height 10 cut"), "{}", last(&a));
}

#[test]
fn with_two_heights_a_thing_behind_the_sketch_ties_the_back_one() {
    let mut a = app();
    run(&mut a, "rect from 0 0 to 40 30");
    keys(&mut a, "e10\n");
    run(&mut a, "sketch add origin 0 0 10 x_axis 1 0 0 y_axis 0 1 0 normal 0 0 1");
    run(&mut a, "rect from 10 10 to 20 20");
    run(&mut a, "view corner");
    run(&mut a, "view fit all");
    keys(&mut a, "e");
    let b = a.pull_boxes().into_iter().find(|b| b.4 == "two").expect("no button Two");
    a.script(&format!("click {} {}", b.0 + b.2 / 2.0, b.1 + b.3 / 2.0)).unwrap();
    click3(&mut a, [30.0, 0.0, 0.0]);
    assert_eq!(a.pull().unwrap().stand.back, 10.0, "{}", a.note);
    assert_eq!(height(&a), 0.0, "{}", a.note);
    assert!(a.note.contains("back 10 mm"), "{}", a.note);
}

#[test]
fn a_pulled_face_is_tied_and_waits_for_enter() {
    let mut a = app();
    run(&mut a, "rect from 0 0 to 40 30");
    keys(&mut a, "e10\n");
    run(&mut a, "rect from 60 0 to 80 20");
    keys(&mut a, "e5\n");
    run(&mut a, "view corner");
    run(&mut a, "view fit all");
    click3(&mut a, [68.0, 6.0, 5.0]);
    assert_eq!(a.chosen.faces.len(), 1, "{}", a.note);
    a.take_the_arrow();
    let n = a.project.recipe().len();
    click3(&mut a, [10.0, 20.0, 10.0]);
    assert!(a.project.recipe().len() == n && a.typed == "5" && a.note.starts_with("to the upper face: 5 mm"), "{} {}", a.typed, a.note);
    // Esc lets it go, nothing was done
    a.key('\x1b');
    a.key('\x1b');
    assert_eq!(a.project.recipe().len(), n, "{}", a.note);
    a.key('\x1b');
    click3(&mut a, [68.0, 6.0, 5.0]);
    a.take_the_arrow();
    click3(&mut a, [40.0, 0.0, 10.0]);
    a.key('\n');
    assert_eq!(volumes(&a), vec![12000.0, 4000.0], "{}", a.note);
}

/// pixels of the colour of the grid in the picture
fn grid_pixels(a: &App) -> usize {
    let c = a.frame();
    let mut px = vec![0; c.w * c.h];
    crate::soft::paint(&c, &mut px);
    let color = a.col("grid");
    px.iter().filter(|p| **p == color).count()
}

#[test]
fn an_open_sketch_draws_no_grid_and_points_land_on_the_same_step() {
    let drawn = |grid: bool| {
        let mut a = app();
        assert!(!a.grid, "the start value");
        if grid {
            a.key('g');
        }
        run(&mut a, "sketch xy");
        keys(&mut a, "r");
        let lines = grid_pixels(&a);
        for p in [[3.3, 4.4, 0.0], [23.4, 14.6, 0.0]] {
            click3(&mut a, p);
        }
        (lines, a.project.recipe().join("\n"))
    };
    let ((none, without), (some, with)) = (drawn(false), drawn(true));
    assert!(none == 0 && some > 1000, "{none} {some}");
    assert_eq!(without, with);
}

#[test]
fn an_old_settings_file_follows_the_new_start() {
    let dir = std::env::temp_dir().join(format!("cadaster-old-grid-{}", std::process::id()));
    let path = crate::places::settings_file(&dir, "settings-interface.lua");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    for (text, grid) in [("sketch = {\n  show_grid = 1,\n}\n", 0.0), ("sketch = {\n  show_grid = 1,\n  tie_click = 1,\n}\n", 1.0)] {
        std::fs::write(&path, text).unwrap();
        let s = Settings::load(&dir);
        assert!(s.problem.is_none(), "{:?}", s.problem);
        assert_eq!(s.n("sketch.show_grid"), grid);
    }
    let _ = std::fs::remove_dir_all(&dir);
}
