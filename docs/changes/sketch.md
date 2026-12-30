# Sketches made right (work "sk1")

## Changes
### Added
- An open chain of lines may hold arcs: `chain points 0 0 40 0 arc 40 20 around 40 10 left points 10 20`.
- The tool Line / Arc: Space goes from line to arc and back while a chain is drawn, F5 closes the outline, Backspace takes the last
  click back; the buttons Close, End open and Back stand in its panel. An arc has the fields Radius and Turn (degrees).
- What the next point catches stands beside the mouse: close, end, middle, center, quarter, on line, on circle, corner, tangent, level,
  upright, helper line. The middle of a line, a line itself, a circle and the last point of a chain are caught now; before, only corners.
- A line behind an arc is held on the tangent while the mouse is near it (`sketch.tangent_hold_degrees`).
- Delete in a sketch: what is picked goes, lines, arcs, circles and set sizes, several at once (`delete line 0 2 circle 1`,
  `delete size line 3`). The others keep their numbers.
- Corners can be picked and dragged; a dragged frame picks lines and circles; a double click on a line picks its whole outline; a right
  click on a piece shows the menu of the piece.
- Move works on picked pieces of a sketch: two arrows (U, V) and typed ways (`movepiece line 1 by 5 0`). With Move on, a click on a line
  of a sketch takes that sketch.
- A region of a sketch can be picked with Select before Extrude, which then takes it. Lines that are a whole outline count too.
- A new sketch can have two helper lines at once, along its U and its V through its own origin: `sketch ... origin_lines on`. It is one
  command, so one Undo removes the sketch. The window always writes the pair, on or off as `sketch.origin_lines` says (on at the start);
  without the pair no lines are made. They are ordinary helper lines: `aux helper 0 off` takes one away for good.
- An empty project shows the two lines on XY before anything is drawn, and the first point catches them.
- The switches of View > Show count for the mouse too: what is not drawn is not caught or picked.
### Changed
- Nothing closes by itself: Enter, a middle click and Esc end the chain open. The outline closes by a click on its first point (a ring
  marks it) or by Close.
- Another tool, a pull or Undo while a chain is drawn never throws it away: it is kept open; Undo takes back its last click.
- A drag of one line stretches its neighbours and leaves the rest; before, the whole outline went. What moves is seen while it moves.
- Ctrl + click adds a piece in a sketch, as Shift does.
- Extrude: a click takes exactly the region under the mouse, Ctrl + click adds or drops one. Taken regions have a plain fill, no hatching.
- The arrow of a pull has one head and points along the normal of the sketch, on a face out of the body, from whichever side it is seen.
  The sign of a height is its way, typed or dragged: minus is against the normal. A number typed without a sign is plus, also after a
  drag to the other side.
- Fields and messages of a sketch say U and V.

## Guide
**Drawing lines and arcs.** Click the first point, then the next ones. The length and the angle of the piece on the mouse stand beside it:
type a number at any moment, Tab goes to the next field (angle 0 is to the right, 90 up). Space changes to an arc, which goes on from the
piece before it without a corner; Space again draws lines, and the first one behind an arc keeps to the tangent while the mouse is within
20 degrees of it. "Arc 3 points" takes the end of the arc first, then a point it goes through. The word beside the mouse says what the
point catches; hold Ctrl to catch nothing.

To close the outline click its first point (it has a ring) or press F5. Enter, a middle click or Esc end the chain where it is and leave it
open; the tool stays on. A second Esc takes the tool Select. Backspace and Undo take the last click back.

**Changing what is drawn.** With Select click a line, an arc, a circle or a corner. Ctrl + click adds one, a frame picks several (from left
to right what lies wholly inside, from right to left also what it touches), a double click picks the whole outline. Then drag it, press
Delete, or press Move and type how far it goes along U and V. Lines that hang on what moves stretch, the rest stays. An arc keeps the
angle it turns, a spline goes as a whole. A size you set takes the new length when its line is stretched, and the answer says so. A click on the
number of a set size picks the size alone: Delete frees the line again.

**What a pull takes.** With nothing picked it takes every outline, an outline inside another one is a hole. Click a region to take it alone,
Ctrl + click to add another or to drop it. You can also click the region first and Extrude then. The panel says in one line what is
taken and which way plus and minus go: plus is along the arrow, minus against it; on a face plus is out of the body and minus into it.

## Commands
Under "Sketch":

| Command | What it does |
|---|---|
| `chain points <u> <v> ... arc <u> <v> around <u> <v> [left\|right] points ...` | an open chain of lines and arcs |
| `sketch ... origin_lines on\|off` | with every form of `sketch`: two endless helper lines along U and V through its origin; none when left out |
| `delete line <n> <n> circle <n>` | lines, arcs and circles of the open sketch go; an outline that loses one stays as open chains; the others keep their numbers |
| `delete size line <n> circle <n>` | takes set sizes away; the pieces stay |
| `movepiece line <n> <n> circle <n> start <n> end <n> by <u> <v>` | moves single pieces, or one end of a line; what hangs on them stretches |

Settings: `colors.helper_axis` (a helper line along U or V through the origin), `sketch.tangent_hold_degrees`, `sketch.origin_lines`, `keys.line_arc` (Space), `keys.close_chain` (F5), `keys.take_back_piece`
(Backspace), `colors.region`, `colors.region_over`, `numbers.gui.display.region_lift`. The three keys count only while something is drawn.
