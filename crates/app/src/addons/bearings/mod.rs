// add-on: the library of rolling bearings. Type -> norm -> series -> size: the type is a command
// (bearings.ball: deep groove ball bearings, single row, ISO 15 / DIN 625-1), a series is a file of
// sizes. What all libraries of standard parts share is in addons/library.rs.
//   deep-groove-60.lua, -62, -63   the sizes: designation, d, D, B, corner radius
//   tables.rs  the files and their list windows
//   parts.rs   the parts: from a row of sizes to rings, balls and shields
//   ribbon.rs  buttons
// Why it is not only data (data.rs): a bearing has several bodies, its sizes lie in several tables
// and the number of balls follows from a rule.
pub mod parts;
pub mod ribbon;
pub mod tables;

use crate::addons::library::{self, Button, Choice, PartKind, PartLibrary, Series};
use crate::addons::Addon;
use crate::pairs::{Ctx, Norm};

pub(crate) static LIBRARY: PartLibrary = PartLibrary {
    name: "bearings",
    kind: PartKind::Protected,
    color: None,
    sizes: tables::DEEP_60,
    series: &[
        Series { name: "60", sizes: tables::DEEP_60, table: "bearings60" },
        Series { name: "62", sizes: tables::DEEP_62, table: "bearings62" },
        Series { name: "63", sizes: tables::DEEP_63, table: "bearings63" },
    ],
    choices: &[
        Choice { name: "suffix", label: "Suffix", words: parts::SUFFIX, boxes: ["suffix less", "suffix", "suffix more"] },
        Choice { name: "detail", label: "Detail", words: parts::DETAIL, boxes: ["detail less", "detail", "detail more"] },
    ],
    second: Some(parts::second),
    size_word: "designation",
    prefix: "",
    size_key: "designation",
    size_like: 6204.0,
    size_text: "Size",
    items: parts::ITEMS,
    key: '\u{e042}',
    title: "Ball bearing",
    hint: "bearings: choose series, size, suffix and detail, then OK; the new bearing lies on z = 0 at the origin: place it with Move",
    buttons: &[],
    extra: None,
    ok: Some(Button { what: "ok", text: "OK", cmd: "bearings.ball", tail: "" }),
    table: "bearings62",
};

const OPERATIONS: &str = "\
bearings.ball  a deep groove ball bearing:  bearings.ball designation 6204 suffix 2Z   or   bearings.ball d 20 series 62
What is left out is taken from the settings; the sizes: table bearings60, table bearings62, table bearings63.";

const HELP: &str = "\
# bearings
bearings.ball [designation 6204] [suffix open|2Z|2RS] [detail full|simple] [name <text>]   a deep groove ball bearing, single row (ISO 15 / DIN 625-1), series 60, 62, 63, bore 10 to 100 mm. It lies on z = 0, its axis is +Z through the origin (0 to the width B)
bearings.ball d 20 series 62 [suffix ...] [detail ...] [name <text>]   the same bearing by bore and series
suffix: 2Z = shields, 2RS = seals: only a flat ring on both sides and the name. detail: full = rings and balls, simple = one ring d, D, B with rounded corners, for big assemblies. Both words are written into the project line; left out they come from the settings bearings.suffix and bearings.detail.
Only d, D, B and the corner radius are from the standard. The inside is a likeness: ball diameter 0.3 (D - d), balls on the circle (D + d) / 2, grooves of 0.52 ball diameters, no cage.
A bearing is ONE row and one part of several bodies. It is protected like a bolt (see topic standard) and cuts no hole. Put it on a mark of a sketch: fix row \"Ball bearing 6204.1\" on Plate mark A
";

fn normalize(word: &str, args: &[String], _: &Ctx) -> Result<Norm, String> {
    library::normalize(&LIBRARY, word, args).unwrap_or_else(|| Err(format!("{word}: the operations of the add-on bearings:\n{OPERATIONS}")))
}

pub(crate) static ADDON: Addon = Addon {
    name: "bearings",
    title: "rolling bearings",
    about: "a library of standard parts: deep groove ball bearings",
    switch: ("addons.bearings", "on", "the library of rolling bearings: on or off (off: no button, table or settings page of it, its typed commands are refused; projects that hold them still open). Command: set addons.bearings off"),
    settings: &[
        ("bearings.designation", "6204", "the bearing the panel starts with; also that of a command that names none"),
        ("bearings.suffix", "open", "open, 2Z (shields) or 2RS (seals): the execution when a command names none"),
        ("bearings.detail", "full", "full: rings and balls; simple: one ring d, D, B, for big assemblies. It counts for new bearings: the word is written into the project line, a bearing that is there stays as it is"),
        ("bearings.execution", "", "the execution of a bearing whose command names none: material stainless. Empty: nothing is said"),
        ("windows.bearings60", "", ""),
        ("windows.bearings62", "", ""),
        ("windows.bearings63", "", ""),
    ],
    settings_page: Some("Bearings"),
    files: &[tables::DEEP_60, tables::DEEP_62, tables::DEEP_63, tables::OFFERS],
    tables: tables::TABLES,
    operations: OPERATIONS,
    help: HELP,
    normalize: &normalize,
    library: Some(&LIBRARY),
    register: &ribbon::register,
    place: &ribbon::place,
    rows: &ribbon::rows,
    sample: &["bearings.ball designation 6204"],
    ..Addon::NONE
};

#[cfg(test)]
mod tests;
