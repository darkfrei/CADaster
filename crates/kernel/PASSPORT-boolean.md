# cadaster-kernel passport, block 9: combine (cut, common, fuse) of flat bodies

Takes: `combine(a, b, Combine::{Cut, Common, Fuse})` for two bodies in the same coordinates
whose faces are all planes with straight (Line) edges; `Body::placed(origin, x, y, z)`.
Gives: one ordinary `Body` (planes, Line edges, `caps` empty). It may have hollows (more than
one shell). Refuses (typed, nothing is built): `Empty`, `Pieces`, `Touching` (new), `Unsupported`
(any face that is not a plane, any edge that is not a Line, an operand with two vertices closer
than the band, a face that is not flat to 2e-7 or whose loops run the wrong way; since block 11 an
operand with a round face or a curved edge goes to the round pipeline instead, see the block 11
section, and only the positions listed there stay `Unsupported`), `NotFinite`,
`BrokenModel` (an operand fails `check`). Clean room: written from the task text and
research-boolean-occ.md; no kernel or mesh-boolean source was opened.

## Files
`boolean.rs` (API, load, classification, selection), `boolean_pool.rs` (vertex pool, flat face
record, point-in-face), `boolean_clip.rs` (contact of two faces: section line, coplanar edges),
`boolean_arr.rs` (crossing points, splitting, loop tracing per face), `boolean_asm.rs`
(pairing test, merging of coplanar neighbours, straight-through vertices, shells, Body),
`boolean_place.rs` (`placed`). Tests: `tests/boolean.rs` (16 tests). Current total of the whole kernel suite: 210 tests (155 of blocks 1 to 10,
20 of block 11, 22 of block 12, 13 of block 13).

## The snap rule
One pool of points for both bodies. SNAP = 1e-7: two points nearer than that are one vertex
(first one wins, its coordinates stay). BAND = 4e-7: a distance between SNAP and BAND is neither
"on" nor "apart" and is refused as `Touching`. The same two numbers decide point/point (pool),
point/plane (a vertex near the plane of a face of the other body), point/segment (pool vertex
on a segment, endpoint of a segment on another one), the ends of section pieces on a line, the
middle of a section piece against a face (in / on / out). Planes with sin(angle) < 1e-6 that
overlap in their boxes are refused; sin < 1e-9 counts as parallel (then: coplanar within SNAP,
apart beyond BAND, refused between). Nothing grows; every new point (section end, crossing of
two segments in a face) is computed once, snapped into the pool, and from then on all decisions
use vertex identity (segment ends are ids). A section end on an edge is computed from the edge's
two ends in the order of their ids, so both faces next to the edge get the same bits.

## Pipeline (order of research-boolean-occ.md, low to high dimension)
1. Load: vertices of A, then of B into the pool (vertex/vertex merge); per face a unit normal,
   plane offset, loops of pool ids, box, 2D frame (e1 x e2 = n).
2. Per pair of faces with overlapping boxes (`relation`): Apart / Coplanar(same direction?) /
   Cross. Cross: the line of the two planes; candidates are the vertices of both faces that lie
   on the other plane and the points where an edge pierces it (vertex/face, edge/face); sorted
   along the line, merged within SNAP; each stretch between two candidates is kept when its middle
   is in or on BOTH faces (holes respected). Coplanar: every edge of one face is clipped to the
   other face in the same way, and the pair is noted for classification (same-domain).
   Kept stretches become segments (pool id pairs) in the notebook of both faces; a face's notebook
   also holds its own edges. Equal segments are one.
3. Crossing points: in each face, two segments that cross properly (neither end within SNAP of the
   other segment) give a new pool point (edge/edge). Done for all faces before anything is split.
4. Splitting: every segment is cut at every pool vertex within SNAP of it (any face, any body):
   edges next to a contact are split the same way on both faces.
5. Loop tracing (`arrange`): graph of the split segments in the plane of the face; dangling
   edges are dropped (they cut nothing); around each vertex the neighbours are sorted counter-
   clockwise with half-plane + cross product (no angles); two neighbours at an angle < 1e-9 are
   refused. A loop is walked with the face on the left: arriving at v from u, take the first edge
   clockwise from v->u. Counter-clockwise cycles are outer boundaries, clockwise ones are the
   outer boundary of a connected component and become holes of the smallest counter-clockwise
   cycle of another component that contains them. A cycle that repeats a vertex or walks an edge
   both ways (pinch, bridge) is refused. Each piece gets an inner sample point (clearance >= 2 BAND
   from all its sides, else refused as a sliver); pieces whose sample is outside the original face
   are dropped.
6. Classification of every piece against the other body: if the sample is inside a coplanar face of
   the other body: ON, same or opposite outward normal. Else a ray from the sample is shot
   (12 fixed oblique directions in turn) at all faces of the other body; the parity of hits
   decides IN / OUT. A hit within 1e-6 of a loop, a ray nearly parallel to a face, a sample on a
   face plane: the next direction is taken; all 12 doubtful: `Touching`.
7. Selection: Cut: A pieces OUT or ON-opposite, B pieces IN reversed. Common: A pieces IN or
   ON-same, B pieces IN. Fuse: A pieces OUT or ON-same, B pieces OUT. (B pieces that are ON are
   always dropped: A's copy decides.)
8. Assembly: every directed edge of the chosen pieces must occur once and its reverse once, else
   `Touching` (the bodies touch along an edge or at a point: non-manifold). Pieces of one plane
   that share edges are merged (shared edges cancel, loops are re-traced, holes assigned);
   vertices with two edges on one line are dropped. Shells are found through shared edges; shell
   volumes by the divergence theorem: more than one shell with positive volume: `Pieces`; negative
   shells are hollows; nothing left: `Empty`. Last guards: `check()` of the result, and the result
   volume must lie where the operation allows it (cut <= a, common <= min, fuse >= max and
   <= sum); otherwise `Touching`, never a wrong body.
No history table of "modified from / generated by" is kept (not asked in this block).

## Changes to existing files
- `src/lib.rs`: six `mod` lines and `pub use boolean::{combine, Combine};`.
- `src/refusal.rs`: variants `Empty`, `Pieces`, `Touching`.
- `src/measure.rs` (`Body::check`): the Euler bound `chi > 2` became `chi > 2 * shell_count()`,
  else a body with a hollow (two shells, chi 4) could not pass. Single-shell bodies unchanged.
- `src/step.rs` (`Body::step`): a body with more than one shell and only flat faces is written as
  `BREP_WITH_VOIDS` (largest shell first, the others as `ORIENTED_CLOSED_SHELL(.F.)`); all other
  bodies are written as before. The judge accepts it (valid True, volume 7000).

## Judge (python3 tools/check_step.py), files in /tmp/b9
t01_common 1 6 True 125 / t01_cut 1 9 True 875 / t01_fuse 1 12 True 1875 / t03_fuse 1 11 True 7000
(11 faces) / t04_step 1 9 True 5700 (corner step: 6000 - 10*10*3) / t05b 1 10 True 4750 /
t06_hollow 1 12 True 7000. Black-box comparison against OpenCascade's own cut/common/fuse
(`/tmp/b9/occ_ops.py`, `/tmp/b9/cmp_rb.py`): 600 operations on 200 random turned box pairs and 1200
operations on 400 integer-grid pairs (many coplanar faces, shared edges): every result of ours has
OpenCascade's volume (relative <= 3e-10, its own numeric integration), one solid; every
Pieces/Empty has OpenCascade's several/zero solids; the 22 Touching answers (grid) are all a
single non-manifold edge in the fuse.

## What is refused / what I doubt
- Touching: bands (see above); a result in which two parts meet along an edge or in a point (OCC
  returns such a thing as 1 or 2 "solids"; we do not build non-manifold bodies); loops that pinch
  (a hole touching the outline at a vertex); slivers thinner than about 1e-6; planes at < 1e-6 sin.
- Pieces / Empty as the task says. Unsupported: any non-flat operand.
- Not done: no history (which input face a result face came from); `caps` of the result are empty
  (`through_hole` gives NoSuchFace; `boss`, `pocket`, `drill`, `face_at` work, tested).
- A hollow is not tested for lying inside the one outer shell: with one outer shell it always
  does when it comes from a cut; it is an assumption.
- A body that is an operand and has two outer shells (not producible by combine) is not tested.
- `placed` on bodies with helix edges or screw faces works only for a turn about Z and a lift
  along Z (the model ties them to the Z axis through the origin): else Unsupported; not tested
  with a screw body. Arc edges of outline bodies are moved but their plan-view helpers assume a
  Z axis: a turned arc body is geometrically right but older features that read arcs from above
  will not understand it.
- Cost: every pair of faces and every segment against every pool vertex: quadratic. Fine for parts
  with tens of faces (about 1.5 ms for a box pair), not made for thousands of faces.
- The ray classification and the `Touching` bands are conservative: some valid positions within a
  few 1e-7 of contact are refused.

# Block 11: mirror, and combine of bodies with cylinders and cones

Clean room as before: written from the task text and textbook geometry; no kernel source opened.

## Part 1: `Body::mirrored(origin, normal) -> Result<Body, Refusal>` (`src/mirror.rs`, `tests/mirror.rs`)
Reflects every point and direction; arcs, circles, hyperbolas negate their axes (the hand
flips), ellipses keep major/minor mapped, helix angle or rise changes sign; every loop is
reversed so that the normals point out again; cylinder rim loops are put in the order the old
measure code expects; `caps` swap for horizontal mirrors. Ends with `check` and a volume and area
equality guard (else `Unsupported`). Helix / screw bodies only in a horizontal plane or a vertical
plane through the Z axis (the model ties screws to Z). Arcs whose mirrored axis is not +-Z are
refused (`Unsupported`). Tests: 17 kinds of body in two planes each, judge valid, twice mirrored
= same volume, area, face count and mesh points (1e-9); the L prism mirrored in its long face and
fused with itself is a T or a U (`l_profile_mirrored_and_fused`).

## Part 2: what `combine` now takes
`combine` routes to the round pipeline (`src/round*.rs`) when either operand has a non-plane
face or a non-Line edge (`round::needs_round`). Flat-only pairs still go the old way untouched.
Supported positions (everything else: `Unsupported`):
- flat face against a cylinder or cone square to the axis: circle;
- flat face against a cylinder with parallel axis: two lines (`Touching` when tangent);
- flat face against a cylinder at any other angle: ellipse (cos of the angle >= 1e-3);
- coaxial cylinder / cone pairs (cylinder-cylinder, cylinder-cone, cone-cone): circles and
  coinciding faces (same surface);
- cylinder against cylinder with parallel axes: lines (`Touching` when tangent, `Same` when the
  axes and radii agree, `Apart` when they do not reach each other);
- the curved faces of an operand may already be `through_hole`, `drill`, `bore` walls, arcs of
  `Bent` outlines (upright arcs), revolve and `tapered` circles, results of earlier `combine`.
Refused with `Unsupported`: cylinders whose axes cross (different directions), a plane that cuts
a cone at a slant, a cone not on the axis of the other round face, cone against cone not coaxial,
any screw face or helix edge, an operand edge not exactly on its face's surface.

## How round faces are split and classified (`round_geo`, `round_pair`, `round_arr`, `round`)
- Curves are interned (`Curve::Line{p,d}` or `Curve::Conic{c,ex,ey}`) with a flip flag; a segment
  `Seg{curve,a,b}` is a piece between pool vertices (a == b: the whole closed conic). One vertex
  pool for both bodies (SNAP 1e-7, BAND 4e-7: a pair of points in the band is `Touching`).
- Every face has a chart: a plane (u, v); a cylinder or cone (eps * r * phi, height along the
  axis) with the period 2 pi r. Loops are unwrapped polylines (sag 1e-5). `winding` counts the
  upward ray over all period translates (inside is 1); `locate` gives On / In / Out, and
  `Touching` in the zone between SNAP and AMB (5e-5) of a boundary.
- Face pairs (`relation`): plane/plane line; plane/cylinder circle, two lines or ellipse;
  plane/cone only square (circle); cylinder/cylinder parallel (lines) or coaxial (circles,
  `Same`); cone cases coaxial only. A plane clearly on one side of a curved face is `Apart`.
- Section: the carrier curve is cut where edges of one face pierce the other face's surface
  (numeric roots by sampling plus bisection; near-tangent gives `Touching`); stretches whose
  middle lies in or on both faces become segments of both faces (`finish`).
- Per face: all segments are split at every pool vertex, dangling segments are dropped, the
  half edges are ordered round each vertex by chart tangent, cycles are traced with the face on
  the left (`arrange`). Cycles are contractible ccw (regions), cw (holes) or wrap the cylinder
  (floor / ceiling, `nu` = +-1; two of them make a band); holes go to the smallest region that
  holds them. A sample point of every piece (vertical scanlines, clearance 2e-4) is classified
  In / Out / OnSame / OnOpp against the other body by ray casting (12 fixed directions) plus the
  coincident faces. Selection as in the flat code (cut flips the faces of b).
- Then: pairing check, faces of one surface sharing a segment are merged (`merge_same`, shared
  directed segments cancel), arcs on one curve are joined (`merge_through`), a closed ellipse
  not on its canonical start is cut into two arcs, `build_body`, `check`, shells (outer positive,
  hollows negative; more than one outer shell: `Pieces`), the volume guard, a verification by 400
  Halton sample points (inside the result must equal op(inside a, inside b), else `Touching`),
  and a closed-mesh test of the result at two tolerances (else `Unsupported`).

## How coinciding round faces are found
Two cylinders (or cones) are the same surface (`Rel::Same(flip)`) when axis (parallel, anti-
parallel), a point on it, the radius (cone: apex and half angle) agree within 1e-7. Their
boundary segments are clipped by an implicit carrier function (`clip_same`): a stretch of a
boundary edge of one face counts where the midpoint is in or on the other. Coincident planes use
the same clip. In or out of the same-surface pair: same normal direction `OnSame`, opposite
`OnOpp`, as in the flat code.

## Measure and mesh (existing files extended)
- Face area of a general cylinder face = -eps r sum of the loop integrals of h dphi (a single
  valued 1-form), the volume contribution (o . vector area + eps r area) / 3 (`measure.rs`,
  `round_measure::cyl_general`); exact up to the integrals along each edge (closed forms for
  circle, arc, line, ellipse arc), not sampled. Cones use the existing vector-area formulas.
- Mesh of a general cylinder face (`mesh_cyl_general`): the face is unwrapped to its chart;
  a wrapping band is cut open by one bridge (or two bridges when it has holes), the polygon
  is triangulated by the old sweep triangulator (tried turned and sheared until the count of
  triangles and the covered area are exactly right and no chord is used twice), triangles of
  three collinear chart points follow the loop direction, the orientation is decided once per
  piece by the radial normal.
- The older special forms (plain wall between two circles, `drilled_wall`, upright
  `cylinder_part`, tray `mitred_part`) are used only where they are right; the check for the
  upright part is stricter (axis exactly through x = y = 0), and a `mitred_part` needs a seam
  line (a patch between two ellipse arcs only is a lens, not a tray wall).

## Note on the two triangulations
`src/triangulate.rs` has two functions. `triangulate` takes the points that lie in one line between their neighbours out, triangulates
the rest and puts the points back: right for FLAT faces (added with block 12). `triangulate_core` keeps every point as a corner: it is
the one used for the chart of a ROUND face in `round_measure.rs` (`robust_triangulate`), because points that lie in one line of the
chart lie on a curve in space. Using the first for a round chart gave a closed mesh with a wrong volume when blocks 11 and 12 were
merged. Also: since block 11 `combine` of a folded body (block 12) with itself answers `Touching` (before: `Unsupported`).

## Changes to existing files
- `src/lib.rs`: `mod round; mod round_arr; mod round_geo; mod round_measure; mod round_pair;`.
- `src/boolean.rs`: first line of `combine`: round operands go to `round::combine_round`.
- `src/refusal.rs`: `pub(crate) fn trace` (prints where a refusal was made when the environment
  variable `CADASTER_TRACE` is set; no effect otherwise).
- `src/measure.rs`: `face_volume` is `pub(crate)`; Arc edges use `arc_sweep`; two new cylinder arms
  in `face_volume` / `face_area` (general cylinder face, after the old special forms);
  `cylinder_part` returns None unless the face is the upright form.
- `src/mesh.rs`: arc sampling uses `arc_sweep`; the drilled-wall arm also takes plain cylinders
  whose rims start at different angles; the new arm for general cylinder faces.
- `src/tray_edge.rs`: `mitred_part` needs at least one straight edge.
- `tests/boolean.rs`: `t09_not_flat` asserted that a cylinder against a box is `Unsupported`; that
  is now supported, so the test uses two crossing cylinders instead (the old expectation could not
  stay with the new feature).

## Judge (python3 tools/check_step.py), files /tmp/b11/*.step; every line `solids 1 ... valid True`
Test, faces, judge volume (expected by formula or by `through_hole` / `drill`):
t1_through 7 faces 23214.601836603 (23214.6018); t1_blind 8 / 23528.761101962 (24000 - 25 pi 6 =
23528.7611); t1_fuse 8 / 28021.238596595 (24000 + 4021.2386, the cylinder r 8 h 20 standing on the plate);
t1_common
3 / 2010.619298297 (2010.6193); t2_tunnel 7 / 41214.159868246; t2_tunnel_open 8 / 41484.253205007;
t2_groove 8 / 44607.079934123; t2_groove_common 4 / 3392.920065877 (half cylinder); t3_tilted 7 /
23465.670592130 (= the `drill` plate volume); t4_tube 4 / 6031.857894892; t4_flanged 6 /
7995.353303386; t4_flanged_closed 7 / 8560.839981032; t4_common 3 / 3392.920065877; t4_turned
6 / 8494.268136706 (shaft cut by a coaxial cone, formula); t4_vgroove 6 / 9119.415154840
(rod minus Pappus ring); t5_fuse 4 / 3731.119074049; t5_common 4 / 290.119522546; t5_cut 4 /
1720.499775752; t5_cut_shifted 5 / 1836.547584770; t6_slot 12 / 19914.042200834; t7_fuse 13 /
25326.259433633; t7_fuse_sunk 13 / 24126.259433034; t7_slot 11 / 22520.789913415; t10_cavity 9 /
47214.601836603; t10_cavity_lying 9 / 46492.035526277. Kernel volume against the judge: relative
< 1e-9 everywhere except the plates with a tilted `drill` hole (t7_*: 3.5e-7, the judge integrates
the ellipse faces numerically). The STEP of a body with a closed cavity (t10) is written as
before (`BREP_WITH_VOIDS`); the judge accepts it.

## Tests (tests/boolean_round.rs, 13 tests; tests/mirror.rs, 7 tests: 20 of block 11)
- t1..t7 as in the task, t4 in two tests, t10 (cavity, `face_at` on a round result).
- t8: 300 pairs (half on a grid of 2, half at random places) of boxes, upright cylinders,
  cylinders lying along x or y, coaxial pairs, three operations each (900). 496 results Ok (128
  pairs with all three Ok): cut + common = a and fuse = a + b - common hold to 1e-8; every Ok
  result passes `check`, a closed mesh; all 496 volumes compared with OpenCascade's own boolean
  of the two STEP files (`/tmp/b11/occ_batch.py`, a batch version of `occ_ops.py`): worst relative
  difference 2.7e-10, always one solid. Refused 404 of 900 (44.9 percent): Empty 75, Pieces 83,
  Touching 69, Unsupported 177. All 158 Empty / Pieces answers are confirmed by OpenCascade (no
  material / several solids). Touching: all 69 on the grid (a plane tangent to a cylinder or two
  cylinders tangent, coinciding flat positions at a band): none at random places. Unsupported: the
  test asserts that it only happens for two cylinders of different axes (crossing): 177 of them.
- t9: three unsupported positions (crossing cylinders, a plane through a cone at a slant, a helix
  body, a cone off the axis of a cylinder) give `Unsupported`; 2000 random pairs from a zoo of 14
  kinds (boxes, tilted boxes and cylinders, lying cylinders, tapered circle and rectangle,
  revolved, helix, twisted, plates with holes, tubes): no panic, 503 Ok (each with `check`, a
  volume between the bounds of the operation, and a closed mesh), refused Empty 201, Pieces 220,
  Unsupported 1076 (most of them are a screw or a slanted face).
- mirror: `round_combine_results_mirror` mirrors five results of the round combine (tunnel,
  tilted hole, V groove, notched cylinder, lens) in the five planes of the other tests and judges
  them.

## What is refused / what I doubt (block 11)
- Unsupported: see the list of positions above. A result whose mesh is not a closed surface at
  tolerances 0.05 and 0.004 is refused as Unsupported (5 of 508 Ok pairs in the 2000-pair run; the
  triangulation of a band with a hole next to a thin gap is not solved in every case).
- Touching: a plane tangent to a cylinder, two tangent cylinders, curves that meet at less than
  the band 4e-7, a region too thin for a sample point (clearance 2e-4), the 400-point verification
  of the result not agreeing with the operation.
- Pieces / Empty as in the flat code (confirmed against OpenCascade for the 158 cases of t8).
- The exact volume of an elliptic face and of a general cylinder face is closed form; the mesh,
  the volume guard and the 400-point verification are numeric checks, not proofs. A spot below
  1e-3 in size (a lens thinner than the polyline sag) can be answered wrongly by the verification
  only if it is hit by none of the 400 points: the closed-form checks (`check`, shell volumes,
  volume bounds) would still see most of them, but I have no proof.
- A plane that cuts a cone at a slant gives an ellipse, parabola or hyperbola in general; not done.
- Cost: the arrangement is quadratic in the number of segments; fine for tens of faces.
