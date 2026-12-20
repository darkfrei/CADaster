# cadaster-kernel passport, block 10: `tray` (a frame or box folded from one sheet)

`tray(width, depth, section, floor) -> Result<Body, Refusal>`, new files src/tray.rs, src/tray_edge.rs,
tests/tray.rs. The section is a closed outline in (u, v): u outward from the side of the rectangle
[0, width] x [0, depth], v = z. Side k (0: y = 0, 1: x = width, 2: y = depth, 3: x = 0) carries the
point (u, v) from one mitre plane to the other; at corner c the mitre plane holds the points
`corner + u d_c + v ez` with d_c = (+-1, +-1) (the diagonal). The four pieces and the plate are one
body: the mitre faces cancel and are not built.

## New edge kind
`Edge::EllipseArc { from, to, center, major, minor }`: point at t = `center + major cos t + minor sin t`,
runs from `from` to `to` with t increasing (ccw about major x minor), sweep = t(to) - t(from) taken in
(0, 2 pi) (the two vertices fix the arc). The seams of the tray: major = r d_c (length r sqrt 2),
minor = r ez, t = the angle of the section arc. STEP: trimmed `ELLIPSE` (placement axis major x minor,
reference direction major), `EDGE_CURVE` from -> to, same sense. Mesh: sampled once with n =
ceil(sweep / (2 acos(1 - chord/|major|))) >= 2 pieces, shared by both cylinders, in `Mesh::edges`.
Measure: the edge integral of (p - p0) x dp is (C - p0) x (q1 - q0) + (major x minor) sweep.

## Faces
Per section side i and side k of the rectangle one face: a plane (normal (dv out_k - du ez)/|.|) with
four lines, or a part of a cylinder (axis along the side, radius of the arc, `outward` = the section
arc turns left) with two lines and two elliptic arcs. A cylinder face that is cut at a joint of the
degenerate corner has three edges. Horizontal section lines (all four sides coplanar) give ONE face:
outer loop = the joint lines of the outer joint, inner loop = those of the inner joint; with `floor`
the inner loop of the side next to the vertical side is dropped (the plate is part of it); if that side
is not horizontal the plate top / bottom is a rectangle face of its own. Consecutive collinear lines of
the section are merged (the vertical side is checked before merging: two collinear pieces are refused).
Edges and vertices are made only when a face uses them. `caps` stays empty (so `through_hole` says
NoSuchFace or Unsupported on a tray; use `drill`).

## Measure of a cylinder part between two mitre planes
Point = O + lambda d + rho(t), rho(t) the radial vector (length r) of the first arc; the plane of each arc
gives lambda as a linear function of rho; dA = r dt dlambda, p.n = (O.rho)/r + r. Volume = sign/3 *
int (O.rho + r^2)(lambda_B - lambda_A) dt, area = r int |lambda_B - lambda_A| dt: 16-point Gauss-Legendre
on panels of at most 1.6 rad of a trigonometric polynomial of degree 2: exact to rounding (no numeric
approximation of the geometry). Planes use the loop integral as before (exact). Mesh: a strip between the
two sampled arcs (equal sample counts, same generators), triangles turned to the wanted normal; triangles
with two equal ends (degenerate corner) are dropped.

## Volume formula and the safety net
V = sum over the four sides of (L_k A + 2 int u dA) = A (2 W + 2 D) + 8 int u dA, plus with `floor`
(W + 2 u0)(D + 2 u0)(v_top - v_bottom) of the vertical side. A and int u dA come from Green
(closed integrals of u^2/2 dv, lines and arcs closed form). `tray` builds the body, then requires
`check()` Ok and |volume - formula| <= 1e-9 relative, else it returns Unsupported (never a wrong body).

## Refusals
NotFinite (width, depth, section), NotPositive (width or depth <= 0), the refusals of `prism` for the
section (TooFewPoints, ZeroLengthSide, SelfCrossing, NotClosed, BadArc), Unsupported (a circle; the
smallest-u part is not exactly one vertical straight side: an arc, a slanted side, two collinear sides,
a point; u0 > 1e-9), SelfOverlap: u0 < -min(W, D)/2 (reaches beyond the middle); and u0 = -min/2 (within
1e-9) unless the tray is a square with floor (rectangle: the inner walls of two sides would touch face to
face; frame: the four inner walls collapse into one line); and 0 < W + 2 u0 < 1e-6 (slivers).
Square + floor + u0 = -W/2 is built: the plate has size 0, the four corner points of the joints at u0 are
one vertex, the faces next to it are triangles (or the horizontal floor face has no inner loop).
(The spec writes -min/2 < u0 but its test 5 asks for u0 = -width/2; test 5 is followed.)

## Other operations
`check`, `volume`, `area` (exact), `mesh`, `step`, `face_at` (flat faces: floor top, bottom, rim tops),
`drill` and `bore` through the floor and through a wall away from the corners: work (volumes exact; the
tilted hole in a leaning wall is an `Ellipse`). A hole at a corner: TooCloseToEdge / Unsupported, body
untouched. `boss` on a flat face: works. `pocket`: Unsupported on every tray (the existing guard
`drill_walls_in_box` treats a cylinder with a horizontal axis as a possible sideways hole; it is also right
to refuse: a pocket near the bend could cut through the rounded underside, which `room_ahead` does not see).
`through_hole`: refused (no caps). `place`/transform: new arm for the edge.

## Changes to existing files
model.rs (the `EllipseArc` variant, arms in `edge_ends`, `edge_prim`), measure.rs (`edge_cross` arm; a
`mitred_part` branch in `face_volume` and `face_area`), mesh.rs (`sample_edge` arm; one match arm that
calls `mesh_mitred`), step.rs (`step_edge` arm), locate.rs, hole.rs, region.rs, chamfer.rs (one line each:
distance of the plan view of the arc, via `plan_poly`), boolean_place.rs (transform arm), lib.rs
(`mod tray; mod tray_edge; pub use tray::tray;`).
