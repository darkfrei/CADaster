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

const WAIST: &str = "vase.make section lobes 3 depth 9 height 150 radius_at 0 32 60 46 120 28 150 34 twist 90 counter 90 between smooth";

#[test]
fn the_answer_says_where_the_two_lie_on_each_other() {
    let mut a = app();
    ok(&mut a, &format!("{WAIST} name Waist"));
    let said = "the two spirals lie on each other at z = 100: a level crease all round; none up to a twist of 60 and 60; counter_round 3 rounds it";
    assert!(a.note.contains(said), "{}", a.note);
    ok(&mut a, "vase.list");
    assert!(a.note.contains(said), "{}", a.note);
    ok(&mut a, "list");
    assert!(a.note.contains("they lie on each other at z = 100 (a level crease all round)"), "{}", a.note);
    ok(&mut a, "vase.change row Waist.1 twist 60 counter 60");
    assert!(a.note.contains("at no height inside: no level crease (none up to a twist of 60 and 60)"), "{}", a.note);
    // a ratio: both angles count
    ok(&mut a, "vase.change row Waist.1 twist 90 counter ratio 2");
    assert!(a.note.contains("at z = 133.333") && a.note.contains("none up to a twist of 80 and 40"), "{}", a.note);
    // a drawn section without equal parts
    a.script("sketch xy; circle at 6 0 radius 20").unwrap();
    ok(&mut a, "vase.make section sketch height 60 twist 90 counter 90 name Drawn");
    assert!(a.note.contains("no height inside") && a.note.contains("only after a whole turn of 360 deg") && a.note.contains("180 and 180"), "{}", a.note);
    // one spiral says nothing of it
    ok(&mut a, "vase.change row Waist.1 counter off");
    assert!(!a.note.contains("lie on each other"), "{}", a.note);
}

// the largest jump of the slope of the wall along meridians between two heights, by the triangles of the body
fn jump(d: &Doc, from: f64, to: f64) -> f64 {
    let m = d.part.as_ref().unwrap().solid.mesh(0.002);
    let radius = |angle: f64, z: f64| {
        let (s, c) = angle.sin_cos();
        m.triangles.iter().filter_map(|t| {
            let p = t.map(|i| m.points[i as usize]);
            let cut: Vec<[f64; 2]> = [(p[0], p[1]), (p[1], p[2]), (p[2], p[0])].iter().filter(|(a, b)| (a[2] - z) * (b[2] - z) < 0.0).map(|(a, b)| { let x = (z - a[2]) / (b[2] - a[2]); [0, 1].map(|i| a[i] + x * (b[i] - a[i])) }).collect();
            let [a, b] = cut[..] else { return None };
            let (u, v) = (c * a[1] - s * a[0], c * b[1] - s * b[0]);
            (u * v <= 0.0 && u != v).then(|| { let x = u / (u - v); c * (a[0] + x * (b[0] - a[0])) + s * (a[1] + x * (b[1] - a[1])) })
        }).fold(0.0, f64::max)
    };
    let n = ((to - from) / 0.5) as usize;
    (0..24).flat_map(|k| {
        let w = 0.013 + std::f64::consts::TAU * f64::from(k) / 24.0;
        let r: Vec<f64> = (0..=n).map(|i| radius(w, from + 0.5 * i as f64 + 0.0137)).collect();
        r.windows(3).map(|r| ((r[2] - 2.0 * r[1] + r[0]) / 0.5).abs()).collect::<Vec<_>>()
    }).fold(0.0, f64::max)
}

#[test]
fn counter_round_takes_the_creases_away() {
    let mut a = app();
    ok(&mut a, &format!("{WAIST} name Waist"));
    let (sharp, was) = (jump(part(&a, "Waist.1"), 97.0, 103.0), volume(&a, "Waist.1"));
    ok(&mut a, "vase.change row Waist.1 counter_round 3 all");
    assert!(last(&a).contains("counter_round 3 counter_where all") && a.note.contains("creases rounded, radius 3") && a.note.contains("at z = 100: that ring is rounded too"), "{}", a.note);
    // the list says what the answer said
    let said = a.note.split("height 150").nth(1).unwrap().to_string();
    assert!(said.contains("filled by up to 1.5"), "{said}");
    ok(&mut a, "vase.list");
    assert!(a.note.contains(said.trim_end()), "{} {said}", a.note);
    let soft = jump(part(&a, "Waist.1"), 97.0, 103.0);
    assert!(sharp > 0.3 && soft < 0.34 / 4.0, "{sharp} {soft}");
    let full = volume(&a, "Waist.1");
    assert!(full > was && full < 1.03 * was, "{full} {was}");
    // the line the part keeps makes the same vase, and other numbers keep the radius
    let line = part(&a, "Waist.1").vase.as_ref().unwrap().ask().words();
    ok(&mut a, &format!("vase.make {line} name Again"));
    assert_eq!(volume(&a, "Again.1"), full);
    ok(&mut a, "vase.change row Again.1 height 160");
    assert_eq!(part(&a, "Again.1").vase.as_ref().unwrap().blend, 3.0);
    // its rim is one smooth chain: a fillet goes round it
    ok(&mut a, "fillet radius 1 edge 5");
    // 0 brings the creases back, one spiral has none
    ok(&mut a, "vase.change row Waist.1 counter_round 0");
    assert!((volume(&a, "Waist.1") / was - 1.0).abs() < 1e-9);
    ok(&mut a, "vase.change row Waist.1 counter_round 2 all wall 2 floor 3");
    assert!(volume(&a, "Waist.1") < was / 3.0);
    ok(&mut a, "vase.change row Waist.1 counter off");
    assert_eq!(part(&a, "Waist.1").vase.as_ref().unwrap().blend, 0.0);
    no(&mut a, "vase.change row Waist.1 counter_round 3", "this vase has one");
    no(&mut a, "vase.make section star 5 inner 20 radius 30 height 60 twist 60 counter 60 counter_round 3", "without sharp corners");
    no(&mut a, "vase.make section star 5 round 3 inner 20 radius 30 height 60 twist 60 counter 60 counter_round -1", "0 or more");
}

#[test]
fn the_panel_rounds_the_creases() {
    let mut a = app();
    ok(&mut a, &format!("{WAIST} name Waist"));
    let row = a.project.find("Waist.1").unwrap();
    super::panel::open(&mut a, Some(row));
    click(&mut a, Hit::Field(Field::Blend));
    a.key('3');
    a.key('\n');
    // (a number that is new to it: the picture at once, the body with the command)
    assert!(a.vasing().is_some(), "{}", a.note);
    a.key('\n');
    assert!(a.vasing().is_none() && last(&a).ends_with("counter_round 3 counter_where rings"), "{} {}", a.note, last(&a));
    // the choice beside it: all creases
    super::panel::open(&mut a, Some(row));
    click(&mut a, Hit::Rings);
    a.key('\n');
    assert!(a.vasing().is_none() && last(&a).ends_with("counter_round 3 counter_where all"), "{} {}", a.note, last(&a));
    // changed again the field holds it; emptied, the creases come back
    super::panel::open(&mut a, Some(row));
    click(&mut a, Hit::Field(Field::Blend));
    a.key('\x08');
    a.key('\n');
    a.key('\n');
    assert!(a.vasing().is_none() && last(&a).ends_with("counter_round 0"), "{} {}", a.note, last(&a));
}

#[test]
fn counter_round_alone_takes_only_the_level_creases() {
    let mut a = app();
    ok(&mut a, &format!("{WAIST} name Waist"));
    let (was, faces) = (volume(&a, "Waist.1"), part(&a, "Waist.1").part.as_ref().unwrap().solid.faces.len());
    ok(&mut a, "vase.change row Waist.1 counter_round 3");
    assert!(last(&a).contains("counter_round 3 counter_where rings"), "{}", last(&a));
    assert!(a.note.contains("level creases rounded, radius 3") && a.note.contains("at z = 100: that ring is rounded between z 8") && a.note.contains("the upright seams stay sharp outside"), "{}", a.note);
    let band = a.note.clone();
    ok(&mut a, "vase.list");
    assert!(a.note.contains(band.split("height 150").nth(1).unwrap().split(" (by default").next().unwrap()), "{} {band}", a.note);
    // (0.015 on the true surface; the triangles lie within 0.002 mm, up to 0.016 of a slope more)
    assert!(jump(part(&a, "Waist.1"), 90.0, 110.0) < 0.035);
    let ringed = volume(&a, "Waist.1");
    assert!(ringed > was && ringed < 1.01 * was, "{ringed} {was}");
    // the short way of saying it, a band of another height, and what is not named stays
    ok(&mut a, &format!("{WAIST} counter_round 3 rings name Short"));
    assert_eq!(volume(&a, "Short.1"), ringed);
    ok(&mut a, "vase.change row Short.1 counter_band 50");
    assert!(a.note.contains("between z 75 and z 125"), "{}", a.note);
    ok(&mut a, "vase.change row Short.1 counter_round 4");
    let k = part(&a, "Short.1").vase.clone().unwrap();
    assert!(k.rings && k.band == 50.0 && k.blend == 4.0);
    ok(&mut a, "vase.change row Short.1 counter_where all counter_round 3");
    let all = volume(&a, "Short.1");
    assert!(all > ringed);
    // no ring inside: united as they are, and the answer says what would round something
    ok(&mut a, "vase.change row Waist.1 twist 60 counter 60");
    assert!(a.note.contains("no level crease that counter_round could round") && a.note.contains("counter_round 3 all rounds the upright seams"), "{}", a.note);
    ok(&mut a, &format!("{} name Plain", WAIST.replace("twist 90 counter 90", "twist 60 counter 60")));
    assert_eq!(volume(&a, "Waist.1"), volume(&a, "Plain.1"));
    assert!(part(&a, "Waist.1").part.as_ref().unwrap().solid.faces.len() < faces);
    no(&mut a, "vase.change row Waist.1 counter_round 3 seams", "not built");
    no(&mut a, "vase.change row Waist.1 counter_round 3 some", "rings");
    no(&mut a, "vase.change row Waist.1 counter_band -2", "0 or more");
}

// the faces of a part whose surface reaches just between two heights
fn faces_between(d: &Doc, from: f64, to: f64) -> Vec<usize> {
    let of = |f: &kernel::Face| if let kernel::Surface::Spline(s) = &f.surface { s.points.iter().fold([f64::MAX, f64::MIN], |m, p| [m[0].min(p[2]), m[1].max(p[2])]) } else { [0.0; 2] };
    d.part.as_ref().unwrap().solid.faces.iter().enumerate().filter(|(_, f)| { let z = of(f); z[0] > from && z[1] < to && z[1] > z[0] }).map(|x| x.0).collect()
}

#[test]
fn the_scissors_give_one_level_crease_back() {
    let mut a = app();
    ok(&mut a, &format!("{} name Two", WAIST.replace("twist 90 counter 90", "twist 180 counter 180")));
    let was = volume(&a, "Two.1");
    ok(&mut a, "vase.change row Two.1 counter_round 3");
    let both = volume(&a, "Two.1");
    let band = |a: &App| faces_between(part(a, "Two.1"), 85.0, 115.0);
    assert_eq!(band(&a).len(), 6);
    // one face of the band is enough, and the window does it with the key Delete
    let node = a.project.find("Two.1").unwrap();
    (a.picks, a.chosen.faces) = (vec![node], vec![(node, band(&a)[2] as u32)]);
    assert!(a.delete_chosen());
    assert!(last(&a).ends_with("counter_left 100") && a.note.starts_with("the rounding of the ring at z 100 taken away") && a.note.contains("the level crease at z = 100 stays"), "{} {}", last(&a), a.note);
    let one = volume(&a, "Two.1");
    assert!(was < one && one < both, "{was} {one} {both}");
    assert!(jump(part(&a, "Two.1"), 97.0, 103.0) > 0.3 && band(&a).is_empty());
    // the file and undo hold it
    let k = part(&a, "Two.1").vase.clone().unwrap();
    assert_eq!(k.left, [100.0]);
    ok(&mut a, "undo");
    assert_eq!(volume(&a, "Two.1"), both);
    let first = band(&a)[0];
    ok(&mut a, &format!("delete face {first}"));
    assert_eq!(volume(&a, "Two.1"), one);
    // the wall beside is no band
    let wall = faces_between(part(&a, "Two.1"), -1.0, 49.0);
    no(&mut a, &format!("delete face {}", wall[0]), "only the band of a rounded ring");
    // the last one: the vase without a rounding, exactly
    let low = faces_between(part(&a, "Two.1"), 30.0, 70.0);
    ok(&mut a, &format!("delete face {}", low.iter().map(|f| f.to_string()).collect::<Vec<_>>().join(" ")));
    assert!(last(&a).ends_with("counter_round 0"), "{}", last(&a));
    assert_eq!(volume(&a, "Two.1"), was);
    // said by hand: taller vases take the heights along, off lets none stay
    ok(&mut a, "vase.change row Two.1 counter_round 3 counter_left 52");
    ok(&mut a, "vase.change row Two.1 height 300");
    assert_eq!(part(&a, "Two.1").vase.as_ref().unwrap().left, [104.0]);
    ok(&mut a, "vase.change row Two.1 height 150 counter_left off");
    assert_eq!(volume(&a, "Two.1"), both);
    no(&mut a, "vase.change row Two.1 counter_left some", "heights");
}

#[test]
fn the_scissors_say_whose_the_rounding_is() {
    let mut a = app();
    ok(&mut a, &format!("{WAIST} counter_round 3 all name All"));
    no(&mut a, "delete face 3", "belongs to the vase");
    assert!(a.note.contains("counter_round 0") && a.note.contains("Crease radius"), "{}", a.note);
    // a step on the vase is deleted as ever
    ok(&mut a, "fillet radius 1 edge 1");
    let round = part(&a, "All.1").part.as_ref().unwrap().solid.faces.len() - 1;
    a.run(&format!("delete face {round}"));
    assert!(!a.note.contains("belongs to the vase"), "{}", a.note);
}

/// a line of a file of 0.0.120 says nothing of where: it stays what it was, all creases; and so does a vase whose numbers were kept then
#[test]
fn a_file_of_the_version_before_keeps_its_vase() {
    let mut a = app();
    ok(&mut a, &format!("{WAIST} counter_round 3 all name New"));
    a.project.run(&format!("{WAIST} counter_round 3 name \"Old\"")).unwrap();
    assert!(!part(&a, "Old.1").vase.as_ref().unwrap().rings);
    assert_eq!(volume(&a, "Old.1"), volume(&a, "New.1"));
    // the file itself, in both forms of a command
    let all = volume(&a, "New.1");
    for line in [format!("{WAIST} counter_round 3 name \"File.1\" exact_name"), String::from("vase:make { name = \"File.1\", section = {\"lobes\", count = 3, depth = 9}, height = 150, radius_at = {{0, 32}, {60, 46}, {120, 28}, {150, 34}}, twist = 90, counter = 90, between = \"smooth\", counter_round = 3, exact = true }")] {
        let mut b = app();
        assert_eq!(b.load(&format!("{}\n# written by CADaster 0.0.120\n{line}\n", App::FILE_HEAD)).unwrap(), 1);
        assert_eq!(volume(&b, "File.1"), all, "{line}");
        // written again and read again it is still the same
        let text = b.project_text();
        let mut c = app();
        c.load(&text).unwrap();
        assert_eq!(volume(&c, "File.1"), all, "{text}");
    }
    // its rounding is changed in size and stays one of all creases
    ok(&mut a, "vase.change row Old.1 counter_round 2");
    assert!(!part(&a, "Old.1").vase.as_ref().unwrap().rings);
}
