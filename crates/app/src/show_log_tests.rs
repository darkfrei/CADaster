// the log of a show (show_log.rs), and the hand of the mouse a lesson plays with
use super::super::{advance, start, status, stop, STEP};
use crate::app::App;
use crate::settings::Settings;
use std::path::{Path, PathBuf};

fn folder(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("cadaster-showlog-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn person(dir: &Path) -> App {
    let mut a = App::new(Settings::defaults());
    a.script("size 1800 1220; ribbon set direct").unwrap();
    a.log = Some(dir.join("run.txt"));
    a
}

// plays to its end as a window does it: the last picture stands
fn played(a: &mut App, dir: &Path, text: &str) -> Option<String> {
    let path = dir.join("tile.cdc");
    std::fs::write(&path, text).unwrap();
    start(a, &path).unwrap();
    a.show.as_mut().unwrap().live = true;
    for _ in 0..20_000 {
        if let Some(e) = advance(a, STEP) {
            return e.failed;
        }
    }
    panic!("it did not end: {}", status(a));
}

// two lines are framed by a plain drag and mirrored about a helper line
const FRAMED: &str = r#"ui:press("Modeling | New | XY")
ui:turn{ straight = true }
sketch:line { from = {10, 10}, to = {20, 10} }
sketch:line { from = {20, 10}, to = {20, 25} }
sketch:helper { at = {5, 0}, direction = {0, 1} }
ui:press("View | Viewing | Fit")
ui:key("v")
ui:drag{ from = { at = { 8.5, 8.5 } }, to = { point = { 21.5, 26.5, 0 } }, mouse = "left" }
ui:press("Modeling | Modify 2D | Mirror")
ui:click{ at = { 5, 14 } }
ui:key("esc")
"#;

#[test]
fn a_frame_of_a_lesson_takes_the_lines_whatever_key_the_person_has_set_for_frames() {
    let dir = folder("frame");
    let own: Vec<String> = ["left", "ctrl", "shift", "off"].iter().map(|f| {
        let mut a = person(&dir);
        a.set.put_quiet("mouse.frame", f);
        let failed = played(&mut a, &dir, FRAMED);
        stop(&mut a, "");
        // the person's own hand is what it was
        assert_eq!(a.set.s("mouse.frame"), *f);
        let log = std::fs::read_to_string(dir.join("outputs/tile-log.txt")).unwrap();
        assert!(failed.is_none(), "{f}: {failed:?}\n{log}");
        let drag = log.lines().find(|l| l.contains(": drag ")).unwrap_or_else(|| panic!("{log}")).to_string();
        assert!(drag.contains("a drag draws a frame") && drag.contains("the frame ends") && drag.contains("answer: picked: 2 pieces") && drag.ends_with("selected: 2 pieces"), "{f}: {drag}");
        assert!(log.contains("mirrorpiece"), "{f}: {log}");
        assert_eq!(log.contains("mouse.frame = left, not"), *f != "left", "{log}");
        assert_eq!(log.contains(&format!("mouse.frame = {f} (built in: left)")), *f != "left", "{log}");
        drag
    }).collect();
    assert!(own.windows(2).all(|w| w[0] == w[1]), "{own:?}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn every_step_has_a_line_with_the_place_the_thing_the_answer_and_the_selection() {
    let dir = folder("lines");
    let mut a = person(&dir);
    let failed = played(&mut a, &dir, &format!("{FRAMED}ui:say{{ text = \"done\", seconds = 0.2 }}\nerror(\"wrong here.\", 0)\n"));
    assert!(failed.as_ref().is_some_and(|f| f.contains("wrong here")), "{failed:?}");
    // while it stands, and when it is gone
    let said = status(&a);
    assert!(said.contains("show tile.cdc: STOPPED at step 12, line ") && said.contains("wrong here") && said.contains("the last steps:\n  step 3, ") && said.contains("  step 12, "), "{said}");
    stop(&mut a, "");
    assert!(status(&a).starts_with("no show is playing. The last one, tile.cdc: STOPPED at step 12, "), "{}", status(&a));
    let own = std::fs::read_to_string(dir.join("outputs/tile-log.txt")).unwrap();
    let run = std::fs::read_to_string(dir.join("run.txt")).unwrap();
    // the same lines in the log of the run, with the seconds before them
    for l in own.lines() {
        assert!(run.lines().any(|r| r.ends_with(l)), "{l}\n{run}");
    }
    let step = |n: usize| own.lines().find(|l| l.starts_with(&format!("show step {n}, "))).unwrap_or_else(|| panic!("no step {n}: {own}"));
    (1..=12).for_each(|n| assert!(step(n).contains(" | selected: "), "{}", step(n)));
    assert!(own.contains("window 1800 x 1220, work area ") && own.contains("ribbon set direct"), "{own}");
    assert!(step(1).contains("line 1, ") && step(1).contains("press \"Modeling | New | XY\" | left button at ") && step(1).contains(" on the button XY"), "{}", step(1));
    assert!(step(2).contains("turn { straight = true }"), "{}", step(2));
    assert!(step(3).contains("line 3, ") && step(3).contains("command sketch:line | commands: "), "{}", step(3));
    let drag = step(8);
    assert!(drag.contains("drag { from = { at = { 8.5, 8.5 } }, mouse = \"left\", to = { point = { 21.5, 26.5, 0 } } } | left button at ") && drag.contains("(sketch 8.500 8.500) on nothing"), "{drag}");
    assert!(step(10).contains("(sketch 5.000 14.000) on helper line 2") && step(10).contains("commands: mirrorpiece") && step(10).contains("answer: "), "{}", step(10));
    assert!(own.lines().last().unwrap().starts_with("show STOPPED at step 12, line "), "{own}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_refused_step_a_skipped_one_and_a_stop_by_esc_are_said() {
    let dir = folder("refused");
    let mut a = person(&dir);
    assert!(played(&mut a, &dir, "ui:tab(\"Modeling\")\nui:tab(\"Modeling\")\nui:press(\"Nonsense\")\n").is_some());
    stop(&mut a, "");
    let own = std::fs::read_to_string(dir.join("outputs/tile-log.txt")).unwrap();
    assert!(own.contains("step 2, line 2, ") && own.contains("skipped, it is so already") && own.contains("press \"Nonsense\" | REFUSED: there is no button Nonsense"), "{own}");
    // a row of the tree by its name
    assert!(played(&mut a, &dir, "ui:press(\"Modeling | New | XY\")\nui:click{ row = \"Sketch.1\" }\n").is_none());
    stop(&mut a, "");
    let own = std::fs::read_to_string(dir.join("outputs/tile-log.txt")).unwrap();
    assert!(own.contains(" on the row Sketch.1 of the tree"), "{own}");
    // Esc in the middle
    let path = dir.join("tile.cdc");
    std::fs::write(&path, "ui:wait(1)\nui:wait(50)\n").unwrap();
    start(&mut a, &path).unwrap();
    (0..90).for_each(|_| assert!(advance(&mut a, STEP).is_none()));
    assert!(status(&a).contains("PLAYING at step 2, line 2 of 2, 3.0 s"), "{}", status(&a));
    super::super::close(&mut a);
    assert!(status(&a).contains("tile.cdc: was stopped at step 2, line 2"), "{}", status(&a));
    let _ = std::fs::remove_dir_all(&dir);
}
