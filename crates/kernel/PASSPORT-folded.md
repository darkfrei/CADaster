# cadaster-kernel passport, block 12: `folded` and `develop` (a sheet with flanges bent on chosen sides)

New files: src/folded.rs (public types, checks of the input, placement in space), src/folded_build.rs (boundary
model), src/folded_clear.rs (self contact), src/folded_flat.rs (flat blank), tests/folded.rs.

```rust
pub struct Flange { side, from, to, angle, radius, outline, flanges }   // as in the specification
pub struct Blank { outline, bends }
pub fn folded(base, thickness, flanges) -> Result<Body, Refusal>
pub fn develop(base, thickness, flanges, k) -> Result<Blank, Refusal>
```

## Geometry (as the specification; every number was checked against a hand computation in the tests)
Frame of a piece: origin O, unit vectors X, Y (the local s, w or x, y) and N (the upper normal); the point of local
(u, v) at height h above the lower face is `O + u X + v Y + h N`. Plate: identity. For a flange on side j of its parent
(first point A, unit direction e of the side as given, o = in-plane unit vector away from the inside, n = N of the
parent, a = the signed angle, t = thickness, r = radius):
`wdir = o cos a + n sin a`, `N_child = n cos a - o sin a`, child X = e, child Y = wdir,
child origin = `A + (t + r)(n - N_child)` for a > 0 and `A + r (N_child - n)` for a < 0.
The bend: axis through `A + (t + r) n` (a > 0) or `A - r n` (a < 0), direction e; the point at (s, theta, rho) is
`axis + s e + rho (u0 cos theta + o sin theta)` with `u0 = -n` (a > 0) or `+n` (a < 0), theta from 0 to |a|, rho from r
(the inside) to r + t. Angles of exactly +-90 use exact sine / cosine.

## What is built
One piece = a prism of its polygon: upper face, lower face, one cut face per side stretch. A side is cut at the ends of
the bends that grow from it; the stretch under a bend has no face; the whole joint side of a flange has none. One bend =
two cylinder parts (`outward` false for the inside, true for the outside, each a loop of two `EllipseArc` circles and two
lines, so the existing exact measure of a "mitred cylinder part" applies unchanged) and two flat end faces (annular
sector, two lines and two `EllipseArc`, the circles are ellipses with equal axes; the judge reads them). Vertices come
from one pool (snap 1e-8) and edges from one table, so every edge has exactly two faces. Then flat faces in one plane
(same normal to 1e-9, offset to 1e-8) that share an edge are MERGED into one face (the end of the plate, the end of the
bend and the end of the wall are one face when they are flush; a wall flush with a plate side, collinear sides). The
merge chains the remaining edges into loops; if it cannot do it cleanly (a vertex used twice) that group is left as it
was (valid, only more faces). Edges that disappear are removed, `check` sees a clean model. Cylinder faces are never
merged (no two bends can share one: they would touch).
`caps` is empty, so `through_hole` answers as it does for the tray (`Unsupported`).

Safety net (as in the tray): after the build `check()` must be Ok and `|volume - formula| <= 1e-8` relative, else the
answer is `Unsupported`, never a wrong body. Formula: `t (area base + sum area outlines) + sum |a| (r + t/2) t (to - from)`.
(Far from the origin - about 1e8 mm - the divergence-theorem volume loses digits; that case is then refused.)

## Self contact (`SelfOverlap`)
Every part is cut into convex pieces that CONTAIN it: a flat piece into triangle prisms (the polygon is triangulated
and the triangles must cover it exactly, else `Unsupported`), a bend into slices of at most 10 degrees whose outer side is
the tangent polygon of the arc. Two convex pieces of two parts are clear when a separating axis (face normals, edge x
edge, all of both pieces) keeps them 1e-6 mm apart, else the answer is `SelfOverlap`. Over-estimate only: parts that are
really clear but nearer than that, or whose slices overlap, may be refused (a bend of 179.9 degrees next to something at
a distance of a few micrometres); a wrong "clear" is not possible (a separating axis is a proof). Not compared: a piece
and the bends that start or end on it. They share only the joint rectangle, because the bend lies on one side of the
plane of the joint (|a| < 180) and the piece on the other: the polygon of the child has w > 0 except its joint side
(checked), and the parent polygon must lie on one side of the line of the side that carries a bend (checked, otherwise
`Unsupported`). Pieces and bends that touch in a point or an edge (two bends of neighbouring plate sides that both run to
the corner, two bends of one side that meet in a point) are `SelfOverlap`; neighbouring walls 0.2 mm apart are Ok.
Independent check in the tests: the mesh of every accepted body (fine chord) is searched for two triangles without
a common vertex that meet (thousands of random bodies, dense random bodies, three levels): none.

## develop
Layout: the plate stays; for each bend a rectangle `(to - from) x |a| (r + k t)` outward from its side (the side of the
layout polygon, outward by its own orientation), the child polygon placed behind it (its w = 0 on the far edge of the
strip). Flat self contact is tested exactly as above (2D, 1e-6, joined pieces exempt). The outline is the union: the
boundary edges of all pieces (the parent sides split at the bend ends) with the shared ones cancelled, chained into ONE
counter-clockwise loop (a hole, two pieces or a pinched vertex is `Unsupported`), points on a straight line dropped.
`Blank.bends`: from, to = the middle line of the strip (half of its width), angle = the angle of the flange in DEGREES as
given, with its sign. `develop` does not build or test the folded state; `folded` does not test the flat state.

## Refusals (order: NotFinite, NotPositive, outline refusals, Unsupported, SelfOverlap)
- `NotFinite`: any non-finite number (thickness, k, every point, from, to, angle, radius).
- `NotPositive`: thickness <= 0, radius <= 0, to <= from, k <= 0 or k > 1 (`develop`).
- `TooFewPoints`, `ZeroLengthSide`, `SelfCrossing`: the checks of `prism` on the base and on every outline (the base and the
  outlines are taken as `Outline::Path`; collinear points are fine, an area of 0 is `SelfCrossing`).
- `Unsupported`: side out of range; from < 0 or to > length of the side (1e-9 slack); |angle| = 0 or >= 180; the angle so
  small that |a| r < 1e-4 mm; thickness < 1e-5; to - from < 1e-6; an outline that does not have exactly the side (from, 0)-(to, 0)
  (1e-7) or has another point with w <= 1e-7 (this includes an outline wider than the bend AT w = 0: the whole side at
  w = 0 must be the bend, so the "free cut face at w = 0 beyond the bend" of the introduction does not occur); a flange
  on the joint side of a flange; a flange on a side whose line does not carry the whole parent polygon on one side
  (a reflex side of a non-convex plate); two bends of one side that share more than a point (1e-9); cut points of one
  side that are closer than 1e-6 but not equal; more than 128 pieces; a number larger than 1e9; a polygon that the
  triangulation does not cover exactly; the safety net above; `develop`: a union that is not one polygon without holes.
- `SelfOverlap`: see above, in the folded state (`folded`) or in the blank (`develop`).

## Other operations on the result
`check`, `volume` and `area` exact (planes by the loop integral, cylinders by the mitred-part formula; the arcs are exact
`EllipseArc`); `mesh` watertight (edges sampled once, arcs of one cylinder get equal counts); `step` valid, one solid
(`ELLIPSE` with two equal semi axes for the circles; judged); `placed` works; `combine` refuses with `Unsupported`
(the bodies have cylinder faces, as before); `through_hole` refuses (`Unsupported`, no `caps`); `face_at` finds the faces
with normal +z / -z (plate top and bottom, the rim of a Z flange); a wall is not seen (as for every side face);
`drill` and `bore` work through a flat piece away from its edges and bends, also tilted (a hole square to a leaning wall is
a circle, volumes by formula, judged); near an edge or a bend they refuse as before (`TooCloseToEdge`, `Unsupported`).

## Change to an existing file besides `mod` / `pub use`
`src/triangulate.rs`: `triangulate` now takes the points that lie on the straight line between their two neighbours out,
triangulates the rest with the old code (`triangulate_core`, unchanged, and used alone when there is no such point) and puts
the points back by cutting the triangle at the edge. Reason: the old code made flat triangles of such points whose sense was
decided by rounding, so the mesh of a face with a cut side (the plate with a bend shorter than its side) had a directed
edge twice. With no such point the result is as before (all 155 old tests unchanged).

## Not done / limits
Flat faces with straight points keep those vertices (only faces are merged, not collinear edges). A bend longer than a
few thousand mm in a body that is far from the origin loses digits in the volume check (see above). Self contact is
decided with a margin of 1e-6 mm and by convex hulls of the bends (10 degree slices), so two parts closer than the
sagitta of a slice (about 0.05 mm for r = 14) are only refused if the hull test cannot prove a gap; parts of the real
cases (0.2 mm apart walls) are fine. The refused kinds above (a flange from the joint side, a reflex side) are limits,
not errors in the input.
