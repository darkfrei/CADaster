// a letter with Ctrl held is never the key of the plain letter
use crate::app::{App, Tool};
use crate::ctrl_keys::NO_REDO;
use crate::settings::Settings;

fn press(a: &mut App, name: &str) {
    if let Some(c) = a.key_pressed(name, None) {
        a.key(c);
    }
}

#[test]
fn ctrl_no_letter_starts_the_tool_of_the_plain_letter() {
    let mut a = App::new(Settings::defaults());
    a.script("size 1255 1000; ui sketch.xy; line from 0 0 to 10 0").unwrap();
    // every key of the settings and every letter, with Ctrl and with Ctrl and Shift
    let keys: Vec<String> = crate::settings::table().iter().filter(|s| s.0.starts_with("keys.")).map(|s| a.set.s(s.0).to_string()).filter(|k| !k.is_empty()).collect();
    let letters = ('A'..='Z').map(String::from);
    let all: Vec<String> = keys.into_iter().filter(|k| k.len() == 1 && k.chars().all(|c| c.is_ascii_alphabetic())).chain(letters).collect();
    assert!(all.len() > 40, "{}", all.len());
    for shift in [false, true] {
        for k in &all {
            (a.ctrl, a.shift) = (true, shift);
            a.note.clear();
            let was = (a.tool, a.mode, a.project.recipe().len(), a.snapping, a.aux_mode, a.cline.open);
            let got = a.key_pressed(k, None);
            if k.eq_ignore_ascii_case("z") && !shift {
                assert_eq!(got, Some('z'));
                continue;
            }
            assert_eq!(got, None, "Ctrl {k}");
            let redo = k.eq_ignore_ascii_case("y") || k.eq_ignore_ascii_case("z") && shift;
            assert_eq!(a.note, if redo { NO_REDO } else { "" }, "Ctrl {k}");
            assert_eq!(was, (a.tool, a.mode, a.project.recipe().len(), a.snapping, a.aux_mode, a.cline.open));
        }
    }
    // without Ctrl the same keys do what they did
    (a.ctrl, a.shift) = (false, false);
    press(&mut a, "Y");
    assert_eq!(a.tool, Tool::Hex);
    press(&mut a, "L");
    assert_eq!(a.tool, Tool::Line);
    // Ctrl+Z takes back
    a.ctrl = true;
    let n = a.sketch_doc().lines_there().count();
    press(&mut a, "Z");
    assert!(n == 1 && a.sketch_doc().lines_there().count() == 0, "{}", a.note);
    // a key that is no letter is not asked
    assert_eq!(a.key_pressed("Digit3", Some('3')), Some('3'));
}
