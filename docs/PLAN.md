# The plan of CADaster

Everything still to be done, grouped by meaning. The order of building is in "The sequence" below; the groups describe the items.
The lead keeps this file up to date; the reasons are in DECISIONS.md. Written 2026-12-27.

**How to read.**
- Numbers like B7 are the owner's requests of 2026-12-27; "old 18b" is a row of the earlier plan. The table at the end
  maps every request.
- **Size:** S = hours, M = a day, L = several days, XL = a project of its own. Sizes are estimates.
- **Who:** S = Sonnet, O = Opus (one of each at most, both at medium effort, G2).
- **Today** says what exists now and how it was checked: (run) = tried in 0.0.99 pre 3 without a screen,
  (code) = read in the source, (docs) = read in the guide or commands list, (assumed) = not checked.

## The gate 0.1.0 (proposed by the lead on 2026-12-30, the owner asked: "let us choose the place where 0.1.0 can be released: what of the plan must be done so that the program works reasonably well?"; it waits for his word)

0.1.0 is not the licence gate (that stays 1.0.0). It is the first version of which one may say: a person makes a
part for a printer with the mouse, from an empty window to an STL, without losing work, without a crash, without a
wrong body handed on in silence; and the lessons of course 2 play on any screen.

| group | what must be true | state on 2026-12-30 |
|---|---|---|
| 1. Nothing is lost, nothing is wrong in silence | no panic (fault 126); a mirrored body is right and measured (109); a cut that removes nothing says so (86); an STL whose mesh is off from the body is refused or said (found by the worker of 109: a mesh more than 10 % off is handed on today); Redo beside Undo | 109 handed in; the others not begun |
| 2. The mouse does what a person expects | edges by a click, Shift composes; a right click only asks; under the mouse yellow, clicked orange; the menu More fits the click and the window; a typed number counts on Enter, sizes dragged by arrows with a step; a sketch tool on a selected face; Ctrl+Shift for the middle; parallels to edges; the polygon; the pictures of the tools a person meets while modelling; an empty start and a list of recent files; the small faults of the window that mislead (99, 100, 102, 123) | five works running, four written and waiting, the small faults not begun |
| 3. The scissors | every face a person would expect to go can be cut; every refusal says why (the survey over 615 STEP parts gives the list) | survey running; repairs not begun |
| 4. Ordinary parts are not refused | Shell takes a body that has its rounds (120); a chamfer beside a rounded rim (121); a refusal of a round or of a Boolean names a place (115, 116) | not begun |
| 5. The theatre and course 2 | one folder shows/outputs, the end of a show stays; a lesson plays the same in every window and stops where a step fails; course 2 (29 lessons, the printable bricks among them) made anew by the owner's rules and played in three window sizes | the first running, the second written, the course waits for both |
| 6. The check of the gate itself | a worker as a new user makes three parts in the real window (a bracket, a brick, a vase) and finds nothing of the kinds: work lost, crash, wrong body, a tool that cannot be used by the mouse; all tests, the examples, the Windows build; one page "what works, what does not yet" | at the end |

NOT needed for 0.1.0 (after it): the faults of loft (113, 114), slow reliefs and slow codes (85, 112), text cut in one
step (117), the list of generators in the window, the threaded brick, the lessons of the boat, courses 3 and later,
drawings, relations and motion of assemblies, the rest of the pictures, everything of "After the release".

About twenty works, each its own version (0.0.122 to about 0.0.142); with one compiler for all workers that is four
to six days (an estimate of the lead, not a promise).

## Running now

| What | Who | State |
|---|---|---|
| **0.0.106 handed out on 2026-12-28** (the first hand-in of the sketch side: move from point to point, mirror without a link, parallel at a typed distance, a typed number pulls only while a pull is on, catching in its new order with Shift = none, helper lines as pieces, lighting by kind, unknown key names refused). | lead | done |
| **0.0.107 handed out on 2026-12-29** (the second hand-in of the sketch side: a pull off its sketch by Shift, five ways of a pull with the way and its numbers remembered, the last value by one button, the ways of "New sketch", the view glides). App tests 1076, kernel 68 groups / 618, the 59 examples the same, Windows build; by hand: the four new words of `extrude` with their sizes, the body of `shift 11.8 height 2.2` lies from 11.8 to 14 and the sketch stays on XY. | lead | done |
| **0.0.109 handed out on 2026-12-29: the ribbon, first part** (one height in every set, tabs that do not fit in several rows with the setting follow / fixed / one row, the same picture for the same tool in both sets, a picture for every line of a corner list). App tests 1092, kernel 68 groups / 648, the 59 examples the same, Windows build; seen by the lead at 520 and 1255 pixels in both sets. Left for the second part: the same TOOLS in both sets, a new set by one command; at 520 the buttons of the ribbon still run off the right edge. | S | done |
| **0.0.108 handed out on 2026-12-29: the shared geometry library of the kernel, first part** (`plane` and `space`, 76 exact copies inside the kernel replaced). Kernel 68 groups / 648 with the new doc examples, app tests 1076, examples the same. | S | done |
| **0.0.110 handed out on 2026-12-29: the geometry library of the kernel, second part** (no exact copy of a function left in the kernel, 368 places where a helper was written out by hand call it now). App tests 1092, kernel 68 groups / 651, the 59 examples the same. Next: the same in the app, when the works on the sketch tools and on the Parameters panel are in. | S | done |
| **0.0.112 handed out on 2026-12-29: the parameters of a code as a form** (fault 32): the form opens with a code that has parameters, one row per parameter with the comment of its line, a switch for true / false, a changed value marked and put back by one button, the list stays after work by hand and asks before it runs, the last output under the rows. App tests 1104, kernel 68 groups / 651, the 59 examples the same, Windows build; by hand: values set and put back on the track generator, the marks seen. Weak, named by the worker and given on as the next work: descriptions cut to one line, the title of a long file name, the message over the view repeats the form, one message not true without a project file. The words of the language for choices and limits wait for the owner (three ways written up in docs/changes/parameters-form.md). | S | done |
| **0.0.114: the form of a code's parameters, its weak points and its faults from the real window** (54, 55): descriptions over up to three lines, the title of a long name, the form can always be brought back (the lead added a line Parameters to the list of Open), a refused value holds nothing, the question moves nothing, the view is kept, messages true and not stale, the setting on the settings page. Tried by the worker in the real window. Left: the scroll bar of the form cannot be dragged; after a restart of the program there is no form (the code is not remembered); with panel Code and form both open the status lines are squeezed. | S | done |
| **0.0.111: a relief made of elements, what stood in the way** (W.y, points 1 to 3, faults 26, 27, 31): an array up the wall line of a turned body without a helper part; `fuse`, `cut`, `common` with an array or an assembly; a mirrored copy in one word; `view fit all`; STEP and STL of an array or an assembly row. The lead found one test red after the merge (the line "Fit all" had the picture of "Fit": the worker had not repeated the full run after his last change) and gave the line a picture of its own. App tests 1098, kernel 68 groups / 651, the 59 examples the same, Windows build; by hand: pegs up a sloped wall stand where the numbers say (checked with another kernel), a pot with 96 strand halves is one valid body of 123 faces in 5 s. | O | done |
| **0.0.113: lines at an angle and lines that touch** (owner, 2026-12-28: "why are there no tangents at an angle and no lines from a point at an angle?"): four more ways of the one Line tool: At angle (to a typed length, the foot of a click, or exactly on the piece the mouse is near), Touch angle (or parallel to a clicked line), Touch from point, Touch two. Real separate lines, no relation kept; by command through new names of the word `line`. Built and tested without a real window; a worker tries it in the real window now. | O | done |
| **0.0.115: seven faults from the toy bricks work** (34 to 38, 42, 44): Save part keeps every step or writes nothing (the lines are run and compared before the file is written), the picture and the measure of an assembly take the list of the export, a cut with `anywhere` goes into the material, a tool that a live step needs is not deleted, the changed part is active after a fuse, made names with a comma in their numbers. The code file of the 20 parts gives the same volumes to 0.001 mm3; a project written by 0.0.111 with the old forms opens to the same bodies. Not tried in the real window. | O | done |
| **0.0.112 and 0.0.113 tried in the REAL window** (Xvfb, mouse and keys by `tools/work/xdrive.py`): DONE. The whole outline could be drawn by mouse and typed numbers and every end matched the worker's own arithmetic; the form's values, switch and ways back work. 13 faults, none found by the headless tests: faults 49 to 56 below. A RULE FROM IT: a work on something a person uses with the mouse is not finished before it was used in the real window. | S | done |
| **0.0.116: the new ways of Line, the faults from the real window** (49 to 53, 56): the cursor stands in Length after a parallel click, Enter behind the angle goes on to Length, no line twice on the same place, a circle wins while a way waits for one, words break and go when stale, an arc is called an arc, a letter with Ctrl does not start the tool of the letter. Tried by the worker in the real window with pictures before and after. Left: there is no redo (what it needs is in docs/changes/lines-that-touch-2.md); Ctrl+S does nothing until the work on saving is in. | S | done |
| **A small angle bracket made by mouse and typed numbers in the REAL window at 1920 x 1080, as a new person would** (the part of the owner's video): DONE on 0.0.114. All eight steps could be done and every volume matched the worker's arithmetic; another kernel finds both STEP files valid. 19 faults: 57 to 72 below, with the list "safe to show in a video" / "do not show yet" (not in the repository: the findings are with the lead). | S | done |
| **0.0.117: holes and cuts that hold** (57, 59, 60, 62, 63): through stays through whatever the part becomes (a new word `extrude cut through`; holes keep their numbers and are lengthened where the part needs it), a deleted hole leaves no alarm, the step of a hole opens the panel Hole (`negative change`), crossing shapes are pulled whole and what a pull takes is filled, File > Open opens in place of the project and asks first. Tried by the worker in the real window with pictures before and after. Left: a hole with a DEPTH in a plate made thicker on its mouth side still ends inside the part; a later boss still covers a through cut made before it; older files whose through hole had been closed open with the hole open. | O | done |
| **0.0.118: saving as a person expects** (66, 67, 70, 72): Ctrl+S and a button Save, a name that is remembered, a question before a file is replaced, a star for unsaved work in the title and at the head of the tree (right after a restart too), a new picture after arrow keys, marks of tools that go, a used sketch not drawn over the body, the view turns to a side face. The lead merged it over 0.0.117 (eight places by hand) and made ONE answer of the two that had grown side by side: Open asks exactly when the star is there (`opening.rs` asks `saving.rs`). | S | done |
| **0.0.118 tried in the REAL window by a worker who did not build it** (saving, the view, and the hole and Open of 0.0.117; /home/claude/work/try118/out/FINDINGS.md): DONE. Ctrl+S, Save as with its question, the star, the restart, an example that Save never writes to, arrow keys, the marks of Measure, a cut Through and the change of a hole all work as written. 13 faults no test had seen: 91 to 103 below; the worst: New project throws unsaved work away without a word. | S | done |
| **The toy bricks made printable, first form: DONE but HELD BACK, not in the repository** (20 kinds and a cart, or one kind of any n x m; rounds, chamfers, a round at the foot of every stud, centring chamfers, a play, an optional groove for the layer seam; an add-on with 19 parts; checked with another kernel). The owner on 2026-12-29: "I would like to print ONLY without supports: I made such ones" (a part of his own: walls 1.0 thick and folded into V springs, hollow studs, cones instead of flat ceilings), and "I would not make the central parts round: the straight walls of a truncated octagon damp better, PLA is rather stiff". The first form closes its hollows with flat ceilings that are bridged, has stiff walls of 3.1 and round tubes: it is not his way, so it is not handed out. | S | done, held back |
| **The toy bricks rebuilt the owner's way.** Second form (one folded wall line, flat-bottomed folds, contacts at 120 degrees): built for every kind, valid, kept in the worker's copy (out/first, out/example, out/addon), not handed out. Owner 2026-12-29: "let us make 60 degree triangles", then "two lines for the outer contour, two lines for the walls and the fastening posts". The lead read that as a new layout (a truss of rhombus posts inside a square shell: out/tri, built and checked) and was corrected: "No, corner to corner as before was right, just a second contour" and "two lines is two times 0.4 for one wall". FOURTH FORM, the STAR (out/star, built and checked by the lead's own slices; pictures and a GAUGE for the press 0.05 / 0.10 / 0.15 are with the owner): `wall` = 0.8; the outer contour is a plain rectangle of two lines that touches no stud; inside it BLOCKS of 2 x 2 studs, each with one closed gripping wall (a concave octagon whose corners run into the corners of the contour or into a knot shared with the neighbour blocks) and a square post turned by 45 degrees tied to it corner to corner; every stud in an equilateral triangle, three straight walls at 120 degrees. Level cut: plate 2 x 2 one piece with 9 holes, brick 2 x 4 with 17, low part 4 x 4 with 32, wall 0.800. FIFTH FORM beside it, owner's sketch of the same day ("let us try it this way too: the least number of breaks"): the folded wall of the second form inside a second contour, three closed walls that do not grow together (air of 0.4 between contour and folded wall), 6 closed lines per layer for a 2 x 2 against 10 of the star, or 4 with two single necks: running (out/fold2). Parts with an odd number of studs, the example and the add-on wait for his choice between the forms. His part and his sketch are private. | S | done: the star form and the folded form; they go out as the public example (below) |
| **0.0.119: the language of generators: lists, limits, a lookup** (owner, 2026-12-29): `choose { .. }`, `number { .., min, max, step, whole }`, both in the form (a list to pick from, the limits under the field, a value outside refused and nothing run); `lookup`, `column`, `rows_of` for the rows of a table of an add-on or of a file beside the code; the tracks rewritten with them. Merged without a conflict. Not solved: fault 90. | S | done |
| **0.0.120: the crease where two spirals meet** (fault 74; the owner asked for vase 61; the rim round of vase 51 was his mix-up and is dropped, only the false word "not closed" is repaired): the vase tool says at which heights the two spirals lie on each other, and `counter_round <mm>` blends the two spirals while the vase is made, so that rings, seams and their crossings are rounded by one formula (vase 61 with radius 3: the jump of the slope at the waist 0.341 -> 0.011, one solid with 6 faces, 1.2 s). Merged without a conflict. | O | done |
| **0.0.121: what the real window showed about saving, opening and the tree menu** (faults 91, 92, 94 to 98, 101, and the owner's word of the same day that the note of a save is too long): New asks as Open asks and what is thrown away is kept and listed; "save first" asks a name; the question of Open is one box; a letter with Ctrl is never typed; undo after New; the name Save STEP proposes; "saved: name" after every save; the menu of the row under the mouse. Merged without a conflict. | S | done |
| **The pot with the relief of strands against the reference, by numbers** (private; the owner: "similar, but wrong"): DONE, with the owner. The mean stitch is 0.09 mm RMS and 0.49 mm at the worst place off the reference (the second try: 0.85 / 2.05): the strands had been a third too wide, had no level foot and no level top, leaned half as much, sat 1.9 too low, were all of one size, and the rim was missing. One valid solid, full, 140 high, largest overhang 43.8 degrees, 2504 faces, a build in 50 s. Faults 109 to 112, the first of them a wrong body without a word. | O | done |
| **A coupler from the splined shaft of a micro servo to a cross axle** (owner, 2026-12-29; private part, a generator of its own): socket with 21 teeth, a 45 degree cone instead of a ceiling, a floor for the horn screw, a cross hole with a round middle for the screw head, a variant without a screw, and a fit gauge (three sockets, three cross holes) to be printed first. Three valid solids, with the owner. Open: every fit is a guess until his gauge is printed. | S | done, with the owner |
| **The theatre, second round** (104 to 108; owner, 2026-12-29: "why did it switch the display of the grid on? I did not want that"): the stage takes the switches of the view as the person has them; the folder of the stage is empty at every play; Shell takes the clicked face; a turn by degrees and a named free place instead of pixels; texts large enough for a video, a box that covers no hint, no tips, the end stays; the lesson of the toy brick 2 x 2 (written the same day, with the owner; 142 s, one part of 11182.945 mm3) goes into examples/code/shows with a test. | S | done: 0.0.122 |
| **The little boat as an exact, parametric generator** (private; owner, 2026-12-29: "did you finish the exact parametric boat? I cannot find it", and of round two: "its bow is crooked"): DONE, with the owner. One `.cdc` with 56 parameters builds one valid solid in 32 s; the hull is a smooth loft through water lines described by 42 numbers; against the reference: largest 0.137 mm without the letters of the bottom (round two: 0.345), mean 0.0065 (0.017), the bow alone largest 0.124 (0.388); the largest angle between hull faces 0.003 degrees (23). Seven changed boats are valid solids; the lead built two more sets himself. Faults 113 to 117. | O | done |
| **Course 2 for the theatre: the toy brick family, 60 lessons** (owner, 2026-12-29: "a series of courses, each looks at one aspect completely ... about 60 different bricks ... do not forget chamfers, rounds ... wheels, axles, our tracks ... in the last ten we do assembly ... think through which tools each lesson adds: mirror, arrays"): DONE as a first version, with the owner (60 lesson files in his folder shows, the texts for the videos, the plan of tools). Every lesson plays on 0.0.118 and what it saves has the volume of the worker's arithmetic; 11 were played in the real window; together 2 h 19 min. Made by a maker script from parts proven by hand. NOT as asked, and said to the owner: no toothed wheel, no track round two wheels, the link flat without its hinge; the edges are not finished in the round parts and in the assemblies, no inner corner of a hollow is rounded; mirror of a body could not be shown as a person means it (124). The lessons go into the tree (shows/) with the work show3. Faults 118 to 125. | S | done (first version) |
| **A start without the project of the last time, and Open that shows what was open before** (owner, 2026-12-29, after a lesson gave him back an old project: "I want the start of CADaster to be without the previous project. But in the menu Open one can see the projects, assemblies, parts and sketches that were open before. With an icon and a preview of the contents"): the program starts with an empty project (a setting keeps the old way); the work of the last session is not lost: it is the first line of Open when it holds work that is in no file; File > Open lists the files opened and saved lately, each with a picture of its kind (project, assembly, part, sketch) and a small picture of its contents, the newest first; a file that is gone is said and leaves the list. Also his word of the same hour: the window says a short "saved: name" after a save, never the long path (given to fix4). | S | done: 0.0.126 |
| **A wrong body without a word after a mirror; the loft that takes no ties and no rounds** (109, then 114, 113): the mirror of a body that was cut repaired at its root and guarded (the mirror image is measured and compared, a difference is refused); ties of a loft at a smooth joint; `loft .. walls each`, so that an edge along a loft wall takes a round. Kernel work. | O | the mirror: done, 0.0.123; the loft points (113, 114): the worker's second hand-in, not begun again |
| **Vase of two spirals: round only the level crease** (owner, 2026-12-29, on 0.0.120: "do not take the tool back. But on vase 61 I asked only for the horizontal seam to go; I like the others"): `counter_round <mm> [rings / seams / all]`, `rings` the default: the level creases go, the upright seams stay sharp outside a band round each ring; the band is said in the answer. | O | done: 0.0.127 |
| **Edges picked by the mouse: Fillet and Chamfer as a person expects them** (owner, 2026-12-29, on 0.0.120: "I click on an edge, a face gets selected: it must not be so ... why a table of all the edges ... I thought one could COMPOSE a list of edges by clicking them with Shift (after the first click with Shift, Shift need not be held) ... the Fillet icon cannot be read"): a click near an edge takes the edge; Shift once, then plain clicks add and take out; the tools take what is picked, before and while their panel is open; one line "4 edges" instead of the list of all edges; a second click takes what lies behind; new pictures for Fillet and Chamfer. The lessons of course 2 that tick the old list are made anew after it. | S | handed in 2026-12-30 08:20 (edges1), merged by hand in four files (app.rs, the panel of Fillet, paint.rs, show_calls.rs: the panel got the names of 0.0.131 anew, and a lesson may click a hidden point while Fillet or Chamfer is open); goes out as 0.0.133. Left: the arrow and the confirmed typing of 0.0.130 in Fillet and Chamfer |
| **The pictures of the tools, more readable** (owner, 2026-12-29, with a drawing of the menu of a face as he wants it: one idea per picture, the body a plain blue cube with a light fill, what the tool makes or acts on orange and filled, the scissors red, big shapes that fill the box). Part 1: the eight pictures of that menu (Cut, Move, Pull, Sketch on it, Fillet, Chamfer, Measure, More), a sheet of rules for the style, the size of a picture in a menu line, and a list of every other picture marked readable or not. Part 2 (the rest of the pictures) after the owner has seen part 1. | S | part 1 (38 pictures) done: 0.0.124; the owner has the sheets; the rest waits for his word on the style |
| **The scissors take the rounding of a vase away** (owner, 2026-12-29: "I thought the scissors should take this away? They cut out any face or group of faces of a part"): the rounded band of a ring is a face of its own; Cut on it turns the rounding of that ring off in the vase's own numbers and the vase is made again; where that cannot be (the whole wall one face) the scissors say in one sentence how it is taken away. | O | done with the vase: 0.0.127 (the band of a ring is a face of its own; Delete on it gives that crease back) |
| **A right click only asks** (owner, 2026-12-29: "Why do a left click on a face and a right click select it alike and both offer Pull? Only the left button offers to pull; the right one simply gets the context of what is selected"): a right click arms no tool and shows no handle of one; it selects what is under the mouse when that is not selected, and opens the menu. | S | handed in with the row of the edges (edges1): 0.0.133 |
| **Drawing by construction instead of typed coordinates** (owner, 2026-12-29 23:06, after watching the lessons: "only geometric construction: a line parallel to an edge, offsets, the middle of an edge or a circle (catching the middle of what is under the mouse while Ctrl+Shift is held). If a face is selected and I press any tool of the sketch, a sketch is made on that face without clicks in between"): a sketch tool pressed with a flat face selected starts the sketch there and arms the tool; Ctrl+Shift takes the middle of the edge, line, circle or face under the mouse; Parallel and Square take an edge of the body, the distance typed or dragged; Offset of the outline of the face; a setting whether a new sketch turns the view straight at it. | S | handed in 2026-12-30 06:00 (sketch2), merged with one place where both sides had changed (the list of switches); goes out as 0.0.128 with the next chain |
| **Course 2 made anew from lesson 2.4, by the owner's rules for a lesson** (2026-12-29 23:03 to 23:06): never a pull in the view straight at the sketch ("the thickness of what is pulled is not seen, and it must be seen"); pulls by dragging the arrow ("input from the keyboard is boring"); symmetric parts from the center; no typed coordinate of a point, only construction. First a plan of every kind of step and ONE pilot (2.4) for the owner to see; the other lessons after the program has the pieces (the versions of show3, of the edges and of sketch2). | S | plan and pilot done 2026-12-29; the lessons wait for the names of show4 and for the versions of the edges and of sketch2 |
| **When a show ends, its last picture stays** (owner, 2026-12-29 23:06: "Why does another project open after the theatre has ended? I did not want that"): the stage stays in the window until Esc, the person's project comes back unchanged after it. | S | done with the theatre: 0.0.122 |
| **Course 2 gets a shorter list** (owner, 2026-12-29 23:18: "the number of parts can be made smaller: the alike ones are not interesting"; 23:20: "you can add my bricks, the ones optimised for printing and for the least overhang"): every lesson shows a tool or a construction no earlier one showed; a block "bricks that print without supports" (walls of two lines, roofs at 45 degrees, studs gripped by straight walls, the folded wall, the gauge of three tiles); the last block is the assembly. Wishes for the program found by the pilot: an arrow step the person sees and sets in the panel; clicked points on 0.1 or 0.2 mm; drag handles for Shell, Blend and Chamfer. | S | the list of 29 is written and with the owner; probes of the print block done; nine lessons of block 1 remade headless, not handed out (they still click screen places) |
| **The regular polygon as a tool one can find** (owner, 2026-12-29 23:50 and 23:51: "a regular polygon of N sides is needed ... it has three modes of entering its size, plus the number of vertices"): a button among the drawing tools of both ribbon sets; its panel: vertices, and the size by the circle through the corners, by the circle that touches the sides, or by the length of a side; the center clicked, the size and the turn dragged. | S | handed in with the row above (sketch2): 0.0.128 |
| **The printable toy bricks as a public example with a form** (owner, 2026-12-29 23:50: "yes, the star ... is needed"; 23:20: "my bricks, the ones optimised for printing and for the least overhang"): examples/generators/toy-bricks with the star form and the folded form as generators whose parameters are a form (what, overlap, marks, tie), a gauge of a base and three tiles in one run, README in two languages that says plainly that nothing was printed yet. | S | done: 0.0.125 |
| **The title of a lesson's video** (owner, 2026-12-29 23:46): the number, what is learned, the name of the program, its version ("2.4 Pull by the arrow, rectangle from the centre | CADaster 0.0.125"). The texts are written anew with the final lessons. | S | with the remake of course 2 |
| **The scissors hand on no wrong body, and cut what plainly closes** (from the survey above; the owner: "they cut out any face or group of faces of a part"): a guard that measures every cut before it is kept (the faces are gone, the body is sound, nothing else changed, the body did not run away), the classes of wrong bodies behind it; then the heaviest wrong refusals (one chamfer or fillet out of a chain: 756 tries) and the answers with inner words. | O | first hand-in 2026-12-30 07:29 (cut2: the guard and the wrong bodies), merged, goes out as 0.0.132: all 88 runaways refused, 41 of the 47 wrong cuts right and 6 refused, none of the 3491 right cuts lost. Running: the second hand-in (the refusals that need not be: one chamfer or fillet out of a chain first; the answers with inner words) |
| **The lessons follow the program** (found 2026-12-30 by playing all 62 lessons on 0.0.133: 42 stop at the list of edges that Fillet and Chamfer no longer have). Stage A: the 62 lessons play again, the edges clicked in the view. Stage B: course 2 made anew by the owner's rules (29 lessons, no pixel, values typed counted, titles in his form), a plan and the first three lessons handed in before the rest. | S | running since 2026-12-30 08:45 (tut3) |
| **Rounded corners**: a fillet or chamfer of edges that MEET in a corner is refused ("rounded corners come later"); three edges of one corner are the first thing a person picks now that edges are picked by the mouse. Kernel work. | O | not started; proposed for the gate 0.1.0 |
| **Fillet and Chamfer: the size by an arrow, and a typed number that waits** (left over where 0.0.130 and 0.0.133 met): the confirmation of typing in both panels, an arrow for the radius and the size with the step row, a name a lesson can hold. | S | running since 2026-12-30 08:50 (blend1) |
| **WAITING FOR A FREE PLACE, in this order**: (1) GENERATORS IN THE WINDOW (owner, 2026-12-29: "I want to choose a generator in the window from a list, not by a command; at the least drag and drop of the code file into the window, and the interface of the code appears"): a list of the code files of a folder `generators` beside the program, each with its first comment line and a picture, a click opens it with its form; dropping a .cdc onto the window does the same (built in 0.0.112, never tried on Windows); with it a part of an add-on that is made by a code file with the numbers of its table row (`code = "bricks.cdc"` in library.lua; the wish list of the bricks worker), names of add-ons with `-` or `_`, faults 75 and 80 to 82; (2) the pot with the relief of strands (private work): the owner: "it still has not got the geometry of the original: similar, but wrong": the element measured anew and compared by numbers; (3) redo (fault 61); (4) the shared geometry library in the app; (5) a typed size of a rectangle and the zero of a sketch on a face (58, 64). LATER, when the form of the plain bricks is chosen (owner, 2026-12-29: "then we make a brick of the big kind with screws and threaded connections; a new thread may be invented if it is needed"; his photo of such a brick is a private reference): a brick with threaded holes through its sides and top at the stud pitch and a printed screw, with a thread form of our own that prints lying in a side hole without support (flanks of 45 degrees or less, a flat or a drop at the top, the start and the end of the thread made as the owner's rule for threads says), a generator and a fit gauge first.  | - | waits |
| **From the owner watching lesson 2.5 (2026-12-30).** (1) No coordinate grid in sketches: "the grid is not needed in sketches. We leave it without." (drawn grid off; whether points still land on whole millimetres: as now, by the step of the panel). (2) PULL TO A THING: "you pull out by 16 mm, and it was enough to click any of three: the lower face, the lower edge, the lower vertex: all three, without Shift, tie the target height to theirs. With Shift held there is no tie and one can pull to any length, judging by eye or by the number written." So while a pull is dragged, a face, edge or vertex under the mouse gives its height to the pull (the word says to what); Shift frees it. (3) For the lessons: first the crossings of all circle centers by helper lines laid off from the center, then the circle tool on the crossings, then mirror as before. | S (4) FAULT, the owner 2026-12-30: "after a part is made it must become ACTIVE, not SELECTED! These are different." A new part (the first pull of a sketch, New part, a generator) is the active part and nothing is selected. Seen by the owner in lesson 2_5_brick-1x4-from-centre: 0:19 the first pull begins, 0:21 it ends before it is confirmed, 0:22 confirmed: the whole body Part.1 is SELECTED. So: the first pull of a sketch into a new body, when it is confirmed. | (1), (2) and (4) one work for the program, next after the chain; (3) with the next block of lessons: lesson 2.5 is NOT made anew (the owner: "do not redo 2.5, redo only all that follow"), the lessons from 2.6 on are |
| **NEXT, when the lesson maker is done (one worker at a time): an array along a sketch** (owner, 2026-12-30: "add an array of links along a sketch, with the turning counted. Send one when the current one is free"; and: "laying the links out in the assembly along a sketch: placing them by hand is boring"). Copies or instances of a part are set along a line of a sketch (straight pieces and arcs, a closed loop too) at an even step or a given count, and each is TURNED with the direction of the line there, so that the links of a track lie round the wheels. In an assembly, as instances. Two ways, the owner's names: CHAIN (the step is the straight distance from hinge to hinge, so the links join exactly on an arc too; the link says its two hinge points) and ROPE (the step is measured along the line). "Both ways: rope and chain. The rope later, now only the chain." THREE KINDS OF CHAIN (owner): all links alike AAAA; two links by turns ABAB; by turns with an adapter as the last one ABABC (the owner: "that is rather to make an ODD number of links that take turns": the adapter C joins A to A, or B to B, where an odd count leaves two alike links side by side) ALL LINKS OF ONE CHAIN HAVE ONE STEP (owner: "look how a bicycle chain is made: the links are outer, then inner, the step is one"): A, B and C differ in shape only.. | S | waiting for the free place; the chain first, the rope later |
| **A living chain** (owner, 2026-12-30: "when we have living sketches in assemblies, the assembly will be living too: the length grows in discrete steps so that the chain closes"). Depends on sketches in assemblies that follow what they are drawn on. Then the line of the chain is not fixed: the program lengthens it (the distance of the wheels, a tensioner) step by step, by the measure the kind of chain needs (one link for AAAA, one pair for ABAB), until the chain closes without a gap; and the chain follows when the wheels are moved. | O | later: after living sketches in assemblies; not started |
| **How a project is kept** (owner, 2026-12-30). Decided: before 0.1.0 only the one file as it is (the archive: portable, ready to go), "the fewest additions before 0.1.0". In it every part gets a number that is never used twice, from A00001 to ZZ99999, so that separate files later are a plain export. With the number goes a NAME OF THE FOLDER (the library the number counts in), free to choose: Alice, Bob or any other; when two folders of one name meet, an index: Alice_02, Bob_02. Later, not before 0.1.0: separate files per part and assembly (only what changed is written; a part protected from writing is not edited or overwritten), with a small database as an index that can be built anew from the files, never as the place of the truth. | S | not started; the numbers and the folder name: the owner's word whether before or after 0.1.0 |
| **Owner's comments on the remade lesson 2.6** (2026-12-30, nine points; the lesson itself stays as it is). LESSONS: (1) a lesson switches to a view that is already on, too often; (2) the same with the button Center: it is on, and the lesson presses it. A lesson must not press what is already in the state it wants: the lesson maker checks, and `ui:press` / the view calls do nothing and show nothing when the state is there already. | S | next lesson work |
| **Shell with inner rounds** (owner, comment 3): the Shell tool gets the radius of the inner edges, so the inner rounds need not be built afterwards. | O | queue |
| **Circle: many in a row** (owner, comment 4): with a diameter typed, every click anywhere puts a circle of that diameter there, until the tool is left. | S | queue |
| **Selecting sketch geometry by brush and by box** (owner, comment 5): picking circles one by one is slow; a tool that selects 2D geometry of a sketch by painting over it and by a box. | S | queue |
| **Mirror by several lines at once, without doubles** (owner, comment 6): pick the things, say copy-mirror, name two mirror lines; the program makes all images and leaves out those that fall on geometry that is already there: of a 3 x 3 field drawn as one quarter of four circles the center one is not copied, those on a mirror line are copied once, the corner one three times. | S | queue |
| **Fillet / Chamfer by a face** (owner, comment 7): with the tool open, a click on a flat face takes ALL edges of that face, the rims of what stands on it too. Today the tubes in the middle of the plate of lesson 2.6 stayed without rounds, on both sides. | S | queue |
| **Array of features** (owner, comment 8): make one stud with its chamfer and round, pick its end face, cylinder, chamfer and round, and repeat THEM by two directions: 16 studs from one. Today an array repeats parts, not features of one body. | O | queue (large: features must be told apart in the history) |
| **Placing copies of a feature by points** (owner, comment 9): like holes in a sketch: pick the point from where and the point to where, a copy of the stud appears there; every further click puts one more copy at once. Needs the array of features above. | O | queue |
| **Pull with a round or chamfer at its foot** (owner, 2026-12-30): the Pull tool gets a setting: the pulled geometry at once gets a round (or a chamfer) all round its outline, where it meets the face it is pulled out of. | S | queue |
| **Spelling: center, not centre** (owner, 2026-12-30: "write center correctly"): every word the program shows and every command word and setting uses the American spelling (Center, center); the old spelling stays accepted in commands, settings and lessons (`ui:press("Centre and corner")`), so that published lessons and saved projects still play. In texts a plain x, not the multiplication sign (4x4). | S | queue |
| **Lesson 2.9 without a file** (owner, 2026-12-30: "2.9 can be made without a .cdc: simply an array along an outline, the chain way, all links alike"): the lesson of the track is drawn by hand: the link of 2.8, its two hinge points, a sketch of the loop round two wheels, Array > Chain, all links alike, WITH the preview shown (owner: "yes, with the preview of the points or the links"): the lesson stops on the preview (hinge points and thin outlines of the links) before OK. The lesson about one's own tool as a .cdc file moves to a later, separate lesson. | S | ORDER (owner, 2026-12-30): after the spelling work: lessons 2.8, 2.9, 2.11 and a new 2.12 (assembly with wheels); then the small tools; then 2.7 and 2.10 |
| **Two faults found by the lessons of 2026-12-30** (0.0.140). (1) Pull > Turned with a region chosen in the window: the preview is right, but Enter refuses with "choose one with regions", the button OK makes nothing, and a lesson does not stop on it. (2) The Chain panel stays open after OK and takes the keys of Save as, so nothing is saved until Esc. | S | next small version |
| **Lesson with the owner's brick geometry, by hand** (owner, 2026-12-31: "let us squeeze in a lesson with my geometry of the bricks"; of the ways offered he took: by hand, by buttons, one brick 2x2 of his form from nothing; "we do it so for now, we will also have a third part of the course"). After the two faults are repaired. A THIRD PART OF THE COURSE is to come (the generators and one's own tools as files are candidates for it). | S | next lesson work |
| **Faults found by the lesson of the brick for printing** (0.0.141, 2026-12-31; the lesson builds the brick 2x2 by buttons, volume within 0.005 % of the generator's, but with 41 faces more and a thin sharp slot in the ceiling at the 15 degree corners of the four outer hollows, because corners of a sketch cannot be rounded by buttons). (1) corners of a sketch cannot be rounded by buttons; (2) the Mirror of a sketch does not take the origin lines as its mirror line; (3) Pull with an angle is refused when a short side would vanish; (4) Boolean > Cut takes only two rows; (5) a negative body answers "Array.1 is not a part"; (6) Take away on a sketch of a face needs a negative height; (7) Blend and Boolean > Common were refused on the sharp corners. | S | queue: (1) and (2) first |
| **Faults found by the clean lesson of the brick for printing** (0.0.142, 2026-12-31; the lesson is right now: 186 faces as the generator, volume 0.003 % off, one body saved). (1) a leaning pull of an outline with rounded corners is refused ("the radius of line 5 is used up at height 0.2"): the lesson pulls the roofs from the sharp outline and takes the Common with a round column; (2) Common is refused if the round column starts at height 0 and not at the roof's height; (3) the sketch Fillet cannot click a corner that a body hides; (4) with a construction triangle in the sketch the Fillet rounded the triangle's own lines; (5) deleting that triangle shows "the outline is open now" though the real outline stays closed; (6) Boolean > Cut takes only two rows, and the tools stay as hidden rows after a cut. | S | queue |
| **Two faults found by the short lesson of the brick** (0.0.144, 2026-12-31). (1) A pull with Angle 45 gives another body than naming the leaning sides one by one: on the three hollows of the brick 15, 17 and 13 faces against 14, 13 and 10, the finished brick 206 faces instead of 186 (the volume nearly the same). (2) A second pull of a sketch starts with "New part" ticked although "Add" is lit, so it does not join the body; a click on "Add" does nothing. | S | queue |
| **THREE TOOLS OF PULLING A FACE, told apart** (owner, 2026-12-31). FIRST and main tool of editing without a history: the face is the generating surface and is moved or TILTED; the faces beside it stay in their own planes, and chamfers and rounds follow the moved face and adapt. SECOND: the picked geometry is moved WITHOUT being distorted: the top of a block or cylinder is lifted, shifted sideways, tilted, and stays the same square or circle; the walls beside it follow (they lean). THIRD: the plain extrusion of the picked face along its normal or along a given direction, new walls are made. State on 0.0.145: the first exists as `move face` (a flat face along its normal, a hole or pin to another place, a fillet travels; proven: the top of a leaning block lifted by 5 gives the block of the larger height), but NOT tilting, and a chamfer beside the face is not re-made; the second does not exist; the third exists for a flat face along its normal by the arrow (and sketch on a face + pull), not along a given direction. Names are to be chosen by the owner. | O | waits for the owner's names and order |
| **Mirror: the lines are clicked, the images are SHOWN, and made only when confirmed** (owner, 2026-12-31, on "a second line cannot be a plain second click": "why can it not? Until it is confirmed these new circles are not built, but shown"). Every click on a line takes it (a second click lets it go) and the preview shows all images; Enter, OK or the middle button makes them. No button "Several lines", no Ctrl. So that lessons already published keep playing (they click ONE line and go on): the next step that is not a click on a line (another tool, a click on empty space, a key that starts something) confirms the mirror first; Esc drops it. | S | next small work after the leaning pull |
| **A large lesson: the little tugboat that everyone prints** (owner, 2026-12-31: "when can we make a large lesson on modelling it?"; the model is in the public domain since 2025, CC0, with its STEP file published by its makers; the owner: "I would send a worker to check: perhaps the sides of the ship are made of planes, cylinders, cones and tori, only tangent to each other so that it is not seen"). A trial on the makers' STL (see the row on reading a mesh back) says: about 90 % of the hull's area agrees with planes, cylinders, cones and tori within the rounding of the file, so the owner's guess is likely right, not proven. STILL WANTED: read its STEP file and count the kinds of faces of the hull (plane, cylinder, cone, torus, sphere, free-form): if the hull is analytic and tangent, it can be built by buttons with what the program has, and the lesson is near; if it is free-form, it waits for the rounds on loft walls. The STEP file is not on the build machine (only STL files are in the makers' public repository): the owner puts it into import-step. | O | waits for the STEP file |
| **Reading a mesh back into exact faces: cylinders, cones, spheres, tori** (owner, 2026-12-31: "can you write a probabilistic analyser of surfaces yourself?", "and can this be done in the program?"). Today the program finds FLAT faces in a closed STL mesh (0.0.99). A trial outside the program (grow a smooth patch from a seed, fit plane, cylinder, cone, sphere, torus, keep the simplest that fits) on the hull of the little tugboat (186720 triangles): 19 % of the area planes, 72 % on cylinders, cones and tori WITHIN THE NOISE OF THE FILE. The lesson of the trial: the coordinates of that STL are rounded to a grid of 0.002 mm, so leaning flat faces are off by 0.003 to 0.005 mm too; the tolerance must be read from the mesh itself (the lead first took the rounding for free-form surfaces; the owner saw it: "sounds like the rounding of the STL export from STEP"). In the program it needs: the tolerance from the mesh, the fits, and sewing the found surfaces into one closed body. Goes with the mesh body. | O | NOW (owner, 2026-12-31: "I need a solver, a tool in the program", not an answer read from an exact file): first stage find and show, next work after the leaning pull |
| **THE GOAL OF 0.1.0** (owner, 2026-12-31: "building the little tugboat and a lesson of building it is an excellent goal for 0.1.0"). Version 0.1.0 is reached when the little tugboat that everyone prints (public domain) is BUILT IN THE PROGRAM BY BUTTONS as an exact body and a large lesson plays it. The road: (1) the program reads its mesh back into exact faces and shows them (which planes, cylinders, cones, tori: what has to be built); (2) the tools that the hull needs and that are missing (found by step 1 and by trying); (3) the boat built by buttons, compared with the mesh by distance; (4) the lesson. The licence gate of 1.0.0 is not touched by this. | O | step 1 is the next work |
| **What stood in the way while lesson 2.7 was made anew** (0.0.146, 2026-12-31; the lesson is 126 s against 179 s, the same part; sorted by how much shorter the lesson would get). (1) a grid of equal things is set one center at a time: wanted Parallel with a count and a step, or a circle on every marked crossing; (2) upright edges one by one, hidden ones by two clicks: wanted all edges in one direction, or a frame dragged round them; (3) eight equal stud tops are eight clicks: wanted "all faces like this one"; (4) A FAULT: a hidden edge behind a face keeps the face from being clicked in Fillet / Chamfer, the lesson has to go to the Top view; in the corner view 1 of 8 stud tops was taken, and a lesson then ends with exit 0 and a WRONG part: a face in front must win over an edge behind it; (5) Helper line > Parallel and View > Top / Corner sit behind an arrow: buttons of their own; (6) a face click takes the outline with the rims: a choice "outline" / "rims" in the panel; (7) a tube is two passes of Circle: a ring as a way of Circle; (8) words: the button says Blend, its panel says Fillet, and the button Fillet in Draw rounds a sketch corner. | S | (4) first; the others are the owner's to choose |
| **A sketch fills 80 % of the work area** (owner, 2026-12-31, after a lesson showed a sketch as a spot in the middle of the window: "the sketch is far too tiny for the window", "all of it 80 % of the work area"). When a sketch is opened and while it is drawn, the view is fitted so that the larger side of the sketch takes about 80 % of the work area (the view without ribbon, tree and status lines). In lessons always; in the program as what Fit does for an open sketch (a setting for the share). | S | lessons now; the program: queue |
| **Lessons build the OWNER'S models, and are checked against HIS files** (2026-12-31: lesson 2.8 built a simplified track link, pins 16 apart, instead of the owner's link, pins 12 apart with 45 degree lugs and tear-drop holes; the lead had compared each lesson only with the lesson before it). Rule: a lesson that builds a thing the owner has modelled is compared with the owner's file (volume, faces, distance), and the brief names that file. Lessons 2.9, 2.10 and 2.12 stand on the wrong link and are to be remade on the owner's link and wheels. | S | 2.8 in work; the others after it |
| **The numbers of course 2 from 2.8 on** (owner, 2026-12-31: "move it to later, we rename it to 2.9 and the following ones too; 2.8 will be a low block of the type star without the upper studs, a flat upper side, size 4 by 4"). 2.8 the owner's flat tile 4 x 4 of the form star (new); 2.9 the track link (the owner's link); 2.10 the chain; 2.11 the sprocket; 2.12 the wheels; 2.13 the assembly; 2.14 the brick 2 x 2 for printing. 2.10 to 2.13 stand on a wrong link and are to be remade on the owner's link and wheels. | S | 2.9 in work, then 2.8 |
| **THE POSITIONING TOOL: ties that are collected, then applied** (the owner, 2027-01-01, for later). A tool that places a part by ties WITHOUT adapting (the part is moved and turned once, nothing is kept alive): circle to circle (one way or the other), cylinder to cylinder (axes together), butt (face against face), flush (faces in one plane), parallel, and more of the kind. Until the tool is applied SEVERAL ties can be collected, and each is taken into account (the part is placed so that all hold; a tie that cannot hold with the others is said before OK). The command written is the plain placing with numbers. | M | after the flush work; before quasi-statics |
| **Moving a part by a face: the held face sticks to the geometry under the mouse** (the owner, 2027-01-01): with Shift the face that is held goes flush with the flat face (or through the edge or vertex) under the mouse, so parts are put level easily; without Shift free; a setting turns it round. Face, edge and vertex under the mouse each can be switched in the panel of the tool. Round faces are not part of this (see the positioning tool). The command written is a plain move with numbers. | S | in the queue, after the vertex work |
| **A click on a vertex selects the whole part** (the owner, 2027-01-01), not the nearest edge. Round things get virtual vertices: a circle 4 (so a washer is selected by one click), a spherical face 6, square from its center. Shown when the mouse comes near. Tools that want an edge, a face or a point are not changed. | S | in the queue after the look work |
| **What the owner saw while lesson 2.8 played on 0.0.157** (2027-01-01; the lesson is accepted, not remade). (1) A PULL ROUNDS ITS OWN CORNERS: an option in Pull to round or chamfer the corners of the pulled outline, and a second one for the end of the pull (the floor of a blind pocket) - "setting all these rounds took very much time" (36 edges clicked one by one). (2) a lesson builds the smallest repeating piece: an eighth with a diagonal mirror, not a quarter. (3) MIRROR AND JOIN: the mirror of a body is a boolean that fuses into the same body; making a new mirrored part is another tool. | M | (3) then (1), after the look work |
| **What the owner saw while lesson 2.9 played on 0.0.157** (2027-01-01). Program: (1) New sketch: the base planes XY, XZ, YZ are not named and the axes are not seen while a plane is to be clicked; (2) the two starting axis lines of a sketch lighter and dash-dot, not dashed; (3) drawn geometry white, not orange; the line being drawn green; (4) a solid drawn line covers the helper line under it, no dashes showing through; (5) the sketch stays shown after a pull (hiding is the user's); (6) no Fit by itself after a part is built. Lessons (rules written for the lesson makers): numbers a person would type, no crooked ones; snap before numbers; helper lines cleared away when done; zoom in for small details, but move the view with the right button instead of zooming when the thing is large enough; half the part first, chamfers and rounds last but before the mirror, the mirror of the body last; regions chosen greedily from large to small, neighbours first, none switched twice. Lesson 2.9 itself is accepted and not remade. | S | after frame1 |
| **A sketch is a section plane: while its regions are chosen, what covers it is switched off** (the owner, 2027-01-01: "every sketch is a section plane from the start; just switch off everything that covers it, and that is all"). While a panel that takes regions of a sketch is open (Pull, Turned, Sheet plate) and while the sketch is open for drawing, everything in front of the plane of that sketch, seen from the viewer, is not drawn and not hit by the mouse (the bodies are cut at the plane; the cut faces shown as a section); so a region is never under a body, no view turn to the back is needed, and a click inside always takes the region. THE CUT-AWAY PART IS SHOWN AS A GHOST (the owner: "a ghost way of showing what is cut away: it is not in the way, but tells what was cut"): faint and see-through (its edges as thin lines, its faces barely tinted), never hit by the mouse, never hiding the sketch, the regions or the preview; three ways in the switch: ghost (default) / hidden / whole. A switch in the panel (on by default) and a setting; the preview body of the pull is shown. Lessons then need no look from behind. | S | next program work, after the owner has tried 0.0.157 |
| **A new project begins with a real, empty sketch** (the owner, 2027-01-01: an empty project showed a frame "XY 110 x 110" though the tree was empty; "just put a new frame into the new project, like the cube elsewhere: you delete it and that is all"). New project = one row Sketch.1 on XY, open; delete it and the project is empty, no ghost frame. Command files and lessons still get the same row names. | S | after old1 |
| **Select only the real lines of a sketch** (the owner, 2026-12-31: "add the possibility to choose only the real lines, not the helper ones"). A way of selecting in an open sketch: All / Real lines / Helper lines (frame, click, select all, and what Mirror, Move, Copy, Delete, Offset get); one step "Select real lines"; with Real lines a frame that begins on a helper line is a frame. The way is remembered always, as a setting (the owner: fewer switches than repetitions). Lessons mirror a half sketch so. | S | after the gradient work (bg1) |
| **Helper lines end at the frame of the sketch** (the owner, 2026-12-31: "do not let the helper lines run beyond the borders of the sketch; the sketch is just that area where they are shown"). Drawn only inside the plane frame; geometrically still endless (crossings, snapping, Mirror about them as before); the frame is the drawing plus the margin, and LEVEL and UPRIGHT helper lines stretch it (they belong to the sketch), lines at an angle are only cut; clicks and snaps outside the frame work as before (the frame only shows where the sketch is and how it is turned). | S | after mcp1, one work with the gradient |
| **The ground of the view is a vertical gradient** (the owner, 2026-12-31): top #1E293B (dark slate blue, meets the ribbon without a hard edge), middle #13222C (deep blue-green, where the work plane lies), bottom #0B1117 (nearly black, depth above the status lines). Three colour settings and a switch; the light theme gets its own three; pictures made by `picture` stay white. | S | after mcp1 |
| **Old lessons and the new Fit** (found 2026-12-31): the lesson 2.6 (published, not to be changed) plays to the end on 0.0.147 at 1800 x 1220, and stops at step 162 ("the point is not seen") on 0.0.149, 0.0.150 and 0.0.151 at that size; at 1600 x 1200 it plays. The new Fit (0.0.149) shows the work larger, and a point the lesson then clicks lies outside. Wanted: a lesson says which program it was made for (`ui:made_for "0.0.151"`); a lesson that says nothing was made before 0.0.149 and gets the old Fit (the sphere, 0.35 of the window) while it plays; new lessons say it. And the played check of every release plays all lessons at 1600 x 1200 AND 1800 x 1220. | S | with the next program work |
| **A lesson that plays here stops in the owner's window** (2026-12-31, Windows, real window 1800 x 1220, video card): after a FRAME that picks sketch lines and Mirror the copies are not there (old and new lesson 2.8). Not reproduced here: headless, real window on a virtual screen, real time, his settings, his size, screen scale 1.25 and 1.5, a moving mouse. The work mcp1 (MCP tools for the window, a log line per step of a show) is there to find it. Until found: no lesson with frame + Mirror is given out as checked. | S | NOW (mcp1) |
| **Found while lesson 2.8 was remade the owner's way** (0.0.150, 2026-12-31). (1) MCP answers nothing while a show plays and after it: cad_state timed out twice in the owner's window (the first real use of MCP); a show cannot be started by a command (`theatre` is only a word of --run; `open file x.cdc` starts it). (2) upright edges behind the body are clicked one by one, many twice: no frame, no "all edges like this one", no face click takes them (36 clicks for the rounds of the hollows). (3) the sketch has no Trim and no Split: every wall line must end exactly where the next begins. (4) Offset cannot take picked lines (one line number or all); its tab Stroke has no Corners choice. (5) Fit drops the helper lines once a circle exists. (6) a frame drag that starts on a helper line moves the line. (7) a tool panel covers a click in a small window and the lesson goes on. | S | (1) with the log work; (2) and (3) next |
| **The log must be able to explain a lesson that stopped** (2026-12-31: a lesson stopped in the owner's window and not in ours; his log could not say why). Today cadaster-log.txt keeps this run and the one before, so two more starts wipe the run that matters; it does not say the size of the window, the work area, the scale of the screen; a show writes only "begins": no step, no click place, no answer, not the stop. Wanted: (1) at the start and at every resize: window size, work area, screen scale, the set of the ribbon; (2) every step of a show: its number, line, what was pressed or clicked (place in the model and on the screen), the answer, and the stop with its message; (3) the last 10 runs kept (cadaster-log-1.txt ...), a run of a show also as shows/outputs/<lesson>-log.txt; (4) one line to send: Help > "Copy the state" (version, window, work area, scale, settings that differ from the default). | S | NEXT program work |
| **What Fit still does badly** (lessons 2.8 and 2.9 remade on 0.0.149). (1) with Pull open Fit frames the body, not the sketch that is pulled: its circles end up off the view or under the panel. (2) "Fit all" has no button (the Fit button has no corner menu). (3) on an empty sketch Fit cannot help: the first helper lines are drawn small; on helper lines alone it frames only their crossings. (4) a panel opened after Fit covers part of the picture: Fit again by hand; wanted: the view moves aside when a panel opens over a fitted view. (5) a wide flat part in a section view fills 0.2 of the height (right by the rule, poor to look at). (6) a lesson cannot ask whether a sketch point would be seen. | S | with the region work |
| **Regions are chosen in the picture, not by a list** (the owner, 2026-12-31: "I do not like the list way, let it choose regions the graphic way"). Lesson 2.9 was remade so (0.0.148) and found: (1) A FAULT: in a sketch that was pulled from once, a click inside a region picks nothing: the click leaves the sketch mode, a used sketch is not shown outside it, and Pull then takes all regions (steps: rectangle and a separate circle; click inside the rectangle, Pull 2; double click Sketch.1; click inside the circle; Pull takes both). (2) with Pull open a click inside a region only adds or drops it; wanted: a plain click inside takes that region ALONE, Ctrl + click adds or drops, as on lines; and Pull should not start with everything taken. (3) an outline crossed by other lines is many pieces: one click should be able to take the whole outline from inside (e.g. double click). (4) a lesson cannot click sketch lines behind a body. (5) the list in the Pull panel: keep as a readout, or hide behind an arrow - the owner decides. | S | next program work after Fit |
| **What stood in the way while lesson 2.8 (the owner's flat tile 4x4) was made** (0.0.147, 2026-12-31; heaviest first). (1) an array of a part cannot be joined into one body by buttons: Boolean refuses a part with its own array, "Take apart" is only in the right-click menu of the tree; wanted "Take apart" in the panel Array, or Fuse taking an array of the part itself. (2) mirroring a body is two tools: "Mirror copy" only in XY, for YZ Copy + Structure > Mirror; a mirrored part cannot be mirrored again; every join leaves a hidden tool part; wanted one "Mirror and join" with the plane from a clicked face. (3) the sketch cannot be framed: the wheel goes in whole notches of 1.25, so 71 % or 89 %, not 80 %. (4) a tool panel takes the click meant for the sketch and the lesson goes on. (5) a frame in a lesson needs its far corner as a point in space; a helper line picked before Mirror still asks for more pieces. (6) a pull of nine separate outlines with no part yet gives nine parts. (7) a click on a face of a hollow cut open at the side takes the edge of the cut side too; Chamfer with many edges says "no preview" though Enter makes it. | S | with the Fit work; "Mirror and join" next |
| **What stood in the way while lesson 2.9 (the owner's track link) was made** (0.0.147, 2026-12-31; heaviest first). (1) FIT DOES NOT FIT THE DRAWING: Fit leaves a sketch 24 % of the work area wide at 1600 x 1200 and 18 % at 1920 x 1080: it fits the frame of the sketch plane (the drawing plus 10 mm each side) and only to 0.35 of the window (`sketch.plane_margin_mm`, `view.fit_part_of_window`); wanted: Fit takes the drawn lines and fills about 80 % of the free view (without tree, ribbon, status lines and an open panel), in a sketch and on a part; and a lesson cannot ask the size of the window. (2) a helper line at an angle needs a line clicked first; with none clicked it should measure from the X axis of the sketch; the answer after a click on a crossing reads as if the click had missed. (3) lines drawn with different ways (At angle + a chain) are listed as outlines "not closed" though the regions are closed, and Mirror of them made nothing. (4) mirror a body and join: Mirror copy is behind More, the copy must be picked in the tree, the button says Boolean and does Fuse, the copy stays as a hidden part; wanted one tool "Mirror and join" that takes a face of the part as the plane. (5) no helper circle. (6) the Pull panel starts anew each time with every region taken and "inner: holes" back. | S | (1) next program work after the mesh reader; the rest in the queue |
| **A cone pull of a sketch** (owner, 2026-12-30: "later we add a conic tool of pulling a sketch: a point is pulled into a cone, a line into two cones and a prism. In essence our sketch is the apex of a cone that is not built yet. At first everything of the sketch is selected, but one can drop that and pick by a click the geometry that is pulled"): every point of the picked sketch geometry is the tip of a cone that opens with the height; a point gives a cone, a line a cone at each end and a prism between; all of the sketch is picked at the start, a click picks pieces. | O | later (the owner's word); not started |
| **Bodies on bodies: real geometry, not a relief** (owner, 2026-12-30, after a vase with cones on cones could only be made by a script outside the program, and that as a height map: "not a relief, but real geometry"). Wanted: real cones (or any part) set on the faces of a body by the spiral array below, each standing along the normal of the face there and joined to the body as true faces; then the same again on the faces of those cones, and once more (cones on cones on cones). The result is an exact body, not a displaced skin: its faces can be picked, measured, cut. Needs: the spiral array on a curved face; a join of very many small bodies that stays fast (thousands of cones, tens of thousands of faces and their crossings: today's join is not made for that); for vase printing a check that every layer is one closed outline and a limit on the overhang. | O | later, after 0.1.0; not started |
| **A mesh body** (owner, 2026-12-30). The program cannot keep or change a part given by triangles: STL is only written out. Wanted: a part that IS a mesh (read from STL, shown, measured, placed in an assembly, written out again), beside the exact parts; exact tools refuse it in plain words. Goes with the STL mesh guard. | O | later, after 0.1.0; not started |
| **An array as a spiral on a curved face** (owner, 2026-12-30). Arrays go along a line, round a circle and as a chain along a sketch; there is none that covers a body of revolution evenly (the sunflower order: each next copy turned by the golden angle, the same area for each), with every copy standing along the normal of the face there. | O | later, after 0.1.0; not started |
| **A lesson plays right in every window** (owner, 2026-12-29 23:24: lesson 2.42 "played wrongly: I think my window is 1600 by 1200"): names a show can say for the fields and tabs of panels, the rows of the tree, the lines of lists and the buttons of panels; clicks in the view by a point of the model or of the sketch; a lesson that still needs pixels says its window, and the theatre sets that size or does not start; a step that is refused or finds nothing STOPS the show with its sentence (faults 118 and 119); on a stage a new sketch does not turn the view straight at it. | S | handed in 2026-12-30 07:05 (show4), merged with one place where both sides had changed (the panel of Extrude); goes out as 0.0.131 with the next chain. Open: a stage view that scales by the free room (lessons stop at 1280 x 800); names for the rest of the panels |
| **Sizes by the mouse, and a typed number counts only when confirmed** (owner, 2026-12-29 23:27: "yes, all three: graphic input is simply pleasant. But wait for the confirmation: if I type 123, not first 1, then 12, and only then 123. Not confirmed: does not count"): in every field of a number only the field changes while it is typed; Enter or Tab apply it once, Esc puts the old value back; the step of the arrow (1, 0.5, 0.2, 0.1 mm) in the panel; the same step for points while drawing; an arrow to drag for the thickness of Shell, then for Blend and Chamfer when their new panels are merged. | S | handed in 2026-12-30 06:45 (input1), merged with one place where both sides had changed (the panel of the polygon); goes out as 0.0.130 with the next chain. Left for the work on edges: the arrow and the confirmation in Blend and Chamfer (the call is ready: arrow_value.rs) |
| **Part, under the mouse, clicked: three looks told apart at once** (owner, 2026-12-29, with a drawing: "the selection in blue is against intuition"): the face under the mouse gets a pale yellow layer and a yellow outline instead of being painted blue, and nothing else of the part changes; a clicked face gets an orange layer a person sees (0.4 instead of 0.05) and its outline; the one selected last is told apart without yellow. A try with settings alone showed: clicked comes out right, under the mouse needs code (the colour replaces the face's own and takes its shade). | S | handed in 2026-12-30 06:35 (look1c), merged without a place where both sides had changed; goes out as 0.0.129 with the next chain |
| **The scissors on every face of every STEP part** (owner, 2026-12-29: "check on all STEP parts that every face can be cut by the scissors, or on a varied majority"): a survey, no repair: the examples, the generators, the parts made in earlier works and about 170 STEP files of other programs; every face alone and the groups a person would take (a fillet chain, a hole, a boss, a pocket); each result sorted: gone right / refused rightly (and is the sentence understood) / refused wrongly / wrong body. The fault kinds then go to the kernel worker one by one. | S | done 2026-12-30 05:07, partly (351 of about 600 parts; time): of 9075 single faces 27 % are cut right, 1081 are refused although the gap closes, 44 are accepted but wrong, 27 make the body run away, 3736 are refused rightly, 1732 are not decided (free-form surfaces mostly). The repairs: the next row |
| **The menu "More ..." of a right click** (owner, 2026-12-29, with a picture: "it does not look like a context menu (not all the tools, only those that fit the context), it has no pictures, it does not fit on the screen"): today it is the whole old menu of words in one column (Step 1 .. Step 11 of the history, Add, Cut, Cone cut, New part, Hole, Move, Copy, Instance, Activate, Hide, Array, Save STL ...), drawn below the click however long it is. To be: only the lines that fit what was clicked (a face: what is done on a face; a part: what is done with a part), the steps of the history under ONE line that opens them, the ways of saving under one line, a picture on every line, and a menu that never leaves the window (opens upward or beside, and scrolls when it is still too long). | S | running since 2026-12-30 08:50 (menu2) |
| **Twenty toy bricks of one generic system and a small assembly, with a record of every step**: DONE on 0.0.111 (not in the repository yet: 20 parts each one valid solid, a cart of 25 things without a shared volume, a record of 824 lines, a code file that rebuilds all 20 to 0.001 mm3). 18 faults of the program found: faults 34 to 48 below. Only one part was built through the window from start to finish; the others by command. | S | done |
| **A1. `.cdc` = CADaster Code** (step 2): DONE, handed out as version 0.0.99 on 2026-12-28. | O | done |
| **Fault: two-spiral vases** that fail at heights where whole sections coincide. The plainest one (5 lobes, golden ratio) is a pair in 0.0.99 pre 3, not one body. | O, paused | Cause found; with finer walls 2 of 120 random pairs still refused. Goes on when the Opus place is free |
| **The look of the window, as the owner showed it** (step 20): DONE, handed out as version 0.0.100 on 2026-12-28 (smooth letters of true width from the open font Inter, raised and sunk, both themes). Not tried here: the painter of the video card and the dark title bar. | O | done |
| **The sketch side, taken up again on 0.0.104** (the work was stopped from outside on 2026-12-28 15:48; the owner: "I did not stop it"): helper lines as pieces, what lights up, "New sketch" with its ways, the view glides in 0.3 s on the mechanism of the zoom, Move from point to point, mirror without a link, a parallel at a typed distance. | O | running since 18:55 |
| **One part modelled a third time, now by construction with helper lines** (no number worked out outside the program), to find what stops a person. | S | running |
| **The show, part 1**: stopped at the same time with code, lesson and 13 tests done; to be brought onto 0.0.104 and finished when the Sonnet is free. | S | waits |
| **Part B (the ribbon)**: one height in every set, tabs in several rows with the setting of three values, the same tools in both sets, a new set by one command (W.n, W.t, W.p, W.q); brief written; for whoever is free first. | O or S | waits |
| **NEXT for the Sonnet, by the owner's order of 2026-12-28: TWENTY TOY BRICKS AND A SMALL ASSEMBLY, WITH A RECORD.** The worker changes nothing in the program: it USES it as a person would (the first time through the window, button by button), builds 20 different parts of one generic brick system in the double size, studs 16 mm apart (no brand anywhere; an assembly, not for printing yet) and puts them together, and writes down every step: tab > group > button, the command, the values typed. From the record come the first code file (`bricks.cdc`, with a function for a brick of n x m studs) and later the first teaching show. Every fault met is written down too. | S | waits for the Sonnet to finish step 1; the brief is written |
| **THE SHOW, part 1** (steps 32 and 33 begun; owner wants to record a teaching video): first the three wishes for the command line (one command for the size of the window, several commands in a line, paste), then: a code file plays the window: the space `ui`, a clock, a drawn cursor that glides and shows presses, a stage of its own, one real lesson. | S | started 2026-12-28 13:20 |
| **Then for the Sonnet: KEY SETS** (owner, 2026-12-28): the mechanism and the first set "direct" (item W.j); the brief is written. | S | after the toy bricks |
| **Step 1, the window faults the owner hit**: DONE, handed out as version 0.0.101 on 2026-12-28 (list of sets at its button, a click of the wheel ends a chain open, Move takes a sketch clicked in the view, four Show switches, New > Sketch, the export says what became of a thread, Delete for a line of a sketch, `ribbon list`, the wheel on the tabs). Left open: the tick "real thread" in the save of STL; lines are renumbered after a delete (the sketch work gives them lasting ids). | S | done |
| **This plan**, the quick wins (docs/quick-wins.md) and the checked answers (docs/answers-2026-12-27.md) | S | 2026-12-28: finished, with ONE order of steps (see The sequence) |

## The sequence

> Two more plans of 2026-12-28 from a study of 63 pages (a worker's reading through a summarising tool; have and lack tried on 0.0.99): **docs/plan-planes.md** (the planes of sketches) and **docs/plan-selection.md** (selecting anything).
> And **docs/plan-modelling.md**: the whole chapter on making and changing 3D models laid beside what we have (a worker's study of 180 pages through a summarising tool, 51 pages not read; have and lack tried on 0.0.99 by commands, not in the window).

> **Sketching has a plan of its own since 2026-12-28: docs/plan-sketching.md** (the flow, have and lack, seven works S1 to S7 of the Opus lane). It replaces the lines 3a to 3c of the short list.

> **Changed by the owner on 2026-12-28.** The gate is version **1.0.0**, not 0.0.99: 1.0.0 gets the licence; before it "we make as many changes as we like".
> So "before the release" and "after the release" below mean before and after 1.0.0, and the gate stands where the owner puts it, not at a number of steps.
> Every finished work gets a version of its own again and is handed out: 0.0.99 (`.cdc`), 0.0.100, 0.0.101, ... The rule of packets of 2026-12-27 is withdrawn.


ONE order in which features are added. The groups below are the reference; the numbers there are items, the numbers
here are steps. A step is one packet for one worker (S = hours, M = a day, L = several days). Lane S = Sonnet, lane O =
Opus; two neighbouring steps of different lanes run together and are chosen to touch different parts of the program
where possible (not checked file by file). The weekly debts day stands between steps (in italics): both lanes stop new
work and close debts from docs/architecture-debts.md. Its place is an estimate; on a fixed weekday it falls wherever the work is.
Nothing stands before a step it needs.

**The release gate is step 17.** Before it: the faults you hit, the work that everything else stands on, the old list
promised before the release, and the small wishes. The big new tools come after it: if all of them had to be in 0.0.99,
the release would move from step 17 to the far end of this list. The old list is kept with three changes: STL to part
gets only its first slice (cylinders and holes) before the release; the tool assembly is built in a simple form that
does not wait for E4 (assumed possible, to be checked when its packet is written); the profile editor waits for the panels (B18).

Parts of an item built in different steps: B20a the look sheet, B20b the look; C3a check, C3b fill; C4a tangents, C4b skin
and cap; D4a, D4b; E1r first relations, E1r2 the rest; E3 symmetry and face ties, E3m motion ties; E6a perspective,
E6b camera with photo; F4a parts, F4b joints; F5a fixed cable, F5b moving cable; H1.2a views, H1.2b frame and sections;
A3a first tutorials, A3b the rest; B12b see-through per place; P5a measure and test script, P5b split into crates;
old 18b2 the later slices of old 18b.

**Steps 2 and 4** finish what is already started. **Steps 6 and 21** let nothing else be merged while they run. During step 6 lane S only goes on with the documents of step 5.

### Before the release

**1. [S, L] Window faults you hit (paused packet)**
- built: B1, B2, B4, B7, B10, B13, B14, B17, B19, P8; needs: -; unlocks: 3, 5, 17, 22, 33
- done when: delete a sketch line; middle click leaves the line open; `ribbon list`

**2. [O, L] `.cdc` code files (running)**
- built: A1, old 17; needs: -; unlocks: 4, 6, 11, 16, 17, 31, 32, 84
- done when: run a `.cdc` file and see the part

**3. [S, L] Quick wins, show switches, "Delete" on a part row, the undo crash; origin lines, U and V, sketch refusals**
- built: B15, W.c, W.h, KF10, B3, B5, S.d; needs: 1; unlocks: 16, 17
- done when: "Show all" works; the sketches can be hidden; a new sketch shows the two lines; boxes say U, V

**4. [O, M] Two-spiral vases that fail at whole sections (paused)**
- built: KF3; needs: 2; unlocks: 6, 17
- done when: the 5-lobe golden-ratio vase is one body

**5. [S, M] Measure build times, test script, built files; a look sheet and the sketching study (documents only)**
- built: P5a, B20a, B8; needs: 1; unlocks: 6, 20, 21
- done when: the measured times in the plan; a page with pictures you approve

*Then debts day 1 (lead, both lanes stop): what the split left over; the note for workers.*

**6. [O, L] Nothing else is merged meanwhile. Each feature declares its own things; the four big files split**
- built: P1, P4, P9; needs: 2, 4, 5; unlocks: 7, 8, 9, 10, 11, 12, 14, 15, 16, 17, 21, 41, 51, 70
- done when: program looks the same; a new button touches one folder

**7. [S, L] Set "direct" fits 1200 pixels, Modeling first; a button shows its sub-tool chosen last; the nine commands get buttons; the "not built" buttons are decided**
- built: W.a, old 12, W.f, W.g, W.i; needs: 6; unlocks: 16, 17, 29
- done when: at 1200 pixels every tab of "direct" shows all its groups; you pick "by center" in the corner of Rectangle and the button on the ribbon is "by center" from then on, also after a new start; all of Modeling can be clicked; the list of grey buttons

**8. [O, M] A refusal says what was tried; tests compare what was built**
- built: P6, P7; needs: 6; unlocks: 13, 15, 17, 30, 34, 71, 73, 82
- done when: a refused cut names every way tried

**9. [O, L] Thread command with finished ends; second colour of a simplified bolt**
- built: old 16, K.b; needs: 6; unlocks: 15, 17, 85
- done when: cut a thread with a relief groove

**10. [S, L] Tool panels with tabs, movable, sizable, remembered; own ribbon tabs**
- built: B18, W.e, B9; needs: 6; unlocks: 14, 16, 17, 20
- done when: drag a panel, restart, it is where you left it

**11. [O, L] Places by a law (spirals, rings); remake the two vases**
- built: old 13; needs: 2, 6; unlocks: 15, 17
- done when: a phyllotaxis of holes from one command

**12. [S, M] Settings as a tree; table filter**
- built: B16, N14; needs: 6; unlocks: 16, 17, 37
- done when: Bolts > ISO 4017 in a tree

**13. [O, L] STL to part, slice 1: cylinders and holes**
- built: old 18b; needs: 8; unlocks: 15, 17, 83
- done when: a plate with holes from STL has real holes

**14. [S, L] Editor of the vase profile; tool assembly for live cutting tools (simple form)**
- built: old 15, old 14; needs: 10, 6; unlocks: 17
- done when: drag a point of the profile, the vase changes; move the tool, the hole moves

**15. [O, L] Settings and logs not beside the program; tune the default numbers; look over the numbers page**
- built: old 18c, T.a, I.d; needs: 8, 13, 11, 9, 6; unlocks: 17
- done when: all examples and vases build; the program folder stays clean

**16. [S, L] Guides and commands up to date, small script and file faults, "Connect to Claude"**
- built: C.e, I.g, C.c, C.d, KF12, KF15, I.f, A5; needs: 7, 10, 12, 3, 2, 6; unlocks: 17
- done when: a guide page matches what you see; Claude finds CADaster with no window

*Then debts day 2 (lead, both lanes stop): docs and notes; old words in commands.md.*

**17. [O, M] RELEASE 1.0.0 (the gate: the licence with paid commercial use starts here): builds, installer, file types, fork name in title and About**
- built: old 19, G1, L.n; needs: 1, 3, 7, 10, 11, 14, 13, 15, 16, 12, 9, 2, 4, 6, 8; unlocks: 18, 19, 20, 21, 22, 25, 26, 31, 34, 37, 38, 68, 70, 71, 73, 80, 82, 83, 85
- done when: you install it on your Windows and it opens your files

### After the release

**18. [O, L] The frame tool, slice 1: faces follow their neighbours; drag a frame, type a distance**
- built: K.mf, C2; needs: 17; unlocks: 23, 28, 35
- done when: frame one end of a plate, pull 10 mm, it grows

**19. [O, M] See-through drawing; green preview; a part can be see-through**
- built: K.see, B11, B12; needs: 17; unlocks: 31, 41, 42
- done when: the pull preview is green and you see the edges through it

**20. [S, L] The window looks pressable; tabs light up; darker style**
- built: B20b; needs: 17, 5, 10; unlocks: -
- done when: buttons look like buttons

**21. [O, L] Nothing else is merged meanwhile. The app is split into crates**
- built: P5b; needs: 6, 5, 17; unlocks: 36, 38, 56, 74
- done when: a small change builds much faster

**22. [S, L] Trim, extend, corners; turn, mirror, copy lines; helper circles and points**
- built: S.a, S.b, N15; needs: 17, 1; unlocks: 25
- done when: trim two crossing lines

**23. [O, M] Edges and corners can be picked**
- built: M.sel; needs: 18; unlocks: 24, 27, 28, 29
- done when: click a corner, it lights up

**24. [O, L] Selection by type and by rule; selection list**
- built: C1; needs: 23; unlocks: -
- done when: pick all holes of 6 mm at once

**25. [S, L] Project onto the sketch, planes by points, picture to draw over; view tools, perspective, redo**
- built: W.b, W.d, E6a, N1, C5, N6, N11; needs: 17, 22; unlocks: 76
- done when: Redo works; click an edge, it appears in the sketch

**26. [O, L] Directions of lines and axes; placing by small smooth steps**
- built: E2, C8; needs: 17; unlocks: 27, 40
- done when: a part glides into place; a line shows its arrow

**27. [S, L] Place by faces, points, axes, with flip and distance**
- built: C7; needs: 26, 23; unlocks: 35, 40, 47
- done when: set one face onto another with two clicks

**28. [O, L] Change radius, turn, replace, align, copy and paste faces**
- built: M.a; needs: 18, 23; unlocks: 30, 36, 83
- done when: click a hole, type a new radius

**29. [S, L] Right click by face, edge, corner; light under the pointer; pull menu; selection modes**
- built: M.b, M.c, old 0c, N10; needs: 7, 23; unlocks: -
- done when: add or cut from the menu; the menu differs on a face and on an edge

*Then debts day 3 (lead, both lanes stop): what has piled up.*

**30. [O, L] Rounds: check every kind, then changing radius, corners, the refused cases**
- built: C3b, KF6, C3a; needs: 8, 28; unlocks: -
- done when: a round with two radii; the list

**31. [S, L] Wall thickness, draft colours, part check; saved sequences of actions**
- built: C.a, C9, N3, N2; needs: 2, 17, 19; unlocks: 33
- done when: record, save, run again; thin places are red

**32. [O, M] `ui` commands and a clock in `.cdc`; a show may use everything of the window, on a stage of its own**
- built: C.b; needs: 2; unlocks: 33
- done when: a script opens Settings, changes a ribbon set and saves a file while you watch, and afterwards your own settings and files are as before

**33. [S, L] Showing scripts: the drawn three-button mouse that points, pressed buttons light up, text bubbles**
- built: A2; needs: 32, 31, 1; unlocks: 35
- done when: press play: the drawn mouse glides to Rectangle, its left button lights up, the button is drawn pressed, the rectangle appears; a turn of the wheel shows its arrow while the view zooms; no real click was sent

**34. [O, L] Mirrored vases still refused; `common` and `cut` as fast as union**
- built: KF2, KF17, KF16, KF5; needs: 8, 17; unlocks: -
- done when: the four vases build; the pair cuts in seconds

**35. [S, L] Six tutorials as showing scripts**
- built: A3a; needs: 33, 27, 18; unlocks: -
- done when: each plays to the end

**36. [O, L] Stable names of faces**
- built: K.s; needs: 21, 28; unlocks: 39, 48, 75, 84
- done when: change an early step, a fillet stays on its face

**37. [S, M] Tables: holes, fits, shafts, chamfers, rounds**
- built: F7, F9; needs: 12, 17; unlocks: 43, 51, 66
- done when: H7/g6 gives the numbers

**38. [O, L] What an assembly keeps; protected parts**
- built: E4; needs: 21, 17; unlocks: 40, 41, 42, 45, 49, 51, 52, 54, 63, 65, 66, 76
- done when: a protected part refuses a change

**39. [O, M] Groups of faces with main tags; dimensions of a thread as one thing**
- built: D3; needs: 36; unlocks: 45, 48, 62
- done when: a thread is picked as one

**40. [O, L] Relations, slice 1: distance, coincident, fixed**
- built: E1r; needs: 38, 27, 26; unlocks: 44
- done when: move one part, the tied one follows

**41. [S, L] Numberers; see-through set for one place in an assembly**
- built: D1, B12b; needs: 6, 38, 19; unlocks: -
- done when: two assemblies number their own parts; one instance is glass, the other not

**42. [O, L] Overlaps shown; drag stops at contact; meant overlaps marked**
- built: N7; needs: 38, 19; unlocks: 46, 47
- done when: overlap is red

**43. [S, L] Tables: keys, pins, circlips, bearings, bushings, seals; tolerances and roughness**
- built: F8, F10, F15; needs: 37; unlocks: 47, 50, 53, 55, 78
- done when: pick a key for a shaft

*Then debts day 4 (lead, both lanes stop): what has piled up.*

**44. [O, L] Relations, slice 2: angle, square, parallel, tangent, symmetric, rigid**
- built: E1r2; needs: 40; unlocks: 46, 62
- done when: an angle tie holds

**45. [S, L] Tags on faces, parts, assemblies; show only a tag; mass of chosen parts**
- built: D2, N13; needs: 39, 38; unlocks: -
- done when: "show only G1" and its center of gravity

**46. [O, L] Motion: drive one value and watch**
- built: E.a; needs: 44, 42; unlocks: 49, 52, 64, 67, 69, 81
- done when: a slider runs and stops at a wall

**47. [S, L] Examples: toys and simple parts, print-in-place hanger, small engine**
- built: X2, X3, X1; needs: 42, 27, 43; unlocks: 57
- done when: the hanger prints assembled; the example opens and prints

**48. [O, L] 3D dimensions, slice 1: distance, angle, radius, kept with the model**
- built: D4a; needs: 39, 36; unlocks: 50, 60
- done when: a dimension stays after a change

**49. [S, L] Exploded view and stored states**
- built: E.b; needs: 38, 46; unlocks: 61
- done when: one button takes the assembly apart

**50. [O, L] 3D dimensions, slice 2: chains, tolerances, datums**
- built: D4b; needs: 48, 43; unlocks: -
- done when: a tolerance on a chain

**51. [S, L] Springs, rubber elements and their tables**
- built: F1, F11; needs: 6, 37, 38; unlocks: 52, 81
- done when: a spring of a given size

**52. [O, L] The upper assembly changes inner parts; springs squash**
- built: E5; needs: 38, 51, 46; unlocks: -
- done when: a cylinder gets longer in one assembly only

**53. [S, L] Robotics, slice 1: motors, servos, mounts as parts; electric and enclosure tables**
- built: F4a, F16; needs: 43; unlocks: 63, 67
- done when: place a servo and its mount

**54. [O, M] Drawing opens in the same window or a second one**
- built: H1.1; needs: 38; unlocks: 58
- done when: a tab "drawing" beside the model

**55. [S, L] Tables: gear modules, belts, chains, couplings, linear guides**
- built: F12; needs: 43; unlocks: 57
- done when: a pulley from a table

**56. [O, L] Outlines and hidden lines**
- built: K.hl; needs: 21; unlocks: 58
- done when: a front view with dashed hidden edges

**57. [S, L] Construction set with beams, pins, gears**
- built: F3; needs: 47, 55; unlocks: -
- done when: two beams print and fit

**58. [O, L] Drawing sheet with views from the model**
- built: H1.2a; needs: 54, 56; unlocks: 59, 60
- done when: front, top, side on a sheet

**59. [S, L] Frame, title block, section and detail views**
- built: H1.2b; needs: 58; unlocks: -
- done when: a full sheet

*Then debts day 5 (lead, both lanes stop): what has piled up.*

**60. [O, L] Dimensions on the drawing; pre-drawings carried by a part**
- built: H1.3, D.b; needs: 48, 58; unlocks: 61, 72
- done when: dimensions follow a change

**61. [S, L] PDF and DXF; bend table; parts list columns; the last tutorials**
- built: H1.4, D.a, A3b; needs: 60, 49; unlocks: -
- done when: a PDF you can print in black and white

**62. [O, L] Ties inside one part: symmetry, faces**
- built: E3; needs: 44, 39; unlocks: 64
- done when: two faces stay symmetric

**63. [S, L] Circuit boards**
- built: F2; needs: 38, 53; unlocks: -
- done when: read a board file

**64. [O, L] Motion ties: gear, rack, cam, screw**
- built: E3m; needs: 46, 62; unlocks: 81
- done when: turn one gear, the other turns

**65. [O, L] Cables, slice 1: path through clips, length, fastening**
- built: K.path, F5a; needs: 38; unlocks: 69
- done when: the cable length is shown

**66. [S, L] Bolted joint as one object**
- built: E.c; needs: 38, 37; unlocks: -
- done when: one click: bolt, washers, nut, holes

**67. [O, L] Robotics, slice 2: joints with limits, a posed arm**
- built: F4b; needs: 46, 53; unlocks: -
- done when: pose an arm

**68. [S, L] Import and export: reports, options, OBJ and others if wanted**
- built: I.e, N9, N16, N18; needs: 17; unlocks: -
- done when: a report after STEP import

**69. [O, L] Cables, slice 2: move by stiffness, length, bend**
- built: F5b; needs: 65, 46; unlocks: -
- done when: the cable follows the arm

*Then debts day 6 (lead, both lanes stop): what has piled up.*

**70. [S, L] Sheet: how bends end and meet (reliefs)**
- built: F6; needs: 6, 17; unlocks: 72
- done when: choose a round relief

**71. [O, L] Kernel faults: slow unions; shell, offset, delete face, draft**
- built: KF4, KF7, KF8, KF9, KF11; needs: 8, 17; unlocks: -
- done when: the listed cases build

**72. [S, L] Sheet: hem, offset flange, punch, stamp, bend on a line, more**
- built: K.g, F13, F14; needs: 70, 60; unlocks: -
- done when: a hem on a flange

**73. [O, L] Cut by a plane, mirror in any plane; small kernel and app faults**
- built: K.a, KF1, KF13, KF14; needs: 8, 17; unlocks: -
- done when: cut a part by a slanted plane

**74. [S, L] Several views, lock a view, 3D mouse; colour chooser**
- built: N8, N12; needs: 21; unlocks: -
- done when: two views side by side

**75. [O, L] Surfaces, slice 1: tangents on a loft**
- built: C4a; needs: 36; unlocks: 77
- done when: a loft leaves a face smoothly

*Then debts day 7 (lead, both lanes stop): what has piled up.*

**76. [S, L] A camera with a photo in the scene**
- built: E6b; needs: 25, 38; unlocks: -
- done when: the photo lies behind the model

**77. [O, L] Surfaces, slice 2: skin over a net of curves, cap**
- built: C4b, N17; needs: 75; unlocks: 79
- done when: a skin over four curves

**78. [S, L] Recognise standard parts and joints in a STEP**
- built: E.d; needs: 43; unlocks: -
- done when: it proposes "M8 bolt"

**79. [O, L] Surface tool: close holes, then reshape**
- built: K.c; needs: 77; unlocks: -
- done when: a broken STL becomes a part

**80. [O, L] Gears, all old items; bevel gears**
- built: K.e, K.bg; needs: 17; unlocks: 81
- done when: a bevel pair

**81. [S, L] Examples: door closer; mechanism with bevel gears**
- built: X5, X4; needs: 80, 64, 46, 51; unlocks: -
- done when: it turns; the door closer moves

**82. [O, L] Faster booleans; fast previews**
- built: old 18, K.d; needs: 8, 8, 17; unlocks: -
- done when: the slow vases take seconds

**83. [O, L] STL to part, slices 2 and 3; rounds of imported parts**
- built: old 18b2, N5, N4; needs: 13, 28, 17; unlocks: -
- done when: rounds come back from STL

**84. [O, L] Live sketches; multi-fillet, hatching, named values, parametric mirror**
- built: S.c, K.f; needs: 36, 2; unlocks: -
- done when: change a sketch, the sweep follows

**85. [O, L] Real thread in STEP; smaller files, faster reopening**
- built: I.a, I.b, I.c; needs: 9, 17; unlocks: -
- done when: a .cdf reopens in seconds

*Then debts day 8 (lead, both lanes stop): the list is read again.*

### Not scheduled

| Item | Why |
|---|---|
| B6, G2 | Rules of work, in force always. |
| E1 | A rule: placing stays free; relations hold only in their mode (built in the relations steps). |
| G3, C6 | Done: this plan and the sorted reference topics. |
| H2 | Is the debts days between the steps. |
| P2, P3 | Closed on 2026-12-27. |
| A3, A4, E3, E6, C3, C4, D4 as whole rows | Built in slices, see above. |
| F.a printed housings | Its scope has to be agreed first. |
| Rebuild a model from a photo (part of E6) | No way known to do it well yet; look again after step 76. |
| Simulation with forces | The owner asked for motion without physics. |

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
| B3a | The owner again, 2026-12-28, after 0.0.101 ("where are they? I press New project: empty"): the two endless lines are the U and V axes of the sketch, as HELPER lines: shown at once in an empty project (on XY, where the first drawing lands), in EVERY sketch through its own origin, with the letters U and V, lit as helper lines. Then: each can be picked and deleted singly (a kept flag per sketch). | (run 0.0.101) a new project and a new sketch show the grid and the world axis only. The sketch work S1 draws them, but only while a sketch at the world origin is open, and does not keep them. | S | - | first half into 0.0.102 (added to the integration), second half in the packet of comments on 0.0.101 |
| B3b | The owner's correction of B3a, same day: "The lines are ORDINARY helper lines; they can be deleted, dragged, turned; they are only put there at once, so that there is something to measure from." So: no letters, no special lighting, no kept flag; two ordinary stored helper lines written by the new-sketch action of the window; an empty project previews them on XY. They may be a little lighter in the dark theme and a little darker in the light one. Dragging and turning of helper lines, where missing, is in the packet of comments on 0.0.101. | - | S | - | into 0.0.102 |
| B3c | The owner, same day, on how they are made: "Undo removes the created sketch. Whether the origin lines are drawn is a parameter inside the command that creates the sketch." So: one name-value pair on every sketch-making command (`origin_lines on\|off`); with `on` the command makes the sketch with its two ordinary helper lines; no extra commands, no grouped undo. The pair left out means none (old files replay unchanged); the window always writes it, following the setting. | - | S | - | into 0.0.102 |
| B3d | **No typed length for a line that exists; only shifts** (owner, 2026-12-28, replacing the lead's "a typed length moves one end": "typing a length into stretches is not admissible in a CAD without parameters; we have only shifts; for shifts there are many tools too: giving the start and the end position is a tool of its own"). The window no longer sets the length of a drawn line by a typed number (a NEW piece still takes typed length and angle); the command `len` stays for old projects only. Move gets the way "2 points" (from a caught point to a caught point). Every shift keeps what is moved unchanged; the other lines change their size. | (run 0.0.102) a typed length of a drawn line moves both its neighbours outwards. | S | - | in part A of the comments on 0.0.101 |
| B3e | **The fields beside the mouse while drawing** (owner, 2026-12-28, with a picture of 0.0.102): a row on top, in one line, with the place of the point in the sketch; below Length and Angle the two differences from the start of the piece (where U and V stand today); the letters are X and Y, not U and V. | (owner's picture) Length, Angle, U, V; no differences. | S | - | in part A of the comments on 0.0.101 |
| B5 | Coordinates of a sketch are U and V; angles: 0 right, 90 up, -90 down. | (run, code) fields are called X, Y. Angles already count this way from the X of the sketch (setting `sketch.typed_angle axis`; `last` counts from the line before). Whether commands and messages should say U, V too must be fixed. | S (names in the window), M (everywhere) | - | S |
| B19 | Group New holds "New sketch": press it, then choose how and where to lay it. | (docs) "New sketch" exists in the set "default" (tabs Sketch, Model) and in a corner of "direct"; not in the group New of "direct". | S; M with the ways "3 points", "parallel at a distance" | - | S |
| B19w | "New sketch" opens the WAYS and leads through their picks: on a picked plane or flat face, at a distance from one, by a point and a direction, by three points, by numbers (owner, 2026-12-28: "now the only choices are literally the ones drawn beside it"). | (owner's picture of 0.0.101) the list under New holds only XY, XZ, YZ at the origin. | M | - | same packet |
| B8 | Study how the reference sketches and take what is better. | The lead keeps a private note that sorts the reference pages (we have / could be built / not ours). | S (study) | - | S |
| S.a | 2D change tools: trim, extend, split, make a corner; round or cut a corner; turn, mirror, scale, copy lines. | (docs: ribbons-check) all "not built" in the set "direct". | L | B1 | S |
| S.b | Helper circles, helper points, bisector; rectangle by 3 points; circle touching two lines; arc by center and ends; spline by control points; slot; point. | (docs) "not built". | M | - | S |
| C5 | Projection onto the active sketch: a clicked point, edge or outline of a part or of another sketch falls square onto the plane, as real or as helper lines. | (docs) "Project" is "not built". The section of a mesh into a sketch exists (`mesh.section`). | M for points and straight edges, L with all curves | - | S, curves O |
| C8 | Sketch lines have a direction (from, to) that is seen and used. Axes of holes, bolts and round things have a direction too. | (assumed) lines keep two end points but no direction is shown or used. Cylinders have an axis in the kernel (code). | M | design: what uses it (E1, C7 flip) | O designs, S builds |
| S.c | Draft, loft and sweep follow sketches that changed; offset, text and tangent pieces stay linked ("live sketches"). | (docs) computed once; a sweep does not follow. Owner: later, after the release. | L | - | O |
| S.d | Sketch refusals: an open text sketch shows a size on every side; no command draws an open arc; a text pulled as a new body makes one part per piece. | (docs: old plan) | S each | B10 helps the first | S |
| S.d2 | **The family of shifts** (owner, 2026-12-28: "for shifts there are many tools"): by a typed way, by two points (start and end position), by dragging, along a picked direction, up to a picked thing; one tool Move with ways, for pieces of a sketch as for faces and parts. To be laid out with the positioning methods of group C. | (code) typed U and V, dragging. | M | - | after part A; with the work "Change" (S6), which must offer no typed sizes |
| S.d3 | **Mirror in a sketch, without a link** (owner, 2026-12-28: "add mirroring, without a link"): picked pieces are copied to the other side of a picked line; nothing ties the copy to its original. | (a Sonnet as the user) a sketch cannot be mirrored: the second half of an outline was typed again with the signs turned. | S | - | O, running |
| S.d4 | **A parallel at a typed distance** (owner, 2026-12-28: "a line through the centre at an angle, and a parallel to it shifted by the radius"): the helper Parallel takes a typed number instead of the point. | (code) Parallel takes a line and then a point. | S | - | O, running |
| S.d5 | **A line at an angle that ends on what it meets, and a line that touches a circle at an angle** (owner, 2026-12-28: "why are there no tangents at an angle and no lines from a point at an angle?"). A line from a point at a typed angle exists (the field Angle), but its length must be known; the catch "tangent" holds a line only on the way out of an arc. These two are the first of the ways of Line (S.e). | (run by a Sonnet) the points where a line touches a circle were worked out outside the program, to six decimals. | M | - | O, right after the running work |
| S.d6 | **A typed number pulls only while a pull tool is on** (owner, 2026-12-28: "this is a fault: a pull only after the mode of pulling is switched on"). | (run by a Sonnet, 0.0.104) a number typed in the helper Parallel, or with nothing picked, is collected as "height of the body" and Enter pulls the open sketch. | S | - | O, running |
| S.d7 | **Catching while drawing, mended** (owner, 2026-12-28: "mend the catching; while Shift is held there is no catching; and when parameters are entered through Tab the catching is not taken into account"): one order of what is caught (a crossing before the holds and before the whole-millimetre step), Shift held = the mouse's own place, a typed number is never changed and what is not typed then follows the mouse freely. | (run by a Sonnet, 0.0.104) faults 19 to 23 below. | M | - | O, running |
| B11s | **A pull that starts at a distance from its sketch** (owner, 2026-12-28: "a pull not from the sketch, but from a distance from it, from a surface off it; then the sketch need not be moved either"): Extrude gets a Start (a typed distance along the normal, or taken from a picked flat face parallel to the sketch; no link to the face afterwards); the height counts from there. | (run by the lead) today the sketch is moved along the part between the pulls (`place row ... dz`). | M | - | O, second hand-in of the running work |
| B11t | The owner's own form of B11s, same evening: "I would shift the sketch virtually, and then as usual: a pull there, here, asymmetric or symmetric. After the confirmation the sketch returns to its place." So: a field Shift in Extrude (the outline shown as a ghost at that distance; typed, dragged, or taken from a picked parallel face; the sketch itself never moves), and four ways of a pull: along, against, two heights (one each way), one height to both sides. Open: whether the number of the symmetric way is the whole thickness (the lead's fill-in) or the height of each side. | (run) one direction per pull; the sketch is moved by `place` between pulls. | M | - | O, second hand-in |
| B11u | The owner, on the lead's question which of two meanings the symmetric pull has: "Both modes are useful, we keep both; the mode is saved, both with their own setting of the parameters; the previous value is entered by one button." So five ways of a pull (along, against, two heights, both sides by the whole thickness, both sides by the height of each), the way remembered between starts, every way with its own last values, and a small button beside every number field that puts the last used value in. The button is written for every panel, used first in the pull panel. | - | M | - | O, second hand-in |
| W.x | **The rule behind B11u, for every tool** (owner, 2026-12-28): where two ways of a tool are both useful, the tool has both, remembers which was used last and what each had; the lead does not ask the owner to choose one. A number field can take its last value by one button. To be carried through the other panels (Fillet, Hole, Move, Array ...) after the pull panel. | (code) panels start from the defaults of the settings; some keep the last value, none keeps it per way. | M | - | with the clean-up (the form is written once) |
| W.y | **A relief on the wall of a vase, from elements** (owner, 2026-12-28: "half an element of the ornament; pulling along we can; then we mirror and repeat as often as needed; and repeat along the generating line"). Tried with the program as it is: it works (one strand, its mirror image, `array along edge` up the wall, `array around`, two `fuse`: 576 strands, one sound body of 1107 faces, under three minutes). What stood in the way, to be mended: (1) a turned body has no edge along its wall, so a thin helper plate had to carry the wall line: an array should take the outline of a sketch or the wall line of a turned body; (2) `fuse` takes one part, not an array (it does take the members of the tool's arrays along, which nothing says); (3) `row:mirror` of an assembly and a mirrored COPY in one word; (4) the lean at the lower ends of the strands is 50 degrees: a strand needs a foot sloped at 45; (5) a ready generator `knit pot` with its own numbers (stitches, rows, size of a strand, the wall line) once the owner says whether it may be public. The first try, a vase with a twist that jumps back at every row, gave only a rough likeness and a pair of bodies: dropped. | (code) all the commands exist; the five points above do not | M | - | after the works that run; a generator first |
| S.e | The ways of the ONE Line button (owner, 2026-12-28), each making real lines: two points; level and upright (an end point or a typed length); parallel to a picked line (through a point, or at a typed distance on a clicked side); square to a picked line (dropped from a point, or from a point on it with a typed length); angle and length; a straight line touching an arc from a point; a straight line touching two arcs; rectangle as four separate lines; a chain of straight lines that need not close and goes on with a new chain after closing; a chain of lines and arcs. And an aid inside every way: a point given by its distances from two picked elements. | (code) `LINE_WAYS`: Line, Arc on, Arc 3 points. Rectangle is a tool of its own; parallel, square, at angle make only endless helper lines; no point by two distances. | L | B7 | O |
| S.f | The tool Point: a plain point of the sketch by a click or typed U and V; picked, moved, removed like a line (also by a dragged frame); helper points (free, middle of a line, center of a circle). | (docs) only a named mark (`mark`); the helper points say NOT BUILT. | M | B1 | O |
| S.g | The ways of a circle, for real and for helper circles alike (owner, 2026-12-28): center and radius, also a series with one center from several radii; three points; a given center touching an element; the same center as a picked circle with typed differences of radius; two ends of a diameter; touching an element and through a point; touching two elements. | (docs) center and radius, two points, three points work; helper circles say NOT BUILT. | L | S.e (picking an element, tangency) | O |
| S.i | The ways of a helper line (owner, 2026-12-28): two points or angle and point; level and upright by a typed value or a click, also a series from several values; touching two circles or splines; through the middle of two points square to their joining line, or dividing in a typed ratio; halving the angle between two picked lines. | (docs) parallel, square, at angle, level, upright, center lines and `aux at .. dir ..` exist; no series, no common tangent, no halving lines. | M | S.e (tangency) | O |
| S.j | The ways of an arc as ONE Arc button (owner, 2026-12-28): three points (the two ends, then a point on it); center, radius and two angles (typed or by two points); center, start and end; the same center as a picked arc; center, radius, begin angle and opening angle; two ends of a diameter; smooth: from an end of something that exists, tangent there, every further point one more tangent arc. Arcs run counter-clockwise. | (docs) only inside the line tool: three points and tangent to the piece before; "centre, start, end" says NOT BUILT. | L | S.e | O |
| S.h | The sketch menu as a whole, laid beside the menu the owner knows (2026-12-28): we lack the plain point, rounding and cutting a corner, drawing over, a line of symmetry, the hyperbola as a shape of its own, the spline by control points, the arc by center, start and end, and the whole group Change (move, stretch, radius, trim) in the set "direct"; a center line exists only as a kind of helper line. Each of these is S.a, S.b or one of S.e to S.g. | (docs: ribbons-check, commands) | - | - | - |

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
| M.a | Change on faces: radius of a cylinder or round, turn a face, replace a face, align, copy, cut and paste of faces or a whole boss/pocket, scale. | (docs) all "not built" in "direct"; move, offset and delete face work. | L to XL | kernel | O |
| M.b | Pull: add / cut / new body and chosen regions in the menu of "direct"; Remove "through everything". | (docs) grey there; the Extrude panel has them (run). | S | - | S |
| M.c | Selection modes for the left button; a one-way handle (a point with one arrow). | none | M | - | S |

## W. Window and look

| Item | What it is | Today | Size | Needs | Who |
|---|---|---|---|---|---|
| B20 | Not flat: everything that can be pressed looks pressable without the mouse on it; the ribbon tabs light up under the mouse; the darker style of the owner's mock-up and the sheet of all tabs as the model for the design (icons stay drawn as lines). | (code, run) flat buttons; no hover light on tabs (owner). | L | a short look sheet agreed first | S |
| B18 | Every tool panel: its ways as tabs at the top; moved by its top left corner, sized by its bottom right corner; place and size remembered per panel. | (run) many panels already have their ways as buttons at the top (Line, Hole, Properties, Distances, Array, Place, Lists). (code) LISTS and Settings can be moved and sized; tool panels are fixed at the right. | L | P1 helps a lot | S |
| B9 | Ribbon tabs: change order, hide, delete your own. | (code) only by editing the file, or unticking every button (answers-2026-12-27.md). | S | - | S |
| B14 | The mouse wheel over the ribbon tabs switches the tab; one setting turns only THIS direction round. | (code) the wheel only scrolls the strip when tabs do not fit. | S | setting e.g. `mouse.tab_wheel normal|inverted` | S |
| B11 | Pull preview: the new body GREEN, nearly solid, the edges of the pulled face seen through it. | (run) the body is grey. The hatching marks which regions are taken (code). | M | see-through drawing (same as B12) | S |
| B11h | NO HATCHING in a sketch and in a pull (owner, 2026-12-28: "do not make it hatched!"). A taken region is a plain fill, see-through if the painters can, the region under the mouse lighter. | (run, picture of the new look) the taken region is a fine blue hatching. | S | - | O, inside S1 |
| B11n | The arrow of a pull points ONE way: along the positive normal of the plane, defined exactly (U cross V; on a face out of the body); it does not turn with the view; a negative height goes against it (owner, 2026-12-28, with a picture). | (code) the hint says "drag the arrow to either side ... minus = the other side"; what the arrow does from the back of a plane is not tried yet. | S | - | O, inside the sketch work S1 |
| B12 | A part can be see-through: set in the part, and for one place in an assembly. | (code, assumed complete) no transparency of bodies. | M; L with correct order on both ways of drawing | E4 for the assembly value | O |
| W.a | The set "direct" fits a narrow window (groups fold into one button); long tips wrap; grey menu lines say why on hover. | (docs: ribbons-check) 1593 px needed at 1200 width. | M | - | S |
| old 12 | The set "direct" brought up to date, tab Modeling open first; later it becomes the default. | (docs) seen on the owner's screen: Sheet Metal open first. | S + the grey buttons | - | S |
| W.b | View tools: pan, turn, zoom, zoom window buttons; view at a face; view center; keep and recall named views; second view. | (docs) "not built". | M (second view L) | - | S |
| W.c | Show: edges, hidden edges, wire, shaded, sketches, helper lines. | (docs) "not built". | M | - | S |
| E6 | A camera with a focal length (perspective), and a "camera + photo" object in the scene to compare a photo with the model and rebuild from it. | (docs) perspective "not built"; pictures under a sketch: "Add image" not built. | M perspective, L photo object, XL rebuild from photo | E4 | O |
| W.d | Redo. Recent files list. Picture to the clipboard. | (code) Redo says "not built"; no recent list. | S, S, M | - | S |
| W.e | Interface numbers: only 67 shared ones are in the table; panel heights and tints are still written in code; wider panels do not stretch. | (docs: old plan) | M | B18 | S |
| W.f | Nine commands have no button although one has a place proposed: rename, move to an assembly, show sketches, what is this face, what is this edge, radius of a vase, version, check a part, all parts as STEP. | (docs: ribbons-check) | S | - | S |
| W.g | The 79 buttons of the set "direct" that say "not built": for each, keep (with the step that builds it), build now if cheap, or remove. Decided once, in one list, and shown to the owner. | (docs: ribbons-check) 79 of the buttons. | S | - | lead with S |
| W.h | On a part row the right-click word "Cut" means delete. It gets the word "Delete" there (and "Cut" stays where material is cut away, if the owner wants). | (code) the word is "Cut", its tip says "delete what is selected". | S | - | S |
| W.i | **A button with sub-tools shows the one chosen last** (owner, 2026-12-28): tool A has the sub-tools A1, A2, ...; the ribbon shows one of them. A click on the button starts the shown one; the corner opens the list; a sub-tool picked from the list starts AND takes the place on the ribbon. Kept per ribbon set, also between starts. Only real kinds of one tool rise (rectangle by corners / by center, circle by radius / 2 points / 3 points, add / cut, ...); a line of a corner menu that is another tool or a plain command stays a line. One place for a family instead of several buttons is the main way the set "direct" gets into 1200 pixels. With it the three sizes the owner names are used on purpose: full height with its name, a third of the height with its name, a third without (three in a column). | (code, 2026-12-28) The sizes exist: `Size::{Large, Tall, Row, Icon}`, in a set file `height = "third"` and `show_label = false`. Corner menus exist, but a picked line only RUNS (`popup_do` -> `run_line`): the button on the ribbon never changes. | M | - | S |
| W.j | **Key sets** (owner, 2026-12-28): several sets of keys and mouse, chosen like ribbon sets; a binding is a key with Ctrl, Shift, Alt or a mouse press with them, and holds everywhere, while a sketch tool draws, or on the ribbon. The set "default" is today's keys. The FIRST new set, "direct", follows the keys and mouse the owner knows (function keys for what is shown, Ctrl with letters for files and undo, arrows turning the view, a click of the wheel as OK, Ctrl and Shift with the mouse for turning, moving, zooming and lists of picks, Alt with the wheel on a face for a new sketch there, letters on the ribbon after Alt). Actions we lack stay in the set as "not built yet". | (code) 35 settings `keys.*`, each one bare key; undo is Z; no sets, no keys with Ctrl. | M | - | S |
| W.k | **The tools at what is picked, by situation** (owner, 2026-12-28: "this menu is very handy: it depends on what is picked and on how many, and it can be set up for each situation"). A small bar (and the right-click menu under it) whose tools depend on the SITUATION: what kind of thing is picked (nothing, a line of a sketch, a face, an edge, a part, an assembly, a plane ...), one or several, and what the thing is part of (a line alone gets no size tool, a side of a rectangle does). Each situation has its own list that the person changes in Settings: add, remove, order; a button finds the situation of what is picked right now; tools that belong to the list but do not fit this very pick are shown dimmed there; one list or all can be put back. The first tool is the usual one. | (docs) a right-click menu exists since 0.0.91 with tools by the kind of row; it does not look at how many are picked, has no bar at the pick and cannot be set up. | L | old 0c (right click by face, edge, corner) is its first slice; picking edges and corners (M.sel) for those situations | S |
| W.l | **Preselect** (owner, 2026-12-28): "first pick a face, only then choose the tool; usually it is the other way round". Both orders must work for EVERY tool: a tool that starts looks first at what is picked and takes what fits it; its panel says what it took; what does not fit is left alone. Go through all tools, list which do it, mend the rest. | (docs, code) some tools do it: Move takes the selected parts, the key X makes the selected lines helpers, Delete takes selected faces. Not tried tool by tool. | M | - | S (the sketch tools: the Opus inside S1) |
| W.m | **Handles on what is picked** (owner, 2026-12-28): a picked line, arc or circle of a sketch shows handles on itself (ends, a point between, the point where it was picked) and dragging them changes its place or shape; a picked face or part shows the handle in 3D, and dragging it does the most likely action. A click on a handle starts the usual tool of the bar at the pick (W.k). | (docs) points and lines of a sketch are dragged with Select; faces by a drag of their own; no handles are drawn on the picked thing. | M | W.l, S1 (dragging pieces) | S after the Opus' S1 |
| W.n | **One height for the ribbon in every set** (owner, 2026-12-28: "why are the ribbons of different size? I thought they have one builder"). | (code) one builder, but a set carries its own height: "direct" 124 pixels (three small rows and the strip of names), "default" the setting `layout.ribbon_height` 114; tabs are as wide as their words in "direct" and at least 96 pixels in "default". Many tests click by pixels, so it is a work with a full test run. | S | - | S, with the next window work |
| W.o | **The command line, three wishes of 2026-12-28** (owner): ONE command sizes the window (`size 1920 1080` sizes the real window and is kept for the next start); SEVERAL commands in one line, separated by `;` as `--run` takes them; PASTE from the clipboard with Ctrl+V into the command line and into every field. | (code) `window.width` and `window.height` set the drawn area at the start; `size` only serves pictures without a screen; the command line takes one command; no clipboard. | S | - | S, first part of the show work |
| W.p | **The same tools in every set** (owner, 2026-12-28, after trying 0.0.101: "I do not understand why default has other tools: it should simply be another set of the same tools, only in another mode"). Every built tool is reachable in both built-in sets, each arranged in its own way; a test keeps it so. | (run) the two sets are two files made from one list of actions, but "default" shows a smaller, older choice. | M | - | in the packet of comments on 0.0.101 |
| W.q | **A new ribbon set by one command** (owner asked how to make one): `ribbon new <name> [from <set>]`, `ribbon delete <name>`, both as buttons on the page Ribbon of Settings. | (docs) today: copy a file of settings\ribbons under a new name by hand, edit it, `ribbon set <name>`. | S | - | same packet |
| W.r | **The view glides** (owner, 2026-12-28: "moving the camera to the sketch must be smooth, 0.3 seconds"): every change of the view the program makes itself is eased over 0.3 s; a setting for the time. | (run by the owner) it jumps. | S | - | same packet |
| W.s | **What lights up shows what it is** (owner, 2026-12-28: "the highlight of real lines and of helper lines is the same; that must not be; I want to see what is lit"): a helper line keeps its dashes and takes its own colour when lit, a real line lights up solid; points, sizes and regions are told apart too. | (owner, 0.0.101) both light up alike. | S | - | same packet |
| W.t | **Tabs that do not fit stand in several rows** (owner, 2026-12-28, with a picture of what he means): every row filled to the full width, the row with the open tab is the lowest and touches the ribbon, a click on a tab above brings its row down; one setting with three values (owner: "all three into the settings"): the row of the open tab comes down (default), the rows stay in place, or one row that scrolls by arrows as in 0.0.101. | (run 0.0.101 at 520 and 760 pixels, both sets) one row that scrolls by two small arrows; the last tab is cut. | S | - | in the packet of comments on 0.0.101 |
| W.u | **The editor of the ribbon in four levels** (owner, 2026-12-28): sets, deeper tabs, deeper groups, deeper buttons; on every level switch, drag, hide, delete, add (a button from the list of all tools, or an own command, macro or `.cdc`), rename; the sub-tools of a button too. Everything it does is a `ribbon` command. Brief written. | (code) the page Ribbon of Settings has tabs and rows, ticks, move by buttons, an own button, an own tab, reset; no dragging, no level of sets or groups. | L | - | S, after the show part 1 |
| W.v | **The pictures of the buttons** (owner, 2026-12-28, with pictures of both sets: "such good pictures in default and such bad ones in direct"; of the list under Rectangle: "the first two are the same, the third is not there at all; and the pictures are wrong, they do not describe the tool"). The same tool has the same picture in every set, the one of the set default; every line of a corner list has a picture of ITS way (rectangle by two corners; by center and corner; turned, by three points); a line that is not built goes or gets built (the turned rectangle). | (0.0.103) Line/Arc, Rectangle and Circle of the set direct took the pictures of default; 36 more buttons of direct carry a picture of their own; the lines of a corner list repeat the picture of their button. | M | - | with the ribbon work (part B) |
| W.w | **The wheel zooms in 0.2 seconds** (owner, 2026-12-28: "make the zoom not instant but an animation of 0.2 seconds"), eased, towards the place under the mouse as today; several notches add up; `--run` and tests do not wait. Belongs with W.r (the view glides). | (run) one notch is one jump. | S | - | S, next |
| C.h | **The handle in 3D, one for all tools** (owner, 2026-12-28): an arrow to drag along, rings to turn about an axis, a ball in the middle; which of them appear depends on the tool. A small window shows the value while dragging, with its sign. The handle can be put elsewhere and turned without drawing a helper (pick its origin, a larger handle appears, drag, accept). The way can be given RELATIVE to another element ("as far as that plate is wide") instead of as a number. | (code) Move has arrows, a pull has its arrow, placing has arrows; each tool draws its own; no rings on a pull, no moving of the handle, no relative measure. | L | the frame tool (C3) uses it; B11n (one arrow) is its first piece | O |
| C.r | **The symbol of a turned pull** (owner, 2026-12-28): turning an outline of a sketch about an axis shows a ring with an arrow about that axis and the mark of its origin. "The angular pull out of a given FACE is another tool": two tools, not one. | (docs) `revolve` turns a sketch; an angular pull of a face does not exist. | S (symbol), M (the face tool) | C.h | O |
| E.q | **Quasi-static animation of a linkage driven by an air cylinder** (owner, 2026-12-28, with a picture of a flap moved by a cylinder and levers; "take real ones": cylinders of the standard sizes as library parts; "we do this later"). | none. | L | relations and motion (E1 to E3), the library of standard parts | O, later |
| E.q+ | **REMIND THE OWNER when the quasi-static motion (E.q) works** (owner, 2026-12-30: "when we have made the quasi-statics, remind me to make this walking bug on one motor, but as a model for printing"): a six-legged walking toy driven by ONE small geared motor through a crank and rods, three legs on each side moving together; to be designed in the program as printed parts (legs, links, frame, crank), its walk checked with the quasi-static motion before printing. His picture of such a toy made of bent wire is kept privately, not in the repository. | (run) not started: waits for E.q | O | E.q | S |

## T. Settings

| Item | What it is | Today | Size | Needs | Who |
|---|---|---|---|---|---|
| B16 | The Settings window has a TREE of pages: e.g. Materials; Standard parts > Bolts > ISO 4017, ISO 4762; Nuts; ...; Program; Look. | (code) one flat list: Materials, tables of add-ons, Program, STL, Ribbon, Look, Add-ons, Numbers, Interface, add-on settings, then one page per norm. | M | - | S |
| T.a | The page with 1273 numbers was never looked over by eye; nobody tried what each does when changed (0 or huge may hang). | (docs: old plan) | M | - | S |
| old 18c | Tune the default numbers before the release so that all examples and vases build; each change with its reason; a file never needs private numbers. | (docs) partly done in pre 1. | M | - | O |

## C. Scripts, commands and tutorials

| Item | What it is | Today | Size | Needs | Who |
|---|---|---|---|---|---|
| A1 | `.cdc`, see "Running now". Then: a panel "Code" with the error line marked, output, Run again, reload when the file changes; a tool for Claude; five examples; a chapter in the guide. | in work | L | - | O |
| C.a | After `.cdc`: saved sequences of actions as named scripts (record what was clicked, save, call from another script with values). | (docs) `macro` files of commands exist (`clear-sketch`); no recording. | M | A1 | S |
| C.b | `ui` commands and a clock in `.cdc`, so a script can SHOW the window being used. A show may use EVERYTHING of the window: every tool, and also File (save, open), Settings and the editing of ribbon sets (owner, 2026-12-28: "all tools and animation for teaching videos"; lessons on saving and on setting up the menus are needed). So what a building code is refused (settings, undo, opening files, the window) is open to a show. The lead's fill-in, for the owner to correct: a show plays on a STAGE: a project of its own, settings changed only while it plays and put back at its end, files written into a folder of the show, so that a lesson from anyone cannot spoil the viewer's settings or files. | (run) `--run` already has click, drag, key, shot, `ui <id>`. (code 2026-12-28) a `.cdc` refuses the spaces `window`, `ribbon`, `script` and `setting:set`, `project:undo`, `file:open`: right for a code that builds, to be opened for a show. | M | A1 | O |
| A2 | **Showing scripts: a theatre that teaches** (owner, 2026-12-28). The program draws a cursor of its own: a mouse with THREE buttons, the middle one with the two arrows of the wheel. The cursor only moves and points. A press is SHOWN, not made: the button of the mouse picture lights up (left, middle, right; an arrow of the wheel for turning it), the button of the window under the cursor is drawn pressed, and the script itself does what that button does. The script sends no click. Around it: the window opens, tabs open, tools are chosen, values are typed letter by letter, up to the finished model; a short text bubble, pause, next, stop. The lead's reading of "teaching videos": a show plays live in the program AND can be written out as a video file (pictures by the program's own `shot`, at an even pace); the owner says whether the video file is wanted. | none. The scripted clicks exist but jump, with no cursor and no timing. | L (the video file: M more) | A1, the `ui` space (C.b), `ribbon list` (P8) so a script names a button, not a pixel | S after O's `ui` |
| A3 | Tutorials like the reference's first projects, each as such a script: a locked block; change it; a tangent model; position parts; reorganise an assembly; reuse a model for a new product; a drawing from a model; a model from an imported drawing; an exploded view. | written lessons with pictures exist in guides/ (nine, docs). | L (six can follow A2; the drawing ones need group R, the exploded view needs E) | A2, C2, C7, R | S |
| A5 | Claude can use CADaster from its start, silently, no window. Add a button "Connect to Claude" that registers it; try it with a real assistant; later: the open window as a server over a local address. | (run) `cadaster --mcp` works with no window; Claude starts it itself once registered (answers-2026-12-27.md). (docs) "not yet with a real assistant". | S (button, guide), M (server) | - | S |
| old 17 | Command form `space:verb { name = value }` for every command (stays readable; `.cdf` keeps the old words). | stage 1 built; rest inside the `.cdc` work | M left | - | O |
| C.c | A refused line: the script must not go on and save a half part under the full name. | (docs) `--run` now exits 1; `--run-strict` stops. Saving after a refusal is still possible. | S | - | S |
| C.d | `--open` alone sets no exit code; a line of 150 kB cannot be given to `--run`; `view fit` fits the active part only; `step file ... row` writes in the sketch frame without saying. | (docs: old plan) | S | - | S |
| C.e | Docs: commands.md head says 0.0.35; it still lists the old words `bolt`, `nut`, `stl <file>` that the program refuses now (run 2026-12-27: "it is: fasteners.bolt", "stl file ..."); Russian guide and commands far behind; guides gone through again with new pictures (old 11). | (docs) | M | - | S |

## D. Data on parts: numbers, tags, dimensions

| Item | What it is | Today | Size | Needs | Who |
|---|---|---|---|---|---|
| D1 | As many NUMBERERS as wanted. A numberer is a rule that gives the next number. Every part gets one; projects have their own kind; inside a project every assembly and sub-assembly has its own. The project number and the article number of its top assembly are different things. | (docs) a part has an article number typed by hand (`part set article`); rows get names with a running number. No numberers. Owner earlier: the team sets article numbers. | L | a design: where numbers live (project, library), what happens on copy and delete | O designs, S builds |
| D2 | TAGS, standard and your own, on faces, models, parts, assemblies, assemblies inside assemblies. A tag is carried by the part OR by the assembly that describes it (the same part counts in one assembly and not in another). "Show only tag G1"; center of gravity of only those. | none. A center of gravity of chosen parts: (assumed) not there; mass is (`parts`). | L | E4, D3 | O |
| D3 | Groups of faces as one thing (a thread = the cylinder and its two chamfers) with one or more main tags. | (code) a thread tag sits on one cylinder or hole. No face groups. | M, L to keep them through changes | stable names of faces in the kernel (they can move when an earlier step changes) | O |
| D4 | Dimensions in 3D on faces and groups: distance, angle (four ways), coordinate and chain from a base, radius, diameter, slots, tolerances, datums, rounding of values, light up what a dimension refers to. They later appear on the drawing. | (docs) measuring only; nothing is kept. Research on drawing rules: docs/research-drawings.md. | XL | D3, stable names | O |
| D.a | Parts list: more columns, welded assemblies, library tables. | (docs) `parts` gives the list. | M, L, M | - | S |
| D.b | Pre-drawings: a part carries views with dimensions already placed; the flat pattern too. | none | part of R | D4 | O |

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
| E.a | Motion: drive one value and watch (animation of relations), stop at a collision, show clashes of parts. | (docs) sheet clashes only (`sheet.clashes`). Kernel has a clash spec (docs). | L | E1r | O |
| E.b | Exploded view, stored states (configurations). | (docs) "Explode", "Configurations" say "not built". | L | E4 | S |
| old 14 | Live cutting tools of a part stand in a tool assembly of their own (can be used in several assemblies). | none | M | E4 | O |
| E.c | Bolted joint as one ghost object (bolt, washers, nut and their holes), bolt length chosen by itself. | none | L | E4 | O |
| E.d | Recognise standard parts, joints and their holes when a STEP is read (proposes, never changes by itself). | none | L | - | O |

## K. Modelling tools and the kernel

The kernel is the part that computes the shapes.

| Item | What it is | Today | Size | Needs | Who |
|---|---|---|---|---|---|
| K.a | Cut a part by a plane; mirror in any plane. | (docs) only xy, xz, yz; no cut by a plane. | M | - | O |
| old 16 | Thread command with finished ends (relief groove, runout, chamfer at an end face); standing rule: a thread never ends in a step. Test: the owner's own threaded parts (not published). | (docs) thread tag, and a real thread only in the STL of standard parts. | L | - | O |
| K.b | A simplified bolt marks its threaded length with a second colour in STEP, and this is read back. | none | M | - | O |
| old 13 | A layout of many places by a LAW (phyllotaxis, rings and columns, spiral), depth by a law; for arrays and "one tool at many places". Then re-make the amphora and the dimpled vase. | (docs) arrays: line, grid, around, helix, edge; places listed one by one. | L | A1 may give the same by a loop: decide first | O |
| old 15 | The vase panel gets an editor of the profile curve (points dragged, smooth or corner). | (docs) numbers only. | M | B18 | S |
| C4 | Surfaces: a skin over a net of curves; a cap over profiles; loft shaped by TANGENTS with a weight or by itself. The page asks for curves that meet, without self-crossing, and offers touching, tangent or curvature joins. | (docs) loft through sketches, smooth or ruled; no tangents, no nets. | XL (tangents alone L) | spline surfaces work in the kernel | O |
| K.c | Surface tool: close holes and reshape surfaces and meshes; the way out for a refused STL. | none (`mesh.holes` lists the holes). Scope fixed here: slice 1 closes holes in surfaces and meshes so that a refused STL becomes a part; slice 2 reshapes surfaces (after C4). Not a full surface modeller | XL | C4 | O |
| C9 | Wall thickness check: flat cuts at equal steps, places too thin or too thick in red, a list (answers-2026-12-27.md). | none; one section view exists. | M | section with several planes | S |
| old 18 | Faster booleans (a boolean joins, cuts or crosses two bodies): closed formulas for more pairs; what still goes one by one. | (docs: speed-booleans) | L | P6, P7 first | O |
| old 18b | STL to part, step 2: cylinders and holes, then straight rounds, then tori; chamfers as a label. | (docs) flat faces only. | XL | - | O |
| K.d | Fast previews everywhere: where the exact body takes over 0.3 s, show a rough one first. | (docs) two-spiral vases only. | L | - | O |
| K.e | Gears: flank as one spline face; coarser default tolerance; print and run a pair; teeth that do not fit; keyway and rounds on slanted teeth. | (docs) spur, helical, herringbone. | M each; spline flank L | release | O |
| K.f | Multi-fillet; hatch patterns; named parameters and formulas in the window; parametric mirror. | (docs) `fillet`; parameters come with `.cdc`. | L, M, M, L | A1 | O/S |
| F6 | Sheet metal: how a bend ends and how two bends meet: relief rectangular, round, none; corner relief rectangular, smallest rectangular, smallest round, joined V, joined V by a spline, mitre, mitre spline. | (docs, code) flanges with level and corner gap; no relief kinds. | L | - | O |
| K.g | Sheet: hem, offset flange, punch, stamp, bend on a line, level walls, remove flange, several unfolds, cost estimate. | (docs) "not built". | XL all; each M to L | F6 | O/S |
| K.s | Stable names of faces: a face keeps its name when an earlier step changes. The base of face groups, tags, 3D dimensions, ties and drawings. | (docs) names can move when an earlier step changes. | L | - | O |
| K.mf | Move a set of faces and let all neighbours follow, for every kind of face. The base of the frame tool (C2). | (docs) `move face` moves faces; not every neighbour kind, no stretching. | L | - | O |
| K.hl | Exact outlines and hidden lines of a body seen from a direction. The base of drawing views. | none (research-drawings.md lists ways) | L | - | O |
| K.path | A path in space through points and clips, with length and smallest bend. The base of cables. | (docs) sweep follows a sketch or edges only. | L | - | O |
| K.bg | Bevel gears, needed by one example mechanism. | (docs) not built. | L | - | O |
| K.see | See-through drawing of bodies (the base of B11 and B12). | (code, assumed) none. | M | - | O |
| M.sel | Edges and corners can be picked and moved, not only faces (the base of C1 and of the right-click menu). | (docs) only partly. | M | - | O |

### Known faults of the kernel and the program (kept from the old plan, all (docs: old plan))

| Fault | Size | Who |
|---|---|---|
| KF1. Tolerant booleans: corners of leaning pulls off by up to 8e-6 mm; bodies differing by 1e-6 to 1e-5 refuse again. Much is mended by the precision of zero; the two-box case still needs four numbers raised together. | L | O |
| KF2. Mirrored vases still refused: two arcs meeting at the peak of a lobe; arcs centered on the axis; outlines 1.7e-5 mm apart; contact only along a line or at a point; flat overlaps beside round walls. | L | O |
| KF3. Two spirals: a drawn section with arcs on the axis; two sections that nearly coincide under the rim; long times (24 lobes 52 s). Not tried: saved .cdg, later cuts, a slicer. | M | O |
| KF4. Unions of twisted vases take 5 s to 5 min with no progress; a twist of 360 degrees gave no answer in 500 s; a refusal can take 266 s; after it `prove` calls the half body sound. | L | O |
| KF5. `cut` of a plain mirrored pair is refused; a twist of 0.1 degree over 100 mm and a section almost at a flat end are refused; 25 pegs on a twisted ridge refused (mesher). | L | O |
| KF6. A round over a corner beside an arc is refused; fillet between two free-form walls refused (chamfer works); long tangent chains and more than 3 edges at a corner refused. | L | O |
| KF7. `shell` refuses free-form faces and a round between open face and wall; `offset` refuses splines and ellipses; history calls a shell "cut by a shell". | M | O |
| KF8. Delete face: wide ledges of the first boat still refused (needs a new wall or a loft); a ring out of the middle of a dimple refused. | M | O |
| KF9. A draft over splines or ellipses refused; a hole on a slanted face must start a little outside. | M, S | O |
| KF10. Crash: `rect; extrude; select row Part.1; undo; shot`: the command `undo` keeps a selection of a removed row. | S | S |
| KF11. `Skin::locate` misjudges a point beyond the rim of a leaning cylinder. | S | O |
| KF12. `measure distance` says 0.000036 for parts 0.000005 apart; `measure size` of a 8 mm cylinder says 8 x 7.99 x 10; `measure lean` on a united vase tells only the first part; wrong words in Angle; the background proof uses the program's numbers, not the model's. | S each | S |
| KF13. lines and arcs from `mesh.section` are not exactly tangent; `measure compare` aligns nothing; `picture file` draws no meshes and ignores `view top`. | M | S |
| KF14. STL recognition: touching parts from `stlall` refused as one mesh; corners up to 0.00003 mm off; a huge part writes 5.8 MB into one log line. | M | O |
| KF15. Geometry numbers still bare in the app (a 1500 ms budget can change results on a slow machine). | S | S |
| (see P9) The four edited-in-place functions of 0.0.90 and those of the sweep work: see P9. | - | - |
| KF16. `common` and `cut` on the same two spirals take 32 s where the union takes 4 s (measured by the lead): make them as fast as the union became. | M | O |
| KF17. Four mirrored vases whose outline has an arc that ends at the peak of a lobe are still refused (the lead's cases). | L | O |
| KF18. After a face was moved (`move face`), `sketch cut on <n> face top` still lays the sketch at the old height and the cut is refused: the command names the top of the step, not the face as it is now (found by the study worker, run on 0.0.99; not tried by the lead). | M | O |

## F. Add-ons (parts of the program that can be switched off)

| Item | What it is | Today | Size | Needs | Who |
|---|---|---|---|---|---|
| F1 | Standard springs, rubber elements solid or hollow, rubber suspension units (a square bar turned inside a square tube, held by rubber cords). | none; add-ons today: sheet, fasteners, bearings, profiles, vase, gears, pins (run). | L | data from makers; E5 for squashing | S |
| F3 | A children's construction set with beams, pins and plastic gears, on a large grid (bricks about twice the usual size) so it prints easily. | pins and gears add-ons exist | L | print clearances tried on the owner's printer; A4 | S |
| F4 | Robotics: motors, servos, their mounts, joints with limits, an arm that can be posed. | bearings, gears, profiles exist | XL | E1r, F5, F1 | O designs |
| F5 | CABLES: lay a path through points and clips, find the length, fasten it. In animation a cable moves by its stiffness, length and smallest bend (no physics). | (docs) sweep along a path gives the shape of a fixed cable only. | XL | paths in space, E1r; clips as standard parts | O |
| F2 | Circuit boards: generic parts (cylinder, small outline, block, can, DIP) in a few sizes; read and write board files (IDF). | none | L | E4 | S |
| F.a | Add-on for printed housings. | none | XL | scope first | - |

### The owner's list of reference tables (his wish list), in the priority order the list itself gives

Today (run 2026-12-27/28): tables for sheet thicknesses with bend radius and K, flange shapes, metric threads, fastener
sizes M3 to M30 with bolts, screws, nuts, washers and studs, bearings of series 60, 62 and 63, parallel pins, 19 standard
profile families with tubes and bars; materials (a library file, typed from memory, NOT checked against data sheets).
Everything else in the list is missing. Every new table needs a named source for its numbers, a place in the settings
tree (B16), and each add-on declaring its own things (P1).

| Item | Tables | Today | Size | Needs | Who |
|---|---|---|---|---|---|
| F7 | Holes, fits, shafts (high; the list calls holes and fits the most important) | clearance holes of fasteners only | M | sources; B16 | S |
| F8 | Keys, more pins (taper, spring), circlips with their grooves (high) | parallel pins | L | F7 | S |
| F9 | Standard chamfers and rounds (high) | none | S | - | S |
| F10 | More bearing kinds, plain bushings, seals and O-rings (high) | deep groove ball bearings | L | F7 | S |
| F11 | Spring tables: compression, tension, torsion (high) | none; built together with F1 | M | F1 | S |
| F12 | Gear modules, belts and pulleys, chains and sprockets, couplings, linear guides and ball screws (high) | spur, helical, herringbone gears | L each family | F7 | S |
| F13 | Sheet profiles, aluminium and other extrusions, bending tools, weld edge preparations (high) | structural profiles and tubes exist | M | F6 for the tools | S |
| F14 | Welds and their symbols, allowances, adhesives, rivets, press fits (middle) | none | L | F7; symbols need drawings (H1.3) | S |
| F15 | Tolerances (general, thread, form and position), roughness, coatings, edge states (middle) | thread tolerance not modelled | M | - | S |
| F16 | Connectors, cables, enclosures and rails, motors, sensors, heat sinks, electronic cases (specialised) | none | L | F2, F4 use them | S |

## X. Example models (A4, in the program's own words, no reference pictures)

Each one is a test of the tools and later a showing script.

| Example | Needs | Size |
|---|---|---|
| X1. Plastic toys and simple parts, moved step by step (quasi-static: every position is solved as if at rest) | M, C7; motion needs E1r | M models, L motion |
| X2. Print-in-place folding hanger with gears (printed already assembled) | gear add-on, clearances, clash check | L |
| X3. Small engine with blower on a frame | profiles, loft, C7 | L |
| X4. Door closer with its arm | E1r, F1 | L |
| X5. Mechanism with bevel gears, links and screws | bevel gears (not built; docs list spur, helical, herringbone), E3 | L |

## I. Files and exports

| Item | What it is | Today | Size | Who |
|---|---|---|---|---|
| B17 | see group A | | S | S |
| I.a | Real thread also in STEP (as an option). | smooth only (run) | L | O |
| I.b | Reopening a .cdf computes every union again (175 s for one vase): keep the finished body. | (docs) .cdg keeps bodies | M | O |
| I.c | A union .cdf is 60 to 80 kB (tool body embedded); a huge log line for recognised meshes. | (docs) | M | O |
| I.d | The program writes settings, logs and folders beside its own file (must change for an installed program). | (docs) | M | S |
| I.e | OBJ export, with quads only if asked. 3MF, IGES, DXF: only if wanted. | STL and STEP (docs) | M | S |
| I.f | `tools/check_step.py` prints volumes off by up to 7 % on some vases; large STL of spline vases. | (docs) | S, M | S |
| I.g | Explorer previews were never run on Windows. | (docs) | S (owner tries) | - |

## L. Release and licence

| Item | What it is | Today | Size | Who |
|---|---|---|---|---|
| B6 | No new version number for every trifle: changes are gathered into packets; a version carries as many works as are ready. | rule | - | lead |
| G2 | At most one Sonnet and one Opus, medium effort. | rule | - | lead |
| G1 | Licence from 1.0.0 (owner, 2026-12-28; it was 0.0.100): every FORK must be called "CADaster: <own name>" (e.g. "CADaster: Spanline"). Still to do: README, the About text and the fork name in the title. | (docs) point 4c of LICENSE-from-0.0.100.md was turned round on 2026-12-27 (it said "another name"). (run) the title shows "CADaster 0.0.99 main", so a place for the fork name exists. | S | S |
| old 19 | Release build of 1.0.0: Windows, Linux, macOS if it builds; installer; file types. | none | M | O |
| L.n | A file with the licence notices of what the program is built with (the window crates, Lua and its binding), shipped with every build and shown in About. | (run 2026-12-28) there is none: the texts of the project's own licences only. The lead is no lawyer: the owner should have the list looked at. | S | S |

## P. Architecture debts (H2): closed once a week

The list is docs/architecture-debts.md. Order as proposed there.

| # | Debt and mend | Size | When |
|---|---|---|---|
| P3 | The note for workers ended at 0.0.90: a section up to 0.0.99 pre 3 is written; from now on at every merge. | S | CLOSED 2026-12-27 (lead) |
| P2 | One small change note per work (`docs/changes/<work>.md`) instead of three big shared texts. | S | CLOSED 2026-12-27 (lead): in force for every new work |
| P8 | A command that lists every button with its tool and state (`ribbon list`). | S | step 1 (window work); also needed by A2 |
| P1 | Central lists every new tool must touch: each feature declares its own things in its own file. | L | step 6: after `.cdc`, before every new tool, panel or add-on; nothing else merges meanwhile |
| P1a | **Tools in a folder** (owner asked 2026-12-28: "could even the built-in tools lie in a folder, outside cadaster.exe?"). The lead's answer: the DESCRIPTION of every tool can (name, picture, tip, fields of its form, the picks it asks for, the command it writes), and every tool that is made of other commands can be a `.cdc` file; the program carries the built-in files inside and writes them out when missing, as it does with ribbon sets. What a tool does to the geometry and how it follows the mouse stays compiled. Needs P1 first (each tool declares its things in one place). Not decided. | L | after step 6 |
| P4 | Split the four oversized files (app.rs, project.rs, doc.rs, pairs.rs). | M | same step as P1 |
| P5 | Split the app into several crates; hand over built files with each copy; one-file test script. Measured 2026-12-27: add-ons are 22 500 of 112 000 lines (sheet alone 10 600), the rest names them at 283 places in 76 files, the tests are 22 700 lines in one program. So: the test script and built files first (cheap), then P1, then cut along the seams P1 makes; the first seam is "project without a window" against the window, not the add-ons. Build times alone on the machine are not measured yet. | L | cheap parts now; the split after P1, when the owner has chosen |
| P6 | A refusal names every way tried and why each gave up. | M | with the next kernel work, before old 18 and the mirrored faults |
| P7 | Tests compare what was built, not the text of files. | M | with the next kernel work |
| P9 | "Used function edited in place" in every report: disappears with P1; what remains is refused at merge. | - | after P1 |

The sequence places them: P5a step 5, P1 and P4 step 6, P6 and P7 step 8, P5b step 21; the rest on the debts days.

## Ideas from the reference topics (C6), not asked for one by one

Ids N1 and on. The full sorting is a private note of the lead (reference material is not published). These are the ones worth taking. Each has a step in the sequence.

| Idea | Size | Group | Who |
|---|---|---|---|
| N1. Redo (today only Undo; the button in the set "direct" says "soon"). | S | A | S |
| N2. Part check button that shows the bad spots (the command `prove` exists); warn about very short edges, knife edges, closed hollows, three faces on one edge. | S each | K | S |
| N3. Draft angle colours (moulded parts); `view.lean` already does the printing case. | S | K | S |
| N4. Recognise rounds and chamfers of imported parts. | M | M | O |
| N5. Merge faces or edges; offset, taper and radial move of existing faces. | M each | M | O |
| N6. Planes: between two points, three points, parallel at a distance; a picture on a plane to draw over, scaled by two points. | M | S | S |
| N7. Drag stops at the first collision; show parts that run into each other; mark overlaps that are meant (press fits). | M each | E | O |
| N8. Several views side by side; lock a view; 3D mouse (no support found in the code). | S to L | W | S |
| N9. A written report after STEP import and export; IGES only if the owner needs it. | S, M | I | S |
| N10. Things light up under the pointer before the click; a probe steps through what lies hidden there. | M | M | S |
| N11. Several tilted or parallel planes at once (for lofts); copy only picked edges of a drawing to a new plane. | S | S | S |
| N12. A colour chooser and own named colours. | S | T | S |
| N13. Mass, center of gravity and main axes measured from a chosen coordinate system. | S | D | S |
| N14. Filter the rows of a long table by a column. | S | T | S |
| N15. Choose what the pointer snaps to (corners, edges, centers; this plane or all). | S | S | S |
| N16. Choose what a STEP import does: accuracy, a check afterwards, a report. | S | I | S |
| N17. Surface quality shown in colour and stripes, smallest radius for hollowing and offset. | M | K | O |
| N18. Take a model that was changed elsewhere back into the original and see the differences in colour. | L | I | S |

## Every request of 2026-12-27 and its steps

| Request | Steps | Request | Steps |
|---|---|---|---|
| A1 | 2 | C4 | 75, 77 |
| A2 | 33 | C5 | 25 |
| A3 | 35, 61 | C6 | done; ideas table |
| A4 | 47, 81 | C7 | 27 |
| A5 | 16 | C8 | 26 |
| B1 | 1 | C9 | 31 |
| B2 | 1 | D1 | 41 |
| B3 | 3 | D2 | 45 |
| B4 | 1 | D3 | 39 |
| B5 | 3 | D4 | 48, 50 |
| B6 | rule, always | E1 | 40, 44 |
| B7 | 1 | E2 | 26 |
| B8 | 5 | E3 | 62, 64 |
| B9 | 10 | E4 | 38 |
| B10 | 1 | E5 | 52 |
| B11 | 19 | E6 | 25, 76 |
| B12 | 19, 41 | F1 | 51 |
| B13 | 1 | F2 | 63 |
| B14 | 1 | F3 | 57 |
| B15 | 3 | F4 | 53, 67 |
| B16 | 12 | F5 | 65, 69 |
| B17 | 1 | F6 | 70 |
| B18 | 10 | G1 | 17 |
| B19 | 1 | G2 | rule, always |
| B20 | 5, 20 | G3 | done: this file |
| C1 | 24 | H1 | 54, 58, 59, 60, 61 |
| C2 | 18 | H2 | debts days |
| C3 | 30 |  |  |

## Where the order is a choice

| # | Choice | Proposal | If you choose otherwise |
|---|---|---|---|
| 1 | Where the release stands: now-planned place, or after the frame tool and the new sketch tools. | Step 17: a release you can use soon. | Steps 18 to 25 move before it: the frame tool, see-through, the look, trim and selection; the release comes much later. |
| 2 | Must the whole old list stand before the release (thread, places by a law, STL holes, vase editor, tool assembly)? | Yes, as promised. | Without it, steps 11, 13, 14 and maybe 9 move after the release, which comes that much sooner. |
| 3 | The big clean-up (P1, P4, step 6) now or after the release. | Now: every later step gets cheaper and two workers collide less. | Steps before the release start earlier, but 6 must then stand right after the gate, and panels and thread are written twice over in places. |
| 4 | After the release: direct modelling first, or the look of the window first. | Both lanes at once: the frame tool (O) and the look (S). | If the look matters more, step 20 can even move before the release; it touches every panel, so only after 10. |
| 5 | Split into crates (step 21) right after the release, later, or never. | Right after, but only if the measured build times (step 5) are bad. | Later: nothing else moves; only the later steps build slower. |
| 6 | Relations and motion before drawings, or drawings first. | Relations first (they also serve robotics, cables, examples). | Drawings first: steps 36, 39, 48, then 54 to 61 move forward; relations, motion, cables, arm move back by as much. |
| 7 | Reference tables and add-ons: spread through the later S lane, or before the release. | Spread; they need the clean-up and the settings tree. | Before the release: steps 37, 43 come forward and the release waits for them. |
| 8 | Robotics and cables late (after relations), or motors and fixed cables early. | Late, as one working whole. | Motors and servos as plain parts (step 53) and fixed cables (step 65) can come right after the release; moving arms and cables still wait. |

Found by the lead when the new order was laid beside the old one (rows the old plan had BEFORE the release and this order has after it):

| # | Choice | Proposal | If you choose otherwise |
|---|---|---|---|
| 9 | Old row 0c, the right click by face, edge and corner, stood before the release. Here it is step 29, because edges and corners must be pickable first (step 23), and that stands on the frame tool. | Leave it at 29; the menu of a face gets its "select" group already in step 3. | Steps 23 and 29 move before the gate; the release waits for them. |
| 10 | Old row 18, booleans by closed formulas for more pairs (speed), stood before the release. Here it is step 82. | After the release, but much earlier than 82: right behind step 34 (same part of the kernel, same worker). | Before the release: one more L step of the Opus lane before the gate. |
| 11 | Old row 18c wanted the six mirrored vase pairs to build with the default numbers before the release. The faults behind them are step 34; step 15 can only tune numbers. | Release them as pairs (one model, two bodies, as decided) if tuning does not unite them; mend in step 34. | Step 34 moves before the gate. |

## Done lately (kept from the old plan)

| Version | What |
|---|---|
| 0.0.99 pre 3 | THE VASE MODE 'TWO SPIRALS': `vase.make ... twist 60 counter 37 \| counter ratio golden \| 3/2 \| counter_at ..`, one row, one command, `vase.change`; hollow all through with `wall`; a refused union becomes a PAIR and says NOT UNITED; the panel shows both spirals as coarse nets at once (35 to 40 ms) and makes the exact union in a thread; `measure lean` answers for the union. The crossing union is asked first: 3 lobes 2 to 3 s, 5 lobes 3 to 5 s, 8 lobes 5 to 10 s. Stars twisted against each other unite now (a curve whose starting corner was skipped is followed back) |
| 0.0.99 pre 2 | THE CHECK OF BOTH RIBBONS, button by button (docs/ribbons-check.md): 98 / 295 buttons and 66 / 303 arrow lines (default / direct); none dead and none grey without a reason after the mends. Mended: Text opened 'Part from a mesh' and 'Part from a mesh > Of a file' opened 'Point to point' (shared keys); 20 buttons of `direct` that were grey although their tool is built |
| 0.0.99 pre 1 | TEXT in the program's own stroke font (Latin, Cyrillic, umlauts, digits, signs; `text ".." height ..`; pulls straight and with a draft, raised and cut: 2790 bodies valid in an outside STEP checker); `sketch at P direction\|towards Q`, `cylinder from P to Q`, a hole at a point along a direction; every script line answers, `--run` exits 1 after a refusal; PRECISION OF ZERO of a model (`precision`, default 0.00001 mm, written in the file with the numbers that differed from the defaults; no refused band between 'the same' and 'apart'; tuned defaults: boolean_snap, boolean_band, boolean_touch_same 1e-5, boolean_cell 2e-5; a refused step on opening says WHAT IS SHOWN IS UNFINISHED); A PART FROM A CLOSED STL (`mesh.recognise`, flat faces with N sides, the body kept in the log line; `mesh.holes` lists the faults as data) |
| vases | Twelve OVER-DETAILED vases (201 to 212: ragged, curtain, saw, Koch, coral, comb, fern, torn, pleats, bark, flame, lace), made by the lead on 0.0.98 from sketched outlines of 170 to 400 points (straight sides or one closed spline), atlas 6 x 2 on a sheet of 2 to 1; all 12 STEP valid in an outside STEP checker, lean 9 to 35 degrees |
| vases | The six refused mirrored vases (72, 77, 78, 80, 81, 82): the owner's way 1 (cut off half by a symmetry plane, boolean, mirror) was refused on all six (2 planes x 2 sides each; the union of the two cut halves is refused by the same texts), so all six are delivered by way 2 as a PAIR: one .cdf, one STEP and one STL with two bodies (`stepall`, `stlall`), each body valid, mirror test passed |
| vases | The two-component vases 61 to 88 again with EQUAL halves on 0.0.98: 22 of 28 made (20 true mirror pairs), all valid in an outside STEP checker, union + common = 2 x one half within 2e-7; six refused and left out (72, 77, 78, 80, 81, 82), their build files kept by the lead as cases for the precision of zero |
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

## Faults found by modelling one small part by hand against a reference (a Sonnet as the user, 0.0.102, 2026-12-28)

The part was built twice from an empty project (19 steps, 154 single actions the second time) and lies within 0.002 mm of
its reference; the record stays with the owner. What the program made hard, each with the item that takes it away:

| # | Fault | Where it goes |
|---|---|---|
| 1 | In Extrude a click on "New part" after typing the height sets the height back to 0 | quick win |
| 2 | "Save STEP" of the window asks no name and no place, writes beside the program, and takes the SELECTED row, not the active part | quick win; ACTIVE is not SELECTED |
| 3 | No pull to both sides: every sketch of a part that is the same on both sides must be laid on a plane at one end by numbers | B11 |
| 4 | A sketch cannot be mirrored; the second half of an outline is typed again with the signs turned | S (mirror in a sketch) |
| 5 | Compare shows one number in the window; where the model lies off and by how much is only in the answer of the command | E |
| 6 | "Free plane" needs all three numbers of its origin and fails with a line at the bottom only; drawing on lands on XY and builds another part | B19w |
| 7 | "Through" cuts one way only and does not say which part stays | B11 |
| 8 | The first digit typed in a drawing tool is labelled "height of the body" until Tab | quick win |
| 9 | Circle asks for a diameter, fillet and arc for a radius; the hint says "the size" | quick win |
| 10 | "New sketch" offers three planes; "on a plane by numbers" hides behind the small arrow | B19w |
| 11 | The tick "New part" starts on or off for the same sketch, depending on what was done before | quick win |
| 12 | The log writes other words than were done (`make height` for the first pull; a cut typed as -14 is written `height 14 cut`) | A |
| 13 | The panel Place stays open after Enter; the typed move of a row is on another tab than Move | C (one move tool) |
| 14 | Points of an outline cannot be given by rule: the point where a line touches a circle, the end of a slope were worked out outside the program, to six decimals | S.e (the ways of Line), S2 (the guide while drawing) |
| 15 | The program writes its log and settings beside itself, not where it was started; `key` with the code of Space did not arrive | quick win |
| 16 | docs/commands.md still says "Version 0.0.35" on top; `measure face 1 Ref` without quotes is refused without a word about quotes; the card shows `sketch =` for `body:extrude` and the typed command refuses it | docs, with debt 14 |

### The same part a third time, by construction only (0.0.104; no point worked out outside the program)

It can be done: every point of every outline came from helper lines, helper circles and catches, and the part again
lies within 0.002 mm of its reference. It cost 35 steps and 260 single actions against 19 and 154 with typed points.
What stops a person who draws this way:

| # | Fault | Where it goes |
|---|---|---|
| 17 | The helper Parallel takes a point, no typed distance; a number typed there falls through to the pull ("height of the body") | S.d4, in the running work |
| 18 | The angle box of the helper At angle takes no minus sign | S.d4, in the running work |
| 19 | A line that is held level with the point before does not catch a crossing under the mouse: the whole-millimetre step wins | S2 (the guide while drawing): one order of catches, the crossing before the step |
| 20 | The first line behind an arc is held on the tangent and does not catch a crossing on it | S2 |
| 21 | With the part shown, an edge of the body wins over a crossing of helper lines | S2 |
| 22 | A corner of the body that does not lie in the plane of the sketch is not caught | B (things of the body seen from the sketch) |
| 23 | Two crossings 0.01 mm apart are not told apart and no word says which was taken | S2 |
| 24 | Open chains that share their ends make no outline, so an outline cannot be drawn in pieces | S5 (the outline check) |
| 25 | Parallel must be chosen again for every line; no offset of a circle or a line | S.e |
| 26 | A row that is an ARRAY cannot be written as STEP or STL ("the row has no body"); only the whole project can | export of rows (with the lists of the tree) |
| 27 | `view fit` shows the active part only; nothing fits everything that is shown, and a picture of a whole assembly needs the wheel | views (a word `view fit all`, a button) |
| 28 | A chamfer along the rim of a wall is refused: with corners "chamfers that meet in a corner come later", with a smooth rim "would run out in a needle"; a rim can only be chamfered where it ends in a corner or closes | B (chamfer and fillet over corners; ends of a chamfer on a face) |
| 29 | The active part is drawn with every edge lit; a clean picture needs an empty second part made active first | pictures (a word that makes nothing active, or a picture mode) |
| 30 | A vase of two spirals whose twist jumps back at every row is handed out as a PAIR, not as one body ("meet too closely to decide"), and takes 50 s | the open fault of the two-spiral vases, see above |
| 31 | `stepall` answers "4 solids" for two wheels and 21 links: it counts the shapes, not the things written (the file holds all 23) | export (say both numbers) |
| 32 | The panel Parameters of a code is a bare table: no word of what a number means (the comment beside it in the code is not shown), no list to choose from for a text, no limits; and after any work by hand it lists nothing | step: the form of a generator (owner asked for "a dialog for the parameters") |
| 33 | `stlall` of 576 small turned bodies writes 486 MB (each meshed to 0.004 mm "to keep the volume") | export (a coarser net for small bodies; say the size before writing) |
| 34 | **File > Part > Save part loses steps without a word**: a box, then a shell, then Save part: the file holds the sketch and the pull only; a brick with a shell and fused studs is saved as a plain box (a chamfer is kept). Found by the toy bricks work on 0.0.111 | saving a part (every step of its history, or a refusal that says what cannot be kept) |
| 35 | A picture of an assembly row leaves out its instances (20 of 25 things), the answer only says "20 parts"; STEP of the same row writes all 25 | pictures (the same list of bodies as the export of a row) |
| 36 | The sign of the height of a cut flips with the word `anywhere`: without it positive is into the material and negative is refused, with it positive is along the normal; the window logs the form without it | pull: one meaning of the sign in both forms, and a refusal that says which way |
| 37 | `fuse` typed without `apply` stays live (the button writes `apply`); deleting the helper it used then "succeeds" and the part silently goes back, with only a "! ... is gone" note and no refusal | combine (a delete of a row that a live step still needs is refused and says which step) |
| 38 | After Fuse the active part is the hidden helper; a click on the body in the tree selects but does not activate, so Save part offers the helper | combine (the result becomes active) |
| 39 | Shell panel: "click the faces that stay open", but a click on a face while the cursor stands in Thickness only selects; one must click the field "Open face" first | panels (a face clicked in the view goes to the face field of the open tool) |
| 40 | Rod/Cylinder sits in the corner list of Fillet; in an empty project Fillet is grey ("no sketch is open"), so the cylinder, which needs no sketch, cannot be reached by its button | ribbon (a list opens also when its head is grey; or the tool gets a place of its own) |
| 41 | Rectangle: after the first corner a typed width takes its sign from where the mouse stands; with the mouse still on the corner 64 x 32 became `rect from 0 0 to -64 32` | sketch fields (a typed number without a sign goes to the positive side when the mouse has not moved) |
| 42 | A negative hole is named "Hole D9.6.1": the ".6" of the diameter reads as part of the numbering; the tree groups "Hole D9 3 x", added files give "Hole D9.6.6.3.1" | names (no dot inside a made name: "Hole D9,6" or "Hole D9_6") |
| 43 | `color row` on a part that has instances colours only that one and makes it "a part of its own on the same model" | colour (say it before, or colour the model with all its instances by a word) |
| 44 | `measure volume` / `measure box` of an assembly: "has no body" | measure (the sum and the common box of what is in it, as export of a row does since 0.0.111) |
| 45 | The size in the status line comes from the net: a 13 mm tube shows "13 x 12.98 x 16" | status line (the exact box, as `measure box`) |
| 46 | An applied fuse / cut / common is kept in the log as a long block of signs that nobody can read or change | the log (keeps the command and builds again; the block only as a cache) |
| 47 | No repeat of a single step: studs and tubes must be parts of their own, repeated, fused, then tidied away (7 to 9 lines per group) | modelling (an array of a step of a part: W.x) |
| 48 | Words that drive the window in a script: `click field "Count"` finds no panel in the Array panel; `type` does nothing in number fields and `key` nothing in name boxes; `key f5` is unknown though the panel says "F5: close"; File > Open cannot take a typed path | the show (one page that says how the window is driven; the words made alike) |
| 49 | Line, Touch angle: after a click on a line to be parallel to, the words say "type the length" but the cursor stands in Angle: `20 Enter` makes a line at 20 degrees. Found in the real window on 0.0.113 | sketch fields (the cursor stands in the field the words ask for) |
| 50 | Line, At angle: Enter right after the typed angle makes a line as long as the mouse happens to be; the panel says "Enter: let go" | sketch fields (Enter after the angle goes on to Length) |
| 51 | Line, Touch two: a second identical line is made on top of an existing one without a word | sketch (no line exactly on an existing line: said, not made) |
| 52 | Line, Touch two: a click exactly where an older line touches the circle picks the line, not the circle | catching (while a way waits for a circle, a circle wins) |
| 53 | Words: a long answer runs under the panel; old red messages stay over a good preview; a typed 250 degrees is answered as -110; an arc is called "line 3"; the panel title stays "Line / Arc" in every way | messages of a tool |
| 54 | The form of a code's parameters is lost after the panel Code was shown and closed, or after its own X: no button brings it back | the form (the button Parameters shows it whenever a code with parameters made the project) |
| 55 | The form: a refused value holds the whole form until Esc and the field keeps the refused number; the question after work by hand moves the rows between the two clicks; old refusals stay; the run after work by hand moves and zooms the view | the form |
| 56 | Ctrl+Y starts the tool Polygon (the plain key Y); no redo was found | keys (Ctrl + letter never starts the tool of the letter); redo |
| 57 | **A plate with through holes made thicker closes the holes, without a word** (the height of step 1 changed through the history, or its face moved): "Through" is not kept, the hole keeps its old depth. STEP and STL then have blind holes. Found by a worker who made a bracket by mouse in the real window on 0.0.114 | holes and cuts ("through" is kept as through and counted anew after every change of the body) |
| 58 | A typed size of a rectangle goes to the side where the mouse happens to rest: a wall landed 6 mm off while size and volume looked right (the same as fault 41) | sketch fields (a typed size without a sign goes to the positive side of the sketch; the preview shows where) |
| 59 | File > Open on a project that is not empty ADDS the file as a second copy on top, not visible in the view, instead of opening it | files (Open opens in place of the project and asks first when it has unsaved work; adding is Insert) |
| 60 | Deleting the row of a hole leaves a false alarm for ever: "NOT cut as it should be" on Save STEP and a red "UNFINISHED" on every open, also after new holes are made | holes (a deleted negative body takes its claim along) |
| 61 | No redo: Ctrl+Shift+Z undoes once more, Ctrl+Y starts Polygon (56) | undo (a redo) |
| 62 | The diameter of a hole cannot be changed: its "Step 1" opens a Revolve panel; one must delete it and drill again | holes (the step of a hole opens the panel Hole with its values) |
| 63 | Extrude of shapes that overlap (a slot of a rectangle and two circles) leaves two half discs out, and ticked and unticked regions look the same in the view | pull (regions that are picked are filled; the picked ones seen) |
| 64 | The zero of a sketch on a face is at an arbitrary point of the face | sketch on a face (the zero at a corner of the face, or at the projection of the origin, and shown) |
| 65 | Measuring hole to hole: the two rims give "0 mm"; there is no center to center; "Two points" does not snap (36.011) | measure (round rims measure from their axes; points catch) |
| 66 | Ctrl+S does not save the project: it writes STEP, or says there is no body; there is no button Save. Save as forgets the name and replaces files without a word; Save STEP asks no name and replaces | files (Save, Ctrl+S, a name that is remembered, a question before a file is replaced) |
| 67 | Arrow keys turn the view but the picture is not drawn anew (seen with the processor painter only) | view |
| 68 | The history of a part is hidden under right click > More > "Step N", without names; no preview of a new number | the tree (the steps of a part as rows, with what they are) |
| 69 | Fillet: seen end on, the click takes a side edge; the list of edges cannot be read; no preview | fillet |
| 70 | A sketch begun on a side face does not turn the view to it; the views Front, Top ... are under the small arrow of Fit | views |
| 71 | Words a person does not know: "free moves", "outline with 4 lines (0..3)", "region", "rest of the face", command words in answers | words on the screen |
| 72 | Marks that stay: the "line 6 mm" mark of a chamfer, the pink line of a measure, a "0 mm" label, sketch lines over a slot | the view (a mark goes when its tool goes) |
| 73 | A round or a chamfer along the rim of a vase is refused (vase 51 of the sixty, a twisted comma section: the rim beside the neck): `fillet radius 2 edge 15` -> "radius 2 is too large for a short edge at its end", radius 4 -> "the round face would leave the face beside the edge", radius 1 and 0.5 -> "the body of the part is not closed" (it is closed: another kernel finds it valid); `chamfer` -> "no chamfer can follow it there yet". Asked for by the owner on 2026-12-29 | fillet and chamfer between a level face and a free-form wall that leans and twists, round a rim with a sharp tip; and the false word "not closed" |
| 74 | **A vase of two spirals has a level crease all round wherever the sections of the two spirals lie on each other** (for a section of n equal lobes: where they have turned 360/n against each other; vase 61 of the owner's sets, 3 lobes, twist 90 and 90 the other way, height 150: at z = 100, the slope of the wall jumps by 0.34 there, measured with another kernel; with 60 and 60 there is none). It is true geometry, not a fault of the net; with several rings it reads as a weave, with one it reads as a mistake (owner, 2026-12-29: "an unpleasant horizontal crease at the waist"). The tool neither says where the rings come nor offers a way to soften them | the vase tool: say the heights of the rings in its answer and in the panel; a rounding where the two spirals meet (rings and upright seams), which is the same kernel work as fault 73 |
| 75 | A part of an add-on whose label holds the name of one of its numbers (`label = "Brick 2x2, pitch {pitch}"`) cannot be made: "pitch is given twice"; nothing says that the label is the cause. Found by the worker who made the add-on toybricks on 0.0.115 | add-ons (a label is never read as names of the command) |
| 76 | The time of a build grows steeply with the number of equal studs: a plate of 4 x 4 studs 5 s, 6 x 8 56 s, 8 x 12 280 s | fuse with an array of equal bodies (W.x: an array of a step; one cut pattern used many times) |
| 77 | A chamfer or a round is refused where a small round of the outline would just vanish ("size 0.4 is too large ... 0.19 still works"); a fillet of a smooth chain is refused where it ends on a chamfer ("more than three edges meet") | fillet and chamfer (the next steps of the ladder in docs/fillet-ladder.md) |
| 78 | `measure:lean` returns the larger of the lean outwards and inwards, not the overhang: a round that faces up gives 87 while the overhang is 0; a flat ceiling gives 0 | measure (a number for the worst overhang as a printer sees it, with bridges said apart) |
| 79 | `body:revolve` refuses an arc that leaves a straight side tangentially backwards ("the outline crosses or touches itself") and does not say where | revolve (say the place; take the outline) |
| 80 | An add-on cannot be named "toy-bricks": "is no name: small letters, digits and _", and the builder of libraries refuses `_` too | add-ons (a name of several words) |
| 81 | In the lines of a library a second sketch on XZ cannot be written the plain way: "sketch needs add or cut", then "add and cut go with a face": the two answers send one round in a circle | add-ons (sketch xz add / cut in the lines of a part) |
| 82 | The lines of a library take no 0 and no number below it; `--run` does not see the add-ons of the folder without the word `files` and its answer does not say so | add-ons |
| 83 | After a code file that made one part, `stl file x.stl` answers "nothing is selected" (`stepall` works): the public page of the track generator showed that line (corrected to `stlall`) | export (what a code made last is what is meant when nothing is selected) |
| 84 | A picture of rows is grey although the rows have colours, unless `set picture.colour part` is given | pictures (a colour given to a row is seen) |
| 85 | A code with many cones that are cut out one by one builds very slowly: a plate 6 x 6 of the toy bricks takes 316 s (475 commands), the same part without cones 14 s for 4 x 4 against 58 s; above about 20 studs the limit `code.seconds` (300) stops the code and nothing is kept | code, kernel (many equal cuts made as one) |
| 86 | A cut that removes nothing is silent (`extrude height 8.4 cut` on a sketch whose pull misses the body): no refusal, the body is as it was, and the mistake shows lines later as a chamfer that finds no edge | pulls (a cut that takes nothing says so) |
| 87 | `code.seconds` cannot be given together with a file on the command line: `--open` runs the file before `--run`, a `set` is not kept to the next headless start, and with `--run "set code.seconds 900; open file x.cdc"` the word `--param` is refused ("there is no such parameter") | command line (a setting given on the line holds for the file opened on it) |
| 88 | `body:common` is refused where the result would be thin to nothing ("a wall of no thickness would be left"), also for a level cut that is tangent to a stud; a cut of the program that should split a part for a picture is refused the same way | kernel (a result that is thin or tangent is made, or the place is named) |
| 89 | A sketch with outlines side by side gives a LIST of bodies, and `cut`, `fuse`, `common` take one body: every helper of a code has to walk the list; `fuse` of a body that only touches or lies wholly inside is refused | code (the three words take a list of bodies) |
| 90 | The form of a code (0.0.119): an open list covers its own field and reaches the edge of the window; the words of the limits under a field do not stand in one column; a table file read by `rows_of` is not watched, so a change of only that file does not run the code again | form of a code |
| 91 | File > New project with unsaved work (the star is there) asks nothing and the work is gone: undo does not bring it back and Open does not list project-old.cadaster (found in the real window on 0.0.118; New never asked, but Open asks since 0.0.117) | saving (New asks as Open asks; what is thrown away is kept as project-old.cadaster and Open lists it) |
| 92 | A right click on a tree row that is not selected opens the menu of the SELECTED row: click Part.1, right click Hole D6.1 > Hide hides Part.1 | tree (the menu is that of the row under the mouse) |
| 93 | A sketch begun by a double click on a side face in a project whose up axis is Y turns the view rolled by 90 degrees (Y points to the right) | view on a face (up stays up) |
| 94 | With work that has no name, Open > a file > "save first" asks no name and silently writes projects/Project.cdf, then Project-2.cdf | saving (a project without a name is asked for one, as Ctrl+S asks) |
| 95 | With a star, Open > a file, then Esc or Enter: the list closes but its question stays in the status line and Enter does nothing; the lines of the list are cut off at the right | opening (Esc answers "stay" and says so; the list is as wide as its longest line) |
| 96 | While the command line (F4) holds text, Ctrl+Z, Ctrl+N, Ctrl+A type their letters into it ("qzna") | keys (a letter with Ctrl is never typed) |
| 97 | After File > New project, Ctrl+Z says "undone: up" and turns the view of the empty project | undo (the line `up axis` of a new project is not a step a person made) |
| 98 | Save STEP of the only part of a project that has a name proposes "Part_1" when the part has a hole, not the name of the project | saving (the rule of 0.0.118 holds for a part with steps) |
| 99 | The mouse lights up what is not seen: lines of a hidden sketch, and the back edge of a hole through the solid (a phantom circle) | hover (only what is drawn and not covered) |
| 100 | Measure: a click on one corner and then on another says "! click a flat face": Distance wants an edge and then a face, a person clicks two points | measure (two points give their distance) |
| 101 | Ctrl+S on a project that is saved gives no sign at all; the replace question covers the end of the status line | saving (a short word "saved: name" each time) |
| 102 | The eye of a sketch that a pull has used looks "shown" while the sketch is not drawn; two clicks draw it, and they set the star | tree (the eye tells what is drawn; showing is no work) |
| 103 | Small, from the same run: a typed rectangle 40 x 30 from 0 0 goes to the side where the mouse rests; "Step 1" and "undone: negative" are inner words; the head of a right click menu was empty once; the arrow of Extrude keeps the old height while a new one is typed; Ctrl+N, Ctrl+O, Ctrl+A do nothing and say nothing | several |
| 104 | A show plays with the grid of the sketch on although the person has switched it off (owner, 2026-12-29: "why did it switch the display of the grid on? I did not want that"): the stage begins as a fresh program does, by the setting `sketch.show_grid`, not by the switch of the running program (key G). Until it is repaired: `set sketch.show_grid 0` | show (the stage takes the switches of the view as the person has them) |
| 105 | A show played a second time stops at "Replace the file?": the folder of the stage keeps what the first play saved; without a window: "the show did not end in 3600 s of show time". The lesson of the plate has the fault | show (the folder of the stage is empty at the start of a play) |
| 106 | Shell: a click on a face does not count until the field "Open face" was clicked, though the panel says "click the faces that stay open"; a face selected before Shell is pressed is not taken either; the result is a body closed all round, without a word | shell (the first click on a face opens it; a face selected before is taken) |
| 107 | In a show, turning the view and a click "nowhere" can only be said in pixels of the screen (`hold{ screen = .. }`), right for one size of the window only | show (a turn by degrees, a named empty place) |
| 108 | In a show: the texts are in the small font of the program (small for a video); the box at the top covers the hint line of the program while a panel is open; the tip of a button under the resting cursor pops up; the finished model stays only as long as the last text | show |
| 109 | **A WRONG BODY WITHOUT A WORD: a body that was cut (`body:common .. apply`) and then mirrored (`row:mirror { .., copy = true }`)**: the program says the same volume for both (199.905), the mesh of the mirror image lacks a corner at the tip (193.74 against 199.74), and what is built on it is wrong (a fused stitch 350.342 instead of 353.094; another kernel calls the wrong body valid). Found on the pot with the relief (the files that show it are in the private folder of that work). The way round: mirror first, cut afterwards | kernel, mirror of a body with steps (FIRST kernel work after the boat; a test that compares the volume of a mirror image with the volume of its mesh) |
| 110 | A turned leaf and a prism with a slanted face: `common .. : the two bodies cannot be combined in this position yet: the result cannot be meshed`, with one number of the prism changed it is made | kernel, booleans |
| 111 | 48 ribs side by side round a turned wall are refused in one fuse ("the bodies only touch, or meet too closely to decide (which holes of face 0 (cone) belong to which part)"): the ribs close a belt round the wall, so its face falls into two | kernel, booleans (a face that many members cut into two) |
| 112 | Slow: a live `body:fuse` for every row of a relief makes all earlier ones again (7, 17, 33 s ...; 12 rows not done in 590 s, all rows in ONE fuse 50 s); members that overlap their neighbours by some tenths of a millimetre take 20 to 50 s a ring instead of 3 to 6 | code, booleans (a hint in the spec at once; then: what is made stays made) |
| 113 | LOFT: an edge along a SMOOTH loft wall (one wall over lines, arcs and corners) takes no round at any radius and any tolerance; the answer asks for more tolerance without end and names no place ("the round face cannot be held within 0.0001 mm of the true one: allow more"). With a wall for every line and arc the same round is made at once. Wanted: `loft .. walls each` (a wall for every piece, the edges between them smooth). Found on the little boat (private); it cost the worker hours | loft, fillet (the largest of the boat) |
| 114 | LOFT: ties at a place where a line runs smoothly into an arc are always refused, on a plain round-cornered square too, with a reason that does not name the tie ("a side of the outline could not be followed"); in loft.rs `rim` drops a joint that is both tied and smooth | loft |
| 115 | FILLET: a refusal names "edge 20" of a chain of 16 without a place in x y z; which radius works jumps (1 refused, 0.8 made, 0.7 refused, 0.3 made); a chain with one short edge (0.36 mm) refuses every radius below that length | fillet (the place of the trouble in the answer) |
| 116 | BOOLEANS at some sizes: "the two bodies cannot be combined in this position yet: the result cannot be meshed" without a place; 0.01 mm more play and it works; after such a refused try inside `pcall` the tool body stays in the project and `stepall` writes it | booleans, code (a refused step leaves nothing behind) |
| 117 | A text on a plane of its own cannot be cut in one step ("an outline lies outside the largest one or crosses it"); on a face of a part the same text is cut. The program has no measure for a bridge (the width of a flat ceiling), only `measure lean`. Output into a pipe that closes early ends in a panic. `tools/check_step.py` ends with a segmentation fault when the file is not there | text, measure, small |
| 118 | **A REFUSED STEP DOES NOT STOP A SHOW, and the theatre reports success** (found while 60 lessons were made): a lesson can end "played" with a wrong part | show (a refusal of the program ends the play there and says the line; a lesson may say where it expects one) |
| 119 | In a show the fields of most panels, the tabs of a tool's panel, the rows of the tree and the lines of a list in a panel cannot be named ("field Radius: no panel with fields is open", "line Part.1: no list is open"): the 60 lessons click pixels of a 1920 x 1080 window there, so they play rightly at that size only | show (every field, tab, row and line by its name) |
| 120 | Shell refuses a body that has its rounds and chamfers ("more than three faces meet there", "the moved faces do not meet there any more"): every lesson must hollow first, and the inner corners of the hollow get no round | shell (a finished body is hollowed) |
| 121 | A chamfer larger than the radius of a rounded rim it runs along is refused ("size 1.2 is too large .. 0.99 still works" at radius 1) | chamfer |
| 122 | Not on the ribbon or not built, wanted by the course: Polygon, Trim, the round of a sketch corner, move and copy of sketch pieces, an array in a sketch; no Shift or Ctrl in a show (so no fuse / cut / common of two picked bodies); "Fit all" is missing in the set direct | sketch tools, show |
| 123 | Menu lines that do not open what they name: `Arc > Three points`, `Circle > Two points`, `Circle > Three points`, `Rectangle > Center and corner` leave the panel on its first tab; a new sketch on a face keeps the last drawing tool | ribbon |
| 124 | There is no single tool for "the other half, joined": the button Mirror of a body turns the part over, a mirrored copy and a fuse are two steps, and the fuse of two picked bodies needs a Shift click that a show cannot make. (The lead had written "the mirror of a body is a fault"; the owner: "you made that too, didn't you?": the mirrored copy is there and works.) | mirror (one tool: the other half, joined), show (modifier keys) |
| 125 | For the viewer of a video: the note after Blend, Chamfer and Hole is full of edge numbers and coordinates ("step 4: chamfer size 0.4 on edge 7; taken along, because the edge runs on smoothly into them: edges 4, 35, 5, ..."); a click on a face or on nothing closes a sketch without a word; a click on a point of a body edge does not catch it (the point snaps to whole millimetres) | words of the window, snapping |
| 126 | **THE PROGRAM PANICS in a window or in a show** after `fuse row Part.2 with Array.1 apply drop_tools; delete row Part.1`: "panicked at src/parts.rs:321: index out of bounds: the len is 4 but the index is 11"; the same line under `--run` passes (found while course 2 was repaired; the lesson goes round it) | the picture of the parts after rows went away (a list that still holds a row number of before) |
| 127 | The menu "More ..." of a right click is the whole old menu of words in one column: not chosen by what was clicked, without pictures, and longer than the window, so its end cannot be reached (owner, 2026-12-29) | right_menu |
| 128 | The face under the mouse is painted blue all over, a clicked face has a layer of 5 % nobody sees: "under the mouse" looks stronger than "selected" and blue reads as selected (owner, 2026-12-29) | the look of what is hovered and selected |
| 129 | A right click on a face behaves like a left click: it offers the arrow of Pull (owner, 2026-12-29: "the right one simply gets the context of what is selected") | mouse |
| 130 | The generators of the pictures (tools/icons, tools/icons-gen) are stale: a full rebuild gives 1383 or 1876 lines where the tree's icons_set.txt has 1956 (48 pictures missing, 6 different), so the text file is the source of truth and the generator may only lay single pictures over it | tools/icons |

### The same part from ONE sketch that is moved along the part (the owner's way; tried by the lead by commands, 0.0.104)

The owner: "I thought all of this is done with one sketch, simply moving the sketch along the part." It is, today:
one sketch that holds every outline of the part as seen along its axis, then pulls of picked REGIONS of it (a region
is said by a point inside it), the sketch moved along the part between the pulls: 8 lines to draw and 8 to build
(3 pulls that add, 1 that cuts, 1 pull of the plate, 1 rounding, 2 moves of the sketch), against 19 steps with five
sketches on four planes typed by numbers. No hole has to be cut: its region is simply never pulled. The result is
the same body (38 faces, the same volume). Not tried: the same by clicks in the window (regions by Ctrl + click).
What it shows: the lessons and the first show should teach THIS way; "a new sketch on a plane by numbers" was the
detour. Still missing for it: a mirror in the sketch (S.d3) and the constructed touching points (S.d4, S.d5).
