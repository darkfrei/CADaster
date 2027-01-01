// the buttons of the core: every action with its label, icon, key and tip (the words are the
// ones the ribbon had when it was still written into the code), and their default places.
// The sheet metal actions are in addons/sheet/ribbon.rs.
use crate::app::{App, Tool};
use crate::model::How;
use crate::ribbon::{Action, Registry};

/// the tabs of the core, in order (an add-on may put a tab of its own between them)
pub(crate) const CORE_TABS: [&str; 6] = ["File", "Sketch", "Model", "Structure", "Print", "View"];

pub(crate) fn register(r: &mut Registry) {
    use crate::ribbon_more::icon_or;
    r.add(Action::new("file.new", "New project", "file.new", 'k',
        "an empty project; the project is kept in project.cadaster all the time, the old one goes to project-old.cadaster"));
    r.add(Action::new("file.open", "Open", "file.open", '[',
        "open a saved project or an example from a list (folders projects and examples beside the program), in place of the open project; when that has work that is not saved it asks first. To add a file to the project: Insert"));
    r.add(Action::new("file.open_step", "Open STEP", "file.import", '\u{e038}',
        "open a STEP file of other programs from a list (folder import-step beside the program; or drag a file onto the window): a part, or an assembly with the tree of the file (command step.open)"));
    r.add(Action::new("file.save", "Save", "file.save", crate::saving::KEY,
        "save the project to its file (Ctrl+S); a project that has none yet asks for a name (the working project is kept in project.cadaster all the time anyway)"));
    r.add(Action::new("file.save_as", "Save as", "file.save_as", ']',
        "save the project under a name into the folder projects beside the program: name.cdf the formula, name.cdg the full file with its bodies and a picture; a file that is there is replaced only after a question (the working project is kept in project.cadaster all the time anyway)"));
    r.add(Action::new("file.save_part", "Save part", "file.save_part", '{',
        "save the active part alone (the lines of its history) under a name into the folder parts"));
    r.add(Action::new("file.insert_part", "Insert", "file.insert_part", '}',
        "add to the open project: a saved part (folder parts) as a new part, or a project file with all its rows (names that are taken get the next number)"));
    r.add(Action::new("file.save_step", "Save STEP", "file.save_step", 's',
        "write the selected part (or the active one) as a STEP file into the folder exports beside the program; it asks for the name, and before a file is replaced"));
    r.add(Action::new("file.save_stl", "Save STL", "file.save_stl", '$',
        "write the selected part (or the active one) as an STL file for printing into the folder exports beside the program; threaded standard parts get their real thread (settings: stl.*)"));
    r.add(Action::new("file.save_picture", "Save picture", icon_or("file.save_picture", "view.shaded"), crate::picture_export::KEY,
        "a picture of the selected parts (else of all that are shown) or an atlas of many parts with their names, as a PNG file into the folder exports (commands picture file, picture atlas file)"));
    r.add(Action::new("look.theme", "Theme", "look.theme", '~',
        "light or dark colors")
        .lit(|a: &App| a.set.s("view.theme") == "light"));
    r.add(Action::new("look.settings", "Settings", "look.settings", '\u{e010}',
        "the settings window: switch materials, thicknesses, threads and fasteners on or off, add rows, change the settings of the program"));
    r.add(Action::new("help.whats_new", "What is new", "sys.info", crate::whats_new::KEY,
        "what this version added and changed (at the start it is shown once after an update: setting start.whats_new)"));
    r.add(Action::new("sketch.new", "New", "sketch.new", '+',
        "a new sketch; it asks how and where: on a plane or a flat face, at a distance from one, by a point and a direction, through three points, by numbers, through the axis of a cylinder"));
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
        "click a line, an arc, a circle or a corner: drag it, Delete it, or Move it by a typed way")
        .lit(|a: &App| a.tool == Tool::Select));
    r.add(Action::new("sketch.line", "Line", "sketch.line", 'l',
        "click points or type lengths and angles; arcs: Space, or the tabs at the right; a click on the first point closes the outline, Enter ends the chain as it is, open")
        .lit(|a: &App| a.tool == Tool::Line));
    crate::touching::actions().into_iter().for_each(|a| r.add(a));
    r.add(Action::new("sketch.rect", "Rectangle", "sketch.rect", 'r',
        "click two opposite corners, or the center and a corner (the tabs at the right); width and height can be typed")
        .lit(|a: &App| a.tool == Tool::Rect));
    r.add(Action::new("sketch.circle", "Circle", "sketch.circle", 'c',
        "click the center, then a point of the rim; or two or three points of the circle (the tabs at the right); the size can be typed")
        .lit(|a: &App| a.tool == Tool::Circle));
    r.add(Action::new("sketch.polygon", "Polygon", "sketch.polygon", 'y',
        "a regular polygon: click the center, then drag or click; the size across the flats, across the corners or by a side (the tabs at the right), sides and turn can be typed")
        .lit(|a: &App| a.tool == Tool::Hex));
    r.add(Action::new("sketch.spline", "Spline", "draw.spline", crate::curve_tool::SPLINE_KEY,
        "a smooth curve: click its points; the first point again closes it, Enter ends it open; Space instead of the click on the end of a line goes on from it without a corner (setting keys.smooth_end). Ellipse, parabola and conic: the corner of the button, or the command")
        .lit(|a: &App| a.tool == Tool::Spline));
    r.add(Action::new("helper.parallel", "Parallel", "helper.parallel", 'q',
        "click a line, then the point a parallel helper line goes through; or type its distance and press Enter, it goes to the side of the mouse")
        .lit(|a: &App| a.tool == Tool::Parallel));
    r.add(Action::new("helper.square", "Square", "helper.square", 'w',
        "click a line, then the point a helper line square to it goes through")
        .lit(|a: &App| a.tool == Tool::Square));
    r.add(Action::new("helper.angle", "At angle", "helper.angle", 't',
        "click a line, then a point, then type the angle and press Enter")
        .lit(|a: &App| a.tool == Tool::Angle));
    r.add(Action::new("sketch.round", "Round corner", "sketch.fillet", crate::corner_tool::ROUND_KEY,
        "rounds corners of the sketch: type the radius, press Enter, then click the corners where two straight lines meet")
        .lit(|a: &App| a.tool == Tool::Round));
    r.add(Action::new("sketch.mirror", "Mirror", "sketch.mirror", crate::mirror_tool::MIRROR_KEY,
        "copies of the picked lines, arcs, circles and helper lines, mirrored about a line: click the straight line or the helper line. With nothing picked: click the pieces first, then Enter. The copies are free, nothing ties them to the originals")
        .lit(|a: &App| a.tool == Tool::Mirror));
    // the icon is a stand-in (the icon worker draws "aux"): "parallel" for now
    r.add(Action::new("sketch.auxiliary", "Auxiliary", "sketch.aux", '\u{e020}',
        "auxiliary: with lines or circles selected (click, Shift+click adds) it makes them auxiliary, short dashes and never part of an outline, or real again; with nothing selected it switches the drawing mode: the next lines, rectangles and circles are auxiliary (aux mode on|off)")
        .lit(|a: &App| a.aux_mode));
    r.add(Action::new("aids.grid", "Grid", "aids.grid", 'g',
        "show or hide the grid of the sketch plane")
        .lit(|a: &App| a.grid));
    r.add(Action::new("aids.snap", "Snap", "aids.snap", 'b',
        "the mouse sticks to points, helper lines and the grid; hold Shift to switch it off for a moment")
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
        "cut edges off flat: the selected ones, or click them while the panel is open; type the size; two equal legs, two different ones, or a leg and an angle; the chamfer is a step of the part and can be changed or taken away later")
        .lit(|a: &App| a.rounding().is_some_and(|f| f.cut.is_some()))
        .usable(crate::ribbon_more::has_part));
    r.add(Action::new("model.fillet", "Fillet", "model.edge_fillet", crate::fillet_panel::KEY,
        "round edges: the selected ones, or click them while the panel is open; type the radius; the fillet is a step of the part and can be changed or taken away later")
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
    r.add(Action::new("view.show_axes", "Axes", icon_or("show.axes", "view.up_axis"), '\u{e0d4}',
        "the axes of the world shown or hidden (command set view.show_axes on|off)")
        .lit(|a: &App| a.shows(crate::mends::SHOW_AXES)));
    r.add(Action::new("view.show_sizes", "Sizes", icon_or("show.sizes", "sketch.dimension"), '\u{e0d5}',
        "the numbers of the sizes on a sketch shown or hidden (command set view.show_sizes on|off)")
        .lit(|a: &App| a.shows(crate::mends::SHOW_SIZES)));
    r.add(Action::new("view.show_sketches", "Sketches", icon_or("show.sketches", "tree.sketch_in_part"), '\u{e0d6}',
        "the sketches among the bodies shown or hidden; the one you draw in is always shown (command set view.show_sketches on|off)")
        .lit(|a: &App| a.shows(crate::mends::SHOW_SKETCHES)));
    r.add(Action::new("view.show_aux", "Aux lines", icon_or("show.aux", "sketch.aux"), '\u{e0d7}',
        "auxiliary, center and helper lines shown or hidden (command set view.show_aux on|off)")
        .lit(|a: &App| a.shows(crate::mends::SHOW_AUX)));
    r.add(Action::new("view.mesh_lines", "Mesh", icon_or("show.wire", "view.wire"), '\u{e03d}',
        "draw the triangles over the bodies: those of an STL file, once more: those of the picture, once more: none (command set view.mesh_lines off|stl|screen)")
        .lit(|a: &App| a.mesh_lines().is_some()));
    r.add(Action::new("new.part", "Part", "tree.part", 'p',
        "a new empty part; it becomes the active one, and the next body pulled from a sketch goes into it"));
    r.add(Action::new("new.assembly", "Assembly", "tree.assembly", 'a',
        "a new assembly; new parts go into it until another place is chosen in the tree"));
    r.add(Action::new("view.at_sketch", "At sketch", "view.at_sketch", 'f',
        "look straight at the plane of the open sketch"));
    r.add(Action::new("view.corner", "Corner", "view.corner", 'h',
        "the view from the front, the right and above"));
    r.add(Action::new("view.fit", "Fit", "view.fit", 'x',
        "show the whole active part; everything that is shown: command view fit all, or Fit all in the list beside it"));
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

    crate::forms_core::register(r);
    // what a selection takes in the open sketch (select_way.rs)
    use crate::select_way::{Take, KEYS};
    r.add(Action::new("sketch.take_all", "All", "util.select", KEYS[0],
        "a selection takes everything: real lines and helper lines (kept as the setting sketch.select_kind)")
        .lit(|a: &App| a.take_way() == Take::All));
    r.add(Action::new("sketch.take_real", "Real lines", "sketch.line.a", KEYS[1],
        "a frame, a click and Ctrl + click take drawn lines, arcs and circles only; no helper or auxiliary line (kept until another of the three is pressed)")
        .lit(|a: &App| a.take_way() == Take::Real));
    r.add(Action::new("sketch.take_helper", "Helper lines", "sketch.aux.a", KEYS[2],
        "a frame, a click and Ctrl + click take helper lines and auxiliary lines only (kept until another of the three is pressed)")
        .lit(|a: &App| a.take_way() == Take::Helper));
    r.add(Action::new("sketch.select_real", "Select real lines", "sketch.chain.a", KEYS[3],
        "every drawn line, arc and circle of the open sketch is selected at once; no helper or auxiliary line (command sketch select real)"));

    // functions that only other sets than default place (0.0.45): the default set stays as it was
    r.add(Action::new("edit.delete", "Delete", icon_or("util.delete", "tree.error_row"), '\x7f',
        "delete the row that was clicked last (Undo brings it back)")
        .usable(crate::ribbon_more::picked_or_drawn));
    r.add(Action::new("rows.copy", "Copy", icon_or("struct.copy", "model.copy"), '\u{e030}',
        "a copy of the selected rows: a part of its own, no tie to the first; of an assembly: its tree with instances of its parts (command copy)")
        .usable(crate::ribbon_more::selected));
    // what only a typed command reached before 0.0.77 (menus.rs, hole_panel.rs, drawing.rs, command_line.rs)
    use crate::menus as m;
    r.add(Action::new("model.hole", "Hole", "model.hole", crate::hole_panel::KEY,
        "a hole: click its place on a flat face, type its size, the depth or right through, countersink, counterbore, rounded or chamfered mouth, the distances from two edges (command negative hole); or the hole this part cuts into others (command hole)")
        .lit(|a: &App| a.holing().is_some()));
    r.add(Action::new("combine.negative", "Negative", icon_or("combine.negative", "combine.cut"), m::NEGATIVE_KEY,
        "the selected body takes material away from another part and stays a row: move, change or repeat it and the cut follows; two selected: the first is cut by the others (command negative)")
        .usable(crate::ribbon_more::selected));
    r.add(Action::new("combine.negative_off", "End negative", icon_or("combine.negative_off", "ui.row_remove"), m::NEGATIVE_OFF_KEY,
        "the selected negative body cuts nothing any more and is an ordinary part again (command negative off)")
        .usable(crate::ribbon_more::selected));
    r.add(Action::new("sketch.mark", "Mark", "sketch.mark", crate::drawing::MARK_KEY,
        "a named point in the open sketch (M1, M2 ...): bolts are fixed on it and parts are joined by it (command mark)")
        .lit(|a: &App| a.tool == Tool::Mark));
    r.add(Action::new("ties.fix", "Fix", icon_or("struct.fix", "tree.fixed"), m::FIX_KEY,
        "the selected row (a bolt, a part) goes with its origin onto a mark of another part and follows it; once more: free again (command fix)")
        .usable(crate::ribbon_more::selected));
    r.add(Action::new("ties.join", "Join", icon_or("struct.join", "model.place"), m::JOIN_KEY,
        "the selected part is moved so that its mark lies on the axis through a mark of another part, and follows it; once more: free again (command join)")
        .usable(crate::ribbon_more::selected));
    r.add(Action::new("file.save_stl_all", "All as STL", "file.save_stl_all", m::STL_ALL_KEY,
        "every shown part at its place in one STL file, without negative bodies and cutting tools (command stlall)"));
    r.add(Action::new("print.as_placed", "As placed", icon_or("print.pose", "model.place"), m::STL_POSE_KEY,
        "how Save STL writes ONE part: lit = as it stands in the project, moved and turned; not lit = in its own coordinates, upright as it was built (setting stl.pose own|project)")
        .lit(|a: &App| a.stl_placed()));
    r.add(Action::new("print.up", "Z is up", "view.up_axis", m::UP_KEY,
        "which axis of the project points up: lit = Z (as in slicers), not lit = Y (command up axis z|y)")
        .lit(|a: &App| a.project.up == 'z'));
    r.add(Action::new("file.save_full", "Save .cdg", "file.save_full", m::SAVE_FULL_KEY,
        "the project under a name as a full file: the formula, the finished bodies and a picture (command save file x.cdg)"));
    r.add(Action::new("code.panel", "Code", icon_or("file.code", "sys.command"), crate::code_panel::KEY,
        "the code (.cdc) that was run last: its text, the line of an error, what it printed; it runs again when an editor writes the file (File > Open takes a .cdc)")
        .lit(|a: &App| crate::code::held(&a.code).ui.open));
    r.add(Action::new("code.again", "Run code", icon_or("file.code_run", "edit.repeat"), crate::code_panel::AGAIN,
        "reads the file of the code again and runs it: the project becomes what it makes now"));
    r.add(Action::new("sys.command_line", "Commands", icon_or("util.command", "sys.command"), crate::command_line::KEY,
        "the command line at the bottom of the window: every command can be typed there (Up: the lines before; the answer stands in the status line)")
        .lit(|a: &App| a.cline.open));
    r.add(Action::new("rows.array", "Array", "tree.array", crate::array_panel::KEY,
        "the selected part, assembly or array repeated in a line, a grid, around an axis, on a helix or along an edge; a part that cuts others cuts in every place; count and steps can be changed later (command array)"));
    r.add(Action::new("tool.mirror", "Mirror body", icon_or("model.mirror_body", "combine.mirror"), crate::mirror_panel::KEY,
        "mirror the part about a flat face, a plane, a sketch or a straight edge: joined with its image into one body, the other half replaced by the image, or the image as a new part (command mirror join|replace|part)")
        .lit(|a: &App| a.mirroring().is_some()));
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
    r.place("File", "Project", "file.save");
    r.place("File", "Project", "file.save_as");
    r.place("File", "Part", "file.save_part");
    r.place("File", "Part", "file.insert_part");
    r.place("File", "File", "file.open_step");
    r.place("File", "File", "file.save_step");
    r.place("File", "File", "file.save_stl");
    r.place("File", "File", "file.save_picture");
    r.place("File", "Look", "look.theme");
    r.place("File", "Look", "look.settings");
    r.place("File", "Help", "help.whats_new");
    r.place_small("Sketch", "Sketch", "sketch.xy");
    r.place_small("Sketch", "Sketch", "sketch.xz");
    r.place_small("Sketch", "Sketch", "sketch.yz");
    r.place_small("Sketch", "Sketch", "sketch.new");
    r.place_small("Sketch", "Plane", "plane.xy");
    r.place_small("Sketch", "Plane", "plane.yz");
    r.place_small("Sketch", "Plane", "plane.xz");
    r.place("Sketch", "Draw", "sketch.select");
    r.place("Sketch", "Draw", "sketch.line");
    r.place("Sketch", "Draw", "sketch.rect");
    r.place("Sketch", "Draw", "sketch.circle");
    r.place_small("Sketch", "Draw", "sketch.polygon");
    r.place_small("Sketch", "Draw", "sketch.spline");
    r.place_small("Sketch", "Helper lines", "helper.parallel");
    r.place_small("Sketch", "Helper lines", "helper.square");
    r.place_small("Sketch", "Helper lines", "helper.angle");
    r.place_small("Sketch", "Helper lines", "sketch.auxiliary");
    r.place_small("Sketch", "Helper lines", "sketch.mark");
    r.place_small("Sketch", "Aids", "aids.grid");
    r.place_small("Sketch", "Aids", "aids.snap");
    r.place("Sketch", "Make", "sketch.extrude");
    r.place("Sketch", "Make", "sketch.revolve");
    r.place_small("Sketch", "View", "sketch.look_at");
    r.place_small("Sketch", "View", "sketch.section");
    r.place_small("Sketch", "Edit", "edit.undo");
    r.place_run_small("Sketch", "Edit", "sketch.clear", "macro clear-sketch");
    r.place_small("Sketch", "Edit", "sketch.mirror");
    r.place("Model", "Sketch", "sketch.new");
    r.place("Model", "Model", "model.extrude");
    r.place("Model", "Model", "model.revolve");
    r.place("Model", "Model", "model.chamfer");
    r.place("Model", "Model", "model.fillet");
    r.place("Model", "Model", "model.hole");
    r.place("Model", "Combine", "combine.fuse");
    r.place("Model", "Combine", "combine.cut");
    r.place("Model", "Combine", "combine.common");
    r.place("Model", "Combine", "combine.mirror");
    r.place_small("Model", "Combine", "tool.mirror");
    r.place("Model", "Part", "model.material");
    r.place("Model", "Model", "model.move");
    r.place("Model", "Inspect", "tool.measure");
    r.place_small("Model", "Inspect", "inspect.measure");
    r.place_small("Model", "Inspect", "inspect.angle");
    r.place_small("Model", "Inspect", "view.section");
    r.place("Model", "Edit", "edit.undo");
    r.place("Structure", "New", "new.part");
    r.place_run("Structure", "New", "new.assembly", "macro new-assembly");
    r.place("Structure", "Model", "model.move");
    r.place("Structure", "Repeat", "rows.array");
    r.place_small("Structure", "Repeat", "tool.chain");
    r.place_small("Structure", "Repeat", "tool.copy");
    r.place_small("Structure", "Repeat", "combine.negative");
    r.place_small("Structure", "Repeat", "combine.negative_off");
    r.place_small("Structure", "Ties", "ties.fix");
    r.place_small("Structure", "Ties", "ties.join");
    r.place_small("Structure", "Rows", "tool.place");
    r.place_small("Structure", "Rows", "tool.properties");
    r.place_small("Structure", "Rows", "tool.replace");
    r.place("Print", "Check", "print.up");
    r.place("Print", "STL", "file.save_stl");
    r.place("Print", "STL", "file.save_stl_all");
    r.place("Print", "STL", "print.as_placed");
    r.place("View", "Look", "view.at_sketch");
    r.place("View", "Look", "view.corner");
    r.place("View", "Look", "view.fit");
    r.place("View", "Look", "view.section");
    r.place_small("View", "Show", "view.show_axes");
    r.place_small("View", "Show", "view.show_sizes");
    r.place_small("View", "Show", "view.show_sketches");
    r.place_small("View", "Show", "view.show_aux");
    r.place("View", "Detail", "detail.holes");
    r.place("View", "Detail", "detail.sinks");
    r.place("View", "Detail", "detail.chamfers");
    r.place("View", "Tell", "tool.lists");
    r.place("View", "Tell", "tool.program");
    r.place("View", "Tell", "sys.command_line");

    // default macros: plain sequences of commands that default buttons run (written to the folder
    // macros when it lacks a file of the name)
    r.macro_file("new-assembly", "# a new assembly; new parts go into it until another place is chosen in the tree\nassembly\n");
    r.macro_file("clear-sketch", "# empty the open sketch, then the sketch tools (the rectangle) are on again\nclear\nui sketch.rect\n");
    r.macro_file("mirror-copy", "# a copy of the selected part (else of the active part), mirrored in the plane XY of the world\n# {selected} and {last} are filled in: the selected row, and the newest row (the copy)\ncopy row {selected}\nmirror plane xy row {last}\n");
}

/// the corner menus of the default set: the same tool with other input, or the tools beside it
pub(crate) fn default_menu(run: &str, tab: &str, group: &str) -> Vec<crate::ribbon::Entry> {
    use crate::ribbon_direct::{line, ui_line, way_line};
    let side = |label: &str, word: &str| line(label, &format!("way.view_{word}"), &format!("the view from the {word}, the up axis of the project up (command view {word})"), &format!("view {word}"));
    let lines = match run {
        "ui model.extrude" | "ui sketch.extrude" => vec![
            ui_line("Extrude", "model.extrude"),
            line("Extrude with a draft of 5 deg", "model.extrude_angle", "the open sketch pulled to the default height, the walls leaning inward by 5 degrees (command extrude angle 5)", "extrude angle 5"),
            line("Extrude twisted by 30 deg", "model.extrude_twist", "the open sketch pulled to the default height, turning by 30 degrees (command extrude twist 30)", "extrude twist 30"),
            ui_line("Revolve", "model.revolve"),
            ui_line("Loft through sketches", "tool.loft"),
            ui_line("Sweep along a path", "tool.sweep"),
        ],
        // (the default window is 1200 wide: a button more in the tab Model would push Undo out)
        "ui model.chamfer" => vec![ui_line("On edges", "model.chamfer"), way_line("By faces or a point", "tool.edges", "way.chamfer_faces"), ui_line("Cone cut", "model.conecut")],
        "ui model.fillet" => vec![ui_line("On edges", "model.fillet"), way_line("By faces or a point", "tool.edges", "way.fillet_faces"), ui_line("Shell: make hollow", "tool.shell"), ui_line("Rod, tube, hole by points", "tool.along")],
        "ui sketch.line" => std::iter::once(ui_line("Line / Arc", "sketch.line")).chain(crate::touching::BUTTONS.map(|b| ui_line(b.2, b.1))).collect(),
        // (buttons of their own pushed Undo out of a window of 1200; the three are also at the right while Select is on)
        "ui sketch.select" => vec![ui_line("Select", "sketch.select"), ui_line("All", "sketch.take_all"), ui_line("Real lines", "sketch.take_real"), ui_line("Helper lines", "sketch.take_helper"), ui_line("Select real lines", "sketch.select_real")],
        "ui sketch.new" => vec![ui_line("New sketch", "tool.new_sketch"), ui_line("On a plane by numbers", "tool.plane")],
        "ui sketch.spline" => vec![ui_line("Spline through points", "sketch.spline"), way_line("Ellipse, parabola, conic", "tool.curves", "way.conic"), ui_line("Offset, outline of a stroke", "tool.offset"), ui_line("Text", "tool.text")],
        "ui tool.measure" => vec![ui_line("Measure", "tool.measure"), way_line("Distances, box, compare", "tool.distance", "way.distances")],
        // (a button of its own pushed the tab Sketch out of a window of 1200)
        "ui sketch.mirror" => vec![ui_line("Mirror", "sketch.mirror"), ui_line("Round corner", "sketch.round")],
        "ui helper.parallel" => vec![ui_line("Parallel to a line", "helper.parallel"), way_line("Level, upright, center lines", "tool.helper", "way.helper_level")],
        "ui file.open" => vec![ui_line("Open", "file.open"), ui_line("Code (.cdc)", "code.panel"), ui_line("Parameters", "tool.parameters"), ui_line("Run the code again", "code.again")],
        "ui tool.properties" => vec![ui_line("Properties", "tool.properties"), ui_line("Parameters", "tool.parameters")],
        "ui file.open_step" => vec![ui_line("Open STEP", "file.open_step"), way_line("With a name, one part or tree", "tool.step", "way.step_named"), ui_line("Mesh for reference (STL)", "tool.mesh"), way_line("Part from a closed mesh (STL)", "tool.recognise", "way.mesh_part")],
        "ui fasteners.panel" => vec![ui_line("Standard part", "fasteners.panel"), ui_line("Thread tag", "tool.thread")],
        "ui vase.panel" => vec![ui_line("Vase", "vase.panel"), way_line("Radius, from a sketch, list", "tool.vase", "way.vase_more")],
        "ui gears.panel" => vec![ui_line("Gear", "gears.panel"), way_line("Tooth shape, pair, list", "tool.gears", "way.gear_pair")],
        "ui profiles.panel" => vec![ui_line("Profile", "profiles.panel"), way_line("Cut list, norms, on / off", "tool.profiles", "std.size_table")],
        "ui combine.fuse" => vec![way_line("All ways, take back", "tool.combine", "way.combine_all"), ui_line("Fuse", "combine.fuse"), ui_line("Cut", "combine.cut"), ui_line("Common", "combine.common")],
        "ui file.save_as" => vec![ui_line("Save as", "file.save_as"), ui_line("Full file (.cdg)", "file.save_full")],
        // (as a button of its own it pushed Undo out of a window of 1200)
        "ui combine.mirror" => vec![ui_line("Join, replace half, new part", "tool.mirror"), ui_line("Mirror", "combine.mirror"), line("Mirror copy", "combine.mirror_copy", crate::ribbon_direct::MIRROR_COPY, "macro mirror-copy")],
        "ui file.save_step" => vec![ui_line("Save STEP", "file.save_step"), ui_line("Save STL", "file.save_stl"), ui_line("All as STL", "file.save_stl_all"), ui_line("Save part", "file.save_part")],
        "ui view.fit" => vec![ui_line("Fit", "view.fit"), line("Fit all", "way.fit_all", "everything that is shown into the window, whichever part is active (command view fit all)", "view fit all"), ui_line("At sketch", "view.at_sketch"), ui_line("Corner", "view.corner"),
            side("Front", "front"), side("Back", "back"), side("Left", "left"), side("Right", "right"), side("Top", "top"), side("Bottom", "bottom"),
            line("Last", "view.last", "back to the view before the last view command (command view last)", "view last"), line("Flip", "view.flip", "look from behind (command view flip)", "view flip")],
        _ => vec![],
    };
    lines.into_iter().map(|l| crate::ribbon::Entry { tab: tab.to_string(), group: group.to_string(), ..l }).collect()
}

/// lines of the menus of the set default that had the picture of another line up to 0.0.106: (the
/// command of the button, the command of the line, the picture of before). A set file holds the
/// pictures it was written with, so the new one has to be put in when the file is read
const OLD_LINE_PICTURES: [(&str, &str, &str); 19] = [
    ("ui model.chamfer", "ui tool.edges", "model.edge_fillet"),
    ("ui model.fillet", "ui tool.edges", "model.edge_fillet"),
    ("ui sketch.spline", "ui tool.curves", "draw.spline"),
    ("ui tool.measure", "ui tool.distance", "inspect.measure"),
    ("ui helper.parallel", "ui tool.helper", "helper.parallel"),
    ("ui file.open_step", "ui tool.step", "file.import"),
    ("ui file.open_step", "ui tool.recognise", "tree.mesh"),
    ("ui vase.panel", "ui tool.vase", "std.vase"),
    ("ui gears.panel", "ui tool.gears", "std.gear"),
    ("ui profiles.panel", "ui tool.profiles", "std.profile"),
    ("ui combine.fuse", "ui tool.combine", "combine.fuse"),
    ("ui view.fit", "view front", "view.corner"),
    ("ui view.fit", "view back", "view.corner"),
    ("ui view.fit", "view left", "view.corner"),
    ("ui view.fit", "view right", "view.corner"),
    ("ui view.fit", "view top", "view.corner"),
    ("ui view.fit", "view bottom", "view.corner"),
    ("ui view.fit", "view last", "undo"),
    ("ui view.fit", "view flip", "view.corner"),
];

/// a line of a menu of the button that runs `button`: an old picture gives way to the one of now
pub(crate) fn renew_picture(button: &str, line: &mut crate::ribbon::Entry) {
    let old = OLD_LINE_PICTURES.iter().any(|o| o.0 == button && o.1 == line.run && o.2 == line.icon);
    if let Some(now) = old.then(|| default_menu(button, &line.tab, &line.group).into_iter().find(|m| m.run == line.run)).flatten() {
        line.icon = now.icon;
    }
}
