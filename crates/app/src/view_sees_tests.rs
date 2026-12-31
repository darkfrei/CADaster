use crate::app::App;
use crate::settings::Settings;

fn ask(a: &mut App, line: &str) -> String {
    let view = (a.view.turn, a.view.zoom, a.view.middle, a.view.shift);
    a.script(line).unwrap_or_else(|e| panic!("{line}: {e}"));
    assert_eq!(view, (a.view.turn, a.view.zoom, a.view.middle, a.view.shift), "{line} changes nothing");
    a.note.clone()
}

/// the point of the sketch (the plane XY, seen from above) under this pixel
fn under(a: &App, x: f64, y: f64) -> String {
    let p = a.view.on_plane(x, y, a.size.0, a.size.1, &a.sketch_frame()).unwrap();
    format!("view sees at {} {}", p[0], p[1])
}

#[test]
fn yes_outside_under_a_panel_and_behind_a_body() {
    let mut a = App::new(Settings::defaults());
    a.script("size 1600 1200; rect from 0 0 to 40 20; key v; view fit").unwrap();
    crate::glide::finish(&mut a);
    let before = a.view_before.clone().map(|v| v.zoom);
    assert_eq!(ask(&mut a, "view sees at 20 10"), "yes");
    assert_eq!(ask(&mut a, "view sees point 20 10 0"), "yes");
    assert_eq!(ask(&mut a, "view sees at 5000 0"), "no: outside the view");
    let line = under(&a, 40.0, 700.0);
    assert_eq!(ask(&mut a, &line), "no: under the tree");
    assert_eq!(before, a.view_before.clone().map(|v| v.zoom));
    // the tabs of a drawing tool, then the panel of a tool
    a.script("key r").unwrap();
    crate::glide::finish(&mut a);
    let line = under(&a, 1500.0, a.bar_h() + 40.0);
    assert_eq!(ask(&mut a, &line), "no: under the panel Rectangle");
    a.script("key e").unwrap();
    crate::glide::finish(&mut a);
    assert!(a.pull().is_some(), "{}", a.note);
    let line = under(&a, 1500.0, a.bar_h() + 40.0);
    assert_eq!(ask(&mut a, &line), "no: under the panel Extrude (new parts)");
    a.script("key 6; key enter; view top; view fit").unwrap();
    crate::glide::finish(&mut a);
    // the body stands on the plane: a point under it, and one on top of it
    let said = ask(&mut a, "view sees point 20 10 -3");
    assert!(said.starts_with("no: behind a body ("), "{said}");
    let height = a.part_of(a.project.part).unwrap().points.iter().map(|p| p[2]).fold(0.0, f64::max);
    assert_eq!(ask(&mut a, &format!("view sees point 20 10 {height}")), "yes");
    // what is asked wrongly is refused
    for line in ["view sees", "view sees at 1", "view sees point 1 2", "view sees at x y"] {
        assert!(ask(&mut a, line).starts_with('!'), "{line}");
    }
}

#[test]
fn a_code_asks_both_ways() {
    let mut a = App::new(Settings::defaults());
    a.script("size 1600 1200").unwrap();
    let code = "sketch:rect { from = {0, 0}, to = {20, 5} }\nview:fit {}\nlocal a = view:sees { at = {10, 2} }\nlocal b = view:sees { point = {9000, 0, 0} }\nprint(a .. \"; \" .. b)\n";
    let ran = a.run_code(&crate::code::Job { path: std::env::temp_dir().join("t.cdc"), text: code.to_string(), given: vec![], aloud: false });
    assert_eq!(ran.error, None);
    assert_eq!(ran.prints.join(" "), "yes; no: outside the view");
}
