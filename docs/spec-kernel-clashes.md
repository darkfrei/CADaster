# cadaster-kernel, block 13: where a folded sheet runs into itself (`folded_clashes`)

Clean room, as the earlier blocks: work from this text and from the crate itself (your
working copy is /home/claude/work/kernel-b13; the earlier specs are in
/home/claude/cadaster/docs/spec-kernel-*.md, block 12 is spec-kernel-flanges.md and
PASSPORT-folded.md). Do NOT open /home/claude/ref, /home/claude/exp, ~/.cargo/registry, the
other crates of this project, the other working copies under /home/claude/work, or any CAD
kernel source, and do not search the web for kernel source. Textbook geometry is fine.
The judge is `python3 /home/claude/cadaster/tools/check_step.py file.step | grep -a solids`;
OpenCascade for python is the module `OCP` for your own black-box checks (for example
BRepExtrema_DistShapeShape between two bodies you export).

The rule holds: the API only grows; every existing test stays green (177 now); no
dependencies; `#![forbid(unsafe_code)]`; never panic. New code into src/folded_clash.rs
(helpers src/folded_clash_*.rs), tests into tests/folded_clash.rs, passport text appended
to PASSPORT-folded.md under a new heading; in existing files only `mod` / `pub use` lines
and, if needed, `pub(crate)` on helpers of block 12 (list every such change).

## Why
`folded` (block 12) answers `SelfOverlap` when two parts of the folded sheet run into each
other, but not WHICH parts and WHERE. The person will soon edit the outline of every flat
piece freely; when pieces collide the program must show the place and offer to cut one
piece, the other, or both. For that it needs a list of the collisions.

## New types and function
```rust
/// one part of a folded sheet: the flat piece reached by going from the plate into
/// flange `path[0]`, from there into its flange `path[1]` and so on (an empty path is the
/// plate); `bend` true: not the flat piece itself but the bend that leads to it
#[derive(Clone, Debug, PartialEq)]
pub struct SheetPart {
    pub path: Vec<usize>,
    pub bend: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Clash {
    pub first: SheetPart,
    pub second: SheetPart,
    /// how far apart the two parts are at their nearest; 0 when they touch or run into
    /// each other
    pub distance: f64,
    /// the nearest points of the two parts in space (the same point twice, a point of the
    /// common region, when they run into each other)
    pub at: [[f64; 3]; 2],
    /// the same two points in the coordinates of their flat pieces: (s, w) of the
    /// `outline` of that flange (for the plate: x, y); for a bend: s along the bend and
    /// the angle turned so far in degrees, 0 at the parent
    pub on: [[f64; 2]; 2],
    /// true: the parts run into each other (they share volume), false: they only come
    /// nearer than the clearance, or touch
    pub overlap: bool,
}

/// every pair of parts of the folded sheet that are not joined to each other and are
/// nearer than `clearance` (>= 0), nearest first. An empty list: the sheet is clear, and
/// with clearance 0 `folded` builds it. Parts that are joined (a piece and the bends that
/// start or end on it) are not compared, as in `folded`.
pub fn folded_clashes(base: &[[f64; 2]], thickness: f64, flanges: &[Flange], clearance: f64) -> Result<Vec<Clash>, Refusal>;
```
The input is checked exactly as `folded` checks it (same refusals for bad numbers,
outlines, sides, spans, angles), only the self-contact is not a refusal here but the
answer. `clearance` not finite: NotFinite; below 0: NotPositive.

### Exactness
- Two FLAT pieces (the plate counts): `distance`, `at` and `overlap` are exact to 1e-9 mm
  (the distance of two polyhedra; cut the pieces into convex prisms as block 12 does and
  take the nearest pair of convex parts, by GJK or by any exact method you can prove).
- A BEND against anything: the bend may be replaced by convex slices. `distance` may then
  be smaller than the truth, never larger, and by at most 0.01 mm for radii up to 100 mm
  (choose the slices so; say the bound you reach in the passport). `overlap` may be true
  for a pair that only touches within that bound, never false for a pair that shares
  volume.
- Consistency with `folded`: whenever `folded` answers SelfOverlap for an input,
  `folded_clashes(.., 0.0)` has at least one entry; whenever `folded_clashes(.., 1e-6)` is
  empty, `folded` does not answer SelfOverlap. Test both directions on the random inputs.
- One entry per pair of parts (the nearest place of that pair), at most 200 entries, the
  nearest first; ties in any stable order.
- Speed: the owner's shape (plate 2000 x 400, three walls, two rims) in under 20 ms in a
  release build; 100 pieces in under 2 s. Use bounding boxes to skip far pairs.

## Tests (tests/folded_clash.rs)
1. The cases of block 12, test 5: full-length neighbouring walls -> one clash between the
   two BENDS, overlap true, `at` near the corner; walls widened by trapezoids that collide
   -> a clash between the two walls, overlap true; 0.2 mm short of each other -> empty for
   clearance 0.1, one entry with distance 0.2 (to 1e-9) for clearance 0.5, and `on` gives
   points that lie on the facing cut sides of the two outlines.
2. Distances by hand: two walls on opposite sides of a plate 100 x 60 leaning towards each
   other (angle 120, long enough) so that their top edges are a known distance apart;
   a rim that comes down to the plate (a hem): distance from rim to plate by hand.
3. Against OpenCascade: for 30 random inputs that `folded` builds, take two non-joined flat
   pieces, build each alone (the plate and the chain that leads to it), cut both bodies
   with one common half space or box so that only the two pieces remain (choose inputs
   where that is possible), and compare BRepExtrema_DistShapeShape with `distance` (1e-6).
4. The consistency rule above on the 2000 random inputs of block 12 and on 2000 inputs
   made to collide (taller walls, wider outlines).
5. Bad input: the refusals of `folded`, clearance NaN and below 0; junk never panics.
6. The speed bounds (as a test that prints the times and fails only above 5 times the
   bound, since the machine is shared).

## Report
What you built, the test counts (full suite and your file), every change to existing
files, the exactness you reach for bends, what you could not do. Honest numbers only.

## Corrections found while building

- Two full-length neighbouring walls only touch along a line at the corner, so `overlap` is false there, not true.
- Walls that are 0.2 mm short of each other in both directions are 0.2 * sqrt(2) = 0.2828 mm apart, not 0.2.
