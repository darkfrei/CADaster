# Fillets on edges (owner, 2026-12-22)

A fillet is an additional parametric change of a part (see DECISIONS): it lies on top of the
body with its own numbers (which edges, radius), can be changed or removed later.

## Method, in the owner's words
Both faces of the chosen edge are moved inwards by the radius (an offset of each surface).
Where the two offset surfaces meet is the AXIS of the fillet (for two planes a straight line,
in general a curve: the path of the centre of a ball of this radius that touches both faces).
The fillet surface is what that ball sweeps; it touches each face along a line (the two
touch lines), and the material between the touch lines and the old edge is taken away
(outer edge) or added (inner edge).
The axis is followed for as long as BOTH faces of the edge exist under the ball. It may be
followed farther (onto the unbounded surfaces behind the faces), with a warning.
A second way, later: the rolling ball proper, which also gives the corners where several
filleted edges meet.

## Stages
1. Kernel: straight edge between two flat faces -> a cylinder face. One or several edges,
   one radius. Outer and inner edges. Ends of the edge at faces that the fillet runs out
   through (they get an arc in their outline). Refusals with a reason for everything else.
2. Kernel: circular edge between a flat face and a cylinder (rim of a boss, mouth of a hole)
   -> a torus face.
3. Corners where two or three filleted edges meet (ball patch), chains of edges that run
   smoothly into each other.
4. App: picking edges of a body, the command `fillet radius <mm> edge ...`, the panel,
   the fillet as a step that can be changed or removed.
5. Chamfers by the same road (an offset along each face, a flat face between the two lines). Done in 0.0.65: command
   `chamfer size ...`, panel Chamfer (fillet.rs, doc_fillet.rs, fillet_panel.rs hold both tools).

## The general fillet (owner, 2026-12-22, later the same day)
"Try to apply this to any surface at all, so that a meeting of cones, tori, ellipses or even
splines works. A file of its own may be given to it."
The same method for every pair of faces: offset both surfaces by the radius, the meet of the
offsets is the path of the ball's centre (in general a curve without a closed form), the
fillet face is what the ball sweeps between the two touch curves. Where the result has a
closed form (cylinder, torus) that form is used; elsewhere the path and the fillet face are
splines within a stated tolerance. File: crates/kernel/src/fillet_general.rs.

## Two tools (owner, 2026-12-22, his correction)
"I think these will be different tools: a radius on edges, and many radii on edges; slightly
different." So:
- `Fillet`: ONE radius and a list of edges. The simple, everyday tool; its panel is a number
  and the edges. Command `fillet radius <mm> edge ...`.
- `Fillet rows` (working name; the owner names it): a LIST of rows, each a radius and its
  edges, made for edges of different radii that meet. Its panel is a table. Command
  `fillet.rows radius 10 edge 3 edge 5 radius 20 edge 7 radius 30 edge 8`.
They are two commands and two steps in a part's history; the kernel may serve both by one function.

## Several radii at once (the second tool)
The fillet tool holds a LIST; each row is a radius and a list of edges. One call may so give
edge A 10 mm, edge B 20 mm, edge C 30 mm, also when the three meet in one vertex. To be tested
at different angles between the edges (not only the square corner of a box), outer and inner
mixed. Command form: `fillet radius 10 edge 3 edge 5 radius 20 edge 7 radius 30 edge 8`
(each `radius` opens a row). Kernel: `fillet_rows(&Body, &[(radius, Vec<EdgeId>)])`.
The corner where edges of different radii meet is the hard part: the ball changes size, so the
corner patch is not a piece of one sphere. To do after the running fillet work is merged.

## Editing and removing (owner, 2026-12-22)
"We must edit or even remove fillets: they must not spoil the geometry they are based on, or
they must be able to restore it."
- Remove: the part is exactly the body before the fillet (volume, counts and ids of faces
  and edges).
- Change of radius: equal to a fresh fillet of the new radius on the body before.
- For every kind of part, also one without a history that can be rebuilt (read from STEP,
  after a boolean): then the fillet step keeps what it needs to restore.
- Steps made after the fillet are replayed on the restored body; a later step that named a
  face or edge made by the fillet is reported by name, never dropped silently.
This is why the kernel edits in place and keeps the old ids.
