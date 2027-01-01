// the tabs Modeling, Structure and View of the set "direct" (docs/spec-ribbon-direct.md,
// sections 2, 3 and 4): every tool of the tables at its place, with its size and the lines of its
// menu. A tool CADaster has is mapped to its action or command; the rest is `soon` with a tip
// that says what it will do. The builders and the group Utilities are in ribbon_direct.rs.
use crate::ribbon::{Entry, Size};
use crate::ribbon_direct::{ic, line, list_row, main, more, run, soon, soon_line, ui, ui_as, ui_icon, ui_line, tab_line, utilities, way_line, with_menu, ASSEMBLY, MIRROR_COPY};

/// the three base sketches at the origin and, in the menu of the first, the other ways to make a sketch (a
/// sketch is its plane: there are no planes without one). `others`: with that menu (the tab
/// Modeling has no room for its arrow)
fn base_sketches(o: &mut Vec<Entry>, t: &str, g: &str, others: bool) {
    ui(o, t, g, "sketch.xy", Size::Row);
    main(o);
    let lines = vec![
        ui_line("XY at the origin", "sketch.xy"),
        ui_line("XZ at the origin", "sketch.xz"),
        ui_line("YZ at the origin", "sketch.yz"),
        ui_line("On a face, offset, 3 points", "sketch.new"),
        ui_line("By numbers, a direction", "tool.plane"),
    ];
    if others {
        with_menu(o, lines);
    }
    ui(o, t, g, "sketch.xz", Size::Row);
    ui(o, t, g, "sketch.yz", Size::Row);
}

/// the lines of a Position menu (Model > Position, Structure > Position)
fn position_lines() -> Vec<Entry> {
    vec![
        ui_line("Move", "model.move"),
        line("Turn 90 deg about Z", ic("model.turn", "model.move"), "the selected rows turn by 90 degrees about the axis Z through the origin (command turn angle 90)", "turn angle 90"),
        ui_line("Lay on XY", "plane.xy"),
        ui_line("Lay on YZ", "plane.yz"),
        ui_line("Lay on XZ", "plane.xz"),
        soon_line("Place by faces", ic("model.place", "model.move"), "a face of one part laid onto a face of another"),
    ]
}

/// the tab Modeling (pictures 5/6; picture 3 for the Palette, whose shapes are in the corner of
/// the group Draw: ribbon_direct::look)
pub(crate) fn modeling(o: &mut Vec<Entry>) {
    use Size::{Icon, Large, Row};
    let t = "Modeling";
    // New
    let g = "New";
    base_sketches(o, t, g, false);
    // (New > Sketch, as New > Part beside it: with the word New in it the tab did not fit into 1600 pixels)
    ui_as(o, t, g, "sketch.new", "Sketch", Row);
    ui_as(o, t, g, "new.part", "Part", Row);
    main(o);
    run(o, t, g, "Assembly", "tree.assembly", ASSEMBLY, "macro new-assembly", Row);
    // Draw: draws on the active sketch
    let g = "Draw";
    // (the owner, 2026-12-28: the pictures of the set default are the good ones; the same tool has the same picture in every set)
    ui_as(o, t, g, "sketch.line", "Line/Arc", Large);
    with_menu(
        o,
        vec![
            tab_line("Line", "sketch.line", "Line"),
            Entry { icon: "sketch.chain".into(), ..tab_line("Chain of lines", "sketch.line", "Line") },
            way_line("Arc (tabs at the right)", "sketch.line", "way.arc_on"),
            ui_line("At angle", "sketch.line_angle"),
            ui_line("Touching, angle", "sketch.line_touch_angle"),
            ui_line("Touching, from point", "sketch.line_touch_point"),
            ui_line("Touching two", "sketch.line_touch_two"),
        ],
    );
    ui_as(o, t, g, "sketch.rect", "Rectangle", Large);
    with_menu(o, vec![tab_line("Two corners", "sketch.rect", "2 corners"), Entry { icon: "way.rect_center".into(), ..tab_line("Center and corner", "sketch.rect", "Center") }, soon_line("Turned (3 points)", "way.rect_turned", "a rectangle at an angle, by three points")]);
    ui_as(o, t, g, "sketch.circle", "Circle", Large);
    with_menu(
        o,
        vec![
            tab_line("Center and radius", "sketch.circle", "Center"),
            Entry { icon: "way.circle_2".into(), ..tab_line("Two points (diameter)", "sketch.circle", "2 points") },
            Entry { icon: "way.circle_3".into(), ..tab_line("Three points", "sketch.circle", "3 points") },
            soon_line("Touching two lines", ic("draw.circle", "sketch.circle"), "a circle tangent to two lines"),
        ],
    );
    let arc = ic("draw.arc", "sketch.arc");
    run(o, t, g, "Arc", arc, "an arc of the sketch: the line tool, then the tab Arc or Arc 3 points at the right", "ui sketch.line", Row);
    with_menu(o, vec![soon_line("Center, start, end", arc, "an arc by its center and two ends"), Entry { icon: "way.arc3".into(), ..tab_line("Three points", "sketch.line", "Arc 3 points") }, line("Tangent", "way.arc_on", "the line tool: the tab Arc at the right goes on from the last piece without a corner", "ui sketch.line")]);
    let spline = ic("draw.spline", "sketch.chain");
    ui_as(o, t, g, "sketch.spline", "Spline", Row);
    with_menu(o, vec![ui_line("Through points", "sketch.spline"), way_line("Ellipse, parabola, conic", "tool.curves", "way.conic"), ui_line("Text", "tool.text"), soon_line("By control points", spline, "a smooth curve pulled by control points")]);
    let project = ic("draw.project", "sketch.on_face");
    soon(o, t, g, "Project", project, "3D geometry laid onto the sketch as lines", Row);
    with_menu(o, vec![soon_line("Edges of a body", project, "edges of a body as lines of the sketch"), soon_line("Outline of a face", project, "the outline of a face as lines of the sketch"), soon_line("Outline of a body", project, "the outline of a whole body seen along the sketch normal")]);
    ui_as(o, t, g, "sketch.round", "Fillet", Row);
    with_menu(o, vec![ui_line("Round a corner", "sketch.round"), soon_line("Cut a corner straight", ic("draw.fillet", "sketch.chamfer_corner"), "the corner of two lines cut straight")]);
    ui_as(o, t, g, "tool.offset", "Equidistance", Row);
    // (the picture of the list line of the set default)
    if let Some(e) = o.last_mut() {
        e.icon = String::from("sketch.offset");
    }
    soon(o, t, g, "Overdraw", ic("draw.overdraw", "sketch.aux"), "real lines drawn over auxiliary ones (today: select them and use Real / auxiliary of Modify 2D > More)", Row);
    let hl = ic("draw.helper_line", "helper.parallel");
    ui_as(o, t, g, "helper.parallel", "Helper line", Icon);
    with_menu(
        o,
        vec![
            way_line("Level, upright, center lines", "tool.helper", "way.helper_level"),
            ui_line("At an angle", "helper.angle"),
            ui_line("Parallel", "helper.parallel"),
            ui_line("Square to", "helper.square"),
            soon_line("Bisector", hl, "a helper line halving the angle of two lines"),
        ],
    );
    let hc = ic("draw.helper_circle", "sketch.circle");
    soon(o, t, g, "Helper circle", hc, "an auxiliary circle", Icon);
    with_menu(o, vec![soon_line("Center and radius", hc, "an auxiliary circle by center and radius"), soon_line("Same center", hc, "an auxiliary circle round the center of another"), soon_line("Three points", hc, "an auxiliary circle through three points")]);
    let hp = ic("draw.helper_point", "sketch.point");
    soon(o, t, g, "Helper point", hp, "an auxiliary point", Icon);
    with_menu(o, vec![soon_line("Point", hp, "an auxiliary point"), soon_line("Middle of a line", hp, "an auxiliary point in the middle of a line"), soon_line("Center of a circle", hp, "an auxiliary point at the center of a circle")]);
    ui_as(o, t, g, "sketch.polygon", "Polygon", Icon);
    // Modify 2D
    let g = "Modify 2D";
    soon(o, t, g, "Move/Stretch", ic("mod2d.move", "sketch.move"), "drag lines of the active sketch; the lines at their ends follow", Large);
    soon(o, t, g, "Radius", ic("mod2d.radius", "sketch.radius"), "change the radius or diameter of a sketch circle or arc (today: Select, click it, type the size)", Row);
    soon(o, t, g, "Trim", ic("mod2d.trim", "sketch.trim"), "cut a line at its crossings", Row);
    with_menu(
        o,
        vec![
            soon_line("Trim at crossings", ic("mod2d.trim", "sketch.trim"), "cut a line at its crossings"),
            soon_line("Extend", ic("mod2d.extend", "sketch.extend"), "lengthen a line to the next one"),
            soon_line("Split", ic("mod2d.split", "sketch.trim"), "split a line in two at a point"),
            soon_line("Make a corner", ic("mod2d.corner", "sketch.extend"), "two lines trimmed or lengthened to meet"),
        ],
    );
    ui_as(o, t, g, "sketch.mirror", "Mirror", Row);
    more(
        o,
        t,
        g,
        vec![
            soon_line("Turn", ic("mod2d.turn", "model.turn"), "turn lines of the sketch about a point"),
            soon_line("Scale", ic("mod2d.scale", "sketch.dimension"), "scale lines of the sketch"),
            soon_line("Copy in a row", ic("mod2d.pattern_row", "model.pattern_row"), "copies of sketch lines in a row"),
            soon_line("Copy in a ring", ic("mod2d.pattern_ring", "model.pattern_circle"), "copies of sketch lines round a point"),
            soon_line("Delete lines", ic("mod2d.clear", "sketch.clear"), "delete the selected lines of the sketch"),
            ui_line("Real / auxiliary", "sketch.auxiliary"),
            line("Clear the sketch", "sketch.clear", "empty the open sketch (macro clear-sketch)", "macro clear-sketch"),
            // what a selection takes (select_way.rs); the three are also at the right while Select is on
            ui_line("All", "sketch.take_all"),
            ui_line("Real lines", "sketch.take_real"),
            ui_line("Helper lines", "sketch.take_helper"),
            ui_line("Select real lines", "sketch.select_real"),
        ],
    );
    // Model: 2D geometry acts on the active part (or the selected parts)
    let g = "Model";
    ui_as(o, t, g, "model.extrude", "Pull", Large);
    with_menu(
        o,
        vec![
            ui_line("Straight (extrude)", "model.extrude"),
            ui_line("Turned (revolve)", "model.revolve"),
            ui_line("Through sketches (loft)", "tool.loft"),
            ui_line("Along a path (sweep)", "tool.sweep"),
            line("With a draft of 5 deg", "model.extrude_angle", "the open sketch pulled to the default height, the walls leaning inward by 5 degrees (command extrude angle 5)", "extrude angle 5"),
            line("Twisted by 30 deg", "model.extrude_twist", "the open sketch pulled to the default height, turning by 30 degrees (command extrude twist 30)", "extrude twist 30"),
            soon_line("Add / cut / new body", ic("model.pull", "model.extrude_both"), "choose before the pull whether it adds, cuts or makes a new body"),
            soon_line("Chosen regions", ic("model.pull", "model.extrude"), "pull only the regions that are clicked (the command extrude ... regions works today)"),
        ],
    );
    let remove = ic("model.remove", "model.extrude_cut");
    run(o, t, g, "Remove", remove, "the open sketch on a face cuts into the part to the default height (command extrude cut)", "extrude cut", Row);
    main(o);
    with_menu(
        o,
        vec![
            soon_line("Through everything", remove, "the sketch cuts through the whole part"),
            line("To a depth", remove, "the open sketch on a face cuts into the part to the default height (command extrude cut)", "extrude cut"),
            ui_line("Hole ...", "model.hole"),
            ui_line("Rod, tube, hole by points", "tool.along"),
            line("Hole 6 mm, 20 deep", "way.hole_6", "the active part gets a hole of 6 mm, 20 mm deep, along the normal of its first outline through its origin (command hole diameter 6 to 20)", "hole diameter 6 to 20"),
        ],
    );
    ui_icon(o, t, g, "combine.fuse", "Boolean", ic("model.boolean", "combine.fuse"), Row);
    main(o);
    with_menu(o, vec![ui_line("Fuse", "combine.fuse"), ui_line("Cut", "combine.cut"), ui_line("Common", "combine.common")]);
    // (not built yet: two lines under More, the button gave its place to Mirror, and the tab stays as wide as it was)
    let imprint = ic("model.imprint", "sketch.on_face");
    let shell = ic("model.shell", "model.shell");
    ui(o, t, g, "tool.shell", Row);
    with_menu(o, vec![ui_line("Shell", "tool.shell"), soon_line("Thicken", ic("model.thicken", "model.shell"), "a face made into a plate of a thickness")]);
    ui_as(o, t, g, "tool.mirror", "Mirror", Row);
    ui_icon(o, t, g, "model.move", "Position", ic("model.position", "model.move"), Row);
    with_menu(o, position_lines());
    more(
        o,
        t,
        g,
        vec![
            soon_line("Sketch onto a face", imprint, "the lines of a sketch become edges of a face"),
            soon_line("Split a face", imprint, "a face split in two along a line"),
            soon_line("Cut by a plane", ic("model.split_plane", "view.section"), "a body cut in two by a plane"),
            ui_line("Mirror a body", "combine.mirror"),
            line("Mirror copy", "combine.mirror_copy", MIRROR_COPY, "macro mirror-copy"),
            ui_line("Copies in a row, a ring", "rows.array"),
            ui_line("Negative body", "combine.negative"),
            ui_line("End negative", "combine.negative_off"),
            soon_line("Scale", ic("model.position", "model.move"), "a body made larger or smaller"),
        ],
    );
    // Modify 3D: edits selected faces of the selected models
    let g = "Modify 3D";
    let modify = ic("mod3d.modify", "model.move");
    soon(o, t, g, "Modify", modify, "a panel to edit faces (today: the arrow of this button, or click a face and drag it)", Large);
    with_menu(o, vec![line("Move a face", modify, "Select: click a face (or a hole wall), then drag it, or type the way and press Enter; the body follows (command move face)", "ui sketch.select"), line("Offset a face", ic("mod3d.offset_face", "model.move"), "Select: click a flat face, it moves along its normal: drag it or type the distance (command move face)", "ui sketch.select"), soon_line("Turn a face", ic("mod3d.turn_face", "model.turn"), "the selected face turns about an edge")]);
    soon(o, t, g, "Cut", ic("mod3d.cut", "sketch.trim"), "faces or shapes cut out of a part to paste them elsewhere", Row);
    soon(o, t, g, "Copy", ic("mod3d.copy", "model.copy"), "faces or shapes copied to paste them elsewhere", Row);
    soon(o, t, g, "Paste", ic("mod3d.paste", "model.copy"), "cut or copied faces or shapes put into a part", Row);
    soon(o, t, g, "Align", ic("mod3d.align", "model.place"), "make a face lie on another", Row);
    let radius = ic("mod3d.radius", "sketch.radius");
    soon(o, t, g, "Radius", radius, "change the radius of a round face", Row);
    with_menu(o, vec![soon_line("Radius of a cylinder", radius, "a cylinder face gets another radius"), soon_line("Radius of a rounding", radius, "a rounding gets another radius")]);
    more(
        o,
        t,
        g,
        vec![
            line("Remove faces", ic("mod3d.remove_face", "ui.row_remove"), "click a face (Ctrl adds more), then this line: the faces go, the body closes over them (command delete face)", "ui edit.delete"),
            soon_line("Replace a face", ic("mod3d.replace_face", "sketch.on_face"), "a face replaced by another face"),
            soon_line("Stretch", ic("mod3d.modify", "model.move"), "part of a body stretched along a direction"),
        ],
    );
    // Engineering: parametric modifiers
    let g = "Engineering";
    let blend = ic("eng.blend", "model.edge_fillet");
    ui_icon(o, t, g, "model.fillet", "Blend", blend, Row);
    main(o);
    with_menu(o, vec![ui_line("One radius", "model.fillet"), soon_line("Changing radius", blend, "an edge rounded with a radius that changes along it"), soon_line("Between two faces", blend, "a rounding between two faces")]);
    ui_as(o, t, g, "model.chamfer", "Chamfer", Row);
    main(o);
    with_menu(
        o,
        vec![
            ui_line("On edges", "model.chamfer"),
            ui_line("Cone cut", "model.conecut"),
        ],
    );
    run(o, t, g, "Taper", "model.extrude_angle", "limited: the open sketch pulled with its walls leaning inward by 5 degrees (command extrude angle 5); tapering the faces of a body is not built yet", "extrude angle 5", Row);
    utilities(o, t);
    // UI
    ui(o, t, "UI", "ribbon.less", Large);
}

/// the tab Structure (picture 1)
pub(crate) fn structure(o: &mut Vec<Entry>) {
    use Size::{Large, Row};
    let t = "Structure";
    let g = "Part & Assembly";
    ui_as(o, t, g, "new.part", "New Part", Large);
    run(o, t, g, "New Assembly", "tree.assembly", ASSEMBLY, "macro new-assembly", Large);
    let copy = ic("struct.copy", "model.copy");
    ui_icon(o, t, g, "rows.copy", "Copy", copy, Row);
    with_menu(o, vec![ui_line("Copy", "rows.copy"), ui_line("Copy as instance", "rows.instance"), ui_line("Array", "rows.array"), ui_line("Chain of links", "tool.chain"), line("Copy assembly (instances)", "way.asm_instances", "the selected assembly once more: the same tree, its parts are instances of the same parts (copy parts instances)", "copy parts instances"), line("Copy assembly (own parts)", "way.asm_copies", "the selected assembly once more: the same tree, its parts are own copies (copy parts copies)", "copy parts copies make_active"), line("Copies in a row", "model.pattern_row", "the panel Array: the selected row repeated in a line or a grid (command array)", "ui rows.array"), line("Copies in a ring", "model.pattern_circle", "the panel Array: the selected row repeated round an axis (command array)", "ui rows.array")]);
    soon(o, t, g, "Share", ic("struct.share", "model.instance"), "the selected rows become instances of one geometry", Row);
    run(o, t, g, "Unshare", ic("struct.unshare", "model.copy"), "the selected instances become parts of their own: the model with its whole history, in the same place, no tie to the others (own)", "own", Row);
    ui_as(o, t, g, "combine.mirror", "Mirror", Row);
    ui_icon(o, t, g, "model.move", "Position", ic("struct.position", "model.move"), Row);
    with_menu(o, position_lines());
    more(
        o,
        t,
        g,
        vec![
            soon_line("Rename", "sys.label", "type a new name for the selected row (the command rename to <name> works today)"),
            ui_line("Delete", "edit.delete"),
            ui_line("Hide", "rows.hide"),
            ui_line("Show", "rows.show"),
            way_line("Colour", "tool.properties", "util.colour"),
            ui_line("Material", "model.material"),
            soon_line("Move to another assembly", "tree.assembly", "the selected rows into another assembly (the command move row <row> to <assembly> works today)"),
            soon_line("Combine", "combine.combine", "several parts handled as one"),
            ui_line("Copy in modes", "tool.copy"),
            ui_line("Place by numbers", "tool.place"),
            ui_line("Parameters", "tool.parameters"),
            ui_line("Code (.cdc)", "code.panel"),
            ui_line("Run the code again", "code.again"),
            way_line("Properties", "tool.properties", "way.properties"),
            ui_line("Replace", "tool.replace"),
            way_line("Combine in modes", "tool.combine", "way.combine_all"),
            way_line("Lists", "tool.lists", "way.lists"),
            ui_line("Program", "tool.program"),
            ui_line("Fix on a mark", "ties.fix"),
            ui_line("Join by marks", "ties.join"),
        ],
    );
    let selective = ic("struct.selective", "model.instance");
    soon(o, t, g, "Selective", selective, "an instance that differs in chosen places", Large);
    with_menu(o, vec![soon_line("Selective instance", selective, "an instance that differs in chosen places"), soon_line("Back to a plain instance", selective, "the differences are taken away")]);
    let version = ic("struct.version", "future.version");
    soon(o, t, g, "Version", version, "versions of a part", Large);
    with_menu(o, vec![soon_line("Keep this state", version, "the state of the part kept as a version"), soon_line("Go back to a state", version, "the part back to a kept version")]);
    let insep = ic("struct.inseparable", "tree.fixed");
    soon(o, t, g, "Inseparable", insep, "an assembly handled as one piece (welded, bought)", Row);
    with_menu(o, vec![soon_line("On", insep, "the assembly is one piece"), soon_line("Off", insep, "the assembly is parts again")]);
    soon(o, t, g, "Stock/Finish", ic("struct.stock_finish", "tree.part"), "pairs a raw piece with the finished part", Row);
    // Sketch
    let g = "Sketch";
    base_sketches(o, t, g, true);
    list_row(
        o,
        t,
        g,
        "Position",
        ic("wp.position", "plane.xy"),
        "where the open sketch lies: a click opens the list",
        Row,
        vec![ui_line("To XY", "plane.xy"), ui_line("To YZ", "plane.yz"), ui_line("To XZ", "plane.xz"), ui_line("Move", "model.move"), soon_line("Onto a face", ic("wp.position", "sketch.on_face"), "a sketch laid onto a face")],
    );
    more(o, t, g, vec![soon_line("Rename", "sys.label", "type a new name for the sketch"), ui_line("Delete", "edit.delete"), ui_line("Hide", "rows.hide"), ui_line("Show", "rows.show")]);
    soon(o, t, g, "Add Image", ic("wp.image_add", "future.drawing_view"), "a picture lying on the sketch to draw over", Row);
    soon(o, t, g, "Position Image", ic("wp.image_position", "future.drawing_view"), "move and scale the picture on the sketch", Row);
    soon(o, t, g, "Remove Image", ic("wp.image_remove", "future.drawing_view"), "take the picture off the sketch", Row);
    // Configurations: saved states of an assembly
    let g = "Configurations";
    soon(o, t, g, "New", ic("conf.new", "future.status_in_work"), "a saved state of an assembly: positions and what is shown", Large);
    let act = ic("conf.act", "future.status_checked");
    soon(o, t, g, "Act/Deact", act, "switch a state on or off", Row);
    with_menu(o, vec![soon_line("Activate", act, "the assembly takes the state"), soon_line("Deactivate", act, "the assembly leaves the state")]);
    soon(o, t, g, "Modify", ic("conf.modify", "future.status_in_work"), "change a saved state", Row);
    soon(o, t, g, "Delete", ic("conf.delete", "ui.row_remove"), "delete a saved state", Row);
    soon(o, t, g, "Hold", ic("conf.hold", "tree.fixed"), "keep a part where it is in every state", Row);
    soon(o, t, g, "Explode", ic("conf.explode", "model.move"), "parts moved apart for a picture", Row);
    more(o, t, g, vec![soon_line("Rename", "sys.label", "type a new name for the state"), soon_line("Copy", ic("conf.new", "future.status_in_work"), "a copy of the state")]);
    // Coordinate System
    let g = "Coordinate System";
    soon(o, t, g, "New", ic("cs.new", "view.up_axis"), "a named origin with axes", Large);
    soon(o, t, g, "Position", ic("cs.position", "model.move"), "move or turn a coordinate system", Row);
    soon(o, t, g, "Rename", ic("cs.rename", "sys.label"), "type a new name for a coordinate system", Row);
    more(o, t, g, vec![soon_line("Delete", ic("cs.new", "ui.row_remove"), "delete a coordinate system"), soon_line("Hide / show", ic("cs.new", "view.eye_off"), "hide or show a coordinate system")]);
    utilities(o, t);
}

/// the tab View (pictures 4/8); it ends with Show, not with Utilities
pub(crate) fn view(o: &mut Vec<Entry>) {
    use Size::{Icon, Large, Row};
    let t = "View";
    ui(o, t, "Screen", "view.full", Large);
    // Viewing
    let g = "Viewing";
    ui_icon(o, t, g, "view.fit", "Fit", "view.fit", Large);
    run(o, t, g, "Last", "view.last", "back to the view before the last view command (command view last)", "view last", Row);
    run(o, t, g, "Flip", "view.flip", "look from behind: the view turned half round its upright (command view flip)", "view flip", Row);
    soon(o, t, g, "Pan", ic("view.pan", "view.pan"), "while on, a left drag moves the view (today: a drag with the button the setting view.mouse names)", Row);
    soon(o, t, g, "Rotate", ic("view.rotate", "view.rotate"), "while on, a left drag turns the view (today: the right mouse button)", Row);
    soon(o, t, g, "Zoom", ic("view.zoom", "view.zoom"), "while on, a left drag zooms (today: the wheel)", Row);
    soon(o, t, g, "Window", ic("view.window", "view.zoom"), "zoom to a rectangle that is dragged", Row);
    list_row(
        o,
        t,
        g,
        "View by",
        ic("view.by", "view.at_sketch"),
        "look straight at something: a click opens the list",
        Row,
        vec![soon_line("At a face", ic("view.by", "view.at_sketch"), "look straight at the face that is clicked"), ui_line("At the sketch", "view.at_sketch"), soon_line("By two points", ic("view.by", "view.at_sketch"), "look along the line through two points")],
    );
    let dir = ic("view.dir", "view.corner");
    let side = |label: &str, word: &str| line(label, &format!("way.view_{word}"), &format!("the view from the {word}, the up axis of the project up (command view {word})"), &format!("view {word}"));
    list_row(
        o,
        t,
        g,
        "View Dir",
        dir,
        "the view from a side: a click opens the list",
        Row,
        vec![side("Front", "front"), side("Back", "back"), side("Left", "left"), side("Right", "right"), side("Top", "top"), side("Bottom", "bottom"), ui_line("Corner", "view.corner")],
    );
    soon(o, t, g, "Edit Camera", ic("view.camera", "view.perspective"), "the numbers of the view", Row);
    soon(o, t, g, "Center Mode", ic("view.center_mode", "view.rotate"), "turn about the center of what is seen", Row);
    let centre = ic("view.set_center", "sketch.mark");
    soon(o, t, g, "Set Center", centre, "the center the view turns about", Row);
    with_menu(o, vec![soon_line("At a point", centre, "turn about a point that is clicked"), soon_line("At the selection", centre, "turn about the selected rows"), soon_line("At the origin", centre, "turn about the origin")]);
    more(o, t, g, vec![soon_line("Perspective on/off", "view.perspective", "a view in perspective"), soon_line("Keep a named view", ic("view.camera", "view.perspective"), "the view kept under a name"), soon_line("Go to a named view", ic("view.camera", "view.perspective"), "a kept view shown again")]);
    // Window
    let g = "Window";
    let new = ic("win.new", "future.drawing_view");
    soon(o, t, g, "New", new, "a second view of the model", Large);
    with_menu(o, vec![soon_line("A second view", new, "a second view of the model beside the first")]);
    soon(o, t, g, "Delete", ic("win.delete", "ui.close"), "close a view", Row);
    let clip = ic("win.clipboard", "future.print");
    soon(o, t, g, "Clipboard", clip, "a picture of the view", Row);
    with_menu(o, vec![soon_line("Picture to the clipboard", clip, "a picture of the view to the clipboard"), ui_line("Picture to a file", "file.save_picture")]);
    more(o, t, g, vec![ui_line("Theme", "look.theme"), ui_line("Settings", "look.settings")]);
    let switch = ic("win.switch", "future.drawing_view");
    soon(o, t, g, "Switch Windows", switch, "go to another view window", Large);
    with_menu(o, vec![soon_line("Next window", switch, "the next view window")]);
    list_row(
        o,
        t,
        g,
        "Toolbars",
        ic("win.toolbars", "ui.dropdown"),
        "show or hide parts of the window: a click opens the list",
        Large,
        vec![
            line("Tree on / off", "tree.expand", "hide or show the tree at the left (command view tree switch)", "view tree switch"),
            ui_line("Ribbon folded on / off", "ribbon.fold"),
            ui_line("Command line", "sys.command_line"),
            soon_line("Panels", "ui.dropdown", "hide or show the tool panels"),
            soon_line("Status lines", "sys.info", "hide or show the status lines"),
        ],
    );
    // Realism
    let g = "Realism";
    ui(o, t, g, "view.enhanced", Large);
    soon(o, t, g, "Render", ic("view.render", "future.render"), "a rendered picture with light and materials", Large);
    // Clipping: a section only cuts the picture
    let g = "Clipping";
    let cnew = ic("clip.new", "view.section");
    ui_icon(o, t, g, "view.section", "New", cnew, Large);
    with_menu(o, vec![ui_line("By the sketch plane", "view.section"), soon_line("By a face", cnew, "a section by the plane of a face"), soon_line("By three points", cnew, "a section by the plane through three points")]);
    ui_icon(o, t, g, "view.section", "Act/Deact", ic("clip.act", "view.section"), Row);
    with_menu(o, vec![ui_line("Section on / off", "view.section")]);
    soon(o, t, g, "Delete", ic("clip.delete", "ui.row_remove"), "delete a section", Row);
    more(o, t, g, vec![soon_line("Several sections", cnew, "more than one section at a time"), soon_line("Move the section", ic("clip.act", "view.section"), "move the section plane")]);
    // Show: switches, lit while on
    let g = "Show";
    soon(o, t, g, "Shaded", ic("show.shaded", "view.shaded"), "shaded faces on or off", Icon);
    soon(o, t, g, "Edges", ic("show.edges", "view.wire"), "edges on or off", Icon);
    ui_icon(o, t, g, "view.seams", "Seams", ic("show.edges", "view.wire"), Icon);
    ui_icon(o, t, g, "view.mesh_lines", "Mesh", ic("show.wire", "view.wire"), Icon);
    soon(o, t, g, "Hidden edges", ic("show.hidden", "view.wire"), "hidden edges dashed on or off", Icon);
    soon(o, t, g, "Wire", ic("show.wire", "view.wire"), "the bodies as wire only", Icon);
    soon(o, t, g, "Workplanes", ic("show.planes", "tree.plane"), "workplanes on or off", Icon);
    ui_icon(o, t, g, "view.show_sketches", "Sketches", ic("show.sketches", "tree.sketch_in_part"), Icon);
    ui_icon(o, t, g, "view.show_aux", "Auxiliary lines", ic("show.aux", "sketch.aux"), Icon);
    ui_as(o, t, g, "aids.grid", "Grid", Icon);
    ui_as(o, t, g, "aids.snap", "Snap", Icon);
    ui_as(o, t, g, "view.section", "Section", Icon);
    ui_icon(o, t, g, "view.show_axes", "Axes", ic("show.axes", "view.up_axis"), Icon);
    ui_icon(o, t, g, "view.show_sizes", "Sizes", ic("show.sizes", "sketch.dimension"), Icon);
}
