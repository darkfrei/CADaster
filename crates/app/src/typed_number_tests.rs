// a typed number pulls only while a pull is on
use crate::app::App;
use crate::settings::Settings;

fn app(cmds: &str) -> App {
    let mut a = App::new(Settings::defaults());
    a.script(&format!("size 1255 1000; {cmds}")).unwrap();
    a
}

fn bodies(a: &App) -> usize {
    (0..a.project.nodes.len()).filter(|&i| a.part_of(i).is_some()).count()
}

#[test]
fn a_number_pulls_nothing_without_a_pull() {
    // every tool of a sketch and of the space, with a closed outline in the open sketch
    for key in ['v', 'l', 'r', 'c', 'y', 'q', 'w', 't', 'm', 'i', '\u{e021}', crate::drawing::MARK_KEY, crate::curve_tool::SPLINE_KEY, crate::mirror_tool::MIRROR_KEY, '\t'] {
        let mut a = app("ui sketch.xy; rect from 10 10 to 40 30");
        a.key(key);
        let was = a.project.recipe().to_vec();
        a.script("key 5; key enter").unwrap();
        // (Move has fields of its own: there the number moves the sketch)
        assert!((a.project.recipe() == was || key == 'i') && bodies(&a) == 0, "{key:?}: {}", a.note);
        a.frame();
    }
    let mut a = app("ui sketch.xy; rect from 10 10 to 40 30; key v; key 5");
    assert!(a.typed.is_empty() && a.note.contains("press Extrude"), "{}", a.note);
    // the pull is on: the same keys make the body
    a.script("key e; key 5; key enter").unwrap();
    assert_eq!(bodies(&a), 1, "{}", a.note);
    assert!((0..a.project.nodes.len()).find_map(|i| a.part_of(i)).is_some_and(|p| (p.volume - 3000.0).abs() < 1e-6));
}

#[test]
fn a_number_moves_a_face_only_by_its_arrow_or_its_tool() {
    let block = "rect from 0 0 to 50 40; extrude height 20; key v; view corner; view fit";
    let top = |a: &App| a.view.at(&[25.0, 20.0, 20.0], a.size.0, a.size.1);
    let volume = |a: &App| (0..a.project.nodes.len()).find_map(|i| a.part_of(i)).unwrap().volume;
    let mut a = app(block);
    a.mode = crate::app::Mode::Model;
    let q = top(&a);
    a.script(&format!("click {} {}", q[0], q[1])).unwrap();
    assert!(!a.chosen.faces.is_empty(), "{}", a.note);
    a.script("key 5; key enter").unwrap();
    assert!((volume(&a) - 40000.0).abs() < 1e-6 && a.note.contains("click the arrow of the face"), "{}", a.note);
    // the button Pull of the right click takes the arrow of the face
    a.take_the_arrow();
    a.script("key 5; key enter").unwrap();
    assert!((volume(&a) - 50000.0).abs() < 1e-6, "{}", a.note);
}
