# Quick wins: what a walk through every menu found (B15)

The ribbons button by button are in docs/ribbons-check.md and are not repeated here. This list is what is missing,
grey or awkward, and can be done in hours (S), sorted by what the owner gains. A few M items at the end are worth it.

How checked: **run** = pictures of 0.0.99 pre 3 without a screen; **code** = source; **check** = taken from
docs/ribbons-check.md. Walked: tabs of both sets, right-click menus (face, edge, part row, sketch row, project row,
empty view, "More"), Settings pages (tables, Program, STL, Ribbon, Look, Add-ons, both number pages, one add-on
page), tool panels (fillet, hole, standard part, profiles, vase, gear, properties, distances, array, place, lists,
move, extrude, line), command line. Not walked by me: sheet panels, file windows, add-on corner lists, light theme.

## Big gain

| # | What | How | Size | Seen by |
|---|---|---|---|---|
| 1 | The set list opens far below its button (B2). | Open it at the button, as the button menus already do. | S | run |
| 2 | A middle click closes the outline that is being drawn (B7). | With the line tool, middle click ends the chain open. | S | run |
| 3 | The line tool keeps "Arc on" from last time and then refuses the first click (B7). | Start every new line on "Line". | S | code |
| 4 | Move does not take a sketch clicked in the view (B13). | A click on a sketch line, with Move on, picks that sketch. | S | run |
| 5 | Size numbers cannot be hidden (B10). | A setting and the button View > Show > Sizes. | S | run |
| 6 | World axes cannot be hidden (B4). | A setting and the button View > Show > Axes. | S | code |
| 7 | "Show > Sketches" and "Show > Auxiliary lines" are grey. | The same kind of switch as 5 and 6; do all four together. | S | check |
| 8 | No "Show all" and no "Show only this". | A button and two lines in the right-click menu; command `show all`, `show only row X`. | S | code |
| 9 | Right click on empty space does nothing. | Menu: Fit, Corner view, New sketch, Show all, Undo. | S | run |
| 10 | STL or STEP of a bolt says nothing clear about the thread (B17). | A small export panel, or at least a clear sentence. | S | run |
| 11 | "New sketch" is not in the group New of "direct" (B19). | Add the button. | S | check |
| 12 | Right click on a face offers no "select the part / assembly" and no "shift" (old 0c). | A group "Select" in the menu; "shift" = move the face along its normal. | S select, M shift | run |

## Good gain

| # | What | How | Size | Seen by |
|---|---|---|---|---|
| 13 | A part row's menu says **Cut** where it means "delete the part". Cut also means "subtract one body from another". | Ask the owner: keep "Cut" (his word for the scissors on faces) or write "Delete" for whole rows. | S | run |
| 14 | Rename is hidden under "More ..." for a part. In "direct" the lines Rename and "Move to another assembly" are grey. | Rename as a button in the menu; double click slowly or a key; make the two grey lines work. | S | run, check |
| 15 | The menus of sketch rows and of the project row are plain word lists, unlike the tool menus. | Give them the same buttons with icons. | S | run |
| 16 | Mouse wheel on the tabs does not switch them (B14). | Wheel = next tab, one setting for the direction. | S | code |
| 17 | Ribbon tabs cannot be moved, hidden or deleted (B9). | Four buttons on the Ribbon settings page. | S | code |
| 18 | Tabs do not light up under the mouse (B20, first step). | Hover colour on tabs. | S | code |
| 19 | Long texts in Settings are cut off (Program, STL, Add-ons pages). | Wrap, or show the full text under the mouse. | S | run |
| 20 | Settings has about 35 pages in one flat list; "Fasteners" / "Fastener sizes", "Bearings" / "Bearings 60" look like doubles (B16). | A tree with a few folders. | M | run |
| 21 | Settings switches are typed words and 0/1, under inside names (`fastener_threads 1`). | A tick box for yes/no, a list for fixed words. | M | run |
| 22 | No search in Settings. | A search field over names and explanations. | M | run |
| 23 | Panels Place and Properties want the row name typed ("selected"). | A click in the tree or view fills it (the panel already says "selected"). | S | run |
| 24 | The fillet list shows edges as "1 side 0 / 1 bottom". | Light the edge when the mouse is on its row (if it does not yet), and shorter words. | S | run |
| 25 | Opening the vase or gear panel: the preview overflows the view. | Fit the view to the preview once. | S | run |
| 26 | Grey lines in arrow menus say why only after a click. | Show the reason on hover. | S | check |
| 27 | Long tips are cut at the window's edge. | Wrap the tip. | S | check |
| 28 | Set "direct" does not fit a 1200 window: some buttons cannot be reached. | Groups that do not fit fold into one button with a list. | M | check |
| 29 | 13 commands have no button (rename, measure face, measure edge, prove, stepall ...). | Places proposed in ribbons-check.md; "What is this" mode in Distances; "All as STEP". | S | check |
| 30 | Ten things exist only in one of the two sets (Mark, Save .cdg, All as STL, Z is up ...). | Add to the other set, as listed in ribbons-check.md. | S | check |

## Buttons that are grey in "direct" and look cheap to build

| Button | How | Size |
|---|---|---|
| Rectangle turned (3 points) | three clicks, four lines | S |
| Circle touching two lines | formula exists for helper lines | S |
| Arc by center, start, end | the arc data is the same | S |
| Slot | two lines and two arcs, one click path | S |
| Point, Helper point (point, middle, center) | the named point "Mark" exists | S |
| Helper circle (3 kinds) | a circle marked auxiliary | S |
| Helper line: Bisector | one more helper | S |
| Fillet and chamfer of a sketch corner | replace two line ends by an arc or line | S-M |
| Turn, mirror, scale, copy of sketch lines | change the numbers of the lines | M together |
| Structure > More > Rename, Move to another assembly | commands exist | S |
| Set Center (point, selection, origin), named views | view state only | S |
| Perspective, Pan, Rotate, Zoom, Window buttons | pan, turn, zoom exist by mouse; only Window zoom is new | S |
| Picture to the clipboard | the picture renderer exists | S-M |
| Redo | keep the undone commands until a new one | M |
| Remove: through everything | the Extrude panel has "Through" | S |

All "exists" notes in this table are my reading of what the program already has; how hard each is, is an estimate.

## For steps 1 and 3 of the sequence (1 is the paused packet of window faults)

Take 1 to 11. Then 12 (the select group), 14, 15, 18 if there is room.
