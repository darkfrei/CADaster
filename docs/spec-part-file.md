# The part file: STEP + changes + meta (draft 1, 2026-12-21)

Owner's concept, in his words: "every part is STEP + a list of changes + extra meta
information of the part and of its surfaces; inside the part also negative elements and
hidden positive geometry. It may be pure STEP, it may be pure construction; for the
program that does not matter much."

This note fixes what that means for the program. It is a plan, nothing of it is built.
Today: the program WRITES STEP (result only, faces without names) and cannot READ STEP;
a project is a text log of commands (project.cadaster).

## 1. What a part is

A part has five things. Each may be empty.

| Piece | What it is | Empty means |
|---|---|---|
| base | a solid taken as it is: read from a STEP file, or a frozen earlier result | the part is pure construction |
| changes | the ordered list of text commands applied on top of the base | the part is pure STEP |
| meta | named values of the part (type, material, state, own parameters) and of its faces and edges | nothing is known beyond the shape |
| negative bodies | solids that take material away: from this part and from parts they stand in (a bolt's hole) | the part cuts nothing |
| hidden bodies | positive solids that are kept but not shown and not exported as the part: the block a box was made from, a thread dummy, a weld preparation, a reference | nothing is kept aside |

The visible body = base, changed by the changes, minus the negative bodies that apply.
The program treats all mixes the same way: it never asks "is this part parametric".

## 2. One file

One part = one STEP file (ISO 10303-21 text). Other programs read it as plain STEP and see
the visible body. CADaster reads the rest too.

| Piece | Where in the file |
|---|---|
| visible body | the solid of the product, as today (so every reader gets the result) |
| base | a second solid, role `base`, only when it differs from the visible body |
| negative, hidden bodies | further solids with role `negative` / `hidden` |
| role of a solid | the name field of the solid: `cadaster:<role>:<name>` |
| changes | one text property of the product, name `cadaster.changes`, one command per line |
| part meta | properties of the product, names `cadaster.<key>` |
| ids of everything (section 3) | the name field of each thing (empty today) |
| meta of a thing | properties named `cadaster.<id>.<key>` |

Open question to test before building (with OpenCascade and FreeCAD as readers): how do
other programs show the extra solids? If they show a negative body as a lump of metal, the
extra solids go into their own product marked invisible, or the "Save STEP" for others
writes the visible body only and "Save part" writes everything. Decide by test, not by guess.

> STATE (2026-12-21, evening): section 3 below was written WITHOUT looking at prior art.
> The note docs/research-entity-ids.md compares it with OpenCascade, FreeCAD 1.0,
> Parasolid, Onshape and the CAx-IF practices and finds three things to change before any
> kernel work starts: (1) every kernel operation must RETURN A HISTORY RECORD (old thing ->
> modified into / generated / removed, mergeable over several operations; the form of
> OpenCascade's BRepTools_History): ids, undo, broken references and STEP relations are
> derived from that one table, "operations pass ids on" is the weaker half; (2) no stored
> face -> patches tree and no stored ids for surfaces and curves as units of editing: no
> system does it; kernel pieces carry the id of their user-level face (many pieces, one id)
> and "same surface" is re-derived from geometry; (3) split AND MERGE through a lineage
> table with new flat ids (17 -> split into [41, 42]; merged into ...), references resolve
> to SETS; sub-numbers grow without bound and "a thing that disappears takes its id with
> it" loses the data of a face that was only absorbed. Also: ids in STEP `name` fields are
> not the standard route (CAx-IF uses separate uuid attributes). Section 3 will be
> rewritten along these lines; do not build from it as it stands.

## 3. Ids for everything (owner: "why names, not ids?", then: "give ids to everything")

EVERY thing of a part carries an id: one counter per part, a number given once and never
used again (the rule of the numbers in the tree, `name.n1.n2`). The kind of a thing is
known from the thing, not from its number.

| Kind | What it is | Why it wants an id of its own |
|---|---|---|
| body | a solid of the part: visible, base, negative, hidden | roles and meta per body |
| face | a bounded piece of a surface | the thing people click; colour, finish, label |
| surface | the unbounded carrier of faces: a plane, a cylinder, a torus | several faces may lie on ONE surface: "move surface 12" moves them together, which is what direct editing needs |
| patch | a piece of a face the KERNEL works with: a closed face (torus, sphere, a full cylinder wall) is kept as two or more patches so that every patch has a real boundary | the person never sees patches: display, picking, labels, meta and commands use the FACE; the edges between patches of one face are inner seams: not drawn, not pickable, not offered for chamfers |
| side of a surface | a surface seen from one side (material on this side) | two bodies touching on one plane are told apart; a negative body's wall |
| loop | one closed boundary of a face (outer rim, the rim of a hole) | "the hole in face 17" |
| edge | a bounded piece of a curve | chamfer, fillet, weld seam, bend line |
| edge as used by a face | an edge with a direction, once per face it bounds | a seam edge is used twice by the SAME face (lemon, apple, cylinder); the two uses differ |
| curve | the unbounded carrier of edges: a line, a circle | several edges on one line: "move this line" |
| vertex | a point where edges end, or a tip with no edge (the tips of a lemon) | marks, dimensions, weld points |
| sketch, sketch line, sketch point | the 2D things | a face can say which sketch line it came from |
| change | one entry of the list of changes | "the faces made by change 7"; broken changes can be pointed at |
| mark, plane, negative body, hidden body | the helpers of the part | fixing parts to each other |

Rules:
- FACE and PATCH (owner: "make the torus of two half-surfaces, but show, pick and do
  everything with it as one surface"): a face is what the person means; it owns one or
  more patches. A torus is ONE face of two patches; a lemon is one face of two patches
  that meet in two seams and two tips. Patches carry ids too (sub-numbers of their face,
  `17.a`, `17.b`), but no command of the person needs them. Whether a face is split, and
  where, is the kernel's choice and may differ between two builds of the same shape: so
  nothing outside the kernel may depend on patch ids or on seam edges.
- A thing cut in two keeps its id and gets sub-numbers (`17.1`, `17.2`), never reused. A
  thing that disappears takes its id with it.
- Nothing is addressed through its neighbours. (Draft 1 named an edge by the two faces
  beside it. The owner: "sounds dangerous" - a lemon or apple torus is ONE face whose seam
  has the same face on both sides, its tips are vertices without edges between faces, half
  of it has two edges between the same two faces, a sphere has a face without any edge.)
  "The edges between face 17 and face 23" is a QUESTION with a list as its answer (empty,
  one, several); so are "the faces on surface 12" and "what did change 7 make".
- The ids are stored in the file: STEP gives every such thing a name field (face, surface,
  loop, edge, oriented edge, curve, vertex, solid), which holds the id. A part read back
  has the same ids; a foreign file gets ids at first reading. (STEP's own `#123` numbers
  are only line numbers of one file and change at every writing: they are not these ids.)
- Ids are reproducible: the same changes run on the same base give the same ids (each
  kernel operation hands out numbers in a fixed, documented order). Undo by replay works.
- Meta hangs on an id: `cadaster.<id>.<key>`. A readable LABEL ("top", "wall of flange 3")
  is such a meta value: for people and for typed commands; the log uses ids.
- What ids cannot survive: editing an EARLIER change so that it makes different things.
  Later changes that point at lost ids are marked broken and shown, never re-pointed
  silently.

## 4. Reading a file

1. No `cadaster.*` in the file: the solid is the base, changes are empty. Pure STEP.
2. Changes but no base: run the changes from nothing. Pure construction.
3. Base and changes: run the changes on the base.
4. Check: the body that comes out must be the visible body of the file (same volume and
   bounding box within the tolerance). If it is not (another program changed the file),
   the visible body of the file wins: it becomes the new base, the old changes are kept
   as text marked `stale` so the person can read what was once done, and nothing is lost
   silently.

Freeze: the person may at any time turn base + changes into a new base (the changes are
then gone or kept as stale text). Thaw is not possible. This is how a part moves from
"construction" to "just a shape" when the history is not wanted any more.

## 5. What has to be built, in this order

| Step | What | Where | Size |
|---|---|---|---|
| A | every thing of a kernel body carries an id (section 3); operations pass ids on and number new things in a fixed order | kernel (new block, API append-only) | large |
| B | the STEP writer writes names, roles, the changes and the meta | app (stepasm.rs) | small |
| C | a STEP reader for what our own writer writes: planes, cylinders, cones, lines, circles, the properties | new module | medium |
| D | the part model base + changes + meta + roles in doc.rs; freeze; the check of section 4 | app | medium |
| E | chamfer and fillet of a straight edge between flat faces, addressed by edge id | kernel block + command | medium each |
| F | a STEP reader for foreign files: more surface kinds, or keeping an unknown face as an opaque piece that can be shown and exported but not cut | reader + kernel | large |
| G | recognising in a base: holes, chamfers, fillets, sheet with bends | new add-on | large, open-ended |

A and B alone already give files with names and with their own history inside. C and D make
STEP the native file of a part. E needs A. F and G are the line "open anybody's STEP and
edit it".

## 6. Recognising (step G), kept apart on purpose

Recognition never changes the shape. It only adds names and meta to faces of the base
("base.14 and base.15 are the wall of a hole, diameter 9"), which then makes the direct
edits possible (move the hole, change its diameter, unfold the sheet). What it finds is a
proposal the person can accept or drop.

## 7. Not decided yet

- Assemblies: one file per part plus one file for the assembly that names the part files
  and their places, or everything in one file. (STEP can do both.)
- Where the sketches of a part live: as changes (commands that draw them), which is what
  the log does today.
- Instances and copies: an instance points to the same part file; a copy is a new file.
- Units and tolerance of the check in section 4.
