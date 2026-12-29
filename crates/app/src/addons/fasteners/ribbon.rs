// the buttons of the fasteners library: in the set default one button (tab Structure, group
// New, where it always stood), in the set direct a tab of its own after Sheet Metal.
use super::{TAG, UNTAG};
use crate::addons::Place;
use crate::app::App;
use crate::ribbon::{Action, Entry, Registry};

pub(crate) fn register(r: &mut Registry) {
    r.add(
        Action::new("fasteners.panel", "Standard", "tree.part_standard", '<', "standard parts from the library: bolt, nut, washer by thread size; a bolt cuts its hole into the other parts where it stands")
            .lit(|a: &App| a.fast().as_ref().is_some_and(|f| f.lib.name == "fasteners")),
    );
    // only the set direct places these two; the right-click menu of a round face has them too
    r.add(Action::new("fasteners.tag", "Thread tag", "std.threadform.a", '\u{e040}', "the selected cylinder or hole gets the metric thread that fits its diameter (a note: the body stays smooth)").usable(round_face));
    r.add(Action::new("fasteners.untag", "Remove tag", "std.threadform.c", '\u{e041}', "takes the thread tag off the selected cylinder or hole").usable(round_face));
    crate::forms_core::register_of(r, "fasteners");
    r.place("Structure", "New", "fasteners.panel");
}

fn round_face(a: &App) -> Result<(), &'static str> {
    a.face.is_some_and(|f| a.thread_at(f.0, f.1).is_some()).then_some(()).ok_or("click a cylinder or a hole of a part first")
}

pub(crate) fn key(app: &mut App, c: char) -> bool {
    match c {
        '\u{e040}' | '\u{e041}' => {
            match round_face(app) {
                Ok(()) => app.thread_tag(c == '\u{e040}'),
                Err(e) => app.note = format!("! {e}"),
            }
            true
        }
        _ => false,
    }
}

/// the lines of the right-click menu for the round face of a part; `tagged`: it has a tag
pub(crate) fn menu_line(tagged: bool) -> String {
    String::from(if tagged { UNTAG } else { TAG })
}

pub(crate) fn place(set: &str) -> Place {
    match set {
        "direct" => Place { tab: "Fasteners", after: &["Sheet Metal", "File"] },
        // the button stands in a group of the core
        _ => Place { tab: "Structure", after: &[] },
    }
}

pub(crate) fn rows(set: &str) -> Vec<Entry> {
    match set {
        "direct" => direct(),
        _ => crate::ribbon::registry().addon_entries("fasteners"),
    }
}

/// the tab Fasteners of the set direct
fn direct() -> Vec<Entry> {
    use crate::ribbon::Size::{Large, Row};
    use crate::ribbon_direct::{line, main, run, ui_as, ui_line, with_menu};
    let tab = place("direct").tab;
    let (mut v, size) = (vec![], "of the size and length of the settings (page Fasteners); the panel Standard part has all sizes");
    let o = &mut v;
    let g = "Insert";
    ui_as(o, tab, g, "fasteners.panel", "Standard Part", Large);
    main(o);
    let tip = |what: &str| format!("{what} {size}");
    run(o, tab, g, "Bolt", "std.bolt", &tip("a hexagon bolt"), "fasteners.bolt", Large);
    with_menu(
        o,
        vec![
            line("Hexagon bolt", "std.bolt", &tip("a hexagon bolt (ISO 4017)"), "fasteners.bolt"),
            line("Countersunk screw", "std.countersunk", &tip("a countersunk screw with a hexagon socket (ISO 10642)"), "fasteners.countersunk"),
            line("Cap screw", "std.capscrew", &tip("a socket head cap screw (ISO 4762)"), "fasteners.capscrew"),
            ui_line("Other sizes: the panel", "fasteners.panel"),
        ],
    );
    run(o, tab, g, "Nut", "std.nut", &tip("a hexagon nut (ISO 4032)"), "fasteners.nut", Large);
    run(o, tab, g, "Washer", "std.washer", &tip("a plain washer (ISO 7089)"), "fasteners.washer", Large);
    with_menu(
        o,
        vec![line("Plain washer", "std.washer", &tip("a plain washer (ISO 7089)"), "fasteners.washer"), line("Thick washer", "std.washer_thick", &tip("a thick washer (DIN 7349)"), "fasteners.washer thick")],
    );
    run(o, tab, g, "Stud", "std.stud", &tip("a weld stud (ISO 13918 type PD)"), "fasteners.stud", Large);
    with_menu(
        o,
        vec![line("Weld stud PD", "std.stud", &tip("a weld stud for drawn arc welding"), "fasteners.stud"), line("Weld stud PT", "way.stud_pt", &tip("a weld stud with tip ignition (M3 to M8)"), "fasteners.stud pt")],
    );
    let g = "Holes";
    ui_as(o, tab, g, "detail.holes", "Bolt holes", Row);
    ui_as(o, tab, g, "detail.sinks", "Sinks", Row);
    ui_as(o, tab, g, "detail.chamfers", "Chamfers", Row);
    ui_as(o, tab, g, "fasteners.tag", "Thread tag", Row);
    ui_as(o, tab, g, "fasteners.untag", "Remove tag", Row);
    let g = "Tables";
    run(o, tab, g, "Sizes", "std.size_table", "the table of the sizes of bolts, nuts, washers and studs: preferred and used rows, edit, insert, delete (command table fasteners)", "table fasteners open", Large);
    run(o, tab, g, "Threads", "std.threadform", "the table of the metric threads: diameter and pitch (command table threads)", "table threads open", Large);
    // the group Utilities of the set (the same at the end of every tab but View)
    crate::ribbon_direct::utilities(o, tab);
    v
}
