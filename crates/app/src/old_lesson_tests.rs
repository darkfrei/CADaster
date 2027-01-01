use super::*;
use crate::app::App;
use crate::settings::Settings;
use std::path::PathBuf;

#[test]
fn the_version_a_lesson_was_made_for_is_read_from_its_text() {
    for (text, v, old) in [
        ("ui:pace(1)", None, true),
        ("-- ui:made_for(\"0.0.154\")\nui:pace(1)", None, true),
        ("ui:made_for(\"0.0.147\")", Some([0, 0, 147]), true),
        ("ui:made_for(\"0.0.148\")", Some([0, 0, 148]), true),
        ("ui:made_for(\"0.0.149\")", Some([0, 0, 149]), false),
        ("ui:made_for '0.0.154' -- the new one", Some([0, 0, 154]), false),
        ("ui:made_for{ \"0.1.0\" }", Some([0, 1, 0]), false),
    ] {
        let m = written_by(text).unwrap();
        assert_eq!((m.0, m.old()), (v, old), "{text}");
    }
    for text in ["ui:made_for(154)", "ui:made_for(\"0.154\")", "ui:made_for(v)"] {
        assert!(written_by(text).unwrap_err().contains("three numbers"), "{text}");
    }
    assert!(MadeBy(Some([0, 0, 147])).words().starts_with("made for 0.0.147: the old Fit"));
}

// a body, Fit, then the panel of Pull opens on a sketch and closes
const LESSON: &str = r#"
ribbon:choose { set = "direct" }
sketch:rect { from = {0, 0}, to = {64, 16} }
body:extrude { height = 20 }
ui:press("View | Viewing | Fit")
ui:wait(1)
"#;

struct Seen {
    old: bool,
    zoom: f64,
    shift: [f64; 2],
    window: (usize, usize),
    log: Vec<String>,
}

// plays the lesson without a window and says what the stage was when the script had ended
fn played(person: &mut App, name: &str, text: &str) -> Seen {
    let dir: PathBuf = std::env::temp_dir().join(format!("cadaster-oldlesson-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("lesson.cdc");
    std::fs::write(&path, text).unwrap();
    crate::show::start(person, &path).unwrap();
    let mut seen = None;
    for _ in 0..20_000 {
        let s = Seen { old: person.theatre.old_ways, zoom: person.view.zoom, shift: person.view.shift, window: person.size, log: vec![] };
        if let Some(e) = crate::show::advance(person, 1.0 / 30.0) {
            assert_eq!(e.failed, None);
            seen = Some(s);
            break;
        }
    }
    let mut seen = seen.expect("the lesson ends");
    seen.log = std::fs::read_to_string(dir.join("outputs/lesson-log.txt")).unwrap().lines().map(String::from).collect();
    let _ = std::fs::remove_dir_all(&dir);
    seen
}

fn person() -> App {
    let mut a = App::new(Settings::defaults());
    a.script("size 1600 1200").unwrap();
    a
}

// the ball round the box 64 x 16 x 20 in view.fit_part_of_window of the smaller side of the window
fn old_zoom(a: &App) -> f64 {
    a.set.n("view.fit_part_of_window") * a.set.n("view.span_mm") / (32.0f64 * 32.0 + 8.0 * 8.0 + 10.0 * 10.0).sqrt()
}

#[test]
fn a_lesson_that_says_nothing_gets_the_old_fit_and_one_that_says_its_version_the_new() {
    let mut a = person();
    let before = (a.view.zoom, a.view.shift, a.view.turn);
    let old = played(&mut a, "old", LESSON);
    assert!(old.old);
    assert!((old.zoom - old_zoom(&a)).abs() < 1e-9, "{} and {}", old.zoom, old_zoom(&a));
    assert!(old.log.iter().any(|l| l.contains("says no version it was made for") && l.contains("the old Fit")), "{:?}", old.log);

    let said = played(&mut a, "said", &format!("ui:made_for(\"0.0.147\")\n{LESSON}"));
    assert!(said.old && (said.zoom - old.zoom).abs() < 1e-12);
    assert!(said.log.iter().any(|l| l.contains("made for 0.0.147: the old Fit")), "{:?}", said.log);

    let new = played(&mut a, "new", &format!("ui:made_for(\"0.0.154\")\n{LESSON}"));
    assert!(!new.old);
    assert!(new.zoom > old.zoom * 1.3, "the new Fit shows the work larger: {} and {}", new.zoom, old.zoom);
    assert!(new.log.iter().any(|l| l.contains("made for 0.0.154: the Fit of this program")), "{:?}", new.log);

    // the person's program is as it was, and its Fit is the new one
    assert!(!a.theatre.old_ways && a.show.is_none());
    assert_eq!((a.view.zoom, a.view.shift, a.view.turn), before);
    assert_eq!(a.set.n("view.fit_part_of_window"), Settings::defaults().n("view.fit_part_of_window"));
    a.script("rect from 0 0 to 64 16; extrude height 20; view fit").unwrap();
    assert!(a.fit_shares().is_some_and(|s| (s[0].max(s[1]) - 0.8).abs() < 0.02));
}

#[test]
fn an_old_lesson_keeps_its_view_when_the_room_changes() {
    let mut a = person();
    let shut = played(&mut a, "shut", LESSON);
    // Fit, then the tree is hidden: the old view does not follow the free part of the window, the new one does
    let hide = "ui:press(\"View | Viewing | Fit\")\nui:wait(1)\nview:tree { state = \"off\" }\nui:wait(1)\n";
    let old = played(&mut a, "tree-old", &format!("{LESSON}{hide}"));
    assert_eq!((old.zoom, old.window), (shut.zoom, shut.window));
    let head = "ui:made_for(\"0.0.154\")\n";
    let shown = played(&mut a, "tree-shown", &format!("{head}{LESSON}"));
    let hidden = played(&mut a, "tree-hidden", &format!("{head}{LESSON}{hide}"));
    assert!((hidden.zoom - shown.zoom).abs() > 1e-9, "{} and {}", hidden.zoom, shown.zoom);
}

#[test]
fn a_lesson_with_a_wrong_version_is_not_played() {
    let mut a = person();
    let dir = std::env::temp_dir().join(format!("cadaster-oldlesson-{}-wrong", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("lesson.cdc");
    std::fs::write(&path, "ui:made_for(\"new\")\nui:wait(1)\n").unwrap();
    let said = crate::show::start(&mut a, &path).unwrap_err();
    assert!(said.contains("ui:made_for") && a.show.is_none(), "{said}");
    let _ = std::fs::remove_dir_all(&dir);
}
