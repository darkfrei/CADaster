// the tool Circle with a typed size: one circle by every click, until the tool is left
use crate::app::{App, Tool};
use crate::settings::Settings;

fn app() -> App {
    let mut a = App::new(Settings::defaults());
    a.script("size 1600 1200; ui sketch.xy; view top; view fit").unwrap();
    a
}

fn go(a: &mut App, what: &str) {
    a.script(what).unwrap();
}

fn circles(a: &App) -> Vec<String> {
    a.project.recipe().iter().filter(|l| l.starts_with("circle ")).cloned().collect()
}

#[test]
fn three_clicks_after_one_typed_size_make_three_circles_and_esc_ends_it() {
    let mut a = app();
    go(&mut a, "key c; key 8; key enter");
    assert!(circles(&a).is_empty() && a.note.starts_with("Circle: Diameter 8"), "{}", a.note);
    go(&mut a, "move 800 600");
    a.frame();
    go(&mut a, "click point 10 0 0; click point 30 0 0; click point 10 20 0");
    assert_eq!(circles(&a), ["circle at 10 0 radius 4", "circle at 30 0 radius 4", "circle at 10 20 radius 4"], "{}", a.note);
    // another number and Enter: another size; a number that is not confirmed counts at the click
    go(&mut a, "key 6; key enter; click point -10 0 0; key 2; click point -30 0 0");
    assert_eq!(&circles(&a)[3..], ["circle at -10 0 radius 3", "circle at -30 0 radius 1"], "{}", a.note);
    // the center typed: its circle is there at once
    go(&mut a, "key 5; key tab; key 7; key enter");
    assert_eq!(circles(&a)[5], "circle at 5 7 radius 1", "{}", a.note);
    go(&mut a, "key esc");
    assert!(a.tool == Tool::Select, "{}", a.note);
    // the tool again: center first, then the rim, as before
    go(&mut a, "key c; click point -10 -20 0");
    assert_eq!(circles(&a).len(), 6);
    go(&mut a, "click point -5 -20 0");
    assert_eq!(circles(&a)[6], "circle at -10 -20 radius 5");
    go(&mut a, "click point 30 -20 0");
    assert_eq!(circles(&a).len(), 7, "a size that was not typed does not hold");
}

#[test]
fn a_size_typed_after_the_center_makes_that_circle_alone() {
    // (two circles about one center, as the lesson of the brick draws its tube)
    let mut a = app();
    go(&mut a, "key c; click point 0 0 0; key 1; key 0; key enter; click point 0 0 0; key 6; key enter");
    assert_eq!(circles(&a), ["circle at 0 0 radius 5", "circle at 0 0 radius 3"], "{}", a.note);
}
