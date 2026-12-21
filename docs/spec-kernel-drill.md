# cadaster-kernel, block 6: a round hole in any direction (`drill`)

Clean room, as blocks 1 to 5: work from this text and from the crate itself (your working
copy is /home/claude/work/kernel-b6; the earlier specs are in /home/claude/cadaster/docs/
spec-kernel-*.md, which you may read). Do NOT open /home/claude/ref, /home/claude/exp,
~/.cargo/registry, the other crates of this project, or any other CAD kernel source, and do
not search the web for kernel source. Textbook mathematics (plane and cylinder meet in an
ellipse) and the public STEP entity definitions (ELLIPSE) are fine.
The judge is `python3 /home/claude/cadaster/tools/check_step.py file.step | grep -a solids`
(OpenCascade as a black box: solids, faces, valid, volume, area).

The rule holds: the API only grows. Every existing public item keeps its meaning, every
existing test stays green (87 now), no dependencies, `#![forbid(unsafe_code)]`. Where you
cannot guarantee a correct body, refuse; never build a wrong one, never panic.

## Why
This is the first step of cutting one body out of another. A bolt carries a hidden round
"negative body" along its axis; wherever the bolt stands in an assembly, that cylinder is
cut out of the other parts. Until now a hole could be made only square to the base plane
of a body. Plates, flanges of bent sheet and walls of profiles stand in any direction.

## New function
```rust
impl Body {
    /// cuts a round hole: all material inside the cylinder of `radius` around the line
    /// through `origin` along `dir` (any length, any direction), between the two planes
    /// square to `dir` at the distances `from` and `to` from `origin` (mm along `dir`,
    /// from < to), is removed. Answers how many separate walls were cut (0: the cylinder
    /// meets no material, the body is unchanged). On a refusal the body is unchanged.
    pub fn drill(&mut self, origin: Vec3, dir: Vec3, radius: f64, from: f64, to: f64) -> Result<usize, Refusal>;
}
```

### What is supported
Walk along the axis from `from` to `to`. A WALL is a stretch where the cylinder is inside
material. Supported is exactly this:
- wherever the cylinder goes into or comes out of the material, it does so through the
  inside of ONE flat face: the whole cut curve (a circle when the face is square to the
  axis, else an ellipse) lies strictly inside that face, clear of its edges and of its
  holes by the kernel tolerance. The face may have any direction that is not parallel to
  the axis. Entry and exit of a wall may be differently tilted.
- an end of the stretch (`from` or `to`) may lie inside material: the hole ends there in a
  flat round floor square to the axis (a blind hole). The end plane must then be clear of
  every entry or exit curve (it may not cut through an ellipse).
- several walls in one call (the two flanges of a U profile, a tube): each as above.
- between and inside the walls the cylinder must stay clear of everything else: of edges,
  of round, conical and screw faces, of earlier holes. A conservative test is fine: you may
  refuse whenever the cylinder comes within tolerance of anything but the inside of a flat
  face, but you must never accept a case you build wrongly.
It must work on every kind of body the kernel makes (prism with holes, boss and pocket,
bent outlines, tapered, revolved, chamfered, twisted, helix), as long as the faces that are
actually crossed are flat.

New edge kind: the ellipse (and its arcs if you need them); in STEP an exact ELLIPSE. The
new wall of the hole is a cylinder face bounded by two closed curves (or one curve and the
circle of the floor). Faces keep their ids; new faces get new ids.

### Refusals
NotFinite; NotPositive (radius <= 0, `dir` of length 0, from >= to); NotInsideFace or
TooCloseToEdge when a cut curve is not strictly inside one flat face; Unsupported for
every other case that is not in the list above (the cylinder touches a round face or an
edge, an end plane cuts through an ellipse, the axis is parallel to a face it meets).

### Everything else must keep working on a drilled body
`check`, `volume`, `area`, `mesh` (watertight, the ellipses in `Mesh::edges`, chord error
as for circles), `step` (judge: valid), `face_at`. Volume stays exact by formula: a wall
between two planes loses pi r^2 times the distance ALONG THE AXIS between the two points
where the axis meets the entry plane and the exit plane (this is exact for tilted planes
too); a blind wall the same up to its floor. Area: exact where you can, else numerically
to 1e-9 relative (say how in the passport).
A second `drill` on a drilled body: fine when it is clear of the earlier holes, else
Unsupported. `boss`, `pocket`, `through_hole`, chamfer and tapered functions on a drilled
body: they must still work on faces the drill did not touch; on a face that now has an
elliptic hole do them if correct, else Unsupported.

## Tests to add (cargo test --release; all old tests stay green), each with the judge
The box B is `prism` of the rectangle (0,0) (60,0) (60,40) (0,40), height 10: 24000 mm3.
1. B, drill origin (30,20,0) dir (0,0,1) r 5 from -1 to 11: Ok(1), volume 23214.6018366,
   7 faces; equal in volume and area to B with `through_hole([30,20], 5)`.
2. B, side to side: origin (-5,20,5) dir (1,0,0) r 3 from 0 to 70: Ok(1), 22303.5399671.
3. B, tilted: origin (30,20,5) dir (1,0,2) r 3 from -20 to 20: Ok(1); the axis runs
   10 / (2/sqrt 5) = 11.1803399 mm inside: volume 24000 - pi 9 x 11.1803399 = 23683.8833 (the first text said 23683.8832; the writer of block 6 reported 23683.8841, which is the judge's integration, not the formula; the writer of block 7 found that).
4. B, blind from the top: origin (30,20,10) dir (0,0,-1) r 5 from -1 to 6: Ok(1),
   23528.7611, 8 faces.
5. B, blind and tilted: origin (30,20,10) dir (1,0,-2) r 3 from -5 to 6: the floor lies
   inside the plate; volume by the formula above.
6. U profile: `prism` of (0,0) (40,0) (40,30) (37,30) (37,3) (3,3) (3,30) (0,30), height 50
   (14100 mm3); drill origin (-5,20,25) dir (1,0,0) r 4 from 0 to 50: Ok(2),
   14100 - 2 x pi 16 x 3 = 13798.4071.
7. the bent L sheet of block 4 (take the outline from its test): a hole square through one
   flange, volume by formula.
8. a miss: B, origin (100,100,-5) dir (0,0,1): Ok(0), body equal to B.
9. only a part of the stretch: B, origin (30,20,5) dir (1,0,0) r 3 from 10 to 20: the
   stretch starts and ends inside material: refuse (Unsupported) - a closed cavity is not a
   hole. State this in the doc comment.
10. refusals: half over an edge (origin (0,20,0) dir z); grazing the top (origin (-5,20,9)
   dir x, r 3); through an earlier hole (after test 1 drill dir x at y 20, z 5); into a
   cylinder face of a `revolve` body; radius 0; dir (0,0,0); from = to; NaN.
11. two clear holes one after the other in B (z direction at (15,20), x direction at
   y 30 would cross? choose places that are clear of each other) - volume by formula.
12. random: 300 random directions, places and radii on B and on the U profile: never a
   panic; every Ok has check() ok and the volume of the formula computed independently in
   the test from the wall crossings you find by intersecting the axis with the six (or
   more) planes yourself.
13. after a drill: boss and pocket on an untouched face still give their old volumes.

## Hand in
All in /home/claude/work/kernel-b6: sources, tests, PASSPORT.md extended (what was added,
how tolerance and the "clear of everything else" test work, how area is computed, what is
refused, anything you doubt). Write the STEP files of tests 1 to 7 to /tmp/b6/*.step and
report the judge line of each. Report honestly what does not work.

## Corrections found while building

- The volume 23683.8841 is not the result of the formula: the formula gives 23683.8833. The other number was the judge's numeric value.
