# Sizes by the mouse, and a typed number counts only when confirmed

## Changes
- A typed number counts when it is confirmed: Enter, Tab, or a click into another field or on a button of the panel. Until then only
  the field changes. Esc takes the typing back. A text that is no number ("12,") changes nothing and the field is framed in red.
- Extrude and Sheet, and Shell, show the step of their drag arrow: 1, 0.5, 0.2 or 0.1 mm (setting model.drag_round_mm).
- Line, Rectangle, Circle and Polygon show the step of a free point: 1, 0.5, 0.2 or 0.1 mm (new setting sketch.point_step_mm).
- Shell has an arrow that drags the thickness, with a preview of the hollow body.

## Guide
Typing a number: the field shows what you type, the model waits. Enter or Tab confirms (so does a click into another field or on a
button of the panel); Esc puts the value back. A red frame says the text is no number.
Step of the arrow: at the foot of Extrude, Sheet and Shell, "Step mm 1 | 0.5 | 0.2 | 0.1". Hold the no-snap key for a free value.
Step of the points: the same row in the panel of Line, Rectangle, Circle and Polygon. 1 is the grid that is drawn (1 mm; far out 5 or
10); a finer step also rounds the radius of a dragged circle. A point, line or corner that is caught still wins.
Shell: drag the arrow. With an open face it lies on the rim, closed all round it goes from the largest face into the body. The preview
follows the drag while one is made within 0.12 s (numbers.gui.time.drag_live), else it comes when you let go.

## Commands
No new command word. Settings (`set <name> <value>`): sketch.point_step_mm (new, starting value 1), model.drag_round_mm (as before).
