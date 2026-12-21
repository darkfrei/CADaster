--[[
  CADaster ribbon set: the tabs and the buttons at the top of the window.
  Format: LuaML (Lua syntax as data, nothing is run): https://github.com/darkfrei/LuaML

  Every file *.lua in the folder settings/ribbons is a set; the setting view.ribbon names the
  one that is shown (the list at the right end of the tabs, the command ribbon set <name>).
  Copy a file under a new name to make a set of your own.

  One row per line, in the order of the ribbon. The tabs stand in the order of their first
  row, the buttons of a tab in the order of its rows, and a button group ends where the name
  of the group changes. Change this file with a text editor (the program reads it at the
  start) or in the settings window, page Ribbon: that writes this file at once and the ribbon
  changes at once (it writes the rows again, then your own comments in this file are lost).

  EVERY row is a command line: the button runs the text in run. Nothing about a button is
  built into the program that you cannot change here.

  The fields of a row:
    tab     the tab the button stands in; a new name makes a new tab. Required.
    group   the name written under a run of buttons. Required.
    label   the words on the button. Required.
    icon    the picture on the button. One of:
              select line rect circle parallel perp angle grid snap hex measure move section chamfer sheet revolve extrude sketch cube assembly front undo clear save
              and many more: every name of the built-in set (tree.part, sketch.arc, ...) and of the
              file icons.lua; each thing has variants <id>.a, <id>.b ... to choose from
tip     the sentence that is shown under the ribbon while the mouse is on the button.
    run     the command line of the button. Required. Text commands separated by ";":
              model commands, for example "bolt size M8 length 30" or "copy row Part.1; mirror plane xy row Part.1.1"
              ui <id>        a built-in function of the interface, for example
                             "ui combine.mirror" (the list is below; the command ui alone
                             lists them in the program)
              macro <name>   the commands of the file macros/<name>.txt
            A button whose run is exactly one "ui <id>" is lit when that function is
            lit (the active tool, a switch that is on).
    off     off = true hides the button. A visible button has no off field at all.
    height  "full" (the full height of the ribbon: the default) or "third" (one third of
            it). In a group the rows stand in their order: a full button takes a column of
            its own, third buttons that follow each other stand three in a column.
    show_label  true (the default) or false: the label is written on the button (under the
            icon of a full button, beside the icon of a third one) or not. The icon takes all
            the room that is left. (The word size = "large" | "row" | "icon" of 0.0.43
            is still read: large = full with label, row = third with label, icon = third
            without label; the file is written with the new words.)
    soon    soon = true: a function that is not built yet. The button is drawn dimmed and a
            click only says so; it needs no run.
    menu    the corner menu: a small arrow at the bottom right corner of the button (at the
            right end of a third button) opens a list of more lines; a click on the rest of
            the button runs the button itself. Each line has the fields label, icon, tip,
            run and soon of a row (no tab, no group), for example
              menu = { { label = "Cut", icon = "model.extrude_cut", run = "ui combine.cut" },
                       { label = "Twist", icon = "model.extrude_twist", soon = true } }
            The same tool with other input, or tools that did not fit into the group.

  Beside the table ribbon a set may say (left out: as written here)
    captions = "plain"   the names of the groups under the buttons; "strip": in a strip of
                         their own with lines between the groups; "none": no names
    height = 104         the height of the ribbon, tabs included, in pixels (60 to 240);
                         left out: the setting layout.ribbon_height

  A row that cannot be used (an unknown ui id, an unknown icon, no tab, group, label or run,
  a line that cannot be read) is skipped and the program says so once at the start. If
  nothing usable is left, the built-in rows of the set are used. In the set default only: a
  built-in function that no row of this file calls (a new one that an update brings) is added
  at the end of its tab and group, and written here, so that an update never loses a button.

  The built-in functions (id: label, default tab and group):
    file.new           New project  (File / File)
    file.open          Open  (File / Project)
    file.save_as       Save as  (File / Project)
    file.save_part     Save part  (File / Part)
    file.insert_part   Insert  (File / Part)
    file.save_step     Save STEP  (File / File)
    file.save_stl      Save STL  (File / File)
    look.theme         Theme  (File / Look)
    look.settings      Settings  (File / Look)
    sketch.new         New  (Sketch / Sketch)
    plane.xy           To XY  (Sketch / Plane)
    plane.yz           To YZ  (Sketch / Plane)
    plane.xz           To XZ  (Sketch / Plane)
    sketch.select      Select  (Sketch / Draw)
    sketch.line        Line  (Sketch / Draw)
    sketch.rect        Rectangle  (Sketch / Draw)
    sketch.circle      Circle  (Sketch / Draw)
    sketch.polygon     Polygon  (Sketch / Draw)
    helper.parallel    Parallel  (Sketch / Helper lines)
    helper.square      Square  (Sketch / Helper lines)
    helper.angle       At angle  (Sketch / Helper lines)
    sketch.auxiliary   Auxiliary  (Sketch / Helper lines)
    aids.grid          Grid  (Sketch / Aids)
    aids.snap          Snap  (Sketch / Aids)
    sketch.extrude     Extrude  (Sketch / Make)
    sketch.revolve     Revolve  (Sketch / Make)
    sketch.look_at     Look at  (Sketch / View)
    sketch.section     Section  (Sketch / View)
    edit.undo          Undo  (Sketch / Edit)
    sketch.clear       Clear  (Sketch / Edit)
    model.extrude      Extrude  (Model / Model)
    model.revolve      Revolve  (Model / Model)
    model.chamfer      Chamfer  (Model / Model)
    combine.fuse       Fuse  (Model / Combine)
    combine.cut        Cut  (Model / Combine)
    combine.common     Common  (Model / Combine)
    combine.mirror     Mirror  (Model / Combine)
    model.material     Material  (Model / Part)
    model.move         Move  (Model / Model)
    inspect.measure    Measure  (Model / Inspect)
    view.section       Section  (Model / Inspect)
    new.part           Part  (Structure / New)
    new.assembly       Assembly  (Structure / New)
    new.standard       Standard  (Structure / New)
    view.at_sketch     At sketch  (View / Look)
    view.corner        Corner  (View / Look)
    view.fit           Fit  (View / Look)
    detail.holes       Holes  (View / Detail)
    detail.sinks       Sinks  (View / Detail)
    detail.chamfers    Chamfers  (View / Detail)
    sheet.sheet        Sheet  (Sheet / Model)
    sheet.flange       Flange L  (Sheet / Sheet)
    sheet.flange_z     Flange Z  (Sheet / Sheet)
    sheet.box          From block  (Sheet / Model)
    sheet.flat         Flat  (Sheet / Sheet)
    sheet.material     Material  (Sheet / Part)
]]

captions = "strip"
height = 116
ribbon = {
  { tab = "File", group = "Project", label = "New project", icon = "file.new", tip = "an empty project; the project is kept in project.cadaster all the time, the old one goes to project-old.cadaster", run = "ui file.new" },
  { tab = "File", group = "Project", label = "Open", icon = "file.open", tip = "open a saved project or an example from a list (folders projects and examples beside the program); it becomes the working project", run = "ui file.open" },
  { tab = "File", group = "Project", label = "Save as", icon = "file.save_as", tip = "save the project under a name into the folder projects beside the program (the working project is kept in project.cadaster all the time anyway)", run = "ui file.save_as", menu = { { label = "Save as", icon = "file.save_as", tip = "save the project under a name into the folder projects beside the program (the working project is kept in project.cadaster all the time anyway)", run = "ui file.save_as" }, { label = "Save part", icon = "file.save_part", tip = "save the active part alone (its sketches and what is made of them; a sketch without a body too) under a name into the folder parts", run = "ui file.save_part" }, { label = "Save STEP", icon = "file.save_step", tip = "write the selected part (or the active one) as a STEP file next to the program", run = "ui file.save_step" }, { label = "Save STL", icon = "file.save_stl", tip = "write the selected part (or the active one) as an STL file for printing, next to the program; threaded standard parts get their real thread (settings: stl.*)", run = "ui file.save_stl" } } },
  { tab = "File", group = "Part", label = "Save part", icon = "file.save_part", tip = "save the active part alone (its sketches and what is made of them; a sketch without a body too) under a name into the folder parts", run = "ui file.save_part", height = "third" },
  { tab = "File", group = "Part", label = "Insert", icon = "file.insert_part", tip = "insert a saved part or sketch from the folder parts as a new part", run = "ui file.insert_part", height = "third" },
  { tab = "File", group = "Export", label = "Save STEP", icon = "file.save_step", tip = "write the selected part (or the active one) as a STEP file next to the program", run = "ui file.save_step", height = "third" },
  { tab = "File", group = "Export", label = "Save STL", icon = "file.save_stl", tip = "write the selected part (or the active one) as an STL file for printing, next to the program; threaded standard parts get their real thread (settings: stl.*)", run = "ui file.save_stl", height = "third" },
  { tab = "File", group = "Look", label = "Theme", icon = "look.theme", tip = "light or dark colors", run = "ui look.theme", height = "third" },
  { tab = "File", group = "Look", label = "Settings", icon = "look.settings", tip = "the settings window: switch materials, thicknesses, threads and fasteners on or off, add rows, change the settings of the program", run = "ui look.settings", height = "third" },

  { tab = "Modeling", group = "New", label = "Workplane", icon = "new.plane", tip = "a new plane at the origin with the axes of the world XY (command plane); new parts are sketched on it", run = "plane", height = "third" },
  { tab = "Modeling", group = "New", label = "Part", icon = "tree.part", tip = "a new part on the current plane; it becomes the active part and its sketch opens", run = "ui new.part", height = "third" },
  { tab = "Modeling", group = "New", label = "Assembly", icon = "tree.assembly", tip = "a new assembly; new parts go into it until another place is chosen in the tree (macro new-assembly)", run = "macro new-assembly", height = "third" },
  { tab = "Modeling", group = "Draw", label = "Line", icon = "sketch.line", tip = "click points; close on the first point or with Enter; Esc ends the chain open (the profile of a bent sheet)", run = "ui sketch.line", height = "third", menu = { { label = "Line", icon = "sketch.line", tip = "click points; close on the first point or with Enter; Esc ends the chain open (the profile of a bent sheet)", run = "ui sketch.line" }, { label = "Auxiliary (switch)", icon = "sketch.aux", tip = "auxiliary: with lines or circles selected (click, Shift+click adds) it makes them auxiliary, short dashes and never part of an outline, or real again; with nothing selected it switches the drawing mode: the next lines, rectangles and circles are auxiliary (aux mode on|off)", run = "ui sketch.auxiliary" }, { label = "Helper: parallel", icon = "helper.parallel", tip = "click a line, then the point a parallel helper line goes through", run = "ui helper.parallel" }, { label = "Helper: square", icon = "helper.square", tip = "click a line, then the point a helper line square to it goes through", run = "ui helper.square" }, { label = "Helper: at angle", icon = "helper.angle", tip = "click a line, then a point, then type the angle and press Enter", run = "ui helper.angle" }, { label = "Arc", icon = "sketch.arc", tip = "not built yet: an arc through three points", soon = true } } },
  { tab = "Modeling", group = "Draw", label = "Rectangle", icon = "sketch.rect", tip = "click two opposite corners", run = "ui sketch.rect", height = "third", menu = { { label = "By two corners", icon = "sketch.rect", tip = "click two opposite corners", run = "ui sketch.rect" }, { label = "From the centre", icon = "sketch.rect", tip = "not built yet: a rectangle from its centre and a corner", soon = true }, { label = "Turned", icon = "sketch.rect", tip = "not built yet: a rectangle at an angle", soon = true } } },
  { tab = "Modeling", group = "Draw", label = "Circle", icon = "sketch.circle", tip = "click the center, then a point of the rim", run = "ui sketch.circle", height = "third", menu = { { label = "Centre and radius", icon = "sketch.circle", tip = "click the center, then a point of the rim", run = "ui sketch.circle" }, { label = "Three points", icon = "sketch.circle", tip = "not built yet: a circle through three points", soon = true }, { label = "Arc", icon = "sketch.arc", tip = "not built yet: an arc through three points", soon = true } } },
  { tab = "Modeling", group = "Draw", label = "Polygon", icon = "sketch.polygon", tip = "click the center, then a corner; or type the size across the flat sides and press Enter", run = "ui sketch.polygon", menu = { { label = "Polygon", icon = "sketch.polygon", tip = "click the center, then a corner; or type the size across the flat sides and press Enter", run = "ui sketch.polygon" }, { label = "New sketch", icon = "sketch.new", tip = "a new sketch: on a plane of the world, on the selected face, through the axis of the selected cylinder", run = "ui sketch.new" }, { label = "Point", icon = "sketch.point", tip = "not built yet: a single point of the sketch", soon = true } } },
  { tab = "Modeling", group = "Draw", label = "Select", icon = "sketch.select", tip = "click a line or a circle, type its size, press Enter", run = "ui sketch.select", height = "third", show_label = false },
  { tab = "Modeling", group = "Draw", label = "Grid", icon = "aids.grid", tip = "show or hide the grid of the sketch plane", run = "ui aids.grid", height = "third", show_label = false },
  { tab = "Modeling", group = "Draw", label = "Snap", icon = "aids.snap", tip = "the mouse sticks to points, helper lines and the grid; hold Ctrl to switch it off for a moment", run = "ui aids.snap", height = "third", show_label = false },
  { tab = "Modeling", group = "Modify 2D", label = "Move/Stretch", icon = "sketch.move", tip = "not built yet: move or stretch lines of the sketch", soon = true },
  { tab = "Modeling", group = "Modify 2D", label = "Diameter", icon = "sketch.diameter", tip = "not built yet: a diameter set on a circle as a size", soon = true, height = "third" },
  { tab = "Modeling", group = "Modify 2D", label = "Trim", icon = "sketch.trim", tip = "not built yet: cut a line at its crossings", soon = true, height = "third", menu = { { label = "Trim", icon = "sketch.trim", tip = "not built yet: cut a line at its crossings", soon = true }, { label = "Extend", icon = "sketch.extend", tip = "not built yet: lengthen a line to the next one", soon = true }, { label = "Offset", icon = "sketch.offset", tip = "not built yet: an outline at a distance", soon = true } } },
  { tab = "Modeling", group = "Modify 2D", label = "Clear", icon = "sketch.clear", tip = "empty the open sketch (macro clear-sketch)", run = "macro clear-sketch", height = "third" },
  { tab = "Modeling", group = "Modify 2D", label = "Plane", icon = "plane.xy", tip = "put this sketch (or the part made of it) upright onto the plane XY: the side view", run = "ui plane.xy", height = "third", show_label = false, menu = { { label = "To XY", icon = "plane.xy", tip = "put this sketch (or the part made of it) upright onto the plane XY: the side view", run = "ui plane.xy" }, { label = "To YZ", icon = "plane.yz", tip = "turn this sketch by 90 degrees onto the plane YZ: it stands upright, seen from +X", run = "ui plane.yz" }, { label = "To XZ", icon = "plane.xz", tip = "lay this sketch flat onto the plane XZ, the floor when Y points up", run = "ui plane.xz" } } },
  { tab = "Modeling", group = "Model", label = "Pull", icon = "model.extrude", tip = "straight extrude: drag the arrow or type the height; the first body grows to either side, on a face one way adds and the other cuts; Enter accepts", run = "ui model.extrude", menu = { { label = "Extrude", icon = "model.extrude", tip = "straight extrude: drag the arrow or type the height; the first body grows to either side, on a face one way adds and the other cuts; Enter accepts", run = "ui model.extrude" }, { label = "Revolve", icon = "model.revolve", tip = "revolve: the closed outline of the first sketch is turned a full turn around the vertical line through the sketch origin", run = "ui model.revolve" }, { label = "Extrude with a draft of 5 deg", icon = "model.extrude_angle", tip = "the open sketch pulled to the default height, the walls leaning inward by 5 degrees (command extrude angle 5)", run = "extrude angle 5" }, { label = "Extrude twisted by 30 deg", icon = "model.extrude_twist", tip = "the first sketch pulled to the default height, turning by 30 degrees (command extrude twist 30)", run = "extrude twist 30" } } },
  { tab = "Modeling", group = "Model", label = "Remove", icon = "ui.row_remove", tip = "not built yet: remove faces and let the body close over them", soon = true, height = "third" },
  { tab = "Modeling", group = "Model", label = "Boolean", icon = "combine.fuse", tip = "select two parts: the first gets the second fused on (flat faces, and cylinders and cones in the usual positions)", run = "ui combine.fuse", height = "third", menu = { { label = "Fuse", icon = "combine.fuse", tip = "select two parts: the first gets the second fused on (flat faces, and cylinders and cones in the usual positions)", run = "ui combine.fuse" }, { label = "Cut", icon = "combine.cut", tip = "select two parts: the second is cut out of the first", run = "ui combine.cut" }, { label = "Common", icon = "combine.common", tip = "select two parts: the first keeps only what both hold", run = "ui combine.common" } } },
  { tab = "Modeling", group = "Model", label = "Imprint", icon = "sketch.on_face", tip = "not built yet: press the lines of a sketch into a face", soon = true, height = "third" },
  { tab = "Modeling", group = "Modify 3D", label = "Move", icon = "model.move", tip = "move the selected parts: Ctrl+click selects several; drag an arrow, or click its tip and type the way in mm", run = "ui model.move", menu = { { label = "Move", icon = "model.move", tip = "move the selected parts: Ctrl+click selects several; drag an arrow, or click its tip and type the way in mm", run = "ui model.move" }, { label = "Mirror", icon = "combine.mirror", tip = "the selected part becomes its mirror image in a plane of the world; copy it first (right click > Copy) to get a left and a right part", run = "ui combine.mirror" }, { label = "Mirror copy", icon = "combine.mirror_copy", tip = "a copy of the selected part, mirrored in the plane XY of the world (macro mirror-copy)", run = "macro mirror-copy" } } },
  { tab = "Modeling", group = "Modify 3D", label = "Material", icon = "model.material", tip = "the material of the selected parts from the list of library\\materials.lua: color, density (mass), elasticity", run = "ui model.material", height = "third", show_label = false },
  { tab = "Modeling", group = "Engineering", label = "Blend", icon = "model.edge_fillet", tip = "not built yet: round an edge", soon = true, height = "third" },
  { tab = "Modeling", group = "Engineering", label = "Chamfer", icon = "model.chamfer", tip = "round chamfer: the circle sketched on a flat face is the edge of a cone, everything outside it is cut away (or right click a face: Round chamfer)", run = "ui model.chamfer", height = "third" },
  { tab = "Modeling", group = "Engineering", label = "Taper", icon = "model.extrude_angle", tip = "not built yet: tilt faces by an angle", soon = true, height = "third" },
  { tab = "Modeling", group = "Utilities", label = "Measure", icon = "inspect.measure", tip = "click an edge (its middle, or the center of a circle), then a flat face: the distance square to the face", run = "ui inspect.measure", height = "third", show_label = false },
  { tab = "Modeling", group = "Utilities", label = "Section", icon = "view.section", tip = "show the bodies cut open by the plane of the open sketch (only the picture; the bodies stay whole)", run = "ui view.section", height = "third", show_label = false },
  { tab = "Modeling", group = "Utilities", label = "Undo", icon = "edit.undo", tip = "take back the last command of the project", run = "ui edit.undo", height = "third", show_label = false },
  { tab = "Modeling", group = "Utilities", label = "Fit", icon = "view.fit", tip = "show the whole active part", run = "ui view.fit", height = "third", show_label = false, menu = { { label = "Fit", icon = "view.fit", tip = "show the whole active part", run = "ui view.fit" }, { label = "At sketch", icon = "view.at_sketch", tip = "look straight at the sketch plane of the active part", run = "ui view.at_sketch" }, { label = "Corner", icon = "view.corner", tip = "the view from the front, the right and above", run = "ui view.corner" } } },
  { tab = "Modeling", group = "Utilities", label = "Standard", icon = "tree.part_standard", tip = "standard parts from the library: bolt, nut, washer by thread size; a bolt cuts its hole into the other parts where it stands", run = "ui new.standard", height = "third", show_label = false },
  { tab = "Modeling", group = "Utilities", label = "Settings", icon = "look.settings", tip = "the settings window: switch materials, thicknesses, threads and fasteners on or off, add rows, change the settings of the program", run = "ui look.settings", height = "third", show_label = false, menu = { { label = "Settings", icon = "look.settings", tip = "the settings window: switch materials, thicknesses, threads and fasteners on or off, add rows, change the settings of the program", run = "ui look.settings" }, { label = "Theme", icon = "look.theme", tip = "light or dark colors", run = "ui look.theme" } } },

  { tab = "Structure", group = "New", label = "Part", icon = "tree.part", tip = "a new part on the current plane; it becomes the active part and its sketch opens", run = "ui new.part" },
  { tab = "Structure", group = "New", label = "Assembly", icon = "tree.assembly", tip = "a new assembly; new parts go into it until another place is chosen in the tree (macro new-assembly)", run = "macro new-assembly" },
  { tab = "Structure", group = "New", label = "Standard", icon = "tree.part_standard", tip = "standard parts from the library: bolt, nut, washer by thread size; a bolt cuts its hole into the other parts where it stands", run = "ui new.standard" },
  { tab = "Structure", group = "Plane", label = "Workplane", icon = "new.plane", tip = "a new plane at the origin with the axes of the world XY (command plane); new parts are sketched on it", run = "plane" },
  { tab = "Structure", group = "Arrange", label = "Move", icon = "model.move", tip = "move the selected parts: Ctrl+click selects several; drag an arrow, or click its tip and type the way in mm", run = "ui model.move", height = "third" },
  { tab = "Structure", group = "Arrange", label = "Mirror", icon = "combine.mirror", tip = "the selected part becomes its mirror image in a plane of the world; copy it first (right click > Copy) to get a left and a right part", run = "ui combine.mirror", height = "third" },
  { tab = "Structure", group = "Arrange", label = "Mirror copy", icon = "combine.mirror_copy", tip = "a copy of the selected part, mirrored in the plane XY of the world (macro mirror-copy)", run = "macro mirror-copy", height = "third" },

  { tab = "Feature", group = "Make", label = "Extrude", icon = "model.extrude", tip = "straight extrude: drag the arrow or type the height; the first body grows to either side, on a face one way adds and the other cuts; Enter accepts", run = "ui model.extrude", menu = { { label = "Extrude", icon = "model.extrude", tip = "straight extrude: drag the arrow or type the height; the first body grows to either side, on a face one way adds and the other cuts; Enter accepts", run = "ui model.extrude" }, { label = "Draft 5 deg", icon = "model.extrude_angle", tip = "extrude angle 5", run = "extrude angle 5" }, { label = "Twist 30 deg", icon = "model.extrude_twist", tip = "extrude twist 30", run = "extrude twist 30" } } },
  { tab = "Feature", group = "Make", label = "Revolve", icon = "model.revolve", tip = "revolve: the closed outline of the first sketch is turned a full turn around the vertical line through the sketch origin", run = "ui model.revolve" },
  { tab = "Feature", group = "Edges", label = "Chamfer", icon = "model.chamfer", tip = "round chamfer: the circle sketched on a flat face is the edge of a cone, everything outside it is cut away (or right click a face: Round chamfer)", run = "ui model.chamfer", height = "third" },
  { tab = "Feature", group = "Edges", label = "Blend", icon = "model.edge_fillet", tip = "not built yet: round an edge", soon = true, height = "third" },
  { tab = "Feature", group = "Edges", label = "Taper", icon = "model.extrude_angle", tip = "not built yet: tilt faces by an angle", soon = true, height = "third" },
  { tab = "Feature", group = "More", label = "Shell", icon = "model.shell", tip = "not built yet: hollow a body to a wall thickness", soon = true, height = "third" },
  { tab = "Feature", group = "More", label = "Pattern", icon = "model.pattern_row", tip = "not built yet: copies of a feature in a row or a circle", soon = true, height = "third", menu = { { label = "In a row", icon = "model.pattern_row", tip = "not built yet: copies in a row", soon = true }, { label = "In a circle", icon = "model.pattern_circle", tip = "not built yet: copies round an axis", soon = true } } },
  { tab = "Feature", group = "More", label = "Hole", icon = "model.hole", tip = "not built yet: a drilled hole on a face", soon = true, height = "third", menu = { { label = "Drilled", icon = "model.hole", tip = "not built yet: a drilled hole", soon = true }, { label = "Countersunk", icon = "model.countersink", tip = "not built yet: a countersunk hole", soon = true }, { label = "Counterbored", icon = "model.counterbore", tip = "not built yet: a counterbored hole", soon = true } } },

  { tab = "3D Geometry", group = "Sketch", label = "New", icon = "sketch.new", tip = "a new sketch: on a plane of the world, on the selected face, through the axis of the selected cylinder", run = "ui sketch.new" },
  { tab = "3D Geometry", group = "Sketch", label = "Look at", icon = "sketch.look_at", tip = "look straight at the sketch plane", run = "ui sketch.look_at", height = "third" },
  { tab = "3D Geometry", group = "Sketch", label = "Section", icon = "view.section", tip = "show the bodies cut open by the plane of this sketch (only the picture; the bodies stay whole)", run = "ui sketch.section", height = "third" },
  { tab = "3D Geometry", group = "Plane", label = "To XY", icon = "plane.xy", tip = "put this sketch (or the part made of it) upright onto the plane XY: the side view", run = "ui plane.xy", height = "third" },
  { tab = "3D Geometry", group = "Plane", label = "To YZ", icon = "plane.yz", tip = "turn this sketch by 90 degrees onto the plane YZ: it stands upright, seen from +X", run = "ui plane.yz", height = "third" },
  { tab = "3D Geometry", group = "Plane", label = "To XZ", icon = "plane.xz", tip = "lay this sketch flat onto the plane XZ, the floor when Y points up", run = "ui plane.xz", height = "third" },
  { tab = "3D Geometry", group = "Plane", label = "Workplane", icon = "new.plane", tip = "a new plane at the origin with the axes of the world XY (command plane); new parts are sketched on it", run = "plane", height = "third" },
  { tab = "3D Geometry", group = "Combine", label = "Fuse", icon = "combine.fuse", tip = "select two parts: the first gets the second fused on (flat faces, and cylinders and cones in the usual positions)", run = "ui combine.fuse", height = "third" },
  { tab = "3D Geometry", group = "Combine", label = "Cut", icon = "combine.cut", tip = "select two parts: the second is cut out of the first", run = "ui combine.cut", height = "third" },
  { tab = "3D Geometry", group = "Combine", label = "Common", icon = "combine.common", tip = "select two parts: the first keeps only what both hold", run = "ui combine.common", height = "third" },

  { tab = "Analysis", group = "Inspect", label = "Measure", icon = "inspect.measure", tip = "click an edge (its middle, or the center of a circle), then a flat face: the distance square to the face", run = "ui inspect.measure" },
  { tab = "Analysis", group = "Inspect", label = "Section", icon = "view.section", tip = "show the bodies cut open by the plane of the open sketch (only the picture; the bodies stay whole)", run = "ui view.section" },
  { tab = "Analysis", group = "Detail", label = "Holes", icon = "detail.holes", tip = "the negative bodies of fasteners cut their holes into the other parts (off: the parts stay whole, on the screen and in the files)", run = "ui detail.holes", height = "third" },
  { tab = "Analysis", group = "Detail", label = "Sinks", icon = "detail.sinks", tip = "with the countersinks of countersunk screws and the counterbores of cap screws", run = "ui detail.sinks", height = "third" },
  { tab = "Analysis", group = "Detail", label = "Chamfers", icon = "detail.chamfers", tip = "the edges of those holes get a chamfer (its width: detail.hole_chamfer_mm in the settings, 0.5 mm when that is 0)", run = "ui detail.chamfers", height = "third" },

  { tab = "View", group = "Look", label = "At sketch", icon = "view.at_sketch", tip = "look straight at the sketch plane of the active part", run = "ui view.at_sketch" },
  { tab = "View", group = "Look", label = "Corner", icon = "view.corner", tip = "the view from the front, the right and above", run = "ui view.corner" },
  { tab = "View", group = "Look", label = "Fit", icon = "view.fit", tip = "show the whole active part", run = "ui view.fit" },
  { tab = "View", group = "Show", label = "Section", icon = "view.section", tip = "show the bodies cut open by the plane of the open sketch (only the picture; the bodies stay whole)", run = "ui view.section", height = "third" },
  { tab = "View", group = "Show", label = "Grid", icon = "aids.grid", tip = "show or hide the grid of the sketch plane", run = "ui aids.grid", height = "third" },
  { tab = "View", group = "Show", label = "Snap", icon = "aids.snap", tip = "the mouse sticks to points, helper lines and the grid; hold Ctrl to switch it off for a moment", run = "ui aids.snap", height = "third" },
  { tab = "View", group = "Window", label = "Theme", icon = "look.theme", tip = "light or dark colors", run = "ui look.theme", height = "third" },
  { tab = "View", group = "Window", label = "Settings", icon = "look.settings", tip = "the settings window: switch materials, thicknesses, threads and fasteners on or off, add rows, change the settings of the program", run = "ui look.settings", height = "third" },

  { tab = "Applications", group = "Add-ons", label = "Add-ons", icon = "sys.addon", tip = "the settings window: page Ribbon, button Add-ons switches an add-on on or off", run = "ui look.settings" },
}
