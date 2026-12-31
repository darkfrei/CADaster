// the panel of Extrude: the five ways, what is remembered of them, the shift by its field, its handle and a face, and that the sketch stays
use super::*;
use crate::app::Mode;
use crate::settings::Settings;

fn app(cmds: &str) -> App {
    let mut a = App::new(Settings::defaults());
    a.script(&format!("size 1255 1000; {cmds}")).unwrap();
    assert!(!a.note.starts_with('!'), "{}", a.note);
    a
}

fn press(a: &mut App, what: &str) {
    let b = a.pull_boxes().into_iter().find(|b| b.4 == what).unwrap_or_else(|| panic!("no {what}"));
    a.script(&format!("click {} {}", b.0 + b.2 / 2.0, b.1 + b.3 / 2.0)).unwrap();
}

fn typed(a: &mut App, text: &str) {
    text.chars().for_each(|c| a.key(c));
}

fn last(a: &App) -> String {
    // (after a pull its new part is made the active one, by a line of its own)
    a.project.recipe().iter().rev().find(|l| !l.starts_with("activate ")).cloned().unwrap_or_default()
}

const PLATE: &str = "ui sketch.xy; rect from 0 0 to 40 30; view corner; view fit; key e";

fn field(a: &mut App, name: &str) {
    let top = a.pull_fields().into_iter().find(|f| f.0 == name).unwrap_or_else(|| panic!("no {name}")).1;
    a.script(&format!("click {} {}", a.size.0 as f64 - 110.0, a.bar_h() + 10.0 + top + 11.0)).unwrap();
    assert_eq!(a.pull_fields_all()[a.pull_field_now()].0, name);
}

#[test]
fn the_five_ways_and_what_enter_writes() {
    // by the button of the way and a typed number, and by the command: the same line, the same place
    for (way, keys, ends, line, same) in [
        ("along", "10\n", (0.0, 10.0), "make height 10", "make height 10"),
        ("against", "10\n", (-10.0, 0.0), "make height -10", "make height -10"),
        ("two", "7\t3\n", (-3.0, 7.0), "make height 7 back 3", "make height 10 shift -3"),
        ("whole", "14\n", (-7.0, 7.0), "make height 14 symmetric", "make height 14 shift -7"),
        ("each", "7\n", (-7.0, 7.0), "make height 7 each_side", "make height 14 symmetric"),
    ] {
        let mut a = app(PLATE);
        press(&mut a, way);
        assert_eq!(crate::pull_ways::WAYS[a.pull().unwrap().way()].1, way, "{}", a.note);
        a.frame();
        let (all, enter) = keys.split_at(keys.len() - 1);
        typed(&mut a, &format!("{all}\t"));
        assert_eq!(a.pull().unwrap().ends(), ends, "{way} {}", a.note);
        assert_eq!(a.pull_handles().len(), if ends.0 < 0.0 && ends.1 > 0.0 { 3 } else { 2 });
        a.frame();
        typed(&mut a, enter);
        assert_eq!(last(&a), line, "{way} {}", a.note);
        assert_eq!(a.sketch_frame().o, [0.0; 3]);
        let mut b = app("ui sketch.xy; rect from 0 0 to 40 30");
        assert!(b.run(same), "{}", b.note);
        let box_of = |a: &App| {
            let p = (0..a.project.nodes.len()).filter(|&i| !a.project.is_sketch(i)).find_map(|i| a.part_of(i)).unwrap();
            let z = |f: fn(f64, f64) -> f64, from: f64| p.points.iter().map(|q| q[2]).fold(from, f);
            (p.volume, z(f64::min, f64::MAX), z(f64::max, f64::MIN))
        };
        assert_eq!(box_of(&a), (40.0 * 30.0 * (ends.1 - ends.0), ends.0, ends.1), "{way}");
        assert_eq!(box_of(&a), box_of(&b), "{way}");
    }
    // Esc: nothing is written, the sketch is where it was
    let mut a = app(PLATE);
    press(&mut a, "each");
    typed(&mut a, "4\t");
    let n = a.project.recipe().len();
    a.key('\x1b');
    assert!(a.pull().is_none() && a.project.recipe().len() == n && a.sketch_frame().o == [0.0; 3]);
}

#[test]
fn every_way_keeps_its_own_numbers() {
    let mut a = app(PLATE);
    // in one panel: what a way had is there again, what another way had is not taken over
    typed(&mut a, "10\t");
    press(&mut a, "whole");
    let p = a.pull().unwrap();
    assert!(p.way() == 3 && p.h == 0.0, "{} {}", p.h, a.note);
    // (a number that was typed belongs to the way it was typed in)
    typed(&mut a, "14");
    press(&mut a, "two");
    typed(&mut a, "4\t9\t");
    press(&mut a, "whole");
    assert_eq!(a.pull().unwrap().h, 14.0);
    press(&mut a, "along");
    assert!(a.pull().unwrap().h == 10.0 && a.pull().unwrap().stand.plain());
    press(&mut a, "two");
    assert_eq!(a.pull().unwrap().ends(), (-9.0, 4.0));
    // the shift is on its own: it stays over all ways
    field(&mut a, "shift");
    typed(&mut a, "2.2\t");
    press(&mut a, "each");
    assert!(a.pull().unwrap().stand.shift == 2.2 && a.pull().unwrap().h == 0.0);
    typed(&mut a, "3\n");
    assert_eq!(last(&a), "make height 3 shift 2.2 each_side", "{}", a.note);

    // the panel on the same sketch begins with what it has
    a.key('e');
    let p = a.pull().unwrap();
    assert!(p.way() == 4 && p.h == 3.0 && p.stand.shift == 2.2, "{} {}", p.way(), p.h);
    a.key('\x1b');
    // on another sketch: the way of before, at 0; the other ways show what was USED with them, which so far is nothing
    a.script("ui sketch.xy; rect from 60 0 to 80 10; key e").unwrap();
    let p = a.pull().unwrap();
    assert!(p.way() == 4 && p.h == 0.0 && p.stand.shift == 0.0, "{} {}", p.way(), p.h);
    a.frame();
    press(&mut a, "two");
    assert_eq!(a.pull().unwrap().span(), 0.0);
    typed(&mut a, "7\t3\n");
    assert_eq!(last(&a), "make height 7 back 3", "{}", a.note);
    a.script("ui sketch.xy; rect from 60 0 to 80 10; key e").unwrap();
    press(&mut a, "each");
    assert_eq!(a.pull().unwrap().h, 3.0);
    press(&mut a, "along");
    assert_eq!(a.pull().unwrap().h, 0.0, "10 was never entered");
    press(&mut a, "two");
    assert_eq!(a.pull().unwrap().ends(), (0.0, 0.0), "this panel began with Two at 0");
}

#[test]
fn the_way_is_remembered_and_the_button_gives_the_last_number() {
    let mut a = app(PLATE);
    // nothing yet: dimmed, a press says so and changes nothing
    assert!(["hlast", "slast"].iter().all(|b| a.pull_last(b).is_none()));
    press(&mut a, "hlast");
    assert!(a.note.contains("no number was used") && a.pull().unwrap().h == 0.0, "{}", a.note);
    press(&mut a, "two");
    typed(&mut a, "7\t2.2\t");
    field(&mut a, "shift");
    typed(&mut a, "11.8\n");
    assert_eq!(last(&a), "make height 7 shift 11.8 back 2.2", "{}", a.note);

    a.script("ui file.new; ui sketch.xy; rect from 0 0 to 20 10; view corner; view fit; key e").unwrap();
    let p = a.pull().unwrap();
    assert!(p.way() == 2 && p.span() == 0.0 && p.stand.shift == 0.0, "{} {}", p.way(), a.note);
    for (button, v) in [("hlast", 7.0), ("blast", 2.2), ("slast", 11.8)] {
        assert_eq!(a.pull_last(button), Some(v));
        press(&mut a, button);
    }
    let p = a.pull().unwrap();
    assert_eq!((p.h, p.stand.back, p.stand.shift), (7.0, 2.2, 11.8), "{}", a.note);
    // the tip says the number
    let b = a.pull_boxes().into_iter().find(|b| b.4 == "blast").unwrap();
    a.script(&format!("move {} {}", b.0 + 5.0, b.1 + 5.0)).unwrap();
    assert_eq!(App::recall_words(a.pull_last("blast")), "last: 2.2");
    a.frame();
    a.key('\x1b');
    // against, with its minus
    a.key('e');
    press(&mut a, "against");
    typed(&mut a, "5\n");
    assert_eq!(last(&a), "make height -5", "{}", a.note);

    // the settings written and read again by another start of the program
    let dir = std::env::temp_dir().join(format!("cadaster-pull-way-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    a.set.put_checked(&dir, "pull.way", "against").unwrap();
    let mut b = App::new(Settings::load(&dir));
    std::fs::remove_dir_all(&dir).unwrap();
    b.script(&format!("size 1255 1000; {PLATE}")).unwrap();
    assert!(b.pull().unwrap().way() == 1 && b.pull().unwrap().h == 0.0, "{}", b.note);
    press(&mut b, "hlast");
    assert_eq!(b.pull().unwrap().h, -5.0, "{}", b.note);
    press(&mut b, "two");
    let p = b.pull().unwrap();
    assert_eq!((p.h, p.stand.back), (7.0, 2.2));
    // a minus typed with Along is of that one pull
    press(&mut b, "along");
    typed(&mut b, "-6\n");
    assert_eq!((last(&b).as_str(), b.set.s("pull.way")), ("make height -6", "along"), "{}", b.note);
}

#[test]
fn the_buttons_of_the_ways_have_room_for_their_words() {
    let v = way_boxes(10.0, 0.0, 230.0);
    assert!(v.iter().zip(WAYS).all(|(b, w)| b.2 >= crate::letters::wide(w.0) + 6.0), "{v:?}");
    assert!(v[4].0 + v[4].2 <= 240.0 && v.windows(2).all(|w| w[0].0 + w[0].2 < w[1].0), "{v:?}");
}

#[test]
fn a_second_height_may_be_the_only_one() {
    let mut a = app(PLATE);
    press(&mut a, "two");
    assert!(a.pull().unwrap().way() == 2 && a.pull().unwrap().span() == 0.0);
    typed(&mut a, "\t6\n");
    assert_eq!(last(&a), "make height 0 back 6", "{}", a.note);
    // a height below 0 has no meaning with two of them: refused, the numbers stay
    let mut a = app(PLATE);
    press(&mut a, "whole");
    typed(&mut a, "8\t");
    field(&mut a, "height");
    typed(&mut a, "-4\t");
    assert!(a.note.contains("whole thickness") && a.pull().unwrap().h == 8.0, "{}", a.note);
}

#[test]
fn the_shift_is_typed_dragged_and_taken_from_a_face() {
    // typed
    let mut a = app(PLATE);
    typed(&mut a, "5\t");
    field(&mut a, "shift");
    typed(&mut a, "12\t");
    assert_eq!(a.pull().unwrap().ends(), (12.0, 17.0), "{}", a.note);
    a.frame();
    // dragged by the handle on the ghost
    let tip = a.pull_handles().into_iter().find(|h| h.0 == Grab::Shift).unwrap().1.ends(&a.view, a.size).1;
    assert_eq!(a.pull_grab_at(tip[0], tip[1]), Some(Grab::Shift));
    a.script(&format!("drag {} {} {} {}", tip[0], tip[1], tip[0], tip[1] - 60.0)).unwrap();
    let s = a.pull().unwrap().stand.shift;
    assert!(s > 13.0 && a.pull().unwrap().h == 5.0, "{s} {}", a.note);
    typed(&mut a, "\n");
    assert_eq!(last(&a), format!("make height 5 shift {s}"), "{}", a.note);
    assert_eq!(a.sketch_frame().o, [0.0; 3]);

    // a click on a flat face while the field is the marked one
    // (`view fit` in an open sketch shows that sketch: the click is on the body, so all bodies are asked for)
    let mut a = app("ui sketch.xy; rect from 0 0 to 40 30; extrude height 18; ui sketch.xy; rect from 60 0 to 80 20; view corner; view fit all; key e; key 4; key tab");
    field(&mut a, "shift");
    let q = a.view.at(&[20.0, 15.0, 18.0], a.size.0, a.size.1);
    a.script(&format!("click {} {}", q[0], q[1])).unwrap();
    assert!(a.pull().is_some_and(|p| p.stand.shift == 18.0 && p.h == 4.0), "{} {:?}", a.note, a.pull().map(|p| p.stand));
    // a wall is refused, and nothing changes
    field(&mut a, "shift");
    let q = a.view.at(&[20.0, 0.0, 9.0], a.size.0, a.size.1);
    a.script(&format!("click {} {}", q[0], q[1])).unwrap();
    assert!(a.note.contains("not parallel") && a.pull().unwrap().stand.shift == 18.0, "{}", a.note);
    typed(&mut a, "\n");
    assert_eq!(last(&a), "make height 4 shift 18", "{}", a.note);
}

#[test]
fn the_second_arrow_and_both_at_once() {
    let mut a = app(PLATE);
    press(&mut a, "two");
    typed(&mut a, "10\t4\t");
    let of = |a: &App, g: Grab| a.pull_handles().into_iter().find(|h| h.0 == g).unwrap().1.ends(&a.view, a.size).1;
    let tip = of(&a, Grab::Back);
    a.script(&format!("drag {} {} {} {}", tip[0], tip[1], tip[0], tip[1] + 50.0)).unwrap();
    let p = a.pull().unwrap();
    assert!(p.stand.back > 5.0 && p.h == 10.0, "{:?} {}", p.stand, a.note);
    press(&mut a, "whole");
    typed(&mut a, "14\t");
    let whole = a.pull().unwrap().h;
    let tip = of(&a, Grab::Back);
    a.script(&format!("drag {} {} {} {}", tip[0], tip[1], tip[0], tip[1] + 50.0)).unwrap();
    let p = a.pull().unwrap();
    assert!(p.h > whole + 2.0 && p.stand.back == 0.0 && p.ends().0 == -p.h / 2.0, "{} {whole}", p.h);
    // the height of each side: the arrow is the number
    press(&mut a, "each");
    typed(&mut a, "7\t");
    let tip = of(&a, Grab::Back);
    a.script(&format!("drag {} {} {} {}", tip[0], tip[1], tip[0], tip[1] + 50.0)).unwrap();
    let q = a.pull().unwrap();
    assert!((q.h - p.h / 2.0).abs() <= 1.0 && q.ends() == (-q.h, q.h), "{} {}", q.h, p.h);
}

#[test]
fn into_a_part_and_through_to_both_sides() {
    // a sketch in the middle of a block: both sides, taken away, through everything
    let mut a = app("rect from 0 0 to 50 40; extrude height 20; ui sketch.xz; rect from 10 5 to 20 15; view corner; view fit; key e");
    a.project.selection = vec![];
    press(&mut a, "two");
    typed(&mut a, "3\t5\t");
    let part = a.pull_places();
    assert_eq!(part.len(), 1, "{}", a.note);
    press(&mut a, "through");
    let p = a.pull().unwrap();
    assert!(p.op == Op::Cut && p.span() >= 40.0 - 1e-6, "{:?} {} {}", p.ends(), p.h, a.note);
    a.frame();
    // off again: the numbers of before
    press(&mut a, "through");
    assert_eq!((a.pull().unwrap().h, a.pull().unwrap().stand.back), (3.0, 5.0));
    press(&mut a, "through");
    a.key('\n');
    assert!(last(&a).contains("cut anywhere") && last(&a).contains("back"), "{} {}", last(&a), a.note);
    let v = (0..a.project.nodes.len()).filter(|&i| !a.project.is_sketch(i)).find_map(|i| a.part_of(i)).unwrap().volume;
    assert!((v - (40000.0 - 100.0 * 40.0)).abs() < 1e-3, "{v} {}", last(&a));
    assert_eq!(a.mode, Mode::Model);
}
