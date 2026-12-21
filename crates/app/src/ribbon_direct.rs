// the built-in ribbon set "direct": tabs and groups laid out like a direct-modeling CAD (big
// buttons for the main tools, small ones three in a column, the names of the groups in a strip
// under them). The pictures are our own (icons.rs); every button runs a CADaster action or
// command line, and a function CADaster does not have yet stands there as `soon` (dimmed, a
// click says "not built yet"). The sheet-metal add-on is off in this set: none of its buttons.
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
        out.push(Entry { tab: tab.into(), group: group.into(), label: label.into(), icon: a.icon.into(), tip: a.tip.into(), run: format!("ui {id}"), off: false, size, soon: false });
    }
}

/// a row with a command line of its own
pub(crate) fn run(out: &mut Vec<Entry>, tab: &str, group: &str, label: &str, icon: &str, tip: &str, line: &str, size: Size) {
    out.push(Entry { tab: tab.into(), group: group.into(), label: label.into(), icon: icon.into(), tip: tip.into(), run: line.into(), off: false, size, soon: false });
}

/// a row of a function that is not built yet
pub(crate) fn soon(out: &mut Vec<Entry>, tab: &str, group: &str, label: &str, icon: &str, what: &str, size: Size) {
    out.push(Entry { tab: tab.into(), group: group.into(), label: label.into(), icon: icon.into(), tip: format!("not built yet: {what}"), run: String::new(), off: false, size, soon: true });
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
    ui(o, t, "Draw", "sketch.line", Row);
    ui(o, t, "Draw", "sketch.rect", Row);
    ui(o, t, "Draw", "sketch.circle", Row);
    ui(o, t, "Draw", "sketch.polygon", Large);
    ui(o, t, "Draw", "sketch.select", Icon);
    soon(o, t, "Draw", "Arc", "sketch.arc", "an arc through three points", Icon);
    ui(o, t, "Draw", "sketch.auxiliary", Icon);
    ui(o, t, "Draw", "helper.parallel", Icon);
    ui(o, t, "Draw", "helper.square", Icon);
    ui(o, t, "Draw", "helper.angle", Icon);
    ui(o, t, "Draw", "aids.grid", Icon);
    ui(o, t, "Draw", "aids.snap", Icon);
    ui(o, t, "Draw", "sketch.new", Icon);
    soon(o, t, "Modify 2D", "Move/Stretch", "sketch.move", "move or stretch lines of the sketch", Large);
    soon(o, t, "Modify 2D", "Diameter", "sketch.diameter", "a diameter set on a circle as a size", Row);
    soon(o, t, "Modify 2D", "Trim", "sketch.trim", "cut a line at its crossings", Row);
    run(o, t, "Modify 2D", "Clear", "sketch.clear", CLEAR, "macro clear-sketch", Row);
    ui(o, t, "Modify 2D", "plane.xy", Icon);
    ui(o, t, "Modify 2D", "plane.yz", Icon);
    ui(o, t, "Modify 2D", "plane.xz", Icon);
    ui_as(o, t, "Model", "model.extrude", "Pull", Large);
    ui(o, t, "Model", "combine.fuse", Row);
    ui(o, t, "Model", "combine.cut", Row);
    ui(o, t, "Model", "combine.common", Row);
    soon(o, t, "Model", "Remove", "ui.row_remove", "remove faces and let the body close over them", Row);
    soon(o, t, "Model", "Imprint", "sketch.on_face", "press the lines of a sketch into a face", Row);
    ui(o, t, "Model", "model.revolve", Row);
    ui(o, t, "Modify 3D", "model.move", Large);
    ui(o, t, "Modify 3D", "combine.mirror", Icon);
    run(o, t, "Modify 3D", "Mirror copy", "combine.mirror_copy", MIRROR_COPY, "macro mirror-copy", Icon);
    ui(o, t, "Modify 3D", "model.material", Icon);
    soon(o, t, "Engineering", "Blend", "model.edge_fillet", "round an edge", Row);
    ui(o, t, "Engineering", "model.chamfer", Row);
    soon(o, t, "Engineering", "Taper", "model.extrude_angle", "tilt faces by an angle", Row);
    ui(o, t, "Utilities", "inspect.measure", Icon);
    ui(o, t, "Utilities", "view.section", Icon);
    ui(o, t, "Utilities", "edit.undo", Icon);
    ui(o, t, "Utilities", "view.at_sketch", Icon);
    ui(o, t, "Utilities", "view.corner", Icon);
    ui(o, t, "Utilities", "view.fit", Icon);
    ui(o, t, "Utilities", "new.standard", Icon);
    ui(o, t, "Utilities", "look.theme", Icon);
    ui(o, t, "Utilities", "look.settings", Icon);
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
    ui(o, t, "Make", "model.revolve", Large);
    ui(o, t, "Edges", "model.chamfer", Row);
    soon(o, t, "Edges", "Blend", "model.edge_fillet", "round an edge", Row);
    soon(o, t, "Edges", "Taper", "model.extrude_angle", "tilt faces by an angle", Row);
    soon(o, t, "More", "Shell", "model.shell", "hollow a body to a wall thickness", Row);
    soon(o, t, "More", "Pattern", "model.pattern_row", "copies of a feature in a row or a circle", Row);
    soon(o, t, "More", "Hole", "model.hole", "a drilled hole on a face", Row);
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
    // Applications: the place of the add-ons. In this set the sheet-metal add-on is OFF (the
    // owner's rule for this set): none of its buttons stands here, only the way to the settings
    let t = "Applications";
    ui(o, t, "Add-ons", "look.settings", Large);
    v
}
