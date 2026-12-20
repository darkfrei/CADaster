# cadaster-kernel passport (blocks 1, 2)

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

Not covered: arcs, other bodies than these (cylinder rings need equal sampling).
