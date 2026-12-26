use super::*;
use crate::app::App;
use crate::settings::Settings;

const SNAP: &str = "length.same_point.boolean_snap";
const ONE: &str = "sketch xy; poly points 0 0 10 0 10 10 0 10; extrude height 10";

fn app() -> App {
    App::new(Settings::defaults())
}

fn two(a: &mut App, gap: &str) {
    a.script(ONE).unwrap();
    a.script(&format!("sketch xy; poly points 10.{gap} 0 20.{gap} 0 20.{gap} 10 10.{gap} 10; extrude height 10")).unwrap();
}

fn part<'a>(a: &'a App, name: &str) -> &'a crate::doc::Doc {
    let n = a.project.nodes.iter().find(|n| n.name == name).unwrap();
    match &n.kind {
        Kind::Part(d) => d,
        _ => panic!("{name}"),
    }
}

#[test]
fn what_is_nearer_than_zero_is_one_place_and_what_is_farther_is_apart() {
    // gap, precision, joined
    for (gap, zero, joined) in [
        ("0000001", "0.00001", true), ("000005", "0.00001", true), ("000009", "0.00001", true), ("00002", "0.00001", false),
        ("0000001", "0.000001", true), ("000005", "0.000001", false), ("000009", "0.000001", false), ("00002", "0.000001", false),
        ("0000001", "0.0001", true), ("000005", "0.0001", true), ("00002", "0.0001", true), ("00009", "0.0001", true), ("0002", "0.0001", false),
    ] {
        let mut a = app();
        a.script(&format!("precision new {zero}")).unwrap();
        two(&mut a, gap);
        a.script("fuse row Part.1 with Part.2").unwrap();
        assert_eq!(!a.note.starts_with('!'), joined, "gap 0.{gap} at {zero}: {}", a.note);
        let d = part(&a, "Part.1");
        if joined {
            assert_eq!(d.part.as_ref().unwrap().faces, 6);
            assert_eq!(a.note.contains("taken as one"), gap != "0000001" || d.joined.places > 0, "{}", a.note);
            assert!(gap == "0000001" || d.joined.places == 4, "{:?}", d.joined);
        } else {
            assert!(a.note.contains("mm apart"), "{}", a.note);
        }
    }
}

#[test]
fn a_number_counts_for_its_script_and_for_no_other_model() {
    let mut a = app();
    a.project.begins("");
    for l in [format!("set numbers.geometry.{SNAP} 2e-7"), String::from("precision new 0.0001")] {
        a.project.run(&l).unwrap();
    }
    a.script(ONE).unwrap();
    let d = part(&a, "Part.1");
    assert_eq!((d.with.zero, d.with.value(SNAP)), (1e-4, Some(2e-7)));
    // the program was not touched
    assert!(table::changed().is_empty());
    assert_eq!(table::now().length.same_point.boolean_snap.get(), table::ZERO);
    // a file that is opened in its place begins with the starting values
    a.open_text(&format!("{}\nsketch xy\npoly points 0 0 10 0 10 10 0 10\nextrude height 10", App::FILE_HEAD)).unwrap();
    assert_eq!(part(&a, "Part.1").with, With::default());
}

#[test]
fn what_a_model_was_built_with_is_in_the_text_and_comes_back_and_undo_keeps_it() {
    let mut a = app();
    a.script("precision new 0.0001").unwrap();
    two(&mut a, "00005");
    a.script("precision 0.00001 row Part.2; fuse row Part.1 with Part.2").unwrap();
    assert!(a.note.contains("the coarser one counts here: 0.0001 mm"), "{}", a.note);
    let text = a.project_text();
    assert!(text.contains("precision new 0.0001\n") && text.contains("precision 0.00001 row \"Part.2\""), "{text}");
    assert!(text.contains("#   \"Part.1\" 0.0001 mm"), "{text}");
    let mut b = app();
    b.load(&text).unwrap();
    for p in ["Part.1", "Part.2"] {
        assert_eq!(part(&b, p).with, part(&a, p).with, "{p}");
        assert_eq!(part(&b, p).part.as_ref().unwrap().solid, part(&a, p).part.as_ref().unwrap().solid, "{p}");
    }
    // a full file: taken as it is
    let mut c = app();
    let bytes = a.full_bytes();
    let file = std::env::temp_dir().join(format!("cadaster-precision-{}.cdg", std::process::id()));
    std::fs::write(&file, bytes).unwrap();
    assert!(c.open_in_place(&file, "p.cdg"), "{}", c.note);
    let _ = std::fs::remove_file(&file);
    assert_eq!(part(&c, "Part.1").with, part(&a, "Part.1").with);
    assert_eq!(part(&c, "Part.1").meets, Some(1e-4));
    assert!(c.note.contains("Part.1 0.0001 mm"), "{}", c.note);
    // undo: the fuse, then the precision of the second one
    a.script("undo; undo").unwrap();
    assert_eq!((part(&a, "Part.1").with.zero, part(&a, "Part.2").with.zero), (1e-4, 1e-4));
}

#[test]
fn the_rule_for_two_precisions_can_be_chosen() {
    for (word, joined) in [("coarser", true), ("finer", false), ("part", false)] {
        let mut a = app();
        a.script(&format!("precision between {word}")).unwrap();
        two(&mut a, "00005");
        a.script("precision 0.0001 row Part.2; fuse row Part.1 with Part.2").unwrap();
        assert_eq!(!a.note.starts_with('!'), joined, "{word}: {}", a.note);
    }
}

#[test]
fn numbers_no_version_knows_are_left_out_and_said() {
    let mut a = app();
    a.load("set numbers.geometry.length.gone.away 1\nset numbers.geometry.length.same_point.boolean_snap 3e-7\nsketch xy\npoly points 0 0 10 0 10 10 0 10\nextrude height 10").unwrap();
    let said = brought(&a.project);
    assert!(said.contains("length.gone.away") && said.contains("1 number of its own") && said.contains("boolean_snap 3e-7"), "{said}");
    assert!(a.project_text().contains("length.gone.away"));
}

#[test]
fn wrong_lines_are_refused_with_the_way_it_is_written() {
    let mut a = app();
    a.script(ONE).unwrap();
    for l in ["precision 0.00000001 row Part.1", "precision 5 row Part.1", "precision new x", "precision between both", "precision 0.0001 row Nobody", "precision 0.0001 all"] {
        a.script(l).unwrap();
        assert!(a.note.starts_with('!'), "{l}: {}", a.note);
    }
    assert_eq!(part(&a, "Part.1").with, With::default());
    a.script("precision").unwrap();
    assert!(a.note.contains("Part.1 0.00001 mm"), "{}", a.note);
}

#[test]
fn a_step_file_states_the_precision_of_its_model() {
    let mut a = app();
    a.script("precision new 0.0001").unwrap();
    a.script(ONE).unwrap();
    let p = part(&a, "Part.1").part.as_ref().unwrap();
    let text = p.step_text("p");
    assert!(text.contains("LENGTH_MEASURE(1.E-4)") || text.contains("LENGTH_MEASURE(0.0001)"), "{}", text.lines().find(|l| l.contains("UNCERTAINTY")).unwrap_or(""));
}

#[test]
fn a_number_typed_for_a_build_is_remembered_by_its_file() {
    // (not by `set`: the numbers of the program are one for all tests of this process)
    let loose = |a: &mut App| {
        for n in ["same_point.boolean_snap", "lies_on.boolean_snap", "same_geometry.boolean_snap", "contact.boolean_band", "margin.boolean_band"] {
            a.project.with.put(&format!("length.{n}"), Some(5e-5));
        }
        a.project.with.put("samples.grid.boolean_cell", Some(1e-4));
    };
    let mut a = app();
    a.project.of_file = true;
    loose(&mut a);
    a.script("precision new 0.00002").unwrap();
    two(&mut a, "00003");
    a.script("fuse row Part.1 with Part.2").unwrap();
    assert!(!a.note.starts_with('!'), "{}", a.note);
    let text = a.project_text();
    assert_eq!(text.lines().filter(|l| l.starts_with("set numbers.geometry.")).count(), 6, "{text}");
    let mut b = app();
    b.load(&text).unwrap();
    assert_eq!(part(&b, "Part.1").part.as_ref().unwrap().faces, 6);
    assert_eq!(part(&b, "Part.1").with, part(&a, "Part.1").with);
    assert!(brought(&b.project).contains("6 numbers of its own"), "{}", brought(&b.project));
    // without its numbers it is refused, and that is not hidden
    let bare: String = text.lines().filter(|l| !l.starts_with("set numbers.")).map(|l| format!("{l}\n")).collect();
    let mut c = app();
    assert!(c.load(&bare).is_err());
    assert!(c.refused_words().contains("UNFINISHED"), "{}", c.refused_words());
}

#[test]
fn a_step_between_two_boxes_goes_or_stays() {
    for (step, faces) in [("0.000005", 6), ("0.000009", 6), ("0.000015", 10), ("0.00003", 10)] {
        let mut a = app();
        a.script(ONE).unwrap();
        a.script(&format!("sketch xy; rect from 10 {step} to 20 {}; extrude height 10; fuse row Part.1 with Part.2", 10.0 + step.parse::<f64>().unwrap())).unwrap();
        assert!(!a.note.starts_with('!'), "{step}: {}", a.note);
        assert_eq!(part(&a, "Part.1").part.as_ref().unwrap().faces, faces, "{step}");
    }
}
