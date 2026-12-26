# The check of both ribbons (0.0.99 pre 2, from 0.0.99 pre 1)

How: a temporary test pressed every button (a click through the program's own mouse path) and ran every line of every arrow menu in six states of a
project (empty, one part, two selected, open sketch, sketch on a face, sheet plate), then the refused ones again in the state they ask for. Pictures of
every tab by `shot` at 1200 and 1600 pixels. No real mouse, no Windows.

## Counts (after the mends)

| | buttons: default | buttons: direct | arrow lines: default | arrow lines: direct |
|---|---|---|---|---|
| in all (every tab) | 98 | 295 | 66 | 303 |
| working | 87 | 186 (15 of them only open a list) | 56 | 175 |
| grey until something is selected or there (good reason) | 11 | 30 | 10 | 22 |
| grey: not built (says so) | 0 | 79 | 0 | 106 |
| grey without any reason | 0 | 0 | 0 | 0 |
| dead | 0 | 0 | 0 | 0 |

The Utilities of `direct` stand on 8 tabs; counted once: 211 buttons (72 not built), 240 arrow lines (85 not built).

Commands of the program: 141 command words. Without any ribbon button, arrow line or panel behind one: 13.

## Mended

1. **Text** (Spline > Text, both sets) opened "Part from a mesh": two tools had the key U+E0C9. Text has U+E0CB.
2. **Part from a mesh > Of a file** opened "Point to point": its file list shared U+E0CA with that tool. Point to point has U+E0CC.
3. Set `direct`, grey although the tool is built (`ribbon_direct*.rs`): Command line, Colour, Measure size (Volume, Mass), Arc, Three points, Tangent,
   Chain of lines, Line at an angle, the level and upright helper lines (two lines became one), Move a face, Offset a face, Remove faces, Copies in a
   row / in a ring, Structure Colour, Feature Hole (Drilled, Countersunk, Counterbored), Picture to a file. Modify (the big button) stays grey; its
   tip now says where the face tools are.

A `direct.lua` that was changed by hand keeps its old rows: `ribbon reset direct`.

## Left (not small, or not the ribbon's)

1. **Set direct does not fit a window of 1200 (the starting width).** Modeling needs 1593 pixels, Structure 1452, View 1291, Sheet Metal 1212. There
   is no scrolling: Modify 3D, Engineering (Blend, Chamfer), Utilities and UI of Modeling, the end of Structure and of View cannot be clicked.
   Proposal: groups that do not fit fold into one button that opens their list. Until then: a larger window, or `ribbon less on` (not measured).
2. A tip is one line and is cut at the window's edge: 74 buttons at 1200, 19 at 1600 (counted over both sets). Proposal: wrap it.
3. Arrow lines that are grey for want of a selection have no hover text; the reason comes on click. (Not built lines say so in their label.)
4. The Angle tool says "measure edgefaces: click an edge ..." (should be "measure angle"); `measure edgefaces` without a part is refused as
   "measure angle: ..." (`measure.rs`).
5. `measure size` of a cylinder of diameter 8 says 8 x 7.99 x 10; `measure box` says 8 x 8 x 10 (the button uses `measure box`).

## Commands without a button (proposals; nothing was added)

| Command | Reached today | Proposed place |
|---|---|---|
| select, activate row | click in tree or view | none needed |
| rename | right click a row > Rename | direct: make Structure > More > Rename live; default: Structure > Rows |
| move row to assembly | drag in the tree, right click | direct: the grey line "Move to another assembly" |
| eye sketches | the tree | View > Show > Sketches (grey button there) |
| edit sketch | right click in the tree | none needed |
| measure face | rest the mouse on a face | Distances panel, a mode "What is this" |
| measure edge | typed only | the same mode |
| measure radius at (vase) | typed only | panel Vase more |
| measure size | typed only | none needed (Box does it, exactly) |
| about | version at the right of the tabs | View > Tell |
| prove | typed only | default: Print > Check; direct: Analysis > Inspect |
| stepall | typed only | arrow of Save STEP, "All as STEP" beside "All as STL" |

### In one set only

| Missing in | What | Proposed place |
|---|---|---|
| direct | Mark | Modeling > Draw, arrow of Helper point |
| direct | Save .cdg, All as STL | File > arrow of Save as |
| direct | Z is up, As placed | File > Export |
| direct | Sheet "By numbers" (tray numbers, level, corner gap) | Sheet Metal > Attach |
| direct | Gear more (pair), Vase more | Applications > Gears, Vases |
| direct | Edges by place | Modeling > Engineering, arrow of Blend |
| direct | Open STEP with a name | File > arrow of Open STEP |
| direct | Thread tag form (any diameter) | Fasteners > Holes |
| default | Delete, Hide, Show, Instance, Copy (rows) | right click has them; Structure > Rows |
| default | Seams, Mesh lines, Full Screen, Less, Fold | View > Look (fold also stands at the right of the tabs) |

## Not checked

A real mouse and Windows (hover, system file windows, screen scaling); a click on a line inside an open list (the lines were run by the program's own
call); the OK of every panel (a panel that opens counts as working); the light theme; add-ons switched off; widths other than 1200 and 1600.

# The buttons, one by one

"works" for a panel: it opens. "needs X": the button is not grey and says in the status line what is missing.

## Set `default`


### File

| Group | Button | Starts | State | Arrow menu |
|---|---|---|---|---|
| File | New project | `file.new` | works |  |
| Project | Open | `file.open` | works; needs files in projects/examples |  |
| Project | Save as | `file.save_as` | works | Save as: `file.save_as`; Full file (.cdg): `file.save_full` |
| Part | Save part | `file.save_part` | works; needs an active part |  |
| Part | Insert | `file.insert_part` | works; needs files in parts |  |
| File | Open STEP | `file.open_step` | works; needs files in import-step | Open STEP: `file.open_step` (needs files in import-step); With a name, one part or tree: `tool.step`; Mesh for reference (STL): `tool.mesh`; Part from a closed mesh (STL): `tool.recognise` |
| File | Save STEP | `file.save_step` | works; needs a part | Save STEP: `file.save_step` (needs a part); Save STL: `file.save_stl` (needs a part); All as STL: `file.save_stl_all` (needs a part); Save part: `file.save_part` (needs an active part) |
| File | Save STL | `file.save_stl` | works; needs a part |  |
| File | Save picture | `file.save_picture` | works |  |
| Look | Theme | `look.theme` | works |  |
| Look | Settings | `look.settings` | works |  |

### Sketch

| Group | Button | Starts | State | Arrow menu |
|---|---|---|---|---|
| Sketch | XY | `sketch.xy` | works |  |
| Sketch | XZ | `sketch.xz` | works |  |
| Sketch | YZ | `sketch.yz` | works |  |
| Sketch | New | `sketch.new` | works | New sketch: `sketch.new`; On a plane by numbers: `tool.plane` |
| Plane | To XY | `plane.xy` | works; needs a sketch |  |
| Plane | To YZ | `plane.yz` | works; needs a sketch |  |
| Plane | To XZ | `plane.xz` | works; needs a sketch |  |
| Draw | Select | `sketch.select` | works |  |
| Draw | Line | `sketch.line` | works |  |
| Draw | Rectangle | `sketch.rect` | works |  |
| Draw | Circle | `sketch.circle` | works |  |
| Draw | Polygon | `sketch.polygon` | works |  |
| Draw | Spline | `sketch.spline` | works | Spline through points: `sketch.spline`; Ellipse, parabola, conic: `tool.curves`; Offset, outline of a stroke: `tool.offset`; Text: `tool.text` |
| Helper lines | Parallel | `helper.parallel` | works | Parallel to a line: `helper.parallel`; Level, upright, centre lines: `tool.helper` |
| Helper lines | Square | `helper.square` | works |  |
| Helper lines | At angle | `helper.angle` | works |  |
| Helper lines | Auxiliary | `sketch.auxiliary` | works |  |
| Helper lines | Mark | `sketch.mark` | works |  |
| Aids | Grid | `aids.grid` | works |  |
| Aids | Snap | `aids.snap` | works |  |
| Make | Extrude | `sketch.extrude` | works; needs open sketch | Extrude: `model.extrude` (grey until open sketch or part); Extrude with a draft of 5 deg: `extrude angle 5` (needs open sketch); Extrude twisted by 30 deg: `extrude twist 30` (needs open sketch); Revolve: `model.revolve` (grey until open sketch or part); Loft through sketches: `tool.loft`; Sweep along a path: `tool.sweep` |
| Make | Revolve | `sketch.revolve` | works; needs open sketch |  |
| View | Look at | `sketch.look_at` | works |  |
| View | Section | `sketch.section` | works |  |
| Edit | Undo | `edit.undo` | works |  |
| Edit | Clear | `macro clear-sketch` | works |  |

### Model

| Group | Button | Starts | State | Arrow menu |
|---|---|---|---|---|
| Sketch | New | `sketch.new` | works | New sketch: `sketch.new`; On a plane by numbers: `tool.plane` |
| Model | Extrude | `model.extrude` | works; grey until open sketch or part | Extrude: `model.extrude` (grey until open sketch or part); Extrude with a draft of 5 deg: `extrude angle 5` (needs open sketch); Extrude twisted by 30 deg: `extrude twist 30` (needs open sketch); Revolve: `model.revolve` (grey until open sketch or part); Loft through sketches: `tool.loft`; Sweep along a path: `tool.sweep` |
| Model | Revolve | `model.revolve` | works; grey until open sketch or part |  |
| Model | Chamfer | `model.chamfer` | works; grey until a part | On edges: `model.chamfer` (grey until a part); By faces or a point: `tool.edges`; Cone cut: `model.conecut` (grey until open sketch or part) |
| Model | Fillet | `model.fillet` | works; grey until a part | On edges: `model.fillet` (grey until a part); By faces or a point: `tool.edges`; Shell: make hollow: `tool.shell`; Rod, tube, hole by points: `tool.along` |
| Model | Hole | `model.hole` | works; needs a part |  |
| Combine | Fuse | `combine.fuse` | works; grey until two parts selected | All ways, take back: `tool.combine`; Fuse: `combine.fuse` (grey until two parts selected); Cut: `combine.cut` (grey until two parts selected); Common: `combine.common` (grey until two parts selected) |
| Combine | Cut | `combine.cut` | works; grey until two parts selected |  |
| Combine | Common | `combine.common` | works; grey until two parts selected |  |
| Combine | Mirror | `combine.mirror` | works | Mirror: `combine.mirror`; Mirror copy: `macro mirror-copy` |
| Part | Material | `model.material` | works |  |
| Model | Move | `model.move` | works |  |
| Inspect | Measure | `tool.measure` | works | Measure: `tool.measure`; Distances, box, compare: `tool.distance` |
| Inspect | Measure | `inspect.measure` | works |  |
| Inspect | Angle | `inspect.angle` | works |  |
| Inspect | Section | `view.section` | works |  |
| Edit | Undo | `edit.undo` | works |  |

### Sheet

| Group | Button | Starts | State | Arrow menu |
|---|---|---|---|---|
| Model | Sheet | `sheet.sheet` | works; needs open sketch |  |
| Model | From block | `sheet.box` | works |  |
| Sheet | Flange L | `sheet.flange` | works; needs a flat plate |  |
| Sheet | Flange Z | `sheet.flange_z` | works; needs a flat plate |  |
| Sheet | Flat | `sheet.flat` | works; needs a bent sheet, tray or flanged plate |  |
| Sheet | Unfold view | `sheet.unfold_view` | works; needs a part with bends |  |
| Sheet | Bend Anim | `sheet.bend_anim` | works; needs a part with bends |  |
| Sheet | By numbers | `tool.sheet` | works |  |
| Part | Material | `sheet.material` | works |  |
| Edit | Undo | `edit.undo` | works |  |

### Structure

| Group | Button | Starts | State | Arrow menu |
|---|---|---|---|---|
| New | Part | `new.part` | works |  |
| New | Assembly | `macro new-assembly` | works |  |
| New | Standard | `fasteners.panel` | works | Standard part: `fasteners.panel`; Thread tag: `tool.thread` |
| New | Bearings | `bearings.panel` | works |  |
| New | Profiles | `profiles.panel` | works | Profile: `profiles.panel`; Cut list, norms, on / off: `tool.profiles` |
| New | Vase | `vase.panel` | works | Vase: `vase.panel`; Radius, from a sketch, list: `tool.vase` |
| New | Gear | `gears.panel` | works | Gear: `gears.panel`; Tooth shape, pair, list: `tool.gears` |
| New | Pins | `pins.panel` | works |  |
| Model | Move | `model.move` | works |  |
| Repeat | Array | `rows.array` | works; needs a part |  |
| Repeat | Copy | `tool.copy` | works |  |
| Repeat | Negative | `combine.negative` | works; grey until a row selected |  |
| Repeat | End negative | `combine.negative_off` | works; grey until a row selected |  |
| Ties | Fix | `ties.fix` | works; grey until a row selected; needs a mark on another part |  |
| Ties | Join | `ties.join` | works; grey until a row selected; needs marks on two parts |  |
| Rows | Place | `tool.place` | works |  |
| Rows | Properties | `tool.properties` | works |  |
| Rows | Replace | `tool.replace` | works |  |

### Print

| Group | Button | Starts | State | Arrow menu |
|---|---|---|---|---|
| Check | Z is up | `print.up` | works |  |
| Check | Lean | `vase.lean` | works |  |
| Check | Lean deg | `vase.measure_lean` | works; needs a part |  |
| STL | Save STL | `file.save_stl` | works; needs a part |  |
| STL | All as STL | `file.save_stl_all` | works; needs a part |  |
| STL | As placed | `print.as_placed` | works |  |

### View

| Group | Button | Starts | State | Arrow menu |
|---|---|---|---|---|
| Look | At sketch | `view.at_sketch` | works |  |
| Look | Corner | `view.corner` | works |  |
| Look | Fit | `view.fit` | works | Fit: `view.fit`; At sketch: `view.at_sketch`; Corner: `view.corner`; Front: `view front`; Back: `view back`; Left: `view left`; Right: `view right`; Top: `view top`; Bottom: `view bottom`; Last: `view last` (needs an earlier view change); Flip: `view flip` |
| Look | Section | `view.section` | works |  |
| Detail | Holes | `detail.holes` | works |  |
| Detail | Sinks | `detail.sinks` | works |  |
| Detail | Chamfers | `detail.chamfers` | works |  |
| Tell | Lists | `tool.lists` | works |  |
| Tell | Program | `tool.program` | works |  |
| Tell | Commands | `sys.command_line` | works |  |

## Set `direct`


### File

| Group | Button | Starts | State | Arrow menu |
|---|---|---|---|---|
| Project | New project | `file.new` | works |  |
| Project | Open | `file.open` | works; needs files in projects/examples |  |
| Project | Open STEP | `file.open_step` | works; needs files in import-step | Open STEP: `file.open_step` (needs files in import-step); Mesh for reference (STL): `tool.mesh`; Part from a closed mesh (STL): `tool.recognise` |
| Project | Save as | `file.save_as` | works | Save as: `file.save_as`; Save part: `file.save_part` (needs an active part); Save STEP: `file.save_step` (needs a part); Save STL: `file.save_stl` (needs a part) |
| Part | Save part | `file.save_part` | works; needs an active part |  |
| Part | Insert | `file.insert_part` | works; needs files in parts |  |
| Export | Save STEP | `file.save_step` | works; needs a part |  |
| Export | Save STL | `file.save_stl` | works; needs a part |  |
| Export | Save picture | `file.save_picture` | works |  |
| Look | Theme | `look.theme` | works |  |
| Look | Settings | `look.settings` | works |  |

### Sheet Metal (and Utilities, below)

| Group | Button | Starts | State | Arrow menu |
|---|---|---|---|---|
| Model Sheet | New by | `sheet.sheet` | works; needs open sketch | Plate from a closed outline: `sheet.plate` (needs open closed outline); Profile from an open chain: `sheet.profile length 50` (needs open chain); Tray 200 x 120: `sheet.tray width 200 depth 120`; Box from a block: `sheet.box` |
| Model Sheet | Lip | `sheet.flange` | works; needs a flat plate | Lip L (plain wall): `sheet.flange` (needs a flat plate); Lip Z (with a rim): `sheet.flange_z` (needs a flat plate); Lip inward: NOT BUILT |
| Model Sheet | Hem | `(list)` | NOT BUILT (tip says so) |  |
| Model Sheet | Offset | `(list)` | NOT BUILT (tip says so) |  |
| Model Sheet | Add by | `(list)` | NOT BUILT (tip says so) |  |
| Model Sheet | Punch | `(list)` | NOT BUILT (tip says so) |  |
| Model Sheet | Stamp | `(list)` | NOT BUILT (tip says so) |  |
| Model Sheet | Relief | `(list)` | NOT BUILT (tip says so) |  |
| Modify Sheet | Bend | `(list)` | NOT BUILT (tip says so) |  |
| Modify Sheet | Fold/Unfold | `sheet.flat` | works; needs a bent sheet, tray or flanged plate |  |
| Modify Sheet | Unfold Parts | `(list)` | NOT BUILT (tip says so) |  |
| Modify Sheet | Refold Parts | `(list)` | NOT BUILT (tip says so) |  |
| Modify Sheet | Lip | `sheet.flange_z` | works; needs a flat plate |  |
| Modify Sheet | Feature | `(list)` | NOT BUILT (tip says so) |  |
| Modify Sheet | Clashes | `sheet.clashes` | works; needs a flanged sheet |  |
| Modify Sheet | Level walls | `(list)` | NOT BUILT (tip says so) |  |
| Modify Sheet | Remove flange | `(list)` | NOT BUILT (tip says so) |  |
| Attach | Material | `sheet.material` | works |  |
| Attach | Bend | `(list)` | NOT BUILT (tip says so) |  |
| Post Process | Unfold 2D | `sheet.flat` | works; needs a bent sheet, tray or flanged plate |  |
| Post Process | Bend Anim | `sheet.bend_anim` | works; needs a part with bends | Unfold and fold: `sheet.bend_anim` (needs a part with bends); Unfold view: `sheet.unfold_view` (needs a part with bends) |
| Post Process | Unfold view | `sheet.unfold_view` | works; needs a part with bends |  |
| Post Process | Cost Estim | `(list)` | NOT BUILT (tip says so) |  |
| Post Process | Multi Unfold | `(list)` | NOT BUILT (tip says so) |  |
| Post Process | Inquire | `sheet.clashes` | works; needs a flanged sheet | Clashes 0.5 mm: `sheet.clashes` (needs a flanged sheet); Clashes 2 mm: `sheet.clashes distance 2` (needs a flanged sheet); Measure: `inspect.measure` |
| TDB Browser | Show | `look.settings` | works |  |
| TDB Browser | Update | `(list)` | NOT BUILT (tip says so) |  |

### Fasteners (and Utilities, below)

| Group | Button | Starts | State | Arrow menu |
|---|---|---|---|---|
| Insert | Standard Part | `fasteners.panel` | works |  |
| Insert | Bolt | `fasteners.bolt` | works | Hexagon bolt: `fasteners.bolt`; Countersunk screw: `fasteners.countersunk`; Cap screw: `fasteners.capscrew`; Other sizes: the panel: `fasteners.panel` |
| Insert | Nut | `fasteners.nut` | works |  |
| Insert | Washer | `fasteners.washer` | works | Plain washer: `fasteners.washer`; Thick washer: `fasteners.washer thick` |
| Insert | Stud | `fasteners.stud` | works | Weld stud PD: `fasteners.stud`; Weld stud PT: `fasteners.stud pt` |
| Holes | Bolt holes | `detail.holes` | works |  |
| Holes | Sinks | `detail.sinks` | works |  |
| Holes | Chamfers | `detail.chamfers` | works |  |
| Holes | Thread tag | `fasteners.tag` | works; grey until a cylinder or hole clicked |  |
| Holes | Remove tag | `fasteners.untag` | works; grey until a cylinder or hole clicked |  |
| Tables | Sizes | `table fasteners open` | works |  |
| Tables | Threads | `table threads open` | works |  |

### Modeling (and Utilities, below)

| Group | Button | Starts | State | Arrow menu |
|---|---|---|---|---|
| New | XY | `sketch.xy` | works |  |
| New | XZ | `sketch.xz` | works |  |
| New | YZ | `sketch.yz` | works |  |
| New | Part | `new.part` | works |  |
| New | Assembly | `macro new-assembly` | works |  |
| Draw | Line/Arc | `sketch.line` | works | Line: `sketch.line`; Chain of lines: `sketch.line`; Arc (tabs at the right): `sketch.line`; Line at an angle: `sketch.line` |
| Draw | Rectangle | `sketch.rect` | works | Two corners: `sketch.rect`; Centre and corner: `sketch.rect`; Turned (3 points): NOT BUILT |
| Draw | Circle | `sketch.circle` | works | Centre and radius: `sketch.circle`; Two points (diameter): `sketch.circle`; Three points: `sketch.circle`; Touching two lines: NOT BUILT |
| Draw | Arc | `sketch.line` | works | Centre, start, end: NOT BUILT; Three points: `sketch.line`; Tangent: `sketch.line` |
| Draw | Spline | `sketch.spline` | works | Through points: `sketch.spline`; Ellipse, parabola, conic: `tool.curves`; Text: `tool.text`; By control points: NOT BUILT |
| Draw | Project | `(list)` | NOT BUILT (tip says so) | Edges of a body: NOT BUILT; Outline of a face: NOT BUILT; Outline of a body: NOT BUILT |
| Draw | Fillet | `(list)` | NOT BUILT (tip says so) | Round a corner: NOT BUILT; Cut a corner straight: NOT BUILT |
| Draw | Equidistance | `tool.offset` | works |  |
| Draw | Overdraw | `(list)` | NOT BUILT (tip says so) |  |
| Draw | Helper line | `helper.parallel` | works | Level, upright, centre lines: `tool.helper`; At an angle: `helper.angle`; Parallel: `helper.parallel`; Square to: `helper.square`; Bisector: NOT BUILT |
| Draw | Helper circle | `(list)` | NOT BUILT (tip says so) | Centre and radius: NOT BUILT; Same centre: NOT BUILT; Three points: NOT BUILT |
| Draw | Helper point | `(list)` | NOT BUILT (tip says so) | Point: NOT BUILT; Middle of a line: NOT BUILT; Centre of a circle: NOT BUILT |
| Modify 2D | Move/Stretch | `(list)` | NOT BUILT (tip says so) |  |
| Modify 2D | Radius | `(list)` | NOT BUILT (tip says so) |  |
| Modify 2D | Trim | `(list)` | NOT BUILT (tip says so) | Trim at crossings: NOT BUILT; Extend: NOT BUILT; Split: NOT BUILT; Make a corner: NOT BUILT |
| Modify 2D | More | `(list)` | opens list | Turn: NOT BUILT; Mirror: NOT BUILT; Scale: NOT BUILT; Copy in a row: NOT BUILT; Copy in a ring: NOT BUILT; Delete lines: NOT BUILT; Real / auxiliary: `sketch.auxiliary`; Clear the sketch: `macro clear-sketch` |
| Model | Pull | `model.extrude` | works; grey until open sketch or part | Straight (extrude): `model.extrude` (grey until open sketch or part); Turned (revolve): `model.revolve` (grey until open sketch or part); Through sketches (loft): `tool.loft`; Along a path (sweep): `tool.sweep`; With a draft of 5 deg: `extrude angle 5` (needs open sketch); Twisted by 30 deg: `extrude twist 30` (needs open sketch); Add / cut / new body: NOT BUILT; Chosen regions: NOT BUILT |
| Model | Remove | `extrude cut` | works; needs open sketch on a face | Through everything: NOT BUILT; To a depth: `extrude cut` (needs open sketch on a face); Hole ...: `model.hole` (needs a part); Rod, tube, hole by points: `tool.along`; Hole 6 mm, 20 deep: `hole diameter 6 to 20` (needs a part) |
| Model | Boolean | `combine.fuse` | works; grey until two parts selected | Fuse: `combine.fuse` (grey until two parts selected); Cut: `combine.cut` (grey until two parts selected); Common: `combine.common` (grey until two parts selected) |
| Model | Imprint | `(list)` | NOT BUILT (tip says so) | Sketch onto a face: NOT BUILT; Split a face: NOT BUILT |
| Model | Shell | `tool.shell` | works | Shell: `tool.shell`; Thicken: NOT BUILT |
| Model | Position | `model.move` | works | Move: `model.move`; Turn 90 deg about Z: `turn angle 90` (needs rows selected); Lay on XY: `plane.xy` (needs a sketch); Lay on YZ: `plane.yz` (needs a sketch); Lay on XZ: `plane.xz` (needs a sketch); Place by faces: NOT BUILT |
| Model | More | `(list)` | opens list | Cut by a plane: NOT BUILT; Mirror a body: `combine.mirror`; Mirror copy: `macro mirror-copy`; Copies in a row, a ring: `rows.array` (needs a part); Negative body: `combine.negative` (grey until a row selected); End negative: `combine.negative_off` (grey until a row selected); Scale: NOT BUILT |
| Modify 3D | Modify | `(list)` | NOT BUILT (tip says so) | Move a face: `sketch.select`; Offset a face: `sketch.select`; Turn a face: NOT BUILT |
| Modify 3D | Cut | `(list)` | NOT BUILT (tip says so) |  |
| Modify 3D | Copy | `(list)` | NOT BUILT (tip says so) |  |
| Modify 3D | Paste | `(list)` | NOT BUILT (tip says so) |  |
| Modify 3D | Align | `(list)` | NOT BUILT (tip says so) |  |
| Modify 3D | Radius | `(list)` | NOT BUILT (tip says so) | Radius of a cylinder: NOT BUILT; Radius of a rounding: NOT BUILT |
| Modify 3D | More | `(list)` | opens list | Remove faces: `edit.delete` (grey until a row or face clicked); Replace a face: NOT BUILT; Stretch: NOT BUILT |
| Engineering | Blend | `model.fillet` | works; grey until a part | One radius: `model.fillet` (grey until a part); Changing radius: NOT BUILT; Between two faces: NOT BUILT |
| Engineering | Chamfer | `model.chamfer` | works; grey until a part | On edges: `model.chamfer` (grey until a part); Cone cut: `model.conecut` (grey until open sketch or part) |
| Engineering | Taper | `extrude angle 5` | works; needs open sketch |  |
| UI | Less | `ribbon.less` | works |  |
| corner | Polygon | `sketch.polygon` | works |  |
| corner | Slot | `(list)` | NOT BUILT (tip says so) |  |
| corner | New sketch | `sketch.new` | works |  |
| corner | Point | `(list)` | NOT BUILT (tip says so) |  |

### Structure (and Utilities, below)

| Group | Button | Starts | State | Arrow menu |
|---|---|---|---|---|
| Part & Assembly | New Part | `new.part` | works |  |
| Part & Assembly | New Assembly | `macro new-assembly` | works |  |
| Part & Assembly | Copy | `rows.copy` | works; grey until a row selected | Copy: `rows.copy` (grey until a row selected); Copy as instance: `rows.instance` (grey until a row selected); Array: `rows.array` (needs a part); Copy assembly (instances): `copy parts instances` (needs an assembly selected); Copy assembly (own parts): `copy parts copies` (needs an assembly selected); Copies in a row: `rows.array` (needs a part); Copies in a ring: `rows.array` (needs a part) |
| Part & Assembly | Share | `(list)` | NOT BUILT (tip says so) |  |
| Part & Assembly | Unshare | `own` | works; needs an instance selected |  |
| Part & Assembly | Mirror | `combine.mirror` | works |  |
| Part & Assembly | Position | `model.move` | works | Move: `model.move`; Turn 90 deg about Z: `turn angle 90` (needs rows selected); Lay on XY: `plane.xy` (needs a sketch); Lay on YZ: `plane.yz` (needs a sketch); Lay on XZ: `plane.xz` (needs a sketch); Place by faces: NOT BUILT |
| Part & Assembly | More | `(list)` | opens list | Rename: NOT BUILT; Delete: `edit.delete` (grey until a row or face clicked); Hide: `rows.hide` (grey until a row selected); Show: `rows.show` (grey until a row selected); Colour: `tool.properties`; Material: `model.material`; Move to another assembly: NOT BUILT; Combine: NOT BUILT; Copy in modes: `tool.copy`; Place by numbers: `tool.place`; Properties: `tool.properties`; Replace: `tool.replace`; Combine in modes: `tool.combine`; Lists: `tool.lists`; Program: `tool.program`; Fix on a mark: `ties.fix` (grey until a row selected); Join by marks: `ties.join` (grey until a row selected) |
| Part & Assembly | Selective | `(list)` | NOT BUILT (tip says so) | Selective instance: NOT BUILT; Back to a plain instance: NOT BUILT |
| Part & Assembly | Version | `(list)` | NOT BUILT (tip says so) | Keep this state: NOT BUILT; Go back to a state: NOT BUILT |
| Part & Assembly | Inseparable | `(list)` | NOT BUILT (tip says so) | On: NOT BUILT; Off: NOT BUILT |
| Part & Assembly | Stock/Finish | `(list)` | NOT BUILT (tip says so) |  |
| Sketch | XY | `sketch.xy` | works | XY at the origin: `sketch.xy`; XZ at the origin: `sketch.xz`; YZ at the origin: `sketch.yz`; On a face, through an axis: `sketch.new`; By numbers, a direction: `tool.plane`; Parallel at a distance: NOT BUILT; Through 3 points: NOT BUILT |
| Sketch | XZ | `sketch.xz` | works |  |
| Sketch | YZ | `sketch.yz` | works |  |
| Sketch | Position | `(list)` | opens list | To XY: `plane.xy` (needs a sketch); To YZ: `plane.yz` (needs a sketch); To XZ: `plane.xz` (needs a sketch); Move: `model.move`; Onto a face: NOT BUILT |
| Sketch | More | `(list)` | opens list | Rename: NOT BUILT; Delete: `edit.delete` (grey until a row or face clicked); Hide: `rows.hide` (grey until a row selected); Show: `rows.show` (grey until a row selected) |
| Sketch | Add Image | `(list)` | NOT BUILT (tip says so) |  |
| Sketch | Position Image | `(list)` | NOT BUILT (tip says so) |  |
| Sketch | Remove Image | `(list)` | NOT BUILT (tip says so) |  |
| Configurations | New | `(list)` | NOT BUILT (tip says so) |  |
| Configurations | Act/Deact | `(list)` | NOT BUILT (tip says so) | Activate: NOT BUILT; Deactivate: NOT BUILT |
| Configurations | Modify | `(list)` | NOT BUILT (tip says so) |  |
| Configurations | Delete | `(list)` | NOT BUILT (tip says so) |  |
| Configurations | Hold | `(list)` | NOT BUILT (tip says so) |  |
| Configurations | Explode | `(list)` | NOT BUILT (tip says so) |  |
| Configurations | More | `(list)` | opens list | Rename: NOT BUILT; Copy: NOT BUILT |
| Coordinate System | New | `(list)` | NOT BUILT (tip says so) |  |
| Coordinate System | Position | `(list)` | NOT BUILT (tip says so) |  |
| Coordinate System | Rename | `(list)` | NOT BUILT (tip says so) |  |
| Coordinate System | More | `(list)` | opens list | Delete: NOT BUILT; Hide / show: NOT BUILT |

### Feature (and Utilities, below)

| Group | Button | Starts | State | Arrow menu |
|---|---|---|---|---|
| Make | Extrude | `model.extrude` | works; grey until open sketch or part | Extrude: `model.extrude` (grey until open sketch or part); Draft 5 deg: `extrude angle 5` (needs open sketch); Twist 30 deg: `extrude twist 30` (needs open sketch) |
| Make | Revolve | `model.revolve` | works; grey until open sketch or part |  |
| Edges | Chamfer | `model.chamfer` | works; grey until a part |  |
| Edges | Blend | `model.fillet` | works; grey until a part |  |
| Edges | Taper | `(list)` | NOT BUILT (tip says so) |  |
| More | Shell | `tool.shell` | works |  |
| More | Point to point | `tool.along` | works |  |
| More | Pattern | `rows.array` | works; needs a part |  |
| More | Hole | `model.hole` | works; needs a part | Drilled: `model.hole` (needs a part); Countersunk: `model.hole` (needs a part); Counterbored: `model.hole` (needs a part) |

### 3D Geometry (and Utilities, below)

| Group | Button | Starts | State | Arrow menu |
|---|---|---|---|---|
| Sketch | New | `sketch.new` | works |  |
| Sketch | XY | `sketch.xy` | works |  |
| Sketch | XZ | `sketch.xz` | works |  |
| Sketch | YZ | `sketch.yz` | works |  |
| Sketch | Look at | `sketch.look_at` | works |  |
| Sketch | Section | `sketch.section` | works |  |
| Plane | To XY | `plane.xy` | works; needs a sketch |  |
| Plane | To YZ | `plane.yz` | works; needs a sketch |  |
| Plane | To XZ | `plane.xz` | works; needs a sketch |  |
| Combine | Fuse | `combine.fuse` | works; grey until two parts selected |  |
| Combine | Cut | `combine.cut` | works; grey until two parts selected |  |
| Combine | Common | `combine.common` | works; grey until two parts selected |  |

### Analysis (and Utilities, below)

| Group | Button | Starts | State | Arrow menu |
|---|---|---|---|---|
| Inspect | Measure | `inspect.measure` | works | An edge to a face: `inspect.measure`; Parts, faces, points, box: `tool.distance` |
| Inspect | Angle | `inspect.angle` | works |  |
| Inspect | Section | `view.section` | works |  |
| Detail | Holes | `detail.holes` | works |  |
| Detail | Sinks | `detail.sinks` | works |  |
| Detail | Chamfers | `detail.chamfers` | works |  |

### View

| Group | Button | Starts | State | Arrow menu |
|---|---|---|---|---|
| Screen | Full Screen | `view.full` | works |  |
| Viewing | Fit | `view.fit` | works |  |
| Viewing | Last | `view last` | works; needs an earlier view change |  |
| Viewing | Flip | `view flip` | works |  |
| Viewing | Pan | `(list)` | NOT BUILT (tip says so) |  |
| Viewing | Rotate | `(list)` | NOT BUILT (tip says so) |  |
| Viewing | Zoom | `(list)` | NOT BUILT (tip says so) |  |
| Viewing | Window | `(list)` | NOT BUILT (tip says so) |  |
| Viewing | View by | `(list)` | opens list | At a face: NOT BUILT; At the sketch: `view.at_sketch`; By two points: NOT BUILT |
| Viewing | View Dir | `(list)` | opens list | Front: `view front`; Back: `view back`; Left: `view left`; Right: `view right`; Top: `view top`; Bottom: `view bottom`; Corner: `view.corner` |
| Viewing | Edit Camera | `(list)` | NOT BUILT (tip says so) |  |
| Viewing | Center Mode | `(list)` | NOT BUILT (tip says so) |  |
| Viewing | Set Center | `(list)` | NOT BUILT (tip says so) | At a point: NOT BUILT; At the selection: NOT BUILT; At the origin: NOT BUILT |
| Viewing | More | `(list)` | opens list | Perspective on/off: NOT BUILT; Keep a named view: NOT BUILT; Go to a named view: NOT BUILT |
| Window | New | `(list)` | NOT BUILT (tip says so) | A second view: NOT BUILT |
| Window | Delete | `(list)` | NOT BUILT (tip says so) |  |
| Window | Clipboard | `(list)` | NOT BUILT (tip says so) | Picture to the clipboard: NOT BUILT; Picture to a file: `file.save_picture` |
| Window | More | `(list)` | opens list | Theme: `look.theme`; Settings: `look.settings` |
| Window | Switch Windows | `(list)` | NOT BUILT (tip says so) | Next window: NOT BUILT |
| Window | Toolbars | `(list)` | opens list | Tree on / off: `view tree switch`; Ribbon folded on / off: `ribbon.fold`; Command line: `sys.command_line`; Panels: NOT BUILT; Status lines: NOT BUILT |
| Realism | Enhanced | `view.enhanced` | works |  |
| Realism | Render | `(list)` | NOT BUILT (tip says so) |  |
| Clipping | New | `view.section` | works | By the sketch plane: `view.section`; By a face: NOT BUILT; By three points: NOT BUILT |
| Clipping | Act/Deact | `view.section` | works | Section on / off: `view.section` |
| Clipping | Delete | `(list)` | NOT BUILT (tip says so) |  |
| Clipping | More | `(list)` | opens list | Several sections: NOT BUILT; Move the section: NOT BUILT |
| Show | Shaded | `(list)` | NOT BUILT (tip says so) |  |
| Show | Edges | `(list)` | NOT BUILT (tip says so) |  |
| Show | Seams | `view.seams` | works |  |
| Show | Mesh | `view.mesh_lines` | works |  |
| Show | Hidden edges | `(list)` | NOT BUILT (tip says so) |  |
| Show | Wire | `(list)` | NOT BUILT (tip says so) |  |
| Show | Workplanes | `(list)` | NOT BUILT (tip says so) |  |
| Show | Sketches | `(list)` | NOT BUILT (tip says so) |  |
| Show | Auxiliary lines | `(list)` | NOT BUILT (tip says so) |  |
| Show | Grid | `aids.grid` | works |  |
| Show | Snap | `aids.snap` | works |  |
| Show | Section | `view.section` | works |  |
| Show | Axes | `(list)` | NOT BUILT (tip says so) |  |
| Show | Sizes | `(list)` | NOT BUILT (tip says so) |  |

### Applications (and Utilities, below)

| Group | Button | Starts | State | Arrow menu |
|---|---|---|---|---|
| Add-ons | Add-ons | `look.settings` | works |  |
| Bearings | Bearings | `bearings.panel` | works | Ball bearing, open: `bearings.ball suffix open`; Ball bearing, 2Z: `bearings.ball suffix 2Z`; Ball bearing, 2RS: `bearings.ball suffix 2RS`; Other sizes: the panel: `bearings.panel` |
| Bearings | Sizes | `(list)` | opens list | Series 60: `table bearings60 open`; Series 62: `table bearings62 open`; Series 63: `table bearings63 open` |
| Profiles | Profiles | `profiles.panel` | works |  |
| Profiles | Cut list | `table cutlist open` | works |  |
| Vases | Vase | `vase.panel` | works |  |
| Vases | Lean colours | `view.lean on` | works |  |
| Vases | Own colours | `view.lean off` | works |  |
| Vases | Measure lean | `measure lean` | works |  |
| Gears | Gear | `gears.panel` | works |  |
| Pins | Pins | `pins.panel` | works | Pin: `pins.pin`; Dowel: `pins.dowel` |
| Pins | Sizes | `table pins open` | works |  |

### Utilities (the same at the end of: Sheet Metal, Fasteners, Modeling, Structure, Feature, 3D Geometry, Analysis, Applications)

| Group | Button | Starts | State | Arrow menu |
|---|---|---|---|---|
| Utilities | Measure distance | `inspect.measure` | works | Distance: an edge to a face: `inspect.measure`; Length of an edge: NOT BUILT; Parts, faces, points, box: `tool.distance` |
| Utilities | Measure angle | `inspect.angle` | works | An edge, two things, corners: `inspect.angle`; Edge faces of a sheet: `measure edgefaces` (needs a sheet part) |
| Utilities | Measure size | `measure box` | works; needs a part | Radius: NOT BUILT; Area: NOT BUILT; Volume: `list`; Mass: `parts` |
| Utilities | Select | `sketch.select` | works |  |
| Utilities | Undo | `edit.undo` | works |  |
| Utilities | Redo | `(list)` | NOT BUILT (tip says so) |  |
| Utilities | Delete | `edit.delete` | works; grey until a row or face clicked |  |
| Utilities | Hide | `rows.hide` | works; grey until a row selected |  |
| Utilities | Colour | `tool.properties` | works |  |
| Utilities | Fit | `view.fit` | works |  |
| Utilities | Command line | `sys.command_line` | works |  |
| Utilities | Settings | `look.settings` | works |  |
