// the buttons of the core: every action with its label, icon, key and tip (the words are the
// ones the ribbon had when it was still written into the code), and their default places.
// The sheet metal actions are in addons/sheet/ribbon.rs.
use crate::app::{App, Tool};
use crate::model::How;
use crate::ribbon::{Action, Registry};

/// the tabs of the core, in order (an add-on may put a tab of its own between them)
pub(crate) const CORE_TABS: [&str; 5] = ["File", "Sketch", "Model", "Structure", "View"];

pub(crate) fn register(r: &mut Registry) {
    r.add(Action::new("file.new", "New project", "clear", 'k',
        "an empty project; the project is kept in project.cadaster all the time, the old one goes to project-old.cadaster"));
    r.add(Action::new("file.open", "Open", "sketch", '[',
        "open a saved project or an example from a list (folders projects and examples beside the program); it becomes the working project"));
    r.add(Action::new("file.save_as", "Save as", "save", ']',
        "save the project under a name into the folder projects beside the program (the working project is kept in project.cadaster all the time anyway)"));
    r.add(Action::new("file.save_part", "Save part", "save", '{',
        "save the active part alone (its sketches and what is made of them; a sketch without a body too) under a name into the folder parts"));
    r.add(Action::new("file.insert_part", "Insert", "cube", '}',
        "insert a saved part or sketch from the folder parts as a new part"));
    r.add(Action::new("file.save_step", "Save STEP", "save", 's',
        "write the selected part (or the active one) as a STEP file next to the program"));
    r.add(Action::new("file.save_stl", "Save STL", "save", '$',
        "write the selected part (or the active one) as an STL file for printing, next to the program; threaded standard parts get their real thread (settings: stl.*)"));
    r.add(Action::new("look.theme", "Theme", "grid", '~',
        "light or dark colors")
        .lit(|a: &App| a.set.s("view.theme") == "light"));
    r.add(Action::new("look.settings", "Settings", "hex", '\u{e010}',
        "the settings window: switch materials, thicknesses, threads and fasteners on or off, add rows, change the settings of the program"));
    r.add(Action::new("sketch.new", "New", "sketch", '+',
        "a new sketch: on a plane of the world, on the selected face, through the axis of the selected cylinder"));
    r.add(Action::new("plane.xy", "To XY", "front", '\u{e001}',
        "put this sketch (or the part made of it) upright onto the plane XY: the side view"));
    r.add(Action::new("plane.yz", "To YZ", "section", '\u{e002}',
        "turn this sketch by 90 degrees onto the plane YZ: it stands upright, seen from +X"));
    r.add(Action::new("plane.xz", "To XZ", "grid", '\u{e003}',
        "lay this sketch flat onto the plane XZ, the floor when Y points up"));
    r.add(Action::new("sketch.select", "Select", "select", 'v',
        "click a line or a circle, type its size, press Enter")
        .lit(|a: &App| a.tool == Tool::Select));
    r.add(Action::new("sketch.line", "Line", "line", 'l',
        "click points; close on the first point or with Enter; Esc ends the chain open (the profile of a bent sheet)")
        .lit(|a: &App| a.tool == Tool::Line));
    r.add(Action::new("sketch.rect", "Rectangle", "rect", 'r',
        "click two opposite corners")
        .lit(|a: &App| a.tool == Tool::Rect));
    r.add(Action::new("sketch.circle", "Circle", "circle", 'c',
        "click the center, then a point of the rim")
        .lit(|a: &App| a.tool == Tool::Circle));
    r.add(Action::new("sketch.polygon", "Polygon", "hex", 'y',
        "click the center, then a corner; or type the size across the flat sides and press Enter")
        .lit(|a: &App| a.tool == Tool::Hex));
    r.add(Action::new("helper.parallel", "Parallel", "parallel", 'q',
        "click a line, then the point a parallel helper line goes through")
        .lit(|a: &App| a.tool == Tool::Parallel));
    r.add(Action::new("helper.square", "Square", "perp", 'w',
        "click a line, then the point a helper line square to it goes through")
        .lit(|a: &App| a.tool == Tool::Square));
    r.add(Action::new("helper.angle", "At angle", "angle", 't',
        "click a line, then a point, then type the angle and press Enter")
        .lit(|a: &App| a.tool == Tool::Angle));
    r.add(Action::new("aids.grid", "Grid", "grid", 'g',
        "show or hide the grid of the sketch plane")
        .lit(|a: &App| a.grid));
    r.add(Action::new("aids.snap", "Snap", "snap", 'b',
        "the mouse sticks to points, helper lines and the grid; hold Ctrl to switch it off for a moment")
        .lit(|a: &App| a.snapping));
    r.add(Action::new("sketch.extrude", "Extrude", "extrude", 'e',
        "straight extrude: drag an arrow or type the height; Enter accepts"));
    r.add(Action::new("sketch.revolve", "Revolve", "revolve", 'd',
        "turn the closed outline around the vertical line through the sketch origin")
        .cones());
    r.add(Action::new("sketch.look_at", "Look at", "front", 'f',
        "look straight at the sketch plane"));
    r.add(Action::new("sketch.section", "Section", "section", '!',
        "show the bodies cut open by the plane of this sketch (only the picture; the bodies stay whole)")
        .lit(|a: &App| a.section));
    r.add(Action::new("edit.undo", "Undo", "undo", 'z',
        "take back the last command of the project"));
    r.add(Action::new("sketch.clear", "Clear", "clear", 'n',
        "empty the open sketch"));
    r.add(Action::new("model.extrude", "Extrude", "extrude", 'e',
        "straight extrude: drag the arrow or type the height; the first body grows to either side, on a face one way adds and the other cuts; Enter accepts")
        .lit(|a: &App| a.pull.is_some_and(|p| p.how == How::Pull)));
    r.add(Action::new("model.revolve", "Revolve", "revolve", 'd',
        "revolve: the closed outline of the first sketch is turned a full turn around the vertical line through the sketch origin")
        .lit(|a: &App| a.pull.is_some_and(|p| p.how == How::Turn))
        .cones());
    r.add(Action::new("model.chamfer", "Chamfer", "chamfer", 'u',
        "round chamfer: the circle sketched on a flat face is the edge of a cone, everything outside it is cut away (or right click a face: Round chamfer)")
        .lit(|a: &App| a.pull.is_some_and(|p| p.how == How::Chamfer))
        .cones());
    r.add(Action::new("combine.fuse", "Fuse", "assembly", 'F',
        "select two parts: the first gets the second fused on (flat faces, and cylinders and cones in the usual positions)"));
    r.add(Action::new("combine.cut", "Cut", "chamfer", 'C',
        "select two parts: the second is cut out of the first")
        .cones());
    r.add(Action::new("combine.common", "Common", "cube", 'M',
        "select two parts: the first keeps only what both hold"));
    r.add(Action::new("combine.mirror", "Mirror", "perp", '\u{e005}',
        "the selected part becomes its mirror image in a plane of the world; copy it first (right click > Copy) to get a left and a right part"));
    r.add(Action::new("model.material", "Material", "grid", 'W',
        "the material of the selected parts from the list of library\\materials.lua: color, density (mass), elasticity"));
    r.add(Action::new("model.move", "Move", "move", 'i',
        "move the selected parts: Ctrl+click selects several; drag an arrow, or click its tip and type the way in mm")
        .lit(|a: &App| a.tool == Tool::Move));
    r.add(Action::new("inspect.measure", "Measure", "measure", 'm',
        "click an edge (its middle, or the center of a circle), then a flat face: the distance square to the face")
        .lit(|a: &App| a.tool == Tool::Measure));
    r.add(Action::new("view.section", "Section", "section", '!',
        "show the bodies cut open by the plane of the open sketch (only the picture; the bodies stay whole)")
        .lit(|a: &App| a.section));
    r.add(Action::new("new.part", "Part", "cube", 'p',
        "a new part on the current plane; it becomes the active part and its sketch opens"));
    r.add(Action::new("new.assembly", "Assembly", "assembly", 'a',
        "a new assembly; new parts go into it until another place is chosen in the tree"));
    r.add(Action::new("new.standard", "Standard", "hex", '<',
        "standard parts from the library: bolt, nut, washer by thread size; a bolt cuts its hole into the other parts where it stands")
        .lit(|a: &App| a.fast.is_some()));
    r.add(Action::new("view.at_sketch", "At sketch", "front", 'f',
        "look straight at the sketch plane of the active part"));
    r.add(Action::new("view.corner", "Corner", "cube", 'h',
        "the view from the front, the right and above"));
    r.add(Action::new("view.fit", "Fit", "rect", 'x',
        "show the whole active part"));
    r.add(Action::new("detail.holes", "Holes", "hex", '(',
        "the negative bodies of fasteners cut their holes into the other parts (off: the parts stay whole, on the screen and in the files)")
        .lit(|a: &App| a.project.detail.holes));
    r.add(Action::new("detail.sinks", "Sinks", "chamfer", ')',
        "with the countersinks of countersunk screws and the counterbores of cap screws")
        .lit(|a: &App| a.project.detail.sinks)
        .cones());
    r.add(Action::new("detail.chamfers", "Chamfers", "chamfer", '_',
        "the edges of those holes get a chamfer (its width: detail.hole_chamfer_mm in the settings, 0.5 mm when that is 0)")
        .lit(|a: &App| a.project.detail.chamfer > 0.0)
        .cones());

    r.place("File", "File", "file.new");
    r.place("File", "Project", "file.open");
    r.place("File", "Project", "file.save_as");
    r.place("File", "Part", "file.save_part");
    r.place("File", "Part", "file.insert_part");
    r.place("File", "File", "file.save_step");
    r.place("File", "File", "file.save_stl");
    r.place("File", "Look", "look.theme");
    r.place("File", "Look", "look.settings");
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
    r.place("Model", "Combine", "combine.fuse");
    r.place("Model", "Combine", "combine.cut");
    r.place("Model", "Combine", "combine.common");
    r.place("Model", "Combine", "combine.mirror");
    r.place_own(
        "Model",
        "Combine",
        "Mirror copy",
        "perp",
        "a copy of the selected part, mirrored in the plane XY of the world: the macro mirror-copy (the text of the macro is in the folder macros)",
        "macro mirror-copy",
    );
    r.place("Model", "Part", "model.material");
    r.place("Model", "Model", "model.move");
    r.place("Model", "Inspect", "inspect.measure");
    r.place("Model", "Inspect", "view.section");
    r.place("Model", "Edit", "edit.undo");
    r.place("Structure", "New", "new.part");
    r.place_run("Structure", "New", "new.assembly", "macro new-assembly");
    r.place("Structure", "New", "new.standard");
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
