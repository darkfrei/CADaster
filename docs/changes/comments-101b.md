# The sketch side, second part (work "sk3")

## Changes
### Added
- Extrude: the sketch can be shifted for one pull. The field Shift, a small handle on the outline, or, with that field marked, a click on a
  flat face parallel to the sketch: the pull begins at that distance, the outline is shown there as a ghost. The sketch itself never moves.
  So one sketch makes a whole part, each region at its own height. By command: `extrude shift 11.8 height 2.2`.
- Extrude goes five ways, by a row of buttons: Along, Against, Two (a second height, Back, with an arrow of its own), Whole (both sides, the
  number is the whole thickness), Each (both sides, the number is the height of each side). By command: `extrude height 5 back 3`,
  `extrude height 14 symmetric`, `extrude height 7 each_side`; the last two make the same body. Through goes through to both sides then.
- The panel Extrude opens on the way that was used last, also after the program was closed, and every way keeps its own last numbers.
- A click on a number field of the panel Extrude (Revolve, Cone cut, Sheet) marks it, as Tab does.
- A small button beside Height, Back and Shift puts the number used last time into the field; the tip says which one.
- The view glides to where the program puts it (a sketch that is looked at, a side view, the corner, Fit) in 0.3 seconds. Setting
  `view.glide_seconds`, 0: it jumps. A show glides on its own clock, and its next call waits until the view has landed.
- The button New (sketch) asks how and where: on a plane of the origin, a sketch or a flat face; at a typed distance from one; by a point and a
  direction (a second point, an edge, the normal of a face); through three points; by numbers; through the axis of a cylinder. The planes that
  can be picked are drawn while it waits for one. What was picked before the button stands in the panel already.
### Changed
- Mirror: an open chain that begins and ends on the mirror line is one closed outline with its image, so a plain Extrude takes it.
- A sketch without a closed outline whose lines enclose something: the refusal of a plain pull names the regions (before only with curves).
### Fixed
- "Sketch on ..." with the numbers left out made a sketch on XY without a word. Now it names the number that is missing and makes nothing.

## Guide
**A pull off its sketch.** Press Extrude. The field Shift stands on top: type how far off the sketch the pull shall begin (above 0 along the
normal, below 0 against it), or click the field and then a flat face of a part that is parallel to the sketch: its distance is taken. Or drag
the small arrow at the corner of the outline. The outline is shown where the pull begins. After Enter the sketch lies where it was: pull the
next region of it at another shift.

**To both sides.** Two: Height goes along the normal, Back against it, each with its arrow. Whole: type the whole thickness, half of it goes to
each side. Each: type the height of one side, the other side gets the same. With Against pressed a number needs no minus. Walls that lean run
from the lower end to the upper one. The panel opens on the way you used last, with the height at 0. Another way shows the numbers that way had.
The small round arrow beside a field brings back the number you used there last time.

**A new sketch.** Press New in the group Sketch. The tabs of the panel are the ways: On a plane (click a plane, a sketch or a flat face, and the
sketch is there), At a distance (click one, type the distance, Enter), Point, direction (click the point, then a second point, a straight edge
or a flat face), Three points (the zero point, a point on X, a point on the side of Y), By numbers, Round face. A face or a sketch that was
picked before stands in the panel already, Enter takes it. On a face the panel also asks whether what is pulled adds to the part, cuts it or
makes parts of its own. XY, XZ and YZ make a sketch at the origin with one click, as before.

## Commands
| Command | What it does |
|---|---|
| `extrude shift <mm> height <mm> ...` | the pull begins so far off its sketch, along the normal (minus: against it); the sketch stays where it is |
| `extrude height <mm> back <mm> ...` | a second height, against the normal; the height may be 0 then |
| `extrude height <mm> symmetric ...` | the height is the whole thickness, half of it to each side |
| `extrude height <mm> each_side ...` | the height is that of each side: `height 7 each_side` is `height 14 symmetric` |

The same words in `make`. `extrude height 5 back 3` is `extrude shift -3 height 8`, `extrude height 14 symmetric` is `extrude shift -7 height
14`. On a part such a height counts along the normal of the sketch, as with the word `anywhere`: a cut downwards has a height below 0.
In the form space:verb: `shift`, `back`, `symmetric = true`, `each_side = true` in `body:extrude` and `body:extrude_each`.

Settings: `view.glide_seconds` (0.3). The program itself writes `pull.way` (along, against, two, whole, each), `pull.last_along_height`,
`pull.last_against_height`, `pull.last_two_height`, `pull.last_two_back`, `pull.last_whole_height`, `pull.last_each_height`, `pull.last_shift`.
