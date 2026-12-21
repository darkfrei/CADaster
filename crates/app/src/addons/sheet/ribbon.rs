// the buttons of sheet metal and the tab they stand in. The core knows nothing of them: it asks
// every add-on to register (ribbon.rs). The key chars are those that key() of the core and
// panel.rs answer to; what a button does is not decided here.
use crate::app::App;
use crate::model::How;
use crate::ribbon::{Action, Registry};

pub(crate) fn register(r: &mut Registry) {
    r.add(
        Action::new("sheet.sheet", "Sheet", "rect", 'j', "sheet metal: the first sketch of the active part becomes a flat sheet (closed outline) or a bent sheet (open chain of lines)")
            .lit(|a: &App| a.pull.is_some_and(|p| p.how == How::Sheet)),
    );
    r.add(
        Action::new(
            "sheet.flange",
            "Flange",
            "angle",
            '\u{e004}',
            "bend one side of the flat sheet up: click a side of the plate, set angle, height and rim in the panel, Enter accepts; every side has its own angle and height, neighbours are cut to stand 0.2 mm apart",
        )
        .lit(|a: &App| a.flange.is_some()),
    );
    r.add(Action::new("sheet.flat", "Flat", "sheet", '`', "the flat pattern of the selected bent sheet or tray as a new part beside it"));
    r.add(Action::new("sheet.material", "Material", "grid", 'W', "the material of the selected parts from the list of library\\materials.lua"));
    // the tab stands right after the Model tab
    r.tab_after("Sheet", "Model");
    r.place("Sheet", "Model", "sheet.sheet");
    r.place("Sheet", "Sheet", "sheet.flange");
    r.place("Sheet", "Sheet", "sheet.flat");
    r.place("Sheet", "Part", "sheet.material");
    r.place("Sheet", "Edit", "edit.undo");
}
