# cadaster-kernel passport, block 9: combine (cut, common, fuse) of flat bodies

Takes: `combine(a, b, Combine::{Cut, Common, Fuse})` for two bodies in the same coordinates
whose faces are all planes with straight (Line) edges; `Body::placed(origin, x, y, z)`.
Gives: one ordinary `Body` (planes, Line edges, `caps` empty). It may have hollows (more than
one shell). Refuses (typed, nothing is built): `Empty`, `Pieces`, `Touching` (new), `Unsupported`
(any face that is not a plane, any edge that is not a Line, an operand with two vertices closer
than the band, a face that is not flat to 2e-7 or whose loops run the wrong way), `NotFinite`,
`BrokenModel` (an operand fails `check`). Clean room: written from the task text and
research-boolean-occ.md; no kernel or mesh-boolean source was opened.

## Files
`boolean.rs` (API, load, classification, selection), `boolean_pool.rs` (vertex pool, flat face
record, point-in-face), `boolean_clip.rs` (contact of two faces: section line, coplanar edges),
`boolean_arr.rs` (crossing points, splitting, loop tracing per face), `boolean_asm.rs`
(pairing test, merging of coplanar neighbours, straight-through vertices, shells, Body),
`boolean_place.rs` (`placed`). Tests: `tests/boolean.rs` (16 tests).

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
