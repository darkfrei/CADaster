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
(checked), and the parent polygon keeps out of the strip of the bend on the outer side of the line of its side (checked,
otherwise `Unsupported`; since block 14 material beyond the line BESIDE the strip is allowed, see block 14 below). Pieces and bends that touch in a point or an edge (two bends of neighbouring plate sides that both run to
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
  on the joint side of a flange; parent material beyond the line of the side that comes within 1e-6 of the strip of the
  bend (block 14; before: any parent point beyond the line); two bends of one side that share more than a point (1e-9); cut points of one
  side that are closer than 1e-6 but not equal; more than 128 pieces; a number larger than 1e9; a polygon that the
  triangulation does not cover exactly; the safety net above; `develop`: a union that is not one polygon without holes.
- `SelfOverlap`: see above, in the folded state (`folded`) or in the blank (`develop`).

## Other operations on the result
`check`, `volume` and `area` exact (planes by the loop integral, cylinders by the mitred-part formula; the arcs are exact
`EllipseArc`); `mesh` watertight (edges sampled once, arcs of one cylinder get equal counts); `step` valid, one solid
(`ELLIPSE` with two equal semi axes for the circles; judged); `placed` works; `combine` of a folded body with
itself answers `Touching` (since block 11; before: `Unsupported`, the bodies have cylinder faces); `through_hole` refuses (no `caps`:
`NoSuchFace`, or `Unsupported` when a sideways cylinder wall is near the hole); `face_at` finds the faces
with normal +z / -z (plate top and bottom, the rim of a Z flange); a wall is not seen (as for every side face);
`drill` and `bore` work through a flat piece away from its edges and bends, also tilted (a hole square to a leaning wall is
a circle, volumes by formula, judged); near an edge or a bend they refuse as before (`TooCloseToEdge`, `Unsupported`).

## Change to an existing file besides `mod` / `pub use`
`src/triangulate.rs`: `triangulate` now takes the points that lie on the straight line between their two neighbours out,
triangulates the rest with the old code (`triangulate_core`, unchanged, and used alone when there is no such point) and puts
the points back by cutting the triangle at the edge. Reason: the old code made flat triangles of such points whose sense was
decided by rounding, so the mesh of a face with a cut side (the plate with a bend shorter than its side) had a directed
edge twice. With no such point the result is as before (all 155 old tests unchanged; current total of the whole kernel suite: 210 tests, 155 of blocks 1 to 10, 20 of block 11, 22 of block 12, 13 of block 13).

## Note on the two triangulations
`src/triangulate.rs` has `triangulate` (takes points that lie in one line out and puts them back: right for FLAT faces, added with this
block 12) and `triangulate_core` (every point stays a corner: used for the chart of a ROUND face in `round_measure.rs`, because points
in one line of the chart lie on a curve in space). Using the first for a round chart gave a closed mesh with a wrong volume when blocks 11
and 12 were merged. Also: since block 11 `combine` of a folded body with itself answers `Touching` (before: `Unsupported`).

## Not done / limits
Flat faces with straight points keep those vertices (only faces are merged, not collinear edges). A bend longer than a
few thousand mm in a body that is far from the origin loses digits in the volume check (see above). Self contact is
decided with a margin of 1e-6 mm and by convex hulls of the bends (10 degree slices), so two parts closer than the
sagitta of a slice (about 0.05 mm for r = 14) are only refused if the hull test cannot prove a gap; parts of the real
cases (0.2 mm apart walls) are fine. The refused kinds above (a flange from the joint side, a reflex side) are limits,
not errors in the input.

# Block 13: `folded_clashes` (where a folded sheet runs into itself)

New files: src/folded_clash.rs (types, the pair loop, coordinates of the answer), src/folded_clash_cv.rs (convex prisms,
exact distance), tests/folded_clash.rs, tests/occ_dist.py (the black-box helper of test 3: OpenCascade `BRepExtrema_DistShapeShape`
and `BRepAlgoAPI_Common` with a half space).

```rust
pub struct SheetPart { path: Vec<usize>, bend: bool }
pub struct Clash { first, second: SheetPart, distance: f64, at: [[f64;3];2], on: [[f64;2];2], overlap: bool }
pub fn folded_clashes(base, thickness, flanges, clearance) -> Result<Vec<Clash>, Refusal>
```

## What it does
Input checks: exactly those of `folded` (`Tree::parse`, the same code). Clearance not finite: `NotFinite`; below 0: `NotPositive`
(the order of the refusals is that of `folded`: a bad number in the sheet that is `NotFinite` wins, then a negative clearance is
`NotPositive` before any outline or `Unsupported` refusal). The triangulation of a flat piece that does not cover it is `Unsupported`
as in `folded`. The building step of `folded` is not run, so its safety net (`Unsupported` for a body whose volume check fails) does
not apply: where `folded` answers `Unsupported` for that reason, `folded_clashes` may answer Ok.

Parts: every flat piece (plate = empty path) and every bend (the path of the piece it leads to, `bend: true`). Order of the pair: the
lower index in (pieces in tree order, then bends in tree order). Joined parts (a piece and the bends that start or end on it) are not compared.
A pair is compared only when the boxes of the two parts are nearer than max(clearance, 1e-6) on every axis.

Flat piece: the polygon is triangulated (the same `triangles_of` as `folded`) and every triangle is the prism of a convex polytope
(`Cv`, 6 vertices, 9 edges, 5 faces). Distance of two such polytopes, exact: separating axes (face normals, edge x edge) with a tolerance of
1e-9 decide "share volume" (`overlap` true, `distance` 0, `at` the mean of the corners of the common region: the end points of every edge
of one prism clipped to the other, so it lies in the common region); otherwise the minimum over vertex-face (the foot inside the face) and
segment-segment pairs, the exact distance of two disjoint convex polytopes (rounding only: the OpenCascade comparison below agrees to 5e-13).
A piece is the union of its triangle prisms; the answer is the nearest pair.

Bend: slices (`Cv` of the quadrilateral inner chord - tangent polygon of the outer arc, pushed along the bend), each of at most a
half angle h with `R (1/cos h - 1) <= 0.004` mm, R = radius + thickness (at most 600 slices). Every slice CONTAINS its part of the bend and
lies within 0.004 mm of it (outside: R (1/cos h - 1), inside: r (1 - cos h), the first is larger), so `distance` is never larger than the truth
and at most 0.004 mm smaller, for R up to about 1100 mm (600 slices of 180 degrees); the spec asks for 0.01 mm up to R = 100. Measured by hand
cases in the tests: 1.7e-4 (r = 2), 1.5e-3 (r = 20), 2.4e-3 (r = 100, t = 4) smaller than the exact value. `overlap` is true when two slices
share volume (more than 1e-9 deep): true for a pair that only touches within 0.004 mm, never false for parts that share volume deeper than 1e-9.

Which pairs are listed: `distance <= clearance`, and also every pair that `folded` itself would refuse (the same coarse 10 degree
slices and the same separating-axis test with its margin of 1e-6 as `check_clear`, reused through `pub(crate)`), whatever its distance. That is
what makes the consistency rule hold exactly: `folded` answers `SelfOverlap` => at least one entry at clearance 0; an empty list at
clearance 1e-6 (or 0) => `folded` does not answer `SelfOverlap`. The price: such an entry can have a `distance` above the clearance (a bend
that is closer than the coarse hull of 10 degrees but not nearer than the clearance by the exact test). In the 4000 random inputs of the
tests it never happened (all 4126 entries at clearance 0 have distance 0), but it can.
`overlap` is false and `distance` 0 for parts that only touch.

`at`: the nearest points in space. `on`: for a piece the (s, w) of its `outline` (plate: x, y), computed from the frame of the piece (the
points of a flat prism are projected along the normal, so they lie on the outline); for a bend (s, a): s in mm from the first point of the
side (the same s as `from`, `to`), a the angle turned so far in degrees, 0 at the parent, with the SIGN of the flange angle.
Entries: one per pair, sorted by distance (stable), at most 200.

## Notes on the cases of the specification
- Neighbouring full-length walls (plate 100 x 100, 90 degrees, r = t = 2): the only entry is the pair of the two BENDS, distance 0, `at`
  (100, 0, 2), but `overlap` is FALSE: bend 0 lies in x <= 100 and y <= 0, bend 1 in x >= 100 and y >= 0, so they share only the straight
  line x = 100, y = 0 (no volume). `folded` refuses because it refuses touching. The walls themselves are 2.83 apart.
- "0.2 mm short of each other" (trapezoids d = 7.8): the walls are 0.2 apart in x AND 0.2 in y (they stand in perpendicular planes), their
  nearest corners are 0.2 sqrt 2 = 0.2828 apart, which is the answer. With wall 1 cut to d = 8.0 only the 0.2 in x is left: distance 0.2 to 1e-9.

## Tests (tests/folded_clash.rs, 13; whole kernel suite now 210 tests)
The cases of block 12 test 5; hand distances (two walls leaning at 120 degrees, wall to plate, a hem rim to the plate, the bound for bends);
OpenCascade: 90 random inputs, a pair of flat pieces each, the body of the chain alone, cut with the half space of the joint plane of the
last bend, kept when the cut volume equals thickness x area of the outline (57 of 90 cases), `BRepExtrema_DistShapeShape` against `distance`:
worst difference 5e-13; consistency in both directions on the 2000 random inputs of block 12 (22 refused with SelfOverlap) and on 2000 made to
collide (1297 SelfOverlap, 703 built); bad input and junk (3000 damaged inputs); speed (owner's shape 0.05 ms, 100 pieces 1.2 ms; every pair
listed 1.7 ms and 0.46 s).

## Changes to existing files
`src/lib.rs`: `mod folded_clash; mod folded_clash_cv;` and `pub use folded_clash::{folded_clashes, Clash, SheetPart};`.
`src/folded_clear.rs`: only visibility: `pub(crate)` on `SLICE`, `struct Convex` fields `lo`, `hi`, `Convex::prism` and `separated`.

# Block 14: parent material beside a bend (tabs and slits)

New file: src/folded_tabs.rs; tests/tabs.rs (12 tests; whole kernel suite now 207 tests, all green). The API is unchanged (no new public items).

## The rule (input check in `Tree::parse`, also in the doc comment of `Flange`)
Take the side of the parent that carries a bend, s along it from its first point (the s of `from`, `to`), o the distance
beyond its line (positive on the outer side, away from the inside of the parent). A parent EDGE that reaches more than
1e-7 (`JOINT_TOL`) beyond the line must have, along ALL of its part beyond the line (o >= 0), s <= from - 1e-6 or
s >= to + 1e-6 (`MIN_CUT`); otherwise the answer is `Unsupported` (`folded`, `develop` and `folded_clashes`, the same
check). The s range of the clipped edge is tested, not its end points, so an edge that bridges over the strip of the bend
with both ends beside it is refused. The edge is clipped at o = 0, not at o = 1e-7: clipped at 1e-7, an edge that leaves
the END of the bend (a reflex corner of the side) at an angle below 0.1 rad started more than 1e-6 beside the strip and
passed (found by the random test of block 13: `folded` built, `folded_clashes` reported the touch at the corner).
Consequences:
- tabs beside the bend with slits of 1e-6 or more are allowed (the parent polygon has free cut faces there);
- a slit of 0 (or below 1e-6), a tab touching or overhanging the start of the bend, a reflex corner at an end of the bend
  (any angle; as before block 14): `Unsupported`. (Not `SelfOverlap`:
  the old test of the L notch expects `Unsupported`, and the input check is one exact 2D test.)
- material beyond the line on the far side of the strip (a slot open to one side, the wall growing from one edge of
  it, the other edge across the strip) is refused even when the folded body would be clear: a limit, not a necessity.
Why this is enough for the joined pair (piece, a bend on its side), which the self-contact test does not compare: the
bend lies in s in [from, to] (flat end faces square to the side) and o >= 0 (|a| < 180); material of the parent with o > 1e-7
lies outside [from - 1e-6, to + 1e-6] (a point of the parent beyond the line inside the strip would have a boundary edge
above it in the strip, which is refused); material with 0 < o <= 1e-7 inside the strip would need an edge within 1e-7 of
the side, which the outline check of `prism` refuses (sides closer than 1e-7). So the piece and the bend still share only
the joint rectangle, in 3D and in the flat blank (the strip is the same s range). Everything else (the child, a child wider
than its bend, children bent back near 180 degrees, the bends and flanges of the child) was already compared with the
parent by the self-contact test, tabs included (the whole parent polygon is triangulated): `SelfOverlap` as before.
Inputs without material beyond the line are unchanged (the rule only allows more than the old point test).

The experiment that preceded this (only parent POINTS beyond the line with s in [from, to] refused) was unsafe: a plate with
a slot 3 wide open to the left, wall from the lower edge of the slot (from 10 to 70 of a side 80 long, 90 degrees, r 2, t 2):
the edge of the upper arm has its end points at s = 0 and 80, the point test passed it, and `folded` returned a body that
passed `check` with the formula volume although the bend (reaching o = r + t = 4) cuts through the arm (o >= 3). Now: `Unsupported`.

## folded_clashes
The pair (piece, a bend on one of its sides) is now compared too, but only with the part of the piece beyond the line of
that side: its triangles clipped at o >= 0, slivers that reach no more than 1e-7 beyond the line left out (the triangles at
the side itself). One entry per pair, as before: two tabs of one wall beside one bend are one entry (the nearer). `folded`
never refuses such a pair (the input check), so the consistency rule is unchanged. For inputs without material beyond the
line the list is unchanged.

## develop
No change in the code: the tabs, the slits and the strip are traced by the union as before (the slit edges are free edges
of the parent, the strip starts at from / to). Example of the task, k = 0.5: 12 corners, slits 4 wide and 14 deep (the
strip is pi/2 (10 + 2) = 18.85 wide, the tabs 14), area = plate + strip + wall with tabs + strip + rim, to 1e-6.

## Numbers checked (tests/tabs.rs)
Example (plate 800 x 400, t 4, wall 222 with tabs 14 over x in [0, 46] and [704, 800], rim -90 r 10 from 4 to 654 of side 4):
volume 2237679.424344925 = formula = 2229727.424 + (46 + 96) x 14 x 4 (the hand numbers of the task are right); judged
valid, one solid. `folded_clashes`: clearance 3 nothing, clearance 5 one entry (wall, bend of the rim) at distance 4.0 to
1e-9 (the slit; the slit edge of a tab against the flat end face of the bend), clearance 11 also (wall, rim) at sqrt(116)
= 10.770 (4 along the side, 10 = r out of the wall: the RIM is not 4 from the tab, only its bend). Also: one tab; slits 0.5,
4, 30, 2e-6 (Ok) and 5e-7, 0 (Unsupported); children -60, 60, 90, -150, 150, -170, 170; a tab on the plate (notched base,
wall from 2 to 38: slits 2; clash distance 2.0; blank 12 corners); an L notch with slit 1 (Ok; slit 0 Unsupported as before);
a wide rim over a tab bent 20 degrees toward the tab (`SelfOverlap`, clash entry (wall, rim) with overlap) and bent -90
(Ok); the refusals (slit 0 at either end, an overhanging hook, a bridge 3 and 40 beyond the line); 600 random walls with
tabs, random slits (also 0 and 1e-7 .. 1e-5), random child angles and wider children: every Ok body checked, formula
volume, `folded_clashes` at 0 empty, 100 meshes closed and not meeting themselves; every `SelfOverlap` has a clash entry;
every slit below 1e-6 refused; blank areas by formula.

## Weak spots
- The rule refuses legitimate shapes with parent material far across the strip (a tongue in a slot).
- Material within 1e-7 beyond the line relies on the 1e-7 outline check of `prism`; an edge from a reflex corner of the
  side that runs back over the side at an angle below about 1e-9 rad is not covered exactly (overlap of at most 1e-7 mm).
- The slit must be at least 1e-6 mm; the self-contact margin of 1e-6 is not applied to it in 3D (the bend and the tab
  are separated by the input check, not by the convex test).
