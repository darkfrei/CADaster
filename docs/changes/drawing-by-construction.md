# drawing by construction

## Changes
- A tool of the sketch pressed with one flat face selected and no sketch open begins the sketch on that face (as "Sketch on it") and draws in it.
- New setting `sketch.look_at_new` on|off (starting value on, as before): does a new sketch turn the view.
- Ctrl+Shift while a tool asks for a point: the middle of a straight edge or line, the center of a round one, the middle of a flat face.
- Points of the drawing commands may be written by a thing (`middle of edge 7`); the log keeps numbers.
- Parallel, Square and At angle take a straight edge of a body; a parallel to an edge is dragged in whole millimetres or typed.
- Offset takes the outline of the face the sketch lies on (tab Face outline, command `offset ... of face`).
- Polygon: a button in both ribbon sets, three ways of its size (flats, corners, side), drag from the center, `ngon ... corners|side`.

## Guide
See out/GUIDE-section.txt.

## Commands
- `middle of edge <n> ["<row>"]`, `center of edge <n> ["<row>"]`, `middle of line <n>`, `center of line <n>` (an arc), `center of circle <n>`, `middle of face <n> ["<row>"]`: where a point stands in `line rect circle ngon poly chain aux mark spline`. Without a row: the active part (edge, face), the open sketch (line, circle).
- `offset distance <mm> of face [face <n>] [side in|out] [corners round|sharp]`: the outer outline of the face the open sketch lies on; inwards when no side is given.
- `ngon [at <x> <y>] [sides <n>] across <mm> | corners <mm> | side <mm> [turn <deg>]`: across the flats, the diameter of the circle through the corners, or the length of a side.
- Setting `sketch.look_at_new on|off`.
