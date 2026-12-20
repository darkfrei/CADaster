# cadaster-kernel, block 4: outlines with arcs (bent sheet profiles, slots, rounded corners)

Clean room, as blocks 1 to 3: work from this text and from the crate itself (your working
copy is /home/claude/work/kernel-b4; the earlier specs are /home/claude/cadaster/docs/
spec-kernel-prism.md, spec-kernel-boss-pocket.md, spec-kernel-cones.md, which you may read).
Do NOT open /home/claude/ref, /home/claude/exp, ~/.cargo/registry, the other crates of this
project, or any other CAD kernel source, and do not search the web for kernel source.
Textbook mathematics and the public STEP entity definitions are fine.
The judge is `python3 /home/claude/cadaster/tools/check_step.py file.step | grep -a solids`
(OpenCascade as a black box: solids, faces, valid, volume, area).

The rule holds: the API only grows. Every existing public item keeps its meaning, every
existing test stays green (58 now), no dependencies, `#![forbid(unsafe_code)]`. Where you
cannot guarantee a correct body, refuse; never build a wrong one.

## Why
A bent sheet metal part seen from its end is a strip: straight legs joined by bends, and
every bend is two arcs (inner radius r, outer radius r + thickness). A slot is two lines
and two half circles. A rounded rectangle is four lines and four quarter circles. All are
closed outlines of lines and arcs, pulled straight.

## New outline kind
```rust
pub enum Side {
    /// a straight side to this point
    Line([f64; 2]),
    /// an arc of a circle to this point around `center`; `ccw`: it runs counterclockwise
    /// seen from +Z. The arc is shorter than a full turn.
    Arc { to: [f64; 2], center: [f64; 2], ccw: bool },
}
pub enum Outline {
    Path(..), Circle{..},            // as before
    /// a closed outline of lines and arcs: it starts in `start`, every side goes on from
    /// the end of the one before, the last side must end in `start`
    Bent { start: [f64; 2], sides: Vec<Side> },
}
```
Either winding is accepted. `Outline` gains the variant; code that matched on it
exhaustively inside the crate must handle it.

## Where it must work
- `prism(outer, holes, height)`: `Bent` as the outer outline and as a hole, mixed freely
  with `Path` and `Circle`. Walls: a plane per line, a part of a cylinder per arc (convex
  arcs of the outer outline have `outward: true`, concave ones false; reversed for holes).
  Vertical edges stand where two sides meet, also where a line runs smoothly into an arc
  (tangent joint): such an edge is a real edge of the model.
- `boss`, `pocket` (block 2): `Bent` outlines on flat Z faces.
- `through_hole` keeps working on bodies made from `Bent` outlines.
- `face_at`, `check`, `volume`, `area`, `mesh` (chord error on arcs as on circles; arc edges
  are sampled and appear in `Mesh::edges`; the mesh stays watertight), `step` (arc edges as
  CIRCLE trimmed by their two vertices; partial cylinder faces).
- `tapered`, `boss_tapered`, `pocket_tapered`, `round_chamfer`, `revolve` with or on `Bent`
  outlines: `Refusal::Unsupported` unless you can do them correctly (draft 0 must work, as
  it is the plain function).
- `round_chamfer` case 1 on a body whose walls include cylinder parts: `Unsupported`.

## Refusals
NotFinite; TooFewPoints (fewer than 2 sides, or 2 lines only); ZeroLengthSide (a side
whose end is its start within 1e-9); new `Refusal::BadArc`: the start and the end of an
arc are not at the same distance from its center (difference above 1e-7), or the radius is
<= 1e-9, or start and end coincide (a full circle is `Outline::Circle`); the outline does
not close (last end differs from `start` by more than 1e-9): `BadArc` is wrong for that,
use `ZeroLengthSide` no: add `Refusal::NotClosed`. SelfCrossing: sides cross or touch
other than at shared ends (you may test arcs exactly or, where exact is hard, refuse
conservatively; say in the passport what you did). Holes: HoleOutside / HolesTouch as
before, with arcs taken into account (a conservative test is allowed: refuse when unsure).

## Tests to add (cargo test --release; all old tests stay green)
- slot plate: rectangle 60 x 40 x 5 with a slot hole (two lines, two half circles, r = 4,
  center distance 20): volume and area against formulas; faces 6 + 4
- rounded rectangle 40 x 30, corner r 5, height 10 as outer outline: volume, area, 10 faces
- THE SHEET: an L profile of a sheet, thickness t = 2, inner bend radius r = 2, legs with
  outside lengths 20 and 30, bend 90 degrees, pulled 50: the outline is 4 lines + 2 arcs
  (inner r, outer r + t, same center). Volume = (straight areas + quarter ring area) * 50;
  area by formula; 8 faces; judge valid
- a Z profile (two bends in opposite directions) and a U profile (two bends the same way),
  t = 3, r = 3: volume by formula; judge valid
- boss and pocket with a slot outline on a plate; through_hole in the L sheet leg
- both windings of the same outline give the same volume
- refusals: BadArc (end off the circle), NotClosed, an outline whose arc crosses a line,
  a slot hole that leaves the plate
- random: 100 random rounded rectangles and slots as holes in a plate: refusal or
  check ok + volume within 1e-9 relative of the formula
- mesh watertight and mesh volume within 1 % at chord 0.05 for the L sheet and the slot plate

Write STEP files of the slot plate, the rounded rectangle, the L, Z and U sheets to
/tmp/b4/*.step, run the judge on each, put the judge lines into the passport.

## Speed
Add to examples/bench.rs: prism of the L sheet outline; a slot hole into the 400 hole plate
via pocket (must stay local, same order as pocket_into_400).

## Deliver
The changed crate in /home/claude/work/kernel-b4 and a new section "Block 4" in
PASSPORT.md: public items added, what is refused and why, judge lines, bench lines, and
every place where you chose between two readings of this text.
Report back in under 300 words: test counts, judge lines, bench lines, open doubts.
