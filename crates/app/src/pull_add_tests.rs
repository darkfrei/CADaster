// the panel Extrude of a free sketch beside a part: Add is lit only when the pull joins it, New part shows the truth
use crate::app::App;
use crate::doc::Op;
use crate::settings::Settings;

fn go(a: &mut App, what: &str) {
    a.script(what).unwrap();
}

fn bodies(a: &App) -> usize {
    (0..a.project.nodes.len()).filter(|&i| a.part_of(i).is_some()).count()
}

fn lit(a: &App, label: &str) -> bool {
    a.named().into_iter().find(|n| n.is(label)).unwrap_or_else(|| panic!("no {label}: {}", a.note)).on
}

#[test]
fn the_second_pull_of_a_sketch_joins_when_add_is_lit() {
    let mut a = App::new(Settings::defaults());
    go(&mut a, "size 1600 1200; ribbon set direct; ui sketch.xz; rect from 0 0 to 20 20; key e; key 1; key 0; key enter");
    if a.pull().is_some() {
        go(&mut a, "key enter");
    }
    assert_eq!(bodies(&a), 1, "{}", a.note);
    go(&mut a, "click row \"Sketch.1\"; key e");
    // (the sketch was pulled before: nothing is taken until a region is clicked)
    let q = a.px([5.0, 5.0]);
    go(&mut a, &format!("click {} {}; click field \"Shift\"; key 1; key 0; click field \"Height\"; key 5; key tab", q[0], q[1]));
    let op = a.pull().unwrap().op;
    assert_eq!(op, Op::New, "{}", a.note);
    assert!(!lit(&a, "Add") && !lit(&a, "Take away"), "a part of its own: New part is ticked, Add is dark");
    go(&mut a, "click button \"Add\"");
    assert_eq!(a.pull().unwrap().op, Op::Add, "{}", a.note);
    assert!(lit(&a, "Add"));
    go(&mut a, "key enter");
    if a.pull().is_some() {
        go(&mut a, "key enter");
    }
    assert_eq!(bodies(&a), 1, "{}", a.note);
    assert!((a.part_of(a.project.part).unwrap().volume - 400.0 * 15.0).abs() < 1e-6, "{}", a.note);
}
