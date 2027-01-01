## Changes
### Changed
- New sketch (On a plane, At a distance): the planes XY, XZ, YZ carry their names lying in the plane, the three world axes X, Y, Z go through the origin with their letters, the plane under the mouse gets a faint fill.
- Drawn lines are white (light theme: near black) instead of orange; the line that is being drawn is green. The two axis lines of a sketch are lighter and dash-dot; other helper lines stay dashed. A corner under the mouse is pink instead of white.
- A solid line covers a helper line under it: no dashes show through it or beside it.
- A sketch stays shown after a pull (setting `sketch.hide_after_pull`). In the 3D mode a click on a face or an edge of a body takes the body, not a used sketch lying under it.
- The view is no longer fitted or moved by itself after a body is made or changed (setting `view.fit_after_build`). Opening a file fits as before; a fitted view is still fitted again when a panel opens.
- The name on a sketch frame is not drawn when it does not fit into the frame.
- The name CADaster in What is new and the words of a show that are drawn larger than the window's letters are drawn from the shapes of the letters: sharp instead of blurred.
- Tabs of the ribbon: Sheet Metal (set default: Sheet) stands second, Fasteners (set direct) last. The tab Modeling is open at the start (setting `start.tab`).
- Lessons made before 0.0.159 hide the used sketch and fit the view after a build, as they did.

## Guide
While New sketch asks for a plane, the three planes through the origin carry their names and the world axes are drawn; the plane under the mouse lights up.
Colours in a sketch: white (light theme: dark) is drawn geometry, green the line you are drawing, orange what is selected, yellow what is under the mouse, blue what a tool has picked or would make, dashed helper lines, dash-dot the two axes of the sketch.
After a pull the sketch stays in the picture; hide it with the eye in its row, or set `sketch.hide_after_pull on`. The view stays where you put it; `view.fit_after_build on` fits it after each build.
When the frame of a sketch is too small for its name (zoomed far out), the name is not shown; the frame line stays a handle.
The ribbon opens on the tab Modeling. `set start.tab File` (or any tab name) changes that; a name the ribbon set does not have gives the first tab.

## Commands
No new command and no new key.
New settings: `sketch.hide_after_pull` (off), `view.fit_after_build` (off), `colors.drawing` (#4cdd2c, light #168a00), `start.tab` (Modeling).
New defaults: `colors.sketch` #ffffff (light #1c2128), was #ffb020 (#c05a00); `colors.helper_axis` #c9d8ff (light #2a4178), was #93a8d2 (#3d5489); `colors.point_over` #ff8cf0 (light #c0187c), was #ffffff (#000000). A settings file that still holds the old dark values and no `colors.drawing` gets the new ones.
