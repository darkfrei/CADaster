# cadaster-kernel passport (blocks 1 to 7)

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
walls must be vertical planes with 4-edge faces). `revolve` takes points only (`revolve_outline` takes arcs, last section).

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

## Block 5: screw shapes (twisted extrusion, helical sweep)

Public items added: `twisted(outer, holes, height, twist_deg)`, `helix(profile, pitch, turns)`,
`Refusal::SelfOverlap`, `Edge::Helix { from, to, angle, rise }` (the point of `from` turns by
`angle` and rises by `rise`, evenly, parameter s in [0, 1]; a start on the axis gives a vertical
line), `Surface::Screw { gen, angle, rise }` with `Generator::{Line, Arc}` (`S(u, s) =
rot(angle s) g(u) + (0, 0, rise s)`, normal S_u x S_s, `outward` always true), and
`Body::spline_error()`. Nothing existing changed meaning (72 old tests unchanged).

Construction. `twisted`: the vertical edges of the prism become helices, every line side a
`Screw` face with a line generator, every arc side one with an arc generator, an off-axis
`Circle` one face with a seam helix. A `Circle` centred on the axis stays a plain cylinder wall
(same as `prism`, twist or not). `Bent` outlines work (lines, arcs, holes). A corner on the axis
gets a helix of radius 0. `helix`: profile reversed to clockwise in (r, z) so the normals point
out; one `Screw` face per side (a side of constant r is a cylinder in STEP, constant z a right
helicoid, else oblique), start cap in the plane y = 0, end cap in the plane through the axis at
the end angle; the body turns counter-clockwise, `pitch < 0` goes DOWN (rise = pitch turns), so
the left-hand ridge has its centroid z below zero; handedness is the sign of the pitch.

Measure. Volume by the divergence theorem: for a screw face the flux of p through it is
`int_0^1 [h (c x d) - dz a |c|^2 + a (gz + h/2) (c . d)] du` (c plan point of the generator, d
its derivative, a angle, h rise); the planes add the rest. It is integrated with 8-point
Gauss-Legendre panels (30 degrees each), exact to rounding, and agrees with area x height
(twisted) and area x 2 pi x centroid r x turns (helix) to 1e-12 in the tests. Area: the area
element |S_u x S_s| does not depend on s, so area = int_0^1 sqrt((dy h - dz a cx)^2 + (dz a cy +
dx h)^2 + a^2 (c.d)^2) du, same panels; checked against an independent midpoint rule to 1e-9
(twisted square, off-axis circle). `check` works on the helix edges as before (euler 2).

Mesh. Every helix of the body gets the same number of samples (set by the largest radius and
the chord, never coarser than 15 degrees); a screw face is a grid between its four boundary
polylines with interior points computed on the surface, so faces share their samples (closed
and consistently oriented in all tests). A quad of a twisted ruled face is cut by a diagonal and
is off the surface by about d w / 4 (d turn between rows, w width), so the line and arc rims of
a screw face are cut into pieces of w <= 4 chord / d; those cuts are samples of the rim edges, so
the flat caps get them too. Mesh volume of the twisted square: 11993.6 at chord 0.02 (0.05 %).

STEP. Helix edges are B_SPLINE_CURVE_WITH_KNOTS of degree 5, a chain of Bezier pieces (knots of
multiplicity 5, so C0 as a B-spline though the pieces match value, slope and curvature). The
pieces are the quintic Hermite fit of (cos, sin) of the turning angle; per piece of angle phi
the error is at most phi^6 / 46080 per unit radius, and the number of pieces is chosen for 1e-8
at the largest radius of the body (about 35 per turn at r = 22). A screw surface with a line
generator is B_SPLINE_SURFACE_WITH_KNOTS of degrees (1, 5): its two rows of control points are
the control points of the helices of its two corners, so the surface is ruled exactly between
the very curves written for the edges (the control points are shared CARTESIAN_POINTs: edge and
surface boundary are identical, not just close). An arc generator gives a rational quadratic
(exact arc, pieces of at most a quarter turn) times the same quintic chain; the bottom and top
edges stay exact CIRCLE entities, which are exactly the s = 0 and s = 1 boundary curves. A side
round the axis (arc about the axis, or a vertical line) is written as CYLINDRICAL_SURFACE.
Error measured two ways: `Body::spline_error()` samples every piece of the rotation polynomial
(64 places) against cos/sin and multiplies with the largest radius (the surface is linear in the
rotation, so this bounds curves and surfaces): 8.7e-9 (square), 1.2e-9 (gear), 9.7e-9 (ridge,
spring 1.0e-8); and independently with OpenCascade's own reading of the written file (evaluate
the B-spline face at 201 x 201 points and test the exact screw equation): 9.2e-9 for the off-axis
circle, equal to `spline_error()`. The limit 1e-6 is met with a factor 100.

Refused: NotFinite; NotPositive (height, turns <= 0, pitch = 0, r <= 1e-7 in `helix`,
|twist| > 3600 degrees); outline refusals as `prism`; `helix`: TooFewPoints, ZeroLengthSide,
SelfCrossing; SelfOverlap: turns >= 1 and (max z - min z) >= |pitch| (the spec says turns > 1;
at exactly 1 the end profile lies on the start profile when the profile is that high, so it is
refused too); Unsupported: turns > 10000, and `boss`, `pocket`, `through_hole`, `round_chamfer`
(and the tapered variants) on any body with a screw face or helix edge: a hole or boss that is
inside both flat ends can still cut the twisting wall in the middle, so no correct answer is
guaranteed. `face_at` works on the flat ends of a twisted body, gives None on a helix body.
`twisted` never self-overlaps (z -> rotation by twist z / h is a bijection).

Tests (cargo test --release): 87 pass, 0 fail (72 old + 15 in tests/screw.rs: twisted square,
twist 0 = prism, twisted area, gear blank, circle on and off the axis, Bent outlines with holes
and a corner on the axis, thread ridge, spring, left hand, other profiles, refusals, features
refused, 50 random helical sweeps, 30 random twisted polygons).

Judge (solids / faces / valid / volume / area), files in /tmp/b5 (written by the tests):
- twisted_square:     1 6 True 11999.999993250 3305.543182590 (formula 12000, rel 5.6e-10)
- gear_blank:         1 27 True 17270.524288904 5229.634060765 (kernel 17270.524289812, rel 5e-11)
- thread_ridge:       1 6 True 509.391796119 1828.018252563 (formula 509.3918667, rel 1.4e-7)
- thread_ridge_left:  1 6 True 509.391796119 1828.018252561 (same as right hand)
- spring:             1 18 True 2856.511450595 3908.024179146 (formula 2856.5114524, rel 6e-10)
- also valid: triangle_thread, short_arc, tall_part_turn, sector (arcs round the axis, cylinder
  with helix edges), corner_on_axis, plate_holes, slot_off_axis, circle_off_axis.
Not accurate in the judge: files with a rational surface (arc generator off the axis):
circle_off_axis judge volume 3142.211 / area 1996.221 against kernel 3141.593 / 1996.414,
slot_off_axis 1765.371 against 1765.487, plate_holes 38293.059 against 38293.363. The kernel
values are the formula (area checked against an independent integral to 1e-9, 1839.334 side
area); OpenCascade's own surface check shows the face is right to 9.2e-9, so the difference is
its quadrature on rational faces (it moves with the number of knot spans without converging).
The file is `valid True`; only the volume the judge computes is off (1e-4 to 2e-4).

Bench (ms): twisted_gear_blank 0.0111, mesh_gear_blank (chord 0.02) 0.124, step_gear_blank
0.87, helix_ridge_20_turns 0.0010, mesh_ridge_20_turns 0.54, step_ridge_20_turns 21.1 (3300
control points per row, 4 rows and 4 edges), volume + area of the 20 turn ridge 0.0048.

Choices between readings:
- Screw faces keep one kind (`Surface::Screw`) also for arcs about the axis and for constant-r
  bands; the STEP writer turns those into CYLINDRICAL_SURFACE. The spec says "cylinder bands
  may stay"; `Surface::Cylinder` is not used for them in the model.
- `pitch < 0` rises by pitch per turn with the counter-clockwise motion (goes down), as the
  spec's "centroid z has the other sign" requires; not a clockwise motion that climbs.
- SelfOverlap at turns >= 1 (not > 1), see above.
- The volume of a helix body is the sum over faces; no stored formula value.
- An Edge::Helix whose start is on the axis is kept (a straight degree-5 B-spline) instead of a
  Line, so all vertical edges of a face are sampled alike.
- `Mesh::edges` of a Line rim of a screw face may hold interior points (the cuts above).

## Block 6: a round hole in any direction (`drill`)

Public items added: `Body::drill(origin, dir, radius, from, to) -> Result<usize, Refusal>` and the
edge kind `Edge::Ellipse { center, major, minor, vertex }` (a full closed ellipse; `major`, `minor`
are the perpendicular semi-axis vectors, |major| >= |minor|; point = center + major cos t + minor
sin t; the edge starts and ends at `vertex` = center + major and runs counter-clockwise about
`major x minor`). No new surface kind: the wall of a hole is `Surface::Cylinder` with `outward:
false`, its axis is the unit drill direction (not +z, so older code that assumed z-axis cylinders
is not used for it), and a floor is a `Surface::Plane`. Nothing existing changed meaning (87 old
tests unchanged).

Construction. The axis is cut with every flat face; a wall is a stretch of the axis inside
material. Each end of a wall is a closed curve: a `Circle` (axis = drill direction, seam vertex
at centre + r e1) when the face is square to the axis (|n x d| < 1e-10), else an `Ellipse` whose
major semi-axis is r/|n.d| long. Both ends are edges that run counter-clockwise about +d; the
cylinder face has the upper end as `outer` (forward) and the lower end as `inner[0]` (reversed),
as the older hole walls; an entry face (n.d < 0) gets the curve as a new inner loop forward, an
exit face (n.d > 0) reversed. A blind end is a new flat round floor face (normal +d at the start of
the stretch, -d at its end). Faces keep their ids, the new ones come at the end (per wall: the
cylinder, then the floors). The whole result is built on a copy and kept only if `check()` is ok
and the volume equals the volume before minus pi r^2 times the axial distance of the walls to
1e-9; otherwise the body is untouched and the answer is Unsupported (a safety net; not shown to fire in the tests).

Tolerance and the "clear of everything else" test. TOL = 1e-7. The body is meshed once at chord
0.01 and the tests use that mesh: curved things are trusted only to 4 chords (0.04 mm), so the test
is conservative by up to 0.04 mm beyond 1e-7. In this order:
1. round, conical and screw faces: the capsule of radius r round the axis from `from` to `to`
   must be farther than r + 0.04 mm from every triangle of their mesh, else Unsupported.
2. edges: the part of every edge polyline (lines exact, curves + 0.04 mm) inside the slab must be
   farther than r + 1e-7 from the axis. Else TooCloseToEdge / NotInsideFace when the offending edge
   belongs to a flat face that the axis meets (the axis point is inside that face / not), else
   Unsupported.
3. flat faces. A plane parallel to the axis (|n.d| < 1e-9) that the cylinder reaches (distance <=
   r + TOL) with a point of the strip inside the face: Unsupported. Otherwise the cut of the
   infinite cylinder with the plane is an ellipse whose axial extent is t_c +- r sqrt(1-c^2)/|c|;
   if it misses the slab the face is ignored; else a probe point of the cut (inside the slab) is
   tested against the face (outer loop in, inner loops out, loops as sampled polylines). Since
   after 2. no edge touches the cylinder, the cut is either wholly inside the face or wholly
   outside. Inside: the ellipse must lie strictly inside the slab (end plane clear of it by 1e-7),
   else Unsupported; it becomes a crossing (entry if n.d < 0, exit if n.d > 0).
4. the crossings are sorted along the axis and must alternate entry / exit (else Unsupported). The
   state at `from` is "inside" when the first crossing is an exit. With no crossing at all, a ray
   test (3 skew rays against the mesh, majority of the parities) tells inside (closed cavity,
   Unsupported) or outside (Ok(0), body unchanged).

Measure. Wall volume and area are exact for any two end planes: a wall point is o + t d + r u(phi);
an end curve in the plane (n, c) is at t = (n.(c - o) - r n.u)/(n.d), so t1 - t0 = da + db.u and the
flux of p through the wall is r (2 pi r da + pi o_perp.db), the area is exactly 2 pi r da (da =
axial distance between the points where the axis meets the two planes). The planes use the closed
loop integral (an `Ellipse` edge contributes 2 pi major x minor), so volume and area of a drilled
body are exact (no numeric integration): the area of a through hole equals that of `through_hole`
to rounding, and the volume is the formula. `Body::drilled_wall` selects this code for cylinder
faces with one closed Circle/Ellipse edge on each side and an axis other than exactly +z; the
older cylinder code is unchanged.

Mesh. An ellipse is sampled with the circle rule of its major radius (its chord error is not larger,
it is an affine image); a wall is a strip between the two sampled rims, merged by angle about the
axis (the samples of the two rims need not match; the same merge as for cones), triangles turned to
face along the normal; `Mesh::edges` has the ellipses. Watertight in all tests. STEP: `ELLIPSE`
(placement normal = major x minor, ref direction = major) with the edge curve closed on its
vertex; the judge accepts it.

Other functions on a drilled body. `face_at` sees the elliptic holes (plan view exact). `boss`,
`pocket` (and tapered), `through_hole`, `round_chamfer`: Unsupported when the face involved has an
elliptic loop. New (needed for correctness): a pocket, a through_hole and a round_chamfer are also
Unsupported when a sideways drilled wall (a cylinder whose axis is not +-z) comes near the column
they cut (box of its two rims against the box of the outline, and in z against the depth, which is
over-estimated); a boss is not looked at. A vertical drill (axis +-z) is treated like a
`through_hole` hole by all of them.

Refused: NotFinite (any NaN or infinity); NotPositive (radius <= 0, dir = 0, from >= to);
Unsupported for coordinates beyond 1e9, a curved face within r + 0.04 mm, an axis along a face it
meets, an end plane within 1e-7 of or cutting an ellipse, crossings that do not alternate or lie
within 1e-7 of each other, a closed cavity (test 9), an edge that is not near a crossed flat face;
TooCloseToEdge / NotInsideFace as in step 2.

Tests (cargo test --release): 102 pass, 0 fail (87 old + 15 in tests/drill.rs: tests 1 to 13 of the
spec, one over tapered / twisted / chamfered / boss bodies (files in /tmp/b6/other), one with 3000
wild numbers; the random test t12 has 300 cases on the box and the U profile, 123 accepted and 170
refused, checked against an independent volume from slab clipping).

Judge (solids / faces / valid / volume / area), files in /tmp/b6:
- t1_through:       1 7 True 23214.601836603 6957.079632679 (formula 23214.6018366)
- t2_side:          1 7 True 22303.539967062 7874.424687528 (22303.5399671)
- t3_tilted:        1 7 True 23683.884099389 6947.520350765 (24000 - 9 pi 11.18034 = 23683.8841)
- t4_blind:         1 8 True 23528.761101962 6988.495559215 (23528.7611)
- t5_blind_tilted:  1 8 True 23830.354457631 6909.759640012 (24000 - 54 pi = 23830.35446)
- t6_u:             1 12 True 13798.407105255 10213.734517543 (13798.4071)
- t7_bent_sheet:    1 11 True 4514.159265359 4963.840674352 (4671.238898 - 2 pi 25 = 4514.159265)
(spec text says 23683.8832 for test 3; the exact formula gives 23683.8841, kernel and judge agree.)
Other bodies (judge valid, volume within 1e-8 relative of the kernel): tapered_side, tapered_tilted,
twisted_z, twisted_tilted, chamfered, boss_side, boss_tilted.

Doubts. The mesh-based clearance is conservative by up to 0.04 mm; a hole nearer than that to a
curved face or a curved edge is refused. A refusal precedence choice: curved faces first, then
edges, then flat faces. A drill that hits a flat face only partly, with its axis outside the
face, is TooCloseToEdge or NotInsideFace depending on the edge; both are accepted by the spec. The
inside test with no crossing uses a ray count against the chord-approximated mesh (safe because
the cylinder is clear of every surface by more than the mesh error). Bodies from `helix` were not tried with `drill`
(twisted ones were: z drill through the flat ends works).

## Block 7: a hole with a profile (`bore`) and the walls of a hole (`walls`)

Public items added: `Body::bore(origin, dir, profile) -> Result<usize, Refusal>`, `Body::walls(origin,
dir, radius, from, to) -> Result<Vec<[f64; 2]>, Refusal>`, `Refusal::BadProfile`. No new surface or edge
kind: the faces of a bore are `Surface::Cylinder` (outward false, as before), `Surface::Cone` (outward
false; the axis points to the larger radius, `origin` is the centre of the larger circle, `half_angle` =
atan(|dr| / dt)), and `Surface::Plane` rings and discs. `drill` is now a thin wrapper: it checks its
arguments in the old order and calls `bore(o, d, [[from, r], [to, r]])`, so it is the same body by
construction (`assert_eq!` on the two bodies in tests). The code is in src/bore.rs; src/drill.rs keeps
the geometric helpers.

Profile. Checks in this order: NotFinite; NotPositive (dir 0, fewer than 2 points, a radius <= 0);
BadProfile (t goes back, or three consecutive points with the same t); NotPositive (last t = first t);
Unsupported (a number beyond 1e9). Then it is tidied (`normalize`): a point with the same t and a radius
within 1e-9 of the one before is dropped; radii within 1e-9 are made equal; a step at the first or last
point is dropped (the flat ring there is the same region as a disc of the other radius); three
points of one radius with rising t become two (a cylinder split in two is one cylinder). A piece with
0 < dt <= 1e-7 is Unsupported (a step is exactly equal t). So `bore(o,d,[[0,7],[0,4],[10,4]])` equals
`bore(o,d,[[0,4],[10,4]])`.

Construction. The axis is cut with every flat face as in block 6, with these changes:
- clear of everything else is measured piece by piece: for every profile piece with length (t0, t1)
  the capsule of radius max(r0, r1) round the axis from t0 - 1e-7 to t1 + 1e-7 replaces the one
  capsule of `drill`; the same margins (1e-7 + 4 chords of 0.01 for curved things).
- a face parallel to the axis: refused (Unsupported) when a piece reaches it (rmax + 1e-7) and the
  strip of that piece (probe at the end of larger radius, the middle of a cylinder) is inside the face.
- a face square to the axis (|n x d| < 1e-10): the cut is the circle r(tc) at the crossing tc, any
  piece of the profile may be there. tc outside [first t - 1e-7, last t + 1e-7]: ignored. A crossing
  within 1e-7 of the first or last point is kept when the material is on the side of the profile
  (entry at the first point, exit at the last) and ignored otherwise (the negative body only touches
  the face; nothing is cut). A crossing within 1e-7 of a STEP: Unsupported (the ring would lie in
  the face). A crossing within 1e-7 of another profile point snaps: that point makes no station,
  the circle is at the plane with the radius interpolated from the piece, so no face of zero height.
- a tilted face: for each piece u(t) = |n_perp| r(t) / |c| - |t - tc| (a length along the axis,
  concave on a piece; >= 0 where the plane reaches the negative body). Pieces with max u >= -1e-7
  "touch". None touch: the face is ignored. Else a probe point of the cut on every touching piece is
  tested against the face (all loops); if none is inside, the face is ignored; if one is inside the
  profile must have exactly ONE touching piece, a cylinder piece (equal radii), with the whole ellipse
  [tc - w, tc + w] (w = |n_perp| r / |c|) inside it by more than 1e-7 from both ends; otherwise
  Unsupported (cone, step, profile end, or another piece in reach). The rim is an `Edge::Ellipse` as in
  block 6.
- the crossings sorted along the axis must alternate (else Unsupported) and be more than 1e-7 apart. The
  stretches inside material are the walls. A wall end inside material (the first or last profile point)
  is a flat round floor. No crossing: ray test at the middle of the profile (inside: closed cavity,
  Unsupported; outside: Ok(0)).
- a stretch is cut into stations: both ends and every profile point strictly between them (more than
  1e-7 from the ends). A profile point at which the radius jumps is a step: a station with two
  circles and a flat ring face between them (normal -d when the radius gets smaller along +d, +d when
  it gets larger; outer loop the big circle). Between stations one face: cylinder (|dr| <= 1e-9) or cone.
  Each wall face has the upper rim as `outer` (forward) and the lower rim as `inner[0]` (reversed), as
  in block 6. The cut faces get the loop as in block 6.
- the result is built on a copy and kept only if `check()` is ok and the volume equals the volume before
  minus the sum of pi dt (r0^2 + r0 r1 + r1^2) / 3 over the pieces of every wall to 1e-9; else
  Unsupported (a safety net; not shown to fire in the tests).
A part of the profile that widens along the axis inside material (undercut) is built in every case
(also in a blind hole and when it ends in a closed room inside the body, as test t12_cavity): the
construction does not need the ends to be open. Not refused anywhere because I found no reason to.

`walls` makes the same plan and answers [t_enter, t_leave] of every wall (the end of a blind stretch is
`from` or `to`), never changes the body, same refusals as `drill`.

Measure, mesh, STEP. Volume and area are exact by formula: the cone volume is apex . vector area / 3
as before (valid for any axis); frustums between planes square to the axis; a cylinder next to a
tilted cut as in block 6. Mesh: the circles that are joined by a cone, a flat ring or a cylinder face
(with one circle on each side, same axis, on one line) are sampled with the SAME number of pieces
(the largest that any of them needs) from the same seam: their polygons are nested copies, so a ring
or a cone that is narrower than the chord error stays a simple strip and every triangle keeps its
sense. Without this the random test at chord 0.05 gave open meshes (a step 0.02 mm wide). This
changes the number of mesh triangles of older bodies with coaxial circles of different radii (more
pieces, same shape); no old test depends on it. STEP: nothing new (CONICAL_SURFACE, PLANE, ELLIPSE).

Other functions on a bored body. `drill_walls_in_box` (used by `pocket`, `through_hole`,
`round_chamfer`) now also looks at (a) cones with outward = false and two circle rims (any axis, also
vertical) and (b) flat rings whose two circles are both rims of hole walls (cylinders or cones with
outward = false): both are refused when the box of their rims meets the box of the column cut (the
z range for (b) is only the plane of the ring). The reason is a room inside the material that is wider
than its opening (undercut, closed cavity): a pocket or a through hole could cut through it with a
wrong body. Test t12 has both cases. Old bodies are affected only when they have a stepped pocket (a pocket sunk into the floor of a
pocket makes such a ring): a later pocket whose column box meets that ring is now refused. All 102
old tests are unchanged. A vertical hole wall (cylinder with axis +-z) is
still not looked at by itself (as in block 6): only its rings and cones are.

Tests (cargo test --release): 118 pass, 0 fail (102 old + tests/bore.rs 13: tests 1 to 12 of the spec plus
the snap test + tests/bore_other.rs 1: bores in a bent sheet, a tapered, two twisted and a revolved body
(files /tmp/b7/other) + tests/bore_stress.rs 2: 20000-case random profiles with tilted axes on the box
and the U profile, and 4-bore sequences, checked against a volume formula computed in the test).
The random test t11 in tests/bore.rs: 300 cases, 67 accepted, 57 misses, 176 refused.
Current total of the whole kernel suite: 210 tests (155 of blocks 1 to 10, 20 of block 11, 22 of block 12, 13 of block 13).

Judge (solids / faces / valid / volume / area), files in /tmp/b7 (written by the tests):
- t2_countersink:       1 8 True 23229.262602319 6912.727416117 (formula 23229.2626)
- t3_above_face:        1 8 True 23229.262602319 6912.727416117 (same body)
- t4_counterbore:       1 9 True 22978.982387583 7045.044226980 (22978.9824)
- t5_chamfers:          1 9 True 23470.118039095 6923.954190037 (23470.1180)
- t6_blind_countersunk: 1 9 True 23688.982327295 6910.533061370 (23688.9823)
- t7_u_counterbore:     1 14 True 13760.707993412 10301.699111843 (14100 - 108 pi = 13760.7080)
- t7_u_countersink_back:1 12 True 13817.256661177 10242.586169919 (14100 - 63 pi - 27 pi)
- t8_tilted_with_cone:  1 9 True 23411.270384330 6973.435441783 (kernel and formula 23411.268328271)
- t12_cavity:           1 11 True 23026.106277387 7403.185789489 (24000 - 310 pi)
Every file with an ELLIPSE edge (tilted) differs from the exact formula in the judge by 3e-8 to 9e-8
of the volume: the judge's quadrature on elliptic faces is not exact. This also holds for the plain
block 6 case: tilted cylinder r 3, kernel and formula 23683.883337, judge 23683.884099 (the block 6
passport and spec say 23683.8841; the exact value is 24000 - 9 pi 11.18033989 = 23683.88334, so the
spec number was the judge's, not the formula). Files without an ellipse agree to 1e-12.

Doubts.
- The judge disagrees with the formula on ellipse files (above). I trust the formula (the area of the
  box minus ellipses plus the wall is checked in tests; the mesh volume agrees to the chord error).
- Clearance is conservative: the whole piece is measured with its larger radius, also the part in the
  air; a countersink in the air above the face is refused when its edge comes near a face edge, even if
  that part is not in material. A face parallel to the axis within the radius of a piece is refused.
- A step exactly in a face crossed square to the axis is refused, also a tilted face where the cut
  would touch a cone, a step or a profile end (spec).
- Pieces with 0 < dt <= 1e-7 are refused; so are radii steps below 1e-9 (merged instead).
- A cone with a very small slope (|dr| near 1e-9 over a long piece) has its apex far away: the volume
  of the cone face then loses digits (cancellation in pi (r1^2 - r0^2) times the apex); the safety net
  would refuse such a bore (not tried).
- Vertical hole walls (cylinders with axis +-z) are still invisible to `pocket`/`through_hole`; the
  new guard is only the cones and the flat rings. A room inside the material that is wider than its
  opening and has neither a cone nor a ring cannot be made by `bore`.
- `drill` now accepts a crossing within 1e-7 of `from` or `to` (block 6 refused it with Unsupported).
- Bodies from `helix` (screw faces) were not tried; twisted bodies were (flat ends).
- bore on a bored body refuses everything that touches an older hole (Unsupported); no merge of two
  overlapping holes. Two negative bodies that overlap only in air (the bore starts inside an earlier
  hole and meets the floor of it) works: the second one is cut from the floor of the first.

## STEP reading, checked measures, general mesher (2026-12-21)

Reading STEP files: PASSPORT-step-read.md. Added there for every body, not only read ones:
`Body::volume_checked()` / `Body::area_checked()` (exact or `Unsupported`, never a wrong
number), `Body::mesh_checked(chord)` (closed mesh of any plane, cylinder, cone, sphere and torus faces, or
`Unsupported`), `Edge::Parabola`. `Body::volume` / `Body::area` now give NaN instead of 0 for
a face their arms do not know. `Body::mesh` is unchanged and still meshes the kernel's own
bodies; for bodies read from files the app must use `mesh_checked`.

Stage 6 of the reader (2026-12-22) added two surface kinds to the model, for every body:
`Surface::Sphere { origin, axis, radius }` and `Surface::Torus { origin, axis, major, minor }`
(`major` < `minor`: the apple; `major` < 0: the lemon). `revolve_outline` makes them (below).
`Body::mesh` hands a body with such faces to the general mesher and gives an empty mesh when that
refuses. Booleans on such bodies are refused (Unsupported); `drill` and `bore` work when the hole
stays clear of the round faces.
Stage 7 (2026-12-22): `Surface::Spline(Arc<SplineSurface>)`, for bodies read from files. As above: `Body::mesh` hands
them to the general mesher, booleans are refused, `drill` and `bore` work clear of the spline faces.
`Body::volume_closed()` stands beside `volume_measured()` (slits closed / left open), `Body::seam_edges()` gives
the edges one face uses twice, `Body::mesh_checked_coarse()` a lighter mesh for a moving picture.

## revolve_outline (2026-12-22)

`revolve_outline(&Outline)`: as `revolve`, for outlines [r, z] with arcs. Arc: `Surface::Torus`
(`major` = r of its centre, below 0 a lemon) or `Surface::Sphere` (centre within 1e-7 of the
axis); an arc from pole to pole is a whole ball, lemon or apple with its seam; `Circle` (or two
arcs of one circle) a whole ring torus with both seams. An outline of lines alone goes to
`revolve`. Refused: NotPositive (a point, arc or circle over the axis), SelfCrossing (crosses or
touches itself; touches the axis but at the ends of its one straight side there), Unsupported
(neighbours on one line or circle; an arc that runs out along the axis; a face too thin to be
measured), BadArc, NotClosed, NotFinite, TooFewPoints. Bodies with arcs pass `check` and the
exact measure before they are returned. STEP: a band of a lemon is written with a seam between its
rims (OpenCascade takes the rest of the torus otherwise); the reader joins it away again.
Tests: tests/revolve_arcs.rs (7, and a dump for a judge).

## Fillets: the entry point (2026-12-23)
`fillet(&Body, &[EdgeId], radius, tolerance) -> Result<Filleted, Refusal>` (src/fillet_all.rs): any mix of edges, exact where
`fillet_edges` takes them, else `fillet_edges_general`; an edge that runs on smoothly into others is rounded with its whole
chain. Use this one. `fillet_with(.., chain: bool) -> Result<FilletMade, FilletRefusal>`: also `edges` (those given, then
those taken along; `filleted.faces[i]` belongs to `edges[i]`), `fits`, and in a refusal the edge it was found at. chain =
false: a chain must be named as a whole. `tangent_chain(&Body, EdgeId)`: the edges that go together (for showing them).
`edge_faces_any(&Body, EdgeId)`: `edge_faces` for every edge that `fillet` can work on.
- Ids: old ones all stay, new ones behind them. A rounded edge becomes the touch curve in its first face (closed: in the flat one if
  only one is flat; chain: all on one side). Same body whichever edge of a chain is named. Rules in full:
  docs/research-fillet-general.md, 11.1. `FaceUsedUp` is the one exception, as before.
- Chains (src/fillet_chain.rs): links and knots. Ends of open edges may lie in round faces. Edges that meet in a corner:
  still EdgesShareVertex (plan: the same note, 11.4). Two calls do some of it: first the upright edge, then the rim over it.
- Tests: tests/fillet_chain.rs (closed forms; FK61_DUMP=1 writes the bodies to /tmp/fk61/*.step), the ladder with
  FILLET_LADDER_ALL=1 (docs/fillet-ladder.md, second part), FILLET_ONE=<file>:<solid>:<edge> tells all about one edge.

## Fillets (2026-12-22)

`fillet_edges(&Body, &[EdgeId], radius) -> Result<Filleted, Refusal>` (src/fillet.rs, what must be
free in src/fillet_clear.rs), `edge_faces(&Body, EdgeId)`: the two faces of an edge, outer or inner,
the angle through the material. Method: docs/spec-fillets.md, stages 1 and 2.
- Straight edge between two flat faces, 1 to 179 degrees: a cylinder face. Each end runs into one flat
  face at a vertex of three edges, slanted by any angle down to 3 degrees against the edge; the end face
  gets an `Arc` or an `EllipseArc`.
- Full circle between ANY two faces of revolution about its axis (src/fillet_ring.rs): planes square to
  it, cylinders, cones, spheres centred on it, tori about it; outer and inner: a torus face. The centre
  of the ball is where the offsets of both faces meet in the half plane through the axis; the volume
  is the closed integral of rho^2 dh round the section. RadiusTooLarge when a touch circle leaves its
  face or the ball would reach over the axis (a spindle torus).
- Changed in place, no boolean (a tool body would only touch both faces: `Touching`). Old faces,
  edges and vertices keep their ids; new ones stand at the end. The edge itself becomes the touch line
  in one of its faces. `Filleted::faces` has the fillet faces in the order of the edges. The body
  no longer takes `through_hole` (its cap pairs are dropped); use `drill`, `bore` or a cut.
- Warnings: `FaceUsedUp`: the ball rolls over the far edge of a four-sided face; that face id now names
  the fillet, which ends in a sharp edge in the face behind. `FlatEnd`: at an inside corner the
  fillet stops flat, in the plane of the end face (the corner itself is stage 3).
- Refused: NotPositive (below 0.001), NotFinite, NoSuchEdge, EdgeRepeated, EdgesShareVertex, EdgeSmooth
  (the faces run into each other, less than 0.1 degree, or a seam: nothing to round), EdgeLoose (the
  edge or one beside its end lies off its faces: rough STEP files), EdgeKind (a real corner of a kind not covered),
  EdgeAngle, EdgeEndCurved, EdgeEndCrowded, EdgeEndSlanted, RadiusTooLarge, NeighbourTooShort,
  FilletBlocked (another face in the room of the fillet); Unsupported when the body cannot be measured
  or meshed.
- Before it is returned the body passes `check`, its volume must have changed by exactly the rooms of
  the fillets (closed formula, 1e-9 of the body), and its mesh must close at two chords.
  BrokenModel only ever means that the body given does not pass `check`.
- After a fillet: another fillet, `drill`, cuts and fuses with boxes and cylinders work, across the round
  face too. A torus face itself cannot be cut yet. The booleans look at the round FACE, not at the
  whole cylinder it lies on: src/round_pair.rs leaves out hits outside the box of the face and lets a
  plane touch along the line where the face ends; src/round_arr.rs puts two segments that leave a
  vertex the same way in order by their curvature (flat faces; lines, circles, ellipses). Still
  `Touching`: a cylinder that is tangent to a face or to a round inside the face. Refused of 300 cuts
  on a 0.5 mm grid (box, upright, lying cylinder): 0, 24, 15; without the fillet 0, 18, 18.
Tests: tests/fillet.rs (15; FL57_DUMP=1 writes the bodies to /tmp/fl57/*.step), fillet_turned.rs (5, circles
between coaxial faces against Pappus), fillet_mixed.rs (4), fillet_touch.rs (ignored, long: 9000 booleans
on a grid against an integral), fillet_ladder.rs (FILLET_LADDER=<file>: counts, with the ranked real gaps).

## The general fillet (2026-12-23)
`fillet_edges_general(&Body, &[EdgeId], radius, tolerance) -> Result<Filleted, Refusal>` and
`fillet_edges_general_fit` (also what was measured: `FilletFit`), src/fillet_general*.rs. The edge between ANY
two faces on planes, cylinders, cones, spheres, tori and spline surfaces, outer or inner. Method, tolerance, proof,
refusals: docs/research-fillet-general.md. In short:
- The ball's centre is followed step by step where the two offset faces meet. The fillet is a `Cylinder` or a `Torus`
  where the path is a line or a coaxial circle (exact), else one rational `Surface::Spline`: across exact arcs, along the
  path degree 5, within `tolerance` of the true face (default GENERAL_TOLERANCE = 1e-6 mm, measured).
- Edges: closed ones (also with seams that end in them), or open ones whose ends run into one face, flat or round, at a vertex of
  three edges (also a floor), and whole chains (`round_chain`, src/fillet_general_lay.rs lays them into the body).
  Several edges of one call must not share a vertex; they are made one after the other.
- The body is edited in place, the old ids stay; which face keeps the edge: see the entry point.
- Proof of every result: `check`, geometric check (gap allowed: that of the old body or 20 x tolerance), nothing in the
  room, change of volume (`volume_change`: the changed faces only) = room integrated from the true surfaces, two closed meshes. No proof, no body.
- Refused with own kinds: EdgeSmooth, EdgeRunsOn (a chain is needed), EdgeEndCrowded, EdgeEndCurved, EdgeEndSlanted,
  EdgeAngle, EdgeTurns, EdgeLoose, FilletFolds, FilletPath, FilletTolerance, FilletUnproven, and those of `fillet_edges`.
- Speed: 0.1 to 0.5 s for an edge with splines, 1 to 2 s on a spline face, 10 ms for a cylinder or a torus.
- Tests: tests/fillet_general.rs, src/fillet_general_tests.rs, src/fillet_general_bodies.rs. FG58_DUMP=1 writes the
  bodies to /tmp/fg58/*.step; FG58_LADDER=<file> runs over the owner's STEP files; CADASTER_TIMES=1 prints the stages.

## Chamfers on edges (2026-12-23)
`chamfer(&Body, &[EdgeId], size) -> Result<Filleted, Refusal>` and `chamfer_with(.., size, chain: bool, tolerance) -> Result<ChamferMade,
FilletRefusal>` (src/chamfer_edges.rs; src/chamfer.rs is something else, the cone on bolt heads). `ChamferMade`: `chamfered` (body, faces,
warnings, as `Filleted`), `edges` (those given, then those taken along; `faces[i]` belongs to `edges[i]`), `fits` (what was measured).
`chamfer_sized(.., ChamferSize, chain, tolerance)`: `Equal(a)`, `Two(a, b)`, `Angle(a, angle)`.
- The legs are measured ALONG each face, square to the edge (on a round face the arc, not its chord). First face = `edge_faces_any(body, edge)?
  .faces[0]` (it walks the edge forward); a chain: that of the first edge NAMED, the others follow on that side. The angle (radians) lies between
  the first face and the chamfer, at the end of the first leg.
- The face: `Plane` for a straight edge whose legs do not change; `Cone` (or `Plane`, `Cylinder`) where both borders are circles about one
  axis; these are exact. Else a ruled `Surface::Spline` (degree 1 x 5) within `tolerance` (GENERAL_TOLERANCE = 1e-6 mm, measured).
- Ids as for `fillet`: old ones all stay. The chamfered edge becomes the border in its first face (closed: in the flat one if only one is flat;
  chain: all on one side, that of the first face of its lowest edge). This does not depend on which leg is the longer one. New, in this order:
  vertices of the other border, its edges, the edges across, the faces.
- Chains: as for fillets, `chain` on in `chamfer`. The faces of a chain share a straight edge in every joint. Ends: in one flat or round
  face at a vertex of three edges; in it lies a line, an arc, an arc of an ellipse, or a spline. `FlatEnd` as for fillets; no `FaceUsedUp`: a leg
  that uses up a face is refused.
- Refused with the kinds of the fillet: EdgeSmooth, EdgeKind, EdgesShareVertex, EdgeEndCrowded, EdgeEndCurved, EdgeEndSlanted, EdgeAngle (also
  an angle with which the chamfer never comes to the second face), EdgeTurns, EdgeLoose, RadiusTooLarge and NeighbourTooShort (the size),
  FilletBlocked, FilletFolds (a face bulges over the chamfer), FilletPath, FilletTolerance, FilletUnproven. EdgeRunsOn also where
  the edge between two DIFFERENT faces of a chain leans against the section (a slanted roof over a round corner): a fillet can do that, a chamfer not yet.
- Proof of every result: `check`, geometric check, room free, change of volume = room integrated from the true faces, closed meshes.
- Tests: tests/chamfer_edges.rs (closed forms; CK63_DUMP=1 writes the bodies to /tmp/ck63/*.step). Ladder: `ladder -- --ignored` with
  CHAMFER_LADDER_DIRS=<folder:folder> and CHAMFER_LADDER=<out file>.

## Vases: a section pulled with radius and twist laws (2026-12-23)
`vase(&Outline, &Vase) -> Result<VaseMade, VaseRefusal>` (src/twist.rs, behind `twisted`; docs/research-spiral-vase.md). One solid with a
flat foot in z = 0 and a flat top; every horizontal cut is the section, scaled about the Z axis and turned.
- `Vase`: `height`; `radius` points [z, r]; `twist` points [z, degrees]; `between`; `wall: Option<VaseWall { thickness, floor }>`; `tolerance`.
  The drawn section is the FOOT: at z it is scaled by r(z) / r(0), so r may be mm or a factor. To mean "largest distance from the axis" by r, first
  bring the section to it: `scaled(&outline, r0 / reach(&outline))`. Empty lists: no change. An even twist: `[[0, 0], [height, degrees]]`.
- Laws (`Law`, usable by itself: `at`, `range`): `Between::Smooth` is the natural cubic spline (value, slope and curvature run on; curvature 0 at
  both ends). It may swing a little past the points; a radius that falls to 0 between them is refused, and `VaseMade.scale` tells the
  true smallest and largest size. Not the monotone variant: its curvature jumps at the points, which shows as a line in the
  shine of the wall. `Between::Straight`: straight pieces, a ring of faces of its own for each piece where a slope changes.
- Faces: one per side of the section over the whole height (Straight: per piece). Exact: `Plane`, `Cylinder`, `Cone` where nothing turns
  and the radius goes straight; an arc off the axis is then a slanted cone, exact as a rational spline 2 x 1. An even twist alone, solid, IS
  `twisted` (the same body, screw faces). Everything else: `Surface::Spline`, 1 x 5 for a line, rational 2 x 5 for an arc (a full circle: one face
  with a seam). Only four functions of z are fitted (k cos t, k sin t, cos t, sin t), by pieces of degree 5 that take value, slope and
  curvature at both ends; all faces of a ring are made of them, so neighbours share their control points. Joints at the points of the laws;
  knots three times, 3 n + 3 control points up for n pieces. More than 400 pieces: refused.
- Wall: horizontal and square to the outline, the same mm at every height: the inside is `inset(section(z), thickness)`. Sharp corners between
  straight sides stay sharp (the wall is thicker across them). A sharp corner between an arc and its neighbour does not move on a straight line
  when the size changes: refused (WallCorner), fine when the radius is constant. `floor` 0: a tube.
- Refused, `VaseRefusal { why, z, text }`: LawPoints, RadiusNotPositive, LawTooFast, WallTooThick (z = the narrowest height, the text tells the
  thickest wall that fits), WallCorner, NotPositive, VaseUnproven, and the kinds of `prism` for the section. A wall face cannot fold: every
  horizontal cut is a simple outline, however fast it turns; only the number of pieces ends it.
- Proof of every body: `check`, edges on faces, the volume = A int k^2 dz less int (A k^2 - P w k + C w^2) dz (A area, P length, C: half of every arc's
  angle + tan of half of every corner's), two closed meshes. Found: relative error 1e-9 to 2e-8 at 1e-6 mm; it goes down with the tolerance.
- Sections: `star(points, outer, inner, round)`, `lobes(n, radius, depth)` (2 n tangent arcs of one radius), `rounded(points, round)`. Tools:
  `inset(outline, d)`, `scaled`, `reach`. RoundTooLarge: the round corners do not fit on a side.
- `wall_lean(&Outline, &Vase) -> VaseLean`: the largest lean of the outside from the vertical, and where, by formula, without a body. `normal_lean(normal)`:
  the lean of any triangle, + outwards, - inwards.
- Afterwards: booleans that stay clear of the spline walls work (pocket, hole, boss in the flat ends), those that meet a wall are refused; on the
  screw faces of an even twist all are refused. Fillets on rim and foot work for smooth sections (whole chain, 15 to 80 s), not at sharp corners;
  a section that is ONE circle refuses the foot (FilletPath), the same circle in three arcs takes it.
- Tests: tests/vase.rs. VK67_DUMP=1 writes the bodies to /tmp/vk67/*.step; `afterwards_with_times -- --ignored` tries fillets and chamfers.
## The general boolean (2026-12-23)
`combine_any(&a, &b, Combine) -> Result<Change, Stop>` and `cut_many(&a, &[tool]) -> Result<Change, Stop>` (src/boolean_any.rs,
src/boolean_any_trim.rs; design: docs/research-boolean-any.md). Cut, common and fuse where the faces that meet lie on ANY surface: planes,
cylinders, cones, spheres, tori, splines, twisted walls. `Change` and `Stop` are those of `change` (body, `Source` lists, words for the refusal).
`combine` and `change` are untouched; where only planes, cylinders and cones meet, `combine_any` asks `change` first and takes its result.
- A body with twisted walls (`Surface::Screw`, helices) comes back with spline walls and spline edges in their place, whether they
  were touched or not (within `Body::spline_error`, under 1e-6 mm for a 30 mm vase): a screw face can only be held whole. This is why
  a fresh twisted body was refused everywhere (`change`: "a body with a thread or a twist cannot be cut yet", asked before any
  geometry) while the same body read back from STEP, where its walls are splines, could be cut clear of them.
- Ids: faces, edges and vertices of `a` first, in their old order; pieces of one stand behind each other; then what `b` made; new edges
  and vertices last. As long as nothing of `a` vanished or fell into pieces before it, a thing keeps its number; `became` tells the rest. New edges are
  `Source::Meet`, new vertices `Pierce` / `Pierced`, the start of a closed new edge `Meet`. `cut_many`: `Tool(k)` counts through all tools,
  one behind the other; what one tool makes in a wall that an earlier one left is `Tool`.
- New edges: a line, circle, arc or ellipse where two planes, a plane and a cylinder or ball, or two surfaces about one axis meet and the
  ends lie on it; else a spline of degree 5 within 2e-7 mm of both faces. A STEP file with the body should state 2e-6 or more.
- Seams of balls and rings are taken out when the cut makes them needless.
- `cut_many`: tools whose boxes are apart go in one batch; tools that meet go one after the other; a refusal names the tool
  (`tool 3: ...`) and nothing is cut.
- Proof of every result: `check`; the geometric check with the gaps; two closed meshes, the volume of one against the measured one; lines in three
  directions through every tool, on which the result's mesh is compared with the meshes of the two bodies; the change of the volume
  against the common volume along those lines (3 percent). No proof, no body.
- Refused: Touching (surfaces that touch without crossing, or cross at less than 0.6 degrees; overlapping faces on one surface beside a curved cut; a face through a corner, an edge through an edge;
  curves shorter than 1e-4 mm; a result without proof), Pieces, Empty, Unsupported (an edge or face that cannot be followed or meshed). A `Body` of several separate solids passes `check`, but `write_step` writes every shell but that
  of face 0 as a hollow: hence Pieces.
- Tests: tests/boolean_any.rs. BK68_DUMP=1 writes the bodies to /tmp/bk68/*.step. Long: `ladder`, `mixed`, `speed` (-- --ignored;
  BK68_WHY=1 tells every refusal, BK68_ONLY=<name>, BK68_TRY=<n>). CADASTER_TIMES=1 prints the stages.
## Speed: what is local (2026-12-23)
An operation looks only at what it touches and at what is near it; measurements, proofs, list for the app: docs/research-speed.md.
- Functions: boxes that surely hold an edge or a face, and a tree over them (src/boxes.rs); `Around` (src/fillet_chain.rs), the map of one body (edge to
  faces, vertex to edges, boxes, spline seeds), made once per operation. It BORROWS the body, so it cannot go stale: the fields of `Body` are
  public, an index kept inside could. `Fine` (src/fillet_clear.rs) meshes a face when it is asked for.
- `Look::Near` (what every public function does) and `Look::Whole` (the first version, kept as the reference: `whole::` in lib.rs, hidden from the
  documentation; tests/speed.rs and src/near_tests.rs compare the two). Do not remove `Whole`: some near versions hand over to it.
- Proofs are of the change, on top of what held before: every edge of the new body is used once each way (`check_quick`, the whole body); the mesh of
  the CHANGED faces closes among themselves and against the pieces of their border edges, and an edge is cut once for both its faces, so the
  other triangles are the old ones; volume is a sum over faces, the unchanged ones cancel; a face whose box is apart from a room cannot reach it.
- A fault far away: spline faces with more than four edges are still asked whether they can be meshed (`splines_mesh`), a cut still measures the whole result, as
  the first versions refused such bodies. Not asked any more: far faces of other kinds (no such fault in any file we have).
- How loosely a file is made (`old_gap`) counts for the whole body in the first version: `loosely` asks the near faces first and the
  whole body only where that decides.
- To the last bit the same, about three times faster: `Patch::jet`, `first`, `spot` (for `at`), `SplineCurve::quick` (for `eval`), `Patch::feet_soon` (for `feet`).
- For the app: `tangent_chains`, `edge_faces_all`, `Body::mesh_and_measures`, `Body::mesh_again`, `check_quick`.
- Tests: tests/speed.rs (harness: KERNEL_SPEED=<file>; both versions on STEP files: KERNEL_SAME=<file>), src/near_tests.rs.

## Triangles for printing: vase_mesh.rs, even_fill.rs (2026-12-24)
- `vase_mesh(&Outline, &Vase, chord, edge) -> VaseNet`: rings and columns from the laws, not from the body; every corner on the true wall, all middles of
  triangles and edges measured within `chord` before it is given out. `edge` 0: `vase_edge`. All rings have the same number of points.
- `vase_mesh_cut(.., made, now, mesh, chord, edge)`: the same for a vase that was cut; what the cuts made is taken from `mesh`. Err (text): a cut at a rim,
  cuts in a ring around, two cuts that touch in a point; checked against the volume of `mesh`.
- `even_flats(&mut Mesh, normals of flat faces)`: fills flat faces anew, borders kept. `shape_of`: aspect, closed, volume of triangles.
- Tests: tests/vase_mesh.rs (`the_faces_before -- --ignored --nocapture`: how far the old triangles were off).
## Sides that lean by themselves (lean.rs, 0.0.78)
Added: `leaning(outline, height, leans) -> Result<Leaned, LeanRefusal>`, one `Lean` (`Degrees`, + inwards; `Reach`, mm at the full height)
per side in the order of the outline. A line gives a plane, an arc a cone or cylinder; sides that lose their length go, up to a ridge or a
point (`Leaned::top` None, `height` where). Corners: line, ellipse arc, parabola, hyperbola; two cones with different leans a spline with
its `Meet`. Refused with fault, height and place (`LeanRefusal::text` takes the names of the sides): TooFlat (89 degrees), NoCorner, Apart,
Tip, Meet (no neighbours), Folds, Unproven. Every body is checked and its volume compared with the sum of its sections. Tests: tests/lean.rs.
`leaning_on(outline, height, leans, free) -> Result<LeanedOn, LeanRefusal>` (after 0.0.143) goes on where an arc is in the way: an arc whose
radius is used up ends in the tip of its cone and its neighbours meet in a sharp corner above (a circle in a point); a line may cut into
the arc it touches (a line that leans more than a convex arc, less than a concave one). `free`: arcs whose lean was not asked for; where
they would come apart from a line they take its lean (`LeanedOn::taken`). Still refused: such an arc that is not free, Apart, Meet, Folds.
`to_roof` gives None for a wide plate with small round corners (it made a body of the rim alone). Tests: tests/lean_on.rs.
## Bodies that touch (2026-12-23)
`combine_touching(&a, &b, Combine) -> Result<Change, Stop>` (src/boolean_touch.rs). For what `combine`, `change` and `combine_any` refuse as
`Touching`: faces in faces, walls in walls, edges and corners in faces, tangent faces. It takes any other pair as well, but it is asked last.
- (Since 0.0.99 `SAME` and `CLOSE` are one length, the precision of zero of the model, 1e-5 mm: see the end of this file. What follows is how it was.)
- Tolerance: `SAME` = 1e-6 mm is the same place (corners, edges, surfaces); `CLOSE` = 1e-5 mm and more is apart; between them `NearlySame`,
  the text names the distance and both numbers. Why 1e-6: a fitted edge of the kernel may be 2e-7 off, a fitted fillet 1e-6 (GENERAL_TOLERANCE), a STEP
  file 1e-6; nobody draws 1e-6 mm. Why 1e-5: NEAR, below which the general boolean decides nothing about points. The older booleans keep
  their own numbers (SNAP 1e-7, BAND 4e-7) and are asked first: what they decide stays as it was, a wall of 5e-6 mm too.
- Rule for faces that go on in one surface (all booleans): ONE face, and one edge beside it. Faces that were two in one of the bodies stay two.
  `stacked` did not do this: `stacked_apart` refuses in that case, so that `combine_touching` is asked. Use `stacked_apart`.
- Same surface: planes, cylinders, cones, spheres, tori by their numbers within the place where the faces meet; splines only with the same
  control points, weights and knots (the two sides of a cut). Other spline walls in each other: `Touching`, as before.
- `LineContact`: the result would hang together along a line or at a point only (fuse of tangent bodies; a cut that leaves a neck of no
  thickness; also the tip of a cone in a face). With a cut from outside or a common nothing happens there: the body comes back, or `Empty`.
- How: spots (corner on corner, corner on edge, edge on edge, corner in face, edge through face; each found once), pieces of edges between
  spots, the curves between faces from spot to spot, parts of faces, class of each part (In, Out, OnSame, OnOther), selection, pairing, one fan of faces
  round every corner, merging, the proof of `combine_any` (`prove`).
- Refused as `Touching`: two crossed cylinders of one radius (their curves cross where the surfaces are tangent; `combine_crossing` takes them), surfaces that cross at less
  than 0.02 degrees (or at a depth below CLOSE: `NearlySame`), curves through the tip of a cone, walls of about 0.0001 to 0.001 mm that cannot be meshed.
- Speed: 5 to 50 ms for a pair of simple bodies; 1.3 s for a pin in one of 400 holes (meshing and proving the whole plate).
- `combine` of flat bodies gives a neck of no thickness in one position (a bar whose edge comes from inside exactly to a face, cut): found by the
  random test (seeds 6170, 6235), left as it is.
- Tests: tests/touch.rs. TOUCH_PAIRS, TOUCH_SEED: more random pairs; TOUCH_DUMP=<folder> writes them, `python3 -I ../../tools/check_touch.py <folder>` compares
  with OpenCascade. CADASTER_TRACE=1 prints every curve, part and class.
## A body and its mirror image (boolean_saddle.rs, 0.0.98)
`combine_crossing(&a, &b, Combine) -> Result<Change, Stop>`. For what `combine_touching` refuses as `Touching`, asked after it. It takes pairs of walls
that are TANGENT in a place and cross there in two curves (a saddle of the gap between them): two pipes of one radius whose axes cross, a vase with the
same vase twisted the other way. There the walls cross in the mirror planes of the section and in a whole section at every height where the two turns are a whole number
of lobes apart; where these curves meet each other, or the common outline of the foot, there is a saddle. Without any saddle: `Touching` at once.
- How: `saddles` (Newton steps from every near place to where the gap is level; one-sided differences where a wall ends; the gap there below SAME, bent up and
  down), each a spot that cuts the edges through it; `sections_from` starts curves in its four directions (`step_off`) and ends them there (`follow_to`).
  Spots, pieces, parts, classes, merging, tolerances and the proof are those of `combine_touching`.
- Never refused before, for the record: flat ends in one plane with crossing outlines (prisms turned about their axis), an edge through an edge.
- Refused: `LineContact` for EVERY cut across a saddle in the middle of the walls (two wedges touch in that point); `Pieces` for a cut that leaves several solids;
  `NearlySame` where the gap at the saddle is between SAME and CLOSE; `Touching` where the gap bends to nothing (a law whose turn stands still just there), and
  where two curves leave nearly the same way (below 0.04 rad), or where the walls cross at less than 0.02 degrees all about the saddle (a vase
  twisted by 0.1 degrees over 100 mm; 1 degree works); a whole section that is common just beside a flat end (some 0.00001 mm off).
- An edge that touches a wall just where the saddle is (a ridge under a flat foot) is no mere contact (`explain`). Where the slice cut out there is about
  0.001 mm3 and touches the ridge in a point, the mesher sometimes finds no triangles: refused (`Unsupported`, the result cannot be meshed).
- Speed: pipes 0.2 s; vases of 3 to 8 lobes 4 to 40 s, hollow ones with 8 lobes and 120 degrees some minutes (measured on a busy machine).
- Tests: tests/crossing.rs (volumes from the sections, apart from the kernel).
## Vases of two spirals (two_spirals.rs, boolean_saddle.rs, 0.0.99)
`combine_crossing_unless(&a, &b, Combine, &halt) -> Option<Result<Change, Stop>>`: `combine_crossing`, but `halt` is asked between its stages and before every pair of
faces (None: told to stop), and bodies without any saddle are taken too, so it may be asked FIRST: the others look at the same walls three times to say no (5 lobes: 4 s and not 20).
- `gone_back` (also in `combine_crossing`): a curve met in its middle whose beginning was skipped, because the walls cross there at less than FLAT, is
  followed back to that corner with the two walls changed over. Such pairs were refused before (`a curve that starts at a corner was not found`).
- `without_splits(&Outline)`: joints inside one arc go (an arc parted at the peak of a lobe stops the union). Two DIFFERENT arcs that meet at a peak stay as they are.
- `vase_hollow(&Outline, &Vase) -> Result<Body, VaseRefusal>`: the hollow of a vase with a wall as a solid. `hollowed(&outside, &hollow, top) -> Result<Body, Stop>`: taken
  out without a boolean; that it lies inside is the caller's to know. Proved: `check`, `check_read` at the precision of zero.
- `two_spirals_lean(&Outline, &Vase, &Vase) -> Result<(VaseLean, bool), VaseRefusal>`: the largest lean of the outside of the union. true: exact by the formula.
- Refused still: arcs centred on the axis; sections that coincide just beside (not at) a flat end.
- Speed, solid: 3 to 8 lobes 1 to 5 s, 24 lobes 50 s; with a wall twice that. Tests: tests/two_spirals.rs.
## Deleting faces (defeature.rs, defeature_way.rs, defeature_words.rs, 0.0.83)
`delete_faces(&Body, &[FaceId]) -> Result<Deleted, Stop>`; `face_of_edge(&Body, EdgeId)`: the fillet or chamfer that an edge borders. `Deleted`: `change` (as from
the booleans; `Meet { old, tool }` names two faces that are BOTH of the old body) and one `DeletedGroup` per connected group (faces, `swallowed`, change of volume, words).
- Method, local: the edges that run into the gap go on along the curve in which their two faces meet (`Way`), up to another such end or to the surface of a third face
  round the gap; there a corner stands and two new edges go on. At most three ways for the material at a corner; a search with the nearest hit first, every result proved.
  Outlines wholly in the gap: a hole's mouth goes; a border is paired with a face on the same surface (one face), with the curve in which both meet, or closes in
  the tip of a cone. No plug and no boolean: its walls would lie in the walls of the body, and the new edges have to be known for it as well.
- Only the named faces go. The exception (owner): a FLOOR (all its borders inner edges) - its walls grow into the material, to the faces round the gap or to the next face they
  meet, and what lies beyond the mouths in that floor goes too (`swallowed`).
- Proof, of the changed faces: `check_quick`, edges on surfaces, closed triangles, their content against the formulas, no crossing with any near face, one solid, hollows still inside.
- Refused: EdgeKind (the faces do not meet), Touching (something in the way, with the place; a tip outside), Pieces, Empty, Unsupported (a spline or screw face would have to
  grow; it may lose a whole outline, though). No seam for a whole ring torus; corners where the gap touches a face at one point only may be refused.
- Exact edges where `known_more` has one, else splines within 2e-7 (a leaning plane and a cone, two cylinders).
- Tests: tests/defeature.rs (volumes by hand, each body also through STEP). DF84_DUMP=<folder> writes the results with the volumes they should have.
### The ledge (defeature_ledge.rs, a child module of defeature.rs)
- `delete_faces` tries it first where a group is no floor and holds a flat strip with outer edges on one side and inner edges on the other (or a face that is not flat).
  The faces under it and over it are two ROWS. The new edge is a walk, no search: on one pair of faces along the curve of both surfaces up to where an edge of the lower
  or the upper row comes through; there that row goes on to its next face. Closed band: once round. Strip: from tip to tip; a tip is a face that goes past the ledge on both
  sides, an old edge between the rows, or an old corner (which may move with its two edges: `Gap::open`). An old edge between the rows with the ledge at both ends is a piece
  of the seam (`isle`).
- Where both rows turn near each other two mixed pairs of faces are possible: the one with the least added length of the old edges goes first (so every wall lies on one surface at
  every height), the other is kept. Over a smooth edge (a flat side and its round corner) the seam goes on smoothly and the nearest place is the right one.
- Tolerance: `SPOT` (1e-6; three of them make one corner), as in the search. Straight edges are made longer along the line of their two PLANES, not of their corners: the
  corners of a leaning pull may lie 8e-6 off. No new magic number but: 0.01 (an edge comes from above or below the ledge), 1e-3 (a smooth edge of a row), 6 (a change so many
  times larger than the least one is tried last), 0.05 (a narrow strip, only for words).
- `ledge_band(&Body, &[FaceId]) -> Vec<FaceId>`: all pieces of the same ledge: flat strips in one plane that touch.
- When the search fails a last try: any two faces round the gap as tips (`any_tips`): rings that a hole breaks.
- Words: `too_far` (which two faces stay apart, by how much, what ends first); defeature_hint.rs (what can be deleted instead; tried first).
- Not built: a wall that vanishes because its neighbours meet before it ends; free-form walls; a ring beside which one face would have to take over its whole border and meet
  another one inside of it (the broken rings of the spiky amphora).
- Tests: tests/defeature_ledge.rs: bands of 0.5, 0.05, 0.005 mm; 400 bands by chance (each side flush, touching, up or down), 72 with round corners, 40 stacks of 2 to 8 slabs
  with 3 to 10 sides; volumes by hand, through STEP.
## Moving faces (defeature_move.rs, 0.0.88)
`move_faces(&Body, &[FaceId], by) -> Result<Moved, Stop>`; `Moved { body, volume, what, beside }`. Faces, edges and vertices KEEP their numbers: the net of the body stays, only
surfaces and places change. What a new net would need (a face used up, an outline over another one) is refused.
- Meaning: a plane is an offset by the part of `by` along its normal; cylinder, cone, ball, ring go as they are. Several faces together: a whole feature travels.
- Method: every corner is followed in 24 small steps on its three surfaces (Newton; tangent pairs along their common edge; corners of closed edges on the curve of both faces), so that it
  takes the right one of several meetings. Edges between two moved faces are carried, the others are made anew from their two faces (`Way`).
- Proof as for `delete_faces`, and beside it: loops of a face do not cross, its holes lie in it, no face turned over, no crossing with near faces, one solid, hollows inside.
- Refused: NotPositive (nothing would change), Touching (used up, turned over, runs into, comes apart from a smooth neighbour: named), Unsupported (all faces; free-form and screw faces).
- Tests: tests/defeature_move.rs (volumes by hand). `ladder` (ignored; DF84_LADDER=<folder of STEP files>, MF88_DUMP=<folder>): every face of every body both ways; of the examples
  740 moves, all valid for OpenCascade with the volume the kernel says (worst 1e-7).
## Regular meshes of any body: patch_mesh.rs, regular_mesh.rs, regular_soup.rs (0.0.82)
- `Body::mesh_regular(&RegularAsk { chord, edge, grade }) -> Result<(Mesh, RegularMade), Refusal>`: closed, `face_of` and `edges` as elsewhere. `edge` 0: size / 30, flat
  faces size / 10. Refused (Unsupported) where a spline face cannot be followed or the result does not close; then `mesh_checked` may still do it.
- Lengths: on a face with main curvatures k1 >= k2 the side across is 0.88 sqrt(8 chord / (k1 + K^2 k2)), at most 0.7 / k1; along it K times that, K at most 1.75 (`LONG`), 1.35 on spline and
  screw faces; a body whose round faces would get more than 200000 triangles (`HEAVY`): up to 3.
  Every edge gets the least wish of its own bend, of the faces beside it in its direction, of narrow places (2.6 x the width) and short edges; `Field` carries these on
  with the slope 0.35 (grade - 1). Whole circles get 8, 10, 12 or 14 times a power of two pieces, so that neighbours fit.
- A face: first triangles of any shape from the older meshers between the border points; places of a net in the parameters of the surface (levels of half the step);
  then `patch_mesh::Work`: other inner points out, sides turned over, divided, drawn together, points moved. No chart is needed, each step keeps every triangle facing out.
- `tidy`: what is thinner than 0.8 chord (tips between two edges that meet nearly side by side, edges of a few micrometres) becomes one point. Vertices may go by that:
  `Mesh.edges` then names the point they became.
- The volume is held within 1e-3 of the exact one where that is known (the chord is made finer, up to three times).
- `middles_off(&Mesh)`: the largest distance of a triangle's middle from its face. `mesh_regular_but(ask, rough)`: some faces get any triangles (for vase_mesh_cut).
- `mesh_evened(&Mesh, ask)`: the same for a mesh without a body (screw_mesh, nut_mesh, made with 0.7 of the chord). `mesh_tidied`: only the last step.
- Not even: a tip of a few degrees between two edges ends in one slender triangle (aspect up to 9); strips narrower than the chord are drawn together.
- Tests: tests/regular_mesh.rs. REGULAR_FILES="a.step" REGULAR_OUT=<folder> `cargo test --profile work --test regular_mesh files -- --ignored --nocapture` measures STEP
  files; `faces`: triangles per face before and now. CADASTER_TRACE=1 names every face with its numbers.

## Many tools in one pass, and the near proof (boolean_many.rs, boolean_proof.rs, 0.0.89)
Takes: `cut_all(a, tools, Proof::{Near, Whole})`: a body and any number of tools, faces of every kind that `combine_any` takes, tools that go through each other too.
Gives: `CutAll { change, left, passes }`: the body without the tools that could be cut, `Source` counting through all tools as in `cut_many`; `left`: the tools it could not
cut and why (the body is not cut by them). An error when none could be cut. `proved_whole(body)`: the volume, or what is not sound (`Proof::Whole` and an export ask it). `combine_any_after`: `combine_any`
for a caller whom `combine` refused with `Unsupported` or `Touching`; the older way is not asked again.
How: body and tools side by side in one list; near faces from trees over boxes and triangles (two tools only where they meet inside the body); curves of every pair of bodies by `Engine::curves`,
unchanged; points where three bodies meet found on each of the three curves apart (three times the same point, or the pair waits); a piece of an edge or curve stays when it is outside
all other tools (and inside the body when it is one of the tools); outlines follow from the pieces, for at every new point one way goes in and one goes out of each face.
A tool that clashes with another one waits for the next pass; a heap that is refused as a whole goes in halves.
Refused (in `left`): what `combine_any` refuses, faces that lie on each other, a tool after which the body falls apart or is nothing. Nothing is decided nearer than 1e-5 mm.
Tests: tests/boolean_many.rs (against one after the other; 1560 random heaps with `--include-ignored`), tests/boolean_any.rs `near_on_mixed`, boolean_many.rs `the_near_proof_refuses_a_spoilt_result`.
What the near proof does not see: docs/speed-booleans.md. Speed: 40 crossing tools 0.4 s (one by one 19 s), 400 tools 7 s.
Made visible inside the crate for it, not changed: `Engine::{curves, cut}`, `together`, `tris_meet`, `changed`, `unproven`, `Flock::hits`, `fans_at`, `skins`. `boolean_any.rs attempt` skips the older way when `combine_any_after` says so.

## Many tools joined or shared in one pass, and a proof that can be stopped (boolean_both.rs, boolean_behind.rs, 0.0.90)
Takes: `fuse_all(a, tools, Proof)`: a body and any number of tools. `common_all(a, tool, Proof)`: a body and one tool.
Gives: `fuse_all`: `FuseAll { body, left, idle }`: `left` = tools that could not be joined (flush, only touching) and why, `idle` = tools that lie wholly inside. `common_all`: the body, or the error.
How: a fused with tools = a room without (the room without a, and without the tools); a in common with t = a without (a room without t). `cut_all` does the work and the proof.
`proved_whole_unless(body, stop)`: `proved_whole` that asks `stop` between its parts; `None` when it was stopped, else the volume or `Unsound { stop, at }` with the place.
Tests: tests/boolean_many.rs, 424 random heaps against `combine_any` one after the other: the same body, none refused by the whole proof.

## Curves in outlines (span.rs, curved.rs, step_swept.rs, turned_conic.rs, 0.0.92)
Takes: `Side::Curve(Span)` in an outline; `Span { degree, p, w }`: one rational Bezier piece of degree 1 to 3 (`line`, `cubic`, `conic`, `ellipse`). `meets(a, b, eps)`: where two of them cross.
Gives: `prism` and `revolve_outline` make spline surfaces from them: exact, one wall per smooth curve (a closed smooth curve: two halves). `Body::edge_spans`: an edge of a body as spans in a plane.
The seam of a turned body lies at an odd angle (`SEAM`), so that it is not in a plane a part is likely to be cut by.
Proof inside: `check`, `check_read`, volume against the formula of the outline, two closed meshes; else an error and no body.
STEP: a turned curve is a SURFACE_OF_REVOLUTION, a pulled conic a SURFACE_OF_LINEAR_EXTRUSION over a TRIMMED_CURVE (ELLIPSE, PARABOLA, HYPERBOLA), else over a B-spline. Read back to the same surfaces.
Plane with a paraboloid or ellipsoid of revolution: `turned_conic.rs` gives a `Circle`, `Ellipse` or `Parabola`, not a spline.
Refused: a curve in `twist`, in leaning walls and in the helix (`Unsupported`); a curve that crosses the axis or itself.
Beside a tip the angle turns by a third of a turn within a hair: `Skin::level` (boolean_any_trim.rs), `trace` and `settled` (spline_face.rs) seek the foot anew there. Tests: 80 places of a tip within 0.06 mm of a plane.
Changed for it: `Carrier::level` (fillet_general_path.rs) seeks the start of the ball anew after a jump (rims that run all round).
Tests: tests/curved.rs, span.rs.

## Loft (loft.rs, loft_match.rs, 0.0.95)
Takes: `loft(&[Section], &LoftAsk)`. `Section { outline, origin, x, y }`: one closed outline on a plane in space. `LoftAsk { between: Joining::{Smooth, Ruled}, by_length, ties }`.
Gives: `Loft { body, fitted, walls, rails }`; `LoftStop { why, section, text }`: the section it is about (from 0) and the reason in words.
Matching (loft_match.rs): a section is a ring measured by its length, seen in its own box (-1 .. 1; the axes turn as little as they can from plane to plane). Corners of neighbours are paired in order at the
least cost (distance, corner outwards or inwards), a toss-up is no pair, the rest goes by proportion. Every corner of every section gives a track through all sections.
Walls: along the section exactly, when each section has one curve there and all can be brought to one degree and one row of knots; else pieces of degree 5 by the length, within 1e-8 mm. Across: degree 1, or a
C2 cubic with not-a-knot ends (three sections: a parabola). A section edge is always the exact line, arc or curve. Flat walls are `Plane`, coaxial arcs in straight walls `Cylinder` or `Cone`.
Proof inside: `check`, `check_read` 1e-7, two closed meshes, no two triangles without a common corner run through each other (`crossing`), volume against an integral over the walls as they were made.
Refused: under 2 or over 200 sections; a plane along the way; a way that runs back; corners within 1e-4 mm of each other; walls through each other.
Not there: a section that is a point, holes in sections, end directions, guides, closed rows.
Speed: a hull of 7 stations 0.1 s. Tests: tests/loft.rs (formulas, 8 x 8 kinds of sections, 120 random rows); LOFT_DUMP=<folder> writes every body as STEP.
Opened inside the crate for it, not changed: `Part`, `Kind`, `Strand`, `parts`, `area` of curved.rs.
## The table of the magic numbers (numbers.rs, 0.0.96)

Every threshold that decides "equal", "zero" or "parallel", stops an iteration or guards a division is an entry of `numbers.rs`, grouped class . meaning . place, with a comment for its meaning. The code reads it with `num!(class.meaning.place)` (no `use` line is needed: `numbers` is the first module of lib.rs); a constant declared as `numbers::DEFAULT.…` holds the starting value only, so code that must follow a changed number reads `num!`, not the constant. `numbers::NOW` holds the values that count, `numbers::ENTRIES` lists them, `numbers::set(name, value)` puts one in. A read is one relaxed atomic load (on x86-64 an ordinary load), no lock. The solver (crates/sketch) has its own numbers.rs with the entries it reads; the program puts a number into both. The values are one set for the whole process: a test that puts in another value changes it for every test that runs beside it.

Since 0.0.97 counts are entries too, read with `int!(class.meaning.place)` (with `, usize` where the type is not inferred). A count that is also a divisor (`(0..=n).map(|k| k / n)`) must read the same entry in both places. A constant that sizes an array stays a plain constant: it cannot be set. `tests/bare_numbers.rs` fails on a new floating literal that looks like a tolerance in kernel or sketch sources; `tests/bare_numbers.allow` lists, file by file and with exact counts, the literals that are none. It does not see whole numbers, the app, or a factor of 0.5 or more that is only multiplied by.


## Vases on curves (section_curve.rs, 0.0.96)
`vase`, `wall_lean`, `reach`, `vase_mesh`, `vase_mesh_cut`, `vase_skin`, `vase_surface_distance` take sections with `Side::Curve`. A side that is a curve is kept as `k C + d N` (`Bend`: scaled by k, moved by d to its left),
which is linear in both like the rest of a vase. Outside the wall holds the curve exactly; inside it is followed by splines of degree 5 within the tolerance (`Bend::followed`).
Refused: as before, and WallCorner for a wall beside a corner with a curve that is turned inwards, or beside any sharp corner with a curve when the radius changes; `inset` of an outline with curves (moved, it is no curve an `Outline` has).
Tests: tests/vase_curves.rs (42 vases against slices).

## Sweep (sweep.rs, sweep_path.rs, 0.0.96)
Takes: `sweep(outline, holes, pieces, closed, up, keep)`: the outline in (right of the path, up), a path of `PathPiece::{Line, Arc, Curve}`. `Keep::{Square, Upright}`.
Gives: `Swept { body, walls, fitted, flat, closed, corners }`; `SweepStop { why, at, text }`.
Paths: `Body::path_along(edges)`, `path_of_sides`, `path_of_lines` (a drawing in any order), `in_order`, `round_corners`. `path_crossing` + `profile_at`: a profile that was drawn on a plane across the path.
Frames: flat path: its normal is up. Upright: up is fixed, the path is walked as seen along it. Square in space: least turn (double reflection), what is left over of a closed path spread along it.
Walls: along lines and arcs of a flat path `Plane`, `Cylinder`, `Cone`, `Torus` or a pulled spline, exactly; else the outline exactly times splines of degree 5 along the path; beside a sharp corner a spline of degree 5 both ways, within 2e-8 mm.
Corners: a point that stands l to the left goes along the path moved by l; J(l) is where the moved paths of both sides cross (Newton; a curve goes on beyond its end). In an upright sweep the height goes by the same parameter for every l,
so both sides reach the corner at one height; near a corner of a climbing path the section therefore stands a little askew.
Proof inside: `check`, `check_read` 1e-7, two closed meshes, `crossing`, volume against the fine mesh.
Refused: a bend tighter than the profile reaches inwards; pieces too short between corners; corners over 149 degrees; a corner in space with `Square`; steeper than 84 degrees with `Upright`; holes on a closed path; helices.
Tests: tests/sweep.rs (Pappus, half an ellipse with its chord, a spring, a lip fused to a lofted hull).
Opened inside the crate: `Ring`, `sweep_of` (loft_match.rs), `form`, `crossing` (loft.rs), `checked`, `holds` (curved.rs).

## Nets of triangles and distances (net.rs, net_tree.rs, apart.rs, 0.0.97)
Takes: `read_stl(bytes)` -> `Net { points, triangles, empty }` (binary or text; corners with the same numbers are one point). A net is no body.
`Net::section(o, x, y, below)`: closed and open lines in a plane; points in the plane count as above it (`below`: as below), so every line is well defined; closed lines run counter-clockwise round the material.
`NetTree`: `nearest`, `outside` (normals of corners weighted by angle), `nearest_pair`, `near_pairs`, `spread` (even places), `off` (one net against another: farthest, mean, part over a tolerance).
`apart(a, b)` of `Thing::{Point, Edge, Face, Body, Net}`: the smallest distance. The triangles give the pairs of faces that may hold it; from there a place walks to its nearest place on the other thing and back, a steady walk is carried on to its limit. `within` 0: exact but for rounding; else a surface could only be followed by its triangles.
`extent(body)`: the exact box along x, y, z. Tests: tests/net_apart.rs (formulas for boxes, cylinders, a ball, an ellipse).

## Offset, shell, rounds over corners (outline_offset.rs, offset_body.rs, fillet_over.rs, 0.0.98)
`offset_lines(lines, by, Beside::{Around, Left, Right}, OuterCorner::{Round, Sharp})`: lines and arcs (`Drawn2`). All pieces beside them, arcs round corners and ends are laid down, cut where two meet, and stay where nothing drawn is nearer than `by`; what stays closes to `Loop2 { outline, inner }`. Curves are refused.
`thickened(body, by)`: every face goes by its distance along its normal. Faces, edges and corners stay what they are; edges between smooth faces go along the normal, others are found anew (exact form or followed). A round whose radius is used up and narrow faces that turn over are deleted first (`delete_faces`). Refused: spline and screw faces, smooth neighbours with different distances, more than three faces that do not go through one point. Proof: `check_face`, `crossing`, `proved_whole`.
`shell_skin(body, open, thickness, outwards)`: the other skin of the wall (cut it out, or the body out of it); the wall is measured to be nowhere thinner.
`roll_over(body, edges, Over::{Round, Chamfer})`: bars with the section of the round, one along every chain of edges with a common face (`sweep`, mitred), longer past free ends, short edges between outer corners left out; cut out of the body. Outer edges, straight or arcs, one angle along a chain. Refused: a step left behind, material in the way past an end, more taken away than lies beside the edges. `along_small_corners(body, edges, limit)`: the edges a chain runs on into with small corners.
Not made: a round (torus) over an arc whose chain has corners: the cut finds the torus "nearly the same" as the flat face it touches.
Tests: tests/outline_offset.rs, tests/offset_body.rs, tests/fillet_over.rs.

## Strokes pulled with a draft (ridge.rs, stroke_net.rs, stroke_roof.rs, 0.0.99 pre 1)
`to_ridge(outer, holes, height, degrees) -> Option<Ridged { body, height }>`: an outline all of whose walls meet at one distance: the net of lines there is the ridge. `leaning` ends in a flat top or a single ridge only.
`to_roof(outer, holes, height, degrees)`: the outline of strokes of one width with round ends. The middle lines are found again (`strokes_of`: every side goes inwards by the half width, gaps under crossing strokes are bridged, ends go on to the next stroke; the pen along them must give the outline back). The section at every height is the same strokes with a thinner pen; between the heights where its corners change each corner runs along the conic of its two walls, at a change corners end and begin in one vertex. Walls that come out only higher up (the stem beside the bowl of an n) are found this way. None: no strokes, or a body that `proved_whole` does not accept.
Both give planes and cones; edges are lines, arcs and conics (`lean::conic`).
Not made: a neck between two separate strokes that breaks on the way; mixed widths.
Tests: tests/ridge.rs, tests/roof.rs (volume against the area of the strokes at 400 heights). Every letter of the font of the app at 2 widths, straight, 10 and 30 degrees, new, added and cut (2772 bodies) is valid in OpenCascade.
## A closed mesh as a body (recognise.rs, 0.0.99 pre 1)

`recognise_net(&Net, &NetAsk) -> Result<Recognised, NetStop>`: a closed net of triangles becomes one body (or several) with flat N-sided faces.

- **Asked**: `kinds` (`NetKind::Flat`), `angle_deg`, `within` (mm), `shell` (`Only`, `One(n)`, `All`). **Given**: per solid the `Body`, the volume of the net and of the body, `off` (how far a corner of the net lies off its face), `gap` (how far a corner of the body lies off one of its faces).
- **Stages**, each a function of `recognise_stages`: `shortest_numbers` (0.1 and not 0.100000001490116), `weld_near`, `find_twins` (closed? else `NetFaults` with every hole as data), `turn_caps`, `part_shells`, `group_solids` (hollows by winding number), `claim_flat`, `trace_outlines`, `lay_points`, `keep_corners`, `settle_points`, `flat_triangles`, `net_crossings`, `flat_body`.
- **Corners where more than three planes meet** (a ball of quads): points and planes give way together, least squares by conjugate gradients on "every face stays flat"; planes along x, y, z are held. Where that cannot be done to the last digit `gap` says what is left (never more than the file itself is rounded, in what was tried).
- **Finely curved walls**: regions that were flat only within `within` and do not fit together are taken again as flat as the digits of the file (`take_back`).
- **Refused** (`NetStop`): open, crowded or turned sides, triangles without a height that nothing takes up, several solids (when one is asked), a loose hollow, a surface that touches itself in a point, crossings (all places, 1000 at most), a region without one outer border. Proved before it is given: outline of every face simple, no two faces meet but in their common edges and corners, `check_quick`, volume.
- **Another kind** (cylinders, rounds, chamfers): a finder like `claim_flat`, asked before it, that takes triangles and adds a `RegionKind`; the stages up to `trace_outlines` stay as they are.
- `net_trouble(&Net)`: all faults and crossings of a net. `flat_bytes`, `flat_from_bytes`: a body with flat faces and straight edges as bytes and back; the planes are fitted again from the corners.
- **Time** (225,000 triangles, 2 cores shared with other work): 3 to 11 s; numbers under `relative.degenerate.recognise_*`, `relative.factor_on_tolerance.recognise_*`, `steps.retries.recognise_*`.
## The precision of zero and the numbers of a model (0.0.99, src/numbers.rs, src/zero.rs)
- `numbers::now()` is the table that counts for this thread: that of the program (`NOW`), or while a `Scope` lives the one of a model
  (`Numbers::made(zero, own)`, one kept for every different set, about 10 KB). `num!` and `int!` read through it. A scope cannot reach another
  thread, and it ends with its block, also at a panic.
- `ZERO` = 1e-5 mm, `ZERO_LEAST` 1e-6, `ZERO_MOST` 1e-3. `DERIVED` lists the entries that follow from it: value = zero x factor, at least the floor:
  snap, band, touch_same, close x 1; near x 1 (at least 2e-6); apart x 10; the cells of the vertex pool x 2 (a cell must not be smaller than the
  snap length, or neighbours are missed); the uncertainty of a STEP file x 1. NOT derived: solver stops, guards, angles, parameters, chords, counts.
- `SAME` = `CLOSE` = zero leaves no refused band of distances. `NearlySame` remains for one thing that is the same in one place and not in the
  next (an edge that runs beside another one at 0.9 and 1.1 times zero).
- `zero.rs` writes down what was joined: `joined_so_far() -> Joined { places, gap }`, `joined_again`. The proof of a result allows a corner to stand off
  its face by the largest gap that was closed, and a volume to differ by a layer of that thickness: nothing joined, nothing allowed.
- What lies in the middle of a piece is judged finer (`boolean_sample` 1e-7 and 4e-7, not derived): a strip just wider than zero has its middle only half
  of that from its edges. With the joint length there, flat overlaps of 1 to 2.4 times zero were refused.
- `zero::slack()`: how far an end of a curve may stand off its place = the largest gap REALLY closed in this boolean, at least 1e-6. The order of
  edges round a corner and the check of plain curves use it, not zero: a cut that leans by 0.001 degrees is seen as sharply as before.
- Open cases, smallest examples (height 20, `radius_at 0 15 20 15`, twist 20 and -20, united):
  - outline `poly points 14 3 arc -14 3 around 0 -7.5 left arc -14 -3 around -10 0 left arc 14 -3 around 0 7.5 left arc 14 3 around 10 0 left` unites (14 faces);
    with its two small arcs split at (15, 0) and (-15, 0) it is refused ("a curve that starts at a corner was not found"). At the peak both walls are
    tangent at the bottom, and there the two walls have only a wedge in common, whose tip is a corner of both: `level_place` finds no saddle there
    (it looks to both sides), so the curve in the mirror plane has no start. A saddle at a corner is what is missing.
  - `poly points 12 9 arc -12 9 around 0 0 left points -12 -9 arc 12 -9 around 0 0 left` is refused: the arcs have their middle on the axis, the twisted walls
    lie in each other over an area with different nets of control points (`between_surfaces` compares nets only).
- Not joined at any zero: contact along a line or at a point (`LineContact`), walls that lie nearly in each other over a stretch (`Touching`).
