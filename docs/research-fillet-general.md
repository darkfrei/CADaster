# The general fillet: design note (2026-12-22, round 3: 2026-12-23; src/fillet_general*.rs, fillet_chain.rs, fillet_all.rs)

Task: round the edge between ANY two surfaces with a ball of radius r. Method: docs/spec-fillets.md
(offset both faces by r, their meet is the path of the ball's centre, the ball sweeps the new face).
Clean room: textbook mathematics only.

## 1. Offsets, without ever building them
For every surface kind the kernel can tell, for a point p, the SIGNED DISTANCE to the surface and the
unit normal at the foot of p. The offset by d is then simply "all points at distance d", its normal is
the same normal, and its point over a foot q is q + d n. Nothing has to be built.
| kind | its offset by d | distance and normal |
|---|---|---|
| plane | plane | closed form |
| cylinder R | cylinder R + d | closed form |
| cone | cone, same angle, moved along the axis by d / sin(half angle) | closed form |
| sphere R | sphere R + d | closed form |
| torus R, a | torus R, a + d | closed form |
| spline | NOT a spline (the normal has a square root in it) | foot by Newton steps, from the last foot |
| screw | refused | - |
Folds: with k a main curvature of the surface (counted so that a ball lying in a hollow has d k < 0), the
offset is stretched by 1 + d k. At 1 + d k <= 0 it folds: the ball is larger than the hollow. That
number is looked at at every touch point.

## 2. The path of the centre
Points with distance d1 from the first and d2 from the second surface (d = -r inside the material
at an outer edge, +r outside at an inner one). Direction: n1 x n2.
Closed forms: a LINE for plane/plane, plane/cylinder along the plane, cylinder/cylinder with parallel axes;
a CIRCLE for all pairs with one common axis (plane square to it, cylinder, cone, sphere, torus), for
sphere/plane and sphere/sphere always; an ELLIPSE for plane/cylinder at a slant and
for two offset cylinders of equal radius with crossing axes (two ellipses); another conic for plane/cone.
Everything else is a curve of degree 4 or more, or no algebraic curve at all (splines).
The general way: MARCHING. Start: the ball of radius 0 on the edge, blown up to r in steps in the plane
square to the edge (so the right branch is taken). Then steps along n1 x n2, each brought back by
Newton onto both distances and the plane square to the step (1e-13 of the size). The step is
halved when a direction or a normal turns by more than 0.06 rad. A closed path ends in its start point;
an open one goes on until the whole section is behind the end face.

## 3. The fillet surface
A canal surface: in the plane square to the path it is an arc of radius r about the centre c from foot
p1 to foot p2. Across, that arc is EXACT as a rational quadratic: p1, m, p2 with weights 1, w, 1, where
w = cos(half the arc angle), m = c + (a1 + a2) r / (1 + a1.a2), a = unit directions to the feet. Along the
path the four curves p1, w m, w, p2 are fitted. So the face is one rational spline surface,
`Surface::Spline`, degree 2 across; its two borders ARE the touch curves, so border and edge are the same
curve to the last bit. Along the path the kernel carries every degree up to 12.
Where the path is a line the face is a `Cylinder`, where it is a circle about the axis of both touch
circles a `Torus`: exact, no spline.
Edges: `Edge::Spline` (touch curves and slanted ends), `Edge::Arc` (seam, square ends), `Line`, `Circle`.

## 4. Tolerance and the real error
`tolerance` (mm; GENERAL_TOLERANCE = 1e-6, never more than radius / 1000) is the largest distance allowed
between the fitted face and the true canal surface, measured, not estimated: between the points used by the
fit the true centre nearest to the fitted section is found again by Newton, and compared are | distance
to it - r | over the arc, the distance of the touch curves from their faces, and the angle between the
normals of the fillet and of the face along the touch curves (at most 0.05 degrees; found: under
0.0004 at the default). Where it is too large the piece is halved (at most 400 pieces, else FilletTolerance).
What the kernel allows for the new face: `check` is about topology only; the geometric check (`check_read`,
`trimmed`) is asked with max(gap the old body has, 20 x tolerance, 1e-7 mm), so 2e-5 mm for a clean
body. A STEP file with the body must state at least that uncertainty.

## 5. Ends
Closed edge: no ends; the face has a seam (one arc) as every closed spline face of this kernel.
Open edge: each end runs into one face, flat or round (round 3), at a vertex of three edges. The path runs on
beyond it, and the end face gets its meet with the swept surface as a new edge (an arc when square to a flat face, an
arc of an ellipse for a cylinder at a slant, else a spline of degree 5 within the tolerance of both surfaces). The two edges beside the end are cut back (their curve stays, the vertex moves).
The end face may look either way: the end of the part (it loses the piece of the section) or a floor on which
the edge comes down (it gains it: the same edges in the same order, only the sign of the plane is turned).
A round end face is asked for its signed distance and normal only, as every other face (section 1), so a cylinder, cone,
sphere, torus or spline face are one case. The steps of the path are then at most a quarter of its smallest radius of
curvature (else a small hole is stepped over). A fillet wider than the wall is deep never gets its whole section
behind it: EdgeEndCurved or EdgeEndSlanted. Where the outline of the end face turns away from the fillet it grows along its
own curve (a line, a conic; warning FlatEnd); a spline ends at its vertex (NeighbourTooShort).

## 6. Proof
The room between old edge and fillet is integrated on its own, from the true surfaces, in the
sections square to the path (the area element at distance q from the centre is stretched by
1 - q (direction . curvature of the path)). Old volume +- room must be the new volume, within
the error of the integral + 1e-6 of the room + (measured error of the fit) x (area of the fillet) + slits.
- The integral goes from node to node of the path (its cubics are smooth only between them) and, across,
  in the tangent of the angle from the foot, the sector of the ball taken off in closed form. Before (even
  steps, angle itself) it was 4e-6 wrong at an edge of 12 degrees, with an error estimate that did not
  see it: found by the closed form of section 7. Now 1e-12.
- The change of volume is the sum over the CHANGED faces of both bodies, measured from a point near the fillet (a slit counts with its
  distance from that point); the others cancel, with their errors and
  slits (round 3; before, the error of a spline face far away could hide the room).
- Across, the rule is made finer (12, 24, 48 places) until it settles: at a sharp edge on a round face 12 were not enough.
- Slits: read bodies have edges that lie off their faces (1e-3 mm is common). `volume_measured` leaves the
  slits open, and its own bound for them was larger than many a fillet. If the plain volumes do not
  agree already, `volume_closed` of both bodies is compared: the slits are closed there, and an edge off its
  faces by g moves the volume by about its length x g^2 only (allowed: ten times that for the edges
  that were cut; over 1 % of the room: EdgeLoose).
- Besides: `check`, the reader's geometric check, distances of the ball from both whole faces, no other edge or
  face in the room, two meshes closed.

## 7. How it was tested
Closed forms, none of which knows the path or the splines:
- Pappus for coaxial circles (1e-12), the prism area for a shaft with a flat (1e-9), rings for its rim (1e-11).
- STEINER for convex bodies with one edge: the body with a ball rolled everywhere in it is the body moved in by r
  (again two faces of the same kinds) blown up by r: volume V + r S + r^2 M + 4/3 pi r^3 (M: integral of the
  mean curvature), less what the ball leaves at the tips of cones. V, S, M are sums over the edge alone. Used
  for a cone cut off at a slant, two cones with skew axes, a slice off a ring: room right to 4e-12 of itself.
- Spline faces have no closed form: two tolerances (1e-4, 1e-6), the body's own volume against the room,
  2e-7 of the room.

## 8. What is refused, with its kind
| kind | what it is |
|---|---|
| EdgeSmooth | the faces run into each other without a corner; the seam of a closed face |
| EdgeAngle | smooth at some place only (under 1 degree), or the corner dies out at the end |
| EdgeTurns | outer edge here, inner edge there |
| EdgeRunsOn | the edge runs on smoothly into the next one, and the chain is not named (`fillet_edges_general`, or `chain` = false), or cannot be followed: the faces of one side meet in a corner of 0.1 to 3 degrees there, their feet lie farther apart than the tolerance, or the joint leans over a whole link |
| EdgeEndCrowded | more or fewer than three edges at the end; in a joint: an edge that does not lie between the faces of the two links |
| EdgeEndCurved | the end face is a screw face, or a round one too small for the fillet to end in |
| EdgeEndSlanted | the path runs along the end face (under 3 degrees), also where only the ball does so |
| EdgeLoose | slits along the edge too wide to prove the volume |
| FilletFolds | the ball is larger than a hollow of a face: the offset folds, sections of the room cross |
| FilletPath | the path stops, or the feet come together or stand opposite each other |
| RadiusTooLarge | the ball reaches another edge of a face, or the fillets of both ends meet |
| NeighbourTooShort | an edge beside the end is used up |
| FilletTolerance | more than 400 pieces |
| FilletBlocked | another face stands in the room |
| FilletUnproven | made, but a proof did not hold: a fault of the code or of the file, to be looked at. Known: a knife edge (under about 20 degrees) on a hollow or bulging face, where the centre does not see the whole room |

## 9. What the kernel's splines could not carry
One surface with a break inside in its direction is fine, but a fillet whose path has corners (a face with a kink)
needs several faces; not done. A path over a spline face of degree 3 is smooth only between the knots of
that face, so pieces are many (140 to 270 instead of 30 to 90) and the order of the fit is lost there; the breaks could
be put on the knots. Rational curves are not used for the touch curves: they are plain splines of degree 5.

## 10. Several radii in one corner (first note; put right in section 11)
The older idea was: the bigger radii run through, the smallest rolls along the finished fillet, "no new surface". That is only
half true. After the largest fillet (R1, along edge 1) has run out through the end face, the outline of that face is
edge 2, the arc of the fillet, edge 3, and these three run into each other WITHOUT a corner, at any angles between the
faces. So edges 2 and 3 and the arc are one chain, and a chain has one radius. Exact and possible today: (R, r, r)
with r < R. Not possible with a ball of one size: three different radii.

## 11. Round 3: one entry point, chains, corners

### 11.1 Entry point and ids (src/fillet_all.rs)
`fillet(body, edges, radius, tolerance)`; `fillet_with(.., chain)` tells also which edges were taken, what was measured, and at
which edge a refusal was found (`FilletRefusal { why, edge }`). Order of work: the edges that stand alone go to the exact
function together; if that refuses, those it takes one by one go there together and the rest to the general one, one after
the other, each proved against the body before it.
Ids, the same in both functions:
- Every old face, edge and vertex keeps its id; new ones stand behind them. (One exception, exact function only, told by the
  warning FaceUsedUp: the old id of a used up face then names the fillet.)
- A rounded edge becomes the touch curve in one of its two faces, its vertices the ends of that curve. Which face: for an open edge
  its first one (it walks the edge forward). For a closed edge the flat one if only one is flat, else the first. For a
  chain one SIDE of it: that of the first face of its edge with the lowest number; for a closed chain the flat side if only one
  is. It does not matter which edge of the chain was named, nor in which order: the result is the same body.
- New, in this order: the vertices of the other touch curve; its edges (they run the same way as the edges they come from); the edges
  across (ends, joints, seam); the fillet faces, one for each edge.
- Before round 3 the general function kept a closed edge always in its first face; the exact one in the flat one. Now alike:
  tests/fillet_chain.rs compares both number for number (18 edges).

### 11.2 Chains (src/fillet_chain.rs, `tangent_chain`)
An edge belongs to the chain when it goes on from the last one without a corner (0.2 degrees), has a real corner between its own
faces, and on each side either the face goes on or two faces join in ONE edge that ends in the vertex.
- The joint. Where a face goes over into the next one along a crossing edge, the ball stands with its foot ON that edge. One unknown: the
  place on the edge; from it go up the normal by r, and ask that the distance from the face opposite is r. If
  both sides change, both must give the same ball (else EdgeEndCrowded: a third piece would lie between, with the old face on one
  side and the new one on the other; not done). If neither changes (a circle in pieces): the ball blown up from the vertex.
- Each link is an open path cut off exactly at its two joint balls; the section of the ball there is one arc for both faces.
- Each link has its own ball in the joint, reckoned with its own faces; both feet lie on the crossing edge. Where the old faces are smooth
  there the two balls are one. In files whose faces meet at a hundredth of a degree they stand r x that angle apart (allowed: twice
  the gap the body has, 4e-5 mm for a clean one; more: EdgeRunsOn). With ONE ball for both, one foot fell beside the end of
  its face by 5e-5 mm, and the measure of the body was wrong by 3 % of the room: found by the proof, checked by the outside judge.
- The proof is one for the whole chain: rooms of all links added up against the change of the body. Rooms of links that do not follow
  each other must keep clear; the ball of a link must not reach into the faces of the next ones.
- LEANING joints. The section of the ball at the joint holds the foot, but not always the old vertex: a round corner under a slanted
  roof. Between the section through the vertex and the joint a section has its foot on one wall and its corner on the
  next. The room there is integrated in three parts (wall, next wall, roof) with the break where the crossing edge goes
  through the section. Without it the volume was wrong by more than the proof allows (it did refuse). Not done: a joint that leans into the slanted end of a
  very short link (FilletUnproven).
Closed forms used (r the radius, k = 1 - pi / 4, room = what is taken or added):
  straight pieces at a square corner: k r^2 x length; a whole turn of corners of radius c, by Pappus:
  2 pi [r^2 (c -+ r/2) - pi r^2 / 4 (c -+ (r - 4 r / 3 pi))], - where the room lies inside the circle (rim of a boss, floor of a pocket),
  + outside (mouth of a pocket, foot of a boss). Slot, rounded rectangle, pocket, boss, open chains, S bend: right to 1e-8 mm3
  or better. A circle in 2, 3, 4 pieces, with one wall or a wall for each: the whole circle to 1e-9. Leaning: a slanted pin
  in pieces against the same pin whole: 4e-6 of 84 (the tolerance of the splines).

### 11.3 Ends in round faces
Tested on a straight edge that ends at a hole, a boss, a groove, a cone, a leaning pin, an older fillet, and one that comes
down on the cone of a pocket: against the integral of the nook r - sqrt(r^2 - (r - x)^2) times the length of the edge at the depth
x: right to 1e-7 of the room or better (what the comparison itself is good for).

### 11.4 Corners: what to build, in this order
Terms: edges e1, e2, e3 in one vertex between faces F (e1, e2), G1 (e1, e3), G2 (e2, e3).
1. THE ODD ONE OUT, equal or different radii. Two outer edges and one inner one (or two inner, one outer): round the odd edge first; it runs out
   through the face opposite and leaves an arc there; the other two and that arc are one chain. The arc bends the other way, no
   ball is too large for it, so ALL radii may even be equal. Works today in two calls (test `odd_one_out_then_the_chain`,
   closed form); to do: let one call order the edges so.
2. (R, r, r), all of one kind, r < R: the same with the largest first. Works today in two calls (`rim_over_a_fillet`). To do: the order.
3. THREE EQUAL, all of one kind: one ball touches all three faces (Newton on three distances). It is the joint of all
   three fillets: each path is cut off at it with a square end (as at a joint). New: a station of three links; a sphere face with
   three arcs; the old vertex goes to the touch point in the face of the lowest edge's first side, two new ones. The room of the corner
   is seen whole from the centre: the integral of (q^3 - r^3) / 3 over the solid angle between the three arcs, over the three
   faces; closed form for a box corner: r^3 (1 - pi / 6). Any angles, also curved faces.
4. TWO OF THREE, equal radii, the third edge stays sharp: the two swept faces meet in a mitre that runs from the
   point where their touch lines cross (in F) to the third edge. In a square corner, or whenever both reach e3 at the same height, it
   is a plane curve: each ends at the plane between them (an end wall that both share). Otherwise the higher one must
   run on through e3 into the other face: refuse at first.
5. DIFFERENT RADII on e2 and e3 (10, 20, 30): the largest first, then a ball that CHANGES its size along the arc of the first fillet,
   from r2 to r3. New mathematics, and all of it: the path of points at distance r(s) from both faces; the sections lie on
   the characteristic circle, moved from the centre by -r r' and with the radius r sqrt(1 - r'^2), not in the plane square to the path; the
   room integral in those sections; a law r(s) with r' = 0 at both ends (so that the faces on both sides are met smoothly),
   for example r2 + (r3 - r2)(3 x^2 - 2 x^3) (smooth in the tangent; the curvature jumps as at every fillet anyway). The fit (rational quadratic
   across, degree 5 along) stays as it is. Then the table of rows is: sort by radius, largest first; each next edge takes the arcs
   that lie on its chain; where two rows meet over an arc the arc gets the law.
To refuse, by name: more than three edges in the vertex; an arc of the first fillet shorter than about 2 |r2 - r3| (r' would come near 1:
no canal any more); r2 >= R1 with all of one kind (the offset of the first fillet folds; the order prevents it unless two are
equal: case 3 or 4); a radius that uses up an edge between two corners; a third edge that is smooth.

### 11.5 The ladders after round 3
See docs/fillet-ladder.md, second part.

## 12. Chamfers by the same road (2026-12-23, src/chamfer_edges.rs)

### 12.1 What is measured
A chamfer has no ball, so there is no path of a centre and no offset: the path is the edge itself, the points at the distance 0 from both
faces (`Pair::meet` with d = 0). In the plane square to the edge a leg is measured off ALONG each face (its section curve there, by arc
length); the chamfer is what the straight line between the ends of the legs sweeps. On flat faces, cylinders and cones about
the edge's axis the legs are straight. On a ball or a torus the leg is an arc, longer than its chord: 1 mm on a ball of
10 mm differs by 0.0004 mm. Two distances: each its own leg. Distance and angle: the second leg is the side of the triangle
opposite the angle (law of sines), on round faces put right by the line that leaves the end of the first leg.
A section curve is walked in 8 steps; in each step it counts as a piece of a circle (exact for circles).

### 12.2 The face
Legs that do not change along a straight edge: a plane. Both borders circles about one axis (that of the edge or of a face): a cone,
a plane where both have one height, a cylinder where both have one radius. This holds for a piece of the circle too, also with ends in walls
that do not go through the axis. Else the two borders are splines of degree 5 in the length of the edge, and the face is ruled between them: degree
1 x 5, not rational. Its error is the larger one of the two borders: at one length of the edge a point between two points that
are off by at most t is off by at most t.

### 12.3 Joints
In a joint both links have the same section (square to the edge through the vertex), so they share its straight line. An edge between two
faces of one side usually lies in that plane (the upright line between a flat wall and a round one, also the ruling of a drafted corner).
- It leans, but the faces on both sides are the SAME surface (a slanted pin in pieces; the seam of a closed face): the joint is put where the
  end of the leg lies on that edge. Both links go on over the vertex as one curve, so nothing changes but the place of the cut.
- It leans, and the faces differ (a slanted roof over a round corner): refused, EdgeRunsOn. The ball of a fillet touches the edge
  between two smooth faces in one place for both; a leg is measured from the edge, and the two edges bend differently behind their
  vertex, so the ends of the legs differ by about (bend of the edge) x (way from the vertex)^2 / 2: 0.01 mm and more. To do: a border that goes
  over from one face to the next WITHIN a link, that is two border edges for one link on that side.

### 12.4 Proof
The room is integrated over (length of the edge, place on the leg, way from the leg to the chamfer): a volume element is stretched by
1 - (vector from the edge point) . (bend of the edge). Only the true faces go into it, neither the form of the new face nor its splines. A
negative piece means that a face bulges over the chamfer (FilletFolds); a stretch near 0 that the room comes to the axis about which
the edge bends (RadiusTooLarge). Then, as for the fillet: `check`, geometric check, room free of other edges and faces, change of volume, two meshes.
Closed forms in the tests: the prism of the triangle s^2 sin(phi) / 2; Pappus for every circle and every arc of a chain; a ball cut in half
(triangle and piece of a disc); an end in a hole (integral of (s - y) sqrt(R^2 - y^2)); an arc that ends in a wall beside its axis.

### 12.5 Ids and what differs from the fillet
The rule of 11.1, unchanged. No FaceUsedUp: a leg as long as the face is refused, though a plate of 1 mm with a chamfer of 1 mm has a clear
meaning (the edge of the face behind would be the border). At blunt edges a chamfer is refused earlier than a fillet of the same number: the
touch line of a fillet lies at r tan(turn / 2) from the edge, 0.41 r at 135 degrees, the leg of a chamfer always at its full size.

### 12.6 The ladder: 1 mm on every edge, one at a time (`ladder` in tests/chamfer_edges.rs)
The bodies and edges of docs/fillet-ladder.md, part two; every body made is also written as STEP, read back, measured and meshed. WRONG 0, PANIC 0.
| | fillet, radius 1 | chamfer, size 1 |
|---|---|---|
| tried | 15793 | 15841 |
| taken | 5009 | 4078 (alone 2483, in a chain 1595; with a spline face 132) |
| EdgeSmooth | 4635 | 4659 |
| NeighbourTooShort | 1293 | 2144 |
| RadiusTooLarge | 1533 | 1433 |
| EdgeEndCrowded | 1397 | 1396 |
| EdgeRunsOn | 398 | 1054 |
| EdgeEndSlanted | 360 | 500 |
| EdgeAngle, EdgeTurns | 292, 155 | 292, 155 |
| FilletFolds, FilletPath | 551, 99 | 56, 18 |
| EdgeLoose, FilletBlocked, FilletTolerance | 10, 8, 28 | 22, 20, 9 |
| FilletUnproven, EdgeEndCurved | 18, 2 | 3, 2 |
Fewer than the fillet: legs of full size at blunt edges and no FaceUsedUp (12.5), leaning joints between different faces (12.3).
