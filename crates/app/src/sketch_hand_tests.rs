// drawing, picking, moving and deleting in a sketch with the mouse and the keys, as a person does it (chain.rs, catching.rs,
// piece_tool.rs, doc_move.rs, doc_pieces.rs, app_regions.rs, pulling.rs)
use crate::app::{App, Mode, Sel, Tool};
use crate::chain::{BACK_KEY, CLOSE_KEY, LINE_ARC_KEY};
use crate::settings::Settings;

fn app(cmds: &str) -> App {
    let mut a = App::new(Settings::defaults());
    a.script(&format!("size 1400 900; ui sketch.xy; {cmds}")).unwrap();
    a
}

fn spot(a: &App, p: [f64; 2]) -> (f64, f64) {
    let q = a.px(p);
    (q[0], q[1])
}

fn go(a: &mut App, x: f64, y: f64) {
    let q = spot(a, [x, y]);
    a.moved(q.0, q.1);
}

fn at(a: &mut App, x: f64, y: f64) {
    let q = spot(a, [x, y]);
    a.script(&format!("click {} {}", q.0, q.1)).unwrap();
}

fn drag(a: &mut App, p: [f64; 2], q: [f64; 2]) {
    let (p, q) = (spot(a, p), spot(a, q));
    a.script(&format!("drag {} {} {} {}", p.0, p.1, q.0, q.1)).unwrap();
}

fn typed(a: &mut App, text: &str) {
    text.chars().for_each(|c| a.key(c));
}

fn last(a: &App) -> String {
    a.project.recipe().last().cloned().unwrap_or_default()
}

fn replays(a: &App) {
    let mut b = App::new(Settings::defaults());
    b.load(&a.project_text()).unwrap();
    assert_eq!(a.sketch_doc().drawn().1.len(), b.sketch_doc().drawn().1.len());
    assert_eq!(a.project.recipe(), b.project.recipe());
}

fn select(a: &mut App) {
    a.script("key v").unwrap();
}

const PLATE: &str = "rect from 0 0 to 50 40; circle at 25 20 radius 8";

#[test]
fn nothing_closes_unless_it_is_asked() {
    // Enter and a middle click end the chain open, the tool stays on
    for end in ["key enter", "mdrag 700 300 702 301", "key esc"] {
        let mut a = app("key l");
        at(&mut a, 0.0, 0.0);
        at(&mut a, 40.0, 0.0);
        at(&mut a, 40.0, 30.0);
        a.script(end).unwrap();
        assert_eq!(last(&a), "chain points 0 0 40 0 40 30", "{end}");
        assert!(a.tool == Tool::Line && a.pending.is_empty(), "{end}");
        // a second Esc takes the tool Select
        a.script("key esc").unwrap();
        assert!(a.tool == Tool::Select);
    }
    // a click on the first point closes, the mark says so before; the next click begins a new chain
    let mut a = app("key l");
    at(&mut a, 0.0, 0.0);
    at(&mut a, 40.0, 0.0);
    let first = spot(&a, [0.0, 0.0]);
    assert!(!a.line_may_close(), "two points enclose nothing");
    at(&mut a, 40.0, 30.0);
    assert_eq!(a.catch(first.0 + 5.0, first.1 - 4.0).unwrap().1.word(), "close");
    a.script(&format!("click {} {}", first.0 + 5.0, first.1 - 4.0)).unwrap();
    assert_eq!(last(&a), "poly points 0 0 40 0 40 30");
    at(&mut a, 60.0, 0.0);
    assert_eq!((a.pending.len(), a.way.line), (1, 0));
    // the key Close
    at(&mut a, 80.0, 0.0);
    a.key(CLOSE_KEY);
    assert!(a.note.starts_with("! an outline needs"), "{}", a.note);
    at(&mut a, 80.0, 20.0);
    a.key(CLOSE_KEY);
    assert_eq!(last(&a), "poly points 60 0 80 0 80 20");
    replays(&a);
}

#[test]
fn another_tool_or_undo_never_throws_a_chain_away() {
    let mut a = app("rect from 60 0 to 80 20; key l");
    at(&mut a, 0.0, 0.0);
    at(&mut a, 40.0, 0.0);
    at(&mut a, 40.0, 30.0);
    // undo is about the chain while one is drawn
    a.key('z');
    assert_eq!(a.pending.len(), 2);
    a.key(BACK_KEY);
    assert_eq!((a.pending.len(), a.project.recipe().len()), (1, 2));
    at(&mut a, 40.0, 0.0);
    a.key('r');
    assert_eq!(last(&a), "chain points 0 0 40 0");
    assert!(a.tool == Tool::Rect);
    // a pull ends it too
    a.key('l');
    at(&mut a, 0.0, 20.0);
    at(&mut a, 20.0, 20.0);
    a.key('e');
    assert_eq!(last(&a), "chain points 0 20 20 20");
    assert!(a.pull().is_some());
}

#[test]
fn line_arc_line_in_one_go_and_the_chain_stays_open() {
    let mut a = app("key l");
    // no arc before there is a piece: grey, and it says why
    at(&mut a, 0.0, 0.0);
    a.key(LINE_ARC_KEY);
    assert!(a.note.starts_with("! an Arc goes on from a piece") && a.way.line == 0, "{}", a.note);
    at(&mut a, 40.0, 0.0);
    a.key(LINE_ARC_KEY);
    assert_eq!(a.way.line, 1);
    at(&mut a, 40.0, 20.0);
    a.key(LINE_ARC_KEY);
    // the line goes on tangent though the mouse is ten degrees beside it
    let q = spot(&a, [10.0, 25.0]);
    assert_eq!(a.catch(q.0, q.1).unwrap(), ([10.0, 20.0], crate::catching::Caught::Tangent));
    a.script(&format!("click {} {}", q.0, q.1)).unwrap();
    // far from it the line is free
    let q = spot(&a, [15.0, 50.0]);
    assert_eq!(a.catch(q.0, q.1).unwrap().0, [15.0, 50.0]);
    a.script("key enter").unwrap();
    assert_eq!(last(&a), "chain points 0 0 40 0 arc 40 20 around 40 10 left points 10 20");
    assert_eq!(a.sketch_doc().arc_radius(1), Some(10.0));
    replays(&a);
    // a full file keeps it: the bulge of a line was there before
    let text = a.project_text();
    let mut b = App::new(Settings::defaults());
    b.load(&text).unwrap();
    assert_eq!(b.sketch_doc().arc_radius(1), Some(10.0));
    // the next chain begins at the end of that one, and may begin with an arc: tangent to it
    at(&mut a, 10.0, 20.0);
    a.key(LINE_ARC_KEY);
    assert_eq!(a.way.line, 1, "{}", a.note);
    at(&mut a, 10.0, 0.0);
    a.script("key enter").unwrap();
    assert_eq!(last(&a), "chain points 10 20 arc 10 0 around 10 10 left");
}

#[test]
fn an_arc_by_typed_numbers() {
    // radius and turn; the side is that of the mouse
    for (y, end) in [(30.0, "arc 60 20 around 40 20 left"), (-30.0, "arc 60 -20 around 40 -20 right")] {
        let mut a = app("key l");
        at(&mut a, 0.0, 0.0);
        at(&mut a, 40.0, 0.0);
        a.key(LINE_ARC_KEY);
        go(&mut a, 60.0, y);
        typed(&mut a, "20\t90\n");
        a.script("key enter").unwrap();
        assert_eq!(last(&a), format!("chain points 0 0 40 0 {end}"));
    }
    // three points: the end, then the radius
    let mut a = app("key l");
    at(&mut a, 0.0, 0.0);
    a.line_way_take(2);
    at(&mut a, 30.0, 0.0);
    go(&mut a, 15.0, 4.0);
    typed(&mut a, "25\n");
    a.script("key enter").unwrap();
    assert!((a.sketch_doc().arc_radius(0).unwrap() - 25.0).abs() < 1e-9, "{}", last(&a));
    // a number shows while it is typed (the old way, fields.apply each_key)
    a.set.put_quiet("fields.apply", "each_key");
    at(&mut a, 0.0, 30.0);
    typed(&mut a, "12");
    assert_eq!(a.draw_target([40.0, 30.0]), [12.0, 30.0]);
}

#[test]
fn points_catch_ends_middles_and_lines() {
    let mut a = app("rect from 0 0 to 50 40; chain points 60 0 80 20; key l");
    let word = |a: &App, x: f64, y: f64, dx: f64, dy: f64| {
        let q = spot(a, [x, y]);
        let c = a.catch(q.0 + dx, q.1 + dy).unwrap();
        (c.0, c.1.word())
    };
    assert_eq!(word(&a, 50.0, 40.0, 5.0, 4.0), ([50.0, 40.0], "end"));
    assert_eq!(word(&a, 80.0, 20.0, 5.0, 4.0), ([80.0, 20.0], "end"), "the last point of a chain");
    assert_eq!(word(&a, 25.0, 40.0, 2.0, 3.0), ([25.0, 40.0], "middle"));
    assert_eq!(word(&a, 10.0, 40.0, 0.0, 3.0), ([10.0, 40.0], "on line"));
    // level from the last point, where that way meets a line
    at(&mut a, 20.0, 10.0);
    assert_eq!(word(&a, 50.0, 10.0, -3.0, 3.0), ([50.0, 10.0], "on line"));
    assert_eq!(word(&a, 30.0, 10.0, 0.0, 3.0), ([30.0, 10.0], "level"));
    // the line through the origin, and none when it was taken away
    assert_eq!(word(&a, 30.0, 0.0, 0.0, 3.0).1, "on line");
    assert_eq!(word(&a, 95.0, 0.0, 0.0, 3.0), ([95.0, 0.0], "helper line"));
    a.pending.clear();
    assert!(a.run("aux helper 1 off") && a.run("aux helper 0 off"));
    assert_eq!(word(&a, 95.0, 0.0, 0.0, 8.0).1, "");
    // the key that switches catching off
    a.hold = true;
    assert_eq!(word(&a, 50.0, 40.0, 5.0, 4.0).1, "");
}

#[test]
fn delete_takes_what_is_picked_and_numbers_stay() {
    let mut a = app(&format!("{PLATE}; len line 1 length 40; len line 2 length 50"));
    select(&mut a);
    at(&mut a, 10.0, 0.0);
    assert!(a.sel == Sel::Line(0));
    a.key('\x7f');
    assert_eq!(last(&a), "delete line 0");
    // the others keep their numbers, their sizes stay
    let d = a.sketch_doc();
    assert_eq!(d.lines_there().collect::<Vec<_>>(), [1, 2, 3]);
    assert!(d.line_sized(1) && d.line_sized(2) && !d.line_there(0));
    assert_eq!(d.drawn().1.len(), 3);
    assert!(!a.run("len line 0 length 5") && a.note.contains("was deleted"), "{}", a.note);
    // nothing is picked now: Delete does not take the sketch
    a.key('\x7f');
    assert!(a.note.starts_with("! nothing is picked in this sketch"), "{}", a.note);
    assert!(a.project.sketch_open());
    // Ctrl adds; line and circle in one go; one undo brings both back
    at(&mut a, 50.0, 10.0);
    a.ctrl = true;
    at(&mut a, 33.0, 20.0);
    a.ctrl = false;
    a.key('\x7f');
    assert_eq!(last(&a), "delete line 1 circle 0");
    assert!(a.run("undo"));
    assert_eq!(a.sketch_doc().lines_there().count(), 3);
    replays(&a);
    // a new line gets a new number
    a.run("line from 0 0 to 50 0");
    assert_eq!(a.sketch_doc().lines_there().collect::<Vec<_>>(), [1, 2, 3, 4]);
    // three lines and the new one enclose the plate again: Extrude takes the one region with a hole in it
    a.key('e');
    assert!(a.pull().is_some());
}

#[test]
fn a_frame_picks_pieces_and_a_size_goes_alone() {
    let mut a = app(PLATE);
    select(&mut a);
    drag(&mut a, [-5.0, 45.0], [55.0, 10.0]);
    assert!(a.selected_things() == [Sel::Line(2), Sel::Circle(0)], "wholly inside: {}", a.note);
    // from right to left what it touches too
    drag(&mut a, [55.0, 10.0], [-5.0, 45.0]);
    // (and the helper line along V that runs through the frame)
    assert_eq!(a.selected_things(), [Sel::Line(1), Sel::Line(2), Sel::Line(3), Sel::Circle(0), Sel::Helper(1)], "{}", a.note);
    // a set size: its number is picked and goes alone
    a.run("len line 0 length 50");
    at(&mut a, 25.0, 0.0);
    assert!(a.sel == Sel::Size(0));
    a.key('\x7f');
    assert_eq!(last(&a), "delete size line 0");
    assert!(!a.sketch_doc().line_sized(0) && a.sketch_doc().line_there(0));
}

#[test]
fn what_is_switched_off_in_show_is_not_caught_or_picked() {
    let mut a = app("rect from 0 0 to 50 40; line from 60 10 to 90 10 aux; len line 0 length 50; key l");
    let q = spot(&a, [90.0, 10.0]);
    assert_eq!(a.catch(q.0 + 4.0, q.1).unwrap().1.word(), "end");
    let o = spot(&a, [95.0, 0.0]);
    assert_eq!(a.catch(o.0, o.1 + 3.0).unwrap().1.word(), "helper line");
    a.script("set view.show_aux off").unwrap();
    assert_eq!(a.catch(q.0 + 4.0, q.1).unwrap().1.word(), "");
    assert_eq!(a.catch(o.0, o.1 + 3.0).unwrap().1.word(), "");
    // a frame leaves it alone too
    select(&mut a);
    drag(&mut a, [-5.0, 45.0], [95.0, -5.0]);
    assert_eq!(a.selected_things().len(), 4, "{}", a.note);
    // no numbers: a click where one stood takes the line
    a.key('\x1b');
    at(&mut a, 25.0, 0.0);
    assert!(a.sel == Sel::Size(0));
    a.script("set view.show_sizes off").unwrap();
    a.key('\x1b');
    at(&mut a, 25.0, 0.0);
    assert!(a.sel == Sel::Line(0));
    // sketches off, outside of the sketch: no region of it is picked
    a.script("set view.show_sketches off").unwrap();
    a.mode = Mode::Model;
    let r = spot(&a, [20.0, 20.0]);
    assert_eq!(a.region_under(r.0, r.1), None);
    a.script("set view.show_sketches on").unwrap();
    assert!(a.region_under(r.0, r.1).is_some());
}

#[test]
fn an_empty_project_shows_the_helper_lines_the_first_sketch_will_have() {
    let mut a = App::new(Settings::defaults());
    a.script("size 1400 900").unwrap();
    a.empty_project();
    assert!(a.project.nodes.is_empty());
    // (with no drawing tool in hand the empty project shows nothing)
    assert!(a.helper_lines().is_empty());
    a.script("key l").unwrap();
    assert_eq!(a.helper_lines().len(), 2);
    // the first click catches one, 3 pixels beside U
    a.script("view top; key l").unwrap();
    let q = spot(&a, [20.0, 0.0]);
    assert_eq!(a.catch(q.0, q.1 + 3.0).unwrap(), ([20.0, 0.0], crate::catching::Caught::Helper));
    a.script(&format!("click {} {}", q.0, q.1 + 3.0)).unwrap();
    assert!(a.project.nodes.is_empty(), "a click alone makes nothing");
    at(&mut a, 40.0, 30.0);
    a.script("key enter").unwrap();
    assert_eq!(a.project.recipe(), ["sketch xy origin_lines on", "chain points 20 0 40 30"]);
    assert_eq!((a.helper_lines().len(), a.sketch_doc().aux().len()), (2, 2));
    // off: none is shown and none is made
    let mut a = App::new(Settings::defaults());
    a.script("size 1400 900; set sketch.origin_lines off; view top; key r").unwrap();
    assert!(a.helper_lines().is_empty());
    at(&mut a, 0.0, 0.0);
    at(&mut a, 20.0, 10.0);
    assert_eq!(a.project.recipe(), ["rect from 0 0 to 20 10"]);
    assert!(a.sketch_doc().aux().is_empty());
}

#[test]
fn origin_lines_is_a_pair_of_the_command_that_makes_a_sketch() {
    let lines = crate::doc::ORIGIN_LINES;
    let block = "rect from 0 0 to 50 40; extrude height 20; ";
    for (before, line) in [("", "sketch xy"), ("", "sketch origin 10 20 30 x_axis 0 1 0 y_axis 0 0 1 normal 1 0 0"), ("", "sketch at 0 0 10 direction 1 0 1"), (block, "sketch cut on 1 face top"), (block, "sketch add at 0 0 20 direction 0 0 1")] {
        for (pair, want) in [(" origin_lines on", 2), (" origin_lines off", 0), ("", 0)] {
            let mut a = App::new(Settings::defaults());
            a.script(before).unwrap();
            let n = a.project.recipe().len();
            assert!(a.run(&format!("{line}{pair}")), "{line}{pair}: {}", a.note);
            assert_eq!(a.sketch_doc().aux(), &lines[..want], "{line}{pair}");
            // one command, one step back
            assert_eq!(a.project.recipe().len(), n + 1);
            assert!(a.run("undo") && a.project.recipe().len() == n);
        }
    }
    let mut a = App::new(Settings::defaults());
    assert!(!a.run("sketch xy origin_lines maybe") && a.note.contains("on or off"), "{}", a.note);
    // taken away it stays away: in the text of the project and in the full file
    assert!(a.run("sketch xy origin_lines on name Base") && a.run("aux helper 1 off"));
    let mut b = App::new(Settings::defaults());
    b.load(&a.project_text()).unwrap();
    assert_eq!(b.sketch_doc().aux(), &lines[..1]);
    let dir = std::env::temp_dir().join(format!("cadaster-origin-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("o.cdg");
    a.script(&format!("save file \"{}\"", file.display())).unwrap();
    let mut b = App::new(Settings::defaults());
    b.script(&format!("open file \"{}\"", file.display())).unwrap();
    assert_eq!(b.sketch_doc().aux(), &lines[..1], "{}", b.note);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn the_window_writes_the_pair_origin_lines() {
    let mut a = App::new(Settings::defaults());
    a.script("size 1400 900; ui sketch.xz").unwrap();
    assert_eq!(a.project.recipe(), ["sketch xz origin_lines on"]);
    a.script("set sketch.origin_lines off; ui sketch.xy").unwrap();
    assert_eq!(last(&a), "sketch xy origin_lines off");
    // on a face, through its own origin
    let mut a = App::new(Settings::defaults());
    a.script("size 1400 900; rect from 0 0 to 50 40; extrude height 20; key v; view top; view fit").unwrap();
    a.mode = Mode::Model;
    let top = a.view.at(&[25.0, 20.0, 20.0], a.size.0, a.size.1);
    a.script(&format!("dclick {} {}", top[0], top[1])).unwrap();
    assert!(last(&a).starts_with("sketch add on 1 face top origin_lines on"), "{:?} {}", a.project.recipe(), a.note);
    assert!(a.sketch_doc().aux().len() == 2 && a.sketch_frame().o[2] == 20.0);
}

#[test]
fn a_right_click_shows_the_menu_of_the_piece() {
    let mut a = app(PLATE);
    select(&mut a);
    let q = spot(&a, [10.0, 0.0]);
    a.script(&format!("rclick {} {}", q.0, q.1)).unwrap();
    assert!(a.menu.is_some_and(|m| m.0 == crate::app::On::Pieces) && a.sel == Sel::Line(0));
    assert_eq!(a.piece_menu()[0], "Delete");
    a.piece_menu_do("Pick the whole outline");
    assert_eq!(a.selected_things().len(), 4);
    a.piece_menu_do("Delete");
    assert_eq!(last(&a), "delete line 0 1 2 3");
}

#[test]
fn a_drag_stretches_what_hangs_on_it() {
    // a line: its neighbours stretch, sideways it does not slip
    let mut a = app("rect from 0 0 to 50 40; len line 1 length 40");
    select(&mut a);
    drag(&mut a, [10.0, 40.0], [13.0, 55.0]);
    assert_eq!(last(&a), "movepiece line 2 by 0 15");
    assert!(a.note.contains("the set size of line 1 is 55 mm now"), "{}", a.note);
    assert_eq!(a.sketch_doc().line(1), ([50.0, 0.0], [50.0, 55.0]));
    assert_eq!(a.sketch_doc().line(0), ([0.0, 0.0], [50.0, 0.0]));
    // a corner: both lines on it follow; it catches level with its neighbour
    drag(&mut a, [50.0, 0.0], [70.0, -20.0]);
    assert_eq!(a.sketch_doc().line(0).1, [70.0, -20.0]);
    assert_eq!(a.sketch_doc().line(1).0, [70.0, -20.0]);
    // a double click takes the outline, a drag moves all of it
    let q = spot(&a, [0.0, 10.0]);
    a.script(&format!("dclick {} {}", q.0, q.1)).unwrap();
    drag(&mut a, [0.0, 10.0], [10.0, 10.0]);
    assert_eq!(last(&a), "movepiece line 0 1 2 3 by 10 0");
    replays(&a);
}

#[test]
fn a_line_drawn_by_itself_follows_when_its_end_lies_there() {
    let mut a = app("line from 0 0 to 40 0; line from 40 0 to 40 30; circle at 40 0 radius 5; spline points 40 30 60 40 80 30");
    assert!(a.run("movepiece line 0 by 0 -10"));
    assert_eq!(a.sketch_doc().line(1).0, [40.0, -10.0]);
    assert_eq!(a.sketch_doc().circle(0).0, [40.0, 0.0], "a centre is no joint");
    // a curve never bends: it goes as a whole
    assert!(a.run("movepiece end 1 by 5 0"), "{}", a.note);
    assert_eq!(a.sketch_doc().line(3).1, [85.0, 30.0]);
    assert!(!a.run("movepiece end 0 start 0 by 0 0") || a.note.contains("moved"));
    assert!(!a.run("movepiece line 9 by 1 1") && a.note.contains("there is no line 9"), "{}", a.note);
    // an arc keeps how far it turns
    let mut a = app("chain points 0 0 20 0 arc 20 10 around 20 5 left");
    assert!(a.run("movepiece end 1 by 0 10"));
    assert_eq!(a.sketch_doc().arc_radius(1), Some(10.0));
}

#[test]
fn move_takes_pieces_that_are_picked_and_else_a_whole_sketch() {
    let mut a = app("rect from 0 0 to 50 40");
    select(&mut a);
    at(&mut a, 50.0, 10.0);
    a.key('i');
    assert!(a.move_pieces().is_some());
    typed(&mut a, "12\n");
    assert_eq!(last(&a), "movepiece line 1 by 12 0");
    typed(&mut a, "\t-5\n");
    assert_eq!(last(&a), "movepiece line 1 by 0 -5");
    // an arrow
    let h = a.piece_arrows()[0].ends(&a.view, a.size).1;
    let k = a.view.scale(a.size.0, a.size.1);
    a.script(&format!("drag {} {} {} {}", h[0] - 4.0, h[1], h[0] - 4.0 + 10.0 * k, h[1])).unwrap();
    assert_eq!(last(&a), "movepiece line 1 by 10 0", "{}", a.note);
    // Cancel takes all back
    a.key('\x1b');
    assert_eq!(a.project.recipe().len(), 2, "{:?}", a.project.recipe());
    // Move first, then a click on a line in the view: the whole sketch
    let mut a = app("rect from 0 0 to 50 40; key v; key esc");
    a.key('i');
    a.picks.clear();
    at(&mut a, 25.0, 0.0);
    assert_eq!(a.picks.len(), 1, "{}", a.note);
    typed(&mut a, "7\n");
    assert_eq!(last(&a), "place row \"Sketch.1\" dx 7 dy 0 dz 0");
}

#[test]
fn regions_are_picked_before_the_tool() {
    let mut a = app(PLATE);
    select(&mut a);
    at(&mut a, 25.0, 23.0);
    assert_eq!(a.regions_picked().len(), 1, "{}", a.note);
    a.key('e');
    assert!(a.take_words().starts_with("takes 1 region, 201.06"), "{}", a.take_words());
    typed(&mut a, "10\n");
    assert!(last(&a).starts_with("make height 10") || a.project.last_step().starts_with("make height 10 regions at"), "{}", a.project.last_step());
    // lines that are a whole outline are one too; a line alone is left alone
    let mut a = app(PLATE);
    select(&mut a);
    at(&mut a, 33.0, 20.0);
    a.key('e');
    assert!(a.take_words().starts_with("takes 1 region, 201.06"), "{}", a.take_words());
    let mut a = app(PLATE);
    select(&mut a);
    at(&mut a, 10.0, 0.0);
    a.key('e');
    assert_eq!(a.take_words(), "nothing picked: takes all but the holes");
    // three single lines round one region: it is taken without a click
    let a = app("line from 0 0 to 40 0; line from 40 0 to 40 30; line from 40 30 to 0 0; key e");
    assert!(a.take_words().starts_with("takes 1 region, 600"), "{}", a.take_words());
}

#[test]
fn crossing_outlines_give_three_regions_each_alone() {
    let mut a = app("rect from 0 0 to 40 40; rect from 20 20 to 60 60; key e");
    // (they cross: the pull begins with all three)
    let left_out = |a: &App| -> Vec<f64> { let t = a.doc().taken_region_ids(); a.doc().region_ids().iter().filter(|i| !t.contains(i)).map(|i| a.doc().cell_area(i)).collect() };
    let alone = |v: Vec<f64>, area: f64| v.len() == 1 && (v[0] - area).abs() < 1e-9;
    assert_eq!(a.doc().taken_region_ids().len(), 3);
    for (p, area) in [([10.0, 10.0], 1200.0), ([30.0, 30.0], 400.0), ([50.0, 50.0], 1200.0)] {
        // Ctrl + click leaves out the one under the mouse, the next one takes it again
        a.ctrl = true;
        at(&mut a, p[0], p[1]);
        assert!(alone(left_out(&a), area), "{p:?} {:?}", left_out(&a));
        at(&mut a, p[0], p[1]);
        a.ctrl = false;
        assert!(left_out(&a).is_empty(), "{p:?}");
    }
    // under the arrow too: a click on it without a drag is meant for the region
    let q = a.view.at(&a.pull_arrow().unwrap().0, a.size.0, a.size.1);
    a.script(&format!("click {} {}", q[0], q[1])).unwrap();
    let taken: Vec<f64> = a.doc().taken_region_ids().iter().map(|i| a.doc().cell_area(i)).collect();
    assert!(alone(taken.clone(), 400.0), "{taken:?}");
}

#[test]
fn the_arrow_of_a_pull_has_one_way() {
    let mut a = app("rect from 0 0 to 40 30; view corner; key e");
    let n = a.sketch_frame().n;
    let same = |a: &App| {
        let h = a.pull_handle().unwrap();
        assert!(!h.twin && (0..3).all(|k| (h.dir[k] - n[k]).abs() < 1e-12), "{h:?}");
    };
    same(&a);
    // dragged through the plane the number goes below 0, the arrow stays; the same from behind
    for (view, sign) in [("view corner", 1.0), ("view flip", 1.0)] {
        a.script(view).unwrap();
        let (p, q) = a.pull_handle().unwrap().ends(&a.view, a.size);
        let (x, y) = ((p[0] + q[0]) / 2.0, (p[1] + q[1]) / 2.0);
        let up = if q[1] < p[1] { -1.0 } else { 1.0 };
        a.script(&format!("drag {x} {y} {x} {}", y + 60.0 * up)).unwrap();
        assert!(a.pull().unwrap().h * sign > 0.0, "{view} {}", a.note);
        same(&a);
        let y = y + 60.0 * up;
        a.script(&format!("drag {x} {y} {x} {}", y - 200.0 * up)).unwrap();
        assert!(a.pull().unwrap().h * sign < 0.0, "{view} {}", a.note);
        same(&a);
        assert!(a.pull_way_words(a.pull().unwrap(), a.pull().unwrap().h).starts_with("minus: against the normal"));
        a.pull_set(0.0, crate::doc::Op::New);
    }
    // typed: the sign is the way, whatever was there before
    typed(&mut a, "-15\t");
    assert_eq!(a.pull().unwrap().h, -15.0);
    a.pui.pull_field = Some(0);
    typed(&mut a, "20\t");
    assert_eq!(a.pull().unwrap().h, 20.0);
    // on a face: out of the body, also on the bottom
    let mut a = app("rect from 0 0 to 40 30; extrude height 10; sketch add on 1 face bottom; rect from 10 -20 to 20 -10; key e");
    assert_eq!(a.pull_handle().unwrap().dir.map(|v| v + 0.0), [0.0, 0.0, -1.0]);
    typed(&mut a, "-4\t");
    assert!(a.pull().unwrap().op == crate::doc::Op::Cut, "{}", a.note);
    assert!(a.pull_way_words(a.pull().unwrap(), -4.0).ends_with("into the body"));
}

#[test]
fn a_deleted_hole_leaves_the_body_whole_or_nothing_changes() {
    // the sketch a body is made of: the circle goes, the body is made again without the hole
    let mut a = App::new(Settings::defaults());
    a.script("size 1000 700; rect from 0 0 to 50 40; circle at 25 20 radius 8; extrude height 10").unwrap();
    let mut d = a.project.doc().clone();
    let v = |d: &crate::doc::Doc| d.part.as_ref().map(|p| p.volume).unwrap_or(0.0);
    if v(&d) > 0.0 {
        assert!(d.run("delete circle 0").is_ok());
        assert!((v(&d) - 20000.0).abs() < 1e-6, "{}", v(&d));
        let was = v(&d);
        assert!(d.run("delete line 1").is_err());
        assert_eq!(v(&d), was);
    }
}

#[test]
fn the_mode_of_the_window_after_a_pick() {
    let mut a = app(PLATE);
    select(&mut a);
    at(&mut a, 10.0, 0.0);
    assert!(a.mode == Mode::Sketch && a.pieces_words() == "line 0");
}

/// pictures for a person to look at: CADASTER_HAND=<folder> cargo test --profile work pictures_of_the_hand -- --ignored
#[test]
#[ignore = "writes pictures"]
fn pictures_of_the_hand() {
    let Ok(dir) = std::env::var("CADASTER_HAND") else { return };
    let shot = |a: &mut App, name: &str| a.script(&format!("shot {dir}/{name}.ppm")).unwrap();
    // the button is down, the mouse on its way
    let hold = |a: &mut App, p: [f64; 2], q: [f64; 2]| {
        let (p, q) = (spot(a, p), spot(a, q));
        a.moved(p.0, p.1);
        a.press(p.0, p.1, "left");
        a.moved(q.0, q.1);
    };
    let mut a = App::new(Settings::defaults());
    a.script("size 1400 900").unwrap();
    a.empty_project();
    shot(&mut a, "F1-empty-project-with-the-two-helper-lines");
    let mut a = app("");
    shot(&mut a, "F2-a-new-sketch-on-xy");
    let mut a = App::new(Settings::defaults());
    a.script("size 1400 900; rect from 0 0 to 60 50; extrude height 20; key v; view top; view fit").unwrap();
    a.mode = Mode::Model;
    let top = a.view.at(&[30.0, 25.0, 20.0], a.size.0, a.size.1);
    a.script(&format!("dclick {} {}; view corner; view fit", top[0], top[1])).unwrap();
    shot(&mut a, "F3-a-new-sketch-on-a-face");
    let mut a = app("key l");
    at(&mut a, 0.0, 0.0);
    at(&mut a, 40.0, 0.0);
    a.key(LINE_ARC_KEY);
    go(&mut a, 40.0, 20.0);
    shot(&mut a, "B1-line-then-arc-on-the-mouse");
    at(&mut a, 40.0, 20.0);
    a.key(LINE_ARC_KEY);
    go(&mut a, 10.0, 23.0);
    shot(&mut a, "B2-line-held-on-the-tangent-behind-the-arc");
    at(&mut a, 10.0, 23.0);
    let q = spot(&a, [0.0, 0.0]);
    a.moved(q.0 + 4.0, q.1 - 3.0);
    shot(&mut a, "B3-ring-and-word-close-before-the-click");
    a.script("key enter").unwrap();
    go(&mut a, 70.0, 60.0);
    shot(&mut a, "B4-ended-by-enter-open-chain-with-an-arc");
    let mut a = app("rect from 0 0 to 50 40; key l");
    let q = spot(&a, [25.0, 40.0]);
    a.moved(q.0 + 2.0, q.1 + 3.0);
    shot(&mut a, "B5-the-middle-of-a-line-is-caught");
    let mut a = app(PLATE);
    select(&mut a);
    let (p, q) = (spot(&a, [-5.0, 46.0]), spot(&a, [56.0, 8.0]));
    a.moved(p.0, p.1);
    a.press(p.0, p.1, "left");
    a.moved(q.0, q.1);
    shot(&mut a, "C1-a-frame-is-dragged");
    a.release("left");
    shot(&mut a, "C2-the-frame-took-a-line-and-the-circle");
    a.key('\x7f');
    shot(&mut a, "C3-deleted-the-rest-stays-open");
    let mut a = app(PLATE);
    select(&mut a);
    hold(&mut a, [10.0, 40.0], [14.0, 55.0]);
    shot(&mut a, "D1-a-line-is-dragged-its-neighbours-stretch");
    a.release("left");
    hold(&mut a, [50.0, 0.0], [70.0, -12.0]);
    shot(&mut a, "D2-a-corner-is-dragged");
    a.release("left");
    let mut a = app(PLATE);
    select(&mut a);
    let q = spot(&a, [0.0, 10.0]);
    a.script(&format!("dclick {} {}", q.0, q.1)).unwrap();
    hold(&mut a, [0.0, 10.0], [15.0, 15.0]);
    shot(&mut a, "D3-a-whole-outline-after-a-double-click");
    let mut a = app(PLATE);
    select(&mut a);
    at(&mut a, 50.0, 10.0);
    a.key('i');
    typed(&mut a, "12");
    shot(&mut a, "D4-move-with-a-picked-line-and-a-typed-way");
    let mut a = app("rect from 0 0 to 40 40; rect from 20 20 to 60 60");
    select(&mut a);
    go(&mut a, 50.0, 50.0);
    shot(&mut a, "E1-region-under-the-mouse");
    at(&mut a, 30.0, 30.0);
    go(&mut a, 90.0, 10.0);
    shot(&mut a, "E2-region-picked-before-the-tool");
    a.script("key e; view corner").unwrap();
    shot(&mut a, "E3-extrude-took-it-one-arrow");
    typed(&mut a, "25\t");
    shot(&mut a, "E4-plus-along-the-normal");
    a.pui.pull_field = Some(0);
    typed(&mut a, "-25\t");
    shot(&mut a, "E5-minus-against-the-normal-the-arrow-stays");
    a.script("view bottom; view flip; view corner; view flip").unwrap();
    shot(&mut a, "E6-the-same-from-behind");
    let mut a = app("rect from 0 0 to 60 50; extrude height 20; view corner; sketch cut on 1 face top; rect from 10 10 to 40 40; circle at 25 25 radius 8; view fit; key e");
    shot(&mut a, "E7-on-a-face-plus-is-out-of-the-body");
    typed(&mut a, "-8\t");
    shot(&mut a, "E8-on-a-face-minus-takes-away");
}
