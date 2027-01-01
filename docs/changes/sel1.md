# sel1: choose what a selection takes in a sketch: everything, the real lines, the helper lines

## Changes
### Added
- In a sketch a selection can be told what to take: **All**, **Real lines** (drawn lines, arcs, circles) or **Helper lines** (helper lines, auxiliary and center lines). Three buttons at the right while Select is on, with a button **Select real lines** under them; the same as lines of a menu in the ribbon (set default: the arrow of Select; set direct: Modeling, Modify 2D, More). It rules the frame, the click, Ctrl + click, the double click, and so what Mirror, Move, Delete and Offset get. With Real lines a frame may begin on a helper line: it is a frame, the line does not move.
- **Select real lines** (a line of the same ribbon menus, and of the right click menu of a piece): every drawn line, arc and circle of the open sketch at once. Commands: `sketch select real`, `sketch select helper`, `sketch select all`.
- Setting `sketch.select_kind` (all|real|helper): the last choice is kept, between sketches and between starts. The line of hints says it while it is not all ("selects: real lines"). A lesson begins with all; the person's own choice is untouched and back after it.
### Fixed
- A lesson that drags a frame from a place beside every line to a point of the sketch stopped with "no sketch is open".

## Guide
What a selection takes (in a sketch)
  While Select is on, four buttons stand at the right: All, Real lines, Helper lines, and Select real lines. Real lines are the drawn lines,
  arcs and circles; helper lines are the endless helper lines and the auxiliary and center lines, arcs and circles.
  With Real lines a frame, a click and Ctrl + click pass the helper lines by, and a frame may begin on one. The choice
  is kept until you press another one, also after the program is started again; the line under the view says
  "selects: real lines" as long as it holds. A line that a tool refers to (a mirror line, the line a helper line is
  parallel to, a measurement) can be clicked in every case.
  Select real lines (at the right, the arrow of Select in the ribbon, or right click on a piece) takes all drawn lines of the sketch at once: then press Mirror.
  In a frame with Helper lines, the endless helper lines it runs over are taken in either direction of the frame.

## Commands
Under the sketch commands:
| `sketch select real` | every drawn line, arc and circle of the open sketch is selected; not a step of the model, not logged |
| `sketch select helper` | every helper line and auxiliary line of the open sketch is selected |
| `sketch select all` | everything of the open sketch is selected |
| `set sketch.select_kind all\|real\|helper` | what a frame and a click take from now on |
In a code file: `sketch:select { kind = "real" }`.
