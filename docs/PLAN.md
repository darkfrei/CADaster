# The plan of CADaster

Everything still to be done, grouped by meaning. Inside a group the items stand in the order to build them.
The lead keeps this file up to date; the reasons are in DECISIONS.md. Written 2026-12-27.

**How to read.**
- Numbers like B7 are the owner's requests of 2026-12-27; "old 18b" is a row of the earlier plan. The table at the end
  maps every request.
- **Size:** S = hours, M = a day, L = several days, XL = a project of its own. Sizes are estimates.
- **Who:** S = Sonnet, O = Opus (one of each at most, both at medium effort, G2).
- **Today** says what exists now and how it was checked: (run) = tried in 0.0.99 pre 3 without a screen,
  (code) = read in the source, (docs) = read in the guide or commands list, (assumed) = not checked.

## Running now

| What | Who | State |
|---|---|---|
| **A1. `.cdc` = CADaster Code**: a new file kind in Lua. You write it, comment it, run it, look at the result. `.cdf` stays a list of commands. It can run commands and `.cdf`/`.cdc` files, has parameters, handles and formulas, runs safely (no files, no system), and writes ordinary commands into the log. | O | The command table, handles and parameters are built and tested in the worker's copy; the Lua part and its tests are being written (2026-12-27 evening) |
| **Fault: two-spiral vases** that fail at heights where whole sections coincide. The plainest one (5 lobes, golden ratio) is a pair in 0.0.99 pre 3, not one body. | O, paused | Cause found; with finer walls 2 of 120 random pairs still refused. Goes on when the Opus place is free |
| **Packet 1: the window faults the owner hit** (B2, B7, B13, B4, B10, B19, B17, B1, `ribbon list`, wheel and hover on the tabs). No version of its own: it goes out as a packet. | S | PAUSED a few minutes after its start (2026-12-27): the owner wants the plan finished and put into the right order first; the copy and its first build are kept |
| **This plan**, the quick wins (docs/quick-wins.md) and the checked answers (docs/answers-2026-12-27.md) | S | first version 2026-12-27, being finished and put into ONE order of steps (the owner's word: first the plan, then its order, then along it); the lead checked four of the answers by its own runs (thread in STL and STEP, MCP with no screen, middle click, no command for one sketch line) |

## Next packets

One packet is for one worker. Architecture debts (group P) that should be closed first are named for each.

### Packet 1: the faults and the quick wins (Sonnet)
**Debts first:** P2 (one change note per work) and P3 (the note for workers brought up to date): both closed by the lead on 2026-12-27.
P8 (`ribbon list`) is done inside this packet.

B1 delete a sketch line; B7 arcs in open lines and no closing by itself; B2 the set list opens at its button;
B4 switch the axes off; B13 the Move tool takes a sketch; B17 the export says what happens to the thread;
B10 hide the size numbers; B19 "New sketch" in the group New; and the first rows of quick-wins.md.

### Packet 2: sketching (Sonnet)
**Debts first:** none needed beyond packet 1.

B3 two endless lines through the origin; B5 U, V and angles; C8 lines with a direction; C5 project onto the sketch;
trim, extend, corner round and corner cut in 2D; helper circles and points; the sketch page study B8.

### Packet 3: the direct modelling tools (Opus, after `.cdc` is merged)
**Debts first:** P1, P4, P5 as ONE work before this packet (nothing else can be merged while it runs). These tools add
new panels and keys, which is exactly where the collisions happen.

C2 move by a frame (the main tool); C7 place by faces, points and axes, with E2 the smooth step; C3 check all kinds of
rounds; change radius, align, copy and paste of faces.

**After these:** the look of the window (B20, B18, B9, B14, B16, B11, B12). The lead may swap it with packet 2 if the
look matters more to the owner.

## A. Faults first

| Item | What it is | Today | Size | Needs | Who |
|---|---|---|---|---|---|
| B1 | A selected line or circle of a sketch is removed by Delete (and by the scissors). The outline it belonged to stays as open pieces. | Fails (run): line lights up, Delete says "nothing is selected". No command removes one line (docs, code); only `clear`. | M | a new command; what happens to sizes on the line | S |
| B7 | The line tool: arcs also in an OPEN chain; nothing closes unless asked. | (run) a middle click counts as Enter and closes the outline; an open chain with an arc is refused; "Arc on" as first piece is refused. (code) the tab "Arc on" is remembered for the next line. | M | open chains with arcs in the command and the file | S |
| B13 | ONE tool moves anything: sketch, part, assembly, mesh, later single lines and faces. | (run) Move refuses a sketch clicked in the view; it takes it only from the tree. Lines are dragged with Select, faces by their own drag. | S for the sketch, M for lines and faces | - | S |
| B2 | The list of ribbon sets opens at its button. | (run, code) opens under the whole ribbon and cannot be dragged higher. | S | - | S |
| B4 | The world axes can be switched off. | (code) always drawn; the button View > Show > Axes says "not built". | S | - | S |
| B10 | The size numbers of a sketch can be hidden. | (code) always drawn inside a sketch; button "Sizes" says "not built". | S | - | S |
| B17 | Export of a threaded standard part shows what will be written: real thread or smooth, angle, clearance. STEP says that the thread is not written. | (run) STL writes the real thread by itself; STEP is smooth; only a few words in the status line say so. | S | - | S |

## S. Sketching

| Item | What it is | Today | Size | Needs | Who |
|---|---|---|---|---|---|
| B3 | A new sketch at the origin has at once two endless helper lines, level and upright, through the origin. | (run) no such lines; grid and world axes only. Endless helper lines exist (`aux`). | S | a setting to switch it off | S |
| B5 | Coordinates of a sketch are U and V; angles: 0 right, 90 up, -90 down. | (run, code) fields are called X, Y. Angles already count this way from the X of the sketch (setting `sketch.typed_angle axis`; `last` counts from the line before). Whether commands and messages should say U, V too must be fixed. | S (names in the window), M (everywhere) | - | S |
| B19 | Group New holds "New sketch": press it, then choose how and where to lay it. | (docs) "New sketch" exists in the set "default" (tabs Sketch, Model) and in a corner of "direct"; not in the group New of "direct". | S; M with the ways "3 points", "parallel at a distance" | - | S |
| B8 | Study how the reference sketches and take what is better. | The lead keeps a private note that sorts the reference pages (we have / could be built / not ours). | S (study) | - | S |
| new | 2D change tools: trim, extend, split, make a corner; round or cut a corner; turn, mirror, scale, copy lines. | (docs: ribbons-check) all "not built" in the set "direct". | L | B1 | S |
| new | Helper circles, helper points, bisector; rectangle by 3 points; circle touching two lines; arc by centre and ends; spline by control points; slot; point. | (docs) "not built". | M | - | S |
| C5 | Projection onto the active sketch: a clicked point, edge or outline of a part or of another sketch falls square onto the plane, as real or as helper lines. | (docs) "Project" is "not built". The section of a mesh into a sketch exists (`mesh.section`). | M for points and straight edges, L with all curves | - | S, curves O |
| C8 | Sketch lines have a direction (from, to) that is seen and used. Axes of holes, bolts and round things have a direction too. | (assumed) lines keep two end points but no direction is shown or used. Cylinders have an axis in the kernel (code). | M | design: what uses it (E1, C7 flip) | O designs, S builds |
| old | Draft, loft and sweep follow sketches that changed; offset, text and tangent pieces stay linked ("live sketches"). | (docs) computed once; a sweep does not follow. Owner: later, after the release. | L | - | O |
| old | Sketch refusals: an open text sketch shows a size on every side; no command draws an open arc; a text pulled as a new body makes one part per piece. | (docs: old plan) | S each | B10 helps the first | S |

## M. Selection, moving, direct modelling

"Direct" means: you change the shape itself, not the history of how it was made.

| Item | What it is | Today | Size | Needs | Who |
|---|---|---|---|---|---|
| C1 | Selection as the reference teaches it: by type, by rule (all holes of this size, tangent chain, from a seed face up to border faces), a selection list, repeat last selection. Rules worth copying: same surface kind, parallel or square, same axis, equal radius or chamfer; all or this part. | (docs) click, Ctrl, Shift, frame both ways, tree ranges. No filters by rule. The pages are sorted in the lead's private note. | L | edges and corners selectable | O |
| old 0c | The right click depends on what is under the mouse: face: pull, move, shift along its normal; edge or corner: move; always "select part, model, assembly, higher assembly". | (docs) a tool menu exists (Cut, Move, Pull, Sketch on it, Measure ...); shift and the "select" group are missing; edges and corners are not selectable for moving. | M | - | S |
| C2 | **The main tool:** drag a frame over part of a model, all inside is taken, pull an arrow by a typed distance, the rest stretches. As the page describes it: the box takes faces or whole parts; where some parts cannot follow, each says why. | (docs) a frame selects faces and "move face" moves whole faces; neighbours follow. No stretching of a cut-through part; "Stretch" says "not built". | L | M-kernel: move a set of faces with their neighbours for all face kinds | O |
| C7 | Place a part by faces, points, axes (the full list of 26 ways is in answers-2026-12-27.md), with flip and distance. Puts once, keeps no tie (E1). | (docs) Move by arrows, numbers, Fix and Join on marks. "Place by faces" is "not built". | L | E2 | S (window), O (tangent, gears) |
| E2 | A placing or a relation is done in small steps with a 0.3 s animation, so it never jumps through a wall to the far solution. | none (code: only the sheet unfolding is animated) | M | C7 | O |
| C3 | All kinds of rounds of the reference page work with us: check each, list what fails. Kinds to check: constant radius, variable radius, a round that stops without running over, end on a tangent face, sharp edge, into an existing round. | (docs) straight and round edges, chains, mitred corners; NOT three rounds meeting in a rounded corner, more than 3 edges, free-form deck edges, changing radius, face-to-face round. | S to check, XL to fill all | kernel | O |
| new | Change on faces: radius of a cylinder or round, turn a face, replace a face, align, copy, cut and paste of faces or a whole boss/pocket, scale. | (docs) all "not built" in "direct"; move, offset and delete face work. | L to XL | kernel | O |
| new | Pull: add / cut / new body and chosen regions in the menu of "direct"; Remove "through everything". | (docs) grey there; the Extrude panel has them (run). | S | - | S |
| old | Selection modes for the left button; a one-way handle (a point with one arrow). | none | M | - | S |

## W. Window and look

| Item | What it is | Today | Size | Needs | Who |
|---|---|---|---|---|---|
| B20 | Not flat: everything that can be pressed looks pressable without the mouse on it; the ribbon tabs light up under the mouse; the darker style of the owner's mock-up and the sheet of all tabs as the model for the design (icons stay drawn as lines). | (code, run) flat buttons; no hover light on tabs (owner). | L | a short look sheet agreed first | S |
| B18 | Every tool panel: its ways as tabs at the top; moved by its top left corner, sized by its bottom right corner; place and size remembered per panel. | (run) many panels already have their ways as buttons at the top (Line, Hole, Properties, Distances, Array, Place, Lists). (code) LISTS and Settings can be moved and sized; tool panels are fixed at the right. | L | P1 helps a lot | S |
| B9 | Ribbon tabs: change order, hide, delete your own. | (code) only by editing the file, or unticking every button (answers-2026-12-27.md). | S | - | S |
| B14 | The mouse wheel over the ribbon tabs switches the tab; one setting turns only THIS direction round. | (code) the wheel only scrolls the strip when tabs do not fit. | S | setting e.g. `mouse.tab_wheel normal|inverted` | S |
| B11 | Pull preview: the new body GREEN, nearly solid, the edges of the pulled face seen through it. | (run) the body is grey. The hatching marks which regions are taken (code). | M | see-through drawing (same as B12) | S |
| B12 | A part can be see-through: set in the part, and for one place in an assembly. | (code, assumed complete) no transparency of bodies. | M; L with correct order on both ways of drawing | E4 for the assembly value | O |
| new | The set "direct" fits a narrow window (groups fold into one button); long tips wrap; grey menu lines say why on hover. | (docs: ribbons-check) 1593 px needed at 1200 width. | M | - | S |
| old 12 | The set "direct" brought up to date, tab Modeling open first; later it becomes the default. | (docs) seen on the owner's screen: Sheet Metal open first. | S + the grey buttons | - | S |
| new | View tools: pan, turn, zoom, zoom window buttons; view at a face; view centre; keep and recall named views; second view. | (docs) "not built". | M (second view L) | - | S |
| new | Show: edges, hidden edges, wire, shaded, sketches, helper lines. | (docs) "not built". | M | - | S |
| E6 | A camera with a focal length (perspective), and a "camera + photo" object in the scene to compare a photo with the model and rebuild from it. | (docs) perspective "not built"; pictures under a sketch: "Add image" not built. | M perspective, L photo object, XL rebuild from photo | E4 | O |
| old | Redo. Recent files list. Picture to the clipboard. | (code) Redo says "not built"; no recent list. | S, S, M | - | S |
| old | Interface numbers: only 67 shared ones are in the table; panel heights and tints are still written in code; wider panels do not stretch. | (docs: old plan) | M | B18 | S |

## T. Settings

| Item | What it is | Today | Size | Needs | Who |
|---|---|---|---|---|---|
| B16 | The Settings window has a TREE of pages: e.g. Materials; Standard parts > Bolts > ISO 4017, ISO 4762; Nuts; ...; Program; Look. | (code) one flat list: Materials, tables of add-ons, Program, STL, Ribbon, Look, Add-ons, Numbers, Interface, add-on settings, then one page per norm. | M | - | S |
| old | The page with 1273 numbers was never looked over by eye; nobody tried what each does when changed (0 or huge may hang). | (docs: old plan) | M | - | S |
| old 18c | Tune the default numbers before the release so that all examples and vases build; each change with its reason; a file never needs private numbers. | (docs) partly done in pre 1. | M | - | O |

## C. Scripts, commands and tutorials

| Item | What it is | Today | Size | Needs | Who |
|---|---|---|---|---|---|
| A1 | `.cdc`, see "Running now". Then: a panel "Code" with the error line marked, output, Run again, reload when the file changes; a tool for Claude; five examples; a chapter in the guide. | in work | L | - | O |
| new | After `.cdc`: saved sequences of actions as named scripts (record what was clicked, save, call from another script with values). | (docs) `macro` files of commands exist (`clear-sketch`); no recording. | M | A1 | S |
| new | `ui` commands and a clock in `.cdc`, so a script can show the window being used (the first worker only reports on it). | (run) `--run` already has click, drag, key, shot, `ui <id>`. | M | A1 | O |
| A2 | **Showing scripts** for presentations: the window opens, pressed buttons light up, a drawn cursor moves, tabs open, tools are chosen, values typed, up to the finished model. With a short text bubble, pause, next, stop. | none. The scripted clicks exist but jump, with no cursor and no timing. | L | A1, the `ui` space, `ribbon list` (P8) so a script names a button, not a pixel | S after O's `ui` |
| A3 | Tutorials like the reference's first projects, each as such a script: a locked block; change it; a tangent model; position parts; reorganise an assembly; reuse a model for a new product; a drawing from a model; a model from an imported drawing; an exploded view. | written lessons with pictures exist in guides/ (nine, docs). | L (six can follow A2; the drawing ones need group R, the exploded view needs E) | A2, C2, C7, R | S |
| A5 | Claude can use CADaster from its start, silently, no window. Add a button "Connect to Claude" that registers it; try it with a real assistant; later: the open window as a server over a local address. | (run) `cadaster --mcp` works with no window; Claude starts it itself once registered (answers-2026-12-27.md). (docs) "not yet with a real assistant". | S (button, guide), M (server) | - | S |
| old 17 | Command form `space:verb { name = value }` for every command (stays readable; `.cdf` keeps the old words). | stage 1 built; rest inside the `.cdc` work | M left | - | O |
| old | A refused line: the script must not go on and save a half part under the full name. | (docs) `--run` now exits 1; `--run-strict` stops. Saving after a refusal is still possible. | S | - | S |
| old | `--open` alone sets no exit code; a line of 150 kB cannot be given to `--run`; `view fit` fits the active part only; `step file ... row` writes in the sketch frame without saying. | (docs: old plan) | S | - | S |
| old | Docs: commands.md head says 0.0.35; it still lists the old words `bolt`, `nut`, `stl <file>` that the program refuses now (run 2026-12-27: "it is: fasteners.bolt", "stl file ..."); Russian guide and commands far behind; guides gone through again with new pictures (old 11). | (docs) | M | - | S |

## D. Data on parts: numbers, tags, dimensions

| Item | What it is | Today | Size | Needs | Who |
|---|---|---|---|---|---|
| D1 | As many NUMBERERS as wanted. A numberer is a rule that gives the next number. Every part gets one; projects have their own kind; inside a project every assembly and sub-assembly has its own. The project number and the article number of its top assembly are different things. | (docs) a part has an article number typed by hand (`part set article`); rows get names with a running number. No numberers. Owner earlier: the team sets article numbers. | L | a design: where numbers live (project, library), what happens on copy and delete | O designs, S builds |
| D2 | TAGS, standard and your own, on faces, models, parts, assemblies, assemblies inside assemblies. A tag is carried by the part OR by the assembly that describes it (the same part counts in one assembly and not in another). "Show only tag G1"; centre of gravity of only those. | none. A centre of gravity of chosen parts: (assumed) not there; mass is (`parts`). | L | E4, D3 | O |
| D3 | Groups of faces as one thing (a thread = the cylinder and its two chamfers) with one or more main tags. | (code) a thread tag sits on one cylinder or hole. No face groups. | M, L to keep them through changes | stable names of faces in the kernel (they can move when an earlier step changes) | O |
| D4 | Dimensions in 3D on faces and groups: distance, angle (four ways), coordinate and chain from a base, radius, diameter, slots, tolerances, datums, rounding of values, light up what a dimension refers to. They later appear on the drawing. | (docs) measuring only; nothing is kept. Research on drawing rules: docs/research-drawings.md. | XL | D3, stable names | O |
| old | Parts list: more columns, welded assemblies, library tables. | (docs) `parts` gives the list. | M, L, M | - | S |
| old | Pre-drawings: a part carries views with dimensions already placed; the flat pattern too. | none | part of R | D4 | O |

## R. Drawings (H1)

| Item | What it is | Today | Size | Needs | Who |
|---|---|---|---|---|---|
| H1.1 | A drawing is a document of its own that opens IN THE SAME WINDOW (a switch or tab between model and drawing) OR IN A SECOND WINDOW beside it. | (code) one window per folder setting `app.one_window`; no drawing document. | M (same window), L (second window) | design of the file and of "two windows, one project" | O |
| H1.2 | Sheet with frame and title block; views from the model (front, top, side, corner), hidden edges, section, detail; scale. | none. (docs) research-drawings.md lists the ISO rules and ways to remove hidden lines. | XL | exact outline and hidden lines in the kernel | O |
| H1.3 | Dimensions on the drawing from D4, and added by hand; views follow the model; a lost reference is shown, never silent. | none | L | D4, H1.2 | O |
| H1.4 | Export PDF and DXF; bend table for sheet parts. | none | L | H1.2 | S |

## E. Assemblies, relations, motion

| Item | What it is | Today | Size | Needs | Who |
|---|---|---|---|---|---|
| E1 | Ordinary placing stays free: a part lies where you put it. A special mode "active relations" holds ties that move parts together. | (docs) only Fix and Join by marks make a part follow. | (rule) | - | - |
| E4 | An assembly holds what is NOT in the parts: sets of relations (one active), parameters, all it says about its parts. Parts mostly stay unchanged and can be PROTECTED against editing and overwriting. | (docs) assemblies are folders with a position; no protection (there is a file `protect.rs` for another purpose: assumed). | L | file format design | O |
| E1r | The relations themselves: distance, angle, coincident, square, parallel, tangent, symmetric, fixed, rigid; exclude/include for clashes. Each solved step by step (E2). | none | XL | E4, C7, E2 | O |
| E3 | Inside one part: parametric symmetry, and ties between faces (distance, coincident, parallel, angle, tangent, square, radius, diameter, cone angle, chamfer). "Fixed" is a setting of these tools. Motion ties: gear, rack, cam, screw. | (docs) none. Mirror of a part exists. | XL | E1r, D3 | O |
| E5 | The upper assembly changes some things of inner parts without changing their files: the length of a protected pneumatic cylinder; springs and rubber that stretch or squash. | none | L | E4, F1 | O |
| new | Motion: drive one value and watch (animation of relations), stop at a collision, show clashes of parts. | (docs) sheet clashes only (`sheet.clashes`). Kernel has a clash spec (docs). | L | E1r | O |
| new | Exploded view, stored states (configurations). | (docs) "Explode", "Configurations" say "not built". | L | E4 | S |
| old 14 | Live cutting tools of a part stand in a tool assembly of their own (can be used in several assemblies). | none | M | E4 | O |
| old | Bolted joint as one ghost object (bolt, washers, nut and their holes), bolt length chosen by itself. | none | L | E4 | O |
| old | Recognise standard parts, joints and their holes when a STEP is read (proposes, never changes by itself). | none | L | - | O |

## K. Modelling tools and the kernel

The kernel is the part that computes the shapes.

| Item | What it is | Today | Size | Needs | Who |
|---|---|---|---|---|---|
| old | Cut a part by a plane; mirror in any plane. | (docs) only xy, xz, yz; no cut by a plane. | M | - | O |
| old 16 | Thread command with finished ends (relief groove, runout, chamfer at an end face); standing rule: a thread never ends in a step. Test: the owner's own threaded parts (not published). | (docs) thread tag, and a real thread only in the STL of standard parts. | L | - | O |
| old | A simplified bolt marks its threaded length with a second colour in STEP, and this is read back. | none | M | - | O |
| old 13 | A layout of many places by a LAW (phyllotaxis, rings and columns, spiral), depth by a law; for arrays and "one tool at many places". Then re-make the amphora and the dimpled vase. | (docs) arrays: line, grid, around, helix, edge; places listed one by one. | L | A1 may give the same by a loop: decide first | O |
| old 15 | The vase panel gets an editor of the profile curve (points dragged, smooth or corner). | (docs) numbers only. | M | B18 | S |
| C4 | Surfaces: a skin over a net of curves; a cap over profiles; loft shaped by TANGENTS with a weight or by itself. The page asks for curves that meet, without self-crossing, and offers touching, tangent or curvature joins. | (docs) loft through sketches, smooth or ruled; no tangents, no nets. | XL (tangents alone L) | spline surfaces work in the kernel | O |
| old | Surface tool: close holes and reshape surfaces and meshes; the way out for a refused STL. | none (`mesh.holes` lists the holes) | XL | C4 | O |
| C9 | Wall thickness check: flat cuts at equal steps, places too thin or too thick in red, a list (answers-2026-12-27.md). | none; one section view exists. | M | section with several planes | S |
| old 18 | Faster booleans (a boolean joins, cuts or crosses two bodies): closed formulas for more pairs; what still goes one by one. | (docs: speed-booleans) | L | P6, P7 first | O |
| old 18b | STL to part, step 2: cylinders and holes, then straight rounds, then tori; chamfers as a label. | (docs) flat faces only. | XL | - | O |
| old | Fast previews everywhere: where the exact body takes over 0.3 s, show a rough one first. | (docs) two-spiral vases only. | L | - | O |
| old | Gears: flank as one spline face; coarser default tolerance; print and run a pair; teeth that do not fit; keyway and rounds on slanted teeth. | (docs) spur, helical, herringbone. | M each; spline flank L | release | O |
| old | Multi-fillet; hatch patterns; named parameters and formulas in the window; parametric mirror. | (docs) `fillet`; parameters come with `.cdc`. | L, M, M, L | A1 | O/S |
| F6 | Sheet metal: how a bend ends and how two bends meet: relief rectangular, round, none; corner relief rectangular, smallest rectangular, smallest round, joined V, joined V by a spline, mitre, mitre spline. | (docs, code) flanges with level and corner gap; no relief kinds. | L | - | O |
| new | Sheet: hem, offset flange, punch, stamp, bend on a line, level walls, remove flange, several unfolds, cost estimate. | (docs) "not built". | XL all; each M to L | F6 | O/S |

### Known faults of the kernel and the program (kept from the old plan, all (docs: old plan))

| Fault | Size | Who |
|---|---|---|
| Tolerant booleans: corners of leaning pulls off by up to 8e-6 mm; bodies differing by 1e-6 to 1e-5 refuse again. Much is mended by the precision of zero; the two-box case still needs four numbers raised together. | L | O |
| Mirrored vases still refused: two arcs meeting at the peak of a lobe; arcs centred on the axis; outlines 1.7e-5 mm apart; contact only along a line or at a point; flat overlaps beside round walls. | L | O |
| Two spirals: a drawn section with arcs on the axis; two sections that nearly coincide under the rim; long times (24 lobes 52 s). Not tried: saved .cdg, later cuts, a slicer. | M | O |
| Unions of twisted vases take 5 s to 5 min with no progress; a twist of 360 degrees gave no answer in 500 s; a refusal can take 266 s; after it `prove` calls the half body sound. | L | O |
| `cut` of a plain mirrored pair is refused; a twist of 0.1 degree over 100 mm and a section almost at a flat end are refused; 25 pegs on a twisted ridge refused (mesher). | L | O |
| A round over a corner beside an arc is refused; fillet between two free-form walls refused (chamfer works); long tangent chains and more than 3 edges at a corner refused. | L | O |
| `shell` refuses free-form faces and a round between open face and wall; `offset` refuses splines and ellipses; history calls a shell "cut by a shell". | M | O |
| Delete face: wide ledges of the first boat still refused (needs a new wall or a loft); a ring out of the middle of a dimple refused. | M | O |
| A draft over splines or ellipses refused; a hole on a slanted face must start a little outside. | M, S | O |
| Crash: `rect; extrude; select row Part.1; undo; shot`: the command `undo` keeps a selection of a removed row. | S | S |
| `Skin::locate` misjudges a point beyond the rim of a leaning cylinder. | S | O |
| `measure distance` says 0.000036 for parts 0.000005 apart; `measure size` of a 8 mm cylinder says 8 x 7.99 x 10; `measure lean` on a united vase tells only the first part; wrong words in Angle; the background proof uses the program's numbers, not the model's. | S each | S |
| lines and arcs from `mesh.section` are not exactly tangent; `measure compare` aligns nothing; `picture file` draws no meshes and ignores `view top`. | M | S |
| STL recognition: touching parts from `stlall` refused as one mesh; corners up to 0.00003 mm off; a huge part writes 5.8 MB into one log line. | M | O |
| Geometry numbers still bare in the app (a 1500 ms budget can change results on a slow machine). | S | S |
| The four edited-in-place functions of 0.0.90 and those of the sweep work: see P9. | - | - |

## F. Add-ons (parts of the program that can be switched off)

| Item | What it is | Today | Size | Needs | Who |
|---|---|---|---|---|---|
| F1 | Standard springs, rubber elements solid or hollow, rubber suspension units (a square bar turned inside a square tube, held by rubber cords). | none; add-ons today: sheet, fasteners, bearings, profiles, vase, gears, pins (run). | L | data from makers; E5 for squashing | S |
| F3 | A children's construction set with beams, pins and plastic gears, on a large grid (bricks about twice the usual size) so it prints easily. | pins and gears add-ons exist | L | print clearances tried on the owner's printer; A4 | S |
| F4 | Robotics: motors, servos, their mounts, joints with limits, an arm that can be posed. | bearings, gears, profiles exist | XL | E1r, F5, F1 | O designs |
| F5 | CABLES: lay a path through points and clips, find the length, fasten it. In animation a cable moves by its stiffness, length and smallest bend (no physics). | (docs) sweep along a path gives the shape of a fixed cable only. | XL | paths in space, E1r; clips as standard parts | O |
| F2 | Circuit boards: generic parts (cylinder, small outline, block, can, DIP) in a few sizes; read and write board files (IDF). | none | L | E4 | S |
| old | Add-on for printed housings. | none | XL | scope first | - |

## X. Example models (A4, in the program's own words, no reference pictures)

Each one is a test of the tools and later a showing script.

| Example | Needs | Size |
|---|---|---|
| Plastic toys and simple parts, moved step by step (quasi-static: every position is solved as if at rest) | M, C7; motion needs E1r | M models, L motion |
| Print-in-place folding hanger with gears (printed already assembled) | gear add-on, clearances, clash check | L |
| Small engine with blower on a frame | profiles, loft, C7 | L |
| Door closer with its arm | E1r, F1 | L |
| Mechanism with bevel gears, links and screws | bevel gears (not built; docs list spur, helical, herringbone), E3 | L |

## I. Files and exports

| Item | What it is | Today | Size | Who |
|---|---|---|---|---|
| B17 | see group A | | S | S |
| new | Real thread also in STEP (as an option). | smooth only (run) | L | O |
| old | Reopening a .cdf computes every union again (175 s for one vase): keep the finished body. | (docs) .cdg keeps bodies | M | O |
| old | A union .cdf is 60 to 80 kB (tool body embedded); a huge log line for recognised meshes. | (docs) | M | O |
| old | The program writes settings, logs and folders beside its own file (must change for an installed program). | (docs) | M | S |
| old | OBJ export, with quads only if asked. 3MF, IGES, DXF: only if wanted. | STL and STEP (docs) | M | S |
| old | `tools/check_step.py` prints volumes off by up to 7 % on some vases; large STL of spline vases. | (docs) | S, M | S |
| old | Explorer previews were never run on Windows. | (docs) | S (owner tries) | - |

## L. Release and licence

| Item | What it is | Today | Size | Who |
|---|---|---|---|---|
| B6 | No new version number for every trifle: changes are gathered into packets; a version carries as many works as are ready. | rule | - | lead |
| G2 | At most one Sonnet and one Opus, medium effort. | rule | - | lead |
| G1 | Licence from 0.0.100: every FORK must be called "CADaster: <own name>" (e.g. "CADaster: Spanline"). Still to do: README, the About text and the fork name in the title. | (docs) point 4c of LICENSE-from-0.0.100.md was turned round on 2026-12-27 (it said "another name"). (run) the title shows "CADaster 0.0.99 main", so a place for the fork name exists. | S | S |
| old 19 | Release build of 0.0.99: Windows, Linux, macOS if it builds; installer; file types. | none | M | O |

## P. Architecture debts (H2): closed once a week

The list is docs/architecture-debts.md. Order as proposed there.

| # | Debt and mend | Size | When |
|---|---|---|---|
| P3 | The note for workers ended at 0.0.90: a section up to 0.0.99 pre 3 is written; from now on at every merge. | S | CLOSED 2026-12-27 (lead) |
| P2 | One small change note per work (`docs/changes/<work>.md`) instead of three big shared texts. | S | CLOSED 2026-12-27 (lead): in force for every new work |
| P8 | A command that lists every button with its tool and state (`ribbon list`). | S | inside packet 1 (window work); also needed by A2 |
| P1 | Central lists every new tool must touch: each feature declares its own things in its own file. | L | after `.cdc`, BEFORE packet 3 and before any add-on or data packet; nothing else merges meanwhile |
| P4 | Split the four oversized files (app.rs, project.rs, doc.rs, pairs.rs). | M | same work as P1, after it |
| P5 | Split the app into several crates; hand over built files with each copy; one-file test script. Measured 2026-12-27: add-ons are 22 500 of 112 000 lines (sheet alone 10 600), the rest names them at 283 places in 76 files, the tests are 22 700 lines in one program. So: the test script and built files first (cheap), then P1, then cut along the seams P1 makes; the first seam is "project without a window" against the window, not the add-ons. Build times alone on the machine are not measured yet. | L | cheap parts now; the split after P1, when the owner has chosen |
| P6 | A refusal names every way tried and why each gave up. | M | with the next kernel work, before old 18 and the mirrored faults |
| P7 | Tests compare what was built, not the text of files. | M | with the next kernel work |
| P9 | "Used function edited in place" in every report: disappears with P1; what remains is refused at merge. | - | after P1 |

Debts before later packets: window look: P1 helps B18 (every panel). Data on parts, assemblies, add-ons, drawings:
P1, P4, P5. Kernel packets: P6, P7.

## Ideas from the reference topics (C6), not asked for one by one

The full sorting is a private note of the lead (reference material is not published). These are the ones worth taking. None is promised before the items above.

| Idea | Size | Group | Who |
|---|---|---|---|
| Redo (today only Undo; the button in the set "direct" says "soon"). | S | A | S |
| Part check button that shows the bad spots (the command `prove` exists); warn about very short edges, knife edges, closed hollows, three faces on one edge. | S each | K | S |
| Draft angle colours (moulded parts); `view.lean` already does the printing case. | S | K | S |
| Recognise rounds and chamfers of imported parts. | M | M | O |
| Merge faces or edges; offset, taper and radial move of existing faces. | M each | M | O |
| Planes: between two points, three points, parallel at a distance; a picture on a plane to draw over, scaled by two points. | M | S | S |
| Drag stops at the first collision; show parts that run into each other; mark overlaps that are meant (press fits). | M each | E | O |
| Several views side by side; lock a view; 3D mouse (no support found in the code). | S to L | W | S |
| A written report after STEP import and export; IGES only if the owner needs it. | S, M | I | S |

**Passed on by the owner, not yet confirmed as a request:** a list of reference tables for a full parametric CAD:
holes and fits, shafts, keys, pins, circlips, chamfers and rounds; bearings, bushings, seals, springs, gears, belts,
chains, couplings, linear guides; sheet and structural profiles, tubes, bending tools, weld preparations; welds,
rivets, press fits; tolerances, roughness, coatings; connectors, cables, enclosures, motors, sensors. It would be
group F, XL, filled table by table. Today there are: fasteners, bearings, profiles, pins, materials (run).
The owner is asked which tables come first.

## Every request of 2026-12-27 and where it stands

| Request | Place | Request | Place |
|---|---|---|---|
| A1 .cdc code | Running now, C | B17 thread at export | A, packet 1 |
| A2 showing scripts | C | B18 panels | W |
| A3 tutorials | C | B19 New sketch | S, packet 1 |
| A4 example models | X | B20 not flat | W |
| A5 MCP | C; answers-2026-12-27.md | C1 selection | M; private note |
| B1 delete sketch line | A, packet 1 | C2 move by frame | M, packet 3 |
| B2 set list place | A, packet 1 | C3 rounds | M, packet 3 |
| B3 origin lines | S, packet 2 | C4 surfaces | K |
| B4 axes off | A, packet 1 | C5 projection | S, packet 2 |
| B5 U, V | S, packet 2 | C6 reference topics | private note; ideas at the end of this file |
| B6 version rule | L | C7 positioning | M, packet 3; answers-2026-12-27.md |
| B7 arcs, closing | A, packet 1 | C8 directions | S, packet 2 |
| B8 sketch pages | S; private note | C9 wall check | K; answers-2026-12-27.md |
| B9 tabs | W; answers-2026-12-27.md | D1 numberers | D |
| B10 size numbers | A, packet 1; answers-2026-12-27.md | D2 tags | D |
| B11 green preview | W | D3 face groups | D |
| B12 see-through | W | D4 3D dimensions | D |
| B13 one move tool | A, packet 1 | E1 relations mode | E |
| B14 wheel on tabs | W | E2 smooth solving | M, E |
| B15 every menu | quick-wins.md | E3 symmetry, ties, motion | E |
| B16 settings tree | T | E4 assembly data | E |
| E5 change inner parts | E | F4 robotics | F |
| E6 camera, photo | W | F5 cables | F |
| F1 springs, rubber | F | F6 sheet reliefs | K |
| F2 circuit boards | F | G1 licence | L |
| F3 construction set | F | G2 one Sonnet, one Opus | L |
| G3 this plan | this file | H1 drawings | R |
| H2 debts weekly | P | | |

## Done lately (kept from the old plan)

| Version | What |
|---|---|
| 0.0.99 pre 3 | THE VASE MODE 'TWO SPIRALS': `vase.make ... twist 60 counter 37 \| counter ratio golden \| 3/2 \| counter_at ..`, one row, one command, `vase.change`; hollow all through with `wall`; a refused union becomes a PAIR and says NOT UNITED; the panel shows both spirals as coarse nets at once (35 to 40 ms) and makes the exact union in a thread; `measure lean` answers for the union. The crossing union is asked first: 3 lobes 2 to 3 s, 5 lobes 3 to 5 s, 8 lobes 5 to 10 s. Stars twisted against each other unite now (a curve whose starting corner was skipped is followed back) |
| 0.0.99 pre 2 | THE CHECK OF BOTH RIBBONS, button by button (docs/ribbons-check.md): 98 / 295 buttons and 66 / 303 arrow lines (default / direct); none dead and none grey without a reason after the mends. Mended: Text opened 'Part from a mesh' and 'Part from a mesh > Of a file' opened 'Point to point' (shared keys); 20 buttons of `direct` that were grey although their tool is built |
| 0.0.99 pre 1 | TEXT in the program's own stroke font (Latin, Cyrillic, umlauts, digits, signs; `text ".." height ..`; pulls straight and with a draft, raised and cut: 2790 bodies valid in OpenCascade); `sketch at P direction\|towards Q`, `cylinder from P to Q`, a hole at a point along a direction; every script line answers, `--run` exits 1 after a refusal; PRECISION OF ZERO of a model (`precision`, default 0.00001 mm, written in the file with the numbers that differed from the defaults; no refused band between 'the same' and 'apart'; tuned defaults: boolean_snap, boolean_band, boolean_touch_same 1e-5, boolean_cell 2e-5; a refused step on opening says WHAT IS SHOWN IS UNFINISHED); A PART FROM A CLOSED STL (`mesh.recognise`, flat faces with N sides, the body kept in the log line; `mesh.holes` lists the faults as data) |
| vases | Twelve OVER-DETAILED vases (201 to 212: ragged, curtain, saw, Koch, coral, comb, fern, torn, pleats, bark, flame, lace), made by the lead on 0.0.98 from sketched outlines of 170 to 400 points (straight sides or one closed spline), atlas 6 x 2 on a sheet of 2 to 1; all 12 STEP valid in OpenCascade, lean 9 to 35 degrees |
| vases | The six refused mirrored vases (72, 77, 78, 80, 81, 82): the owner's way 1 (cut off half by a symmetry plane, boolean, mirror) was refused on all six (2 planes x 2 sides each; the union of the two cut halves is refused by the same texts), so all six are delivered by way 2 as a PAIR: one .cdf, one STEP and one STL with two bodies (`stepall`, `stlall`), each body valid, mirror test passed |
| vases | The two-component vases 61 to 88 again with EQUAL halves on 0.0.98: 22 of 28 made (20 true mirror pairs), all valid in OpenCascade, union + common = 2 x one half within 2e-7; six refused and left out (72, 77, 78, 80, 81, 82), their build files kept by the lead as cases for the precision of zero |
| 0.0.98 | MIRRORED BODIES unite (`combine_crossing`: walls tangent at single points; the left and the right vase of the same size, examples/mirrored-vase.cdf); `shell` (hollow, planes, cylinders, cones, balls, tori), `offset` of an outline or stroke; rounds and chamfers over corners, short edges and near-tangent chains; `mesh.path`; the table of INTERFACE numbers (67 shared numbers, `settings-numbers-gui.lua`) |
| 0.0.97 | Mesh for reference: `stl.open` (an STL as a row that is no part, only its path kept), `mesh.section` (the cut of the mesh into the open sketch as lines, arcs, circles); `measure distance`, `measure box`, `measure compare` (part against part or mesh); examples/underlay.cdf; magic numbers steps 2 and 3: all 1273 thresholds and counts of the geometry are entries, a test fails on a new bare literal |
| 0.0.96 | SWEEP (a profile along a sketch, edges or round a face; examples/sweep.cdf); vase sections with splines, ellipses, parabolas, conics; the picture renderer, `picture file`, `picture atlas`, previews in the Open window, the Explorer thumbnail module (never run on Windows by us: docs/thumbnails-test.md); magic numbers step 1 (265 entries, `set numbers.geometry...`, Settings page Numbers) |
| 0.0.95 | LOFT: a body through sketches (different counts and kinds of sides, smooth or ruled, add and cut); a hull of 7 stations is 7 faces |
| 0.0.94 | Delete takes away the ledge between two bodies that stand on each other (a whole band at once; refusals name a selection that can go) |
| 0.0.93 | selected faces: each its own outline and a 5 % fill, orange, the last one yellow; the menu tool is Cut |
| 0.0.92 | curves in sketches, exact in the kernel: spline, ellipse, parabola, conic; a true paraboloid; the STEP of a self-crossing torus was written with its side reversed (the negative volume): fixed |
| 0.0.91 | 18 points that first-time users ran into; STL by two deviations (a hollow vase 4.4 MB instead of 39); the right click opens tools (scissors); width and brightness of the active and selected edges |
| 0.0.90 | a cut can be applied; one tool at many places is one step; fuse and common in one pass; the whole proof behind the window |
| 0.0.89 | booleans are fast: many tools in one pass, the proof near the cut, boxes instead of meshes |
| 0.0.88 | faces and parts selected together and dragged; move faces; the handle as a model; one pull that adds or takes away |
| 0.0.87 | a project opens fast |
| guides | nine lessons with pictures in guides/ |
