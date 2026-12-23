// add-on: standard structural profiles (beams, channels, angles, tubes, bars) as bars of any
// length. A bar is STOCK: an ordinary part that is sawn, drilled and cut, with a colour
// (colors.stock_part) and a picture of its own in the tree.
//   data\        the built-in library: the tree, the rules that draw the sections, the sizes
//   tree.rs      reads it, and the folders addons\profiles-<name>\ of makers and of the person
//   section.rs   area, centroid and box of a drawn section
//   bar.rs       the command profiles.bar and the mark a bar keeps
//   switches.rs  what is on: types, norms, sizes, materials (profiles.switch)
//   lists.rs     profiles.list, the table of sizes, the cut list
//   panel.rs     the panel
pub(crate) mod bar;
pub(crate) mod lists;
pub(crate) mod panel;
pub(crate) mod section;
pub(crate) mod switches;
pub(crate) mod tree;

use super::library::PartKind;
use super::{Addon, Place};
use crate::app::App;
use crate::pairs::{Ctx, Norm};
use crate::ribbon::{Action, Entry, Registry, Size};

const KEY: char = '\u{e060}';

const OPERATIONS: &str = "\
profiles.bar      a bar of a standard profile:  profiles.bar size \"IPE 200\" length 1500
profiles.list     the norms, or the sizes of one:  profiles.list norm \"EN 10365 IPE\"
profiles.switch   a type, norm, size or material on or off:  profiles.switch size \"UPN 100\" material A2 on
profiles.cutlist  the bars of the project: size, material, length, count, mass:  profiles.cutlist
What is left out is taken from the settings; the sizes of a norm: table profiles.";

const HELP: &str = "\
# profiles
profiles.bar [type <t>] [norm <n>] size \"IPE 200\" [length 1500] [material S235] [origin centroid|box_corner|box_centre] [name <text>]   a bar of a standard profile, standing on z = 0 along +Z. The size is enough when only one norm has it; else the answer names the norms. Material left out: that of the norm; length and origin: the settings. Place it with place and turn.
profiles.list [type <t>] [norm <n>]   the norms with their types; with norm: its sizes, their numbers in mm, kg/m, the materials and what is switched off
profiles.switch [type <t>] [norm <n>] [size <s>] [material <m>] on|off   switches the material when one is named, else the size, the norm, the type. What is off is not offered and its command is refused (bars that are there stay). Only the material of the norm is on at first: profiles.switch size \"L 50x50x5\" material A2 on. A material alone: for all profiles
profiles.cutlist   all bars of the project (instances too), equal ones together: size, norm, material, length, count, metres, kg. The length is that of the box of the piece along the axis of the bar as it is now (table cutlist open: as a table)
A bar is STOCK, not protected: cut it, drill it, saw it like any part. It stays in the cut list with the length it has then; so does a copy.
Profiles of a maker or of your own: a folder addons\\profiles-<name> beside the program (the sample to copy: examples\\profiles-sample).
";

pub(crate) static ADDON: Addon = Addon {
    name: "profiles",
    title: "structural profiles",
    about: "beams, channels, angles, tubes and bars by their norm, and the cut list",
    switch: ("addons.profiles", "on", "the library of structural profiles: on or off (off: no button, table or settings page of it, its typed commands are refused; projects that hold its bars still open). Command: set addons.profiles off"),
    settings: &[
        ("profiles.norm", "beam/EN 10365 IPE", "the norm the panel starts with (type/norm); also that of a command that names no size"),
        ("profiles.size", "IPE 200", "the size it starts with"),
        ("profiles.length_mm", "1000", "the length it starts with; also that of a command without a length"),
        ("profiles.origin", "centroid", "where the origin of a new bar lies in its section: centroid, box_corner or box_centre (of the box around the section)"),
        (switches::OFF, "", "what is switched off: paths type, type/norm, type/norm/size with ; between them; with @material behind a path: that material of it. Easier: the command profiles.switch"),
        (switches::ON, "", "what is switched on against the library: materials other than that of the norm (angle/EN 10056-1 equal@1.4301), series a library starts switched off"),
        ("windows.profile_type", "", ""),
        ("windows.profile_norm", "", ""),
        ("windows.profile_size", "", ""),
        ("windows.profile_material", "", ""),
        ("windows.profile_origin", "", ""),
        ("windows.cutlist", "", ""),
    ],
    settings_page: Some("Profiles"),
    tables: lists::TABLES,
    operations: OPERATIONS,
    help: HELP,
    help_words: |cmd| (cmd == "profiles.cutlist").then_some("none"),
    normalize: &normalize,
    form: |cmd| (cmd == bar::FORM.cmd).then_some(&bar::FORM),
    written: bar::written_out,
    interface,
    pick: panel::pick,
    parts: Some(PartKind::Stock),
    register: &|r: &mut Registry| {
        r.add(Action::new("profiles.panel", "Profiles", "std.profile", KEY, "a bar of a standard profile: beam, channel, angle, tube, flat, square or round bar, by norm and size, in the length you type").lit(|a: &App| a.bars.is_some()));
        r.place("Structure", "New", "profiles.panel");
    },
    place: &|set| match set {
        "direct" => Place { tab: "Applications", after: &[] },
        _ => Place { tab: "Structure", after: &[] },
    },
    rows: &rows,
    key: |app, c| {
        if c == KEY {
            panel::toggle(app);
        }
        c == KEY
    },
    close: |app| app.bars = None,
    sample: &["profiles.bar size \"UPN 100\" length 300"],
    ..Addon::NONE
};

fn rows(set: &str) -> Vec<Entry> {
    if set != "direct" {
        return crate::ribbon::registry().addon_entries("profiles");
    }
    use crate::ribbon_direct::{run, ui_as};
    let (mut v, tab, group) = (vec![], "Applications", "Profiles");
    ui_as(&mut v, tab, group, "profiles.panel", "Profiles", Size::Large);
    run(&mut v, tab, group, "Cut list", "std.size_table", "all bars of the project: size, material, length, count and mass (command table cutlist, or profiles.cutlist as text)", "table cutlist open", Size::Row);
    v
}

fn normalize(word: &str, args: &[String], _: &Ctx) -> Result<Norm, String> {
    match word {
        "profiles.bar" => bar::normalize(args),
        // the other words change no project: `interface` takes them before a line comes here
        "profiles.list" => crate::pairs::parse(&lists::FORM, args).and_then(|_| Err(String::from("profiles.list is no step of a project"))),
        "profiles.switch" => crate::pairs::parse(&switches::FORM, args).and_then(|_| Err(String::from("profiles.switch is no step of a project"))),
        "profiles" => Err(format!("profiles alone does nothing: name the operation.\n{OPERATIONS}")),
        _ => Err(format!("{word} is not an operation of the profiles add-on. The operations:\n{OPERATIONS}")),
    }
}

/// the commands that change no part: not logged, not undone
fn interface(app: &mut App, word: &str, rest: &str) -> Option<bool> {
    let args = crate::pairs::tokens(rest);
    let done = match word {
        "profiles.list" => lists::list(app, &args),
        "profiles.switch" => switches::command(app, &args),
        "profiles.cutlist" if args.is_empty() => Ok(lists::cutlist(app)),
        "profiles.cutlist" => Err(String::from("profiles.cutlist takes no words")),
        _ => return None,
    };
    let ok = done.is_ok();
    app.note = done.unwrap_or_else(|e| format!("! {e}"));
    Some(ok)
}

#[cfg(test)]
mod tests;
