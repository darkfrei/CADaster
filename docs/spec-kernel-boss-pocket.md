# cadaster-kernel, block 2: add and cut material on flat faces (boss, pocket)

Clean room, as block 1: work from this text and from the crate itself
(/home/claude/cadaster/crates/kernel, written from docs/spec-kernel-prism.md, which you may
read). Do NOT open /home/claude/ref, /home/claude/exp, ~/.cargo/registry, the other crates
of this project, or any other CAD kernel source, and do not search the web for kernel source.
The judge is `python3 /home/claude/cadaster/tools/check_step.py file.step | grep -a solids`
(OpenCascade as a black box: solids, faces, valid, volume, area).

The rule of block 1 holds: the API only grows. Every existing public item keeps its
meaning and every existing test stays green. An operation touches only the faces it changes.

## Why
A bolt is a hexagon prism with a round shank standing on one of its flat faces; a
counterbore is a round pocket in a flat face. Both change ONE face and add a few new ones.

## New functions
```rust
impl Body {
    /// the flat face that holds this point: the point lies on its plane (1e-7) and inside
    /// its outer loop and outside its inner loops (on a loop counts as inside)
    pub fn face_at(&self, point: [f64; 3]) -> Option<FaceId>;
    /// adds material: the outline, given in the body's x y, standing on `face`, pulled
    /// `height` along the outward normal of that face
    pub fn boss(&mut self, face: FaceId, outline: &Outline, height: f64) -> Result<FaceId, Refusal>;
    /// removes material: the outline sunk `depth` into the body from `face`
    pub fn pocket(&mut self, face: FaceId, outline: &Outline, depth: f64) -> Result<FaceId, Refusal>;
}
```
Both work on flat faces whose normal is +Z or -Z (the top and bottom of a prism, the top of
an earlier boss, the floor of an earlier pocket). Any other face: `Refusal::Unsupported`
(new variant). The outline must lie strictly inside the face: inside its outer loop, outside
every inner loop, with a gap above 1e-7 to all of them; else `NotInsideFace` or
`TooCloseToEdge` as in block 1. Either winding of a path is accepted.

boss: `face` gets the outline as a new inner loop. New faces: one wall per side of a path
(planes), or one cylinder for a circle, and the cap: a flat face with the normal of `face`,
`height` away, whose outer loop is the outline. Returns the cap.

pocket: `face` gets the outline as a new inner loop. New faces: the walls (their normals
point into the pocket, so a round wall is a cylinder with `outward: false`) and the floor: a
flat face with the normal of `face`, `depth` below it, outer loop = the outline. Returns the
floor. `depth` must be smaller than the material under the outline: when the floor would
reach or pass the next face of the body below (measure it for bodies made of prism,
through_hole, boss and pocket; a safe under-estimate is allowed where the exact answer is
hard), refuse with `Refusal::TooDeep` (new variant). A pocket never becomes a through hole.

Everything else must keep working on the changed body: `check`, `volume`, `area`, `mesh`,
`step`, `face_at`, and further `boss` / `pocket` on old and new flat faces. `through_hole`
must still work on the original top and bottom pair where the new circle stays clear of
every loop of both faces; where you cannot guarantee a correct result, refuse (never build
a wrong body).

## Tests to add (cargo test --release; all old tests stay green)
- bolt: hexagon prism across flats 30, height 12.5, boss circle r = 10, height 60 on its top:
  volume = hexagon area * 12.5 + pi * 100 * 60, 10 faces, check ok
- plate 60 x 40 x 10 with a round pocket r = 8 depth 4 and a square pocket 10 x 10 depth 3:
  volume and area against formulas, faces 6 + 2 + 5
- boss on a boss (a stepped shaft of three steps), a pocket in the top of a boss, a boss on
  the floor of a pocket, a boss on the bottom face (it grows down: check the body's z range)
- path boss and path pocket (rectangles, an L shape)
- every refusal: Unsupported (a side wall), NotInsideFace, TooCloseToEdge, TooDeep,
  NotPositive, NoSuchFace; the body equal to its copy from before the call
- mesh closed and its signed volume within the chord error for the bolt, the pocket plate
  and the stepped shaft
- 200 random stacks (your own seeded generator): a rectangle plate, then 1 to 4 random
  bosses and pockets that do not touch each other; volume against the sum of the pieces,
  `check` ok, mesh closed
- `face_at` on tops, floors, inside a hole (None), on a side wall (None)

## Bench (add lines to examples/bench.rs, same output form)
- `boss_into_400`: boss circle r = 5 height 10 at (220, 100) on the top of the prism_400
  body: under 0.5 ms
- `pocket_into_400`: pocket circle r = 5 depth 3 at the same place on a fresh copy: under 0.5 ms
The bench also writes /tmp/kernel_bolt.step (the bolt above) and /tmp/kernel_pockets.step
(the plate with the two pockets). The judge must say `solids 1` and `valid True` for both,
volume within 1e-9 relative of `Body::volume`.

## Style
As block 1: English lowercase ASCII comments, small functions, no file over 500 lines, no
dependencies, no unsafe. Update PASSPORT.md (still at most 2 KB) with the new functions and
your choices.

## Report back
The summary lines of `cargo test --release`, the full bench output, the judge lines for the
two new STEP files next to your `Body::volume`, the list of changed files with line counts,
missed targets, and what you did not verify.
