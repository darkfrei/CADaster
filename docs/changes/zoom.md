# The wheel zooms as an animation (work "zoom")

## Changes
### Changed
- The wheel of the mouse zooms within 0.2 seconds instead of at once: quick at first, with a soft landing. The place under the mouse
  stays under it all the way, notches that come on the way add up. A press of a mouse button or of a key ends it at its goal.
  `set view.zoom_seconds 0` zooms at once, as before.
### Added
- Setting `view.zoom_seconds` (0.2; 0 to 10), number `numbers.gui.time.glide_frame` (16 ms), command `tick` of scripts.

## Guide
**Zooming.** The wheel of the mouse zooms towards the place under the mouse and takes 0.2 seconds for it (`view.zoom_seconds`; 0: at
once). Turning the wheel on adds to it. While a mouse button is held, and while a dragged Move runs, the zoom is at once.

## Commands
- `tick <seconds>` (`script:tick { seconds = 0.1 }`): the clock of a view that is on its way goes on; the answer says the zoom.
- `anim window on` now also lets the `wheel` of a script take its time: it moves only by `tick`, and `shot` shows where it is. Without
  it, and in `.cdc` scripts and MCP, `wheel` and `shot` show the goal at once.
