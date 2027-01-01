// what the owner saw in a sketch and after a pull (work look2): the planes of New sketch, the axis lines, the colours of lines,
// a solid line over a dashed one, the sketch after a pull, the view after a build
use crate::app::{App, Mode, Sel};
use crate::settings::Settings;

fn run(a: &mut App, line: &str) {
    a.script(line).unwrap_or_else(|e| panic!("{line}: {e}"));
    assert!(!a.note.starts_with('!'), "{line}: {}", a.note);
    crate::glide::finish(a);
}

fn app(lines: &str) -> App {
    let mut a = App::new(Settings::defaults());
    run(&mut a, "size 1600 1200");
    run(&mut a, lines);
    a
}

/// the lines of the picture in this colour: where each begins and ends on the screen
fn painted(a: &App, key: &str) -> Vec<[[f64; 2]; 2]> {
    let c = a.frame();
    let colour = a.col(key);
    let want = [16, 8, 0].map(|s| ((colour >> s) & 255) as f32 / 255.0);
    let mut out = vec![];
    for list in [&c.lines, &c.over] {
        for p in list.chunks(36).filter(|p| p.len() == 36 && p[3..6] == want) {
            let mid = |i: usize, j: usize| [(p[i * 6] + p[j * 6]) as f64 / 2.0, (p[i * 6 + 1] + p[j * 6 + 1]) as f64 / 2.0];
            out.push([mid(0, 1), mid(2, 5)]);
        }
    }
    out
}

fn long(l: &[[f64; 2]; 2]) -> f64 {
    (l[1][0] - l[0][0]).hypot(l[1][1] - l[0][1])
}

#[test]
fn new_sketch_names_the_planes_of_the_origin_and_draws_the_axes() {
    for theme in ["dark", "light"] {
        let mut a = app(&format!("set view.theme {theme}; set view.show_axes off; view corner"));
        let before = ["axis_x", "axis_y", "axis_z"].map(|k| painted(&a, k).len());
        let quiet = painted(&a, "text").len();
        a.new_sketch_open();
        crate::glide::finish(&mut a);
        let after = ["axis_x", "axis_y", "axis_z"].map(|k| painted(&a, k).len());
        assert!((0..3).all(|k| after[k] > before[k]), "{theme}: {before:?} {after:?}");
        // the letters of XY, XZ, YZ are strokes in the planes
        assert!(painted(&a, "text").len() >= quiet + 12, "{theme}: {} {quiet}", painted(&a, "text").len());
        // the plane under the mouse lights up
        let q = a.view.at(&[25.0, 25.0, 0.0], a.size.0, a.size.1);
        a.mouse = (q[0], q[1]);
        assert!(a.plane_under(q[0], q[1]).is_ok());
        assert!(a.frame().sheet.is_some(), "{theme}");
    }
}

#[test]
fn the_axis_lines_of_a_sketch_are_dash_dot_and_other_helpers_dashed() {
    let mut a = app("sketch xy origin_lines on; aux at 0 20 dir 1 0; view fit");
    let axis = painted(&a, "helper_axis");
    assert!(axis.iter().any(|l| long(l) > 9.0) && axis.iter().any(|l| long(l) < 5.0), "dash and dot");
    let other = painted(&a, "helper_line");
    assert!(!other.is_empty() && other.iter().filter(|l| long(l) > 4.0).count() * 10 > other.len() * 8, "dashes only");
    // picked, it keeps its rhythm
    a.sel = Sel::Helper(0);
    a.mode = Mode::Sketch;
    let lit = painted(&a, "helper_selected");
    assert!(lit.iter().any(|l| long(l) > 9.0) && lit.iter().any(|l| long(l) < 5.0));
}

#[test]
fn a_drawn_line_is_white_and_green_while_it_is_drawn() {
    for (theme, white, green) in [("dark", 0xffffff, 0x4cdd2c), ("light", 0x1c2128, 0x168a00)] {
        let mut a = app(&format!("set view.theme {theme}; sketch xy; line from 0 0 to 30 10; view fit"));
        assert_eq!((a.col("sketch"), a.col("drawing")), (white, green));
        assert!(!painted(&a, "sketch").is_empty() && painted(&a, "drawing").is_empty(), "{theme}");
        run(&mut a, "key l; click 700 700");
        run(&mut a, "move 900 760");
        assert!(!painted(&a, "drawing").is_empty(), "{theme}: {}", a.note);
    }
    // every state has a colour of its own
    for theme in ["dark", "light"] {
        let a = app(&format!("set view.theme {theme}"));
        let all = ["sketch", "drawing", "selected", "preview", "hover_edge", "warning", "helper_line", "helper_axis", "helper_over", "helper_selected", "point_over", "size_over", "draft"].map(|k| a.col(k));
        for (k, c) in all.iter().enumerate() {
            assert!(!all[..k].contains(c), "{theme}: {c:06x} twice");
        }
    }
}

#[test]
fn a_solid_line_leaves_no_dash_of_a_helper_line_under_it() {
    let mut a = app("sketch xy origin_lines on; line from 10 0 to 40 0; line from 0 20 to 40 20 aux; line from 10 20 to 30 20; view fit");
    for (key, y, from, to) in [("helper_axis", 0.0, 10.0, 40.0), ("helper_line", 20.0, 10.0, 30.0)] {
        let [p, q] = [from, to].map(|x| a.px([x, y]));
        let dashes: Vec<_> = painted(&a, key).into_iter().filter(|l| (l[0][1] - p[1]).abs() < 2.0 && (l[1][1] - p[1]).abs() < 2.0).collect();
        assert!(!dashes.is_empty(), "{key}: the line goes on outside");
        for d in &dashes {
            let (lo, hi) = (d[0][0].min(d[1][0]), d[0][0].max(d[1][0]));
            assert!(hi <= p[0] + 1.5 || lo >= q[0] - 1.5, "{key}: a dash from {lo} to {hi} under {} to {}", p[0], q[0]);
        }
    }
    // a picked helper line is seen whole, over the drawn one
    a.mode = Mode::Sketch;
    a.sel = Sel::Helper(0);
    let [p, q] = [10.0, 40.0].map(|x| a.px([x, 0.0]));
    assert!(painted(&a, "helper_selected").iter().any(|l| l[0][0] > p[0] && l[0][0] < q[0]));
}

#[test]
fn a_sketch_stays_shown_after_a_pull_unless_set_to_hide() {
    let mut a = app("rect from 0 0 to 10 10; extrude height 5");
    a.mode = Mode::Model;
    assert!(a.project.sketch_used(a.project.open) && a.open_sketch_seen() && !a.sketch_lines().is_empty());
    run(&mut a, "set sketch.hide_after_pull on");
    assert!(!a.open_sketch_seen() && a.sketch_lines().is_empty());
    run(&mut a, "set sketch.hide_after_pull off");
    // hiding it is left to the person
    let sketch = a.project.name_of(a.project.open);
    run(&mut a, &format!("hide row {sketch}"));
    assert!(a.sketch_lines().is_empty());
}

#[test]
fn a_build_does_not_move_the_view_unless_set_to() {
    // the first body, then another
    let mut a = app("sketch xy; rect from 0 0 to 10 10; view corner");
    let view = (a.view.turn, a.view.zoom, a.view.middle);
    run(&mut a, "extrude height 200");
    assert_eq!(view, (a.view.turn, a.view.zoom, a.view.middle));
    let mut b = app("set view.fit_after_build on; sketch xy; rect from 0 0 to 10 10; view corner");
    let was = b.view.zoom;
    run(&mut b, "extrude height 200");
    assert_ne!(was, b.view.zoom);
}

#[test]
fn a_fitted_view_stays_when_the_panel_of_a_pull_closes_after_the_build() {
    for fits in ["off", "on"] {
        let mut a = app(&format!("set view.fit_after_build {fits}; sketch xy; rect from 0 0 to 40 20; view corner; view fit"));
        run(&mut a, "key e");
        assert!(a.pull().is_some() && a.right_taken(), "{}", a.note);
        let open = (a.view.zoom, a.view.middle, a.view.shift);
        run(&mut a, "key 3; key 0; key 0; key enter");
        assert!(a.pull().is_none() && !a.right_taken() && a.part_doc().part.is_some(), "{}", a.note);
        assert_eq!(open == (a.view.zoom, a.view.middle, a.view.shift), fits == "off", "{fits}");
        // a panel that opens later still makes room (0.0.151)
        if fits == "off" {
            run(&mut a, "view fit");
            let was = a.view.shift;
            run(&mut a, "ui model.hole");
            assert!(a.right_taken() && a.view.shift[0] < was[0] && a.fit_stands(), "{}", a.note);
        }
    }
}

#[test]
fn a_lesson_of_before_hides_the_sketch_and_fits_after_a_build() {
    for (made, old) in [(None, true), (Some([0, 0, 155]), true), (Some([0, 0, 158]), true), (Some([0, 0, 159]), false)] {
        let mut set = Settings::defaults();
        set.put_quiet("sketch.hide_after_pull", if old { "off" } else { "on" });
        crate::old_lesson::MadeBy(made).set_stage(&mut set);
        let want = if old { "on" } else { "off" };
        assert_eq!((set.s("sketch.hide_after_pull"), set.s("view.fit_after_build")), (want, want), "{made:?}");
        assert_eq!(crate::old_lesson::MadeBy(made).words().contains("hidden after a pull"), old, "{made:?}");
    }
}

#[test]
fn the_colours_of_an_earlier_settings_file_give_way_to_the_new_ones() {
    let dir = std::env::current_dir().unwrap().join("target/look2-settings");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("settings")).unwrap();
    std::fs::write(dir.join("settings/settings-interface.lua"), "colors = {\n  sketch = \"#ffb020\",\n  helper_axis = \"#93a8d2\",\n  point_over = \"#ffffff\",\n}\n").unwrap();
    for _ in 0..2 {
        let s = Settings::load(&dir);
        assert_eq!((s.s("colors.sketch"), s.s("colors.helper_axis"), s.s("colors.point_over")), ("#ffffff", "#c9d8ff", "#ff8cf0"));
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_click_on_a_body_takes_it_and_not_the_used_sketch_under_its_edge() {
    let mut a = app("rect from 0 0 to 60 40; extrude height 6; view corner; view fit");
    a.mode = Mode::Model;
    let (w, h) = a.size;
    // the front lower edge of the block is also the lower line of its sketch
    let q = a.view.at(&[30.0, 0.0, 0.0], w, h);
    assert!(a.pick_edge(q[0], q[1]).is_some(), "the edge");
    assert!(a.pick_sketch_of(q[0], q[1], crate::select_way::Take::All) == Sel::None && a.sketch_under(q[0], q[1]).is_none());
    // chosen as a row, its lines are taken again
    a.script("select row Sketch.1").unwrap();
    assert!(a.sketch_under(q[0], q[1]).is_some() || a.pick_sketch_of(q[0], q[1], crate::select_way::Take::All) != Sel::None, "{}", a.note);
}

#[test]
fn the_tabs_stand_in_the_order_of_now_in_both_sets() {
    let mut a = app("ribbon set default");
    assert_eq!(a.ribbon.layout.tabs, ["File", "Sheet", "Sketch", "Model", "Structure", "Print", "View"]);
    run(&mut a, "ribbon set direct");
    assert_eq!(a.ribbon.layout.tabs, ["File", "Sheet Metal", "Modeling", "Structure", "Feature", "3D Geometry", "Analysis", "View", "Applications", "Fasteners"]);
}

#[test]
fn the_tab_of_start_tab_is_open_at_the_start() {
    let open = |set: &str, want: &str| {
        let mut s = Settings::defaults();
        s.put_quiet("view.ribbon", set);
        s.put_quiet("start.tab", want);
        let a = App::new(s);
        a.ribbon.layout.tabs[a.tab_now()].clone()
    };
    assert_eq!(Settings::defaults().s("start.tab"), "Modeling");
    assert_eq!(open("direct", "Modeling"), "Modeling");
    assert_eq!(open("direct", "fasteners"), "Fasteners");
    assert_eq!(open("direct", "No such tab"), "File");
    // the set default has no tab of that name
    assert_eq!(open("default", "Modeling"), "File");
}
