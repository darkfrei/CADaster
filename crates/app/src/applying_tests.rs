// cuts that are applied (applying.rs, doc_join.rs): the part keeps them whatever becomes of the tool. The volumes are formulas written here
use crate::app::App;
use crate::settings::Settings;
use std::f64::consts::PI;

fn app(text: &str) -> App {
    let mut a = App::new(Settings::defaults());
    a.script("size 1300 800").unwrap();
    ok(&mut a, text);
    a
}
#[track_caller]
fn ok(a: &mut App, text: &str) -> String {
    for l in text.split(';').map(str::trim).filter(|l| !l.is_empty()) {
        if let Err(e) = a.script(l) {
            panic!("{l}: {e}");
        }
        assert!(!a.note.starts_with('!'), "{l}: {}", a.note);
    }
    a.note.clone()
}
/// refused, and nothing is changed
#[track_caller]
fn no(a: &mut App, line: &str, part: &str) {
    let (was, log) = (a.project.list(), a.project.recipe().len());
    let _ = a.script(line);
    assert!(a.note.starts_with('!') && a.note.contains(part), "{line}: {}", a.note);
    assert_eq!((a.project.list(), a.project.recipe().len()), (was, log), "{line}");
}
fn volume(a: &App, row: &str) -> f64 {
    a.project.doc_at(a.project.owner(a.project.find(row).unwrap())).unwrap().part.as_ref().unwrap().volume
}
#[track_caller]
fn holds(a: &App, row: &str, want: f64) {
    let v = volume(a, row);
    assert!((v - want).abs() < 1e-7 * want, "{v} is not {want}: {}", a.note);
}
fn there(a: &App, row: &str) -> bool {
    a.project.find(row).is_ok()
}
/// the project from its lines alone, and after an undo, is the same
#[track_caller]
fn replays(a: &App) {
    let mut b = App::new(Settings::defaults());
    b.load(&a.project_text()).unwrap();
    assert_eq!(b.project.list(), a.project.list());
    assert_eq!(b.project.recipe(), a.project.recipe());
}

const BLOCK: &str = "part name Block; sketch xy; rect from 0 0 to 60 40; extrude height 20; part name Pin; sketch xy; circle at 0 0 radius 3; extrude height 30; place row Pin dx 10 dy 10 dz -5";
const FULL: f64 = 48000.0;
fn hole() -> f64 {
    PI * 9.0 * 20.0
}

#[test]
fn an_applied_cut_does_not_follow_its_tool() {
    let mut a = app(BLOCK);
    let said = ok(&mut a, "cut row Block by Pin apply");
    assert!(said.contains("cut by Pin.1, applied") && said.contains("Pin.1 is free now and hidden"), "{said}");
    holds(&a, "Block", FULL - hole());
    ok(&mut a, "place row Pin dx 5");
    holds(&a, "Block", FULL - hole());
    assert!(!a.project.nodes[a.project.find("Pin").unwrap()].shown);
    replays(&a);
    ok(&mut a, "delete row Pin");
    holds(&a, "Block", FULL - hole());
    replays(&a);
    // the list of its steps names it; it has no numbers to change
    assert!(a.project.list().contains("2 cut by Pin.1"), "{}", a.project.list());
    ok(&mut a, "activate row Block");
    no(&mut a, "edit sketch 2", "applied cut");
    // one line each back
    ok(&mut a, "undo; undo; undo");
    assert!(there(&a, "Pin"));
    holds(&a, "Block", FULL);
}

#[test]
fn a_live_cut_is_what_it_was() {
    let mut a = app(BLOCK);
    ok(&mut a, "cut row Block by Pin");
    holds(&a, "Block", FULL - hole());
    ok(&mut a, "place row Pin dx 100");
    holds(&a, "Block", FULL);
    no(&mut a, "cut row Block by Pin at 0 0 0", "the word apply is missing");
}

#[test]
fn one_tool_at_many_places_is_one_step() {
    let mut a = app(BLOCK);
    ok(&mut a, "cut row Block by Pin at 10 10 -5 at 20 10 -5 30 10 -5 at 40 10 -5 turn 33 at 50 10 25 normal 0 0 -1 apply drop_tools");
    holds(&a, "Block", FULL - 5.0 * hole());
    assert!(!there(&a, "Pin") && a.project.list().contains("2 cut by Pin.1 at 5 places"), "{}", a.project.list());
    replays(&a);
    // lying: the pin through the long side
    let mut a = app(BLOCK);
    ok(&mut a, "cut row Block by Pin at 30 -5 10 normal 0 1 0 apply");
    assert!((FULL - volume(&a, "Block") - PI * 9.0 * 25.0).abs() < 1e-6);
    // a place beside the part is told, a tool that reaches it nowhere is refused
    let said = ok(&mut a, "cut row Block by Pin at 10 10 -5 at 200 10 -5 apply");
    assert!(said.contains("at 1 of the 2 places the tool does not reach the part (place 2)"), "{said}");
    no(&mut a, "cut row Block by Pin at 200 10 -5 apply", "nothing is cut");
    for (line, why) in [("cut row Block by Pin at 1 2 apply", "x y z"), ("cut row Block by Pin at 1 2 3 normal 0 0 0 apply", "direction"), ("cut row Block by Pin turn 3 apply", "not understood"), ("cut row Block by Nix apply", "Nix"), ("cut row Block by Block apply", "itself"), ("cut row Block by Pin apply body 1:00:AAAA", "damaged"), ("cut row Block by Pin at members of Pin apply", "no array"), ("cut row Block by Pin at points of Block apply", "no sketch"), ("apply row Block", "no live cut")] {
        no(&mut a, line, why);
    }
}

#[test]
fn places_from_an_array_and_from_a_sketch() {
    let mut a = app(BLOCK);
    ok(&mut a, "array row Pin line dx 10 count 4; cut row Block by Pin at members of \"Array.1\" apply");
    holds(&a, "Block", FULL - 4.0 * hole());
    // the array is a tool like any other: it may go
    replays(&a);
    let mut a = app(BLOCK);
    ok(&mut a, "sketch origin 0 0 -5 x_axis 1 0 0 y_axis 0 1 0 normal 0 0 1; circle at 10 10 radius 1; circle at 20 10 radius 1; circle at 30 25 radius 1");
    let sketch = a.project.nodes[a.project.open].name.clone();
    ok(&mut a, &format!("cut row Block by Pin at points of \"{sketch}\" apply; delete row \"{sketch}\""));
    holds(&a, "Block", FULL - 3.0 * hole());
    replays(&a);
}

#[test]
fn live_cuts_become_applied_ones() {
    let mut a = app(BLOCK);
    ok(&mut a, "array row Pin line dx 10 count 4; cut row Block by Pin; negative hole diameter 4 depth 30 at 50 30 25 normal 0 0 1 of Block");
    let v = volume(&a, "Block");
    assert!((v - (FULL - 4.0 * hole() - PI * 4.0 * 20.0)).abs() < 1e-6);
    // one of them, then the rest
    ok(&mut a, "apply row Block tools Pin");
    holds(&a, "Block", v);
    assert!(a.project.list().contains("cut by Pin.1 at 4 places") && a.project.list().contains("less the negative body"), "{}", a.project.list());
    let said = ok(&mut a, "apply row Block drop_tools");
    assert!(said.contains("is deleted"), "{said}");
    holds(&a, "Block", v);
    assert!(!a.project.list().contains("less the negative body"));
    ok(&mut a, "place row Pin dx 100");
    holds(&a, "Block", v);
    replays(&a);
    // fuse and common in their order
    let mut a = app(BLOCK);
    ok(&mut a, "place row Pin dz 10; fuse row Block with Pin; part name Lid; sketch xy; rect from 0 0 to 30 40; extrude height 100; place row Lid dz -20; common row Block with Lid");
    let v = volume(&a, "Block");
    assert!((v - (24000.0 + PI * 9.0 * 15.0)).abs() < 1e-6, "{v}");
    no(&mut a, "apply row Block tools Lid", "order counts");
    no(&mut a, "cut row Block by Pin apply", "live fuse");
    ok(&mut a, "apply row Block");
    holds(&a, "Block", v);
    replays(&a);
}

#[test]
fn all_instances_have_it_and_the_place_counts_at_the_one_that_is_named() {
    let mut a = app(BLOCK);
    ok(&mut a, "instance row Block; place row \"Block.1.1\" dx 100; turn row \"Block.1.1\" axis z angle 90; place row Pin dx -20 dy 110");
    let v = volume(&a, "Block.1");
    ok(&mut a, "cut row \"Block.1.1\" by Pin apply");
    assert!(volume(&a, "Block.1") < v - 100.0, "the model is cut: {}", a.note);
    // (-10 120 of the scene is 20 10 of the model)
    let p = a.part_of(a.project.find("Block.1").unwrap()).unwrap();
    assert!(p.points.iter().filter(|q| ((q[0] - 20.0).hypot(q[1] - 10.0) - 3.0).abs() < 0.05).count() > 20);
    replays(&a);
    // a mirrored part: the hole lies where the tool stands
    let mut a = app(BLOCK);
    ok(&mut a, "mirror plane yz row Block; place row Pin dx -20; cut row Block by Pin apply");
    holds(&a, "Block", FULL - hole());
    let mut b = app(BLOCK);
    ok(&mut b, "mirror plane yz row Block; place row Pin dx -20; cut row Block by Pin");
    let middle = |a: &App| { let p = a.part_of(a.project.find("Block").unwrap()).unwrap(); p.points.iter().filter(|q| (q[0] + 10.0).hypot(q[1] - 10.0) < 3.001).count() };
    assert!(middle(&a) > 20 && middle(&b) > 20);
}

#[test]
fn a_full_file_and_a_later_step_keep_it() {
    let mut a = app(BLOCK);
    ok(&mut a, "cut row Block by Pin at 10 10 -5 at 30 20 -5 apply drop_tools; activate row Block");
    // the edges of the hole are edges of the part now
    ok(&mut a, "fillet radius 1 edge 2");
    let v = volume(&a, "Block");
    let f = std::env::temp_dir().join(format!("cadaster-{}-applied.cdg", std::process::id()));
    ok(&mut a, &format!("save file {}", f.display()));
    let was = crate::doc::rebuilds();
    let mut b = App::new(Settings::defaults());
    b.script(&format!("open file {}", f.display())).unwrap();
    let _ = std::fs::remove_file(&f);
    assert_eq!((crate::doc::rebuilds(), volume(&b, "Block"), b.project.list()), (was, v, a.project.list()));
    b.run("place row Block dx 5");
    assert_eq!(volume(&b, "Block"), v);
}

const DELETE: &str = "key u+7f";
fn click(a: &mut App, p: [f64; 3]) {
    let q = a.view.at(&p, a.size.0, a.size.1);
    a.script(&format!("click {} {}", q[0], q[1])).unwrap();
}

#[test]
fn delete_on_the_faces_of_an_applied_cut_takes_it_out() {
    let mut a = app(BLOCK);
    ok(&mut a, "cut row Block by Pin at 10 10 -5 at 30 20 -5 apply drop_tools; activate row Block");
    ok(&mut a, "delete face near 13 10 10");
    holds(&a, "Block", FULL - hole());
    // in the window: a dimple, by a click on it and the key Delete
    let mut a = app("part name Drum; sketch xy; circle at 0 0 radius 57; extrude height 60; part name Ball; sketch xz; poly points 0 -8 arc 0 8 around 0 0 left; revolve");
    let full = PI * 57.0 * 57.0 * 60.0;
    ok(&mut a, "cut row Drum by Ball at 20 0 62 at -20 0 62 at 0 25 62 apply drop_tools; hide row \"Sketch.1\" \"Sketch.2\"; activate row Drum");
    let cap = PI * 36.0 * (24.0 - 6.0) / 3.0;
    assert!((full - volume(&a, "Drum") - 3.0 * cap).abs() < 1e-3, "{}", full - volume(&a, "Drum"));
    let row = a.project.find("Drum").unwrap();
    let part = a.part_of(row).unwrap();
    let id = part.solid.faces.iter().position(|f| matches!(f.surface, cadaster_kernel::Surface::Sphere { .. })).unwrap();
    ok(&mut a, &format!("delete face {id}"));
    assert!((full - volume(&a, "Drum") - 2.0 * cap).abs() < 1e-3);
    ok(&mut a, "undo; view top");
    a.script("key esc; ui view.fit").unwrap();
    a.forget();
    click(&mut a, [20.0, 0.0, 54.0]);
    assert_eq!(a.chosen.faces.len(), 1, "{}", a.note);
    a.script(DELETE).unwrap();
    assert!((full - volume(&a, "Drum") - 2.0 * cap).abs() < 1e-3, "{}", a.note);
    // dimples that run into each other go together
    let mut a = app("part name Drum; sketch xy; circle at 0 0 radius 57; extrude height 60; part name Ball; sketch xz; poly points 0 -8 arc 0 8 around 0 0 left; revolve; cut row Drum by Ball at 20 0 62 at 27 0 62 apply drop_tools; activate row Drum");
    let part = a.part_of(a.project.find("Drum").unwrap()).unwrap();
    let ids: Vec<String> = part.solid.faces.iter().enumerate().filter(|f| matches!(f.1.surface, cadaster_kernel::Surface::Sphere { .. })).map(|f| f.0.to_string()).collect();
    assert_eq!(ids.len(), 2);
    ok(&mut a, &format!("delete face {}", ids.join(" ")));
    assert!((full - volume(&a, "Drum")).abs() < 1e-3);
}

#[test]
fn the_window_applies_and_has_a_switch() {
    // two selected, the button Cut
    let two = |a: &mut App| {
        a.forget();
        a.picks = vec![a.project.find("Block").unwrap(), a.project.find("Pin").unwrap()];
        a.key('C');
    };
    let mut a = app(BLOCK);
    two(&mut a);
    assert!(a.note.contains("applied") && a.note.contains("Pin.1 is free"), "{}", a.note);
    // the setting: live
    let mut a = app(BLOCK);
    ok(&mut a, "set cut.keeps live");
    two(&mut a);
    assert!(a.note.contains("Block.1 follows"), "{}", a.note);
    // the menu of the part
    let row = a.project.find("Block").unwrap();
    assert!(a.more_lines(row).iter().any(|l| l == crate::menus::APPLY));
    assert!(a.more_do(Some(row), crate::menus::APPLY) && a.note.contains("applied"), "{}", a.note);
    assert!(!a.more_lines(row).iter().any(|l| l == crate::menus::APPLY));
    holds(&a, "Block", FULL - hole());
    // the panel begins as the setting says
    assert!(a.form_named("tool.combine", "Cut"));
    let begins = |a: &App| a.filling().unwrap().values[0][2].clone();
    assert_eq!(begins(&a), "1");
    let mut b = app(BLOCK);
    assert!(b.form_named("tool.combine", "Cut"));
    assert_eq!(begins(&b), "0");
    let _ = b.frame();
}

#[test]
fn a_tool_from_a_file_and_a_part_from_a_file() {
    let f = std::env::temp_dir().join(format!("cadaster-{}-tool.step", std::process::id()));
    let mut a = app(BLOCK);
    ok(&mut a, &format!("step file {} row Pin", f.display()));
    let mut b = app(&format!("part name Block; sketch xy; rect from 0 0 to 60 40; extrude height 20; step.open file \"{}\" name Bolt", f.display()));
    let bolt = b.project.nodes.iter().find(|n| n.name.starts_with("Bolt")).unwrap().name.clone();
    ok(&mut b, &format!("cut row Block by \"{bolt}\" at 10 10 -5 at 20 10 -5 apply drop_tools"));
    let _ = std::fs::remove_file(&f);
    holds(&b, "Block", FULL - 2.0 * hole());
}

/// a dimple of an amphora: three cones in a cone. Its faces go together; one ring alone out of the middle does not
#[test]
fn a_dimple_of_several_cones_goes_whole() {
    let pot = "part name T; sketch xz; poly points 0 0 1.5 0.5 3 2 4.5 6 6 14 0 14; revolve; part name Pot; sketch xz; poly points 0 0 30 0 40 30 30 60 0 60; revolve";
    let blank = PI * 60.0 / 3.0 * (900.0 + 1600.0 + 1200.0);
    let faces = |a: &App| a.part_of(a.project.find("Pot").unwrap()).unwrap().solid.faces.len();
    let mut a = app(&format!("{pot}; cut row Pot by T at 35 0 21 normal 1 0 0 at 33 14 21 normal 0.9 0.43 0 apply; activate row Pot"));
    let v = volume(&a, "Pot");
    assert!(v < blank - 30.0 && faces(&a) == 10);
    no(&mut a, "delete face 5", "select it too");
    ok(&mut a, "delete face 4 5 6");
    assert_eq!(faces(&a), 7);
    let other = app(&format!("{pot}; cut row Pot by T at 33 14 21 normal 0.9 0.43 0 apply"));
    holds(&a, "Pot", volume(&other, "Pot"));
    // two that run into each other
    let mut a = app(&format!("{pot}; cut row Pot by T at 35 0 21 normal 1 0 0 at 34.8 3 21 normal 1 0.1 0 apply; activate row Pot"));
    ok(&mut a, "delete face 4 5 6 7 8 9");
    assert_eq!(faces(&a), 4);
    holds(&a, "Pot", blank);
    replays(&a);
}

/// one tool at 500 places, half a minute
#[test]
#[ignore = "slow"]
fn the_spiky_amphora() {
    let text = std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/spiky-amphora.cdf")).unwrap();
    let mut a = App::new(Settings::defaults());
    a.load(&text).unwrap();
    let rows = a.project.nodes.len();
    let part = a.part_of(a.project.find("Spiky amphora").unwrap()).unwrap();
    assert!((part.volume - 734034.400).abs() < 0.01 && part.solid.faces.len() == 2323 && rows == 1, "{} {} {rows}", part.volume, part.solid.faces.len());
}
