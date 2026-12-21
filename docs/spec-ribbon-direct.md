# The ribbon set "direct": tabs, groups, tools, corner menus, icons

STATE: written by the coordinator on 2026-12-21 from eight reference pictures the owner sent
(a direct-modeling CAD and third-party add-ons of it). 0.0.45 builds the mechanism of section 1
(all nine points) and the tabs Modeling, Structure, View and the group Utilities of sections 2,
3, 4 and 6 (ribbon_direct.rs, ribbon_direct_tabs.rs); the status columns say what runs today.
Icons of section 9: the rows ask for these ids and fall back to a picture of today until the
id is drawn (ribbon_more::icon_or). The reference pictures are NOT in the repository (they are a
vendor's screens); workers find them in /home/claude/work/refs/. We take the ORDER, the
GROUPING, the SIZES and the MEANING from them, never the drawings: every icon is our own.

## 0. What the eight pictures are (duplicates checked)
| picture | what | file in refs/ |
|---|---|---|
| 1 | tab Structure, with a long row of add-on tabs behind Applications | ref-structure.png |
| 2 | tab of a third-party add-on for steel construction | ref-addon-steel.png |
| 3 | tab Modeling, older release (has "Palette", "Rad/Dia") | ref-modeling-older.png |
| 5, 6 | tab Modeling, newer release: the SAME picture twice (6 only has the mouse on a tab). Differs from 3: no Palette, "Radius" for "Rad/Dia", a group UI with "Less" | ref-modeling.png |
| 4, 8 | tab View: the SAME picture twice | ref-view.png |
| 7 | a tool panel (Punch) with a table list beside it | ref-tool-panel-table.png |
Earlier: ribbon-reference-direct.png (Modeling, still older: "Diameter") and
ribbon-reference-sheet-metal.png (tab Sheet Metal).
The group Utilities (a grid of 4 columns x 3 small icons) is the same on every tab but View,
which ends with the group Show instead.

## 1. Parts of the ribbon the pictures show (the mechanism)
1. Three button forms: FULL height (large icon, label under it), THIRD height with label,
   THIRD height icon-only (grids). Built in 0.0.44.
2. A small arrow at a button (right of the label for a third-height button, under the label
   for a full one): a drop-down with the same tool in other forms or its relatives. Built in
   0.0.44 (`menu = {...}`). 0.0.45: a full button whose label is wider than its icon and has a
   space writes it in two lines (New Assembly, Full Screen, Switch Windows), as the pictures do.
3. The CORNER OF A GROUP: a small box with an arrow at the right end of the group's caption.
   It opens a drop-down with ALL tools of the group: those shown and those that did not fit.
   Built in 0.0.45: every group of the set "direct" except Utilities, UI (and the one-button
   group Screen of View) has it; set words `group_corners = true` and
   `groups = { { tab = , group = , menu = {...} }, { group = , corner = false } }`; the list
   shows every row of the group, every line of their menus, then the group's own lines.
4. The row "... More" (three dots, the word More, an arrow): the agreed place for the rest of
   a group when a third-height column is free. It is a normal row with a menu and no action
   of its own (a click anywhere on it opens the list). Built in 0.0.45 (a row with a menu and no
   run); also used for buttons whose own click has nothing better to do (Position of Workplane,
   View by, View Dir, Toolbars).
5. A LIT button (orange ground) is a mode or a switch that is on now (Pan, Enhanced, the
   Show grid, an add-on's running tool). Built (Action.lit); the Show grid uses it (Grid,
   Snap, Section), Enhanced is always lit.
6. A DIMMED button cannot be used now. We have `soon` (not built). Wanted in addition: dimmed
   because it makes no sense now (nothing selected, no sketch open): one status line says why.
   Built in 0.0.45: `Action::usable` (one function per action) on Extrude/Pull, Revolve,
   Chamfer (no part), Fuse/Cut/Common/Boolean (not two parts selected), Delete, Copy, Instance,
   Hide, Show (nothing selected). No sketch-only tool has it yet (no certain cheap test).
7. Many tabs: picture 1 has 16 tabs in one strip. Tabs are as wide as their text plus a
   padding; when the strip is too narrow, arrows at its ends scroll it. Built in 0.0.45 (compact
   sets: tabs as wide as their names; the set default keeps its tab width of 96).
8. "Less" (group UI, tab Modeling): one full-height button at the right end that folds the
   ribbon to the main tools; it then reads "More". Wanted: a row may carry `level = "main"`;
   with Less on, a tab shows only its main rows (every full-height button is main by
   default); command `ribbon less on|off|switch`, setting `view.ribbon_less`. Built in 0.0.45.
9. At the right end of the tab strip: fold the ribbon away (only tabs stay, a click on a tab
   shows its buttons until the next click), and help. Fold built in 0.0.45 (`ribbon fold`,
   `view.ribbon_folded`); help not built; the set drop-down of 0.0.43 stays there.

## 2. Tab Modeling (pictures 5/6; picture 3 for Palette)
Sizes: F = full, T = third with label, I = third icon-only. `v` = has a corner menu.
Status: have = CADaster has a command for it today; soon = dimmed button.

| group | tool | size | menu (v) | means | status |
|---|---|---|---|---|---|
| New | Workplane | T v | on a face; parallel at a distance; through 3 points; XY / XZ / YZ | a new sketch plane | have (`plane`); XY, XZ, YZ have, rest soon |
| New | Part | T | | a new empty part, made active | have |
| New | Assembly | T | | a new assembly row | have (macro) |
| Draw | Line/Arc | F v | line; chain of lines; arc tangent to the last line; line at an angle | draws on the ACTIVE sketch | line have, rest soon |
| Draw | Rectangle | F v | two corners; centre and corner; turned (3 points) | | first have |
| Draw | Circle | F v | centre and radius; two points (diameter); three points; touching two lines | | first have |
| Draw | Arc | T v | centre, start, end; three points; tangent | | soon |
| Draw | Spline | T v | through points; by control points | | soon |
| Draw | Project | T v | edges of a body; outline of a face; outline of a body | 3D geometry laid onto the sketch as lines | soon |
| Draw | Fillet | T v | round a corner; cut a corner straight | corner of two sketch lines | soon |
| Draw | Equidistance | T | | a copy of an outline at a distance | soon |
| Draw | Overdraw | T | | makes real lines over auxiliary ones | soon (near `aux ... off`) |
| Draw | Helper line | I v | horizontal; vertical; at an angle; parallel; square to; bisector | auxiliary line | have (helpers), rest soon |
| Draw | Helper circle | I v | centre and radius; same centre; three points | auxiliary circle | soon |
| Draw | Helper point | I v | point; middle of a line; centre of a circle | auxiliary point | soon |
| Draw | Palette (picture 3 only) | F | | ready-made shapes (polygon, slot, ...) | no button; Polygon (have), Slot (soon), New sketch, Point (soon) are in the corner of the group |
| Modify 2D | Move/Stretch | F | | drag lines of the active sketch | soon |
| Modify 2D | Radius | T | | change the radius or diameter of a sketch circle or arc | soon |
| Modify 2D | Trim | T v | trim at crossings; extend; split; make a corner | | soon |
| Modify 2D | More | T v | turn; mirror; scale; copy in a row / in a ring; delete; real <-> auxiliary <-> centre; clear the sketch | | row More; aux and clear have |
| Model | Pull | F v | straight (extrude); turned (revolve); with draft; twisted; add / cut / new body; chosen regions | 2D geometry acts on the active part, or on the SELECTED parts when something is selected | have |
| Model | Remove | T v | through everything; to a depth; hole with profile | takes material away with the sketch | `extrude cut` (to a depth), `hole diameter 6 to 20` have; through everything soon |
| Model | Boolean | T v | fuse; cut; common | between bodies | have |
| Model | Imprint | T v | sketch onto a face; split a face | | soon |
| Model | Shell | T v | shell (hollow, wall thickness); thicken | | soon |
| Model | Position | T v | move; turn; lay on a plane; place by faces | of the active / selected rows | move, turn 90, lay XY/YZ/XZ have; place by faces soon |
| Model | More | T v | cut by a plane; mirror a body; copies in a row / ring; scale | | row More; mirror, mirror copy have |
| Modify 3D | Modify | F v | move a face; offset a face; turn a face | edits SELECTED faces of selected models | soon |
| Modify 3D | Cut / Copy / Paste | T | | faces or shapes between parts | soon |
| Modify 3D | Align | T | | make a face lie on another | soon |
| Modify 3D | Radius | T v | radius of a cylinder; radius of a rounding | | soon |
| Modify 3D | More | T v | remove faces; replace a face; stretch | | soon |
| Engineering | Blend | T v | one radius; changing radius; between two faces | parametric modifier: always tangent to the faces it sits between | soon (CADaster has no edge rounding) |
| Engineering | Chamfer | T v | one distance; two distances; distance and angle | parametric modifier: measured from the imagined edge | round chamfer (cone) have; the three menu forms soon |
| Engineering | Taper | T | | draft of faces | limited: `extrude angle 5` |
| Utilities | grid 4 x 3, first column with menus | I | see 6 | | built 0.0.45, see 6 |
| UI | Less / More | F | | see 1.8 | built 0.0.45 |

## 3. Tab Structure (picture 1)
| group | tool | size | menu | means | status |
|---|---|---|---|---|---|
| Part & Assembly | New Part | F | | | have |
| Part & Assembly | New Assembly | F | | | have (macro) |
| Part & Assembly | Copy | T v | copy; copy as instance; copies in a row / ring | | `copy`, `instance` have; row / ring soon |
| Part & Assembly | Share | T | | selected rows become instances of one geometry | soon |
| Part & Assembly | Unshare | T | | an instance gets its own geometry | soon |
| Part & Assembly | Mirror | T | | | have |
| Part & Assembly | Position | T v | move; turn; lay; place | | have |
| Part & Assembly | More | T v | rename; delete; hide; show; colour; material; move to another assembly; combine | | delete, hide, show, material have; rename, colour, move to, combine soon (commands exist, no panel) |
| Part & Assembly | Selective | F v | | an instance that differs in chosen places | soon |
| Part & Assembly | Version | F v | keep this state; go back to a state | versions of a part | soon |
| Part & Assembly | Inseparable | T v | on; off | an assembly handled as one piece (welded, bought) | soon |
| Part & Assembly | Stock/Finish | T | | pairs a raw piece with the finished part | soon |
| Workplane | Workplane | F v | as New > Workplane | | have |
| Workplane | Copy / Share / Unshare | T (Copy v) | | of workplanes and their sketches | soon |
| Workplane | Last | T | | back to the workplane used before | soon |
| Workplane | Position | T v | move; turn; onto a face | | opens its list; to XY/YZ/XZ have, rest soon |
| Workplane | More | T v | rename; delete; hide; show | | delete, hide, show have; rename soon |
| Workplane | Add Image / Position Image / Remove Image | T | | a picture lying on the workplane to draw over | soon |
| Configurations | New | F | | a saved state of an assembly: positions and what is shown | soon |
| Configurations | Act/Deact | T v | | switch a state on or off | soon |
| Configurations | Modify / Delete / Hold | T | | | soon |
| Configurations | Explode | T | | parts moved apart for a picture | soon |
| Configurations | More | T v | | | soon |
| Coordinate System | New | F | | a named origin with axes | soon |
| Coordinate System | Position / Rename | T | | | soon |
| Coordinate System | More | T v | | | soon |
| Utilities | as everywhere | | | | |

## 4. Tab View (pictures 4/8)
| group | tool | size | menu | means | status |
|---|---|---|---|---|---|
| (no caption; group Screen) | Full Screen | F | | window without ribbon, tree and panels | have (`view full`: ribbon folded, tree hidden; panels stay) |
| Viewing | Fit | F | | everything into the window | have |
| Viewing | Last | T | | the view before | have (`view last`) |
| Viewing | Flip | T | | look from behind | have (`view flip`) |
| Viewing | Pan | T, lit while on | | left drag moves | mouse only today |
| Viewing | Rotate | T, lit while on | | left drag turns | mouse only today |
| Viewing | Zoom | T, lit while on | | left drag zooms | mouse only today |
| Viewing | Window | T | | zoom to a dragged rectangle | soon |
| Viewing | View by | T v | at a face; at the sketch; by two points | | opens its list; at sketch have |
| Viewing | View Dir | T v | front; back; left; right; top; bottom; corner | | opens its list; all have (`view <dir>`) |
| Viewing | Edit Camera | T | | numbers of the view | soon |
| Viewing | Center Mode | T | | turn about the centre of what is seen | soon |
| Viewing | Set Center | T v | at a point; at the selection; at the origin | centre of turning | soon |
| Viewing | More | T v | perspective on/off; keep a named view; go to a named view | | soon |
| Window | New | F v | | a second view of the model | soon |
| Window | Delete | T | | | soon |
| Window | Clipboard | T v | picture to the clipboard; picture to a file | | soon |
| Window | More | T v | | | Theme, Settings (our own) |
| Window | Switch Windows | F v | | | soon |
| Window | Toolbars | F v | tree; command line; panels; status lines | show or hide parts of the window | opens its list; tree (`view tree`), ribbon fold have; rest soon |
| Realism | Enhanced | F, lit while on | | shaded with edges (our normal drawing) | have as the only look (always lit) |
| Realism | Render | F | | | soon |
| Clipping | New | F v | by a plane; by a face; by three points | a section that only cuts the picture | section by the sketch plane have; rest soon |
| Clipping | Act/Deact | T v | | | have (one section) |
| Clipping | Delete | T | | | soon |
| Clipping | More | T v | | | soon |
| Show | grid of switches, lit while on | I | | shaded; edges; hidden edges; wire; workplanes; sketches; auxiliary lines; grid; snap; axes; sizes | grid, snap, section have |
plus our own: Theme, Settings (group Window, in its More list).

## 5. Other tabs
- File: as in 0.0.44.
- Feature, 3D Geometry, Analysis, Applications: NO reference picture yet. They keep the guess
  of 0.0.43/0.0.44. The owner is asked for pictures.
- Sheet Metal: from the add-on, as built in 0.0.44 (reference of 2026-12-21).

## 6. Group Utilities (same on every tab)
The reference icons are too small to read with certainty, so the content is OURS:
| column | top | middle | bottom |
|---|---|---|---|
| 1 (each with a menu) | Measure distance v (distance; length of an edge; between faces) | Measure angle v | Measure size v (radius; area; volume; mass) |
| 2 | Select (what a click takes: body / face / edge / point: menu) | Undo | Redo |
| 3 | Delete | Hide / show | Colour |
| 4 | Fit | Command line (focus) | Settings |
Built in 0.0.45: have = Measure distance (its first line), Select (sketch select tool), Undo,
Delete (`edit.delete`), Hide (`rows.hide`), Fit, Settings; soon = Measure angle, Measure size,
Redo, Colour, Command line. Main (Less): Measure distance, Undo, Fit.

## 7. Add-on tabs (pictures 1 and 2)
Picture 1 shows eight more tabs behind Applications, all from add-ons: a steel-construction
module, a part assistant, a user library, an NC-data assistant, a parts-list assistant, pipe
bending, pipes, welds. Picture 2 is the steel module's tab: groups general (material, info),
create section (one full "create" button with a menu and a grid of profile shapes: I, L, U, C,
T, round, tube, flat, square), machine (adjust, cut diagonal, replace, split, cut, more),
define, connections (end plate, gusset plate, angle, stiffener, frame corner, bracing, cross
bracing, cap plate, plate, connect, threaded rod, butt plate), stair and railing, exchange
(export / import / profiles), import (measure sheet metal, scan, assign part info, remove
marks, CAD import, NC import, examine flats, remove small parts), export (export, NC).
What we take from it NOW: only the mechanism (an add-on brings a whole tab; the strip must
hold many tabs; a grid of shape icons inside a group; group captions may be lower case).
What it suggests for LATER (the owner decides, nothing is built): libraries as add-ons:
steel sections (profiles), a user library, a parts list, pipes, welds.

## 8. Tool panel with a table (picture 7): rules for our panels
- Header of a tool panel: the tool's name, then three round buttons: OK (green tick), Cancel
  (red cross), Help. The field that takes the next input is highlighted.
- Fields that make no sense yet are dimmed, in a block under the live ones.
- A field that takes a value from a TABLE opens a list window beside the panel with: a title
  (the chosen kind), buttons Edit / Insert / Delete for the rows of the table, the columns of
  the table, a column "preferred" (the team's or the user's mark: preferred / not preferred),
  a column "used" (how many times this row is used in the open project), a switch "only
  preferred", a line showing the filter, Apply / Close / Help and a pin that keeps the list
  open. A click on a column name sorts.
- We have: table pages, sorting, tabs Last / Standard / Most used / Custom (dropdown.rs).
  Missing: the header buttons, the preferred mark and filter, the count "used in this
  project", Edit / Insert / Delete from the list, the pin.

## 9. Icons: what must exist, and how they look
Rules of the drawing (ours):
- 24 x 24 box, vector strokes and fills with colour roles (0.0.44). A filled shape has a light
  fill of its role and a darker outline of the same role. No single-colour thin outlines: an
  icon must read at 21 px (third height) and look rich at 54 px (full height).
- One language of colours: body = blue (solid material), sketch = green (2D lines), plane =
  violet (workplanes, sections), accent = orange (the action: arrow, the new or changed
  thing, the spark of "new"), remove = red (what goes away), ok = teal, metal = steel
  (sheet metal, fasteners, profiles), dim = grey (the rest, the "before" state), line = ink.
- An action icon = the OBJECT in its role colour + the ACTION as an orange arrow or mark.
  "New" = the object + a small orange spark at its top left. "Delete" = the object + a red
  cross. "More" = three ink dots.
- Sheet-metal icons (pale in 0.0.44): the sheet is a steel-FILLED thick band seen from the
  side or in a 3/4 view, the bend is visible as a rounded knee, the action is orange.

Ids wanted (an id that exists already is redrawn in place; `soon` tools need icons too):
- New: new.plane (violet plane, spark), new.part (blue block, spark), new.assembly (two
  blocks, spark).
- Draw: draw.line_arc (green line running into an arc, end points), draw.rect, draw.circle
  (with centre mark), draw.arc, draw.spline (curve through 4 points), draw.project (blue block
  above, green outline dropped on a violet plane, orange arrow down), draw.fillet (green
  corner rounded, radius mark), draw.equidistance (two parallel green outlines, orange arrow
  between), draw.overdraw (grey dashed line, green pen stroke over it), draw.helper_line
  (grey long-dash line through two points), draw.helper_circle, draw.helper_point (cross with
  ring), draw.polygon, draw.slot, draw.palette (a tray of small shapes).
- Modify 2D: mod2d.move (dashed green rectangle, orange four-way arrow), mod2d.radius (arc
  with a radius arrow and R mark), mod2d.trim (two crossing lines, one end red-dashed, scissors
  mark), mod2d.extend, mod2d.split, mod2d.corner, mod2d.turn, mod2d.mirror, mod2d.scale,
  mod2d.pattern_row, mod2d.pattern_ring, mod2d.clear.
- Model: model.pull (violet plane with a green outline, blue block rising, big orange arrow
  up), model.revolve, model.remove (blue block with a red pocket, arrow down), model.boolean
  (two overlapping blocks), model.fuse, model.cut, model.common, model.imprint (blue face
  with a green outline pressed on it), model.shell (block cut open, thin walls), model.thicken,
  model.position (block with orange move and turn arrows), model.split_plane,
  model.mirror_body, model.pattern_row, model.pattern_ring.
- Modify 3D: mod3d.modify (block with one face lit orange and an arrow pulling it),
  mod3d.offset_face, mod3d.turn_face, mod3d.cut (scissors + face), mod3d.copy (two faces),
  mod3d.paste (face onto a clipboard), mod3d.align (two blocks, faces flush, orange line),
  mod3d.radius (cylinder with R arrow), mod3d.remove_face, mod3d.replace_face.
- Engineering: eng.blend (block with one edge rounded, the rounding orange), eng.chamfer
  (edge cut flat, orange), eng.taper (block with leaning side, angle mark).
- Structure: struct.copy, struct.share (two blocks joined by a link), struct.unshare (link
  broken, red), struct.mirror, struct.position, struct.selective, struct.version (block with
  a small clock or stacked states), struct.inseparable (two blocks in a closed lock ring),
  struct.stock_finish (grey raw block, blue part inside), wp.copy, wp.share, wp.unshare,
  wp.last (plane with a back arrow), wp.position, wp.image_add (plane with a picture, spark),
  wp.image_position, wp.image_remove, conf.new, conf.act, conf.modify, conf.delete,
  conf.hold (pin), conf.explode (blocks flying apart, orange arrows), cs.new (three axes,
  spark), cs.position, cs.rename.
- View: view.full_screen, view.fit, view.last, view.flip, view.pan (hand), view.rotate,
  view.zoom (lens), view.window (lens with dashed rectangle), view.by (plane seen straight),
  view.dir (cube with one face lit), view.camera, view.center_mode, view.set_center,
  win.new, win.delete, win.clipboard, win.switch, win.toolbars (pin on a bar),
  view.enhanced (shaded block with edges), view.render (ball with highlight), clip.new
  (block cut by a violet plane, spark), clip.act, clip.delete, show.shaded, show.edges,
  show.hidden, show.wire, show.planes, show.sketches, show.aux, show.grid, show.snap,
  show.axes, show.sizes.
- Utilities: util.distance, util.angle, util.size, util.select, util.undo, util.redo,
  util.delete, util.hide, util.colour, util.command, util.settings; ui.less, ui.more;
  common: common.more (three dots), group.corner (tiny arrow in a box).
- Sheet metal (redraw, bolder): every sheet.* icon of 0.0.44 and the dimmed ones of its
  "direct" tab (hem, offset, add by, punch, stamp, relief, bend, fold/unfold, unfold parts,
  refold parts, feature, material, unfold 2D, multi unfold, bend animation, inquire, cost,
  table show, table update).
- Panels: panel.ok, panel.cancel, panel.help, panel.pin; list.preferred, list.not_preferred.
