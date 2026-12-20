# cadaster-kernel, block 5: screw shapes (twisted extrusion, helical sweep)

Clean room, as blocks 1 to 4: work from this text and from the crate itself (your working
copy is /home/claude/work/kernel-b5; the earlier specs are in /home/claude/cadaster/docs/
spec-kernel-*.md, which you may read). Do NOT open /home/claude/ref, /home/claude/exp,
~/.cargo/registry, the other crates of this project, or any other CAD kernel source, and do
not search the web for kernel source. Textbook mathematics (helix, helicoid, B-splines,
least squares or interpolation of splines) and the public STEP entity definitions are fine.
The judge is `python3 /home/claude/cadaster/tools/check_step.py file.step | grep -a solids`
(OpenCascade as a black box: solids, faces, valid, volume, area).

The rule holds: the API only grows. Every existing public item keeps its meaning, every
existing test stays green (72 now), no dependencies, `#![forbid(unsafe_code)]`. Where you
cannot guarantee a correct body, refuse; never build a wrong one.

## Why
Two shapes of machine parts come from a screw motion around the Z axis (turn and move along
the axis at the same time):
- a helical gear: its flat outline is pulled along the axis while it turns;
- a thread or a spring: a small outline that lies in a plane THROUGH the axis (seen from
  the side: radius and height) runs around the axis and climbs by the pitch every turn.

## New functions
```rust
/// the outline in z = 0 pulled to z = height while it turns evenly by `twist_deg` around
/// the Z axis (positive: counterclockwise seen from +Z). twist 0 is exactly `prism`.
/// Bottom and top are flat; the walls are screw surfaces.
pub fn twisted(outer: &Outline, holes: &[Outline], height: f64, twist_deg: f64) -> Result<Body, Refusal>;

/// the closed outline `profile`, points [r, z] with r > 0, lying in the half plane through
/// the Z axis at angle 0, carried around the axis for `turns` turns (may be a fraction,
/// > 0) while it climbs `pitch` per turn (pitch > 0: right hand thread climbing +Z;
/// < 0: left hand). The two ends are flat: the profile at the start and at the end.
pub fn helix(profile: &[[f64; 2]], pitch: f64, turns: f64) -> Result<Body, Refusal>;
```

### What the surfaces are
- `twisted`: a straight side of the outline sweeps a ruled screw surface; a side that is an
  arc of a circle around the axis (or `Outline::Circle` centered on the axis) sweeps a part
  of a cylinder; any other arc or circle sweeps a general screw surface. Vertical edges of
  the prism become helices.
- `helix`: a side of the profile with constant r sweeps a band of a cylinder between two
  helices; a side with constant z sweeps a flat-pitched screw surface (right helicoid); a
  slanted side an oblique one. Corners sweep helices.
New surface and edge kinds are yours to choose. In STEP a helix and a screw surface have no
exact entity: write them as B-spline curves and surfaces that approximate within 1e-6 mm
(enough pieces per turn; say in the passport how the error was measured), and make edge
curves and surface boundaries agree so that the judge calls the solid valid. Cylinder
bands may stay CYLINDRICAL_SURFACE with B-spline helix edges.

### Refusals
NotFinite; NotPositive (height, turns, a radius r <= 0 in `helix`); `pitch` = 0 or |twist|
above 3600 degrees: NotPositive; outline refusals as in `prism`; `helix`: TooFewPoints,
ZeroLengthSide, SelfCrossing for the profile; new `Refusal::SelfOverlap`: the swept profile
would run into itself (in `helix`: the height of the profile, max z - min z, is not smaller
than |pitch|, when turns > 1). `twisted` with `Outline::Bent`: do it if you can do it
correctly, else `Unsupported`.

### Everything else must keep working on these bodies
`check`, `volume` (exact by formula: `twisted` = area of the outline x height; `helix` =
area of the profile x 2 pi x (r of its centroid) x turns), `area` (numerically, to 1e-9
relative; say how), `mesh` (chord error as for cylinders, watertight, helix edges in
`Mesh::edges`), `step`, `face_at` (flat faces only). `boss` / `pocket` / `through_hole` on
the flat ends of a `twisted` body: do them if correct, else `Unsupported`. `round_chamfer`,
tapered functions on these bodies: `Unsupported`.

## Tests to add (cargo test --release; all old tests stay green)
- twisted square 20 x 20 centered, height 30, twist 90: volume 12000, 6 faces, judge valid
- twisted with twist 0 equals prism (same volume, area, face count)
- A HELICAL GEAR BLANK: a 12 tooth star outline (24 points alternating radius 18 and 22),
  with a round hole r 5 on the axis, height 15, twist 20: volume = (star area - hole area)
  x 15; judge valid; mesh watertight
- twisted circle r 10 centered on the axis, twist 45: a plain cylinder in volume and area
- twisted circle r 5 with center at (10, 0), height 40, twist 360: volume pi 25 x 40
- A THREAD RIDGE: profile [[8.5, 0], [10, 0.9], [10, 1.6], [8.5, 2.5]] ... wait, keep it
  inside one pitch: profile [[8.647, 0.2], [10, 0.98], [10, 1.29], [8.647, 2.07]] (close to
  the ridge of an M20 x 2.5 thread), pitch 2.5, turns 6: volume by the formula above;
  6 faces (4 screw or cylinder faces + 2 flat ends); judge valid
- A SPRING: profile = a regular 16 sided polygon of radius 1.5 around [12, 0], pitch 8,
  turns 5.5: volume by formula; judge valid; mesh watertight
- left hand: the thread ridge with pitch -2.5: same volume, mirror image (check that the
  centroid z has the other sign)
- refusals: pitch 0, r <= 0, profile higher than the pitch with turns > 1 (SelfOverlap),
  turns <= 0, a profile that crosses itself
- random: 50 random convex profiles and pitches: refusal or check ok + volume by formula
  within 1e-9 relative and judge-free self check (mesh volume within 1 % at chord 0.02)

Write STEP files of the twisted square, the gear blank, the thread ridge, the left hand
ridge and the spring to /tmp/b5/*.step, run the judge on each, put the judge lines into the
passport. The judge's volume must agree with the formula to 1e-6 relative.

## Speed
Add to examples/bench.rs: twisted gear blank, thread ridge with 20 turns, mesh of both.

## Deliver
The changed crate in /home/claude/work/kernel-b5 and a new section "Block 5" in
PASSPORT.md: public items added, what is refused and why, how the B-spline error was
measured and its size, judge lines, bench lines, and every place where you chose between
two readings of this text.
Report back in under 300 words: test counts, judge lines, bench lines, open doubts.
