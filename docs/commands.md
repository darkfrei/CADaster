# CADaster commands

Version 0.0.29. Every action of the mouse is a text command. The same commands are written to `project.cadaster`, can be run with `cadaster --run "cmd; cmd"` (from a script, from a file with `--open file.txt`) and are the tools of the MCP server (`cad_command`, `cad_help`).

Every example below was run with the release binary (`cadaster --run "..."` in an empty folder) and answered without `!`. A command that fails changes nothing and says why (the answer starts with `!`).

## Basics

- A project is a tree of rows: assemblies, parts, planes, sketches. Every row has a NAME. In a command a name with spaces goes in double quotes: `pick "Bolt M8x30.1"`.
- One part is ACTIVE: sketch and body commands go to it. A part is made of sketches in order: the first makes the body, later ones lie on a flat face and add to or cut from it.
- One sketch of the active part is OPEN: drawing commands go into it. Units: mm and degrees. Sketch coordinates are `x y` in the plane of the sketch.
- A new project holds an empty `Part.1`. It stays in the tree until you delete it. Drawing into a project with no part makes a sketch row.
- The name and the number of a row are two things. `Part.3` is the name `Part` and the number 3; a copy of it is `Part.3.1`. Rename changes only the name. A standard part gets a number at once: `bolt M8 30` makes `Bolt M8x30.1`. Use `list` to see the exact names.
- A typical start (run): `part Plate; rect 0 0 60 40; circle 30 20 5; extrude 10; sketch cut on 1 top; circle 10 10 3; extrude 4 cut`

Commands are grouped below. In a form, `<x>` is a value you give, `[x]` is optional, `a|b` is one of the words.

## Project and files

The project is written to `project.cadaster` next to the program after every command (one command per line). Files, the settings window and the ribbon are used with the mouse; the commands of this group work on the whole project.

| Form | What it does |
|---|---|
| `undo` | takes back the last command of the project (several times: one more step back each time); `! nothing to undo` at the start |
| `list` | the tree as text: names, kinds, volumes, sketches |
| `detail holes on\|off` | switch of the program (not a step of the project): negative bodies cut their holes or not |
| `detail sinks on\|off` | the same for countersinks and counterbores |
| `detail chamfer <mm>` | a chamfer of this width on every hole edge, 0 to 10 |

Example (run): `part A; rect 0 0 10 10; extrude 5; list; detail holes off; detail sinks off; detail chamfer 0.5; undo`

## Tree and rows

| Form | What it does |
|---|---|
| `part [name]` | a new part (it becomes active, its first sketch is open) on the current plane |
| `assembly [name]` | a new assembly; new parts go into it |
| `plane <ox oy oz> <ux uy uz> <vx vy vz> <nx ny nz> [name]` | a new plane: origin, x axis, y axis, normal; new parts are sketched on it |
| `pick <row>` | makes a part active, or chooses the assembly or plane for new parts |
| `pick root` | new parts go to the top level |
| `rename <row> <new name>` | changes the name (a number is added only when another row has that name) |
| `delete <row>` | deletes the row (instances of a deleted part go with it) |
| `hide <row>` / `show <row>` | hides or shows a row |
| `move <row> <assembly>` / `move <row> root` | puts a row into an assembly or to the top level |
| `copy <row>` | a part of its own with the same sketches; no tie to the first |
| `instance <row>` | the same part once more; it follows every change of the part |
| `place <dx> <dy> <dz> <row> [row ...]` | moves rows by a step in space |
| `turn x\|y\|z <deg> <cx> <cy> <cz> <row> [row ...]` | turns rows around an axis of space through the point `cx cy cz` |

A new copy or instance lies exactly on the original until it is placed.

Example (run): `assembly Frame; part Leg; rect 0 0 10 10; extrude 50; copy Leg; instance Leg; place 20 0 0 Leg.1; turn z 90 0 0 0 Leg.1; hide Leg; show Leg; move Leg root; move Leg Frame; pick root; pick Leg; rename Leg Post; delete Post; list`

Example (run) of `plane`: `plane 0 0 10 1 0 0 0 1 0 0 0 1 Top; part Lid; rect 0 0 20 20; extrude 3`

## Sketch

| Form | What it does |
|---|---|
| `rect <x1> <y1> <x2> <y2>` | a rectangle (closed outline) by two opposite corners |
| `poly <x1> <y1> <x2> <y2> <x3> <y3> ...` | a closed outline through these points |
| `ngon <cx> <cy> <sides> <across_flats> <turn>` | a regular polygon; `ngon 0 0 6 30 30` is a hexagon 30 across flats |
| `circle <cx> <cy> <radius>` | a circle (radius, not diameter) |
| `chain <x1> <y1> <x2> <y2> ...` | an OPEN chain of lines: the profile of a bent sheet |
| `aux <x> <y> <dx> <dy>` | a helper line through a point in a direction (not part of the body) |
| `len <line> <mm>` | sets the length of a line (lines count from 0 in drawing order) |
| `dia <circle> <mm>` | sets the diameter of a circle (circles count from 0) |
| `moveline <line> <dx> <dy>` | moves a line with its whole outline |
| `movecircle <circle> <dx> <dy>` | moves a circle |
| `clear` | empties the open sketch |
| `edit <n>` | opens sketch n of the active part (from 1): later commands change it, the body follows |
| `eye <n> on\|off` | shows or hides sketch n of the active part among the bodies |
| `sketch add on <n> top` | a new sketch on the top of what sketch n made; it will add material |
| `sketch cut on <n> top\|floor\|bottom` | a new sketch that will cut: `top` (end of an added pull), `floor` (bottom of a cut), `bottom` (under the first body) |
| `sketch add\|cut <ox oy oz> <ux uy uz> <vx vy vz> <nx ny nz>` | a new sketch on a fixed plane given by 12 numbers |
| `mark <x> <y> <name>` | a named point in the open sketch; `mark <name> off` removes it (see "Marks, fix, join") |

An outline inside a larger one becomes a hole when extruded. A sketch made with `on` follows that sketch when its height changes; its origin and axes are those of sketch n. On the `bottom` of a body the second sketch number runs the other way: a hole 10 mm from the near edge is `circle 10 -10 3`.

Example (run): `part A; rect 0 0 50 30; len 0 60; moveline 0 5 5; aux 0 0 1 1; circle 10 10 2; dia 0 6; movecircle 0 1 1; poly 5 5 8 5 8 8; ngon 40 15 6 8 0; chain 0 0 0 20 30 20; clear; edit 1`

Example (run) of `sketch`, `eye`: `part A; rect 0 0 40 40; extrude 10; sketch add on 1 top; rect 5 5 15 15; extrude 5 add; sketch cut on 1 floor; circle 30 20 4; extrude 3 cut; eye 1 off; eye 1 on; sketch cut on 1 bottom; circle 10 -10 3; extrude 5 cut`

## Extrude, revolve, helix

| Form | What it does |
|---|---|
| `extrude <mm>` | pulls the open sketch straight; for the first sketch of a part a height below 0 goes to the other side |
| `extrude <mm> add\|cut` | for a sketch on a face: add material or cut that deep |
| `extrude <mm> [add\|cut] angle <deg>` | with a draft angle: the walls lean inward |
| `extrude <mm> twist <deg>` | first sketch only: the outline turns evenly by that angle while it is pulled (a helical gear); below 0 turns the other way. Not together with `angle` |
| `revolve` | first sketch only: the closed outline of lines is turned a full turn around the vertical line x = 0 of the sketch |
| `helix <pitch mm> <turns>` | first sketch only: the closed outline, to the right of the line x = 0, goes round that line and climbs the pitch per turn (a thread ridge, a spring); pitch below 0: left hand; the outline must be lower than the pitch |
| `chamfer <deg>` | sketch on a face with ONE circle: everything outside the cone through that circle is cut away (30 for bolt heads and nuts) |

A cut that is as deep as the material (a cut right through) is refused in this version (`! refused: the cut is as deep as the material there or deeper`); a through hole comes from a bolt or from `hole`.

A free sketch (a row made by `newsketch`) makes NEW parts when extruded; see "Direct modeling".

Example (run) of `extrude`: `part A; rect 0 0 20 20; extrude 10 angle 5`

Example (run) of `extrude` with `twist`: `part A; rect -10 -10 10 10; extrude 20 twist 30`

Example (run) of a negative height: `part A; rect 0 0 20 20; extrude -10`

Example (run) of `revolve`: `part A; poly 5 0 8 0 8 3 5 3; revolve`

Example (run) of `helix`: `part A; poly 5 0 6 0 6 1 5 1; helix 3 4`

Example (run) of `chamfer`: `part A; rect 0 0 40 40; extrude 10; sketch cut on 1 top; circle 20 20 18; chamfer 30`

## Direct modeling (newsketch, make)

| Form | What it does |
|---|---|
| `newsketch [name]` | a sketch of its own (a row `[S]`) on the current plane; draw into it with the sketch commands |
| `make <mm> [angle <deg>] ["<sketch>" ...]` | every separate outline of the active sketch (or of the sketches named) becomes a new part of its own, pulled to the height (below 0: the other side); holes inside an outline stay holes (with `angle` only outlines without holes are accepted). The sketch stays and is free of the parts |

Example (run): `newsketch Base; rect 0 0 30 20; circle 15 10 4; make 12; newsketch S2; circle 50 10 5; make 8 angle 5; list`

## Planes (lay, up)

| Form | What it does |
|---|---|
| `lay xy\|xz\|yz [row]` | puts the sketch (or the part with all that was made of its first sketch) onto that plane of the world; its lines keep their numbers |
| `up y\|z` | which axis points up: for the export and for the planes XZ and YZ of new sketches; what is already drawn stays where it is |

A new project starts on Plane XY. See also `plane` in "Tree and rows".

Example (run): `up z; part A; rect 0 0 30 20; extrude 10; lay xz A; lay yz A; lay xy A`

## Sheet metal (sheet, tray, flange, flat, clashes)

| Form | What it does |
|---|---|
| `sheet <thickness> <inside_radius> <k> [length <mm>] [flip]` | first sketch only. A closed outline becomes a flat sheet of the thickness. An open chain becomes the profile of a bent sheet pulled to the length: every corner is a bend with the inside radius; the drawn lines are one surface, the material lies on their left (`flip`: right). `k`: where the fibre that keeps its length lies, from the inside, as part of the thickness (0.33 is usual for radius = thickness) |
| `tray <width> <depth> <t> <r> <k> <angle> <length> [<angle> <length> ...]` | a box folded from one sheet: the floor rectangle, then the same bends on all four sides: up by the angle (90 = upright, less = leaning outward), a straight piece of that length; further pairs bend the rim back outward. First body of a part only |
| `flange <side> <angle> height <mm> [rim <mm>] [gap <mm>]` | bends one side of a flat sheet up by the angle; `height` is measured over the lower face of the plate |
| `flange <side> <angle> length <mm> [rim <mm>] [gap <mm>]` | the same, but `length` is the length of the flat wall |
| `flange … ends <left> <right>` | the wall is shorter than its side: it starts `left` mm from the left corner and stops `right` mm before the right one (seen from outside, looking at the wall); the ends are cut square |
| `flange … rim <mm> inset <left> <right>` | the rim is shorter than the top of its wall by these lengths at its left and right end; wall 800, `inset 50 100`: rim 650 |
| `flange … inset <left> <right> slit <mm>` | beside a short rim the wall goes on straight up to the height of the rim (a tab); a slit of this width parts it from the bend. Without `slit`: as wide as the sheet is thick; `slit 0`: no tab |
| `flange <side>,<side>,... <words>` | the word form: several sides (comma, no spaces) or one side, changed together by ONLY the words that are given, in any order: `angle <deg>`, `height <mm>` or `length <mm>`, `ends <l> <r>`, `rim <mm> [in]` (`rim 0` takes the rim away), `inset <l> <r>`, `slit <mm>`, `gap <mm>`, `level`. A listed side that has no flange yet needs `angle` and `height` or `length`. A side that has one keeps every number that is not named (so a wall of 70 and one of 90 can get `rim 50` and stay at their angles). `level`: the sides get ONE common height: the one after `height`, else the largest height the listed sides have; with equal heights their rims are mitred and stand `gap` apart (one common flange around the corner). It is the form the flange panel writes when several sides are selected (Shift+click adds a side); the old form `flange <side> <angle> height\|length <mm> ...` works as before. Example: `flange 3,0 rim 50 height 250 level` |
| `flange <side>,<side>,... off` | makes all these sides flat again |
| `flange <side> off` | makes the side flat again |
| `flange gap <mm>` | the distance of neighbouring flanges at the corners (default 0.2) |
| `flat <row>` | the flat pattern as a new part beside it: of a bent sheet (open chain), of a tray, or of a flat sheet with flanges |
| `flat "<tray>" gap <mm>` | the blank of a tray; gap is the distance between neighbouring walls at the corners when folded |
| `box "<part>" base <face> [open <face> ...] [sheet <t> <r> <k>] [lid <face>\|split\|none] [gap <mm>]` | a NEW part `<part> sheet`: a flat sheet with flanges whose folded body has the outer size of the block `<part>` (a rectangular body parallel to the axes); the block is hidden. A face is `+x -x +y -y +z -z` (world axes). The base becomes the plate, every closed face next to it a wall bent up 90 degrees, a closed face opposite the base a lid: a rim bent INWARD on the longest wall (`lid <face>`: on that wall, `lid split`: half on each long wall, `lid none`: left open). All other edges are seams that butt with the gap (default 0.2). Without `sheet` the window takes the sheet of the Sheet button. The answer lists walls, lid, bends, seams and the size reached. Afterwards `flange`, `flat`, `clashes` work on the new part as on any flanged sheet |
| `box "<part>" base <face> ... ?` | (or `propose`) only the proposal in words; nothing changes |
| `flange … rim <mm> in` | the rim is bent on INWARD over the plate (a C shape, a lid) instead of back level outward; `height` is then the highest point of the outside of that bend |
| `clashes [mm]` | on a flat sheet with flanges: lists every pair of plates, walls, rims and bends that is nearer than the distance (0.5 by default), nearest first, with the place |

The sides of a plate count from 0 in the order the lines were drawn (a rectangle from corner to corner: 0 is the side at the lower Y, then around). The wall goes up (angle 0 to 180); the rim, if any, comes back level with the plate. In the answer of `clashes` the words `RUN INTO EACH OTHER` mark a pair that overlaps.

Example (run) of `sheet`, `flat`: `part A; chain 0 0 0 30 40 30 40 0; sheet 2 2 0.33 length 50; flat A`

Example (run) of `sheet` with `flip`: `part A; chain 0 0 0 30 40 30 40 0; sheet 2 2 0.33 length 50 flip`

Example (run) of a flat sheet: `part A; rect 0 0 100 60; sheet 2 2 0.33`

Example (run) of `tray` and its blank: `tray 200 120 4 10 0.4 90 50; flat Part.1 gap 0.2`

Example (run) of a tray with a rim: `tray 200 120 4 10 0.4 80 50 80 20`

Example (run) of `flange`: `part Plate; rect 0 0 100 60; sheet 2 2 0.33; flange 0 90 height 30; flange 1 90 length 20 rim 10 gap 0.5; flange gap 0.3; flange 0 off; flat Plate`

Example (run) of `box` (a block made into a sheet-metal box, top open; then the closed one with the lid on the long wall +y): `rect 0 0 2000 400; extrude 250; box "Part.1" base -z open +z sheet 4 10 0.33; clashes 0.5; box "Part.1" base -z sheet 4 10 0.33 ?`

Example (run) of `clashes`: `part Plate; rect 0 0 100 60; sheet 2 2 0.33; flange 0 90 height 30; flange 1 90 height 30; clashes 0.5` (answers two pairs: the two walls 0.2 mm apart, the two bends 0.2828 mm apart)

## Standard parts

The sizes come from `library/fasteners-metric.lua` (M3, M4, M5, M6, M8, M10, M12, M14, M16, M20, M24, M30 in the built-in table; a size that is switched off in the settings is refused). The answer of the program says where the origin of the part lies.

| Form | What it does |
|---|---|
| `bolt M8 30 [name]` | a hexagon bolt: thread size and length. Its origin lies under the head, the shank runs along +Z |
| `nut M8 [name]` | a hexagon nut; its origin lies in the middle of its lower face |
| `washer M8 [name]` | a plain washer, lying on z = 0 |
| `washer M8 thick` | a thick washer (DIN 7349) |
| `countersunk M6 20 [name]` | a countersunk screw with a hexagon socket: the top of its head is z = 0 |
| `capscrew M6 16 [name]` | a socket head cap screw: origin under the head |
| `stud M12 30 [name]` | a weld stud: its weld face is z = 0, it stands along +Z; no hole. `stud M6 20 pt` is the tip ignition type (M3 to M8) |
| `hole <diameter> <from> <to> [cone <diameter> <angle> \| step <diameter> <depth>]` | gives the ACTIVE part a negative body of its own: a hole around its axis (the normal of its first sketch through its origin), from..to mm along it, with a countersink or a counterbore at its start; `hole off` removes it |
| `threadform <angle>` | the active threaded standard part is printed (STL) with this angle between the flanks, 20 to 120: 60 is metric, 90 prints without supports |
| `standard <text>` | marks the active part as a standard part (it is then not cut by negative bodies); `standard off` |
| `thread <circle> <diameter> <pitch> [length]` | a thread TAG on the cylinder or hole made by a circle of the open sketch; the body stays smooth. `thread <circle> off` removes it |

A bolt, a countersunk screw and a cap screw carry a hidden NEGATIVE BODY: a cylinder as wide as the clearance hole and as long as the shank (with a countersink or a counterbore for the last two). Wherever the part stands, that hole is cut out of every other part it reaches (not out of standard parts); move the screw and the hole moves. `list` shows "cut by negative bodies" or why a hole could not be cut (for example: the hole touches an edge of the face). Each time the hole goes into or out of the material it must lie inside one flat face, clear of edges, round faces and other holes. All the numbers can also be given instead of a size, for example `bolt 8 1.25 30 13 5.3 9` (diameter, pitch, length, across flats, head height, hole).

Example (run) of the whole group: `part Plate; rect 0 0 60 40; extrude 10; bolt M8 30; place 30 20 -20 "Bolt M8x30.1"; nut M8; washer M8; washer M8 thick; countersunk M6 20; capscrew M6 16; stud M12 30; stud M6 20 pt; bolt M8 30 Mybolt; threadform 90; list`

Example (run) of `hole`, `standard`: `part A; circle 0 0 10; extrude 20; hole 6 0 20 cone 10 90; hole off; hole 6 0 20 step 10 4; standard Washer; standard off`

Example (run) of `thread`: `part A; circle 0 0 10; extrude 20; thread 0 20 2.5; thread 0 off; thread 0 20 2.5 15`

## Combine (cut, fuse, common, mirror)

| Form | What it does |
|---|---|
| `cut "<part>" by "<tool>"` | the tool part is cut out of the part where it stands |
| `fuse "<part>" with "<tool>"` | the tool is joined on |
| `common "<part>" with "<tool>"` | keeps what both hold |
| `combine "<part>" off` | takes back every cut, fuse and common of the part and shows the tools again |
| `mirror xy\|xz\|yz [row]` | the part becomes its mirror image in that plane of the world; `mirror off [row]` takes it back |

The tool is hidden and stays a part: move it and the part follows. Flat bodies, and bodies with cylinders and cones (a pin through a block, coaxial tubes and shafts, a cylinder cut by a flat body at any angle, cylinders with parallel axes) are accepted. Refused with a message: two cylinders that cross, a cone cut at a slant, threads, bodies that only touch (move one a little: `fuse` says "the part would fall into separate pieces"). For a left and a right part: `copy` the part first, then mirror the copy. A thread or helix mirrors only in planes along or square to its axis.

Example (run): `part Plate; rect 0 0 60 40; extrude 10; part Tool; rect 10 10 20 20; extrude 20; cut Plate by Tool; combine Plate off; fuse Plate with Tool; combine Plate off; common Plate with Tool`

Example (run) with a round tool: `part Pin; circle 20 20 5; extrude 30; part Block; rect 0 0 40 40; extrude 10; cut Block by Pin`

Example (run) of `mirror`: `part A; rect 0 0 30 20; extrude 10; copy A; mirror xy A.1; mirror off A.1`

## Materials and colour

| Form | What it does |
|---|---|
| `material <name>` | the material of the active part from `library/materials.lua` (colour and mass); `material off` |
| `color #rrggbb` | a colour of its own for the active part (wins over the material); `color off` |

Example (run): `part A; rect 0 0 10 10; extrude 5; material "Steel S235"; color #c04020; color off; material off`

## Marks, fix, join

| Form | What it does |
|---|---|
| `mark <x> <y> <name>` | a named point in the open sketch; `mark <name> off` removes it. Marks say where bolts go |
| `fix "<row>" on "<part>" <mark> [flip]` | the row (a bolt) is put with its origin on the mark and its Z along the normal of that sketch (`flip`: the other way); it follows the part from then on. `fix "<row>" off` frees it |
| `join "<part>" <mark> to "<other>" <mark>` | the part is moved (not turned) so that its mark lies on the axis through the mark of the other part, and follows that part; along the axis it keeps its place. A second join of the same part is only checked. `join "<part>" off` |

Typical: a mark 15 mm from the left edge in the sketch of one plate, a mark 15 mm from the right edge in the other, join them, fix the bolt on one mark: move either plate and the bolt and both holes stay right.

Example (run): `part Plate; rect 0 0 60 40; mark 15 20 A; extrude 10; part Cover; rect 0 0 60 40; mark 45 20 B; extrude 5; bolt M8 30; fix "Bolt M8x30.1" on Plate A; join Cover B to Plate A; fix "Bolt M8x30.1" off; join Cover off`

## Export

STEP and STL are written by the ribbon (File > Save STEP, Save STL) and by the MCP tools `cad_save_step` and `cad_save_stl`. In a script the words are:

| Form | What it does |
|---|---|
| `step <file>` | the active part as a STEP file |
| `stepall <file>` | the whole project as one STEP file, every part at its place |
| `stl <file>` | the active part as STL (threaded standard parts with their real thread) |
| `stlall <file>` | the whole project as STL |

Setting `export.up_axis` = "same" \| "y" \| "z" turns the export so that this axis points up (slicers want "z").

Example (run): `part A; rect 0 0 20 20; extrude 5; step a.step; stepall all.step; stl a.stl; stlall all.stl`

## Script words (for tests, `--run` only)

These words drive the window without a screen and are not part of a project (they are not written to `project.cadaster`). Words are separated by `;`.

| Form | What it does |
|---|---|
| `size <w> <h>` | the size of the window in pixels |
| `move <x> <y>` | the mouse moves to the point (two numbers; with names `move` is the tree command) |
| `click <x> <y>`, `rclick <x> <y>`, `dclick <x> <y>` | left click, right click, double click |
| `drag <x1> <y1> <x2> <y2>`, `rdrag ...`, `mdrag ...` | drag with the left, right, middle button |
| `wheel <n>` | the wheel |
| `type <text>` | typed text |
| `key <k>` | one key: `enter`, `tab`, `esc`, `back`, a character, or `u+e004` for a key by its number (the buttons without a letter) |
| `log` | prints every command of the project so far, one per line |
| `shot <file.ppm>` | a picture of the window |
| `set <key> <value>` | a setting for this run only |
| `files` | the run reads and writes the settings and library files beside the program (copy the program to an empty folder first); without it a run uses built-in texts and writes nothing |
| `list` | see "Project and files" |

Example (run): `size 1000 700; part A; rect 0 0 20 20; extrude 5; move 500 300; click 500 300; key esc; drag 400 300 450 320; wheel 1; shot a.ppm; set sketch.show_grid 0; files; log`

## Differences from the older version of this file

- The standard part names carry a number: `"Bolt M8x30.1"`, not `"Bolt M8x30"`.
- `cut`, `fuse` and `common` are no longer limited to flat bodies (0.0.29).
- On the `bottom` of a body the second number of a sketch point runs the other way (see "Sketch").

## Interface commands and macros (since 0.0.30; not written to the project log)

| Command | What it does | Example |
|---|---|---|
| `ui` | lists every action of the interface with its id | `ui` |
| `ui <id>` | does what the button of that action does | `ui model.extrude` |
| `macro` | lists the macros in the folder macros | `macro` |
| `macro <name>` | runs macros\<name>.txt: one command per line, `#` starts a comment; stops at the first refusal and names the line; `{selected}` and `{last}` stand for the selected row and the newest row | `macro mirror-copy` |

The ribbon is the file settings\ribbon.lua: one row per button, with tab, group, label, icon,
tip and `run` (a command line; several commands separated by `;`). File > Settings > Ribbon
edits it. Files no longer lie beside the program: settings\, library\, macros\, work\ (the
working project), projects\, parts\, logs\, exports\.
