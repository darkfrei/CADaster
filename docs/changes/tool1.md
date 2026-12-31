# tool1: circles of one size, fillet and chamfer by a face, Add of Extrude

## Changes
- Added: Circle with a size typed before the center (number, Enter) sets one circle at every click until Esc or another tool.
- Added: in the panels Fillet and Chamfer a click on a face, away from every edge, takes all edges of that face.
- **BREAKING:** in Extrude a click on Add on a free sketch now adds to the part (up to now it made a new part). Add is dark while New part is ticked.

## Guide
Many circles of one size
  Circle, type the diameter (the radius, with sketch.circle_typed = radius), Enter. From then on every click sets a circle
  of that size with its center at the click; crossings, ends and centers are caught as ever. The size hangs on the mouse.
  Another number and Enter: another size. Esc (or another tool) ends it. A size typed AFTER the center was clicked makes
  that one circle only, as before; so do two circles about one center.

Fillet and Chamfer by a face
  With the panel open, a click on a face, away from every edge, takes all its edges: the outline and the rims of what
  stands on it or is sunk into it. A second face adds its edges, a click on a face whose edges are all in lets them go.
  Smooth edges are left out and counted in the line at the bottom. When the edges cannot be made together (sharp corners
  that go inwards), Enter says which edge and why: take those out with the cross beside their names.

Add and New part
  In Extrude, Add is lit only when the pull joins a part. When a pull makes a part of its own, the box New part is ticked
  and Add is dark. One click on Add joins the pull to the active part (or the selected ones).

## Commands
None new. A face is written as its edges: `fillet radius r chain on edge a edge b ...`; circles as `circle at x y radius r`.
