// tests of vases of two spirals: the words, the union against its halves, the pair, the lean, the wall, files, and the panel with its background
use super::panel::{spot, tick, Field, Hit, Second};
use super::*;
use crate::doc::Doc;
use crate::settings::Settings;
use std::time::{Duration, Instant};

const BELLY: &str = "height 100 radius_at 0 30 50 40 100 28";

fn app() -> App {
    let mut a = App::new(Settings::defaults());
    a.script("size 1300 900").unwrap();
    a
}
fn ok(a: &mut App, line: &str) {
    assert!(a.run(line), "{line}: {}", a.note);
}
fn no(a: &mut App, line: &str, why: &str) {
    let was = a.project.recipe().to_vec();
    assert!(!a.run(line) && a.note.starts_with('!') && a.note.contains(why), "{line}: {}", a.note);
    assert_eq!(a.project.recipe().to_vec(), was, "{line}");
}
fn part<'a>(a: &'a App, name: &str) -> &'a Doc {
    a.project.nodes[a.project.find(name).unwrap()].kind.part().unwrap()
}
fn volume(a: &App, name: &str) -> f64 {
    part(a, name).part.as_ref().unwrap().volume
}
fn last(a: &App) -> &str {
    a.project.recipe().last().unwrap()
}

#[test]
fn ratios_and_their_names() {
    let near = |w: &str, v: f64| assert!((two::ratio(w).unwrap() - v).abs() < 1e-12, "{w}");
    near("golden", 1.618_033_988_749_895);
    near("3/2", 1.5);
    near("1,5", 1.5);
    assert!(["", "0", "-1", "1/0", "silver"].iter().all(|w| two::ratio(w).is_none()));
    assert_eq!(two::ready("golden, 2, steep=2.5, no=x, 3/2").into_iter().map(|r| r.1).collect::<Vec<_>>(), ["golden", "2", "2.5", "3/2"]);
}

#[test]
fn the_words_and_what_the_line_keeps() {
    let mut a = app();
    ok(&mut a, &format!("vase.make section polygon 5 round 3 {BELLY} twist 50 counter ratio golden name Two"));
    assert!(last(&a).contains("twist 50 counter ratio golden between smooth") && a.note.contains("united into one body"), "{} {}", last(&a), a.note);
    assert!(part(&a, "Two.1").sketches().0[0].contains("two spirals: 50 deg and 30.902 deg the other way (ratio golden)"), "{:?}", part(&a, "Two.1").sketches().0);
    let one = volume(&a, "Two.1");
    // the ratio follows the twist, a height takes counter_at along
    ok(&mut a, "vase.change row Two.1 twist 25");
    let k = part(&a, "Two.1").vase.clone().unwrap();
    assert!((k.other_way().unwrap()[1][1] + 25.0 / 1.618_033_988_749_895).abs() < 1e-9);
    ok(&mut a, "vase.change row Two.1 counter_at 0 0 40 20 100 5");
    ok(&mut a, "vase.change row Two.1 height 200");
    assert_eq!(part(&a, "Two.1").vase.as_ref().unwrap().other_way().unwrap(), [[0.0, 0.0], [80.0, -20.0], [200.0, -5.0]]);
    // clockwise first: the second is counter-clockwise
    ok(&mut a, "vase.change row Two.1 height 100 twist -50 counter 30.901699437494745");
    assert!((volume(&a, "Two.1") / one - 1.0).abs() < 1e-6, "{} {one}", volume(&a, "Two.1"));
    // one spiral again: the same as made without
    ok(&mut a, "vase.change row Two.1 counter off");
    ok(&mut a, &format!("vase.make section polygon 5 round 3 {BELLY} twist -50 name One"));
    assert_eq!(volume(&a, "Two.1"), volume(&a, "One.1"));
    no(&mut a, "vase.change row One.1 counter -3", "OTHER way");
    no(&mut a, "vase.change row One.1 counter 3 counter_at 0 0 100 4", "counter");
    no(&mut a, "vase.change row One.1 twist 0 counter 0", "need a twist");
    no(&mut a, "vase.change row One.1 section circle counter 20", "circle about the axis");
    no(&mut a, "vase.change row One.1 counter ratio silver", "no ratio");
    // names and defaults of the settings are written out
    ok(&mut a, "set vase.counter_ratios golden, steep=2.5");
    ok(&mut a, "vase.change row One.1 counter ratio steep");
    assert!(last(&a).contains("counter ratio 2.5"), "{}", last(&a));
    ok(&mut a, "vase.change row One.1 counter ratio");
    assert!(last(&a).contains("counter ratio golden"), "{}", last(&a));
    ok(&mut a, "set vase.counter ratio 3/2");
    ok(&mut a, &format!("vase.make section polygon 5 round 3 {BELLY} twist 50"));
    assert!(last(&a).contains("counter ratio 3/2"), "{}", last(&a));
}

#[test]
fn a_file_and_an_undo_make_the_same_vase() {
    let mut a = app();
    ok(&mut a, &format!("vase.make section lobes 3 depth 6 {BELLY} twist 60 counter 37 wall 1.6 floor 2"));
    let mut b = app();
    b.load(&a.project_text()).unwrap();
    assert_eq!(volume(&b, "Vase.1"), volume(&a, "Vase.1"));
    ok(&mut a, "vase.change row Vase.1 wall 0");
    let solid = volume(&a, "Vase.1");
    ok(&mut a, "undo");
    assert_eq!(volume(&b, "Vase.1"), volume(&a, "Vase.1"));
    // hollow all through: less than the solid one, about the skin times the wall
    assert!(volume(&a, "Vase.1") < 0.25 * solid, "{} {solid}", volume(&a, "Vase.1"));
    ok(&mut a, "measure lean row Vase.1");
    ok(&mut a, "measure radius at 50 row Vase.1");
    assert!(a.note.contains("inside"), "{}", a.note);
}

#[test]
fn two_that_do_not_unite_are_a_pair_and_say_so() {
    // just under the top the two sections nearly fall together (44.4983 and 27.5015 degrees, a lobe is 72)
    let line = format!("vase.make section lobes 5 depth 6 {BELLY} twist 44.4983 counter ratio golden");
    let mut a = app();
    ok(&mut a, &line);
    assert!(a.note.contains("NOT UNITED") && a.note.contains("PAIR"), "{}", a.note);
    let d = part(&a, "Vase.1");
    assert!(d.apart() && d.body_count() == 2 && d.sketches().0[0].contains("NOT UNITED"));
    let text = d.part.as_ref().unwrap().step_text("pair").into_owned();
    assert_eq!(text.matches("MANIFOLD_SOLID_BREP(").count(), 2);
    ok(&mut a, "measure lean row Vase.1");
    assert!(a.note.contains("two bodies"), "{}", a.note);
    ok(&mut a, "list");
    assert!(a.note.contains("TWO BODIES"), "{}", a.note);
    // a hole is not drilled into one of the two only
    let whole = volume(&a, "Vase.1");
    no(&mut a, "negative hole diameter 5 depth 12 at 20 0 0 normal 0 0 -1 of Vase.1", "two bodies in one model");
    assert_eq!(volume(&a, "Vase.1"), whole);
    ok(&mut a, "vase.change row Vase.1 twist 60 counter 37");
    assert!(!part(&a, "Vase.1").apart() && a.note.contains("united into one body"), "{}", a.note);
    ok(&mut a, "set vase.counter_refused refuse");
    no(&mut a, &line, "do not unite");
}

#[test]
fn a_lobe_parted_at_its_peak_unites() {
    // an ellipse-like outline of four arcs whose joints lie at the two peaks: each peak is one arc cut in two
    let mut a = app();
    a.script("sketch xy; poly points 30 0 arc 20 10 around 20 0 left points -20 10 arc -30 0 around -20 0 left arc -20 -10 around -20 0 left points 20 -10 arc 30 0 around 20 0 left").unwrap();
    ok(&mut a, &format!("vase.make section sketch {BELLY} twist 60 counter ratio golden"));
    assert!(a.note.contains("united into one body"), "{}", a.note);
}

fn click(a: &mut App, hit: Hit) {
    let (x, y) = spot(a, hit);
    a.press(x, y, "left");
}

fn wait(a: &mut App) -> f64 {
    let t = Instant::now();
    while a.vasing().is_some_and(|o| o.work.is_some()) {
        assert!(t.elapsed() < Duration::from_secs(300), "no answer");
        std::thread::sleep(Duration::from_millis(5));
        tick(a);
    }
    t.elapsed().as_secs_f64()
}

#[test]
fn the_panel_shows_two_spirals_at_once_and_unites_them_behind() {
    let mut a = app();
    a.builds_beside = true;
    super::panel::open(&mut a, None);
    let t = Instant::now();
    assert!(super::panel::pick(&mut a, "vase_counter", &[(String::new(), String::from("ratio golden"))]));
    println!("the first picture after {:.0} ms", t.elapsed().as_secs_f64() * 1e3);
    let o = a.vasing().unwrap();
    assert!(o.counter == Second::Ratio(String::from("golden")) && o.waits.is_some() && o.picture.is_some() && o.work.is_some());
    // another number while it is made: a new picture at once, the old work is dropped
    for (f, digits) in [(Field::Height, "120"), (Field::Counter, "2")] {
        click(&mut a, Hit::Field(f));
        digits.chars().for_each(|c| a.key(c));
        let t = Instant::now();
        a.key('\t');
        println!("another number: {:.0} ms", t.elapsed().as_secs_f64() * 1e3);
        assert!(a.vasing().unwrap().waits.is_some());
    }
    println!("the exact body after {:.1} s", wait(&mut a));
    let o = a.vasing().unwrap();
    let made = o.shown.as_ref().unwrap().clone();
    assert!(o.waits.is_none() && made.apart.is_none() && o.picture.is_some());
    // OK takes that very body
    let t = Instant::now();
    a.key('\n');
    println!("OK: {:.0} ms", t.elapsed().as_secs_f64() * 1e3);
    assert!(a.vasing().is_none() && last(&a).contains("height 120") && last(&a).contains("counter ratio 2"), "{} {}", a.note, last(&a));
    assert!(Arc::ptr_eq(part(&a, "Vase.1").read.as_ref().unwrap(), &made.read), "made a second time");
    // changed: OK before the exact body is there waits for it without holding the window
    let row = a.project.find("Vase.1").unwrap();
    super::panel::open(&mut a, Some(row));
    assert!(a.vasing().unwrap().waits.is_none(), "known already");
    super::panel::pick(&mut a, "vase_counter", &[(String::new(), String::from("angle (of its own)"))]);
    a.key('\n');
    assert!(a.vasing().is_some() && a.note.contains("as soon as"), "{}", a.note);
    wait(&mut a);
    assert!(a.vasing().is_none() && last(&a).starts_with("vase.change") && !last(&a).contains("ratio"), "{} {}", a.note, last(&a));
    // closed while it works: nothing is made
    super::panel::open(&mut a, Some(row));
    super::panel::pick(&mut a, "vase_counter", &[(String::new(), String::from("ratio 3/2"))]);
    let n = a.project.recipe().len();
    a.key('\x1b');
    assert!(a.vasing().is_none() && a.project.recipe().len() == n);
}

#[test]
fn without_a_window_the_command_makes_it() {
    let mut a = app();
    super::panel::open(&mut a, None);
    super::panel::pick(&mut a, "vase_counter", &[(String::new(), String::from("ratio 1"))]);
    assert!(a.vasing().unwrap().waits.is_some() && a.vasing().unwrap().work.is_none());
    a.key('\n');
    assert!(a.vasing().is_none() && a.note.contains("united into one body"), "{}", a.note);
}

/// a full file brings the body along: nothing is united when it is opened or asked
#[test]
fn a_full_file_keeps_the_body() {
    let mut a = app();
    ok(&mut a, &format!("vase.make section lobes 3 depth 6 {BELLY} twist 60 counter ratio 2"));
    let mut w = crate::inner::Out::default();
    crate::inner::Inner::put(&**part(&a, "Vase.1").vase.as_ref().unwrap(), &mut w);
    let k: Kept = crate::inner::Inner::take(&mut crate::inner::In::new(&w.bytes, vec![])).unwrap();
    assert_eq!(k, **part(&a, "Vase.1").vase.as_ref().unwrap());
}
