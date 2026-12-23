# Standard parts: models, executions, instances

Owner's decisions of 2026-12-22. Built in 0.0.75: the three levels, the key, article numbers in the project, replacement, one file of executions per norm (docs/MAP-tree-rows.md). Not built: the shared team list of article numbers, the clash check after a replacement, `standard.release`, `orient`, the offer to link exact copies. Replaces the part of
`spec-locale-and-standard-parts.md` that says a library part is rebuilt from the library
when a project opens.

## Decided by the owner

1. A project holds finished 3D models. The library is needed only at the moment a part is
   generated. A later change of the library never changes an old project.
2. Two projects hold copies; nothing is shared between project files.
3. There is a list of numbers; each number is one concrete execution of a part:
   standard, size, material, coating, strength class, accuracy class and so on.
4. Standard parts exist in a project only as instances. A special command turns one into
   an editable copy.
5. Replacement of standard parts by others: one, several, all, all except.
6. A hash of parts, to find exact copies, so that instances are possible more often.

## Three levels

    model      the geometry, stored once in the project
    execution  a model + the properties that do not change the shape
    instance   an execution + a place in an assembly

DIN 933 M8x30 in steel 8.8 zinc plated and in A2-70 are two executions of ONE model.
A table of parts counts instances per execution.

## The execution list

One row per execution used in the project, kept in the project file:

    number   short, for people; free number on clash, freed numbers are reused
    key      hash of the fields below in a fixed order and spelling
    addon    fasteners, pins, ...
    standard DIN 933
    size     M8x30
    material, coating, strength, accuracy, ... (the add-on names its own fields)
    model    id of the stored geometry
    article  optional; the team's own article number

The key comes from the content, not from chance: the same execution gets the same key in
every project and on every computer without a central register. That is what lets a table
or a drawing know that M8x30 in two projects is one item. The random mark of
`spec-part-elements.md` stays for the user's own parts and elements, where no such content
exists.

### Article numbers (owner, 2026-12-22)

The article number is a free text field, given by hand to what the firm already has in its
ERP; nothing is numbered by the program. It can stand on an execution of a library part
(bolt, profile with material) and on any own part or assembly.

- The list "execution key or part mark -> article number" is kept on the TEAM level (one
  shared file), so that every project of the firm shows the same number; a project file
  carries the numbers it uses, so that it still reads without the shared file.
- Shown in the tables (a column), in the panel of the part, and written into STEP as the
  product id when set (to check: how other programs read it).
- The same number on two different things: a warning that names both, not a refusal
  (a setting of the team may make it a refusal).
- Later: reading a list exported from the ERP (a CSV with number and designation) and
  matching it to the executions by norm, size and material.

## Generation

`fasteners.bolt standard DIN933 size M8 length 30 material ... coating ...`
- builds the key; an execution with this key already in the project -> a new instance of it;
- else a model with the same shape already there (another execution of it) -> a new
  execution on that model;
- else the library builds the model, it is written into the project, then execution and
  instance.
On open nothing is rebuilt. An add-on that is switched off or missing does not stop the
project from opening; only generation of new parts needs it.

## Replacement

A core command, not one of an add-on (pins and bearings need it as much as bolts):

    replace row <rows> with <execution number | generation words>
    replace execution <number> with <...>            all instances of one execution
    replace execution <number> except row <rows> with <...>   all except

Several = the selected rows. The instance keeps its seat: the axis and the plane under the
head (each add-on names the seat of its parts), so a longer bolt grows away from the head.
After a replacement the program runs the clash check on the touched instances and says what
no longer fits (M8 -> M10 in an 8.4 hole). It does not change holes, nuts or washers by
itself.

## Editable copy

    standard.release row <rows>

The instance becomes an ordinary part with its own geometry. It leaves the execution list
and the table of standard parts, and keeps a note "made from DIN 933 M8x30". The way back
is `replace`.

## Hash of parts and assemblies: exact copies

Owner: a part has its own coordinate system, so does every assembly; assemblies can be
instances or copies too.

The hash is taken in the part's OWN coordinates: the faces in a fixed order, the numbers
rounded to a fixed grid (1e-6 mm). The place in an assembly is not part of it. So a copy,
an instance, a generated part and a STEP part used twice all match, and a mirrored part
does not (its numbers differ). The hash is the proof; no laying of one part on another.
A value on the edge of a grid cell may round two ways: then a copy is missed, never a
wrong match.

Hash of an assembly: the sorted list of (hash of the child, place of the child in the
assembly's own coordinates). Equal sub-assemblies are found the same way, at any depth.

Not found: equal parts whose own coordinate systems stand differently (drawn apart, or a
STEP writer that baked the place into the coordinates). See the next section.

Standard parts become instances automatically (they cannot be edited). The user's own
parts and assemblies: the program only offers ("4 exact copies found: make instances?"),
because an instance follows every change of its original. Decided by the owner.

To build: an assembly as instance and as copy (today only a part can be either).

## Front, top, right and zero point of a part

Owner (replaces the earlier idea of automatic axes and symmetry planes): the part itself
says where its front is, where its top is, and optionally where its right is.

    orient row <part> front <face|edge|axis> top <face|edge|axis> [right <...>] [zero <point>]

- Any two of the three are enough; the third follows. A given third that contradicts the
  other two is refused (it would be a mirrored system).
- Top not square to front: the nearest square direction is taken; nearly parallel is refused.
- With Y up: top = +Y, right = +X, front = +Z (towards the viewer).
- L, B, H of the part are the sizes of its box along right, front, top: L along X, H along
  Y, B along Z. They go into the tables (blank size, cutting list).
- The views of a drawing (front, top, right ...) and `view front` on a part come from
  these marks, with no further question.
- Zero point (owner): a vertex, the centre of a circle or of a face, the middle of an
  edge, a corner or the centre of the box. Used for: the point by which the part is put
  into an assembly, the zero of the flat pattern and of exported files (DXF, STEP, STL),
  the base of ordinate dimensions on a drawing.
- Not set: the axes and the origin of the part's own system are used as they are.

### Two coordinate systems (owner)

Every part and every assembly has two:

- TRUE: fixed when the part is made (for a read STEP file: the coordinates of the file).
  It never changes. The kernel geometry, the hash, and every stored relation (the place
  of an instance in its assembly, a sketch on a face) are in true coordinates.
- WORKING: true + the turn and shift given by `orient` (front, top, right, zero). The
  program shows and takes only working coordinates, as if there were no other: numbers
  on screen and in panels, coordinates typed in commands, L B H, views, drawings, the
  flat pattern, exported files.

Rules:
- One place converts: command input -> true, every output -> working. No other code may
  know that two systems exist. (Groundwork: today seven places decide what a command
  word means; that has to become one first, see architecture-review.md.)
- `orient` changes only the working system. Nothing moves in any assembly, no sketch is
  rewritten, the hash stays.
- The log keeps the numbers as typed. `orient` is itself a step of the log, so a replay
  meets every line with the same working system it was typed in.
- Export (owner: it is a setting): `export.coordinates = working | true`, default
  working. One setting for STEP, STL and DXF. `true` gives a read part back in the
  coordinates of the file it came from.
- Two parts with the same hash and different `orient` are still exact copies; made
  instances they share one `orient` (the offer says which one wins).

## What it changes in the program

- Incompatible: `fasteners.*` generation makes an instance of an execution, not a part.
- The project file carries geometry (the same mechanism as "clearing history keeps the
  geometry" in `spec-part-elements.md`; build once for both).
- `fasteners.standard` and the table code read the execution list.
- Tree: an execution is shown once with its count; its instances under the assemblies.
