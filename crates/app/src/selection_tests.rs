// the picture: the cut face of a section, a hidden sketch, and how a selection looks
use crate::app::App;
use crate::settings::Settings;
use crate::view::blend;

const W: usize = 1000;
const BUTTON: &str = include_str!("../../../examples/rebuilt-button-100.cdf");

fn app(script: &str) -> App {
    let mut a = App::new(Settings::defaults());
    a.script(&format!("size 1000 700; {script}")).unwrap();
    assert!(!a.note.starts_with('!'), "{script}: {}", a.note);
    a
}

fn go(a: &mut App, script: &str) {
    a.script(script).unwrap();
    assert!(!a.note.starts_with('!'), "{script}: {}", a.note);
}

fn picture(a: &App) -> Vec<u32> {
    let c = a.frame();
    let mut px = vec![0; c.w * c.h];
    crate::soft::paint(&c, &mut px);
    px
}

/// the colour of the pixel where this point of space lies
fn at(a: &App, px: &[u32], p: [f64; 3]) -> u32 {
    let s = a.view.at(&p, W, 700);
    px[s[1] as usize * W + s[0] as usize]
}

/// pixels of a colour in the drawing area
fn count(a: &App, color: u32) -> usize {
    let (left, top) = (a.tree_w() as usize, a.bar_h() as usize + 100);
    picture(a).chunks(W).skip(top).take(700 - top - 70).map(|r| r[left..].iter().filter(|p| **p == color).count()).sum()
}

/// what is drawn at this point, or None where an axis of the world lies over it
fn body(a: &App, px: &[u32], p: [f64; 3]) -> Option<u32> {
    Some(at(a, px, p)).filter(|c| !["axis_x", "axis_y", "axis_z"].iter().any(|k| a.col(k) == *c))
}

fn face(a: &App) -> u32 {
    a.col("section_face")
}

/// a plane X = 20 whose hidden sketch cuts
const SIDE: &str = "sketch origin 20 0 0 x_axis 0 1 0 y_axis 0 0 1 normal 1 0 0 name Side; hide row Side; hide row Sketch.1; section row Side on";

#[test]
fn a_cut_cube_is_closed_and_flip_closes_the_other_half() {
    let mut a = app(&format!("rect from 0 0 to 40 30; extrude height 20; view corner; view fit; {SIDE}"));
    a.view.turn = [[0.6, 0.8, 0.0], [-0.4, 0.3, 0.866], [0.693, -0.52, 0.5]];
    for flip in [false, true] {
        let px = picture(&a);
        let mut seen = 0;
        for y in 1..15 {
            for z in 1..10 {
                if let Some(c) = body(&a, &px, [20.0, y as f64 * 2.0, z as f64 * 2.0]) {
                    assert_eq!(c, face(&a), "flipped {flip}, {y} {z}");
                    seen += 1;
                }
            }
        }
        assert!(seen > 110, "{seen}");
        if !flip {
            go(&mut a, "section flip");
            // the other half is seen from its open side only from behind
            a.view.turn = [[-0.6, -0.8, 0.0], [0.4, -0.3, 0.866], [-0.693, 0.52, 0.5]];
        }
    }
    // the face hides what lies behind it, and it is no face of the body for a click
    let s = a.view.at(&[20.0, 15.0, 10.0], W, 700);
    assert!(a.covered(s[0], s[1], s[2] - 5.0) && !a.covered(s[0], s[1], s[2]));
    assert!(a.pick_body_pub(s[0], s[1]).is_none());
    go(&mut a, &format!("key v; click {} {}", s[0], s[1]));
    assert!(a.picked == a.project.find("Part.1").ok() && a.note.contains("cut face"), "{}", a.note);
}

#[test]
fn a_cut_tube_is_a_ring() {
    let mut a = app("circle at 0 0 radius 20; circle at 0 0 radius 12; extrude height 30; hide row Sketch.1; sketch origin 0 0 10 name Cut; hide row Cut; view top; view fit; section on row Cut");
    a.view.turn = [[1.0, 0.0, 0.0], [0.0, 0.8, 0.6], [0.0, -0.6, 0.8]];
    let px = picture(&a);
    for i in 0..48 {
        let (s, c) = (i as f64 * std::f64::consts::TAU / 48.0 + 0.01).sin_cos();
        // beside the axes of the world, which are drawn over everything
        if s.abs().min(c.abs()) < 0.1 {
            continue;
        }
        assert_eq!(at(&a, &px, [16.0 * c, 16.0 * s, 10.0]), face(&a), "{i}");
        assert_ne!(at(&a, &px, [11.0 * c, 11.0 * s, 10.0]), face(&a), "{i}");
        assert_ne!(at(&a, &px, [21.0 * c, 21.0 * s, 10.0]), face(&a), "{i}");
    }
}

fn button(more: &str) -> App {
    let lines: Vec<&str> = BUTTON.lines().filter(|l| !l.starts_with('#') && !l.trim().is_empty()).collect();
    app(&format!("{}; {more}", lines.join("; ")))
}

/// the outline of the button (its cross-section): is this point well inside
fn in_button(x: f64, y: f64) -> bool {
    let r = match y {
        y if y < 4.8 || y > 10.0 => return false,
        y if y < 5.8 => 5.0 - (y - 4.8),
        y if y < 9.0 => 4.0,
        y if y < 9.4142 => 4.0 - (y - 9.0),
        y => 2.0 + (3.2 - (y - 8.0f64).powi(2)).max(0.0).sqrt(),
    };
    x.abs() < r - 0.2 && y > 5.0 && y < 9.8
}

#[test]
fn the_cut_button_has_no_hole_from_the_direction_of_the_screenshot() {
    let mut a = button("section on; hide row \"Sketch.1\"; view fit");
    // from above and the left, on both halves
    for side in [1.0, -1.0] {
        // the half towards the viewer is away: it follows the view
        a.view.turn = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
        a.view.drag(if side > 0.0 { 0.6 } else { std::f64::consts::PI + 0.6 }, 0.5);
        let px = picture(&a);
        let mut seen = 0;
        for i in -50..=50 {
            for j in 48..=100 {
                let (x, y) = (i as f64 / 10.0 + 0.03, j as f64 / 10.0);
                // the axis Y is drawn over the body
                if in_button(x, y) && x.abs() > 0.3 {
                    assert_eq!(at(&a, &px, [x, y, 0.0]), face(&a), "{x} {y}, side {side}");
                    seen += 1;
                }
            }
        }
        assert!(seen > 3000, "{seen}");
    }
}

#[test]
fn several_bodies_instances_and_a_turned_assembly_are_closed() {
    let mut a = app("assembly name Frame; rect from 0 0 to 10 10; extrude height 20; hide row Sketch.1; instance row Part.1; place row Part.1.1 dy 15; newsketch; rect from 0 30 to 10 40; extrude height 20; hide row Sketch.2; view corner; view fit");
    // the instance is called what the program calls it: find the bodies instead
    let bodies: Vec<usize> = (0..a.project.nodes.len()).filter(|i| a.part_of(*i).is_some()).collect();
    assert_eq!(bodies.len(), 3);
    go(&mut a, "turn row Frame.1 axis z angle 30 center 0 0 0; place row Frame.1 dx 3 dy -2 dz 4");
    go(&mut a, "sketch origin 0 0 12 name Cut; hide row Cut; section row Cut on");
    a.view.turn = [[1.0, 0.0, 0.0], [0.0, 0.8, 0.6], [0.0, -0.6, 0.8]];
    (a.view.middle, a.view.zoom) = ([0.0, 18.0, 12.0], 1.5);
    let px = picture(&a);
    for i in bodies {
        let p = a.part_of(i).unwrap();
        let m = p.points.iter().fold([0.0; 3], |s, q| [0, 1, 2].map(|k| s[k] + q[k] / p.points.len() as f64));
        assert_eq!(at(&a, &px, [m[0] + 0.8, m[1] + 0.9, 12.0]), face(&a), "{}", a.project.nodes[i].name);
    }
}

#[test]
fn a_body_that_only_touches_the_plane_has_no_cut_face() {
    // below the plane Z = 20 it stays whole, above it nothing of it is left
    for (from, left) in [("0 0 0", true), ("0 0 20", false)] {
        let mut a = app(&format!("sketch origin {from}; rect from 0 0 to 40 30; extrude height 20; hide row Sketch.1; sketch origin 0 0 20 name Cut; hide row Cut; view corner; view fit; section row Cut on"));
        a.view.turn = [[1.0, 0.0, 0.0], [0.0, 0.8, 0.6], [0.0, -0.6, 0.8]];
        assert_eq!(count(&a, face(&a)), 0, "{from}");
        assert_eq!(a.frame().solid.is_empty(), !left, "{from}");
    }
    // a step on the plane is a face of the body, the tall part beside it is cut
    let mut a = app("sketch xz; poly points 0 0 30 0 30 10 15 10 15 20 0 20; extrude height 10; hide row Sketch.1; view fit");
    let p = a.part_of(a.project.find("Part.1").unwrap()).unwrap();
    let mid = p.points.iter().map(|q| q[1]).fold((f64::MAX, f64::MIN), |m, y| (m.0.min(y), m.1.max(y)));
    let y = (mid.0 + mid.1) / 2.0;
    for (normal, tall) in [("0 0 1", true), ("0 0 -1", false)] {
        let cut = p.cut_open([0.0, 0.0, 10.0], if tall { [0.0, 0.0, 1.0] } else { [0.0, 0.0, -1.0] });
        let t = crate::cap::fill(&cut.rim, [0.0, 0.0, 1.0], 0.0);
        let area: f64 = t.iter().map(|[a, b, c]| ((b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])).abs() / 2.0).sum();
        assert!((area - 150.0).abs() < 1e-6, "{normal}: {area}");
        assert!(t.iter().flatten().all(|q| q[0] < 15.0 + 1e-6), "{normal}");
    }
    go(&mut a, "sketch origin 0 0 10 name Cut; hide row Cut; section row Cut on");
    a.view.turn = [[1.0, 0.0, 0.0], [0.0, 0.8, 0.6], [0.0, -0.6, 0.8]];
    let px = picture(&a);
    assert_eq!(at(&a, &px, [7.0, y, 10.0]), face(&a));
    assert_ne!(at(&a, &px, [22.0, y, 10.0]), face(&a));
}

#[test]
fn a_hidden_open_sketch_leaves_nothing_in_the_picture() {
    let mut a = button("view corner; view fit; key v");
    let first = picture(&a);
    // the sketch and the outline its plane cuts out of the body
    assert!(count(&a, a.col("sketch")) > 100);
    go(&mut a, "hide row \"Sketch.1\"");
    assert!(a.project.sketch_open());
    for key in ["sketch", "section", "size_set", "plane", "grid"] {
        assert_eq!(count(&a, a.col(key)), 0, "{key}");
    }
    // and the picture right after loading is the one after switching everything off and on
    go(&mut a, "show row \"Sketch.1\"; section on; section off; hide row \"Button 100.1\"; show row \"Button 100.1\"");
    let (again, top) = (picture(&a), a.bar_h() as usize + 100);
    let area = |px: &[u32]| px.chunks(W).skip(top).flat_map(|r| r[a.tree_w() as usize..].to_vec()).collect::<Vec<_>>();
    assert!(area(&first) == area(&again));
}

#[test]
fn drawing_into_a_hidden_open_sketch_shows_it_again() {
    let mut a = app("rect from 0 0 to 40 30; hide row Sketch.1");
    let i = a.project.find("Sketch.1").unwrap();
    assert!(!a.project.visible(i) && a.project.sketch_open());
    go(&mut a, "circle at 20 15 radius 5");
    assert!(a.project.visible(i) && a.note.contains("shown again: Sketch.1"), "{}", a.note);
    go(&mut a, "circle at 10 15 radius 3");
    assert!(!a.note.contains("shown again"), "{}", a.note);
    // a refused command changes nothing
    go(&mut a, "hide row Sketch.1");
    assert!(!a.run("circle at 20 15 radius -5") && !a.project.visible(i), "{}", a.note);
    // through the eye of the folder of its part
    let mut a = app("rect from 0 0 to 40 30; extrude height 5; move row Sketch.1 to Part.1; activate row Sketch.1; eye sketches off row Part.1");
    let i = a.project.find("Sketch.1").unwrap();
    assert!(!a.project.visible(i));
    go(&mut a, "circle at 20 15 radius 5");
    assert!(a.project.visible(i) && a.note.contains("the sketches of Part.1"), "{}", a.note);
}

/// a block seen from above and the front, and beside it a second one
const TWO: &str = "rect from 0 0 to 40 30; extrude height 20; hide row Sketch.1; newsketch; rect from 60 0 to 80 30; extrude height 20; hide row Sketch.2; activate row Part.1; view corner; view fit";

fn two(more: &str) -> App {
    let mut a = app(&format!("{TWO}; {more}"));
    a.view.turn = [[1.0, 0.0, 0.0], [0.0, 0.8, 0.6], [0.0, -0.6, 0.8]];
    a.view.middle = [40.0, 15.0, 10.0];
    a.view.zoom = 0.9;
    a
}

#[test]
fn a_selected_part_keeps_its_colour_under_a_twentieth_of_orange_with_orange_edges() {
    for theme in ["dark", "light"] {
        let mut a = two(&format!("set view.theme {theme}; set view.active_outline off; select off"));
        let (top, other, edge) = ([20.0, 22.0, 20.0], [70.0, 22.0, 20.0], [10.0, 0.0, 20.0]);
        let plain = picture(&a);
        go(&mut a, "select row Part.1");
        let (px, orange) = (picture(&a), a.col("selected_last"));
        assert_eq!(at(&a, &px, top), blend(at(&a, &plain, top), orange, 0.05), "{theme}");
        assert_ne!(at(&a, &px, top), at(&a, &plain, top));
        assert_eq!(at(&a, &px, edge), orange, "{theme}");
        assert_eq!(at(&a, &px, other), at(&a, &plain, other));
        // the opacity is a setting
        go(&mut a, "set view.selected_last_opacity 0.5");
        assert_eq!(at(&a, &picture(&a), top), blend(at(&a, &plain, top), orange, 0.5));
        go(&mut a, "set view.selected_last_opacity 0");
        assert_eq!(at(&a, &picture(&a), top), at(&a, &plain, top));
    }
}

#[test]
fn an_instance_and_what_lies_in_a_selected_assembly_look_selected() {
    let mut a = two("assembly name Frame; move row Part.2 to Frame.1; activate row Part.1; select off");
    let other = [70.0, 22.0, 20.0];
    let plain = picture(&a);
    go(&mut a, "select row Frame.1");
    let orange = a.col("selected_last");
    assert_eq!(at(&a, &picture(&a), other), blend(at(&a, &plain, other), orange, 0.05));
    go(&mut a, "select off; instance row Part.1");
    let i = a.project.nodes.len() - 1;
    let name = a.project.nodes[i].name.clone();
    go(&mut a, &format!("place row \"{name}\" dy 40; select row \"{name}\""));
    assert!(a.is_chosen(i) && !a.is_chosen(a.project.find("Part.1").unwrap()));
    let on = at(&a, &picture(&a), [20.0, 62.0, 20.0]);
    go(&mut a, "select off");
    assert_eq!(on, blend(at(&a, &picture(&a), [20.0, 62.0, 20.0]), orange, 0.05));
}

#[test]
fn a_clicked_face_alone_has_the_layer_and_a_sketch_line_is_orange() {
    let mut a = two("set view.active_outline off; select off; key v");
    // (beside the arrow that stands in the middle of the face)
    let (top, front) = ([35.0, 4.0, 20.0], [20.0, 0.0, 8.0]);
    let s = a.view.at(&top, W, 700);
    // the mouse goes away again: no hover colour
    go(&mut a, &format!("click {} {}; move 990 400", s[0], s[1]));
    assert!(a.face.is_some(), "{}", a.note);
    let (px, yellow) = (picture(&a), a.col("selected_last"));
    (a.picked, a.face) = (None, None);
    a.picks.clear();
    let plain = picture(&a);
    // only the face has a layer, not the whole part
    assert_eq!(at(&a, &px, top), blend(at(&a, &plain, top), yellow, 0.05));
    assert_eq!(at(&a, &px, front), at(&a, &plain, front));
    // a line of the open sketch
    let mut a = app("rect from 0 0 to 40 30; view top; view fit; key v");
    let s = a.px([40.0, 15.0]);
    assert_eq!(count(&a, a.col("selected")), 0);
    go(&mut a, &format!("click {} {}; move 990 400", s[0], s[1] + 20.0));
    assert!(a.is_selected(crate::app::Sel::Line(1)), "{} {s:?}", a.note);
    assert!(count(&a, a.col("selected")) > 100 && count(&a, a.col("sketch")) > 100);
}

#[test]
fn a_selected_round_body_has_an_orange_outline_where_it_has_no_edge() {
    let mut a = app("circle at 0 0 radius 10; extrude height 30; hide row Sketch.1; view fit; select row Part.1");
    a.view.turn = [[1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [0.0, -1.0, 0.0]];
    a.view.middle = [0.0, 0.0, 15.0];
    let (px, orange) = (picture(&a), a.col("selected_last"));
    let k = a.view.scale(W, 700);
    for x in [-10.0, 10.0] {
        for z in 2..28 {
            let near = (-3..=3).any(|d| at(&a, &px, [x + d as f64 / k / 2.0, 0.0, z as f64]) == orange);
            assert!(near, "{x} {z}");
        }
    }
    // in a section only the half that is shown has one
    go(&mut a, "sketch origin 0 0 15 name Cut; hide row Cut; set section.side normal; section row Cut on; select row Part.1");
    let px = picture(&a);
    let on = |z: f64| (-3..=3).any(|d| at(&a, &px, [10.0 + d as f64 / k / 2.0, 0.0, z]) == orange);
    assert!(on(10.0) && !on(20.0));
}

#[test]
fn an_older_settings_file_gets_the_new_colour() {
    let dir = std::env::temp_dir().join(format!("cadaster-selected-{}", std::process::id()));
    let path = crate::places::settings_file(&dir, "settings-interface.lua");
    for (old, want) in [("#ffffff", Settings::defaults().color("colors.selected")), ("#ff00ff", 0xff00ff)] {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, format!("colors = {{\n  sketch_selected = \"#ffffff\",\n  edge_selected = \"{old}\",\n}}\n")).unwrap();
        for _ in 0..2 {
            let s = Settings::load(&dir);
            assert!(s.problem.is_none(), "{:?}", s.problem);
            assert_eq!(s.color("colors.selected"), want);
        }
        assert!(!std::fs::read_to_string(&path).unwrap().contains("edge_selected"));
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// the pixels of the drawing area in the mark colours: selected (the last one, in yellow), active
fn marked(a: &App) -> (usize, usize) {
    (count(a, a.col("selected")) + count(a, a.col("selected_last")), count(a, a.col("active")))
}

#[test]
fn the_active_part_is_green_and_the_selected_one_orange() {
    for theme in ["dark", "light"] {
        let mut a = two(&format!("set view.theme {theme}; set view.active_outline off; select off; key v"));
        // the top of the active part, of the other one, and an edge of each
        let (top, other, edge, far) = ([20.0, 22.0, 20.0], [70.0, 22.0, 20.0], [10.0, 0.0, 20.0], [70.0, 0.0, 20.0]);
        let plain = picture(&a);
        assert_eq!(marked(&a), (0, 0), "{theme}");
        // nothing is selected: the active part is marked all the same
        go(&mut a, "set view.active_outline on");
        let (px, green, orange) = (picture(&a), a.col("active"), a.col("selected_last"));
        assert_eq!(at(&a, &px, top), blend(at(&a, &plain, top), green, 0.05), "{theme}");
        assert_eq!((at(&a, &px, edge), at(&a, &px, other)), (green, at(&a, &plain, other)), "{theme}");
        assert_eq!(marked(&a).0, 0);
        // the other one is selected
        go(&mut a, "select row Part.2");
        let px = picture(&a);
        assert_eq!((at(&a, &px, edge), at(&a, &px, far)), (green, orange), "{theme}");
        assert_eq!(at(&a, &px, other), blend(at(&a, &plain, other), orange, 0.05), "{theme}");
        // each opacity is its own
        go(&mut a, "set view.active_opacity 0.5");
        let px = picture(&a);
        assert_eq!(at(&a, &px, top), blend(at(&a, &plain, top), green, 0.5));
        assert_eq!(at(&a, &px, other), blend(at(&a, &plain, other), orange, 0.05));
        // another part becomes active, and a hidden one shows nothing
        go(&mut a, "set view.active_opacity 0.05; select off; activate row Part.2; select off");
        assert_eq!(at(&a, &picture(&a), far), green);
        go(&mut a, "hide row Part.2; select off");
        assert_eq!(marked(&a), (0, 0));
    }
}

#[test]
fn a_part_that_is_active_and_selected_follows_the_setting() {
    let mut a = two("set view.active_outline off; select off; key v");
    let (top, edge) = ([20.0, 22.0, 20.0], [10.0, 0.0, 20.0]);
    let plain = picture(&a);
    go(&mut a, "set view.active_outline on; select row Part.1");
    let (green, orange) = (a.col("active"), a.col("selected_last"));
    // both (the default): orange, with a green rim round the outline, and one layer only
    let px = picture(&a);
    assert_eq!((at(&a, &px, edge), at(&a, &px, top)), (orange, blend(at(&a, &plain, top), orange, 0.05)));
    let (o, g) = marked(&a);
    assert!(o > 300 && g > 300, "{o} {g}");
    go(&mut a, "set view.active_and_selected selected");
    let (o, g) = marked(&a);
    assert!(o > 300 && g == 0, "{o} {g}");
    go(&mut a, "set view.active_and_selected active");
    let px = picture(&a);
    assert_eq!((at(&a, &px, edge), at(&a, &px, top)), (green, blend(at(&a, &plain, top), green, 0.05)));
    let (o, g) = marked(&a);
    assert!(o == 0 && g > 300, "{o} {g}");
    // the active look switched off: a selected part looks selected, whatever the setting says
    go(&mut a, "set view.active_outline off");
    assert_eq!(at(&a, &picture(&a), edge), orange);
    assert_eq!(marked(&a).1, 0);
}

#[test]
fn the_active_part_is_not_marked_in_an_open_sketch_nor_under_one_colour_for_all_lines() {
    let mut a = two("select off; key v");
    assert!(marked(&a).1 > 300);
    go(&mut a, "set view.lines #000000");
    a.note.clear();
    let px = picture(&a);
    go(&mut a, "set view.active_outline off");
    // (the answer of `set` is a line of the picture too)
    a.note.clear();
    assert!(px == picture(&a));
    go(&mut a, "set view.active_outline on; set view.lines theme");
    assert!(marked(&a).1 > 300);
    go(&mut a, "sketch xy; select off");
    assert_eq!(marked(&a).1, 0);
}

#[test]
fn stored_old_starting_values_give_way_to_the_new_ones_once() {
    let dir = std::env::temp_dir().join(format!("cadaster-old-defaults-{}", std::process::id()));
    let path = crate::places::settings_file(&dir, "settings-interface.lua");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    let load = || {
        let s = Settings::load(&dir);
        assert!(s.problem.is_none(), "{:?}", s.problem);
        (s.color("colors.selected"), s.n("view.selected_opacity"), s)
    };
    // the file of 0.0.62, never changed
    std::fs::write(&path, "view = {\n  selected_opacity = 0.10,\n}\ncolors = {\n  selected = \"#30e070\",\n}\n").unwrap();
    let new = Settings::defaults().color("colors.selected");
    for _ in 0..2 {
        let (color, k, s) = load();
        assert_eq!((color, k, s.color("colors.active")), (new, 0.05, 0x30e070));
    }
    // the old values chosen again on purpose stay: the file knows the new settings now
    let mut s = load().2;
    s.put_checked(&dir, "colors.selected", "#30e070").unwrap();
    s.put_checked(&dir, "view.selected_opacity", "0.1").unwrap();
    let (color, k, _) = load();
    assert_eq!((color, k), (0x30e070, 0.1));
    // values of one's own in an old file stay
    std::fs::write(&path, "view = {\n  selected_opacity = 0.3,\n}\ncolors = {\n  selected = \"#ff00ff\",\n}\n").unwrap();
    let (color, k, _) = load();
    assert_eq!((color, k), (0xff00ff, 0.3));
    let _ = std::fs::remove_dir_all(&dir);
}

/// the pixels of a rectangle of the window
fn cut(px: &[u32], x: std::ops::Range<usize>, y: std::ops::Range<usize>) -> Vec<u32> {
    y.flat_map(|r| px[r * W + x.start..r * W + x.end].to_vec()).collect()
}

#[test]
fn a_tip_never_covers_the_message_lines_and_goes_with_a_click_or_a_key() {
    // (without a drawing tool: its mode tabs stand at the top right)
    let mut a = app("rect from 0 0 to 40 30; extrude height 20; key esc; key esc");
    a.tab = 0;
    let b = a.buttons().into_iter().find(|b| b.label == "Save part").expect("the button Save part");
    let (x, y) = (b.x + b.w / 2.0, b.y + b.h / 2.0);
    let (left, top) = (a.tree_w() as usize, a.bar_h() as usize + 1);
    let lines = |a: &App| cut(&picture(a), left..W, top..top + 56);
    let tip = |a: &App| cut(&picture(a), left..W, top + 56..top + 84).iter().filter(|c| **c == a.col("highlight")).count() > 100;
    for error in [false, true] {
        a.script("move 990 400").unwrap();
        a.note = String::from(if error { "! this went wrong" } else { "this went well" });
        let free = lines(&a);
        assert!(!tip(&a));
        a.script(&format!("move {x} {y}")).unwrap();
        assert!(tip(&a) && lines(&a) == free);
        // an error has the colour of a warning, a plain answer has not
        assert_eq!(free.contains(&a.col("warning")), error);
    }
    // a click: the tip is gone, also while the mouse moves on the button, until it was away
    a.script(&format!("click {x} {y}")).unwrap();
    assert!(!tip(&a) && a.note.contains("type a name"), "{}", a.note);
    a.script(&format!("move {} {y}", x + 3.0)).unwrap();
    assert!(!tip(&a));
    a.script(&format!("key esc; move 990 400; move {x} {y}")).unwrap();
    assert!(tip(&a));
    a.script("ui file.save_part; type x").unwrap();
    assert!(!tip(&a));
}

/// what the world axis points to on the screen: right, up, towards the person
fn on_screen(a: &App, axis: usize) -> [f64; 3] {
    [0, 1, 2].map(|r| a.view.turn[r][axis])
}

#[test]
fn the_corner_view_keeps_the_up_axis() {
    for (up, axis) in [('y', 1), ('z', 2)] {
        let mut a = app(&format!("up axis {up}; view left; view corner"));
        for v in ["view corner", "view front; key h", "view fit"] {
            go(&mut a, v);
            // the up axis goes straight up on the screen, and one sees the front, the right side and the top
            let u = on_screen(&a, axis);
            assert!(u[0].abs() < 1e-12 && u[1] > 0.7 && u[2] > 0.0, "{up}: {u:?}");
            assert!(on_screen(&a, 0)[2] > 0.0, "{up}");
            assert!(if up == 'y' { on_screen(&a, 2)[2] > 0.0 } else { on_screen(&a, 1)[2] < 0.0 }, "{up}");
        }
    }
    // a changed up axis turns the corner view along, also with undo; a view the person chose stays
    let mut a = app("view corner; up axis y");
    assert!(on_screen(&a, 1)[1] > 0.7);
    go(&mut a, "up axis z");
    assert!(on_screen(&a, 2)[1] > 0.7);
    go(&mut a, "undo");
    assert!(on_screen(&a, 1)[1] > 0.7);
    go(&mut a, "view top");
    let was = a.view.turn;
    go(&mut a, "up axis z");
    assert_eq!(a.view.turn, was);
}

#[test]
fn a_hidden_part_is_not_drawn() {
    let mut a = app("rect from 0 0 to 40 30; extrude height 20; part name Other; key tab; view corner; view fit; hide row \"Sketch.1\" \"Part.1\"; select off");
    let middle = |a: &App| {
        let (left, top) = (a.tree_w() as usize, a.bar_h() as usize + 100);
        picture(a).chunks(W).skip(top).take(700 - top - 70).flat_map(|r| r[left..].to_vec()).collect::<Vec<u32>>()
    };
    let nothing = middle(&a);
    // selected; a section; and a click that finds nothing
    for step in ["select row Part.1", "section on", "section off", "click 600 400"] {
        go(&mut a, step);
        assert!(middle(&a) == nothing, "after {step}");
    }
    // active
    let view = a.view.clone();
    go(&mut a, "activate row Part.1; select row Part.1");
    a.view = view;
    assert!(middle(&a) == nothing);
    // the mouse stands on an edge of it, and it is hidden under the mouse
    go(&mut a, "show row Part.1; select off; view fit");
    let e = a.view.at(&[20.0, 30.0, 20.0], W, 700);
    a.script(&format!("move {} {}", e[0], e[1])).unwrap();
    assert!(count(&a, a.col("hover_edge")) > 100);
    go(&mut a, "hide row Part.1");
    assert_eq!(count(&a, a.col("hover_edge")), 0);
}
