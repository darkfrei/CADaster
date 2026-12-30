## Changes

- A lesson names what it clicks: the buttons, tabs, fields and list lines of an open panel, rows of the tree, faces and edges
  of a part, the arrows of Extrude. Such a lesson asks for no window of one size. Where it plays through, it saves the same
  parts in every window; where a window is too small for its framing, it stops and says what is not seen (see Proven / open).
- A ribbon button that a narrow window cuts off is pressed by its key, with the cursor on its tab; an arrow or corner menu
  that lies outside the window is refused.
- A lesson that clicks `screen` pixels is played in the window it was made for (`ui:window{ W, H }` at its head, else
  1920 x 1080). The window takes that size; on a screen that cannot give it the lesson is not started and says why. After
  Esc the window has its old size again.
- A step that does not do what it says stops the lesson: a refused command, a name that is not there, a dimmed button, a
  point of the model that is hidden, outside the view or has nothing there, a refusal the program answers to a press or a
  key. The words "the lesson stopped at step N: ..." stay over the picture until Esc; `theatre` ends with them and exit code 1.
- `ui:expect_refusal()` before a step that is meant to be refused.
- On a stage the setting `sketch.look_at_new` is set off (see Choices).

## What a lesson says instead of a pixel

| instead of the pixel of | the lesson says | notes |
|---|---|---|
| a line of the list of edges in Fillet or Chamfer | `ui:click{ line = "edge 12" }` | the number of `body:edges`; the list scrolls by itself |
| the same edge in the view | `ui:click{ edge = 12, part = "Part.1" }` | `part` may be left out when one part is shown |
| a face | `ui:click{ face = 3, part = "Part.1" }`, also `double = true` | the number of the face as the program counts it |
| a point of the model | `ui:click{ point = {x, y, z} }` | refused when hidden, outside the view, under a panel, or nothing is there |
| a point of the open sketch | `ui:click{ at = {u, v} }` | |
| a row of the tree | `ui:click{ row = "Part.1" }`, `mouse = "right"` for its menu | |
| a line of an open list or menu ("In the plane YZ") | `ui:click{ line = "In the plane YZ" }` | the beginning of the line is enough |
| a tab: Line/Arc, Rectangle, Circle | `ui:click{ tab = "Arc 3 points" }`, `"Center"`, `"2 points"`, `"3 points"` | |
| a tab of Copies ("in a row", "grid", "around") | `ui:click{ tab = "Line" }`, `"Grid"`, `"Around"`, `"Helix"`, `"Along"` | the names as the panel writes them |
| a tab of New Sketch ("At a distance") | `ui:click{ tab = "At a distance" }` | |
| a tab of Mirror in a sketch | `ui:click{ tab = "Pieces" }`, `"Mirror line"` | |
| a tab of Chamfer | `ui:click{ tab = "Equal" }`, `"Two legs"`, `"Leg, angle"` | |
| Pull: Take away, Add, Through, New part | `ui:click{ button = "Take away" }`, `"Add"`, `"Through"`, `"New part"` | |
| Pull: the five ways | `ui:click{ button = "<its word>" }` | |
| Pull: fields Height, Shift, Back, Angle, Twist; Revolve: Pitch, Turns | `ui:click{ field = "Height" }` | the unit behind the name may be left out |
| Pull: the list of regions ("region 1.2", "outline 1"), "inner" | `ui:click{ line = "region 1.2" }`, `ui:click{ button = "inner" }` | |
| Pull: the arrow and the Shift handle | `ui:hold{ handle = "Height" }`, `"Back"`, `"Shift"`, then `ui:move{ point = ... }`, `ui:release()` | |
| Fillet: Radius; Chamfer: Size, Size 2, Angle, Flip, Chain | `ui:click{ field = "Radius" }`, `ui:click{ button = "Flip" }` | |
| Move: "Along Z" | `ui:click{ field = "Along Z" }`; `"Around X"`; `button = "Snap"`, `"2 points"` | |
| New Sketch: Distance | `ui:click{ field = "Distance" }` | |
| Copies: its numbers, axis Y, a member | `field = "<label>"`, `button = "Y"`, `line = "member 3"` | |
| Hole: its fields, mouths, Through | `field = "Diameter"`, `tab = "Countersink"`, `button = "Through"` | |
| a generator's form: list "what", pitch, teeth ... | `ui:click{ field = "teeth" }`: the NAME of the parameter; then `ui:click{ line = "..." }` for a list | a list beside a typed field: `button = "<name> list"` |
| the tick, the cross, the question mark in the head of any panel | `ui:click{ button = "OK" }`, `"Cancel"`, `"Help"` | |
| "Polygon" (in the corner menu of Draw) | `ui:press("Polygon")` | every line of a corner menu is found so |
| the command line | `ui:press("Command line")`, then `ui:type(...)` | |
| a click on nothing | `ui:click{ empty = true }` | |
| the middle drag that turns | `ui:turn{ right = 40, up = -55 }`, `ui:turn{ straight = true }` (straight at the open sketch) | |
| the wheel | `ui:wheel{ turns = 3 }`, or `at`, `point`, `view = true` | |
| the drag with the right button that moves the view | `ui:hold{ point = ..., mouse = "right" }`, `ui:move{ point = ... }`, `ui:release()` | NOT tried as a rewrite; the points must be seen |
| the frame drag that takes parts | `ui:drag{ frame = {"Part.1", "Part.2"} }` | |

A name that is not there is refused with what is open and which names it has.

## What a lesson cannot say without a pixel

- The add-on panels (library of parts, profiles, vase, gears, sheet metal, box) and Save picture: only OK, Cancel, Help have
  names; their other boxes do not.
- The arrows and balls of Move and of the pieces in a sketch; the arrows of other handles than those of Extrude.
- The settings window, the table lists, the panel Code.
- The small steppers beside a number (type the number).

## Guide

In out/GUIDE-section.txt.

## Commands

- `ui:click`, `ui:move`, `ui:hold`, `ui:release`, `ui:drag`: new places `face = n`, `edge = n` (with `part = "name"`),
  `handle = "Height"`; `button`, `tab`, `field`, `line` also name the things of the open panel.
- `ui:drag{ frame = {"Part.1", "Part.2"} }`.
- `ui:turn{ straight = true }`.
- `ui:window{ 1920, 1080 }` at the head of a lesson that clicks `screen` pixels.
- `ui:expect_refusal()`.
- Typed `click`, `hover`, `where` take the panel's names too (`where button "Take away"`).

## Why each fault was there

- Pixels (119): the finder knew the ribbon, the tree, popup lists and the fields of two panels only.
- A step that went on (118): a refusal of the program to a press or a key is only a line of words; the show did not read it.

## Choices made

- A button without tab and group is looked for in the open panel first, then in the ribbon.
- A lesson with `screen` targets and no `ui:window` counts as made for 1920 x 1080.
- A refusal is read from the message line after a press, a double click, a letter or a key; a warning that begins with "!"
  there stops a lesson too, except the one of a save.
- `ui:expect_refusal()` covers the next call that does something (one call: put it right before the `ui:key("enter")`).
  A refused script command (not `ui:`) cannot be wanted so; a lesson uses `pcall` for it.
- The setting `sketch.look_at_new` does not exist in this tree: the stage puts it to "off" in its own settings, which does
  nothing until the other work adds it. Its name and the word for off are to be checked at the merge.

## Proven / open

Proven:
- Tests of the module `show::show3_tests` (names and model points in three windows, the stop and its refusals, the window of a
  lesson with pixels, faces, edges, a corner menu line, the arrow); `show` 57/57, `finder` with `show` 62/62.
- The table, on the 63 course lessons: a script (scratch/convert.py) rewrote their pixels by the table. At 1920 x 1080 all 63
  play through, after two corrections by hand that the new stop asks for (below). Every tab, button, field and edge line of the
  table that those lessons use was pressed so. 62 of 64 saved files are as before; in track-link and track-wheel one cut is now
  written `cut anywhere through`: their click on "Take away" at the pixel 1840, 284 never hit the button (it stands lower in that
  state of the panel), and nothing said so.
- The 48 rewritten lessons without any pixel: at 1600 x 1200 all play, parts the same as at 1920 x 1080. At 1280 x 800, 29 play,
  parts the same, and 19 stop at a point that lies outside the view or under a panel. None saves a different part.
- Real window under Xvfb on a screen of 1600 x 1200 (software drawing): the old lesson 2_42 is not played and says why; the
  rewritten 2_42 (out/rewritten-2_42_window-1x4x3.cdc) plays to its end. Pictures: pictures/1600x1200-*.png.

Two of the 63 old lessons now stop, on purpose, and need a line changed by their maker:
- 2_30_brick-2x2-with-hole: the double click "on the top between the studs" at point 16, 19.2, -16 is behind a stud. It always
  made the sketch on a stud top. Corrected in the trial: double click at 8, 22.8, -8, then the circle at 16, 22.8, -16.
- 2_52_track-generator: `teeth = 4` is refused on purpose; write `ui:expect_refusal()` before its `ui:key("enter")`.

Open:
- "The same in every window" holds for names, not for framing: the panels and the tree have a fixed width, the model's size
  follows the smaller side of the window, so a tight framing made at 1920 x 1080 runs under a panel at 1280 x 800. A lesson
  that writes `ui:window{ 1920, 1080 }` avoids it on screens that can give that window. A cure in the theatre would be to scale
  the stage's view by the free room of the view; it changes what a pointer snaps to, so it was not done.
- A click at a `screen` pixel inside a panel that hits nothing still passes silently (the case of track-link above).
- `sketch.look_at_new`: see Choices.
- Not tried: the right-button drag written with points; Esc giving the window its old size in a real window; a screen that
  can give the size (the resize itself) in a real window; Windows.
