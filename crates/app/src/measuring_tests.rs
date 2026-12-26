// measure box, the smallest distances, measure compare: against numbers known before
use crate::app::App;
use crate::settings::Settings;

fn app(s: &str) -> App {
    let mut a = App::new(Settings::defaults());
    a.script(s).unwrap();
    assert!(!a.note.starts_with('!'), "{}", a.note);
    a
}
fn says(a: &mut App, l: &str, what: &[&str]) {
    let log = a.project.recipe().len();
    let ok = a.run(l);
    assert!(what.iter().all(|w| a.note.contains(w)), "{l} -> {ok} {}", a.note);
    assert_eq!(a.project.recipe().len(), log);
}

const TWO: &str = "rect from 0 0 to 40 20; extrude height 10; sketch xy; circle at 60 10 radius 8; extrude new height 30";

#[test]
fn the_box_is_exact() {
    let mut a = app(TWO);
    says(&mut a, "measure box row \"Part.2\"", &["from 52 2 0 to 68 18 30, size 16 x 16 x 30 mm, middle 60 10 15"]);
    says(&mut a, "measure box row \"Part.1\" row \"Part.2\"", &["box of 2 rows: from 0 0 0 to 68 20 30"]);
    says(&mut a, "measure box all", &["size 68 x 20 x 30"]);
    // turned 30 degrees about X: 30 cos + 8 sin up
    assert!(a.run("turn row \"Part.2\" axis x angle 30 center 60 10 0"));
    says(&mut a, "measure box row \"Part.2\"", &["size 16 x 28.856406 x 33.980762 mm"]);
}

#[test]
fn distances_between_any_two_things() {
    let mut a = app(TWO);
    says(&mut a, "measure distance row \"Part.1\" row \"Part.2\"", &["smallest distance 12 mm: from 40 10 ", "to 52 10 "]);
    assert!(a.measured.is_some());
    says(&mut a, "measure distance point 0 0 0 point 3 4 12", &["13 mm", "along x y z: 3 4 12"]);
    says(&mut a, "measure distance point 20 10 25 face 1 top \"Part.1\"", &["smallest distance 15 mm", "square to the plane of the face 15 mm"]);
    // beside the face: the smallest distance and the one to its plane are two
    says(&mut a, "measure distance point 43 10 14 face 1 top \"Part.1\"", &["smallest distance 5 mm", "square to the plane of the face 4 mm"]);
    says(&mut a, "measure distance face 1 top \"Part.1\" face 1 top \"Part.2\"", &["parallel, 20 mm apart"]);
    // the old one stays what it was; with nearest the smallest
    says(&mut a, "measure distance edge 0 \"Part.1\" face 1 top \"Part.1\"", &["distance to the face"]);
    says(&mut a, "measure distance edge 0 \"Part.1\" face 1 circle 0 \"Part.2\" nearest", &["smallest distance"]);
    says(&mut a, "measure distance point 1 2 3", &["! measure distance", "two things"]);
    says(&mut a, "measure distance row \"Part.1\" row \"Nobody\"", &["! measure distance: there is no row named"]);
    assert!(a.run("place row \"Part.2\" dx -12 dy 0 dz 0"));
    says(&mut a, "measure distance row \"Part.1\" row \"Part.2\"", &["touch or run through each other", "distance 0"]);
}

#[test]
fn a_part_is_compared_with_its_mesh() {
    let f = std::env::temp_dir().join(format!("cadaster-{}-compare.stl", std::process::id()));
    let mut a = app(TWO);
    a.script(&format!("stl file \"{}\" row \"Part.2\"", f.display())).unwrap();
    assert!(f.is_file(), "{}", a.note);
    assert!(a.run(&format!("stl.open file \"{}\" name Ref", f.display())), "{}", a.note);
    // the file is in the coordinates of its part: both stand alike. It is off by what the export allows
    says(&mut a, "measure compare row \"Part.2\" with \"Ref.1\"", &["largest distance 0.0", "0 % of its area farther than 0.1 mm"]);
    assert!(a.run("place row \"Ref.1\" dx 0 dy 0 dz 0.5"));
    says(&mut a, "measure compare row \"Part.2\" with \"Ref.1\" within 0.2 points 5000", &["largest distance 0.5000", "outside Ref.1 by 0.5000", "inside by 0.5 at"]);
    says(&mut a, "measure compare row \"Part.2\" with \"Part.2\"", &["compared with itself"]);
    says(&mut a, "measure compare row \"Part.2\"", &["with is missing"]);
    says(&mut a, "measure distance row \"Part.1\" row \"Ref.1\"", &["smallest distance 12"]);
    let _ = std::fs::remove_file(f);
}
