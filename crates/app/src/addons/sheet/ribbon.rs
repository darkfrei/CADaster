// the buttons of sheet metal and the tab they stand in. The core knows nothing of them: it asks
// every add-on to register (ribbon.rs). The key chars are those that key() of the core and
// panel.rs answer to; what a button does is not decided here.
use crate::app::App;
use crate::model::How;
use crate::ribbon::{Action, Registry};

pub(crate) fn register(r: &mut Registry) {
    r.add(
        Action::new("sheet.sheet", "Sheet", "sheet.sheet", 'j', "sheet metal: the first sketch of the active part becomes a flat sheet (closed outline) or a bent sheet (open chain of lines)")
            .lit(|a: &App| a.pull.is_some_and(|p| p.how == How::Sheet)),
    );
    r.add(
        Action::new(
            "sheet.flange",
            "Flange L",
            "sheet.flange_l",
            '\u{e004}',
            "bend one side of the flat sheet up as a plain wall (L): click a side of the plate, set angle, height and the ends of the wall in the panel, Enter accepts; every side has its own angle and height, neighbours are cut to stand 0.2 mm apart",
        )
        .lit(|a: &App| a.flange.as_ref().is_some_and(|f| !f.z)),
    );
    r.add(
        Action::new(
            "sheet.flange_z",
            "Flange Z",
            "sheet.flange_z",
            '\u{e006}',
            "bend one side of the flat sheet up with a rim bent back level on top (Z): click a side of the plate, set angle, height, wall ends, rim, rim ends and slit in the panel, Enter accepts",
        )
        .lit(|a: &App| a.flange.as_ref().is_some_and(|f| f.z)),
    );
    r.add(
        Action::new("sheet.box", "From block", "sheet.box", '\u{e011}', "a sheet-metal box of the outer size of a block: click its base face, then the faces that stay open; the panel shows bends, seams and the lid, Enter makes it")
            .lit(|a: &App| a.boxing.is_some()),
    );
    r.add(Action::new("sheet.flat", "Flat", "sheet.flat", '`', "the flat pattern of the selected bent sheet or tray as a new part beside it"));
    r.add(Action::new("sheet.material", "Material", "sheet.material", 'W', "the material of the selected parts from the list of library\\materials.lua"));
    // the tab stands right after the Model tab
    r.tab_after("Sheet", "Model");
    r.place("Sheet", "Model", "sheet.sheet");
    r.place("Sheet", "Model", "sheet.box");
    r.place("Sheet", "Sheet", "sheet.flange");
    r.place("Sheet", "Sheet", "sheet.flange_z");
    r.place("Sheet", "Sheet", "sheet.flat");
    r.place("Sheet", "Part", "sheet.material");
    r.place("Sheet", "Edit", "edit.undo");
}

