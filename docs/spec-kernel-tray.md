# cadaster-kernel, block 10: a tray folded from one sheet (`tray`: a mitred frame with a floor)

Clean room, as the earlier blocks: work from this text and from the crate itself (your
working copy is /home/claude/work/kernel-b10; the earlier specs are in
/home/claude/cadaster/docs/spec-kernel-*.md). Do NOT open /home/claude/ref, /home/claude/exp,
~/.cargo/registry, the other crates of this project, or any CAD kernel source, and do not
search the web for kernel source. Textbook geometry is fine.
The judge is `python3 /home/claude/cadaster/tools/check_step.py file.step | grep -a solids`
(give it an existing file; OpenCascade for python is the module `OCP` if you want your own
black-box checks).

The rule holds: the API only grows; every existing test stays green (145 now); no
dependencies; `#![forbid(unsafe_code)]`; refuse what you cannot build correctly; never
panic. Put your code into the NEW file src/tray.rs (helpers in src/tray_*.rs), tests into
tests/tray.rs, passport text into PASSPORT-tray.md; in the existing files add only what
you need (new edge kind arms, `mod` and `pub use` lines) and list every such change.

## Why
The project owner folds a box from ONE sheet: a rectangular floor, and on each of its four
sides the sheet is bent up (inside radius 10 mm, sheet 4 mm, wall angles 60, 70, 80, 90
degrees; the upper rims may be bent outward again). Neighbouring walls must MEET after
bending, also on the rounded bend: no gap, no overlap at the corners.

All four sides have the same cross-section, so the walls meet in the vertical planes
through the corners of the floor along its diagonals of 45 degrees (mitre planes). The body
is: the cross-section carried along each side of the rectangle, each piece cut at both ends
by the mitre planes, the four pieces and the floor being ONE solid (no faces inside).

## New function
```rust
/// a tray: `section` is the closed cross-section of one side in the plane (u, v): u points
/// OUTWARD, square to the side, measured from the side of the rectangle; v is up (z).
/// The rectangle is [0, width] x [0, depth] in z = 0. The section is a closed outline of
/// lines and arcs (`Outline::Path` or `Outline::Bent`); its part with the smallest u must
/// be ONE straight vertical side (the cut end of the sheet towards the middle), at
/// u = u0 with -min(width, depth)/2 < u0 <= 0. With `floor` the rectangle inside
/// (the points farther than |u0| from every side) is filled with a plate between the two
/// v of that vertical side, and floor and sides are one body without a seam: faces that
/// lie in one plane and touch are ONE face. Without `floor` the vertical side stays an
/// inner wall (a frame).
pub fn tray(width: f64, depth: f64, section: &Outline, floor: bool) -> Result<Body, Refusal>;
```
Geometry of one side piece: a point (u, v) of the section, on the side y = 0 (from x = 0 to
x = width, outward = -y), is carried along x from x = -u to x = width + u (longer outside
the rectangle, shorter inside): the mitre planes are x = y and x + y = width there.
Likewise for the other three sides. A straight side of the section sweeps a flat face (a
trapezoid); an arc sweeps a part of a cylinder whose two ends are cut by the mitre planes:
these cut curves are arcs of ELLIPSES (a new edge kind: an elliptic arc; in STEP a trimmed
exact ELLIPSE). Where the cylinder of one side meets the cylinder of the neighbour side
(same radius, axes square to each other) the common edge is that elliptic arc; where flat
faces meet, a straight mitre line. Edges that lie inside one smooth surface (between two
coplanar flat pieces of the floor) do not exist.
Refuse: NotFinite, NotPositive (width, depth <= 0), the outline refusals of `prism` for the
section, `Unsupported` when the smallest-u part is not one vertical straight side or u0
is out of range, `SelfOverlap` when the section reaches inward beyond the middle
(u < -min(width, depth)/2) or two sides would run into each other.

Everything must work on the result: `check`, `volume` (exact: for each side piece the
integral over the section of (side length + 2u) = area x (side length + 2 x u of the
centroid of the section); the floor plate adds (width + 2 u0)(depth + 2 u0) x its
thickness; arcs of the section exact), `area` (exact where you can, else numeric to 1e-9,
say how), `mesh` (watertight, chord error as elsewhere, the elliptic arcs in
`Mesh::edges`), `step` (judge: valid, one solid), `face_at` on the flat faces. `drill` and
`bore` through the floor and through a wall away from the corners: should work (the faces
are flat); `boss`, `pocket`: do if correct, else Unsupported.

## Tests (tests/tray.rs), each Ok case judged
Sections are given as (u, v) points; "bent sheet section" means: the sheet of thickness t
whose LOWER/OUTER face follows the chain of lines given, corners rounded with inside
radius r (so the outer radius is r + t): build it as an `Outline::Bent` in the test with a
small helper (lines and arcs; compare `tests/arcs.rs` for how the L sheet of block 4 is
written).
1. a frame of a plain rectangle: section (0,0) (5,0) (5,30) (0,30), width 100, depth 60,
   no floor: a rectangular tube with mitred corners that vanish: volume
   (110 x 70 - 100 x 60) x 30 = 51000, 10 faces (outer 4, inner 4, top, bottom: coplanar
   and cocylindrical pieces merged). With floor and section (-10,0) (5,0) (5,30) (0,30)
   (0,4) (-10,4): an open box, wall 5, floor 4: volume by formula, the floor top is ONE
   face, the bottom is ONE face.
2. THE BOX: sheet t = 4, inside radius r = 10, wall bent up by 90 degrees, wall length
   such that the wall top is at v = 50; section starting at u0 = -20; width 200,
   depth 120, floor: judge valid, volume by the formula above; the corner seams are
   elliptic arcs; count faces and say the number.
3. the same with wall angles 60, 70 and 80 degrees (the wall leans outward: bend angle
   less than 90), and one with a second bend: the rim bent outward to horizontal again
   (bend back by the same angle, rim length 15): valid, volume by formula.
4. mating at the corner, measured: sample 50 points on the elliptic seam and on the mitre
   lines of test 2 and 3: each lies on both neighbouring cylinders / planes within 1e-9;
   and the mesh is watertight at chords 0.5, 0.05, 0.01.
5. a square tray (width = depth) with u0 = -width/2: the side pieces meet in the middle,
   with floor: the floor is still one face (the middle plate has size 0): volume by formula.
   u0 = -width/2 - 1: SelfOverlap.
6. refusals: section whose smallest u is an arc or two segments; width 0; NaN.
7. `drill` through the floor at the middle and through the middle of one wall of test 2:
   volumes by formula. `face_at` on floor and wall.
8. random: 200 trays (random sizes, angles 30 to 120, radii, one or two bends): never a
   panic; every Ok has check() ok, volume = formula, watertight mesh.
Write STEP files of tests 2 and 3 (four angles, and the rim one) to /tmp/b10/*.step.

## Hand in
src/tray*.rs, tests/tray.rs, PASSPORT-tray.md, the list of changes to existing files, the
judge lines with expected volumes. Report honestly what does not work or what you doubt.
