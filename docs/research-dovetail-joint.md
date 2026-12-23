# A joint that shows the same dovetail in front and behind

Marks: [RAN] = the frozen program 0.0.71 or OpenCascade (OCP) did it; [MATH] = derived, checked by my numbers;
[WEB n] = source at the end; [GUESS] = not proven.

**Short answer.** The parts do not slide straight back. They slide **back and up at once**, along one slanted line (here
31 degrees). Blue carries four bosses: two at the front face, two at the back face, all falling to height 0 in the
middle of the depth. The faces between the parts are laid along the slanted line, so nothing catches. The joint was built today with
the frozen program: exact, with 0.2 mm clearance, and as a self-releasing variant. One boss is exactly one pull with an angle per
edge, so your idea of that pull fits this joint.

(picture: delivered to the owner as dovetail-joint.png)

Words used: *tail* = the wedge-shaped tongue (on Yellow), *socket* = the hole for it (in Blue), *neck* = the narrow part of
the tail, *floor* = the bottom of the socket, *ramp* = the sloping top of a boss, *wall* = the leaning side of the socket,
*lean* = angle of a face from the vertical, *draft* = the lean that `extrude ... angle` gives.

## 1. The geometry

### What is seen in the photos, and what I inferred
- Seen: Blue has a flat floor and a pair of bosses on each side; each pair forms a valley in the middle of the depth. The
  back bosses begin right at the floor. The outer side of Yellow is a pentagon with its point in the middle. The end of
  Yellow's tail is one flat face whose sides widen, jump narrower in the middle, and widen again.
- Inferred: the exact planes, that the valley reaches the floor, and the direction of sliding. Support for this: our Blue,
  built only from the formulas below, shows the same arrangement of faces. Sizes and angles of the original are [GUESS].

### The rule behind the whole family [MATH]
Let `d` be the direction in which Yellow leaves. Walk along any line parallel to `d`: you may change from blue to yellow
**once**, never back. Every joint that obeys this comes apart along `d`; every joint that breaks it is locked along `d`.

Axes: x to the right, y from front to back, z up. Block `L` deep, tail `h` high, `d = (0, 1, k)`: k mm up per mm back.

- Front and back must show the same outline D. Going from the front face to the back face, the front outline climbs by
  `k L`. The climbed outline must lie inside D again, or yellow would run into blue.
- With `k = 0` it does: the ordinary sliding dovetail, a straight rail. It *also* shows the same drawing on both faces, but
  it slides out both ways and has no trick.
- With a small climb it does not: the wide foot of the tail hits the neck. From `k L >= h` on it does again: the foot has
  climbed past the neck. Check (tail 24/16 wide, 12 high), area that sticks out, by climb: 0 mm: 0; 3: 18; 6: 24;
  11.9: 0.79; 12: 0; 15: 0 mm2.
- So the slope is **0, or at least h/L, and nothing between**.

### The form in the photos (valley in the middle)
Half depth `R = L/2`, floor at `zf`, half width of the tail `b` at the floor and `n` at the neck, `s = (b-n)/h`.
- Ramps: `z = zf + m |y|`, with `m = h/R`. Full height at both faces, zero in the middle.
- Walls: `|x| = b - s (z-zf) + T (y - y0)`, with `y0` the front face for the front half and the back face for the back half.
  The two halves have the same walls, only moved by R; that is the jump in the tail.
- Why the drawing is the same: at `y = y0` the T term is 0 and the ramp is at full height, on both faces. No other condition is needed.
- Allowed slopes of the slide: `m <= k <= T/s` (the back ramps give the lower limit, the walls the upper).

| free to choose | follows |
|---|---|
| L, h, b, n (the drawing), the floor zf | `s`, `m = h/R`, slide angle `atan(m)` |
| `T >= s m` (how fast the walls spread) | the range of slide angles; `T = s m` leaves exactly ONE direction |
| where the valley lies (middle here) | a valley at depth c needs slope `h/(L-c)`; derived, not built |

Room: the tail is `b + T R` wide (half) at the middle of the front half and `b - T R` at the middle of the back half; the first must
stay inside the block, the second above 0.

Our numbers: L 40, h 12, zf 14, b 12, n 8, so m = 0.6, slide angle 30.96 degrees, s = 1/3, T = 0.2.

## 2. Built and proven

`exact.txt` is the command file (written by `gen.py`, run by `run.sh`), `exact.log` the answers. In short:
1. Blue: a box 26 high; a triangular prism cuts the two ramps out.
2. Each half of the socket: a trapezoid drawn on a plane square to the slide, pulled 75 mm, `common` with a box so that it
   ends at the floor and at the middle. Both cut Blue.
3. Yellow: the whole block, `cut row Yellow by Blue`.

No boolean was refused, although many faces lie in one plane and edges fall on edges. [RAN]

| proof | exact (gap 0) | tapered (T 0.3, gap 0) | clearance 0.2 |
|---|---|---|---|
| (a) valid, one solid each (OCP) | yes, 14 + 14 faces | yes, 14 + 14 | yes, 14 + 16 |
| (b) Blue + Yellow, mm3 | 26880 + 37120 = **64000** | 26880 + 37120 = 64000 | 63705.7 |
| (c) common when assembled (OCP) | 0 | 0 | 0 |
| (d) 10 steps of 2 mm back along the slide | 0 at every step | 0 (slope 0.75) | 0 |
| then straight up by 1, 5, 20 mm | 0 | 0 | 0 |
| (d) 1 mm along the 26 axis and diagonal directions | clash in all 26, 38.6 mm3 or more | clash in all 26, 9.6 or more | clash in 25; free along (0,1,1) |
| backwards along the slide | clash 802 mm3 | 936 | 719 |
| (e) corners of front and back outline | **identical** | identical | identical |

- (c) in the program: `common row Yellow with Blue` -> `! nothing would be left of the part` (`exact-common.log`). After
  steps 1, 5 and 10 along the slide: the same answer. Moved 2 mm straight back: `! the part would fall into separate
  pieces`, so there is a clash. [RAN]
- Locked, stronger than samples: I asked a linear program for every small move AND turn that no contact face forbids. For the
  exact joint the only freedom is (0, 1, 0.6); no sideways move, no turn. [MATH]
- (e) Yellow's corners in x z on both faces: (-20,26) (-20,40) (20,40) (20,26) (8,26) (12,14) (-12,14) (-8,26). Seen
  from outside the back is mirrored, and the drawing is symmetric, so it looks the same too.
- After 20 mm back and 12 mm up the parts are free of each other. Yellow leaves in one direction only; nothing but friction
  or gravity holds it against that. A pin or a small snap would lock it.

`step` and `stl` write a part in ITS OWN coordinates (those of its first sketch). My first Blue began with a sketch on
the YZ plane, so its STEP file did not fit Yellow's. Starting both parts with a sketch on XY cured it.

## 3. Printing

**Pose.** Blue as it stands; Yellow turned over (180 degrees about x) in the slicer. The largest overhang is **18.1 degrees**
from the vertical, on the walls, for both. [RAN: `measure lean`; for Yellow its "inwards" value, because it is turned over.]
No supports. The drawing is clear of the first layer, so a squashed first layer does not touch it.

**Clearance.** One number, measured square to the faces, taken off Yellow only (`gen.py gap=0.2`):

| faces | gap | why |
|---|---|---|
| 4 walls, 2 back ramps | gap | in the exact joint they rub along the whole slide |
| 2 front ramps | gap | they open at once and could be 0, but then two pairs of faces compete to be the stop |
| floor | 0 | the seat: opens at once, sets the height |

- With 0.2 the drawing shows a line of 0.21 mm beside the tail (level) and 0.23 mm under the shoulders (upright). [MATH]
- Play when seated: x +-0.21, y +-0.39, up 0.64 mm. More than 0.2, because slanted faces let go slowly. [MATH]
- The ramps are printed as stairs. With 0.2 mm layers a stair stands up to about 0.09 mm out of the plane on each part, together
  0.17, just under the gap. With 0.12 mm layers it is 0.10. [MATH, assumes a perfect printer] Print the ramps in thin layers.

**"Exactly on each other" in plastic.** The tapered variant (`T > s m`) is the honest way: every sliding face opens as soon as
Yellow moves, like a cone in a cone, so the parts can be pushed together until they touch. The price: too much
plastic stops the joint early along the slide. For 0.1 mm of excess: 2.9 mm early at T 0.25, 1.5 mm at T 0.3, 1.0 mm at
T 0.35. [MATH] So a taper does not replace the clearance; it only allows a smaller one. My proposal for the first print:
T 0.3 with gap 0.1, against T 0.2 with gap 0.2. The first pair was not built, and nothing was printed: [GUESS].

## 4. The tool

### (a) The pull with an angle per edge
**What it builds.** Each line of the outline carries a plane with its own lean. At height z line i has moved inward by
`z tan(a_i)`. A corner lies where its two moved lines cross, so it moves along a straight line at a constant speed. Hence
all side faces stay flat and all upright edges are straight lines; no new kind of surface is needed. [MATH]

**When it breaks.** The length of a line changes evenly with z, so each line has a height at which it is gone.
- The first such height lies above the pull: ordinary body with a top face.
- It lies below: refuse and name the line and the height. (Going on would need the roof algorithm that joins the
  neighbours, the "straight skeleton"; not needed here.)
- It lies exactly at the top: the top shrinks to a line or a point. **This is the case of the photo.**
- Two neighbours in one straight line with different leans have no crossing: refuse.
- Outlines that are not convex can also run into a line that is no neighbour: test the top outline for crossing itself.

**Check.** Our back boss: outline (8,0) (20,0) (20,20) (12,20), height 12, leans 59.0362, 0, 0, -18.1005 degrees (minus =
outward). Prototype `peredge.py`: the top is exactly the line (8,20)-(20,20); volume 1280 mm3. Front boss: the same leans,
960 mm3. Base 22400 + 2 x 1280 + 2 x 960 = **26880 = Blue**. [MATH] So Blue is a box and four such pulls.

**A trap.** Degrees do not hit that line: 59.04 degrees over 12 mm reaches 20.003 instead of 20, and the top would cross
itself. So a second way of saying it is needed: the distance.

**The command (proposal).** The program calls the sides of an outline *lines* and numbers them from 0, so:

    extrude height 12 angle 0 lean 59 line 0 lean -18.1 line 3
    extrude height 12 angle 0 reach 20 line 0 lean -18.1 line 3

`angle` stays the value for all lines not named; `reach` = how many mm the line has moved at the top. Today: [RAN]
- `extrude height 12 angle 59.036 edge 0` -> `! extrude: edge is not a name this command knows. Names of extrude: height,
  angle, twist, add, cut, new, regions, region, outline, hole, run, inner. ...`
- `... angle 0 angle 59 line 0` -> `! extrude: angle is given twice. ...` (hence a new word `lean`)
- the same angle for all: `extrude height 12 angle 59.036` -> `! Boss.1: refused: the angle is too large: the small end would vanish`

**What the kernel needs.** `taper.rs` already has nearly everything: `leaning_walls` takes any lower and upper path and makes
the planes from the points. New beside it (what is in use is not edited): an `offset` with one distance per side, and a
body whose top is a line or a point (vertices melted, faces without a top edge). Lines only, no arcs, as with the draft today.
A sketch on a face goes through `boss_tapered` / `pocket_tapered`: a second small step.

### (b) `joint`: one block, a drawn outline, two parts

    joint row Block outline 0 depth y gap 0.2 taper 0.3 names Blue Yellow

It does what `gen.py` does: skewed prisms, ramps, `cut`, `common`. No new mathematics in the kernel; the clearance is
the distance by which the planes are moved.

It takes more than dovetails. Rule: front half = the outline smeared upward by the climb so far; back half = the blue of the back face
shifted down along the slide. In a bitmap test (0.1 mm cells) dovetail, T slot, round puzzle knob and two different tails
all came apart without a collision and showed the same front and back; a control outline with blue above it failed, as it must.
(`anyoutline.py`; my first version of that rule was wrong and the test caught it.) [MATH] Round outlines were not built as solids.

### Compared
| | pull per edge | `joint` |
|---|---|---|
| new kernel mathematics | a little | none |
| size of the work | smaller | larger: command, tree row, panel, checks of the outline |
| gives | one-sided wedges, ribs, casting drafts, feet, this boss | the finished pair, for many outlines |
| clearance | by hand, line by line | one number |
| editing later | a step of the part | both parts must follow one source |

**My choice: the pull first**, because it is smaller and useful everywhere. It does not by itself give the second part
with clearance; for this puzzle `joint` is what saves the work. Both are worth having.

## 5. Relatives

"Without support" is for the pose named, from the geometry, not printed. [GUESS] unless marked.

| name | slides | drawing | without support |
|---|---|---|---|
| this joint | back and up, `atan(2h/L)` | same on two opposite faces | yes, 18 degrees [RAN] |
| sliding dovetail | straight, both ways; often tapered so that it tightens [WEB 1] | same on two opposite faces | yes, tail up |
| rising dovetail | on a slope, rising until flush [WEB 2] | on the visible face | yes |
| corner-to-corner double dovetail | along the diagonal; two diagonal tails [WEB 2] [WEB 3] | same on all four sides | yes, rails up |
| stopped sliding dovetail | straight, against an end [WEB 1] | on one face only | yes |
| puzzle knob joint (flat panels) | straight up | on top | yes, flat |
| keyhole / bayonet for housings | in, then sideways or turn | hidden | short bridges |

For printed housings the tapered sliding dovetail and the diagonal double dovetail look most useful: long guidance, one stop.

## 6. First three steps

1. **Pull with a lean per line, top face stays a face.** Kernel function beside `tapered`, and the words `lean ... line`.
   Proof: rectangle 20 x 20, height 10, `lean 45 line 0`: 3000 mm3, 6 faces, valid in OCP; with one lean for all lines the same
   body as `angle`.
2. **Top that shrinks to a line or point, `reach`, and pulls on a face.** Proof: the back boss is 1280 mm3 with 5
   faces; box plus four pulls gives Blue: 26880 mm3, 14 faces, and `cut` gives Yellow: 37120.
3. **`joint` for a symmetric dovetail**, with gap and taper. Proof: it makes the same numbers as the table in part 2, and
   the owner prints the two STL files and pushes them together.

Before step 1 the owner can print `gap02-blue.stl` and `gap02-yellow.stl` (turned over): this tests the joint without new code.

## Found on the way: a fault in the program
`sketch origin 0 0 5 normal 0 -0.5 0.8660254` without axes keeps `y_axis 0 1 0`, which is not square to the normal.
A 10 x 10 square pulled 5 then stands **skewed** in the program (`edges`: corner (0,10,5)), its true volume would be 433,
the answer says 500, and `stepall` writes a straight box with that corner at (0, 8.66, 10). The screen and the export disagree. [RAN]
Way round: always give `x_axis` and `y_axis`. Cure: make the axes square to the normal, or refuse.

## Files
`gen.py`, `run.sh` (build), `check.py` (OCP), `peredge.py`, `anyoutline.py` (numbers); `*.log` their answers;
`exact`, `taper`, `gap02`: `.txt` commands, `.log`, `-blue` and `-yellow` as `.step` and `.stl`; `pictures.png`.

## Sources
- [WEB 1] https://en.wikipedia.org/wiki/Dovetail
- [WEB 2] https://popularwoodworking.com/techniques/impossible-dovetails
- [WEB 3] https://www.mentalfloss.com/fun/toys/watch-impossible-object-dovetail-cube-puzzle (a cube with dovetails on four sides that opens along a diagonal)

I read these through a page reader that summarises; none of them gives angles, and none describes exactly the form in the photos.
