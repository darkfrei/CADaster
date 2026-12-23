# The general fillet: design note (2026-12-22, src/fillet_general*.rs)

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
Open edge: each end runs into one flat face at a vertex of three edges. The path runs on beyond it, and the
end face gets the section of the swept surface with its plane as a new edge (an arc when square, a line of
the spline otherwise). The two edges beside the end are cut back (their curve stays, the vertex moves).
The end face may look either way: the end of the part (it loses the piece of the section) or a floor on which
the edge comes down (it gains it: the same edges in the same order, only the sign of the plane is turned).

## 6. Proof
The room between old edge and fillet is integrated on its own, from the true surfaces, in the
sections square to the path (the area element at distance q from the centre is stretched by
1 - q (direction . curvature of the path)). Old volume +- room must be the new volume, within
the error of the integral + 1e-6 of the room + (measured error of the fit) x (area of the fillet) + slits.
- The integral goes from node to node of the path (its cubics are smooth only between them) and, across,
  in the tangent of the angle from the foot, the sector of the ball taken off in closed form. Before (even
  steps, angle itself) it was 4e-6 wrong at an edge of 12 degrees, with an error estimate that did not
  see it: found by the closed form of section 7. Now 1e-12.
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
| EdgeRunsOn | the edge runs on smoothly into the next one (arc into its tangent line): needs a chain |
| EdgeEndCrowded | more or fewer than three edges at the end; a seam ends in the closed edge |
| EdgeEndCurved | the end face is not flat |
| EdgeEndSlanted | the path runs along the end face (under 3 degrees) |
| EdgeLoose | slits along the edge too wide to prove the volume |
| FilletFolds | the ball is larger than a hollow of a face: the offset folds, sections of the room cross |
| FilletPath | the path stops, or the feet come together or stand opposite each other |
| RadiusTooLarge | the ball reaches another edge of a face, or the fillets of both ends meet |
| NeighbourTooShort | an edge beside the end is used up |
| FilletTolerance | more than 400 pieces |
| FilletBlocked | another face stands in the room |
| FilletUnproven | made, but a proof did not hold: a fault of the code or of the file, to be looked at |

## 9. What the kernel's splines could not carry
One surface with a break inside in its direction is fine, but a fillet whose path has corners (a face with a kink)
needs several faces; not done. A path over a spline face of degree 3 is smooth only between the knots of
that face, so pieces are many (140 to 270 instead of 30 to 90) and the order of the fit is lost there; the breaks could
be put on the knots. Rational curves are not used for the touch curves: they are plain splines of degree 5.

## 10. Several radii in one corner (note for the second tool)
Three edges with radii 10, 20, 30 in one vertex. What this method has already: for every edge
the path as a function of its length, both touch curves, sections at any place, ends cut by any plane.
What it would need:
- One ball touches all three faces only when it touches them all: with three radii there are three different centres
  near the vertex (offset point of the three planes for each r). Each fillet must stop at its own section
  before it runs into a touch line of another one. For flat faces with angles a_ij between the edges the setback along edge i
  is where its two touch lines meet those of the neighbours: closed form in the plane of each face.
- The hole left has three arcs (or six sides with setbacks). Two forms of patch: (a) the bigger radii run
  through and the smallest rolls along the bigger fillet: that IS this module with a cylinder as one of the faces (the edge between
  a finished fillet and the third face); it needs ends at curved faces and chains, no new surface. All
  exact offsets, provable by the same room integral. Order: the largest radius first (a ball of 20 rolling over a
  finished fillet of 10 would be larger than its hollow: the offset folds). (b) a ball of changing radius
  r(s): path of points with distances r(s) from both faces, sections no longer square to the path but on cones; new
  fit and new room integral; and a blend patch that is only tangent within a tolerance.
- (a) first. Mixed outer and inner edges in one vertex: (a) works where the radius of the running fillet goes round the
  outside of the other; where all three are mixed the smallest ball may not reach the vertex: refuse.
