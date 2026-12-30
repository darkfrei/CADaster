# Making and changing bodies: how it should work

A plan for the whole way from a drawing to a finished body. Written on 2026-12-28.

It does not repeat other plans. Drawing tools: docs/plan-sketching.md. Planes of sketches: docs/plan-planes.md.
Picking: docs/plan-selection.md. Items named M.a, C2, K.a and the like are rows of docs/PLAN.md.

How each "have" and "lack" is known: **(run)** tried on CADaster 0.0.99; **(docs)** docs/commands.md,
docs/ribbons-check.md, docs/PLAN.md or GUIDE.txt. The window was not tried by hand. Features newer than 0.0.99 are
known from the documents only.

Sizes: S small, M middle, L large, XL very large. They are a first guess.

## The flow

1. Draw on a plane or on a face.
2. Make a body: pull straight, turn, loft, sweep. Say how far, which way, and add or cut.
3. Change the body itself: pick a face or a group of faces, then move it, size it or remove it. No drawing is needed.
4. Add the finish late: rounds, chamfers, draft, hollow.
5. Repeat things: patterns, named groups.

Rules for every tool here:
- The result is shown before it is accepted. A number can be typed at any moment.
- A change that cannot be made leaves the part as it was and says where it failed, in the view.
- When several things are changed at once and some fail, the person chooses: keep the good ones or cancel all.
- A round or a chamfer stays a thing with its own number, which can be changed or removed later.

## A. Deleting

One Delete for what is picked: rows, faces, pieces of a drawing. A dragged frame takes drawn lines and leaves helper
lines alone. One piece of a line between two crossings can be removed by itself. Undo brings it back.

| What | Today | How known |
|---|---|---|
| Delete rows | have | (docs) `delete row` |
| Delete faces, the body heals; rounds, holes, ledges | have | (run) a hole, a round |
| Delete lines, arcs and circles of a sketch | have since 0.0.101 | (docs) `delete line` |
| Delete only the piece between two crossings | lack | (docs) trim is in plan-sketching S6 |

## B. Flat geometry

The plan is docs/plan-sketching.md (works S1 to S7). What it does not name, or names only in passing:

| What | Today | How known |
|---|---|---|
| Outline at a distance, text, regions of crossing lines | have | (docs) `offset`, `text`, `regions` |
| A slot: two centers and a width | lack | (run) no such command in the list |
| Take edges of a body into the sketch: a face, edges, the outline seen along a direction, a cut through | lack (only the cut of a mesh) | (run) command list; (docs) `mesh.section` |
| Repeat drawn lines in a row or a ring | lack | (docs) plan-sketching S6 |
| Move, add and remove points of a spline that is drawn | not checked | - |

## C. Making a body

### What it should do
- **Pull straight.** A drawing or flat faces. Choose: new part, add, cut (or let the program guess and show it).
  How far: a distance; up to a face; up to another part; up to a plane; up to a point; through all. Which way:
  forward, back, both sides, or a picked direction. Draft. Several parts can be cut in one go.
- **Turn.** A drawing or a face about an axis that is picked (a drawn line, an edge, two points). Any angle.
- **Cut through by a profile.** Take away everything inside it, or everything outside it, through both directions.
  No depth has to be given.
- **Join, cut, common.** The tool may stay or go. **Mirror and join** in one step, with the half beyond the plane
  cut off first when wanted.
- **Split** a part into pieces with a plane, a drawing or a face. Nothing is lost; each piece becomes a part.
- **Imprint.** Put new edges on a face (a drawing, a line between two edge points, where another part crosses it,
  the outline seen from a direction), so that one piece of the face can be pulled alone.
- **Hollow.** Wall thickness, open faces, inwards or outwards; keep the removed core as a part when wanted.

### Have and lack
| What | Today | How known |
|---|---|---|
| Pull by a distance, add, cut, new; chosen regions; draft; twist | have | (run) list of `body:extrude` |
| A negative height goes the other way | have | (docs) |
| Both sides at once | lack | (run) `symmetric is not a name this command knows` |
| Up to a face, part, plane or point | lack | (run) `to is not a name this command knows` |
| Through all | partly: a large height, or the button Through | (docs) |
| A direction that is not the normal | lack | (run) list of `body:extrude` |
| Turn a full circle about the line x = 0 of the sketch | have | (run) |
| Turn by an angle; pick the axis | lack | (run) `revolve angle 90` refused; (docs) |
| Turn or pull a face that has no drawing | partly: a flat face can be moved | (run) `move face` |
| Surface from edges | lack | (run) no such command |
| Cut inside a profile | partly: a cut on a face, or `anywhere` | (docs) |
| Cut outside a profile | partly: on a face, the region `rest` | (docs) |
| Join, cut, common; live or applied; tool hidden or dropped | have | (run) `cut`, `common`, `combine` |
| Mirror a part | partly: the three world planes only | (run) list of `row:mirror` |
| Mirror and join | partly: copy, mirror, fuse | (run) three lines |
| Split a part | lack | (run) `unknown command: split` |
| Imprint | lack | (docs) ribbons-check: not built |
| Hollow, open faces, in or out | have; not for free-form walls | (run) `shell`; (docs) limits |
| Keep the core; hollow only some faces | lack | (docs) no such word |

## D. Changing a body

### What it should do
- **Pick, then drag or type.** A handle appears at the pick: one arrow for a move along a line, a ring for a turn.
  The handle can be laid elsewhere first.
- **Measured from and to.** While dragging, pick what the number counts from (another hole, an edge) and what it
  counts to; then type the distance. This is the most useful idea of the chapter: "this hole 20 from that one".
- **Move** faces, groups or whole parts. A choice: the neighbours stretch, or new side walls are made. A choice: a
  moved face that meets a boss runs through it or goes round it.
- **Frame and move**: a box over part of a model, one arrow, the rest stretches (C2).
- **Offset** along the normals. **Radius**: pick a hole, pin or round and type the new radius or diameter; several
  joined ones together; all radii in a box by one amount.
- **Stretch**: a picked face or edge moves, the faces beside it lean or bend.
- **Align**: make faces lie on a picked face or plane, the same way or opposite.
- **Draft on faces** that exist, by a parting plane and an angle; rounds that no longer fit are resized and marked.
- **Keep smooth joins** as a switch: faces that ran smoothly into each other still do. Show the first and second
  neighbours, and in red those that cannot follow; any of them can be fixed.
- **Groups that are found**: click one face of a boss, pocket, rib, slot or hole and get the whole of it; a key
  offers the next possible grouping. Move, copy, cut, draft and offset take such a group.
- **Copy, cut, paste faces**: the copy is a thin thing that can be placed; pasting grows it until it meets the body.
- **Rounds and chamfers**: constant, two or many radii; change, remove; find them again on imported bodies.
- **Scale** a part by one or three factors, with a choice whether radii scale too.
- **Small edits**: split an edge; remove an edge or point that separates nothing.

### Have and lack
| What | Today | How known |
|---|---|---|
| Move faces by a way; flat faces, holes, pins, pockets; also on imported bodies | have | (run); (docs) |
| Turn a face; make new side walls; choose round or through | lack | (run) list of `body:move_faces`: only `by` |
| Measured from and to while moving | lack | (docs) only measuring by itself |
| Frame and stretch | lack (a frame picks faces) | (docs) PLAN C2 |
| Offset a flat face | have (it is a move along the normal) | (run) |
| Offset curved faces; new radius of a hole | lack: a moved hole wall keeps its radius | (run) volume unchanged |
| Change the radius of our own round | have | (run) edits of `fillet`; (docs) `fillet change` |
| Change the radius of an imported round | partly: delete the face, round again | (docs) |
| Stretch an edge; align; draft on existing faces | lack | (docs) M.a, ribbons-check |
| Keep smooth joins as a switch | lack: the move is refused and names the face to add | (run) a move next to a round |
| A whole group by one click | partly: a frame or several picks | (docs) |
| Copy and paste faces; cut a boss or hole | lack; lack; have (delete) | (docs); (run) |
| Round, constant radius, chains, mitred corners | have | (run); (docs) |
| Variable radius; three rounds meeting in a round corner | lack | (docs) |
| Chamfer: one size, two sizes, size and angle; change, remove | have | (run) two sizes; (docs) |
| Find rounds and chamfers on imported bodies | lack | (docs) PLAN N4 |
| Scale; split an edge; merge faces | lack | (run) `unknown command: scale`; (docs) |

A thing to look at: after the top face of a box was moved up by 3 mm, `sketch cut on 1 face top` laid the sketch at
the old height, and the cut was refused with `the outline does not lie on a flat face` (run). The words name the top
of step 1, not the face as it is now. A person will read them as the face as it is now.

## E. Features, patterns, checks on groups

- **Names** on faces, edges and points, and **named groups**: pick once, then round or colour them all again.
- **Patterns**: line, grid, ring, ring with several circles, free places; of parts or of faces. Single members can be
  left out, changed alone or set off from their place, and later put back.
- **Guarded groups**: mark a boss or pocket with its machining direction. When a later change adds material to its
  faces or alters them, its name turns red; the person accepts the new shape or takes the old one back.

| What | Today | How known |
|---|---|---|
| Patterns of parts and of holes: line, grid, ring, helix, along an edge; numbers changed later; members left out | have | (run) line; (docs) `array` |
| Patterns of faces of one part | lack | (docs) |
| One member changed or set off alone | lack (refused); `apart` frees all | (docs) |
| Named faces and groups; guarded groups | lack; needs names that last (K.s) | (docs) |

## F. Surfaces

Faces without thickness: repair (flip, grow, re-cross, show gaps, delete, insert, untrim, trim), build (skin over a
net of curves, cap, loft along a spine, sweep), and use (thicken, offset, cut a solid with them). A closed set of
faces becomes a solid. Pictures of curvature and stripes show quality and whether a hollow will work.

| What | Today | How known |
|---|---|---|
| Surface bodies and their tools; thicken | lack | (run) `unknown command: thicken`; (docs) K.c, C4 |
| Find what keeps a mesh from closing; prove a body sound | have | (run) command list: `mesh:holes`, `body:prove` |
| Draft colours for printing | have | (docs) `view.lean` |

This is its own large part (C4, K.c). It stands last.

## G. Sheet metal

Bend a flat sheet on a drawn line: pick the side that stays, angle, inner radius, K factor, centered or not.

| What | Today | How known |
|---|---|---|
| Plate, bent profile, box, flanges, flat pattern, unfold and fold shown | have | (docs) `sheet.*` |
| Bend on a drawn line; change a bend | lack | (docs) ribbons-check: Bend not built |

## H. Loft, sweep, helix, rib

- **Loft**: lines say which corners meet; leave a neighbour face smoothly, with a weight.
- **Sweep**: hold the profile by the path, by a face, by a second rail, or turn it evenly.
- **Rib**: from open lines: thickness, direction, grown up to the walls, draft, round where it joins.

| What | Today | How known |
|---|---|---|
| Loft: smooth or ruled, ties, add and cut | have | (run) loft; (docs) |
| Loft leaving a face smoothly; loft between parts | lack | (docs) C4 |
| Sweep along a sketch or edges, square or upright | have | (docs); not tried |
| Sweep held by a face or second rail, with an even turn | lack | (run) list of `body:sweep` |
| Helix | have; a pitch that changes: lack | (run); (run) list of `body:helix` |
| Rib | lack | (run) `unknown command: rib` |

## I. Curves in space

Lines, arcs and splines drawn in space; curves taken from a body (edges, where faces cross, offset on a face, a
drawing wrapped on a face); curves by formula; spirals; joins made tangent or with equal curvature. They feed sweeps,
skins, pipes and cables (K.path).

| What | Today | How known |
|---|---|---|
| Curves in space as things of their own | lack | (run) no command in the list |
| Edges of a body as a path of a sweep | have | (run) list of `body:sweep` |

## The works, in order

The order puts first what a person needs daily and what the kernel already half does. It fits after the sketch works
S1 to S7; T1 and T2 are small enough to come between them.

| # | Work | What the owner can do when it is done | Size |
|---|---|---|---|
| T1 | Turn by any angle; pick the axis (a drawn line, an edge) | a bend of 90 degrees of a pipe; half a knob | M |
| T2 | Pull: both sides, through all | a plate grown evenly about its plane; a hole that stays through | S |
| T3 | Pull up to a face or plane; then up to a part or point | a boss that ends on a slanted face and follows it | M |
| T4 | New radius or diameter of a hole, pin or round by picking it, also imported | open a 5 mm hole to 5.3 mm on a downloaded part | M to L |
| T5 | Move measured from and to | put a hole 20 mm from another one by typing 20 | M |
| T6 | Split a part; mirror about any plane or face; mirror and join | print a big part in two halves; model one half only | M |
| T7 | A group by one click (boss, pocket, hole); copy and paste it | copy a mounting boss to a second place | L |
| T8 | Frame and stretch (C2, K.mf) | make a case 10 mm longer | L |
| T9 | Turn and draft existing faces; align; offset curved faces | give a wall 2 degrees; set a face flush | L |
| T10 | Keep smooth joins, with fixed neighbours | move a rounded wall and the rounds follow | L |
| T11 | Imprint and split faces; split an edge | raise half of a face | M |
| T12 | Rib; scale; slot; take edges into a sketch | stiffen a bracket; shrink allowance | S to M each |
| T13 | Variable radius and round corners (C3); find rounds on imported bodies (N4) | finish a handle; edit a downloaded part | XL |
| T14 | Sheet: bend on a line, change a bend | bend a strip where he drew the line | M |
| T15 | Names that last (K.s), then named groups, patterns of faces, guarded groups | change an early step and keep the later ones | L to XL |
| T16 | Loft and sweep controls; curves in space; surfaces (C4, K.c) | smooth free shapes | XL |

## Not checked

- The window was not tried: dragging, handles, menus and the frame pick are taken from the documents.
- The private study rests on summaries of the reference pages. No picture was seen. Details such as keys may differ.
- Pages on changing and animating a bend, on gathering faces and on the plain sweep were not read.
- Sweep was not tried successfully. Sheet metal was not tried.
- "Lack" that is known from a command list means: no command or word for it was found. A way by another tool may
  exist.
