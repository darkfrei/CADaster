# cadaster-kernel passport (blocks 1, 2, 3)

Takes: `prism(outer, holes, height)` from `Outline` (Path or Circle) in mm, z up;
`through_hole(center, radius)`; `boss(face, outline, h)`, `pocket(face, outline, d)`
on a flat face with normal +z or -z; `face_at(p)`; `chord` for `mesh`; a name for `step`.
Gives: `Body` (flat vertices/edges/faces, u32 ids), exact `volume`/`area`, `check`,
`Mesh`, STEP text (AP214, one solid). boss/pocket return the cap/floor face.
Refuses (typed `Refusal`, body untouched): NotFinite, NotPositive, TooFewPoints,
ZeroLengthSide, SelfCrossing, HoleOutside, HolesTouch, NoSuchFace, NotInsideFace,
TooCloseToEdge, Unsupported, TooDeep; `check` adds BrokenModel. Touch tolerance 1e-7.

Choices (block 1):
- Planes `outward: true`, normal out of the body; a hole wall is a cylinder with
  `outward: false`. Loops: material on the left, outer ccw, inner cw.
- Cylinder face: `outer` = upper circle loop, `inner[0]` = lower. Circle edge: one
  seam vertex at +x, forward = ccw about +z. Paths are normalised.
- Ids only grow; `caps` names the (top, bottom) pairs of through_hole.
- Mesh: circles inscribed, n = ceil(pi / acos(1 - chord/r)) >= 8.

Choices (block 2):
- `face_at` sees only +-z planes (side wall: None); a point on a loop is inside.
- The base outline becomes an inner loop of `face`; bottom faces grow down.
  New faces: walls (or one cylinder), then cap/floor. Pocket walls face into the pocket.
- TooDeep: nearest flat face ahead whose OUTER loop overlaps the outline; depth must
  be < distance - 1e-7. Under-estimate: a pocket in a boss cap stops at the plate top.
- through_hole stays valid: boss/pocket loops make it refuse over them.

Not covered (until block 4): arcs, other bodies than these (cylinder rings need equal sampling).

## Block 3: cones (revolve, tapered, round chamfer)

Added (public API only grows): `revolve(profile)`, `tapered(outline, height, draft_deg)`,
`Body::{boss_tapered, pocket_tapered, round_chamfer}`, `Refusal::TooSteep`,
`Surface::Cone { origin, axis, radius, half_angle }` (radius at `origin` on the unit axis,
grows along +axis, normal points away from the axis; `Face::outward` as for the cylinder),
`Edge::Hyperbola { from, to, center, axis, refdir, a, b }` (plane normal `axis`, real axis
`refdir`; point = center + a cosh t refdir + b sinh t (axis x refdir); t grows from `from`
to `to`). STEP: `CONICAL_SURFACE` and `HYPERBOLA` (the judge accepts it, so the rational
B-spline fallback was not needed).

Measure: a face's vector area is half the closed integral of p x dp over its loops (closed
form for line, circle, hyperbola). Cone volume = apex . vector area / 3, cone area = axis
component of the vector area / sin(half angle); planes use the same loop integral, so
planes with hyperbola edges are exact. Mesh: hyperbolas are sampled once and shared by wall
and cone; a cone face is a fan (tip), a strip between two loops that wind once around the
axis, or a planar triangulation seen along the axis; cone tips are mesh points only (no
model vertex, a one-circle cone face is closed like a sphere).

Refused: revolve: NotFinite, TooFewPoints, NotPositive (r < 0), ZeroLengthSide, SelfCrossing
(also: a point on the axis unless it is an end of the one on-axis side), Unsupported for
neighbouring sides on one line (chosen: refuse, not merge). tapered / boss_tapered /
pocket_tapered: |draft| >= 89 NotPositive; TooSteep (circle radius <= 1e-7, a path side that
flips or gets shorter than 1e-7, a moved outline that crosses itself); a boss with negative
draft: Unsupported unless the face is the extreme face of the body in the growth direction
(no vertex beyond it); a pocket with negative draft: Unsupported unless no cone or leaning
plane exists in the body and the wide end lies inside the face region; TooDeep as for
pocket, tested with the wider outline. A draft that moves the far end by under 1e-9 counts
as draft 0 (result identical to prism / boss / pocket). Tapered bodies register no
`caps`, so `through_hole` on them gives NoSuchFace.
round_chamfer: NoSuchFace, NotFinite, NotPositive (diameter <= 0, angle outside (0,90)),
Unsupported (face not flat Z, outer loop neither a circle on a cylinder nor a chain of
horizontal lines over vertical 4-edge wall planes, a corner with other edges, centre on the
line of a wall, a chamfered face again, or any other vertex / circle edge inside the removed
zone of the polygon column), NotInsideFace / TooCloseToEdge (circle versus loops, inner
loops must lie inside the circle), TooDeep (cone reaches the lower end of a vertical corner
edge or of the cylinder). The edges of the old outer loop are turned in place into
hyperbolas (or the circle is moved down the cylinder), corner vertices move down; ids only
grow. The new cone has half angle 90 deg - angle and the circle edge on the face.

Judge (solids / faces / valid / volume / area), files in /tmp/b3:
- head:   1 9 True 9644.978865928 2775.446754656   (kernel 9644.978923218610)
- nut:    1 11 True 8179.130892236 3767.241267896  (kernel 8179.131026134)
- bolt:   1 12 True 28427.383207371 6487.220964753 (kernel 28427.383301787)
- washer: 1 5 True 2129.476220358 1934.943635052   (kernel identical)
- tapered_square: 1 6 True 13952.135486850 4345.481322063 (kernel identical)
The kernel's head volume matches an independent integral to 1e-15; the judge differs by
6e-9 relative on hyperbola faces (its own numeric integration).

Bench (ms): round_chamfer_hex 0.0045, revolve_40 0.0301, boss_tapered_into_400 0.0140
(boss_into_400 0.0140).

Choices between readings: refusal precedence in round_chamfer is circle checks, then
structure (Unsupported), then TooDeep, then the zone test; the zone test looks only at
vertices and circle centres inside the polygon column (over-careful, may refuse bodies that
would be fine); `face_at` still sees only flat Z faces (cones are never found).

## Block 4: outlines with arcs

Added (API only grows): `Outline::Bent { start, sides }`, `Side::{Line(p), Arc { to, center, ccw }}`
(`ccw` seen from +z, shorter than a full turn), `Refusal::{NotClosed, BadArc}`,
`Edge::Arc { from, to, center, axis, radius }` (runs counter-clockwise about the unit `axis`,
+z or -z for outlines, from `from` to `to`). Walls: a plane per line, a part of a cylinder per
arc (a face with ONE loop of four edges: bottom arc, vertical line, top arc reversed, vertical
line). `outward` is true for an arc that is convex seen from the body, false for a concave
one (and reversed for holes). Every joint gets its vertical edge, tangent joints too. STEP:
`CIRCLE` placed at the centre with the start vertex as reference direction, trimmed by the
two vertices (`EDGE_CURVE`); partial `CYLINDRICAL_SURFACE` faces. Works in `prism` (outer
and holes, mixed with Path/Circle), `boss`, `pocket`, `through_hole`, `face_at`, `check`,
`volume`, `area`, `mesh` (arc edges sampled once, shared by wall and cap, in `Mesh::edges`).

Measure: arc edge integral of (p - p0) x dp = (C - p0) x (q1 - q0) + r^2 sweep axis; a cylinder
part has volume sign * L r (r sweep + c . int u) / 3 and area r sweep L. Mesh: arc steps
ceil(sweep / (2 acos(1 - chord/r))), at least 2 pieces; cylinder parts are strips whose
triangles are turned to face the wanted normal.

Refused: NotFinite; TooFewPoints (under 2 sides, or 2 lines); ZeroLengthSide (line end equals
its start within 1e-9); BadArc (end distances from centre differ by over 1e-7, radius <= 1e-9,
start and end within 1e-9; chosen: BadArc wins over ZeroLengthSide for an arc); NotClosed
(last end not within 1e-9 of `start`; as the task corrected the spec); checks run in side
order, then NotClosed, then crossings. SelfCrossing: every non-neighbouring pair of sides is
tested exactly (line/arc/arc distance by endpoints, feet of the centre and the line of
centres, plus real intersections), gap <= 1e-7 refuses; neighbours are tested for a second
common point computed directly (line: t = -2 u.(E - c); circles: reflection of E in the line
of centres), so a tangent joint is no trouble. Also SelfCrossing: a cusp (a side that turns
straight back, tangents opposite), two arcs of one circle next to each other that go back or
wrap round (so a disc from two half arcs is refused: use `Outline::Circle`), area <= 1e-14.
Holes: HoleOutside / HolesTouch via the same exact gap and a ray-crossing containment test
(arcs cut into pieces monotone in y). `tapered`, `boss_tapered`, `pocket_tapered` with a
Bent outline and a draft that moves the far end: Unsupported (draft 0 works, it is the plain
function). `round_chamfer` case 1 on walls with cylinder parts: Unsupported (already so, the
walls must be vertical planes with 4-edge faces). `revolve` takes points only.

Tests (cargo test --release): 72 pass, 0 fail (58 old + 14 in tests/arcs.rs: slot plate,
rounded rectangle, L / Z / U sheets, both windings, boss/pocket with slots, through_hole in
the sheet, refusals, 100 random rounded/slot holes, 200 turned outlines for tangent joints,
mesh closed and within 1 % at chord 0.05).

Judge (solids / faces / valid / volume / area), files in /tmp/b4:
- slot_plate:    1 10 True 10948.672587713 5705.132741229 (kernel identical)
- rounded_rect:  1 10 True 11785.398163397 3671.238898038 (kernel identical)
- l_sheet:       1 10 True 4671.238898038 5058.088453960 (kernel identical)
- z_sheet:       1 14 True 10370.575041173 7628.539695762 (kernel identical)
- u_sheet:       1 14 True 13520.575041173 9854.539695762 (kernel identical)
(also valid: reversed_l, rounded_plate, slot_boss, l_hole)

Bench (ms): prism_l_sheet 0.0018, pocket_slot_into_400 0.0281 (pocket_into_400 0.0083 in the
same run; the slot is about 3 times the circle, still local: boxes of loops far from the
outline are skipped, the outline's pieces are built once).

Choices between readings:
- The spec says the L sheet is "4 lines + 2 arcs, 8 faces". A sheet with its two end faces is
  6 lines + 2 arcs = 8 walls + 2 caps = 10 faces (volume and area formulas as specified);
  that is what the tests and the judge file use. 14 faces for Z and U (10 / 8 lines + 4 arcs).
- `outline_loop_gap` for a Bent outline returns a true distance only up to 1e-7: pieces whose
  boxes are further apart are skipped (callers only compare with TOL).
- Bent holes inside a Path outer and vice versa work through the generic piece-wise gap.
- Mesh of a cylinder part assumes both arcs of a wall are sampled equally (same radius and
  sweep, so true unless the ends are off the circle by about 1e-7).
- `face_at` and loop tests treat a hyperbola as its chord, as before.
