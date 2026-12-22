// the tabs Modeling, Structure and View of the set "direct" (docs/spec-ribbon-direct.md,
// sections 2, 3 and 4): every tool of the tables at its place, with its size and the lines of its
// menu. A tool CADaster has is mapped to its action or command; the rest is `soon` with a tip
// that says what it will do. The builders and the group Utilities are in ribbon_direct.rs.
use crate::ribbon::{Entry, Size};
use crate::ribbon_direct::{ic, line, list_row, main, more, run, soon, soon_line, ui, ui_icon, ui_line, utilities, with_menu, ASSEMBLY, MIRROR_COPY, WORKPLANE};

/// the lines of a Workplane menu (New > Workplane, Structure > Workplane)
fn workplane_lines() -> Vec<Entry> {
    let p = "new.plane";
    vec![
        line("XY at the origin", p, WORKPLANE, "plane"),
        line("XZ at the origin (the floor)", p, "a new plane at the origin lying on XZ, its normal +Y (command plane x_axis 1 0 0 y_axis 0 0 -1)", "plane x_axis 1 0 0 y_axis 0 0 -1"),
        line("YZ at the origin", p, "a new plane at the origin standing on YZ, its normal +X (command plane x_axis 0 0 -1 y_axis 0 1 0)", "plane x_axis 0 0 -1 y_axis 0 1 0"),
        soon_line("On a face", p, "a workplane on the face that is clicked"),
        soon_line("Parallel at a distance", p, "a workplane parallel to another at a distance"),
        soon_line("Through 3 points", p, "a workplane through three points"),
    ]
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
    run(o, t, g, "Workplane", ic("new.plane", "new.plane"), WORKPLANE, "plane", Row);
    main(o);
    with_menu(o, workplane_lines());
    ui_icon(o, t, g, "new.part", "Part", ic("new.part", "tree.part"), Row);
    main(o);
    run(o, t, g, "Assembly", ic("new.assembly", "tree.assembly"), ASSEMBLY, "macro new-assembly", Row);
    // Draw: draws on the active sketch
    let g = "Draw";
    ui_icon(o, t, g, "sketch.line", "Line/Arc", ic("draw.line_arc", "sketch.line"), Large);
    with_menu(
        o,
        vec![
            ui_line("Line", "sketch.line"),
            soon_line("Chain of lines", ic("draw.line_arc", "sketch.chain"), "lines that follow each other, each from the end of the last"),
            soon_line("Arc tangent to the last line", ic("draw.arc", "sketch.arc"), "an arc that goes on from the end of the last line without a kink"),
            soon_line("Line at an angle", ic("draw.line_arc", "helper.angle"), "a line at a typed angle"),
        ],
    );
    ui_icon(o, t, g, "sketch.rect", "Rectangle", ic("draw.rect", "sketch.rect"), Large);
    with_menu(o, vec![ui_line("Two corners", "sketch.rect"), soon_line("Centre and corner", ic("draw.rect", "sketch.rect"), "a rectangle from its centre and a corner"), soon_line("Turned (3 points)", ic("draw.rect", "sketch.rect"), "a rectangle at an angle, by three points")]);
    ui_icon(o, t, g, "sketch.circle", "Circle", ic("draw.circle", "sketch.circle"), Large);
    with_menu(
        o,
        vec![
            ui_line("Centre and radius", "sketch.circle"),
            soon_line("Two points (diameter)", ic("draw.circle", "sketch.circle"), "a circle by the two ends of a diameter"),
            soon_line("Three points", ic("draw.circle", "sketch.circle"), "a circle through three points"),
            soon_line("Touching two lines", ic("draw.circle", "sketch.circle"), "a circle tangent to two lines"),
        ],
    );
    let arc = ic("draw.arc", "sketch.arc");
    soon(o, t, g, "Arc", arc, "an arc of the sketch", Row);
    with_menu(o, vec![soon_line("Centre, start, end", arc, "an arc by its centre and two ends"), soon_line("Three points", arc, "an arc through three points"), soon_line("Tangent", arc, "an arc tangent to the line it starts on")]);
    let spline = ic("draw.spline", "sketch.chain");
    soon(o, t, g, "Spline", spline, "a smooth curve of the sketch", Row);
    with_menu(o, vec![soon_line("Through points", spline, "a smooth curve through the points that are clicked"), soon_line("By control points", spline, "a smooth curve pulled by control points")]);
    let project = ic("draw.project", "sketch.on_face");
    soon(o, t, g, "Project", project, "3D geometry laid onto the sketch as lines", Row);
    with_menu(o, vec![soon_line("Edges of a body", project, "edges of a body as lines of the sketch"), soon_line("Outline of a face", project, "the outline of a face as lines of the sketch"), soon_line("Outline of a body", project, "the outline of a whole body seen along the sketch normal")]);
    let fillet = ic("draw.fillet", "sketch.fillet");
    soon(o, t, g, "Fillet", fillet, "the corner of two sketch lines rounded", Row);
    with_menu(o, vec![soon_line("Round a corner", fillet, "the corner of two lines rounded with a radius"), soon_line("Cut a corner straight", ic("draw.fillet", "sketch.chamfer_corner"), "the corner of two lines cut straight")]);
    soon(o, t, g, "Equidistance", ic("draw.equidistance", "sketch.offset"), "a copy of an outline at a distance", Row);
    soon(o, t, g, "Overdraw", ic("draw.overdraw", "sketch.aux"), "real lines drawn over auxiliary ones (today: select them and use Real / auxiliary of Modify 2D > More)", Row);
    let hl = ic("draw.helper_line", "helper.parallel");
    ui_icon(o, t, g, "helper.parallel", "Helper line", hl, Icon);
    with_menu(
        o,
        vec![
            soon_line("Horizontal", hl, "a horizontal helper line through a point"),
            soon_line("Vertical", hl, "a vertical helper line through a point"),
            ui_line("At an angle", "helper.angle"),
            ui_line("Parallel", "helper.parallel"),
            ui_line("Square to", "helper.square"),
            soon_line("Bisector", hl, "a helper line halving the angle of two lines"),
        ],
    );
    let hc = ic("draw.helper_circle", "sketch.circle");
    soon(o, t, g, "Helper circle", hc, "an auxiliary circle", Icon);
    with_menu(o, vec![soon_line("Centre and radius", hc, "an auxiliary circle by centre and radius"), soon_line("Same centre", hc, "an auxiliary circle round the centre of another"), soon_line("Three points", hc, "an auxiliary circle through three points")]);
    let hp = ic("draw.helper_point", "sketch.point");
    soon(o, t, g, "Helper point", hp, "an auxiliary point", Icon);
    with_menu(o, vec![soon_line("Point", hp, "an auxiliary point"), soon_line("Middle of a line", hp, "an auxiliary point in the middle of a line"), soon_line("Centre of a circle", hp, "an auxiliary point at the centre of a circle")]);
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
    more(
        o,
        t,
        g,
        vec![
            soon_line("Turn", ic("mod2d.turn", "model.turn"), "turn lines of the sketch about a point"),
            soon_line("Mirror", ic("mod2d.mirror", "sketch.mirror"), "mirror lines of the sketch in a line"),
            soon_line("Scale", ic("mod2d.scale", "sketch.dimension"), "scale lines of the sketch"),
            soon_line("Copy in a row", ic("mod2d.pattern_row", "model.pattern_row"), "copies of sketch lines in a row"),
            soon_line("Copy in a ring", ic("mod2d.pattern_ring", "model.pattern_circle"), "copies of sketch lines round a point"),
            soon_line("Delete lines", ic("mod2d.clear", "sketch.clear"), "delete the selected lines of the sketch"),
            ui_line("Real / auxiliary", "sketch.auxiliary"),
            line("Clear the sketch", ic("mod2d.clear", "sketch.clear"), "empty the open sketch (macro clear-sketch)", "macro clear-sketch"),
        ],
    );
    // Model: 2D geometry acts on the active part (or the selected parts)
    let g = "Model";
    ui_icon(o, t, g, "model.extrude", "Pull", ic("model.pull", "model.extrude"), Large);
    with_menu(
        o,
        vec![
            ui_line("Straight (extrude)", "model.extrude"),
            ui_line("Turned (revolve)", "model.revolve"),
            line("With a draft of 5 deg", "model.extrude_angle", "the open sketch pulled to the default height, the walls leaning inward by 5 degrees (command extrude angle 5)", "extrude angle 5"),
            line("Twisted by 30 deg", "model.extrude_twist", "the first sketch pulled to the default height, turning by 30 degrees (command extrude twist 30)", "extrude twist 30"),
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
            line("Hole 6 mm, 20 deep", "model.hole", "the active part gets a hole of 6 mm, 20 mm deep, along the normal of its first sketch through its origin (command hole diameter 6 to 20)", "hole diameter 6 to 20"),
        ],
    );
    ui_icon(o, t, g, "combine.fuse", "Boolean", ic("model.boolean", "combine.fuse"), Row);
    main(o);
    with_menu(o, vec![ui_line("Fuse", "combine.fuse"), ui_line("Cut", "combine.cut"), ui_line("Common", "combine.common")]);
    let imprint = ic("model.imprint", "sketch.on_face");
    soon(o, t, g, "Imprint", imprint, "press the lines of a sketch into a face", Row);
    with_menu(o, vec![soon_line("Sketch onto a face", imprint, "the lines of a sketch become edges of a face"), soon_line("Split a face", imprint, "a face split in two along a line")]);
    let shell = ic("model.shell", "model.shell");
    soon(o, t, g, "Shell", shell, "hollow a body to a wall thickness", Row);
    with_menu(o, vec![soon_line("Shell", shell, "hollow a body, faces chosen open, to a wall thickness"), soon_line("Thicken", ic("model.thicken", "model.shell"), "a face made into a plate of a thickness")]);
    ui_icon(o, t, g, "model.move", "Position", ic("model.position", "model.move"), Row);
    with_menu(o, position_lines());
    more(
        o,
        t,
        g,
        vec![
            soon_line("Cut by a plane", ic("model.split_plane", "view.section"), "a body cut in two by a plane"),
            ui_line("Mirror a body", "combine.mirror"),
            line("Mirror copy", "combine.mirror_copy", MIRROR_COPY, "macro mirror-copy"),
            soon_line("Copies in a row", ic("model.pattern_row", "model.pattern_row"), "copies of a body in a row"),
            soon_line("Copies in a ring", ic("model.pattern_ring", "model.pattern_circle"), "copies of a body round an axis"),
            soon_line("Scale", ic("model.position", "model.move"), "a body made larger or smaller"),
        ],
    );
    // Modify 3D: edits selected faces of the selected models
    let g = "Modify 3D";
    let modify = ic("mod3d.modify", "model.move");
    soon(o, t, g, "Modify", modify, "edit the selected faces of the selected models", Large);
    with_menu(o, vec![soon_line("Move a face", modify, "the selected faces move, the body follows"), soon_line("Offset a face", ic("mod3d.offset_face", "model.move"), "the selected faces move along their normals"), soon_line("Turn a face", ic("mod3d.turn_face", "model.turn"), "the selected face turns about an edge")]);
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
            soon_line("Remove faces", ic("mod3d.remove_face", "ui.row_remove"), "faces taken away, the body closes over them"),
            soon_line("Replace a face", ic("mod3d.replace_face", "sketch.on_face"), "a face replaced by another face"),
            soon_line("Stretch", ic("mod3d.modify", "model.move"), "part of a body stretched along a direction"),
        ],
    );
    // Engineering: parametric modifiers
    let g = "Engineering";
    let blend = ic("eng.blend", "model.edge_fillet");
    soon(o, t, g, "Blend", blend, "round an edge, always tangent to the faces it sits between", Row);
    main(o);
    with_menu(o, vec![soon_line("One radius", blend, "an edge rounded with one radius"), soon_line("Changing radius", blend, "an edge rounded with a radius that changes along it"), soon_line("Between two faces", blend, "a rounding between two faces")]);
    let chamfer = ic("eng.chamfer", "model.chamfer");
    ui_icon(o, t, g, "model.chamfer", "Chamfer", chamfer, Row);
    main(o);
    with_menu(
        o,
        vec![
            ui_line("Round chamfer (cone)", "model.chamfer"),
            soon_line("One distance", ic("eng.chamfer", "model.edge_chamfer"), "an edge cut flat at one distance from the imagined edge"),
            soon_line("Two distances", ic("eng.chamfer", "model.edge_chamfer"), "an edge cut flat at two distances"),
            soon_line("Distance and angle", ic("eng.chamfer", "model.edge_chamfer"), "an edge cut flat by a distance and an angle"),
        ],
    );
    run(o, t, g, "Taper", ic("eng.taper", "model.extrude_angle"), "limited: the open sketch pulled with its walls leaning inward by 5 degrees (command extrude angle 5); tapering the faces of a body is not built yet", "extrude angle 5", Row);
    utilities(o, t);
    // UI
    ui(o, t, "UI", "ribbon.less", Large);
}

/// the tab Structure (picture 1)
pub(crate) fn structure(o: &mut Vec<Entry>) {
    use Size::{Large, Row};
    let t = "Structure";
    let g = "Part & Assembly";
    ui_icon(o, t, g, "new.part", "New Part", ic("new.part", "tree.part"), Large);
    run(o, t, g, "New Assembly", ic("new.assembly", "tree.assembly"), ASSEMBLY, "macro new-assembly", Large);
    let copy = ic("struct.copy", "model.copy");
    ui_icon(o, t, g, "rows.copy", "Copy", copy, Row);
    with_menu(o, vec![ui_line("Copy", "rows.copy"), ui_line("Copy as instance", "rows.instance"), soon_line("Copies in a row", ic("struct.copy", "model.pattern_row"), "copies of the selected rows in a row"), soon_line("Copies in a ring", ic("struct.copy", "model.pattern_circle"), "copies of the selected rows round an axis")]);
    soon(o, t, g, "Share", ic("struct.share", "model.instance"), "the selected rows become instances of one geometry", Row);
    soon(o, t, g, "Unshare", ic("struct.unshare", "model.copy"), "an instance gets a geometry of its own", Row);
    ui_icon(o, t, g, "combine.mirror", "Mirror", ic("struct.mirror", "combine.mirror"), Row);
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
            soon_line("Colour", ic("util.colour", "model.color"), "a colour of its own for the selected parts (the command color hex #rrggbb works today)"),
            ui_line("Material", "model.material"),
            soon_line("Move to another assembly", "tree.assembly", "the selected rows into another assembly (the command move row <row> to <assembly> works today)"),
            soon_line("Combine", "combine.combine", "several parts handled as one"),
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
    // Workplane
    let g = "Workplane";
    run(o, t, g, "Workplane", "new.plane", WORKPLANE, "plane", Large);
    with_menu(o, workplane_lines());
    let wcopy = ic("wp.copy", "new.plane");
    soon(o, t, g, "Copy", wcopy, "a copy of a workplane", Row);
    with_menu(o, vec![soon_line("Copy", wcopy, "a copy of a workplane"), soon_line("Copy with its sketches", wcopy, "a copy of a workplane and the sketches on it")]);
    soon(o, t, g, "Share", ic("wp.share", "new.plane"), "workplanes that share one place", Row);
    soon(o, t, g, "Unshare", ic("wp.unshare", "new.plane"), "a shared workplane gets a place of its own", Row);
    soon(o, t, g, "Last", ic("wp.last", "new.plane"), "back to the workplane used before", Row);
    list_row(
        o,
        t,
        g,
        "Position",
        ic("wp.position", "plane.xy"),
        "where the sketch of the active part lies: a click opens the list",
        Row,
        vec![ui_line("To XY", "plane.xy"), ui_line("To YZ", "plane.yz"), ui_line("To XZ", "plane.xz"), soon_line("Move", ic("wp.position", "model.move"), "move a workplane"), soon_line("Turn", ic("wp.position", "model.turn"), "turn a workplane"), soon_line("Onto a face", ic("wp.position", "sketch.on_face"), "a workplane laid onto a face")],
    );
    more(o, t, g, vec![soon_line("Rename", "sys.label", "type a new name for the workplane"), ui_line("Delete", "edit.delete"), ui_line("Hide", "rows.hide"), ui_line("Show", "rows.show")]);
    soon(o, t, g, "Add Image", ic("wp.image_add", "future.drawing_view"), "a picture lying on the workplane to draw over", Row);
    soon(o, t, g, "Position Image", ic("wp.image_position", "future.drawing_view"), "move and scale the picture on the workplane", Row);
    soon(o, t, g, "Remove Image", ic("wp.image_remove", "future.drawing_view"), "take the picture off the workplane", Row);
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
    run(o, t, g, "Last", ic("view.last", "edit.undo"), "back to the view before the last view command (command view last)", "view last", Row);
    run(o, t, g, "Flip", ic("view.flip", "view.rotate"), "look from behind: the view turned half round its upright (command view flip)", "view flip", Row);
    soon(o, t, g, "Pan", ic("view.pan", "view.pan"), "while on, a left drag moves the view (today: the middle mouse button)", Row);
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
    let side = |label: &str, word: &str| line(label, dir, &format!("the view from the {word}, the up axis of the project up (command view {word})"), &format!("view {word}"));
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
    soon(o, t, g, "Center Mode", ic("view.center_mode", "view.rotate"), "turn about the centre of what is seen", Row);
    let centre = ic("view.set_center", "sketch.mark");
    soon(o, t, g, "Set Center", centre, "the centre the view turns about", Row);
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
    with_menu(o, vec![soon_line("Picture to the clipboard", clip, "a picture of the view to the clipboard"), soon_line("Picture to a file", clip, "a picture of the view to a file")]);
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
            soon_line("Command line", ic("util.command", "sys.command"), "a command line under the view"),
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
    soon(o, t, g, "Hidden edges", ic("show.hidden", "view.wire"), "hidden edges dashed on or off", Icon);
    soon(o, t, g, "Wire", ic("show.wire", "view.wire"), "the bodies as wire only", Icon);
    soon(o, t, g, "Workplanes", ic("show.planes", "tree.plane"), "workplanes on or off", Icon);
    soon(o, t, g, "Sketches", ic("show.sketches", "tree.sketch_in_part"), "the sketches among the bodies on or off", Icon);
    soon(o, t, g, "Auxiliary lines", ic("show.aux", "sketch.aux"), "auxiliary and helper lines on or off", Icon);
    ui_icon(o, t, g, "aids.grid", "Grid", ic("show.grid", "aids.grid"), Icon);
    ui_icon(o, t, g, "aids.snap", "Snap", ic("show.snap", "aids.snap"), Icon);
    ui_icon(o, t, g, "view.section", "Section", ic("show.section", "view.section"), Icon);
    soon(o, t, g, "Axes", ic("show.axes", "view.up_axis"), "the axes of the world on or off", Icon);
    soon(o, t, g, "Sizes", ic("show.sizes", "sketch.dimension"), "the sizes of the sketch on or off", Icon);
}
