# cadaster-kernel passport: the local boolean and names

Clean room: written from textbook geometry; OpenCascade only judges (tools/check_cuts.py).

## Public
- `change(a, b, how) -> Result<Change, Stop>`: cut, common, fuse; `a` is the part, `b` the tool.
  `Change { body, faces, edges, vertices }`: for every NEW index a `Source`:
  `Old(i)` (the old thing or a piece of it), `Tool(j)` (made by that thing of the tool, or a piece),
  `Meet { old, tool }` (edge where the two faces meet), `Pierce { edge, face }` (vertex: old edge through
  tool face), `Pierced { face, edge }` (vertex: tool edge through old face).
- `became(&change.faces, n) -> Vec<Became>`: old index -> `One(new)`, `Gone`, `Pieces(list)`.
- `Stop { refusal, text }`: the text names the face in the way ("the cut meets face 4 (torus) ...").
- `Names`, `Name { number, mark }`, `Roles`, `ToolNames::{Shape, Part, Image}`:
  `names.after(&change, tool, last_roles, random) -> (Names, Roles)`: docs/spec-part-elements.md 4 and 5.
  Keep the `Roles` with the operation and hand them to its next run. `random`: any source of 64 bits.
- `mirrored` and `placed` keep the order: thing i is the image of thing i. So a mirror image joined
  with `change` has `Tool(j)` = the image of thing j of the source (`ToolNames::Image`).
- `pocket`, `boss` (tapered too), `drill`, `bore`, `combine` try the older code first and use the local
  boolean for what it refuses. When a face of the part goes or is cut, the indices behind it move: use
  `change` where indices matter.

## Limits
- Touched faces: plane, cylinder, cone. Touched sphere, torus, spline surface: refused by name.
  Untouched: anything `mesh_checked` knows. Helix and screw bodies: refused.
- Refused as `Touching`: tangent surfaces, contacts between 1e-7 and 4e-7 mm, cylinders of one size whose
  axes cross, a cut through the tip of a cone.
- Several solids: `Pieces`.
- Crossing curves of cylinders / cones are cubic splines within 3e-8 mm, with their `Meet`.
- Edges of a file may lie up to 0.02 mm off a touched face.
- `through_hole` works only on the kernel's own plates (`caps`); a body made by the local boolean has none.
- A joint of two parts whose faces are flush: faces of the tool become part of the old face.
- Names: marks of things that are gone are not remembered; a fresh mark could in theory repeat one.

## Traps
- `geo.pool` holds points that were only looked at: split edges at the used ones (`split_segs_at`).
- The own edges of a face give no vote about its side; only the curves of the other body do.
- `Body::mesh` hands a body it leaves open to the general mesher.
- OpenCascade's volume integral is off on some faces with ellipse, hyperbola and spline edges (up to
  4e-4 with its default accuracy, 5e-6 with the adaptive one): compare the volume of "common", then meshes.
- `CADASTER_TRACE=1` prints the reason, and the faces of a result that does not close.
