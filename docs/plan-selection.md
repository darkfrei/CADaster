# Selecting: how it should work

Checked on CADaster 0.0.99. How it is known: (run) tried, (docs), (code).

## Rules above everything
- **ACTIVE is not SELECTED.** The active part and the open sketch say where work goes. Selected says what the next
  action takes. Picking never makes something active by itself; both are always visible.
- **Things are known by ids, not by names.** A selection holds lasting ids of rows, faces, edges, lines, points.
- **Both orders work:** pick then tool, or tool then pick, for every tool.

## What can be picked
Rows (assembly, part, instance, sketch, mesh); in a body: face, edge, corner; in a sketch: line, arc, circle, curve,
end point, centre, helper line, named point, region; a group that belongs together (a hole, a pocket, a rib).
The smallest thing under the mouse wins: corner, then line or edge, then face; in a sketch its own lines come first.

## The ways
- **Point:** what a click would take lights up first. Its name and size stand by it.
- **Click:** takes that one thing. Shift or Ctrl with a click adds, or takes out if it is in. A click on nothing, or
  Esc, lets all go.
- **Frame:** left to right takes what lies wholly inside; right to left also what is touched. One rule in the model
  and in a sketch. A key switches the rule while dragging.
- **What lies behind:** a key steps to the next thing along the line of sight; a small list shows all of them, the one
  under the pointer in the list shows through what hides it.
- **By a rule:** all connected in a chain; all edges of a face; faces like this one (same radius, same axis, parallel,
  square, in one plane); everything between a start face and border faces; all helper lines; all circles.
- **Filter:** "only edges", "only circles", and where: this part or sketch, or all.
- **List work:** add, take out, keep only what is in both; bring back one of the last selections.
- **In the tree:** click, Ctrl click, Shift click for a range; an assembly stands for what is in it.

## What is shown
Every selected thing is marked, the last one differently. A line says how many of what. The pointer says whether a
click picks one, adds to a list, or ends it. A tool that started says what it took and what it left.

## Pick first, tool first
- Pick first: a small bar of fitting tools stands at the pick; the first is the usual one. What it offers depends on
  the kind, the number and what the thing is part of. The list of each case can be changed; what does not fit this
  very pick is dimmed. A handle on the picked thing does the most likely action when dragged.
- Tool first: the tool says what it waits for and lets only that light up. Middle click ends the list, Enter accepts,
  Esc takes one step back.
- A tool that starts takes what is already picked and fits it; a face given to a tool that wants edges gives its edges.

## Keys and mouse
| Press | Does | Today |
|---|---|---|
| click | takes one | have, faces, rows, sketch lines and circles (run) |
| Shift click | adds or takes out | have (run) |
| Ctrl click | same | model and tree (docs); in a sketch it replaces (run) |
| click on nothing, Esc | lets all go | have (run) |
| Ctrl+A | all of the kind in focus | lack (docs) |
| frame | wholly inside / touched | model (run); sketch: takes nothing (run) |
| key for what is behind | steps along the sight line | lack (code) app.rs takes the front one |
| middle click | ends the list, accepts | have in tools (docs) |
| right click on a pick | tools for it | faces, parts (run); sketch lines: lack (run) |
| Delete | removes what is picked | faces, rows (docs, run); sketch lines: refused (run) |

## Have and lack
| What | Today | How known |
|---|---|---|
| ACTIVE apart from SELECTED | have | (docs) |
| The thing under the mouse lights and is named | have (edges, faces, lines) | (run) edge `line 40 mm`; (code) |
| Picking faces, parts, rows; frame in the model | have | (run) `4 faces`, `1 part, wholly inside` |
| Picking an edge | lack outside Fillet, Chamfer, Measure | (run) a click on an edge takes a face |
| Picking a corner, an end point, a centre, a region by plain click | lack | (code) app.rs `Sel` |
| Several sketch lines | have with Shift | (run); the status line still says `selected: nothing` |
| Dragging a sketch line or corner | a line drags its whole outline; a corner is no thing of its own | (run) `moveline line 3` |
| Fillet, Shell take a picked face | lack | (run) `0 of 12 edges ticked`, `Open face -` |
| Extrude after a face was picked | ignores the face, takes the open sketch, also a hidden one | (run) |
| Menu of tools by the kind of pick | have for faces and parts | (run) |
| Bar at the pick, set up per case | lack | (docs) PLAN W.k |
| Handle on a picked face | have (an arrow) | (run) |
| Handles on picked sketch pieces | lack | (docs) PLAN W.m |
| Picking what is hidden, list along the sight line | lack | (code) |
| Filters; by rule; chain; groups (hole, pocket) | lack | (docs) command list |
| Add, remove, common; earlier selections | lack | (docs) |
| Script selects faces, edges, lines by id | lack (rows only) | (docs) `select` |
| Lasting ids of sketch lines | lack: a number in drawing order | (docs) "numbered from 0" |

## The works, in order
| # | Work | What the owner can do when it is done | Size |
|---|---|---|---|
| 1 | Sketch pieces as things (with the sketch rebuild): lasting ids, pick lines and points, Shift and Ctrl alike, frame, Delete, drag an end, their own right click, count shown. | frame three lines and delete them; drag one corner | M |
| 2 | Pick first for every tool: go through all; each takes what fits and says so (PLAN W.l). | pick a face, press Fillet: its edges are ticked | M |
| 3 | Edges and corners pickable in the model; a region by click. | pick two edges, then Chamfer | M |
| 4 | The bar at the pick, by case, with its settings (PLAN W.k). | do the usual thing without the ribbon | L |
| 5 | What is behind: step key and list, see-through while pointing. | take the back face without turning the view | S |
| 6 | Filters and scope; the frame rule by a key. | "only circles, only this part" | S |
| 7 | By rule: chain, edges of a face, like this one, start and border faces. | all holes of radius 3 at once | M |
| 8 | A hole, pocket, rib or boss by one pick. | move a whole pocket | M |
| 9 | Handles on picked sketch pieces (PLAN W.m). | bend an arc by its middle | M |
| 10 | List work and earlier selections; select by id from a script. | get back the twelve edges of five minutes ago | S |

Works 1 and 2 come first: they are what hurts today. 3 before 4, or the bar has no edges to work on.

## Not checked
- Ctrl and Shift in the tree, and the right click menu of parts, were read in the documents, not tried.
- Tools other than Fillet, Shell and Extrude were not tried with a picked thing.
- Measure and picking inside instances and assemblies were not tried.
