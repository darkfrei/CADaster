# Decisions of the owner

Every line is a decision taken by the owner of the project (darkfrei), in his own
messages. The code is written by AI workers to these decisions; this file records what a
person decided. Started on 2026-12-22 and filled backwards from the owner's messages, the
specifications and the history of the repository; from now on a line is added with every
decision.

The version is the first one the decision shipped in; `planned` = decided, not built yet.
Earlier lines carry the nearest version I could tie them to.

## Foundations

| version | decision |
|---|---|
| 0.0.5 | A light CAD: fast, small, modular. |
| 0.0.5 | An own geometry kernel, written clean room: the needed functions are listed, a worker writes a new file from the specification, both are compared. No foreign kernel code. |
| 0.0.5 | The kernel interface only grows; what exists is not changed. |
| 0.0.5 | STEP is the native exchange format. |
| 0.0.5 | The program is delivered ready to run under one fixed name (`cadaster.exe`), unpacked; finished things are delivered, not tools to make them. |
| 0.0.5 | Every version is committed to the public repository; the owner comments on the last version while the next is made. |
| 0.0.5 | Results of research are verified and annotated before use; the experience of existing CAD programs is used instead of inventing anew. |
| 0.0.19 | The program can be driven from outside (MCP), so that a language model can work in it. |
| 0.0.26 | Y is up; the floor is the plane XZ. |
| 0.0.47 | The owner's own STEP and STL files are the test set, from the smallest to the largest. |

## Commands and identity

| version | decision |
|---|---|
| 0.0.35 | A command is: first word the operation, then name-value pairs. |
| 0.0.35 | The command `sheet` alone does nothing; a command of an add-on carries the name of the add-on. |
| 0.0.38 | ACTIVE and SELECTED are two different things: the active part receives new geometry, the selected rows are what commands act on. |
| 0.0.38 | Things are addressed by ids, not by names; every element gets an id. |
| 0.0.37 | A part may lie in any pose; tools must work on it there. |
| planned | A part is not stored as lines of text but as higher-level elements; the lines are only the construction. |
| planned | Parameters live inside the part (and travel in STEP): a part = a shape + changes + data about it. |
| planned | Chamfers and rounds are parametric: a chamfer is measured from the (imagined) edge it was put on, a round stays tangent to the faces it joins. |
| planned | A torus written as two half-surfaces is one surface for the user. |

## Elements, numbers, colours

| version | decision |
|---|---|
| 0.0.48 | A bend is an element of the part with its own parameters; its number matters for the workshop: bends have a priority (1, 2, ...). |
| 0.0.48 | A colour belongs to a part, an element or a face by its id; deleting something never shifts the colours of the rest. |
| planned | Clearing the history does not change the geometry in the file, and the parametric elements stay as easy to edit (bend angle, round radius, hole diameter). |
| planned | On a clash of element numbers a free number is taken; numbers set free are used again; with mirrored elements the direction does not matter. |
| planned | A third number: a random mark; a derived element (mirror, copy) gets the mark changed in a few random bits, checked for uniqueness, so related elements have similar marks. Copying a part keeps the marks, so drawings keep their links. |

## Interface

| version | decision |
|---|---|
| 0.0.24 | Light theme. |
| 0.0.28 | A settings window. |
| 0.0.30 | The ribbon is described in a settings file. |
| 0.0.33 | Lists in panels: two lists, not one; tabs in lists (past values differ per tool, standard values are shared, by frequency of use, custom); a list constructor; tables with several rows; several tables. |
| 0.0.34 | Several sides at once with Shift; a level for flanges. |
| 0.0.40 | Icons for every tree row and ribbon button. |
| 0.0.41 | Tints and a gradient in the interface; auxiliary and centre lines in sketches. |
| 0.0.43 | One user may have several preferred sets of tools (ribbon sets). |
| 0.0.43 | Three levels of settings: the user, his preferences of the day, the team. What the team agreed is the same for all. |
| 0.0.43 | Meaning of the tool groups: Draw makes geometry on the active sketch; Modify 2D changes it; Model acts with 2D geometry on the active (or selected) 3D geometry; Modify 3D edits selected faces; Engineering puts parametric modifiers that stay easy to edit. |
| 0.0.44 | Icons are vector and coloured, as large as the place allows; smaller paddings of text. A button has parameters: label on/off, height one third or full. A corner on a tool opens a menu with the same tool with other inputs or similar tools. |
| 0.0.48 | What can live in data files does, so that a change needs no rebuild of the program. |
| planned | A choice between two reasonable behaviours is the user's: a parameter in the panel of the tool, with a default. Every tool panel has its own settings window, where parameters that are rarely changed can be hidden. |
| 0.0.52 | A sketch is its plane; no separate plane rows. The ribbon always offers three base sketches at the origin (XY, XZ, YZ); every way to give a plane (through an axis in two variants, on a face, point and direction, three points) makes a sketch. A sketch stays a row of the tree after a body was made from it, can be hidden, moved into a part or assembly, or deleted; the part made from it does not change. |
| 0.0.52 | Assembly, part and sketch are called objects and are independent: a part knows its sketches only as construction history; each is moved or deleted on its own; nothing is hidden until the user hides it; a sketch moved into a part or assembly lies in a folder Sketches there (the folder or each sketch can be hidden). The basis of non-parametric modeling; priority one. Old projects need not stay readable. |
| 0.0.52 | A copy takes the next free number (`Leg.1` -> `Leg.2`); the second number belongs to instances (`Leg.1.1`). |
| 0.0.53 | A copy of a part copies its sketches on request. A copy of an assembly makes instances of what is in it, or copies, or copies only of what is listed. Any move of an object keeps its place in the world: its local coordinates are rewritten for the target coordinate system. |
| 0.0.53 | A sketch is hidden by bodies like anything else in space; to see inside, a sketch is the section plane (context menu: section here, flip). What the default is belongs to the settings; so does whether the other part of a cut, fuse or common stays shown. |
| 0.0.53 | A sketch is a working tool, not a named thing: it is called Sketch.1 and may serve a whole session, moved and redrawn; examples do not give sketches names. |
| 0.0.54 | The look of a selection: a green outline and a slightly green fill at 10 %. |
| 0.0.54 | Standard parts have a colour of their own and their own icon in the tree, and are protected from editing. A copy is an ordinary part: it changes colour and loses the library mark. |
| planned | Profiles are standard too, but they may be sawn and cut in any way; their colour differs a little from the colour of bolts. |
| 0.0.54 | Sheet-metal parts get a mark (icon) of their own in the tree as well. |
| planned | Bolts, washers and the other fasteners get the same hierarchy as the profiles: type, norm, size, each level can be switched off, with materials. |
| planned | Structural profiles are ONE library, the add-on `profiles`: types of profiles, below them the norms, below them the sizes; any level can be switched off. Materials belong to it: availability is set per size and material (the plain steel channel 100 available, the stainless A2 one not). A user can add a group and a profile of his own; a maker of profiles can add his profiles in a library of his own. |
| 0.0.51 | A row always gets a dot and a number by default (`Wall hook.1`); a setting gives the old way (number only on a clash). |
| planned | What is not known becomes a setting, and such a setting belongs to the TEAM level: different firms need different things (first cases: which materials are available by default in a library; whether an instance inside a copied assembly follows the new copy). |
| 0.0.55 | Files are saved and opened through the ordinary system window. |
| 0.0.56 | Move tool: the step of a turn depends on the length of the lever (the farther, the finer, down to half a degree); the step of a shift depends on the zoom at that moment; the tool has its panel; the middle button on one spot confirms. |
| 0.0.56 | The view turns with the middle button and moves with the right one; a setting. |
| 0.0.63 | Selected parts have an orange outline, the active part a green one, the fill is 5 %; all of it in the settings. Takes the place of the green selection of 0.0.54. |
| planned | An article number can be given freely to the parts that the firm already has in its ERP (a text field on executions, parts and assemblies; the list is the team's). |
| in work | Fillets first, the simple way: both faces of the edge are offset by the radius, the meet of the two offsets is the axis of the fillet, followed while both faces exist (farther with a warning). The rolling ball later. See docs/spec-fillets.md. |
| planned | Two fillet tools, slightly different: one radius on edges, and many radii on edges. The second holds a list, each row a radius and its edges: several radii in one call, also on edges that meet in one vertex (10, 20, 30); tested at different angles. After the running fillet work. |
| in work | Fillets for any pair of surfaces (cones, tori, ellipses, splines), in a file of its own. |
| later | Cut faces of a section get fill patterns: stripes, grids, triangles and more, about 20, each can be switched off; no pattern stays a choice. The spacing of the lines is proportional to the size of the cut face. |
| rule | How code is laid into files (owner, 2026-12-23, correcting 'new code into new files'): functions are grouped BY MEANING into one file; a new atomic function is ADDED to the file of its meaning; an atomic function that is in use is NOT edited (a changed behaviour is a new function beside it); files are not left to swell: 1000 to 2000 lines is the size to aim for, from both sides (split what is larger by meaning, join small files of one meaning). |
| 0.0.63 | Selected parts are shown with an orange outline, the active part with a green outline; the fill is 5 %. Settings. |
| in work | Fillets AND chamfers must work on a smooth run of straight and curved edges, not only on one edge. |
| later | Sheet metal: the edge faces (the cut faces across the thickness) are drawn lighter than the sheet; an edge face that is not square to the main surface is drawn the redder the larger its angle off 90 degrees, and clearly so as soon as it is not exactly 90. Settings. The tolerance for 'exactly 90' is ZERO for now; it is raised only if that turns out badly. (2026-12-23: it turned out badly at once: square cuts on bent parts are off by 1e-14 degrees through rounding. The tolerance is a SETTING, default 1e-9 degrees.) After the selection colours. |
| in work | A tool that measures angles. |
| planned | A sheet metal part is only CUT: material may be added only without changing the thickness (a strip added along the sheet, in its plane; never across it). The rule can be switched off in the settings of that part; the switch is reset when the part is copied (a copy is a guarded sheet part again). |
| 0.0.66 | Measurements are named as measurements: the command is `measure angle ...`, `measure distance ...`, not a bare `angle` (the word angle is kept for what changes the model: lines at an angle, tilting parts). Rule: a command that only measures starts with `measure`. |
| 0.0.66 | The word `chamfer` belongs to edge chamfers only; the old cone cut on bolt heads gets a word of its own. Old projects do not matter. |
| in work | An add-on `vase`: twisted vases with a belly and a neck (section, radius and twist along the height, wall and floor), see docs/research-spiral-vase.md. |
| planned | NEGATIVE bodies (a body that takes material away from the part it lies in and stays an object that can be edited, moved, hidden) and ARRAYS (a body repeated along a line, around an axis, along a helix; the count and steps are numbers that can be changed). Wanted for vases: an ornament that is added and edited quickly. |
| rule | When the lead asks the owner to choose and offers a variant of his own: the choice goes into the settings and the lead's variant is the default. |
| in work | Booleans that cut twisted and free-form walls (the owner: "such mathematics is incredibly useful"). A negative body may be made of a hole and its fillet as one tool; arrays of it around an axis and along a curve of a body (the spiral ridge of a vase). |
| in work | Speed: the slowest operations are made fast, fillets on large models first. The owner's principle: an operation on an edge need not look at the whole geometry; it takes in, step by step, only the topology that the new geometry will touch. |
| in work | Picking what a pull takes: (1) on a face the border of the face bounds regions too, so "everything except the circles" can be picked; the bolt's cone cut is then an ordinary cut with an angle of that outer region; (2) a closed outline can be picked WHOLE as it was drawn, also when outlines cross or share vertices (not only the cells that crossings make); (3) a run of lines is picked by clicking the next line where the run shall go on. |
| planned | Three levels, kept apart: the BODY (the geometry: one model for all M8x30 of one norm), the PART (what is bought or made: body + material + strength + coating + article number: a line of the parts list), the INSTANCE (one place where it stands). Two bolts of different strength share the body and are different parts. The tree gets VIRTUAL FOLDERS: all instances of one part, or of one body, lie together in a folder that can be folded; they are views, not objects, and moving a row is not done through them. |
| 0.0.68 | Executions hold for the owner's OWN parts and for ASSEMBLIES too (his covers: one welded cover in aluminium, steel, stainless). One model and one drawing with a table of executions; each execution is its own line of the parts list with its own density, mass, article number. An execution of an assembly names the material of its members. What depends on the material is kept per execution, not on the model: mass, flat pattern (K and bend radius), weld filler. When an execution needs another shape (thickness, radius) it is a different model, and the program says so instead of bending the shared one. A protected library part has no change of its model at all: another size is another model. |
| planned | Which executions a norm offers is cut down the same way as sizes: rows of the library lists are switched off in the settings (per team). No strict table size x strength is built; the full short list is given and the owner switches off what his firm does not buy. |
| planned | The owner's test case for executions, formulas and arrays, the welded COVER: aluminium, steel, stainless from one model; bend radius 10 mm and flange 10 mm in all three (the flange only stiffens, its length is not critical); welding is the contractor's matter and is not modelled. Stiffening ribs: their count or pitch comes from a formula or a table of the cover's size. Fastening: an array along the perimeter of a rectangle with a fastener on every crossing; the pitch along and across differs. Outer bolts carry washer and nut; inner ones go into a weld nut inside the welded housing of the device. Needs: named parameters and formulas, tables as a source of a count, array on a rectangle's perimeter with two pitches, a fastener set per position of an array (outer / inner), weld nuts in the library. |
| planned | TWO add-ons: gears (the gearing itself) and printed housings and gears (FDM; may be more complex: a bevel helical herringbone with internal teeth is possible there). The tooth form is a PARAMETER of the part, like fillets and chamfers: changed or taken away at any time, the blank under it stays or can be restored. Research first: generation by rolling and sweeping with a point, segment, triangle, square, cylinder, involute, spline. |
| planned | PARAMETRIC MIRRORING of a model or of elements: virtual mirror planes are placed inside a part or deeper (in an element); the surfaces tied by a plane are edited together. A herringbone gear is one half and a mirror plane, so a change of one number rebuilds one half only. |
| planned | The program gets its OWN format of build scripts that opens by association (double click, drop on the program). A project is already a script (.cadaster = the log); what is open: one extension for both or a second one for examples, and who writes the association into Windows (a button in the settings, per user). Since 0.0.70 a .cadaster or .txt dropped on the window or on the program opens. |
| 0.0.70 | Owner's answers of 2026-12-23 (18 open points). (1) Body and part are kept apart for ALL parts, own ones too; elements may hang on the body and on the part. (2) Tree: sketches on top, then the parts in alphabetical order of their names; the body lies INSIDE its part, one level deeper. (3) A material set on one instance turns it into a copy: a library part of its own with the SAME model; the parts list counts by all parameters, so they stand in different positions while the model is one; their colours differ. (5) An own execution is a new part with a new article number. |
| 0.0.70 | (4) The library of models holds the BUILDING of the models. It is split into files so that a series is added or removed easily; hierarchy: on top the kinds (bolts, washers, nuts, ...), inside each one file per norm, each file describes the model. (16) Retaining rings, seals and slot profiles get the same hierarchy. |
| 0.0.70 | (6) The bend radius comes from the table of radii of this material and this thickness; there may be several radii, often one. (7) PRE-DRAWINGS: a part carries views with their dimensions already placed, so a drawing starts dimensioned by view; the flat pattern has its own pre-drawing; copying a part copies its pre-drawings. (8) STEP export: every execution is its own model; on import the execution may be recognised by its colour. |
| 0.0.70 | (9) Export of a part with a failed cut: refusal or warning by a setting, DEFAULT WARNING. (10) Fasteners do not drill a cutting body. The length of a bolt is chosen automatically (to build). (11) Gears first: spur, helical, herringbone, with a chamfer on the tooth ends made by the tool that cuts the cone on the hexagon head of a bolt (`conecut`), at another angle. (12) Teeth that do not fit the blank: a setting, and a dialog whose choice is kept. |
| 0.0.70 | (13) The part kinds of the vase and of the ornament: as proposed. (14) Names of the two fillet tools: mine to propose. (15) Article numbers are set by the team; a bolt knows its number or says that none is entered yet; for now the work goes without them. (17) TWO file formats: .cdf = the formula (the script of the build), .cdg = the full file with geometry in the inner format, scripts and sketches, and a preview picture. (18) The association is written for the owner's user now (a button); the question at installation or first start comes later. |
| 0.0.70 | Final: the extensions are `.cdf` (formula) and `.cdg` (full file with geometry); old .cadaster and .txt go on opening. The execution of a part is written into STEP by NAME (key in the product name / id), the colour is only the fallback on import. The two fillet tools are called Fillet (`fillet`) and Multi fillet (`multifillet`). |
| planned | RECOGNITION on STEP import, in three steps, each one proposing and never changing by itself: (1) a body is a standard part: by the name written into STEP, else by shape (hexagon across flats, the cone of a countersunk head, thread diameter, length against the library tables); (2) bolted JOINTS: bolt + washers + nut on one axis, the parts between them are the clamped stack; (3) the HOLES of the joint in the clamped parts become the negative bodies of the fasteners, so they follow the fastener again. Not built yet: today nothing is recognised on import. |
| planned | THREAD of a simplified bolt: a second surface of the same diameter in another colour marks the threaded length (as other programs do); a bolt that shows nothing is taken as threaded over its full length. Written so on export and read so on import. |
| planned | The BOLTED JOINT is a ghost object: a parametric virtual assembly in the tree (bolt, washers, nut or weld nut, and ITS negative bodies: hole, counterbore, countersink). In the parts list its parts count one level higher, as if the joint were not there. One object changes the bolt length, the place, a missing washer, a weld nut (which falls into the welded assembly that is named). The negative bodies live in the joint: a bolt lowered into a part makes its countersink there. |
| 0.0.78 | A pull with an angle PER EDGE of the outline: some edges of the profile get one draft angle, others another, so one pull makes a boss whose sides lean differently (a dovetail tongue that also narrows along its length). Research: the joint of two printed parts that lie exactly on each other and show the same dovetail drawing in front and behind. Built: `extrude ... lean_line <line> <deg> ...` and `reach_line <line> <mm> ...`, one name with pairs, like `radius_at`, so that the order of the names stays free. |
| planned | An exact body FROM A MESH (STL): the owner's 93 pairs STL + STEP of the same model are the Rosetta stone that proves a method. His point: the centres and diameters of circles are round numbers, so fitted values are snapped to a grid. Research first. |
| 0.0.73 | A vase is made SOLID unless the wall is asked for (the owner prints in the vase mode of the slicer, which wants a solid body): the examples, the pictures and the files handed over are solid; hollow only where the example is about the wall (holes through it). |
| planned | Every command ENDS with the word `ok`: the confirmation and the end of the command (a line cut off in the middle, or one that still waits for values, is not run). And every value is named and stands alone: a name carries ONE meaning, so `section lobes 3` becomes two names (kind and count); lists such as `radius_at 0 28 55 46` stay one name with pairs. The order of names is free already (checked: vase.make with its names reversed gives the same body). |
| planned | The owner writes NO commands: "commands are written easily only by language models". So (a) the WINDOW must reach everything: every command and every word of it by buttons, panels, menus, clicks; tools with sub-modes get tabs in their panel; (b) the command language is made for language models and subagents first, staying readable for a person: free order of names, no collisions of names however many commands and parameters are added; old examples and old files do not matter (they may be rewritten); commands are case-insensitive except the target name of a rename. Two independent designs of the syntax are asked for before anything is rebuilt. |
| planned | The parameters of a command are ONE FLAT table of name=value pairs: no nesting ("why nesting, if the description of parameters is only a key-value table?"). The pairs are collected, over one line or several, and only the word `ok` applies them, all at once. A choice does not carry its own names in brackets: its names stand beside it in the same table (`section=star points=8 inner_radius=20`), and a name that does not belong to the chosen variant is refused. Cold test, 2026-12-24: a small model with a one-page card wrote 12 tasks right in the nested forms and in the flat form alike (12 of 12, two runs each), so nesting buys nothing. |
| planned | Owner, the same day: a command is written as LuaML, the data format the project already reads (crates/app/src/luaml.rs; the library tables are in it): every command is ONE table, the operation first, then named values in any order, with nesting and lists where the thing itself is nested: `{ "vase.make", section = {"star", count = 8}, radius_at = {{0, 30}, {70, 42}} }`. This replaces the flat name=value form of the row above; one reader for data and commands. Cold test: a small model wrote 12 of 12 tasks right in this form too (two runs). Open: whether `ok` stays (the closing brace already tells a whole command from a cut one). |
| planned | Owner: `ok` is NOT needed (the closing brace ends a command; an unclosed one is not run). The form is `space:verb { name = value, ... }`, like a method call in Lua: `vase:make { section = {"star", count = 8}, radius = 30 }`, `sketch:rect { from = {0, 0}, to = {80, 50} }`, `row:rename { row = "Part.2", name = "Back Wall" }`. Every command has a space, the core too. The LuaML reader gets this one addition (word, colon, word, table). This overrides the rows above on `ok` and on the operation as the first value of the table. |
| planned | Owner: LuaML is DATA ONLY. Any loop, any function, any variable or expression in a file of commands is REFUSED with the place and the reason; nothing is ever run. To change: the reader today SKIPS a function as a value (it reads as nil, crates/app/src/luaml.rs); for commands that must become a refusal. |
| planned | Owner: a FORMULA is data too, a table with the operation and its operands, not a text to parse: `mul = {"wall", 2, "thickness"}` means wall x 2 x thickness. Where a number is expected, a string is the NAME of a parameter and a table is a formula; operands may be formulas themselves. No formula text, no precedence rules, no parser of expressions. (Read by me as `height = { mul = {"wall", 2, "thickness"} }`; the set of operations: add, sub, mul, div, neg, min, max, and the usual functions, to be fixed in the specification.) |
| planned | Owner: formulas in POLISH NOTATION: the operation first, then the operands: `{"mul", "wall", 2, "thickness"}`; nested: `{"mul", {"add", "wall", "gap"}, 2}`. This overrides the form with the operation as a key in the row above. A formula and a choice (`{"star", count = 8}`) look alike and are told apart by the place: where a number is expected a table is a formula. |
| planned | Owner, on naming the things a command works on (2026-12-24, evening): (1) a command carries no hidden state: it names what it makes or changes; this is literally the window's ACTIVE thing (one) and its SELECTED things (a list): the window fills them in, the file holds them written out. (2) The first part made from a name is `Plate.1`, as agreed long ago: the number is not dropped. (3) What a thing IS and what it is CALLED are separate: "separate the part from its name in the list of building; or even: the model is one thing, the part a second, and the name of a model or a part a third". So references go to the thing (its identity), never to its name; a name is a label that can change or repeat without breaking a reference. The form of the identity in the file is still to be fixed in the specification. |
| planned | Owner: "We selected so that the tool is applied to WHAT IS SELECTED! No matter which tool." The rule for every tool: with a selection, the tool works on exactly the selected things, each where it lies in the scene (a cut drawn through two shifted instances that are both selected cuts each at its own place); with nothing selected, on the active one (the sketch is then in line with the active part: today's behaviour, which he calls right). Today a selection is ignored by pulls and cuts: that is a fault. |
| planned | Owner, correcting me: "They are instances with ONE model! If we cut the second, the hole appears on ALL instances, wherever they are." So an instance NEVER leaves its model because of a tool: what is done to one instance is done to the model and shows on every instance at the same place of the part. The selected (or active) instance only says where the tool stands: the sketch is taken in ITS position. Instances part only by an explicit command of the owner. (My sentence that the second instance "separates into a part of its own" was wrong and is withdrawn.) |
| planned | Owner: selection by a rectangle takes FACES and PARTS at once. Dragging such a mixed selection: the selected faces MOVE (the geometry of their part changes: the neighbours follow), the parts that are selected whole only change their POSITION (their geometry stays). One drag, both effects. Needs a kernel step "move faces" (the sibling of "delete faces") and the frame of 0.0.83 widened from the active part to everything in view. |
| planned | Owner: the LEFT mouse button never turns the model: a drag with it draws the selection rectangle (other modes of selecting will come later). Turning stays on the middle button, moving the view on the right one. |
| planned | Owner: the arrow of a pull (and of every drag handle to come) looks like a MODEL, not like a flat arrow: a round shaft, a cone as its head, a disc where it stands, shaded like the bodies, the same size on the screen at every zoom. (His picture of another program's handle is a reference only: never in the repository.) |
| later | Owner: a second kind of handle is allowed too: a POINT (a small ball) with ONE arrow: it means the thing can go this way and not the other. For another interface, to be added later; not part of the first handle work. (Picture: reference only.) |
| planned | Owner: the pull is ONE tool with two faces: it adds or takes away, switched by ONE click. The tool proposes by itself: where the pull runs into empty space it proposes to ADD, where there is material it proposes to TAKE AWAY. The arrow shows which it is. |
| planned | Owner, sharpening the row above: MATERIAL HAS THE HIGHER PRIORITY: if there is even a little material in the way of the pull, the tool proposes to TAKE AWAY (not "by the larger part of the area": my variant is withdrawn). With SEVERAL objects it proposes to take away too. His example: a sketch with several holes, pulled through the parts: coaxial holes appear on the SELECTED parts. |
| planned | Owner: selecting in the TREE: Ctrl + click adds rows one by one; Shift + click on a first and a last row selects all rows between them. |
| planned | Owner: the tab that is open first, by default, is MODELING, with about the tools of his picture (groups: New; Draw; Change 2D; Model; Change 3D; Construction: fillet, chamfer, draft; Utilities). The ribbon set `direct` was built after the same layout in 0.0.43/0.0.44 and is chosen today by hand; it becomes the default once every command is reachable from it too. (The picture is a reference of another program: never in the repository.) |
| planned | Owner: when the version reaches 0.0.99, make a RELEASE build: for Windows, for Linux, and for whatever else can be built. |
| planned | Owner: the preview of a .cdg is shown BOTH ways: as the thumbnail in the Windows file explorer (a small module registered with the system, set up with the file types) and inside the program (the Open window, the list of recent files). Both in version 0.0.95, so that there is time to fix them before the release 0.0.99. |
| planned | Owner (on "the sketch has neither a spline nor a parabola"): "Then fix it! Put it into the queue." Sketches get the conic curves (parabola, ellipse and their arcs) and a spline as elements of their own, exact in the kernel (revolved and extruded without being cut into arcs), with the lean/tangent tools working on them. Queue: after the thread command. |
| planned | Owner, the amphora scene (second try): the paraboloids are BLUNT, 200 mm long, their tips on the wall of the amphora, running outwards; placed densely by phyllotaxis; all of them taken away from the cylinder: the INNER body that is left (an amphora, slightly spiky) is the result. The amphora is only the guide. |
| planned | Owner: "Explain why our way is so slow while other programs subtract bodies in 0.1 s. Let us MEASURE EVERY FUNCTION that is called and at the same time look at the solutions of other CAD programs. Our program must be FAST; we can find all intersections ANALYTICALLY, can we not? Into the queue." A profile of the boolean per function on real cases (the housing, 500 cuts of the spiky amphora), a study of how other kernels do it (verified by the lead), then the rebuild: the proof must not mesh and measure the whole body after every cut, an older cut is not made again, closed-form intersections wherever the pair of surfaces has one. First measure (0.0.87, 49 cuts on a body of 800 faces): the cut itself 0.1 s, the proof of the result 0.86 s, an older cut repeated in vain 0.63 s, meshes 0.22 s. |
| planned | Owner (on the 500 hidden tools left in the tree of the spiky amphora): "I thought you APPLY them; after applying they have no influence on the model of the blank. In principle everything can be done with ONE tool, moving it." A cut can be APPLIED: it becomes a step of the part that no longer depends on the tool row (the tool may be moved, changed or deleted afterwards; the part stays cut). One tool applied at many places is ONE step with the list of places (one tool row or none in the tree, not one row per place). Today every cut is live (the tool stays a row and the part follows it); that stays as the other way, the owner chooses per cut. |
| planned | Owner, on how an applied cut is kept (the lead offered: the recipe of the tool / the finished body of the tool / only the result): the step keeps the FINISHED BODY of the tool, like a body from STEP; the shape is not changed afterwards through the tool: "For this we made the function that deletes any face": a cut that is not wanted any more is taken out by deleting its faces, and made anew. |
| planned | Owner: "Blender has a tool for setting a PROFILE, smooth or broken; the side profile of a vase, for example, should be set like that." The Vase panel gets an editor of the profile curve: points dragged with the mouse, each smooth or a corner, the table of numbers stays beside it and both show the same; the radius at any height is read there. |
| standing | Owner, on holes through the wall of a vase: "Technically it works, but do NOT do it in vases: the spiral contour of the outer shell will not be a closed spiral line." Vases that are delivered, examples and guides have no holes through the wall; the program warns when a cut opens the wall of a vase (the vase mode of a slicer breaks there). |
| done 0.0.89 | Owner: "Add guides/vase.md with pictures to GitHub." guides/vase.md and vase.ru.md with pictures made by the program itself. |
| planned | Owner (a hollow vase gave an STL of 70 MB by default): "We need TWO settings of the STL export: the deviation from the CONTOUR and the deviation of the ANGLE. It need not be exact; keeping the TOPOLOGY is preferred." The STL export is steered by a largest distance from the true surface (mm) and a largest angle between neighbouring facets (degrees); the regular net (rings and columns that follow the shape) stays and wins over meeting the two numbers exactly. They replace the default "a hundredth of the size". |
| planned | Sketch geometry (docs/research-sketch-geometry.md), the owner's three answers: (1) choosing one of several tangent answers: BOTH modes: the words `side` per touched thing + `turn`, and a stored point `near`; (2) BOTH modes: a thing keeps what it was built from and is rebuilt in order, and a thing computed once (plain numbers, no ties); (3) the words: `segment` for the piece and `infinite_line` for the endless line; there is NO bare `line`: no word with two meanings. |
| planned | The screen (owner, first run of 0.0.80 on his Windows): the detail of the triangles on the screen is PER PART and relative to the zoom: by the part's own size on the screen; a small part does not have to be detailed; what is not seen at all (outside the window, hidden) is not computed until it is seen. Settings view.mesh_*. A file opened by double click goes to the window that is already open and is ADDED to its tree (settings app.one_window, files.open_into). |
| planned | Owner, 2026-12-24: (1) a saved file says who wrote it: CADaster, its version, the FORK (an inner name, one constant), and the days since the first start of this installation; nothing about the person or the machine. (2) A face under the mouse says what it is and its numbers (a torus: main and minor radius) and, when a step with parameters made it, those parameters (fillet radius, chamfer size ...). (3) A view mode that shows the mesh topology (the triangles the STL gets) right in the program. (4) Fillets and chamfers must not get a much denser mesh than the chord needs. |
| standing | Owner: a model that is handed over has NO sketches left in its tree: "delete them after the end of the building" (`delete row Sketch.N` after the last step; the body and its history stay). Holds for every example and every model a worker delivers. |
| planned | Owner: any selected surface, or a set of selected surfaces, is deleted by one key press (Delete). It is NOT an edit of an earlier step but the RECORD OF A NEW ONE, and it works on a body read from STEP too: click a hole, Delete, the hole is gone; frame a cutout, a bump, a rib, an edge and delete it. "This is the basic algorithm of editing: anything can be deleted." The neighbours grow on their own surfaces to close the gap; what cannot be closed is refused. (My first reading, to remove the step that made the face, was wrong and is withdrawn.) |
| standing | Owner (after slicing the gauge pod): the START and the END of a thread are ALWAYS finished: a relief groove (undercut), or a thread runout, and where the thread runs into an end face a chamfer (starting below the root on an outside thread, beyond the groove bottom on an inside one). A thread that ends in a step is a fault. The thread command to come makes these by default; a thread built by hand gets them too. |
| standing | Owner, for printed (FDM) parts: an INNER corner is a stress concentrator, above all between the layers: it gets a chamfer (or a generous round), never a sharp corner and not a token R0.5: the corner of a relief groove to a flange, the blind end of a hole, a step in a bore. Holds for every part built for printing and for the checks of the printed-parts add-on to come. |
| planned | The STL of a vase must have a clean mesh: even triangles in regular rings and columns, no long slivers, no fans over the bottom (measured on 0.0.76: edges from 0.14 to 73 mm in one file, aspect up to 44, up to 16 triangles at one corner). |
| planned | A body used as a cutting tool is not drilled by fasteners (my default, owner has not answered); export of a part with a failed cut is refused unless the command says `anyway` (setting export.failed_cut). |
| later | Chamfers and fillets are additional PARAMETRIC changes of a part: they lie on top of the body with their own numbers (which edges, size or radius), can be changed or removed afterwards, and the body under them stays as it was. Not now. |
| planned | Smooth scale of the interface: a general factor, a factor per part of the window (ribbon, tree, ...), and a separate font factor per part. |
| planned | Fonts: a list of system fonts, the first found is used, the built-in pixel font last. |
| planned | A second window with a console, opened by a button; MCP is shown in the console. |
| planned | What does not move is not redrawn. |
| planned | Locale files that can be added later (as in Factorio); command words are not locale. |
| planned | The manual is called GUIDE (shipped 0.0.44). |

## Sheet metal

| version | decision |
|---|---|
| 0.0.14 | Sheet metal is the first add-on. |
| 0.0.27 | Flanges on single sides; gap 0.2 between neighbours (example 2000 x 400); partial rims; the shortest or longest rim wins by rule. |
| 0.0.31 | Slits beside a short rim with widths from the standard; a box from a block. |
| 0.0.32 | L and Z flange tools; numbers can be typed. |
| 0.0.33 | The sheet settings file lives in the folder of the add-on. |
| 0.0.48 | A smooth unfold animation, 1.2 s, a setting, can be switched off. It is only a skin on bones: exact are the two end states, flat and folded. |
| 0.0.48 | Without a graphics card only the wireframe moves; with one, the normal coloured view. |
| planned | A hole stays exact in the flat pattern and is shown with splines in the folded model; when it becomes possible both are exact. |

## Add-ons and standard parts

| version | decision |
|---|---|
| 0.0.44 | The sheet tab comes from an optional add-on; with the add-on off it is absent. |
| 0.0.48 | Add-ons are on by default; every combination of add-ons on and off is tested. |
| 0.0.48 | Standard parts are many library add-ons (not everyone needs bearings or pneumatic cylinders). |
| planned | A project holds finished 3D models; the library is needed only when a part is generated. Reuse is by instances. |
| planned | A list of numbers; each number is one execution of a part: standard, size, material, coating, strength, accuracy and so on. Hence: instances and executions. |
| planned | Replacement of standard parts by others: one, several, all, all except. |
| planned | Standard parts exist only as instances; a special command makes an editable copy. |
| planned | A hash of parts to find exact copies, so that instances are possible more often. For the owner's own parts the program offers, it does not link by itself. |
| planned | Every part and every assembly has its own coordinate system; assemblies can be instances or copies too. |
| planned | A part says where its front, its top and optionally its right is, and where its zero point is. L, B, H follow: L along X, H along Y. |
| planned | Two coordinate systems: the true one that never changes, and the working one that the program works with as the only one. |
| planned | In which coordinates files are exported is a setting. |

## How the work is done

| version | decision |
|---|---|
| 0.0.20 | Work is given to sub-agents in parallel; the strongest model only where needed, simpler ones for simple work and search. |
| 0.0.44 | A changelog in English and Russian. |
| 0.0.45 | Reference pictures of other programs are never published. |
| 0.0.47 | The STEP reader grows in stages with a report after each: planes; + cylinder; + cone; + ellipse edges; + spline edges; + sphere and torus; + spline surfaces. |
| 0.0.48 | One build instead of many. |
| 0.0.48 | Sub-agents get narrow tasks, not the whole project; after a task each is asked what would have made it easier. |
| planned | Every operation that takes more than a second is investigated: something silly is being done there. |
| planned | A hierarchy of functions: atomic ones at the bottom may be added but not changed; the callers of a function are listed in its comment (generated by a script). |

## Licence

| version | decision |
|---|---|
| 0.0.49 | Up to version 0.0.99 the project is open source (MIT or Apache 2.0). From 0.0.100 the source stays open, private use stays free, commercial use needs a paid licence from the owner; forks stay open and keep the owner's fee. The text is published with 0.0.49. Payment is a matter of conscience; the fee passes to the heirs; the price may change with a later version (perhaps 2 euro from 0.0.200). |
