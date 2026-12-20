# cadaster-kernel, block 8: printable fasteners as triangle meshes (real thread)

Clean room, as the earlier blocks: work from this text and from the crate itself (your
working copy is /home/claude/work/kernel-b8). Do NOT open /home/claude/ref, /home/claude/exp,
~/.cargo/registry, the other crates of this project, or any other CAD or mesh library
source, and do not search the web for source code. Textbook geometry and the public
definition of the ISO metric thread profile are fine.

Another writer changes the B-rep files of the crate at the same time. So: put ALL your code
into the NEW file src/fastener.rs and your tests into the NEW file tests/fastener.rs; in
src/lib.rs add only `mod fastener;` and one `pub use fastener::{...};` line; write your
passport text into the NEW file PASSPORT-fastener.md. Change no other file. No
dependencies, `#![forbid(unsafe_code)]`, all 102 existing tests stay green, never panic.

## Why
Bolts and nuts are shown as smooth primitives in a large assembly. For 3D printing (STL)
they must carry their real thread. An exact B-rep of a thread is a later block; a
watertight triangle mesh is enough for printing and is what this block makes. People also
print threads that are not standard: a flank angle of 90 degrees instead of 60 prints
without supports. So the thread form is a parameter.

## Types and functions (you may add fields with sensible defaults if you need them)
```rust
/// a thread around the Z axis
pub struct ThreadForm {
    pub major: f64,        // nominal diameter (20 for M20), before clearance
    pub pitch: f64,
    pub angle_deg: f64,    // the angle between the two flanks: 60 metric, 90 for printing
    pub crest_flat: f64,   // width of the flat on the crest of the outside thread, mm
    pub root_flat: f64,    // width of the flat in its root, mm
    pub left_hand: bool,
}
pub enum Head {
    None,
    Hex { across: f64, height: f64, chamfer_deg: f64 },        // 30 is usual; 0 = no chamfer
    Countersunk { diameter: f64, angle_deg: f64, socket: Option<[f64; 2]> },  // head cone, 90 usual; socket: hexagon across flats, depth
    Cylinder { diameter: f64, height: f64, socket: Option<[f64; 2]> },
}
pub struct ScrewSpec {
    pub thread: ThreadForm,
    pub length: f64,       // of the shank, from under the head (countersunk: from the top of the head)
    pub threaded: f64,     // threaded length counted from the tip; the rest is a smooth shank of the major diameter
    pub tip_chamfer: f64,  // the tip is chamfered at 45 degrees down to the root diameter when > 0 (give 1.0)
    pub head: Head,
    pub clearance: f64,    // the whole thread surface is moved inward by this much (a printed bolt must be a little thin)
}
pub struct NutSpec {
    pub thread: ThreadForm,
    pub across: f64,       // hexagon across flats
    pub height: f64,
    pub chamfer_deg: f64,  // 30 usual, both sides; 0 = none
    pub clearance: f64,    // the inside thread surface is moved outward by this much
}
/// chord: the largest distance between the mesh and the true surface, mm (0.01 is fine)
pub fn screw_mesh(spec: &ScrewSpec, chord: f64) -> Result<Mesh, Refusal>;
pub fn nut_mesh(spec: &NutSpec, chord: f64) -> Result<Mesh, Refusal>;
```
Place: the axis is Z. A screw has its origin under the head (countersunk: on the top face
of the head) and the shank runs along +Z, the head along -Z (countersunk: the cone goes
into +Z, the top face is z = 0). A nut lies on z = 0 and reaches to z = height.

### The thread form
Seen in a plane through the axis the outside thread is a row of teeth: flat crest of width
`crest_flat` on the major diameter, two straight flanks with `angle_deg` between them, flat
root of width `root_flat`; one tooth per `pitch`. So the depth is
h = (pitch - crest_flat - root_flat) / (2 tan(angle/2)) and the root diameter is
major - 2 h. The tooth runs as a right-hand screw (climbs +Z when turning counter-clockwise
seen from +Z) unless `left_hand`. Refuse (NotPositive) when the flats are wider than the
pitch, h <= 0 or the root diameter <= 0. The inside thread of the nut is the same surface
(moved outward by the clearance), the material outside it. Standard metric: angle 60,
crest_flat = pitch/8, root_flat = pitch/4.
Where the thread ends on the shank (threaded < length) it runs out over about one turn
into the smooth shank (the root rises to the major diameter); at the tip the 45 degree
chamfer cuts it; at the faces of the nut a 30 or 45 degree countersink of the hole (to the
major diameter) is fine. The exact shape of these run-outs is yours; the mesh must stay
watertight and free of slivers thinner than the chord.

### The mesh
Use the existing `Mesh` type (points, triangles, face_of: give one number per kind of
surface: 0 thread, 1 shank, 2 head/hexagon sides, 3 flat ends, 4 socket, 5 chamfers;
edges: the sharp outlines worth drawing: hexagon edges, end circles; they may be empty for
the thread). Requirements, all tested:
- watertight and oriented: every edge of every triangle is shared by exactly two triangles
  in opposite directions, normals outward; no triangle of zero area; no point used twice
  for the same place (points within 1e-9 are one point).
- the volume of the mesh (sum of signed tetrahedra) is positive and converges: halving the
  chord changes it by less than 0.2 %.
- size: at chord 0.01 an M8x30 screw stays below 400 000 triangles; say the numbers.
A hint, not a rule: seen from the axis, a screw is a height field r(angle, z), and the
thread depends only on z/pitch - angle/2pi; head, hexagon, cone and tip chamfer are min or
max of such fields; flat faces square to the axis are rows with the same z and two radii.
A socket and the bore of a nut make an inner field.

### Tests to add (tests/fastener.rs)
1. a threaded rod: Head::None, M10 x 1.5, length 20, threaded 20, tip_chamfer 0, standard
   flats, clearance 0: watertight; volume within 0.5 % of 20 x pi x mean(r^2) where
   mean(r^2) is the mean over one pitch of the squared radius of the tooth profile
   (compute it in the test by integrating the profile). The same for angle 90.
2. the bounding box: radius <= major/2 + 1e-9 everywhere on the thread, >= root radius - 1e-9.
3. clearance 0.2 makes the thread radius 0.2 smaller everywhere (compare the bounding
   radius and the volume against test 1 with major and root reduced by 0.4).
4. a hex screw M8 x 30, threaded 22, Hex { across 13, height 5.3, chamfer 30 }: watertight;
   volume between the volume of core cylinder + head prism minus chamfers (lower bound you
   compute) and major cylinder + head prism (upper bound); z range -5.3 .. 30.
5. countersunk M6 x 20 with a socket, cylinder head M6 x 16 with a socket: watertight,
   z ranges right, the socket is really empty (a point on the axis just below the top is
   outside: ray parity).
6. nut M8: across 13, height 6.8, chamfer 30: watertight; the hole is open (a point on the
   axis is outside); volume within 2 % of hexagon prism minus a cylinder of the pitch
   diameter (major - 0.6495 pitch for 60 degrees); with clearance 0.2 the smallest radius of
   the hole grows by 0.2.
7. the screw of test 4 and the nut of test 6 do not run into each other when the nut is
   screwed on at any of 16 angles and heights along the thread (sample points of the nut
   thread surface against the screw: inside test by ray parity) with clearance 0.1 each;
   with clearance -0.2 they do. (This checks hand, pitch and phase.)
8. left hand mirrors the thread (volume equal, a point test differs).
9. refusals: pitch 0, flats wider than the pitch, threaded > length, chord <= 0, NaN.
10. 200 random specs in sensible ranges: never a panic, every Ok watertight.
Write binary STL files of tests 4, 5 and 6 to /tmp/b8/*.stl (a small private writer in the
test file is fine) and report triangle counts and volumes.

## Hand in
src/fastener.rs, tests/fastener.rs, the two lines in src/lib.rs, PASSPORT-fastener.md
(what the run-outs look like, how the mesh is built, how watertightness is guaranteed, the
triangle counts, what you doubt). Report honestly what does not work.
