## Changes

- The ribbon has one height in every built-in set (layout.ribbon_height, starting value now 124; the set direct no longer
  asks for its own), so switching sets does not move the view. A set file may still say a height of its own. A settings file
  of 0.0.100 or 0.0.101 that holds the old starting value 114 follows.
- Tabs that do not fit stand in several rows, every tab whole, each row filled to the full width. The row of the open tab is
  the lowest; a click on a tab of an upper row brings its row down. The view starts lower by the added rows. A folded ribbon
  keeps the rows. The version text is left out while there are several rows.
- New setting view.ribbon_tab_rows: follow (default), fixed (the rows stay, the open tab is only marked), one row (one row
  scrolled by two arrows, as before). Settings window, page Ribbon, "Tabs that do not fit".
- A tool that means the same in the sets default and direct has the same picture in both. Position, the Arc button and
  Measure size were redrawn in the manner of the set default.
- Lines of the corner lists have pictures of their own way (38 new pictures, icons_ways.txt). Menu lines of a ribbon set
  file written before that still hold the old picture get the new one when the file is read.

## Guide

- A narrow window shows the tabs in two or more rows. Click any tab; its row comes down to the ribbon.
- To keep the rows where they are, or to have one row with arrows again: Settings, page Ribbon, "Tabs that do not fit".

## Commands

- `set view.ribbon_tab_rows follow|fixed|one row` (starting value follow). Any other word is refused.
- `set layout.ribbon_height <pixels>`: starting value 124 (was 114).
- Interface number `numbers.gui.ribbon.tab_rows_overlap` (4): how far a row of tabs lies over the one above it.
- No new command words and no new keys.

## Pictures of the set direct

| row of direct | before | after | why |
|---|---|---|---|
| File / Project: Open STEP > Part from a closed mesh (STL) | tree.mesh | way.mesh_part | the same tool: default's picture |
| Sheet Metal / Post Process: Inquire > Clashes 2 mm | sheet.clashes | way.clash_wide | one way of a tool: a picture of its own (point 4) |
| Utilities: Measure distance | util.distance | inspect.measure | the same tool: default's picture |
| Utilities: Measure distance > Parts, faces, points, box | inspect.measure | way.distances | the same tool: default's picture |
| Utilities: Measure angle > Edge faces of a sheet | util.angle | way.angle_faces | one way of a tool: a picture of its own (point 4) |
| Utilities: Measure size > Volume | util.size | way.volume | one way of a tool: a picture of its own (point 4) |
| Utilities: Measure size > Mass | util.size | way.mass | one way of a tool: a picture of its own (point 4) |
| Utilities: Select | util.select | sketch.select | the same tool: default's picture |
| Utilities: Undo | util.undo | edit.undo | the same tool: default's picture |
| Utilities: Settings | util.settings | look.settings | the same tool: default's picture |
| Fasteners / Insert: Stud > Weld stud PT | std.stud | way.stud_pt | one way of a tool: a picture of its own (point 4) |
| Modeling / New: Part | new.part | tree.part | the same tool: default's picture |
| Modeling / New: Assembly | new.assembly | tree.assembly | the same tool: default's picture |
| Modeling / Draw: Line/Arc > Chain of lines | draw.line_arc | sketch.chain | one way of the line tool: the chain |
| Modeling / Draw: Line/Arc > Arc (tabs at the right) | sketch.line | way.arc_on | one way of a tool: a picture of its own (point 4) |
| Modeling / Draw: Line/Arc > Line at an angle | draw.line_arc | way.line_angle | one way of a tool: a picture of its own (point 4) |
| Modeling / Draw: Rectangle > Centre and corner | sketch.rect | way.rect_centre | one way of a tool: a picture of its own (point 4) |
| Modeling / Draw: Rectangle > Turned (3 points) | draw.rect | way.rect_turned | not built; drawn for its way (point 4) |
| Modeling / Draw: Circle > Two points (diameter) | sketch.circle | way.circle_2 | one way of a tool: a picture of its own (point 4) |
| Modeling / Draw: Circle > Three points | sketch.circle | way.circle_3 | one way of a tool: a picture of its own (point 4) |
| Modeling / Draw: Arc > Three points | draw.arc | way.arc3 | one way of a tool: a picture of its own (point 4) |
| Modeling / Draw: Arc > Tangent | draw.arc | way.arc_on | one way of a tool: a picture of its own (point 4) |
| Modeling / Draw: Spline > Ellipse, parabola, conic | draw.spline | way.conic | the same tool: default's picture |
| Modeling / Draw: Equidistance | draw.equidistance | sketch.offset | the same tool: default's picture |
| Modeling / Draw: Helper line | draw.helper_line | helper.parallel | the same tool: default's picture |
| Modeling / Draw: Helper line > Level, upright, centre lines | helper.parallel | way.helper_level | the same tool: default's picture |
| Modeling / Modify 2D: Mirror | mod2d.mirror | sketch.mirror | the same tool: default's picture |
| Modeling / Modify 2D: More > Clear the sketch | mod2d.clear | sketch.clear | the same tool: default's picture |
| Modeling / Model: Pull | model.pull | model.extrude | the same tool: default's picture |
| Modeling / Model: Remove > Hole 6 mm, 20 deep | model.hole | way.hole_6 | one way of a tool: a picture of its own (point 4) |
| Modeling / Engineering: Chamfer | eng.chamfer | model.edge_chamfer | the same tool: default's picture |
| Modeling / Engineering: Taper | eng.taper | model.extrude_angle | the same tool: default's picture |
| Structure / Part & Assembly: New Part | new.part | tree.part | the same tool: default's picture |
| Structure / Part & Assembly: New Assembly | new.assembly | tree.assembly | the same tool: default's picture |
| Structure / Part & Assembly: Copy > Copy assembly (instances) | struct.copy | way.asm_instances | one way of a tool: a picture of its own (point 4) |
| Structure / Part & Assembly: Copy > Copy assembly (own parts) | struct.copy | way.asm_copies | one way of a tool: a picture of its own (point 4) |
| Structure / Part & Assembly: Copy > Copies in a row | struct.copy | model.pattern_row | one way of the Array panel: the picture that was already drawn for a row |
| Structure / Part & Assembly: Copy > Copies in a ring | struct.copy | model.pattern_circle | one way of the Array panel: the picture that was already drawn for a ring |
| Structure / Part & Assembly: Mirror | struct.mirror | combine.mirror | the same tool: default's picture |
| Structure / Part & Assembly: More > Colour | model.material | util.colour | colour, not the material of Properties: the drop of Utilities > Colour |
| Structure / Part & Assembly: More > Properties | model.material | way.properties | one way of a tool: a picture of its own (point 4) |
| Structure / Part & Assembly: More > Combine in modes | combine.fuse | way.combine_all | the same tool: default's picture |
| Structure / Part & Assembly: More > Lists | sys.info | way.lists | one way of a tool: a picture of its own (point 4) |
| Analysis / Inspect: Measure > Parts, faces, points, box | inspect.measure | way.distances | the same tool: default's picture |
| View / Viewing: View Dir > Front | view.dir | way.view_front | the same tool: default's picture |
| View / Viewing: View Dir > Back | view.dir | way.view_back | the same tool: default's picture |
| View / Viewing: View Dir > Left | view.dir | way.view_left | the same tool: default's picture |
| View / Viewing: View Dir > Right | view.dir | way.view_right | the same tool: default's picture |
| View / Viewing: View Dir > Top | view.dir | way.view_top | the same tool: default's picture |
| View / Viewing: View Dir > Bottom | view.dir | way.view_bottom | the same tool: default's picture |
| View / Show: Grid | show.grid | aids.grid | the same tool: default's picture |
| View / Show: Snap | show.snap | aids.snap | the same tool: default's picture |
| Applications / Bearings: Bearings > Ball bearing, open | std.bearing | way.bearing_open | one way of a tool: a picture of its own (point 4) |
| Applications / Bearings: Bearings > Ball bearing, 2Z | std.bearing | way.bearing_2z | one way of a tool: a picture of its own (point 4) |
| Applications / Bearings: Bearings > Ball bearing, 2RS | std.bearing | way.bearing_2rs | one way of a tool: a picture of its own (point 4) |
| Applications / Pins: Pins > Pin | std.stud.b | way.pin | one way of a tool: a picture of its own (point 4) |
| Applications / Pins: Pins > Dowel | std.stud.b | way.dowel | one way of a tool: a picture of its own (point 4) |

Kept with a picture of their own (another meaning, or one of several ways): Show (sheet table), Add-ons, Colour, Properties, Lists,
Arc button, Move a face, Offset a face, Blend, Boolean, Position (both), Countersunk, Counterbored, New (section), Act/Deact, the ways
in the lists above. They were looked at beside the pictures of default (pictures/own-pictures-of-direct-beside-default.png).
Redrawn in the manner of default: draw.arc, util.size, model.position, struct.position. Buttons that are not built keep what they had.

## Lines without a picture of their own

- Applications > Bearings > Sizes: Series 62 and Series 63 show the table picture of Series 60 (the same kind of table).
- "Bearings > Other sizes: the panel" shows the picture of its button (it opens the button's panel).
- Not built (dimmed), their lines repeat the button's picture: Measure size (Radius, Area), Spline (By control points), Project (3),
  Fillet of a sketch (2), Helper circle (3), Helper point (3), Pull (Add / cut / new body, Chosen regions), Remove (Through
  everything), Imprint (2), Radius (2), Blend (2), Selective (2), Version (2), Inseparable (2), XY (Parallel at a distance, Through
  3 points), Position of a workplane (Onto a face), Act/Deact (2), Coordinate System More (2), View by (2), Set Center (3), More of
  Viewing (2), New of Clipping (2). Circle > Touching two lines shows the plain circle.

## Tests changed because the ribbon of default is 10 pixels higher or has rows

- ribbon/sets_tests.rs: heights 114 -> 124, button height 58 -> 68, the written direct.lua holds no height.
- associate.rs on_another_system_it_says_so: two clicks by pixels 10 lower.
- settings.rs holds the two new tests of the settings file (old height follows; a value of two words is read).
- ribbon/direct_tests.rs: the test of the scrolling arrows first sets view.ribbon_tab_rows to one row.
- No test of geometry was touched.

## For the merge

- ribbon_more.rs keep_view is now pub(crate) and also used when the window is sized (more rows of tabs).
- A settings file that holds layout.ribbon_height = 114 and no view.ribbon_tab_rows gets 124, also if a person had typed 114.
- The new pictures are one text, crates/app/src/icons_ways.txt; the script that wrote it (scratch/ways.py) is not part of the tree.
