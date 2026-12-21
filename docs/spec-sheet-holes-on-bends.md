# Holes and cut-outs of a sheet part that cross a bend

STATE: the owner's decision of 2026-12-21, written down by the coordinator. NOT built: sheet
outlines have no holes at all yet.

## The decision
- Any hole made in the FLAT pattern stays EXACT in the flat pattern: it is stored as what it
  is there (a circle of this diameter at this place of the flat sheet), never as the result of
  folding and unfolding geometry.
- In the folded MODEL the same hole is shown by splines where it lies on a bend (its edge is
  not a circle and not an ellipse there, and its wall is not a cylinder).
- When the kernel can do it, BOTH are exact: the cylindrical face of a bend is recomputed
  into the plane and back without error.

## What follows for the build
- A sheet part keeps its cut-outs in the list of its changes with the state they were made in
  (flat). Folding is a mapping applied to that record every time; unfolding shows the record.
  Fold -> unfold -> fold never passes through approximated geometry, so nothing degrades.
- Exact in the model without waiting for general splines: an edge kind "wrapped curve" = a
  curve of the flat sheet (line, circle, ellipse) carried by the bend's own mapping (the
  neutral layer of a bend is rolled without stretch; the layers inside and outside are scaled
  across the bend by the K rule). The kernel can evaluate, measure and mesh such an edge
  exactly from the record. The wall of the hole is the ruled face between the wrapped curves
  of the inner and the outer side.
- STEP has no entity for a wrapped curve: on export it is written as a spline within a stated
  tolerance, and the part file keeps the exact record beside it (see spec-part-file.md).
- Until the kernel has the wrapped edge: the model shows the hole by a sampled curve marked
  as approximate; measuring across such an edge says so; the flat pattern is exact.
- A warning (not a refusal) when a hole is nearer to a bend line than a set distance
  (a setting of the sheet add-on; the default is the owner's or the team's to give).
- Open: the opposite case (a hole drilled in the FOLDED part through a bend: exact cylinder in
  the model, distorted outline in the flat) is not decided.
