// chains of links along a sketch: both hinges of every link on the drawn line, the step along chords, the three kinds, what is left
// of the line in words, one link changed, undo, a file opened again
use crate::app::App;
use crate::project::{apply, Hinge};
use crate::settings::Settings;

/// a link 22 x 8, 4 thick, with two pin holes 16 apart, and its hinges; then the given lines
fn app(more: &str) -> App {
    let mut a = App::new(Settings::defaults());
    a.script("size 1200 800").unwrap();
    for line in ["part name Link", "rect from -11 -4 to 11 4", "circle at -8 0 radius 1.5", "circle at 8 0 radius 1.5", "extrude height 4"] {
        a.run(line);
        assert!(!a.note.starts_with('!'), "{line}: {}", a.note);
    }
    ok(&mut a, "hinge row Link a -8 0 0 b 8 0 0");
    for line in more.split(';').map(str::trim).filter(|l| !l.is_empty()) {
        ok(&mut a, line);
    }
    a
}

/// a second and a third link of the same step: copies with a height of their own
const THREE: &str = "copy row Link.1; rename row Link.2 to Inner; copy row Link.1; rename row Link.3 to Crank";

#[track_caller]
fn ok(a: &mut App, line: &str) -> String {
    assert!(a.run(line), "{line}: {}", a.note);
    assert!(!a.note.contains(" ! "), "{line}: {}", a.note);
    a.note.clone()
}

#[track_caller]
fn refused(a: &mut App, line: &str, words: &[&str]) {
    let before = (a.project_text(), a.project.inner());
    assert!(!a.run(line), "{line} went through: {}", a.note);
    for w in words {
        assert!(a.note.contains(w), "{line}: {w} is not in: {}", a.note);
    }
    assert_eq!((a.project_text(), a.project.inner()), before, "{line}");
}

#[track_caller]
fn opens_again(a: &App) {
    let mut b = App::new(Settings::defaults());
    b.set.put_quiet("names.number", "on_clash");
    b.load(&a.project_text()).unwrap();
    assert_eq!(b.project.list(), a.project.list(), "{}", b.note);
    assert_eq!(b.project.inner(), a.project.inner());
}

fn array(a: &App) -> usize {
    a.project.at_label("Array.1").unwrap_or_else(|| panic!("no chain:\n{}", a.project.list()))
}

/// the two hinge points of every link in space
fn hinges(a: &App) -> Vec<[[f64; 3]; 2]> {
    a.project.chain_rows(array(a)).into_iter().map(|i| {
        let h: Hinge = a.project.hinge_of(i).expect("hinges");
        let (t, s) = a.project.pose_of(i);
        [h.a, h.b].map(|p| {
            let q = apply(&t, p);
            [0, 1, 2].map(|k| q[k] + s[k])
        })
    }).collect()
}

fn far(a: [f64; 3], b: [f64; 3]) -> f64 {
    (0..3).map(|k| (a[k] - b[k]).powi(2)).sum::<f64>().sqrt()
}

/// every chord is the step and every first hinge is the second hinge of the link before
#[track_caller]
fn joined(h: &[[[f64; 3]; 2]]) {
    for (k, l) in h.iter().enumerate() {
        assert!((far(l[0], l[1]) - 16.0).abs() < 2e-3, "link {k}: {}", far(l[0], l[1]));
        if k > 0 {
            assert!(far(h[k - 1][1], l[0]) < 1e-6, "link {k} does not begin where the one before ends: {:?} {:?}", h[k - 1][1], l[0]);
        }
    }
}

#[test]
fn a_chain_on_a_straight_line() {
    let mut a = app("sketch xy; line from 0 0 to 160 0");
    let said = ok(&mut a, "array row Link chain Sketch.2 fit");
    assert!(said.contains("a chain of 10 links along Sketch.2") && said.contains("10 links fill the line exactly"), "{said}");
    let h = hinges(&a);
    assert_eq!(h.len(), 10);
    joined(&h);
    for (k, l) in h.iter().enumerate() {
        assert!(far(l[0], [16.0 * k as f64, 0.0, 0.0]) < 1e-6, "{k}: {:?}", l[0]);
    }
    assert!(a.project.recipe().last().unwrap().contains("chain \"Sketch.2\" fit start 0 reverse off over off"), "{:?}", a.project.recipe().last());
    let said = ok(&mut a, "array row Array.1 count 4");
    assert!(said.contains("the line is long enough for 4 links, 96.000 mm of it is left"), "{said}");
    joined(&hinges(&a));
    refused(&mut a, "array row Array.1 count 11", &["11 links do not fit", "10 at most"]);
    let said = ok(&mut a, "array row Array.1 fit start 5");
    assert!(said.contains("the line is 11.000 mm longer than 9 links: one more does not fit"), "{said}");
    assert!(far(hinges(&a)[0][0], [5.0, 0.0, 0.0]) < 1e-6);
    ok(&mut a, "array row Array.1 reverse on");
    assert!(far(hinges(&a)[0][0], [155.0, 0.0, 0.0]) < 1e-6, "{:?}", hinges(&a)[0]);
    opens_again(&a);
    ok(&mut a, "undo");
    assert!(far(hinges(&a)[0][0], [5.0, 0.0, 0.0]) < 1e-6);
    opens_again(&a);
}

#[test]
fn a_chain_on_an_arc_steps_along_chords() {
    let mut a = app("sketch xy; chain points 0 0 arc 0 100 around 0 50 left");
    let said = ok(&mut a, "array row Link chain Sketch.2 fit");
    let h = hinges(&a);
    // half a circle of radius 50: the chord of 16 takes 18.4 degrees
    let n = (180.0 / (2.0 * (8.0f64 / 50.0).asin().to_degrees())) as usize;
    assert_eq!(h.len(), n, "{said}");
    joined(&h);
    for l in &h {
        for p in l {
            assert!((far(*p, [0.0, 50.0, 0.0]) - 50.0).abs() < 1e-6, "{p:?}");
        }
    }
    // each link is turned with the line: by the same angle from one to the next
    let rows = a.project.chain_rows(array(&a));
    let angle = |i: usize| {
        let t = a.project.pose_of(i).0;
        t[1][0].atan2(t[0][0]).to_degrees()
    };
    let step = 2.0 * (8.0f64 / 50.0).asin().to_degrees();
    for w in rows.windows(2) {
        let turn = (angle(w[1]) - angle(w[0]) + 540.0) % 360.0 - 180.0;
        assert!((turn.abs() - step).abs() < 1e-6, "{turn} {step}");
    }
}

/// two half circles of the pitch circle of a wheel with 8 teeth for 16, 80 apart: 4 + 5 + 4 + 5 links close it
const LOOP: &str = "sketch xy; poly points 0 -20.905016 80 -20.905016 arc 80 20.905016 around 80 0 left points 0 20.905016 arc 0 -20.905016 around 0 0 left";

#[test]
fn a_closed_loop_in_all_three_kinds() {
    let mut a = app(&format!("{THREE}; {LOOP}"));
    let said = ok(&mut a, "array row Link chain Sketch.2 fit");
    assert!(said.contains("the loop closes exactly with 18 links"), "{said}");
    let h = hinges(&a);
    joined(&h);
    assert!(far(h[17][1], h[0][0]) < 2e-3);
    // clockwise: the link on top goes to the right
    let top = h.iter().find(|l| l[0][1] > 20.9 && l[1][1] > 20.9).expect("a link on top");
    assert!(top[1][0] > top[0][0], "{top:?}");

    let said = ok(&mut a, "array row Array.1 other Inner");
    assert!(said.contains("by turns with \"Inner.1\"") && said.contains("18 links"), "{said}");
    joined(&hinges(&a));
    let names = |a: &App| a.project.chain_rows(array(a)).iter().map(|&i| a.project.nodes[a.project.owner(i)].name.clone()).collect::<Vec<_>>();
    assert_eq!(names(&a)[..4], ["Link.1", "Inner.1", "Link.1", "Inner.1"]);
    opens_again(&a);

    let said = ok(&mut a, "array row Array.1 adapter Crank");
    assert!(said.contains("an odd count is needed") && said.contains("18 fit, 17 are laid") && said.contains("16.000 mm longer than 17 links"), "{said}");
    joined(&hinges(&a));
    assert_eq!(names(&a).len(), 17);
    assert_eq!(names(&a)[14..], ["Link.1", "Inner.1", "Crank.1"]);
    opens_again(&a);
    refused(&mut a, "array row Array.1 count 12", &["an odd count is needed", "12"]);

    ok(&mut a, "array row Array.1 adapter none");
    let said = ok(&mut a, "array row Array.1 count 6");
    assert!(said.contains("the loop is long enough for 6 links, 193.675 mm of it is left"), "{said}");
    refused(&mut a, "array row Array.1 count 7", &["an even count is needed"]);
    ok(&mut a, "array row Array.1 fit other none");
    assert_eq!(names(&a).iter().filter(|n| *n == "Link.1").count(), 18);
    // the other link stands by itself again
    let inner = a.project.at_label("Inner.1").unwrap();
    assert_eq!(a.project.nodes[inner].parent, None);
    opens_again(&a);
    for _ in 0..5 {
        ok(&mut a, "undo");
        joined(&hinges(&a));
        opens_again(&a);
    }
}

#[test]
fn an_even_count_on_a_loop_that_holds_an_odd_one() {
    let mut a = app(&format!("{THREE}; sketch xy; line from 0 0 to 150 0"));
    let said = ok(&mut a, "array row Link chain Sketch.2 other Inner fit");
    assert!(said.contains("an even count is needed (by turns): 9 fit, 8 are laid") && said.contains("22.000 mm longer than 8 links"), "{said}");
    let said = ok(&mut a, "array row Array.1 adapter Crank");
    assert!(said.contains("9 links") && said.contains("6.000 mm longer than 9 links"), "{said}");
}

#[test]
fn one_link_changed_and_all_follow() {
    let mut a = app("sketch xy; line from 0 0 to 80 0; array row Link chain Sketch.2 fit");
    let volume = |a: &App| a.project.chain_rows(array(a)).iter().map(|&i| a.project.placed[i].as_ref().expect("a body").volume).collect::<Vec<_>>();
    let was = volume(&a);
    ok(&mut a, "activate row Link");
    ok(&mut a, "sketch cut on 1 face top");
    ok(&mut a, "circle at 0 0 radius 2");
    a.run("extrude height 1 cut");
    let now = volume(&a);
    assert_eq!(now.len(), 5);
    assert!(now.iter().all(|v| (*v - now[0]).abs() < 1e-9 && *v < was[0] - 1.0), "{now:?} {was:?}");
    joined(&hinges(&a));
    // the line is changed: the chain follows
    ok(&mut a, "place row Sketch.2 dy 10");
    assert!((hinges(&a)[0][0][1] - 10.0).abs() < 1e-9, "{:?}", hinges(&a)[0]);
    opens_again(&a);
}

#[test]
fn what_a_chain_refuses() {
    let mut a = app(&format!("{THREE}; sketch xy; line from 0 0 to 80 0"));
    ok(&mut a, "hinge row Inner a -8 0 0 b 9 0 0");
    refused(&mut a, "array row Link chain Sketch.2 other Inner fit", &["one step", "16 mm apart", "Inner", "17 mm"]);
    ok(&mut a, "hinge row Inner off");
    refused(&mut a, "array row Link chain Sketch.2 other Inner fit", &["Inner.1 has no hinges"]);
    refused(&mut a, "array row Link chain Sketch.2 other Link fit", &["named twice"]);
    refused(&mut a, "array row Link chain Sketch.2 adapter Crank fit", &["say other"]);
    refused(&mut a, "array row Link chain Sketch.2", &["count <n> or fit"]);
    refused(&mut a, "array row Link chain Sketch.2 count 6", &["5 at most"]);
    refused(&mut a, "hinge row Link a 0 0 0 b 0 0 5 axis 0 0 1", &["one line"]);
    ok(&mut a, "array row Link chain Sketch.2 fit");
    refused(&mut a, "array row Array.1 skip 2", &["no gaps"]);
    refused(&mut a, "place row Link dx 5", &["a link of the chain Array.1"]);
    refused(&mut a, "delete row Sketch.2", &["Array.1"]);
    ok(&mut a, "array row Array.1 apart");
    assert!(a.project.at_label("Array.1").is_none());
    assert_eq!(a.project.nodes.iter().filter(|n| n.hinge.is_some() && n.name != "Inner.1" && n.name != "Crank.1").count(), 5);
    opens_again(&a);
}

#[test]
fn hinges_go_with_an_instance_and_a_copy() {
    let mut a = app("instance row Link");
    ok(&mut a, "hinge row Link.1.1 a -8 0 1 b 8 0 1");
    let link = a.project.at_label("Link.1").unwrap();
    assert_eq!(a.project.hinge_of(link).map(|h| h.a), Some([-8.0, 0.0, 1.0]));
    ok(&mut a, "own row Link.1.1");
    let own = a.project.at_label("Link.2").unwrap();
    assert_eq!(a.project.hinge_of(own).map(|h| h.b), Some([8.0, 0.0, 1.0]));
    opens_again(&a);
}

#[test]
fn the_chain_in_the_words_of_a_code() {
    for line in [
        "hinge row \"Link\" a -8 0 0 b 8 0 0 axis 0 0 1",
        "hinge row \"Link\" off",
        "array row \"Link\" chain \"Sketch.2\" other \"Inner\" adapter \"Crank\" fit start 0 reverse off over off",
        "array row \"Array.1\" count 4 other off",
    ] {
        let lua = crate::verbs::command_of(line).unwrap_or_else(|| panic!("{line}")).to_string();
        let p = crate::luaml::read_commands(&lua).unwrap();
        let crate::luaml::Piece::Command(c) = &p[0] else { panic!("{lua}") };
        let back = crate::verbs::to_lines(c).unwrap_or_else(|f| panic!("{lua}: {f}"));
        let mut a = app(&format!("{THREE}; sketch xy; line from 0 0 to 160 0"));
        let mut b = app(&format!("{THREE}; sketch xy; line from 0 0 to 160 0"));
        if line.contains("Array.1") {
            ok(&mut a, "array row Link chain Sketch.2 other Inner fit");
            ok(&mut b, "array row Link chain Sketch.2 other Inner fit");
        }
        ok(&mut a, line);
        ok(&mut b, &back[0]);
        assert_eq!(a.project.inner(), b.project.inner(), "{lua} -> {back:?}");
    }
}

#[test]
fn a_chain_by_the_panel() {
    let mut a = app("sketch xy; line from 0 0 to 160 0");
    assert!(a.form_named(crate::forms::chain_panel::TOOL, "Lay"), "{}", a.note);
    a.form_set(0, "Link");
    a.form_set(1, "Sketch.2");
    let cmd = a.form_command().unwrap();
    assert_eq!(cmd, "array row \"Link\" chain \"Sketch.2\"");
    assert_eq!(a.project.chain_would(&format!("{cmd} fit")).unwrap().links.len(), 10);
    a.key('\n');
    assert!(a.project.at_label("Array.1").is_some(), "{}", a.note);
    joined(&hinges(&a));
}
