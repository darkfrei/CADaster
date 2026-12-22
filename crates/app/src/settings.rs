// every number, color and key of the program in one file next to it:
// settings-interface.lua and settings-modeling.lua (LuaML). they are written with the values below when they are missing.
// sections in [brackets], then name = value; a line that starts with # is a comment
use std::collections::HashMap;

/// section.name, value, what it means. the order is the order in the file
const DEFAULTS: &[(&str, &str, &str)] = &[
    ("window.width", "1200", "size of the window at the start, in pixels"),
    ("window.height", "800", ""),
    ("gpu.wait_for_screen", "0", "1: wait for the screen before every picture (no tearing, but the picture follows the mouse later)"),
    ("gpu.smooth_edges", "4", "samples per pixel: 1 (off) or 4"),
    ("mouse.rotate", "right", "the button that turns the view when dragged: left, middle or right"),
    ("mouse.pan", "middle", "the button that moves the view when dragged"),
    ("mouse.left_rotates_in_3d", "1", "1: outside a sketch the left button turns the view too"),
    ("mouse.no_snap_while_held", "ctrl", "holding this key switches snap off for a moment: ctrl, alt or shift"),
    ("mouse.rotate_degrees_per_pixel", "0.45", ""),
    ("mouse.double_click_ms", "400", ""),
    ("mouse.edge_pixels", "7", "how near the mouse must be to an edge of a body to point at it"),
    ("mouse.click_pixels", "5", "a press that moves less than this is a click, more is a drag"),
    ("view.arrow_degrees", "5", "the arrow keys turn the view by this much"),
    ("view.zoom_percent", "25", "how much one notch of the wheel zooms"),
    ("view.zoom_to_cursor", "1", "1: the point under the mouse stays in place while zooming"),
    ("view.zoom_min", "0.02", "zoom 1 shows view.span_mm on the short side of the drawing area"),
    ("view.zoom_max", "50", ""),
    ("view.span_mm", "130", ""),
    ("view.fit_part_of_window", "0.35", "how much of the window a body fills after Fit, from the middle to its far corner"),
    ("view.corner_turn_degrees", "-31.5", "the corner view: turned about the upright, then tipped"),
    ("view.corner_tip_degrees", "23", ""),
    ("view.other_parts_brightness", "0.55", "parts that are not the active one are drawn this much darker (1 = same)"),
    ("view.sketch_body_brightness", "0.45", "the bodies while a sketch is edited"),
    ("sketch.snap_pixels", "9", "how near the mouse must be to a point or to level/plumb to snap"),
    ("sketch.pick_pixels", "6", "how near a click must be to a line to select it"),
    ("sketch.show_grid", "1", "1: the grid of the sketch plane is shown at the start (the key keys.toggle_grid switches it)"),
    ("sketch.snap", "1", "1: the mouse snaps to points, helper lines and the grid at the start (keys.toggle_snap)"),
    ("sketch.free_round_mm", "0.01", "without snap a clicked point is rounded to this"),
    ("sketch.grid_min_pixels", "4", "the grid step (1, 5, 10, 50, 100 mm) is the smallest that is this wide"),
    ("sketch.polygon_sides", "6", "the Polygon tool draws this many sides"),
    ("sketch.circle_step_mm", "0.5", "the radius of a drawn circle is rounded to this"),
    ("sketch.circle_segments", "96", "a circle is drawn with this many straight pieces"),
    ("sketch.plane_below_zero_mm", "10", "an empty sketch plane is shown from this far below 0 ..."),
    ("sketch.plane_above_zero_mm", "100", "... to this far above 0, along both of its directions"),
    ("sketch.plane_margin_mm", "10", "with geometry the plane is this much wider than the geometry on every side ..."),
    ("sketch.plane_margin_part", "0.01", "... but at least this part of the size of the geometry in that direction"),
    ("sketch.line_pixels", "3", "width of sketch lines"),
    ("sketch.thin_line_pixels", "1.5", "width of edges, axes, grid and preview lines"),
    ("sketch.aux_pattern", "6 4", "auxiliary (construction) lines, circles and the endless helper lines: dash, gap, dash, gap ... in screen pixels (an even count of numbers). Short dashes; the same at every zoom and on a black-and-white print"),
    ("sketch.centre_pattern", "12 3 2 3", "centre lines (aux line N centre): long dash, gap, dot, gap in screen pixels (ISO 128 line type 04.1)"),
    ("model.default_height_mm", "40", ""),
    ("model.up_axis", "y", "which axis of the world points up in a NEW project: y (the floor is the plane XZ) or z (the floor is the plane XY)"),
    ("import.ask_over_mb", "10", "a STEP file larger than this (MB) is opened in the window only after a question"),
    ("export.up_axis", "same", "STEP and STL of an assembly or the project: same = as in the project; y or z = the file is turned so that this axis points up (slicers want z)"),
    ("model.height_step_mm", "1", "the + and - of the extrude panel change the height by this"),
    ("model.angle_step_deg", "5", "the + and - of the extrude panel change the angle by this"),
    ("model.chamfer_angle_deg", "30", "the angle between cone and face a round chamfer starts with (30 for bolts and nuts)"),
    ("model.chamfer_circle_part", "0.93", "the circle of a round chamfer made from the face menu: this part of the largest circle that fits the face"),
    ("model.turn_round_deg", "5", "a turn dragged with a turn ball is rounded to this (not while the no-snap key is held)"),
    ("model.move_arrow_pixels", "90", "the length of the move arrows on the screen"),
    ("sheet.library_file", "sheet-steel.lua", "the file in the folder addons\\sheet with the sheet thicknesses and their bending numbers"),
    ("sheet.default_thickness_mm", "2", "the thickness the sheet panel starts with"),
    ("sheet.default_length_mm", "100", "the length a sheet profile is pulled to when none was given yet"),
    ("sheet.flange_angle_deg", "90", "the flange panel starts with this angle for a side that has no flange yet (90: a square wall)"),
    ("sheet.flange_height_mm", "50", "the flange panel starts with this height over the lower face of the plate"),
    ("sheet.slit", "t", "the slit beside a short rim (flange panel, Slit row): 0.5t, t or 2t (times the thickness of the plate) or a number in mm; used when an inset first becomes non-zero"),
    ("sheet.flange_rim_mm", "0", "the flange panel starts with this rim (the part bent back level on top); 0: no rim"),
    ("sheet.flange_l_last_angle", "", "the last values accepted with OK on the L tab of the flange panel, row angle (the program writes this)"),
    ("sheet.flange_l_last_height", "", "the last values accepted with OK on the L tab of the flange panel, row height (the program writes this)"),
    ("sheet.flange_l_last_wall_left", "", "the last values accepted with OK on the L tab of the flange panel, row wall_left (the program writes this)"),
    ("sheet.flange_l_last_wall_right", "", "the last values accepted with OK on the L tab of the flange panel, row wall_right (the program writes this)"),
    ("sheet.flange_l_last_gap", "", "the last values accepted with OK on the L tab of the flange panel, row gap (the program writes this)"),
    ("sheet.flange_l_count_angle", "", "how often each value was accepted with OK on the L tab, row angle: value:count (the program writes this)"),
    ("sheet.flange_l_count_height", "", "how often each value was accepted with OK on the L tab, row height: value:count (the program writes this)"),
    ("sheet.flange_l_count_wall_left", "", "how often each value was accepted with OK on the L tab, row wall_left: value:count (the program writes this)"),
    ("sheet.flange_l_count_wall_right", "", "how often each value was accepted with OK on the L tab, row wall_right: value:count (the program writes this)"),
    ("sheet.flange_l_count_gap", "", "how often each value was accepted with OK on the L tab, row gap: value:count (the program writes this)"),
    ("sheet.flange_l_custom_angle", "", "your own values for row angle on the L tab of the flange panel (Custom tab of its list; numbers with a space between)"),
    ("sheet.flange_l_custom_height", "", "your own values for row height on the L tab of the flange panel (Custom tab of its list; numbers with a space between)"),
    ("sheet.flange_l_custom_wall_left", "", "your own values for row wall_left on the L tab of the flange panel (Custom tab of its list; numbers with a space between)"),
    ("sheet.flange_l_custom_wall_right", "", "your own values for row wall_right on the L tab of the flange panel (Custom tab of its list; numbers with a space between)"),
    ("sheet.flange_l_custom_gap", "", "your own values for row gap on the L tab of the flange panel (Custom tab of its list; numbers with a space between)"),
    ("sheet.flange_z_last_angle", "", "the last values accepted with OK on the Z tab of the flange panel, row angle (the program writes this)"),
    ("sheet.flange_z_last_height", "", "the last values accepted with OK on the Z tab of the flange panel, row height (the program writes this)"),
    ("sheet.flange_z_last_wall_left", "", "the last values accepted with OK on the Z tab of the flange panel, row wall_left (the program writes this)"),
    ("sheet.flange_z_last_wall_right", "", "the last values accepted with OK on the Z tab of the flange panel, row wall_right (the program writes this)"),
    ("sheet.flange_z_last_rim", "", "the last values accepted with OK on the Z tab of the flange panel, row rim (the program writes this)"),
    ("sheet.flange_z_last_rim_left", "", "the last values accepted with OK on the Z tab of the flange panel, row rim_left (the program writes this)"),
    ("sheet.flange_z_last_rim_right", "", "the last values accepted with OK on the Z tab of the flange panel, row rim_right (the program writes this)"),
    ("sheet.flange_z_last_slit", "", "the last values accepted with OK on the Z tab of the flange panel, row slit (the program writes this)"),
    ("sheet.flange_z_last_gap", "", "the last values accepted with OK on the Z tab of the flange panel, row gap (the program writes this)"),
    ("sheet.flange_z_count_angle", "", "how often each value was accepted with OK on the Z tab, row angle: value:count (the program writes this)"),
    ("sheet.flange_z_count_height", "", "how often each value was accepted with OK on the Z tab, row height: value:count (the program writes this)"),
    ("sheet.flange_z_count_wall_left", "", "how often each value was accepted with OK on the Z tab, row wall_left: value:count (the program writes this)"),
    ("sheet.flange_z_count_wall_right", "", "how often each value was accepted with OK on the Z tab, row wall_right: value:count (the program writes this)"),
    ("sheet.flange_z_count_rim", "", "how often each value was accepted with OK on the Z tab, row rim: value:count (the program writes this)"),
    ("sheet.flange_z_count_rim_left", "", "how often each value was accepted with OK on the Z tab, row rim_left: value:count (the program writes this)"),
    ("sheet.flange_z_count_rim_right", "", "how often each value was accepted with OK on the Z tab, row rim_right: value:count (the program writes this)"),
    ("sheet.flange_z_count_slit", "", "how often each value was accepted with OK on the Z tab, row slit: value:count (the program writes this)"),
    ("sheet.flange_z_count_gap", "", "how often each value was accepted with OK on the Z tab, row gap: value:count (the program writes this)"),
    ("sheet.flange_z_custom_angle", "", "your own values for row angle on the Z tab of the flange panel (Custom tab of its list; numbers with a space between)"),
    ("sheet.flange_z_custom_height", "", "your own values for row height on the Z tab of the flange panel (Custom tab of its list; numbers with a space between)"),
    ("sheet.flange_z_custom_wall_left", "", "your own values for row wall_left on the Z tab of the flange panel (Custom tab of its list; numbers with a space between)"),
    ("sheet.flange_z_custom_wall_right", "", "your own values for row wall_right on the Z tab of the flange panel (Custom tab of its list; numbers with a space between)"),
    ("sheet.flange_z_custom_rim", "", "your own values for row rim on the Z tab of the flange panel (Custom tab of its list; numbers with a space between)"),
    ("sheet.flange_z_custom_rim_left", "", "your own values for row rim_left on the Z tab of the flange panel (Custom tab of its list; numbers with a space between)"),
    ("sheet.flange_z_custom_rim_right", "", "your own values for row rim_right on the Z tab of the flange panel (Custom tab of its list; numbers with a space between)"),
    ("sheet.flange_z_custom_slit", "", "your own values for row slit on the Z tab of the flange panel (Custom tab of its list; numbers with a space between)"),
    ("sheet.flange_z_custom_gap", "", "your own values for row gap on the Z tab of the flange panel (Custom tab of its list; numbers with a space between)"),
    ("sheet.flange_l_angle", "", "the value last accepted with OK on the L tab of the flange panel: where a side without a flange starts (the program writes this)"),
    ("sheet.flange_l_by_height", "", "the value last accepted with OK on the L tab of the flange panel: where a side without a flange starts (the program writes this)"),
    ("sheet.flange_l_size", "", "the value last accepted with OK on the L tab of the flange panel: where a side without a flange starts (the program writes this)"),
    ("sheet.flange_l_wall_left", "", "the value last accepted with OK on the L tab of the flange panel: where a side without a flange starts (the program writes this)"),
    ("sheet.flange_l_wall_right", "", "the value last accepted with OK on the L tab of the flange panel: where a side without a flange starts (the program writes this)"),
    ("sheet.flange_l_gap", "", "the value last accepted with OK on the L tab of the flange panel: where a side without a flange starts (the program writes this)"),
    ("sheet.flange_z_angle", "", "the value last accepted with OK on the Z tab of the flange panel: where a side without a flange starts (the program writes this)"),
    ("sheet.flange_z_by_height", "", "the value last accepted with OK on the Z tab of the flange panel: where a side without a flange starts (the program writes this)"),
    ("sheet.flange_z_size", "", "the value last accepted with OK on the Z tab of the flange panel: where a side without a flange starts (the program writes this)"),
    ("sheet.flange_z_wall_left", "", "the value last accepted with OK on the Z tab of the flange panel: where a side without a flange starts (the program writes this)"),
    ("sheet.flange_z_wall_right", "", "the value last accepted with OK on the Z tab of the flange panel: where a side without a flange starts (the program writes this)"),
    ("sheet.flange_z_gap", "", "the value last accepted with OK on the Z tab of the flange panel: where a side without a flange starts (the program writes this)"),
    ("sheet.flange_z_rim", "", "the value last accepted with OK on the Z tab of the flange panel: where a side without a flange starts (the program writes this)"),
    ("sheet.flange_z_rim_left", "", "the value last accepted with OK on the Z tab of the flange panel: where a side without a flange starts (the program writes this)"),
    ("sheet.flange_z_rim_right", "", "the value last accepted with OK on the Z tab of the flange panel: where a side without a flange starts (the program writes this)"),
    ("sheet.flange_z_slit", "", "the value last accepted with OK on the Z tab of the flange panel: where a side without a flange starts (the program writes this)"),
    ("sheet.flange_often_angle", "30 45 60 90 120 135", "the often used angles in the list of the flange panel (numbers with a space between)"),
    ("sheet.flange_often_height", "20 30 50 100 150 250", "the often used heights and lengths in the list of the flange panel"),
    ("sheet.flange_often_wall_left", "0 5 10 20 50", "the often used values of Wall left in the list of the flange panel"),
    ("sheet.flange_often_wall_right", "0 5 10 20 50", "the often used values of Wall right in the list of the flange panel"),
    ("sheet.flange_often_rim", "10 15 20 30 50", "the often used rims in the list of the flange panel"),
    ("sheet.flange_often_rim_left", "0 5 10 20 50", "the often used values of Rim left in the list of the flange panel"),
    ("sheet.flange_often_rim_right", "0 5 10 20 50", "the often used values of Rim right in the list of the flange panel"),
    ("sheet.flange_often_slit", "1 2 4", "the often used slits in the list of the flange panel"),
    ("sheet.flange_often_gap", "0.1 0.2 0.5 1", "the often used gaps in the list of the flange panel"),
    ("model.drag_round_mm", "1", "a height dragged with the arrow is rounded to this (not while the no-snap key is held)"),
    ("model.chord_part_of_size", "0.0004", "round faces are cut into flat pieces; the error is this part of the body size"),
    ("model.chord_min_mm", "0.005", ""),
    ("model.edge_lift_pixels", "1.5", "edges are drawn this much in front of their faces"),
    ("light.from_left", "0.40", "where the light comes from, seen on the screen"),
    ("light.from_above", "0.55", ""),
    ("light.from_viewer", "0.73", ""),
    ("light.shadow_brightness", "0.30", "brightness of a face the light does not reach"),
    ("light.lit_brightness", "0.75", "added for a face that looks straight at the light"),
    ("layout.tabs_height", "24", "pixels"),
    ("layout.ribbon_height", "104", "tabs and buttons together"),
    ("layout.tab_width", "96", ""),
    ("layout.button_min_width", "58", ""),
    ("layout.tree_width", "250", ""),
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
    ("view.tree_hidden", "off", "on: the tree at the left is hidden and the view takes its room (the command view tree on|off|switch; view full on = ribbon folded and tree hidden)"),
    ("addons.sheet", "on", "the sheet-metal add-on: on or off (off: no tab, button or menu line of it in any ribbon set, its typed commands are refused; projects that hold them still open). Command: set addons.sheet off"),
    ("view.theme", "dark", "dark or light: light replaces every color that still has its dark starting value by a light one (File > Theme)"),
    ("view.tint_hue", "218", "the hue of the tint of the interface, 0..360 degrees (218 = the blue-grey it starts with); panels, ribbon, tree, lists, buttons, frames and text take it, each keeping its lightness"),
    ("view.tint_strength", "50", "how strong the tint is, 0..100 (0 = a neutral grey interface, 50 = the starting look, 100 = strongly colored)"),
    ("view.accent", "#ffb020", "the highlight color: the mark of the active part, the selected rows, the lit tool and the face under the mouse follow it (the starting orange changes nothing)"),
    ("view.lines", "theme", "theme (every line keeps its own color) or one color #000000 for the edges and the sketch lines (the Print preset)"),
    ("view.accent_custom", "", "your own accent colors for the Custom tab of the list in the Look page (#rrggbb with a space between; the program writes this)"),
    ("view.background", "theme", "the background of the 3D view: theme (the color of the theme), one color #1c2028, two colors #101418 #2a3340 (top to bottom) or three (top, middle, bottom)"),
    ("view.background_middle", "50", "percent from the top where the middle color of three sits"),
    ("view.background_angle", "0", "direction of the gradient in degrees: 0 top to bottom, 90 left to right"),
    ("colors.background", "#1d2026", ""),
    ("colors.panel", "#15181d", "ribbon and tree"),
    ("colors.tab_strip", "#101216", ""),
    ("colors.button", "#2b313b", ""),
    ("colors.highlight", "#3f6fa8", "the lit tool, the frame of the selected row"),
    ("colors.active_mark", "#ffb020", "the mark of the active part in the tree"),
    ("colors.text", "#d8dde4", ""),
    ("colors.text_dim", "#8a93a0", ""),
    ("colors.text_hidden", "#5a616b", ""),
    ("colors.text_box", "#12151a", "the box behind text in the drawing area"),
    ("colors.warning", "#ff7766", ""),
    ("colors.icon", "#9fc4ee", ""),
    ("colors.sketch", "#ffb020", ""),
    ("colors.sketch_selected", "#ffffff", ""),
    ("colors.preview", "#66ccff", ""),
    ("colors.helper_line", "#6f86b3", ""),
    ("colors.grid", "#282d36", ""),
    ("colors.plane", "#56637a", ""),
    ("colors.size_set", "#ffd070", "a size the person has set"),
    ("colors.edge", "#10141a", ""),
    ("colors.edge_selected", "#ffffff", ""),
    ("colors.hover_face", "#4f7fb8", "the face and the edge under the mouse"),
    ("colors.hover_edge", "#ffe066", ""),
    ("colors.measure", "#ff66cc", ""),
    ("colors.section", "#ffd24a", "the lines where the plane of the sketch cuts a body"),
    ("detail.holes", "1", "1: the negative bodies of fasteners cut their holes into the other parts (the command: detail holes on|off)"),
    ("detail.countersinks", "1", "1: with their countersinks and counterbores (detail sinks on|off)"),
    ("detail.hole_chamfer_mm", "0", "the edges of those holes get a chamfer this wide; 0: none (detail chamfer <mm>)"),
    ("stl.chord_mm", "0.01", "STL: the largest distance between the triangles and the true surface"),
    ("stl.fastener_threads", "1", "STL: 1 = threaded standard parts are written with their real thread, 0 = as the smooth bodies on the screen"),
    ("stl.thread_clearance_mm", "0.1", "STL: a printed screw thread is made this much thinner and a nut thread this much wider"),
    ("standard.size_mm", "8", "the thread size the panel of standard parts starts with"),
    ("standard.bolt_length_mm", "30", "the bolt length it starts with"),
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
    ("mcp.port", "47800", "the window listens here (this computer only) for language models that come through cadaster --mcp; 0 = off"),
    ("keys.select", "V", "a key by its place on the keyboard: a letter, F1..F12, Tab, Space, Home, End, Delete, Insert"),
    ("keys.line", "L", ""),
    ("keys.rectangle", "R", ""),
    ("keys.circle", "C", ""),
    ("keys.polygon", "Y", "a regular polygon: center, then a corner, or type the size across its flat sides"),
    ("keys.measure", "M", "distance from the middle of an edge (or the center of a circle) to a face, square to the face"),
    ("keys.parallel", "K", "a helper line parallel to a clicked line, through a clicked point"),
    ("keys.perpendicular", "J", "the same, square to the clicked line"),
    ("keys.at_angle", "U", "the same, at a typed angle to the clicked line"),
    ("keys.auxiliary", "X", "auxiliary: with sketch lines or circles selected it makes them auxiliary (or real again); with nothing selected it switches the drawing mode, so that the next lines, rectangles and circles are auxiliary (aux mode on|off)"),
    ("keys.toggle_grid", "G", ""),
    ("keys.toggle_snap", "B", ""),
    ("keys.extrude", "E", ""),
    ("keys.revolve", "T", ""),
    ("keys.chamfer", "D", "round chamfer from a circle sketched on a flat face"),
    ("keys.sheet", "Q", "sheet: a closed outline becomes a flat sheet, an open chain of lines a bent profile"),
    ("keys.move", "W", "move the selected parts along arrows"),
    ("keys.sketch_or_3d", "Tab", ""),
    ("keys.new_project", "F2", "an empty project; the old one is kept as project-old.cadaster"),
    ("keys.undo", "Z", "takes back the last command of the whole project (new part, delete, extrude, a sketch line ...)"),
    ("keys.delete", "Delete", "deletes the selected part, assembly or plane"),
    ("keys.clear_sketch", "N", ""),
    ("keys.save_step", "S", ""),
    ("keys.new_part", "P", ""),
    ("keys.new_assembly", "A", ""),
    ("keys.sketch_on_face", "O", "a new part sketched on the selected flat face"),
    ("keys.view_front", "F", "look straight at the sketch plane of the active part"),
    ("keys.view_corner", "H", ""),
    ("keys.section", "F3", "show the bodies cut open by the plane of the open sketch"),
    ("keys.view_fit", "Home", "show the whole active part"),
];

/// the action of keys.<name> as the letter app.rs knows it by
const ACTIONS: &[(&str, char)] = &[
    ("select", 'v'), ("line", 'l'), ("rectangle", 'r'), ("circle", 'c'), ("polygon", 'y'), ("measure", 'm'), ("parallel", 'q'), ("perpendicular", 'w'), ("at_angle", 't'), ("auxiliary", '\u{e020}'), ("toggle_grid", 'g'), ("toggle_snap", 'b'), ("extrude", 'e'), ("revolve", 'd'), ("sheet", 'j'), ("chamfer", 'u'), ("move", 'i'), ("sketch_or_3d", '\t'), ("undo", 'z'), ("new_project", 'k'), ("delete", '\x7f'),
    ("clear_sketch", 'n'), ("save_step", 's'), ("new_part", 'p'), ("new_assembly", 'a'), ("sketch_on_face", 'o'), ("view_front", 'f'), ("view_corner", 'h'), ("view_fit", 'x'), ("section", '!'),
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
pub const FILES: [&str; 3] = ["settings-interface.lua", "settings-modeling.lua", "settings-sheet.lua"];
/// the colors of the light theme
const LIGHT: &[(&str, &str)] = &[
    ("colors.background", "#eef1f4"),
    ("colors.panel", "#f8f9fb"),
    ("colors.tab_strip", "#dfe3e8"),
    ("colors.button", "#d3d9e0"),
    ("colors.highlight", "#8db4e6"),
    ("colors.active_mark", "#d07a00"),
    ("colors.text", "#1c2128"),
    ("colors.text_dim", "#5d6672"),
    ("colors.text_hidden", "#a4abb5"),
    ("colors.text_box", "#ffffff"),
    ("colors.warning", "#c22a1a"),
    ("colors.icon", "#28588f"),
    ("colors.sketch", "#c05a00"),
    ("colors.sketch_selected", "#000000"),
    ("colors.preview", "#0077bb"),
    ("colors.helper_line", "#5a72a8"),
    ("colors.grid", "#d5dae1"),
    ("colors.plane", "#8794aa"),
    ("colors.size_set", "#9a5b00"),
    ("colors.edge", "#20262e"),
    ("colors.edge_selected", "#000000"),
    ("colors.hover_face", "#6f9fd8"),
    ("colors.hover_edge", "#b07a00"),
    ("colors.measure", "#c0208a"),
    ("colors.section", "#b06a00"),
    ("colors.thread", "#5f9a8f"),
    ("colors.thread_line", "#20302e"),
    ("colors.axis_x", "#d02020"),
    ("colors.axis_y", "#1f9a1f"),
    ("colors.axis_z", "#2a5fd0"),
];

const MODELING: &[&str] = &[
    "model.default_height_mm", "model.up_axis", "import.ask_over_mb", "export.up_axis", "model.height_step_mm", "model.angle_step_deg", "model.chamfer_angle_deg", "model.chamfer_circle_part",
    "model.turn_round_deg", "model.drag_round_mm", "model.chord_part_of_size", "model.chord_min_mm", "sketch.free_round_mm",
    "sketch.polygon_sides", "sketch.circle_step_mm", "sheet.library_file", "sheet.default_thickness_mm", "sheet.default_length_mm", "sheet.flange_angle_deg", "sheet.flange_height_mm", "sheet.flange_rim_mm", "sheet.slit", "sheet.flange_l_custom_angle", "sheet.flange_l_custom_height", "sheet.flange_l_custom_wall_left", "sheet.flange_l_custom_wall_right", "sheet.flange_l_custom_gap", "sheet.flange_z_custom_angle", "sheet.flange_z_custom_height", "sheet.flange_z_custom_wall_left", "sheet.flange_z_custom_wall_right", "sheet.flange_z_custom_rim", "sheet.flange_z_custom_rim_left", "sheet.flange_z_custom_rim_right", "sheet.flange_z_custom_slit", "sheet.flange_z_custom_gap", "sheet.flange_l_angle", "sheet.flange_l_by_height", "sheet.flange_l_size", "sheet.flange_l_wall_left", "sheet.flange_l_wall_right", "sheet.flange_l_gap", "sheet.flange_z_angle", "sheet.flange_z_by_height", "sheet.flange_z_size", "sheet.flange_z_wall_left", "sheet.flange_z_wall_right", "sheet.flange_z_gap", "sheet.flange_z_rim", "sheet.flange_z_rim_left", "sheet.flange_z_rim_right", "sheet.flange_z_slit", "sheet.flange_often_angle", "sheet.flange_often_height", "sheet.flange_often_wall_left", "sheet.flange_often_wall_right", "sheet.flange_often_rim", "sheet.flange_often_rim_left", "sheet.flange_often_rim_right", "sheet.flange_often_slit", "sheet.flange_often_gap", "standard.size_mm", "standard.bolt_length_mm", "detail.holes", "detail.countersinks", "detail.hole_chamfer_mm", "stl.chord_mm", "stl.fastener_threads", "stl.thread_clearance_mm",
];

fn file_of(key: &str) -> usize {
    // every sheet.* setting lies in the file of the sheet-metal add-on (addons\sheet)
    if key.starts_with("sheet.") {
        2
    } else {
        MODELING.contains(&key) as usize
    }
}

/// the number of the file (in FILES) that holds this setting
pub fn file_index(key: &str) -> usize {
    file_of(key)
}

// the text of one of the two files with these values
fn text_of(file: usize, value: &dyn Fn(&str) -> String) -> String {
    let what = match file {
        0 => "the interface (window, mouse, keys, colors, sizes on the screen)",
        1 => "modelling (sizes, steps, rounding, threads)",
        _ => "the sheet-metal add-on (every sheet.* setting: the sheet library, flange panel, slit)",
    };
    let mut out = format!("--[[\n  CADaster settings: {what}.\n  Format: LuaML (Lua syntax as data, nothing is run): https://github.com/darkfrei/LuaML\n  Delete this file to get the defaults back.\n]]\n");
    let mut section = "";
    for (key, default, about) in DEFAULTS.iter().filter(|d| file_of(d.0) == file) {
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

impl Settings {
    pub fn defaults() -> Settings {
        Settings { values: DEFAULTS.iter().map(|(k, v, _)| (k.to_string(), v.to_string())).collect(), derived: Default::default(), problem: None }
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
            let key = line.split_once('=').map(|(k, v)| (format!("{section}.{}", k.trim()), v.trim().to_string()));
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
                match self.values.contains_key(&full) {
                    true => {
                        self.values.insert(full, text);
                        self.forget();
                    }
                    // settings of earlier versions that are gone: dropped without a word
                    false if matches!(full.as_str(), "sketch.plane_margin" | "sketch.plane_round_mm") => {}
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
        for (i, name) in FILES.iter().enumerate() {
            match std::fs::read_to_string(crate::places::settings_file(dir, name)) {
                Ok(text) => {
                    s.take(&text, name);
                    // settings that are new in this version are written into the file
                    let full = text_of(i, &|k| s.s(k).to_string());
                    if full != text {
                        let _ = Self::write_file(dir, name, full);
                    }
                }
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
            for (i, name) in FILES.iter().enumerate() {
                let _ = Self::write_file(dir, name, text_of(i, &|k| s.s(k).to_string()));
            }
        }
        s
    }

    /// writes one settings file (the folder of an add-on is made when it is missing)
fn write_file(dir: &std::path::Path, name: &str, text: String) -> std::io::Result<()> {
    let path = crate::places::settings_file(dir, name);
    if let Some(d) = path.parent() {
        std::fs::create_dir_all(d)?;
    }
    std::fs::write(path, text)
}

/// sets one setting and writes the files again
    /// a value for this run only; nothing is written
    pub fn put_quiet(&mut self, key: &str, value: &str) {
        self.values.insert(key.to_string(), value.to_string());
        self.forget();
    }

    pub fn put(&mut self, dir: &std::path::Path, key: &str, value: &str) {
        self.values.insert(key.to_string(), value.to_string());
        self.forget();
        for (i, name) in FILES.iter().enumerate() {
            let _ = Self::write_file(dir, name, text_of(i, &|k| self.s(k).to_string()));
        }
    }

    /// every setting with its starting value and its explanation, in the order of the files
    /// (the settings window lists them)
    pub fn all() -> impl Iterator<Item = (&'static str, &'static str, &'static str)> {
        DEFAULTS.iter().copied()
    }

    /// sets one setting like `put`, but only the one file that holds it is written, and when
    /// that cannot be done nothing changes in memory and the reason is returned
    pub fn put_checked(&mut self, dir: &std::path::Path, key: &str, value: &str) -> Result<(), String> {
        if !self.values.contains_key(key) {
            return Err(format!("{key} is not a setting of this program"));
        }
        let i = file_of(key);
        let text = text_of(i, &|k| if k == key { value.to_string() } else { self.s(k).to_string() });
        Self::write_file(dir, FILES[i], text).map_err(|e| format!("{} could not be written: {e}", FILES[i]))?;
        self.values.insert(key.to_string(), value.to_string());
        self.forget();
        Ok(())
    }

    pub fn s(&self, key: &str) -> &str {
        self.values.get(key).map(String::as_str).unwrap_or("")
    }

    fn fallback(key: &str) -> &'static str {
        DEFAULTS.iter().find(|d| d.0 == key).map_or("0", |d| d.1)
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
        let colors = match crate::backdrop::parse(self.s("view.background")) {
            Ok(Some(c)) => c,
            _ => vec![self.color("colors.background")],
        };
        crate::backdrop::Backdrop { colors, middle: self.n("view.background_middle").clamp(0.0, 100.0) / 100.0, angle: self.n("view.background_angle").rem_euclid(360.0) }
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
