use crate::app::App;
use crate::settings::Settings;

fn app(w: usize, h: usize, lines: &[&str]) -> App {
    let mut a = App::new(Settings::defaults());
    a.script(&format!("size {w} {h}")).unwrap();
    for l in lines {
        a.script(l).unwrap_or_else(|e| panic!("{l}: {e}"));
        assert!(!a.note.starts_with('!'), "{l}: {}", a.note);
    }
    crate::glide::finish(&mut a);
    a
}

fn fit(a: &mut App) {
    a.script("view fit").unwrap();
    crate::glide::finish(a);
}

/// the box of these points of the world as the view shows them, with what the texts reach beyond
fn seen(a: &App, points: &[([f64; 3], f64, f64)]) -> [f64; 4] {
    points.iter().fold([f64::MAX, f64::MAX, f64::MIN, f64::MIN], |b, (p, hw, hh)| {
        let q = a.view.at(p, a.size.0, a.size.1);
        [b[0].min(q[0] - hw), b[1].min(q[1] - hh), b[2].max(q[0] + hw), b[3].max(q[1] + hh)]
    })
}

/// the work area as it is computed here by hand: tree, ribbon, status lines, hints, a panel at the right
fn area(a: &App, panel: bool) -> [f64; 4] {
    let right = a.size.0 as f64 - if panel { gn!(panel.width) + 10.0 } else { 0.0 };
    [a.tree_w(), a.bar_h() + gn!(window.status_lines), right, a.size.1 as f64 - gn!(window.hints)]
}

fn fills(a: &App, b: [f64; 4], panel: bool, part: f64, what: &str) {
    let w = area(a, panel);
    assert_eq!(a.work_area(), w, "{what}: the work area");
    let share = ((b[2] - b[0]) / (w[2] - w[0])).max((b[3] - b[1]) / (w[3] - w[1]));
    assert!((share - part).abs() < 0.02, "{what}: fills {share}, box {b:?}, area {w:?}");
    let off = [(b[0] + b[2] - w[0] - w[2]) / 2.0, (b[1] + b[3] - w[1] - w[3]) / 2.0];
    assert!(off[0].abs() <= 2.0 && off[1].abs() <= 2.0, "{what}: off the middle by {off:?}");
}

// the rectangle from 0 0 with its four sizes (the text is 8 px per letter, 16 high)
fn rect_points(x: f64, y: f64) -> Vec<([f64; 3], f64, f64)> {
    let size = |v: f64| format!("{v}").len() as f64 * 4.0;
    let mut p = vec![];
    for q in [[0.0, 0.0], [x, 0.0], [x, y], [0.0, y]] {
        p.push(([q[0], q[1], 0.0], 0.0, 0.0));
    }
    p.extend([([x / 2.0, 0.0, 0.0], size(x), 8.0), ([x / 2.0, y, 0.0], size(x), 8.0), ([0.0, y / 2.0, 0.0], size(y), 8.0), ([x, y / 2.0, 0.0], size(y), 8.0)]);
    p
}

#[test]
fn fit_of_a_sketch_fills_the_work_area_with_and_without_a_panel() {
    for (x, y) in [(20.0, 5.0), (5.0, 20.0)] {
        for (w, h) in [(1600, 1200), (1920, 1080)] {
            let mut a = app(w, h, &[&format!("rect from 0 0 to {x} {y}")]);
            for panel in [false, true] {
                a.key(if panel { 'r' } else { 'v' });
                assert_eq!(a.right_taken(), panel);
                let turn = a.view.turn;
                fit(&mut a);
                assert_eq!(turn, a.view.turn, "the direction stays");
                fills(&a, seen(&a, &rect_points(x, y)), panel, 0.8, &format!("{x} x {y} at {w} x {h}, panel {panel}"));
                // the tighter direction is the long one of the rectangle
                let s = a.fit_shares().unwrap();
                assert!((s[0].max(s[1]) - 0.8).abs() < 0.02, "{s:?}");
            }
        }
    }
}

#[test]
fn fit_keeps_the_turn_of_the_paper() {
    let mut a = app(1600, 1200, &["rect from 0 0 to 20 5"]);
    a.view.turn = [[0.0, 1.0, 0.0], [-1.0, 0.0, 0.0], [0.0, 0.0, 1.0]];
    fit(&mut a);
    assert_eq!(a.view.turn, [[0.0, 1.0, 0.0], [-1.0, 0.0, 0.0], [0.0, 0.0, 1.0]]);
    fills(&a, seen(&a, &rect_points(20.0, 5.0)), false, 0.8, "a turned paper");
    let s = a.fit_shares().unwrap();
    assert!(s[1] > s[0], "upright now: {s:?}");
}

#[test]
fn fit_of_a_part_from_the_corner_and_the_front_fills_the_work_area() {
    for (w, h) in [(1600, 1200), (1920, 1080)] {
        let mut a = app(w, h, &["rect from 0 0 to 80 10", "extrude height 6"]);
        for panel in [false, true] {
            if panel {
                a.script("ui model.hole").unwrap();
            }
            assert_eq!(a.right_taken(), panel, "{}", a.note);
            for view in ["view corner", "view front"] {
                a.script(view).unwrap();
                fit(&mut a);
                let points: Vec<_> = a.part_of(a.project.part).unwrap().points.iter().map(|p| (*p, 0.0, 0.0)).collect();
                fills(&a, seen(&a, &points), panel, 0.8, &format!("{view} at {w} x {h}, panel {panel}"));
            }
        }
    }
}

#[test]
fn fit_of_an_empty_sketch_takes_the_frame_of_its_plane_as_before() {
    let mut a = app(1600, 1200, &["ui sketch.xy"]);
    let made = (a.view.zoom, a.view.middle, a.view.shift);
    fit(&mut a);
    assert_eq!(made, (a.view.zoom, a.view.middle, a.view.shift), "as a new sketch shows it");
    let [below, above, margin, part] = a.plane_numbers();
    let b = a.sketch_doc().plane_box(below, above, margin, part);
    let reach = (b[2] - b[0]).hypot(b[3] - b[1]) / 2.0;
    assert!((a.view.zoom - a.set.n("view.fit_part_of_window") * a.view.span / reach).abs() < 1e-9);
    let q = a.view.at(&[(b[0] + b[2]) / 2.0, (b[1] + b[3]) / 2.0, 0.0], a.size.0, a.size.1);
    assert!((q[0] - (a.tree_w() + 1600.0) / 2.0).abs() < 1e-6 && (q[1] - (a.bar_h() + 1200.0) / 2.0).abs() < 1e-6, "{q:?}");
    assert!(a.fit_shares().is_some());
}

#[test]
fn fit_takes_the_crossings_of_helper_lines_where_nothing_is_drawn() {
    let mut a = app(1600, 1200, &["sketch xy", "aux at 0 0 dir 1 0", "aux at 0 30 dir 1 0", "aux at 0 0 dir 0 1", "aux at 10 0 dir 0 1"]);
    a.script("key v").unwrap();
    fit(&mut a);
    let points: Vec<_> = [[0.0, 0.0], [10.0, 30.0]].iter().map(|p| ([p[0], p[1], 0.0], 0.0, 0.0)).collect();
    fills(&a, seen(&a, &points), false, 0.8, "crossings");
}

#[test]
fn view_fit_fill_and_view_area() {
    let mut a = app(1600, 1200, &["rect from 0 0 to 20 5", "set view.fit_fill 0.5"]);
    a.key('v');
    fit(&mut a);
    fills(&a, seen(&a, &rect_points(20.0, 5.0)), false, 0.5, "0.5");
    a.script("view area").unwrap();
    let w = area(&a, false);
    let said = format!("work area {:.0} x {:.0} px at {:.0} {:.0};", w[2] - w[0], w[3] - w[1], w[0], w[1]);
    assert!(a.note.starts_with(&said) && a.note.contains("it fills 0.500 of the width"), "{}", a.note);
    a.script("view.area").unwrap();
    assert!(a.note.starts_with(&said), "{}", a.note);
    assert!(!a.run("set view.fit_fill 2"), "{}", a.note);
    a.run("set view.fit_part_of_window 0.4");
    assert!(a.note.contains("view.fit_fill took its place"), "{}", a.note);
}

#[test]
fn view_area_is_a_question_of_a_code() {
    let mut a = app(1600, 1200, &[]);
    let code = "sketch:rect { from = {0, 0}, to = {20, 5} }\nview:fit {}\nlocal a = view:area {}\nprint(a.width, a.height, a.share_width, a.box[3])\n";
    let ran = a.run_code(&crate::code::Job { path: std::env::temp_dir().join("t.cdc"), text: code.to_string(), given: vec![], aloud: false });
    assert_eq!(ran.error, None);
    crate::glide::finish(&mut a);
    let w = area(&a, a.right_taken());
    let printed = ran.prints.join(" ");
    let first: Vec<f64> = printed.split_whitespace().filter_map(|x| x.parse().ok()).collect();
    assert_eq!(first[..2], [w[2] - w[0], w[3] - w[1]], "{printed}");
    assert!((first[2] - 0.8).abs() < 0.02 && (first[3] / first[0] - first[2]).abs() < 1e-6, "{printed}");
}

#[test]
fn fit_in_a_sketch_on_a_body_takes_the_sketch_and_after_a_pull_the_body() {
    let mut a = app(1600, 1200, &["rect from 0 0 to 80 40", "extrude height 6"]);
    // (the sketch of the pull is still the open one, the view is from the corner: the body)
    fit(&mut a);
    let points: Vec<_> = a.part_of(a.project.part).unwrap().points.iter().map(|p| (*p, 0.0, 0.0)).collect();
    fills(&a, seen(&a, &points), false, 0.8, "after a pull");
    a.script("sketch xy; rect from 0 0 to 20 5").unwrap();
    a.script("view front").unwrap();
    fit(&mut a);
    a.key('v');
    let turn = a.view.turn;
    fit(&mut a);
    assert_eq!(turn, a.view.turn);
    fills(&a, seen(&a, &rect_points(20.0, 5.0)), false, 0.8, "a new sketch beside a body");
}

#[test]
fn in_a_window_an_untouched_fit_is_made_again_when_the_size_changes() {
    let mut a = app(1200, 800, &["rect from 0 0 to 20 5"]);
    a.key('v');
    a.theatre.window = true;
    fit(&mut a);
    a.sized(1920, 1080);
    fills(&a, seen(&a, &rect_points(20.0, 5.0)), false, 0.8, "a larger window");
    // a view that was moved since is left alone
    a.view.zoom *= 0.5;
    let zoom = a.view.zoom;
    a.sized(1600, 1200);
    assert_eq!(a.view.zoom, zoom);
}

fn run(a: &mut App, line: &str) {
    a.script(line).unwrap_or_else(|e| panic!("{line}: {e}"));
    assert!(!a.note.starts_with('!'), "{line}: {}", a.note);
    crate::glide::finish(a);
}

#[test]
fn a_panel_that_opens_or_closes_after_fit_is_fitted_again_and_a_moved_view_stays() {
    let mut a = app(1600, 1200, &["rect from 0 0 to 80 10", "extrude height 6"]);
    let points: Vec<_> = a.part_of(a.project.part).unwrap().points.iter().map(|p| (*p, 0.0, 0.0)).collect();
    run(&mut a, "view fit");
    fills(&a, seen(&a, &points), false, 0.8, "before");
    run(&mut a, "ui model.hole");
    assert!(a.right_taken(), "{}", a.note);
    fills(&a, seen(&a, &points), true, 0.8, "a panel opened");
    run(&mut a, "key esc");
    assert!(!a.right_taken());
    fills(&a, seen(&a, &points), false, 0.8, "the panel closed");
    // the tree goes and comes
    run(&mut a, "view tree off");
    fills(&a, seen(&a, &points), false, 0.8, "no tree");
    run(&mut a, "view tree on");
    // Fit all stays Fit all
    run(&mut a, "rect from 0 100 to 5 105; extrude height 5");
    run(&mut a, "view fit all");
    let before = a.fit_box().unwrap();
    run(&mut a, "ui model.hole");
    let w = area(&a, true);
    let b = a.fit_box().unwrap();
    assert!(a.fitting.all && b != before && b[2] <= w[2] && b[0] >= w[0], "{b:?} {w:?}");
    run(&mut a, "key esc");
    // a view that was moved since: never touched
    for moved in ["wheel 2", "key left", "mdrag 800 600 850 640"] {
        run(&mut a, "view fit");
        run(&mut a, moved);
        let view = (a.view.turn, a.view.zoom, a.view.middle);
        run(&mut a, "ui model.hole");
        assert!(a.right_taken(), "{}", a.note);
        assert_eq!(view, (a.view.turn, a.view.zoom, a.view.middle), "{moved}");
        run(&mut a, "key esc");
        assert_eq!(view, (a.view.turn, a.view.zoom, a.view.middle), "{moved}");
    }
}

#[test]
fn a_fit_made_again_glides_and_an_empty_plane_is_left_alone() {
    let mut a = app(1600, 1200, &["rect from 0 0 to 80 10", "extrude height 6", "view fit"]);
    a.script("anim window on").unwrap();
    let was = a.view.zoom;
    a.script("ui model.hole").unwrap();
    assert!(crate::glide::runs(&a) && a.view.zoom == was, "the view is on its way");
    crate::glide::finish(&mut a);
    assert!(a.view.zoom < was && a.fit_stands());
    let mut a = app(1600, 1200, &["ui sketch.xy"]);
    let view = (a.view.zoom, a.view.middle, a.view.shift);
    run(&mut a, "key r");
    assert!(a.right_taken());
    assert_eq!(view, (a.view.zoom, a.view.middle, a.view.shift));
}

#[test]
fn fit_with_pull_open_shows_the_sketch_and_the_body() {
    let start = ["rect from 0 0 to 10 10", "extrude height 5", "sketch xy", "sketch:circle { at = {-90, 40}, radius = 4 }", "sketch:circle { at = {120, -30}, radius = 4 }"];
    let mut a = app(1600, 1200, &start);
    run(&mut a, "view fit");
    for opening in ["key e", "view fit", "view corner; view fit"] {
        run(&mut a, opening);
        assert!(a.pull().is_some(), "{}", a.note);
        let [x0, y0, x1, y1] = area(&a, true);
        let body = a.part_of(a.project.part).unwrap().points.iter().copied();
        let ring = [(-90.0, 40.0), (120.0, -30.0)].into_iter().flat_map(|(x, y): (f64, f64)| [[x - 4.0, y, 0.0], [x + 4.0, y, 0.0], [x, y - 4.0, 0.0], [x, y + 4.0, 0.0]]);
        for p in body.chain(ring) {
            let q = a.view.at(&p, a.size.0, a.size.1);
            assert!(q[0] >= x0 && q[0] <= x1 && q[1] >= y0 && q[1] <= y1, "{opening}: {p:?} at {q:?}");
        }
    }
}

#[test]
fn the_fit_button_has_a_menu_with_fit_all_in_both_sets() {
    for set in ["default", "direct"] {
        let mut a = app(1600, 1200, &["rect from 0 0 to 10 10", "extrude height 5", "rect from 0 100 to 5 105", "extrude height 5"]);
        run(&mut a, &format!("ribbon set {set}"));
        let tabs = a.ribbon.layout.tabs.len();
        let menu = (0..tabs).flat_map(|t| a.ribbon.shown(&a, t)).find(|b| b.id == Some("view.fit") && !b.menu.is_empty()).unwrap_or_else(|| panic!("{set}: no menu")).menu.clone();
        assert!(menu.iter().any(|e| e.label == "Fit" && e.run == "ui view.fit"), "{set}");
        let all = menu.iter().find(|e| e.label == "Fit all").unwrap_or_else(|| panic!("{set}: no Fit all"));
        assert_eq!(all.run, "view fit all", "{set}");
        crate::ribbon::run_line(&mut a, all);
        assert_eq!(a.note, "everything that is shown is in the window", "{set}");
    }
}

#[test]
fn what_was_drawn_after_fit_does_not_take_the_view_away_when_a_panel_goes() {
    let mut a = app(1600, 1200, &["rect from 0 0 to 80 40"]);
    run(&mut a, "key v; view fit");
    // the tabs of a tool come (a fit of the same), a small thing is drawn, they go
    run(&mut a, "key r");
    run(&mut a, "rect from 30 10 to 34 14");
    run(&mut a, "key v");
    assert!(!a.right_taken());
    fills(&a, seen(&a, &rect_points(80.0, 40.0)), false, 0.8, "what Fit showed is still in it");
}
