// the regular polygon: its three ways of a size, by numbers, by the mouse and typed
use crate::app::{App, Tool};
use crate::settings::Settings;
use std::f64::consts::PI;

fn app(cmds: &str) -> App {
    let mut a = App::new(Settings::defaults());
    a.script(&format!("size 1255 1000; {cmds}")).unwrap();
    assert!(!a.note.starts_with('!'), "{}", a.note);
    a
}

fn corners(a: &App) -> Vec<[f64; 2]> {
    let d = a.sketch_doc();
    d.lines_there().map(|i| d.line(i).0).collect()
}

fn same(a: &[[f64; 2]], b: &[[f64; 2]]) -> bool {
    a.len() == b.len() && a.iter().all(|p| b.iter().any(|q| (p[0] - q[0]).hypot(p[1] - q[1]) < 1e-5))
}

fn click(a: &mut App, p: [f64; 2]) {
    let q = a.px(p);
    a.script(&format!("click {} {}", q[0], q[1])).unwrap();
}

fn last(a: &App) -> String {
    a.project.recipe().last().cloned().unwrap_or_default()
}

#[test]
fn the_three_ways_of_a_command_give_the_same_polygon() {
    for n in [3u32, 4, 5, 6, 8] {
        let (r, half) = (10.0, PI / f64::from(n));
        let of = |size: String| corners(&app(&format!("sketch xy; ngon at 5 4 sides {n} {size} turn 20")));
        let by_corners = of(format!("corners {}", 2.0 * r));
        assert!((by_corners.iter().map(|p| (p[0] - 5.0).hypot(p[1] - 4.0)).fold(0.0, f64::max) - r).abs() < 1e-6, "{n}");
        assert!(same(&by_corners, &of(format!("across {}", 2.0 * r * half.cos()))), "{n}: across");
        assert!(same(&by_corners, &of(format!("side {}", 2.0 * r * half.sin()))), "{n}: side");
    }
    let mut a = app("sketch xy");
    assert!(!a.run("ngon sides 3 across 9 side 4"), "{}", a.note);
}

#[test]
fn by_the_mouse_in_each_way() {
    // the second click, its word of the command and the number: a side's middle 5 up, a corner 10 to the right
    for (way, to, word, size) in [(0, [0.0, 5.0], "across", 10.0), (1, [10.0, 0.0], "corners", 20.0), (2, [10.0, 0.0], "side", 17.0)] {
        let mut a = app("sketch xy; key y; set sketch.circle_step_mm 1");
        a.way.hex = way;
        a.script("set sketch.polygon_sides 3").unwrap();
        click(&mut a, [0.0, 0.0]);
        click(&mut a, to);
        let turn = if way == 0 { 30 } else { 0 };
        assert!(last(&a).starts_with(&format!("ngon at 0 0 sides 3 {word} {size} turn {turn}")), "{way}: {} | {}", last(&a), a.note);
        assert_eq!(a.way.hex, way);
        // press at the centre and drag
        let (p, q) = (a.px([30.0, 0.0]), a.px([30.0 + to[0], to[1]]));
        a.script(&format!("drag {} {} {} {}", p[0], p[1], q[0], q[1])).unwrap();
        assert!(last(&a).starts_with(&format!("ngon at 30 0 sides 3 {word} {size} turn {turn}")), "{way}: {} | {}", last(&a), a.note);
    }
}

#[test]
fn typed_in_each_way_and_the_word_at_the_mouse() {
    for (way, word) in [(0, "across 9.6"), (1, "corners 9.6"), (2, "side 9.6")] {
        let mut a = app("sketch xy; key y");
        a.way.hex = way;
        click(&mut a, [0.0, 0.0]);
        for c in "9.6\t\t5\n".chars() {
            a.key(c);
        }
        assert!(last(&a).starts_with(&format!("ngon at 0 0 sides 5 {word} turn 36")), "{way}: {} | {}", last(&a), a.note);
        assert_eq!(a.tool, Tool::Hex);
    }
    let mut a = app("sketch xy; key y");
    a.way.hex = 2;
    let q = a.px([12.0, 0.0]);
    click(&mut a, [0.0, 0.0]);
    a.script(&format!("move {} {}", q[0], q[1])).unwrap();
    let p = a.polygon([0.0, 0.0], [12.0, 0.0]);
    assert_eq!(a.polygon_words(&p), "6 vertices, side 12, turned 0");
}
