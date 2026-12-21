// the built-in ribbon set "direct": tabs and groups laid out like a direct-modeling CAD (big
// buttons for the main tools, small ones three in a column, the names of the groups in a strip
// under them). The pictures are our own (icons.rs); every button runs a CADaster action or
// command line, and a function CADaster does not have yet stands there as `soon` (dimmed, a
// click says "not built yet"). Small extras that would only crowd a group live in the corner
// menu of the fitting tool. The rows of the core only: an add-on that is on puts its own tab
// into the set (addons/<name>/ribbon.rs, ribbon_addons.rs), the sheet-metal one "Sheet Metal"
// right after File.
use crate::ribbon::{registry, Captions, Entry, SetLook, Size};

/// the look of the set: captions in a strip, room for three small rows
pub(crate) const LOOK: SetLook = SetLook { captions: Captions::Strip, height: Some(116.0) };

/// a row that runs one built-in action, with the label of the action
pub(crate) fn ui(out: &mut Vec<Entry>, tab: &str, group: &str, id: &str, size: Size) {
    if let Some(a) = registry().action(id) {
        ui_as(out, tab, group, id, a.label, size);
    }
}

/// a row that runs one built-in action, with a label of its own
pub(crate) fn ui_as(out: &mut Vec<Entry>, tab: &str, group: &str, id: &str, label: &str, size: Size) {
    if let Some(a) = registry().action(id) {
        out.push(Entry { tab: tab.into(), group: group.into(), label: label.into(), icon: a.icon.into(), tip: a.tip.into(), run: format!("ui {id}"), size, ..Default::default() });
    }
}

/// a row with a command line of its own
pub(crate) fn run(out: &mut Vec<Entry>, tab: &str, group: &str, label: &str, icon: &str, tip: &str, line: &str, size: Size) {
    out.push(Entry { tab: tab.into(), group: group.into(), label: label.into(), icon: icon.into(), tip: tip.into(), run: line.into(), size, ..Default::default() });
}

/// a row of a function that is not built yet
pub(crate) fn soon(out: &mut Vec<Entry>, tab: &str, group: &str, label: &str, icon: &str, what: &str, size: Size) {
    out.push(Entry { tab: tab.into(), group: group.into(), label: label.into(), icon: icon.into(), tip: format!("not built yet: {what}"), soon: true, size, ..Default::default() });
}

/// a line of a corner menu with a command line
pub(crate) fn line(label: &str, icon: &str, tip: &str, run: &str) -> Entry {
    Entry { label: label.into(), icon: icon.into(), tip: tip.into(), run: run.into(), size: Size::Row, ..Default::default() }
}

/// a line of a corner menu that runs one built-in action (its icon and tip)
pub(crate) fn ui_line(label: &str, id: &str) -> Entry {
    let a = registry().action(id);
    line(label, a.map_or("cube", |a| a.icon), a.map_or("", |a| a.tip), &format!("ui {id}"))
}

/// a line of a corner menu of a function that is not built yet
pub(crate) fn soon_line(label: &str, icon: &str, what: &str) -> Entry {
    Entry { label: label.into(), icon: icon.into(), tip: format!("not built yet: {what}"), soon: true, size: Size::Row, ..Default::default() }
}

/// the corner menu of the row made last; its lines stand in the tab and group of that row
pub(crate) fn with_menu(out: &mut [Entry], lines: Vec<Entry>) {
    if let Some(e) = out.last_mut() {
        e.menu = lines.into_iter().map(|l| Entry { tab: e.tab.clone(), group: e.group.clone(), ..l }).collect();
    }
}

const WORKPLANE: &str = "a new plane at the origin with the axes of the world XY (command plane); new parts are sketched on it";
const ASSEMBLY: &str = "a new assembly; new parts go into it until another place is chosen in the tree (macro new-assembly)";
const MIRROR_COPY: &str = "a copy of the selected part, mirrored in the plane XY of the world (macro mirror-copy)";
const CLEAR: &str = "empty the open sketch (macro clear-sketch)";

/// the rows of the set
pub(crate) fn rows() -> Vec<Entry> {
    use Size::{Icon, Large, Row};
    let mut v = vec![];
    let o = &mut v;
    // File
    let t = "File";
    ui(o, t, "Project", "file.new", Large);
    ui(o, t, "Project", "file.open", Large);
    ui(o, t, "Project", "file.save_as", Large);
    with_menu(o, vec![ui_line("Save as", "file.save_as"), ui_line("Save part", "file.save_part"), ui_line("Save STEP", "file.save_step"), ui_line("Save STL", "file.save_stl")]);
    ui(o, t, "Part", "file.save_part", Row);
    ui(o, t, "Part", "file.insert_part", Row);
    ui(o, t, "Export", "file.save_step", Row);
    ui(o, t, "Export", "file.save_stl", Row);
    ui(o, t, "Look", "look.theme", Row);
    ui(o, t, "Look", "look.settings", Row);
    // Modeling: the tab of the picture
    let t = "Modeling";
    run(o, t, "New", "Workplane", "new.plane", WORKPLANE, "plane", Row);
    ui(o, t, "New", "new.part", Row);
    run(o, t, "New", "Assembly", "tree.assembly", ASSEMBLY, "macro new-assembly", Row);
    ui_as(o, t, "Draw", "sketch.line", "Line", Row);
    with_menu(
        o,
        vec![
            ui_line("Line", "sketch.line"),
            ui_line("Auxiliary (switch)", "sketch.auxiliary"),
            ui_line("Helper: parallel", "helper.parallel"),
            ui_line("Helper: square", "helper.square"),
            ui_line("Helper: at angle", "helper.angle"),
            soon_line("Arc", "sketch.arc", "an arc through three points"),
        ],
    );
    ui_as(o, t, "Draw", "sketch.rect", "Rectangle", Row);
    with_menu(o, vec![ui_line("By two corners", "sketch.rect"), soon_line("From the centre", "sketch.rect", "a rectangle from its centre and a corner"), soon_line("Turned", "sketch.rect", "a rectangle at an angle")]);
    ui(o, t, "Draw", "sketch.circle", Row);
    with_menu(o, vec![ui_line("Centre and radius", "sketch.circle"), soon_line("Three points", "sketch.circle", "a circle through three points"), soon_line("Arc", "sketch.arc", "an arc through three points")]);
    ui(o, t, "Draw", "sketch.polygon", Large);
    with_menu(o, vec![ui_line("Polygon", "sketch.polygon"), ui_line("New sketch", "sketch.new"), soon_line("Point", "sketch.point", "a single point of the sketch")]);
    ui(o, t, "Draw", "sketch.select", Icon);
    ui(o, t, "Draw", "aids.grid", Icon);
    ui(o, t, "Draw", "aids.snap", Icon);
    soon(o, t, "Modify 2D", "Move/Stretch", "sketch.move", "move or stretch lines of the sketch", Large);
    soon(o, t, "Modify 2D", "Diameter", "sketch.diameter", "a diameter set on a circle as a size", Row);
    soon(o, t, "Modify 2D", "Trim", "sketch.trim", "cut a line at its crossings", Row);
    with_menu(o, vec![soon_line("Trim", "sketch.trim", "cut a line at its crossings"), soon_line("Extend", "sketch.extend", "lengthen a line to the next one"), soon_line("Offset", "sketch.offset", "an outline at a distance")]);
    run(o, t, "Modify 2D", "Clear", "sketch.clear", CLEAR, "macro clear-sketch", Row);
    ui_as(o, t, "Modify 2D", "plane.xy", "Plane", Icon);
    with_menu(o, vec![ui_line("To XY", "plane.xy"), ui_line("To YZ", "plane.yz"), ui_line("To XZ", "plane.xz")]);
    ui_as(o, t, "Model", "model.extrude", "Pull", Large);
    with_menu(
        o,
        vec![
            ui_line("Extrude", "model.extrude"),
            ui_line("Revolve", "model.revolve"),
            line("Extrude with a draft of 5 deg", "model.extrude_angle", "the open sketch pulled to the default height, the walls leaning inward by 5 degrees (command extrude angle 5)", "extrude angle 5"),
            line("Extrude twisted by 30 deg", "model.extrude_twist", "the first sketch pulled to the default height, turning by 30 degrees (command extrude twist 30)", "extrude twist 30"),
        ],
    );
    soon(o, t, "Model", "Remove", "ui.row_remove", "remove faces and let the body close over them", Row);
    ui_as(o, t, "Model", "combine.fuse", "Boolean", Row);
    with_menu(o, vec![ui_line("Fuse", "combine.fuse"), ui_line("Cut", "combine.cut"), ui_line("Common", "combine.common")]);
    soon(o, t, "Model", "Imprint", "sketch.on_face", "press the lines of a sketch into a face", Row);
    ui(o, t, "Modify 3D", "model.move", Large);
    with_menu(o, vec![ui_line("Move", "model.move"), ui_line("Mirror", "combine.mirror"), line("Mirror copy", "combine.mirror_copy", MIRROR_COPY, "macro mirror-copy")]);
    ui(o, t, "Modify 3D", "model.material", Icon);
    soon(o, t, "Engineering", "Blend", "model.edge_fillet", "round an edge", Row);
    ui(o, t, "Engineering", "model.chamfer", Row);
    soon(o, t, "Engineering", "Taper", "model.extrude_angle", "tilt faces by an angle", Row);
    ui(o, t, "Utilities", "inspect.measure", Icon);
    ui(o, t, "Utilities", "view.section", Icon);
    ui(o, t, "Utilities", "edit.undo", Icon);
    ui(o, t, "Utilities", "view.fit", Icon);
    with_menu(o, vec![ui_line("Fit", "view.fit"), ui_line("At sketch", "view.at_sketch"), ui_line("Corner", "view.corner")]);
    ui(o, t, "Utilities", "new.standard", Icon);
    ui(o, t, "Utilities", "look.settings", Icon);
    with_menu(o, vec![ui_line("Settings", "look.settings"), ui_line("Theme", "look.theme")]);
    // Structure
    let t = "Structure";
    ui(o, t, "New", "new.part", Large);
    run(o, t, "New", "Assembly", "tree.assembly", ASSEMBLY, "macro new-assembly", Large);
    ui(o, t, "New", "new.standard", Large);
    run(o, t, "Plane", "Workplane", "new.plane", WORKPLANE, "plane", Large);
    ui(o, t, "Arrange", "model.move", Row);
    ui(o, t, "Arrange", "combine.mirror", Row);
    run(o, t, "Arrange", "Mirror copy", "combine.mirror_copy", MIRROR_COPY, "macro mirror-copy", Row);
    // Feature
    let t = "Feature";
    ui(o, t, "Make", "model.extrude", Large);
    with_menu(o, vec![ui_line("Extrude", "model.extrude"), line("Draft 5 deg", "model.extrude_angle", "extrude angle 5", "extrude angle 5"), line("Twist 30 deg", "model.extrude_twist", "extrude twist 30", "extrude twist 30")]);
    ui(o, t, "Make", "model.revolve", Large);
    ui(o, t, "Edges", "model.chamfer", Row);
    soon(o, t, "Edges", "Blend", "model.edge_fillet", "round an edge", Row);
    soon(o, t, "Edges", "Taper", "model.extrude_angle", "tilt faces by an angle", Row);
    soon(o, t, "More", "Shell", "model.shell", "hollow a body to a wall thickness", Row);
    soon(o, t, "More", "Pattern", "model.pattern_row", "copies of a feature in a row or a circle", Row);
    with_menu(o, vec![soon_line("In a row", "model.pattern_row", "copies in a row"), soon_line("In a circle", "model.pattern_circle", "copies round an axis")]);
    soon(o, t, "More", "Hole", "model.hole", "a drilled hole on a face", Row);
    with_menu(o, vec![soon_line("Drilled", "model.hole", "a drilled hole"), soon_line("Countersunk", "model.countersink", "a countersunk hole"), soon_line("Counterbored", "model.counterbore", "a counterbored hole")]);
    // 3D Geometry
    let t = "3D Geometry";
    ui(o, t, "Sketch", "sketch.new", Large);
    ui(o, t, "Sketch", "sketch.look_at", Row);
    ui(o, t, "Sketch", "sketch.section", Row);
    ui(o, t, "Plane", "plane.xy", Row);
    ui(o, t, "Plane", "plane.yz", Row);
    ui(o, t, "Plane", "plane.xz", Row);
    run(o, t, "Plane", "Workplane", "new.plane", WORKPLANE, "plane", Row);
    ui(o, t, "Combine", "combine.fuse", Row);
    ui(o, t, "Combine", "combine.cut", Row);
    ui(o, t, "Combine", "combine.common", Row);
    // Analysis
    let t = "Analysis";
    ui(o, t, "Inspect", "inspect.measure", Large);
    ui(o, t, "Inspect", "view.section", Large);
    ui(o, t, "Detail", "detail.holes", Row);
    ui(o, t, "Detail", "detail.sinks", Row);
    ui(o, t, "Detail", "detail.chamfers", Row);
    // View
    let t = "View";
    ui(o, t, "Look", "view.at_sketch", Large);
    ui(o, t, "Look", "view.corner", Large);
    ui(o, t, "Look", "view.fit", Large);
    ui(o, t, "Show", "view.section", Row);
    ui(o, t, "Show", "aids.grid", Row);
    ui(o, t, "Show", "aids.snap", Row);
    ui(o, t, "Window", "look.theme", Row);
    ui(o, t, "Window", "look.settings", Row);
    // Applications: the place of the add-ons (they are switched in the settings window, page
    // Ribbon, button Add-ons; an add-on that is on brings its own tab)
    let t = "Applications";
    run(o, t, "Add-ons", "Add-ons", "sys.addon", "the settings window: page Ribbon, button Add-ons switches an add-on on or off", "ui look.settings", Large);
    v
}
