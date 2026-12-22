# Sketches in the tree

Owner's decision of 2026-12-22 (after opening `rebuilt-button-100.txt`: the outline could
not be hidden, because it was no row of the tree). Not built yet. Replaces the rule of
0.0.25 "the sketches a part was made of are kept inside the part and are no rows".

## Decided

1. A sketch IS its plane. There are no separate plane rows ("Plane XY" goes away).
2. The root always holds three base sketches at the origin: XY, XZ, YZ.
3. A sketch is a row of the tree and stays one after a body was made from it. It has the
   eye like every row, can be moved into a part or an assembly, and can be deleted.
4. The part made from a sketch does not change when the sketch is moved or deleted.

## What this means in the program

- Today there are two flows. (a) Drawing into an empty part: the sketch lives inside the
  part, is no row, and is hidden only by the command `eye sketch <n> off`. (b) `newsketch`:
  a row `[S]` in the root; a pull makes a new part; deleting the row keeps the part. The
  decision makes (b) the only flow; (a) goes away.
- A part must hold its finished geometry and its elements, not a private copy of the
  sketch that is replayed. This is the same mechanism as "a project holds finished models"
  and "clearing the history keeps the geometry" (`spec-part-elements.md`,
  `spec-standard-parts-executions.md`): build once for all three.
- Drawing commands with no sketch open draw into the base sketch XY.
- Old projects and the examples (drawn into `Part.1`) must still open: their inner
  sketches become rows inside their part.

## Open (proposal first)

1. After a body was made: the sketch stays shown until the user hides it / it is hidden
   by itself. A setting either way.
2. A later change of the sketch: does not touch the part (the part is changed through its
   elements) / the part follows while the sketch exists.
3. The three base sketches: always there, also when empty / appear when first drawn into.
