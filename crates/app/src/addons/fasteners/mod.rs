// add-on: the fasteners library: bolts, nuts, washers, weld studs, metric threads. The first
// library of standard parts; what all libraries share is in addons/library.rs.
//   tables.rs  the files of sizes and threads, and their list windows
//   parts.rs   the parts: from a row of sizes to a body
//   ops.rs     the thread tag, the mark "standard part", the printed thread; the old words
//   ribbon.rs  buttons
// What stays in the core, because a project must open and show with the library off: the thread
// tag of a sketch and its picture, the mark `Doc::standard`, the negative bodies (command hole,
// View > Detail) and the real thread in STL files (settings stl.*).
pub mod ops;
pub mod parts;
pub mod ribbon;
mod tag;
pub mod tables;

use crate::addons::library::{Button, Extra, PartKind, PartLibrary};
use crate::addons::Addon;
use crate::doc::short;

pub(crate) static LIBRARY: PartLibrary = PartLibrary {
    name: "fasteners",
    kind: PartKind::Protected,
    color: None,
    sizes: tables::SIZES,
    series: &[],
    choices: &[],
    second: None,
    size_word: "size",
    prefix: "M",
    size_key: "size_mm",
    size_like: 8.0,
    size_text: "Size",
    items: parts::ITEMS,
    key: '<',
    title: "Standard part",
    hint: "standard parts: choose the size, then Bolt, Nut or Washer; the new part stands at the origin: place it with Move",
    buttons: &[
        Button { what: "bolt", text: "Bolt", cmd: "fasteners.bolt", tail: "" },
        Button { what: "nut", text: "Nut", cmd: "fasteners.nut", tail: "" },
        Button { what: "washer", text: "Washer", cmd: "fasteners.washer", tail: "" },
        Button { what: "countersunk", text: "Csk", cmd: "fasteners.countersunk", tail: "" },
        Button { what: "capscrew", text: "Cap scr.", cmd: "fasteners.capscrew", tail: "" },
        Button { what: "thick", text: "Thick w.", cmd: "fasteners.washer", tail: " thick" },
        Button { what: "stud", text: "Stud", cmd: "fasteners.stud", tail: "" },
    ],
    // the printed thread of the active standard part: 60 or 90 degrees
    extra: Some(Extra {
        what: "angle",
        columns: 2,
        text: |app| format!("Print thread {} deg", short(app.part_doc().thread_angle)),
        press: |app| {
            let next = if app.part_doc().thread_angle == 60.0 { 90 } else { 60 };
            let row = app.project.name_of(app.project.part);
            app.run(&format!("fasteners.threadform angle {next} row {row}"));
        },
    }),
    ok: None,
    table: "fasteners",
};

/// the lines of the right-click menu of a face
pub(crate) const TAG: &str = "Thread tag (metric, from the library)";
pub(crate) const UNTAG: &str = "Remove the thread tag";

pub(crate) static ADDON: Addon = Addon {
    name: "fasteners",
    title: "bolts, nuts, washers, studs, threads",
    about: "a library of standard parts",
    switch: ("addons.fasteners", "on", "the fasteners library (bolts, nuts, washers, studs, threads): on or off (off: no tab, button, table or settings page of it, its typed commands are refused; projects that hold them still open). Command: set addons.fasteners off"),
    settings: &[
        ("fasteners.size_mm", "8", "the thread size the panel of standard parts starts with; also the size of a command that names none"),
        ("fasteners.length_mm", "30", "the length of bolts, screws and studs it starts with"),
        ("fasteners.execution", "", "the execution of a part whose command (or button) names none: strength 8.8 coating zinc. Empty: nothing is said, the parts list shows the part without a material. A part whose norm has no such execution gets none"),
        ("windows.thread", "", ""),
        ("windows.fastener", "", ""),
    ],
    settings_page: Some("Fasteners"),
    files: &[tables::THREADS, tables::SIZES, tables::OFFER_BOLT, tables::OFFER_NUT, tables::OFFER_WASHER, tables::OFFER_THICK, tables::OFFER_COUNTERSUNK, tables::OFFER_CAPSCREW, tables::OFFER_STUD],
    // up to 0.0.47 the two tables lay in library\
    old_files: |base| ["fasteners-metric.lua", "thread-metric.lua"].iter().map(|n| (format!("library/{n}"), crate::places::addon_dir(base, "fasteners").join(n))).collect(),
    old_settings: &[("standard.size_mm", "fasteners.size_mm"), ("standard.bolt_length_mm", "fasteners.length_mm")],
    tables: tables::TABLES,
    operations: ops::OPERATIONS,
    help: ops::HELP,
    old_words: ops::OLD_WORDS,
    old_line: ops::new_form,
    old_actions: &[("new.standard", "fasteners.panel")],
    normalize: &ops::normalize,
    row_form: ops::row_form,
    library: Some(&LIBRARY),
    menu: &[TAG, UNTAG],
    register: &ribbon::register,
    place: &ribbon::place,
    rows: &ribbon::rows,
    key: ribbon::key,
    sample: &["fasteners.bolt size M8 length 30"],
    ..Addon::NONE
};
