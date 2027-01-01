// the frame of a shown sketch: its name in the plane, the fill of the open one, the frame as a handle (plane_frame.rs)
use crate::app::{App, Mode, On, Tool};
use crate::plane_frame::Shown;
use crate::settings::Settings;

fn app() -> App {
    let mut a = App::new(Settings::defaults());
    a.script("size 1400 900; ui file.new").unwrap();
    assert!(!a.note.starts_with('!'), "{}", a.note);
    a
}

/// straight at the plane of the open sketch
fn straight(a: &mut App) {
    let f = first(a).f;
    a.view.look_at(&f);
}

fn first(a: &App) -> Shown {
    a.frames_shown().into_iter().next().unwrap()
}

/// a point of the plane of the first frame on the screen
fn on(a: &App, s: &Shown, u: f64, v: f64) -> [f64; 3] {
    a.view.at(&s.f.at(u, v, 0.0), a.size.0, a.size.1)
}

fn pixel(a: &App, p: [f64; 3]) -> [i32; 3] {
    let c = a.frame();
    let mut px = vec![0; c.w * c.h];
    crate::soft::paint(&c, &mut px);
    let v = px[p[1] as usize * c.w + p[0] as usize];
    [16, 8, 0].map(|k| ((v >> k) & 255) as i32)
}

/// what the fill adds to the pixel at this point of the plane of `s`
fn added(a: &mut App, s: &Shown, u: f64, v: f64) -> [i32; 3] {
    let p = on(a, s, u, v);
    let with = pixel(a, p);
    a.set.put_quiet("view.sketch_fill_opacity", "0");
    let without = pixel(a, p);
    a.set.put_quiet("view.sketch_fill_opacity", "0.07");
    [0, 1, 2].map(|i| with[i] - without[i])
}

fn turned_round(a: &mut App) {
    a.view.turn = a.view.turn.map(|r| [-r[0], r[1], -r[2]]);
}

#[test]
fn the_name_in_a_frame_is_the_name_alone_and_lies_in_the_plane() {
    let mut a = app();
    straight(&mut a);
    let s = first(&a);
    assert_eq!(s.name, "Sketch.1");
    let mm = 1.0 / a.view.scale(a.size.0, a.size.1);
    let name = a.frame_name(&s);
    assert_eq!(name.strokes.len(), crate::project::sketch_text::lines_of("Sketch.1", 11.0 * mm).0.len());
    // inside the lower left corner, 11 pixels high seen straight
    assert!(name.b[0] > s.b[0] && name.b[1] > s.b[1] && name.b[2] < s.b[2] && name.b[3] < s.b[1] + 30.0 * mm, "{:?}", name.b);
    let tall = |a: &App| on(a, &s, name.b[0], name.b[1])[1] - on(a, &s, name.b[0], name.b[3])[1];
    let wide = |a: &App| on(a, &s, name.b[2], name.b[1])[0] - on(a, &s, name.b[0], name.b[1])[0];
    assert!((tall(&a) - 14.3).abs() < 0.1, "{}", tall(&a));
    let straight = (wide(&a), tall(&a));
    // turned with the view: it foreshortens like a line of the drawing
    a.view.drag(1.0, 0.0);
    assert!((wide(&a) - straight.0 * 1.0f64.cos()).abs() < 0.5 && (tall(&a) - straight.1).abs() < 0.5, "{} {}", wide(&a), tall(&a));
    a.view.drag(-1.0, 0.0);
    // from behind it is mirrored: its beginning is on the right
    turned_round(&mut a);
    assert!((wide(&a) + straight.0).abs() < 0.5, "{}", wide(&a));
    // the same height on the screen at another zoom
    turned_round(&mut a);
    a.view.zoom *= 3.0;
    let name = a.frame_name(&s);
    let h = on(&a, &s, name.b[0], name.b[1])[1] - on(&a, &s, name.b[0], name.b[3])[1];
    assert!((h - 14.3).abs() < 0.1, "{h}");
    a.view.zoom /= 3.0;
    a.script("rename row Sketch.1 to Bottom").unwrap();
    assert_eq!(first(&a).name, "Bottom.1", "{}", a.note);
}

#[test]
fn the_open_sketch_is_filled_green_from_the_front_and_blue_from_the_back() {
    let mut a = app();
    let s = first(&a);
    let d = added(&mut a, &s, 63.0, 57.0);
    assert!(d[1] >= 6 && d[1] > d[2] + 3 && d[1] > d[0] + 3 && d[1] < 30, "front {d:?}");
    turned_round(&mut a);
    let d = added(&mut a, &s, 63.0, 57.0);
    assert!(d[2] >= 6 && d[2] > d[1] + 3 && d[2] > d[0] + 3 && d[2] < 30, "back {d:?}");
    // outside the frame there is none
    assert_eq!(added(&mut a, &s, s.b[2] + 8.0, 57.0), [0; 3]);
}

#[test]
fn a_sketch_that_is_only_shown_has_no_fill() {
    let mut a = app();
    a.script("rename row Sketch.1 to Base; sketch origin 160 0 0 x_axis 1 0 0 y_axis 0 1 0 normal 0 0 1; activate row Base.1; key v").unwrap();
    straight(&mut a);
    a.view.zoom *= 0.4;
    let shown = a.frames_shown();
    assert_eq!(shown.len(), 2, "{}", a.note);
    assert!(shown[0].name == "Base.1", "{}", a.project.list());
    assert_eq!(added(&mut a, &shown[1], 63.0, 57.0), [0; 3]);
    assert!(added(&mut a, &shown[0], 63.0, 57.0)[1] > 5);
}

#[test]
fn a_sketch_on_a_face_fills_it_without_holes() {
    let mut a = app();
    a.script("set view.show_axes off; rect from 0 0 to 40 30; extrude height 20; sketch add on 1 face top; key v").unwrap();
    assert!(!a.note.starts_with('!'), "{}", a.note);
    let s = first(&a);
    a.view.look_at(&s.f);
    a.view.drag(0.5, 0.4);
    let c = a.frame();
    assert!(c.sheet.is_some());
    // every tried point of the face inside the outline of the part has the tint
    let (mut with, mut without) = (vec![0; c.w * c.h], vec![0; c.w * c.h]);
    crate::soft::paint(&c, &mut with);
    a.set.put_quiet("view.sketch_fill_opacity", "0");
    crate::soft::paint(&a.frame(), &mut without);
    let spot = on(&a, &s, 17.0, 13.0);
    let mut same = vec![];
    for dy in -20..20 {
        for dx in -20..20 {
            let i = (spot[1] as i32 + dy) as usize * c.w + (spot[0] as i32 + dx) as usize;
            if with[i] == without[i] {
                same.push((dx, dy));
            }
        }
    }
    assert!(same.is_empty(), "{} pixels without the fill: {:?}", same.len(), &same[..same.len().min(8)]);
}

/// a point of the lower line of the first frame, clear of the name
fn line_point(a: &App) -> [f64; 3] {
    let s = first(a);
    on(a, &s, 0.7 * s.b[2], s.b[1])
}

#[test]
fn a_click_on_the_frame_selects_the_sketch_and_ctrl_adds() {
    let mut a = app();
    a.script("rename row Sketch.1 to Sketch.1; sketch xz; activate row Sketch.1; key v").unwrap();
    straight(&mut a);
    a.view.drag(0.4, 0.4);
    a.picks.clear();
    a.picked = None;
    let q = line_point(&a);
    assert_eq!(a.frame_at(q[0], q[1] + 3.0), Some(0), "{q:?} {:?} {}", a.frames_shown().iter().map(|s| (s.row, s.b)).collect::<Vec<_>>(), a.note);
    assert_eq!(a.lies_under(q[0], q[1]), "the frame of Sketch.1");
    let (mode, n) = (a.mode, a.project.recipe().len());
    a.script(&format!("click {} {}", q[0], q[1])).unwrap();
    assert_eq!((a.picks.clone(), a.note.as_str()), (vec![0], "selected: Sketch.1"));
    assert!(a.mode == mode && a.project.recipe().len() == n);
    // a drag from the frame draws a frame that selects, it does not select the sketch
    a.picks.clear();
    a.picked = None;
    a.script(&format!("drag {} {} {} {}", q[0], q[1], q[0] + 30.0, q[1] - 30.0)).unwrap();
    assert!(a.picks.is_empty(), "{:?} {}", a.picks, a.note);
    // (a drag leaves the sketch for the bodies, as from any free place)
    let mode = a.mode;
    a.script(&format!("click {} {}", q[0], q[1])).unwrap();
    assert!(a.mode == mode && a.picks == [0], "{}", a.note);
    // the name is the handle too
    let s = first(&a);
    let b = a.frame_name(&s).b;
    // (its beginning: the axis of the sketch may run through the middle of the name when zoomed out, and that line wins)
    let p = on(&a, &s, b[0] + (b[2] - b[0]) * 0.15, (b[1] + b[3]) / 2.0);
    assert_eq!(a.frame_at(p[0], p[1]), Some(0));
    // the fill is not
    let f = on(&a, &s, 0.6 * s.b[2], 0.6 * s.b[3]);
    assert_eq!(a.frame_at(f[0], f[1]), None);
    // the other empty sketch, added with Ctrl
    let other = a.frames_shown().into_iter().find(|s| s.name == "Sketch.2").unwrap();
    let o = on(&a, &other, other.b[2], 0.6 * other.b[3]);
    a.script(&format!("ctrl; click {} {}", o[0], o[1])).unwrap();
    assert_eq!((a.picks.clone(), a.note.as_str()), (vec![0, 1], "selected: Sketch.1, Sketch.2"));
    a.script(&format!("click {} {}; ctrl off", o[0], o[1])).unwrap();
    assert_eq!(a.picks, vec![0]);
}

#[test]
fn a_right_click_on_the_frame_has_the_menu_of_the_row_and_a_double_click_opens() {
    let mut a = app();
    a.script("rename row Sketch.1 to Sketch.1; sketch xz; activate row Sketch.1; key v; view fit").unwrap();
    let other = a.frames_shown().into_iter().find(|s| s.name == "Sketch.2").unwrap();
    let o = on(&a, &other, other.b[2], 0.6 * other.b[3]);
    a.script(&format!("rclick {} {}", o[0], o[1])).unwrap();
    let node = a.frame_at(o[0], o[1]).unwrap();
    assert!(matches!(a.menu, Some((On::Node(n), ..)) if n == node), "{}", a.note);
    assert_eq!(a.picks, vec![node]);
    assert_eq!(a.menu_items(On::Node(node)), ["Open (draw in it)", "Section here", "Flip section", "Move", "Copy (a sketch of its own)", "Rename", "Hide", "Delete"]);
    a.menu = None;
    a.script(&format!("dclick {} {}", o[0], o[1])).unwrap();
    assert!(a.project.open == node && a.mode == Mode::Sketch, "{}", a.note);
}

#[test]
fn a_frame_is_no_handle_while_something_is_at_work_and_a_line_of_the_drawing_wins() {
    let mut a = app();
    let q = line_point(&a);
    assert!(a.frame_at(q[0], q[1]).is_some());
    for tool in [Tool::Line, Tool::Rect, Tool::Measure] {
        a.tool(tool);
        assert_eq!(a.frame_at(q[0], q[1]), None, "{tool:?}");
    }
    a.tool(Tool::Select);
    // a drawn line on the lower edge of the frame
    a.script("rect from 0 0 to 40 30; key v; view fit").unwrap();
    let s = first(&a);
    let (l, edge) = (on(&a, &s, 20.0, 0.0), on(&a, &s, 20.0, s.b[1]));
    assert_eq!(a.frame_at(edge[0], edge[1]), Some(0));
    // (zoomed far out the drawn line is within reach of the frame)
    a.view.zoom *= 0.02;
    let l2 = on(&a, &s, 20.0, 0.0);
    assert!((l2[1] - on(&a, &s, 20.0, s.b[1])[1]).abs() < 4.0, "{l:?} {l2:?}");
    assert_eq!(a.frame_at(l2[0], l2[1]), None);
}

#[test]
fn a_name_that_does_not_fit_into_its_frame_is_not_drawn_and_comes_back() {
    let mut a = app();
    straight(&mut a);
    let s = first(&a);
    assert!(a.name_shown(&s));
    // the room the name needs as a part of the width of the frame
    let part = |a: &App| {
        let b = a.frame_name(&s).b;
        let inset = gn!(display.name_inset) / a.view.scale(a.size.0, a.size.1);
        (b[2] - b[0] + 2.0 * inset) / (s.b[2] - s.b[0])
    };
    let to = |a: &mut App, want: f64| {
        let k = part(a) / want;
        a.view.zoom *= k;
    };
    for (want, shown) in [(0.9, true), (1.1, false), (0.95, false), (0.8, true), (0.95, true), (3.0, false), (0.5, true)] {
        to(&mut a, want);
        assert_eq!(a.name_shown(&s), shown, "{want}");
    }
    // without a name only the line of the frame is a handle
    to(&mut a, 1.3);
    let b = a.frame_name(&s).b;
    let (q, edge) = (on(&a, &s, (s.b[0] + s.b[2]) / 2.0, (b[1] + b[3]) / 2.0), on(&a, &s, s.b[0] * 0.25 + s.b[2] * 0.75, s.b[3]));
    assert!(!a.name_shown(&s) && a.frame_at(edge[0], edge[1]) == Some(0), "{q:?} {edge:?}");
    assert_eq!(a.frame_at(q[0], q[1]), None);
}

#[test]
fn the_frame_of_a_small_square_shows_its_name_once_zoomed_in() {
    let mut a = app();
    a.script("sketch xy; rect from 0 0 to 5 5; view top").unwrap();
    crate::glide::finish(&mut a);
    let s = first(&a);
    a.view.zoom *= 0.02;
    assert!(!a.name_shown(&s), "{:?} {:?}", s.b, a.frame_name(&s).b);
    a.view.zoom *= 500.0;
    assert!(a.name_shown(&s), "{:?} {:?}", s.b, a.frame_name(&s).b);
}
