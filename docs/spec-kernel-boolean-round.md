# cadaster-kernel, block 11: mirror; cut, common and fuse with round faces (stage B)

Clean room, as the earlier blocks: work from this text, from the crate itself (your working
copy is /home/claude/work/kernel-b11), from /home/claude/cadaster/docs/
research-boolean-occ.md (our own description of the method; this block is its stage B, and
section 3 has the intersection curves) and from PASSPORT-boolean.md of block 9. Do NOT open
/home/claude/ref, /home/claude/exp, ~/.cargo/registry, the other crates of this project, or
the source of any CAD kernel or mesh boolean library; no web search for source code.
The judge is `python3 /home/claude/cadaster/tools/check_step.py file.step | grep -a solids`
(the file must exist). For black-box comparisons OpenCascade for python is the module
`OCP`; block 9 left helper scripts in /tmp/b9 (occ_ops.py) that you may copy to /tmp/b11.

The rule holds: the API only grows; all existing tests stay green (155 now; the boolean
and tray files take about 20 s); no dependencies; `#![forbid(unsafe_code)]`; refuse what
you cannot build correctly; never panic. No other writer works on the crate now, so you
may change existing files where needed; list every change.

## Part 1 (small, do it first): mirror
```rust
impl Body {
    /// the mirror image of the body in the plane through `origin` with the normal
    /// `normal` (any length). Every kind of body.
    pub fn mirrored(&self, origin: Vec3, normal: Vec3) -> Result<Body, Refusal>;
}
```
A mirror turns the body inside out: face normals, the direction of loops, the hand of
arcs, ellipses and screw surfaces must all be put right, so that `check` is ok, the volume
is the same (positive), and the judge calls the STEP valid. A helix or twisted body
changes its hand. Where a kind of body cannot be mirrored correctly yet, refuse with
Unsupported and say which in the passport; prisms, bosses, pockets, holes, drilled and
bored bodies, tapered, revolved, chamfered bodies, bent sheets, trays and results of
`combine` must work.
Tests (tests/mirror.rs): for at least 12 bodies of different kinds: check ok, volume and
area equal, judge valid, centre of the mesh mirrored, mirroring twice gives the same
volume, area, face count and mesh points (to 1e-9) as the original; the M-shaped test:
an L profile prism mirrored in its long face and fused with itself (`combine` Fuse) gives
a T or U profile of the expected volume.

## Part 2: `combine` with round faces
`combine(a, b, how)` of block 9 accepts only bodies with flat faces. Extend it to bodies
that also have cylinders and cones (faces of prisms of circles and arcs, holes, bosses,
pockets, drilled and bored holes, revolved and tapered bodies, round chamfers), in these
positions (anything else: Unsupported, as now):
- a flat face against a cylinder or cone whose axis is SQUARE to it: the cut is a circle;
- a flat face against a cylinder whose axis is PARALLEL to it: the cut is two straight
  lines (or one when it touches: Touching);
- a flat face against a cylinder at any other angle: an ellipse (the edge kinds exist:
  Ellipse and EllipseArc);
- cylinder against cylinder, cone against cone or cylinder, when they have the SAME axis:
  circles; same axis and same radius over a stretch: coinciding faces (handle: merge or
  remove as the operation says);
- cylinder against cylinder with PARALLEL axes: straight lines.
Not in this block (Unsupported): crossing cylinders with different axes, a flat face
cutting a cone at an angle, screw surfaces.
The results must have exact surfaces (planes, cylinders, cones) and exact edges (lines,
circles, arcs, ellipses, elliptic arcs); faces of one surface that touch are merged into
one face; volume exact (say how: formula terms or exact integrals per face as the kernel
already does), `check`, `mesh` (watertight), `step` (judge valid), `face_at`.

Tests (tests/boolean_round.rs), every Ok: check ok, judge valid, volume against a formula
or against OpenCascade's own boolean as a black box:
1. plate 60x40x10 cut by an upright cylinder r 5 through it: equals `through_hole`
   (23214.6018); the same blind 6 deep from the top (23528.7611); fuse of plate and a
   cylinder standing on it r 8 h 20 (24000 + 4021.2386); common of plate and a cylinder
   r 8 from z = -5 to 30 (2010.6193).
2. a cylinder lying along x (r 6, from x = -10 to 70) at z = 5 cut out of the plate
   60x40x20 standing from z = 0: a round tunnel (volume by formula); the same cylinder
   half sunk into the top face (z = 20): a round groove (two straight lines on the top
   face; volume: half cylinder).
3. a tilted cylinder through the plate: equals `drill` (compare volume).
4. coaxial: a cylinder r 10 h 30 cut by a cylinder r 6 h 40 on the same axis: a tube;
   fused with a cylinder r 15 h 5 at its foot: a flanged tube; common of two coaxial
   cylinders of different radius and height; a `revolve` body (a stepped shaft) cut by a
   coaxial cone (`tapered` circle): a chamfer by turning; a cylinder with a coaxial
   V groove cut by a revolved triangle ring.
5. two cylinders side by side with parallel axes, overlapping (distance 12, radii 8):
   fuse (a lens-shaped prism volume by formula), common, cut.
6. a box cut by a prism with an arc in its outline (a slot with round ends) that sticks
   out on one side: volume by formula.
7. a plate with existing holes (`through_hole`, `drill`) fused with a boss block and cut
   by a box that passes through one of the holes.
8. the identities vol(a cut b) + vol(common) = vol(a) and vol(fuse) = vol(a) + vol(b) -
   vol(common) for 300 random pairs drawn from: boxes, upright cylinders, lying cylinders
   along x or y, coaxial pairs, all on a common grid AND at random places; compare each
   Ok volume with OpenCascade's boolean of the two STEP files for at least 100 of them;
   report the share of refusals by kind.
9. unsupported positions (crossing cylinders, tilted plane through a cone, a helix body):
   Unsupported, never a wrong body; 2000 random pairs: never a panic.
Write the STEP files of tests 1 to 7 to /tmp/b11/*.step.

## Hand in
Sources, tests, PASSPORT-boolean.md extended (what is supported, how round faces are split
and classified, how coinciding round faces are found, what is refused), the list of
changes to existing files, the judge lines with expected volumes. If Part 2 cannot be
finished completely, deliver the positions that are safely done, refuse the rest, and say
exactly which. Report honestly what does not work or what you doubt.
