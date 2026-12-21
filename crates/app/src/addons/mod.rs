// add-ons: everything that is not the core of the program (sketch, bodies, tree, files)
// lives in a folder of its own here, one folder per add-on. The core may call an add-on;
// an add-on uses the kernel and the plain types of the core, never the window.
//
//   sheet/    sheet metal: flanges on single sides of a plate (more of the sheet code still
//             lies in doc.rs, model.rs and the panels and will move here step by step)
//
// Text commands of an add-on carry its name: `sheet.plate`, `sheet.box`. The core knows only
// this one hook: a word with a dot (or the bare name of an add-on, or an old word that moved
// into one) goes to `normalize`, which hands it to the add-on. A new add-on adds one line to
// each of the three functions below and a file ops.rs of its own.
pub mod sheet;

use crate::pairs::{Ctx, Norm};

/// the names of the add-ons
const ADDONS: &[&str] = &["sheet"];

/// the bare name of an add-on: it does nothing and says what the add-on can do
pub(crate) fn is_addon(word: &str) -> bool {
    ADDONS.contains(&word)
}

/// an old core word that is an operation of an add-on now: the new name
pub(crate) fn moved(word: &str) -> Option<&'static str> {
    sheet::ops::moved(word)
}

/// reads `<addon>.<operation>` (or the bare add-on name, or an old word); the operations of
/// the add-on that run through the core come back as the text the core reads
pub(crate) fn normalize(word: &str, args: &[String], c: &Ctx) -> Result<Norm, String> {
    let addon = word.split('.').next().unwrap_or("");
    match addon {
        "sheet" => sheet::ops::normalize(word, args, c),
        _ if moved(word).is_some() => sheet::ops::normalize(word, args, c),
        _ => Err(format!("{word}: there is no add-on {addon}. Add-ons: {}", ADDONS.join(", "))),
    }
}
