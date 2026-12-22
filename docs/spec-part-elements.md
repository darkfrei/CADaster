# Elements of a part keep their own parameters (owner's rules, 2026-12-22)

STATE: the owner's words written down by the coordinator. Partly built (see each point).

## 1. A bend is an element with parameters of its own
Like every element of a part, a bend carries its parameters inside the part. Its NUMBER matters
for making the part: the order of bending. Bends have a PRIORITY: for example one wall has
priority 1, two others priority 2, and so on; several bends may share a priority (bent in one
stroke or in any order among themselves).
- To build: every bend of a sheet part has `priority` (whole number from 1; default: the order
  the bends were made in, each its own number), shown and editable in the list of bends and in
  the flange panel; the command form takes `priority N`; the unfold animation "one by one"
  runs by priority (highest number first when unfolding, 1 first when folding), equal
  priorities together; the flat-pattern export and the future bend table list the bends by
  priority. NOT built.

## 2. Colour belongs to the part
A colour is given to the PART (and, where set, to an element or a face of it). Deleting
something must not shift colours: not when a part is deleted from an assembly (every other
part keeps its colour), and not when an ELEMENT of a part is deleted or changed (a hole
removed, a bend added: every remaining face and element keeps its own colour). A part is not
stored as lines of a list: it is stored as higher-level elements, and the lines of its
construction are only how it was built. So a colour (and a material, a name, every such
value) is tied to the ID of the part, element or face it was given to, never to a place in a
list, a line of the construction or an index that moves when something before it goes.
To check and fix in the program: delete a part in the middle of an assembly; delete or change
an element of a part whose faces have colours (also a part opened from STEP with face
colours); each time compare every remaining colour, also after undo and after save and open.

## 3. Clearing the history keeps the geometry and keeps the elements editable
When the history of a part is cleared, the geometry in the file must not change, AND the
parametric elements stay as easy to edit as before: change a bend's angle, a rounding's
radius, a hole's diameter.
- So an element is not the same thing as a history step. A part holds: the geometry (exact,
  as in the file), and a list of ELEMENTS, each with its kind, its parameters and the ids of
  the faces and edges it owns or sits between (a hole: its wall faces and its two rims; a
  rounding: its face and the two faces it is tangent to; a bend: its strip and the two walls).
  History is the order in which they were made; clearing it drops the order and the undo
  steps, not the elements.
- Editing an element after the history is gone works on the geometry directly: the element's
  faces are taken out and rebuilt from the new parameters against the faces around them (the
  rule already written for Engineering: a rounding is always tangent to the faces it sits
  between, a chamfer is measured from the imagined edge).
- This is the same record a part read from STEP will get when elements are RECOGNISED in it
  (a cylinder wall with two round rims = a hole of that diameter), so recognised and
  constructed elements are edited the same way.
- Belongs into docs/spec-part-file.md section 3 when it is rewritten; needs the kernel's
  history record (which faces an operation made, changed, removed). NOT built.
