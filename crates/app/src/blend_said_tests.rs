//! The line under the panel Chamfer: a number that waits is not in the preview, and Enter takes it.
use crate::app::App;
use crate::settings::Settings;

#[test]
fn no_preview_does_not_stand_where_enter_will_succeed() {
    let mut a = App::new(Settings::defaults());
    a.script("size 1600 1000; rect from 0 0 to 20 20; extrude height 5").unwrap();
    a.chamfer_open(None);
    let edge = a.rounding().unwrap().rows[0].id;
    a.set_ticked(vec![edge]);
    a.rounding_mut().unwrap().typed = String::from("50");
    a.blend_preview();
    assert_eq!(a.blend_said(), "no preview: the size is too large");
    // Enter would refuse too, with the same line
    a.script("key enter").unwrap();
    assert!(a.rounding().is_some() && a.note.starts_with('!'), "{}", a.note);
    // a smaller number is typed and waits: the preview is still the old one, Enter takes the typed one and makes it
    a.script("key 1").unwrap();
    assert_eq!(a.blend_said(), "1 typed: Enter takes it");
    a.script("key enter").unwrap();
    assert!(a.rounding().is_none() && !a.note.starts_with('!'), "{}", a.note);
}
