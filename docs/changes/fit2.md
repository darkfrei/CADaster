# The picture stays whole when a panel opens; Fit with a panel open; Fit all; view sees (work "fit2")

## Changes
### Changed
- **BREAKING** (for lessons and click scripts that count pixels): a view that Fit made and nobody moved, turned or zoomed since
  is fitted again, with the usual glide, when the free part of the window changes: a panel at the right opens, closes or
  changes its width, the tree is shown or hidden, the ribbon is folded, the panel Code opens. A view that was moved is left alone.
  An empty sketch plane is left alone. When commands were run since that Fit, what it showed stays in the picture.
- While a panel is open on a sketch (Extrude, Revolve, Sheet ...), Fit shows what is drawn in the sketch together with the
  active part and the body of the preview.
- In the set `direct` the button Fit has a corner menu with "Fit" and "Fit all". (The set `default` had it already.)
### Added
- `view sees at x y` (a point of the open sketch) and `view sees point x y z` (also `view:sees { at = {x, y} }`,
  `view:sees { point = {x, y, z} }` in a code): a question whether the point would be seen. It answers `yes`, or `no: ` and why.
  It changes nothing.

## Guide
  Fit        A Fit that you did not touch afterwards stays good: when a panel opens or closes at the right, or the tree is
             shown or hidden, the picture moves into the part that is free. Once you have turned, moved or zoomed the view,
             it is yours and stays. With Extrude open, Fit shows the sketch and the body together.
             Fit all (everything that is shown) is in the list beside the button Fit.
  Asked      view sees at 10 5         would this point of the open sketch be seen
             view sees point 0 0 20    the same for a point in space
             The answer is yes, or why not: outside the view, under the tree, the ribbon, a panel (which), the status
             lines or the hints, or behind a body (which).

## Commands
| Command | What it does | Example |
|---|---|---|
| `view sees at x y` (`view:sees { at = {x, y} }`) | a question: would this point of the open sketch be seen: `yes`, or `no: ` and why | `view sees at 10 5` |
| `view sees point x y z` (`view:sees { point = {x, y, z} }`) | the same for a point in space | `view sees point 0 0 20` |
