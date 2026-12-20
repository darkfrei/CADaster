# cadaster-kernel passport (block 1)

Takes: `prism(outer, holes, height)` from `Outline` (Path or Circle) in mm, z up;
`Body::through_hole(center, radius)`; `chord` for `mesh`; a name for `step`.
Gives: `Body` (flat vertices/edges/faces, u32 id newtypes), exact `volume`/`area`
(divergence theorem), `check`, `Mesh`, STEP text (AP214, one solid).
Refuses (typed `Refusal`, body untouched): NotFinite, NotPositive, TooFewPoints,
ZeroLengthSide, SelfCrossing, HoleOutside, HolesTouch, NoSuchFace, NotInsideFace,
TooCloseToEdge; `check` adds BrokenModel. Touch tolerance 1e-7 mm.

Choices where the text left room:
- Planes always have `outward: true`, normal out of the body. A cylinder normal is
  radial away from its axis; `outward: false` marks a hole wall (STEP same_sense .F.).
- Loops have the material on the left seen from outside: outer ccw, inner cw.
- A cylinder face has two bounds: `outer` = loop of the upper circle, `inner[0]` = lower.
  Walls have no seam line; each circle edge is one closed edge with one seam vertex
  at angle 0 (+x of the center), forward = ccw about +z.
- Vertex, edge, face order: top plane 0, bottom plane 1, outer wall faces, then holes.
  through_hole only appends; existing ids never change. Private `caps` list names the
  (top, bottom) pairs, so no face search is needed.
- Paths are normalised (outer ccw, holes cw). Collinear corners are allowed.
- `Body::empty()` exists so NoSuchFace is reachable; `check` also needs each edge
  once forward and once reversed.
- Hole pair test: uniform grid over inflated hole boxes, each box pair tested once.
- Mesh: circles sampled with n = ceil(pi / acos(1 - chord/r)), at least 8, inscribed.
  Planar faces: monotone decomposition by sweep (no bridges, no new points), stack pass.
- STEP numbers use the shortest round-trip text, exponent as `1.0E-7`.

Not covered: arcs, other bodies than prisms (cylinder rings must have equal sampling).
