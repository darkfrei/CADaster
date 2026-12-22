# One bend as a map: cuts and holes in the bend zone

Owner's question (2026-12-22): one bend; a cut on the bend at 90 degrees, a cut slightly
diagonal, the same cuts made in the flat pattern inside the bend zone; a round hole in the
flat pattern in every position relative to the bend zone, and folding it back; the same
for a bend that is not 90 degrees; can each of these surfaces be written down exactly; a
system for any bend, also when an edge is not square to the face of the sheet.

This file is the mathematics. It was checked numerically by a second party on 20 bends
(angles 30 to 180 degrees); the corrections found are worked in. The check, the survey of
how others do it and what our kernel has today are in `research-bend-practice.md`.

## 1. The model everybody uses

Sheet of thickness `t`, inner radius `r`, bend angle `theta` (0 = flat; any value, not
only 90 degrees). Flat coordinates: `u` across the bend line, `v` along it, `w` through
the thickness, `w = 0` on the face that becomes the inside of the bend.

One layer of the sheet keeps its length (the neutral layer), at `w = k*t`; `k` is the
K-factor, an empirical number (about 0.3 to 0.5). Its radius is `rn = r + k*t`. The strip
of the flat sheet that becomes the bend is `0 <= u <= L`, `L = theta * rn` (the bend
allowance). Lines through the thickness stay straight and point at the bend axis.

The map F from flat to folded, with the axis at `(x, z) = (0, -r)`, direction y:

    u < 0        : (x, y, z) = (u, v, w)                               fixed side
    0 <= u <= L  : phi = u / rn
                   x = (r + w) sin phi,  y = v,  z = -r + (r + w) cos phi
    u > L        : the fixed-side formula for (u - L, v, w), turned by theta about the axis

Back (folded to flat), inside the bend: `phi = atan2(x, z + r)`, `w = hypot(x, z + r) - r`,
`u = phi * rn`, `v = y`. Needs `r + k*t > 0` and `r + w > 0`. `w` counts from the face that is
inside THIS bend, so every bend stores which face that is. Both directions are closed formulas. So a shape given in one
state is defined exactly in the other; nothing is lost by folding and unfolding, however
often. What is NOT exact is the model itself against real metal (the K-factor hides
thinning and spring-back); every CAD system makes this same idealisation.

## 2. What flat shapes become in the bend zone

| in the flat pattern | in the folded part | exact in our kernel today | exact in STEP |
|---|---|---|---|
| face of the sheet, `w = c` | cylinder of radius `r + c` | yes | yes |
| wall along the bend, `u = c` | plane through the bend axis | yes | yes |
| wall square across the bend, `v = c` | plane `y = c`; its edges are arcs | yes | yes |
| wall diagonal across the bend, square to the sheet, `a*u + b*v = c` | a screw surface (helicoid) about the bend axis, pitch `-a*rn/b` per radian (`b` not 0); its edges are screw lines (helices) on the two cylinders | not yet: the screw surface and helix exist but only about the world Z axis | no: spline |
| round hole, axis square to the sheet | a surface of straight lines that all meet the bend axis at a right angle (a right conoid); each line is the image of one line of the hole wall | no | no: spline |
| any wall square to the sheet with outline `(u(s), v(s))` | the same kind: `x = rho sin(u(s)/rn)`, `y = v(s)`, `z = -r + rho cos(u(s)/rn)`, `rho` from `r` to `r + t` | no | no: spline |
| any other surface (inclined wall, countersink cone, chamfer) | its image under F; point and normal by closed formulas | no | no: spline |

"Yes" means the surface kind exists. Sheet pieces cannot have holes at all today, so even
row 3 still needs work in the sheet code. The first three rows are why a notch cut square across a bend, with sides along and across
the bend line, needs nothing new. A helicoid is the surface of a spiral staircase; a
conoid is the same idea with a step height that is not constant.

Edges on the sheet faces: an outline curve `(u(s), v(s))` on the face `w = c` becomes the
curve on the cylinder of radius `r + c` with angle `u(s)/rn` and height `v(s)`. In the
parameters of the cylinder (angle, height) it is the SAME curve, only scaled in the angle.
A circle of the flat pattern is an ellipse in the cylinder's parameters. STEP can carry a
curve given in the parameters of a surface (PCURVE); whether other programs read it well
has to be tested.

## 3. Three facts that follow and are easy to miss

1. Stretch. On the face `w = c` lengths across the bend are multiplied by
   `(r + c) / rn`: shorter on the inside, longer on the outside. A round hole made flat
   is not round on either face of the folded part; it is round only on the neutral layer.
2. Kink at the bend lines. Where an outline crosses `u = 0` or `u = L` at a slant, its
   direction jumps on every layer except the neutral one, because the stretch starts
   there at once (the angle differs from layer to layer). So an edge that crosses a bend line must be split there, and the wall
   is two (or three) faces that meet at an angle. Sizes: with `r = t = 2`, `k = 0.4`, a
   45 degree edge turns by about 9.5 degrees on the inside face and 10 on the outside.
3. Volume. F changes volume by `(r + w)/rn`; over the thickness that is
   `(r + t/2) / (r + k*t)` for walls square to the sheet, which is 1 only for `k = 0.5`. The folded model of the bend
   zone has slightly more material than the flat one (7 % in the example above). Mass
   should be taken from the flat pattern.

## 4. Positions of a round hole made in the flat pattern

    A  wholly on the fixed side or on the flange   stays a cylinder (moved rigidly)
    B  crosses one bend line                        2 faces: part cylinder, part conoid
    C  wholly inside the bend zone                  1 conoid face
    D  wider than the zone, crosses both lines      4 faces: a cylinder piece on each side and
                                                    two conoid pieces (the outline crosses each line twice)
    E  touches a bend line                          as A or C, with one edge point on the line

Folding back to flat gives the round cylinder again, exactly, in every case: the flat
shape is the stored truth and the folded one is its image.

## 5. Cuts made in the folded part

The other direction: a tool that is straight in the folded state.

- A plane `a*x + b*y + c*z = d` through the bend zone. Flat: on the face `w = c0` the
  outline is `b*v = d - a(r+c0) sin(u/rn) - c(-r + (r+c0) cos(u/rn))`, a sine wave. This
  is the known fact that a slanted cut of a tube unrolls into a sine curve.
- A hole drilled straight through the bend. Folded: cylinder meets cylinder at an angle; our
  kernel can only READ such edges from STEP, it cannot make them yet. Flat: the wall is NOT square to the sheet and the
  outline on the top face differs from the one on the bottom face.

Example (t = r = 2, 90 degrees, zone 4.40 mm wide): a 6 mm hole drilled radially through the
middle of the corner is 8.88 mm wide on the inner face of the flat pattern and 4.88 mm on
the outer.

Such a flat pattern cannot be cut by ordinary square cutting (bevel heads only do a
constant bevel).
The workshop needs one outline. The choices: the outline on one face, on the neutral
layer, the smallest common opening, or the largest (taken over all layers, not only the two faces). This is a setting of the flat
pattern, not of the model.

## 6. A system for any bend

One new kind of surface and one new kind of curve in the kernel: "the image of a flat
surface (curve) under the bend map". It stores the flat surface and the bend (axis,
`r`, `rn`, range of the angle). Point, normal and the way back are the closed formulas
of section 1. With the flat normal `(nu, nv, nw)` and the stretch `s = (r + w)/rn`, the
folded normal is `(nu/s) T + nv Y + nw N` (then made unit length); the derivative of F is:

    dF/du = ((r + w)/rn) * T(phi)     dF/dv = Y     dF/dw = N(phi)

with `T` the direction round the bend, `Y` the axis, `N` the radial direction.

- The flat body is the stored truth: an ordinary exact body inside the slab
  `0 <= w <= t`, with walls of any inclination.
- Folding: every face is split at the planes `u = 0` and `u = L` of each bend; pieces
  outside the zones are moved rigidly, pieces inside become mapped faces. Rows 1 to 3 of
  the table are recognised and become plain cylinders and planes.
- A feature made in the folded part is taken back into the flat body with the inverse
  map (a mapped surface too), so there is still one truth.
- Any angle, any radius, edges not square to the sheet, countersinks, chamfers: the same
  mechanism. Several bends: one map per zone; zones must not overlap. A hole across two separate zones
  (a Z bend) is split the same way; only overlapping zones (a corner) are refused.
- STEP: mapped faces go out as spline surfaces within a stated tolerance; inside the
  program they stay exact. Measured: the wall of a hole needs 2 x 7 control points
  (degree 5) for 0.001 mm and 2 x 13 for 0.000001 mm.
- The place of a hole on a bend depends on K. A hole is stored with the flat piece or
  the bend it belongs to, so that a change of K or radius does not move it relative to that.
- The diagonal cut uses the same mapped kind; the existing screw surface stays as it is.

This sharpens the decision in `spec-sheet-holes-on-bends.md` ("exact in the flat pattern,
splines in the model"): exact in both inside the program, splines only in exported files.
