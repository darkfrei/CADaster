# cadaster-kernel passport: reading STEP (stages 1 to 7 of 7)

Clean room: written from the Part 21 grammar (ISO 10303-21) and the entity definitions of
ISO 10303-42/-43 and AP214 (names, attribute order). No code of other readers. No new
dependencies. OpenCascade (python OCP) is used only to measure (tools/check_corpus.py).

## Public API (added; nothing existing changed)

- `parse_step(bytes) -> Result<usize, StepRefusal>`: the Part 21 text only; the number of
  data entities.
- `read_step(bytes) -> Result<StepModel, StepRefusal>`: the solids of the file.
- `StepModel { solids: Vec<StepSolid>, entities, uncertainty, max_gap }`.
- `StepSolid { body, brep, instance, name, faces, edges, vertices }` (see Ids).
- `StepRefusal { entity: Option<u64>, kind: String, text: String }`, Display
  `#123 CYLINDRICAL_SURFACE: not supported yet (...)`.
- Stage 2: `read_step_tree(bytes) -> Result<StepTree, StepRefusal>`: the structure kept.
  `StepTree { parts, nodes, roots, entities, uncertainty, max_gap, unused }`,
  `StepPart { body, brep, name, faces, edges, vertices, seams, colour, face_colours, volume,
  angle_unit }` (each distinct solid ONCE, in the frame of its representation),
  `StepNode { name, occurrence, origin, x, y, z, parts, children }` (one node per use of a
  product's shape; a part used twice sits under two nodes and is one `StepPart`).
  `StepTree::flatten()` gives (part, world placement) per use, `placed_bodies()` the moved
  bodies; flattened it equals `read_step` (checked on every corpus file).
- Stage 4: `Edge::Parabola { from, to, apex, axis, refdir, focal }`; `StepPart::spline_conics`.
- Stage 4b: `Body::volume_checked()`, `Body::area_checked()`, `Body::mesh_checked(chord)`.
- Stage 5: `Body::mesh_checked_rel(chord, rel)` with `MESH_REL`, `Edge::Spline { from, to, curve,
  range, meet }`, `SplineCurve`, `Meet { a, b }` with `point_near`, `Measured { value, error,
  closing }`, `Body::volume_measured()`, `Body::area_measured()`.
- Stage 6: `Surface::Sphere { origin, axis, radius }`, `Surface::Torus { origin, axis, major, minor }`.
- Stage 7: `Surface::Spline(Arc<SplineSurface>)`, `SplineSurface` (`fault`, `point`, `nearest`),
  `Body::volume_closed() -> ClosedVolume { value, error, strip_area, strip_width }`, `Body::seam_edges()
  -> Vec<usize>`, `Body::mesh_checked_coarse(chord, rel, bulge)` with `MESH_BULGE_COARSE`, `Mesh::is_closed()`.
  CHANGED: `volume_measured` / `area_measured` now give any finite value with its honest error; only
  `volume_checked` / `area_checked` refuse an error estimate over 1e-9 of the value.
- `write_step(&[Body], name, uncertainty) -> String`: several solids in one file (one
  ADVANCED_BREP_SHAPE_REPRESENTATION); a body with several shells is written as
  BREP_WITH_VOIDS, the shell holding face 0 being the outer one. `Body::step` is unchanged.

Files: src/p21.rs (text), src/step_read.rs (entity lists, stage, reachability, the public
reading), src/step_build.rs (one solid: topology, geometry, seams), src/step_place.rs
(assemblies), src/step_units.rs (units), src/step_colour.rs (colours), src/step_check.rs
(geometric check, exact volume), src/step_many.rs (writer for several solids), src/spline.rs
(spline curves, integration), src/sphere_torus.rs (parameters and measures of spheres and tori),
src/measure_checked.rs, src/mesh_any.rs, src/mesh_curved.rs (mesh of spheres and tori), src/chart.rs,
src/cdt.rs, tests/step_read.rs, tests/step_read_round.rs, tests/step_read_ball.rs,
examples/step_roundtrip.rs, tools/check_corpus.py.

## Part 21 text

Line breaks and other control characters are ignored everywhere (also inside names, numbers
and strings), comments `/* */`, complex entities `#n=(A(..) B(..))`, typed values
`LENGTH_MEASURE(1.E-6)`, `$`, `*`, enumerations, binaries, reals like `1.` and `1.E-07`,
strings with `''`, `\\`, `\X\hh`, `\X2\..\X0\`, `\X4\..\X0\`, `\S\c` (bytes above 127 are
taken as Latin-1). Several DATA sections. Refused: duplicate `#n`, references to numbers
not in the file, lists nested deeper than 64, anything not in the grammar. Never panics.

## What is read (stages 1 to 4)

- Solids: MANIFOLD_SOLID_BREP, BREP_WITH_VOIDS (hollows as ORIENTED_CLOSED_SHELL; `.F.`
  turns the shell's faces, `.T.` keeps them: one exporter writes hollows with `.T.` and the
  faces already pointing into the hollow).
- Topology: CLOSED_SHELL, ADVANCED_FACE (same_sense), FACE_OUTER_BOUND / FACE_BOUND
  (orientation), EDGE_LOOP, ORIENTED_EDGE, EDGE_CURVE, VERTEX_POINT.
- Geometry: PLANE, LINE (with VECTOR), AXIS2_PLACEMENT_3D, DIRECTION (normalised),
  CARTESIAN_POINT (3D only); stage 2: CYLINDRICAL_SURFACE, CIRCLE; stage 3:
  CONICAL_SURFACE, VERTEX_LOOP (only as the tip of a cone); stage 4: ELLIPSE, HYPERBOLA,
  PARABOLA, and B_SPLINE_CURVE_WITH_KNOTS (plain or rational) of degree 2 made of whole
  Bezier pieces when they are proved to be one of these conics (below).
- Places: SHAPE_REPRESENTATION / ADVANCED_BREP_SHAPE_REPRESENTATION; relationships without a
  transformation join two representations into one frame; REPRESENTATION_RELATIONSHIP_WITH_
  TRANSFORMATION + ITEM_DEFINED_TRANSFORMATION map rep_1 into rep_2 by
  `frame(item_2) o frame(item_1)^-1`; which side is the child is taken from
  CONTEXT_DEPENDENT_SHAPE_REPRESENTATION -> NEXT_ASSEMBLY_USAGE_OCCURRENCE (relating =
  parent), else rep_1 is the child; MAPPED_ITEM places its REPRESENTATION_MAP's
  representation by `target o origin^-1`. Every path from a solid's representation up to a
  root gives one placed solid (a part used twice gives two).
- Units (stage 2): every shape representation's context must state a length unit: SI metre
  with any prefix, or a CONVERSION_BASED_UNIT built on one (inch, foot: its factor is read
  from the file). Everything is converted into mm inside the kernel (factor 1 for mm: no
  change at all), the uncertainty too (in its own unit). Each placement of an assembly is
  scaled with the unit of the representation it belongs to. Refused: a length unit not
  understood, a solid held by representations of different length units, an identity
  relationship joining two representations of different length units. The plane-angle unit
  is read (radian, or a CONVERSION_BASED_UNIT such as degree) into `StepPart::angle_unit`;
  one not understood gives None (refused only where an angle is needed, from stage 3).
- Colours (stage 2): STYLED_ITEM and OVER_RIDING_STYLED_ITEM (file order, a later one wins)
  through presentation_style_assignment, surface_style_usage, surface_side_style,
  surface_style_fill_area, fill_area_style, fill_area_style_colour to COLOUR_RGB (or a
  pre-defined colour by name). On the solid or its outer shell: `StepPart::colour`; on a face:
  `face_colours`. A chain that is unclear (none, several different colours) gives no colour;
  colours never refuse. Styles of one use in an assembly
  (CONTEXT_DEPENDENT_OVER_RIDING_STYLED_ITEM) are not read.
- Ignored (no effect on the shape): product data, presentation (colours, styles, layers),
  material properties, units other than those above; the list is IGNORED in step_read.rs.

Mapping to the kernel: a plane's normal = placement axis, turned when the face's
same_sense is .F. (and again when the shell is turned); `Face::outward` = true. Loops are
turned (order reversed and every edge reversed) when the bound's orientation is .F.
(and again when the shell is turned), so that they run with the material on the left seen
from outside, as everywhere in the kernel. The outer loop of a plane face is the
FACE_OUTER_BOUND; if none, the loop enclosing the largest area about the normal. A line edge
goes from the EDGE_CURVE's first vertex to its second.

Stage 2: a cylinder face is `Surface::Cylinder { origin, axis, radius }` from its placement;
`outward` = same_sense (turned again in a turned shell). A CIRCLE edge whose two vertices are
one is `Edge::Circle`, else `Edge::Arc`; the edge's axis is the circle's axis when the
EDGE_CURVE follows the curve (same_sense .T.), the turned axis when not, so the kernel edge
always runs counter-clockwise about its own axis from the first vertex to the second.

Stage 3: a cone face is the kernel's existing `Surface::Cone { origin, axis, radius,
half_angle }` (block 3; the model did not have to grow): origin and axis from the
placement, radius at the origin (>= 0), half angle = semi_angle x the angle unit, refused
unless 0 < half angle < 90 degrees; the radius grows along +axis in STEP and in the kernel,
and both normals point away from the axis, so `outward` = same_sense as for the cylinder. A
cone without a stated plane-angle unit the reader understands is refused. The tip: the
kernel holds a cone face that ends in its tip by the circle loop alone, without a vertex at
the tip (block 3). Both ways files write a tip end there: a seam from the base circle to a
tip vertex is joined away like any seam (the tip vertex goes with it), and a VERTEX_LOOP
bound is dropped after checking that its vertex lies at the tip within the uncertainty (a
vertex loop anywhere else is refused).

Stage 4, conic edges. Kernel edge kinds: `Edge::Ellipse` (closed) and `Edge::EllipseArc`
existed (blocks 8, 10); `Edge::Hyperbola` existed (block 3); `Edge::Parabola { from, to, apex,
axis, refdir, focal }` was ADDED (append-only; point at t: apex + focal t^2 refdir + 2 focal t
(axis x refdir), t growing from `from` to `to`). An ELLIPSE (semi-axes along its x and y,
either may be the larger) becomes the principal form the kernel wants (|major| >= |minor|,
square, same direction of travel); a closed ellipse keeps the file's vertex wherever it is on
the ellipse (the kernel's own ellipses have it at the end of the major axis; the mesh now
starts at the vertex's parameter, which is 0 for those, so they mesh as before). Direction:
the conic's parameter is turned (minor or the plane normal negated) when the EDGE_CURVE does
not follow its curve.

Conics written as splines (coordinator's decision (a)): a rational quadratic Bezier piece
(P0, 1), (P1, w), (P2, 1) is always an arc of one conic: ellipse for w < 1, parabola for
w = 1 (taken when |w - 1| <= 1e-12), hyperbola for w > 1. With M the middle of P0 P2, the
piece's point at t = 1/2 is S = (M + w P1)/(1 + w), the centre C = M + (M - P1) w^2/(1 - w^2);
S - C and (P2 - P0)/2 (divided by the sine or sinh of the half sweep) are conjugate
semi-diameters, turned into principal axes; a parabola follows from B(t) = P0 + 2t(P1 - P0) +
t^2 (P0 - 2P1 + P2) by completing the square. End weights are normalised (w = w1 /
sqrt(w0 w2)). A spline of several pieces (inner knots of multiplicity 2) must be ONE conic:
17 points of every piece lie on the first piece's conic within the uncertainty, every piece
the same kind, its parameter running on. The proof that the conic is the cut of its faces is
the same check every conic edge gets (below). A quadratic spline that is not one conic is
refused naming it ("spline edges come in stage 5"); a spline of any other shape is a stage-5
entity as before.

Whole-turn faces (decision of stage 2): the kernel's own model holds a whole cylinder wall
as ONE face bounded by loops that wind around the axis, without a seam edge (model.rs:
"a cylinder face has two bounds: outer is the loop of its upper circle"). A STEP face that
uses an edge twice, once each way (its seam), is read into that form: the seam edges are
dropped, the loop is cut at them, and when every piece closes on itself the pieces become the
face's loops, the one highest along the axis being the outer loop. Vertices that only the
seam used go too. The face keeps its one file id (`faces[i]`); the dropped EDGE_CURVEs are
listed in `StepPart::seams`. If the pieces did not close, the seam would stay (an edge used
twice by one face is allowed by `Body::check`); no corpus file of classes 1-2 has that
(counted by the corpus check as `seams_kept`: 0). Why not two half faces: the kernel never
splits its own walls, splitting would change the neighbouring caps (their circle edges
would have to be cut too), and the owner's rule is that such a surface is shown and picked as
one anyway. The kernel's own `Body::volume` gives the right volume for every corpus solid read
so far (within 4e-8 of OpenCascade, the same as the reader's own measure).

## Refused

- Any entity REACHABLE from the solids (through references) whose kind the stage does not
  hold (the list SHAPE in step_read.rs with the stage of each) or that the reader does not
  know at all: the whole file is refused naming the FIRST such entity in file order and
  listing every such kind used by the solids with its count. Of a complex entity the telling
  parts are named (`B_SPLINE_CURVE_WITH_KNOTS+RATIONAL_B_SPLINE_CURVE`). Since stage 2,
  entities no solid uses are ignored, and their kinds are counted in `StepTree::unused`.
  Entities of the placement structure (relationships, transformations, mapped items) are read
  explicitly and refuse when they are of a kind the reader does not know.
- A file without solids; a solid in no shape representation; units as above; a context
  without units; assemblies nested deeper than 32 or looping.
- A solid that fails `Body::check` (an edge not used exactly once each way, an open loop).
- The geometric check on reading (step_check.rs): a vertex farther from a face's plane or
  cylinder, or from its edge's line or circle, than the length uncertainty the file states; a
  circle edge not lying in its plane; on a cylinder a straight edge not along the axis or a
  circle edge that is not a cross-section of it (ellipses come in stage 4); on a cone a
  straight edge that misses the tip or a circle edge that is not a cross-section, or a
  vertex on the other nappe; a cone face whose vector area points the wrong way along the
  axis for its side (outward: against the axis); a flat face's
  outer loop not counter-clockwise about its normal or an inner loop not clockwise; a
  cylinder face whose loops run against its side (its area in (angle, height) by Green's
  theorem has the wrong sign); an outer shell with a volume <= 0 or a hollow with a volume
  >= 0. Stage 4: every conic edge (ellipse, hyperbola, parabola) is sampled at 12 or 13
  points along it and each must lie on the surface of every face it bounds within the
  uncertainty (a conic and a plane section of a plane, cylinder or cone that share five points
  are one curve); hyperbolas and parabolas cannot lie on a cylinder and are refused there.
  The volume is exact: flux of the position through every face / 3; a plane gives
  (origin . normal) x area, a cylinder the closed integral of -h r (r + A cos t + B sin t) dt
  along its loops (A, B the origin's coordinates square to the axis; straight edges along the
  axis add nothing), a cone apex . (vector area), the vector area being half the closed
  integral of p x dp along its loops. Stage 4 rewrote the cylinder term for edges that are
  not square to the axis: flux = origin . (vector area) + r^2 * (closed integral of -h dt),
  where on an edge lying in a plane n.(p - c) = 0 the height is h(t) = -(n.(o - c) + r (n.x
  cos t + n.y sin t)) / n.z, integrated in closed form (circles are the case n = axis).
- A straight edge from a vertex to itself.

## Ids

No face or edge in the owner's files has a name, so ids are given on reading, stable for
the same file:
- a solid: (`brep`, `instance`) = the #number of its MANIFOLD_SOLID_BREP / BREP_WITH_VOIDS
  and the index of its placement (0, 1, ... in the order the reader walks the assembly:
  representations in file order, relationships in file order);
- a face: `faces[i]` = #number of the ADVANCED_FACE that became `FaceId(i)`;
- an edge: `edges[i]` = #number of the EDGE_CURVE of `EdgeId(i)`;
- a vertex: `vertices[i]` = #number of the VERTEX_POINT of `VertexId(i)`.
Kernel indices follow the file: faces in shell order (outer shell, then hollows, each in
its CLOSED_SHELL list order), edges and vertices in order of first use while walking the
faces' bounds (seam edges and vertices only they used are then removed, the rest keep their
order). So a full id of a face is (brep, instance, ADVANCED_FACE number). In the structured
reading a face is (brep, ADVANCED_FACE number) in its part, and a use is a path of nodes.

## Measured (stage 1, 2026-12-21)

Corpus of 171 owner files: Part 21 text read by all 171 (1 585 282 entities, entity count
equal to a regex count in every file, largest file 381 334 entities in 0.7 s). Class "planes
only": 5 of 5 pass (read, `check`, written back, OpenCascade: valid, same solids, volume
within 4e-15 relative, bounding box within 2e-13 mm); 166 later files refused with the
entity named, none crashed or hung. Details: /home/claude/work/kernel-step/PROGRESS.md.

Stage 2 (2026-12-21): classes 1 and 2, 15 of 15 pass (also the 2 assemblies and the multi-solid
files); the structured reading, flattened, equals the flat one in every one of them; 156
later files refused cleanly. Details in PROGRESS.md.

Stage 3 (2026-12-21): classes 1 to 3, 34 of 35 pass; crane.step is refused: its edges
include 14 rational quadratic B-splines (hyperbola arcs, weight 1.083: a plane parallel to
a cone's axis), which Fusion writes as splines; they come with the spline / conic stage.

Stage 4 (2026-12-21): classes 1-3 and 4 (ELLIPSE), with crane.step: 47 of 47 pass.

## Stage 4b: measures that do not hide, and the general mesher

What the app must call from now on for parts read from files (and may call for any body):
- `Body::volume_checked() -> Result<f64, Refusal>` and `Body::area_checked() -> Result<f64,
  Refusal>`: exact, or `Refusal::Unsupported` when one face is of a form the measure does not
  know (no number at all then). They know planes, cylinders and cones bounded by any lines,
  circles, ellipses, hyperbolas and parabolas that lie on them, and screw faces.
- `Body::mesh_checked(chord) -> Result<Mesh, Refusal>`: the general mesher, closed by
  construction, or `Unsupported` (screw faces; a cone face whose seam runs to its tip; loops
  it cannot cut open). The same `Mesh` struct as `Body::mesh`.
- The old `Body::volume` / `Body::area` stay; where they used to give 0 for a face they did not
  know they now try the checked measure and else give NaN (never a silent wrong number);
  every guard in the kernel that compares volumes already treats NaN as a failure. The old
  `Body::mesh` stays as it is for the kernel's own bodies (it was NOT switched: the new mesher
  refuses screw faces and makes other triangles than the old one; it is not proven equal or
  better on every body the kernel builds, so the app keeps its picture).

The measure (src/measure_checked.rs): a plane face (origin . normal) x area; a cylinder face
origin . (vector area) + r^2 S with S the closed integral of -h dt along its loops (every edge
in a plane: h is linear in cos t, sin t there; straight edges along the axis add nothing); a
cone face apex . (vector area), area |vector area . axis| / sin(half angle); the side
(`outward`) must agree with the sign of S or of the axial vector area, else no number.

The mesher (src/mesh_any.rs, src/chart.rs, src/cdt.rs):
- Every edge is sampled once (the old sampler, chord rule unchanged); a face uses its edges'
  points, so neighbours share them: watertight by construction.
- Every face is laid flat in its chart: a plane by two axes in it, a cylinder unrolled (r t,
  h), a cone unrolled about its tip (polar s, t sin(half angle)): lengths are kept.
  Angles are unwrapped along each loop; a loop that goes once round the axis is a "winding"
  loop. No winding loop: the loops as they are (holes moved by whole turns to lie inside).
  Two winding loops (a band): cut open along a straight cut between the nearest pair of their
  points that crosses no loop; the cut's points are new points shared by both sides. One
  winding loop on a cone: cut from the loop to the tip; the tip is a new mesh point (the
  kernel holds no vertex there). A seam the reader kept needs no cut.
- Constrained Delaunay triangulation in the flat chart (incremental insertion with Lawson
  flips; a constraint is put in by taking out the triangles it crosses and triangulating the
  two sides of the cavity; inside by the parity of constraints crossed), then refinement: a
  triangle whose edge midpoints or centroid, put on the surface, lie farther than the chord
  from it gets a new point at its centroid, put on the surface; until none.
- The orientation predicate is evaluated in a fixed order of the three points, so the same
  three points always give the same sign (a point on an edge is on it for both triangles).
- Triangles are turned to face out of the body by the surface normal and `outward`.
- For sphere, torus and spline faces later: a new arm of `Chart` (parameters, point, flat
  position, which parameters are periodic); the refinement already measures the true distance
  to the surface through the chart, so a chart that stretches still meets the chord; a torus is
  periodic both ways (the band cut is then needed in both directions); a sphere's poles are
  tips as for the cone.

Measured over the 47 stage-4 corpus files (default chord = the app's: 0.0004 of the part's
size, at least 0.005 mm; then a tenth and a hundredth of it):
- every mesh closed (each edge of the mesh used by exactly two triangles, once each way); 0
  refused;
- volume within 0.2 % of the exact one at the default chord for 45 files; hwd-0 v2 (0.30 %)
  and jacob-ladder (0.46 %) are off more because the default chord is large against their
  small round features (the old mesher: 0.68 % and 0.63 %); every file converges ten-fold per
  ten-fold smaller chord (jacob-ladder 4.6e-3, 5.7e-4, 6.0e-5);
- 209 086 triangles in all at the default chord; slowest file 114 ms (Namen, 2256 faces);
- shape (longest side^2 / (2 area); 1.15 for an equilateral triangle): 99th percentile median
  79 over the files, at most 377; the worst single triangles (up to 1.1e6) lie in flat faces
  that are themselves that thin (rinne-20-spring-2: a flat face 0.01 mm wide and 12 mm long
  between two of its loops); the mesher adds no points to flat faces;
- the three files whose mesh the stage-2 seam joining had broken in the old mesher
  (blackpill, step-up, dislay-TFT-2-inch) mesh closed with the seams joined, volumes 5.7e-4,
  1.9e-4, 9.7e-4 off at the default chord;
- the old mesher on the same files: closed and within 0.2 % for 24 of 47.

Booleans on read bodies (cut a box over one corner, `combine(.., Cut)`; judged by
OpenCascade cutting the same box from the same part):
- radiusmeter-40 (planes only): works; volume equals OpenCascade's within 6e-10.
- scheibe-40 (planes and whole cylinders): works; equal to OpenCascade's.
- blackpill, hwd-0 v2 (cylinder walls read with joined seams and partial walls): refused
  cleanly (Unsupported, round.rs:665).
- holder-11-17, liftarm-thick v1 (with cones): refused cleanly (Unsupported,
  round_pair.rs:117).
- No wrong result was seen. Not fixed (as asked).

Fallback values that could hide "I do not know this face" (searched in the whole kernel):
- measure.rs face_volume / face_area: `mitred_terms(..).map_or(0.0)`, `wall_terms(..)
  .map_or(0.0)`, `cyl_general(..).map_or(0.0)` (the wedge-5-6mm case): FIXED (checked measure,
  else NaN).
- measure.rs edge_cross: `ellipse_arc_range(..).map_or(0.0)` (a degenerate elliptic arc gave a
  wrong vector area): FIXED (NaN).
- mesh.rs: the dispatch of `Body::mesh` meshes faces of unknown form with arms built for other
  forms (open or wrong meshes, the 23 files above): NOT fixed in the old mesher; the new
  `mesh_checked` refuses instead. mesh.rs `ellipse_arc_range(..).unwrap_or((0.0, 1.0))`
  (samples a wrong arc for a degenerate elliptic arc): not fixed (old mesher).
- harmless (no number about a face comes out of them): measure.rs `cylinder_part(..)
  .unwrap_or(..)` and `cylinder_length` `_ => 0.0` (only reached after the form was
  recognised); mesh.rs mesh_cylinder `_ => 0.0` (plain walls only); model.rs `arc_of`
  fallback (never for an arc); round.rs `rim_plane` `None => 0.0` and round_measure.rs
  `rims_aligned` `_ => 0.0` (only choose an order or an arm); round_arr.rs / round_geo.rs
  `period.unwrap_or(0.0)` (no period means no shift).
- to look at with the boolean work: round_geo.rs `unit3(..).unwrap_or([0, 0, 1])` (the normal
  of a degenerate conic) and hole.rs `plane_z` `Surface::Screw => 0.0`.

## Stage 5: spline edges, and what changed in the mesher

Edges. A B_SPLINE_CURVE_WITH_KNOTS (plain or rational, degree 1 to 25) that is not a conic is
`Edge::Spline`: `curve` holds degree, control points, knots, multiplicities, weights and the
closed flag exactly as written (points converted to mm), `range` the parameters at `from` and
`to` (falling when the EDGE_CURVE runs against the curve). Only the form and knot-type words
(.UNSPECIFIED. in all files seen) are not kept. The parameters are the ends of the curve when the
vertices lie there, else the nearest ones. SURFACE_CURVE / SEAM_CURVE / INTERSECTION_CURVE: the
curve in space is read, the pictures on the faces are not. (Not met in the corpus up to here.)

Proof. Every spline edge is sampled at 8 (degree + 1), at least 32, points in every piece between
two knots; each must lie on BOTH faces within the file's uncertainty, else the file is refused
naming the EDGE_CURVE, the face and the distance. Dense sampling, not a mathematical proof
between the samples.

The exact rule. `meet` = the two surfaces of the edge's faces, kept when they cross (not merely
touch) at every sample and the true curve is within the uncertainty of the spline there.
`Meet::point_near(p)` gives the point of the true curve beside p (Newton steps, to rounding).
`placed` and `mirrored` move it along. Nothing in the kernel uses it yet.

Measures use the SPLINE, not the rule. Plain splines on planes and cones: closed form (Gauss rule
of 12 points per piece, exact up to degree 12). On cylinders, and for rational splines: the same
rule with halving until two results agree; `Measured::error` is the sum of those differences (an
estimate), over 1e-9 of the value the checked measures refuse. A second, larger uncertainty is
the file's: spline and vertices lie off the surfaces, the faces do not quite meet.
`Measured::closing` bounds it to first order (slit area x reach / 3). `volume_checked` returns the
value alone; ask `volume_measured` where the last digits matter.

Seams. Correction to stage 3: "with lines and circles the pieces of a face without its seam always
close" was wrong for a hole that lies ACROSS the seam (bird-feeder: a hole through a cone's
seam): it leaves two halves. `join_seams` now goes on from a piece into the one that starts
where it ends; only if that is not possible or not unique the seam stays. The outer loop is the
highest of the loops that go round the axis (a hole is never taken for it).

Writer. A cone face that ends in its tip and has holes gets a VERTEX_LOOP at the tip (without it
OpenCascade reads the face as empty).

Mesher.
- `mesh_checked_rel(chord, rel)`: the chord of a round face is at most `rel` x its radius (cone:
  smallest radius on the face; tip face: its rim), never under chord / 20; an edge takes the
  finest chord of its faces and is still sampled once. `MESH_REL` = 0.0015 is the default to pass.
- Flat charts of cylinders and cones are pressed along their straight lines, so that triangles
  run across the face instead of filling it with points. Cone faces that reach the tip keep the
  unrolled polar chart. The refinement measures the distance to the surface itself.
- The cut to a cone's tip is chosen so that it crosses no hole.
- For picking: `Mesh::face_of[t]` is the kernel face of triangle t, `Mesh::edges[k]` the chain
  of mesh points of kernel edge k (each neighbouring pair is one boundary piece). With
  `StepPart::faces[..]` and `StepPart::edges[..]` these give the numbers of the file.

## Stage 6: spheres and tori

How they are held (model.rs):
- Torus: `S(u, v) = origin + (major + minor cos v)(cos u x + sin u y) + minor sin v axis`, normal away
  from the tube's middle line, `outward` = same_sense as for the cylinder.
- `major` >= `minor`: a ring. `major` < `minor`: the formula crosses itself on the axis and only the
  sheet with major + minor cos v > 0 is meant: the APPLE (outer part) for `major` >= 0, the LEMON
  (inner part) for a NEGATIVE `major` (the lemon of a torus with radius R is held as -R; formula and
  normal then stay the same). DEGENERATE_TOROIDAL_SURFACE: select_outer .T. apple, .F. lemon. A plain
  TOROIDAL_SURFACE with major < minor does not say which: the sheet its edges lie on is taken. No
  corpus file has either.
- Sphere: `axis` is only the file's placement.
- A sphere face with loops has no seam: it is the part to the left of its loops (seams are joined away as
  on the cylinder; poles are no vertices). A cap is one loop, a ball with a hole two.
- A WHOLE sphere, apple or lemon keeps its seam: one arc from pole to pole (tip to tip), which the outer
  loop walks there and back (2 vertices, 1 edge, 1 face). So `Body::check` and every loop stay as they
  are: no face without a loop. An app that draws edges can leave out an edge that one face uses twice.
- A ring torus: when two loops that go round (its axis or its tube) remain, the seams are joined away; else
  (whole ring, whole ring with holes in it) both seams stay, 4 uses in the outer loop.
- A bound that is only a point (VERTEX_LOOP) is checked to lie on the surface and dropped. When it is the
  only bound (another way to write a whole surface) the reader makes the seams: these edges and
  vertices have the number 0 in `edges` / `vertices`.

Reading check: every edge on its sphere or torus by points along it (circles and conics 6 per quarter,
at least 7: more than the 8 points a circle can share with a torus it does not lie in, once the
sweep is a quarter or more; for shorter arcs it is a sample, like the splines), no straight edges. Which
side of its loops a face is follows from their direction. It cannot be wrong for one face alone (a cap
and the rest of the ball are both proper faces); the topology (each edge once each way) and the sign of
the shell's volume catch a wrong one.

Measures (src/sphere_torus.rs; the formulas are at its top). Closed forms: circles on a sphere; circles
round the axis and round the tube of a torus. Numerical with the error estimate of stage 5: splines, and
any other curve on them (e.g. the slanting circles of a torus). The area of the region is known from the
loops up to the whole surface (4 pi of solid angle; 4 pi^2 in (u, v)) and must lie between 0 and
that; a face so thin that this cannot be told is refused (within 1e-10 of the whole plus the
looseness of its loops).

The rule for ending the numerical halving got a floor at the level of rounding (stage 5 had none and
halved 14 times over noise): same volumes, reading of files with many splines about 100 times faster
(ikea-weiche-v2: 12.7 s, now 0.1 s with all measures).

Mesher (src/mesh_curved.rs). No face is cut open, the chart is chosen instead:
- sphere: stereographic projection from a point outside the face; poles need no care.
- torus: loops round the axis or the tube: a ring in the plane (log-polar); none: (u, v) flat; round a tip:
  the tip in the middle.
- whole ring: (u, v) with both seams; whole sphere, apple, lemon: two halves along a circle through a
  seam point (mesh points only).
- the triangle test measures the true distance as before; besides, triangles whose corners or middle look
  in directions more than 90 degrees apart are split, and a sphere face starts with up to 32 spread points
  (a ball with a pinhole has all its given points close together).
- a constraint walked there and back (a slit) no longer splits the region (cdt.rs, smallest crossing count).
- chord rule: `rel` x radius of the sphere, `rel` x MINOR radius of the torus.
- the cut of a band no longer runs along an edge that lies on the same line (found by tor-fussball).
- NEW in `mesh_checked_rel` (finite `rel`): the mesh volume is compared with the measured one; when it is
  off by more than 0.2 %, all chords shrink together and the mesh is made once more. (razor-holder-21.6, a
  wall 1.8 mm thick at radius 10: 0.35 % before.) `mesh_checked` is unchanged.

`Body::mesh` (the old one) hands bodies with such faces to `mesh_checked`; when that refuses the mesh is
EMPTY. `bore` / `drill` refuse then.

Writer: SPHERICAL_SURFACE, TOROIDAL_SURFACE, DEGENERATE_TOROIDAL_SURFACE. Faces without seams are read
rightly by OpenCascade, except an apple or lemon face round its tip: there a seam from the rim to the
tip is written.

`Meet` works for spheres and tori (points and normals of their level functions). Where a rounding touches its
neighbour the surfaces do not cross: files write circles there (read as circles) or splines, and those
get no rule.

The judge is wrong on some sphere faces: a ball cut flat askew to its own axis (tests/step_read_ball.rs,
cut_ball_tilted_3) has a closed-form volume; OpenCascade's adaptive integration is 5.5e-5 off, on the file
and on ours alike.

Not meshed (refused): an apple or lemon face that holds both tips without being the whole sheet.
Not verified: spheres and tori in hollows of real files; SURFACE_CURVE around their edges.

## After stage 6: seams told, two volumes, a coarse mesh

- `Body::seam_edges()`: the edges that one face uses twice (indices into `edges` and `Mesh::edges`), whatever
  the surface. They are lines of the model, not of the shape; the app may leave them out of the picture.
- Two volumes, side by side; the kernel does not say which is "the" volume. `volume_measured`: the faces
  as given; the slits between them (edges off their surfaces, within the file's uncertainty) stay open,
  `closing` bounds what they may cost. `volume_closed` (src/measure_closed.rs): from the foot of every
  edge on each of its two surfaces a narrow strip goes to the edge itself, so faces and strips bound one
  closed body, and its volume does not depend on where it is measured from. `strip_area`,
  `strip_width` tell how much was added. No such second value for the area: the area of the strips is
  not surface of the part (it is told apart). The MESH closes the slits a third way (its last triangles
  slope from the edge to the surface), so it tends to a third value between or beside the two.
- `mesh_checked_coarse(chord, rel, bulge)`: on faces that are round both ways (sphere, torus, spline surface) the
  chord follows `bulge` x their radius instead of `rel`; the volume is not held to 0.2 %.

## Stage 7: spline surfaces

Model: `Surface::Spline(Arc<SplineSurface>)`, kept exactly as written (degrees, control points u outer v inner, knots,
multiplicities, weights, closed flags; the form words are not kept). Normal dS/du x dS/dv, `outward` =
same_sense. A mirror turns `outward` (the mirrored patch's own normal points the other way). Seams
stay: a closed patch is held as the file has it. A VERTEX_LOOP is allowed at a side drawn together.

Search (src/spline_surface.rs): point and two derivatives (Cox - de Boor), the foot of a point by Newton steps with
the full second-order matrix, held at the ends of the range; `feet` tries starts over the whole patch
and gives every place within reach (two on a seam).

Loops in (u, v) (src/spline_face.rs): the files give edges in space; pictures on the faces (SURFACE_CURVE and so on)
are not used. Every edge is followed from its middle to both ends, as densely as spline edges are
checked (8 (degree + 1), at least 32 places in every piece). An edge that runs along an end of the
range within the uncertainty is held there. On a seam the neighbours say which side is meant, and an
edge used twice takes both. At a side drawn together to a point the way from one edge to the next
is a straight line in (u, v).

Refused, naming the face's or edge's number:
- an edge off the surface by more than the file's uncertainty (EDGE_CURVE);
- a patch whose control points all fall together (the surface's own number);
- a loop that does not start on the surface where the edge before ends (a point drawn together that cannot be
  ordered);
- an outer loop against same_sense, an inner loop the wrong way round (ADVANCED_FACE): here one face alone tells;
- a normal that vanishes inside the face, or that jumps to the other side between two places (a fold). A sharp
  ridge, where it turns quickly but step by step, is taken. Sampled: 4 (2 for patches of many knots) places
  per piece between two knots each way.
- NOT detected: a patch that crosses itself far from its edges. Creases (knots of full multiplicity) are not
  refused: search, measure and mesh work piece by piece and the 71 faces of the corpus that have such
  knots pass.

Measures: - closed integral of G du (or + G dv: the inner integral runs along the parameter with fewer pieces). For
an untrimmed plain patch the volume is exact (Gauss's rule on polynomials). Trimmed edges, rational
patches and every area: numerical, `error` tells the estimate.

Mesher (src/mesh_spline.rs): triangulated in (u, v), each stretched to steps the chord allows; a place beside the
end of the range is laid outside it (so edges beside each other keep their order); triangles on a side drawn
together have no width and are left out; the finished mesh of a body with spline faces is checked
(`is_closed`) and refused if it is not closed. The chord follows `rel` x the radius of curvature that 9 of
10 places of the patch do not go under. A face that cannot be triangulated in (u, v) (a sliver, an outline that
doubles back on itself within the uncertainty) is filled with triangles between its own corners, if
they stay within twice the chord of the surface.
For ALL faces: where polygons of a cusp or a sliver cross though the curves do not, the flat positions (never the
mesh points) are moved a little out of the face and it is tried again. If that fails, tangles of up to 24
points are cut off and filled for themselves with the triangles of smallest area, their inner sides
with a point of their own in the middle (the face beside may join the same two points). A body that still
fails is tried once more with a quarter of the chord (`mesh_tried`). The triangulation decides left and
right exactly (cdt.rs), and takes its points in a scattered order (long outlines were slow).

Following an edge may jump to another place of the patch only over a pole; an edge that stops fitting one
side of a seam is refused (it went on at the other side, and volume and mesh differed).

Writer: both entity forms, control points and knots unchanged.

`Meet` works with spline surfaces (distance to the foot). Most blends touch their neighbours without crossing:
no rule there.

Two corrections to earlier stages: a straight edge on a cone is now judged by its distance from the cone, not by
how far its extension misses the tip; the distance of a point beyond a cone's tip is that to the tip
(it was that to the origin, which could blow up `closing`).

## Swept surfaces, and the sense of a lemon (0.0.92)

SURFACE_OF_REVOLUTION and SURFACE_OF_LINEAR_EXTRUSION are read over B-spline curves and over a TRIMMED_CURVE of an ellipse, parabola
or hyperbola: they become spline surfaces, exactly (step_swept.rs). Over a line, a circle or an untrimmed conic: refused, named.

DEGENERATE_TOROIDAL_SURFACE with select_outer .F. (the lemon): its normal from the parameters points the other way than ours. Before 0.0.92 both
writer and reader had it wrong, so our own files came back right and others read them inside out. Now both follow the standard; a file of our own from
before (told by its header: originating system) is read by the old rule.

## Not covered yet

The swapped-relationship and MAPPED_ITEM branches, unit
conversion and the SURFACE_CURVE wrappers have no corpus file up to class 5; all four are tested by
hand-made texts (the wrappers in tests/step_read_patch.rs; the Creo files of class 6 use them too). Colours per use in an assembly are not read.
