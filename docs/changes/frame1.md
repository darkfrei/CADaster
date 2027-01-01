## Changes
### Changed
- The frame of a shown sketch says only the NAME of the sketch, lying in its plane (the letters of the program's stroke font, 11 px high seen straight at every zoom; mirrored from behind). The size and "on XY" are gone.
- The open sketch has a faint fill: green seen from the front (the side its normal points to), blue from the back. Settings `colors.sketch_front`, `colors.sketch_back`, `view.sketch_fill_opacity` (0.07; 0 = none), `sketch.name_pixels` (11). `picture` is unchanged.
### Added
- The frame line and the name of a shown sketch are a handle (tool Select only): click selects the sketch, Ctrl or Shift + click adds or takes out, right click opens the menu of its row, double click opens it. The log of a lesson says "on the frame of Sketch.1".

## Guide
The frame round a sketch shows where its plane is. Its name lies in the plane; read mirrored, you look at it from behind. The open sketch is tinted green from the front and blue from the back (View settings `view.sketch_fill_opacity`, 0 switches it off).
With the Select tool the frame is a handle: click its line or its name to select the sketch (Ctrl + click adds), right click for its menu (Open, Section here, Flip section, Move, Copy, Rename, Hide, Delete), double click to open it. The tinted area is not a handle. With a drawing or measuring tool, an open panel or a pull the frame takes no clicks; a line of the drawing or an edge of a body on the frame wins; dragging from the frame draws a selection box as from any free place.

## Commands
No new command and no change of a command. New settings: `colors.sketch_front`, `colors.sketch_back`, `view.sketch_fill_opacity`, `sketch.name_pixels`; window numbers `display.name_inset`, `display.name_bold`.
