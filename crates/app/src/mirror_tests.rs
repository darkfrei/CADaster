// mirror images of pieces of a sketch: what the command makes, that nothing is tied, and the tool both ways round
use super::*;
use crate::settings::Settings;

type P = [f64; 2];

// helper lines 0 and 1 came with the sketch, along its X and its Y
fn app(cmds: &str) -> App {
    let mut a = App::new(Settings::defaults());
    a.script(&format!("size 1255 1000; ui sketch.xy; {cmds}; key v")).unwrap();
    assert!(!a.note.starts_with('!'), "{}", a.note);
    a
}

fn click(a: &mut App, p: P) {
    let q = a.px(p);
    a.script(&format!("click {} {}", q[0], q[1])).unwrap();
}

fn last(a: &App) -> String {
    a.project.recipe().last().cloned().unwrap_or_default()
}

fn line(a: &App, i: usize) -> (P, P) {
    a.sketch_doc().line(i)
}

/// the text of the project gives the same pieces again
fn stays(a: &App) {
    let mut b = App::new(Settings::defaults());
    b.load(&a.project_text()).unwrap();
    let all = |a: &App| {
        let d = a.sketch_doc();
        (d.lines_there().map(|i| (d.line(i), d.line_state(i), d.arc_radius(i))).collect::<Vec<_>>(), d.circles_there().map(|i| d.circle(i)).collect::<Vec<_>>(), d.helpers())
    };
    assert_eq!(all(a), all(&b));
}

#[test]
fn a_half_outline_and_its_image_are_one_outline() {
    // the right half, open, with both ends on the axis Y; an arc in it
    let mut a = app("chain points 0 0 20 0 arc 20 10 around 20 5 left points 0 10");
    assert!(a.run("mirrorpiece line 0 1 2 about helper 1"), "{}", a.note);
    // (the image runs back: the two are one closed outline)
    assert_eq!((line(&a, 3), line(&a, 4), line(&a, 5)), (([0.0, 10.0], [-20.0, 10.0]), ([-20.0, 10.0], [-20.0, 0.0]), ([-20.0, 0.0], [0.0, 0.0])));
    // the arc turns the other way: it bulges outward as its original does
    let far = |i: usize| a.sketch_doc().line_points(i).iter().map(|p| p[0].abs()).fold(0.0, f64::max);
    assert!((far(1) - 25.0).abs() < 0.02 && (far(4) - 25.0).abs() < 0.02, "{} {}", far(1), far(4));
    stays(&a);
    // one step back takes all of it away
    assert!(a.run("undo") && a.sketch_doc().lines_there().count() == 3 && a.run("mirrorpiece line 0 1 2 about helper 1"), "{}", a.note);
    assert!(a.run("extrude height 10"), "{}", a.note);
    let volume = (0..a.project.nodes.len()).find_map(|i| a.part_of(i)).unwrap().volume;
    let want = (40.0 * 10.0 + std::f64::consts::PI * 25.0) * 10.0;
    assert!((volume - want).abs() < 1e-3 * want, "{volume} {want}");
}

#[test]
fn half_an_outline_with_a_hole_is_pulled_whole_by_a_plain_line() {
    let mut a = app("line from 60 0 to 60 9; chain points 0 0 20 0 20 10 0 10; circle at 10 5 radius 2; mirrorpiece line 1 2 3 circle 0 about helper 1");
    assert!(a.run("make height 3"), "{}", a.note);
    let v = (0..a.project.nodes.len()).find_map(|i| a.part_of(i)).unwrap().volume;
    assert!((v - 3.0 * (400.0 - 2.0 * std::f64::consts::PI * 4.0)).abs() < 1e-6, "{v}");
    stays(&a);
    // the two halves move by themselves all the same, and a line of the image goes alone
    assert!(a.run("movepiece line 5 by -4 0") && line(&a, 2) == ([20.0, 0.0], [20.0, 10.0]) && line(&a, 5).0[0] == -24.0, "{}", a.note);
    assert!(a.run("delete line 5") && a.sketch_doc().line_there(2));
    // what does not close says what it encloses
    let mut a = app("line from 0 0 to 20 0; line from 20 0 to 20 10; line from 20 10 to 0 0");
    assert!(!a.run("make height 3") && a.note.contains("enclose region") && a.note.contains("name what is taken"), "{}", a.note);
}

#[test]
fn every_kind_is_mirrored_and_nothing_ties_it() {
    let mut a = app("rect from 10 5 to 30 25; circle at 20 15 radius 4; line from 10 30 to 30 40 aux; aux at 0 50 dir 1 0; line from 40 0 to 40 60");
    // (rect 0..3, auxiliary 4, line 5; helper line 2 is level at 50)
    assert!(a.run("mirrorpiece line 0 1 2 3 4 circle 0 helper 0 2 about line 5"), "{}", a.note);
    assert!(a.note.contains("new lines 6, 7, 8, 9, 10 and circle 1") && a.note.contains("not drawn twice") && a.note.contains("helper lines 0, 2"), "{}", a.note);
    let d = a.sketch_doc();
    assert_eq!((d.line(6), d.circle(1), d.line(10), d.line_state(10), d.line_state(6)), (([70.0, 5.0], [50.0, 5.0]), ([60.0, 15.0], 4.0), ([70.0, 30.0], [50.0, 40.0]), 1, 0));
    assert_eq!(d.helpers().len(), 3);
    stays(&a);
    // the original moves, the image stays; the image goes, the original stays
    assert!(a.run("movepiece line 1 circle 0 by 3 0") && line(&a, 7) == ([50.0, 5.0], [50.0, 25.0]) && a.sketch_doc().circle(1).0 == [60.0, 15.0]);
    assert!(a.run("delete line 6 7 circle 1") && a.sketch_doc().line_there(0) && a.sketch_doc().circle_there(0));
    // helper lines about a slanted one: the image of the axis X is the axis Y, which is there already
    let mut a = app("aux at 0 0 dir 1 1; aux at 0 7 dir 1 0");
    assert!(a.run("mirrorpiece helper 0 3 about helper 2"), "{}", a.note);
    assert!(a.note.contains("made 1, left out as doubles 1") && a.sketch_doc().helpers().len() == 5, "{}", a.note);
    let h = a.sketch_doc().helper(4).unwrap();
    assert!(h.0[0] == 7.0 && h.1[0].abs() < 1e-9 && h.1[1].abs() == 1.0, "{h:?}");
    // a curve
    let mut a = app("spline points 10 0 20 15 30 5");
    assert!(a.run("mirrorpiece line 0 1 about helper 1"), "{}", a.note);
    assert_eq!((line(&a, 2), a.sketch_doc().curve_kind(2).is_some()), (([-10.0, 0.0], [-20.0, 15.0]), true));
    let (p, q) = (a.sketch_doc().line_points(1), a.sketch_doc().line_points(3));
    assert!(p.iter().zip(&q).all(|(p, q)| (p[0] + q[0]).abs() < 1e-6 && (p[1] - q[1]).abs() < 1e-6));
    stays(&a);
}

#[test]
fn what_cannot_be_mirrored_says_why() {
    let mut a = app("circle at 0 0 radius 5; chain points 10 0 30 0 arc 40 10 around 30 10 left; line from -8 20 to 8 20");
    let n = a.project.recipe().len();
    for (text, why) in [
        ("mirrorpiece circle 0 about helper 0", "nothing to add"),
        ("mirrorpiece line 2 about helper 1", "nothing to add"),
        ("mirrorpiece line 0 about line 1", "straight"),
        ("mirrorpiece line 9 about helper 1", "there is no line 9"),
        ("mirrorpiece line 0 about helper 9", "there is no helper line 9"),
        ("mirrorpiece line 0", "about is missing"),
        ("mirrorpiece about line 0", "say what"),
        ("mirrorpiece line 0 about circle 0", "about names one line"),
    ] {
        assert!(!a.run(text) && a.note.contains(why), "{text}: {}", a.note);
    }
    assert_eq!(a.project.recipe().len(), n);
}

#[test]
fn the_tool_with_the_pieces_picked_before_and_after() {
    for set in ["default", "direct"] {
        // picked first: the next click is the mirror line
        let mut a = app(&format!("ribbon set {set}; rect from 10 5 to 30 25"));
        click(&mut a, [20.0, 5.0]);
        a.ctrl = true;
        click(&mut a, [30.0, 12.0]);
        a.ctrl = false;
        a.script("ui sketch.mirror").unwrap();
        assert!(a.tool == Tool::Mirror && a.mirror_line && a.note.contains("they are mirrored about"), "{set}: {}", a.note);
        // an empty place is no line; the pieces stay picked
        click(&mut a, [50.0, 40.0]);
        assert!(a.note.starts_with("! no line") && a.selected_things().len() == 2, "{}", a.note);
        let q = a.px([0.0, 33.0]);
        a.script(&format!("move {} {}", q[0], q[1])).unwrap();
        assert_eq!(a.hover_sel, Sel::Helper(1));
        a.frame();
        click(&mut a, [0.0, 33.0]);
        assert_eq!(last(&a), "mirrorpiece line 0 1 about helper 1", "{}", a.note);
        assert_eq!((a.tool, a.selected_things()), (Tool::Select, vec![Sel::Line(4), Sel::Line(5)]));
        assert_eq!(line(&a, 4), ([-10.0, 5.0], [-30.0, 5.0]));
    }
    // the tool first
    let mut a = app("rect from 10 5 to 30 25; circle at 50 15 radius 5; line from 70 0 to 70 40");
    a.script("ui sketch.mirror").unwrap();
    assert!(!a.mirror_line && a.note.starts_with("Click the lines"), "{}", a.note);
    a.key('\n');
    assert!(a.note.starts_with("! nothing is picked"));
    click(&mut a, [55.0, 15.0]);
    click(&mut a, [20.0, 5.0]);
    click(&mut a, [20.0, 5.0]);
    assert_eq!(a.selected_things(), [Sel::Circle(0)], "{}", a.note);
    a.frame();
    a.key('\n');
    click(&mut a, [70.0, 30.0]);
    assert_eq!(last(&a), "mirrorpiece circle 0 about line 4", "{}", a.note);
    assert_eq!(a.sketch_doc().circle(1).0, [90.0, 15.0]);
    // its tab, the menu of a piece, and Esc
    click(&mut a, [20.0, 5.0]);
    assert!(a.piece_menu().iter().any(|m| m == MENU_MIRROR));
    a.piece_menu_do(MENU_MIRROR);
    let (x, y, _) = a.mirror_box().unwrap();
    let b = mode_tabs(x, y + 27.0, &STEPS).0[0];
    a.script(&format!("click {} {}", b.0 + 4.0, b.1 + 4.0)).unwrap();
    assert!(!a.mirror_line && a.selected_things() == [Sel::Line(0)], "{}", a.note);
    a.key('\x1b');
    assert!(a.tool == Tool::Select);
}

// the owner's case: one quarter of a field of 3 x 3 circles (on the crossing, one on each axis, one in the corner)
const QUARTER: &str = "circle at 0 0 radius 3; circle at 10 0 radius 3; circle at 0 10 radius 3; circle at 10 10 radius 3";

fn count(a: &App) -> (usize, usize) {
    (a.sketch_doc().lines_there().count(), a.sketch_doc().circles_there().count())
}

fn bodies(a: &App) -> Vec<f64> {
    (0..a.project.nodes.len()).filter_map(|i| a.part_of(i)).map(|p| p.volume).collect()
}

/// no two circles lie on each other
fn no_double(a: &App) {
    let d = a.sketch_doc();
    let all: Vec<_> = d.circles_there().map(|i| d.circle(i)).collect();
    for (i, p) in all.iter().enumerate() {
        assert!(all[..i].iter().all(|q| (p.0[0] - q.0[0]).hypot(p.0[1] - q.0[1]) > 1e-6), "{all:?}");
    }
}

#[test]
fn two_mirror_lines_make_every_place_once() {
    let mut a = app(QUARTER);
    assert!(a.run("mirrorpiece circle 0 1 2 3 about helper 0 about helper 1"), "{}", a.note);
    assert!(a.note.contains("helper lines 0 and 1") && a.note.contains("made 5, left out as doubles 7"), "{}", a.note);
    assert_eq!(count(&a), (0, 9));
    no_double(&a);
    assert_eq!(last(&a), "mirrorpiece circle 0 1 2 3 about helper 0 about helper 1");
    stays(&a);
    // said again, all is there already
    assert!(!a.run("mirrorpiece circle 0 1 2 3 about helper 0 about helper 1") && a.note.contains("12 left out as doubles"), "{}", a.note);
    // in a plate: nine holes
    assert!(a.run("rect from -20 -20 to 20 20") && a.run("extrude height 2"), "{}", a.note);
    let want = 2.0 * (1600.0 - 9.0 * std::f64::consts::PI * 9.0);
    assert!((bodies(&a)[0] - want).abs() < 1e-3 * want, "{:?} {want}", bodies(&a));
}

#[test]
fn one_line_leaves_out_what_is_there() {
    // a circle on the line, one beside it that has its image already, one that has none
    let mut a = app("circle at 0 5 radius 2; circle at 10 0 radius 2; circle at -10 0 radius 2; circle at 10 8 radius 2");
    assert!(a.run("mirrorpiece circle 0 1 3 about helper 1"), "{}", a.note);
    assert!(a.note.contains("made 1, left out as doubles 2") && a.note.contains("on a mirror line: circle 0"), "{}", a.note);
    assert_eq!(count(&a), (0, 5));
    no_double(&a);
    // another size in the same place is no double, nor is a circle where only an auxiliary one stands
    let mut a = app("circle at 10 0 radius 2; circle at -10 0 radius 3; circle at 10 9 radius 2; circle at -10 9 radius 2 aux");
    assert!(a.run("mirrorpiece circle 0 2 about helper 1") && a.note.contains("made 2, left out as doubles 0"), "{}", a.note);
}

#[test]
fn a_line_named_twice_counts_once() {
    let mut a = app("circle at 5 5 radius 2; line from 0 -30 to 0 30");
    assert!(a.run("mirrorpiece circle 0 about helper 1 about helper 1"), "{}", a.note);
    assert_eq!((last(&a).as_str(), count(&a).1), ("mirrorpiece circle 0 about helper 1", 2));
    // a drawn line that lies on the helper line is the same mirror
    let mut a = app("circle at 5 5 radius 2; line from 0 -30 to 0 30");
    assert!(a.run("mirrorpiece circle 0 about line 0 about helper 1") && a.note.contains("about line 0:") && count(&a).1 == 2, "{}", a.note);
}

#[test]
fn a_quarter_and_a_half_outline_close_about_two_lines() {
    let ring = std::f64::consts::PI * 100.0;
    // a quarter of a circle, open, from one axis to the other
    let mut a = app("chain points 10 0 arc 0 10 around 0 0 left");
    assert!(a.run("mirrorpiece line 0 about helper 0 about helper 1"), "{}", a.note);
    assert!(a.note.contains("made 3, left out as doubles 0") && count(&a) == (4, 0), "{}", a.note);
    stays(&a);
    assert!(a.run("extrude height 10"), "{}", a.note);
    assert!((bodies(&a)[0] - ring * 10.0).abs() < 1e-3 * ring * 10.0, "{:?}", bodies(&a));
    // a half that ends on one of the two: the other mirror has all its images there already
    let mut a = app("chain points 10 0 10 5 -10 5 -10 0");
    assert!(a.run("mirrorpiece line 0 1 2 about helper 0 about helper 1"), "{}", a.note);
    assert!(a.note.contains("made 3, left out as doubles 6") && count(&a) == (6, 0), "{}", a.note);
    assert!(a.run("extrude height 10") && (bodies(&a)[0] - 2000.0).abs() < 1e-6, "{} {:?}", a.note, bodies(&a));
    // the same half about one line, as it always was
    let mut a = app("chain points 10 0 10 5 -10 5 -10 0");
    assert!(a.run("mirrorpiece line 0 1 2 about helper 0") && a.run("extrude height 10") && (bodies(&a)[0] - 2000.0).abs() < 1e-6, "{}", a.note);
}

#[test]
fn lines_at_60_degrees_and_at_other_angles() {
    // 60: the group of the two has six places
    let mut a = app("aux at 0 0 dir 0.5 0.8660254037844386; circle at 20 5 radius 2");
    assert!(a.run("mirrorpiece circle 0 about helper 0 about helper 2"), "{}", a.note);
    assert!(a.note.contains("made 5, left out as doubles 0") && !a.note.contains("repeat"), "{}", a.note);
    let d = a.sketch_doc();
    assert!(d.circles_there().all(|i| (d.circle(i).0[0].hypot(d.circle(i).0[1]) - 425f64.sqrt()).abs() < 1e-6));
    no_double(&a);
    // no 180/n: the two and both
    let mut a = app("aux at 0 0 dir 0.6 0.8; circle at 20 5 radius 2");
    assert!(a.run("mirrorpiece circle 0 about helper 0 about helper 2") && a.note.contains("made 3") && a.note.contains("no multiple of 180/n"), "{}", a.note);
    // parallel
    let mut a = app("aux at 10 0 dir 0 1; circle at 2 5 radius 1");
    assert!(a.run("mirrorpiece circle 0 about helper 1 about helper 2") && a.note.contains("made 3") && a.note.contains("parallel"), "{}", a.note);
    // three lines that do not go through one point
    assert!(!a.run("mirrorpiece circle 0 about helper 0 about helper 1 about helper 2") && a.note.contains("repeat for ever"), "{}", a.note);
    // three through one point: the diagonal too, eight places
    let mut a = app("aux at 0 0 dir 1 1; circle at 20 5 radius 2");
    assert!(a.run("mirrorpiece circle 0 about helper 0 about helper 1 about helper 2") && a.note.contains("made 7"), "{}", a.note);
}

#[test]
fn the_tool_takes_several_lines() {
    let mut a = app(QUARTER);
    a.script("ui sketch.mirror; ").unwrap();
    for p in [[3.0, 0.0], [13.0, 0.0], [3.0, 10.0], [13.0, 10.0]] {
        click(&mut a, p);
    }
    a.key('\n');
    let press = |a: &mut App, name: &str| {
        let b = a.mirror_buttons().into_iter().find(|b| b.3 == name).expect("the button");
        a.script(&format!("click {} {}", b.0 + 4.0, b.1 + 4.0)).unwrap();
    };
    press(&mut a, "Several lines");
    a.key('\n');
    assert!(a.note.starts_with("! no mirror line"), "{}", a.note);
    let n = a.project.recipe().len();
    // helper line 0 runs along X, helper line 1 along Y; one is taken, let go and taken again
    click(&mut a, [25.0, 0.0]);
    click(&mut a, [0.0, 25.0]);
    click(&mut a, [0.0, 25.0]);
    assert!(a.note.starts_with("1 mirror line taken"), "{}", a.note);
    click(&mut a, [0.0, 25.0]);
    assert!(a.note.starts_with("2 mirror lines taken") && a.project.recipe().len() == n, "{}", a.note);
    a.frame();
    press(&mut a, "OK");
    assert_eq!(last(&a), "mirrorpiece circle 0 1 2 3 about helper 0 about helper 1", "{}", a.note);
    assert_eq!((a.tool, count(&a).1, a.selected_things().len()), (Tool::Select, 9, 5));
    // Ctrl on the first line begins the same, without the button
    assert!(a.run("undo"));
    a.script("key esc; ui sketch.mirror").unwrap();
    click(&mut a, [13.0, 10.0]);
    a.key('\n');
    a.ctrl = true;
    click(&mut a, [25.0, 0.0]);
    a.ctrl = false;
    click(&mut a, [0.0, 25.0]);
    a.key('\n');
    assert_eq!(last(&a), "mirrorpiece circle 3 about helper 0 about helper 1", "{}", a.note);
}
