# The plan

What is planned, in the order it is done. The lead keeps this file up to date: a row moves to "Done" with its version when
it is merged; a new wish of the owner is entered here the same turn it is decided. The reasons are in DECISIONS.md.
Last change: 2026-12-25.

## Running now

| Work | Worker | Becomes |
|---|---|---|
| Missing tools, points 4 and 5: mesh underlay, measure; then 6 to 10, handed back two by two | Opus | 0.0.97 |
| The tables of magic numbers, step 2 (all the knobs as entries, values unchanged) and step 3 (the test against new bare literals, the two-boxes experiment); then step 4, the GUI table | Sonnet | 0.0.97 |

## Next, in this order

| # | Work | Notes |
|---|---|---|
| 0c | The right-click menu by what is under the mouse: FACE -> extrusion, move, shift; EDGE or VERTEX -> move (edges and vertices selectable in the view); always "select": the part, its model, the assembly of this level and each higher one; the normal at the place later | follows the tool menu of 0.0.91 |
| 0b | THE TABLES OF MAGIC NUMBERS: every threshold in the code becomes a named entry of a hierarchical table with comments; TWO tables in two settings files: geometry and GUI; values unchanged at first, every result identical. Order: the 220 sharp geometry entries, then the 851 knobs, then the GUI numbers (their survey is still to be made). The survey of geometry is done: docs/magic-numbers.md | Sonnet: the change after 0.0.91 is merged; it comes BEFORE 0a, which then ties the entries to the model's precision |
| 0a' | (after step 2 of the numbers is merged: both touch every line of the booleans) BOOLEANS OF MIRRORED BODIES: an edge of one body that crosses an edge of the other exactly (and a face through a corner) must be joined, not refused. Tried by the lead on 0.0.96: a 5-lobed vase twisted +60 united with the same twisted -60: refused at the flat end faces ("a face goes through a corner, or two edges meet"); with another height the refusal moves to the other end; with a radius 0.2 mm larger it works; with twists +10..+70 and -10..-70 (foot outlines not identical) still refused. Exact mirror symmetry makes the seams of the two bodies cross each other point on point. | the owner's two-component vases need it: their halves must be the same size |
| 0a | THE PRECISION OF ZERO of a model (one length per model: nearer points are one place; kept in the file and in STEP); the kernel's own thresholds led back to it; bodies 1e-6 to 1e-5 mm apart join | first a survey of the thresholds, then the change in steps; the second boat's stacked slabs are the test |
| 4 | Missing tools, point 4: mesh underlay (STL shown as a reference, section of the mesh into a sketch) | the reference is never copied into a project |
| 5 | Missing tools, point 5: `measure box`, `measure distance`, `measure compare` with a mesh | |
| 6 | Missing tools, point 6: shell, offset of an outline | |
| 7 | Missing tools, point 7: fillet over short edges and near-tangent chains | |
| 8 | Missing tools, point 8: text on a face, in OUR OWN stroke font (letters as centre lines, the outline = their offset to both sides: segments beside segments, arcs round outer corners and ends, inner corners cut) | uses the offset of point 6. MANDATORY: letters pull straight (cylinders) and with a draft (cones), new, raised and cut; today the word `angle` refuses outlines with arcs or inner outlines though the per-side words work: mended first |
| 9 | Missing tools, point 9: a sketch plane by a point and a direction (also "towards another point"); cylinder / tube from point to point; hole at a point along a direction | the axes of such a plane are turned so that U or V is level, upright or frontal |
| 10 | Missing tools, point 10: every command answers; scripts fail with an exit code | |
| 11 | The guides are gone through again after 0.0.91 (docs/guides-to-redo.md) and get new pictures | |
| 12 | Ribbon: the set `direct` brought up to date, tab MODELING open first by default | |
| 13 | A layout of many places declared by its LAW (on a wall by phyllotaxis, rings and columns, along a spiral), the depth by a law too; feeds arrays and "one tool at many places" | then the amphora and the dimpled vase are re-made in a few lines, with a true paraboloid |
| 14 | Live tools of a part in a TOOL ASSEMBLY of their own (can be an instance in several assemblies) | applied tools stay outside and are not needed by the part |
| 15 | The vase panel gets an editor of the PROFILE curve (points dragged, each smooth or a corner) | |
| 16 | Thread command with finished ends (relief groove, runout, chamfer at an end face) | test: the owner's gauge parts |
| 17 | The new command syntax `space:verb { name = value }` (LuaML, data only, Polish formulas), with a converter of old files | the largest piece; the window does not need it |
| 18 | Booleans: closed forms for more pairs (slanted plane with cone; quadric pairs by Levin's method); what still goes one by one (tools flush with a face, fastener holes) | docs/speed-booleans.md |
| 19 | RELEASE BUILD at 0.0.99: Windows, Linux, macOS if it builds; installer, file types | the license changes at 0.0.100 |

## Known faults waiting for a place

- Found by the 56 vases (0.0.93): a union of a left-twisted and a right-twisted vase works (28 made), but two parts of the SAME size are refused ("the bodies only touch, or meet too closely to decide ... move one a little"): one had to be made larger by 0.15 % to 0.8 %, so the halves are not exact mirror images; the refusal names no amount and the order of the two matters. This is the precision-of-zero case again (plan 0a). A union takes 5 s to 5 min with no progress; a twist of 360 degrees gave no answer in 500 s. `measure lean` on a united vase tells only the first part. A .cdf of a union embeds the tool body (60-80 kB). The STL of 8 unions has tiny near-flat triangles near foot or rim.

- Delete on a ledge (0.0.94), tried by the lead on the first boat: the wide ledges between its slabs are still refused, now with the reason: the walls above and below are 0.4 to 0.8 mm apart and would meet only far outside themselves. Growing the neighbours cannot close such a ledge; it needs another operation (a new wall from the edge above to the edge below), or a hull made by loft.
- A fillet along an edge between two free-form walls (the deck edge of a lofted hull) is refused; a chamfer works.


- TOLERANT BOOLEANS (the second boat's diary): the top corners of a pull with leaning sides are up to 8e-6 mm off, and bodies that differ by 1e-6 to 1e-5 mm refuse to fuse again and again; the builder had to shift outlines by 0.002 mm on purpose. Needs a rule for what counts as the same place.
- Fillet on long curved chains of tangent edges is refused ("radius too large", "needle"); more than 3 edges at a corner are refused.
- `step file ... row` writes the part in the frame of its sketch without saying so; `view fit` fits the active part only; a build of 150 kB cannot be given to `--run` (the limit of the system; `--open file` works).

- Delete on an applied cut refuses a ring out of the middle of a dimple and faces whose neighbours do not meet.
- Four functions of the app were edited in place in 0.0.90 against the file rule (`cut_by_others`, `cut_once`, `unproved`, `export_gate`).
- The background proof has never been seen in a real window. (The owner's screenshots of 0.0.90 show the program running on Windows, drawn by the video card through Vulkan, with the 3D handle and the boat of 194 commands.)
- Ribbon set `direct`, seen on the owner's screen: the first tab open is Sheet Metal, not Modeling; in Modeling most buttons are grey (Arc, Spline, Fillet, Equidistance, Project, Overdraw, Radius, Trim, Boolean, Imprint, Shell, Cut, Copy, Paste, Align, Modify); the status line says "height 0.8 mm" for a boat 48 mm high.
- `commands.md` says "Version 0.0.35" in its head; the Russian GUIDE and commands are far behind.

- 0.0.96: the sweep and the vases on curves edited about 15 used functions in place against the file rule (twist.rs `Run`, `runs`, `sums`, `corner`, `moved_in`, `reach`, `strips`, `lay_walls`, `wall_lean`, `vase`; vase_mesh.rs `Section`, `columns`, `columns_free`, `nearest`, `length`; app `deleting::off`).
- There is no list of recent files in the program (previews show only in the typed list of File > Open). A sweep does not follow its sketches afterwards. No command draws an open arc.

## Later (decided, no place yet)

LIVE sketches (an offset, a text outline, a tangent element follow the line they were made from: after the release 0.0.99); STL to STEP inside the program; bolted joint as a ghost object, automatic bolt length; welded assemblies; library
tables; multi-fillet; hatch patterns; named parameters and formulas; drawings; parametric mirror; the add-on for printed
housings; a one-way handle (a point with one arrow); selection modes for the left button; splitting the oversized files
(app.rs, project.rs, doc.rs, pairs.rs); OBJ export with quads only if asked.

## Done lately

| Version | What |
|---|---|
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
