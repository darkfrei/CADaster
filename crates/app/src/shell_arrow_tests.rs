// the arrow of Shell: where it stands, a drag of it, the preview
use crate::app::App;
use crate::settings::Settings;

fn app() -> App {
    let mut a = App::new(Settings::defaults());
    a.script("size 1600 1000; ribbon set direct; rect from -20 -15 to 20 15; extrude height 12; view corner; view fit").unwrap();
    a
}

fn hollow(t: f64, open: bool) -> f64 {
    40.0 * 30.0 * 12.0 - (40.0 - 2.0 * t) * (30.0 - 2.0 * t) * (12.0 - if open { t } else { 2.0 * t })
}

// drags the arrow until the thickness is `to`
fn drag_to(a: &mut App, to: f64) {
    let arrow = a.shell_arrow().unwrap();
    let held = Default::default();
    let h = arrow.handle(a, &held);
    let tip = h.ends(&a.view, a.size).1;
    let (rx, ry) = (h.along(&a.view, a.size, 1.0, 0.0), h.along(&a.view, a.size, 0.0, 1.0));
    let k = (to - arrow.value) / (rx * rx + ry * ry);
    a.script(&format!("drag {} {} {} {}", tip[0], tip[1], tip[0] + k * rx, tip[1] + k * ry)).unwrap();
}

#[test]
fn a_drag_sets_the_thickness_and_shows_the_hollow_body() {
    let mut a = app();
    let log = a.project.recipe().len();
    assert!(a.form_named("tool.shell", "Shell"));
    // closed all round: on the top face, into the body
    let arrow = a.shell_arrow().unwrap();
    assert!((arrow.foot[2] - 12.0).abs() < 1e-9 && arrow.dir == [0.0, 0.0, -1.0], "{:?} {:?}", arrow.foot, arrow.dir);
    a.script("click point 5 5 12").unwrap();
    assert!(a.note.starts_with("open: face "), "{}", a.note);
    // with an open face: on its rim, in that face, into it
    let arrow = a.shell_arrow().unwrap();
    assert!((arrow.foot[2] - 12.0).abs() < 1e-9 && arrow.dir[2].abs() < 1e-9, "{:?} {:?}", arrow.foot, arrow.dir);
    assert!(arrow.foot[0] * arrow.dir[0] + arrow.foot[1] * arrow.dir[1] < 0.0, "{:?} {:?}", arrow.foot, arrow.dir);
    drag_to(&mut a, 4.0);
    assert_eq!(a.shell_arrow().unwrap().value, 4.0, "{}", a.note);
    let node = a.project.part;
    let shown = a.shell_picture(node).unwrap_or_else(|| panic!("no preview: {}", a.note));
    assert!((shown.volume - hollow(4.0, true)).abs() < 1e-6, "{}", shown.volume);
    // nothing of the project has changed yet
    assert_eq!(a.project.recipe().len(), log);
    assert!((a.part_of(node).unwrap().volume - 14400.0).abs() < 1e-6);
    a.key('\n');
    assert!(a.filling().is_none() && (a.part_of(node).unwrap().volume - hollow(4.0, true)).abs() < 1e-6, "{}", a.note);
}
