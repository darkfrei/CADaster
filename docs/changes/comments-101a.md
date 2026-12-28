# The sketch side of the owner's comments on 0.0.101 and later (work "c101a2")

## Changes
### Added
- Move from point to point. Move with pieces of a sketch picked has the button "2 points: from, to": click the point to start from, then the
  point it arrives at (ends, centres, middles, helper lines are caught). A line shows the way. Also in the menu of a right click.
  By command: `movepiece line 2 from 40 30 to 80 50`.
- Mirror in a sketch, without a link. Pick lines, arcs, circles, helper lines, press Mirror, click a straight line or a helper line: mirrored
  copies are made and picked. The originals stay, nothing ties a copy to its original. Half an outline and its mirror image are one outline.
  By command: `mirrorpiece line 1 2 circle 0 about helper 1`.
- A parallel helper line at a typed distance: Parallel, click the line, type the distance, Enter. It goes to the side the mouse is on.
- A line that is picked before Parallel, Square or At angle is the line the helper line refers to.
- Endless helper lines, and so the two lines through the origin of a sketch, are handled like any other piece: a click, a frame from right to
  left or Ctrl + click picks them, Delete and the menu of a right click delete them, a drag moves them sideways (they catch ends and centres on
  their way), Move moves them, a typed number and Enter shifts the picked one sideways by that much.
- A helper line is turned about a clicked point: right click > Turn about a point; then a click, a drag, or typed degrees.
### Changed
- Helper lines keep their numbers for good, as lines and circles do: a deleted one leaves its number empty. Older files open as they were.
- What lights up shows what it is: a helper, auxiliary or centre line keeps its dashes and has colours of its own, under the mouse and when
  picked; a real line and a real circle light up solid; a corner is a hollow square (filled when picked), a set size gets a frame.
- A typed number pulls only while a pull is on (Extrude, Revolve, Sheet ...) or while the arrow of a face was taken. With Select, a drawing tool
  or a helper tool on, a number that no field takes is not collected; the line at the bottom says what takes numbers. So a number typed on a
  clicked face moves it no more: click its arrow first, or right click the face and take Pull.
- Shift held while drawing: nothing is caught, held or rounded, the point is where the mouse is (it was Ctrl; setting
  `mouse.no_snap_while_held`, an older settings file follows). The tool Spline takes a smooth end by the key Space instead of Shift + click
  (setting `keys.smooth_end`).
- As soon as a number is typed for the piece that is drawn, the numbers count as they are typed and the rest follows the mouse without catching,
  holds or steps, until the piece is taken or the numbers are cleared.
- In a script `key <name>` with an unknown name is refused, with the names there are; before, its first letter was typed.
### Fixed
- A number typed while Parallel, Square, At angle or Turn waits for a click no longer goes to the pull ("height of the body"): the line at the
  bottom says what to click first.
- At angle takes a minus sign.
- A crossing of lines, arcs, circles and helper lines is a point that is caught, and it wins over the level, upright and tangent holds, over
  the step of whole millimetres and over the corners of bodies; of several points the nearest to the mouse is taken. The word beside the mouse
  names what crosses. A held way that runs over a line is caught exactly there.
- The rim of a circle that catches a point goes through it; before, the radius was rounded to its step.

## Guide
**Moving from point to point.** Pick pieces of a sketch, press Move, then "2 points". Click the point to start from, click the point it arrives
at. What moves keeps its size and is only shifted; the lines that hang on it change theirs. The next two clicks move it again, Enter ends, Esc
goes one step back. A typed number is the typed way again.

**Mirror.** Pick the pieces, press Mirror (Sketch > Edit; in the set direct Modeling > Modify 2D), click the line they are mirrored about: a
straight line of the sketch or a helper line. Under the mouse the copies are shown before the click. Or press Mirror first, click the pieces,
press Enter, click the line. A piece that lies on the mirror line in such a way that its image is the piece itself is not drawn twice.

**A line that touches a circle.** Draw a helper line through the centre at the angle wanted (At angle), then Parallel: click that line, type
the radius, keep the mouse on the side where the line shall touch, Enter.

**What the mouse catches.** In this order: a point of the sketch (end, origin, centre, middle, quarter, crossing; the nearest to the mouse), a
line, circle or helper line under the mouse, a corner of a body, the ways held level, upright or tangent, whole millimetres. Hold Shift to
catch nothing. A number typed in a field is taken as it is, and what is not typed follows the mouse as it stands.

**Pulling.** Press Extrude (E), then type the height. A number typed without a pull makes no body.

**Helper lines.** Click one to pick it: it lights up with its dashes. Drag it and it goes sideways; type a number and press Enter: it goes that
far sideways (above 0: up, an upright one to the right). Delete takes it away. To turn it, right click it, choose Turn about a point, click the
point, then click where the line looks to, or type the degrees. No number is kept as a size: it is a shift or a turn by that much. The two
lines a new sketch has through its origin are ordinary helper lines: all of this works on them too.

## Commands
Under "Sketch":

| Command | What it does |
|---|---|
| `movepiece line <n> <n> circle <n> start <n> end <n> helper <n> from <x> <y> to <x> <y>` | shifts the pieces so that the first point arrives at the second |
| `movepiece ... helper <n> <n> by <x> <y>` | moves helper lines, each stays parallel to itself |
| `mirrorpiece line <n> <n> circle <n> helper <n> about line <n>\|helper <n>` | adds mirror images of these pieces; nothing ties them to the originals |
| `delete helper <n> <n>` | endless helper lines go (also together: `delete line 1 circle 0 helper 2`); the others keep their numbers |
| `aux helper <n> turn <degrees> about <x> <y>` | turns a helper line about a point, counter-clockwise |
| `aux helper <n> off` | as before, but the number is the lasting one; it is written down as `delete helper <n>` |

In the form space:verb: `sketch:mirror_pieces { lines = {1, 2}, about = {"helper", id = 1} }`, `sketch:delete_helpers`, `sketch:turn_helper`;
`from`, `to` and `helpers` in `sketch:move_pieces`; `helpers` in `sketch:delete_lines` and `sketch:delete_circles`.

Script: `key <name>`: enter, tab, esc, back, delete, f1, up, down, left, right; else one letter or digit, or `u+` and the number of a key.

Settings: `keys.smooth_end` (Space), `mouse.no_snap_while_held` (now shift), `colors.helper_over`, `colors.helper_selected`, `colors.point_over`, `colors.size_over` (both themes).
