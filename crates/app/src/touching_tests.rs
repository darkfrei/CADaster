// lines at an angle and lines that touch: by command, and in the window by clicks, typed numbers and keys
use crate::app::{App, Tool};
use crate::settings::Settings;
use crate::touching::Own;
use cadaster_kernel::plane::{cross, dist, dot, sub, unit};

type P = [f64; 2];

/// to nine decimals, as a sketch keeps its points
const KEPT: f64 = 1e-9;

fn app(cmds: &str) -> App {
    let mut a = App::new(Settings::defaults());
    a.script(&format!("size 1255 1000; ui sketch.xy; {cmds}")).unwrap();
    assert!(!a.note.starts_with('!'), "{}", a.note);
    a
}

fn at(a: &App, p: P) -> (f64, f64) {
    let q = a.px(p);
    (q[0], q[1])
}

fn hover(a: &mut App, p: P) {
    let q = at(a, p);
    a.script(&format!("move {} {}", q.0, q.1)).unwrap();
}

fn click(a: &mut App, p: P) {
    let q = at(a, p);
    a.script(&format!("click {} {}", q.0, q.1)).unwrap();
}

fn keys(a: &mut App, words: &str) {
    words.split(' ').for_each(|k| a.script(&format!("key {k}")).unwrap());
}

fn last(a: &App) -> String {
    a.project.recipe().last().unwrap().clone()
}

fn newest(a: &App) -> (P, P) {
    let d = a.sketch_doc();
    d.line(d.lines_there().last().unwrap())
}

fn count(a: &App) -> usize {
    a.sketch_doc().lines_there().count()
}

fn near(a: P, b: P) -> bool {
    dist(a, b) < 1.5 * KEPT
}

/// how far a line runs beside a point
fn off(l: (P, P), c: P) -> f64 {
    cross(sub(l.1, l.0), sub(c, l.0)).abs() / dist(l.0, l.1)
}

/// the line touches this circle: as far from the centre as the radius, and the end lies on the circle
fn touches(l: (P, P), end: P, c: P, r: f64) {
    assert!((off(l, c) - r).abs() < 2.0 * KEPT, "{l:?} passes {c:?} at {}, not {r}", off(l, c));
    assert!((dist(end, c) - r).abs() < 2.0 * KEPT, "{end:?} lies {} from {c:?}, not {r}", dist(end, c));
}

fn way(l: (P, P), degrees: f64) {
    let (s, c) = degrees.to_radians().sin_cos();
    let long = dist(l.0, l.1);
    // (each end is kept to nine decimals: so far may the other end lie beside the way)
    let e = [l.0[0] + long * c, l.0[1] + long * s];
    assert!(dist(e, l.1) < 3.0 * KEPT, "{l:?} is not at {degrees}: {e:?}");
}

fn refused(a: &mut App, line: &str, why: &str) {
    let (n, log) = (count(a), a.project.recipe().len());
    assert!(!a.run(line), "{line} went through: {}", a.note);
    assert!(a.note.contains(why), "{line}: {}", a.note);
    assert_eq!((count(a), a.project.recipe().len()), (n, log), "{line} left something behind");
}

// ---------------------------------------------------------------- by command

#[test]
fn touch_a_line_at_an_angle_ends_at_a_length_at_a_foot_or_on_a_piece() {
    let mut a = app("line from 60 -50 to 60 50; circle at 0 40 radius 10; chain point 20 -30 arc 20 -50 around 20 -40 right; aux at 0 -70 dir 1 0");
    let mut made = |line: &str| {
        assert!(a.run(line), "{line}: {}", a.note);
        assert_eq!(last(&a), line);
        newest(&a)
    };
    let l = made("line from 0 0 angle 30 length 40");
    assert_eq!(l, ([0.0, 0.0], [34.641016151, 20.0]));
    way(l, 30.0);
    assert_eq!(made("line from 1 2 angle 90 length 7.5").1, [1.0, 9.5]);
    assert_eq!(made("line from 1 2 angle -180 length 7.5").1, [-6.5, 2.0]);
    way(made("line from 3 -4 angle 17.123456789 length 1000"), 17.123456789);
    // the foot of a point
    let l = made("line from 0 0 angle 45 to 10 0");
    assert_eq!(l.1, [5.0, 5.0]);
    // on a line, on a circle (the first place, or the one that is named), on an arc, on a helper line
    let l = made("line from 0 0 angle 30 onto line 0");
    assert!(near(l.1, [60.0, 60.0 * 30f64.to_radians().tan()]), "{l:?}");
    assert_eq!(made("line from 0 0 angle 90 onto circle 0").1, [0.0, 30.0]);
    assert_eq!(made("line from 0 0 angle 90 onto circle 0 near 0 60").1, [0.0, 50.0]);
    assert_eq!(made("line from 0 -40 angle 0 onto line 1").1, [30.0, -40.0]);
    assert_eq!(made("line from 0 0 angle 270 onto helper 2 aux").1, [0.0, -70.0]);
    assert!(a.note.starts_with("auxiliary line") && a.note.ends_with("70 mm at 270 degrees, ends on helper 2"), "{}", a.note);
    // one Undo, one line
    let n = count(&a);
    assert!(a.run("undo") && count(&a) == n - 1);
}

#[test]
fn touch_at_an_angle_lies_on_the_side_that_is_named_and_touches() {
    let (c, r) = ([12.3, -7.7], 8.25);
    let mut a = app(&format!("circle at {} {} radius {r}; line from -100 60 to 100 85", c[0], c[1]));
    for k in 0..24 {
        let deg = k as f64 * 15.0 + 0.37;
        let (s, co) = f64::to_radians(deg).sin_cos();
        for side in [1.0, -1.0] {
            for runs in [1.0, -1.0] {
                // beside the circle on this side, and ahead or behind
                let n = [c[0] - side * s * 20.0 + runs * co * 5.0, c[1] + side * co * 20.0 + runs * s * 5.0];
                assert!(a.run(&format!("line touching circle 0 angle {deg} length 40 near {} {}", n[0], n[1])), "{}", a.note);
                let l = newest(&a);
                touches(l, l.0, c, r);
                way(l, if runs > 0.0 { deg } else { deg + 180.0 });
                assert!((dist(l.0, l.1) - 40.0).abs() < 2.0 * KEPT);
                assert!(dist(l.0, [c[0] - side * s * r, c[1] + side * co * r]) < 2.0 * KEPT, "the other side: {l:?}");
                assert!(a.run("undo"), "{}", a.note);
                // the same with the foot of a point
                assert!(a.run(&format!("line touching circle 0 angle {deg} to {} {}", n[0], n[1])), "{}", a.note);
                let m = newest(&a);
                touches(m, m.0, c, r);
                assert!((dist(m.0, m.1) - 5.0).abs() < 2.0 * KEPT && dot(sub(m.1, m.0), sub(l.1, l.0)) > 0.0);
                assert!(a.run("undo"), "{}", a.note);
            }
        }
    }
    // parallel to a line, and as far as another piece
    assert!(a.run("line touching circle 0 parallel line 0 length 30 near 0 30"), "{}", a.note);
    let (l, b) = (newest(&a), a.sketch_doc().line(0));
    touches(l, l.0, c, r);
    assert!(cross(unit(sub(l.1, l.0)), unit(sub(b.1, b.0))).abs() < 1e-9);
    assert!(a.run("line touching circle 0 angle 90 onto line 0 near 20 60"), "{}", a.note);
    let l = newest(&a);
    touches(l, l.0, c, r);
    assert!(l.0[0] > c[0] && off(b, l.1) < KEPT, "{l:?}");
    assert!(a.note.contains("touches circle 0 at 20.55 -7.7, ends on line 0"), "{}", a.note);
}

#[test]
fn touch_from_a_point_and_two_circles_touch_to_the_last_digit() {
    let (c, r, e, q) = ([10.0, 5.0], 7.0, [48.5, 21.25], 12.6);
    let mut a = app(&format!("circle at 10 5 radius {r}; circle at {} {} radius {q}", e[0], e[1]));
    for k in 0..12 {
        let t = f64::to_radians(k as f64 * 30.0 + 4.0);
        let p = [c[0] + 25.3 * t.cos(), c[1] + 25.3 * t.sin()];
        let mut found = vec![];
        for side in [1.0, -1.0] {
            let n = [c[0] - side * r * t.sin(), c[1] + side * r * t.cos()];
            assert!(a.run(&format!("line from {} {} touching circle 0 near {} {}", p[0], p[1], n[0], n[1])), "{}", a.note);
            let l = newest(&a);
            touches(l, l.1, c, r);
            assert!(near(l.0, p) && dist(l.1, n) < r);
            found.push(l.1);
        }
        assert!(dist(found[0], found[1]) > r);
    }
    // the four lines of two circles
    let along = unit(sub(e, c));
    let up = [-along[1], along[0]];
    let mut found = vec![];
    for (s, t) in [(1.0, 1.0), (-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0)] {
        let (m, n) = ([c[0] + s * r * up[0], c[1] + s * r * up[1]], [e[0] + t * q * up[0], e[1] + t * q * up[1]]);
        assert!(a.run(&format!("line touching circle 0 circle 1 near {} {} {} {}", m[0], m[1], n[0], n[1])), "{}", a.note);
        let l = newest(&a);
        touches(l, l.0, c, r);
        touches(l, l.1, e, q);
        assert!(dot(sub(l.0, c), up) * s > 0.0 && dot(sub(l.1, e), up) * t > 0.0, "{s} {t}: {l:?}");
        found.push(l);
    }
    assert!((0..4).all(|i| (0..i).all(|j| !near(found[i].0, found[j].0))));
    // (one of the four again, asked for in the other order: that one goes first)
    assert!((0..4).all(|_| a.run("undo")), "{}", a.note);
    // and in the other order of the two
    assert!(a.run("line touching circle 1 circle 0 near 40 40 5 12"), "{}", a.note);
    let l = newest(&a);
    touches(l, l.0, e, q);
    touches(l, l.1, c, r);
}

#[test]
fn touch_an_arc_is_touched_on_the_arc_itself() {
    // the right half of a circle, and a quarter at the top left of another one
    let made = "chain point 0 -10 arc 0 10 around 0 0 left; chain point 60 10 arc 50 0 around 60 0 left";
    let mut a = app(made);
    assert!(a.run("line touching line 0 angle 90 length 20 near 30 5"), "{}", a.note);
    assert_eq!(newest(&a), ([10.0, 0.0], [10.0, 20.0]));
    assert!(a.run("undo"), "{}", a.note);
    // the place on the left side is on the rest of the circle: from there the other one is taken, and the answer says so
    assert!(a.run("line touching line 0 angle 90 length 20 near -30 5"), "{}", a.note);
    assert_eq!(newest(&a).0, [10.0, 0.0]);
    assert!(a.note.contains("beside the arc and was passed over"), "{}", a.note);
    refused(&mut a, "line touching line 1 angle -45 length 20 near 100 -50", "lies beside the arc");
    // (at 45 degrees the quarter is touched at its middle, up left)
    assert!(a.run("line touching line 1 angle 45 length 20 near 50 30"), "{}", a.note);
    touches(newest(&a), newest(&a).0, [60.0, 0.0], 10.0);
    refused(&mut a, "line from 100 0 touching line 1 near 60 10", "lies beside the arc");
    // (from a point on the axis both places lie on the right half)
    refused(&mut a, "line from 30 0 touching line 0", "2 lines fit");
}

#[test]
fn touch_what_is_no_such_line_is_refused_with_the_reason() {
    let mut a = app("circle at 0 0 radius 20; circle at 3 0 radius 5; line from 50 0 to 50 10; circle at 25 0 radius 5; spline points 80 0 90 10 100 0; circle at 0 0 radius 8");
    for (line, why) in [
        ("line from 1 1 touching circle 0 near 5 5", "1 1 lies inside circle 0: no line from there touches it"),
        ("line from 20 0 touching circle 0", "lies on circle 0 itself"),
        ("line from 40 0 touching circle 0", "2 lines fit"),
        ("line from 40 0 touching line 0", "line 0 is straight"),
        ("line from 40 0 touching line 1", "no circle and no arc"),
        ("line from 40 0 touching circle 9", "there is no circle 9"),
        ("line from 40 0 touching circle 0 angle 3 length 5", "laid down already"),
        ("line touching circle 0 circle 1", "circle 1 lies inside circle 0: no line touches both"),
        ("line touching circle 3 circle 0", "circle 3 lies inside circle 0"),
        ("line touching circle 0 circle 0", "one circle"),
        ("line touching circle 0 circle 2", "2 lines fit"),
        ("line touching circle 0 circle 2 near 1 1", "a point for each"),
        ("line touching circle 0 angle 30", "its end is missing"),
        ("line touching circle 0 length 30", "how it lies is missing"),
        ("line touching circle 0 angle 30 length 30", "near is missing"),
        ("line touching circle 0 angle 30 onto circle 1 near 0 30", "does not meet circle 1"),
        ("line touching circle 0 parallel line 1 length 5 near 1 1", "not straight"),
        ("line from 0 0 angle 30", "its end is missing"),
        ("line from 0 0 length 30", "the angle is missing"),
        ("line from 0 0 angle 30 length 0", "above 0"),
        ("line from 0 0 angle 30 length 5 to 3 3", "one end"),
        ("line from 0 0 angle 0 to -5 0", "lies behind the start"),
        ("line from 0 0 angle 180 onto line 0", "does not meet line 0"),
        ("line from 0 0 angle 45 onto line 0", "does not meet line 0"),
        ("line from 0 0 angle 0 onto circle", "onto needs 2 values"),
        ("line angle 30 length 5", "where does it begin"),
        ("line from 0 0 angle 30 parallel line 0 length 5", "not both"),
    ] {
        refused(&mut a, line, why);
    }
    // a word that is wrong in its form shows how it is written
    a.run("line touching line 0");
    assert!(a.note.contains("Example: line from 0 0 to 10 0"), "{}", a.note);
}

#[test]
fn touch_the_lines_are_tied_to_nothing_and_read_back_from_a_file() {
    let mut a = app("circle at 0 0 radius 10; circle at 50 0 radius 10");
    assert!(a.run("line touching circle 0 circle 1 near 0 10 50 10") && a.run("line touching circle 0 angle 30 length 20 near 30 30"), "{}", a.note);
    let was = a.sketch_doc().line(0);
    assert_eq!(was, ([0.0, 10.0], [50.0, 10.0]));
    assert!(a.run("movepiece circle 0 by 0 30") && a.sketch_doc().line(0) == was, "{}", a.note);
    assert!(a.run("movepiece line 1 by 5 5") && a.run("delete line 0"), "{}", a.note);
    let (l, log) = (a.sketch_doc().line(1), a.project.recipe().join("; "));
    // the log makes the same again
    let mut b = App::new(Settings::defaults());
    b.script(&log).unwrap();
    assert_eq!((b.sketch_doc().line(1), count(&b)), (l, 1), "{}", b.note);
    // with nothing open a line at an angle begins a sketch, as every line does; one that touches finds nothing
    let mut c = App::new(Settings::defaults());
    assert!(c.run("line from 0 0 angle 30 length 40") && count(&c) == 1, "{}", c.note);
    let mut c = App::new(Settings::defaults());
    assert!(!c.run("line touching circle 0 angle 30 length 40 near 0 0") && c.project.nodes.is_empty(), "{}", c.note);
}

// ---------------------------------------------------------------- in the window

#[test]
fn touch_window_a_line_at_an_angle_by_typed_numbers_and_clicks() {
    let mut a = app("line from 60 -60 to 60 60; circle at -40 0 radius 10; ui sketch.line_angle");
    // (the line shown by numbers that are not confirmed yet: the old way)
    a.set.put_quiet("fields.apply", "each_key");
    assert_eq!(a.touch_way(), Some(Own::Angle));
    // the angle is the first field, the length the next
    click(&mut a, [0.0, 0.0]);
    hover(&mut a, [21.0, 33.0]);
    keys(&mut a, "3 0 tab 4 0 enter");
    assert_eq!(last(&a), "line from 0 0 angle 30 length 40", "{}", a.note);
    // the way stays on and the next click begins anew
    assert!(a.touch_way() == Some(Own::Angle) && a.pending.is_empty());
    // a click: its foot, exactly at the angle
    click(&mut a, [0.0, 0.0]);
    keys(&mut a, "1 7 . 5");
    click(&mut a, [31.234, 22.0]);
    let l = newest(&a);
    way(l, 17.5);
    assert!(dot(sub([31.234, 22.0], l.1), sub(l.1, l.0)).abs() < 1e-6 && last(&a).starts_with("line from 0 0 angle 17.5 to "), "{}", last(&a));
    // near a line it ends on it, wherever along it the mouse is, and says so
    click(&mut a, [0.0, 0.0]);
    keys(&mut a, "3 0");
    hover(&mut a, [60.3, 50.0]);
    let (wish, shown) = a.touch_now().unwrap().unwrap();
    assert_eq!(wish.words(), "line from 0 0 angle 30 onto line 0 near 60 34.641016151");
    click(&mut a, [60.3, 50.0]);
    assert!(near(newest(&a).1, shown.b) && newest(&a).1 == [60.0, 34.641016151]);
    // a circle is met twice: the place nearer to the mouse
    for (x, y) in [(-30.0, 3.0), (-50.0, -3.0)] {
        click(&mut a, [0.0, 0.0]);
        keys(&mut a, "1 8 0");
        let on = [x, 0.0];
        let k = 10.0 / dist([x, y], [-40.0, 0.0]);
        click(&mut a, [-40.0 + (x + 40.0) * k, y * k]);
        assert_eq!(newest(&a).1, on, "{}", last(&a));
    }
    // with Shift nothing holds the end; and a typed length counts beside a piece too
    click(&mut a, [0.0, 0.0]);
    keys(&mut a, "0");
    a.script("shift on").unwrap();
    click(&mut a, [60.3, 5.0]);
    a.script("shift off").unwrap();
    assert!((newest(&a).1[0] - 60.3).abs() < 1e-6, "{}", last(&a));
    click(&mut a, [0.0, 0.0]);
    keys(&mut a, "0 tab 5 5");
    click(&mut a, [60.0, 5.0]);
    assert_eq!(newest(&a).1, [55.0, 0.0]);
    // X, Y and the deltas say the end along the angle; a later one takes the place of the one before
    click(&mut a, [5.0, 5.0]);
    hover(&mut a, [20.0, 30.0]);
    keys(&mut a, "4 5 tab 7 tab 1 0 enter");
    assert_eq!(newest(&a), ([5.0, 5.0], [15.0, 15.0]), "{}", last(&a));
    click(&mut a, [5.0, 5.0]);
    keys(&mut a, "3 0 tab tab tab tab 2 5 enter");
    assert_eq!(newest(&a).1[0], 25.0);
    way(newest(&a), 30.0);
    // behind the start: no line, and the reason
    let n = count(&a);
    click(&mut a, [5.0, 5.0]);
    keys(&mut a, "0");
    click(&mut a, [-20.0, 5.0]);
    assert!(count(&a) == n && a.note.contains("side the line runs to"), "{}", a.note);
    // Esc lets go of the line, the tool stays; no angle typed: a plain line to the point that is caught
    keys(&mut a, "esc esc");
    assert!(a.pending.is_empty() && a.tool == Tool::Line);
    click(&mut a, [0.0, 0.0]);
    click(&mut a, [60.0, 60.0]);
    assert_eq!(last(&a), "line from 0 0 to 60 60");
    keys(&mut a, "l");
    assert_eq!(a.touch_way(), None);
}

#[test]
fn touch_window_at_an_angle_to_the_side_of_the_mouse_and_parallel() {
    let mut a = app("circle at 0 0 radius 10; line from -60 40 to 60 60; ui sketch.line_touch_angle");
    // (the line shown by numbers that are not confirmed yet: the old way)
    a.set.put_quiet("fields.apply", "each_key");
    // a number before the circle is refused, and a click beside it says what is wanted
    keys(&mut a, "3");
    assert!(a.note.contains("click the circle or arc first") && a.typed.is_empty(), "{}", a.note);
    click(&mut a, [30.0, 0.0]);
    assert!(a.note.contains("click a circle or an arc") && a.pending.is_empty(), "{}", a.note);
    click(&mut a, [10.0, 0.0]);
    // without an angle there is no line yet
    click(&mut a, [30.0, -20.0]);
    assert!(a.note.contains("type the angle first"), "{}", a.note);
    hover(&mut a, [30.0, -20.0]);
    keys(&mut a, "0 tab 2 5");
    assert_eq!(a.touch_now().unwrap().unwrap().1.b, [25.0, -10.0]);
    hover(&mut a, [-30.0, 20.0]);
    assert_eq!(a.touch_now().unwrap().unwrap().1.b, [-25.0, 10.0]);
    keys(&mut a, "enter");
    assert_eq!(last(&a), "line touching circle 0 angle 0 length 25 near -25 10", "{}", a.note);
    assert_eq!(newest(&a), ([0.0, 10.0], [-25.0, 10.0]));
    // parallel to a line that is clicked, then a click for the end; Back takes the line away first
    click(&mut a, [10.0, 0.0]);
    click(&mut a, [0.0, 50.0]);
    assert!(a.note.contains("parallel to line 0"), "{}", a.note);
    keys(&mut a, "back");
    assert!(a.way.beside.is_none() && a.pending.len() == 1);
    click(&mut a, [0.0, 50.0]);
    click(&mut a, [30.0, -8.0]);
    let l = newest(&a);
    touches(l, l.0, [0.0, 0.0], 10.0);
    assert!(l.0[1] < 0.0 && last(&a).starts_with("line touching circle 0 parallel line 0 to "), "{}", last(&a));
    assert!(cross(unit(sub(l.1, l.0)), unit([120.0, 20.0])).abs() < 1e-9);
    // it ends on a piece near the mouse
    click(&mut a, [10.0, 0.0]);
    keys(&mut a, "9 0");
    click(&mut a, [12.0, 52.0]);
    assert!(last(&a).contains(" angle 90 onto line 0 near 10 "), "{}", last(&a));
    assert!(newest(&a).0 == [10.0, 0.0] && off(a.sketch_doc().line(0), newest(&a).1) < KEPT);
    // picked before the way is chosen
    a.script("key v").unwrap();
    click(&mut a, [-7.0710678, -7.0710678]);
    a.script("ui sketch.line_touch_angle").unwrap();
    assert!(a.way.picks.len() == 1 && a.pending.len() == 1, "{}", a.note);
}

#[test]
fn touch_window_from_a_point_and_two_circles() {
    let mut a = app("circle at 0 0 radius 10; circle at 60 0 radius 15; ui sketch.line_touch_point");
    click(&mut a, [30.0, 40.0]);
    // over the circle the line is shown; the one nearer to the mouse
    hover(&mut a, [10.0, 0.0]);
    let right = a.touch_now().unwrap().unwrap().1.b;
    hover(&mut a, [-10.0, 0.0]);
    let left = a.touch_now().unwrap().unwrap().1.b;
    assert!(right[0] > left[0] && dist(right, left) > 10.0);
    click(&mut a, [-10.0, 0.0]);
    let l = newest(&a);
    assert!(l == ([30.0, 40.0], left) && a.pending.is_empty());
    touches(l, l.1, [0.0, 0.0], 10.0);
    // from inside: nothing is made
    let n = count(&a);
    click(&mut a, [3.0, 4.0]);
    click(&mut a, [10.0, 0.0]);
    assert!(count(&a) == n && a.note.contains("lies inside circle 0: no line from there touches it"), "{}", a.note);
    keys(&mut a, "7");
    assert!(a.typed.is_empty() && a.note.contains("no number belongs here"), "{}", a.note);
    // Enter lets go
    keys(&mut a, "enter");
    assert!(a.pending.is_empty() && a.tool == Tool::Line && count(&a) == n);
    // the first point by typed numbers
    keys(&mut a, "2 0 tab 3 0 enter");
    assert_eq!(a.pending, vec![[20.0, 30.0]], "{}", a.note);
    // two circles: the tab of the panel lets go of the point
    a.script("ui sketch.line_touch_two").unwrap();
    assert!(a.pending.is_empty());
    for (p, q, c, d) in [([0.0, 10.0], [60.0, 15.0], 1.0, 1.0), ([0.0, -10.0], [60.0, 15.0], -1.0, 1.0), ([0.0, -10.0], [60.0, -15.0], -1.0, -1.0)] {
        click(&mut a, p);
        // (the same circle is none for the second)
        click(&mut a, [-10.0, 0.0]);
        assert!(a.note.contains("same circle"), "{}", a.note);
        click(&mut a, q);
        let l = newest(&a);
        touches(l, l.0, [0.0, 0.0], 10.0);
        touches(l, l.1, [60.0, 0.0], 15.0);
        assert!(l.0[1] * c > 0.0 && l.1[1] * d > 0.0, "{l:?}");
        // the log makes what the clicks made
        let was = last(&a);
        assert!(a.run("undo") && a.run(&was) && newest(&a) == l, "{was}");
    }
    // Back takes the first circle back
    click(&mut a, [0.0, 10.0]);
    keys(&mut a, "back");
    assert!(a.pending.is_empty() && a.way.picks.is_empty());
}

#[test]
fn touch_window_a_way_goes_on_from_a_chain_and_a_tool_begins_with_line_again() {
    let mut a = app("key l");
    click(&mut a, [0.0, 0.0]);
    click(&mut a, [20.0, 0.0]);
    a.script("ui sketch.line_angle").unwrap();
    // the chain is kept, open, and the line begins in its end
    assert!(last(&a) == "chain points 0 0 20 0" && a.pending == vec![[20.0, 0.0]], "{} {:?}", last(&a), a.pending);
    keys(&mut a, "4 5 tab 1 0 enter");
    assert_eq!(last(&a), "line from 20 0 angle 45 length 10");
    // Space: a chain from the point that is begun
    click(&mut a, [0.0, 0.0]);
    a.script("key u+e0d8").unwrap();
    assert!(a.touch_way().is_none() && a.pending.len() == 1);
    keys(&mut a, "esc");
    a.script("ui sketch.line_touch_two; key c; key l").unwrap();
    assert_eq!((a.touch_way(), a.way.line), (None, 0));
    // every way has a button, a tab and a line of the corner list with a picture of its own
    let lines = crate::ribbon_core::default_menu("ui sketch.line", "Sketch", "Draw");
    for b in crate::touching::BUTTONS {
        a.script(&format!("ui {}", b.1)).unwrap();
        assert_eq!(a.touch_way(), Some(b.0));
        assert!(crate::chain::LINE_WAYS.iter().filter(|w| w.own == Some(b.0)).count() == 1);
        assert!(lines.iter().any(|l| l.run == format!("ui {}", b.1) && l.icon == b.3) && crate::icons::builtin_strokes(b.3).is_some());
    }
}

#[test]
fn touch_window_in_an_empty_project_a_line_ends_on_a_line_of_its_first_sketch() {
    let mut a = App::new(Settings::defaults());
    a.script("size 1255 1000; ui sketch.line_angle").unwrap();
    click(&mut a, [-20.0, -10.0]);
    keys(&mut a, "3 0");
    click(&mut a, [0.0, 7.0]);
    assert_eq!(last(&a), format!("line from -20 -10 angle 30 onto helper 1 near 0 {}", newest(&a).1[1]), "{}", a.note);
    assert_eq!(newest(&a).1[0], 0.0);
}

// ---------------------------------------------------------------- what a person met in the real window

fn field(a: &App) -> crate::drawing::Value {
    a.draw_fields()[a.draw_field_now()]
}

#[test]
fn touch_window_a_clicked_line_gives_the_angle_and_the_cursor_stands_in_length() {
    use crate::drawing::Value;
    let mut a = app("circle at 0 0 radius 10; line from -60 40 to 60 60; ui sketch.line_touch_angle");
    click(&mut a, [10.0, 0.0]);
    assert_eq!(field(&a), Value::Angle);
    click(&mut a, [0.0, 50.0]);
    assert_eq!(field(&a), Value::Length);
    hover(&mut a, [30.0, -20.0]);
    let m = a.touch_now().unwrap().unwrap().1.b;
    assert!((a.touch_beside_angle(m).unwrap() - 9.462322208).abs() < 1e-6);
    assert!(a.touch_says().starts_with("type the length"), "{}", a.touch_says());
    keys(&mut a, "2 0 enter");
    assert!(last(&a).starts_with("line touching circle 0 parallel line 0 length 20 near "), "{}", a.note);
    assert!((dist(newest(&a).0, newest(&a).1) - 20.0).abs() < 1e-6);
    // the same when the line was picked before the way was chosen
    a.script("key v").unwrap();
    click(&mut a, [30.0, 55.0]);
    a.script("ui sketch.line_touch_angle").unwrap();
    click(&mut a, [0.0, -10.0]);
    assert_eq!(field(&a), Value::Length, "{}", a.note);
}

#[test]
fn touch_window_enter_after_the_angle_goes_on_to_the_length_and_makes_nothing() {
    use crate::drawing::Value;
    let mut a = app("circle at 0 0 radius 10; ui sketch.line_angle");
    for (way, start) in [("ui sketch.line_angle", [20.0, 20.0]), ("ui sketch.line_touch_angle", [10.0, 0.0])] {
        a.script(way).unwrap();
        let n = count(&a);
        click(&mut a, start);
        hover(&mut a, [30.0, 30.0]);
        assert!(a.line_key_words().ends_with("Enter: let go"));
        keys(&mut a, "3 0");
        assert!(a.line_key_words().ends_with("Enter: length"), "{}", a.line_key_words());
        keys(&mut a, "enter");
        assert!(count(&a) == n && a.pending.len() == 1 && field(&a) == Value::Length, "{way}: {}", a.note);
        assert!(a.touch_says().starts_with("type the length"), "{}", a.touch_says());
        // once more: still nothing
        keys(&mut a, "enter");
        assert!(count(&a) == n && a.pending.len() == 1, "{way}: {}", a.note);
        keys(&mut a, "2 5 enter");
        assert!(count(&a) == n + 1 && a.pending.is_empty(), "{way}: {}", a.note);
        // nothing typed: Enter lets go
        click(&mut a, start);
        keys(&mut a, "enter");
        assert!(count(&a) == n + 1 && a.pending.is_empty() && a.tool == Tool::Line, "{way}: {}", a.note);
    }
}

#[test]
fn touch_a_line_that_is_there_already_is_not_made() {
    let mut a = app("line from 0 0 to 40 0; circle at 0 30 radius 10; circle at 60 30 radius 10; line touching circle 0 circle 1 near 0 40 60 40");
    for (line, k) in [
        ("line from 0 0 to 40 0", 0),
        ("line from 40 0 to 0 0", 0),
        ("line from 0 0 angle 0 length 40", 0),
        ("line from 40 0 angle 180 to 0 5", 0),
        ("line touching circle 0 circle 1 near 0 40 60 40", 1),
        ("line touching circle 1 circle 0 near 60 40 0 40", 1),
        ("chain points 40 20 40 0 0 0", 0),
        ("poly points 0 0 40 0 20 -20", 0),
    ] {
        refused(&mut a, line, &format!("this line is there already (line {k})"));
    }
    refused(&mut a, "chain points 70 0 80 0 70 0", "two of its pieces lie on each other");
    // an auxiliary line over a real one is another thing, once
    assert!(a.run("line from 0 0 to 40 0 aux"), "{}", a.note);
    refused(&mut a, "line from 40 0 to 0 0 aux", "there already");
    // an arc: the same side is the same, the other side is not
    assert!(a.run("chain point 0 -40 arc 20 -40 around 10 -40 left"), "{}", a.note);
    let arc = a.sketch_doc().lines_there().last().unwrap();
    refused(&mut a, "chain point 20 -40 arc 0 -40 around 10 -40 right", &format!("this arc is there already (arc {arc})"));
    assert!(a.run("chain point 0 -40 arc 20 -40 around 10 -40 right"), "{}", a.note);
    assert!(a.run("line from 0 -40 to 20 -40"), "{}", a.note);
    // a file that has such lines from before is read as it was
    let mut b = App::new(Settings::defaults());
    b.load(&format!("{}\nline from 1 1 to 2 2", App::FILE_HEAD)).unwrap();
    b.project.replaying = true;
    assert!(b.run("line from 1 1 to 2 2"), "{}", b.note);
    b.project.replaying = false;
    assert!(b.run("line from 5 5 to 6 6") && b.run("undo") && count(&b) == 2, "{}", b.note);
}

#[test]
fn touch_window_no_click_makes_a_line_twice() {
    let mut a = app("circle at 0 30 radius 10; circle at 60 30 radius 10; line from 0 0 to 40 0; ui sketch.line_touch_two");
    click(&mut a, [0.0, 40.0]);
    click(&mut a, [60.0, 40.0]);
    let n = count(&a);
    click(&mut a, [0.0, 40.0]);
    click(&mut a, [60.0, 40.0]);
    assert!(count(&a) == n && a.note.contains("this line is there already (line 1)"), "{}", a.note);
    // the chain: the click is refused, the chain stays on the mouse
    a.script("key l; key l").unwrap();
    click(&mut a, [40.0, 0.0]);
    click(&mut a, [0.0, 0.0]);
    assert!(a.pending.len() == 1 && a.note.contains("this line is there already (line 0)"), "{}", a.note);
    click(&mut a, [40.0, -20.0]);
    click(&mut a, [40.0, 0.0]);
    assert!(a.pending.len() == 2 && a.note.contains("same line back again"), "{}", a.note);
    click(&mut a, [0.0, 0.0]);
    assert_eq!(a.pending.len(), 3, "{}", a.note);
    click(&mut a, [40.0, -20.0]);
    assert!(a.pending.len() == 3 && a.note.contains("in the chain already"), "{}", a.note);
    // Close would lay a line on line 0: refused, and Enter keeps what was drawn
    a.script("key u+e0d9").unwrap();
    assert!(a.pending.len() == 3 && a.note.contains("there already (line 0): Enter ends the chain open"), "{}", a.note);
    keys(&mut a, "enter");
    assert!(count(&a) == n + 2 && a.pending.is_empty(), "{}", a.note);
}

#[test]
fn touch_window_a_circle_wins_over_a_line_where_a_circle_is_waited_for() {
    let mut a = app("circle at 0 0 radius 20; circle at 60 0 radius 10; line touching circle 0 circle 1 near 0 -20 60 -10");
    let l = newest(&a);
    a.script("ui sketch.line_touch_two").unwrap();
    click(&mut a, [0.0, 20.0]);
    // exactly where the older line touches the small circle: its end lies there too
    hover(&mut a, l.1);
    assert!(a.touch_now().unwrap().is_ok());
    click(&mut a, l.1);
    assert!(a.pending.is_empty() && !a.note.starts_with("! click"), "{}", a.note);
}

#[test]
fn touch_window_what_was_refused_is_not_said_over_a_good_preview() {
    let mut a = app("circle at 0 0 radius 20; circle at 60 0 radius 10; ui sketch.line_touch_two");
    assert!(a.right_taken());
    click(&mut a, [0.0, 20.0]);
    click(&mut a, [30.0, 40.0]);
    assert!(a.note.contains("click the other circle or arc"), "{}", a.note);
    // (the mouse as the window moves it: a script takes the note away while it runs)
    let mouse = |a: &mut App, p: P| {
        let q = at(a, p);
        a.moved(q.0, q.1);
    };
    mouse(&mut a, [30.0, 30.0]);
    assert!(a.note.contains("click the other circle or arc"), "{}", a.note);
    mouse(&mut a, [60.0, 10.0]);
    assert_eq!(a.note, "");
    // the note of a list is gone when a way is taken from it
    a.script("ui sketch.line_angle").unwrap();
    let lines = crate::ribbon_core::default_menu("ui sketch.line", "Sketch", "Draw");
    a.open_ribbon_lines("Line", lines.clone(), 10.0, 100.0);
    assert!(a.note.starts_with("Line, more: "), "{}", a.note);
    a.popup_do("ribbon_menu", &crate::ribbon::menu_item(&lines[4]));
    assert_eq!((a.touch_way(), a.note.as_str()), (Some(Own::TwoRounds), ""));
    // the name of a way is the same in the list and on its tab
    for (line, way) in lines[1..].iter().zip(crate::chain::LINE_WAYS.iter().filter(|w| w.own.is_some())) {
        assert_eq!(line.label, way.name);
    }
}

#[test]
fn touch_the_angle_is_said_as_typed_and_an_arc_is_called_an_arc() {
    let mut a = app("line from -60 -50 to -60 50; chain point 0 -10 arc 0 10 around 0 0 left; circle at 60 0 radius 10");
    for (line, said) in [
        ("line from 0 40 angle 250 length 5", "at 250 degrees"),
        ("line from 0 50 angle -30 length 5", "at -30 degrees"),
        ("line from 0 45 angle 180 onto line 0", "at 180 degrees"),
        // (the side of `near` turns it round)
        ("line touching circle 0 angle 0 length 5 near 40 20", "at 180 degrees"),
        ("line touching circle 0 angle 70 length 5 near 40 0", "at 250 degrees"),
    ] {
        assert!(a.run(line) && a.note.contains(said), "{line}: {}", a.note);
    }
    refused(&mut a, "line from 0 40 angle 250 onto circle 0", "at 250 degrees does not meet circle 0");
    assert!(a.run("line touching arc 1 angle 90 length 20 near 30 5"), "{}", a.note);
    assert!(a.note.contains("touches arc 1 at 10 0") && last(&a) == "line touching arc 1 angle 90 length 20 near 30 5", "{} / {}", a.note, last(&a));
    assert!(a.run("line from 0 0 angle 0 onto arc 1") && a.note.contains("ends on arc 1"), "{}", a.note);
    assert!(a.run("sketch:line { from = {0, 1}, angle = 0, onto = {\"arc\", id = 1} }"), "{}", a.note);
    refused(&mut a, "line from 0 2 angle 180 onto arc 0", "there is no arc 0 (line 0 is not an arc)");
    refused(&mut a, "line from 30 0 touching arc 1", "2 lines fit");
    refused(&mut a, "line from -100 0 touching line 1", "beside the arc (arc 1)");
    // selected, and beside the mouse
    a.script("key v").unwrap();
    click(&mut a, [7.0710678, 7.0710678]);
    assert_eq!(a.pieces_words(), "arc 1");
}

#[test]
fn touch_window_the_panel_says_the_way_and_has_no_button_that_never_lights() {
    let mut a = app("circle at 0 0 radius 10");
    for (b, title) in crate::touching::BUTTONS.iter().zip(["Line: at angle", "Line: touching, angle", "Line: touching, from point", "Line: touching two"]) {
        a.script(&format!("ui {}", b.1)).unwrap();
        assert_eq!(a.touch_title(), title);
        assert_eq!(a.line_buttons(0.0, 0.0).iter().map(|x| x.4).collect::<Vec<_>>(), ["Back"]);
    }
    a.script("key l").unwrap();
    assert_eq!((a.touch_title(), a.line_buttons(0.0, 0.0).len()), ("Line / Arc", 3));
}
