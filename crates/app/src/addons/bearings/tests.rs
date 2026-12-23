// tests of the library of bearings: every row builds, sizes and volumes by hand, placing, saving,
// protection, STEP, refusals and the panel
use super::*;
use crate::app::App;
use crate::doc::Doc;
use crate::settings::Settings;
use std::f64::consts::PI;

fn app() -> App {
    let mut a = App::new(Settings::defaults());
    a.script("size 1600 900").unwrap();
    a
}
fn part<'a>(a: &'a App, name: &str) -> &'a Doc {
    match &a.project.nodes[a.project.find(name).unwrap()].kind {
        crate::project::Kind::Part(d) => d,
        _ => panic!("{name} is no part"),
    }
}
fn made(line: &str) -> Doc {
    let mut a = app();
    assert!(a.run(line), "{line}: {}", a.note);
    assert_eq!(a.project.nodes.len(), 1, "one row in the tree");
    part(&a, &a.project.nodes[0].name).clone()
}
fn log(a: &App) -> Vec<String> {
    a.project.recipe().iter().map(|s| s.to_string()).collect()
}

/// a rectangle a..b by w turned around the axis, all four corners rounded with r: by hand (Pappus)
fn ring(a: f64, b: f64, w: f64, r: f64) -> f64 {
    let (square, quarter, middle) = (r * r, PI * r * r / 4.0, 4.0 * r / (3.0 * PI));
    // what a rounding takes away: a square less a quarter of a disc
    let outer = square * (b - r / 2.0) - quarter * (b - r + middle);
    let inner = square * (a + r / 2.0) - quarter * (a + r - middle);
    PI * w * (b * b - a * a) - 2.0 * 2.0 * PI * (outer + inner)
}

#[test]
#[ignore = "slow"]
fn every_row_of_every_series_builds_a_valid_body_of_its_size() {
    let lib = crate::library::Library::defaults();
    let mut count = 0;
    for s in LIBRARY.series {
        let rows = lib.sizes_on(s.sizes);
        assert_eq!(rows.len(), 21, "series {}", s.name);
        for r in rows {
            count += 1;
            let (d, outside, w, c) = (r.n("d"), r.n("outside"), r.n("width"), r.n("corner_radius"));
            for (detail, suffix) in [("simple", "open"), ("full", "open"), ("full", "2Z"), ("full", "2RS")] {
                let at = format!("{} {detail} {suffix}", r.n("designation"));
                let line = crate::addons::written_out(&lib, &format!("bearings.ball designation {} suffix {suffix} detail {detail}", r.n("designation"))).unwrap().unwrap();
                let (balls, dw) = (crate::pairs::value(&crate::pairs::word_value(&line, "balls").unwrap()), crate::pairs::value(&crate::pairs::word_value(&line, "ball_diameter").unwrap()));
                let place = |all: &[&str], w: &str| all.iter().position(|x| *x == w).unwrap() + 1;
                let words = format!("bearings ball {0} {0} {d} {outside} {w} {c} {dw} {balls} {1} {2}", r.n("designation"), place(parts::SUFFIX, suffix), place(parts::DETAIL, detail));
                let doc = library::make(&words.split(' ').collect::<Vec<_>>(), 40.0, [0.0004, 0.005], |l, _| l.to_string()).unwrap_or_else(|e| panic!("{at}: {e}")).0;
                let p = doc.part.as_ref().unwrap();
                assert_eq!(p.solid.check(), Ok(()), "{at}");
                assert_eq!(p.edges.len(), p.solid.edges.len(), "{at}");
                assert_eq!(p.faces, p.solid.faces.len(), "{at}");
                // D x D x B, the bore d
                let far = p.points.iter().map(|q| q[0].hypot(q[1])).fold(0.0, f64::max);
                let near = p.points.iter().map(|q| q[0].hypot(q[1])).fold(f64::MAX, f64::min);
                let (lo, hi) = p.points.iter().fold((f64::MAX, f64::MIN), |(l, h), q| (l.min(q[2]), h.max(q[2])));
                for (x, want) in [(far * 2.0, outside), (near * 2.0, d), (lo, 0.0), (hi, w)] {
                    assert!((x - want).abs() < 1e-7, "{at}: {x} is not {want}");
                }
                // the size of the whole, along the axes: a chord of a circle may lie inside it
                let wide = p.points.iter().map(|q| q[0]).fold(f64::MIN, f64::max) - p.points.iter().map(|q| q[0]).fold(f64::MAX, f64::min);
                assert!((wide - outside).abs() < 0.03 + outside * 0.001, "{at}: {wide}");
                // a closed mesh whose volume comes near the exact one
                let six: f64 = p.triangles.iter().map(|t| {
                    let [a, b, c] = t.map(|k| p.points[k as usize]);
                    a[0] * (b[1] * c[2] - b[2] * c[1]) - a[1] * (b[0] * c[2] - b[2] * c[0]) + a[2] * (b[0] * c[1] - b[1] * c[0])
                }).sum();
                assert!((six / 6.0 / p.volume - 1.0).abs() < 0.02, "{at}: {} of {}", six / 6.0, p.volume);
                if detail == "simple" {
                    let hand = ring(d / 2.0, outside / 2.0, w, c);
                    assert!((p.volume / hand - 1.0).abs() < 1e-9, "{at}: {} is not {hand}", p.volume);
                    assert_eq!(doc.body_count(), 1);
                } else {
                    assert_eq!(doc.body_count(), 2 + balls as usize + if suffix == "open" { 0 } else { 2 }, "{at}");
                    assert!(p.volume < ring(d / 2.0, outside / 2.0, w, c), "{at}");
                    assert!(balls >= 6.0 || d <= 12.0, "{at}: {balls} balls");
                }
            }
        }
    }
    assert_eq!(count, 63);
}

#[test]
fn a_full_bearing_has_the_volume_of_its_rings_and_balls() {
    let doc = made("bearings.ball designation 6204 suffix 2RS");
    // d 20, D 47, B 14, r 1: balls 8.1 on a radius of 16.75, 8 of them
    let (dw, p, w, g) = (8.1f64, 16.75f64, 14.0f64, 0.52 * 8.1f64);
    let shoulder = 0.3 * dw;
    // the piece of the groove's disc over the shoulder: its area and how far its middle is from the centre
    let h = shoulder + 0.02 * dw;
    let half = (h / g).acos();
    let area = g * g * (half - half.sin() * half.cos());
    let off = 2.0 / 3.0 * (g * half.sin()).powi(3) / area;
    let (outer, inner) = (p + shoulder, p - shoulder);
    let round = |at: f64, out: bool| {
        let (s, q, m) = (1.0, PI / 4.0, 4.0 / (3.0 * PI));
        4.0 * PI * if out { s * (at - 0.5) - q * (at - 1.0 + m) } else { s * (at + 0.5) - q * (at + 1.0 - m) }
    };
    let rings = PI * w * (23.5f64.powi(2) - outer * outer) - 2.0 * PI * area * (p - 0.02 * dw + off) - round(23.5, true) + PI * w * (inner * inner - 100.0) - 2.0 * PI * area * (p + 0.02 * dw - off) - round(10.0, false);
    let balls = 8.0 * PI * dw.powi(3) / 6.0;
    let seals = 2.0 * PI * 0.05 * w * (outer * outer - inner * inner);
    let v = doc.part.as_ref().unwrap().volume;
    assert!((v / (rings + balls + seals) - 1.0).abs() < 1e-9, "{v} is not {}", rings + balls + seals);
}

#[test]
fn the_forms_of_the_command_and_what_the_log_keeps() {
    let full = "bearings.ball designation 6204 d 20 outside 47 width 14 corner_radius 1 ball_diameter 8.1 balls 8 suffix 2Z detail full from 6204 name Ball bearing 6204-2Z";
    for line in [
        "bearings.ball designation 6204 suffix 2Z",
        "bearings.ball suffix=2z",
        "bearings.ball d 20 series 62 suffix 2Z",
        "bearings.ball series 62 suffix 2Z detail full d 20",
        "bearings.ball designation 6204-2Z",
        full,
    ] {
        let mut a = app();
        assert!(a.run(line), "{line}: {}", a.note);
        assert_eq!(log(&a), [full], "{line}");
        assert_eq!(a.project.nodes[0].name, "Ball bearing 6204-2Z.1");
    }
    let mut a = app();
    a.script("set bearings.detail simple; set bearings.designation 6310; set bearings.suffix 2RS").unwrap();
    assert!(a.run("bearings.ball name Front"), "{}", a.note);
    assert!(a.note.contains("by default: ") && a.note.contains("detail simple"), "{}", a.note);
    assert!(log(&a)[0].contains(" d 50 outside 110 width 27 corner_radius 2 ") && log(&a)[0].contains("suffix 2RS detail simple from 6310 name Front"), "{}", log(&a)[0]);
    assert!(a.project.list().contains("standard: Ball bearing 6310-2RS (bearings 6310)"), "{}", a.project.list());
    // all numbers typed, the words left out: those of the settings
    assert!(a.run("bearings.ball designation 1 d 11 outside 27 width 9 corner_radius 0.5 ball_diameter 4.5 balls 7 detail full"), "{}", a.note);
    assert!(a.project.list().contains("Ball bearing 1-2RS"), "{}", a.project.list());
}

#[test]
fn what_cannot_be_is_refused_with_a_helpful_line() {
    let mut a = app();
    for (line, why) in [
        ("bearings.ball designation 6299", "series 62: 6200 to 6220"),
        ("bearings.ball designation 6299", "table bearings62"),
        ("bearings.ball designation NU204", "looks like 6204"),
        ("bearings.ball designation 6204 suffix ZZ", "suffix is open, 2Z, 2RS"),
        ("bearings.ball designation 6204-2Z suffix 2RS", "twice"),
        ("bearings.ball designation 6204 detail some", "detail is full, simple"),
        ("bearings.ball designation 6204 d 21", "do not give d"),
        ("bearings.ball d 20 series 64", "series is 60, 62, 63"),
        ("bearings.ball d 21 series 62", "no bore of 21 mm (it has 10, 12"),
        ("bearings.ball series 62", "needs the bore"),
        ("bearings.ball designation 6204 series 62", "not designation"),
        ("bearings.ball d 20", "needs the series"),
        ("bearings.ball d 20 outside 47", "designation is missing"),
        ("bearings.ball 6204", "name value pairs"),
        ("bearings.roller designation 6204", "bearings.ball"),
        ("bearings", "bearings.ball"),
        ("bearings.ball designation 1 d 30 outside 27 width 9 corner_radius 0.5 ball_diameter 4.5 balls 7", "not larger than the bore"),
        ("bearings.ball designation 1 d 11 outside 27 width 9 corner_radius 4.5 ball_diameter 4.5 balls 7", "corner radius"),
        ("bearings.ball designation 1 d 11 outside 27 width 9 corner_radius 0.5 ball_diameter 4.5 balls 70", "do not fit on the pitch circle"),
        ("bearings.ball designation 1 d 11 outside 27 width 9 corner_radius 0.5 ball_diameter 4.5 balls 7.5", "a whole number"),
        ("bearings.ball designation 1 d 11 outside 27 width 9 corner_radius 0.5 ball_diameter 9 balls 3", "do not fit between"),
        ("bearings.ball designation 1 d 11 outside 27 width 4 corner_radius 0.5 ball_diameter 4.5 balls 7", "too large for the width"),
    ] {
        assert!(!a.run(line) && a.note.starts_with('!') && a.note.contains(why), "{line}: {}", a.note);
    }
    assert!(a.project.recipe().is_empty() && a.project.nodes.is_empty());
    // a row that is switched off or gone
    a.lib.sizes.iter_mut().find(|s| s.0 == tables::DEEP_62).unwrap().1.retain(|r| r.n("d") != 20.0);
    assert!(!a.run("bearings.ball d 20 series 62") && a.note.contains("no bore of 20 mm"), "{}", a.note);
}

#[test]
fn a_project_with_bearings_opens_the_same() {
    let mut a = app();
    a.script("part name Plate; rect from 0 0 to 60 40; mark name A at 30 20; extrude height 10").unwrap();
    for l in ["bearings.ball designation 6204 suffix 2Z", "fix row \"Ball bearing 6204-2Z.1\" on Plate mark A", "bearings.ball d 10 series 60 detail simple name Small", "place dx 100 row Small", "turn row Small axis x angle 90", "instance row Small", "bearings.ball"] {
        assert!(a.run(l), "{l}: {}", a.note);
    }
    // on the mark of the sketch, with its axis along the normal: as a bolt
    let row = a.project.find("Ball bearing 6204-2Z.1").unwrap();
    let d = part(&a, "Ball bearing 6204-2Z.1");
    assert_eq!(a.project.nodes[row].shift, [30.0, 20.0, 0.0]);
    let text = a.project_text();
    let mut b = app();
    // the settings of the one who opens it do not count
    b.script("set bearings.detail simple; set bearings.suffix 2RS").unwrap();
    b.load(&text).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!((b.project.list(), log(&b)), (a.project.list(), log(&a)));
    let shape = |a: &App, n: &str| part(a, n).part.as_ref().map(|p| (p.points.clone(), p.triangles.clone(), p.volume, p.step.clone()));
    assert!(shape(&a, "Ball bearing 6204-2Z.1") == shape(&b, "Ball bearing 6204-2Z.1"));
    assert!(a.run("undo") && a.run("undo"), "{}", a.note);
    assert_eq!(part(&a, "Ball bearing 6204-2Z.1").body_count(), 12);
}

#[test]
fn a_bearing_is_protected_and_its_copy_is_not() {
    let mut a = app();
    assert!(a.run("bearings.ball designation 6204"));
    let n = log(&a).len();
    for l in ["sketch cut on 1 face top", "edit sketch 1", "mirror plane xy row \"Ball bearing 6204.1\"", "hole diameter 5 from 0 to 10"] {
        assert!(!a.run(l) && a.note.contains("is a standard part and is not changed"), "{l}: {}", a.note);
    }
    assert_eq!(log(&a).len(), n);
    assert!(a.run("copy row \"Ball bearing 6204.1\"") && a.run("instance row \"Ball bearing 6204.1\""), "{}", a.note);
    let copy = a.project.nodes.iter().filter_map(|n| if let crate::project::Kind::Part(d) = &n.kind { Some((n.name.clone(), d)) } else { None }).find(|x| x.0 != "Ball bearing 6204.1").unwrap();
    assert!(library::protected(part(&a, "Ball bearing 6204.1")) && !library::protected(copy.1));
    assert_eq!((copy.1.body_count(), copy.1.standard.clone()), (10, None));
    // the copy may change, all its bodies with it: the mirror image lies under the plane
    let (name, was) = (copy.0.clone(), copy.1.part.as_ref().unwrap().volume);
    assert!(a.run(&format!("mirror plane xy row \"{name}\"")), "{}", a.note);
    let p = part(&a, &name).part.as_ref().unwrap();
    assert!((p.volume - was).abs() < 1e-6 && p.points.iter().all(|q| q[2] < 1e-9), "{}", p.volume);
    // one of several bodies is no tool yet, and is not combined: said, not hidden
    a.script("part name Block; rect from -40 -40 to 40 40; extrude height 5").unwrap();
    let n = log(&a).len();
    for l in [String::from("cut row Block by \"Ball bearing 6204.1\""), format!("cut row \"{name}\" by Block")] {
        assert!(!a.run(&l) && a.note.contains("has 10 bodies"), "{l}: {}", a.note);
    }
    assert_eq!(log(&a).len(), n);
    // the simple one is one body and cuts its seat: 3 mm deep, one end with rounded corners
    assert!(a.run("bearings.ball designation 6204 detail simple name Seat") && !a.run("cut row Block by Seat"), "faces in one plane: {}", a.note);
    assert!(a.run("place dz -11 row Seat") && a.run("cut row Block by Seat"), "{}", a.note);
    let (left, loss) = (part(&a, "Block.1").part.as_ref().unwrap().volume, PI * 14.0 * (23.5 * 23.5 - 100.0) - ring(10.0, 23.5, 14.0, 1.0));
    assert!((left - (80.0 * 80.0 * 5.0 - PI * 3.0 * (23.5 * 23.5 - 100.0) + loss / 2.0)).abs() < 1e-6, "{left}");
}

#[test]
fn bolts_drill_every_body_of_a_copy_and_none_of_the_bearing() {
    let mut a = app();
    assert!(a.run("bearings.ball designation 6320") && a.run("copy row \"Ball bearing 6320.1\""));
    let name = a.project.nodes.last().unwrap().name.clone();
    let of = |a: &App, n: &str| part(a, n).part.as_ref().map(|p| (p.volume, p.holes)).unwrap();
    let was = of(&a, &name).0;
    // one through the outer ring, one through the inner ring (the holes are 3.4 wide)
    for (n, x) in [(1, 101), (2, 57)] {
        assert!(a.run("fasteners.bolt size M3 length 60") && a.run(&format!("place dx {x} dz -5 row \"Bolt M3x60.{n}\"")), "{}", a.note);
    }
    let (v, holes) = of(&a, &name);
    assert_eq!((holes, part(&a, &name).drill_problem.clone()), (2, None));
    assert!((was - v - 2.0 * PI * 1.7 * 1.7 * 47.0).abs() < 1e-6, "{}", was - v);
    assert_eq!(of(&a, "Ball bearing 6320.1"), (was, 0));
    // moved away the holes close again
    assert!(a.run("place dx 500 row \"Bolt M3x60.1\" \"Bolt M3x60.2\""));
    assert_eq!(of(&a, &name), (was, 0));
}

#[test]
fn a_full_bearing_goes_into_step_as_one_part_of_several_solids() {
    let mut a = app();
    a.script("part name Shaft; circle at 0 0 radius 10; extrude height 30").unwrap();
    assert!(a.run("bearings.ball designation 6204 suffix 2Z") && a.run("place dz 5 row \"Ball bearing 6204-2Z.1\""), "{}", a.note);
    let row = a.project.find("Ball bearing 6204-2Z.1").unwrap();
    let d = part(&a, "Ball bearing 6204-2Z.1");
    let text = crate::step_paint::step_text(&a.project, row, &a.lib, &a.set, "Ball bearing 6204-2Z.1").unwrap();
    let back = cadaster_kernel::read_step(text.as_bytes()).unwrap();
    assert_eq!(back.solids.len(), 2 + 8 + 2);
    let v: f64 = back.solids.iter().map(|s| s.body.volume_checked().unwrap()).sum();
    let mine = d.part.as_ref().unwrap().volume;
    assert!((v / mine - 1.0).abs() < 1e-9, "{v} {mine}");
    // every solid carries the colour of the standard parts
    assert_eq!(text.matches("STYLED_ITEM(").count(), 12);
    // the whole project: two parts, the bearing used once
    let all = crate::stepasm::write(&a.project, &a.lib, &a.set, None, "all", &crate::project::ID).unwrap();
    assert_eq!(all.matches("NEXT_ASSEMBLY_USAGE_OCCURRENCE(").count(), 2);
    assert_eq!(all.matches("MANIFOLD_SOLID_BREP(").count(), 13);
    assert_eq!(cadaster_kernel::read_step(all.as_bytes()).unwrap().solids.len(), 13);
    // the triangles of a finer mesh (STL) hold all bodies too
    let fine = d.fine(0.005).unwrap().unwrap();
    assert_eq!(fine.faces, d.part.as_ref().unwrap().faces);
}

#[test]
fn the_panel_makes_a_bearing_with_ok_and_the_tables_count_it() {
    let mut a = app();
    let press = |a: &mut App, what: &str| {
        let b = a.fast_boxes().into_iter().find(|b| b.4 == what).unwrap_or_else(|| panic!("no box {what}"));
        a.script(&format!("click {} {}", b.0 + 4.0, b.1 + 4.0)).unwrap();
    };
    assert!(a.run("ui bearings.panel"));
    assert_eq!(a.fast_size(), Some(6204.0), "{}", a.note);
    // the lines stand under each other, nothing overlaps
    let b = a.fast_boxes();
    for i in 0..b.len() {
        for j in i + 1..b.len() {
            let (p, q) = (&b[i], &b[j]);
            assert!(p.0 >= q.0 + q.2 || q.0 >= p.0 + p.2 || p.1 >= q.1 + q.3 || q.1 >= p.1 + p.3, "{} and {}", p.4, q.4);
        }
    }
    press(&mut a, "series");
    assert_eq!(a.fast_size(), Some(6304.0));
    press(&mut a, "splus");
    press(&mut a, "suffix");
    press(&mut a, "detail less");
    let _ = a.frame();
    press(&mut a, "ok");
    assert!(a.fast().is_none() && a.project.find("Ball bearing 6305-2Z.1").is_ok(), "{}", a.note);
    assert!(log(&a)[0].contains("suffix 2Z detail simple"), "{}", log(&a)[0]);
    // Enter is OK, Esc makes nothing
    assert!(a.run("ui bearings.panel"));
    a.key('\n');
    assert!(a.fast().is_none() && a.project.find("Ball bearing 6204.1").is_ok(), "{}", a.note);
    assert!(a.run("ui bearings.panel"));
    a.key('\x1b');
    assert!(a.fast().is_none());
    assert!(a.run("ui bearings.panel"));
    press(&mut a, "cancel");
    assert!(a.fast().is_none() && log(&a).len() == 2);
    // the list of the shown series; a chosen row goes into the panel
    assert!(a.run("ui bearings.panel"));
    press(&mut a, "qminus");
    press(&mut a, "size");
    assert_eq!(a.popup.as_ref().map(|p| p.kind), Some("bearings60"));
    assert_eq!(a.list_selected("bearings60").as_deref(), Some("6004"));
    assert!(a.run("table bearings63 apply row 6310"), "{}", a.note);
    assert_eq!(a.fast_size(), Some(6310.0));
    a.popup = None;
    press(&mut a, "help");
    assert!(a.pui.help.as_ref().is_some_and(|h| h.lines.iter().any(|l| l.contains("suffix"))));
    // used rows, by the row they were made from and by the numbers that were typed
    assert!(a.run("bearings.ball designation 6206 d 30 outside 62 width 16 corner_radius 1 ball_diameter 9.6 balls 9 suffix 2Z detail simple"), "{}", a.note);
    assert!(a.run("table bearings62 list"));
    assert!(a.note.lines().any(|l| l.starts_with("6204 20 47 14 1 | yes | 1 (Ball bearing 6204.1)")), "{}", a.note);
    assert!(a.note.lines().any(|l| l.starts_with("6206 30 62 16 1 | yes | 1")), "{}", a.note);
    assert!(!a.run("table bearings63 remove row 6305") && a.note.contains("used 1 time"), "{}", a.note);
    assert!(a.run("table bearings62 add designation 6221 d 105 outside 190 width 36 corner_radius 2.1") && a.run("bearings.ball designation 6221"), "{}", a.note);
}
