## Changes

- Two spirals: `counter_round <mm>` now rounds only the LEVEL creases, the rings at the heights where the two spirals lie on each other. The upright seams stay as sharp as they were. `counter_round <mm> all` rounds the seams too, as 0.0.120 did.
- The answer says where the wall was changed: "that ring is rounded between z 84.1 and z 115.9, the upright seams stay sharp outside". `counter_band <mm>` makes that band higher or lower.
- In the panel the field "Crease radius" has the choice rings / all beside it.
- The band of a rounded ring has faces of its own, so it can be clicked. The scissors (Delete face, key Delete) on it take the rounding of THAT ring away and give the crease back. No step is made: the number of the vase changes, so undo and the file hold it. On another place of the wall of such a vase the scissors say how the rounding is taken away.
- `counter_left <height>`: the level crease nearest to that height stays as it is; this is what the scissors write.
- Vases in files of 0.0.120 stay what they are (all creases).

## Guide

- A ring at the waist disturbs, the seams please: `counter_round 3`. The larger the radius, the softer the ring and the higher the band in which the wall changes.
- Towards the ring the seams run out: at the ring itself they are gone (there they are gone without any rounding too), at the edge of the band they are as sharp as ever.
- A band ends half way to the next ring, and at the foot and the top.
- One ring of several is to stay: click its band and press Delete, or `counter_left 50`. `counter_left off` rounds all of them again. After the last band is deleted the vase is exactly the one without a rounding (`counter_round 0`).
- Where the two spirals have no ring inside, `counter_round 3` changes nothing and says so.

## Commands

| Heading | Command | What it does | Example |
|---|---|---|---|
| Vases | `vase.make ... counter_round <mm> [rings\|all]` | two spirals: the level creases rounded (rings, also when neither is said), or all of them | `vase.make section lobes 3 depth 9 height 150 radius_at 0 32 60 46 120 28 150 34 twist 90 counter 90 counter_round 3` |
| Vases | `... counter_where rings\|all` | the same choice as a name of its own; so it is written into the project | `vase.change row "Vase.1" counter_where all` |
| Vases | `... counter_band <mm>` | with rings: the height of the band round each ring; 0 or left out: as the radius takes it | `vase.change row "Vase.1" counter_band 50` |
| Vases | `vase:make { counter_round = 3, counter_where = "rings", counter_band = 50, .. }` | in a code | `vase:change { row = "Vase.1", counter_round = 3, counter_where = "all" }` |
| Vases | `... counter_left <height> ..\|off` | with rings: the level crease nearest to each height stays; off: none does | `vase.change row "Vase.1" counter_left 50` |
| Delete face | `delete face <n>` on the band of a rounded ring | the rounding of that ring goes, the crease is back; written as `vase.change .. counter_left <height>`, for the last ring `counter_round 0` | `delete face 9` |

## Notes of the work (vase2)

- The union of two spirals is r = (a + b) / 2 + |a - b| / 2, and near a ring |a - b| = |e| X: e the angle the two have turned from the ring, X the mean slope of the section between the two places. Only |e| has a corner in the height. In the band it gives way to a smooth curve that leaves |e| at the edge of the band with the same value, slope and bend. What that adds at the ring is laid over a mean slope of the section over a wider angle, so that it has no crease of its own at the joints of the arcs. The seams (X = 0) run out towards the ring.
- A width of the blend that falls to zero away from the ring (the plain idea) was not taken: a seam whose rounding goes to zero needs endlessly fine faces there. Here the seams are edges of the body from foot to top.
- The faces reach from seam to seam. At the edges of a band one fitted surface is cut in two by putting a knot in, which changes nothing of it. They are NOT the faces of the union: those are exact to 0.000001 mm, these lie within 0.005 mm of the formula. To glue in the very faces of the union the band would have to end in its arcs to 0.00001 mm, for which the fitted band is 500 times too coarse.
- The number: a ring gets as soft as `all` makes it with the same radius; the band is as high as that takes, 2 x 2.5 w / g (w the width of that blend, g the jump of the slope at the ring).
- Refused beside what `all` refuses: a section whose radius is one number over a stretch of the angle (an arc round the axis), or whose seams begin or end on the way up.
- Old files: a line of a file without `counter_where` is one of 0.0.120 and means all. What a person types gets `counter_where rings` written into it, a file that is read does not. In the form that keeps the numbers (inner form) three fields are added at the end with the old meaning as their start.
