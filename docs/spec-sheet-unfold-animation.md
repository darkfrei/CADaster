# Smooth animation of unfolding a sheet part

STATE: asked for by the owner on 2026-12-21; NOT built. Queued behind the ribbon (0.0.45) and
the panels work, because it touches the same drawing code.

## What the owner asked
A smooth animation of the unfolding, for example 1.2 seconds long; the duration is a setting;
it can be switched off.

## Plan
- Settings of the sheet add-on: `sheet.unfold_animation` on | off (default on),
  `sheet.unfold_seconds` (default 1.2, 0.1 to 10). Off = the flat pattern appears at once, as
  today. The same animation runs backwards when folding again.
- The animation is PICTURE only: no command is written to the project for a frame, the model
  holds only the two end states (folded, flat), both exact. A click or a key during the
  animation jumps to the end.
- A frame is not a rebuilt body. The folded sheet is drawn from its own record: every flat
  piece is a rigid plate, every bend a strip. At time t (eased, 0..1) each bend has the angle
  a(t) = a * (1 - t) and a radius chosen so that the length of its neutral layer stays the
  same as in the flat pattern; the plates hang on the bends as a tree from the base face. At
  t = 1 this is exactly the flat pattern, at t = 0 exactly the folded part, so there is no
  jump at either end.
- All bends at once by default; an option `sheet.unfold_order` = together | one by one (in the
  order of the bend list, outermost first) for showing how the part is bent.
- The button "Bend Anim" of the Sheet Metal tab (set "direct") plays it on demand without
  leaving the folded state.
- Must be measured before it is called done: frame time on the software drawing for the
  example trays (5 solids) and box-from-block, and that the last frame equals the flat
  pattern of `sheet.flat` to the last digit shown.
