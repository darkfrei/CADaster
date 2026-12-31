## Changes
- Sketch: tool Fillet rounds corners of two straight lines, radius typed once, several corners in a row.
- Menu lines of the sketch tools (set direct) that name a way choose it: Rectangle, Circle, Line/Arc, Arc > Three points.
- Mirror: a half outline whose line numbers do not go up along the chain (after a rounded corner) now closes with its image.

## Guide
See out/GUIDE-section.txt of the work (rounding a corner of a sketch).

## Commands
| `roundcorner line <a> <b> radius <mm>` | the corner where two straight lines of the open sketch meet is rounded: both lines end where the circle touches them, the true arc between gets a new number; a set size of a line takes its new length. Refused: a radius that leaves nothing of the shorter side, lines that do not meet, an arc or curve, a third line in the corner |

Form space:verb: `sketch:round_corner { lines = {0, 1}, radius = 2 }`.
