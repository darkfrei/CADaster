## Changes

- Two spirals: the answer of `vase.make` / `vase.change`, `vase.list` and the panel say at which heights the two spirals lie on each other (there the wall has a level crease all round), and up to which twists there is none.
- Two spirals: `counter_round <mm>` rounds every crease between them, the level rings and the upright seams, in one step: one smooth wall in place of a union. In the panel: the field "Round creases, radius".
- A fillet or chamfer on a smooth rim with ONE sharp corner (a drop, a comma) no longer answers "the body of the part is not closed"; it says that the round would meet itself in that corner, which is not built.

## Guide

- A vase of two spirals of n equal lobes has a level crease wherever the two have turned 360/n against each other: 3 lobes with twist 90 counter 90 over 150 mm at the height 100. The answer says the heights.
- Two ways out: less twist (the answer says the limit, here 60 and 60), or `counter_round 3`.
- `counter_round` is the radius of the SHARPEST seam. Flatter creases get a larger one: the level ring at the waist is much softer than the seams.
- It needs a section without sharp corners (give a star or a polygon a `round`) that every ray from the axis meets once.
- Two vases that were made apart and fused take no `counter_round`: make them as one vase, `twist 90 counter 90`.

## Commands

| Heading | Command | What it does | Example |
|---|---|---|---|
| Vases | `vase.make ... counter_round <mm>` | two spirals: the creases between them rounded; the radius of the sharpest seam; 0: they stay | `vase.make section lobes 3 depth 9 height 150 radius_at 0 32 60 46 120 28 150 34 twist 90 counter 90 counter_round 3` |
| Vases | `vase.change ... counter_round <mm>` | the same for a vase that is there | `vase.change row "Vase.1" counter_round 3` |
| Vases | `vase:make { counter_round = 3, .. }` | in a code | `vase:make { section = {"lobes", count = 3, depth = 9}, height = 150, radius = 40, twist = 90, counter = 90, counter_round = 3 }` |

## Notes of the work (vase1)

Point 1 (a round along the rim of a vase) was dropped by the owner on 2026-12-29. What was found:

- `fillet radius 1 edge 15` on vase 51: the 14 edges of the rim are one smooth chain that is OPEN but ends in its own start, the tip. `lay` (fillet_general_lay.rs) then puts the new ends of both rounds into the same vertex, the use of the edges at that corner no longer fits (`insert_use`), and that came out as `BrokenModel`, which the app words as "not closed". Now `round_chain_once` and `cut_chain_once` refuse such a chain first, with `EdgesShareVertex`, and `BrokenModel` never leaves a fillet or chamfer of a body that has passed its check.
- What a rim with corners would take: both rounds go on past the corner and cut each other in a mitre; where the walls lean differently the deeper one goes on across the wall of the other. Nothing of it is in the tree.

Point 2: `two_spirals_rings` (two_spirals.rs) finds the equal parts of the section and all heights between foot and top at which the two have turned by a whole number of them against each other. A section without equal parts lies on itself only after 360 degrees.

Point 3: `vase_blended` (vase_blend.rs). Chosen: blending while the vase is made, not rounds laid on the fused body.
- Why: the wall of the union is r = max(a, b), the outer of the two radii at every angle and height. Taken softly, r = w ln(e^(a/w) + e^(b/w)), it is ONE smooth function. Rings, seams and the places where they cross need no case of their own (at a crossing a - b is a saddle and the blend is smooth there too). Rounds on the fused body would need a corner of four rounds at each such place and edges that die out at the peaks of the lobes, which the fillet refuses today.
- w comes from the radius: the least w with which no seam, in a level section, bends inwards sharper than asked, the bend of the walls themselves counted (at most twice the w of two straight walls: in a hollow that is nearly as sharp itself the radius asked is not quite reached).
- The wall is a cubic spline through a grid, four faces, held within 0.01 mm of the formula (measured between the grid lines).
- With a wall the hollow is made the same way from the section moved inwards.
- It is quicker than the union.
- The section grows at a crease by w ln 2 (at radius 3 on vase 61 1.52 mm, the answer says it), also at the foot, where the two sections lie on each other.
