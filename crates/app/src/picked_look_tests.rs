// the window: which face is selected, and which last (picked_look.rs), by clicks and pixels
use crate::app::{App, Mode};
use crate::settings::Settings;
use crate::view::blend;

const W: usize = 1000;
const H: usize = 700;

/// a plate 40 x 30 x 10, seen from the corner, nothing selected
fn plate() -> App {
    let mut a = App::new(Settings::defaults());
    go(&mut a, "size 1000 700; rect from 0 0 to 40 30; extrude height 10; hide row Sketch.1; select off; view corner; view fit");
    a.mode = Mode::Model;
    go(&mut a, "view fit");
    a
}

fn go(a: &mut App, script: &str) {
    a.script(script).unwrap();
    assert!(!a.note.starts_with('!'), "{script}: {}", a.note);
}

fn click(a: &mut App, p: [f64; 3]) {
    let s = a.view.at(&p, W, H);
    // the mouse goes to an empty place after it: no edge or face is under it in the picture
    go(a, &format!("click {} {}; move 990 400", s[0], s[1]));
}

fn picture(a: &App) -> Vec<u32> {
    let c = a.frame();
    let mut px = vec![0; c.w * c.h];
    crate::soft::paint(&c, &mut px);
    px
}

fn at(a: &App, px: &[u32], p: [f64; 3]) -> u32 {
    let s = a.view.at(&p, W, H);
    px[s[1] as usize * W + s[0] as usize]
}

fn near(a: u32, b: u32) -> bool {
    [16, 8, 0].into_iter().all(|s| ((a >> s) & 255).abs_diff((b >> s) & 255) <= 1)
}

// places in the top and the front face, and on edges: of the top, the one between front and side, the lowest of the side
const TOP: [f64; 3] = [7.0, 25.0, 10.0];
const FRONT: [f64; 3] = [33.0, 0.0, 3.0];
const TOP_BACK: [f64; 3] = [12.0, 30.0, 10.0];
const TOP_FRONT: [f64; 3] = [14.0, 0.0, 10.0];
const CORNER: [f64; 3] = [40.0, 0.0, 3.0];
const SIDE_LOW: [f64; 3] = [40.0, 20.0, 0.0];

#[test]
fn a_selected_face_is_outlined_and_filled_and_the_last_one_can_be_told() {
    let mut a = plate();
    // (the last one starts with the colour of the others: a colour of its own shows which it is)
    let started = (a.col("selected"), a.col("selected_last"), a.set.n("view.selected_opacity"), a.set.n("view.selected_last_opacity"));
    assert_eq!(started, (0xff8a1a, 0xff8a1a, 0.4, 0.4));
    go(&mut a, "set colors.selected_last #ffd800");
    let before = picture(&a);
    let (orange, yellow, green) = (a.col("selected"), a.col("selected_last"), a.col("active"));
    click(&mut a, TOP);
    let px = picture(&a);
    // one face: it is the last one. Its outline and the layer over it; the other edges of the part stay green
    assert_eq!(at(&a, &px, TOP_BACK), yellow);
    assert_eq!(at(&a, &px, TOP_FRONT), yellow);
    assert!(near(at(&a, &px, TOP), blend(at(&a, &before, TOP), yellow, 0.4)), "{:06x} {:06x}", at(&a, &px, TOP), at(&a, &before, TOP));
    assert_eq!(at(&a, &px, SIDE_LOW), green);
    assert_eq!(at(&a, &px, FRONT), at(&a, &before, FRONT));
    // two faces: the first turns orange, the edge they share is yellow
    a.ctrl = true;
    click(&mut a, FRONT);
    let px = picture(&a);
    assert_eq!(at(&a, &px, TOP_BACK), orange);
    assert_eq!(at(&a, &px, TOP_FRONT), yellow);
    assert_eq!(at(&a, &px, CORNER), yellow);
    assert!(near(at(&a, &px, TOP), blend(at(&a, &before, TOP), orange, 0.4)));
    assert!(near(at(&a, &px, FRONT), blend(at(&a, &before, FRONT), yellow, 0.4)));
    // the last one is taken out: the one before it is yellow again
    click(&mut a, FRONT);
    assert_eq!(a.chosen.faces.len(), 1, "{}", a.note);
    let px = picture(&a);
    assert_eq!(at(&a, &px, TOP_BACK), yellow);
    assert_eq!(at(&a, &px, SIDE_LOW), green);
}

#[test]
fn the_settings_of_the_outline_and_of_the_last_layer_act() {
    let mut a = plate();
    let before = picture(&a);
    go(&mut a, "set view.selected_last_opacity 0.5; set colors.selected_last #ff00ff");
    click(&mut a, TOP);
    let px = picture(&a);
    assert!(near(at(&a, &px, TOP), blend(at(&a, &before, TOP), 0xff00ff, 0.5)));
    let wide = |a: &App| picture(a).iter().filter(|p| **p == 0xff00ff).count();
    let three = wide(&a);
    go(&mut a, "set view.selected_outline_pixels 7");
    assert!(wide(&a) > three * 3 / 2, "{three} {}", wide(&a));
}

#[test]
fn of_whole_parts_the_last_can_be_told_and_a_face_and_a_part_go_together() {
    let mut a = plate();
    go(&mut a, "set colors.selected_last #ffd800");
    go(&mut a, "part name Second; rect from 60 0 to 90 30; extrude height 10; hide row Sketch.2; select off");
    a.mode = Mode::Model;
    go(&mut a, "view fit");
    a.view.zoom *= 0.35;
    let other = [90.0, 0.0, 3.0];
    let (orange, yellow) = (a.col("selected"), a.col("selected_last"));
    go(&mut a, "select row \"Part.1\" \"Second\"");
    let px = picture(&a);
    assert_eq!(at(&a, &px, CORNER), orange);
    assert_eq!(at(&a, &px, other), yellow);
    // a part selected, then a face of the other with Ctrl: the face is the last
    go(&mut a, "select off; select row Second");
    a.ctrl = true;
    click(&mut a, TOP);
    let px = picture(&a);
    assert_eq!(at(&a, &px, TOP_BACK), yellow);
    assert_eq!(at(&a, &px, other), orange);
}
