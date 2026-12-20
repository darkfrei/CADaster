# PASSPORT: fastener meshes (block 8)

Files: `src/fastener.rs`, `tests/fastener.rs`, this file, two lines in `src/lib.rs`
(`mod fastener;` and `pub use fastener::{screw_mesh, nut_mesh, Head, NutSpec, ScrewSpec, ThreadForm};`).
Extra: `ThreadForm::metric(major, pitch)` (60 degrees, flats pitch/8 and pitch/4, right hand).
No fields were added to the specified types.

## Shape
- Screw: shank z = 0 .. length (tip at +length). Hex and cylinder head below z = 0 (free end at
  z = -height). Countersunk: top face z = 0, cone towards +z. Nut: z = 0 .. height.
- Thread: crest flat on the major radius, root flat, two straight flanks. One tooth per pitch.
  Right hand: radius depends on s = z - pitch*theta/2pi (left hand: +). Phase: a crest flat is
  centred on s = 0, for screw and nut alike, so a nut is screwed on by moving it by
  pitch*phi/2pi when it is turned by phi.
- Clearance: screw crest radius = major/2 - clearance (the smooth shank too); nut hole crest
  radius = major/2 + clearance. Depth h is not changed.
- Run-out (screw, only when threaded < length): the root rises linearly from the root radius to
  the crest radius over one pitch of height, starting at z = length - threaded; the thread
  teeth stand out of this ramp. Below it the shank is smooth (face 1). When threaded == length
  there is no run-out.
- Tip: 45 degree cone, end face radius = crest - max(tip_chamfer, h), so 1.0 gives the root
  circle for M8 (h = 0.68) or a little below it. The value is the radial size; axial length is the
  same.
- Countersunk run-out: the thread emerges from the head cone at 45 degrees (cone line continued).
- Hex head/nut chamfer: cone of angle chamfer_deg to the end face, starting on the circle of
  diameter = across flats (touching the flats). Head: free end only. Nut: both ends. The hole of
  the nut gets a countersink of the same angle from the major diameter at the face.
- Sockets: hexagon (corners on the angle 0), flat bottom.
- Face numbers: 0 thread and run-out, 1 smooth shank, 2 head / hexagon / cone of the countersunk
  head, 3 flat ends and rings, 4 socket, 5 chamfers (tip, hexagon, countersink). Near a corner of
  two faces a triangle takes the number of the face of one of its sides.
- `edges`: end circles (closed polylines, first index repeated), ring under the head, 6 corner
  lines of the hexagon (head: the column through a corner; nut: also the four rings).

## Construction
n columns (n multiple of 12, so hexagon corners and flat middles are columns). n comes from the
chord: circle error of the largest radius <= chord/4, plus enough columns that the helical shift
pitch/n between two columns is below a quarter of the narrowest tooth part (cap 1200), minimum 24.
In each column the outside profile r(z) is a polyline exact for that plane: the thread has
corners where the flats and flanks meet; the profile is a min/max of components (thread, run-out
ramp, head cone, tip cone; hexagon, chamfer cones, countersink) that are linear between kinks, and
their crossings are computed. Collinear points inside one face are dropped. Neighbouring columns
are joined by a merge of the two height lists (strip), end rings and fans close the ends.
Because the thread depends only on s = z - pitch*theta/2pi, a tooth corner is a vertex in every
column and the merge pairs a corner with the same corner of the next column; the mesh is exact on
the flanks and flats, error is only the circle chord.

## Watertightness
By construction: every vertex is created once and shared by index between strips, rings and fans;
a strip uses the column edges in opposite direction to its neighbour strip; the first and last
cross edge of a strip are the ring edges used by the end rings/fans in opposite direction. After
building, `verify` checks (in release too): every directed edge once and its reverse once, no
empty triangle, no repeated index in a triangle, volume > 0; otherwise `Err(BrokenModel)`
(never seen in the tests). tests/fastener.rs checks the same independently plus points
within 1e-9, unused points, face_of length.

## Refusals
NotFinite: NaN or infinity in any number (also chord). NotPositive: chord <= 0, pitch/major <= 0,
angle outside (0,180), negative flats, flats >= pitch, root diameter <= 0 (also after
clearance), threaded > length or < 0, length/height <= 0, chamfer outside [0, 89),
tip chamfer too big. TooCloseToEdge: head not wider than the shank + 0.05, socket not inside the
head or deeper than the head, nut hexagon not wider than the hole + 0.1, countersunk cone longer
than the shank. Unsupported: chord so small that n > 3000 or more than about 6 million
triangles are estimated.

## Numbers (chord 0.01)
hex screw M8x30 (threaded 22, tip 1.0, clearance 0): 20048 triangles, volume 2084.17 mm3;
countersunk M6x20 with socket: 16504, 549.53; cylinder head M6x16: 11614, 792.25; nut M8: 7436,
706.57. At chord 0.005 the volume of the hex screw changes by less than 0.2 % (tested).

## What I doubt
- A few hundred triangles (224 of 20048 in the hex screw) have a shortest altitude below the
  chord, down to about 2e-3 mm; they come from heights of neighbouring columns that nearly
  coincide (ring z = 0, start of the run-out, chamfer touching the flat). They are valid and
  not empty (area test), but they are thin.
- Chamfer circle touches the flats (standard), so the chamfer is a point at the middle of each flat.
- The nut volume is 1.7 % below "prism minus pitch cylinder" (limit 2 %), because of the chamfers.
- The thread run-out and the tip are my own shapes, not a standard.
- Heights of columns are merged within 1e-7 mm; shape changes by less than that.
- No self-intersection test between the thread flanks and the head or countersink; the guards
  are the margins above. A very coarse chord (larger than the tooth) is not guarded except by the column count.
- Mesh triangle count grows with length/pitch * n; 6 million estimated triangles is the cap.
- Negative clearance is accepted (tight fit tests use it).

## Version 2 (structured thread grid, run-out rule) - this section replaces older statements
- Grid: the profile of a column now has the corners of the tooth AND rows that divide crest flat,
  both flanks and root flat across the tooth (rows = round(length / step), step = along the helix
  between two columns), so cells are about square. Strips are merged along s = z - sigma*p*theta/2pi:
  the same tooth line meets exactly in two columns; the diagonal of a quad is chosen by the side of
  the crest (mirrored on the other flank, and about the root).
- Number of columns: chord (circle error <= chord/4) or step <= 2 x the narrowest part of the tooth
  (crest flat, root flat, flank length), whichever is larger.
- Run-out: effective threaded = min(threaded, length - pitch - z_head) (z_head = 0, countersunk: the
  end of the cone); so threaded == length means length - pitch. The first pitch of the thread is a
  straight ramp (cone) for the root, from the crest radius to the root radius; crest stays. The
  rows continue through it (on the ramp they lie on the cone). The smooth shank above is pruned to
  long quads. Tip cone and nut countersink cut the grid at their intersection line; grid vertices
  inside the cone are dropped.
- Slivers: vertices of one column closer than min(1.5 chord, tooth/4) in (z, r) to a more important
  one (ends > grid > crossings) are dropped. Test: min altitude >= chord/2 for four models at chord
  0.01 and 0.03. Cost: near ends and cone crossings the surface may move by up to that distance.
- Changed expectations: threaded rod volume now includes the run-out (numeric integral in the test).
- Sizes at chord 0.01: hex M8x30 52178 triangles, countersunk 42670, cap 29116, nut M8 16762.
- Doubts: thread triangles touching ends/ramp/tip can still be thin (altitude/longest 0.004-0.1,
  see report); the aspect of cells on the crest is a little longer than on the root (one step for all).
