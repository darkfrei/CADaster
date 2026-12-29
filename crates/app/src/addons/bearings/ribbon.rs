// the buttons of the bearings: in the set default one button beside Standard and Pins (tab
// Structure, group New), in the set direct a group in the tab Applications.
use crate::addons::Place;
use crate::app::App;
use crate::ribbon::{Action, Entry, Registry};

pub(crate) fn register(r: &mut Registry) {
    r.add(
        Action::new("bearings.panel", "Bearings", "std.bearing", super::LIBRARY.key, "rolling bearings from the library: deep groove ball bearings by series and size; the panel makes one with OK")
            .lit(|a: &App| a.fast().as_ref().is_some_and(|f| f.lib.name == "bearings")),
    );
    r.place("Structure", "New", "bearings.panel");
}

pub(crate) fn place(set: &str) -> Place {
    // tabs of the core
    Place { tab: if set == "direct" { "Applications" } else { "Structure" }, after: &[] }
}

pub(crate) fn rows(set: &str) -> Vec<Entry> {
    use crate::ribbon::Size::{Large, Row};
    use crate::ribbon_direct::{line, list_row, ui_as, ui_line, with_menu};
    if set != "direct" {
        return crate::ribbon::registry().addon_entries("bearings");
    }
    let (mut v, tab, g) = (vec![], place(set).tab, "Bearings");
    ui_as(&mut v, tab, g, "bearings.panel", "Bearings", Large);
    let ball = |label: &str, icon: &str, what: &str, run: &str| line(label, icon, &format!("a deep groove ball bearing of the size in the settings (page Bearings), {what}"), run);
    with_menu(
        &mut v,
        vec![
            ball("Ball bearing, open", "way.bearing_open", "open", "bearings.ball suffix open"),
            ball("Ball bearing, 2Z", "way.bearing_2z", "with shields", "bearings.ball suffix 2Z"),
            ball("Ball bearing, 2RS", "way.bearing_2rs", "with seals", "bearings.ball suffix 2RS"),
            ui_line("Other sizes: the panel", "bearings.panel"),
        ],
    );
    let list = |series: &str| line(&format!("Series {series}"), "std.size_table", &format!("the table of the bearings of series {series}: preferred and used rows, edit, insert, delete (command table bearings{series})"), &format!("table bearings{series} open"));
    list_row(&mut v, tab, g, "Sizes", "std.size_table", "the tables of the bearings, one per series", Row, vec![list("60"), list("62"), list("63")]);
    v
}
