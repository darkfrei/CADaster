# Sketching: how it should work, and the order of building it

Written by the lead on 2026-12-28, on the owner's order ("study this, make a plan for making sketches like these").
Sources: the owner's words of 2026-12-27 and 2026-12-28, and a private study of how a program he knows well does it
(eight pages read through a summarising tool, so details may be missing; the references stay private, everything
here is in our own words). "Have" was checked in the code and the lists of 0.0.99 unless it says otherwise.

## The flow a person follows
1. **A plane.** A see-through, endless plane; everything flat is drawn on one. Several planes; one is the current one.
2. **Helper geometry.** Endless helper lines and helper circles as a scaffold: they catch the mouse, they are no part
   of the body.
3. **Real geometry**, by one button per kind (Point, Line, Circle, Arc ...), each with its WAYS (two points, level,
   parallel, tangent ...). A way asks for its points one after the other.
4. **The guide while drawing.** While a piece hangs on the mouse the program shows its numbers at the cursor, shows
   what the point will catch, and takes typed numbers at any moment. This is what makes drawing exact AND pleasant.
5. **The check.** An outline that cannot become a body is refused with marks at the very places that are wrong.
6. **Into 3D:** pull, turn, cut, with the regions the person picks.

## Have and lack, stage by stage
| Stage | We have | We lack |
|---|---|---|
| 1 Plane | a sketch is its own plane; on a face, by point and direction; the open sketch is named above the view | several planes at once by count and step; moving the zero point; properties of a plane; "the plane used last" |
| 2 Helpers | endless helper lines: through a point in a direction, parallel, square, at an angle, level, upright, centre lines; any drawn line or circle can be made a helper (`aux`) | helper circles and helper points (the buttons say "not built"); series from several typed values; common tangent; halving lines |
| 3 Real geometry | Line with 3 ways; rectangle; circle with 3 ways; regular polygon; spline through points; ellipse, parabola, conic arc; outline at a distance; text | the plain point; 8 more ways of a line; 5 more of a circle; an arc button with 7 ways; rounding and cutting a corner; drawing over; a line of symmetry; spline by control points; the whole group "change" (trim, extend, stretch, radius) |
| 4 Guide | small fields at the cursor for typed numbers, Tab between them; catching points, helper lines, the grid, level and upright (`sketch.snap`, 9 pixels); a grid step that follows the zoom (1, 5, 10, 50, 100 mm) | marks that SAY what is caught (level, upright, parallel, square, tangent, same height as a known point, the lengthening of a line, a middle, a crossing, the four outer points of a circle); numbers that change colour when the catch is full; remembered points; holding a key to draw free; locking and skipping a catch; one step back; a coarser or finer step by a key; catching what lies in 3D behind the plane |
| 5 Check | a refusal that says the outline is not closed, and why | marks IN the view at every gap, crossing, branch, doubled line and touching point; joining doubled lines; naming all places, not the first |
| 6 Into 3D | pull, turn, cut, loft, sweep; regions are hatched; a hole inside an outline is a hole (`sketch.inner_outlines`) | the region under the mouse showing itself; exactly that region taken by a click; the areas of crossing outlines |

## How a tool behaves (the same for every tool of a sketch)
- A tool goes on until it is ended. A click of the wheel ENDS it and never closes anything. Enter accepts, Esc takes
  one step back.
- Nothing is closed, joined or ended behind the person's back. Whether a chain ends by itself when it closes is a
  setting; the start value is: it goes on, the next click starts a new chain.
- One typed number is the length (then the angle); two are U and V; for a circle or an arc it is the radius. Angles:
  0 to the right, 90 up, -90 down.
- A catch can be switched off for a moment by holding a key, locked, or skipped for the next one behind it.
- The last point can be taken back without leaving the tool.
- What is picked can be removed by Delete and moved by the one Move tool; a dragged frame picks what lies in it.
- Pick first, then the tool, works as well as tool first, then pick: a tool that starts takes what is picked and
  fits it (owner, 2026-12-28).
- No hatching, neither in a sketch nor in a pull: a taken region is a plain fill (owner, 2026-12-28).
- A pull shows ONE arrow with one head, along the positive normal of the plane (U cross V; on a face: out of the
  body). It never turns round with the view. A positive number goes along it, a negative one against it (owner,
  2026-12-28). Part of S1.

## The works, in this order (Opus lane; each is one version)
| # | Work | What the owner can do when it is done | Size |
|---|---|---|---|
| S1 | **What he complained of:** the chain of lines and arcs (nothing closes unless asked, arcs in open chains, line to arc to line in one movement), Delete, one Move for a sketch and for its pieces, regions for pulling. Starts with USING every sketch tool and listing what is unpleasant. | draw an open chain with arcs, end it with the wheel, delete two lines, drag a corner, pull one of three crossing areas | L |
| S2 | **The guide while drawing:** numbers at the cursor for every tool, marks that say what is caught, the full-catch colour, remembered points, free drawing with a key held, lock and skip, one step back, the step of dragging by keys. | see "tangent" at the cursor before the click; lock "parallel" and type the length | L |
| S3 | **Line and Point:** the eleven ways of the Line button, the point by two distances, the tool Point with helper points. | make a line square to another by picking it; a point 20 from one line and 35 from another | L |
| S4 | **Arcs, circles, helper lines:** seven ways of an arc, seven of a circle (real and helper in one tool), six of a helper line with series. | an arc by centre, radius, begin angle and opening; three helper lines at 10, 25, 40 in one go | L |
| S5 | **The check of an outline:** marks at gaps, crossings, branches, doubled lines, touching points; join doubled lines; all places named. | see a yellow mark at the 0.2 mm gap that stops the pull | M |
| S6 | **Change:** trim, lengthen, split, make a corner; round and cut a corner; stretch; change a radius; mirror, turn, scale, copy in a row and in a ring. | cut two crossing lines back to their corner; round it with 5 mm | L |
| S7 | **The rest:** drawing over, a line of symmetry, spline by control points, a hyperbola and a centre line as ways of their own; planes: several at once, the zero point, properties; catches from 3D. | - | M each |

S2 stands before the ways on purpose: every way of S3 and S4 leans on the guide (a "parallel" way is the "parallel"
catch plus a picked line), so building the guide first makes the ways small.
S1 runs first because it is what hurts today. The two halves of the old 3b and 3c of docs/sequence.md are S3 and S4.

## What the window needs for this (beside the sketch itself)
- Accept and cancel for the tool in use at a fixed place of the view; the options of the tool one key away.
- A line that says what the tool waits for (we have the hints at the bottom).
- A small bar of fitting tools at what was picked; the tools used last at hand.
- The current plane and the state of catching readable and switchable in the status line.
These are part of the window work (steps 10 and 29 of docs/sequence.md), not of S1 to S7.

## Not checked
- The private study rests on summaries of eight pages; five of them were short overviews. Keys named there may differ
  in detail.
- "We lack" for stage 4 was read from the settings and the code of the line tool, not tried by hand: S1 starts with
  trying it, and its list may move things between "have" and "lack".
