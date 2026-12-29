# Seven faults found by building twenty parts (work fix1)

## Changes

- **Save part keeps every step, or writes nothing.** The file of a part now holds shells, applied cuts, fuses and commons, lofts and sweeps
  that cut or join, a mirror, the plane the part was begun on (a part drawn on XZ came back lying on XY), its precision and its place. Live
  cuts, fuses, commons, holes (negative bodies) and the holes of fasteners are written as applied steps, because no other row is in the file;
  the answer says so. Before anything is written the lines are run in an empty project: other volume, faces or box: no file, and the answer
  says why and what to do.
- **A picture of an assembly or array** draws everything in it, instances too, from the list STEP and STL use; the answer counts things.
- **A cut with `anywhere` and a height above 0 goes into the material**, as the form without the word does.
- **`delete row` of a tool that a live cut, fuse or common still needs is refused** and names the part and the step.
- **After Cut, Fuse, Common and Apply the part that was changed is the active one.**
- **A made name has a comma inside its numbers** ("Hole D9,6.1"); the dot stands only before the running number.
- **`measure volume` and `measure box`** of an assembly or an array: the sum and the common box of everything in it.

## Guide

- File > Part > Save part: "saved ..: 7 lines, checked: they make the same body". A part that begins as a vase, a gear, a loft, a sweep, a mesh
  or a STEP file, and a bearing with its balls, are refused: save the project. A part comes back where it stood.
- Cut with a sketch that lies anywhere: type how deep it goes into the material. Material on both sides of the sketch: a height above 0 goes
  along the normal, below 0 against it.
- "Part.2 is the tool of the fuse of Part.1: nothing is deleted": press Apply on Part.1 first (or `combine row "Part.1"` takes the fuse back).
- A click on a row selects it, a double click makes it active; that is as it was.

## Commands

| Command | New |
|---|---|
| `extrude height 16 cut anywhere [row ..]` | above 0: into the material. Has only the side against the normal any, the log gets `height -16`. Below 0: against the normal, as ever. With shift, back, symmetric or each_side: along the normal, as ever |
| `cut`, `fuse`, `common`, `apply row` | the log gets the word `make_active` when another part was active; code: `make_active = true` |
| `delete row "Tool.1"` | refused while a live cut, fuse or common of a part that stays needs it, or one of its instances or members |
| `negative hole .. name <name>` | a name of its own; the log writes `name "Hole D9,6.1" exact_name` when the diameter has a fraction |
| `replace ..` | the log gets the word `comma_names` when the new names have a comma |
| `measure volume row <assembly>`, `measure box row <assembly>` | also arrays; says how many things |
| `picture file .. row <assembly>` | everything in it; "25 things" (was "20 parts"); one part: "1 thing" |

Lines of a .cadaster-part file that are new (run as `history <line>`): `sketch origin .. x_axis .. y_axis .. normal ..` first, `precision <mm>`,
`cut by "Tool.1" apply at .. body ..` (fuse, common: with), `mirror at .. normal ..`, `mirror off`, `place at .. normal .. turn ..` last.

## Notes for the lead

### 1. Save part (34)
Why: the file held Doc::history only, and steps that are not commands of the part (kept bodies) are not in it. What happened with each tool in
0.0.111 and what happens now (all in the test a_part_file_holds_every_step but where said):

| step | before | now |
|---|---|---|
| pull, revolve, chamfer, fillet, thread, moved and deleted faces, letters, offset, sheet, flanges, tray | kept | kept |
| shell; applied cut, fuse, common (also at places, of an array) | lost, silently | kept |
| loft or sweep that cuts or joins | lost, silently | kept |
| live cut, fuse, common; negative hole; hole of a fastener | lost, silently | kept as an applied step, said |
| mirror | lost, silently | kept |
| part begun on XZ, YZ or a plane of its own | came back on XY; later steps then stood wrong | kept |
| place, turn of the row | lost | kept (the part comes back where it stood) |
| precision of its own | lost | kept |
| begins as vase, gear, loft, sweep, mesh, STEP | refused by the button | refused, with what to do |
| bearing with balls | refused or less | refused |
| that it is a bolt, a bar | lost, silently | lost, SAID |

How: doc_join.rs writes `applied <k>` into the history for a step with a kept body; part_file.rs writes the body in its place. A shell is in the
file as a finished body, not as its thickness (so it is in the part itself too: the step is a kept body in the project).
Old .cadaster-part files open as before. A .cdg made by an older version whose parts have such steps: refused, with the way round (.cdf).

### 2. Picture (35)
Project::written_rows (combining.rs) is the one list: STEP, STL, proof, picture, measure. An atlas still shows every part once.

### 3. The sign (36)
Before: without the word the sketch lies on a face, and the height goes from it into the part (against the normal); with it the height is a
number along the normal of the sketch, wherever material is. Now the question "which side has material" is asked when a NEW line comes
(pulling.rs cut_side, the whole length, not the height, so it does not flip with the height), and the answer is written into the line in the old
form. So no line of a file means anything else than before, no word was added, and 0.0.111 reads new files.
A height below 0 with the word keeps its meaning (against the normal): old codes (bricks.cdc has `height = -P`) go on working; so with the
material behind the sketch 16 and -16 both cut there. Refusing -16 would have broken them.

### 4. Delete (37)
Not asked for lines of a file. Negative bodies (holes) go as ever: deleting the row is how a hole is taken away. Members of arrays and what an
array repeats keep their own refusals. Three tests that deleted live tools were changed (they test the old behaviour, not geometry).

### 5. Active (38)
A click selects, a double click activates: GUIDE.txt says so in "Active and selected are two things" and "Tree". Nothing repaired there.
A line of an old file has no `make_active`, so the lines behind it act on the part they acted on.

### 6. Names (42)
Names made from numbers: Hole D (negative hole, hole panel), every library part (Bolt, Nut, Washer, Countersunk, Cap screw, Weld stud, Pin,
Dowel, bearings, own libraries: the label of library.lua), profile bars ("IPE 100 x 300,5"). Without numbers: Part, Sketch, Cylinder, Vase, Gear,
Array, Assembly, Mesh, flat. Names from a file name are not made from numbers and stay. A name with the dot still finds the row.

### 7. Measure (44)
Hidden things and tools are left out as in the files. Bodies that overlap count twice in the sum.

### Open
- mirror of a part that has an applied step beside the middle is refused ("would fall into separate pieces"), in the base too: the tool is not
  mirrored along. Not repaired here.
