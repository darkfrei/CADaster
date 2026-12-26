// every line answers for itself; refused lines are counted, or stop a script
use super::{plain, switch, Refused};
use crate::app::App;
use crate::settings::Settings;

fn app() -> App {
    App::new(Settings::defaults())
}

#[test]
fn a_silent_command_does_not_repeat_the_answer_before_it() {
    let mut a = app();
    let said = |a: &mut App, l: &str| a.answered(|a| a.run(l)).1;
    assert!(said(&mut a, "rect from 0 0 to 10 10").contains("outline"));
    assert!(!said(&mut a, "view fit").contains("outline"));
    assert!(said(&mut a, "set model.default_height_mm 7").contains('7'));
    // the window still shows what was said last
    a.note = String::from("as it was");
    assert_eq!(a.answered(|_| ()).1, "done");
    assert_eq!(a.note, "as it was");
    assert!(said(&mut a, "set").contains("model.default_height_mm = 7"));
}

#[test]
fn unknown_words_are_unknown_commands() {
    let mut a = app();
    for part in [false, true] {
        if part {
            a.script("rect from 0 0 to 10 10; extrude height 5").unwrap();
        }
        for l in ["frobnicate", "arc from 0 0 to 1 1", "colour red", "engrave 1 2"] {
            assert!(!a.run(l) && a.note.starts_with(&format!("! unknown command: {}", l.split(' ').next().unwrap())), "{l}: {}", a.note);
        }
        assert!(!a.run("Rect from 0 0 to 1 1") && a.note.contains("written small: rect"), "{}", a.note);
    }
    let mut a = app();
    assert!(!a.run("fillet radius 1 edge 0") && a.note.contains("there is no part"), "{}", a.note);
    assert_eq!(plain("fillet", String::from("why")), "why");
}

#[test]
fn refused_lines_are_counted_or_stop_a_script() {
    let lines = "rect from 0 0 to 10 10; frobnicate; extrude height 5; fillet radius 99 edge 0; list";
    let mut a = app();
    a.script(lines).unwrap();
    assert_eq!(a.refused.len(), 2, "{:?}", a.refused);
    assert!(a.refused[0].starts_with("frobnicate -> ! unknown command"));
    assert!(a.project.find("Part.1").is_ok());
    let mut a = app();
    a.refusals = Some(Refused::Stop);
    assert!(a.script(lines).unwrap_err().contains("unknown command"));
    assert!(a.refused.len() == 1 && a.project.find("Part.1").is_err());
    // the setting says it too, when the program was not told
    let mut a = app();
    a.scripts_stop = true;
    assert!(a.script(&format!("set run.refused stop; {lines}")).is_err());
    // a file that cannot be written ends the script, as before
    let mut a = app();
    a.script("rect from 0 0 to 10 10; extrude height 5").unwrap();
    assert!(a.script("step file /no/such/folder/a.step row Part.1").is_err());
    assert!(a.refused[0].starts_with("step file /no/such/folder"));
}

#[test]
fn words_of_the_program() {
    let v = |l: &[&str]| l.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    let mut a = v(&["c", "--run-strict", "list"]);
    assert_eq!((switch(&mut a), a), (Ok(Some(Refused::Stop)), v(&["c", "--run", "list"])));
    let mut a = v(&["c", "--open", "a.cdf", "--refused", "ignore", "--run", "--refused"]);
    assert_eq!((switch(&mut a), a), (Ok(Some(Refused::Ignore)), v(&["c", "--open", "a.cdf", "--run", "--refused"])));
    let mut a = v(&["c", "--run", "list"]);
    assert_eq!(switch(&mut a), Ok(None));
    assert!(switch(&mut v(&["c", "--run", "list", "--refused", "maybe"])).is_err());
}
