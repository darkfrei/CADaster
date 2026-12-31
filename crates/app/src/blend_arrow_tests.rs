// the panels Fillet and Chamfer: a typed number waits, the arrows that drag the radius and the sizes, the step, a show
use crate::app::App;
use crate::fillet_panel::Spot;
use crate::settings::Settings;

fn app(tool: &str) -> App {
    let mut a = App::new(Settings::defaults());
    a.script("size 1600 1000; rect from 0 0 to 60 40; extrude height 14; view corner; view fit; select off").unwrap();
    assert!(a.run(tool), "{}", a.note);
    a
}

fn at(a: &App, p: [f64; 3]) -> (f64, f64) {
    let q = a.view.at(&p, a.size.0, a.size.1);
    (q[0], q[1])
}

fn click(a: &mut App, p: (f64, f64)) {
    a.moved(p.0, p.1);
    a.press(p.0, p.1, "left");
    a.release("left");
    let _ = a.frame();
}

fn boxed(a: &mut App, s: Spot) {
    let b = a.blend_boxes().into_iter().find(|b| b.0 == s).unwrap_or_else(|| panic!("{s:?} is not shown")).1;
    click(a, (b.0 + b.2 / 2.0, b.1 + b.3 / 2.0));
}

fn typed(a: &mut App, text: &str) {
    text.chars().for_each(|c| a.key(c));
}

// the three upright edges that are seen from the corner, by the middle of each
fn uprights(a: &App) -> Vec<[f64; 3]> {
    [[0.0, 0.0], [60.0, 0.0], [60.0, 40.0], [0.0, 40.0]].iter().map(|p| [p[0], p[1], 7.0]).filter(|p| {
        let q = at(a, *p);
        a.edges_near(q.0, q.1).iter().any(|n| n.seen)
    }).collect()
}

// the volume of the body in the picture
fn shown(a: &App) -> Option<f64> {
    a.blend_picture(a.project.part).map(|p| p.volume)
}

fn value(a: &App) -> f64 {
    a.blend_arrow(0).unwrap_or_else(|| panic!("no arrow: {}", a.note)).value
}

// drags arrow `k` by its head until its number is near `to`
fn drag_to(a: &mut App, k: usize, to: f64) {
    let arrow = a.blend_arrow(k).unwrap();
    let h = arrow.handle(a, &Default::default());
    let tip = h.ends(&a.view, a.size).1;
    let (rx, ry) = (h.along(&a.view, a.size, 1.0, 0.0), h.along(&a.view, a.size, 0.0, 1.0));
    let f = (to - arrow.value) / (rx * rx + ry * ry);
    a.script(&format!("drag {} {} {} {}", tip[0], tip[1], tip[0] + f * rx, tip[1] + f * ry)).unwrap();
}

#[test]
fn a_typed_radius_waits_for_its_confirmation() {
    let mut a = app("ui model.fillet");
    let edge = uprights(&a)[0];
    let p = at(&a, edge);
    click(&mut a, p);
    let (old, log) = (shown(&a).expect("a preview"), a.project.recipe().len());
    for c in "12".chars() {
        a.key(c);
        assert_eq!((value(&a), shown(&a)), (2.0, Some(old)));
    }
    assert_eq!((a.pui.entry.text.as_deref(), a.fillet_command().unwrap().contains("radius 2 ")), (Some("12"), true));
    // Esc takes the typing back, the panel stays
    a.key('\x1b');
    assert!(a.rounding().is_some() && a.pui.entry.text.is_none() && value(&a) == 2.0);
    // Tab confirms
    typed(&mut a, "12\t");
    assert!(value(&a) == 12.0 && shown(&a).unwrap() < old, "{}", a.note);
    // what is no number: nothing changes, it stays and is marked, and Enter makes nothing
    let before = shown(&a);
    typed(&mut a, "3,\n");
    assert!(a.rounding().is_some() && a.pui.entry.refused && a.note.starts_with('!'), "{}", a.note);
    assert_eq!((value(&a), shown(&a), a.project.recipe().len()), (12.0, before, log));
    a.key('\x1b');
    // a click on an edge confirms, and so does a click in the panel
    typed(&mut a, "4");
    let q = at(&a, uprights(&a)[1]);
    click(&mut a, q);
    assert!(value(&a) == 4.0 && a.rounding().unwrap().on.len() == 2, "{}", a.note);
    typed(&mut a, "3");
    assert_eq!(value(&a), 4.0);
    boxed(&mut a, Spot::Edges);
    assert_eq!(value(&a), 3.0);
    // Enter confirms and makes
    typed(&mut a, "5\n");
    assert!(a.rounding().is_none() && a.project.recipe().last().unwrap().starts_with("fillet radius 5 "), "{}", a.note);
}

#[test]
fn a_typed_size_of_a_chamfer_waits_too() {
    let mut a = app("ui model.chamfer");
    let p = at(&a, uprights(&a)[0]);
    click(&mut a, p);
    let old = shown(&a).expect("a preview");
    typed(&mut a, "12");
    assert_eq!((value(&a), shown(&a)), (1.0, Some(old)));
    a.key('\x1b');
    assert!(a.rounding().is_some() && a.pui.entry.text.is_none());
    typed(&mut a, "3\t");
    assert!(value(&a) == 3.0 && shown(&a).unwrap() < old, "{}", a.note);
    // two legs: a text that is no number holds Tab in its field
    boxed(&mut a, Spot::Kind(1));
    typed(&mut a, "4,\t");
    assert!(a.pui.entry.refused && !a.rounding().unwrap().cut.as_ref().unwrap().on_second, "{}", a.note);
    a.key('\x1b');
    // (the second leg is its own number, and waits as the first does)
    typed(&mut a, "\t5");
    assert_eq!(a.blend_arrow(1).unwrap().value, 1.0);
    typed(&mut a, "\n");
    assert!(a.rounding().is_none(), "{}", a.note);
    assert!(a.project.recipe().last().unwrap().starts_with("chamfer size 3 size2 5 "), "{:?}", a.project.recipe().last());
}

#[test]
fn each_key_acts_at_once() {
    let mut a = app("ui model.fillet");
    a.set.put_quiet("fields.apply", "each_key");
    let p = at(&a, uprights(&a)[0]);
    click(&mut a, p);
    let old = shown(&a).unwrap();
    typed(&mut a, "1");
    assert_eq!(value(&a), 1.0);
    typed(&mut a, "2");
    assert!(value(&a) == 12.0 && shown(&a).unwrap() < old, "{}", a.note);
}

#[test]
fn a_drag_of_the_arrow_lands_on_the_step_of_the_panel() {
    let mut a = app("ui model.fillet");
    assert!(a.blend_arrow(0).is_none());
    let edges = uprights(&a);
    let p = at(&a, edges[0]);
    click(&mut a, p);
    boxed(&mut a, Spot::Step(2));
    assert_eq!(a.set.n("model.drag_round_mm"), 0.2);
    // at the middle of the edge, out of the body between its two faces
    let arrow = a.blend_arrow(0).unwrap();
    let out = [if edges[0][0] > 0.0 { 1.0 } else { -1.0 }, if edges[0][1] > 0.0 { 1.0 } else { -1.0 }];
    let h = std::f64::consts::FRAC_1_SQRT_2;
    assert!((0..3).all(|i| (arrow.foot[i] - edges[0][i]).abs() < 1e-9), "{:?}", arrow.foot);
    assert!((arrow.dir[0] - out[0] * h).abs() < 1e-9 && (arrow.dir[1] - out[1] * h).abs() < 1e-9 && arrow.dir[2].abs() < 1e-9, "{:?}", arrow.dir);
    let (log, old) = (a.project.recipe().len(), shown(&a).unwrap());
    drag_to(&mut a, 0, 1.43);
    assert_eq!(a.rounding().unwrap().typed, "1.4", "{}", a.note);
    assert!(shown(&a).unwrap() > old && a.project.recipe().len() == log && !a.blend_arrow_held());
    a.key('\n');
    assert!(a.project.recipe().last().unwrap().starts_with("fillet radius 1.4 "), "{:?}", a.project.recipe().last());
}

#[test]
fn an_edge_under_the_mouse_wins_over_the_shaft() {
    let mut a = app("ui model.fillet");
    let edges = uprights(&a);
    let p = at(&a, edges[0]);
    click(&mut a, p);
    // the foot of the arrow lies 2 mm from the edge it stands at: a click on that edge takes it out
    click(&mut a, p);
    assert!(a.rounding().unwrap().on.is_empty() && a.blend_arrow(0).is_none(), "{}", a.note);
    click(&mut a, p);
    // the arrow stands at the edge picked last, and at the one before when that is taken out
    let q = at(&a, edges[1]);
    click(&mut a, q);
    assert!((a.blend_arrow(0).unwrap().foot[0] - edges[1][0]).abs() < 1e-9 && (a.blend_arrow(0).unwrap().foot[1] - edges[1][1]).abs() < 1e-9);
    click(&mut a, q);
    assert!((a.blend_arrow(0).unwrap().foot[0] - edges[0][0]).abs() < 1e-9 && (a.blend_arrow(0).unwrap().foot[1] - edges[0][1]).abs() < 1e-9);
    assert_eq!(a.rounding().unwrap().on.len(), 1);
}

#[test]
fn two_legs_have_an_arrow_each() {
    let mut a = app("ui model.chamfer");
    let p = at(&a, uprights(&a)[0]);
    click(&mut a, p);
    assert!(a.blend_arrow(0).is_some() && a.blend_arrow(1).is_none());
    boxed(&mut a, Spot::Kind(1));
    let (first, second) = (a.blend_arrow(0).unwrap(), a.blend_arrow(1).unwrap());
    assert!((second.foot[2] - first.foot[2]).abs() > 3.0, "{:?} {:?}", first.foot, second.foot);
    drag_to(&mut a, 1, 3.0);
    let f = a.rounding().unwrap();
    assert_eq!((f.typed.as_str(), f.cut.as_ref().unwrap().second[0].as_str()), ("1", "3"), "{}", a.note);
}

#[test]
fn a_show_drags_the_arrow_by_its_name() {
    let dir = std::env::temp_dir().join(format!("cadaster-blend-show-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("lesson.cdc");
    // a block 64 x 16 x 20 on the plane XZ; the arrow of the edge at x = 64, z = 0 is dragged out, away from the body
    let lesson = r#"
ribbon:choose { set = "direct" }
ui:press("Modeling | New | XZ")
ui:press("Modeling | Draw | Rectangle")
ui:click{ at = {0, 0} }
ui:type("64")
ui:key("tab")
ui:type("16")
ui:key("enter")
ui:press("Modeling | Model | Pull")
ui:click{ field = "Height" }
ui:type("20")
ui:key("enter")
ui:press("View | Viewing | View Dir > Corner")
ui:press("View | Viewing | Fit")
ui:click{ empty = true }
ui:press("Modeling | Engineering | Blend")
ui:click{ point = {64, 10, 0} }
ui:click{ button = "Step 0.5" }
ui:hold{ handle = "Radius" }
ui:move{ point = {96, 10, 32} }
ui:release()
ui:key("enter")
file:save { file = "got.cdf" }
"#;
    std::fs::write(&path, lesson).unwrap();
    let mut a = App::new(Settings::defaults());
    // (Fit fills 0.8 of the work area: this test clicks beside or round the body, so it asks for less)
    a.script("size 1600 1000; ribbon set direct; set view.fit_fill 0.5").unwrap();
    crate::show::play_through(&mut a, &path, None).unwrap();
    let mut b = App::new(Settings::defaults());
    b.script(&format!("open file \"{}\"", dir.join("outputs/got.cdf").display())).unwrap();
    let line = b.project.recipe().iter().find(|l| l.contains("fillet radius")).cloned().unwrap_or_else(|| panic!("{:?}", b.project.recipe()));
    let radius: f64 = line.split_whitespace().skip_while(|w| *w != "radius").nth(1).unwrap().parse().unwrap();
    assert!(radius > 3.0 && (radius * 2.0).fract() == 0.0, "{line}");
    let _ = std::fs::remove_dir_all(&dir);
}
