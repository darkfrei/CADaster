## Changes

- Three looks of a face: the part as it is; under the mouse a pale yellow layer over the face's own shaded colour
  and a yellow outline round that face alone (no other face or edge of the part changes); clicked an orange layer
  (0.4) and an orange outline.
- All selected things have the same orange. The one selected last has a wider outline when more than one thing is
  selected (it is no longer yellow).
- A whole part has the layer under the mouse from its row in the tree and while a field of a tool takes a part.
- New settings view.hover_opacity, view.selected_last_outline_pixels, colors.draft. New starting values of
  view.selected_opacity, view.selected_last_opacity, colors.selected, colors.selected_last, colors.hover_face (both
  themes); a settings file that still holds the old starting values gets the new ones.

## Guide

The section text is in out/GUIDE-section.txt.

## Commands

| command | meaning | example |
|---|---|---|
| `set colors.hover_face`, `view.hover_opacity` | the layer over the face or the part under the mouse: its colour (#ffe98a) and how much of it lies there (0.45) | `set view.hover_opacity 0.45` |
| `set colors.hover_edge` | the outline of the face under the mouse, an edge under the mouse, the note beside the mouse | `set colors.hover_edge #ffe066` |
| `set colors.selected`, `view.selected_opacity` | what is selected: its colour (#ff8a1a) and layer (0.4) | `set view.selected_opacity 0.4` |
| `set colors.selected_last`, `view.selected_last_opacity` | the one selected last; starts as the others (#ff8a1a, 0.4) | `set colors.selected_last #ff8a1a` |
| `set view.selected_last_outline_pixels` | width of the outline of the one selected last when more than one is selected (5) | `set view.selected_last_outline_pixels 5` |
| `set colors.draft` | a new vase or gear while its numbers are typed, a line a run can go on with (#4f7fb8, was colors.hover_face) | `set colors.draft #4f7fb8` |

(The row of `set colors.selected_last` of 0.0.93 in docs/commands.md is replaced by the two rows above.)
