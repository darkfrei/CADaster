# Standard parts: models, executions, instances

Owner's decisions of 2026-12-22. Not built yet. Replaces the part of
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

Open: where a team keeps its article numbers (a shared file read by every project is the
"team" level of `spec-levels-and-tool-groups.md`).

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

## Moving the part's own coordinate system

Owner: the own coordinate system can be moved, so that orthogonal geometry stands along
the axes, and the symmetry plane of a symmetric part lies in XY.

    frame row <part> origin <point> | axis <x|y|z> along <edge|face normal> | plane xy on <face>
    frame auto row <part>        axes along the directions that carry the most flat-face area
    frame symmetry row <part>    the symmetry plane into XY

- The part does not move in any assembly: the place of every instance is corrected by the
  opposite step. Sketches, elements and planes of the part are rewritten into the new
  system; ids and marks stay, so drawings keep their links.
- It is a step of the part like any other (logged, undone).
- Symmetry is tested exactly: mirror the body in the candidate plane and compare the
  hashes. Candidates: planes through the centre of mass with the normal of a flat face or
  an axis of a round one. Several symmetry planes: the one with the SMALLEST section goes into XY (owner:
  with the largest, every flat sheet would be turned by its mid-thickness plane, which
  every unbent sheet has and which says nothing about its outline). The program proposes,
  the user confirms.
- The hash changes with the system. All instances share it, so they stay equal; a copy in
  another project no longer matches until it gets the same system. `frame auto` gives the
  same system for the same shape in most cases, so running it on both makes parts with
  differently standing systems findable. It is not sure for shapes with equal directions
  (a cube has 24 equally good systems).

## What it changes in the program

- Incompatible: `fasteners.*` generation makes an instance of an execution, not a part.
- The project file carries geometry (the same mechanism as "clearing history keeps the
  geometry" in `spec-part-elements.md`; build once for both).
- `fasteners.standard` and the table code read the execution list.
- Tree: an execution is shown once with its count; its instances under the assemblies.
