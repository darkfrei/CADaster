# The scissors measure what they cut (work "cut2")

Point 1. The refusals that need not be are the second part of this work and are not in this file yet.

## Changes
### Mended
- **`delete face` on one piece of a wall that a file holds in several pieces cuts the whole wall.** Before, the other pieces grew back over the gap, the
  shape stayed as it was and the answer said "deleted" (halves of holes, countersinks, chamfers, pieces of tooth flanks). The answer names what went with it:
  "face 111 (cylinder) went with it: another piece of the same surface".
- **A flank of a groove whose other flank has no width left without it**: the other flank goes too, and the answer says so. Before, a face without any width
  stayed in the body.
- **The box of a body with a cone up to its tip** (`measure box`) could be hundreds of times too large; it is right now.
- A wall in pieces is no more called "a chain of fillets".
### Added
- **What a cut made is measured before it is kept.** When it is not what was asked for, the line is refused with what was measured, and nothing is changed:
  the place of the deleted faces must be free; where material goes everywhere at that place the part must not get bigger (and the other way round); faces
  that do not touch the place stay what they were; and no side of the part may get half as long again while it also gets a third heavier.

## Guide
The scissors take faces away, and the faces round them grow until they close the gap. Sometimes they would meet only far outside of the part: the wall of a pin
with a chamfer at both ends is an example, for the two chamfers would become one double cone. The program says how large the part would be and leaves it as it was.
Cut the chamfers first, or select more faces.

## Commands
No new word. `delete face ...` as before; new answers:
`delete face: refused: the round step of diameter 20 cannot be deleted: the part would be 118 mm long in one direction where it is 20 now: the faces beside it
(face 3 (cone), face 4 (cone)) would have to grow far outside of it. The part stays as it was`
Example: `circle at 0 0 radius 10; extrude height 100; chamfer size 1 edge 0; chamfer size 1 edge 1; delete face 2`

## Choices made
- The limits of a runaway (1.5 times as long and 1.3 times as heavy, both) are entries of the number table: `relative.result_check.defeature_longer` and
  `defeature_heavier`. Both together, because a blunt roof that closes in its ridge gets twice as high and hardly heavier, and a filled hollow makes a thin
  body many times heavier and not longer: both are cuts a person wants. A blunt cone whose tip is far away IS refused by this rule.
- The box is that along x, y and z of the body: a part that lies askew in its file is measured askew.
- `move face` has no such guard: there the places of the faces are meant to change, the net of faces and edges is kept, and the way is given in millimetres.
- **Older projects**: a line `delete face ..` that made a runaway body, or that took nothing away, is refused or cuts now when the project is opened.

## Proven
- Kernel: `tests/defeature_guard.rs` (5), a unit test in `defeature_guard.rs` that gives the guard wrong bodies on purpose; app: `deleting_tests.rs` (2 new).
- A fixed sample of 1035 cuts of the survey, each a fresh run, the results judged by a second construction:

| survey of 0.0.121 | tries | 0.0.127: right / wrong / runs away / refused | now: right / wrong / runs away / refused |
|---|---|---|---|
| right | 300 | 300 / 0 / 0 / 0 | 300 / 0 / 0 / 0 |
| wrong | 47 | 0 / 47 / 0 / 0 | 41 / 0 / 0 / 6 |
| runs away | 88 | 0 / 0 / 88 / 0 | 0 / 0 / 0 / 88 |
| refused, the gap can be closed | 300 | 0 / 0 / 0 / 300 | 2 / 0 / 0 / 298 |
| refused rightly | 300 | 0 / 0 / 0 / 300 | 1 / 0 / 0 / 299 |

  Of the 41 one was right before as well: the survey had looked at one place of each face only.
- All 3626 cuts that the survey saw accepted, each a fresh run of this program: of the 3491 right ones none is refused (3489 give the volume of
  before; 2 cut the whole countersink now where one half of it was cut before, and say so); all 88 runaways are refused; of the 47 wrong ones
  41 cut right and 6 are refused.
