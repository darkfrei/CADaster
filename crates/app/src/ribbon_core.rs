// the buttons of the core: every action with its label, icon, key and tip (the words are the
// ones the ribbon had when it was still written into the code), and their default places.
// The sheet metal actions are in addons/sheet/ribbon.rs.
use crate::app::{App, Tool};
use crate::model::How;
use crate::ribbon::{Action, Registry};

/// the tabs of the core, in order (an add-on may put a tab of its own between them)
pub(crate) const CORE_TABS: [&str; 5] = ["File", "Sketch", "Model", "Structure", "View"];

pub(crate) fn register(r: &mut Registry) {
    r.add(Action::new("file.new", "New project", "file.new", 'k',
        "an empty project; the project is kept in project.cadaster all the time, the old one goes to project-old.cadaster"));
    r.add(Action::new("file.open", "Open", "file.open", '[',
        "open a saved project or an example from a list (folders projects and examples beside the program); it becomes the working project"));
    r.add(Action::new("file.open_step", "Open STEP", "file.import", '\u{e038}',
        "open a STEP file of other programs from a list (folder import-step beside the program; or drag a file onto the window): a part, or an assembly with the tree of the file (command step.open)"));
    r.add(Action::new("file.save_as", "Save as", "file.save_as", ']',
        "save the project under a name into the folder projects beside the program: name.cdf the formula, name.cdg the full file with its bodies and a picture (the working project is kept in project.cadaster all the time anyway)"));
    r.add(Action::new("file.save_part", "Save part", "file.save_part", '{',
        "save the active part alone (the lines of its history) under a name into the folder parts"));
    r.add(Action::new("file.insert_part", "Insert", "file.insert_part", '}',
        "insert a saved part from the folder parts as a new part"));
    r.add(Action::new("file.save_step", "Save STEP", "file.save_step", 's',
        "write the selected part (or the active one) as a STEP file into the folder exports beside the program"));
    r.add(Action::new("file.save_stl", "Save STL", "file.save_stl", '$',
        "write the selected part (or the active one) as an STL file for printing into the folder exports beside the program; threaded standard parts get their real thread (settings: stl.*)"));
    r.add(Action::new("look.theme", "Theme", "look.theme", '~',
        "light or dark colors")
        .lit(|a: &App| a.set.s("view.theme") == "light"));
    r.add(Action::new("look.settings", "Settings", "look.settings", '\u{e010}',
        "the settings window: switch materials, thicknesses, threads and fasteners on or off, add rows, change the settings of the program"));
    r.add(Action::new("sketch.new", "New", "sketch.new", '+',
        "a new sketch, a list of all ways: on a plane of the world, on the selected face, through the axis of the selected cylinder"));
    r.add(Action::new("sketch.xy", "XY", "plane.xy", '\u{e03a}',
        "a new sketch on the plane XY at the origin (command sketch xy); the sketch is an object of its own: a row of the tree"));
    r.add(Action::new("sketch.xz", "XZ", "plane.xz", '\u{e03b}',
        "a new sketch on the plane XZ at the origin (command sketch xz)"));
    r.add(Action::new("sketch.yz", "YZ", "plane.yz", '\u{e03c}',
        "a new sketch on the plane YZ at the origin (command sketch yz)"));
    r.add(Action::new("plane.xy", "To XY", "plane.xy", '\u{e001}',
        "put the open sketch (or the active part) upright onto the plane XY: the side view"));
    r.add(Action::new("plane.yz", "To YZ", "plane.yz", '\u{e002}',
        "turn the open sketch (or the active part) by 90 degrees onto the plane YZ: it stands upright, seen from +X"));
    r.add(Action::new("plane.xz", "To XZ", "plane.xz", '\u{e003}',
        "lay the open sketch (or the active part) flat onto the plane XZ, the floor when Y points up"));
    r.add(Action::new("sketch.select", "Select", "sketch.select", 'v',
        "click a line or a circle, type its size, press Enter")
        .lit(|a: &App| a.tool == Tool::Select));
    r.add(Action::new("sketch.line", "Line", "sketch.line", 'l',
        "click points; close on the first point or with Enter; Esc ends the chain open (the profile of a bent sheet)")
        .lit(|a: &App| a.tool == Tool::Line));
    r.add(Action::new("sketch.rect", "Rectangle", "sketch.rect", 'r',
        "click two opposite corners")
        .lit(|a: &App| a.tool == Tool::Rect));
    r.add(Action::new("sketch.circle", "Circle", "sketch.circle", 'c',
        "click the center, then a point of the rim")
        .lit(|a: &App| a.tool == Tool::Circle));
    r.add(Action::new("sketch.polygon", "Polygon", "sketch.polygon", 'y',
        "click the center, then a corner; or type the size across the flat sides and press Enter")
        .lit(|a: &App| a.tool == Tool::Hex));
    r.add(Action::new("helper.parallel", "Parallel", "helper.parallel", 'q',
        "click a line, then the point a parallel helper line goes through")
        .lit(|a: &App| a.tool == Tool::Parallel));
    r.add(Action::new("helper.square", "Square", "helper.square", 'w',
        "click a line, then the point a helper line square to it goes through")
        .lit(|a: &App| a.tool == Tool::Square));
    r.add(Action::new("helper.angle", "At angle", "helper.angle", 't',
        "click a line, then a point, then type the angle and press Enter")
        .lit(|a: &App| a.tool == Tool::Angle));
    // the icon is a stand-in (the icon worker draws "aux"): "parallel" for now
    r.add(Action::new("sketch.auxiliary", "Auxiliary", "sketch.aux", '\u{e020}',
        "auxiliary: with lines or circles selected (click, Shift+click adds) it makes them auxiliary, short dashes and never part of an outline, or real again; with nothing selected it switches the drawing mode: the next lines, rectangles and circles are auxiliary (aux mode on|off)")
        .lit(|a: &App| a.aux_mode));
    r.add(Action::new("aids.grid", "Grid", "aids.grid", 'g',
        "show or hide the grid of the sketch plane")
        .lit(|a: &App| a.grid));
    r.add(Action::new("aids.snap", "Snap", "aids.snap", 'b',
        "the mouse sticks to points, helper lines and the grid; hold Ctrl to switch it off for a moment")
        .lit(|a: &App| a.snapping));
    r.add(Action::new("sketch.extrude", "Extrude", "model.extrude", 'e',
        "straight extrude: drag an arrow or type the height; Enter accepts"));
    r.add(Action::new("sketch.revolve", "Revolve", "model.revolve", 'd',
        "turn the closed outline around the vertical line through the sketch origin")
        .cones());
    r.add(Action::new("sketch.look_at", "Look at", "sketch.look_at", 'f',
        "look straight at the sketch plane"));
    r.add(Action::new("sketch.section", "Section", "view.section", '!',
        "show the bodies cut open by the plane of this sketch (only the picture; the bodies stay whole)")
        .lit(|a: &App| a.section));
    r.add(Action::new("edit.undo", "Undo", "edit.undo", 'z',
        "take back the last command of the project"));
    r.add(Action::new("sketch.clear", "Clear", "sketch.clear", 'n',
        "empty the open sketch"));
    r.add(Action::new("model.extrude", "Extrude", "model.extrude", 'e',
        "straight extrude: drag the arrow or type the height; the first body grows to either side, on a face one way adds and the other cuts; Enter accepts")
        .lit(|a: &App| a.pull().is_some_and(|p| p.how == How::Pull))
        .usable(crate::ribbon_more::has_part));
    r.add(Action::new("model.revolve", "Revolve", "model.revolve", 'd',
        "revolve: the closed outline of the open sketch is turned a full turn around the vertical line through the sketch origin")
        .lit(|a: &App| a.pull().is_some_and(|p| p.how == How::Turn))
        .usable(crate::ribbon_more::has_part)
        .cones());
    r.add(Action::new("model.chamfer", "Chamfer", "model.edge_chamfer", crate::fillet_panel::CHAMFER_KEY,
        "cut edges of the active part off flat: tick them in the panel (or click them), type the size; two equal legs, two different ones, or a leg and an angle; the chamfer is a step of the part and can be changed or taken away later")
        .lit(|a: &App| a.rounding().is_some_and(|f| f.cut.is_some()))
        .usable(crate::ribbon_more::has_part));
    r.add(Action::new("model.fillet", "Fillet", "model.edge_fillet", crate::fillet_panel::KEY,
        "round edges of the active part: tick them in the panel (or click them), type the radius; the fillet is a step of the part and can be changed or taken away later")
        .lit(|a: &App| a.rounding().is_some_and(|f| f.cut.is_none()))
        .usable(crate::ribbon_more::has_part));
    r.add(Action::new("model.conecut", "Cone cut", "model.chamfer", 'u',
        "the circle sketched on a flat face is the edge of a cone, everything outside it is cut away: bolt heads, nuts, shaft ends (or right click a face: Cone cut; command conecut angle 30)")
        .lit(|a: &App| a.pull().is_some_and(|p| p.how == How::Chamfer))
        .usable(crate::ribbon_more::has_part)
        .cones());
    r.add(Action::new("combine.fuse", "Fuse", "combine.fuse", 'F',
        "select two parts: the first gets the second fused on (flat faces, and cylinders and cones in the usual positions)")
        .usable(crate::ribbon_more::two_parts));
    r.add(Action::new("combine.cut", "Cut", "combine.cut", 'C',
        "select two parts: the second is cut out of the first")
        .usable(crate::ribbon_more::two_parts)
        .cones());
    r.add(Action::new("combine.common", "Common", "combine.common", 'M',
        "select two parts: the first keeps only what both hold")
        .usable(crate::ribbon_more::two_parts));
    r.add(Action::new("combine.mirror", "Mirror", "combine.mirror", '\u{e005}',
        "the selected part becomes its mirror image in a plane of the world; copy it first (right click > Copy) to get a left and a right part"));
    r.add(Action::new("model.material", "Material", "model.material", 'W',
        "the material of the selected parts from the list of library\\materials.lua: color, density (mass), elasticity"));
    r.add(Action::new("model.move", "Move", "model.move", 'i',
        "move the selected parts: Ctrl+click selects several; drag an arrow, or click its tip and type the way in mm")
        .lit(|a: &App| a.tool == Tool::Move));
    r.add(Action::new("inspect.measure", "Measure", "inspect.measure", 'm',
        "measure a distance: click an edge (its middle, or the center of a circle), then a flat face: the distance square to the face (command measure distance)")
        .lit(|a: &App| a.tool == Tool::Measure));
    r.add(Action::new("inspect.angle", "Angle", crate::ribbon_more::icon_or("util.angle", "helper.angle"), '\u{e021}',
        "measure an angle: click an edge (the angle between its two faces), or two things: faces, edges, lines of the open sketch; or three corners, the vertex second (command measure angle)")
        .lit(|a: &App| a.tool == Tool::MeasureAngle));
    r.add(Action::new("view.section", "Section", "view.section", '!',
        "show the bodies cut open by the plane of the open sketch (only the picture; the bodies stay whole)")
        .lit(|a: &App| a.section));
    r.add(Action::new("view.seams", "Seams", icon_or("show.edges", "view.wire"), '\u{e039}',
        "draw and pick the seam edges of round faces (command set view.seams on|off)")
        .lit(|a: &App| a.seams_on()));
    r.add(Action::new("new.part", "Part", "tree.part", 'p',
        "a new empty part; it becomes the active one, and the next body pulled from a sketch goes into it"));
    r.add(Action::new("new.assembly", "Assembly", "tree.assembly", 'a',
        "a new assembly; new parts go into it until another place is chosen in the tree"));
    r.add(Action::new("view.at_sketch", "At sketch", "view.at_sketch", 'f',
        "look straight at the plane of the open sketch"));
    r.add(Action::new("view.corner", "Corner", "view.corner", 'h',
        "the view from the front, the right and above"));
    r.add(Action::new("view.fit", "Fit", "view.fit", 'x',
        "show the whole active part"));
    r.add(Action::new("detail.holes", "Holes", "detail.holes", '(',
        "the negative bodies of fasteners cut their holes into the other parts (off: the parts stay whole, on the screen and in the files)")
        .lit(|a: &App| a.project.detail.holes));
    r.add(Action::new("detail.sinks", "Sinks", "detail.sinks", ')',
        "with the countersinks of countersunk screws and the counterbores of cap screws")
        .lit(|a: &App| a.project.detail.sinks)
        .cones());
    r.add(Action::new("detail.chamfers", "Chamfers", "detail.chamfers", '_',
        "the edges of those holes get a chamfer (its width: detail.hole_chamfer_mm in the settings, 0.5 mm when that is 0)")
        .lit(|a: &App| a.project.detail.chamfer > 0.0)
        .cones());

    // functions that only other sets than default place (0.0.45): the default set stays as it was
    use crate::ribbon_more::icon_or;
    r.add(Action::new("edit.delete", "Delete", icon_or("util.delete", "tree.error_row"), '\x7f',
        "delete the row that was clicked last (Undo brings it back)")
        .usable(crate::ribbon_more::picked));
    r.add(Action::new("rows.copy", "Copy", icon_or("struct.copy", "model.copy"), '\u{e030}',
        "a copy of the selected rows: a part of its own, no tie to the first; of an assembly: its tree with instances of its parts (command copy)")
        .usable(crate::ribbon_more::selected));
    r.add(Action::new("rows.array", "Array", "tree.array", crate::array_panel::KEY,
        "the selected part, assembly or array repeated in a line, around an axis or on a helix; a part that cuts others cuts in every place; count and steps can be changed later (command array)"));
    r.add(Action::new("rows.instance", "Instance", "model.instance", '\u{e031}',
        "the selected part once more: it follows every change of the part (command instance)")
        .usable(crate::ribbon_more::selected));
    r.add(Action::new("rows.hide", "Hide", icon_or("util.hide", "view.eye_off"), '\u{e032}',
        "hide the selected rows (command hide; the eye in the tree does the same)")
        .usable(crate::ribbon_more::selected));
    r.add(Action::new("rows.show", "Show", "view.eye_on", '\u{e033}',
        "show the selected rows again (command show)")
        .usable(crate::ribbon_more::selected));
    r.add(Action::new("ribbon.less", "Less", icon_or("ui.less", "ui.value_minus"), '\u{e034}',
        "the ribbon shows only the main tools (once more: all of them); command ribbon less on|off|switch")
        .lit(|a: &App| a.ribbon_less()));
    r.add(Action::new("ribbon.fold", "Fold ribbon", "ui.move_up", '\u{e035}',
        "fold the ribbon away: only the tabs stay, a click on a tab shows its buttons (command ribbon fold on|off|switch)")
        .lit(|a: &App| a.ribbon_folded()));
    r.add(Action::new("view.full", "Full Screen", icon_or("view.full_screen", "view.zoom"), '\u{e036}',
        "the view takes the whole window: the ribbon folds away and the tree is hidden; once more: back (command view full on|off|switch)")
        .lit(|a: &App| a.ribbon_folded() && a.set.s("view.tree_hidden") == "on"));
    r.add(Action::new("view.enhanced", "Enhanced", icon_or("view.enhanced", "view.shaded"), '\u{e037}',
        "shaded with edges: the only look of the view today")
        .lit(|_: &App| true));

    r.place("File", "File", "file.new");
    r.place("File", "Project", "file.open");
    r.place("File", "Project", "file.save_as");
    r.place("File", "Part", "file.save_part");
    r.place("File", "Part", "file.insert_part");
    r.place("File", "File", "file.open_step");
    r.place("File", "File", "file.save_step");
    r.place("File", "File", "file.save_stl");
    r.place("File", "Look", "look.theme");
    r.place("File", "Look", "look.settings");
    r.place("Sketch", "Sketch", "sketch.xy");
    r.place("Sketch", "Sketch", "sketch.xz");
    r.place("Sketch", "Sketch", "sketch.yz");
    r.place("Sketch", "Sketch", "sketch.new");
    r.place("Sketch", "Plane", "plane.xy");
    r.place("Sketch", "Plane", "plane.yz");
    r.place("Sketch", "Plane", "plane.xz");
    r.place("Sketch", "Draw", "sketch.select");
    r.place("Sketch", "Draw", "sketch.line");
    r.place("Sketch", "Draw", "sketch.rect");
    r.place("Sketch", "Draw", "sketch.circle");
    r.place("Sketch", "Draw", "sketch.polygon");
    r.place("Sketch", "Helper lines", "helper.parallel");
    r.place("Sketch", "Helper lines", "helper.square");
    r.place("Sketch", "Helper lines", "helper.angle");
    r.place("Sketch", "Helper lines", "sketch.auxiliary");
    r.place("Sketch", "Aids", "aids.grid");
    r.place("Sketch", "Aids", "aids.snap");
    r.place("Sketch", "Make", "sketch.extrude");
    r.place("Sketch", "Make", "sketch.revolve");
    r.place("Sketch", "View", "sketch.look_at");
    r.place("Sketch", "View", "sketch.section");
    r.place("Sketch", "Edit", "edit.undo");
    r.place_run("Sketch", "Edit", "sketch.clear", "macro clear-sketch");
    r.place("Model", "Sketch", "sketch.new");
    r.place("Model", "Model", "model.extrude");
    r.place("Model", "Model", "model.revolve");
    r.place("Model", "Model", "model.chamfer");
    r.place("Model", "Model", "model.fillet");
    r.place("Model", "Combine", "combine.fuse");
    r.place("Model", "Combine", "combine.cut");
    r.place("Model", "Combine", "combine.common");
    r.place("Model", "Combine", "combine.mirror");
    r.place_own(
        "Model",
        "Combine",
        "Mirror copy",
        "combine.mirror_copy",
        "a copy of the selected part, mirrored in the plane XY of the world: the macro mirror-copy (the text of the macro is in the folder macros)",
        "macro mirror-copy",
    );
    r.place("Model", "Part", "model.material");
    r.place("Model", "Model", "model.move");
    r.place("Model", "Inspect", "inspect.measure");
    r.place("Model", "Inspect", "inspect.angle");
    r.place("Model", "Inspect", "view.section");
    r.place("Model", "Edit", "edit.undo");
    r.place("Structure", "New", "new.part");
    r.place_run("Structure", "New", "new.assembly", "macro new-assembly");
    r.place("Structure", "Model", "model.move");
    r.place("View", "Look", "view.at_sketch");
    r.place("View", "Look", "view.corner");
    r.place("View", "Look", "view.fit");
    r.place("View", "Look", "view.section");
    r.place("View", "Detail", "detail.holes");
    r.place("View", "Detail", "detail.sinks");
    r.place("View", "Detail", "detail.chamfers");

    // default macros: plain sequences of commands that default buttons run (written to the folder
    // macros when it lacks a file of the name)
    r.macro_file("new-assembly", "# a new assembly; new parts go into it until another place is chosen in the tree\nassembly\n");
    r.macro_file("clear-sketch", "# empty the open sketch, then the sketch tools (the rectangle) are on again\nclear\nui sketch.rect\n");
    r.macro_file("mirror-copy", "# a copy of the selected part (else of the active part), mirrored in the plane XY of the world\n# {selected} and {last} are filled in: the selected row, and the newest row (the copy)\ncopy row {selected}\nmirror plane xy row {last}\n");
}

/// the corner menus of the default set: the same tool with other input, or the tools beside it
pub(crate) fn default_menu(run: &str, tab: &str, group: &str) -> Vec<crate::ribbon::Entry> {
    use crate::ribbon_direct::{line, soon_line, ui_line};
    let lines = match run {
        "ui model.extrude" | "ui sketch.extrude" => vec![
            ui_line("Extrude", "model.extrude"),
            line("Extrude with a draft of 5 deg", "model.extrude_angle", "the open sketch pulled to the default height, the walls leaning inward by 5 degrees (command extrude angle 5)", "extrude angle 5"),
            line("Extrude twisted by 30 deg", "model.extrude_twist", "the open sketch pulled to the default height, turning by 30 degrees (command extrude twist 30)", "extrude twist 30"),
            ui_line("Revolve", "model.revolve"),
        ],
        // (the default window is 1200 wide: a button more in the tab Model would push Undo out)
        "ui model.chamfer" => vec![ui_line("On edges", "model.chamfer"), ui_line("Cone cut", "model.conecut")],
        "ui combine.fuse" => vec![ui_line("Fuse", "combine.fuse"), ui_line("Cut", "combine.cut"), ui_line("Common", "combine.common")],
        "ui file.save_step" => vec![ui_line("Save STEP", "file.save_step"), ui_line("Save STL", "file.save_stl"), ui_line("Save part", "file.save_part")],
        "ui sketch.line" => vec![ui_line("Line", "sketch.line"), ui_line("Auxiliary (switch)", "sketch.auxiliary"), soon_line("Arc", "sketch.arc", "an arc through three points")],
        "ui sketch.rect" => vec![ui_line("By two corners", "sketch.rect"), soon_line("From the centre", "sketch.rect", "a rectangle from its centre and a corner")],
        "ui sketch.circle" => vec![ui_line("Centre and radius", "sketch.circle"), soon_line("Three points", "sketch.circle", "a circle through three points")],
        "ui view.fit" => vec![ui_line("Fit", "view.fit"), ui_line("At sketch", "view.at_sketch"), ui_line("Corner", "view.corner")],
        _ => vec![],
    };
    lines.into_iter().map(|l| crate::ribbon::Entry { tab: tab.to_string(), group: group.to_string(), ..l }).collect()
}
