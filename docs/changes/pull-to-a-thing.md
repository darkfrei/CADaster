## Changes

- A part that is made is the ACTIVE part and nothing is selected (first pull of a sketch, several outlines at once, New
  part, a generator with something selected before, Revolve, the body that fills an empty part, Copy, Flat pattern).
  Before: the parts of a pull were all selected; New part was selected; a generator or Revolve with something selected
  took the selection over to the new part; Copy from the menu selected the copy and Copy from the button left the
  original selected and the original active.
- Copy (button, key, menus) and Flat pattern of the menu write `make_active`: the new part is the active one, also after
  the project is read again. A typed `copy` without the word, and every line of an older file, do what they did.
- Move right after a copy takes the copy, though it is not selected. A click on something else or another tool ends that.
- An instance is not a new part: it is selected as before.
- While a pull is being set, a click on a face, an edge or a vertex ties the end of the pull to its height (new file
  crates/app/src/tie.rs).
- Where a click would tie, the usual words about the face or edge under the mouse give way to the words of the tie.
- No grid is drawn in an open sketch at the start; the frame and the two lines through the origin stay.

What a click meant before, and means now, while the panel Pull is open or the arrow of a face waits:
- on a face of a body: the part was selected (a cut or an addition then went through it). Now it ties. With Shift or
  Ctrl, or a row of the tree, it selects as before.
- on a face of a body while the arrow of a face waited for its number: the arrow was let go and that face was chosen.
  Now it ties (or says why not). Esc lets the arrow go; then the click chooses a face as before.
- unchanged: the arrow, the panel, a click on nothing, a region of the sketch where no nearer face, edge or vertex
  lies over it, a side chosen for a lean, a run of lines, the field Shift, a thing at the height where the pull begins.

Limits: nothing stays tied, the log has the plain number. A round edge has no vertex to click (click the edge). The pull
of a round face (a hole moved sideways) and the length of a sheet profile are not tied. A drag of an arrow ties nothing.

## Guide

In out/GUIDE-section.txt.

## Commands

- `copy`, `sheet.flat`: the word `make_active` is taken (it was for cut, fuse, common, apply): the part made is the
  active one after it.
- New setting `sketch.tie_click` (1). `sketch.show_grid` starts at 0; a settings file of before with 1 and without
  `sketch.tie_click` follows the new start.
