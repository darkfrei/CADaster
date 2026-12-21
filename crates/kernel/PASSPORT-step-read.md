# cadaster-kernel passport: reading STEP (stages 1 to 4 of 7)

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
- `write_step(&[Body], name, uncertainty) -> String`: several solids in one file (one
  ADVANCED_BREP_SHAPE_REPRESENTATION); a body with several shells is written as
  BREP_WITH_VOIDS, the shell holding face 0 being the outer one. `Body::step` is unchanged.

Files: src/p21.rs (text), src/step_read.rs (entity lists, stage, reachability, the public
reading), src/step_build.rs (one solid: topology, geometry, seams), src/step_place.rs
(assemblies), src/step_units.rs (units), src/step_colour.rs (colours), src/step_check.rs
(geometric check, exact volume), src/step_many.rs (writer for several solids),
tests/step_read.rs, tests/step_read_round.rs,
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

## What the rest of the kernel does with bodies read from files (measured in stage 4)

- STEP writer: every edge kind read is written as itself (ELLIPSE, HYPERBOLA, new: PARABOLA).
- `Body::check`, `placed`, `mirrored`: know every kind (Parabola added to them).
- `Body::volume` (measure.rs): right for 46 of the 47 corpus files; WRONG for wedge-5-6mm
  (-20 %): four cylinder faces bounded by an elliptic arc, an arc and two lines get 0
  (`cyl_general` gives None for them, most likely its 1e-7 relative test that the ellipse's
  projection is the cylinder's circle; not looked into further), and `map_or(0.0)` hides it.
  A silent misreading. The reader's own volume (`StepPart::volume`) is right there.
- `Body::mesh`: for 24 of the 47 files the mesh is open or its volume is off by more than
  0.2 % (chord 0.01): mesh.rs knows only the special cylinder and cone forms the kernel builds
  itself. 5 of them are class 2 (only planes and cylinders). Joining seams (stage 2) made 3 of
  them worse (blackpill, step-up, dislay-TFT-2-inch mesh closed with the seam kept), the others
  fail either way. Parabola edges are sampled, but the faces they bound do not mesh.
- Booleans (`combine`): not tried on read bodies. round.rs refuses hyperbola and parabola
  edges (Unsupported); for the other kinds the positions it knows are listed in
  PASSPORT-boolean.md; a read body is not one of the forms it was built for.

## Not covered yet

Spline curves, SURFACE_CURVE / PCURVE (5), sphere,
torus (6), spline surfaces (7). The swapped-relationship and MAPPED_ITEM branches are tested
only by hand-made texts (no corpus file of classes 1-2 uses them). Colours per use in an
assembly are not read.
