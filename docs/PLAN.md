# The plan

What is planned, in the order it is done. The lead keeps this file up to date: a row moves to "Done" with its version when
it is merged; a new wish of the owner is entered here the same turn it is decided. The reasons are in DECISIONS.md.
Last change: 2026-12-25.

## Running now

| What | Who | For |
|---|---|---|
| LuaML, stage 2 (stage 1 read and accepted by the lead: docs/spec-luaml-commands.md in the worker's copy): the log keeps every command as written; HANDLES (`nut = part:new { }`); PARAMETERS (`params.x = 5`, `--param x=7`, `param:set`) with formulas; all other commands; examples and docs converted; a cold test of the card on a small model | Opus, medium effort | 0.0.99 |
| FAULT of 0.0.99 pre 3: a two-spiral vase with a CONSTANT radius is not united (a pair): `vase.make section lobes 5 height 100 radius 30 twist 60 counter ratio golden`; the cause and the mend, the proof widened to constant radii | Opus | 0.0.99 |

## Next, in this order

| # | Work | Notes |
|---|---|---|
| 0c | The right-click menu by what is under the mouse: FACE -> extrusion, move, shift; EDGE or VERTEX -> move (edges and vertices selectable in the view); always "select": the part, its model, the assembly of this level and each higher one; the normal at the place later | follows the tool menu of 0.0.91 |
| 11 | The guides are gone through again after 0.0.91 (docs/guides-to-redo.md) and get new pictures | |
| 12 | Ribbon: the set `direct` brought up to date, tab MODELING open first by default | |
| 13 | A layout of many places declared by its LAW (on a wall by phyllotaxis, rings and columns, along a spiral), the depth by a law too; feeds arrays and "one tool at many places" | then the amphora and the dimpled vase are re-made in a few lines, with a true paraboloid |
| 14 | Live tools of a part in a TOOL ASSEMBLY of their own (can be an instance in several assemblies) | applied tools stay outside and are not needed by the part |
| 15 | The vase panel gets an editor of the PROFILE curve (points dragged, each smooth or a corner) | |
| 16 | Thread command with finished ends (relief groove, runout, chamfer at an end face) | test: the owner's gauge parts |
| 17 | The new command syntax `space:verb { name = value }` (LuaML, data only, Polish formulas), with a converter of old files | the largest piece; the window does not need it |
| 18 | Booleans: closed forms for more pairs (slanted plane with cone; quadric pairs by Levin's method); what still goes one by one (tools flush with a face, fastener holes) | docs/speed-booleans.md |
| 18b | RECOGNITION OF STL, step 2: cylinders and holes, then straight rounds, then tori; chamfers as a label (a guess that fails stays flat; checked against the mesh by the sagitta) | step 1 done in 0.0.99 pre 1 |
| 18c | TUNE THE NUMBERS before the release: the defaults of the table are set so that all examples, all delivered vases (also the six mirrored pairs refused in 0.0.98) and the known hard cases build with them; each changed default with its reason and the cases it was tried on; a file must never need private numbers | owner 2026-12-26; after the precision of zero |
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

- Two boxes 5e-6 mm apart (0.0.97, tried by the worker and repeated by the lead): refused by default; they join only when FOUR entries are raised together (length.same_point.boolean_snap, length.same_point.boolean_touch_same, length.lies_on.boolean_touch_same to 2e-5, relative.result_check.model_proved_2 to 2e-6). The precision of zero (0a) must drive these together.
- `Skin::locate` (boolean_any_trim.rs) misjudges a point beyond the rim of a leaning cylinder; given to the mirrored-booleans worker.
- Nobody tried what each of the 1273 entries does when changed; a count of 0 or a huge one may hang. The Settings page with 1273 rows was not looked at by eye.
- 0.0.97: lines and arcs found by `mesh.section` meet in points of the mesh, not exactly tangent; `measure compare` aligns nothing; `picture file` does not draw meshes.

- 0.0.98, mirrored bodies: `cut` of a plain mirrored pair is refused (it leaves pieces or slivers touching at points); a twist of 0.1 deg over 100 mm and a common section almost at a flat end (twist 60.0001 with 6 lobes) are refused; a row of 25 pegs on a twisted ridge is refused (the mesher). Time: the solid 5-lobe pair 21 to 30 s, hollow 63 s, 8 lobes at 120 deg hollow minutes. The refusal text of such pairs came from the wrong place (`combine_any` instead of `combine_touching`).
- 0.0.98: a round over a corner beside an arc is refused (the torus is taken as "nearly the same" as the flat face, boolean_touch.rs); shell refuses free-form faces and a round between the open face and the wall; offset refuses splines and ellipses; the history calls a shell "cut by a shell".
- The interface table holds the 67 SHARED numbers only; offsets inside each panel, hand-computed panel heights, tint formulas are still literals; wider panels do not stretch their controls. Geometry numbers still bare in the APP (1e-9 comparisons in app.rs, library.rs, tables.rs; stl_ask.rs; fillet.rs 1500 ms budget, which can change results on a slow machine): the bare_numbers test does not cover the app.
- PRECISION OF ZERO, the worker's proposal (only the two-box case measured): one length z per model, default 1e-5 mm; first the groups keep today's factors (merge 0.1 z, snap 0.01 z, apart 1 z, band 0.04 z), then merge and snap become 1 z; the result check must allow z x contact area / volume; fitted surfaces (2e-7, fillet 1e-6) are a floor.

- A SAVED FILE CAN SILENTLY LOSE HALF A BODY (found by the vases, 0.0.98): with the four joint tolerances loosened a union works; the .cdf does not carry those numbers, so opened with the defaults the union is refused and only the first half is shown. DECIDED by the owner: the program owns the table and its tuned defaults (row 18c); a script remembers the settings of its own build (the numbers that differed from the defaults, written in the .cdf and used on replay); and a refused step on opening is said loudly, never a silent half.
- After a refused line a script carries on and saves or exports the half-made part under the full name (point 10, exit codes, must stop this).
- Reopening a .cdf computes every union again (175 s for one vase): nothing of the finished body is kept in the file.
- `tools/check_step.py` prints a volume up to 2.5e-5 off on unions (its plain integration); the adaptive one agrees with the program.
- The program writes settings, logs and folders beside its executable.

- Found by the six vases (0.0.98): there is NO command to cut a part by a plane (a big box and `common` had to be used); `mirror plane` takes only xy, xz, yz, not a plane through an axis at an angle; a refused union can take up to 266 s before it answers; after a refused union `prove` calls the half-made body sound (it is, but it is half a vase). The refusals of these pairs sit all over the net of ridges, not at places one cut removes (the worker's reading, not proved).

- Found by the over-detailed vases (0.0.98): `tools/check_step.py` prints a volume 2.5 to 7 % off on a vase whose wall is ONE spline face with fine ripples (OpenCascade's plain integration); the program's volume agrees with the STL to 1e-4. The STL of such a vase is large (a spline of 320 points with a twist of 150 deg: 58 MB at the default settings, 38 MB with stl.angle_deg 0 and stl.deviation_mm 0.15); making takes 30 to 80 s against 2 to 6 s for the same count of straight sides.

- 0.0.99 pre 1: `picture file` ignores `view top` (it has its own look); a text pulled as a new body makes one part per separate piece (17 parts for a short line; the dot of an i too); an open text sketch shows a size label on every side; a hole's mouth is square to its direction (on a slanted face start it a little outside); a draft over splines or ellipses is refused; `--open` alone (the window) sets no exit code.
- 0.0.98 and later CRASH (parts.rs:321): `rect ..; extrude ..; select row Part.1; undo; shot x.ppm`: the command `undo` does not clear the selection of the removed row (the window's undo key does). Found by the STL worker, not mended.
- STL recognition: parts that touch, exported together with `stlall`, are refused as one mesh; where more than three flat faces meet a corner may lie up to 0.00003 mm off its faces (booleans and fillets on such parts not tried); a part of 214,596 faces writes 5.8 MB into its log line.

- MIRRORED VASES STILL REFUSED after the precision of zero (the real causes, found on small examples; kernel PASSPORT): 77, 81, 82 (and 80): the outline has two arcs meeting exactly at the PEAK of a lobe; the place where both walls are tangent is then a corner of both, and the search for such places misses it (an oval with one arc over the peak unites, with the arc split there it is refused). 78: its arcs are centred on the axis, so the twisted walls lie IN each other over an area. 80 at 1e-5: the two top outlines really are 1.7e-5 mm apart. Still refused at any precision: contact only along a line or at a point; flat overlaps of 1.1 to 2 z beside round walls.
- `measure distance` says 0.000036 mm for a box and a cylinder that stand 0.000005 mm apart (old fault, found by the precision worker). The background whole-body proof uses the program's table, not the model's.

- RIBBONS, left by the check (0.0.99 pre 2): the set `direct` does not fit a window 1200 wide (Modeling needs 1593 px, Structure 1452, View 1291, Sheet Metal 1212) and buttons do not scroll: Chamfer, Blend, Utilities cannot be clicked there; long tips are cut off at the window's edge (74 buttons at 1200); a grey arrow line says its reason only on a click; in `direct` 79 buttons and 106 arrow lines are 'not built'; 13 commands have no button (rename, move row to assembly, eye sketches, measure face / edge / radius at, about, prove, stepall; proposals in docs/ribbons-check.md); `measure size` reads an 8 mm cylinder as 8 x 7.99 x 10; wrong words in measure.rs (Angle says 'measure edgefaces').

- Two spirals, still a pair (0.0.99 pre 3): a drawn section with arcs centred on the axis; two sections that nearly coincide just under the rim (5 lobes, 44.4983 deg golden). 24 lobes take 52 s, a twist of 360 deg 28 s. A dropped background union ends only between its stages (the next one waits some seconds). Not tried: a saved .cdg with such a vase, later steps and cuts on it, a slicer.

## Later (decided, no place yet)

GEARS (owner 2026-12-26: all after the release 0.0.99): a setting 'flank as one spline face' beside the chain of tangent arcs (fewer faces, smaller STEP; needs splines to be taken by twist, prism and the later steps); a coarser default tolerance (0.005 mm tried against 0.001); print and run a printed pair.

CUT A PART BY A PLANE, and MIRROR IN ANY PLANE (today only xy, xz, yz): owner 2026-12-26, after the release 0.0.99.

FAST PREVIEWS IN GENERAL (owner 2026-12-26: after the release 0.0.99): measure every panel's preview time; where the exact body takes longer than about 0.3 s show a coarse fast geometry first and the exact one when it is ready.

SURFACE TOOL (owner 2026-12-26): work on surfaces and meshes: close holes, change the shape; the way out for a mesh the STL recognition refuses.

LIVE sketches (an offset, a text outline, a tangent element follow the line they were made from: after the release 0.0.99); bolted joint as a ghost object, automatic bolt length; welded assemblies; library
tables; multi-fillet; hatch patterns; named parameters and formulas; drawings; parametric mirror; the add-on for printed
housings; a one-way handle (a point with one arrow); selection modes for the left button; splitting the oversized files
(app.rs, project.rs, doc.rs, pairs.rs); OBJ export with quads only if asked.

## Done lately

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
