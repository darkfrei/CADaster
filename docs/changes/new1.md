# A new project begins with an empty sketch (work "new1")

## Changes
### Added
- A new project (the first start, New project, F2) holds one row: an empty sketch "Sketch.1" on XY, open, with its frame and
  axes. It is a sketch like every other one: delete, hide, rename. Setting `start.first_sketch` on|off (on).
### Changed
- While nobody has touched it, that sketch is in no saved file and is no unsaved work. A command that makes a sketch, a part,
  an assembly or opens a file takes its place, so command files get the same names as before (the first sketch is "Sketch.1").
- An empty project no longer shows the frame "XY" of a sketch that is not there. It shows it only while a drawing tool is in
  hand; the hint line says how to begin.

## Guide
**A new project.** It begins with the empty sketch "Sketch.1" on XY: choose a drawing tool and draw. Do not want it: delete
it (right click, or click it and press Delete); then the project is empty, Ctrl+Z brings it back. Sketch tab, XY / XZ / YZ,
New: while the starting sketch is untouched, the new one takes its place and is Sketch.1.
**Drawing with no sketch open** works as before: with a drawing tool in hand the frame of XY is shown, and the first shape
makes a sketch there. `set start.first_sketch off` begins with no row at all.

## Commands
No new command word. New setting `start.first_sketch` on|off (on).

### Lines of GUIDE.txt that are out of date now
- Sketch tab: "A new project is empty; drawing with no sketch open starts one on XY." -> a new project holds the empty sketch
  Sketch.1 on XY; drawing with no sketch open starts one on XY.
- Axes: "an empty project shows them on XY before anything is drawn" -> in an empty project a drawing tool shows them.
- Project file: "New project (...) starts empty" -> it starts with the empty sketch.
