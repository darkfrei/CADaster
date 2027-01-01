## Changes
### Added
- Mirror, a button of its own (Modeling > Model; in the set default Model > Combine > Mirror body): one tool with three ways. Join: the part and its mirror image become ONE body, one line in its history, one undo, no second row and no hidden tool. Replace half: what lies beyond the plane goes and the mirror image of the other half takes its place (Flip side: the other half stays). New part: the image is a part of its own, about any plane.
- The plane is clicked: a flat face at any angle, a plane of the origin, a sketch (its frame or its row), a straight edge or a line of a sketch (the plane stands on it, along X, Y or Z); or XY, XZ, YZ. Distance moves it along its normal. The image is shown as a pale ghost, with volume and faces of the result; halves that do not touch say so before OK.
- A part can be mirrored again and again: a quarter becomes a half becomes the whole; an eighth goes over its slanted face first. Faces that go on over the plane are one face.
- Mirror keeps the way that was used last (setting `mirror.way`).
### Changed
- Hide, Show and Delete in the menu of a row that is selected act on every selected row, with one undo. A row outside the selection: that row alone, as before. Open, Rename, Section here and the copies stay for the row that was clicked.
- Imprint (not built yet) stands under More in Modeling > Model; Mirror has its place, so the tab is as wide as it was.
### As before
- Mirror copy and Mirror a body (under More), Structure > Mirror and the commands `mirror plane ...` and `mirror off`.

## Guide
Mirror (Modeling > Model): select the part, or leave it active, press Mirror and click the plane; a flat face that is selected already is taken at once. Enter or the tick makes it.
Join makes one body of the part and its image. Draw a quarter, Mirror about one side, Mirror about the other: the whole part, with two lines in its history.
Replace half makes a part symmetric, whatever stands on the other side. The side from which you clicked the plane stays; Flip side keeps the other one. The edges of what goes are shown dim.
New part puts the image beside the part as a part of its own; a later change of the first does not reach it. After Join and Replace half a change of an earlier step does reach both halves.
The plane on an edge or a line of a sketch: X, Y, Z in the panel say along which axis it stands; without a choice it stands square to the sketch, or on an edge along the upward axis.
When the part has live cuts, Mirror makes them steps of the part first (the word `apply_tools` in its line): their tools are free and hidden then. Holes of bolts stay where the bolts are and are not mirrored.
Several rows selected in the tree: a right click on one of them, then Hide, Show or Delete, is for all of them.

## Commands
| Command | What it does |
|---|---|
| `mirror join [row <part>] about <plane>` | the part and its mirror image become one body: one step of its history. Refused when the two do not touch, or when the part is its own image already |
| `mirror replace [row <part>] about <plane> [keep <x> <y> <z>]` | what lies beyond the plane is cut away, the mirror image of the rest is joined. `keep`: a point on the side that stays; left out: behind a face (`face near`), else the side the normal points to |
| `mirror part [row <row>] about <plane>` | the mirror image as a row of its own: of a part, an instance, an assembly |

`<plane>` is `plane xy\|xz\|yz [at <mm>]`, `face near <x> <y> <z> [at <mm>]` (a flat face; `at` along its normal) or `through <x> <y> <z> normal <x> <y> <z>`, in the coordinates of the project. The line in the project holds the plane in numbers. `apply_tools` (written by the program): live cuts of the part become steps first.
In code: `row:mirror_join { about = {"plane", plane = "xz"} }`, `row:mirror_replace { about = {"face", point = {10, 0, 5}}, keep = {20, 0, 0} }`, `row:mirror_part { row = "Part.1", about = {"through", point = {0, 0, 0}, normal = {1, 1, 0}} }`.
New setting: `mirror.way` (join; replace, part). New action: `tool.mirror`. No new key.
