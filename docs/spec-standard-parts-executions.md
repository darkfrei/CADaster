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

## Hash of parts: exact copies

A hash alone is never the proof. Reasons: the numbers are floating point; the same part
may lie in another pose; a mirrored part has the same volume and area.

1. Sure and cheap: same origin. Same STEP file (already a hash in `imports\`), a copy
   that was not changed since, the same generation words.
2. Fingerprint of the shape, independent of the pose: counts of faces by kind, volume,
   area, the three sorted sizes of the tight box, sorted radii, rounded to a fixed grid.
   It only finds candidates.
3. Proof: find the pose that lays one on the other and compare face by face within the
   kernel's tolerance. Only this makes two parts "the same". A mirror image is reported as
   a mirror, not as a copy.

Standard parts: made instances automatically (they cannot be edited, so nothing can go
wrong later). The user's own parts: the program only offers ("4 exact copies found: make
instances?"), because an instance follows every change of its part, and two parts that are
equal today by chance would silently change together tomorrow.

## What it changes in the program

- Incompatible: `fasteners.*` generation makes an instance of an execution, not a part.
- The project file carries geometry (the same mechanism as "clearing history keeps the
  geometry" in `spec-part-elements.md`; build once for both).
- `fasteners.standard` and the table code read the execution list.
- Tree: an execution is shown once with its count; its instances under the assemblies.
