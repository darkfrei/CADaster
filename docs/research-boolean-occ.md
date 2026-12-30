# How OpenCascade subtracts solids, and a staged plan for our kernel (2026-12-20)

Clean-room statement: this report was written from public documentation and textbook
knowledge only. No source code of OpenCascade or of any other kernel was opened, fetched,
quoted or paraphrased. The OpenCascade user guide contains short usage examples and names of
classes; those were ignored except where a name is the documented term for a concept. Nothing
below is copied text; it is a description in our own words. Places where the documentation is
silent and the text is textbook knowledge or our own reading are marked "(textbook)" or
"(our reading)".

Words used: "B-rep" = a solid described by its skin (faces, edges, vertices). "Operand" = one
of the two solids. In OpenCascade the first group of operands is called Objects, the second
Tools; Cut means Objects minus Tools.

---------------------------------------------------------------------------------------------

## 1. The pipeline of the OpenCascade Boolean

### 1.1 One base algorithm, several read-outs

OpenCascade does not have a separate "subtract" algorithm. It has one base algorithm, the
General Fuse, and four operators that sit on it: General Fuse itself, Boolean (fuse, common,
cut, and the reversed cut called Cut21), Section, and Splitter.

General Fuse takes any number of shapes and cuts all of them along every place where they
touch or cross, so that afterwards no two pieces overlap partially: two pieces are either
identical or disjoint (apart from shared boundaries). For two solids S1 and S2 this gives
three kinds of pieces: the part only in S1, the part only in S2, and the part in both. The
Boolean operations are then nothing but a selection:

    common  = the shared part
    cut     = the part only in S1          (S1 minus S2)
    cut21   = the part only in S2          (S2 minus S1)
    fuse    = all three, with the walls between them removed

So the work has two halves, and the documentation names them the Intersection part and the
Building part. The Intersection part finds everything that touches and stores it in a shared
record (the "Data Structure", DS). The Building part reads only that record and builds new
shapes. The second half does no geometry searches of its own beyond classification; this
split is the main architectural idea worth copying.

### 1.2 Requirements on the operands

Documented requirements: every operand is a valid shape; it does not interfere with itself
(where two of its parts coincide in space they must be the same topological object, e.g. two
faces that meet must share the edge, not own two coinciding edges); curves and surfaces are
at least once continuously differentiable. For Cut, the tool must have at least the dimension
of the object (a solid can be cut by a solid; a solid cannot be "cut" by a face). For Fuse
both must have the same dimension.

### 1.3 The Intersection part ("Pave Filler")

Every pair of sub-shapes whose bounding boxes overlap is a candidate. Candidates are
processed by type, in a fixed order, lowest dimension first:

    1. vertex / vertex
    2. vertex / edge
    3. edge   / edge
    4. vertex / face
    5. edge   / face
    6. face   / face
    then: vertex, edge, face, solid against solid (containment only, "is it inside")

Two things "interfere" when they come closer than the sum of their tolerances (see section
2). Why this order: a result found at a lower level is stored and reused, and it removes work
and contradictions at higher levels. If two vertices are already known to be the same point,
nobody asks later whether one of them lies on the other's edge. If an edge is already known
to lie on a face, face/face intersection must not produce that line a second time with
slightly different numbers. The documentation says the order avoids redundant computations;
the equally important effect is consistency: each geometric question is decided once.

The terms, in plain words:

- Pave: a mark on an edge. It is a vertex together with the curve parameter where that
  vertex sits on the edge. The two end vertices of an edge are its first two paves; every
  place where something else touches the edge adds another pave.
- Pave block: the stretch of an edge between two neighbouring paves. An untouched edge has
  one pave block (end to end). After all marks are in, each pave block is one future piece of
  the edge. Intersection curves between faces also get paves and pave blocks.
- Shrunk range: the pave block without its two ends, i.e. with the parts that lie inside
  the tolerance balls of its end vertices cut away. Only this middle part is tested against
  other shapes, so that a contact already explained by a shared vertex is not reported again
  as an edge contact.
- Common block: a group of pave blocks that are the same piece of curve in space. Two
  kinds: pieces of different edges that lie on each other between the same two vertices
  (overlapping edges), and a pave block that lies inside a face. One member of the group is
  chosen as the representative; in the result all members become one single edge.
- Section edge: a new edge born from a face/face intersection curve, i.e. a piece of the
  line where two skins cross that did not exist as an edge before.
- Face info: a notebook kept per face with three lists of pave blocks and vertices.
  ON = things on the boundary of the face (its own edges and what coincides with them).
  IN = existing edges and vertices of other shapes that lie in the interior of the face.
  SC = section: new vertices and edges produced by face/face intersection on this face.
  (The exact wording of IN/ON is our reading; the guide uses the labels more than it defines
  them.) Together the three lists are exactly the material from which the face will be cut
  into pieces.
- Same-domain shapes: shapes that are to be treated as one and the same in the result:
  merged vertices, coinciding edges (via common blocks), coinciding face pieces, even
  coinciding solids.

The steps, as documented:

1. Initialisation. All shapes and sub-shapes are entered into the DS with bounding boxes;
   each edge gets its initial pave block.
2. Vertex/vertex. Vertices that are close are grouped in clusters; each cluster is replaced
   by one new vertex whose tolerance ball encloses the balls of all members.
3. Vertex/edge. A vertex near an edge is projected onto it; if close enough it becomes a
   pave on that edge. The vertex tolerance may grow to cover the distance.
4. Pave blocks are split at the new paves.
5. Edge/edge. For each pair the "common parts" are computed. A common part is either a point
   (the edges cross): a new vertex is made and added as a pave to both edges. Or it is a
   range (the edges overlap): the coinciding pave blocks are chained into a common block.
   All new vertices of this step are first merged among themselves (a small nested run of
   the same algorithm), then pave blocks and common blocks are split again.
6. Vertex/face. A vertex near a face is projected onto it; if it falls inside the face
   boundary it is recorded as IN for that face.
7. Edge/face. Again common parts: a point (edge pierces the face) gives a new vertex, a pave
   on the edge and an IN vertex on the face; a range (edge lies in the face) gives a common
   block "pave block on face", recorded as IN (or ON) for the face.
8. Split edges are created: one real edge per pave block (for a common block, one for the
   whole group).
9. Face/face. For each pair the intersection of the two surfaces is computed, limited to
   the region where both faces exist. Result: curves and isolated points, stored per pair.
10. Section edges are made from these curves. Per curve: (a) existing vertices that are ON
    or IN for both faces and lie on the curve become paves of the curve; (b) the ends of the
    curve get auxiliary vertices; (c) the curve is cut into pave blocks at the paves; (d) a
    pave block becomes a draft section edge only if it lies inside or on the boundary of
    both faces, and only if no existing pave block of those faces already covers the same
    stretch (then the existing edge is reused instead: this is how "the intersection line
    is an edge I already have" is recognised). (e) All draft vertices and draft edges of all
    pairs are then intersected among themselves by a nested run of the same algorithm,
    because section curves of different face pairs meet each other (three faces meeting in a
    point). The results are entered in the SC lists of the faces.
11. 2D curves. For every section edge and every edge lying in a face, the curve's image in
    the face's own (u,v) coordinates is built. The face splitter works in 2D.
12. Degenerate edges (a whole edge collapsed into a point in space, like a cone apex or a
    sphere pole, but with length in (u,v)) are split separately in 2D.

### 1.4 The Building part

The builder creates, for each original shape, its "images": the list of pieces that replace
it. It goes upward by dimension.

- Vertices: image = the merged vertex, if any.
- Edges: image = its split edges (one per pave block; common blocks give one shared edge
  to all members).
- Faces. For each face that was touched: collect the split edges of its own boundary (ON),
  the edges lying inside it (IN), and its section edges (SC). All are available as 2D curves
  in the face's (u,v) plane. The face builder traces closed loops in that plane graph.
  Textbook description of this standard step (the guide names the step but gives no detail):
  each interior edge is used twice, once per direction, each boundary edge once; at each
  vertex the outgoing edges are sorted by angle, and a loop is traced by always taking the
  next edge in turning order; loops running one way are outer boundaries ("growths"), loops
  running the other way are holes; each hole is assigned to the smallest outer loop that
  contains it; edges that do not close a loop stay as internal edges. Each outer loop with
  its holes is one split face, with the orientation of the original face.
- Same-domain faces. Split faces of different operands that lie on the same surface and have
  exactly the same boundary edges are paired; connected pairs are chained; each chain is
  replaced by one face. This is how coplanar overlapping faces are handled: because edge/face
  and edge/edge steps already made the boundaries identical, the test is topological (same
  edges) plus a geometric confirmation (a point of one lies on the other).
- Solids. For each solid, the builder takes the split faces of its own skin plus all split
  faces of other operands that are classified as lying IN this solid. From this set the
  solid builder assembles closed shells and from shells the split solids (again: outer
  shells are growths, inward-facing shells are holes, holes are assigned to the growth that
  contains them; loose faces inside become internal parts). So a solid crossed by another
  solid's skin falls apart into the pieces "inside the other" and "outside the other".
- Classification IN/OUT (textbook; the guide only names the states): because all crossings
  are already edges, a split face lies entirely inside, entirely outside, or on the skin of
  the other solid. One interior point of the face is enough; it is tested against the other
  solid by shooting a ray and counting skin crossings, or by a sign test against the nearest
  face. "On the skin" has already been caught as same-domain.
- Selection (the Boolean operator proper). Documented rule: fuse keeps parts of each
  operand that are OUT of the other; common keeps parts that are IN or ON the other; cut
  keeps parts of S1 that are OUT of S2; cut21 the mirror. For solids this is done on the
  split solids: a split solid that has images in both operands is "common". For fuse of
  solids a final step finds the faces that separate two kept solids (internal walls), drops
  them, and rebuilds solids from the remaining faces, which gives the smallest number of
  solids.
- A documented fallback for solids that are not closed: no solid pieces can be built, so
  selection is done directly on faces: cut = faces of the object outside all tools, plus
  faces of the tools inside the object. This face-level rule is the classical textbook
  formulation (with the tool faces reversed) and is the one a small kernel should use first.
- Post-processing: tolerances of new vertices and edges are raised where needed so that
  each vertex ball really covers its edge ends and each edge tube covers its 2D/3D
  mismatch; optional "simplify" merges neighbouring faces on the same surface and edges on
  the same curve.

### 1.5 History

For every input sub-shape the result can answer three questions:

- Modified: the list of result pieces that replace it (a split or merged shape of the same
  kind: face to faces, edge to edges).
- Generated: new shapes of lower dimension that were born on it by pure intersection: a
  section edge is generated by each of the two faces that cross; a new vertex is generated
  by the edges or faces that meet there. Only edges and faces generate.
- Deleted: it has no piece in the result (e.g. every face of the tool that lay outside the
  object in a cut).

For us this is the hook for lasting names of faces and edges: a result face is named by the
input face it is "modified from", a new edge by the pair of faces that "generated" it.

### 1.6 Documented options worth knowing

- Fuzzy value: see section 2.
- Gluing: a promise by the caller that the operands only touch along coinciding faces/edges
  and nowhere really cross; then face/face (and in "full" mode also vertex/face, edge/face)
  intersection is skipped. Not checked; wrong promise gives wrong result.
- Non-destructive mode: inputs are not changed (otherwise their tolerances may be raised).
- Section operator: same Intersection part, result is only the new and shared edges and
  vertices. Splitter: General Fuse that returns only the pieces of the objects.

---------------------------------------------------------------------------------------------

## 2. Tolerances and documented failure cases

### 2.1 Tolerance model

Every vertex, edge and face carries its own tolerance: a vertex is a small ball, an edge a
thin tube around its curve, a face a thin slab around its surface. (General OpenCascade
modelling rule, from memory of the modelling-data guide, not re-read today: vertex tolerance
is at least that of its edges, edge tolerance at least that of its faces.) The default value
for fresh geometry is the same order as ours, 1e-7.

Interference test: two things interfere when their distance is not larger than the sum of
their tolerances.

Tolerances only grow during an operation:

- merged vertices: the new ball encloses all old balls;
- vertex on edge / vertex on face: the vertex tolerance becomes at least its distance to
  the curve/surface plus the edge/face tolerance;
- crossing points of edge/edge and edge/face: the new vertex ball must reach both shapes;
- section edges get the tolerance reported by the surface intersection (large for
  approximated curves and for near-tangent crossings);
- at the end tolerances are corrected upward once more so the result passes the validity
  check.

Consequence: results of chained Booleans get fatter tolerances, and fat tolerances create
new accidental contacts in the next operation. This is the known weak side of the model.

Fuzzy value: one extra length given by the caller and added to the tolerances for the
duration of the operation. It makes "almost touching" count as touching. Documented use:
measure the gap or overlap that should be ignored, take a little more, pass it. Documented
effects: slivers, needle faces and pin-like leftovers of 1e-5 .. 1e-6 size disappear, and
some cases become much faster because near-coincidence is recognised as coincidence instead
of being computed as a very flat real intersection.

### 2.2 Documented limitations and failure cases

From the "Algorithm limitations" part of the guide:

1. Validity check is necessary but not sufficient: a shape can pass the checker and still
   break after being split.
2. Pure self-interference of an operand: coinciding parts that do not share topology, an
   edge or face that crosses itself. Not allowed; no automatic repair.
3. Self-interference caused by tolerances: an operand whose own tolerance balls overlap
   (example: an edge shorter than the sum of its two vertex tolerances; a vertex with a
   huge tolerance swallowing unrelated edges). Not allowed.
4. Parametric distortion: on a cylinder the angle is bounded but the height is not; after
   scaling by a million a slanted 2D curve looks vertical and the angle sorting in the face
   builder loses precision. Loop tracing then fails.
5. Gaps hidden under big vertex tolerances: two edges that do not meet but share a fat
   vertex. The path between the edge ends is undefined; sub-algorithms fail.
6. Pure intersections versus overlap zones: for curves and surfaces of different analytic
   types the intersector returns points/curves, never "these two coincide over a range".
   Overlap is only recognised in specific cases (same type), so near-overlap of different
   representations is a trap.
7. Tolerance contradictions: an intersection line of two planar faces that passes through
   the fat tolerance balls of existing vertices yields two different straight edges between
   the same two vertices. Not solvable in general; remedy is to reduce vertex tolerances or
   enlarge the section edge tolerance.
8. Near-coincident edges: deviation 1e-6 with tolerances 1e-7: instead of one common block
   the result is several crossing points and tiny edges. Remedy: larger tolerances (i.e.
   fuzzy value) or better input.
9. Acquired self-interference: a vertex of one operand touches both ends of a short edge of
   the other, which would force the edge to zero length; or touches two edges of one wire.
   Declared a limitation.

Not found as named chapters in the current guide, although commonly reported and consistent
with the above: tangent faces (two surfaces touching without crossing: the intersection
curve is ill-conditioned, it may be found as a curve, as points, or not at all) and small
edges (shorter than a few tolerances; they fall under cases 3 and 9). We should treat both as
our own refuse-or-handle items, not as something the reference documents a recipe for.

Lessons for us: (a) one fixed tolerance, never growing, avoids the snowball but means we must
refuse inputs that need more; (b) coincidence must be detected by type-specific exact tests
(same plane, same axis and radius), not by intersecting and hoping; (c) lowest dimension
first, and never decide the same question twice.

---------------------------------------------------------------------------------------------

## 3. Intersection curves for our surface pairs (textbook mathematics)

Notation: plane with unit normal n. Cylinder with axis direction a (unit), radius r. Cone
with apex A, axis a, half angle alpha (between axis and a straight line on the cone). All
"exact" curves below are lines or conics, which STEP can store by formula.

### 3.1 Plane / plane

- n1 parallel n2: same plane (coincident: same-domain case, no curve) or no intersection.
- otherwise: a straight line with direction n1 x n2. Badly conditioned when the angle
  between the planes is tiny: refuse below an angle limit.

### 3.2 Plane / cylinder    (c = |n . a|)

- c = 1 (plane square to the axis): circle of radius r.
- c = 0 (plane parallel to the axis), d = distance of the axis from the plane:
  d > r nothing; d = r one line (tangent contact, no crossing); d < r two parallel lines at
  distance sqrt(r^2 - d^2) either side of the foot of the axis.
- otherwise: an ellipse. Center = point where the axis pierces the plane. Minor half-axis r,
  along a x n. Major half-axis r / c, along the projection of a into the plane.
  Ill-conditioned when c is near 0 (huge ellipse): better cut with the face's height limits
  first, or refuse.

### 3.3 Plane / cone    (phi = angle between n and the axis, cos phi = |n . a|)

Plane through the apex: only the apex (plane steeper than the cone), one line (plane
tangent along a straight line of the cone), or two lines through the apex.

Plane not through the apex: a conic with eccentricity e = sin(phi) / cos(alpha):

- phi = 0: circle;
- e < 1 (phi < 90 deg - alpha): ellipse;
- e = 1 (plane parallel to exactly one straight line of the cone): parabola;
- e > 1: hyperbola. Our cone faces are one half of the double cone, so only one branch
  lies on the face; a plane parallel to the axis always gives a hyperbola.

Parabola and hyperbola are exact curve types (STEP has both, and both are exact rational
quadratic splines), but our kernel has neither as an edge type today. Either add them or
refuse these positions in early stages. The parabola case is a knife-edge between ellipse
and hyperbola and needs a tolerance decision on the angle.

### 3.4 Cylinder / cylinder

- same axis: equal radius = same surface (same-domain), else nothing.
- parallel axes at distance d: this is circle/circle in the cross-section. Nothing, one
  line (d = r1 + r2 or d = |r1 - r2|, tangent), or two straight lines parallel to the axes.
- axes crossing in a point, equal radii: two ellipses, each planar, in the two planes
  through the crossing point that bisect the axes. With angle g between the axes the
  half-axes are r and r / sin(g/2) for one ellipse, r and r / cos(g/2) for the other. The
  ellipses cross each other in two points (on the common perpendicular of the axes, at
  distance r): four edges meet there. General theorem behind it: two quadrics that both
  touch a common sphere along curves intersect in plane conics.
- general position: a space curve of degree four. Look along the axis of cylinder 1: it
  becomes a circle of radius r1, cylinder 2 becomes a strip of half-width r2 whose center
  line is at distance d (the distance between the axes). Then:
  circle wholly inside the strip (d + r1 < r2): the thin cylinder passes through, two
  separate closed curves;
  circle crossing one strip border: one closed curve (a "bite");
  circle touching a border from inside (d + r1 = r2) or outside (d = r1 + r2): a curve with
  a self-crossing point (figure eight), or a single touching point;
  circle outside the strip: nothing.
  Evaluation is exact: walk the angle t around cylinder 1; each straight line of cylinder 1
  meets cylinder 2 where a quadratic equation in the height h is zero, so h(t) is a closed
  formula with one square root. But the curve is in general not a rational curve at all (a
  smooth intersection of two quadrics cannot be written exactly as a NURBS curve; only the
  singular, self-touching ones can). So: exact evaluation for volume and meshing, but an
  approximated B-spline for STEP, with a stated error.

### 3.5 Cylinder / cone

- same axis: on a half cone one circle, where the cone radius equals r (at distance
  r / tan(alpha) from the apex along the axis). Exact.
- axes crossing, and a sphere centered at the crossing point touches both (cylinder radius
  r = s sin(alpha), s = distance apex to crossing point): two plane conics. Exact but rare.
- everything else (parallel offset axes, skew axes, crossing in general): degree-four space
  curve. Same recipe: along each straight line of the cone the cylinder equation is
  quadratic in the distance from the apex, closed formula, approximated B-spline for STEP.

### 3.6 Cone / cone, same axis

Cone radius is a linear function of the height. Same apex and same angle: same surface.
Same apex, different angle: only the apex. Different apexes: the two linear radius
functions are equal at no height (same slope) or at one height, giving one circle if that
height lies on both half cones. Half cones opening towards each other always meet in one
circle between the apexes; opening away from each other, never. Exact. Non-coaxial cones: degree four, as above.

### 3.7 Screw surfaces (thread flanks), for stage E

A flank made by a straight profile line carried along a helix. Exact cases: with a coaxial
cylinder a helix; with a plane through the axis the straight profile line itself. Known but
non-conic: with a plane square to the axis a spiral whose radius grows linearly with the
angle (a straight radial line if the flank is square to the axis); with a coaxial cone a
conical spiral (radius and height both linear in the angle). All other pairs, including two
screw surfaces of different pitch or axis: no closed type, numeric curve tracing only.

### 3.8 Summary table

    pair                                   curve                       exact type?
    plane/plane                            line                        yes
    plane/cylinder                         circle, ellipse, 1-2 lines  yes
    plane/cone                             circle, ellipse, lines      yes
    plane/cone                             parabola, hyperbola         yes, new edge types
    cyl/cyl parallel                       0-2 lines                   yes
    cyl/cyl equal radius, axes crossing    2 ellipses                  yes
    cyl/cyl general                        quartic                     formula; spline in STEP
    cyl/cone coaxial                       circle                      yes
    cyl/cone general                       quartic                     formula; spline in STEP
    cone/cone coaxial                      circle                      yes
    screw/coaxial cylinder                 helix                       as today (spline in STEP)
    screw/plane square to axis, /cone      spirals                     formula; spline in STEP
    screw/anything else                    -                           numeric tracing

---------------------------------------------------------------------------------------------

## 4. Staged plan for a small kernel

### 4.0 Common frame for all stages

Keep the two halves and the shared record:

    arrangement = intersect(A, B)      everything split, coincidences merged
    result      = select(arrangement, operation)

Selection uses the face-level rule (textbook, and OpenCascade's own fallback):

    A minus B : faces of A that are OUT of B  +  faces of B that are IN A, turned inside out
    common    : faces of A IN B  +  faces of B IN A
    fuse      : faces of A OUT of B  +  faces of B OUT of A

and for face pieces lying on each other (same-domain), by the direction of the two outward
normals: same direction: keep one copy for fuse and common, none for cut; opposite
direction (the solids touch from two sides): keep none for fuse and common, keep A's piece
for A minus B.

Data structures needed from stage A on (names are ours):

- Mark (the "pave"): vertex id + parameter on an edge.
- Piece (the "pave block"): edge id + two marks; flag "representative of a group".
- Group (the "common block"): pieces that coincide, plus faces they lie in.
- Face notebook: lists ON / IN / SECTION of pieces and vertices per face.
- Origin table: for every result face, edge, vertex: which input entities it came from
  (modified from / generated by), and the list of deleted inputs.
- A vertex pool with a spatial grid so that "is there already a vertex here" is one lookup;
  this replaces growing tolerance balls: one fixed snap length, and any two vertices nearer
  than that are the same vertex.
- A 2D loop tracer per face, working in the face's own coordinates (plane: 2D frame;
  cylinder: angle and height; cone: angle and distance along the axis). Seam handling for
  the closed direction from stage B on.

Rule of refusal: every stage defines the positions it supports. Anything else returns an
error naming the two faces and the reason, never a wrong solid. A refused case is a correct
result of the stage.

Judge (all stages): export A, B and our result as STEP; let OpenCascade compute the same
operation as a black box; compare volume, surface area, center of mass (relative 1e-9 for
exact stages, looser and stated for approximated curves), its validity check on our result,
counts of faces/edges/vertices after its simplify step. Kernel-internal checks that need no
judge: vol(A-B) + vol(A and B) = vol(A); vol(A or B) = vol(A) + vol(B) - vol(A and B); every
edge of the result is used exactly twice; the mesh is closed; the result is unchanged (in
volume and counts) when both operands are moved together by a random rigid motion; A-B
with B moved far away returns A with all names intact.

### Stage A: polyhedra (plane faces, straight edges)

Supported: any two closed solids with only planar faces (holes in faces allowed), in
general position and with coplanar faces, edges lying in faces, vertices on edges or faces.

Steps: vertex/vertex merge; vertex on edge; edge/edge (cross point or collinear overlap);
vertex in face; edge/face (pierce point or edge lying in the plane); plane/plane line
clipped to both faces; nested merge of new points; loop tracing; coplanar piece pairing;
classification by ray; selection; shell assembly.

Predicates: side of a point against a plane (three states: above, in, below, with the fixed
band); side of a point against a line in 2D; point in polygon with holes; ordering of
directions around a vertex in 2D (do it with cross and dot products, not with angles). To
keep decisions consistent, compute every new point once, snap it into the vertex pool, and
from then on decide by vertex identity, not by coordinates.

Degenerate cases to handle: coplanar faces with same and opposite normals; edge on edge;
vertex on vertex/edge/face; operand wholly inside or outside the other (no crossing at all:
result decided by one point test; B inside A gives a solid with a cavity); result in
several separate solids; result empty. To refuse: planes meeting at less than a set angle;
pieces shorter than a few snap lengths; results where two parts touch only along an edge or
in a point (non-manifold); operands that fail the self-check.

Classification ray: choose the direction so that it does not pass near any edge or vertex
of the other solid; on a doubtful hit choose another direction; cap the retries.

Usable feature: cutting pockets, slots, notches, chamfers on sheet edges with prismatic
tools. Difficulty: medium to high. The general-position part is a week or two; the coplanar
and touching cases are as much again, and they are what users hit first (a tool flush with a
face is the normal case, not the exception).

### Stage B: cylinders and cones square or parallel to planar faces

Supported pairs: plane/plane; plane/cylinder with the axis square (circle) or parallel
(lines) to the plane; plane/cone with the axis square to the plane (circle); cylinder/
cylinder with parallel axes (lines); coaxial cylinder/cylinder and cylinder/cone, cone/cone
(circles). This covers drilled holes, counterbores, countersinks, pins and round pockets in
plates, i.e. nearly all fastener holes.

New: circle and arc pieces with marks by angle; line/circle and circle/circle in 2D (in the
plane) and line/line, circle/line on the unrolled cylinder; faces that are closed around
(a full cylinder band has no boundary in the angle direction: introduce a seam line in the
2D picture or special-case "loop that goes around once"); classification ray against
cylinders and cones (quadratic equation); same-surface test for cylinders (same axis line
and radius) and cones.

Degenerate cases to handle: hole touching nothing (whole circle inside a face: the face
gets a hole loop without any vertex on the old boundary; decide where the single vertex of
a full circle sits); hole breaking through an edge of the plate (arc ends on straight
edges); two holes overlapping (cylinder/cylinder lines); cylinder flush with a planar
side. To refuse: plane tangent to a cylinder (d = r within band); parallel cylinders
tangent to each other; circle through an existing vertex within the band unless it snaps
exactly; cone apex lying in a face of the other solid.

Difficulty: medium. No new theory; the closed-surface bookkeeping is the tricky part.

### Stage C: coaxial bodies of revolution

Supported: both operands are bodies of revolution about the same axis (shaft and bore,
washers, countersunk head in its seat, stepped pins), all faces planes square to the axis,
coaxial cylinders, coaxial cones.

This collapses to 2D: each operand is a half-profile polygon in the (radius, height) plane;
the Boolean is a polygon Boolean of straight segments there (stage A's 2D core), and every
profile vertex becomes a circle edge, every profile segment a plane, cylinder or cone face.
Partial revolution angles: refuse at first.

Predicates: 2D only. Degenerate cases: collinear overlapping profile segments (flush
cylinders, coinciding cones: the same-domain rule in 2D); profile points on the axis (cone
apex, face becoming a full disc). Difficulty: low to medium, and it is a strong cross-check
for stage B because the two code paths must agree on the shared cases.

### Stage D: general positions of planes, cylinders and cones

Supported pairs added: plane/cylinder oblique (ellipse); plane/cone oblique (ellipse,
parabola, hyperbola: two new edge types, or refuse the open conics at first);
cylinder/cylinder with crossing or skew axes; cylinder/cone and cone/cone in general
position.

New: degree-four curves held as "formula curves": evaluated exactly from the two surfaces
(parameter angle on one surface, square-root formula for the second coordinate), cut into
branches where the square root vanishes; an approximating B-spline only for STEP export and
with a measured error; marks on such curves by parameter; curve/curve crossing on a shared
surface found numerically in that surface's 2D coordinates, then polished by Newton steps;
volume: our per-feature formulas no longer apply, so volume by integrating over the faces
with their true boundaries (numeric integration along boundary curves) with an error
estimate; the mesh must follow the same approximated edges on both neighbouring faces to
stay closed.

Predicates become numeric, so the consistency rule matters more: every crossing point is
computed once, snapped, and reused by identity.

To handle: the exact special cases must be recognised first and routed to exact code
(equal radii with crossing axes: two ellipses crossing in two four-edge vertices; common
inscribed sphere). To refuse: all tangent positions (figure-eight curves, touching points),
near-tangent positions within an angle limit, near-equal radii with near-crossing axes
(the curve is almost two ellipses but not quite: classic source of slivers).

Judge tolerance: volume agreement relative 1e-6 or as given by our error estimate.
Difficulty: high. This is where a general kernel spends most of its effort; plan it as
several sub-stages (D1 oblique plane sections, D2 cross-drilled holes of unequal radius,
D3 the rest).

### Stage E: screw surfaces (real threads)

E1, coaxial only: screw surface against coaxial cylinder (helix: already a known edge
type), against a plane square to the axis (spiral; thread run-out at the end of a bolt),
against a coaxial cone (chamfer at the bolt tip, conical spiral), and screw against screw
with the same axis and the same pitch (a male thread cut from a nut blank: the surfaces
either coincide or cross along helices found from the profile crossing in the (radius,
height) half plane, i.e. stage C lifted along the helix). A 60 or 90 degree profile makes
no difference to the method. Difficulty: medium to high; mostly bookkeeping of where the
thread starts and ends, and the start/end faces are where real parts get ugly.

E2, everything else (a cross hole through a threaded shaft, a flat milled on a thread):
numeric curve tracing between a screw surface and another surface. Difficulty: very high.
Recommendation: refuse in E1, and offer the honest alternative for printing: do such cuts on
the mesh, or cut before threading (cut the cylinder blank, then apply the thread only where
the blank survives).

Judge: threads as B-spline surfaces in STEP are slow and fragile in the reference too;
compare volumes with a loose bound and rely more on the internal identities and on mesh
closure.

### Order of work and expected value

A (2D loop tracer, vertex pool, selection, history) is the foundation and cannot be
skipped. C is cheap once the 2D core of A exists. B gives the fastener holes. Suggested
order: A's 2D core, C, A in 3D, B, then D1, E1, D2, D3, and E2 not at all.

---------------------------------------------------------------------------------------------

## 5. Sources

No source code was consulted for any section. Only the documents below (and general
textbook knowledge for the mathematics) were used.

Sections 1 and 2 (pipeline, terms, tolerances, limitations, options, history):
- Open CASCADE Technology, "Boolean Operations" specification / user guide (current
  version 8.0.x): https://dev.opencascade.org/doc/overview/html/specification__boolean_operations.html
  (redirects to https://occt3d.com/dev/doc/overview/html/specification__boolean_operations.html)
- The same guide, version 7.7.0:
  https://dev.opencascade.org/doc/occt-7.7.0/overview/html/specification__boolean_operations.html
- Background on boundary evaluation, classification and merging (found by search, known by
  content, not re-read today): Requicha and Voelcker, "Boolean operations in solid modeling:
  boundary evaluation and merging algorithms", Proc. IEEE 1985:
  https://scilit.com/publications/bdee1968f4f08194b790da1210380d85
- Mantyla, "An Introduction to Solid Modeling", Computer Science Press 1988 (set
  operations chapter; book, no URL); a related paper by the same author:
  https://www.cs.upc.edu/~virtual/SGI/articles/Mantyla_OBs.pdf
- Hoffmann, "Geometric and Solid Modeling", Morgan Kaufmann 1989 (chapters on Boolean
  operations and robustness; book). Overview by the same author, "A road map to solid
  modeling": https://www.cs.purdue.edu/cgvlab/www/resources/papers/Hoffmann-IEEE-1996-A_road_map_to_solid_modeling.pdf

Section 3 (intersection curves):
- Miller and Goldman, "Geometric algorithms for detecting and calculating all conic
  sections in the intersection of any two natural quadric surfaces":
  https://people.eecs.ku.edu/~jrmiller/Papers/GeomAppNPQSIC.pdf
- Patrikalakis, Maekawa, Cho, "Shape Interrogation for Computer Aided Design and
  Manufacturing" (hyperbook, intersection chapter):
  https://web.mit.edu/hyperbook/Patrikalakis-Maekawa-Cho/
- Wikipedia, "Intersection curve": https://en.wikipedia.org/wiki/Intersection_curve
- Wang, Goldman, Tu, "Enhancing Levin's method for computing quadric surface
  intersections":
  https://i.cs.hku.hk/GraphicsGroup/publications/pdf/Enhancing%20Levin's%20method%20for%20computing%20quadric%20surface%20intersections.pdf
  The papers in this block were located by search and are cited for the reader; the
  formulas in section 3 were written from standard analytic geometry and should be checked
  by a numeric test (sample points of each stated curve must lie on both surfaces) before
  being relied on.

Section 4 (plan): our own design, derived from sections 1 to 3.

## 6. What the documentation leaves unclear

1. The exact meaning of the face-info states IN and ON is used but not sharply defined in
   the guide; section 1.3 gives our reading.
2. How loops are traced in the face builder, how shells are assembled in the solid builder
   and how a face is classified against a solid are named but not described. Sections 1.4
   and 4 use the standard textbook methods instead.
3. How overlap of two section curves, or of a section curve with an existing edge, is
   decided numerically (what "coincides" means for approximated curves) is only described
   as "checked like vertex on face".
4. No documented recipe for tangent faces or for small edges; the guide lists neighbouring
   cases as limitations without a remedy other than tolerances.
5. How the intersector picks between an exact conic and an approximated curve for quadric
   pairs is not in this guide.
6. The ordering rule "vertex tolerance >= edge >= face" is quoted from memory of another
   guide and was not re-read today.

## Supervisor check (2026-12-20)

Re-checked by opening the OpenCascade guide again (only the first 100 000 of its 245 000
characters were read): the order of the interferences (vertex/vertex, vertex/edge, edge/edge,
vertex/face, edge/face, face/face, then vertex, edge, face and solid against solid), the
meaning of pave, pave block and common block, and that a cut keeps the parts of the objects
that are not in the tools: as reported. The page has no chapter on tangent faces or small
edges in the part read, as the report says. Not re-checked: the selection tables of the
building part (they lie in the part not read) and the formulas of section 3.

What matters for CADaster:
- HIGH. One algorithm (split everything along every contact, then select pieces) serves cut,
  common and fuse. We build it once: kernel block 9 is its stage A, bodies with flat faces.
- HIGH. One fixed snap length and one pool of vertices instead of growing tolerances per
  shape: simpler than OpenCascade and enough for parts modelled in one program.
- HIGH. Every stage refuses positions it does not support with a named refusal.
- MEDIUM. Stage C (coaxial bodies of revolution as a 2D problem) is cheap and gives chamfers
  by turning and grooves; stage B gives holes in bodies with round faces.
- LATER. Threads against anything but coaxial partners (E2): the report advises to refuse;
  printing uses the mesh of block 8 instead.
- TO DO before use: test every formula of section 3 with sample points.
