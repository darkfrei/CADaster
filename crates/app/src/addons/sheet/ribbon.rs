// the buttons of sheet metal and the tab they stand in. The core knows nothing of them: it asks
// every add-on to register (ribbon.rs). The key chars are those that key() of the core and
// panel.rs answer to; what a button does is not decided here.
use crate::app::App;
use crate::model::How;
use crate::ribbon::{Action, Registry};

pub(crate) fn register(r: &mut Registry) {
    r.add(
        Action::new("sheet.sheet", "Sheet", "sheet.sheet", 'j', "sheet metal: the open sketch becomes a flat sheet (closed outline) or a bent sheet (open chain of lines)")
            .lit(|a: &App| a.pull().is_some_and(|p| p.how == How::Sheet)),
    );
    r.add(
        Action::new(
            "sheet.flange",
            "Flange L",
            "sheet.flange_l",
            '\u{e004}',
            "bend one side of the flat sheet up as a plain wall (L): click a side of the plate, set angle, height and the ends of the wall in the panel, Enter accepts; every side has its own angle and height, neighbours are cut to stand 0.2 mm apart",
        )
        .lit(|a: &App| a.flange().is_some_and(|f| !f.z)),
    );
    r.add(
        Action::new(
            "sheet.flange_z",
            "Flange Z",
            "sheet.flange_z",
            '\u{e006}',
            "bend one side of the flat sheet up with a rim bent back level on top (Z): click a side of the plate, set angle, height, wall ends, rim, rim ends and slit in the panel, Enter accepts",
        )
        .lit(|a: &App| a.flange().is_some_and(|f| f.z)),
    );
    r.add(
        Action::new("sheet.box", "From block", "sheet.box", '\u{e011}', "a sheet-metal box of the outer size of a block: click its base face, then the faces that stay open; the panel shows bends, seams and the lid, Enter makes it")
            .lit(|a: &App| a.boxing().is_some()),
    );
    r.add(Action::new("sheet.flat", "Flat", "sheet.flat", '`', "the flat pattern of the selected bent sheet or tray as a new part beside it"));
    r.add(Action::new("sheet.material", "Material", "sheet.material", 'W', "the material of the selected parts from the list of library\\materials.lua"));
    r.add(
        Action::new("sheet.unfold_view", "Unfold view", "sheet.fold_unfold", super::unfold_play::VIEW_KEY, "shows the active sheet part flat, a second click folded again: only the picture changes, the model, export and measures stay with the folded body")
            .lit(|a: &App| super::unfold_play::shown_flat(a, a.project.part)),
    );
    r.add(
        Action::new("sheet.bend_anim", "Bend Anim", "sheet.bend_anim", super::unfold_play::SHOW_KEY, "plays the active sheet part unfolding and folding again; the model does not change. Time and order: settings sheet.unfold_seconds, sheet.unfold_order")
            .lit(super::unfold_play::running),
    );
    // the tab stands right after the File tab, second, as Sheet Metal does in the set direct
    r.tab_after("Sheet", "File");
    crate::forms_core::register_of(r, "sheet");
    r.place("Sheet", "Model", "sheet.sheet");
    r.place("Sheet", "Model", "sheet.box");
    r.place("Sheet", "Sheet", "sheet.flange");
    r.place("Sheet", "Sheet", "sheet.flange_z");
    r.place("Sheet", "Sheet", "sheet.flat");
    r.place("Sheet", "Sheet", "sheet.unfold_view");
    r.place("Sheet", "Sheet", "sheet.bend_anim");
    r.place("Sheet", "Sheet", "tool.sheet");
    r.place("Sheet", "Part", "sheet.material");
    r.place("Sheet", "Edit", "edit.undo");
}

/// the built-in rows of the add-on in a ribbon set: in the set direct a tab of its own laid out
/// like the sheet-metal tab of a direct-modeling CAD; everywhere else the rows of `register`
pub(crate) fn rows_in(set: &str) -> Vec<crate::ribbon::Entry> {
    match set {
        "direct" => direct(),
        _ => crate::ribbon::registry().addon_entries("sheet"),
    }
}

/// the tab Sheet Metal of the set direct. What CADaster does not have yet stands there dimmed
/// (soon); a corner menu holds the same tool with other input
fn direct() -> Vec<crate::ribbon::Entry> {
    use crate::ribbon::Size::{Icon, Large, Row};
    use crate::ribbon_direct::{line, run, soon, soon_line, ui_as, with_menu};
    let tab = (super::ADDON.place)("direct").tab;
    let mut v = vec![];
    let o = &mut v;
    let g = "Model Sheet";
    ui_as(o, tab, g, "sheet.sheet", "New by", Large);
    with_menu(
        o,
        vec![
            line("Plate from a closed outline", "sheet.plate", "the open sketch, a closed outline, becomes a flat plate (thickness, radius and k of the sheet table)", "sheet.plate"),
            line("Profile from an open chain", "sheet.profile", "the open sketch, an open chain of lines, becomes a bent profile 50 mm long", "sheet.profile length 50"),
            line("Tray 200 x 120", "sheet.tray", "a tray 200 x 120 with walls bent up by 90 degrees, 50 high", "sheet.tray width 200 depth 120"),
            line("Box from a block", "sheet.box", "a sheet-metal box of the outer size of a block: click its base face, then the open faces", "ui sheet.box"),
        ],
    );
    ui_as(o, tab, g, "sheet.flange", "Lip", Large);
    with_menu(
        o,
        vec![
            line("Lip L (plain wall)", "sheet.flange_l", "bend one side of the plate up as a plain wall", "ui sheet.flange"),
            line("Lip Z (with a rim)", "sheet.flange_z", "bend one side up with a rim bent back level on top", "ui sheet.flange_z"),
            soon_line("Lip inward", "sheet.flange_in", "a wall bent to the inside of the plate"),
        ],
    );
    soon(o, tab, g, "Hem", "sheet.fold_back", "the edge folded back flat onto itself", Row);
    soon(o, tab, g, "Offset", "sheet.gap", "a face of the sheet moved by a distance", Row);
    soon(o, tab, g, "Add by", "sheet.wall_ends", "add sheet along an edge or a sketch", Row);
    soon(o, tab, g, "Punch", "model.hole", "a punched hole of a tool shape", Row);
    soon(o, tab, g, "Stamp", "sheet.inset", "a stamped form (louver, bead, dimple)", Row);
    soon(o, tab, g, "Relief", "sheet.relief", "relief cuts at the ends of a bend", Row);
    let g = "Modify Sheet";
    soon(o, tab, g, "Bend", "sheet.bend_line", "bend the sheet along a line", Large);
    ui_as(o, tab, g, "sheet.flat", "Fold/Unfold", Row);
    soon(o, tab, g, "Unfold Parts", "sheet.flat", "unfold several parts at once", Row);
    soon(o, tab, g, "Refold Parts", "sheet.fold_back", "fold unfolded parts back", Row);
    ui_as(o, tab, g, "sheet.flange_z", "Lip", Large);
    soon(o, tab, g, "Feature", "sheet.wall_ends", "a sheet-metal feature from the library", Large);
    run(o, tab, g, "Clashes", "sheet.clashes", "the places where the pieces of the bent sheet come nearer than 0.5 mm (command sheet.clashes)", "sheet.clashes", Icon);
    soon(o, tab, g, "Level walls", "sheet.level", "make the walls of a box the same height", Icon);
    soon(o, tab, g, "Remove flange", "sheet.remove_flange", "take a flange away", Icon);
    let g = "Attach";
    ui_as(o, tab, g, "sheet.material", "Material", Row);
    soon(o, tab, g, "Bend", "sheet.radius", "the bend radius and k of a single bend", Row);
    let g = "Post Process";
    ui_as(o, tab, g, "sheet.flat", "Unfold 2D", Row);
    ui_as(o, tab, g, "sheet.bend_anim", "Bend Anim", Row);
    with_menu(
        o,
        vec![
            line("Unfold and fold", "sheet.bend_anim", "plays the active sheet part unfolding and folding again", "ui sheet.bend_anim"),
            line("Unfold view", "sheet.fold_unfold", "shows the active sheet part flat or folded: only the picture", "ui sheet.unfold_view"),
        ],
    );
    ui_as(o, tab, g, "sheet.unfold_view", "Unfold view", Row);
    soon(o, tab, g, "Cost Estim", "future.bom", "the cost of a part from material, cuts and bends", Row);
    soon(o, tab, g, "Multi Unfold", "sheet.flat", "the flat patterns of every sheet part at once", Row);
    run(o, tab, g, "Inquire", "inspect.measure", "the places where the pieces of the bent sheet come nearer than 0.5 mm (command sheet.clashes)", "sheet.clashes", Row);
    with_menu(
        o,
        vec![
            line("Clashes 0.5 mm", "sheet.clashes", "pieces nearer than 0.5 mm", "sheet.clashes"),
            line("Clashes 2 mm", "way.clash_wide", "pieces nearer than 2 mm", "sheet.clashes distance 2"),
            line("Measure", "inspect.measure", "distances, angles and the mass of the selected parts", "ui inspect.measure"),
        ],
    );
    let g = "TDB Browser";
    run(o, tab, g, "Show", "settings.sheet_table", "the table of sheet thicknesses with radius and k: the settings window, page Sheet thicknesses", "ui look.settings", Row);
    soon(o, tab, g, "Update", "sys.refresh", "read the table of sheet thicknesses again from a database", Row);
    // the group Utilities of the set (the same at the end of every tab but View)
    crate::ribbon_direct::utilities(o, tab);
    v
}
