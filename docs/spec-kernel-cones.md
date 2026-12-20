# cadaster-kernel, block 3: cones (revolve, tapered extrude, round chamfer)

Clean room, as blocks 1 and 2: work from this text and from the crate itself (your working
copy is /home/claude/work/kernel-b3, written from docs/spec-kernel-prism.md and
docs/spec-kernel-boss-pocket.md in /home/claude/cadaster/docs, which you may read). Do NOT
open /home/claude/ref, /home/claude/exp, ~/.cargo/registry, the other crates of this
project, or any other CAD kernel source, and do not search the web for kernel source.
Textbook mathematics (conic sections, Pappus) and the public text of the STEP entity
definitions (ISO 10303-42 entity names and their attributes) are fine.
The judge is `python3 /home/claude/cadaster/tools/check_step.py file.step | grep -a solids`
(OpenCascade as a black box: solids, faces, valid, volume, area).

The rule holds: the API only grows. Every existing public item keeps its meaning, every
existing test stays green, no dependencies, `#![forbid(unsafe_code)]`. An operation touches
only the faces it changes. Where you cannot guarantee a correct body, refuse; never build a
wrong one.

## Why
A real bolt head and a real nut have a 30 degree chamfer: a cone cuts the six corners of the
hexagon, and each flat ends in a curved line (a hyperbola: the cut of a cone by a plane
parallel to its axis). A shaft, a washer with chamfers, a countersunk hole are turned
shapes. A draft angle is needed for cast and moulded parts.

## New surface and edge kinds
- a cone surface (axis, apex or a reference circle, half angle), with `outward` as for the
  cylinder;
- a hyperbola edge: the cut of a cone by a plane parallel to the cone axis; between two
  vertices;
- (if you need it) an edge that is a circle on a cone is the existing circle edge.
STEP: `CONICAL_SURFACE` and `HYPERBOLA` (trimmed by its two vertices in the `EDGE_CURVE`).
If the judge does not accept your `HYPERBOLA` after honest tries, write that edge as an exact
rational quadratic `RATIONAL_B_SPLINE_CURVE` (a conic arc is exactly one) and say so in the
passport. The judge must report `valid True` with the right volume and area.

## New functions
```rust
/// a turned body: the closed profile, points [r, z] with r >= 0, turned a full turn around
/// the Z axis of the body. Either winding. A side with both ends on the axis (r = 0) makes
/// no face. A side with constant z makes a flat ring or disc, constant r a cylinder, any
/// other a cone (its tip may be on the axis).
pub fn revolve(profile: &[[f64; 2]]) -> Result<Body, Refusal>;

/// a first body with a draft angle: the outline in z = 0, pulled to z = height; every wall
/// leans inward by `draft_deg` from the Z direction (positive: the top is smaller,
/// negative: the top is larger). A circle gives a cone frustum, a path gives leaning flat
/// walls; the top outline is the bottom one moved inward by height * tan(draft).
pub fn tapered(outline: &Outline, height: f64, draft_deg: f64) -> Result<Body, Refusal>;

impl Body {
    /// boss with leaning walls: positive draft narrows towards the cap
    pub fn boss_tapered(&mut self, face: FaceId, outline: &Outline, height: f64, draft_deg: f64)
        -> Result<FaceId, Refusal>;
    /// pocket with leaning walls: positive draft narrows towards the floor
    pub fn pocket_tapered(&mut self, face: FaceId, outline: &Outline, depth: f64, draft_deg: f64)
        -> Result<FaceId, Refusal>;
    /// the round chamfer: removes everything of the body that lies OUTSIDE a cone. The cone
    /// has its axis along the normal of `face` through `center` (the body's x y), meets the
    /// plane of `face` in the circle of `diameter`, and widens into the body; `angle_deg` is
    /// the angle between the cone and the plane of `face` (30 for bolts and nuts; 0 < a < 90).
    /// Returns the new cone face.
    pub fn round_chamfer(&mut self, face: FaceId, center: [f64; 2], diameter: f64, angle_deg: f64)
        -> Result<FaceId, Refusal>;
}
```
`draft_deg = 0` in the three tapered functions must give exactly the result of `prism`
(without holes), `boss`, `pocket`.

### revolve, refusals
NotFinite; TooFewPoints (under 3); a point with r < 0: `NotPositive`; ZeroLengthSide;
SelfCrossing (also a profile that touches itself, and a profile that touches the axis in a
single point between two sides that both leave the axis is allowed only when it is an end
of an on-axis side or a cone tip of the outer shape; if in doubt refuse with SelfCrossing).
Neighbouring sides on one line may be refused with `Unsupported` or merged, your choice,
say which in the passport.
Volume = Pappus on the profile. Faces: one per side that is not on the axis.

### tapered, boss_tapered, pocket_tapered, refusals
As prism / boss / pocket, plus: |draft_deg| must be below 89, else `NotPositive`. New
variant `Refusal::TooSteep`: the smaller end vanishes or folds: for a circle the small
radius would be <= 1e-7; for a path any side of the moved outline would change direction
or get a length <= 1e-7, or the moved outline would cross itself. For a negative draft of a
boss or pocket the LARGER end must still fit: for the boss nothing more (it hangs over the
face, that is fine as long as it stays clear of every other face of the body: where you
cannot prove that, refuse with `Unsupported`); a pocket that widens downward must stay
inside the material: prove it or refuse with `Unsupported`.
A path with a draft: only the wall planes lean; the cap is the moved outline (each side
moved inward by height * tan(draft), corners where the moved sides cross).

### round_chamfer, what must work
`face` is flat with normal +Z or -Z (else `Unsupported`). The circle of `diameter` around
`center` must lie strictly inside the outer loop of `face` and strictly around every inner
loop (gap above 1e-7; else `NotInsideFace` / `TooCloseToEdge`).
Two cases of the outer loop of `face` must work, every other one is `Unsupported`:
1. the outer loop is a path (convex or not), and every wall under it is a flat face that
   contains the Z direction (a prism wall, a straight boss wall). The cone cuts every such
   wall in a hyperbola arc from corner edge to corner edge; the wall keeps its other sides;
   the vertical corner edges get shorter; `face` keeps its inner loops and gets the circle
   as its new outer loop; the new cone face lies between the circle and the closed chain of
   hyperbola arcs.
   The cone must reach every corner edge and every wall above their lower ends (the cone
   leaves each wall before the wall ends): otherwise `TooDeep`. A wall the cone would cut in
   two separate arcs, or not at all, or a cone that reaches another face of the body:
   `Unsupported`.
2. the outer loop is a circle with the same center (1e-7) whose wall is a cylinder: the
   ordinary chamfer of a shaft end. The cylinder gets shorter, the cone ends in a circle on
   it. `TooDeep` when the cone would pass the lower end of the cylinder.
Order of work in the app will be: prism or boss first, chamfer after. A chamfered face may
get further `boss` / `pocket` inside its (now round) outer loop; `through_hole` on a body
with cone faces may be refused with `Unsupported` unless both faces are untouched flat
faces as before.

Everything else must keep working on bodies with cones: `check`, `volume`, `area`, `mesh`
(chord error as for cylinders; hyperbola edges are sampled and appear in `Mesh::edges`; the
points of a hyperbola edge are shared by the wall and the cone so the mesh is watertight),
`step`, `face_at`.

## Tests to add (cargo test --release; all old tests stay green)
- revolve [[0,0],[10,0],[10,20],[0,20]] = cylinder: volume pi*100*20, 3 faces
- revolve [[0,0],[10,0],[0,15]] = cone: volume pi*100*15/3, area formula, 2 faces
- revolve of a washer with two chamfers: [[10.5,0],[17.5,0],[18.5,1],[18.5,3],[10.5,3]]:
  volume by Pappus, 5 faces; then a pocket in its top ring must work or refuse cleanly
- tapered circle r 10, h 20, draft 10: frustum volume formula; draft 0 equals prism
- tapered square 40, h 10, draft 15: volume = h/3 * (A1 + A2 + sqrt(A1*A2)), 6 faces
- tapered refusals: TooSteep for circle and for a thin rectangle
- boss_tapered circle and hexagon on a plate; pocket_tapered circle (a countersink shape)
  and square; volumes against formulas
- THE BOLT HEAD: hexagon prism across flats 30 (corners at radius 30/sqrt(3)), height 12.5,
  round_chamfer on the top face, center 0 0, diameter 28, angle 30. Faces: 8 + 1 = 9.
  Volume: integrate yourself to 1e-6 relative (removed volume = integral over the hexagon
  outside the circle r=14 of max(0, (rho - 14) * tan(30 deg)) dA); the supervisor will check
  the same number against an independent OpenCascade cut. Judge: valid, same volume.
- the nut: hexagon 30 with a through hole r 10 (prism with a hole), height 18, round_chamfer
  on top AND on bottom (diameter 28, angle 30): 9 + 2 faces, valid
- the whole bolt: head as above, then boss r 10 height 60 on the bottom face of the head,
  then round_chamfer on the shank end (diameter 17, angle 45: case 2): valid, volume
- chamfer refusals: circle larger than the across-flats (NotInsideFace or TooCloseToEdge),
  a head so low that the cone passes the wall (TooDeep), a face that is not flat Z
- random: 200 random convex polygons (5..9 corners) with a random inside circle and angle:
  either a refusal or check ok + volume within 1e-6 of your numeric integral
- mesh: watertight (every triangle side is shared by exactly two triangles) for the bolt
  head, the nut and the revolved washer; mesh volume within 1 % of the exact one at chord 0.05

Write the STEP files of the bolt head, the nut, the whole bolt, the revolved washer and one
tapered square to /tmp/b3/*.step and run the judge on each; put the judge lines into the
passport.

## Speed
Add to examples/bench.rs: round_chamfer on a hexagon prism, revolve of a 40 point profile,
and one boss_tapered onto the 400 hole plate of block 1 (it must stay local: time of the
same order as boss_into_400).

## Deliver
The changed crate in /home/claude/work/kernel-b3 and a new section "Block 3" in
PASSPORT.md: the public items added, what is refused and why, the judge lines, the bench
lines, and every place where you chose between two readings of this text.
Report back in under 300 words: test counts, judge lines, bench lines, open doubts.
