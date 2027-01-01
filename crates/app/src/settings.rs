// every number, color and key of the program in one file next to it:
// settings-interface.lua and settings-modeling.lua (LuaML). they are written with the values below when they are missing.
// sections in [brackets], then name = value; a line that starts with # is a comment
use crate::addons::{Addon, Setting, ADDONS};
use std::collections::HashMap;

/// section.name, value, what it means. the order is the order in the file. The settings of an
/// add-on (<add-on>.<name>) and its switch (addons.<add-on>) are in the description of the
/// add-on (addons/mod.rs); `all` gives them together
const DEFAULTS: &[(&str, &str, &str)] = &[
    ("window.width", "1200", "size of the window at the start, in pixels"),
    ("window.height", "800", ""),
    ("start.tab", "Modeling", "the tab of the ribbon that is open at the start, by its name (File, Sheet Metal, Modeling, ...); a name that no tab of the ribbon set has: the first tab"),
    ("start.whats_new", "1", "1: the first start of a new version shows what is new in it; 0: never (the button File > Help > What is new shows it at any time)"),
    ("gpu.wait_for_screen", "0", "1: wait for the screen before every picture (no tearing, but the picture follows the mouse later)"),
    ("gpu.smooth_edges", "4", "samples per pixel: 1 (off) or 4"),
    ("mouse.no_snap_while_held", "shift", "while this key is held nothing is caught, held or rounded, the point is where the mouse is: ctrl, alt or shift"),
    ("mouse.rotate_degrees_per_pixel", "0.45", ""),
    ("mouse.double_click_ms", "400", ""),
    ("mouse.edge_pixels", "7", "how near the mouse must be to an edge of a body to point at it"),
    ("mouse.frame", "left", "left: a plain drag with the left button draws a frame that selects: a part wholly in it as a part, of the others the faces in it; Ctrl or Shift adds to what is selected; on something selected the drag moves that. ctrl, shift: only with that key held; off. The left button never turns the view, the middle one does"),
    ("mouse.frame_rule", "direction", "direction: drawn from left to right it takes the faces wholly inside, from right to left also those it touches; inside: always wholly inside"),
    ("mouse.click_pixels", "5", "a press that moves less than this is a click, more is a drag"),
    ("view.mesh_adaptive", "on", "on: every part is drawn with triangles that fit its size on the screen: finer when it is near, coarser when it is small, chosen when the mouse rests; off: always the ones of its own size. Only the picture: STL, STEP, volumes and picking do not change"),
    ("view.mesh_pixels", "0.5", "so far, in pixels, the drawn triangles may lie off the true surface: smaller = smoother outlines and more triangles, 0.05 to 20"),
    ("view.mesh_most", "200000", "a part gets no finer triangles when it would have more than this many"),
    ("view.mesh_unseen", "wait", "wait: a part that is hidden or outside the window gets its triangles for the screen when it is seen; make: at once, in the background"),
    ("view.hover_info", "short", "what stands beside the mouse over a face or an edge: off: nothing; short: what made it and its main numbers; full: also its number, part, area and direction. The same words: measure face <n>, measure edge <n>"),
    ("show.text_scale", "1.4", "the words of a show (ui:say) are so much larger than the text of the program, 0.5 to 4; 1: as large"),
    ("show.end_seconds", "4", "at the end of a show without closing words of its own, 'The lesson has ended.' stands so many seconds, 0 to 600; the picture stays until Esc"),
    ("view.arrow_degrees", "5", "the arrow keys turn the view by this much"),
    ("view.mouse", "middle_turns", "middle_turns: a drag with the middle button turns the view, one with the right button moves it; right_turns: the other way round (as up to 0.0.55). A click on one spot stays what it is: middle accepts, right opens the menu"),
    ("view.zoom_percent", "25", "how much one notch of the wheel zooms"),
    ("view.zoom_seconds", "0.2", "the wheel of the mouse zooms within this many seconds, the picture on its way, 0 to 10; 0: at once"),
    ("view.glide_seconds", "0.3", "when the program itself changes the view (a sketch that is looked at, a side view, the corner, fit) it glides there within this many seconds, 0 to 10; 0: at once"),
    ("view.zoom_to_cursor", "1", "1: the point under the mouse stays in place while zooming"),
    ("view.zoom_min", "0.02", "zoom 1 shows view.span_mm on the short side of the drawing area"),
    ("view.zoom_max", "50", ""),
    ("view.span_mm", "130", ""),
    ("view.fit_fill", "0.8", "Fit: how much of the work area (the window without tree, ribbon, status lines and panel) the box of what is shown fills in the tighter direction, 0.1 to 1"),
    ("view.fit_part_of_window", "0.35", "how an empty sketch plane is shown (a new sketch, Fit with nothing drawn): from the middle to its far corner; what is drawn is fitted by view.fit_fill"),
    ("view.corner_turn_degrees", "-31.5", "the corner view: turned about the upright, then tipped"),
    ("view.corner_tip_degrees", "23", ""),
    ("view.other_parts_brightness", "0.55", "parts that are not the active one are drawn this much darker (1 = same)"),
    ("view.sketch_body_brightness", "0.45", "the bodies while a sketch is edited"),
    ("view.sketch_fill_opacity", "0.07", "how much of the color colors.sketch_front (seen from behind: colors.sketch_back) lies in the frame of the open sketch: 0 = no fill"),
    ("view.selected_opacity", "0.4", "how much of the color colors.selected lies over the faces of what is selected: 0 = none, 1 = nothing else is seen"),
    ("view.selected_last_opacity", "0.4", "how much of the color colors.selected_last lies over the face or the part that was selected last: 0 = none, 1 = nothing else is seen"),
    ("view.selected_outline_pixels", "3", "width of the outline round every selected face in pixels, 1 to 20"),
    ("view.selected_last_outline_pixels", "5", "width of the outline of what was selected last, when more than one thing is selected, in pixels, 1 to 20; not less than view.selected_outline_pixels"),
    ("view.hover_opacity", "0.45", "how much of the color colors.hover_face lies over the face or the part under the mouse: 0 = none, 1 = nothing else is seen"),
    ("view.right_menu", "tools", "the right click on what is selected: tools = buttons with icons (Cut, Move, ...); list = the menu of words of before"),
    ("view.active_outline", "on", "on: the active part (the one the changing commands go to) has an outline, edges and a thin layer in the color colors.active; off: only the tree shows which part is active. Never while a sketch is edited, nor when view.lines gives all lines one color"),
    ("view.active_edge_pixels", "0", "width of the edges and the outline of the active part in pixels; 0: one more than other edges (2.5 at the start)"),
    ("view.active_edge_brightness", "1", "how much of the color colors.active the inner edges of the active part carry: 1 = all of it, 0 = they look like other edges; the outline keeps the full color"),
    ("view.selected_edge_pixels", "0", "width of the edges and the outline of what is selected in pixels; 0: one more than other edges (2.5 at the start)"),
    ("view.selected_edge_brightness", "1", "how much of the color colors.selected the inner edges of what is selected carry: 1 = all of it, 0 = they look like other edges; the outline keeps the full color"),
    ("view.active_opacity", "0.05", "how much of the color colors.active lies over the faces of the active part: 0 = none, 1 = nothing else is seen"),
    ("view.active_and_selected", "both", "a part that is active and selected: both = the outline of the selection with a rim in the color of the active part; selected = only the look of the selection; active = only the look of the active part"),
    ("sketch.snap_pixels", "9", "how near the mouse must be to a point or to level/plumb to snap"),
    ("sketch.look_at_new", "on", "on: when a sketch is made in the window (on a face or a plane) the view turns to look straight at it; off: the view stays as it is, drawing works in a view from a corner too (the button Look at turns it) (set sketch.look_at_new on|off)"),
    ("sketch.origin_lines", "on", "on: a sketch made in the window gets two helper lines at once, along its X and its Y through its origin (the window writes sketch ... origin_lines on). They are ordinary helper lines and can be taken away. A typed command without the pair makes none (set sketch.origin_lines on|off)"),
    ("sketch.tangent_hold_degrees", "20", "a line drawn behind an arc is held on the tangent while the mouse is within this angle of it (0: never)"),
    ("sketch.name_pixels", "11", "how high a capital of the name in the frame of a sketch is on the screen when its plane is seen straight; it stays so at every zoom"),
    ("sketch.pick_pixels", "6", "how near a click must be to a line to select it"),
    ("sketch.show_grid", "0", "1: the grid of the sketch plane is shown at the start (the key keys.toggle_grid switches it); points land on the step of the panel with it or without"),
    ("sketch.tie_click", "1", "while a pull is being set, a click on a face, an edge or a vertex ties the pull's end to its height (Shift or Ctrl held: the click selects as ever); 0: no click ties"),
    ("sketch.snap", "1", "1: the mouse snaps to points, helper lines and the grid at the start (keys.toggle_snap)"),
    ("sketch.free_round_mm", "0.01", "without snap a clicked point is rounded to this"),
    ("sketch.grid_min_pixels", "4", "the grid step (1, 5, 10, 50, 100 mm) is the smallest that is this wide"),
    ("sketch.polygon_sides", "6", "the Polygon tool draws this many sides"),
    ("fields.apply", "confirm", "a typed number counts: confirm = after Enter, Tab or a click (Esc takes it back); each_key = with every key, as before"),
    ("sketch.point_step_mm", "1", "a free point of a drawing lands on this step: 1 = the grid that is drawn (1 mm; far out 5, 10 ...), below 1 = that step (the choice in the panel of the drawing tool writes it)"),
    ("sketch.circle_step_mm", "0.5", "the radius of a drawn circle is rounded to this"),
    ("sketch.circle_typed", "diameter", "a number typed while a circle is drawn is its diameter or its radius (set sketch.circle_typed diameter|radius)"),
    ("sketch.typed_angle", "axis", "a number typed as the angle of a line that is drawn counts from: axis = the X of the sketch; last = the line before it (set sketch.typed_angle axis|last)"),
    ("sketch.circle_segments", "96", "a circle is drawn with this many straight pieces"),
    ("sketch.plane_below_zero_mm", "10", "an empty sketch plane is shown from this far below 0 ..."),
    ("sketch.plane_above_zero_mm", "100", "... to this far above 0, along both of its directions"),
    ("sketch.plane_margin_mm", "10", "with geometry the plane is this much wider than the geometry on every side ..."),
    ("sketch.plane_margin_part", "0.01", "... but at least this part of the size of the geometry in that direction"),
    ("sketch.line_pixels", "3", "width of sketch lines"),
    ("sketch.thin_line_pixels", "1.5", "width of edges, axes, grid and preview lines"),
    ("sketch.aux_pattern", "6 4", "auxiliary (construction) lines, circles and the endless helper lines: dash, gap, dash, gap ... in screen pixels (an even count of numbers). Short dashes; the same at every zoom and on a black-and-white print"),
    ("sketch.center_pattern", "12 3 2 3", "center lines (aux line N center): long dash, gap, dot, gap in screen pixels (ISO 128 line type 04.1)"),
    ("sketch.hide_after_pull", "off", "on: a sketch that a part was pulled from is not drawn among the bodies any more, until it is drawn in again or selected in the tree; off: it stays shown, hiding it is up to you (hide row, the eye of the tree) (set sketch.hide_after_pull on|off)"),
    ("sketch.through", "off", "off: a sketch is hidden by the bodies in front of it, like anything else in space (a line on a face is seen); on: sketches are drawn on top of the bodies (set sketch.through on|off)"),
    ("sketch.inner_outlines", "holes", "an outline that lies inside a picked one (extrude ... outline 1, run ...): holes = it is a hole in it; ignore = only the outlines named after hole are. The line in the project says it (inner holes|ignore), so a file does not ask the setting (set sketch.inner_outlines holes|ignore)"),
    ("section.side", "towards_viewer", "the half a new section takes away: towards_viewer = the one nearer to you, also when the view turns; normal = the one the normal of the sketch points to; against = the other one. Flip section changes it for that section only (set section.side towards_viewer|normal|against)"),
    ("delete.takes_whole_band", "on", "Delete on a piece of the ledge between two bodies that stand on each other: on = all pieces of that ledge round the body go with it, and the answer says so; off = only what is selected"),
    ("model.keep_tool", "off", "off: the tool of a cut, fuse, common, sheet.box or negative body is hidden once it has done its work (it still cuts; show row brings it back), the line in the project then ends in hide_tool; on: it stays shown (set model.keep_tool on|off)"),
    ("model.delete_repeated", "refuse", "deleting the row an array repeats (or the part an array hangs on): refuse = nothing is deleted, the answer says what to do; apart = the array is taken apart first, its other members stay as rows of their own; the line in the project then ends in apart (set model.delete_repeated refuse|apart)"),
    ("negative.follow", "on", "on: a part that is moved or turned takes its negative bodies (the holes made with negative) along, as rows of their own that keep their place in it; the line in the project then ends in with_negatives; off: they stay where they are, and what they cut changes (set negative.follow on|off)"),
    ("cut.keeps", "applied", "what Cut, Fuse and Common of the window begin with: applied = the result is a step of the part, which keeps the body of the tool; the tool is free after it (move, change or delete it: the part stays). live = the part follows the tool. The panel Combine has the switch for every single cut; a typed line is applied when it says apply. Negative bodies and the holes of fasteners are always live (set cut.keeps applied|live)"),
    ("loft.between", "smooth", "what loft does between its sections when the line does not say: smooth = even walls through all of them; ruled = straight from each section to the next. The line in the project always says it (set loft.between smooth|ruled)"),
    ("loft.match", "corners", "which point of a section goes to which of the next: corners = a corner goes to the corner that lies alike, one without a partner between its neighbours; length = one pair, and from there the length round the outline (set loft.match corners|length)"),
    ("sweep.seat", "drawn", "where the profile of a sweep stands when the line does not say: drawn = where it was drawn, on a plane that the path goes squarely through; zero = the zero point of its sketch runs along the path, X to its right, Y up. The line in the project always says it (set sweep.seat drawn|zero)"),
    ("sweep.keep", "square", "how the profile of a sweep is kept along a path that is not flat: square = square to the path, turning about it as little as it can; upright = always upright, corners of the path are joined (set sweep.keep square|upright)"),
    ("offset.corners", "round", "the outer corners of an offset outline when the line does not say: round = an arc about the corner; sharp = its two sides go on until they meet (set offset.corners round|sharp)"),
    ("shell.side", "in", "to which side the wall of a hollow part goes when the line does not say: in = the outside stays; out = the inside stays (set shell.side in|out)"),
    ("mirror.way", "join", "what the tool Mirror begins with; it keeps the way that was used last: join = the part and its mirror image become one body; replace = one half stays and its image takes the place of the other half; part = the image is a part of its own (set mirror.way join|replace|part)"),
    ("mirror.others", "keep", "what the tool Mirror does with those of several parts that would not be one body with their image; it keeps the choice that was used last: keep = only those that make one body are changed, the others stay as they are; new = the images of the others become new parts (set mirror.others keep|new)"),
    ("mesh.fit", "arcs", "what mesh.section draws where the plane of the open sketch cuts a mesh, when the line does not say: arcs = lines, arcs and circles; lines = lines only; spline = curves between the sharp corners. The line in the project always says it (set mesh.fit arcs|lines|spline)"),
    ("mesh.path", "relative", "how a saved project keeps the path of a mesh (stl.open): relative = seen from the folder of the project file when the mesh lies there or below, else the whole path; full = always the whole path (it shows the names of your folders); name = only the name of the file. A mesh is looked for by the kept path, then beside the project file, then in the folder import-stl beside the program (set mesh.path relative|full|name)"),
    ("sketch.direction_axes", "nearest", "how the axes of a plane given by a point and a direction are turned: nearest = the axis of the project that lies nearest to the plane is laid into it, so X or Y of the sketch is horizontal, vertical or frontal; horizontal = X of the sketch is always horizontal (set sketch.direction_axes nearest|horizontal)"),
    ("code.keep_on_error", "off", "a code (.cdc) that ends with an error: off = nothing of it is kept, the open project is as before; on = what it made before the error stays"),
    ("code.steps", "100", "after so many million steps of Lua a code is stopped: a loop without an end"),
    ("code.seconds", "300", "after so many seconds a code is stopped, its commands included (one command is never broken off)"),
    ("code.memory_mb", "256", "so much memory a code may take for its own values; the bodies do not count"),
    ("code.write_anywhere", "off", "off = the commands of a code that write files (file:step, file:save ...) write beside the code and below; on = anywhere"),
    ("code.reload", "on", "on = while the panel Code or the form of its parameters is open the code runs again when an editor writes its file; never over work that was done by hand"),
    ("code.open_shows", "parameters", "which panel comes when a code (.cdc) with parameters is opened: parameters = the form of its parameters beside the model, the panel Code stays closed; code = the panel Code alone; both. A code without parameters shows the panel Code (set code.open_shows parameters|code|both)"),
    ("run.refused", "fail", "what cadaster --run does when a line is refused: fail = the rest is run, the exit code is 1; ignore = the exit code stays 0 (as before 0.0.99 pre 1); stop = nothing is run after it, the exit code is 1. The words --refused fail|ignore|stop and --run-strict of the program come before it (set run.refused fail|ignore|stop)"),
    ("text.stroke", "0.125", "how wide the strokes of a text in a sketch are when its line does not say, in heights of a capital: 0.125 = an eighth (set text.stroke 0.1)"),
    ("text.spacing", "0.15", "the gap between two letters of a text when its line does not say, in heights of a capital"),
    ("mesh.within_mm", "0.02", "how far, in mm, what mesh.section draws may pass the points of the mesh, when the line does not say"),
    ("recognise.kinds", "flat", "what mesh.recognise looks for in a closed mesh, when the line does not say: flat = every flat region becomes one flat face, a round wall as many narrow ones. More kinds follow. The line in the project always says it (set recognise.kinds flat)"),
    ("recognise.angle_deg", "0.1", "triangles of a mesh count as one flat face when their directions differ by no more than this, in degrees; larger: slightly bent walls become flat; smaller: a rough mesh falls into more faces"),
    ("recognise.within_mm", "0.001", "and when their corners lie no farther than this from the plane, in mm"),
    ("recognise.several", "refuse", "a mesh that holds several separate bodies, when the line does not say which (shell 1, shell all): refuse = nothing is made, the answer says how many there are; all = a part of each (set recognise.several refuse|all)"),
    ("measure.compare_within_mm", "0.1", "measure compare tells how much of the area lies farther off than this, in mm, when the line does not say (within)"),
    ("measure.compare_chord_mm", "0.002", "a body is compared as triangles that lie within this of its surface, in mm (never finer than a hundred thousandth of its size)"),
    ("boolean.way", "many", "how the tools of a part are cut out of it: many = all tools that follow each other in one pass, also those that go through each other (one tool too, where a body has free-form walls); what that way refuses goes one by one. one = one after the other, as before 0.0.89: slow with many tools (set boolean.way many|one)"),
    ("boolean.proof", "near", "what is proved after a cut before it is taken: near = what the cut made and where it joins the rest: its time goes with the cut; whole = the whole body as well, after every cut. An export proves the whole body once in either case (set boolean.proof near|whole)"),
    ("boolean.proof_behind", "on", "on: with boolean.proof near the window proves the whole body behind you, in a thread, after every change; nothing is said when it is sound, else the part is marked in the tree and the status line says what is wrong and where. off: only an export and the command prove do it (set boolean.proof_behind on|off)"),
    ("model.precision_zero", "0.00001", "THE PRECISION OF ZERO of new models, in mm: two places nearer together than this are one place for a cut, a fuse and a common; what is farther apart stays apart. From 0.000001 to 0.001. Every model keeps its own and it is written with it into the file; that of one model is changed with the command precision 0.0001 row \"Part.1\" (set model.precision_zero 0.00001)"),
    ("boolean.zero_between", "coarser", "two models with different precisions of zero meet in a cut, fuse or common: coarser = the larger length counts there; finer = the smaller one; part = that of the part that is changed. For new projects; an open one: precision between finer (set boolean.zero_between coarser|finer|part)"),
    ("sketch.over_edge", "cut", "an outline on a face that touches the edge of the face or reaches over it, in a pull that adds or cuts: cut = a cut takes what lies in the material, an add adds the whole outline; refuse = the pull is refused. An outline that changes nothing at all is refused in either case (set sketch.over_edge cut|refuse)"),
    ("pull.way", "along", "the way of a pull the panel Extrude opens with, the one used last (the program writes this): along, against, two = two heights, whole = both sides and the number is the whole thickness, each = both sides and the number is the height of each side"),
    ("pull.last_along_height", "", "the height used last with Along (the program writes this)"),
    ("pull.last_against_height", "", "the height used last with Against (the program writes this)"),
    ("pull.last_two_height", "", "the height used last with two heights (the program writes this)"),
    ("pull.last_two_back", "", "the second height used last with two heights (the program writes this)"),
    ("pull.last_whole_height", "", "the whole thickness used last (the program writes this)"),
    ("pull.last_each_height", "", "the height of each side used last (the program writes this)"),
    ("pull.last_shift", "", "the shift of the sketch used last (the program writes this)"),
    ("model.default_height_mm", "40", ""),
    ("names.number", "always", "a name you give to a row (part name, rename, assembly name ...): always = it always gets a number (\"Base\" makes Base.1, the next one Base.2); on_clash = a number only when the name is taken. Rows that are there keep their names (set names.number always|on_clash)"),
    ("files.dialog", if cfg!(windows) { "system" } else { "typed" }, "how Open, Save as, Save part, Insert, Open STEP, Save STEP and Save STL ask for a file: system = the ordinary file window of Windows; typed = the way of the program itself (a typed name, a list of files, the folder exports). Only Windows has system; scripts, macros and MCP never open a window (set files.dialog system|typed)"),
    ("start.first_sketch", "on", "on: a new project (the first start, New project, F2) begins with an empty sketch Sketch.1 on XY, open, a row like every sketch. While nobody has touched it, it is in no saved file and closing asks nothing; a command that makes a sketch or a part takes its place (set start.first_sketch on|off)"),
    ("files.start_with", "empty", "what the program begins with: empty = a new, empty project (work of the last session that is in no file is the first line of File > Open); last = the working project of the last session, as before (set files.start_with empty|last)"),
    ("files.recent_count", "12", "how many files File > Open shows of those opened or saved lately, 0 to 100 (set files.recent_count 20)"),
    ("files.open_into", "add", "a project file while the project holds something. The button Open, a file dropped on the window and a double click on a file open it in place of the open project and ask first when that has work that is in no file; the button Insert adds. add = that, and a typed line (open file x.cdf) adds the rows: names that are taken get the next number, one undo takes the file away; replace = the line opens in place too, and nothing asks; ask = Open asks whether to add or to open in place. The project that was open is kept as project-old.cadaster"),
    ("app.one_window", "on", "on: a file opened by a double click or dropped on the program file goes to the window that is open already; off: every start is a window of its own"),
    ("app.free_file", "on", "on: the program file can be replaced by a new version while the program (or cadaster --mcp for a language model) runs: the running file moves into work\\running and an equal copy takes its place; off: a running program keeps its file. Only Windows needs it. It counts from the next start"),
    ("app.start_slow_s", "3", "when the start of the window took longer than this (seconds) the status line says how long and what was slowest; 0 = never. Every start is written to work\\start.log either way"),
    ("files.handles", "on", "in a project file written in commands: on = a thing a later command speaks of gets a handle (part_7 = body:extrude { ... }) and the command says it; off = commands say the label of the row, and only the handles somebody wrote are there"),
    ("files.commands", "old", "how the program writes the commands of a project and of its log: old = name value pairs, as ever; luaml = space:verb { name = value, ... }, as the commands stand in a code (.cdc). Both forms are read whatever it says"),
    ("files.default_kind", "cdf", "the kind of file Save as writes when the name has no ending: cdf = the formula (the commands, small, readable text); cdg = the full file: formula, finished bodies and a picture (larger, opens without building)"),
    ("files.preview_size", "256", "the picture in a .cdg file is this many pixels wide and high, 0 to 1024; 0 = no picture"),
    ("files.preview_look", "render", "the picture in a .cdg file: render = made by the picture renderer (white ground, grey shading, the settings picture.*), view = as the view of the window is turned, in its colors (as before)"),
    ("picture.view", "corner", "the view of exported pictures and of the preview of a .cdg: corner, front, back, left, right, top or bottom"),
    ("picture.outline", "silhouette", "thin dark lines in a picture: silhouette = around a part and where one wall stands before another, edges = also along sharp edges, off = none"),
    ("picture.colour", "grey", "grey = every part grey (good on a black-and-white printer), part = each in its color"),
    ("picture.background", "#ffffff", "the ground of a picture"),
    ("picture.smooth_deg", "32", "edges flatter than this many degrees are smoothed in a picture, sharper ones stay sharp"),
    ("picture.supersample", "2", "a picture is drawn this many times larger and scaled down, for smooth outlines (1 to 4)"),
    ("picture.size", "1024", "one picture: pixels wide and high (command picture file)"),
    ("picture.atlas_cell", "430", "atlas: the height of one cell in pixels; its width follows"),
    ("picture.atlas_columns", "12", "atlas: cells beside each other"),
    ("picture.atlas_names", "on", "atlas: the name under each part: on or off"),
    ("picture.atlas_scale", "one", "atlas: one = all parts at one scale (a tall part is tall), each = each fills its cell"),
    ("picture.what", "one", "what the panel Save picture makes: one = one picture, atlas = a grid of parts"),
    ("model.up_axis", "y", "which axis of the world points up in a NEW project: y (the floor is the plane XZ) or z (the floor is the plane XY)"),
    ("import.ask_over_mb", "10", "a STEP file larger than this (MB) is opened in the window only after a question"),
    ("export.failed_cut", "warn", "STEP and STL of a part with a cut or a hole that could not be made (the list says NOT cut): warn = the file is written, and the answer and the status line name the part and what is wrong with it; refuse = no file is written, and the word anyway at the end of the line writes it nevertheless (set export.failed_cut warn|refuse)"),
    ("export.tools", "off", "bodies that only take material away (negative bodies, and the tools of cut that have no material, come from no file or library and that no other body cuts, joins or drills) in STEP and STL of an assembly or the project: off = they are left out and the answer names them; on = they are written like parts. step file ... row <name> writes one in either case (set export.tools off|on)"),
    ("export.up_axis", "same", "STEP and STL of an assembly or the project: same = as in the project; y or z = the file is turned so that this axis points up (slicers want z)"),
    ("model.height_step_mm", "1", "the + and - of the extrude panel change the height by this"),
    ("model.angle_step_deg", "5", "the + and - of the extrude panel change the angle by this"),
    ("model.chamfer_angle_deg", "30", "the angle between cone and face a cone cut starts with (30 for bolts and nuts)"),
    ("model.fillet_tolerance", "0.000001", "a round face of a fillet that has no simple form (no cylinder, no torus) lies at most this far (mm) from the true one; coarser is smaller and faster. Written into the fillet when it is not 0.000001"),
    ("model.chamfer_circle_part", "0.93", "the circle of a cone cut made from the face menu: this part of the largest circle that fits the face"),
    ("move.cut", "release", "the tool Move, while the mouse holds an arrow or a ball and something that cuts goes with it (a negative body, a bolt, the tool of a cut or fuse) or the part such a thing cuts: release = the picture moves at once and the cuts stay as they were until the button is let go, then they are made once; live = they are made again at every step, which takes seconds on a vase (set move.cut release|live)"),
    ("move.turn_step_px", "4", "the tool Move: the step of a turn (15, 5, 1, 0.5 or 0.1 degrees) is the finest that is still this many pixels of way for the mouse; the farther the mouse is from the pivot, the finer the step"),
    ("move.shift_step_px", "8", "the tool Move: the step of a shift (100, 50, 10, 5, 1, 0.5, 0.1, 0.05 or 0.01 mm) is the finest that is still this many pixels long at the zoom of this moment; a drag of what is selected with the Select tool also has the steps 0.02, 0.2, 2 and 20, half as many pixels long"),
    ("model.move_arrow_pixels", "90", "the length of the move arrows on the screen"),
    ("model.drag_round_mm", "1", "a height dragged with the arrow is rounded to this (not while the no-snap key is held)"),
    ("sketch.after_pull", "close", "what an accepted pull of the window does with its sketch: close = the sketch is closed (it stays in the tree; double click opens it again), stay = it stays open and what is drawn next goes into it"),
    ("sketch.tool_at_start", "none", "the drawing tool that is on in a new project: none = nothing until a tool is chosen, rect = Rectangle"),
    ("model.chord_part_of_size", "0.0004", "round faces are cut into flat pieces; the error is this part of the body size"),
    ("model.chord_min_mm", "0.005", ""),
    ("model.edge_lift_pixels", "1.5", "edges are drawn this much in front of their faces"),
    ("parts.on_one", "split", "material and color given to some instances of a part: split = these get a part of their own on the same model, the others stay what they are; all = every instance of the part changes. (part set row .. all changes all in any case)"),
    ("parts.count", "all", "the parts list (the command parts) counts: all = every row, hidden ones too; shown = only what is shown. Bodies that only work on another part (the tool of a cut, a fuse, a negative body) are never counted"),
    ("parts.shades", "on", "on: parts on the same model that would have the same color (a bolt 8.8 and one of A2-70) are drawn darker and lighter by turns; off: all in the color of their library or material"),
    ("tree.group", "part", "the tree lays equal rows together in folders that fold: part = the instances of one part (same model, material, strength, coating ...); body = everything on one model; off = no folders, every row by itself"),
    ("tree.fold_from", "10", "a folder of the tree with this many rows or more starts folded"),
    ("tree.bodies", "on", "on: the body lies inside its part in the tree, one level deeper (a part that stands once: click the + at the right); off: it is not shown"),
    ("light.from_left", "0.40", "where the light comes from, seen on the screen"),
    ("light.from_above", "0.55", ""),
    ("light.from_viewer", "0.73", ""),
    ("light.shadow_brightness", "0.30", "brightness of a face the light does not reach"),
    ("light.lit_brightness", "0.75", "added for a face that looks straight at the light"),
    ("layout.tabs_height", "27", "pixels"),
    ("layout.ribbon_height", "124", "tabs and buttons together, with one row of tabs (more rows of tabs make the ribbon higher); every ribbon set has this height unless its file says height = .."),
    ("layout.icon_large_most", "42", "a picture with its word under it is at most this large, in pixels"),
    ("layout.icon_small_most", "18", "a picture before its word, or one of three over each other, is at most this large, in pixels"),
    ("layout.tab_width", "96", ""),
    ("layout.button_min_width", "58", ""),
    ("layout.tree_width", "250", "the width of the tree at the left, in pixels (80 up to half of the window): drag its right border; a double click on the border gives 250 again"),
    ("layout.row_height", "20", ""),
    ("layout.tree_indent", "16", ""),
    ("layout.tree_wheel_rows", "3", "one step of the wheel slides the tree by this many rows (with Shift: sideways)"),
    ("layout.menu_width", "260", ""),
    ("layout.name_max_letters", "40", ""),
    ("windows.material", "", "where the list of materials stood and how large it was: x y width rows (the program writes this)"),
    ("windows.thickness", "", ""),
    ("windows.open", "", ""),
    ("windows.insert", "", ""),
    ("windows.settings", "", "the settings window: x y width height (the program writes this)"),
    ("windows.sketch", "", ""),
    ("windows.look_preset", "", ""),
    ("windows.look_preset_page", "", ""),
    ("windows.look_accent", "", ""),
    ("windows.look_accent_page", "", ""),
    ("windows.flange_preset", "", ""),
    ("windows.only_preferred", "", "the table lists that show only preferred rows: their table names with spaces (thickness fasteners flange_presets; the program writes this)"),
    ("windows.pinned", "", "the table lists that stay open after a choice: their table names with spaces (the program writes this)"),
    ("windows.flange_angle", "", ""),
    ("windows.flange_angle_page", "", ""),
    ("windows.flange_height", "", ""),
    ("windows.flange_height_page", "", ""),
    ("windows.flange_wall_left", "", ""),
    ("windows.flange_wall_left_page", "", ""),
    ("windows.flange_wall_right", "", ""),
    ("windows.flange_wall_right_page", "", ""),
    ("windows.flange_rim", "", ""),
    ("windows.flange_rim_page", "", ""),
    ("windows.flange_rim_left", "", ""),
    ("windows.flange_rim_left_page", "", ""),
    ("windows.flange_rim_right", "", ""),
    ("windows.flange_rim_right_page", "", ""),
    ("windows.flange_slit", "", ""),
    ("windows.flange_slit_page", "", ""),
    ("windows.flange_gap", "", ""),
    ("windows.flange_gap_page", "", ""),
    ("windows.ribbon", "", ""),
    ("view.ribbon", "default", "the ribbon set that is shown: the name of a file in settings\\ribbons without .lua (default, direct or your own copy); the list at the right end of the tabs, or the command ribbon set <name>"),
    ("view.ribbon_less", "off", "on: the ribbon shows only the main tools of every tab (full-height buttons and rows with level = \"main\"); the button Less, or the command ribbon less on|off|switch"),
    ("view.ribbon_folded", "off", "on: the ribbon is folded away, only the tabs stay; a click on a tab shows its buttons over the view until a tool is chosen (the small button at the right end of the tabs, or the command ribbon fold on|off|switch)"),
    ("view.ribbon_tab_rows", "follow", "tabs of the ribbon that do not fit into one row: follow = they stand in several rows and the row of the open tab comes down to the ribbon; fixed = several rows that stay where they are, the open tab is only marked; one row = one row that scrolls by two small arrows (set view.ribbon_tab_rows follow|fixed|one row, or the page Ribbon of Settings)"),
    ("view.tree_hidden", "off", "on: the tree at the left is hidden and the view takes its room (the command view tree on|off|switch; view full on = ribbon folded and tree hidden)"),
    ("addons.sheet", "on", "the sheet-metal add-on: on or off (off: no tab, button or menu line of it in any ribbon set, its typed commands are refused; projects that hold them still open). Command: set addons.sheet off"),
    ("view.mesh_lines", "off", "the net of triangles over the bodies: off; stl = the triangles that an STL file gets with the stl.* settings; screen = those of the picture, which change with the size on the screen (set view.mesh_lines off|stl|screen, button Mesh in View > Show)"),
    ("view.seams", "off", "on: the seam edges of round faces (the line where a ball, a ring or a wall closes on itself) are drawn and picked like any edge; off: they are not (set view.seams on|off)"),
    ("view.theme", "dark", "dark or light: light replaces every color that still has its dark starting value by a light one (File > Theme)"),
    ("view.tint_hue", "218", "the hue of the tint of the interface, 0..360 degrees (218 = the blue-grey it starts with); panels, ribbon, tree, lists, buttons, frames and text take it, each keeping its lightness"),
    ("view.tint_strength", "50", "how strong the tint is, 0..100 (0 = a neutral grey interface, 50 = the starting look, 100 = strongly colored)"),
    ("view.accent", "#ffb020", "the highlight color: the mark of the active part, the selected rows, the lit tool and the face under the mouse follow it (the starting orange changes nothing)"),
    ("view.lines", "theme", "theme (every line keeps its own color) or one color #000000 for the edges and the sketch lines (the Print preset)"),
    ("view.accent_custom", "", "your own accent colors for the Custom tab of the list in the Look page (#rrggbb with a space between; the program writes this)"),
    ("view.background", "theme", "the background of the 3D view: theme (the color of the theme), one color #1c2028, two colors #101418 #2a3340 (top to bottom) or three (top, middle, bottom)"),
    ("view.background_middle", "50", "percent from the top where the middle color of three sits"),
    ("view.background_angle", "0", "direction of the gradient in degrees: 0 top to bottom, 90 left to right"),
    ("colors.background", "#0e1118", "the ground of the 3D view when it is one color (look.ground_gradient off)"),
    ("colors.ground_top", "#1e293b", "the ground of the 3D view at its top, below the ribbon (look.ground_gradient on)"),
    ("colors.ground_middle", "#13222c", "... at look.ground_middle_at, where the plane of a new sketch lies"),
    ("colors.ground_bottom", "#0b1117", "... at its bottom, above the status lines"),
    ("look.ground_gradient", "on", "on: the ground of the 3D view runs through colors.ground_top, ground_middle and ground_bottom; off: the one color colors.background. A background set by view.background wins over both"),
    ("look.ground_middle_at", "0.5", "the place of the middle color, 0 (top of the view) to 1 (bottom)"),
    ("colors.panel", "#2d313c", "the ground of panels, menus, lists and windows"),
    ("colors.tab_strip", "#252932", "the strip the tabs stand in"),
    ("colors.button", "#3a414f", "a button; how it stands out: numbers.gui.look.*"),
    ("colors.highlight", "#2860d4", "what is on: the tool in use, the main button of a panel, a tick"),
    ("colors.active_mark", "#ffb020", "the mark of the active part in the tree"),
    ("colors.text", "#d3d7dd", ""),
    ("colors.text_dim", "#959daa", ""),
    ("colors.text_hidden", "#6c7482", ""),
    ("colors.text_box", "#1d2129", "the ground of fields, and of the labels in the drawing area"),
    ("colors.ribbon", "#333945", "the ground of the ribbon (its fall of brightness: numbers.gui.look.ribbon_fall)"),
    ("colors.captions", "#2a303b", "the strip with the names of the groups under the ribbon"),
    ("colors.tree", "#1d2129", "the ground of the rows of the tree"),
    ("colors.chosen", "#2a4065", "the bar of the chosen row"),
    ("colors.strip", "#29303a", "title strips of panels, the box of the status line, the strip of the hints, tool tips"),
    ("colors.frame", "#464d59", "the frame of panels, menus, lists and boxes"),
    ("colors.text_on", "#f2f6ff", "the word on what is on"),
    ("colors.warning", "#ff7766", ""),
    ("colors.icon", "#9fc4ee", ""),
    ("colors.sketch", "#ffffff", "the lines, arcs and circles that are drawn in a sketch"),
    ("colors.drawing", "#4cdd2c", "the line or shape that is being drawn and is not finished yet"),
    ("colors.preview", "#66ccff", ""),
    ("colors.region", "#25506e", "a region of a sketch that is picked before a tool is open"),
    ("colors.region_add", "#7ad394", "a region that a pull takes and that adds material"),
    ("colors.region_cut", "#f0958a", "a region that a pull takes and that takes material away"),
    ("colors.region_over", "#3d7ba3", "the region of a sketch under the mouse"),
    ("colors.helper_line", "#6f86b3", ""),
    ("colors.helper_axis", "#c9d8ff", "a helper line that runs through the origin of its sketch along U or V (drawn dash-dot: sketch.center_pattern)"),
    ("colors.helper_over", "#5ff0e0", "an auxiliary, a center or a helper line under the mouse (it keeps its dashes)"),
    ("colors.helper_selected", "#17c9b4", "such a line when it is picked"),
    ("colors.point_over", "#ff8cf0", "a corner of a sketch under the mouse: a hollow square"),
    ("colors.size_over", "#c79bff", "a set size under the mouse: a frame round its number"),
    ("colors.grid", "#1c212b", ""),
    ("colors.plane", "#4d5a70", ""),
    ("colors.sketch_front", "#3ddc6a", "the faint fill of the open sketch seen from its front, the side its normal points to (how strong: view.sketch_fill_opacity)"),
    ("colors.sketch_back", "#4a8cff", "... and seen from its back"),
    ("colors.size_set", "#ffd070", "a size the person has set"),
    ("colors.edge", "#10141a", ""),
    ("colors.active", "#30e070", "the active part in the view: its outline, its edges and a thin layer over its faces (how thick: view.active_opacity)"),
    ("colors.selected", "#ff8a1a", "what is selected: its outline, its edges and a thin layer over its faces (how thick: view.selected_opacity)"),
    ("colors.selected_last", "#ff8a1a", "the face or the part that was selected last: its outline, its edges and a layer over it (how thick: view.selected_last_opacity)"),
    ("colors.hover_face", "#ffe98a", "the layer over the face or the part under the mouse (how thick: view.hover_opacity)"),
    ("colors.hover_edge", "#ffe066", "the outline of the face under the mouse, an edge under the mouse and the short note beside the mouse"),
    ("colors.draft", "#4f7fb8", "what is offered and not made yet: a new vase or gear while its numbers are typed, a line a run can go on with"),
    ("colors.measure", "#ff66cc", ""),
    ("colors.handle", "#f2a33a", "the arrow that faces and parts are dragged by"),
    ("colors.handle_add", "#4fc36a", "the arrow of a pull that adds material"),
    ("colors.handle_cut", "#e8604a", "the arrow of a pull that takes material away"),
    ("colors.section", "#ffd24a", "the lines where the plane of the sketch cuts a body"),
    ("colors.mesh_reference", "#7d8fa3", "a mesh that is shown as a reference to model over (stl.open)"),
    ("colors.surface_plane", "#6f9fd0", "mesh.surfaces: the flat patches of a mesh"),
    ("colors.surface_cylinder", "#e0a030", "mesh.surfaces: patches that lie on a cylinder"),
    ("colors.surface_cone", "#3fae86", "mesh.surfaces: patches that lie on a cone"),
    ("colors.surface_sphere", "#c583c9", "mesh.surfaces: patches that lie on a sphere"),
    ("colors.surface_torus", "#d9663f", "mesh.surfaces: patches that lie on a torus"),
    ("colors.surface_free", "#85898e", "mesh.surfaces: patches that lie on none of these"),
    ("colors.section_face", "#5c4d33", "the face of the cut in a section"),
    ("colors.sheet_slanted", "#ff2020", "an edge face of a sheet part that is not square to its main surface: the more slanted, the more of this color (sheet.slanted_start, sheet.slanted_full_deg)"),
    ("detail.holes", "1", "1: the negative bodies of fasteners cut their holes into the other parts (the command: detail holes on|off)"),
    ("detail.countersinks", "1", "1: with their countersinks and counterbores (detail sinks on|off)"),
    ("detail.hole_chamfer_mm", "0", "the edges of those holes get a chamfer this wide; 0: none (detail chamfer <mm>)"),
    ("stl.deviation_mm", "0.1", "STL: the largest distance between a facet and the true surface, mm. Smaller = finer and larger files. The nets that follow the shape come first: it need not be met exactly"),
    ("stl.angle_deg", "20", "STL: the largest angle between neighbouring facets along a curved direction, degrees (0 = none). It makes small roundings and holes finer than the deviation alone would"),
    ("stl.warn_mb", "30", "STL: the answer of a saved file warns when it is larger than this many MB (0 = never)"),
    ("stl.chord_mm", "0", "STL: the old name of stl.deviation_mm (up to 0.0.90), read from old files; 0 = not set, and 0.01, its old starting value, counts as not set"),
    ("stl.mesh", "regular", "STL: regular = every curved face of every body is a net of rings and rows with nearly square cells, fine only where something is small, faces = the triangles that the faces need, long and thin (as before 0.0.82, smaller files)"),
    ("stl.grade", "2", "STL: with stl.mesh regular, how many times longer a side may be than the one beside it (1.2 to 3): smaller = softer changes and more triangles"),
    ("stl.vase_mesh", "regular", "STL: regular = the wall of a vase is an even net of rings and columns made from its numbers, faces = the triangles of its faces (long slivers, as before 0.0.77)"),
    ("stl.edge_mm", "0", "STL: the longest side of a triangle in the regular nets, mm; 0 = a thirtieth of the size of the body (flat faces a tenth), for a vase an eightieth. stl.deviation_mm and stl.angle_deg make it finer where they must"),
    ("stl.flat_faces", "even", "STL: even = the flat faces of every body are filled with well shaped triangles and some points inside, plain = with as few triangles as possible (fans and slivers, as before 0.0.77). The shape of the body is the same"),
    ("stl.pose", "own", "STL of ONE part: own = in the coordinates of the part, upright as it was built (a vase stands on its foot however it was laid in the project); project = as it stands in the project, moved and turned. An assembly and the whole project are always written as they stand (set stl.pose own|project; stl file ... pose project for one file)"),
    ("stl.fastener_threads", "1", "STL: 1 = threaded standard parts are written with their real thread, 0 = as the smooth bodies on the screen"),
    ("stl.thread_clearance_mm", "0.1", "STL: a printed screw thread is made this much thinner and a nut thread this much wider"),
    ("colors.thread", "#5f8f86", "a threaded surface: the tagged length of a cylinder or hole and its lead-in chamfer"),
    ("colors.thread_line", "#12201e", "the thin line that shows the pitch of a thread tag"),
    ("colors.axis_x", "#ff5555", ""),
    ("colors.axis_y", "#55dd55", ""),
    ("colors.axis_z", "#6699ff", ""),
    ("colors.part_1", "#9db8d6", "parts take these colors in turn"),
    ("colors.part_2", "#e0b080", ""),
    ("colors.part_3", "#9bd0a8", ""),
    ("colors.part_4", "#c8a2dc", ""),
    ("colors.part_5", "#dc9a9a", ""),
    ("colors.part_6", "#98d2d2", ""),
    ("colors.standard_part", "#c9a43c", "parts of a library that are bought as they are (bolts, bearings, pins); a color of the part itself (color hex ...) or of its library wins"),
    ("colors.stock_part", "#b5aa8e", "parts of a library that are sawn and cut (profiles)"),
    ("measure.angle_digits", "3", "decimals of a measured angle in the view, 0 to 12 (of the seconds when the unit is deg_min_sec); the answer line shows up to six more"),
    ("measure.angle_unit", "deg", "how a measured angle is written: deg, deg_min_sec or rad"),
    ("mcp.port", "47800", "the window listens here (this computer only) for language models that come through cadaster --mcp; 0 = off"),
    ("keys.select", "V", "a key by its place on the keyboard: a letter, F1..F12, Tab, Space, Home, End, Delete, Insert"),
    ("keys.line", "L", ""),
    ("keys.rectangle", "R", ""),
    ("keys.circle", "C", ""),
    ("keys.polygon", "Y", "a regular polygon: center, then a corner, or type the size across its flat sides"),
    ("keys.measure", "M", "distance from the middle of an edge (or the center of a circle) to a face, square to the face"),
    ("keys.measure_angle", "I", "the angle between two faces, edges or sketch lines, of one edge between its faces, or at a corner of three points"),
    ("keys.parallel", "K", "a helper line parallel to a clicked line, through a clicked point"),
    ("keys.perpendicular", "J", "the same, square to the clicked line"),
    ("keys.at_angle", "U", "the same, at a typed angle to the clicked line"),
    ("keys.auxiliary", "X", "auxiliary: with sketch lines or circles selected it makes them auxiliary (or real again); with nothing selected it switches the drawing mode, so that the next lines, rectangles and circles are auxiliary (aux mode on|off)"),
    ("keys.toggle_grid", "G", ""),
    ("keys.toggle_snap", "B", ""),
    ("keys.extrude", "E", ""),
    ("keys.revolve", "T", ""),
    ("keys.chamfer", "D", "chamfers on edges of the active part"),
    ("keys.sheet", "Q", "sheet: a closed outline becomes a flat sheet, an open chain of lines a bent profile"),
    ("keys.move", "W", "move the selected parts along arrows"),
    ("keys.sketch_or_3d", "Tab", ""),
    ("keys.new_project", "F2", "an empty project; the old one is kept as project-old.cadaster"),
    ("keys.undo", "Z", "takes back the last command of the whole project (new part, delete, extrude, a sketch line ...)"),
    ("keys.delete", "Delete", "deletes the selected faces of a body, else the selected part, assembly or plane"),
    ("keys.clear_sketch", "N", ""),
    ("keys.save_step", "S", ""),
    ("keys.new_part", "P", ""),
    ("keys.new_assembly", "A", ""),
    ("keys.sketch_on_face", "O", "a new part sketched on the selected flat face"),
    ("keys.view_front", "F", "look straight at the sketch plane of the active part"),
    ("keys.view_corner", "H", ""),
    ("keys.section", "F3", "show the bodies cut open by the plane of the open sketch, and whole again (command section switch)"),
    ("keys.view_fit", "Home", "show the whole active part"),
    ("keys.command_line", "F4", "opens the command line at the bottom of the window (every command of docs/commands.md can be typed there)"),
    ("keys.mark", "", "a named point in the open sketch, for fix and join"),
    ("view.fit_after_build", "off", "on: the view is fitted by itself when the first body is made, and a fitted view is fitted again to a new body when a panel closes; off: a build never moves the view, Fit does (set view.fit_after_build on|off)"),
    ("view.show_axes", "on", "off: the axes of the world are not drawn (set view.show_axes on|off, button Axes in View > Show)"),
    ("view.show_sizes", "on", "off: the numbers of the sizes are not written on the lines and circles of a sketch (set view.show_sizes on|off, button Sizes in View > Show)"),
    ("view.show_sketches", "on", "off: sketches are not drawn among the bodies and cannot be clicked there; a sketch that is drawn in or pulled is shown all the same (a sketch that a part was pulled from: sketch.hide_after_pull) (set view.show_sketches on|off, button Sketches in View > Show)"),
    ("view.show_aux", "on", "off: auxiliary, center and helper lines of sketches are not drawn (set view.show_aux on|off, button Aux lines in View > Show)"),
    ("mouse.tab_wheel", "normal", "the wheel over the tabs of the ribbon: normal = wheel down goes to the next tab to the right; inverted = to the left. It turns only this (set mouse.tab_wheel normal|inverted)"),
    ("keys.line_arc", "Space", "while a chain is drawn with the tool Line: from line to arc and back (these three count only while something is drawn, so another action may have the same key)"),
    ("keys.close_chain", "F5", "while a chain is drawn: closes the outline with a line back to its first point"),
    ("keys.take_back_piece", "Backspace", "while something is drawn: takes its last click back"),
    ("keys.smooth_end", "Space", "tool Spline: takes the end of a line or curve under the mouse, and the spline goes on from it, or ends in it, without a corner (counts only in that tool)"),
    ("sketch.select_kind", "all", "what a selection takes in a sketch (frame, click, Ctrl + click): all, real (drawn lines, arcs, circles) or helper (helper and auxiliary lines). The buttons All, Real lines, Helper lines write it; the last choice is kept. A lesson begins with all (set sketch.select_kind all|real|helper)"),
];

/// the action of keys.<name> as the letter app.rs knows it by
const ACTIONS: &[(&str, char)] = &[
    ("select", 'v'), ("line", 'l'), ("rectangle", 'r'), ("circle", 'c'), ("polygon", 'y'), ("measure", 'm'), ("measure_angle", '\u{e021}'), ("parallel", 'q'), ("perpendicular", 'w'), ("at_angle", 't'), ("auxiliary", '\u{e020}'), ("toggle_grid", 'g'), ("toggle_snap", 'b'), ("extrude", 'e'), ("revolve", 'd'), ("sheet", 'j'), ("chamfer", crate::fillet_panel::CHAMFER_KEY), ("move", 'i'), ("sketch_or_3d", '\t'), ("undo", 'z'), ("new_project", 'k'), ("delete", '\x7f'),
    ("clear_sketch", 'n'), ("save_step", 's'), ("new_part", 'p'), ("new_assembly", 'a'), ("sketch_on_face", 'o'), ("view_front", 'f'), ("view_corner", 'h'), ("view_fit", 'x'), ("section", '!'), ("command_line", crate::command_line::KEY), ("mark", crate::drawing::MARK_KEY),
];

pub struct Settings {
    values: HashMap<String, String>,
    /// the colors the tint derives (tint.rs), worked out once after every change of a value
    derived: std::sync::Mutex<Option<Vec<(&'static str, u32)>>>,
    /// what was wrong in the file, for the note line
    pub problem: Option<String>,
}

/// the settings that change what is modelled (sizes, steps, rounding, the sheet library) are
/// in settings-modeling.lua; how the program looks and is handled (window, mouse, keys,
/// colors, sizes on the screen) is in settings-interface.lua. Both are LuaML (luaml.rs):
/// one table per group, numbers as numbers, everything else as text in quotes.
/// Then one file per add-on with settings, settings-<add-on>.lua in the folder of the add-on.
pub fn files() -> &'static [&'static str] {
    static F: std::sync::OnceLock<Vec<&'static str>> = std::sync::OnceLock::new();
    F.get_or_init(|| {
        let mut v = vec!["settings-interface.lua", "settings-modeling.lua"];
        v.extend(ADDONS.iter().filter(|a| has_file(a)).map(|a| -> &'static str { Box::leak(format!("settings-{}.lua", a.name).into_boxed_str()) }));
        v
    })
}

// the add-on has settings of its own
fn has_file(a: &Addon) -> bool {
    a.settings.iter().any(|s| s.0.split_once('.').is_some_and(|k| k.0 == a.name))
}

// the add-on whose settings lie in this file (None: a file of the core)
fn addon_of(file: usize) -> Option<&'static Addon> {
    ADDONS.iter().copied().filter(|a| has_file(a)).nth(file.checked_sub(2)?)
}

// every setting, the ones of a section together, sections in the order they first come in
pub(crate) fn table() -> &'static [Setting] {
    static T: std::sync::OnceLock<Vec<Setting>> = std::sync::OnceLock::new();
    T.get_or_init(|| {
        let all = DEFAULTS.iter().copied().chain(ADDONS.iter().map(|a| a.switch)).chain(ADDONS.iter().flat_map(|a| a.settings.iter().copied()));
        let mut sections: Vec<&str> = vec![];
        let mut v: Vec<(usize, Setting)> = vec![];
        for s in all {
            let name = s.0.split('.').next().unwrap_or("");
            let at = sections.iter().position(|x| *x == name).unwrap_or_else(|| {
                sections.push(name);
                sections.len() - 1
            });
            v.push((at, s));
        }
        v.sort_by_key(|x| x.0);
        v.into_iter().map(|x| x.1).collect()
    })
}

/// a setting that was given a new name in the same place: files and `set` lines keep the old one working
pub(crate) fn renamed(key: &str) -> &str {
    match key {
        "sketch.centre_pattern" => "sketch.center_pattern",
        k => k,
    }
}

/// the colors of the light theme
const LIGHT: &[(&str, &str)] = &[
    ("colors.sketch_front", "#1f9d48"),
    ("colors.sketch_back", "#2563d8"),
    ("colors.background", "#e9edf2"),
    ("colors.ground_top", "#e1e8f2"),
    ("colors.ground_middle", "#f4f6f9"),
    ("colors.ground_bottom", "#e3e7ed"),
    ("colors.panel", "#eceff3"),
    ("colors.tab_strip", "#d3d9e1"),
    ("colors.button", "#e3e8ee"),
    ("colors.highlight", "#8db4e6"),
    ("colors.active_mark", "#d07a00"),
    ("colors.text", "#1c2128"),
    ("colors.text_dim", "#566070"),
    ("colors.text_hidden", "#98a0ac"),
    ("colors.text_box", "#ffffff"),
    ("colors.ribbon", "#e6eaef"),
    ("colors.captions", "#dbe1e8"),
    ("colors.tree", "#fafbfd"),
    ("colors.chosen", "#b5d0f3"),
    ("colors.strip", "#dfe4eb"),
    ("colors.frame", "#a9b2be"),
    ("colors.text_on", "#0c1420"),
    ("colors.warning", "#c22a1a"),
    ("colors.icon", "#28588f"),
    ("colors.sketch", "#1c2128"),
    ("colors.drawing", "#168a00"),
    ("colors.preview", "#0077bb"),
    ("colors.region", "#a9cfe6"),
    ("colors.region_add", "#8fdba6"),
    ("colors.region_cut", "#f2a79c"),
    ("colors.region_over", "#cde4f1"),
    ("colors.helper_line", "#5a72a8"),
    ("colors.helper_axis", "#2a4178"),
    ("colors.helper_over", "#00a896"),
    ("colors.helper_selected", "#006e63"),
    ("colors.point_over", "#c0187c"),
    ("colors.size_over", "#7b3fd1"),
    ("colors.grid", "#d5dae1"),
    ("colors.plane", "#8794aa"),
    ("colors.size_set", "#9a5b00"),
    ("colors.edge", "#20262e"),
    ("colors.active", "#008a35"),
    ("colors.selected", "#ff7a00"),
    ("colors.selected_last", "#ff7a00"),
    ("colors.hover_face", "#ffe98a"),
    ("colors.draft", "#6f9fd8"),
    ("colors.hover_edge", "#b07a00"),
    ("colors.measure", "#c0208a"),
    ("colors.handle", "#d98200"),
    ("colors.handle_add", "#1f9a42"),
    ("colors.handle_cut", "#cc3a22"),
    ("colors.section", "#b06a00"),
    ("colors.mesh_reference", "#a9b8c6"),
    ("colors.surface_plane", "#8fb8e0"),
    ("colors.surface_cylinder", "#f0bc55"),
    ("colors.surface_cone", "#66c9a4"),
    ("colors.surface_sphere", "#d9a3dc"),
    ("colors.surface_torus", "#ee8a66"),
    ("colors.surface_free", "#b4b8bc"),
    ("colors.section_face", "#ead9b8"),
    ("colors.sheet_slanted", "#e01010"),
    ("colors.thread", "#5f9a8f"),
    ("colors.standard_part", "#c0942a"),
    ("colors.stock_part", "#b0a282"),
    ("colors.thread_line", "#20302e"),
    ("colors.axis_x", "#d02020"),
    ("colors.axis_y", "#1f9a1f"),
    ("colors.axis_z", "#2a5fd0"),
];

const MODELING: &[&str] = &[
    "parts.on_one", "parts.count", "model.default_height_mm", "model.up_axis", "import.ask_over_mb", "export.up_axis", "export.failed_cut", "export.tools", "cut.keeps", "loft.between", "loft.match", "sweep.seat", "sweep.keep", "offset.corners", "model.precision_zero", "boolean.zero_between", "run.refused", "code.open_shows", "code.keep_on_error", "code.steps", "code.seconds", "code.memory_mb", "code.write_anywhere", "code.reload", "sketch.direction_axes", "text.stroke", "text.spacing", "shell.side", "mirror.way", "mirror.others", "mesh.fit", "mesh.path", "mesh.within_mm", "recognise.kinds", "recognise.angle_deg", "recognise.within_mm", "recognise.several", "boolean.way", "boolean.proof", "boolean.proof_behind", "sketch.over_edge", "negative.follow", "move.cut", "model.height_step_mm", "model.angle_step_deg", "model.chamfer_angle_deg", "model.chamfer_circle_part", "model.fillet_tolerance",
    "model.drag_round_mm", "model.chord_part_of_size", "model.chord_min_mm", "sketch.free_round_mm",
    "sketch.after_pull", "sketch.tool_at_start", "sketch.polygon_sides", "sketch.circle_step_mm", "sketch.point_step_mm", "detail.holes", "detail.countersinks", "detail.hole_chamfer_mm", "stl.deviation_mm", "stl.angle_deg", "stl.warn_mb", "stl.chord_mm", "stl.mesh", "stl.grade", "stl.vase_mesh", "stl.edge_mm", "stl.flat_faces", "stl.pose", "sketch.circle_typed", "sketch.typed_angle", "stl.fastener_threads", "stl.thread_clearance_mm",
];

fn file_of(key: &str) -> usize {
    // the settings of an add-on lie in its own file
    let own = crate::addons::owner_of_setting(key).and_then(|a| ADDONS.iter().filter(|x| has_file(x)).position(|x| x.name == a));
    own.map_or(MODELING.contains(&key) as usize, |n| n + 2)
}

/// the number of the file (in files()) that holds this setting
pub fn file_index(key: &str) -> usize {
    file_of(key)
}

// the text of one of the two files with these values
fn text_of(file: usize, value: &dyn Fn(&str) -> String) -> String {
    let what = match (file, addon_of(file)) {
        (0, _) => String::from("the interface (window, mouse, keys, colors, sizes on the screen)"),
        (_, None) => String::from("modelling (sizes, steps, rounding, STL)"),
        (_, Some(a)) => format!("the add-on {} ({}): every {}.* setting", a.name, a.title, a.name),
    };
    let mut out = format!("--[[\n  CADaster settings: {what}.\n  Format: LuaML (Lua syntax as data, nothing is run): https://github.com/darkfrei/LuaML\n  Delete this file to get the defaults back.\n]]\n");
    let mut section = "";
    for (key, default, about) in table().iter().filter(|d| file_of(d.0) == file) {
        let (s, name) = key.split_once('.').unwrap_or(("", key));
        if s != section {
            if !section.is_empty() {
                out.push_str("}\n");
            }
            section = s;
            out.push_str(&format!("\n{s} = {{\n"));
        }
        if !about.is_empty() {
            out.push_str(&format!("  -- {about}\n"));
        }
        // what is a number by default is written as a number, the rest as text
        let v = value(key);
        let number = default.parse::<f64>().is_ok() && v.replace(',', ".").parse::<f64>().is_ok_and(f64::is_finite);
        out.push_str(&match number {
            true => format!("  {name} = {},\n", v.replace(',', ".")),
            false => format!("  {name} = {},\n", crate::luaml::quote(&v)),
        });
    }
    if !section.is_empty() {
        out.push_str("}\n");
    }
    out
}

/// the starting colours of the flat look
const FLAT: &[(&str, &str)] = &[
    ("colors.background", "#1d2026"),
    ("colors.panel", "#15181d"),
    ("colors.tab_strip", "#101216"),
    ("colors.button", "#2b313b"),
    ("colors.highlight", "#3f6fa8"),
    ("colors.text", "#d8dde4"),
    ("colors.text_dim", "#8a93a0"),
    ("colors.text_hidden", "#5a616b"),
    ("colors.text_box", "#12151a"),
    ("colors.grid", "#282d36"),
    ("colors.plane", "#56637a"),
];

/// a file holds every starting value it was written with, so a new one would never arrive. This
/// is a starting value of up to 0.0.62 in a file of that time (it does not have the setting that
/// came with the new value; one that has it keeps whatever stands there): it is passed over
fn old_default(key: &str, text: &str, group: &[(String, crate::luaml::Value)], file: &[(String, crate::luaml::Value)]) -> bool {
    let without = |name: &str| !group.iter().any(|n| n.0 == name);
    // (up to 0.0.158 drawn lines were orange, the axis lines dimmer, a corner under the mouse white; the colour of the line that is
    // being drawn came with the new ones)
    if matches!((key, text.to_ascii_lowercase().as_str()), ("colors.sketch", "#ffb020") | ("colors.helper_axis", "#93a8d2") | ("colors.point_over", "#ffffff")) {
        return without("drawing");
    }
    // the flat look of up to 0.0.99 pre 3 (the colour of the ribbon came with the raised one)
    // (and its lower ribbon: the limits of the pictures came with the higher one)
    if matches!((key, text), ("layout.tabs_height", "24") | ("layout.ribbon_height", "104")) {
        return without("icon_large_most");
    }
    // the ribbon of up to 0.0.106 was lower in the set default (the setting of the rows of the tabs came with the one height)
    if matches!((key, text), ("layout.ribbon_height", "114")) {
        return !file.iter().any(|g| g.0 == "view" && matches!(&g.1, crate::luaml::Value::Table(t) if t.named.iter().any(|n| n.0 == "ribbon_tab_rows")));
    }
    if FLAT.iter().any(|f| f.0 == key && text.eq_ignore_ascii_case(f.1)) {
        return without("ribbon");
    }
    // (the looks of up to 0.0.121: blue under the mouse, a yellow line and 5 % on what was clicked;
    // the setting of the layer under the mouse came with the new ones)
    let before_looks = || !file.iter().any(|g| g.0 == "view" && matches!(&g.1, crate::luaml::Value::Table(t) if t.named.iter().any(|n| n.0 == "hover_opacity")));
    // (the grid of a sketch was on at the start up to 0.0.129; the setting of the click that ties a pull came with the new start)
    if key == "sketch.show_grid" && text == "1" {
        return without("tie_click");
    }
    let was = |old: &str| text.eq_ignore_ascii_case(old) && before_looks();
    if match key {
        "colors.selected" => was("#ff6a00"),
        "colors.selected_last" => was("#ffd800"),
        "colors.hover_face" => was("#4f7fb8"),
        "view.selected_opacity" | "view.selected_last_opacity" => text.replace(',', ".").parse::<f64>() == Ok(0.05) && before_looks(),
        _ => false,
    } {
        return true;
    }
    match key {
        "colors.selected" => text.eq_ignore_ascii_case("#30e070") && without("active"),
        // (Ctrl up to 0.0.104; the key of the smooth end of a spline came with the new one. It stands in another group of the same file)
        "mouse.no_snap_while_held" => text == "ctrl" && !file.iter().any(|g| g.0 == "keys" && matches!(&g.1, crate::luaml::Value::Table(t) if t.named.iter().any(|n| n.0 == "smooth_end"))),
        "view.selected_opacity" => text.replace(',', ".").parse::<f64>() == Ok(0.1) && without("active_opacity"),
        _ => false,
    }
}

impl Settings {
    /// the same settings for a program beside this one (building.rs)
    pub(crate) fn same(&self) -> Settings {
        Settings { values: self.values.clone(), derived: Default::default(), problem: self.problem.clone() }
    }

    pub fn defaults() -> Settings {
        Settings { values: table().iter().map(|(k, v, _)| (k.to_string(), v.to_string())).collect(), derived: Default::default(), problem: None }
    }

    // takes the values of the one settings file of earlier versions ([group] and name = value lines)
    fn take_old(&mut self, text: &str, name: &str) {
        let mut section = String::new();
        for (n, line) in text.lines().enumerate() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if let Some(name) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
                section = name.trim().to_string();
                continue;
            }
            let key = line.split_once('=').map(|(k, v)| (format!("{section}.{}", k.trim()), v.trim().to_string())).map(|(k, v)| (crate::addons::new_setting(&k).map_or(k, String::from), v));
            match key {
                Some((k, v)) if self.values.contains_key(&k) => {
                    self.values.insert(k, v);
                    self.forget();
                }
                _ => self.problem = Some(format!("{name} line {}: not understood: {line}", n + 1)),
            }
        }
    }

    // takes the values of one settings file: a table per group
    fn take(&mut self, text: &str, name: &str) {
        let root = match crate::luaml::read(text) {
            Ok(root) => root,
            Err(e) => {
                self.problem = Some(format!("{name}: {e}"));
                return;
            }
        };
        for (group, v) in &root.named {
            let crate::luaml::Value::Table(t) = v else {
                self.problem = Some(format!("{name}: {group} must be a table {{ ... }}"));
                continue;
            };
            for (key, v) in &t.named {
                let text = match v {
                    crate::luaml::Value::Num(n) if n.fract() == 0.0 && n.abs() < 1e15 => format!("{}", *n as i64),
                    crate::luaml::Value::Num(n) => format!("{n}"),
                    crate::luaml::Value::Str(s) => s.clone(),
                    crate::luaml::Value::Bool(b) => String::from(if *b { "1" } else { "0" }),
                    _ => {
                        self.problem = Some(format!("{name}: {group}.{key} must be a number or a text"));
                        continue;
                    }
                };
                let full = format!("{group}.{key}");
                // a setting that moved into an add-on: its value goes on under the new name
                let full = crate::addons::new_setting(&full).map_or(full, String::from);
                let full = renamed(&full).to_string();
                // (the value of this one is a word)
                let text = if full == "profiles.origin" { crate::spelling::american(&text).into_owned() } else { text };
                if old_default(&full, &text, &t.named, &root.named) {
                    continue;
                }
                match self.values.contains_key(&full) {
                    true => {
                        self.values.insert(full, text);
                        self.forget();
                    }
                    // settings of earlier versions that are gone: dropped without a word
                    false if matches!(full.as_str(), "sketch.plane_margin" | "sketch.plane_round_mm" | "model.turn_round_deg" | "mouse.rotate" | "mouse.pan" | "mouse.left_rotates_in_3d") => {}
                    // up to 0.0.53 two colors, white in every file that was never changed; now one,
                    // green. A color the person chose for the edges goes on as that one
                    false if full == "colors.sketch_selected" => {}
                    false if full == "colors.edge_selected" => {
                        if text != "#ffffff" && !t.named.iter().any(|n| n.0 == "selected") {
                            self.values.insert(String::from("colors.selected"), text);
                            self.forget();
                        }
                    }
                    // the lists of the flange rows were one set; they are one set per tab now
                    // (L and Z): the old values go into both, once (the old keys are not written again)
                    false if full.strip_prefix("sheet.flange_").and_then(|r| r.split_once('_')).is_some_and(|(w, row)| matches!(w, "last" | "count" | "custom") && ["angle", "height", "wall_left", "wall_right", "rim", "rim_left", "rim_right", "slit", "gap"].contains(&row)) => {
                        let (w, row) = full.strip_prefix("sheet.flange_").and_then(|r| r.split_once('_')).unwrap_or(("", ""));
                        for m in ["l", "z"] {
                            let new = format!("sheet.flange_{m}_{w}_{row}");
                            if self.values.get(&new).is_some_and(|v| v.is_empty()) {
                                self.values.insert(new, text.clone());
                                self.forget();
                            }
                        }
                    }
                    false => self.problem = Some(format!("{name}: {full} is not a setting of this program")),
                }
            }
        }
    }

    /// reads the two settings files in this folder; a file that is not there is written.
    /// The one file of earlier versions (cadaster-settings.txt) is read once, its values go
    /// into the two new files, and it is renamed to cadaster-settings-old.txt.
    pub fn load(dir: &std::path::Path) -> Settings {
        let mut s = Settings::defaults();
        let _ = std::fs::create_dir_all(crate::places::settings(dir));
        let old = crate::places::beside(dir, "cadaster-settings.txt");
        if let Ok(text) = std::fs::read_to_string(&old) {
            s.take_old(&text, "cadaster-settings.txt");
            s.problem = None;
            let _ = std::fs::rename(&old, crate::places::settings_file(dir, "cadaster-settings-old.txt"));
        }
        for (i, name) in files().iter().enumerate() {
            match std::fs::read_to_string(crate::places::settings_file(dir, name)) {
                Ok(text) => {
                    let known = s.problem.take();
                    s.take(&text, name);
                    let path = crate::places::settings_file(dir, name);
                    // what is not understood would be gone when the file is written again
                    if let Some(p) = s.problem.take() {
                        let full = text_of(i, &|k| s.s(k).to_string());
                        let kept = if full != text && s.may_write(i) { crate::keeping::copy_aside(&path).map_or_else(|e| format!(" (no copy of the file could be made: {e})"), |k| format!(" (the file as it was is kept as {k})")) } else { String::new() };
                        s.problem = Some(format!("{p}{kept}"));
                    } else {
                        s.problem = known;
                    }
                    // settings that are new in this version are written into the file
                    let full = text_of(i, &|k| s.s(k).to_string());
                    if full != text && s.may_write(i) {
                        let _ = Self::write_file(dir, name, full);
                    }
                }
                Err(_) if !s.may_write(i) => {}
                // there, but not to be read (another program holds it, not a text): not written over
                Err(e) if e.kind() != std::io::ErrorKind::NotFound => s.problem = Some(format!("{name} cannot be read: {e}; the starting values are used and the file is left as it is")),
                Err(_) => {
                    let text = text_of(i, &|k| s.s(k).to_string());
                    if let Err(e) = Self::write_file(dir, name, text) {
                        s.problem = Some(format!("{name} not written: {e}"));
                    }
                }
            }
        }
        // version 0.0.14 wrote the two files as .txt in the old form: their values are taken
        // over once, written into the .lua files, and the .txt files get -old in their names
        let mut taken = false;
        for old in ["settings-interface.txt", "settings-modeling.txt"] {
            if let Ok(text) = std::fs::read_to_string(crate::places::beside(dir, old)) {
                let before = s.problem.take();
                s.take_old(&text, old);
                s.problem = before;
                let _ = std::fs::rename(crate::places::beside(dir, old), crate::places::settings_file(dir, &old.replace(".txt", "-old.txt")));
                taken = true;
            }
        }
        if taken {
            // the sheet library of 0.0.14 was a .txt in another form; the .lua one is used
            if s.s("sheet.library_file") == "sheet-steel.txt" {
                s.values.insert(String::from("sheet.library_file"), String::from("sheet-steel.lua"));
                s.forget();
            }
            for (i, name) in files().iter().enumerate().filter(|f| s.may_write(f.0)) {
                let _ = Self::write_file(dir, name, text_of(i, &|k| s.s(k).to_string()));
            }
        }
        s
    }

    // a file may be written by the program itself: not that of an add-on that is off, unless
    // values the person set would be lost (they came out of a file of an older version)
    fn may_write(&self, file: usize) -> bool {
        let Some(a) = addon_of(file) else { return true };
        let own = |s: &&Setting| crate::addons::owner_of_setting(s.0) == Some(a.name);
        crate::addons::on_in(self, a.name) || a.settings.iter().filter(own).any(|s| self.s(s.0) != s.1)
    }

    /// the settings file of an add-on that was switched on, when it is not there
    pub(crate) fn write_addon(&self, dir: &std::path::Path, name: &str) {
        for (i, file) in files().iter().enumerate().filter(|f| addon_of(f.0).is_some_and(|a| a.name == name)) {
            if !crate::places::settings_file(dir, file).exists() {
                let _ = Self::write_file(dir, file, text_of(i, &|k| self.s(k).to_string()));
            }
        }
    }

    /// writes one settings file (the folder of an add-on is made when it is missing)
fn write_file(dir: &std::path::Path, name: &str, text: String) -> std::io::Result<()> {
    let path = crate::places::settings_file(dir, name);
    if let Some(d) = path.parent() {
        std::fs::create_dir_all(d)?;
    }
    crate::keeping::write(path, text)
}

/// sets one setting and writes the files again
    /// a value for this run only; nothing is written
    pub fn put_quiet(&mut self, key: &str, value: &str) {
        self.values.insert(key.to_string(), value.to_string());
        self.forget();
    }

    /// (an error: a file was not written; the value counts for this run)
    pub fn put(&mut self, dir: &std::path::Path, key: &str, value: &str) -> Result<(), String> {
        self.values.insert(key.to_string(), value.to_string());
        self.forget();
        for (i, name) in files().iter().enumerate().filter(|f| self.may_write(f.0)) {
            Self::write_file(dir, name, text_of(i, &|k| self.s(k).to_string())).map_err(|e| format!("{name} not written: {e}"))?;
        }
        Ok(())
    }

    /// every setting with its starting value and its explanation, in the order of the files
    /// (the settings window lists them)
    pub fn all() -> impl Iterator<Item = (&'static str, &'static str, &'static str)> {
        table().iter().copied()
    }

    /// sets one setting like `put`, but only the one file that holds it is written, and when
    /// that cannot be done nothing changes in memory and the reason is returned
    pub fn put_checked(&mut self, dir: &std::path::Path, key: &str, value: &str) -> Result<(), String> {
        if !self.values.contains_key(key) {
            return Err(format!("{key} is not a setting of this program"));
        }
        let i = file_of(key);
        let text = text_of(i, &|k| if k == key { value.to_string() } else { self.s(k).to_string() });
        Self::write_file(dir, files()[i], text).map_err(|e| format!("{} could not be written: {e}", files()[i]))?;
        self.values.insert(key.to_string(), value.to_string());
        self.forget();
        Ok(())
    }

    pub fn s(&self, key: &str) -> &str {
        self.values.get(key).map(String::as_str).unwrap_or("")
    }

    fn fallback(key: &str) -> &'static str {
        table().iter().find(|d| d.0 == key).map_or("0", |d| d.1)
    }

    /// model.fillet_tolerance; the kernel's own when a file was written by hand with something that cannot be
    pub fn fillet_tolerance(&self) -> f64 {
        let t = self.n("model.fillet_tolerance");
        if t > 0.0 && t <= num!(iterate.integral.model_fillet_coarsest) { t } else { num!(iterate.residual.fillet_general_tolerance) }
    }

    /// a number; a value that is not a number counts as its default
    pub fn n(&self, key: &str) -> f64 {
        let read = |t: &str| t.replace(',', ".").parse::<f64>().ok().filter(|v| v.is_finite());
        read(self.s(key)).or(read(Settings::fallback(key))).unwrap_or(0.0)
    }

    /// a color #rrggbb
    pub fn color(&self, key: &str) -> u32 {
        // one color for all the lines (not for a line the person colored by hand)
        if crate::tint::LINES.contains(&key) && self.s(key) == Settings::fallback(key) {
            if let Some(c) = crate::tint::parse_hex(self.s("view.lines")) {
                return c;
            }
        }
        // the tint (tint.rs) derives some colors of the interface from the theme table
        if crate::tint::is_derived(key) {
            if let Some(c) = self.derived(key) {
                return c;
            }
        }
        self.table_color(key)
    }

    // the color of the theme table (or the one set by hand), without the tint
    fn table_color(&self, key: &str) -> u32 {
        let read = |t: &str| u32::from_str_radix(t.trim_start_matches('#'), 16).ok().filter(|_| t.trim_start_matches('#').len() == 6);
        // the light theme: its own value for every color the person has not changed
        if self.s("view.theme") == "light" && self.s(key) == Settings::fallback(key) {
            if let Some((_, light)) = LIGHT.iter().find(|(k, _)| *k == key) {
                return read(light).unwrap_or(0xff00ff);
            }
        }
        read(self.s(key)).or(read(Settings::fallback(key))).unwrap_or(0xff00ff)
    }

    // the color of the theme table: the dark one, or the light one when the theme is light
    fn theme_color(&self, key: &str) -> u32 {
        let read = |t: &str| u32::from_str_radix(t.trim_start_matches('#'), 16).ok().filter(|_| t.trim_start_matches('#').len() == 6);
        let light = self.s("view.theme") == "light";
        let text = LIGHT.iter().find(|(k, _)| light && *k == key).map_or_else(|| Settings::fallback(key), |l| l.1);
        read(text).unwrap_or(0xff00ff)
    }

    fn forget(&self) {
        if let Ok(mut d) = self.derived.lock() {
            *d = None;
        }
    }

    /// the tint as set (hue and strength in range, a wrong accent counts as the starting one)
    pub fn tint(&self) -> crate::tint::Tint {
        crate::tint::Tint {
            light: self.s("view.theme") == "light",
            hue: self.n("view.tint_hue").rem_euclid(360.0),
            strength: self.n("view.tint_strength").clamp(0.0, 100.0),
            accent: crate::tint::parse_hex(self.s("view.accent")).unwrap_or(crate::tint::ACCENT0),
        }
    }

    // a derived color under the present tint; None: the tint is the starting one
    fn derived(&self, key: &str) -> Option<u32> {
        let t = self.tint();
        if t.is_default() {
            return None;
        }
        let mut cache = self.derived.lock().ok()?;
        if cache.is_none() {
            let hand = |k: &str| {
                let v = self.s(k);
                (v != Settings::fallback(k)).then(|| crate::tint::parse_hex(v)).flatten()
            };
            *cache = Some(crate::tint::derive(&t, &|k| self.theme_color(k), &hand));
        }
        cache.as_ref()?.iter().find(|d| d.0 == key).map(|d| d.1)
    }

    /// the background of the 3D view: the setting, or the color of the theme
    pub fn backdrop(&self) -> crate::backdrop::Backdrop {
        let set = crate::backdrop::parse(self.s("view.background")).ok().flatten();
        // the ground of the theme: a gradient through three colors (its rows: App::ground)
        if set.is_none() && self.s("look.ground_gradient") != "off" {
            let colors = ["top", "middle", "bottom"].map(|n| self.color(&format!("colors.ground_{n}"))).to_vec();
            return crate::backdrop::Backdrop { colors, middle: self.n("look.ground_middle_at").clamp(0.0, 1.0), angle: 0.0, rows: Some([0.0; 2]) };
        }
        let colors = set.unwrap_or_else(|| vec![self.color("colors.background")]);
        crate::backdrop::Backdrop { colors, middle: self.n("view.background_middle").clamp(0.0, 100.0) / 100.0, angle: self.n("view.background_angle").rem_euclid(360.0), rows: None }
    }

    pub fn part_color(&self, n: usize) -> u32 {
        self.color(&format!("colors.part_{}", n % 6 + 1))
    }

    /// the action of a key (by its name, as in the file) as the letter app.rs knows
    pub fn action(&self, key: &str) -> Option<char> {
        ACTIONS.iter().find(|(name, _)| self.s(&format!("keys.{name}")).eq_ignore_ascii_case(key)).map(|a| a.1)
    }

    /// the key of an action, for the hints on the buttons
    pub fn key_of(&self, action: char) -> &str {
        ACTIONS.iter().find(|a| a.1 == action).map_or("", |a| self.s(&format!("keys.{}", a.0)))
    }
}

#[cfg(test)]
mod step_and_mouse_tests {
    use super::*;

    #[test]
    fn one_height_reaches_a_settings_file_of_before() {
        // the starting value 114 of 0.0.100 to 0.0.106 is passed over; a file written since keeps it
        let old = "layout = {\n  tabs_height = 27,\n  ribbon_height = 114,\n  icon_large_most = 42,\n}\n";
        let mut s = Settings::defaults();
        s.take(old, "settings.lua");
        assert_eq!((s.problem.clone(), s.n("layout.ribbon_height")), (None, 124.0));
        let mut s = Settings::defaults();
        s.take(&format!("{old}view = {{\n  ribbon_tab_rows = \"follow\",\n}}\n"), "settings.lua");
        assert_eq!(s.n("layout.ribbon_height"), 114.0);
    }

    #[test]
    fn tab_rows_value_of_two_words_is_read_from_a_settings_file() {
        let mut s = Settings::defaults();
        s.take("view = {\n  ribbon_tab_rows = \"one row\",\n}\n", "settings.lua");
        assert_eq!((s.problem.clone(), s.s("view.ribbon_tab_rows")), (None, "one row"));
    }

    #[test]
    fn the_keys_that_are_gone_are_dropped_without_a_word_and_the_new_defaults_hold() {
        let mut s = Settings::defaults();
        s.take("mouse = {\n  rotate = \"right\",\n  pan = \"middle\",\n  click_pixels = 6,\n}\nmodel = {\n  turn_round_deg = 5,\n}\n", "settings.lua");
        assert_eq!(s.problem, None);
        assert_eq!((s.s("view.mouse"), s.s("move.turn_step_px"), s.s("mouse.click_pixels")), ("middle_turns", "4", "6"));
        assert!(!s.values.contains_key("mouse.rotate"));
    }
}
