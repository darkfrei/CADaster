// the whole proof behind the window (behind.rs)
use super::*;
use crate::settings::Settings;

/// a window with a ball cut out of a drum at two places, applied: a body of the general way
fn window() -> App {
    let mut a = App::new(Settings::defaults());
    a.builds_beside = true;
    a.sized(1000, 700);
    for l in ["part name Drum", "sketch xy", "circle at 0 0 radius 57", "extrude height 60", "part name Rod", "sketch xy", "circle at 0 0 radius 4", "extrude height 60"] {
        assert!(a.run(l), "{l}: {}", a.note);
    }
    cut(&mut a, -30.0);
    a
}
// (a lying rod out of the round wall: curves that no formula gives)
fn cut(a: &mut App, z: f64) {
    let l = format!("cut row Drum by Rod at -40 50 {} normal 1 0.05 0.1 apply", z + 45.0);
    assert!(a.run(&l), "{}", a.note);
}
fn drum(a: &App) -> &crate::model::Part {
    a.project.doc_at(a.project.find("Drum").unwrap()).unwrap().part.as_ref().unwrap()
}
fn wait(a: &mut App) {
    let end = Instant::now() + Duration::from_secs(60);
    tick(a);
    while a.behind.open() > 0 {
        assert!(Instant::now() < end, "the proof does not end");
        std::thread::sleep(Duration::from_millis(5));
        tick(a);
    }
}
/// moves a corner of the drum that no cut has touched, behind the back of the program
fn spoil(a: &mut App) {
    let i = a.project.find("Drum").unwrap();
    let Kind::Part(d) = &mut a.project.nodes[i].kind else { panic!() };
    let b = &mut d.part.as_mut().unwrap().solid;
    let v = (0..b.vertices.len()).find(|v| b.vertices[*v][2] == 0.0).unwrap();
    b.vertices[v][0] += 0.5;
    a.behind.look_again();
}

#[test]
fn a_sound_body_says_nothing_and_a_spoilt_one_is_marked() {
    let mut a = window();
    let was = a.note.clone();
    assert!(wants_proof(a.project.doc_at(a.project.find("Drum").unwrap()).unwrap()).is_some());
    wait(&mut a);
    assert!(a.behind.bad.is_empty() && a.note == was && a.behind.begun == 1, "{}", a.note);
    assert_eq!(known(&drum(&a).solid), Some(None));
    // nothing changed: nothing is proved again
    assert_eq!(tick(&mut a), (false, None));
    assert_eq!(a.behind.begun, 1);
    let log = a.project.recipe().len();
    spoil(&mut a);
    wait(&mut a);
    assert_eq!(a.behind.bad, ["Drum.1"]);
    assert!(a.note.starts_with("! Drum.1 is not sound") && a.note.contains("near") && a.note.contains("step 2: cut by Rod.1"), "{}", a.note);
    assert_eq!(a.project.recipe().len(), log, "nothing is undone");
    let _ = a.frame();
    // no file of it is written
    let file = std::env::temp_dir().join(format!("cadaster-{}-unsound.step", std::process::id()));
    assert!(a.script(&format!("step file {} row Drum", file.display())).is_err() && !file.exists());
    // the body made anew is sound: the mark goes
    assert!(a.run("undo"), "{}", a.note);
    tick(&mut a);
    cut(&mut a, -30.0);
    wait(&mut a);
    assert!(a.behind.bad.is_empty(), "{:?}", a.behind.bad);
}

#[test]
fn a_newer_change_takes_the_place_of_the_older_one() {
    let mut a = window();
    tick(&mut a);
    assert_eq!((a.behind.begun, a.behind.open()), (1, 1));
    let first = a.behind.run.as_ref().map(|r| r.body.clone());
    for z in [-20.0, -10.0, 0.0] {
        cut(&mut a, z);
        tick(&mut a);
        // the part never waits with more than its newest body
        assert!(a.behind.waits.len() <= 1 && a.behind.waits.iter().all(|w| *w.1 == drum(&a).solid));
        if let Some(r) = a.behind.run.as_ref().filter(|r| first.as_ref().is_some_and(|f| Arc::ptr_eq(f, &r.body))) {
            assert!(r.stop.load(Ordering::Acquire), "the older one is told to stop");
        }
    }
    wait(&mut a);
    assert_eq!(known(&drum(&a).solid), Some(None));
    assert!(a.behind.begun >= 2 && a.behind.bad.is_empty());
}

#[test]
fn the_setting_and_a_program_without_a_window() {
    let mut a = window();
    a.builds_beside = false;
    assert_eq!((tick(&mut a), a.behind.begun), ((false, None), 0));
    assert!(a.run("prove row Drum") && a.note == "proved as a whole: 1 body, sound", "{}", a.note);
    assert!(a.run("prove") && a.note.contains("2 bodies"), "{}", a.note);
    assert!(!a.run("prove Drum") && a.note.contains("It is: prove"));
    assert!(!a.run("prove row Nix"));
    let log = a.project.recipe().len();
    spoil(&mut a);
    assert!(!a.run("prove row Drum") && a.note.contains("Drum.1 is not sound"), "{}", a.note);
    assert_eq!(a.project.recipe().len(), log);
    let mut a = window();
    assert!(a.script("set boolean.proof_behind off").is_ok());
    tick(&mut a);
    assert_eq!(a.behind.begun, 0);
}

#[test]
fn an_export_uses_the_answer() {
    let mut a = window();
    tick(&mut a);
    assert!(a.behind.run.is_some());
    let file = std::env::temp_dir().join(format!("cadaster-{}-behind.step", std::process::id()));
    a.script(&format!("step file {} row Drum", file.display())).unwrap();
    // it waited for the thread and did not prove it a second time
    assert!(file.exists() && a.behind.run.is_none() && a.behind.begun == 1);
    let _ = std::fs::remove_file(&file);
}
