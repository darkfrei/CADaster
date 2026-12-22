# Smooth scale of the interface (owner's request, 2026-12-22)

STATE: asked for; NOT built. Queued behind the merges of the running app work, because it
touches every place that draws or measures the window.

## What is wanted
- The interface scales SMOOTHLY (any factor, not steps).
- A GENERAL scale for the whole window, and PRIVATE scales per part of the window: ribbon,
  tree, tool panels, lists, command line and status lines, labels in the 3D view.
- Making the ribbon larger makes its icons and its font larger with it.
- Inside a part, the FONT has its own factor: the ribbon's font can be changed without
  changing anything else of the ribbon. The same separately for the tree and the others.
So the size of a thing = general x part x (font factor, for text).

## Settings (proposal)
`ui.scale` (1.0); `ui.ribbon.scale`, `ui.tree.scale`, `ui.panels.scale`, `ui.lists.scale`,
`ui.lines.scale`, `ui.view_labels.scale` (1.0 each); and `ui.<part>.font` (1.0 each). Ctrl +
wheel over a part changes that part's scale, Ctrl + Shift + wheel the general one, Ctrl + 0
resets; all on a page of the settings window with sliders.

## What it needs in the code
- Every length in drawing and hit-testing comes from ONE place per part (a small struct of
  measures computed from the three factors), no bare pixel numbers elsewhere.
- Text at any size: the built-in font must draw sharp at fractional sizes (today's font: to
  be checked: bitmap or outline?); icons are vectors already.
- The layout tests (no overlaps, fits 1600 px) run at several scales.

## Order decided by the owner (2026-12-22)
1. When the running app workers have finished and are merged: CUT THE LARGE FILES (app.rs,
   doc.rs, paint.rs) into parts by meaning, behaviour unchanged, and split docs/WORKERS.md by
   area. 2. Then the interface scale of this document. 
LATER (asked the same day, not now): a SECOND WINDOW opened by a button that holds a console:
the command line with its history and answers, where commands such as `icons reload` are
typed, so the main window does not need them on screen.

## Console window and MCP (owner's decision, 2026-12-22; to build LATER)
MCP is shown IN THE CONSOLE, as one stream with the person's own commands: every line marked
by who sent it (person, MCP client, macro), with its answer or refusal, and a filter by
sender. The MCP server runs inside the open window (the helper works on the model the person
sees; every action can be undone); a small mark in the main window shows whether a client is
connected and its last command; a switch closes MCP or makes every change of the model wait
for the person's yes (proposed default). Running without a window (`--mcp`) stays.
