# Sketches in the tree

Owner's decision of 2026-12-22 (after opening `rebuilt-button-100.txt`: the outline could
not be hidden, because it was no row of the tree). Not built yet. Replaces the rule of
0.0.25 "the sketches a part was made of are kept inside the part and are no rows".

## Decided

1. A sketch IS its plane. There are no separate plane rows ("Plane XY" goes away).
2. The RIBBON always offers the three base sketches at the origin: XY, XZ, YZ (corrected by
   the owner: in the ribbon, not as standing rows of the tree; a row appears when one is made).
   Every other way to give a plane makes a sketch too, and that plane IS the sketch:
   through an axis (two variants, square to each other), on a face, by a point and a
   direction, by three points.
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

## Ways to make a sketch: have / to build

| way | today |
|---|---|
| XY, XZ, YZ at the origin | Sketch > New (a list); to become three buttons |
| on the selected flat face | have |
| through the axis of a cylinder | have, one variant; the second, square to it, to build |
| point and direction (the normal) | command form exists (`sketch add origin ... normal ...`); no button |
| three points | to build |
