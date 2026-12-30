## Changes

- A show begins with the person's grid (key G) as it is. Snap (key B) begins on, because it decides where a click lands. When the
  show ends the person's own switches are back.
- What a show saves or exports goes into one folder `outputs` beside the lesson file, flat. Nothing is asked: a file of the same
  name is replaced, and the note is short (`saved: brick-2x2.cdf`). The folder is never emptied, so a later lesson can insert
  what an earlier one saved. Everything else the stage needs lies in a folder of its own in the system's temporary folder and
  goes when the show ends.
- Folders `<name>-show` that 0.0.118 made beside a lesson are not written, emptied or removed, and nothing new goes there.
  One thing is still read: a lesson that brings a file of its own has it in `<name>-show\examples` (lessons 2_52, 2_61 and
  2_62 need tracks.cdc there), and File > Open of the stage lists that folder as "examples".
- Lessons lie in `shows/` (before: examples/code/shows/): `1_plate-with-four-holes.cdc`, `2_1_brick-2x2.cdc` (course, lesson).
- A new lesson: a toy brick, 2 x 2, of full height.
- Shell: a click on a face opens it, whatever field is marked; faces that are selected when the tool opens are taken.
- `ui:turn{ right = 40, up = -55 }` turns the view in degrees; `ui:click{ empty = true }` and `ui:move{ empty = true }` find a
  place of the view with nothing there. Both are the same at every size of the window.
- The words of `ui:say` are larger (setting show.text_scale), stay below the message lines and clear of an open panel. No tip
  of a button pops up while a show plays.
- When a show ends in the window its last picture STAYS and nothing is written over it: the finished part, without the
  drawn cursor, turned and zoomed with the mouse. The words of the end go like every caption: the lesson's own, when the
  last thing it does is `ui:say`, else "The lesson has ended.". The program has no bar at the bottom, so how to leave
  stands in the TITLE of the window: "the lesson has ended: Esc goes back to your project". Esc goes back; a dropped file
  or a press on the row of tabs (File) closes the stage first and then does what it does. Nothing else works on that
  picture. A show that is stopped with Esc or ends with a refusal gives the project back at once, as before; so does
  `theatre` without a window. The setting show.end_seconds (4) keeps its name and is now the time the standard end words
  stand; a key other than Esc ends them.

## Guide

- A show: File > Open (or drop onto the window) `shows\1_plate-with-four-holes.cdc`. Space pauses, Esc stops.
- What the lesson saved is in `shows\outputs`.
- Larger or smaller words: `set show.text_scale 1.8` (1 = as large as the program's text).
- How long "The lesson has ended." stands: `set show.end_seconds 10`. The last picture stays until Esc.

### A show

Writing a lesson: name places, not pixels. `ui:turn{ up = 135 }` turns the part over; the model goes the way the cursor goes
(right above 0 moves the front to the right, up above 0 moves it up, so the underside comes into sight).
`ui:click{ empty = true }` lets the selection go. A lesson that saves the same name again replaces it without a question.
`file:open { file = "box.cdf" }` reads from outputs first, then beside the lesson.

## Commands

- `ui:turn{ right = <degrees>, up = <degrees> }`, -360 to 360 each, one of them may be left out. Example:
  `ui:turn{ right = 40, up = -55 }`.
- `empty`, a new named place: `ui:click{ empty = true }`, `ui:move{ empty = true }`; typed `click empty`, `hover empty`,
  `where empty`. Refused when bodies and panels fill the view.
- Setting `show.text_scale`, 1.4, 0.5 to 4. Example: `set show.text_scale 1.8`.
- Setting `show.end_seconds`, 4, 0 to 600, the time of the standard words at the end. Example: `set show.end_seconds 10`. It takes the place of the number
  numbers.gui.show.end_seconds, which is dropped without a word from a numbers file that still has it.

## Why each fault was there

- Grid: the stage is a new program built from the person's settings, and the key G changes no setting, so the stage showed the
  grid the settings name.
- Second play: the folder of the show kept the last play's files, so Save as asked "Replace?" and the script did not answer.
- Shell: the panel marked "Thickness" first, and a click on a face with that field marked was not taken.
- Pixels: the calls had no word for a turn or for a free place.
- Words: fixed to the size of the program's text, placed without looking at what else stands at the top.

## Choices made

- Snap starts on on every stage.
- A box at the top that a panel is in the way of goes below the panel; when there is no room below (a tall panel, the panel
  Code) it stands beside it.
- A number typed while the Shell panel itself marked a face field goes to the thickness. In a face field that was clicked or
  reached with Tab it is the number of a face.
- A show reads `file:open` from outputs first (a change in code.rs).
- A project that a lesson saves after opening a STEP file names a copy in the stage's folder `imports`, which goes with the
  stage. Not changed here.

## Proven / open

- Tests: show.rs holds show_tests.rs and show2_tests.rs (every `.cdc` of shows/ is played), shell_faces.rs its own.
- Both lessons were played in a real window under Xvfb at 1920 x 1080, and without a window at 1920 x 1080 and 1280 x 720
  (pictures/ of the work copy). Not tried: Windows, a window that draws with the video card, a screen with a scale other than 1.
- The lessons of course 2 as they were on 2026-12-29 (63 files) were played without a window and their saved files compared
  with 0.0.119.
- Outputs is flat: two lessons that save the same name replace each other's file (now: 2_15_tile-2x2 and 3_1_tile-2x2 both
  save tile-2x2.cdf).
- The box of the words and the tips are only painted: they take no click, so their size and place move nothing that a lesson
  clicks. The ribbon, the tree and the panels stand where they stood.
- The lists of Open and Insert on the stage show all of outputs, so they are longer than before and a line in them may stand at
  another pixel; a line named by `ui:click{ line = ... }` is found wherever it is.
