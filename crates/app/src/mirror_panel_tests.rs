use crate::app::App;
use crate::settings::Settings;

// a block from 0 to 40, 20, 10 with a hole at x 30, seen from a corner; nothing selected
fn app() -> App {
    let mut a = App::new(Settings::defaults());
    a.script("size 1800 1220; ribbon set direct; sketch xy; rect from 0 0 to 40 20; extrude height 10; sketch add on 1 face top; circle at 30 10 radius 4; extrude cut through; select off; view corner; view fit").unwrap();
    crate::glide::finish(&mut a);
    a
}

fn go(a: &mut App, line: &str) {
    a.script(line).unwrap_or_else(|e| panic!("{line}: {e}"));
    crate::glide::finish(a);
}

fn volume(a: &App) -> f64 {
    a.project.doc_at(a.project.part).unwrap().part.as_ref().unwrap().volume
}

const HOLE: f64 = std::f64::consts::PI * 16.0 * 10.0;

/// how many triangles of the picture are in the pale colour of the ghost
fn ghosts(a: &App) -> usize {
    a.mirroring().map_or(0, |s| s.ghosts.iter().map(|g| g.1.triangles.len()).sum())
}

#[test]
fn a_click_on_a_face_shows_the_ghost_and_enter_joins() {
    let mut a = app();
    let n = (a.project.nodes.len(), a.project.recipe().len());
    go(&mut a, "click button \"Modeling | Model | Mirror\"");
    assert!(a.mirroring().is_some() && ghosts(&a) == 0, "{}", a.note);
    // (the three planes can be clicked and carry their names)
    let quiet = a.frame().solid.len();
    // the side x = 40 is not seen from everywhere: y = 0 or x = 40, whichever the corner view shows
    let (o, w) = ([40.0, 10.0, 5.0], [20.0, 0.0, 5.0]);
    let at = if a.plane_under(a.view.at(&o, 1800, 1220)[0], a.view.at(&o, 1800, 1220)[1]).is_ok_and(|p| p.starts_with("face")) { o } else { w };
    go(&mut a, &format!("click point {} {} {}", at[0], at[1], at[2]));
    assert!(a.mirror_command().unwrap().starts_with("mirror join row \"Part.1\" about plane "), "{:?} {}", a.mirror_command(), a.note);
    assert!(a.note.contains("one body") && ghosts(&a) > 10, "{}", a.note);
    assert!(a.frame().solid.len() > quiet, "the ghost is drawn");
    assert_eq!((a.project.nodes.len(), a.project.recipe().len()), n, "nothing is made before OK");
    go(&mut a, "key enter");
    assert!(a.mirroring().is_none(), "{}", a.note);
    assert_eq!((a.project.nodes.len(), a.project.recipe().len()), (n.0, n.1 + 1));
    assert!((volume(&a) - 2.0 * (8000.0 - HOLE)).abs() < 1e-3, "{}", volume(&a));
    go(&mut a, "undo");
    assert!((volume(&a) - (8000.0 - HOLE)).abs() < 1e-3);
}

#[test]
fn a_plane_that_does_not_touch_says_so_before_ok() {
    let mut a = app();
    go(&mut a, "key \u{e0e5}; click button YZ; key -; key 5; key tab");
    assert!(a.note.contains("do not touch") && a.note.contains("New part"), "{}", a.note);
    let n = a.project.recipe().len();
    go(&mut a, "key enter");
    assert!(a.mirroring().is_some() && a.project.recipe().len() == n, "{}", a.note);
    go(&mut a, "click tab \"New part\"; key enter");
    assert!(a.project.find("Part.2").is_ok(), "{}", a.note);
}

#[test]
fn replace_keeps_the_side_that_is_chosen_and_the_way_is_remembered() {
    let mut a = app();
    go(&mut a, "key \u{e0e5}; click tab \"Replace half\"; click button YZ; key 2; key 0; key tab");
    let half = a.mirroring().unwrap().half.as_ref().unwrap().1.triangles.len();
    assert!(half > 0 && a.mirror_picture(a.project.part).is_some());
    let first = a.mirror_command().unwrap();
    go(&mut a, "click button \"Flip side\"");
    assert_ne!(first, a.mirror_command().unwrap());
    assert!(a.frame().solid.len() > 0);
    let with = a.mirror_command().unwrap().ends_with("keep 30 0 0");
    go(&mut a, "key enter");
    assert!((volume(&a) - if with { 8000.0 - 2.0 * HOLE } else { 8000.0 }).abs() < 1e-3, "{}", a.note);
    assert_eq!(a.set.s("mirror.way"), "replace");
    go(&mut a, "undo; key \u{e0e5}");
    assert_eq!(a.mirroring().unwrap().way, 1);
}

#[test]
fn a_plane_on_an_edge_or_a_line_of_a_sketch_stands_along_an_axis() {
    let mut a = App::new(Settings::defaults());
    go(&mut a, "size 1800 1220; ribbon set direct; sketch xy; poly points 0 0 30 0 30 30; extrude height 10; sketch xy; line from -50 0 to -50 40; select off; view corner; view fit");
    a.project.part = a.project.find("Part.1").unwrap();
    go(&mut a, "key \u{e0e5}");
    go(&mut a, "click point -50 20 0");
    assert!(a.mirror_command().is_ok_and(|c| c.contains("about plane yz at -50")), "{:?} {}", a.mirror_command(), a.note);
    // a flat face at an angle: an eighth
    go(&mut a, "key esc; select row Part.1; view fit");
    go(&mut a, "view back; view fit");
    go(&mut a, "key \u{e0e5}");
    go(&mut a, "click point 15 15 5");
    assert!(a.mirror_command().is_ok_and(|c| c.contains("about through")) && a.note.contains("one body"), "{:?} {}", a.mirror_command(), a.note);
    go(&mut a, "key enter");
    assert!((volume(&a) - 9000.0).abs() < 1e-3, "{}", a.note);
}
