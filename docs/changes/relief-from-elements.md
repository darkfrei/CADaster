# A relief made of elements (work "rel1")

## Changes
### Added
- **An array up the wall of a turned body.** `array row Drop along wall of Pot count 5` stands the members on the wall of a body made by
  `revolve`: no edge and no helper part is needed. Z points out of the wall, X runs up the line. Lines and arcs of the outline that run on
  smoothly are one line; where it has corners, `piece <n>` says which (the refusal lists them). It follows when the outline changes.
- **`fuse`, `cut` and `common` take an array or an assembly as the tool**: every body in it with all its repeats, in one step and one undo.
  The answer and `list` say how many bodies it were. A body that hangs in the air, adds nothing or cannot be joined refuses the whole line
  and is named ("member 4 (Pin.1.3)").
- **A mirrored copy in one word**: `mirror plane xz row A copy`. The original stays; it works for a part, an instance and an assembly.
- **`view fit all`**: everything that is shown into the window, whichever part is active. Also in the list beside the button Fit.
### Changed
- A fuse with a part that an array repeats says so: "fused with Pin.1 and its 5 repeats" (it always took them along).
- Elements that lie flush with each other (a half and its mirror image) are joined with each other first where the wall would refuse them
  one after the other.
- `stepall` (and `step file` of an assembly) counts things and shapes: "23 things (4 different shapes)".
### Mended
- `step file` and `stl file` write a row that is an array or an assembly: all its bodies, instances too, where they stand in the project.
  Such a row is written also when it is hidden or is a tool. (The window's "Save STEP" of an assembly that was moved wrote it where it had
  stood before the move; it writes it where it stands now, as STL did.)
- With `export.tools off` the members of an array of arrays that cut are left out of `stepall` and `stlall` like those of one array.

## Guide
**A relief from one element.** Draw half an element beside the origin, on one side of the plane XZ, pull it, and lower it a little so that
its foot reaches into the wall: Z will point out of the wall, X up along it. Put it into an assembly and give it its mirror image:
`mirror plane xz row Half copy`. Repeat the assembly up the wall: `array row Pair along wall of Pot count 4 from 0.1 to 0.8`, and that
column round the axis: `array row Array.1 around count 8`. One line joins all of it: `fuse row Pot with Array.2`. Change the pot, the element
or a count afterwards, and the fuse is made again.

## Commands
| Form | What it does |
|---|---|
| `array [row <row>] along wall [of <turned part>] [piece <n>] count <n> [from <0..1>] [to <0..1>] [orient normal\|keep]` | up the wall line of a body made by `revolve`: the outline it was turned from without what lies on the axis. It runs up the axis (a floor or a rim: outwards). `piece`: the number of a line of that sketch; left out: the only line that is no floor and no rim (written into the log). Otherwise as along an edge. `array row <array> piece <n>`: another line |
| `cut`, `fuse`, `common ... <tool>` | the tool: a part, an instance, an array (all its members) or an assembly (every part in it). `common` with several bodies is what the part has in common with all of them together, which must hang together |
| `mirror plane xy\|xz\|yz [row <row>] copy` | the row stays, its mirror image stands beside it: a copy of its own that follows nothing. A part, an instance or an assembly. Refused: an array (mirror what it repeats), a part with a live cut by a tool outside (`apply` first) |
| `step file <path> row <row>`, `stl file <path> row <row>` | the row may be an array or an assembly |
| `view fit all` | everything that is shown |

Code form: `array:along { row = "Pair.1", wall = true, piece = 1, of = "Pot.1", count = 4, cover = {0.1, 0.8} }`, `array:change { row =
"Array.1", piece = 2 }`, `body:fuse { row = "Pot.1", tool = "Array.2" }`, `row:mirror { row = "Half.1", plane = "xz", copy = true }`,
`view:fit { all = true }`.

Example (run): `part name Pot; sketch xz; poly points 0 0 30 0 40 60 0 60; revolve; activate root; assembly name Pair; part name Half; sketch xy; poly points 1 0 9 0 4 3; extrude height 4; place row Half dz -1.5; mirror plane xz row Half copy; array row Pair along wall of Pot count 4 from 0.1 to 0.8; array row Array.1 around axis z count 8; fuse row Pot with Array.2; list`

## Notes (for the lead)
- **A wall line of its own, no seam edge.** A seam would be a new edge in every turned body: other edge numbers in the logs people have (fillets
  and arrays name edges by number), one edge more in lists, STEP and the checks of the booleans, and it would run at one angle only. The wall
  line is read from the outline and costs nothing elsewhere. Kept as a fifth kind of array in the inner form (`Way::Wall`, 4): FORM stays 1.
- **`piece`, not `line`**: `line` is the kind of an array already.
- **The mirrored copy is a copy, no instance.** An instance is a turn and a way of one body, and no turn makes a left body of a right one;
  neither the kernel's `placed_any` nor a placement in STEP takes a mirror. In an assembly what was one part twice is one mirrored part twice.
- **`common` keeps the name of the array**, the others the names of what it repeats (as `negative` does): several bodies in common one after
  the other would be the common of all, which is mostly nothing.
- **Flush elements first.** Tools of a fuse that are refused one after the other are tried once more with those that lie flush with each other
  united before (`combining::joined_in_clusters`). Only after a refusal: what went before goes as before, face for face.
- **Proven**: 6 new tests (`relief_tests.rs`), all app tests, the 59 examples equal; by hand 240 halves on a round wall in 3.9 s.
- **Open**: elements that overlap each other along the wall are slow (288 of them: 160 s). `negative row <array>` lets a member through that
  reaches nothing (older; `cut ... by <array>` refuses it now). `fuse row P with <the first one>` hides only that row and leaves its repeats
  shown, so `stepall` writes them a second time beside the part (older; with the name of the array all of it is hidden). `picture row <array>`
  still draws parts only, no instances. No line changes the outline of a finished turned body; a parameter runs all lines again.
