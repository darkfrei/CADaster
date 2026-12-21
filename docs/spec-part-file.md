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
| ids of faces, edges, vertices | the name field of each (empty today) |
| face and edge meta | properties named `cadaster.face.<id>.<key>` |

Open question to test before building (with OpenCascade and FreeCAD as readers): how do
other programs show the extra solids? If they show a negative body as a lump of metal, the
extra solids go into their own product marked invisible, or the "Save STEP" for others
writes the visible body only and "Save part" writes everything. Decide by test, not by guess.

## 3. Ids of faces and edges (owner: "why names at all, not ids?")

Faces and edges carry an ID, not a name. An id is a number of the part, given once and
never used again (the same rule as the numbers in the tree: `name.n1.n2`).

- A new face gets the next free number of its part: `17`.
- An operation that cuts a face in two keeps the id and adds a sub-number: `17.1`, `17.2`
  (again never reused). A face that disappears takes its id with it.
- An EDGE has its own id, and so has a VERTEX, from the same counter of the part. (Draft 1
  named an edge by the two faces it lies between. The owner: "sounds dangerous" - and it
  is: a lemon or an apple torus is ONE face whose seam edge has the same face on both
  sides; its two tips are vertices with no edge at all between different faces; half of
  such a body has two separate edges between the same pair of faces; a sphere or a torus
  has faces with no edge. A pair of faces does not name an edge.)
- "The edge between face 17 and face 23" stays possible as a QUESTION the person or a script
  may ask; the answer is a list of edge ids, which may be empty or hold several.
- The ids are stored in the file (the name fields of each face, edge and vertex in STEP hold the ids), so a
  part read back has the same ids. Nothing has to be re-derived from history, and a face of
  a foreign file simply gets ids on first reading.
- Ids are also reproducible: the same list of changes run on the same base gives the same
  ids (numbers are handed out in the order the operation makes its faces, and that order
  is part of each kernel operation's contract). That keeps undo by replay working.
- A readable LABEL ("top", "wall of flange 3") is optional meta of a face
  (`cadaster.face.17.label`), shown to the person and usable in typed commands as a
  convenience; commands in the log always use the id.

With ids a later operation can say "chamfer 2 mm on edge 41" and still find its edge
after the part has changed size. What ids cannot survive is an edit of an EARLIER change in
the list that makes different faces: then later changes that point at lost ids are marked
broken and shown to the person, never silently re-pointed.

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
| A | faces of a kernel body carry an id; cuts and unions pass ids on and number new faces in a fixed order (rule of section 3) | kernel (new block, API append-only) | large |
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
