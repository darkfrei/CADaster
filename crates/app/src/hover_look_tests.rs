// the three looks of a face, by pixels: the part, under the mouse, clicked
use crate::app::{App, Mode};
use crate::settings::Settings;
use crate::view::blend;

const W: usize = 1000;
const H: usize = 700;

// places in the top, the front and the side face; on an edge of the top, on one of the side
const TOP: [f64; 3] = [7.0, 25.0, 10.0];
const FRONT: [f64; 3] = [33.0, 0.0, 3.0];
const SIDE: [f64; 3] = [40.0, 20.0, 5.0];
const TOP_BACK: [f64; 3] = [12.0, 30.0, 10.0];
const SIDE_LOW: [f64; 3] = [40.0, 20.0, 0.0];

fn go(a: &mut App, script: &str) {
    a.script(script).unwrap();
    assert!(!a.note.starts_with('!'), "{script}: {}", a.note);
    a.note.clear();
}

/// a plate 40 x 30 x 10 seen from the corner, nothing selected, no note beside the mouse
fn plate(theme: &str) -> App {
    let mut a = App::new(Settings::defaults());
    go(&mut a, "size 1000 700; rect from 0 0 to 40 30; extrude height 10; hide row Sketch.1; select off; view corner; view fit");
    a.mode = Mode::Model;
    go(&mut a, &format!("set view.theme {theme}; set view.hover_info off; view fit"));
    a
}

fn screen(a: &App, p: [f64; 3]) -> [f64; 2] {
    let s = a.view.at(&p, W, H);
    [s[0], s[1]]
}

fn over(a: &mut App, p: [f64; 3]) {
    let s = screen(a, p);
    go(a, &format!("move {} {}", s[0], s[1]));
}

fn away(a: &mut App) {
    go(a, "move 990 400");
}

fn click(a: &mut App, p: [f64; 3]) {
    let s = screen(a, p);
    go(a, &format!("click {} {}", s[0], s[1]));
    away(a);
}

fn picture(a: &App) -> Vec<u32> {
    let c = a.frame();
    let mut px = vec![0; c.w * c.h];
    crate::soft::paint(&c, &mut px);
    px
}

fn at(a: &App, px: &[u32], p: [f64; 3]) -> u32 {
    let s = screen(a, p);
    px[s[1] as usize * W + s[0] as usize]
}

fn apart(a: u32, b: u32) -> f64 {
    [16, 8, 0].into_iter().map(|s| (((a >> s) & 255) as f64 - ((b >> s) & 255) as f64).powi(2)).sum::<f64>().sqrt()
}

/// how far a pixel lies outside the face with these corners (0: inside)
fn outside(corners: &[[f64; 2]], p: [f64; 2]) -> f64 {
    let n = corners.len();
    let side = |i: usize| {
        let (a, b) = (corners[i], corners[(i + 1) % n]);
        ((b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0])) / (b[0] - a[0]).hypot(b[1] - a[1])
    };
    let d: Vec<f64> = (0..n).map(side).collect();
    if d.iter().all(|x| *x >= 0.0) || d.iter().all(|x| *x <= 0.0) {
        return 0.0;
    }
    (0..n)
        .map(|i| {
            let (a, b) = (corners[i], corners[(i + 1) % n]);
            let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
            let t = (((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
            (p[0] - a[0] - t * dx).hypot(p[1] - a[1] - t * dy)
        })
        .fold(f64::MAX, f64::min)
}

#[test]
fn a_face_under_the_mouse_changes_only_its_own_pixels() {
    for theme in ["dark", "light"] {
        let mut a = plate(theme);
        let plain = picture(&a);
        over(&mut a, TOP);
        let px = picture(&a);
        let k = a.set.n("view.hover_opacity");
        assert_eq!(at(&a, &px, TOP), blend(at(&a, &plain, TOP), a.col("hover_face"), k), "{theme}");
        assert_eq!(at(&a, &px, TOP_BACK), a.col("hover_edge"), "{theme}");
        assert_eq!((at(&a, &px, FRONT), at(&a, &px, SIDE_LOW)), (at(&a, &plain, FRONT), at(&a, &plain, SIDE_LOW)), "{theme}");
        let corners = [[0.0, 0.0, 10.0], [40.0, 0.0, 10.0], [40.0, 30.0, 10.0], [0.0, 30.0, 10.0]].map(|p| screen(&a, p));
        let changed: Vec<usize> = (0..W * H).filter(|&i| px[i] != plain[i]).collect();
        let far = changed.iter().map(|&i| outside(&corners, [(i % W) as f64 + 0.5, (i / W) as f64 + 0.5])).fold(0.0, f64::max);
        assert!(changed.len() > 1000 && far <= 3.0, "{theme}: {} pixels, {far} outside", changed.len());
    }
}

#[test]
fn part_hovered_and_clicked_are_far_apart_on_a_lit_and_on_a_shadowed_face() {
    for theme in ["dark", "light"] {
        for (name, face) in [("top", TOP), ("front", FRONT), ("side", SIDE)] {
            let mut a = plate(theme);
            let plain = at(&a, &picture(&a), face);
            over(&mut a, face);
            let hovered = at(&a, &picture(&a), face);
            click(&mut a, face);
            let clicked = at(&a, &picture(&a), face);
            let d = (apart(plain, hovered), apart(plain, clicked), apart(hovered, clicked));
            println!("{theme} {name}: part {plain:06x}, mouse {hovered:06x}, clicked {clicked:06x}; apart {:.0} {:.0} {:.0}", d.0, d.1, d.2);
            assert!(d.0 > 35.0 && d.1 > 35.0 && d.2 > 35.0, "{theme} {name}: {d:?}");
        }
    }
}

#[test]
fn a_clicked_face_under_the_mouse_stays_orange_and_gets_the_yellow_outline() {
    let mut a = plate("dark");
    click(&mut a, TOP);
    let clicked = picture(&a);
    assert_eq!(at(&a, &clicked, TOP_BACK), a.col("selected"));
    over(&mut a, TOP);
    let both = picture(&a);
    assert_eq!(at(&a, &both, TOP), at(&a, &clicked, TOP));
    assert_eq!(at(&a, &both, TOP_BACK), a.col("hover_edge"));
}

#[test]
fn of_two_selected_faces_the_last_has_the_wider_outline() {
    let mut a = plate("dark");
    // (another colour for the last one, to count its pixels alone)
    go(&mut a, "set colors.selected_last #ff00ff");
    let last = |a: &App| picture(a).iter().filter(|p| **p == 0xff00ff).count();
    click(&mut a, FRONT);
    a.ctrl = true;
    click(&mut a, TOP);
    let wide = last(&a);
    go(&mut a, "set view.selected_last_outline_pixels 3");
    assert!(wide > last(&a) * 13 / 10, "{wide} {}", last(&a));
    // one alone is not wider than the setting of all
    go(&mut a, "select off");
    a.ctrl = false;
    click(&mut a, TOP);
    let one = last(&a);
    go(&mut a, "set view.selected_last_outline_pixels 9");
    assert_eq!(last(&a), one);
}

#[test]
fn a_whole_part_is_lit_from_the_tree_and_where_a_part_is_picked() {
    let mut a = plate("dark");
    let plain = picture(&a);
    let hover = a.col("hover_face");
    let lit = |a: &App, px: &[u32], p| at(a, px, p) == blend(at(a, &plain, p), hover, a.set.n("view.hover_opacity"));
    // its row in the tree
    let part = a.project.find("Part.1").unwrap();
    let row = a.rows().iter().position(|l| l.row == part).unwrap();
    let y = a.bar_h() + 8.0 + (row as f64 + 1.5) * a.row_h() - a.tree_scroll.1;
    go(&mut a, &format!("move 40 {y}"));
    assert_eq!(a.part_under_mouse(), Some(part));
    let px = picture(&a);
    assert!(lit(&a, &px, TOP) && lit(&a, &px, FRONT) && lit(&a, &px, SIDE));
    // a tool that takes a part by a click: the whole part, not the face
    away(&mut a);
    assert!(a.form_named("tool.combine", "Cut"));
    a.note.clear();
    over(&mut a, TOP);
    let px = picture(&a);
    assert_eq!(a.part_under_mouse(), Some(part));
    assert!(a.hover_face_of(part).is_none());
    assert_ne!(at(&a, &px, FRONT), at(&a, &plain, FRONT));
}

#[test]
fn the_old_starting_looks_give_way_and_values_of_ones_own_stay() {
    let dir = std::env::temp_dir().join(format!("cadaster-old-looks-{}", std::process::id()));
    let path = crate::places::settings_file(&dir, "settings-interface.lua");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    let new = Settings::defaults();
    std::fs::write(&path, "view = {\n  selected_opacity = 0.05,\n  selected_last_opacity = 0.05,\n}\ncolors = {\n  selected = \"#ff6a00\",\n  selected_last = \"#ffd800\",\n  hover_face = \"#4f7fb8\",\n}\n").unwrap();
    let s = Settings::load(&dir);
    for key in ["colors.selected", "colors.selected_last", "colors.hover_face", "view.selected_opacity", "view.selected_last_opacity"] {
        assert_eq!(s.s(key), new.s(key), "{key}");
    }
    std::fs::write(&path, "view = {\n  selected_opacity = 0.2,\n}\ncolors = {\n  selected_last = \"#00ff00\",\n  hover_face = \"#ff00ff\",\n}\n").unwrap();
    let s = Settings::load(&dir);
    assert_eq!((s.n("view.selected_opacity"), s.color("colors.selected_last"), s.color("colors.hover_face")), (0.2, 0x00ff00, 0xff00ff));
    // the old value chosen again, in a file that knows the new settings
    std::fs::write(&path, "view = {\n  selected_opacity = 0.05,\n  hover_opacity = 0.45,\n}\n").unwrap();
    assert_eq!(Settings::load(&dir).n("view.selected_opacity"), 0.05);
    let _ = std::fs::remove_dir_all(&dir);
}
