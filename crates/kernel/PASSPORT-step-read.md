# cadaster-kernel passport: reading STEP (stage 1 of 7)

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
- `write_step(&[Body], name, uncertainty) -> String`: several solids in one file (one
  ADVANCED_BREP_SHAPE_REPRESENTATION); a body with several shells is written as
  BREP_WITH_VOIDS, the shell holding face 0 being the outer one. `Body::step` is unchanged.

Files: src/p21.rs (text), src/step_read.rs (topology, geometry, entity lists, stage),
src/step_place.rs (assemblies, units), src/step_check.rs (geometric check),
src/step_many.rs (writer for several solids), tests/step_read.rs,
examples/step_roundtrip.rs, tools/check_corpus.py.

## Part 21 text

Line breaks and other control characters are ignored everywhere (also inside names, numbers
and strings), comments `/* */`, complex entities `#n=(A(..) B(..))`, typed values
`LENGTH_MEASURE(1.E-6)`, `$`, `*`, enumerations, binaries, reals like `1.` and `1.E-07`,
strings with `''`, `\\`, `\X\hh`, `\X2\..\X0\`, `\X4\..\X0\`, `\S\c` (bytes above 127 are
taken as Latin-1). Several DATA sections. Refused: duplicate `#n`, references to numbers
not in the file, lists nested deeper than 64, anything not in the grammar. Never panics.

## What is read (stage 1)

- Solids: MANIFOLD_SOLID_BREP, BREP_WITH_VOIDS (hollows as ORIENTED_CLOSED_SHELL; `.F.`
  turns the shell's faces, `.T.` keeps them: one exporter writes hollows with `.T.` and the
  faces already pointing into the hollow).
- Topology: CLOSED_SHELL, ADVANCED_FACE (same_sense), FACE_OUTER_BOUND / FACE_BOUND
  (orientation), EDGE_LOOP, ORIENTED_EDGE, EDGE_CURVE, VERTEX_POINT.
- Geometry: PLANE, LINE (with VECTOR), AXIS2_PLACEMENT_3D, DIRECTION (normalised),
  CARTESIAN_POINT (3D only).
- Places: SHAPE_REPRESENTATION / ADVANCED_BREP_SHAPE_REPRESENTATION; relationships without a
  transformation join two representations into one frame; REPRESENTATION_RELATIONSHIP_WITH_
  TRANSFORMATION + ITEM_DEFINED_TRANSFORMATION map rep_1 into rep_2 by
  `frame(item_2) o frame(item_1)^-1`; which side is the child is taken from
  CONTEXT_DEPENDENT_SHAPE_REPRESENTATION -> NEXT_ASSEMBLY_USAGE_OCCURRENCE (relating =
  parent), else rep_1 is the child; MAPPED_ITEM places its REPRESENTATION_MAP's
  representation by `target o origin^-1`. Every path from a solid's representation up to a
  root gives one placed solid (a part used twice gives two).
- Units: every shape representation's context must state its length unit as
  SI_UNIT(.MILLI.,.METRE.); anything else is refused (no conversion yet: chosen, because all
  corpus files are mm). The angle unit is not looked at yet (needed from stage 3, cones).
- Ignored (no effect on the shape): product data, presentation (colours, styles, layers),
  material properties, units other than those above; the list is IGNORED in step_read.rs.

Mapping to the kernel: a plane's normal = placement axis, turned when the face's
same_sense is .F. (and again when the shell is turned); `Face::outward` = true. Loops are
turned (order reversed and every edge reversed) when the bound's orientation is .F.
(and again when the shell is turned), so that they run with the material on the left seen
from outside, as everywhere in the kernel. The outer loop is the FACE_OUTER_BOUND; if none,
the loop enclosing the largest area about the normal. A line edge goes from the EDGE_CURVE's
first vertex to its second.

## Refused

- Any entity whose kind the stage does not hold (CYLINDRICAL_SURFACE, CIRCLE, ...: the list
  SHAPE in step_read.rs with the stage of each) or that the reader does not know at all,
  anywhere in the file, even if unused: the whole file is refused naming the FIRST such
  entity in file order and listing every such kind with its count. Of a complex entity the
  telling parts are named (`B_SPLINE_CURVE_WITH_KNOTS+RATIONAL_B_SPLINE_CURVE`).
- A file without solids; a solid in no shape representation; a length unit other than mm;
  a context without units; assemblies nested deeper than 32 or looping.
- A solid that fails `Body::check` (an edge not used exactly once each way, an open loop).
- The geometric check on reading (step_check.rs): a vertex farther from a face's plane or
  from its edge's line than the length uncertainty the file states; an outer loop not
  counter-clockwise about the face normal or an inner loop not clockwise; an outer shell
  with a volume <= 0 or a hollow with a volume >= 0.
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
faces' bounds. So a full id of a face is (brep, instance, ADVANCED_FACE number).

## Measured (stage 1, 2026-12-21)

Corpus of 171 owner files: Part 21 text read by all 171 (1 585 282 entities, entity count
equal to a regex count in every file, largest file 381 334 entities in 0.7 s). Class "planes
only": 5 of 5 pass (read, `check`, written back, OpenCascade: valid, same solids, volume
within 4e-15 relative, bounding box within 2e-13 mm); 166 later files refused with the
entity named, none crashed or hung. Details: /home/claude/work/kernel-step/PROGRESS.md.

## Not covered yet

Cylinders and circles (stage 2), cones, VERTEX_LOOP, angle units (3), ellipses (4), spline
curves, SURFACE_CURVE / PCURVE (5), sphere, torus (6), spline surfaces (7); unit conversion;
the swapped-relationship and MAPPED_ITEM branches are tested only by hand-made texts (no
corpus file of stage 1 uses them).
