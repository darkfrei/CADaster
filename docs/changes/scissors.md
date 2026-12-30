# The scissors measure what they cut (work "cut2")

Two parts: what the guard measures (0.0.132), and the refusals that need not be, with the words of those that stay (after it).

## Changes
### Mended
- **One fillet or chamfer out of a chain can be cut alone**: the cone at a chamfered round corner, a rounded edge between two others that meet it in a mitre, the
  piece of a ring at a corner, the ball where three equal fillets meet. Its neighbours go on and close the gap, also where they touch each other smoothly.
- Two faces beside the cut that never meet are no longer a reason to refuse before others beside them were tried.
- **The faces in a refusal are those of the part you see.** "face 3 would grow into face 4" gave the numbers of the unfinished new body.
- **`delete face` on one piece of a wall that a file holds in several pieces cuts the whole wall.** Before, the other pieces grew back over the gap, the
  shape stayed as it was and the answer said "deleted" (halves of holes, countersinks, chamfers, pieces of tooth flanks). The answer names what went with it:
  "face 111 (cylinder) went with it: another piece of the same surface".
- **A flank of a groove whose other flank has no width left without it**: the other flank goes too, and the answer says so. Before, a face without any width
  stayed in the body.
- **The box of a body with a cone up to its tip** (`measure box`) could be hundreds of times too large; it is right now.
- A wall in pieces is no more called "a chain of fillets".
### Added
- **Every refusal says what can be deleted instead, or that no hollow, boss or chain the face belongs to can go as a whole.** No answer speaks of the inside of the
  program any more ("kernel index", "same_sense", "its triangles do not close"): it names the face and the place where the new border would turn over, run
  across another one or lie beside the face.
- **What a cut made is measured before it is kept.** When it is not what was asked for, the line is refused with what was measured, and nothing is changed:
  the place of the deleted faces must be free; where material goes everywhere at that place the part must not get bigger (and the other way round); faces
  that do not touch the place stay what they were; and no side of the part may get half as long again while it also gets a third heavier.

## Guide
The scissors take faces away, and the faces round them grow until they close the gap. Sometimes they would meet only far outside of the part: the wall of a pin
with a chamfer at both ends is an example, for the two chamfers would become one double cone. The program says how large the part would be and leaves it as it was.
Cut the chamfers first, or select more faces.
One fillet or chamfer of a chain can go alone: click it and cut. The step of a stair cannot: its floor and its top run beside each other and never meet, and the faces
you did not select are not taken away for you.

## Commands
No new word. `delete face ...` as before; new answers:
`delete face: refused: the round step of diameter 20 cannot be deleted: the part would be 118 mm long in one direction where it is 20 now: the faces beside it
(face 3 (cone), face 4 (cone)) would have to grow far outside of it. The part stays as it was`
Example: `circle at 0 0 radius 10; extrude height 100; chamfer size 1 edge 0; chamfer size 1 edge 1; delete face 2`

Example: `examples/chamfered-plate.cdf`, `activate row "Chamfered plate.1"; delete face 12` (a chamfer at a round corner) and `delete face 20` (a ball between fillets).

## Choices made
- The first search for the new edges is the one of before, so a cut that went stays the same cut. Two more searches come after it and only when it failed: the
  first of them lets the faces only grow. A refusal takes longer for that.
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
- All 3626 cuts that 0.0.121 accepted, again with the final program: of the 3491 right ones none is refused, 3489 give the same volume as before, and 2 (one half
  of a countersink each) now cut the whole countersink. Of the 135 others the 88 runaways are refused, and so are 6 wrong ones; 41 cut (39 of them a new body).
- The second part, on the same sample (compared with 0.0.132): of the 300 refusals that need not be 83 cut now (2 before), of the 300 right ones 4 cut (and are right:
  1 before), the 300 right cuts, the 88 runaways and the 47 wrong ones are as in the table. All 3491 right cuts of the survey give the volume of before.
  Of the 217 that are still refused 72 could only be closed by taking faces away that were not chosen, and 7 would run away.
  Kernel: `tests/defeature_chain.rs` (3); app: `one_chamfer_out_of_a_chain`.
