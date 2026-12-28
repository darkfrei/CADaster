# Planes of sketches: how they should work

This widens stage 1 ("Plane") of docs/plan-sketching.md. In CADaster a sketch is its own plane: there is no separate
row for a plane. Checked on CADaster 0.0.99. How it is known: (run) tried, (docs), (code).

## The flow
1. **Make a sketch.** It is a see-through plane with a frame and its name. The plane goes on past the frame; the frame
   follows what is drawn. It may lie in a part, on a face, beside everything, or far away, at any slant.
2. **Put it where it belongs**, by pointing at things and typing at most one or two numbers.
3. **One sketch is open**: what is drawn goes into it. Open is not the same as selected: the view shows which is
   which, and each can change without the other.
4. **Draw.** Several outlines may lie on one sketch; helper lines beside them.
5. **Pull, cut, turn, loft.** The sketch stays and can be used again.
6. **Look after it**: open again, move, turn, copy, hide, delete, take a part of it into another sketch.

## Have and lack
| What | Today | How known |
|---|---|---|
| Sketch on XY, XZ, YZ | have | (run) `sketch xy` |
| On a flat face of a part, by double click, also a side face | have | (run) `new sketch Sketch.2 on a face of Part.1` |
| By a point and a normal or direction, in numbers | have | (run) `sketch origin 0 0 40 normal 0 0 1`; (docs) `direction`, `towards` |
| At a distance from a face or sketch, chosen by pointing | lack | (docs) only numbers |
| Through three clicked points; square to a sketch; along a face | lack | (docs) axes can only be typed |
| Move, turn, lay onto a world plane | have | (run) `place`, `turn`; (docs) `lay plane` |
| Empty sketch is seen: frame, name, size | have | (run) picture of `sketch xy` |
| Frame follows the drawing; margin is a setting | have | (run); (code) settings.rs `sketch.plane_*` |
| Click on the frame selects the sketch | lack | (run) click on the frame: `nothing selected` |
| Several outlines and crossing outlines on one sketch | have | (run) `regions`: 3 regions |
| Open another sketch: its line, its tree row | have | (code) app.rs; (docs) `activate row` |
| Copy a whole sketch | have | (run) `copy row`; it lies on the first one until moved |
| Copy and choose the new place in one go | lack | (run) as above |
| Copy only chosen lines into a new sketch | lack | (docs) no such command |
| Move the zero point, drawing stays | lack | (docs) command list |
| Several at once: parallel by step, around an axis by angle | lack | (docs) command list |
| Own colour, grid, frame size for one sketch | lack (name only) | (docs); settings are for all |
| One drawing used in several places, changed once | lack | (docs) "a sketch has no instances: copy it" |
| A picture under a sketch to draw over | lack (a mesh can be shown) | (docs) `stl.open` |
| The last used sketch comes back | not needed | (docs) a pull keeps the sketch |

## Where "workplane" and our "sketch" differ in substance
- **A workplane may be used up.** The owner's habit allows a plane to vanish after a cut, with a "bring back the last
  one" button. Ours is never thrown away: it is closed and stays in the tree. Keep ours.
- **Several outlines on one plane, and a plane with no drawing:** both work already. No difference.
- **Sharing:** one drawing on several planes, changed everywhere at once. We only copy. The largest real gap (P7).
- **Sets of planes** for a body through sections: a named group, moved and copied as one. We select the sketches for
  `loft` one by one. A folder of sketches that moves as one and can be lofted would be enough (P9).
- **Frame as a thing to pick:** a plane is picked by itself and then offers its tools. Ours is picked in the tree or by
  a line, not by the frame (P1).

## The works, in order
| # | Work | What the owner can do when it is done | Size |
|---|---|---|---|
| P1 | The sketch is a thing in the view: click its frame to select it, right click for Open, Pull, Move, Copy, Hide; open and selected look different. | pick an empty plane in the view and draw on it | S |
| P2 | Place by pointing: at a distance from a face or sketch (typed or dragged), through three points, through a point square to a direction or a sketch; "Next" makes one more with the same choices. | a plane 12 mm above this face, without reading coordinates | M |
| P3 | The same ways in Move, for a sketch that exists; keep or flip which way is up. | set a drawn sketch onto a slanted face | S |
| P4 | Move the zero point; the drawing stays. | measure from the corner that matters | S |
| P5 | Several at once: count and step (with a turn per step), or around an axis with an angle. | five sections of a hull in one go | S |
| P6 | Copy with a place; take chosen lines into a new sketch. | reuse half an outline somewhere else | S |
| P7 | One drawing in several places; change one, all follow; "make own" cuts the tie. | change a bolt pattern once | L |
| P8 | A picture on a sketch: move, turn, size by handles; set the scale by two points and a distance. | draw over a photo at true size | M |
| P9 | A folder of sketches that moves and copies as one; loft through it. | move a whole hull's sections together | S |
| P10 | Per sketch: colour, grid, frame; "copy these from that sketch". | tell planes apart at a glance | S |

P1 to P4 are worth doing soon; P5 to P10 fit stage S7 of the sketching plan.

## Not checked
- Placing a sketch with the tool Move in the window was not tried.
- Selecting a sketch whose frame lies over a body was not tried.
