# Sketches in the tree

Owner's decision of 2026-12-22 (after opening `rebuilt-button-100.txt`: the outline could
not be hidden, because it was no row of the tree). BUILT in 0.0.52, except the ways to make a
sketch marked "to build" below.

His words, the same day (translated): "Call this an OBJECT: assembly, part and sketch. They are
independent objects! A part does not know about the sketches that made it, except as its
construction history. I can move or delete any of them independently. Nothing is hidden until I
press hide. But: any sketch can be moved into a part or an assembly; a folder of sketches appears
in them; the whole folder can be hidden, or each sketch separately. This is the basis of
non-parametric modeling."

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

## How it is built (0.0.52)

- One flow. A sketch is a row (`Doc::free`), made by `sketch ...` or by drawing with no sketch
  open (then on XY, at the root). There are two pointers in `project.rs`: `open` (the sketch that
  is drawn in) and `part` (the ACTIVE part, never a sketch).
- A pull (`Project::pull`, `make`) copies the sketch into the part as the next step of its history
  (`Doc::snapshot`, `Doc::take_step`). After that nothing connects the two. Replaying the log in
  order gives the same copies.
- Which part: 1. the part of the face the sketch was made on (`Doc::face`); 2. else the active part
  while it is empty; 3. else a new part, for a straight extrude one for every separate outline.
- Moving a sketch into a part or an assembly keeps its place in space; from then on it has the
  coordinates of that row. The folder "Sketches" is no row of its own: it is listed while a sketch
  lies there, and its eye is a flag of the part or assembly (`Node::folder`, `eye sketches on|off`).
- Deleting a part or an assembly deletes what lies in it, also the sketches in its folder. Hiding
  it hides them too. Copying a part does not copy them.
- Projects from before 0.0.52 do not open (the owner: old projects do not matter).

## Settled by the owner's words (were open)

1. After a body was made the sketch stays shown: nothing is hidden until he presses hide. This is
   taken for all objects: `cut`, `fuse`, `common` and `sheet.box` hide nothing either.
2. A later change of the sketch does not touch the part.

## Ways to make a sketch: have / to build

| way | today |
|---|---|
| XY, XZ, YZ at the origin | have: three buttons, `sketch xy|xz|yz` |
| on the selected flat face | have |
| through the axis of a cylinder | have, one variant; the second, square to it, to build |
| point and direction (the normal) | have as a command (`sketch origin ... normal ...`); no button |
| three points | to build |
