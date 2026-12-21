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
| face and edge names | the name field of each face / edge (empty today) |
| face and edge meta | properties named `cadaster.face.<face name>.<key>` |

Open question to test before building (with OpenCascade and FreeCAD as readers): how do
other programs show the extra solids? If they show a negative body as a lump of metal, the
extra solids go into their own product marked invisible, or the "Save STEP" for others
writes the visible body only and "Save part" writes everything. Decide by test, not by guess.

## 3. Names of faces and edges

A name is given by the operation that made the face, not by counting faces:

    <operation id>.<role>[.<index>]

    plate1.top   plate1.bottom   plate1.side.2
    flange3.wall.outer   flange3.bend.inner   flange3.rim.top   flange3.tab.left
    extrude2.cap.top   extrude2.side.4      hole5.wall   hole5.sink

- The operation id is the operation word plus its number in the part's changes.
- `index` follows what the person drew or named (side 2 of the outline), never the order in
  which the kernel happens to make faces.
- A later operation that cuts a face in two keeps the name on both pieces and adds its own
  id: `plate1.top/hole5.a`. A face that disappears takes its name with it.
- An edge is named by the two faces it lies between: `plate1.top|plate1.side.2`.
- A face read from a foreign file has no operation: it is named `base.<n>` in the order of
  the file and gets a better name only when something recognises it (section 6).

With these names a later operation can say "chamfer 2 mm on edge plate1.top|plate1.side.2"
and still find its edge after the plate has changed size.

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
| A | faces and edges of a kernel body carry a tag given by the caller; cuts and unions pass tags on (rule of section 3) | kernel (new block, API append-only) | large |
| B | the STEP writer writes names, roles, the changes and the meta | app (stepasm.rs) | small |
| C | a STEP reader for what our own writer writes: planes, cylinders, cones, lines, circles, the properties | new module | medium |
| D | the part model base + changes + meta + roles in doc.rs; freeze; the check of section 4 | app | medium |
| E | chamfer and fillet of a straight edge between flat faces, addressed by edge name | kernel block + command | medium each |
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
