# cadaster-kernel, block 1: prism bodies and through holes

Clean room. You write this crate from this text alone. Do NOT open any file under
/home/claude/ref, /home/claude/exp, ~/.cargo/registry, or any other CAD kernel source, and do
not search the web for kernel source code. You may run OpenCascade as a black box through
`python3 /home/claude/cadaster/tools/check_step.py file.step` (it prints solids, faces, valid,
volume, area) to judge your own STEP output.

Crate: /home/claude/cadaster/crates/kernel, name `cadaster-kernel`, edition 2021, no
dependencies, `#![forbid(unsafe_code)]`. Units are mm. Z is up.

## Why
A sheet-metal CAD spends its life on plates with hundreds of holes. The reference kernels
are slow exactly there: adding ONE hole to a plate that already has 400 takes 190 ms in
OpenCascade and 5.7 s in another kernel, because they look at every face again. Our rule:
an operation touches only the faces it changes; untouched faces are never visited.

## Data model (public, read only from outside)
A real boundary model, not a special "plate" struct, because later blocks add operations:
- `Body { vertices, edges, faces }` as flat arrays; ids are indices (`u32` newtypes).
- vertex: a point `[f64; 3]`.
- edge: `Line { from, to }` or `Circle { center, axis, radius }` (a full circle, closed, with
  one seam vertex) with its vertices. Arcs come in a later block; leave room in the enum.
- face: a surface (`Plane { origin, normal }` or `Cylinder { origin, axis, radius }`), one
  outer loop and any number of inner loops; a loop is a list of (edge, reversed) in order.
  The material is on the side opposite the normal (the normal points out of the body); a
  cylinder face of a hole has `outward: false` or an equivalent flag: say which you chose.
- ids of existing faces, edges and vertices never change when an operation adds things.

## Functions (the hard API; add, never change)
```rust
pub enum Outline { Path(Vec<[f64; 2]>), Circle { center: [f64; 2], radius: f64 } }
pub fn prism(outer: &Outline, holes: &[Outline], height: f64) -> Result<Body, Refusal>;
impl Body {
    /// a round hole along Z through the whole body at (x, y). allowed when the circle lies
    /// strictly inside one top and one bottom planar face (same outline above and below) and
    /// keeps a gap > 1e-7 from every loop of those two faces. touches only those two faces.
    pub fn through_hole(&mut self, center: [f64; 2], radius: f64) -> Result<FaceId, Refusal>;
    pub fn volume(&self) -> f64;      // exact for planes and cylinders, no meshing
    pub fn area(&self) -> f64;
    pub fn check(&self) -> Result<(), Refusal>;   // every edge used exactly twice, loops closed
    pub fn mesh(&self, chord: f64) -> Mesh;       // watertight, shared points on shared edges
    pub fn step(&self, name: &str) -> String;     // ISO 10303-21, see below
}
pub struct Mesh { pub points: Vec<[f64; 3]>, pub triangles: Vec<[u32; 3]>, pub face_of: Vec<u32>, pub edges: Vec<Vec<u32>> }
```
`prism`: the outline on the plane z = 0, pulled to z = height. Either winding of a path is
accepted. Result of a path with n corners and no holes: n + 2 faces. Each Path hole with k
corners adds k faces, each Circle hole adds 1 face. A Circle outer gives 3 faces.
`Mesh.edges`: every edge of the body as a polyline of point indices (for drawing).
`Mesh.face_of[i]`: the face of triangle i. Triangles are counter-clockwise seen from outside.

## Refusals (typed enum, the body untouched on error)
NotFinite, NotPositive (height, radius), TooFewPoints, ZeroLengthSide, SelfCrossing (a path
that crosses or touches itself), HoleOutside (a hole not strictly inside the outer outline),
HolesTouch (two holes cross, touch or one inside the other), NoSuchFace, and for
through_hole: NotInsideFace, TooCloseToEdge. Tolerance for "touch": 1e-7 mm.

## STEP output
Schema header `AUTOMOTIVE_DESIGN { 1 0 10303 214 1 1 1 1 }`, one product named `name`, mm,
radians, one MANIFOLD_SOLID_BREP in an ADVANCED_BREP_SHAPE_REPRESENTATION, faces as
ADVANCED_FACE on PLANE / CYLINDRICAL_SURFACE, FACE_OUTER_BOUND and FACE_BOUND, EDGE_LOOP,
ORIENTED_EDGE, EDGE_CURVE on LINE / CIRCLE, VERTEX_POINT. Numbers with full precision
(shortest text that reads back to the same f64, always with a dot). The judge must print
`solids 1 ... valid True` and a volume within 1e-9 relative of `Body::volume`.

## Speed targets (release build, one core; print them from `cargo run --release --example bench`)
One line per measurement, exactly this form: `bench <name> <milliseconds>`
- `prism_400`: prism of a 240 x 200 rectangle with 20 x 20 circle holes r = 3, pitch 10: under 5 ms
- `prism_1600`: 440 x 400 with 40 x 40 holes: under 20 ms (so: no all-pairs hole test)
- `hole_into_400`: through_hole(r = 5) at (220, 100) into the prism_400 body: under 0.05 ms
- `mesh_400`: mesh(0.05) of the prism_400 body: under 60 ms
- `step_400`: step() of the prism_400 body: under 20 ms
- `volume_400`: under 0.05 ms
The bench must also write /tmp/kernel_400.step (the prism_400 body after hole_into_400) and
/tmp/kernel_l.step (an L-shaped path 60 x 40 with a 20 x 20 notch, a circle hole r = 4 and a
square hole 6 x 6, height 10).

## Tests you must write (cargo test --release, all green)
- volumes against closed formulas (box, cylinder, plate with holes, L shape), relative 1e-12
- face, edge, vertex counts; Euler check through `check()`
- every refusal above, each with a case that triggers it, and the body unchanged after it
- mesh: closed (every mesh edge used by exactly two triangles), signed volume within the
  chord error of `volume()`, for a plate with a circle hole and a path hole
- 200 random plates (seeded generator of your own): random rectangle, random non-touching
  circle holes, some added by `prism`, some by `through_hole`; both ways must give the same
  volume, area and face count
- a hole after a hole after a hole (ids of earlier faces stay the same)

## Style
Comments in English, lowercase, plain ASCII. Small functions. No file over 500 lines: split
into modules (for example model.rs, prism.rs, hole.rs, measure.rs, mesh.rs, step.rs,
refusal.rs). Write crates/kernel/PASSPORT.md, at most 2 KB: what the crate takes, gives,
refuses, and the choices you made where this text left a choice.

## Report back
The output of `cargo test --release` (summary line), of the bench, and of the judge on both
STEP files. Say plainly which targets you missed and what you did not verify.
