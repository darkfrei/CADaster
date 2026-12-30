# Fillet and Chamfer: the size by an arrow, and a typed number that waits (work "blend1")

## Changes
### Added
- Fillet and Chamfer have an arrow that drags the radius or the size. It stands at the middle of the edge picked last and
  points out of the body, between the two faces of that edge. With "Two legs" a second arrow drags the second size; it
  stands at three quarters of the same edge; under the mouse an arrow says "Size" or "Size 2".
- The step of the arrow is chosen at the foot of the panel: "Step mm 1 | 0.5 | 0.2 | 0.1" (the setting of Extrude and Shell).
- A show can hold the arrow: `ui:hold{ handle = "Radius" }`, in Chamfer `"Size"` and `"Size 2"`. The step boxes are buttons
  named "Step 1", "Step 0.5", "Step 0.2", "Step 0.1".
### Changed
- A number typed into Fillet or Chamfer counts when it is confirmed: Enter (which also makes it), Tab, or a click in the
  panel or on an edge. Until then only the field changes. Esc takes the typing back, the next Esc closes the panel. A text
  that is no number is framed in red and changes nothing. `fields.apply each_key` gives the old way.

## Guide
**The arrow.** Pick an edge: an arrow comes up at its middle. Drag it away from the body for a larger radius. The preview
follows while one is made within 0.12 s (numbers.gui.time.drag_live), else it comes when you let go. A click near an edge
takes the edge, also where the arrow runs over it; on the head of the arrow the arrow wins.
**Typing.** The field shows what you type, the preview waits. Tab confirms and you see it; Enter confirms and makes it.

## Commands
No new command word and no new setting. In a show, `handle` also takes "Radius", "Size" and "Size 2".
