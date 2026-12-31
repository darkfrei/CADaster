# Fit fills the free view (work "fit1")

## Changes
### Changed
- **BREAKING** (for lessons and click scripts that count pixels): Fit (the button, the key, `view fit`, `view fit all`, after
  a file is opened) puts the box of what is to be seen, as it lies on the screen, into the middle of the WORK AREA: the
  window without the tree, the ribbon, the status lines, the strip of the hints and a panel at the right. The box fills 0.8
  of it in the tighter direction (new setting `view.fit_fill`, 0.1 to 1). The direction of the view stays.
- In a sketch that is worked on, Fit shows what is drawn in it (lines, arcs, circles, named points, the sizes shown), not the
  frame of its plane and not the body beside it. Where only helper lines are: the places where they cross. An empty sketch
  plane is shown as before.
- `view.fit_part_of_window` is read only for the empty sketch plane.
- In a window a view that Fit made and nobody moved since is fitted again when the window gets another size.
- A new vase or gear (nothing else there) is fitted by the same rule, beside its panel.
### Added
- `view area` (also `view.area`; in a code `view:area {}`): the work area in pixels and the share of its width and height
  that the box of the last Fit takes.
- Number of the window `numbers.gui.window.status_lines` (66): the room of the status lines that Fit keeps free.

## Guide
  Fit        Fit shows what you work on large: 8 tenths of the free part of the window, in its middle. Free is what
             the tree, the ribbon, the two status lines, the hints and a panel at the right leave. In a sketch: what is
             drawn in it. Otherwise: the active part (view fit all: all bodies shown). The view is not turned.
             Fit does not look at what is selected. A panel opened AFTER Fit may cover part of the body: press Fit again.
             Setting view.fit_fill (0.1 to 1). An empty sketch is shown smaller, with room to draw.
  Asked      view area   says the free part in pixels and how much of it the last Fit's box fills.

## Commands
| Command | What it does | Example |
|---|---|---|
| `view area` (`view.area`, `view:area {}`) | a question: the work area in pixels (x, y, width, height) and, after a Fit, the box of what was fitted with share_width and share_height | `a = view:area {}` |
| `view fit` | the box of the active part (in a sketch: of what is drawn in it) into the middle of the work area, `view.fit_fill` of it in the tighter direction | `view fit` |
| `view fit all` | the same for all bodies that are shown | `view fit all` |
