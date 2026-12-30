# Edges picked by the mouse; Fillet and Chamfer take what is picked (work "edges1")

## Changes
### Changed
- A click near an edge takes the edge, not the face behind it (reach: `mouse.edge_pixels`, 7). An edge hidden behind a face no
  longer takes the mouse from that face; a second click on the same place takes what lies behind (a third one the next, and
  round). A face that is narrow on the screen keeps its middle: there an edge takes only a quarter of the width.
- Shift+click adds to the selection or takes out, and from then on every click does so until Esc, a click on nothing or a tool.
  Faces, edges and whole parts are collected among their own kind; a click of another kind is refused with a word.
- The panels Fillet and Chamfer no longer list every edge. They take the edges selected before the tool, every click on an edge
  adds or takes out, the picked ones stand in one line (`4 edges`, the arrow opens the names, each with a cross), a switch
  "follow smooth edges" (on), and the body is shown as it would become.
- The menu of a face offers "Fillet its edges" and "Chamfer its edges"; the menu of an edge offers Fillet, Chamfer, Measure, More.
- A right click only selects and opens the menu: no arrow of Pull and no move handle comes up, and a drag after it pulls nothing.
  A left click on the same thing offers them. A right click on something that is not selected (another face of the same part
  too) selects that; on a selected thing the whole selection stays.
- A show can hold Shift and Ctrl: `ui:click`, `ui:move` and `ui:drag` take `shift = true`, `ctrl = true`.

## Guide
**Picking edges.** Move the mouse near an edge: it lights up, and a click selects it. Away from edges a click takes the face. Where
something lies behind, click the same place again: first the nearest thing, then the edge behind it, and round; the status line
says so. In Fillet and Chamfer a word beside the mouse names the edge it would take ("edge 21, behind (click twice)") and that
edge is drawn lit through the body. Shift+click once starts collecting: every further click adds or takes out, the status line says "adding to the selection:
3 edges ...; Esc ends".

**Fillet and Chamfer.** Select the edges and press Fillet (or Chamfer), or press the button first and click the edges. Type the
radius (the cursor is in the field), Enter makes it, Esc leaves. The line `4 edges` opens the names; the cross takes one out.
"follow smooth edges" takes along the edges that run on without a corner. From the right click menu of a face: "Fillet its edges".

## Commands
No new command and no new setting. The typed `fillet` and `chamfer` commands are unchanged. The panel Fillet writes `chain off`
when the switch is off, as the panel Chamfer did.
- `set mouse.edge_pixels 10`: how near the mouse must be to an edge (also for picking now).
- In a show, `ui:click{ .. }`, `ui:move{ .. }` and `ui:drag{ .. }` take `shift = true` and `ctrl = true`: the keys are held
  for that call and let go after it.
- A show or a script picks an edge by clicking it. The point is a point ON the edge, in the model's millimetres.

```lua
-- in the panel: one edge, then two more (no Shift needed)
ui:press("Fillet")
ui:click{ point = {60, 0, 7} }
ui:click{ point = {60, 40, 7} }
ui:click{ point = {0, 0, 7} }
ui:type("2")
ui:key("enter")

-- before the tool: the first with Shift, the rest plain, then the button
ui:click{ point = {30, 0, 14}, shift = true }
ui:click{ point = {60, 20, 14} }
ui:click{ point = {30, 40, 14} }
ui:press("Chamfer")
```

- A whole smooth loop: one click on any edge of it ("follow smooth edges" is on). A loop with corners: each edge.
- Taking one out: click it again (a visible edge with nothing behind it: one click).
- An edge behind the body: the same line TWICE (the first click is on the face in front and takes nothing). Back at it later,
  the same two lines take it out. Lines at one place in a row go round: nothing, the edge, nothing, the edge. Where a seen edge
  lies on the same place, the first click takes that one and the second replaces it with the hidden one.

## Why it was as it was
A click asked only for the face under the mouse (`select_at` took `pick_body`). The edge under the mouse was found and lit, but
only Measure and the panels asked for it; there was no such thing as a selected edge.

## Choices made
- The list of all edges is gone altogether (no "all edges ..." line): a click and a second click reach every edge.
- The reach stays at the value of the setting that was there (7 pixels, not 6).
- Ctrl+click adds or takes out once (edges too); only Shift+click in the view starts the lasting adding. In the tree
  Shift+click stays the range it was; while adding is on, a click on a row adds or takes out that row.
- Delete with edges selected is refused with a word.
- With whole parts selected, a click in the view on another body means its part.
- With `view.right_menu list` the right click on an edge gives the menu of the face, as before.

## Proven / open
- Tests (words run together, all pass): edge_pick_tests, the three new show tests, and the older tests of the panels, the
  right click, deleting, moving and the tree. The whole test run was NOT made.
- `tools/exloop.sh`: the 59 examples give the numbers of `tools/work/examples-kept.txt`, no difference.
- In the real window (Xvfb, 1920 x 1080): a block with a slot (four upright edges, one through the solid, radius 5; the whole
  top loop by one Shift click, chamfer 1), a right click on a face (menu, no arrow) beside a left click (arrow), and the four
  hidden inner corners of a hollow brick from one view.
- Open: a face selected by a frame that is too thin to hit with the mouse can no longer get the scissors of the menu (a right
  click beside it takes what is there); Delete works. A strip that shows narrower than about 14 pixels has little room for
  the face between its edges: zoom in. In the hollow brick the inner corners and the ceiling rim cannot be rounded in one
  step (the kernel refuses edges that meet in a corner).
