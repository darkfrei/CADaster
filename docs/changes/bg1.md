## Changes

### Changed
- The ground of the 3D view is a smooth vertical gradient through three colours: top, middle (where the plane of a new sketch lies),
  bottom. It belongs to the window and does not turn with the view. Dark theme `#1e293b`, `#13222c`, `#0b1117`; light theme
  `#e1e8f2`, `#f4f6f9`, `#e3e7ed`. New settings `colors.ground_top`, `colors.ground_middle`, `colors.ground_bottom`,
  `look.ground_gradient` (on|off) and `look.ground_middle_at` (0..1, 0.5); they are also on the Look page. Off: the one colour
  `colors.background` as before. A background set by `view.background` (also by a preset) wins over both, as before. Pictures made
  by `picture` and the preview inside a project file are as before.
- Helper lines of a sketch, its two dashed axes among them, are drawn only inside the frame of the sketch plane. Level and upright
  helper lines make the frame reach them; lines at an angle are cut at it. The frame only shows where the sketch is and how it is
  turned: clicks, snapping, crossings and drawing outside it work as before. While a tool is taken the frame does not get smaller;
  a finished line sets it anew.

## Guide

- The view: the ground is darker towards the bottom. Its colours: Settings > Look (or `set colors.ground_top #rrggbb`); one plain
  colour: `set look.ground_gradient off`.
- Sketch: the thin frame shows where the sketch is. Helper lines are drawn up to it and no further; you can still click and snap
  on them outside it, and draw there: the frame grows with what you draw.

## Commands

No new command words. New settings (`set <key> <value>`): `colors.ground_top`, `colors.ground_middle`, `colors.ground_bottom`,
`look.ground_gradient on|off`, `look.ground_middle_at 0..1`.
