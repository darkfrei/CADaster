// a tool pressed on a selected face, a parallel to an edge of the body, the offset of a face's outline
use crate::app::{App, Mode, Tool};
use crate::settings::Settings;

const BLOCK: &str = "size 1255 1000; rect from 0 0 to 60 40; extrude height 20; activate row Part.1";

fn app(more: &str) -> App {
    let mut a = App::new(Settings::defaults());
    a.script(&format!("{BLOCK}{more}")).unwrap();
    assert!(!a.note.starts_with('!'), "{}", a.note);
    a
}

fn screen(a: &App, p: [f64; 3]) -> (f64, f64) {
    let q = a.view.at(&p, a.size.0, a.size.1);
    (q[0], q[1])
}

fn click(a: &mut App, p: [f64; 3]) {
    let q = screen(a, p);
    a.script(&format!("click {} {}", q.0, q.1)).unwrap();
}

/// a click on a point of the open sketch
fn click_sketch(a: &mut App, p: [f64; 2]) {
    let q = a.px(p);
    a.script(&format!("click {} {}", q[0], q[1])).unwrap();
}

fn top_of(a: &App) -> f64 {
    a.part_of(a.project.part).unwrap().points.iter().map(|p| p[2]).fold(f64::MIN, f64::max)
}

/// a point of the top face is clicked: that face is selected
fn pick_top(a: &mut App) {
    let z = top_of(a);
    click(a, [20.0, 15.0, z]);
    assert!(a.face.is_some() && a.note.starts_with("selected: a flat face"), "{}", a.note);
}

fn last(a: &App) -> String {
    a.project.recipe().last().cloned().unwrap_or_default()
}

#[test]
fn a_drawing_tool_on_a_selected_face_begins_the_sketch_there() {
    for (key, tool, name) in [('l', Tool::Line, "Line"), ('r', Tool::Rect, "Rectangle"), ('c', Tool::Circle, "Circle"), ('y', Tool::Hex, "Polygon"), ('q', Tool::Parallel, "Parallel")] {
        let mut a = app("");
        pick_top(&mut a);
        let lines = a.project.recipe().len();
        a.key(key);
        assert!(a.project.sketch_open() && a.tool == tool && a.mode == Mode::Sketch, "{name}: {}", a.note);
        assert_eq!(a.note, format!("new sketch on the top of Part.1; {name}"));
        assert!(last(&a).starts_with("sketch add on 1 face top"), "{}", last(&a));
        // the lines of "Sketch on it" (the part made active, the sketch); one undo takes the sketch back
        assert_eq!(a.project.recipe().len(), lines + 2, "{:?}", a.project.recipe());
        assert!(a.run("undo"), "{}", a.note);
        assert!(!a.project.sketch_open(), "{:?}", a.project.recipe());
    }
}

#[test]
fn the_button_and_the_same_line_as_sketch_on_it() {
    let mut a = app("");
    pick_top(&mut a);
    a.script("ui sketch.line").unwrap();
    assert!(a.project.sketch_open() && a.tool == Tool::Line, "{}", a.note);
    let by_tool = last(&a);
    let mut b = app("");
    pick_top(&mut b);
    b.step_on_face(crate::doc::Op::Add);
    assert_eq!(by_tool, last(&b));
    assert_eq!(a.view.turn, b.view.turn);
}

#[test]
fn with_look_at_new_off_the_view_stays_and_drawing_works_from_the_corner() {
    let mut a = app("; set sketch.look_at_new off; key h");
    let turn = a.view.turn;
    pick_top(&mut a);
    a.key('r');
    assert!(a.project.sketch_open() && a.tool == Tool::Rect, "{}", a.note);
    assert_eq!(a.view.turn, turn);
    let f = a.sketch_frame();
    let corner = |x: f64, y: f64| crate::middle::in_plane(&f, [x, y, top_of(&a)]).0.map(f64::round);
    let (p, q) = (corner(10.0, 10.0), corner(30.0, 25.0));
    click_sketch(&mut a, p);
    click_sketch(&mut a, q);
    assert!(last(&a).starts_with(&format!("rect from {} {} to {} {}", p[0], p[1], q[0], q[1])), "{}", last(&a));
}

#[test]
fn what_is_no_single_flat_face_is_as_before() {
    // a round face
    let mut a = App::new(Settings::defaults());
    a.script("size 1255 1000; circle radius 20; extrude height 30; activate row Part.1; key h").unwrap();
    let side = a.part_of(a.project.part).unwrap().points.iter().map(|p| p[2]).fold(f64::MAX, f64::min);
    a.face = None;
    let s = screen(&a, [0.0, -20.0, side + 15.0]);
    a.script(&format!("click {} {}", s.0, s.1)).unwrap();
    if a.face.is_some_and(|f| a.face_frame(f.0, f.1).is_none()) {
        a.key('l');
        assert!(!a.project.sketch_open() && a.tool == Tool::Line, "{}", a.note);
    } else {
        panic!("no round face was hit: {}", a.note);
    }
    // nothing selected
    let mut a = app("");
    a.key('\x1b');
    a.key('l');
    assert!(!a.project.sketch_open() && a.tool == Tool::Line, "{}", a.note);
    // a sketch that is open stays the open one
    let mut a = app("; ui sketch.xz");
    let lines = a.project.recipe().len();
    a.key('c');
    assert_eq!((a.project.recipe().len(), a.tool), (lines, Tool::Circle));
}

/// the top face, a sketch on it by the key of Parallel
fn on_top(more: &str) -> App {
    let mut a = app(more);
    pick_top(&mut a);
    a.key('q');
    assert!(a.project.sketch_open(), "{}", a.note);
    a
}

/// a point of the top face, given in space, in the sketch
fn flat(a: &App, x: f64, y: f64) -> [f64; 2] {
    crate::middle::in_plane(&a.sketch_frame(), [x, y, top_of(a)]).0
}

fn helper_lines(a: &App) -> Vec<([f64; 2], [f64; 2])> {
    a.sketch_doc().helpers().into_iter().map(|h| h.1).collect()
}

/// is there a helper line at this distance from the edge y = 0, on the side of the face
fn at_from_front(a: &App, d: f64) -> bool {
    let (p, q) = (flat(a, 5.0, d), flat(a, 55.0, d));
    helper_lines(a).iter().any(|l| crate::doc::off_from(*l, p).abs() < 1e-6 && crate::doc::off_from(*l, q).abs() < 1e-6)
}

#[test]
fn a_parallel_to_an_edge_at_a_dragged_distance_is_whole() {
    let mut a = on_top("");
    // the edge y = 0 of the top
    let on = flat(&a, 17.0, 0.0);
    click_sketch(&mut a, on);
    assert!(a.base.is_some() && a.note.starts_with("parallel to edge "), "{}", a.note);
    // the mouse 4.3 mm inside: 4 mm
    let at = flat(&a, 23.0, 4.3);
    let q = a.px(at);
    a.mouse = (q[0], q[1]);
    let m = a.snap(q[0], q[1]).unwrap();
    let p = a.draw_target(m);
    assert_eq!(a.edge_parallel_says(p).unwrap().split(" from ").next(), Some("4 mm"));
    click_sketch(&mut a, at);
    assert!(at_from_front(&a, 4.0), "{:?} {}", helper_lines(&a), last(&a));
    assert!(last(&a).starts_with("aux at "), "{}", last(&a));
    // press on an edge and drag to the distance
    let mut a = on_top("");
    let (from, to) = (flat(&a, 30.0, 0.0), flat(&a, 33.0, 6.8));
    let (p, q) = (a.px(from), a.px(to));
    a.script(&format!("drag {} {} {} {}", p[0], p[1], q[0], q[1])).unwrap();
    assert!(at_from_front(&a, 7.0), "{:?} {}", helper_lines(&a), a.note);
}

#[test]
fn a_parallel_to_an_edge_at_a_typed_distance() {
    let mut a = on_top("");
    let on = flat(&a, 17.0, 0.0);
    click_sketch(&mut a, on);
    let at = flat(&a, 23.0, 11.0);
    let q = a.px(at);
    a.script(&format!("move {} {}", q[0], q[1])).unwrap();
    a.key('6');
    a.key('.');
    a.key('5');
    a.key('\n');
    assert!(at_from_front(&a, 6.5), "{:?} {}", helper_lines(&a), a.note);
}

#[test]
fn square_takes_an_edge_too() {
    let mut a = on_top("");
    a.key('w');
    let on = flat(&a, 17.0, 0.0);
    click_sketch(&mut a, on);
    assert!(a.base.is_some(), "{}", a.note);
    let through = flat(&a, 12.0, 9.0);
    click_sketch(&mut a, through);
    let (p, q) = (flat(&a, 12.0, 2.0), flat(&a, 12.0, 30.0));
    assert!(helper_lines(&a).iter().any(|l| crate::doc::off_from(*l, p).abs() < 1e-6 && crate::doc::off_from(*l, q).abs() < 1e-6), "{:?} {}", helper_lines(&a), a.note);
}

#[test]
fn the_outline_of_the_face_offset_inward() {
    let mut a = on_top("");
    a.script("ui tool.offset").unwrap();
    a.key('\n');
    assert!(last(&a).starts_with("offset distance 2 side in corners ") && last(&a).contains(" source keep of face as curves 1 "), "{} | {}", a.note, last(&a));
    let d = a.sketch_doc();
    let ends: Vec<[f64; 2]> = d.lines_there().flat_map(|i| [d.line(i).0, d.line(i).1]).collect();
    for (x, y) in [(2.0, 2.0), (58.0, 2.0), (58.0, 38.0), (2.0, 38.0)] {
        let p = flat(&a, x, y);
        assert!(ends.iter().any(|q| (q[0] - p[0]).hypot(q[1] - p[1]) < 1e-6), "{x} {y}: {ends:?}");
    }
    // typed, outwards; and it is refused where no face is
    assert!(a.run("offset distance 3 of face side out"), "{}", a.note);
    // (the XZ plane of the block is its front face: a sketch where no body is)
    let mut a = App::new(Settings::defaults());
    a.script("size 1255 1000; ui sketch.xz").unwrap();
    assert!(!a.run("offset distance 2 of face"), "{}", a.note);
    assert!(a.note.contains("no flat face"), "{}", a.note);
    // a disc
    let mut a = App::new(Settings::defaults());
    a.script("size 1255 1000; circle radius 20; extrude height 30; sketch add on 1 face top; offset distance 5 of face").unwrap();
    assert!(!a.note.starts_with('!'), "{}", a.note);
    let d = a.sketch_doc();
    let round = d.circles_there().map(|i| d.circle(i).1).chain(d.lines_there().filter_map(|i| d.arc_radius(i))).collect::<Vec<f64>>();
    assert!(!round.is_empty() && round.iter().all(|r| (r - 15.0).abs() < 1e-6), "{round:?}");
}

#[test]
fn offset_on_a_selected_face_offers_its_outline() {
    let mut a = app("");
    pick_top(&mut a);
    a.script("ui tool.offset").unwrap();
    assert!(a.project.sketch_open(), "{}", a.note);
    assert_eq!(a.filling().map(|f| f.tool.modes[f.mode].name), Some("Face outline"));
}

// (the maker of the lessons said a chain did not take the crossing of two parallels)
#[test]
fn a_chain_begins_and_goes_on_in_the_crossings_of_parallels_to_edges() {
    let mut a = on_top("");
    for (edge, to) in [([17.0, 0.0], [17.0, 4.0]), ([0.0, 17.0], [4.0, 17.0]), ([17.0, 40.0], [17.0, 36.0])] {
        a.key('q');
        let (p, q) = (flat(&a, edge[0], edge[1]), flat(&a, to[0], to[1]));
        click_sketch(&mut a, p);
        click_sketch(&mut a, q);
    }
    assert_eq!(helper_lines(&a).len(), 5, "{:?} {}", helper_lines(&a), a.note);
    a.key('l');
    let (first, second) = (flat(&a, 4.0, 4.0), flat(&a, 4.0, 36.0));
    // the mouse a few pixels beside the crossing
    for (k, want) in [first, second].into_iter().enumerate() {
        let q = a.px(want);
        let (at, what) = a.catch(q[0] + 5.0, q[1] - 4.0).unwrap();
        assert!((at[0] - want[0]).hypot(at[1] - want[1]) < 1e-6 && what == crate::catching::Caught::Crossing, "{k}: {at:?} {what:?} {want:?}");
        a.script(&format!("click {} {}", q[0] + 5.0, q[1] - 4.0)).unwrap();
        assert!((a.pending[k][0] - want[0]).hypot(a.pending[k][1] - want[1]) < 1e-6, "{:?}", a.pending);
    }
}
