// a text in a sketch: what the line keeps, pulling it straight and with a draft, on a face and into one
use crate::app::App;
use crate::settings::Settings;

fn app(s: &str) -> App {
    let mut a = App::new(Settings::defaults());
    a.script(s).unwrap();
    assert!(!a.note.starts_with('!'), "{}", a.note);
    a
}
fn ok(a: &mut App, l: &str) {
    assert!(a.run(l), "{l} -> {}", a.note);
}
fn no(a: &mut App, l: &str, says: &str) {
    let log = a.project.recipe().len();
    assert!(!a.run(l) && a.note.contains(says), "{l} -> {}", a.note);
    assert_eq!(a.project.recipe().len(), log);
}
fn volume(a: &App) -> f64 {
    a.part_doc().part.as_ref().unwrap().volume
}

#[test]
fn a_text_is_written_and_kept() {
    let mut a = app("sketch xy");
    ok(&mut a, "text \"Ёж; №1\" height 8 stroke 1");
    assert!(a.note.contains("by default: spacing 1.2"), "{}", a.note);
    let l = a.project.recipe().last().unwrap().clone();
    assert!(l.starts_with("text \"Ёж; №1\" at 0 0 height 8 stroke 1 spacing 1.2 as c"), "{l}");
    ok(&mut a, "extrude height 2");
    // read again it is the same, and what the letters are drawn like then does not matter
    let text = a.project.recipe().join("\n");
    let mut b = app("");
    b.open_text(&text).unwrap();
    assert_eq!(b.project.list(), a.project.list());
    // no sketch open: one begins
    let mut a = app("");
    ok(&mut a, "text \"I\"");
    ok(&mut a, "extrude height 1");
    let r: f64 = 0.625;
    assert!((volume(&a) - (20.0 * r + std::f64::consts::PI * r * r)).abs() < 1e-6, "{}", volume(&a));
    // a line break in the quotes stays one line of the file
    let mut a = app("sketch xy");
    ok(&mut a, "text \"ab\nc\"");
    let l = a.project.recipe().last().unwrap().clone();
    assert!(l.starts_with("text \"ab\\nc\" at") && !l.contains('\n'), "{l}");
    // refusals
    let mut a = app("sketch xy");
    no(&mut a, "text \"a\u{4e2d}b\"", "has no \u{4e2d}");
    no(&mut a, "text \"\"", "the text comes first");
    no(&mut a, "text \" \"", "no letter");
    no(&mut a, "text \"a\" height 0", "above 0");
    no(&mut a, "text \"a\" size 3", "size is not understood");
}

#[test]
fn a_text_is_placed() {
    let box_of = |l: &str| {
        let mut a = app("rect from -50 -50 to 50 50; extrude height 5; sketch add on 1 face top");
        ok(&mut a, l);
        ok(&mut a, "extrude height 1 add");
        let v: Vec<[f64; 3]> = a.part_doc().part.as_ref().unwrap().points.iter().filter(|p| p[2] > 5.5).copied().collect();
        let e = |k: usize| (v.iter().map(|p| p[k]).fold(f64::MAX, f64::min), v.iter().map(|p| p[k]).fold(f64::MIN, f64::max));
        [e(0), e(1)]
    };
    // H: 7.5 wide and one stroke
    let [x, _] = box_of("text \"HH\" at 5 3 stroke 1 spacing 2");
    assert!((x.0 - 5.0).abs() < 0.51 && (x.1 - 24.0).abs() < 0.51, "{x:?}");
    let [x, _] = box_of("text \"HH\" at 5 3 stroke 1 spacing 2 align center");
    assert!((x.0 + x.1 - 10.0).abs() < 1e-3, "{x:?}");
    let [x, y] = box_of("text \"HH\\nH\" at 5 3 stroke 1 spacing 2 align right angle 90");
    assert!((x.0 + 5.0).abs() < 0.51 && (x.1 - 22.0).abs() < 0.51 && y.1 < 3.01, "{x:?} {y:?}");
}

#[test]
fn letters_are_pulled_with_a_draft() {
    for word in ["Rg8", "Жю&"] {
        for angle in ["", " angle 10", " angle 30"] {
            let mut a = app("rect from -5 -8 to 45 18; extrude height 5; sketch add on 1 face top");
            let plate = volume(&a);
            ok(&mut a, &format!("text \"{word}\" at 0 0 height 10 stroke 1.5"));
            ok(&mut a, &format!("extrude height 1 add{angle}"));
            assert!(volume(&a) > plate + 5.0, "{}", volume(&a));
            let mut a = app("rect from -5 -8 to 45 18; extrude height 5; sketch cut on 1 face top");
            ok(&mut a, &format!("text \"{word}\" at 0 0 height 10 stroke 1.5"));
            ok(&mut a, &format!("extrude height 1 cut{angle}"));
            assert!(volume(&a) < plate - 5.0, "{}", volume(&a));
        }
    }
}

#[test]
fn the_panel_takes_letters_of_both_scripts() {
    let mut a = app("sketch xy");
    assert!(a.form_named("tool.text", "Text"));
    a.form_set(0, "");
    a.text("Щи «m»");
    let l = a.form_command().unwrap();
    assert_eq!(l, "text \"Щи «m»\" height 10 align left");
    let _ = a.frame();
    ok(&mut a, &l);
}
