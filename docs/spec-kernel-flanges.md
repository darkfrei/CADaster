# cadaster-kernel, block 12: a sheet with flanges bent on chosen sides (`folded`, `develop`)

Clean room, as the earlier blocks: work from this text and from the crate itself (your
working copy is /home/claude/work/kernel-b12; the earlier specs are in
/home/claude/cadaster/docs/spec-kernel-*.md). Do NOT open /home/claude/ref, /home/claude/exp,
~/.cargo/registry, the other crates of this project, or any CAD kernel source, and do not
search the web for kernel source. Textbook geometry is fine.
The judge is `python3 /home/claude/cadaster/tools/check_step.py file.step | grep -a solids`
(give it an existing file; OpenCascade for python is the module `OCP` if you want your own
black-box checks).

The rule holds: the API only grows; every existing test stays green (155 now); no
dependencies; `#![forbid(unsafe_code)]`; refuse what you cannot build correctly; never
panic. Put your code into the NEW file src/folded.rs (helpers in src/folded_*.rs), tests
into tests/folded.rs, passport text into PASSPORT-folded.md; in the existing files add only
what you need (`mod` and `pub use` lines, new refusal arms if really needed) and list every
such change.

## Why
The project owner wants to choose for EVERY side of a sheet metal plate on its own whether
it is bent, how far and by which angle, and to bend the bent wall once more (a Z shape: a
wall and an upper rim). Example of his: a plate 2000 x 400, sheet 4 mm; the short left side
raised by 60 degrees to a height of 250 with a rim of 50 on top; the long front side raised
by 70 degrees, also with a rim; the long back side raised by 90 degrees; the right side
flat. The side ends of the walls are cut obliquely so that neighbours stand 0.2 mm apart
after bending. The program above the kernel works out those oblique cuts; the kernel gets
every flat piece as a polygon and builds the folded body and the flat blank.

A real sheet is cut flat and square to its surface, then bent. So the body is described by
its FLAT pieces: each flat piece is a polygon of the sheet (a prism as thick as the sheet,
its cut sides square to its surface), and between a piece and its child lies a bend: a
rectangle of the flat sheet rolled to a part of a cylinder. No oblique cut ever crosses a
bend, so the body has only flat faces, parts of cylinders, straight edges and arcs of
circles (edge and surface kinds the crate has already).

## New types and functions
```rust
/// a flat piece bent up from a side of its parent piece (the plate, or another flange)
#[derive(Clone, Debug, PartialEq)]
pub struct Flange {
    /// the side of the parent polygon it grows from: from point `side` to the next point
    pub side: usize,
    /// the bend runs along that side from `from` to `to`, mm from the first point of the
    /// side (0 <= from < to <= length of the side)
    pub from: f64,
    pub to: f64,
    /// degrees, 0 < |angle| < 180: above 0 the sheet is bent towards its UPPER face,
    /// below 0 towards its lower face
    pub angle: f64,
    /// the inside radius of the bend, > 0
    pub radius: f64,
    /// the flat piece after the bend, a closed simple polygon in (s, w): s runs along the
    /// parent side from its first point (the same s as `from` and `to`), w runs along the
    /// sheet away from the END of the bend. It must have ONE whole side that is exactly
    /// the segment (from, 0)-(to, 0) (in either direction); every other point has w > 0.
    /// The polygon may be wider or narrower than the bend elsewhere, and may be given
    /// clockwise or counter-clockwise.
    pub outline: Vec<[f64; 2]>,
    /// flanges of this piece: `side` counts the sides of `outline` as given
    pub flanges: Vec<Flange>,
}

/// the folded body. `base` is the plate: a closed simple polygon in the plane z = 0 (either
/// direction), the sheet lies between z = 0 (lower face) and z = thickness (upper face).
pub fn folded(base: &[[f64; 2]], thickness: f64, flanges: &[Flange]) -> Result<Body, Refusal>;

/// the flat blank the body is cut from
#[derive(Clone, Debug, PartialEq)]
pub struct Blank {
    /// the outer outline, counter-clockwise, in the coordinates of the plate
    pub outline: Vec<[f64; 2]>,
    /// the bend lines (the middle line of every bend zone): from, to, the angle of the bend
    pub bends: Vec<([f64; 2], [f64; 2], f64)>,
}
/// `k`: where the fibre that keeps its length lies, from the inside of the bend, as a part
/// of the thickness (0 < k <= 1): a bend of angle a (radians) takes a strip of the flat
/// sheet that is |a| (radius + k thickness) wide.
pub fn develop(base: &[[f64; 2]], thickness: f64, flanges: &[Flange], k: f64) -> Result<Blank, Refusal>;
```

### The geometry, exactly
A flat piece has an upper and a lower face; for the plate the upper face is z = thickness.
Through a bend the upper face of the parent goes over smoothly into the upper face of the
child (the sheet is not turned over).

Take a side of a parent piece: `e` is the unit vector along it (from its first point), `o`
is the unit vector in the plane of the piece, square to the side, pointing AWAY from the
inside of the polygon, `n` is the unit normal of the piece on the side of its upper face.
The points of the side at s between `from` and `to`, through the whole thickness, are the
start of the bend (a rectangle (to - from) x thickness, square to `o`).
- angle > 0: the axis of the bend is parallel to `e` and lies `radius` above the upper face
  over the side (through side point + (thickness + radius) n - for the plate; in general:
  upper face point + radius n). The rectangle is turned around it by the angle so that it
  moves outward and up: the upper face of the sheet is the inside of the bend (radius
  `radius`), the lower face the outside (radius + thickness).
- angle < 0: the axis lies `radius` below the lower face; the lower face is the inside.
After the turn the rectangle is the start of the child piece: there the child has w = 0;
its direction w is `o` turned by the angle, its upper normal is `n` turned by the angle,
its s direction is `e` and s keeps its value. The child is the prism of `outline` there,
between its lower and upper face. Its flanges are placed the same way from its own sides
(with `e` along the side of `outline` as given, `o` away from the inside of `outline`).

The result is ONE solid: plate, bends and pieces are joined without faces inside; faces
that lie in one plane (or on one cylinder) and touch along an edge are ONE face, edges
inside a smooth face do not exist (if you cannot merge some case, say so in the passport,
but the body must be valid). Where a bend is shorter than the side it grows from, the rest
of the side keeps its cut face; where the child polygon is wider than the bend, its side
at w = 0 outside the bend is a free cut face.

### Refusals
NotFinite; NotPositive (thickness, radius, to <= from, k out of range); the outline
refusals of `prism` for `base` and every `outline` (fewer than 3 points, self-crossing,
zero area ...); `Unsupported` for a side number out of range, from/to outside the side,
an angle of 0 or |angle| >= 180, an outline without the side (from, 0)-(to, 0) or with
another point at w <= 0, two flanges of one piece whose bends share more than a point of
a side; `SelfOverlap` when any two parts of the folded body (pieces, bends) run into each
other or touch anywhere but at their joint (two parts that only come NEAR each other, like
neighbouring walls 0.2 mm apart, are fine). The overlap test must be reliable: a wrong
"fine" gives a broken body, so when in doubt refuse. `develop` refuses with `SelfOverlap`
when the flat pieces and bend strips would overlap in the blank, and builds nothing 3D
(a body may fold fine and still have no flat blank, and the other way round: `develop`
does not test the folded state).

### What must work on the result
`check`; `volume` exact: thickness x (area of base + areas of all outlines) + for every
bend |a| (radius + thickness / 2) x thickness x (to - from), a in radians; `area` exact;
`mesh` watertight with the chord error as elsewhere; `step` (judge: valid, ONE solid);
`face_at` on flat faces; `drill` and `bore` through a flat piece away from its edges
(should work, the faces are flat; say in the passport what does not); `placed`; `combine`
with flat bodies only if it is correct, else it must refuse as before.
`develop`: the plate stays where it is; every bend strip is a rectangle
(to - from) x |a| (radius + k thickness) outward from its side, the child polygon follows
it (its w = 0 on the far side of the strip), and so on; `outline` is the union of all of
them as ONE polygon without holes (refuse `Unsupported` if the union has a hole or is not
one piece - it cannot be when the input is right); points in one line on a joint are
dropped. The area of the blank = area of base + outlines + strips, test it.

## Tests (tests/folded.rs), each Ok case judged (valid, 1 solid, volume = formula to 1e-6 relative)
1. Plate 100 x 60, t 2; one flange on the whole side 0 (from 0 to 100), angle 90, radius 2,
   outline the rectangle 100 x 30. Also with angle 60, 120, -90, and with from 20 to 80
   (outline 60 x 30 and outline a trapezoid (20,0) (80,0) (95,30) (5,30)).
2. A Z flange: as 1 with angle 60, and on the far side of the outline a flange of angle -60,
   radius 2, outline 100 x 15: its upper face must be parallel to the plate (test the
   normal), at the height you compute by hand.
3. Flanges on all four sides of the plate, 90 degrees, each from 6 to (length - 6), outlines
   rectangles 25 high: an open box with relief at the corners.
4. The owner's shape with square ends: plate 2000 x 400, t 4, radius 10; side toward -x
   (the short one at x = 0): angle 60, from 20 to 380, wall rectangle 250 long, on its far
   side a rim: angle -60, outline 50 long; the long side at y = 0: angle 70, from 30 to
   1980, wall 240, rim angle -70, 50; the long side at y = 400: angle 90, from 30 to 1980,
   wall 240. Must build (the walls do not reach each other).
5. Two neighbouring walls that run into each other: plate 100 x 100, t 2, sides 0 and 1,
   90 degrees, radius 2, full length, outlines 100 x 30: SelfOverlap (the bends collide at
   the corner). The same with from 6 / to 94: Ok. The same with outlines widened by
   trapezoids until they collide above the bends: SelfOverlap; with the trapezoids 0.2 mm
   short of each other: Ok.
6. Every refusal named above, one test each; never a panic on random junk (a random test
   with 2000 inputs: random plates, 0 to 4 flanges with random sides, spans, angles from
   -170 to 170, rectangular outlines, sometimes a second level; every Ok result must pass
   `check`, have the formula volume, and 20 of them go to the judge).
7. `develop`: for cases 1 to 4 the area formula, the bend lines (count, length, angle), k
   0.33 and 0.5; case 2: the total developed length across = 60 + strip + 30 + strip + 15
   by hand; a case that folds but overlaps flat: plate 100 x 100, walls 60 high on sides 0
   and 1, angle 90, each widened towards the common corner so that the flat pieces overlap
   in the blank but clear each other when standing: `folded` Ok, `develop` SelfOverlap.
8. `drill` through the middle of the wall of case 1 (square to the wall) and through the
   plate: volumes by formula, judged; or the documented refusal.

## Report
What you built, the test count, the full list of changes to existing files, every case
you refuse and why, what you could not do. Honest numbers only: if a test fails, say so.

## Corrections found while building

- The builder refuses an outline that is wider than the bend at w = 0 (every point but the joint side must have w > 0), although the introduction says it may be wider.
