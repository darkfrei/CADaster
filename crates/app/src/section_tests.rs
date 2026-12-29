// a sketch is hidden by the bodies (sketch.through), the section by any sketch, and the setting
// model.keep_tool (section.rs)
use crate::app::{App, On};
use crate::settings::Settings;

fn app(script: &str) -> App {
    let mut a = App::new(Settings::defaults());
    a.script(&format!("size 1000 700; {script}")).unwrap();
    assert!(!a.note.starts_with('!'), "{script}: {}", a.note);
    a
}

fn ok(a: &mut App, lines: &[&str]) {
    for l in lines {
        assert!(a.run(l), "{l}: {}", a.note);
    }
}

fn picture(a: &App) -> Vec<u32> {
    let c = a.frame();
    let mut px = vec![0; c.w * c.h];
    crate::soft::paint(&c, &mut px);
    px
}

/// pixels of a colour in the drawing area (not in the tree or the ribbon)
fn count(a: &App, key: &str) -> usize {
    let (left, top, color) = (a.tree_w() as usize, a.bar_h() as usize + 70, a.col(key));
    picture(a).chunks(a.size.0).skip(top).take(a.size.1 - top - 70).map(|r| r[left..].iter().filter(|p| **p == color).count()).sum()
}

fn row(a: &App, name: &str) -> usize {
    a.project.find(name).unwrap()
}

/// a block 40 x 30 x 20 whose own sketch is hidden, and a rectangle at this height over its bottom
fn block(z: f64) -> App {
    app(&format!("rect from 0 0 to 40 30; extrude height 20; hide row Sketch.1; sketch origin 0 0 {z} name In; rect from 8 8 to 30 22; view corner; view fit"))
}

#[test]
fn a_sketch_inside_a_body_is_not_seen_through_it() {
    let mut a = block(10.0);
    // open and drawn in, open beside the bodies, closed
    for step in ["", "key v", "activate row Part.1"] {
        a.script(step).unwrap();
        ok(&mut a, &["set sketch.through off"]);
        assert_eq!(count(&a, "sketch"), 0, "after \"{step}\"");
        let texts = count(&a, "text_dim");
        ok(&mut a, &["set sketch.through on"]);
        assert!(count(&a, "sketch") > 300, "after \"{step}\"");
        assert!(count(&a, "text_dim") >= texts);
    }
    ok(&mut a, &["set sketch.through off"]);
    // from every side
    for v in ["front", "back", "left", "right", "top", "bottom"] {
        ok(&mut a, &[&format!("view {v}")]);
        assert_eq!(count(&a, "sketch"), 0, "{v}");
    }
    // a click in the middle of the block takes the block, not the line behind its face
    ok(&mut a, &["view corner"]);
    let i = row(&a, "In");
    let (_, p, q) = *a.sketch_lines().iter().find(|l| l.0 == i).unwrap();
    let s = a.view.at(&[0, 1, 2].map(|k| (p[k] + q[k]) / 2.0), 1000, 700);
    a.script(&format!("click {} {}", s[0], s[1])).unwrap();
    assert_eq!(a.picked, Some(row(&a, "Part.1")));
}

#[test]
fn a_line_on_a_face_shows_and_one_just_below_it_does_not() {
    let (mut on, mut below) = (block(20.0), block(19.95));
    // seen from many sides, up to 78 degrees from the normal of the face
    for (turn, tip) in [(0.0, 0.0), (0.4, 0.3), (-0.55, 0.4), (0.9, 0.9), (0.1, 1.2), (1.0, -0.7), (0.0, -1.36)] {
        for zoom in [0.5, 1.0, 3.0] {
            for a in [&mut on, &mut below] {
                a.view.turn = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
                a.view.drag(turn, tip);
                a.view.zoom = zoom;
                a.view.middle = [19.0, 15.0, 20.0];
            }
            let shown = count(&on, "sketch");
            assert_eq!(count(&below, "sketch"), 0, "turned {turn} {tip}, zoom {zoom}");
            ok(&mut on, &["set sketch.through on"]);
            let all = count(&on, "sketch");
            ok(&mut on, &["set sketch.through off"]);
            // (small lines on top of all have smooth edges: fewer pixels of the full colour)
            assert!(all > 60 && shown >= all, "turned {turn} {tip}, zoom {zoom}: {shown} of {all}");
        }
    }
    // the size labels lie on the face too, whole
    on.script("view corner; view fit").unwrap();
    let shown = count(&on, "text_dim");
    ok(&mut on, &["set sketch.through on"]);
    assert_eq!(count(&on, "text_dim"), shown);
}

#[test]
fn a_sketch_line_on_an_edge_of_the_body_is_seen() {
    let mut a = app("rect from 5 5 to 40 30; extrude height -20; view fit");
    // straight at the sketch, and along its plane, where its lines are the upper edge of the block
    for (turn, part) in [([[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]], 100), ([[1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [0.0, -1.0, 0.0]], 90)] {
        a.view.turn = turn;
        ok(&mut a, &["set sketch.through on"]);
        let all = count(&a, "sketch");
        ok(&mut a, &["set sketch.through off"]);
        assert!(all > 300 && count(&a, "sketch") * 100 >= all * part, "{} of {all}", count(&a, "sketch"));
    }
}

/// the farthest and the nearest depth of what is drawn of the bodies
fn depths(a: &App) -> (f32, f32) {
    let c = a.frame();
    c.solid.chunks(6).fold((f32::MAX, f32::MIN), |(l, h), v| (l.min(v[2]), h.max(v[2])))
}

#[test]
fn any_sketch_is_the_plane_of_the_section_and_flip_shows_the_other_half() {
    let mut a = block(5.0);
    ok(&mut a, &["sketch origin 20 0 0 x_axis 0 1 0 y_axis 0 0 1 normal 1 0 0 name Side", "activate row Part.1", "view top"]);
    a.view.turn = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    let k = a.view.scale(1000, 700) as f32;
    let z0 = a.view.at(&[0.0; 3], 1000, 700)[2] as f32;
    let near = |x: (f32, f32), lo: f32, hi: f32| (x.0 - z0 - lo * k).abs() < 0.1 && (x.1 - z0 - hi * k).abs() < 0.1;
    assert!(near(depths(&a), 0.0, 20.0));
    // no sketch is open; the section goes by In at Z = 5: the half towards the viewer is away
    ok(&mut a, &["section row In on"]);
    assert!(a.section && a.project.open == crate::project::NONE && a.section_node() == Some(row(&a, "In")));
    assert!(near(depths(&a), 0.0, 5.0), "{:?}", depths(&a));
    assert!(count(&a, "sketch") > 300, "the sketch is seen in the opened body");
    ok(&mut a, &["section flip"]);
    assert!(near(depths(&a), 5.0, 20.0), "{:?}", depths(&a));
    // that half stays when the view turns; the default follows the viewer
    ok(&mut a, &["view flip"]);
    let z0 = a.view.at(&[0.0; 3], 1000, 700)[2] as f32;
    let d = depths(&a);
    assert!((d.0 - z0 + 20.0 * k).abs() < 0.1 && (d.1 - z0 + 5.0 * k).abs() < 0.1, "{d:?}");
    ok(&mut a, &["section on row In"]);
    let d = depths(&a);
    assert!((d.0 - z0 + 20.0 * k).abs() < 0.1 && (d.1 - z0 + 5.0 * k).abs() < 0.1, "{d:?}");
    // one section at a time: another sketch takes over; its plane is X = 20
    let wide = |a: &App| {
        let (x, at) = (a.frame().solid.chunks(6).map(|v| v[0]).collect::<Vec<_>>(), |x: f64| a.view.at(&[x, 0.0, 0.0], 1000, 700)[0] as f32);
        let (lo, hi) = x.iter().fold((f32::MAX, f32::MIN), |(l, h), v| (l.min(*v), h.max(*v)));
        [0.0, 20.0, 40.0].map(|m| (lo - at(m)).abs() < 0.1 || (hi - at(m)).abs() < 0.1)
    };
    ok(&mut a, &["view flip", "section row Side on"]);
    assert_eq!(a.section_node(), Some(row(&a, "Side")));
    let one = wide(&a);
    ok(&mut a, &["section flip"]);
    let other = wide(&a);
    assert!([one, other].contains(&[true, true, false]) && [one, other].contains(&[false, true, true]), "{one:?} {other:?}");
    assert!(!a.run("section row In off") && a.note.contains("Side"), "{}", a.note);
    ok(&mut a, &["section off"]);
    assert!((depths(&a).1 - depths(&a).0 - 20.0 * k).abs() < 0.1);
    // refusals: a part, a row that is not there, two words
    for (line, why) in [("section row Part.1 on", "not a sketch"), ("section row Nothing on", "no row named"), ("section on off", "one of")] {
        assert!(!a.run(line) && a.note.starts_with('!') && a.note.contains(why), "{line}: {}", a.note);
    }
}

#[test]
fn the_default_half_is_a_setting() {
    let mut a = block(5.0);
    ok(&mut a, &["activate row Part.1"]);
    a.view.turn = [[1.0, 0.0, 0.0], [0.0, -1.0, 0.0], [0.0, 0.0, -1.0]]; // from below
    let side = |a: &App| a.section_plane().1[2];
    for (value, want, flipped) in [("towards_viewer", -1.0, 1.0), ("normal", 1.0, -1.0), ("against", -1.0, 1.0)] {
        ok(&mut a, &[&format!("set section.side {value}"), "section row In on"]);
        assert_eq!(side(&a), want, "{value}");
        ok(&mut a, &["section flip"]);
        assert_eq!(side(&a), flipped, "{value}");
        // flip is for this section only
        ok(&mut a, &["section off", "section row In on"]);
        assert_eq!(side(&a), want, "{value}");
        assert_eq!(a.set.s("section.side"), value);
    }
    assert!(!a.run("set section.side left") && a.note.contains("towards_viewer, normal, against"), "{}", a.note);
}

#[test]
fn a_section_is_a_view_not_a_step() {
    let mut a = block(5.0);
    let log = a.project.recipe().to_vec();
    ok(&mut a, &["section row In on", "section flip", "section switch", "section row In switch"]);
    assert_eq!(a.project.recipe(), &log[..]);
    // it survives undo, also of the step before; and a new name of its sketch
    ok(&mut a, &["extrude height 2 ", "undo", "rename row In to Deep"]);
    assert_eq!(a.section_node(), Some(row(&a, "Deep")));
    ok(&mut a, &["undo"]);
    assert_eq!(a.section_node(), Some(row(&a, "In")));
    // the sketch goes away: no section
    ok(&mut a, &["delete row In"]);
    assert!(!a.section && a.note.contains("is off"), "{}", a.note);
    // a project read again has none
    let mut b = App::new(Settings::defaults());
    b.load(&a.project_text()).unwrap();
    assert!(!b.section);
}

#[test]
fn the_menu_the_switch_in_the_tree_and_the_key_do_the_same() {
    let mut a = block(5.0);
    let on = On::Node(row(&a, "In"));
    let has = |a: &App, l: &str| a.menu_items(on).iter().any(|m| m == l);
    assert!(has(&a, "Section here") && has(&a, "Flip section"));
    a.menu_do(on, "Section here");
    assert!(a.section && has(&a, "Section off"));
    a.menu_do(on, "Flip section");
    assert_eq!(a.section_side, Some(1.0).map(|x: f64| if a.view.turn[2][2] > 0.0 { -x } else { x }));
    a.menu_do(on, "Section off");
    assert!(!a.section);
    // F3: the open sketch
    a.script("key !").unwrap();
    assert_eq!(a.section_node(), Some(row(&a, "In")));
    a.script("key !").unwrap();
    assert!(!a.section);
    // the switch at the right edge of the row of a sketch that is not open
    ok(&mut a, &["activate row Part.1"]);
    let n = a.rows().iter().position(|r| r.row == row(&a, "In")).unwrap();
    let y = a.bar_h() + 8.0 + (n as f64 + 1.5) * a.row_h();
    let x = a.tree_w() - 12.0;
    a.script(&format!("click {x} {y}")).unwrap();
    assert_eq!(a.section_node(), Some(row(&a, "In")));
    assert_eq!(a.project.open, crate::project::NONE);
    a.script(&format!("click {x} {y}")).unwrap();
    assert!(!a.section);
    // a right click on a line that is seen opens the menu of the sketch
    ok(&mut a, &["section row In on"]);
    let i = row(&a, "In");
    let (_, p, q) = *a.sketch_lines().iter().find(|l| l.0 == i).unwrap();
    let s = a.view.at(&[0, 1, 2].map(|k| (p[k] + q[k]) / 2.0), 1000, 700);
    a.script(&format!("key v; rclick {} {}", s[0], s[1])).unwrap();
    assert!(matches!(a.menu, Some((On::Node(n), ..)) if n == i));
}

#[test]
fn a_long_name_ends_before_the_section_switch() {
    let mut a = app("sketch xy name \"Button 100 outline and more of it\"; rect from 0 0 to 10 10");
    let n = a.rows().len() as f64;
    let (x0, y0) = (a.tree_w() as usize - 28, (a.bar_h() + 8.0 + n * a.row_h()) as usize);
    let words = |a: &App| {
        let (px, ink) = (picture(a), [a.col("text"), a.col("text_dim")]);
        (y0..y0 + a.row_h() as usize - 3).flat_map(|y| (x0..x0 + 3).map(move |x| (x, y))).filter(|(x, y)| ink.contains(&px[y * a.size.0 + x])).count()
    };
    assert_eq!(words(&a), 0);
    a.tree_scroll.0 = 40.0;
    assert_eq!(words(&a), 0);
}

#[test]
fn the_settings_are_checked_and_listed() {
    let mut a = app("");
    for (key, first, other) in [("sketch.through", "off", "on"), ("section.side", "towards_viewer", "normal"), ("model.keep_tool", "off", "on")] {
        assert_eq!(a.set.s(key), first);
        assert!(Settings::all().any(|d| d.0 == key && d.1 == first && d.2.contains(&format!("set {key} "))));
        a.script(&format!("set {key} {other}")).unwrap();
        assert_eq!(a.set.s(key), other, "{}", a.note);
        a.script(&format!("set {key} maybe")).unwrap();
        assert!(a.note.starts_with('!') && a.note.contains(first), "{}", a.note);
        assert_eq!(a.set.s(key), other);
        assert_eq!(crate::settings_window::check_value(key, first, other), Ok(other.to_string()));
    }
    assert!(a.project.recipe().is_empty());
}

#[test]
fn the_log_says_whether_the_other_part_was_hidden() {
    const TWO: &str = "rect from 0 0 to 40 30; extrude height 20; newsketch; circle at 20 15 radius 5; extrude height 30";
    let shown = |a: &App, n: &str| a.project.nodes[row(a, n)].shown;
    let again = |a: &App, keep: &str| {
        let mut b = App::new(Settings::defaults());
        ok(&mut b, &[&format!("set model.keep_tool {keep}")]);
        b.load(&a.project_text()).unwrap();
        b
    };
    for word in ["cut row Part.1 by Part.2", "fuse row Part.1 with Part.2", "common row Part.1 with Part.2"] {
        for (keep, seen) in [("on", true), ("off", false)] {
            let mut a = app(&format!("{TWO}; set model.keep_tool {keep}; {word}"));
            assert_eq!(shown(&a, "Part.2"), seen, "{word}: {}", a.note);
            assert!(shown(&a, "Part.1") && a.note.contains(if seen { "stays shown" } else { "is hidden" }), "{}", a.note);
            assert_eq!(a.project.recipe().last().unwrap().ends_with(" hide_tool make_active"), !seen);
            // read by a program with the other setting, and by undo of a later step: the same
            for other in ["on", "off"] {
                assert_eq!(shown(&again(&a, other), "Part.2"), seen, "{word}, read with {other}");
            }
            ok(&mut a, &["set model.keep_tool on", "part name Later", "undo"]);
            assert_eq!(shown(&a, "Part.2"), seen);
            ok(&mut a, &["set model.keep_tool off", "part name Later", "undo", "undo"]);
            assert!(shown(&a, "Part.2"));
        }
    }
    // the sheet box hides its block; asking for the proposal does not
    let mut a = app("rect from 0 0 to 200 100; extrude height 50; set model.keep_tool off; sheet.box part Part.1 base bottom open top thickness 2 radius 3 k 0.4 propose");
    assert!(shown(&a, "Part.1"));
    ok(&mut a, &["sheet.box part Part.1 base bottom open top"]);
    assert!(!shown(&a, "Part.1") && a.note.contains("is hidden"), "{}", a.note);
    assert!(!shown(&again(&a, "on"), "Part.1"));
    // the word may be typed as well
    let a = app(&format!("{TWO}; cut row Part.1 by Part.2 hide_tool"));
    assert!(!shown(&a, "Part.2"));
}
