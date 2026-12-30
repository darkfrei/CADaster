# CADaster icon catalog

Written for the worker who draws the icons. English, ASCII only. Everything here is a DESCRIPTION: draw only what fits the limits below.

Sections: 0 how to read - 1 STYLE - 2 pairs that must not be confused - 3 things and ideas (3a tree, 3b file, 3c sketch, 3d solid, 3e sheet metal, 3f standard parts, 3g view, 3h lists and panels, 3i add-ons and system, 3j future) - 4 summary table of picks.

## 0. How to read

Hard limits of the program: box 24 x 24 units, origin top left, y goes DOWN. An icon is a list of STROKES, a stroke is a polyline of straight segments (a curve = many short segments, a circle of radius 8 today = 12 segments). One line width, one colour, no fill, no text, no grey. Shown at 24 to 32 px; in the tree at 16 px (the same icon scaled by 2/3). Must read in black and white print and in light and dark theme. A good icon: 2 to 8 strokes, one idea.

Status of each thing:
- EXISTS(name): the program has an icon of that name today and it is a fair picture of the thing. Keep or polish.
- EXISTS(name, WEAK): the ribbon uses that icon today, but it is borrowed from another meaning (for example `cube` serves Part, Common, From block, Insert, Corner). Draw a proper one; the old name stays as a fallback.
- MISSING: nothing today.
- FUTURE: named in the project notes, not in the program yet (low priority, but draw ideas now).

Ideas: A, B, C (and D, E for the important things) are DIFFERENT pictures (different metaphor or different view), not mirrored copies. "Pick" is my choice with one reason. Where the pick and a neighbour thing would look the same, section 2 says how they differ.

Notation used in the ideas:
- (x,y) is a point. A stroke is written `[(x,y),(x,y),...]`; `closed` at the end means the last point returns to the first.
- `K` = the family cube (the existing `cube`): front square (4,9)-(15,20) closed; top `[(4,9),(9,4),(20,4),(15,9)]`; right `[(20,4),(20,15),(15,20)]`. 3 strokes.
- `SL` = the low slab: front (3,14)-(15,20) closed; top `[(3,14),(8,9),(20,9),(15,14)]`; right `[(20,9),(20,15),(15,20)]`.
- `SS` = the thin sheet slab (a sheet seen from above in the same oblique view): top `[(3,16),(8,11),(20,11),(15,16)] closed`; front edge `[(3,16),(3,18),(15,18),(15,16)]`; right `[(20,11),(20,13),(15,18)]`.
- `FP` = the floor plane (a sketch plane lying flat, same oblique view): `[(3,18),(15,18),(20,13),(8,13)] closed`.
- `DL(path, g)` = a DOUBLE LINE: the path drawn twice, the second copy shifted `g` units (normal g = 3) to the inside. It is the picture of a sheet seen from its edge.
- `node` = a corner point of a sketch: a 3 x 3 square closed, centered on the point.
- `AH(tip, direction)` = arrow head: two strokes of length 2.5 units at 45 degrees to the shaft, meeting in the tip.
- Badges: see 1.4.

## 1. STYLE (the rules that make 300 icons one family)

Derived from the 24 icons in `icons-today.rs`. Where they already agree I keep the rule; where they disagree I pick the majority and list the break in 1.9.

### 1.1 Box, margin, weight
- Live area 3..21 on both axes (margin 3). Allowed overshoot to 2 and 22 only for arrow tips, the long axis of a revolve/section, and badges. Never touch 0 or 24.
- Center of the box is (12,12). A symmetric icon is symmetric around x = 12 or y = 12 (or both).
- Visual weight: about one third of the live area is ink. If an icon looks empty, add the one idea that is missing, not decoration. If it has more than 8 strokes, remove detail.
- Spacing: two parallel strokes must be at least 3 units apart (2 px at 24, still 2 px at the 16 px tree size). Features smaller than 2 units do not exist. Only exception: the thin sheet (DL gap 3 is the minimum, never 2).
- No stroke may end exactly on another stroke from a different object in a way that looks like a join unless it IS a join. Gaps between separate objects: at least 2 units.

### 1.2 Curves and circles
- A circle of radius r is a regular polygon: 12 segments for r up to 8, 16 for larger (the existing `circle` is the 12-gon of radius 8 around (12,12)). Small circles (holes, radius 2 to 3) use 8 segments. Arcs use the same angular step (30 degrees for 12-gon style, 22.5 for 16).
- A circle that means "a circle tool or a round hole" has the center cross (arms 1 unit, as today). A circle that is part of a larger picture (a hole in a plate) has NO center cross.
- Fillets (rounded corners) have radius 3 and are 3 segments.

### 1.3 Projection of the solid ("the family cube")
- ALL 3-D pictures use ONE oblique view: the front face is drawn square-on, the depth goes up and to the right at 45 degrees (dx = +d, dy = -d). The top face and the right face are visible, the left, bottom and back are not (hidden edges are NOT drawn, except in the few "see-through" icons marked as such).
- Depth d = 5 for a front face of 11 (the existing `cube`). In general d = 0.45 x front width, rounded to a whole unit, never below 3 and never above 6. Everything stays on whole units, so the 45-degree edges are exact diagonals.
- This is `K` (see 0). Use K, SL, SS as the standard bodies. A solid is ALWAYS a K-like body drawn in this view. A part in a tree row is K at 16 px.
- Flat things that are not seen in 3-D (a sketch, a profile, a symbol) are drawn flat (no depth) so that "flat" itself means "sketch / 2-D".
- Do not use the 2:1 dimetric view (the existing `section` hexagon) any more; see 1.9.

### 1.4 Badges: small marks in a fixed corner
A badge is a tiny mark that changes the meaning of the main picture. It sits in a 5 x 5 square. The main picture is then drawn smaller (scale 0.8, kept in the lower left 3..18 x 6..21) so that nothing touches the badge. A picture never carries more than ONE badge.
- Top right, center (19,5): the OPERATION on the body.
  - add / plus: `[(16.5,5),(21.5,5)]`, `[(19,2.5),(19,7.5)]`.
  - cut / minus / remove: `[(16.5,5),(21.5,5)]` only.
  - new: a 6-ray asterisk of three strokes: `[(19,2),(19,8)]`, `[(16.4,3.5),(21.6,6.5)]`, `[(16.4,6.5),(21.6,3.5)]`.
  - common / both: a tiny closed diamond `[(19,2.5),(21.5,5),(19,7.5),(16.5,5)] closed`.
- Bottom right, center (19,19): the STATE or QUALIFIER.
  - off / hidden / disabled: a single slash across the main picture, `[(4,20),(20,4)]` drawn LAST (it crosses the picture; the picture must therefore be simple), or, for small pictures, the small slash `[(16,22),(22,16)]` over the badge square. Pick the big slash for eye/visibility, the small one for everything else.
  - several / pattern: three short ticks stacked `[(16.5,17),(21.5,17)]`, `[(16.5,19.5),(21.5,19.5)]`, `[(16.5,22),(21.5,22)]`.
  - warning: a small triangle `[(19,16.5),(22,22),(16,22)] closed` with no mark inside (too small), only used for the warning icon itself, not as a badge on others.
  - lock / fixed: a small closed square 4 x 4 with a short stroke on top, `[(17,20),(21,20),(21,23),(17,23)] closed` + `[(18,20),(18,18.5),(20,18.5),(20,20)]`.
- Top left, center (5,5): the DIRECTION: a small arrow head (AH) pointing the way the thing moves. Used rarely.
- Bottom left is never used by a badge (it is the base of the main picture).
- A badge is never larger than 5 units. At 16 px a badge is 3 px: it must still read as "a plus" or "a minus"; if it cannot, the tree uses the dedicated icon rather than the badge.

### 1.5 Arrows
- Shaft: a straight stroke, at least 6 units long. Head: AH, two strokes of 2.5 units at 45 degrees to the shaft, tip drawn as the corner of a 3-point stroke (as `move` and `extrude` do). One size of head everywhere (the existing `undo` has a bigger head; see 1.9).
- Direction of effect: an arrow that shows "pull / extrude / move" points up or to the right. An arrow that shows "turn" is a circular arc of at least 200 degrees with ONE head at its end, clockwise when seen from the viewer (the direction of the existing `revolve` arc).
- Never two arrow heads on one icon unless the thing is two-way (`move`).

### 1.6 Sheet versus solid
- SOLID = the family cube K (or SL, a bar, a cylinder drawn as K-view can, see 1.7). Closed shapes with an inside.
- SHEET = a DOUBLE LINE: the profile of the sheet is drawn as two parallel strokes 3 units apart, a bend is the same double line with the corner rounded: the outer curve of 3 short segments, the inner curve of 2 (see the existing `sheet`). The existing `sheet` does exactly this. When a sheet is shown in 3-D it is SS (thin slab: thickness 2, never 4) so that it can never be mistaken for the slab SL.
- A SHEET-METAL PART in the tree is the double-line profile with a flat tab (see tree.part_sheet). A normal part is K. A standard part is a bolt silhouette (see 3f). These three silhouettes are the "kinds" and must differ at 16 px by outline alone.
- "Flat blank" (flat pattern) is a flat closed outline with a dashed bend line (dashes are separate strokes of 2 units with 2 units gap).

### 1.7 Sketch versus plane versus body
- SKETCH = flat (no depth) outline drawn with node squares on its corner points and, optionally, the corner of a coordinate frame (an L of two strokes at the lower left, as today `sketch`, but see 1.9: the pencil is NOT part of the sketch object; it is the badge of "edit/new").
- PLANE = the floor parallelogram FP, no ink inside, optionally a small cross at its center. A plane never has nodes.
- BODY = K family, with ink only on edges.
- A cylinder in the family view: ellipse at the top (8-segment half-flat ellipse width 12, height 4) and two vertical sides, a half ellipse at the bottom; 4 strokes. Example: `[(5,7),(5,17)]`, `[(17,7),(17,17)]`, top ellipse closed, bottom half ellipse.
- Hole in a face: a circle (or ellipse in the oblique top face) with no center cross.

### 1.8 Lit, hidden and disabled states (no colour!)
The program shows a lit button by changing the background (the icon is drawn white on it). So no icon may rely on a colour. Disabled is drawn by the program in a dim colour. Therefore every icon must be a fully readable outline by itself.

### 1.9 Where the existing 24 icons break their own rules (fix when redrawing)
1. Three projections: `cube`, `extrude`, `assembly` use oblique 45 degrees, but with depth 5, 6 and 3; `section` uses a 2:1 hexagon (an isometric guess); `chamfer`, `front`, `revolve` are flat. Rule: oblique 45 with d from 1.3 for all solids.
2. `extrude` shows a see-through box (it draws the hidden back edges `(9,16)-(19,16)` and `(3,21)-(9,16)`) while `cube` hides them. Rule: hidden edges not drawn.
3. Margins: `extrude` goes to x = 23 and y = 2; `assembly` from x = 2 to 22; `section` from y = 2 to 23; `revolve` to 2 and 22; `front`, `save` use 3 and 21. Rule 1.1.
4. Arrow heads: `undo` has 4-unit legs, `move` and `extrude` 2.5. Rule: 2.5.
5. Reuse: one icon serves several meanings: `grid` is Grid, Theme, To XZ, Material; `hex` is Polygon, Standard, Settings, Holes; `cube` is Part, Common, Corner, Insert, From block; `chamfer` is Cut, Sinks, Chamfers; `front` is To XY and Look at; `section` is To YZ and Section; `save` is Save as, Save part, Save STEP, Save STL; `sketch` is Open; `angle` is Flange L and Flange Z; `perp` is Mirror; `assembly` is Fuse; `rect` is Fit and Sheet; `clear` is New project. These 14 reuses are the main reason for this catalog. Every ribbon id below gets its own picture.
6. `measure` has a rectangle on top that means nothing (a dimension line with a box); `line` has square end nodes of size 4 but `circle` and `rect` have no nodes: nodes mark "sketch object being drawn", fine for `line`, but be consistent: node = 3 x 3 (today 4 x 4).
7. `sketch` shows a pencil and an L frame: it is the icon of the verb "sketch" but is also used for "Open" and the tree row. Split: `tree.sketch_free` (flat outline with nodes) and `sketch.new` (outline + pencil/star badge).
8. `circle` has a center cross, `hex` has none; `hex` today stands for nuts and settings. Rule 1.2.
9. `clear` is a plain X (it is also New project): an X is the universal "close / cancel / clear"; give New project a page with a star.
10. `undo` is an arc with one head; there is no `redo`. Draw redo as the exact mirror (x -> 24 - x), the only place where mirroring is the design.

### 1.10 Naming of ids
`group.thing`. Groups follow the ribbon: `file.*`, `look.*`, `sketch.*`, `helper.*`, `aids.*`, `plane.*`, `model.*`, `combine.*`, `inspect.*`, `view.*`, `detail.*`, `new.*`, `edit.*`, `sheet.*`, plus the new groups `tree.*` (rows and states), `std.*` (standard parts), `ui.*` (lists, panels, small controls), `sys.*` (add-ons, system, messages), `future.*`. The picture file for an id is its id with `.` replaced by `_` (`sheet_flange_z`).

## 2. Pairs that must not be confused

For each pair: what tells them apart, so that the two icons stay different at 16 px and in black and white. "Key" is the one feature that must never be dropped.

| Pair | Key difference |
|---|---|
| extrude (add) vs extrude cut | add: arrow goes OUT of the top face, upward; plus badge. Cut: arrow goes INTO the face, downward, and the body has a pocket (a notch drawn into the top face); minus badge. The body is the same K; the arrow direction and the pocket are the signal. |
| extrude vs revolve | straight arrow along an edge vs a circular arc around a vertical axis line. Revolve always has the long axis stroke (12,2)-(12,22). |
| extrude vs extrude with angle (draft) | draft: the walls LEAN: the top face is smaller than the bottom (a truncated block). A plain extrude has vertical walls. |
| extrude vs twist | twist: the vertical edges are S-shaped or diagonal; a plain extrude has straight ones. |
| copy vs instance | copy: TWO separate solid bodies, equal size, no link between them. Instance: a body plus either a second body with dashed edges (ribbon, 24 px) or a chain-link mark at the corner (tree, 16 px): dashed or linked = "follows the original". |
| part vs sheet part vs standard part | part: K (solid cube). Sheet part: DL double-line profile with a bend. Standard part: a bolt silhouette (hex head + shank) or hex nut: it is the only kind with a hexagon. |
| sketch (free) vs sketch inside a part vs plane | free sketch: flat outline with nodes, nothing else. Sketch inside a part: same outline but on the top face of a small K (the sketch is "on" a body). Plane: only the empty parallelogram FP, no nodes, no outline. |
| plane vs sketch plane marker ("<- sketch") vs "To XY" | plane = FP. The marker is a small arrow head on the plane. The "To XY / YZ / XZ" commands are FP in three orientations with a thick edge (a double stroke on the named edge). |
| flange L vs flange Z | L: the wall goes up and STOPS (a plain upright). Z: the wall goes up and has a rim BENT BACK outward at the top (a step like a Z/hat). Draw the profile of the sheet with the double line; L has two bends in one direction counting plate-wall = 1 bend; Z = 2 bends in opposite directions. |
| flange Z vs flange with inward rim (lid) | Z: the rim points AWAY from the plate (outward); lid / `rim in`: the rim points over the plate (inward, a C shape). The arrow of the rim shows direction: left to right vs right to left over the plate. |
| flat blank (flat) vs fold back | flat blank: a flat closed outline with dashed bend lines (the part laid out). Fold back (bend up): the same outline with an arc arrow showing the flap rising. A blank has no arrow. |
| hide (command) vs hidden (state) | hide / show are verbs (actions): the eye with a SLASH is the state "hidden" and also the command `hide`; the eye alone = visible / `show`. To tell action from state, the command button gets an arrow head (AH) next to the eye; the tree state does not. |
| selected vs active | ACTIVE = the part new geometry goes into (a solid bar on the left of the row; icon: a small filled-looking pointer: a right-pointing triangle, closed). SELECTED = picked in the tree (a frame; icon: dashed corner brackets around the thing). They are two different marks and may be on one row. |
| fixed (`fix`) vs joined (`join`) | fix: a bolt/point pinned ONTO a mark (a pin with a point). Join: two marks linked by a line (a chain link or two bars with a link). |
| negative body vs hidden body | negative body: a body drawn with the "cut-out" idea: dashed edges, minus badge, it removes material. Hidden body: a body with the eye slash. A negative body can be visible or hidden, so the dashes belong to its shape and the slash is the state. |
| mirror (part) vs mirror (sketch) | mirror in solid: K and its reflected K across a dashed plane parallelogram; mirror in sketch: a flat triangle and its reflected triangle across a dashed line. |
| trim (sketch) vs trim (sheet) | sketch trim: two crossing lines with the end beyond the crossing removed; sheet trim: two sheet profiles overlapping and one corner clipped. |
| section view vs section plane (cut command) | section view (a display switch): a K with a clipped corner and hatching lines. The section plane for a sketch: a plane parallelogram standing through a body. Do not draw hatching in the plane icon. |
| fit vs zoom | fit: four corner brackets around a small body (all around). Zoom: a circle with a handle (magnifier). |
| turn (rotate part) vs rotate view | turn a PART: circular arrow around a K. Rotate the VIEW: circular arrow around a small coordinate frame / eye (no body). |
| move vs place | move: the 4-way cross as today (drag in 3-D). Place: a body with a dimension step (dx) = an arrow between two ghost positions. |
| warning vs error vs refusal | warning: triangle `[(12,3),(22,20),(2,20)]` with a dot. Error: closed circle with an X. Refusal ("!"): a speech bracket / hand: a rounded square with an exclamation mark. (No text, the mark is a stroke and a dot as a tiny square.) |
| hole vs countersink vs counterbore | hole: a plain vertical cylinder cut (two walls). Countersink: walls with a V-shaped widening at the top. Counterbore: walls with a stepped (square) widening at the top. |
| chamfer vs fillet (edge) vs round chamfer | chamfer: a straight diagonal cutting a corner. Fillet: a quarter-circle arc at the corner. Round chamfer (the cone command): a body with a circle on its face and a cone surface: the diagonal appears all around a circle. |
| thread (tag) vs threadform (print angle) | thread tag: a cylinder with 3 short diagonal ridges. Thread form: the profile of a thread tooth with an angle mark (the triangle flank). |
| bolt vs capscrew vs countersunk vs stud | bolt: hexagonal head wide; capscrew: round head with a hexagonal socket (a small hexagon inside a circle); countersunk: a cone head flush with a surface, socket inside; stud: no head, a plain bar with a point at the weld end. |
| washer vs thick washer vs nut | washer: a flat ring (thin), nut: a hexagon with a hole; thick washer: a ring with visible height. Nut has hexagon silhouette, washers have round ones. |
| level longest vs level shortest | longest: two bars, arrow to the taller bar's top; shortest: arrow to the shorter bar's top. The dashed level line sits at the top of the taller or the shorter bar. |
| tab Last / Standard / Most used / Custom | Last: a clock hand; Standard: a star-less diamond or a book; Most used: a ladder of three bars (a rank); Custom: a person-like mark is NOT allowed; use a pencil-sparked small plus. |
| save / save as / save part / save STEP / save STL | save: floppy. Save as: floppy + small pencil badge. Save part: floppy + K. Save STEP: floppy + the rod-and-nodes "STEP" glyph = a K made of straight edges only. Save STL: floppy + triangle mesh (a K with a diagonal in each face). |
| assembly (tree) vs group (folder) | assembly: two K bodies touching (as the existing icon); a folder would be a tab shape, not used. |
| copy vs duplicate row vs pattern | copy: two K; pattern: three or more K in a row with the "several" ticks; the count alone separates copy (2) from pattern (3+). |
| dimension (sketch) vs measure (3-D) | dimension: a dimension line with extension ticks under a flat outline; measure: the same line but beside a K and between an edge and a face. |

## 3. Things and ideas

Entry format: `### id - STATUS` then Meaning, ideas A..C (A..E for important things), Pick.
Tree icons are drawn at 16 px: keep to 2 to 6 strokes, nothing smaller than 3 units, no dashes shorter than 3 (use corner brackets or a ghost instead of dashes there).

### 3a. Tree rows and their states

### tree.assembly - EXISTS(assembly)
Meaning: a row that holds parts; new parts go into it.
- A: the existing picture, polished: a small K at lower left (front (2,13)-(10,21), depth 3) and a second K at upper right (front (13,6)-(19,12) closed, depth 3), the two touching at the corner (10,13)-(13,10). 6 strokes. Same as today, with depth 3 for both.
- B: a container: a rounded square (3,3)-(21,21), corner radius 3, and two small squares inside touching at one corner: (6,6)-(12,12) and (12,12)-(18,18). 3 strokes.
- C: an exploded pair: a K at the bottom (front (5,13)-(15,21), d 4) and a K above it (front (5,3)-(15,10), d 4) separated by 3 units, with a dashed vertical axis (12,11)-(12,12) as two short dashes. 6 strokes.
- D: hierarchy: one small square on top (9,3)-(15,8), two below (3,15)-(9,21) and (15,15)-(21,21), joined by an org-chart line `[(12,8),(12,12)]`, `[(6,12),(18,12)]`, `[(6,12),(6,15)]`, `[(18,12),(18,15)]`. 7 strokes.
- E: jigsaw: two puzzle pieces side by side, the left (3,6)-(11,18) with a knob on its right edge `[(11,10),(13,10),(13,14),(11,14)]`, the right piece (13,6)-(21,18) with the matching notch. 2 closed strokes.
Pick: A; the owner already knows it and it shows "several bodies together" at once.

### tree.part - EXISTS(cube, WEAK)
Meaning: a part, a solid body.
- A: K as is.
- B: K with a round hole on the front face: K plus an 8-gon circle radius 3 at (9.5,14.5) with no center cross. 4 strokes.
- C: an L-shaped extrusion in the family view: front `[(4,8),(10,8),(10,14),(16,14),(16,20),(4,20)] closed`; tops `[(4,8),(8,4),(14,4),(10,8)]`, `[(10,14),(14,10),(20,10),(16,14)]`; side `[(14,4),(14,10)]`, `[(20,10),(20,16),(16,20)]`. 5 strokes.
- D: a shaft/cylinder per 1.7: top ellipse closed (center (12,7), rx 7, ry 3), sides `[(5,7),(5,17)]`, `[(19,7),(19,17)]`, bottom half ellipse. 4 strokes.
- E: K with two short shine strokes on the front face `[(6,12),(9,12)]` and `[(6,15),(6,18)]` hinting at a solid face. 5 strokes.
Pick: A; it must be the neutral solid that every other solid icon is built from.

### tree.part_sheet - MISSING
Meaning: a sheet-metal part (flat plate with flanges).
- A: a bent sheet profile as a double line: `DL([(3,19),(15,19),(15,5)], 3)` with a rounded corner. Today's `sheet` icon in disguise.
- B: SS (thin slab) with one flange standing on its back edge: SS plus the wall as the closed rectangle (8,3)-(20,11) whose top edge is doubled by `[(8,5),(20,5)]`. 6 strokes.
- C: a hat profile (two bends in opposite directions): `DL([(3,18),(8,18),(8,7),(16,7),(16,18),(21,18)], 3)`.
- D: a channel: `DL([(4,5),(4,17),(7,20),(17,20),(20,17),(20,5)], 3)` (a U with rounded bends).
- E: SS with a dashed bend line across its top face from (9,16) to (14,11) as two dashes. 5 strokes.
Pick: B; it is 3-D like the part K but visibly thin, so tree rows show part and sheet part as a solid and a thin one. The profile ideas (A, C, D) are kept for the sheet tools of 3e.

### tree.part_standard - MISSING
Meaning: a standard part (bolt, nut, washer, stud) from the library.
- A: a bolt seen from the side, head up: head `[(6,3),(18,3),(18,8),(6,8)] closed`, shank `[(9,8),(9,21),(15,21),(15,8)]`, two thread ticks `[(9,13),(15,11)]`, `[(9,17),(15,15)]`. 4 strokes.
- B: a nut from above: the 6-gon of the existing `hex` plus a circle of radius 3 in the middle. 2 strokes.
- C: a bolt lying horizontally: head `[(3,6),(8,6),(8,18),(3,18)] closed`, shank `[(8,9),(21,9),(21,15),(8,15)]`, ticks `[(13,9),(15,15)]`, `[(17,9),(19,15)]`.
- D: a washer: circle radius 8 and circle radius 3.5, both at (12,12). 2 strokes.
- E: a hexagon of radius 7 with a smaller concentric hexagon of radius 3 (a nut with its hole as a hexagon, `hex` twice). 2 strokes.
Pick: A; the bolt is what most people mean by "standard part", and the hexagon head tells it apart from K at 16 px.

### tree.part_stock
Meaning: a part of a library of stock (a profile, a bar): it may be sawn and cut. Drawn in 0.0.54 as a short I-beam in the family view, the cut end filled with the ink. In the same version tree.part_standard became a plainer bolt (its old drawing is variant a) and tree.part_sheet a bent sheet seen from its end (the old one is variant b).

### tree.sketch_free - EXISTS(sketch, WEAK)
Meaning: a free sketch row (a part without a body: only outlines, `newsketch`).
- A: a flat closed four-corner outline `[(4,17),(7,6),(18,5),(20,17)] closed` with a node on each corner. 5 strokes.
- B: the L frame and a circle: `[(3,3),(3,21),(21,21)]` and a 12-gon circle radius 5 at (12,12) with no center cross, and a node at the center. 3 strokes.
- C: four corner brackets of a rectangle, each 4 units long, with a node in each corner (a "dotted" outline). 8 strokes (use for ribbon size only).
- D: two overlapping outlines: a circle radius 6 at (9,12) and a rectangle (12,6)-(20,18). 2 strokes.
- E: an open chain `[(3,18),(8,8),(14,16),(21,6)]` with a node at each point (a profile).
Pick: A; flat + nodes is the rule for "sketch" (1.7).

### tree.sketch_in_part - MISSING
Meaning: a sketch that belongs to a part (the sketches of a part in order; `eye sketch n`).
- A: SL with a small parallelogram drawn inside its top face: SL plus `[(7,12.5),(12,12.5),(15,10),(10,10)] closed`. 4 strokes.
- B: K with a circle of radius 3 on its front face (as tree.part B) and a node at the circle's center.
- C: K with a node (3 x 3 square) on each of the four corners of its FRONT face: "the front face is the sketch". 7 strokes.
- D: two flat outlines offset by (4,-4): (3,12)-(14,20) closed and (8,5)-(19,13) closed (the second one drawn only where it is not covered). Several sketches in order.
- E: FP with a circle (an ellipse of 8 segments, rx 3.5, ry 1.5) and a node at its center.
Pick: C; one look says "a body whose face is a sketch".

### tree.plane - MISSING (text mark `[=]` today)
Meaning: a plane row, sketches and new parts are put on it.
- A: FP only.
- B: FP with its normal: FP plus `[(12,16),(12,4)]` and AH at (12,4).
- C: the existing `front` square (4,4)-(20,20) with a center plus: the plane seen square on.
- D: two planes meeting: FP and an upright `[(8,13),(8,3),(20,3),(20,13)]` sharing the back edge.
- E: FP with a window grid: FP plus `[(9,18),(14,13)]` and `[(5.5,15.5),(17.5,15.5)]`.
Pick: A; the quietest, and it cannot be confused with a sketch (no nodes) or a body.

### tree.instance - MISSING (text `[I]` today)
Meaning: a row that is the same part once more; follows every change of the part.
- A: a solid small K at lower left (front (2,12)-(10,20), d 3) and a second K of the same size at upper right (front (13,6)-(21,14)) drawn with a dashed outline (dashes of 3, gaps 2). 
- B: K at 0.8 scale (lower left) with a chain link at the top right: two small closed rectangles `[(14,3),(19,3),(19,6),(14,6)] closed` and `[(17,5),(22,5),(22,8),(17,8)] closed`. For 16 px.
- C: an arrow to the original: a small square (14,14)-(21,21) at lower right, a diagonal `[(14,14),(7,7)]` with AH at (7,7), and a K (3,3)-(9,9) at upper left. The tree shows `[I] name -> target`; this is the same idea.
- D: K and "=": K at 0.8 scale and two short strokes `[(16,3),(22,3)]`, `[(16,6),(22,6)]`.
- E: K plus a small circular arrow top right (a loop of 7 segments with AH): "refers back".
Pick: B for the tree (survives 16 px), A for the ribbon button `model.instance`.

### tree.copy - MISSING
Meaning: a part of its own that started as a copy; no tie to the first.
- A: two solid K side by side without any link: K (front (2,11)-(10,19), d 3) and K (front (13,5)-(21,13), d 3). 
- B: the flat "two sheets" copy symbol: front square (3,9)-(15,21) closed and the back corner `[(9,9),(9,3),(21,3),(21,15),(15,15)]`. 2 strokes. Reads as "copy" everywhere, but is flat (not a body): use only in menus.
- C: K, arrow, K: a K at left (front (2,10)-(9,17), d 3), an arrow `[(10,14),(13,14)]` with AH at (13,14), a K at right (front (14,10)-(21,17), d 3).
- D: a K with a second, identical K behind it shifted by (3,-3), both fully drawn where visible (the copy lies exactly on the original until placed).
Pick: A; copy = two plain K, instance = K with a link or dashes.

### tree.hidden - MISSING (the program draws the eye in code; see view.eye_off)
Meaning: the row is hidden (eye closed; the text goes dim).
- A: the closed eye of `paint.rs` redrawn in the family: a lid arc `[(3,10),(7,14),(12,15.5),(17,14),(21,10)]` and three lashes `[(7,14),(5.5,17)]`, `[(12,15.5),(12,19)]`, `[(17,14),(18.5,17)]`.
- B: the open eye with a slash: eye outline (a 6-gon, `[(3,12),(8,7),(16,7),(21,12),(16,17),(8,17)] closed`) and a diagonal `[(4,20),(20,4)]`.
- C: a dim K: only its three corner brackets (a ghost, see tree.hidden_body B).
Pick: A at 16 px (the closed lid has fewer strokes crossing); use B in menus for "hide".

### tree.active - MISSING (text `active` today)
Meaning: the part that new geometry goes into.
- A: a right-pointing triangle `[(8,5),(8,19),(18,12)] closed`.
- B: a target: circles radius 8 and radius 3.5 at (12,12), no cross.
- C: an arrow entering a K: K at 0.7 (front (11,10)-(19,18)) and `[(2,14),(9,14)]` with AH at (9,14).
- D: a pencil tip pointing into a square: a pencil like `sketch` but small, over a square (4,10)-(14,20).
Pick: A; the standard "current item" mark.

### tree.selected - MISSING
Meaning: the row is selected (Shift/Ctrl+click picks several).
- A: four corner brackets: `[(3,7),(3,3),(7,3)]`, `[(17,3),(21,3),(21,7)]`, `[(21,17),(21,21),(17,21)]`, `[(7,21),(3,21),(3,17)]`.
- B: a square (4,4)-(20,20) with a check mark `[(8,12),(11,16),(17,8)]`.
- C: a dashed rectangle (4,6)-(20,18), dashes of 3 and gaps of 2 (the marching-ants selection).
- D: a pointer (as `select`) plus a small square under its tip.
Pick: A; clear at 16 px and not mistaken for "done" (the check).

### tree.fixed - MISSING
Meaning: a part fixed on a mark of another (`fix`, a bolt on a hole).
- A: a pushpin: head `[(8,3),(16,3),(15,9),(9,9)] closed`, bar `[(6,9),(18,9)]`, needle `[(12,9),(12,21)]`.
- B: a padlock: body `[(5,11),(19,11),(19,21),(5,21)] closed`, shackle `[(8,11),(8,7),(10,4),(14,4),(16,7),(16,11)]`.
- C: a bolt on a mark: the mark is a circle radius 3 with a cross at (12,18), the bolt (head `[(9,3),(15,3),(15,6),(9,6)] closed`, shank `[(10.5,6),(10.5,14)]`, `[(13.5,6),(13.5,14)]`) points at it.
- D: a point with a lock badge: circle radius 3 at (10,12) with center cross plus the lock badge (1.4) at the bottom right.
Pick: A; "pinned there" matches the meaning, a padlock suggests "read only".

### tree.joined - MISSING
Meaning: a part joined to another by a mark on a mark (`join`).
- A: two squares (3,8)-(9,14) and (15,10)-(21,16) joined by `[(9,11),(15,13)]` with a small circle radius 1.5 on each end.
- B: a chain link: two overlapping rounded rectangles `[(3,8),(14,8),(14,16),(3,16)] closed`, `[(10,8),(21,8),(21,16),(10,16)] closed`.
- C: two thin plates SS stacked and one dashed vertical axis through both (three dashes at x = 11.5).
- D: two arrow heads meeting: `[(3,12),(10,12)]` + AH at (10,12), `[(21,12),(14,12)]` + AH at (14,12), a node square between.
Pick: A for the tree; C for the ribbon button (it shows the "axis through two marks").

### tree.negative - MISSING
Meaning: a negative body (the hole of a bolt, a tool): it removes material where it stands.
- A: K drawn with broken edges (dashes 3/2) and a minus badge.
- B: a cylinder (1.7) with a minus badge.
- C: a SL slab with a round hole whose inner wall is visible: SL plus an ellipse (center (11.5,11.5), rx 4, ry 1.5) and `[(7.5,11.5),(7.5,14)]`, `[(15.5,11.5),(15.5,14)]`.
- D: the four corner brackets of K (a ghost) and a minus badge.
- E: the section through a hole: a rectangle (3,6)-(21,18) with a vertical cut-out `[(9,6),(9,18)]`, `[(15,6),(15,18)]` drawn as two dashes of the gap (the hole is the empty space).
Pick: B; a hole is almost always a cylinder and the minus says "removes".

### tree.hidden_body - MISSING
Meaning: a body that is hidden (eye closed) - the part is still there and still counts.
- A: K with the big slash `[(4,20),(20,4)]` (rule 1.4).
- B: K reduced to its corner brackets (6 strokes of 3 units): a ghost.
- C: K with a closed-eye badge top right (a 5-wide lid arc).
Pick: A; the slash is the family way of "off".

### tree.tool_part - MISSING
Meaning: a part that is used as the tool of cut/fuse/common: hidden, but moves the result along.
- A: a K with a small K cut out of its top corner (the result) and a dashed small K floating above it: result K + ghost.
- B: a pair: big K and small K side by side with an arrow from small to big `[(12,16),(15,16)]` + AH.
- C: a K with the minus badge and the slash small (bottom right).
Pick: B.

### tree.flat_blank - MISSING (the part made by `sheet.flat`)
Meaning: the flat pattern of a sheet part laid out as its own part.
- A: a flat strip (3,6)-(21,18) closed with two dashed bend lines at x = 8 and x = 16 (three dashes each).
- B: an unfolded box (cross shape): `[(8,3),(16,3),(16,8),(21,8),(21,16),(16,16),(16,21),(8,21),(8,16),(3,16),(3,8),(8,8)] closed` with the inner square (8,8)-(16,16) as four corner brackets.
- C: a strip with a double arrow along its length `[(4,12),(20,12)]` with AH at both ends and bend ticks `[(9,7),(9,17)]`, `[(15,7),(15,17)]`.
- D: a rectangle with corner reliefs: (4,5)-(20,19) with a small notch (3 x 3) cut from two corners.
Pick: B; the cross is the universal picture of "unfolded".

### tree.new_target - MISSING (the text `<- new`)
Meaning: new parts go into this assembly.
- A: assembly (tree.assembly A) with the "new" asterisk badge (1.4).
- B: an arrow entering the container: container square (8,6)-(21,19) and `[(2,12),(7,12)]` with AH.
- C: a flag: `[(6,3),(6,21)]` and a triangle `[(6,3),(18,7),(6,11)] closed`.
Pick: A.

### tree.sketch_target - MISSING (the text `<- sketch`)
Meaning: new sketches are drawn on this plane.
- A: FP with a pencil tip on it: FP plus a 3-stroke pencil as in `sketch` scaled to 0.6 standing on the plane.
- B: FP with the "new" asterisk badge.
- C: FP and a small AH pointing down onto it from above: `[(12,3),(12,10)]` + AH at (12,10).
Pick: C; it is the quiet one and a pencil is the "edit" badge elsewhere.

### tree.expand / tree.collapse - MISSING
Meaning: open or close a branch of the tree.
- A: closed triangle right `[(8,6),(16,12),(8,18)] closed` / down `[(6,8),(18,8),(12,16)] closed`.
- B: a square (5,5)-(19,19) with a plus / with a minus.
- C: a chevron `[(9,5),(16,12),(9,19)]` / `[(5,9),(12,16),(19,9)]`.
Pick: A; the usual and cheapest at 16 px.

### tree.mirrored - MISSING
Meaning: the part is shown mirrored in a plane of the world.
- A: a K and its reflection across a vertical dashed line at x = 12: left half-K and right half-K with a gap, three dashes between. 
- B: a triangle and its reflection: `[(3,18),(3,6),(10,18)] closed` and `[(21,18),(21,6),(14,18)] closed`, the dashed axis at x = 12.
- C: a K with a flip mark: two opposed arrow heads `[(3,4),(8,4)]` + AH at (8,4) and `[(21,4),(16,4)]` + AH at (16,4) above the K (front (6,10)-(18,21)).
Pick: B (flat triangles read at once, and the same picture works for sketch mirror).

### tree.error_row - MISSING
Meaning: a part that could not be built (a refusal of the kernel).
- A: K with a small triangle warning badge at the bottom right.
- B: K with an X over its front face `[(4,9),(15,20)]`, `[(15,9),(4,20)]`.
- C: broken K: K with a zigzag crack `[(9,4),(11,8),(8,12),(11,16),(9,20)]` over its front.
Pick: B.

### tree.root - MISSING
Meaning: the top level of the tree (`activate root`, `move ... to root`).
- A: a horizontal line with three nodes hanging `[(4,6),(20,6)]`, `[(6,6),(6,12)]`, `[(12,6),(12,12)]`, `[(18,6),(18,12)]`.
- B: a base line under two small K.
- C: a small house-like triangle: a plain "home" mark `[(3,11),(12,3),(21,11)]` and `[(6,10),(6,20),(18,20),(18,10)]`.
Pick: A.

### 3b. File, project, edit

Shared shapes: `PAGE` (a file) = `[(4,6),(12,6),(16,10),(16,21),(4,21)] closed` plus the fold `[(12,6),(12,10),(16,10)]` (drawn in the lower left so that a badge fits at the top right). `FOLDER` = back `[(3,19),(3,6),(9,6),(11,8),(19,8),(19,11)]`, front `[(3,19),(6,11),(21,11),(18,19)] closed`. `FLOPPY` = the existing `save`.

### file.new - EXISTS(clear, WEAK)
Meaning: a new empty project (the old one goes to project-old).
- A: PAGE with the "new" asterisk badge (1.4).
- B: an empty sheet of paper with a plus in its middle: PAGE (4,3)-(18,21) full size, plus `[(8,12),(14,12)]`, `[(11,9),(11,15)]`.
- C: a small empty K outline in dashed corner brackets (a blank scene) with the asterisk badge.
Pick: A; the page is "a document", the star is "new" everywhere.

### file.open - EXISTS(sketch, WEAK)
Meaning: open a saved project or an example from a list.
- A: an open FOLDER.
- B: an open tray `[(4,13),(4,20),(20,20),(20,13)]` with an arrow rising out of it `[(12,17),(12,4)]` + AH.
- C: PAGE with an arrow entering from the left `[(2,14),(8,14)]` + AH.
Pick: A.

### file.save - EXISTS(save)
Meaning: save (the working project is kept anyway; this names the file).
- A: the existing floppy (keep; it has 3 strokes).
- B: a tray with an arrow going down into it: `[(4,14),(4,20),(20,20),(20,14)]`, `[(12,3),(12,15)]` + AH at (12,15).
- C: PAGE with a check mark `[(7,14),(10,17),(14,12)]`.
Pick: A; everyone knows the floppy.

### file.save_as - EXISTS(save, WEAK)
Meaning: save the project under a name into the folder projects.
- A: FLOPPY at 0.8 scale with a pencil badge at the bottom right (three strokes: `[(15,21),(16,17),(21,12),(22,13),(17,18),(15,21)]` closed-ish, simplified).
- B: two floppies overlapped (back floppy as an L corner).
- C: FLOPPY with the "new" asterisk badge (a new file from this one).
Pick: A.

### file.save_part - EXISTS(save, WEAK)
Meaning: save the active part alone into the folder parts.
- A: FLOPPY at 0.7 scale in the upper left and a small K (front (11,13)-(18,20), d 3) at the lower right.
- B: a tray with K above and an arrow between: tray `[(4,15),(4,21),(20,21),(20,15)]`, K small (front (8,3)-(15,10)), arrow `[(12,11),(12,15)]` + AH.
- C: PAGE with a K inside (front (6,12)-(13,19), d 2.5).
Pick: A.

### file.insert_part - EXISTS(cube, WEAK)
Meaning: insert a saved part or sketch from the folder parts as a new part.
- A: a K (front (10,9)-(19,18), d 4) with an arrow entering from the left `[(2,14),(8,14)]` + AH at (8,14).
- B: a tray with K dropping into it from above: K small at the top, arrow down, tray at the bottom (as save_part B with the arrow reversed to point down onto K and the K sitting in the tray).
- C: PAGE with K inside and the "add" plus badge top right.
Pick: A; save_part and insert_part then are a pair (floppy+K and arrow+K).

### file.save_step - EXISTS(save, WEAK)
Meaning: write the selected part as a STEP file (exact solid, with true circles).
- A: PAGE (as file) with a K inside whose front face carries a small circle radius 2 (the true round hole): the smooth one.
- B: FLOPPY with a K badge (front (11,12)-(18,19)) and a small circle on its face.
- C: a K and a circle side by side, joined by a short bracket (neutral exchange), with an arrow out to the right.
Pick: A.

### file.save_stl - EXISTS(save, WEAK)
Meaning: write the selected part as an STL file (triangle mesh, for printing).
- A: PAGE with a K inside; the K's front face has a diagonal `[(6,19),(13,12)]` and the top face one too: the triangulated one.
- B: a triangle mesh patch: a 3 x 2 grid of triangles `[(3,18),(9,6),(15,18),(21,6)]` zigzag plus the base line and verticals. 4 strokes.
- C: a K with a small arrow pointing down onto it (it goes to the printer).
Pick: A; same file shape as STEP, only the triangles differ (pair rule).

### file.export - MISSING
Meaning: general export (group of STEP, STL, drawing).
- A: a square open at the top right (`[(11,5),(3,5),(3,21),(19,21),(19,13)]`) with a diagonal arrow `[(10,14),(21,3)]` + AH at (21,3).
- B: PAGE with an arrow leaving to the right `[(14,14),(21,14)]` + AH.
- C: a K with an arrow leaving its top face upward.
Pick: A.

### file.import - MISSING
Meaning: bring a foreign file in (STEP, STL).
- A: the same open square with the arrow pointing INTO it `[(21,3),(12,12)]` + AH at (12,12).
- B: PAGE with an arrow entering `[(2,14),(8,14)]` + AH.
- C: tray with an arrow down into it.
Pick: A (the mirror of export).

### file.examples - MISSING
Meaning: open an example project (folder examples).
- A: FOLDER with the "new" asterisk badge replaced by a small star-like plus: a FOLDER with `[(15,3),(15,8)]`, `[(12.5,5.5),(17.5,5.5)]`.
- B: a book `[(4,5),(12,7),(20,5),(20,19),(12,21),(4,19)] closed` and the spine `[(12,7),(12,21)]`.
- C: a graduate cap: the square top `[(3,9),(12,4),(21,9),(12,14)] closed` and `[(7,11),(7,16),(12,18),(17,16),(17,11)]`.
Pick: A; the book is kept for list.standard.

### look.settings - EXISTS(hex, WEAK)
Meaning: the settings window.
- A: three sliders: `[(3,6),(21,6)]`, `[(3,12),(21,12)]`, `[(3,18),(21,18)]` each with a node square 3 x 3 at x = 15, 8, 13.
- B: a gear: toothed outline of 8 teeth (outer radius 9, inner radius 6.5, teeth each 2 units wide) and a circle radius 2.5. 2 strokes of 32 and 8 points.
- C: a spanner head: a 12-gon circle radius 5 at (15,9) with a notch (a gap of 3 units on its upper right side) and a handle `[(11,13),(4,20)]`, `[(13,15),(6,21)]`.
Pick: A; plain and the nodes are family (sketch nodes).

### look.theme - EXISTS(grid, WEAK)
Meaning: switch light and dark colours (lit when light).
- A: a half-lit disc: a 16-gon circle radius 8 plus its vertical diameter `[(12,4),(12,20)]` and three hatch strokes on the right half `[(14,8),(18,8)]`, `[(14,12),(19,12)]`, `[(14,16),(18,16)]`.
- B: sun above moon: a small circle radius 3 with 4 short rays at the top, a crescent below.
- C: a lamp bulb `[(8,14),(7,10),(9,5),(15,5),(17,10),(16,14)]`, `[(9,17),(15,17)]`, `[(10,20),(14,20)]`.
Pick: A; two halves = two themes, and it works in print.

### edit.undo - EXISTS(undo)
Meaning: take back the last command.
- A: the existing arc, but with the 2.5 head (`[(11,6),(6,10),(11,14)]`) and the same tail.
- B: a U-turn arrow: `[(18,19),(18,10),(7,10)]` + AH at (7,10).
- C: a counter-clockwise ring of 270 degrees with the head at the top left.
Pick: A.

### edit.redo - MISSING
Meaning: do again what undo took back.
- A: the exact mirror (x -> 24 - x) of edit.undo A. The only place where mirroring is correct.
- B: the mirror of the U-turn.
- C: a clockwise ring with the head at the top right.
Pick: A.

### 3c. Sketch tools

Rules for this group: a sketch picture is FLAT (no depth); a tool that creates an object shows the object with `node` squares on its defining points (the points the person clicks); a tool that changes an object shows before (dashes) and after (solid) only if the picture stays at 2 to 8 strokes. `pencil` = the existing 6-point pencil of `sketch`: `[(8,17),(7,20),(10,19),(21,6),(19,4),(8,17)]`.

### sketch.new - EXISTS(sketch)
Meaning: a new sketch (on a plane, on a face, through an axis).
- A: FP with the "new" asterisk badge.
- B: the existing: axes `[(3,9),(3,21),(15,21)]`, `[(3,9),(9,9)]` and the pencil. Keep.
- C: a flat outline (3,8)-(15,19) with nodes, plus the asterisk badge.
Pick: B; it is already the word "sketch" for the owner.

### sketch.select - EXISTS(select)
Meaning: the pointer tool: click a line or circle, type its size.
- A: the existing arrow pointer.
- B: the pointer over a small dashed box (a selection) at its tip.
- C: an I-beam with a small square (type a value): `[(8,4),(16,4)]`, `[(12,4),(12,20)]`, `[(8,20),(16,20)]`.
Pick: A.

### sketch.line - EXISTS(line)
Meaning: click points; closes on the first point (a closed outline), Esc leaves a chain.
- A: the existing diagonal with 3 x 3 nodes at its ends (today 4 x 4).
- B: a line with a small crosshair at one end (the pen position).
- C: a line and a ghost second segment `[(19,5),(21,13)]` leaving the end: "go on clicking".
Pick: A.

### sketch.chain - MISSING (poly line; open chain for the sheet profile)
Meaning: an open chain of lines.
- A: a zigzag `[(3,18),(8,7),(14,15),(21,5)]` with a node at every point.
- B: a bent-sheet profile: `[(4,5),(4,18),(20,18)]` with nodes at the three points.
- C: three connected segments with the last one carrying an AH (still being drawn).
Pick: A.

### sketch.rect - EXISTS(rect)
Meaning: a rectangle by two opposite corners.
- A: the existing rectangle (3,6)-(21,18).
- B: the rectangle with nodes at two opposite corners (3,6) and (21,18).
- C: a rectangle with a small cross cursor at the lower right corner.
Pick: B; it says "two clicks".

### sketch.circle - EXISTS(circle)
Meaning: a circle by center and a point on the rim.
- A: the existing 12-gon with the center cross.
- B: a circle with a radius line `[(12,12),(20,12)]` and a node at the center.
- C: a circle with a node at the center and a node on the rim at (20,12).
Pick: C; the two nodes are the two clicks.

### sketch.arc - MISSING
Meaning: an arc (three points or center and ends).
- A: an upper arc of center (12,16), radius 10, 30 to 150 degrees `[(20.7,11),(17,7.3),(12,6),(7,7.3),(3.3,11)]` with a node at each end.
- B: a quarter arc, center (4,20), radius 14: `[(4,6),(8,6.7),(12,9),(15,12.5),(17.3,16),(18,20)]`; nodes at both ends.
- C: an arc with its dashed circle: A plus the rest of the circle as dashes.
- D: a pie: A plus the two radii from the center `[(12,16),(3.3,11)]`, `[(12,16),(20.7,11)]`.
Pick: A.

### sketch.polygon - EXISTS(hex, WEAK)
Meaning: a regular polygon by center and corner (or across flats).
- A: the existing hexagon with a node at its center and a radius line to the right corner `[(12,12),(21,12)]` with a node on the corner.
- B: a pentagon (so it does not read as a nut) with the center node.
- C: a hexagon with an across-flats dimension drawn at its left: `[(1.5,4.2),(1.5,19.8)]` is outside the margin, so shrink the hexagon to radius 7 and draw the dimension `[(3,5),(3,19)]` with AH at both ends.
Pick: A; keep the hexagon because the tool's default is 6 sides, the radius line separates it from tree.part_standard (nut).

### sketch.ngon_sides - MISSING
Meaning: the number of sides of the polygon (a field; the dropdown of ui).
- A: a triangle, a square and a pentagon in a row at 0.4 scale.
- B: a hexagon with a dot on one corner.
- C: a circle with a polygon inside it.
Pick: A (in menus only).

### sketch.point - MISSING
Meaning: a single point.
- A: a cross `[(12,8),(12,16)]`, `[(8,12),(16,12)]`.
- B: one node square 3 x 3 with four short ticks around it.
- C: the corner of a frame `[(3,3),(3,21),(21,21)]` and a node at (12,12).
Pick: A.

### sketch.mark - MISSING
Meaning: a named point in the sketch (bolts are fixed on it, parts joined by it).
- A: a cross with a small flag: cross `[(8,17),(16,17)]`, `[(12,13),(12,21)]`, pole `[(12,17),(12,4)]`, flag `[(12,4),(19,7),(12,10)] closed`.
- B: a map pin: circle radius 4 at (12,9) over `[(8.5,11),(12,20),(15.5,11)]`.
- C: a small tag: a closed shape `[(4,8),(15,8),(20,12),(15,16),(4,16)]` with a hole circle radius 1.5 at (7,12).
Pick: A; the cross is where the bolt goes, the flag is the name.

### sketch.aux - MISSING (command `aux`)
Meaning: a helper line through a point in a direction (not part of the body).
- A: a dash-dot line on the diagonal from (3,19) to (21,5): long dash `[(3,19),(8,15)]`, dot `[(10,13.5),(11,12.7)]`, long dash `[(13,11.2),(18,7.3)]`, dot `[(20,5.8),(21,5)]`.
- B: a long line with a node in the middle and an AH at both ends.
- C: a dashed horizontal line with a vertical dashed line crossing it (guides).
Pick: A.

### helper.parallel - EXISTS(parallel)
Meaning: a helper line parallel to a given line through a point.
- A: the existing two lines plus a node on the second line.
- B: the same with the second line dashed.
- C: two lines and the constraint mark `||` as two short strokes between them.
Pick: B; helper lines are dashed (the family rule for "helper").

### helper.square - EXISTS(perp)
Meaning: a helper line square to a given line through a point.
- A: the existing `perp` (the right-angle mark at the foot).
- B: with the vertical line dashed and a node at its top.
- C: a small T of a solid base and a dashed stem.
Pick: B.

### helper.angle - EXISTS(angle)
Meaning: a helper line at an angle (typed).
- A: the existing two lines with the arc.
- B: the same with the second line dashed and a node at its end.
- C: a protractor: a half-circle (12-gon half) with a radius at 40 degrees.
Pick: B.

### sketch.length - MISSING (command `len`)
Meaning: set the length of a line.
- A: a line `[(4,18),(20,18)]` with nodes, and above it a dimension line `[(4,11),(20,11)]` with AH at both ends and ticks `[(4,9),(4,16)]`, `[(20,9),(20,16)]`.
- B: a ruler: `[(3,9),(21,9),(21,15),(3,15)] closed` with four ticks down from the top edge `[(7,9),(7,12)]`, `[(11,9),(11,13)]`, `[(15,9),(15,12)]`, `[(19,9),(19,13)]`.
- C: a line with an "=" sign (two short strokes) on top: set to a value.
Pick: A.

### sketch.diameter - MISSING (command `dia`)
Meaning: set the diameter of a circle.
- A: a 12-gon circle radius 7 and a diagonal dimension `[(4,20),(20,4)]` with AH at both ends touching the rim.
- B: the diameter sign: a circle radius 5 at (12,12) cut by a stroke `[(6,18),(18,6)]`.
- C: a circle with a horizontal dimension `[(5,12),(19,12)]` and AH at both ends.
Pick: C; horizontal is easiest to read at 16 px.

### sketch.radius - MISSING
Meaning: set the radius of a circle or arc.
- A: a circle with a radius line `[(12,12),(19.5,6)]` ending in one AH at the rim.
- B: an arc quarter with the radius line.
- C: a circle with the center node and a short dimension tick.
Pick: A.

### sketch.trim - MISSING
Meaning: cut a line at the next crossing and remove the end.
- A: a horizontal line `[(3,12),(21,12)]`, a vertical line `[(12,3),(12,12)]` that stops at it, and the removed lower end as two short dashes `[(12,14),(12,16)]`, `[(12,19),(12,21)]`.
- B: scissors: two circles radius 2.5 at (6,17) and (6,7) and two blades crossing `[(8,15),(21,5)]`, `[(8,9),(21,19)]`.
- C: the crossing of two lines `[(3,3),(21,21)]`, `[(3,21),(21,3)]` with the lower right quarter drawn dashed.
Pick: A.

### sketch.extend - MISSING
Meaning: extend a line to the next line.
- A: a wall `[(19,3),(19,21)]`, a line `[(3,12),(13,12)]`, its extension as dashes `[(14.5,12),(16,12)]` and AH at (19,12).
- B: a line with a ghost continuation and a node on the wall.
- C: two lines forming a corner with the missing piece dashed.
Pick: A.

### sketch.offset - MISSING
Meaning: a parallel copy of an outline at a distance.
- A: two nested rectangles (3,5)-(21,19) and (7,9)-(17,15).
- B: an L path `[(3,20),(3,5),(21,5)]` and its parallel 4 units inside `[(7,20),(7,9),(21,9)]`.
- C: two concentric circles radius 8 and 4.
Pick: A.

### sketch.mirror - MISSING
Meaning: mirror lines in a sketch across a line.
- A: a dashed axis `[(12,3),(12,21)]` (dashes 3/2) and two triangles `[(3,18),(3,6),(10,18)] closed`, `[(21,18),(21,6),(14,18)] closed`.
- B: a diagonal axis and a node-and-ghost pair.
- C: two arrow heads facing each other across the axis.
Pick: A (same as tree.mirrored B on purpose).

### sketch.fillet - MISSING
Meaning: round a corner of a sketch.
- A: two lines meeting in a round corner: `[(4,3),(4,14),(4.8,17),(7,19.2),(10,20),(21,20)]`.
- B: A with a node on the arc's middle.
- C: a rectangle with only one corner rounded.
Pick: A.

### sketch.chamfer_corner - MISSING
Meaning: cut a sketch corner straight.
- A: `[(4,3),(4,13),(11,20),(21,20)]`.
- B: A with the removed corner as two dashes.
- C: a rectangle with one corner cut.
Pick: A; the sketch chamfer is flat (no depth), the solid `model.edge_chamfer` is 3-D (pair rule).

### sketch.dimension - EXISTS(measure, WEAK)
Meaning: dimension / type a size on a sketch element.
- A: the existing `measure` without the box on top: dimension line `[(3,17),(21,17)]`, extension ticks `[(3,13),(3,21)]`, `[(21,13),(21,21)]`, AHs at both ends.
- B: a rectangle (5,5)-(19,13) with a dimension line below.
- C: a vertical dimension next to a line.
Pick: B; the object above the dimension line tells "a sketch element is measured".

### sketch.move - MISSING (commands `moveline`, `movecircle`)
Meaning: move a line or a circle in the sketch.
- A: a line and its dashed ghost shifted `(4,4)`, with a short AH between.
- B: the 4-way arrow of `move`, smaller, over a small circle.
- C: a circle with a diagonal AH.
Pick: A.

### sketch.clear - EXISTS(clear)
Meaning: empty the open sketch.
- A: the existing X.
- B: an eraser: `[(3,15),(11,6),(21,11),(14,20)] closed` with a dividing stroke `[(7,10.5),(16,15.5)]` and a ground line `[(12,22),(21,22)]`.
- C: a bin: `[(6,7),(18,7)]`, `[(8,7),(9,20),(15,20),(16,7)]`, `[(10,4),(14,4)]`.
Pick: B; an X means "close", an eraser means "wipe the sketch".

### sketch.edit - MISSING (`edit sketch n`)
Meaning: open sketch n of the active part for editing.
- A: K with a small pencil on its top face.
- B: the flat outline with nodes and the pencil.
- C: a K and a loop arrow back to a flat outline (open it again).
Pick: A.

### sketch.on_face - MISSING
Meaning: a new sketch on the selected face.
- A: K with a smaller parallelogram drawn inside its top face, with nodes on its four corners.
- B: K with an AH pointing at the top face `[(3,3),(8,6)]`.
- C: K with the top face double-lined (a second parallelogram 2 inside).
Pick: C; the same "highlighted face" mark as in plane.xy A.

### sketch.add_on / sketch.cut_on - MISSING (`sketch add on n`, `sketch cut on n`)
Meaning: a new sketch on the top of what sketch n made, to add material / to cut.
- A: SL with a small flat outline above its top face and the plus badge / the minus badge.
- B: SL and an AH going up from the top face / down into it.
- C: SL with a bump on top (add) / SL with a pocket in its top (cut), no badge.
Pick: A (badges are the family rule); C for 24 px menus.

### sketch.make - MISSING (`make`)
Meaning: every separate outline becomes a part of its own.
- A: a flat circle and a flat rectangle on a ground line, each with a short AH up.
- B: one outline and three small K above it.
- C: a rectangle splitting into two K by a dashed line.
Pick: A.

### constraint marks - MISSING
Meaning: marks on sketch lines for rules (the program may show or set them later; these are `constraint.*`).
### constraint.horizontal
- A: a horizontal line with a short bar under its middle `[(3,10),(21,10)]`, `[(10,16),(14,16)]`. B: a line with two nodes and a level mark (a small triangle `[(10,14),(14,14),(12,17)] closed`). C: two horizontal strokes (one long, one short) stacked.
Pick: A.
### constraint.vertical
- A: a vertical line `[(10,3),(10,21)]` with a short bar beside it `[(15,10),(15,14)]`. B: a line with a plumb triangle below. C: two vertical strokes.
Pick: A.
### constraint.coincident
- A: two lines meeting `[(3,19),(12,12)]`, `[(21,19),(12,12)]` with a node at (12,12). B: two node squares overlapped. C: a point on a line `[(3,16),(21,16)]` with a node at (12,16).
Pick: A.
### constraint.tangent
- A: a circle radius 6 at (12,9) and the line `[(3,15),(21,15)]` touching. B: an arc blending into a line `[(3,16),(11,16)]`. C: two circles touching at one point.
Pick: A.
### constraint.equal
- A: two vertical lines of the same length `[(5,5),(5,19)]`, `[(19,5),(19,19)]` and the equal sign `[(9,10),(15,10)]`, `[(9,14),(15,14)]`. B: two circles of the same size with `=` between. C: two short ticks on two lines.
Pick: A.
### constraint.concentric
- A: circles radius 8 and 4 at (12,12) and a node in the center. B: circle and a node at its center with two cross marks. C: two circles with their center nodes joined.
Pick: A.
### constraint.midpoint
- A: a line `[(3,18),(21,18)]` with a node at (12,18) and a small triangle above it `[(12,8),(9,13),(15,13)] closed`. B: a line with a node and a short tick `[(12,12),(12,18)]`. C: a line with two equal dimension arcs left and right of the middle.
Pick: A.
### constraint.lock (a fixed point or line)
- A: the lock badge as a main picture: body `[(5,11),(19,11),(19,21),(5,21)] closed` with shackle. B: a node with a small square lock beside it. C: an anchor (a node with a bar under it).
Pick: A.

### aids.grid - EXISTS(grid)
Meaning: show or hide the grid of the sketch plane.
- A: the existing 2 x 2 lines pair.
- B: a 3 x 3 field of small crosses (arms 1.5) at x, y = 6, 12, 18.
- C: FP with two lines inside.
Pick: A; keep, and give `look.theme` its own picture.

### aids.snap - EXISTS(snap)
Meaning: the mouse sticks to points, helper lines and the grid.
- A: the existing magnet.
- B: a node square with a pointer arrow arriving at it.
- C: a circle radius 4 with a cross through it extended to the rim of a bigger circle radius 8.
Pick: A.

### plane.xy / plane.yz / plane.xz - EXISTS(front, section, grid; all WEAK)
Meaning: put the sketch (or the part) onto the plane XY (upright, seen from the front), YZ (upright, seen from +X, turned 90 degrees) or XZ (flat on the floor when Y is up).
- A: the family cube K with ONE face emphasised by a second outline 2 units inside it: XY = the front face, YZ = the right face, XZ = the top face. Three icons, one system. 4 strokes each.
- B: two axis arrows from an origin at (5,19): XY: x `[(5,19),(19,19)]` + AH and y `[(5,19),(5,5)]` + AH; YZ: y `[(5,19),(5,5)]` + AH and z `[(5,19),(14,10)]` + AH; XZ: x `[(5,19),(19,19)]` + AH and z `[(5,19),(14,10)]` + AH. A second 45-degree stroke is the depth z.
- C: the plane alone, no cube: XY = the square (4,4)-(20,20) closed; XZ = FP; YZ = an upright wall seen obliquely `[(7,20),(7,8),(17,3),(17,15)] closed`.
Pick: A; the cube gives the reader the orientation, so the three icons read as a set.

### sketch.look_at / view.at_sketch - EXISTS(front, WEAK)
Meaning: look straight at the sketch plane.
- A: an eye (the closed 6-gon of view.eye_on at 0.6 scale, centered at (12,5)) above the square (4,11)-(20,21), with `[(12,8),(12,10)]` + AH at (12,10).
- B: the square with four corner arrows pointing inward (a frame): `[(4,4),(20,4),(20,20),(4,20)] closed` and four AHs at the corners.
- C: a plane FP turned up to face the viewer: FP and an arc arrow to the square.
Pick: A.

### 3d. Solid tools

Rules for this group: bodies are K, SL or the cylinder of 1.7 in the family oblique view; an operation is an arrow or a badge on a body; the hole family (hole, countersink, counterbore, detail.*) uses a flat SECTION PROFILE of a plate (two horizontal lines with the hole as a gap in the upper line and two vertical walls), because a hole is only readable in section. A section profile never has hatching and never has depth.
Two more shapes: `NOTCHED K` = K with the cubelet of its upper right front corner removed: front `[(4,20),(4,9),(10,9),(10,14),(15,14),(15,20)] closed`, top `[(4,9),(9,4),(15,4),(10,9)]`, notch floor `[(10,14),(15,14),(20,9),(15,9)] closed`, notch wall `[(15,4),(15,9)]`, right face `[(20,9),(20,15),(15,20)]` (5 strokes). `JOINED K` = a big K at the lower left (front (3,12)-(13,21), depth 4) with a small K standing on its upper right corner (front (10,6)-(17,13), depth 3), drawn as one silhouette.

### model.extrude - EXISTS(extrude)
Meaning: pull the open sketch straight; adds material (or the first body).
- A: SL (a slab) with an arrow leaving its top face: SL plus `[(11,11),(11,2)]` and AH at (11,2) (5 strokes). The existing icon with hidden edges removed.
- B: a flat sketch outline with nodes at the front and a pull arrow along the depth direction: front rectangle (3,10)-(13,20) with 4 nodes, arrow `[(14,9),(21,2)]` with AH.
- C: a cylinder with an arrow up from its top ellipse: cylinder of 1.7 (center x 12, top y 11) plus `[(12,9),(12,2)]` + AH.
- D: K with the plus badge (family rule), no arrow.
- E: three stacked parallelograms FP (y = 20, 15, 10, each shifted 0) with an arrow up through them: the body grows layer by layer.
Pick: A; direct and similar to what the owner has seen.

### model.extrude_cut - MISSING (`extrude ... cut`; today the same button as extrude)
Meaning: pull a sketch on a face into the body to cut that deep.
- A: SL with an arrow going DOWN into its top face and the minus badge: SL plus `[(9,2),(9,11)]` + AH at (9,11) (the arrow starts above the slab, left of the badge), badge at (19,5).
- B: K (front (4,11)-(15,21), depth 4) with a round hole on its top face (an ellipse, rx 3.5, ry 1.5, center (12,8.5)) and an arrow down into it `[(12,2),(12,7)]` + AH at (12,7).
- C: the profile of a block with a rectangular notch cut from the top: `[(3,8),(9,8),(9,14),(15,14),(15,8),(21,8),(21,20),(3,20)] closed` and an arrow `[(12,3),(12,12)]` + AH (flat section view).
- D: NOTCHED K (the bite out of a corner).
- E: K with a pocket: top face with an inner parallelogram `[(7,9),(12,9),(15,6),(10,6)] closed` and two inner wall strokes `[(7,9),(7,12)]`, `[(12,9),(12,12)]`.
Pick: A; same slab and arrow as extrude, only the arrow's direction and the minus badge change (pair rule).

### model.extrude_angle - MISSING (`extrude ... angle`)
Meaning: pull with a draft angle: the walls lean inward.
- A: a frustum in the family view: front trapezoid `[(3,21),(15,21),(13,12),(5,12)] closed`, top `[(5,12),(9,8),(17,8),(13,12)]`, right `[(17,8),(20,16),(15,21)]`.
- B: a flat profile: a trapezoid `[(3,20),(21,20),(17,6),(7,6)] closed` and an angle arc at the lower left `[(8,20),(7.4,18.2),(6.2,16.8)]`.
- C: a cone frustum (cylinder with a narrower top ellipse): bottom half ellipse width 16, top ellipse width 10, two slanted sides.
Pick: A.

### model.extrude_twist - MISSING (`extrude ... twist`)
Meaning: pull while the outline turns evenly (a helical gear).
- A: three closed squares rotated 0, 20 and 40 degrees about (12,12), each of radius 8 (flat).
- B: a K whose vertical edges are S curves and whose top face is turned by 20 degrees.
- C: a drill-like cylinder with two diagonal flutes: cylinder of 1.7 plus `[(5,17),(19,9)]`, `[(5,13),(19,5)]` clipped to the body.
- D: an arrow up with a circular arrow around its shaft: `[(12,21),(12,3)]` + AH and an arc of 270 degrees radius 6 around (12,12) with its own AH.
Pick: A; readable at 16 px, and "rotate layers" is the idea.

### model.extrude_both - MISSING (first sketch with a negative height; symmetric pull)
Meaning: pull the first sketch to both sides of its plane.
- A: a low slab (front (3,11)-(13,15), depth 4) with one arrow leaving upward from its top face `[(9,9),(9,3)]` + AH at (9,3), and one leaving downward `[(9,16),(9,22)]` + AH at (9,22).
- B: a K centered around a horizontal line with two AH pointing away from it.
- C: two small K stacked with a plane between them.
Pick: B.

### model.revolve - EXISTS(revolve)
Meaning: turn the closed outline of the first sketch a full turn around the vertical line through the origin.
- A: the existing: axis `[(12,2),(12,22)]`, half profile `[(12,6),(19,6),(19,14),(15,18),(12,18)]`, the arc with arrow on the left. Keep; use the 2.5 head.
- B: a vase (a turned part): axis dashed and the right half of a vase profile `[(12,4),(17,6),(18,11),(15,15),(16,20),(12,20)]` with its mirror image drawn as a closed outline on the left.
- C: a cylinder with an arc arrow around it: cylinder of 1.7, arc `[(4,14),(6,19),(12,21),(18,19)]` + AH.
- D: a thin disc profile `[(14,5),(20,5),(20,19),(14,19)] closed`, the axis at x = 12 and an arc arrow above it.
- E: a globe: a circle radius 8 and an ellipse rx 3.5, ry 8 and the axis through it.
Pick: A.

### model.helix - MISSING (`helix`)
Meaning: the outline goes round the axis and climbs (a spring, a thread ridge).
- A: a spring: one zigzag stroke `[(5,5),(19,8),(5,11),(19,14),(5,17),(19,20)]` (each leg slants down to the right; the stroke reads as three coils).
- B: a sine path: `[(3,12),(5,6),(8,3),(11,6),(13,12),(16,18),(19,21),(21,18)]` with an AH at its end.
- C: a bolt's thread: two vertical lines `[(8,3),(8,21)]`, `[(16,3),(16,21)]` and four ticks `[(8,6),(16,4)]`, `[(8,10),(16,8)]`, `[(8,14),(16,12)]`, `[(8,18),(16,16)]`.
Pick: A.

### model.edge_chamfer - MISSING (a straight bevel of an edge)
Meaning: cut an edge of a body at 45 degrees.
- A: K with the top-front edge beveled: front `[(4,12),(15,12),(15,20),(4,20)] closed`, strip `[(4,12),(7,6),(18,6),(15,12)]`, top `[(7,6),(9,4),(20,4),(18,6)]`, right `[(20,4),(20,15),(15,20)]`.
- B: a flat corner profile with the corner cut: `[(3,21),(3,3),(14,3),(21,10),(21,21)] closed`.
- C: K with an arrow pointing at the top-front edge `[(2,3),(6,8)]` + AH.
Pick: A.

### model.edge_fillet - MISSING (a round of an edge)
Meaning: round an edge of a body.
- A: as edge_chamfer A, but the strip carries one extra line `[(5,10),(16.5,10)]` and its right end is a quarter arc.
- B: a flat corner profile with a rounded corner: `[(3,21),(3,3),(11,3),(14,4),(18,7),(21,10),(21,21)] closed`... use a three-segment arc.
- C: K with its front-top corner replaced by an arc: arc of radius 4 on the right face.
Pick: A (pair with edge_chamfer: bevel strip versus strip with a tangent line).

### model.chamfer - EXISTS(chamfer, WEAK) (the round chamfer: a circle on a face, a cone cut around it)
Meaning: everything outside the cone through the circle is cut away (bolt heads, nuts).
- A: the existing: a corner profile with chamfer lines. Keep.
- B: a cylinder whose top is cone-cut: cylinder of 1.7 with a flat circle in the top and a cone ring: two nested ellipses on top (rx 7 and rx 4) joined by two short strokes.
- C: a hex-nut-like block: K with a circle on its top face and a diagonal `[(4,9),(8,5)]` cutting the corner off (the cone slices the corners).
Pick: B.

### model.hole - EXISTS(hex, WEAK for detail.holes) / MISSING as a tool (`hole`)
Meaning: a hole (negative body) around an axis, from..to.
- A: the plate profile: a top line `[(3,6),(9,6)]`, `[(15,6),(21,6)]`, a bottom line `[(3,19),(9,19)]`, `[(15,19),(21,19)]`, walls `[(9,6),(9,19)]`, `[(15,6),(15,19)]` (a section of a plate with a hole).
- B: SL with an ellipse hole on its top: SL plus an ellipse (rx 4, ry 1.5) and two inner wall strokes.
- C: a drill: shaft `[(12,3),(12,15)]`, tip `[(9,15),(12,21),(15,15)]`, two flutes `[(9,6),(15,8)]`, `[(9,10),(15,12)]`.
- D: a circle with an arrow into it: a 12-gon circle radius 6 at (12,15) and an arrow `[(12,2),(12,8)]` + AH at (12,8).
Pick: A (the family hole icon; countersink and counterbore are variants of it).

### model.countersink - MISSING
Meaning: a hole with a conical widening at the start (for countersunk screws).
- A: the plate profile with a V at the top of the hole: `[(3,6),(6,6),(9,10),(9,19)]` and the mirror `[(21,6),(18,6),(15,10),(15,19)]` and the bottom lines.
- B: a countersunk screw head sitting flush: a flat top line `[(3,6),(21,6)]`, the cone `[(6,6),(9,12)]`, `[(18,6),(15,12)]`, a shank `[(9,12),(9,20)]`, `[(15,12),(15,20)]`.
- C: SL with two concentric ellipses on its top joined by two short strokes.
Pick: A.

### model.counterbore - MISSING
Meaning: a hole with a flat-bottomed wider step at the start (for cap screws).
- A: the plate profile with a step: `[(3,6),(6,6),(6,11),(9,11),(9,19)]` and the mirror `[(21,6),(18,6),(18,11),(15,11),(15,19)]` and the bottom lines.
- B: a cap screw head sunk into the step: a rectangle head (6,6)-(18,11) over a shank `[(9,11),(9,19)]`, `[(15,11),(15,19)]` and the step walls.
- C: SL with two concentric ellipses on top and a short vertical wall between them.
Pick: A.

### model.thread - MISSING (`thread` tag on a hole or cylinder)
Meaning: a thread tag; the body stays smooth.
- A: a bare shank with ticks: `[(8,4),(8,20)]`, `[(16,4),(16,20)]`, `[(8,20),(16,20)]`, ticks `[(8,8),(16,6)]`, `[(8,12),(16,10)]`, `[(8,16),(16,14)]`.
- B: a hole with threads: the plate profile of model.hole with ticks across the walls.
- C: a sawtooth line `[(3,18),(6,12),(9,18),(12,12),(15,18),(18,12),(21,18)]` over a base `[(3,18),(21,18)]`.
Pick: A (no head: a bolt has a head, so std.bolt and thread differ).

### model.shell - MISSING
Meaning: hollow a body, leave a wall.
- A: K with an open top: front `[(4,9),(4,20),(15,20),(15,9)]`, top outline `[(4,9),(9,4),(20,4),(15,9)] closed`, inner opening `[(6,9),(10,6),(18,6),(13,9)] closed`, inner wall `[(6,9),(6,17)]`, right face `[(20,4),(20,15),(15,20)]`.
- B: a U profile: `[(3,5),(3,20),(21,20),(21,5)]` and `[(7,5),(7,16),(17,16),(17,5)]`.
- C: a K and a smaller K inside it, both fully drawn (see-through).
Pick: B for 16 px, A for 24 px.

### combine.cut - EXISTS(chamfer, WEAK)
Meaning: select two parts: the second is cut out of the first.
- A: NOTCHED K with the minus badge.
- B: a block with a round bite: square `[(3,6),(21,6),(21,21),(3,21)] closed` with a circle radius 5 at the top right corner replacing the corner (arc drawn as 3 segments).
- C: the Venn picture: two overlapping squares (3,5)-(14,16) and (10,8)-(21,19); hatch strokes `[(4,10),(7,7)]`, `[(4,14),(9,9)]` in the part of the first square that is not overlapped.
- D: a pin through a block: SL with an ellipse hole and a cylinder (1.7) standing in it, with the minus badge.
- E: big K and small K side by side with an AH from the small to the big and the minus badge.
Pick: A.

### combine.fuse - EXISTS(assembly, WEAK)
Meaning: select two parts: the second is joined onto the first.
- A: JOINED K (one silhouette) with the plus badge.
- B: the union outline of two squares `[(3,5),(14,5),(14,8),(21,8),(21,19),(10,19),(10,16),(3,16)] closed`.
- C: the Venn picture with hatching over the whole union (6 strokes: too heavy at 16 px, use at 24 only).
- D: two K side by side (front (2,10)-(10,18) and (12,10)-(20,18), d 3) with a node (3 x 3 square) on the seam between them at (11,14).
- E: two puzzle halves touching: jigsaw pieces of tree.assembly E, drawn as one outline.
Pick: A.

### combine.common - EXISTS(cube, WEAK)
Meaning: select two parts: the first keeps only what both hold.
- A: two overlapping K (front (3,8)-(12,17) and (8,12)-(17,21), depth 3) with the diamond badge; the overlap is not drawn separately.
- B: the Venn squares (3,5)-(14,16) and (10,8)-(21,19) with three short hatch strokes inside the overlap rectangle (10,8)-(14,16): `[(10,12),(12,10)]`, `[(10,15),(14,11)]`, `[(12,16),(14,14)]`.
- C: two circles r6 at (9,12) and (15,12) with the lens between them traced twice (a second stroke 2 units inside).
- D: K with the diamond badge.
- E: a cube cut by a sphere: K with rounded corners: all eight corners replaced by arcs (3 visible).
Pick: C (a lens is the common picture) with D as the family-rule alternative.

### combine.combine - MISSING (`combine`: take back every cut, fuse, common)
Meaning: the part is plain again; the tools are shown again.
- A: JOINED K and an arrow back that splits it into two K: K, arrow `[(11,12),(14,12)]` + AH, two K.
- B: a counter-clockwise arrow around a small K (undo of the boolean).
- C: the Venn squares with an X over the overlap.
Pick: A.

### combine.mirror - EXISTS(perp, WEAK)
Meaning: the selected part becomes its mirror image in a plane of the world.
- A: a K and its mirror image across a dashed vertical plane: left K (front (2,10)-(9,17), d 3), dashed vertical plane `[(12,3),(12,21)]`, right K mirrored (front (15,10)-(22,17) with the depth going up-LEFT).
- B: two triangles across a dashed axis (as sketch.mirror A).
- C: a butterfly: two mirrored wings `[(12,12),(4,5),(4,17)] closed`, `[(12,12),(20,5),(20,17)] closed`.
Pick: A in the ribbon (solid world), B in the tree (tree.mirrored).

### combine.mirror_copy - MISSING (macro `mirror-copy`)
Meaning: a mirrored copy of the part (a left and a right part).
- A: combine.mirror A with the plus badge.
- B: K, a dashed axis, and a second K drawn solid (both solid: it is a new part).
- C: the butterfly with a small plus.
Pick: B.

### model.copy - MISSING (`copy`)
Meaning: a part of its own with the same sketches; no tie to the first.
- A: tree.copy A (two solid K).
- B: the two-sheets copy symbol (tree.copy B) with a K inside the front sheet.
- C: K with an arrow to a second K (tree.copy C).
Pick: A.

### model.instance - MISSING (`instance`)
Meaning: the same part once more; follows every change.
- A: tree.instance A (a K and a dashed K).
- B: tree.instance B (a K with the chain link).
- C: a K and an arrow pointing back to it (tree.instance C).
Pick: A.

### model.pattern_row - MISSING
Meaning: copies in a row at a step.
- A: three small K in a row on the ground line, the "several" ticks as badge.
- B: a row of three circles (radius 3 at x = 5, 12, 19, y = 9) and a dimension line below `[(5,18),(12,18)]` with AH.
- C: a K and two ghost K stepping up and right, with an arrow along the row.
Pick: A.

### model.pattern_circle - MISSING
Meaning: copies around a circle.
- A: six small circles (radius 1.5) on a circle of radius 8 about (12,12) and an arc arrow outside.
- B: three small K at 120 degrees around the center node.
- C: a bolt circle: four holes (circle radius 2) at the corners of a diamond of radius 7 and the center cross.
Pick: A.

### model.move - EXISTS(move)
Meaning: move the selected parts (drag an arrow, or type the way).
- A: the existing four-way cross with 2.5 heads.
- B: K with three axis arrows (x right, y up, z diagonal) from one corner.
- C: K and a ghost K shifted up-right with an arrow between (place).
Pick: A.

### model.turn - MISSING (`turn`)
Meaning: turn rows around an axis of space through a center.
- A: K at 0.7 scale with a circular arrow around its vertical axis: ellipse arc `[(3,13),(5,17),(12,19),(19,17),(21,13)]` with an AH at the right end.
- B: a ring arc of 270 degrees radius 8 with AH at its end and a node at the center.
- C: K tilted by 20 degrees (the front face a rotated square) and a small AH.
Pick: A.

### model.place - MISSING (`place dx dy dz`)
Meaning: move rows by a step in space.
- A: a ghost K and a solid K shifted by (6,-6) with a dimension arrow along the shift.
- B: a K on a ruler: K (front (3,8)-(11,16)) and a ruler under it `[(3,19),(21,19)]` with ticks at 3, 9, 15, 21 and an AH.
- C: three short axis arrows with a K at the end of the Z arrow.
Pick: A.

### model.fix / model.join - MISSING (`fix`, `join`)
Meaning: put a part on a mark and let it follow / join two parts by marks.
- A: fix = tree.fixed A (pushpin), join = tree.joined A (link between two squares).
- B: fix = a bolt over a mark cross; join = two plates and a dashed axis (tree.joined C).
- C: fix = the lock; join = two arrows meeting.
Pick: A for both (pin = fix, link = join).

### new.plane - MISSING (`plane`)
Meaning: a new plane row.
- A: FP with the "new" asterisk badge.
- B: FP with the plus badge.
- C: FP and an upright FP crossing it (two planes) with the asterisk.
Pick: A.

### inspect.section / view.section / sketch.section - EXISTS(section)
Meaning: show the bodies cut open by the plane of the open sketch (only the picture).
- A: K with a cutting plane: K plus a vertical dashed line at x = 12 and three hatch strokes on the cut right half `[(13,8),(16,6)]`, `[(13,12),(18,8)]`, `[(13,16),(18,12)]`, the axis `[(12,2),(12,23)]`: the existing `section` redrawn in the family view (the hexagon becomes K).
- B: K with an upright plane through it: K plus the parallelogram `[(9,3),(9,18),(18,18),(18,3)] closed` drawn over it.
- C: a cylinder cut along its axis with the cut face hatched: cylinder of 1.7 with its right half open and 3 hatch strokes.
- D: a saw-cut: K with a diagonal `[(4,20),(20,4)]` and a small arrow.
Pick: A.

### inspect.measure - EXISTS(measure)
Meaning: click an edge, then a flat face: the distance square to the face.
- A: the existing with the odd box replaced by a small K above the dimension line: K (front (8,3)-(14,9), d 3), dimension line `[(3,18),(21,18)]` with the end ticks and AHs.
- B: a ruler `[(3,9),(21,9),(21,15),(3,15)] closed` with four ticks.
- C: calipers: a jaw `[(4,4),(4,20)]`, `[(4,20),(8,20)]`, slider `[(16,4),(16,20)]`, `[(16,20),(12,20)]`, between them a dimension AH pair.
Pick: A.

### model.material - EXISTS(grid, WEAK)
Meaning: set the material (colour, density, elasticity).
- A: a hatched square (4,4)-(20,20) with 4 diagonal strokes (the drawing hatch for material).
- B: a bar: SL (a low slab) with two short diagonal shine strokes on its front face `[(5,16),(8,16)]` and `[(5,18),(10,18)]`.
- C: a layered slab: three stacked SS of decreasing width.
- D: a crystal lattice: nine small nodes in a 3 x 3 grid joined by thin lines (a matrix).
Pick: A; and it no longer shares a picture with `aids.grid`.

### model.color - MISSING
Meaning: set a colour of its own for the part.
- A: a drop `[(12,3),(17,10),(18,14),(15,19),(9,19),(6,14),(7,10)] closed`.
- B: a brush: a diagonal handle `[(20,3),(11,12)]`, a ferrule `[(11,12),(9,14)]`, a blob `[(9,14),(5,15),(4,19),(8,20),(10,17)]`.
- C: a palette: a rounded blob `[(4,12),(6,6),(12,4),(19,6),(20,12),(16,14),(15,18),(9,20),(4,16)] closed` and three small circles radius 1.5.
Pick: A.

### detail.holes / detail.sinks / detail.chamfers - EXISTS(hex, chamfer, chamfer; WEAK)
Meaning: show the negative bodies' holes / the countersinks and counterbores / the chamfer on hole edges (switches of the View tab).
- A: three section profiles: holes = plain walls (model.hole A), sinks = countersink V plus a step (a V on the left, a step on the right), chamfers = plain walls with a small 45 degree chamfer `[(3,6),(7,6),(9,8)]`.
- B: the same three on SL (an ellipse with different rims).
- C: three bolt heads in section: hex head, countersunk head, rounded head.
Pick: A (reuses model.hole, countersink, counterbore; only the chamfer is new).

### 3e. Sheet metal

Rules for this group (they make the group one family, and keep it apart from solids):
- TOOLS that bend or flange are drawn as PROFILES: a double line `DL(path, 3)` seen from the edge of the sheet, bends with rounded outer corner. The plate is the horizontal part (lower), the wall rises at the right.
- PARTS and states of sheet metal are drawn as SS (thin slab, thickness 2) in the family oblique view.
- The wall always stands at the right end of the plate, the rim at the top; so L, Z, lid read left to right the same way: L = plate + wall, Z = plate + wall + rim going OUT (right), lid = plate + wall + rim going back IN (left).
- Views of a wall "from outside" (rim, inset, slit, ends) are flat front views with a thick bottom bar (the plate edge `[(3,19),(21,19)]` and `[(3,21),(21,21)]`).
- A dashed line (dashes 3, gaps 2) = a bend line or a level line; never a body edge.

### sheet.sheet - EXISTS(rect, WEAK)
Meaning: the first sketch of the part becomes a sheet (flat from a closed outline, bent from an open chain).
- A: SS (the thin slab) alone: the "sheet" word of the family.
- B: the existing `sheet` picture: `DL([(3,6),(3,16),(5,19),(8,20),(21,20)], 3)` with a gentle rounded bend. Keep as the generic sheet-metal picture (but not for flat blank).
- C: a flat closed outline `[(3,6),(21,6),(21,15),(3,15)] closed` with the inner line 2 units inside along ONE edge only `[(3,13),(21,13)]` (thickness on one side).
- D: a flat strip with a wave: `DL([(3,12),(7,8),(12,12),(17,16),(21,12)], 3)` (sheet that may bend).
- E: SS with a small caliper on its edge: SS plus `[(21,11),(21,13)]` ticks and AHs.
Pick: A; the thin slab is the one body that only sheet metal uses, so it is also the right word for the tab.

### sheet.plate - MISSING (`sheet.plate`)
Meaning: a closed outline becomes a flat sheet.
- A: SS with a node on each of its four top corners (it is made of a sketch).
- B: a flat rectangle (3,5)-(21,19) with a second outline 2 inside along its lower edge only.
- C: a flat rectangle with a circle radius 2.5 hole at (12,12) and the thickness mark `[(3,21),(21,21)]`.
- D: `DL([(3,10),(21,10)], 3)` (a straight strip seen from the edge) with a thickness dimension at its end: `[(21,10),(21,13)]` and two AHs.
- E: SS with a small double arrow across its edge.
Pick: A.

### sheet.profile - MISSING (`sheet.profile`)
Meaning: an open chain of lines becomes a bent sheet, every corner a bend.
- A: a hat `DL([(3,18),(8,18),(8,7),(16,7),(16,18),(21,18)], 3)` with a node on each of the six chain points.
- B: an L `DL([(4,5),(4,19),(20,19)], 3)` with three nodes.
- C: a zigzag chain with nodes and its parallel copy 3 units to its left (the material lies left of the line).
- D: a U `DL([(4,5),(4,17),(7,20),(17,20),(20,17),(20,5)], 3)`.
- E: an S: `DL([(3,6),(10,6),(10,18),(21,18)], 3)`.
Pick: A.

### sheet.tray - MISSING (`sheet.tray`)
Meaning: a box folded from one sheet: floor, then the same bends on all four sides.
- A: a low open box in 3-D: SL with open top (as model.shell A but 6 units tall) and thin walls.
- B: an open box in profile with an outward rim: `DL([(3,5),(6,8),(6,17),(9,20),(15,20),(18,17),(18,8),(21,5)], 3)`.
- C: the cross-shaped blank with arrows folding up on all four sides: tree.flat_blank B plus four short AH pointing up.
- D: a baking tin: `DL([(3,6),(6,19),(18,19),(21,6)], 3)` (walls lean outward).
- E: a tray in the oblique view seen from above: FP floor and four short walls as SS pieces.
Pick: D; two strokes, readable at 16 px, and the leaning walls are what `bend <angle>` is about.

### sheet.box - EXISTS(cube, WEAK) ("From block")
Meaning: a sheet-metal box with the outer shape of a block.
- A: a thin-walled open box: K with its top face open: front `[(4,9),(4,20),(15,20),(15,9)]`, right `[(20,4),(20,15),(15,20)]`, top outline `[(4,9),(9,4),(20,4)]`, plus an inner outline 2 units inside the top opening `[(6,9),(10,6),(18,6),(13,9)] closed`.
- B: a K, an arrow, and the cross-blank: small K (front (3,8)-(10,15)), arrow, small cross.
- C: K with dashed bend lines on its four vertical edges.
- D: K with a hinged lid: K lower (front (4,12)-(15,21), depth 4) and the lid as a thin parallelogram lifted at the back `[(8,8),(19,8),(19,3),(8,3)] closed`.
- E: an open box and a block: K at the left, SS-walled box at the right, an equals sign.
Pick: A.

### sheet.flange_l - EXISTS(angle, WEAK) ("Flange L")
Meaning: bend one side of the flat sheet up as a plain wall.
- A: `DL([(3,19),(15,19),(15,4)], 3)` with a rounded outer bend and a small angle arc `[(9,19),(9.5,17),(11,15.5)]` at the corner.
- B: the wall leaning at 60 degrees: `DL([(3,19),(12,19),(18,5)], 3)`.
- C: the plate and a curved arrow from the plate to the vertical: plate `DL([(3,19),(13,19)],3)` and an arc arrow `[(14,16),(17,12),(17,6)]` + AH.
- D: L with node marks at both ends of the bend.
- E: L with a height dimension `[(21,5),(21,19)]` + AHs.
Pick: A.

### sheet.flange_z - EXISTS(angle, WEAK) ("Flange Z")
Meaning: a wall with a rim bent back level on top, outward.
- A: `DL([(3,19),(10,19),(10,6),(21,6)], 3)`: plate, wall, rim going right.
- B: an L with an arrow along the rim pointing out `[(11,4),(21,4)]` + AH.
- C: an S curve: the same path with rounded outer bends.
- D: the profile with a node at the rim end and a vertical dimension on the wall.
- E: a 3-D hat: SS with a wall rising on its back edge and a rim bent away on top (two bends in 3-D).
Pick: A.

### sheet.flange_in - MISSING (`rim in`, the lid)
Meaning: the rim is bent inward over the plate (a C shape).
- A: `DL([(4,19),(16,19),(16,6),(4,6)], 3)`: plate, wall, rim coming back left.
- B: A with an arrow along the rim pointing back `[(14,4),(5,4)]` + AH.
- C: a small box with a lid: K whose top is closed by a flap at the left (lid rim).
- D: the profile of a rolled edge: a wall ending in a hook.
- E: a plate with an arc arrow wrapping over it from the wall.
Pick: A (pair rule: the rim points left, Z points right).

### sheet.rim - MISSING (rim length; `rim <mm>`)
Meaning: set the length of the rim bent on the wall.
- A: Z profile with a dimension along the rim `[(11,10),(21,10)]` + AHs.
- B: a wall seen from outside: wide rectangle (3,11)-(21,19) and a narrower bar above `[(5,6),(19,6),(19,11)]`, `[(5,6),(5,11)]`.
- C: L with the rim drawn short (a stub).
Pick: B.

### sheet.inset - MISSING (`inset <left> <right>`)
Meaning: the rim is shorter than the top of its wall by the inset at each end.
- A: the wall front view of sheet.rim B with two small dimension arrows `[(3,8),(7,8)]` and `[(17,8),(21,8)]` + AHs.
- B: the rim bar with two small notches at its ends.
- C: top view: a wide bar and a narrower bar centered under it.
Pick: A.

### sheet.slit - MISSING (`slit <mm>`)
Meaning: a slit that parts a tab from the bend beside a short rim.
- A: front view: the wall with a short rim and a narrow vertical gap `[(7,11),(7,15)]`, `[(9,11),(9,15)]` beside it.
- B: a rectangle with a thin cut from its edge `[(12,11),(12,17)]` drawn as a double line.
- C: scissors cutting a strip: two blades at a strip.
Pick: A.

### sheet.wall_ends - MISSING (`ends <left> <right>`)
Meaning: the wall starts and stops a distance from the corners.
- A: a long plate edge bar `[(3,17),(21,17),(21,20),(3,20)] closed` and a shorter wall rectangle (8,8)-(16,17) with dimension arrows at its two ends `[(3,13),(8,13)]` and `[(16,13),(21,13)]`.
- B: a top view: a long thin bar and a shorter bar on it.
- C: two small brackets at the ends of a wall.
Pick: A.

### sheet.level - MISSING (`level`)
Meaning: the chosen sides get ONE common height (rims mitred, one flange around the corner).
- A: two bars of different heights `[(5,20),(5,8),(9,8),(9,20)]`, `[(14,20),(14,12),(18,12),(18,20)]`, a ground line `[(3,20),(21,20)]`, a dashed level line `[(3,8),(21,8)]` and an AH on the lower bar pointing up `[(16,11),(16,9)]`.
- B: an L corner in the family view with a spirit-level bubble: a rounded bar `[(4,12),(20,12),(20,16),(4,16)] closed` with a circle radius 1.5 in it.
- C: three walls of different heights joined by a dashed horizontal.
Pick: A.

### sheet.gap - MISSING (`gap <mm>`)
Meaning: the distance of neighbouring flanges at the corners (default 0.2).
- A: a top view of a corner: a horizontal bar `[(3,10),(10,10),(10,13),(3,13)] closed` and a vertical bar `[(13,3),(16,3),(16,10),(13,10)] closed`, with the gap between their ends marked by a pair of AH `[(10,8),(13,8)]` pointing at each other.
- B: two bars facing each other with a small double arrow between them.
- C: a corner with a hairline gap drawn as a double line.
Pick: B.

### sheet.flat - EXISTS(sheet, WEAK) ("Flat")
Meaning: the flat pattern of a bent sheet or tray as a new part beside it.
- A: bent to flat: a bent strip `DL([(3,5),(3,17),(9,17)], 3)`, an arrow `[(11,12),(14,12)]` + AH at (14,12), and a straight strip `[(15,13),(21,13)]`, `[(15,16),(21,16)]`.
- B: the cross blank of tree.flat_blank B.
- C: a flat strip with two dashed bend lines and a double arrow along it.
- D: a bent sheet and a shadow: DL L and a flat strip under it separated by a dashed line.
- E: an unrolling curl: a spiral strip unwinding into a straight one.
Pick: A on the button, B on the tree.

### sheet.fold_back - MISSING
Meaning: take the flat pattern and fold it again into the bent shape.
- A: the same as sheet.flat A with the roles swapped: the straight strip at the left, the arrow, the bent strip at the right.
- B: the cross blank with four arrows lifting its arms.
- C: a flat strip with an arc arrow rising from its right end.
Pick: A (pair rule: the arrow always goes from the thing you have to the thing you get).

### sheet.clashes - MISSING (`sheet.clashes`)
Meaning: list every pair of pieces nearer than a distance (RUN INTO EACH OTHER marks overlaps).
- A: two thin double-line bars crossing in an X (`DL([(4,6),(20,18)],2)` and `DL([(4,18),(20,6)],2)`) with two small spark strokes `[(12,2),(12,5)]`, `[(12,19),(12,22)]`.
- B: two L corners whose tips overlap by two units, with a small circle at the overlap.
- C: a magnifier over two bars with a hairline gap.
Pick: B.

### sheet.trim - MISSING (cut flat pieces so they stand `gap` apart)
Meaning: trim the pieces of a folded sheet where they run into each other.
- A: a corner with a mitre: two bars meeting at 90 degrees with a diagonal line from the inner to the outer corner.
- B: two overlapping thin bars and the overlap corner clipped with a small triangle removed.
- C: scissors at a corner.
Pick: A.

### sheet.bend_line - MISSING
Meaning: the line along which a flat sheet bends.
- A: a flat rectangle (3,5)-(21,19) with a dashed line `x = 12` from y = 5 to 19 and two small arc arrows folding up on both sides.
- B: SS with a dashed line across its top face from (9,16) to (14,11).
- C: DL strip with two ticks marking the bend zone.
Pick: A.

### sheet.relief - MISSING
Meaning: a relief notch at the end of a bend (so the corner does not tear).
- A: a flat rectangle (3,5)-(21,19), a dashed bend line `x = 12` and a small square notch at its top end `[(10,5),(10,8),(14,8),(14,5)]`.
- B: the same with a round relief: a circle radius 1.5 on the end of the line.
- C: a corner with a 45 degree cut-off.
Pick: B.

### sheet.remove_flange - MISSING (`sheet.flange ... off`)
Meaning: the side is flat again.
- A: flange L profile with the minus badge.
- B: L profile with an arc arrow pushing the wall back down `[(18,6),(20,10),(19,15)]` + AH.
- C: the wall of the L crossed by a short slash.
Pick: A.

### sheet.angle / sheet.height / sheet.length / sheet.thickness / sheet.radius / sheet.k_factor - MISSING (panel fields)
Meaning: the fields of the flange and sheet panels.
- angle: A: flange L at 60 degrees with an arc between plate and wall. B: a protractor wedge. C: two lines with arc (the existing `angle`, kept).
- height: A: L with a vertical dimension from the lower plate face to the wall top. B: a ruler beside a wall. C: a tall bar with AH at both ends.
- length: A: a slanted wall with a dimension along it. B: a bar with an end-to-end arrow. C: a rule with two ticks.
- thickness: A: `DL` strip with a small dimension across the two lines. B: SS with a tick pair at its edge. C: calipers on the edge.
- radius: A: a bend with the inner arc and a radius line to its center. B: a quarter circle with a radius line. C: a rounded corner with a node on its center.
- k_factor: A: a bend DL with a dashed line between its two lines (the neutral fibre) and a node on it. B: a bent strip with a short tick at one third of the thickness. C: two arcs of different length (outer long, inner short) with a dashed arc between.
Pick: the A of each.

### sheet.lid_side / sheet.lid_split / sheet.lid_none - MISSING (`lid side N | split | none`)
Meaning: where the lid rim of a block box goes: on one long wall, half on each long wall, or no lid.
- A: top view of the box: a rectangle (3,6)-(21,18); side: a second line along the top wall `[(5,8),(19,8)]`; split: two half lines `[(5,8),(12,8)]` and `[(12,16),(19,16)]`; none: no extra line.
- B: three small profile views of a C lid: one long rim, two half rims, no rim.
- C: K seen from above with the lid flap hinged at the back: one flap, two half flaps, no flap.
Pick: A.

### sheet.open_face / sheet.base_face - MISSING (`open <face>`, `base <face>`)
Meaning: the faces of the block that stay open / the face that becomes the plate.
- A: open: K with the chosen face drawn only with corner brackets (open); base: K standing on FP with FP double-lined.
- B: open: K with an AH going out of its top; base: K with an AH at its bottom face.
- C: open: a K with a missing top (shell A); base: the K's bottom face emphasised by a thick line `[(4,20),(15,20)]` doubled.
Pick: A.

### sheet.propose - MISSING (`propose`)
Meaning: give the proposal in words only; do not build.
- A: a speech bubble `[(3,5),(21,5),(21,15),(12,15),(7,19),(8,15),(3,15)] closed` with two lines inside.
- B: a magnifier over a K.
- C: an eye in front of a dashed K (look without building).
Pick: A.

### sheet.select_sides - MISSING (sides count from 0 along the outline; Shift+click adds a side)
Meaning: pick the sides of the plate for flanges.
- A: a rectangle (4,6)-(20,18) with one side doubled (`[(4,6),(20,6)]` and `[(4,8),(20,8)]` inside) and a node on the first corner.
- B: a rectangle with an AH running along its lower edge.
- C: a rectangle with the corner brackets of the selected side only.
Pick: A.

### sheet.material - EXISTS(grid, WEAK)
Meaning: material of the sheet (same as model.material).
- A: model.material A (hatched square). B: SS with the hatch strokes on its top face. C: a roll of sheet (a spiral of DL).
Pick: B (it says "sheet material").

### 3f. Standard parts

Rules: a standard part is drawn from the SIDE as a silhouette (head + shank) or from above as a hexagon/ring: never as K. Thread = short slanted ticks across the shank (slope 2 units over 8, always rising to the right). The hexagon is the only family of the standard parts: bolt head, nut. Round heads have a circle.

### std.library - EXISTS(hex, WEAK) (`new.standard`, the Standard button)
Meaning: standard parts from the library: bolt, nut, washer by thread size.
- A: a bolt and a nut side by side: bolt `[(3,5),(10,5),(10,8),(3,8)] closed`, shank `[(5,8),(5,19)]`, `[(8,8),(8,19)]`, nut hexagon at (16,14) of radius 4.
- B: the bolt of tree.part_standard A.
- C: an open drawer with a bolt: a tray `[(3,12),(3,20),(21,20),(21,12)]` and a bolt head over it.
Pick: B.

### std.bolt - MISSING (as an icon; `bolt`)
Meaning: a hexagon bolt, size and length.
- A: a bolt side view: head `[(6,3),(18,3),(18,8),(6,8)] closed`, shank `[(9,8),(9,21),(15,21),(15,8)]`, ticks `[(9,13),(15,11)]`, `[(9,17),(15,15)]`; the head with a hexagon hint: a vertical line `[(10,3),(10,8)]`, `[(14,3),(14,8)]`.
- B: the bolt in the family view: a short hexagonal prism on top of a cylinder.
- C: a bolt lying right: head at the left, ticks on the shank.
- D: top view of the head: a hexagon radius 8 with a circle radius 3 (the shank).
- E: a bolt with a dimension for its length at the right: A plus `[(20,8),(20,21)]` with AHs.
Pick: A.

### std.nut - MISSING (`nut`)
Meaning: a hexagon nut.
- A: a hexagon radius 9 (as `hex`) and a circle radius 3.5 inside.
- B: side view: `[(5,8),(19,8),(19,16),(5,16)] closed` with two vertical edge lines `[(9,8),(9,16)]`, `[(15,8),(15,16)]` (a hexagon seen from the side) and a dashed hole.
- C: a hexagon with a thread spiral: hexagon plus an arc of 270 degrees radius 3.
Pick: A.

### std.washer - MISSING (`washer`)
Meaning: a plain thin washer.
- A: two circles radius 8 and radius 4 at (12,12).
- B: a flat ring in the family view: two concentric ellipses (rx 8, ry 3; rx 4, ry 1.5) and a short wall `[(4,12),(4,14)]`, `[(20,12),(20,14)]`.
- C: a side section: two thin bars `[(3,10),(9,10),(9,12),(3,12)] closed` and `[(15,10),(21,10),(21,12),(15,12)] closed` (a washer cut through the middle).
Pick: A.

### std.washer_thick - MISSING (`washer thick`)
Meaning: a thick washer (DIN 7349).
- A: the family-view ring with a clearly visible wall: ellipses as in washer B and walls of 4 units: `[(4,11),(4,17)]`, `[(20,11),(20,17)]`.
- B: two circles as washer A with a third circle radius 6 between (a double rim).
- C: a side section of two taller bars (3 units wide, 6 tall).
Pick: A (pair rule: the height of the wall).

### std.countersunk - MISSING (`countersunk`)
Meaning: a countersunk screw with a hexagon socket.
- A: side view: a cone head, the closed trapezoid `[(4,5),(20,5),(15,11),(9,11)] closed`, over a shank `[(10.5,11),(10.5,21)]`, `[(13.5,11),(13.5,21)]` with two ticks, and a socket hint `[(10,7),(14,7)]`.
- B: top view: a circle radius 8 with a hexagon radius 3 inside and a chamfer ring radius 6.
- C: the head cone sitting in a plate: plate lines on each side with a V.
Pick: A.

### std.capscrew - MISSING (`capscrew`)
Meaning: a socket head cap screw (round head, hexagon socket).
- A: side view: head `[(6,3),(18,3),(18,9),(6,9)] closed`, socket `[(10,3),(10,6),(14,6),(14,3)]`, shank with two ticks.
- B: top view: a circle radius 8 with a hexagon radius 3.5 inside.
- C: head in a counterbore (std on model.counterbore A).
Pick: A (head is a rectangle with a socket cut; the hexagon-head bolt has the vertical hex lines).

### std.stud - MISSING (`stud`, `stud pt`)
Meaning: a weld stud (no head; weld face at z = 0). `pt` = tip ignition type.
- A: a bare stud: `[(9,3),(9,19)]`, `[(15,3),(15,19)]`, `[(9,3),(15,3)]`, ticks, and a short flange at the foot `[(6,19),(18,19)]`, with a small tip `[(11,19),(12,22),(13,19)]` for the `pt` variant.
- B: a stud on a plate with a spark: stud over a base line and a small spark `[(5,20),(7,22)]`.
- C: a nail-like peg: `[(12,3),(12,17)]` with a flat foot and a point.
Pick: A.

### std.threadform - MISSING (`threadform angle`)
Meaning: the angle between the thread flanks when printed (60 metric, 90 prints without supports).
- A: a thread tooth profile: a sawtooth `[(3,17),(8,7),(13,17),(18,7),(21,12)]` and the angle arc inside one tooth.
- B: a single triangle `[(4,19),(12,5),(20,19)] closed` with an arc between the two flanks at the top.
- C: a bolt with a V mark.
Pick: B.

### std.size_table - MISSING
Meaning: the table of sizes (M3 to M30; the settings window rows).
- A: a table: rectangle (3,5)-(21,19), lines `[(3,10),(21,10)]`, `[(3,15),(21,15)]`, `[(9,5),(9,19)]`.
- B: a vertical stack of three hexagons of decreasing size.
- C: a ruler with hexagons above ticks.
Pick: A.

### std.mark_standard - MISSING (`standard name`, `standard off`)
Meaning: mark a part as a standard part (it is then not cut by negative bodies).
- A: K with a small hexagon badge at the top right.
- B: K with a shield: a small closed shield shape.
- C: K and a check in a hexagon.
Pick: A.

### 3g. View

### view.at_front - EXISTS(front)
Meaning: look from the front (plane XY).
- A: the existing square with its center cross; keep (it reads as "face-on").
- B: K seen square: K's front face doubled.
- C: an eye in front of a square.
Pick: A.

### view.top - MISSING
Meaning: look from above.
- A: K with its top face doubled (as plane.xz).
- B: an eye above a flat FP.
- C: a square with a small circle (a plan view) in its center.
Pick: A.

### view.side - MISSING
Meaning: look from the right.
- A: K with its right face doubled (as plane.yz).
- B: an eye at the right of a vertical plane.
- C: a square with a vertical line at its right.
Pick: A.

### view.corner - EXISTS(cube, WEAK)
Meaning: the view from the front, right and above (the family cube view).
- A: K with an eye above its top-right corner: K at 0.8 scale plus a small eye at (19,4).
- B: a corner of three faces meeting `[(12,12),(12,21)]`, `[(12,12),(4,7)]`, `[(12,12),(20,7)]` (the Y of an isometric corner).
- C: K with a circular arrow above.
Pick: B; the Y is the simplest picture of "three faces seen".

### view.fit - EXISTS(rect, WEAK)
Meaning: show the whole active part.
- A: four corner brackets around a small K: brackets `[(3,8),(3,3),(8,3)]`, `[(16,3),(21,3),(21,8)]`, `[(21,16),(21,21),(16,21)]`, `[(8,21),(3,21),(3,16)]` and a small K (front (8,10)-(14,16), d 3).
- B: arrows pointing outward from the center to the four corners.
- C: a rectangle with a body inside touching all four sides.
Pick: A.

### view.zoom - MISSING
Meaning: zoom in and out (mouse wheel).
- A: a magnifier: circle radius 6 at (10,10) and a handle `[(14.5,14.5),(21,21)]`; zoom in: plus inside `[(7,10),(13,10)]`, `[(10,7),(10,13)]`; zoom out: minus only.
- B: two nested squares with arrows out / in.
- C: a K small and a K large with an arrow between.
Pick: A.

### view.rotate - MISSING (mouse rotate)
Meaning: rotate the view.
- A: an orbit: an ellipse `rx 9, ry 4` around a node, an AH on it.
- B: a K with a curved double arrow around it.
- C: a ball (circle) with a ring arc.
Pick: A.

### view.pan - MISSING (mouse pan)
Meaning: slide the view.
- A: the 4-way cross of `move` (smaller, arms 2 units shorter) with a circle radius 2 at its center.
- B: a sheet of paper with a diagonal arrow.
- C: a window frame `[(3,5),(21,5),(21,19),(3,19)] closed` with an arrow sliding the content.
Pick: A.

### view.wire / view.shaded - MISSING
Meaning: wireframe or shaded display.
- A: wire: K with its three hidden edges drawn too: `[(4,20),(9,15)]`, `[(9,15),(9,4)]`, `[(9,15),(20,15)]`; shaded: K with three diagonal hatch strokes on the right face `[(16,9),(19,6)]`, `[(16,13),(19,10)]`, `[(16,17),(19,14)]`.
- B: wire: a sphere as a circle with meridians; shaded: a sphere as a circle with a crescent hatch.
- C: wire: a grid-lined K; shaded: a plain K.
Pick: A; this is the ONE place where hidden edges are drawn on purpose.

### view.eye_on - MISSING (the open eye; drawn in code today)
Meaning: visible (hide/show state and button `show`).
- A: the open eye of `paint.rs`: `[(3,12),(8,7),(16,7),(21,12),(16,17),(8,17)] closed` and a pupil: a 3 x 3 node at (12,12).
- B: an eye with an 8-gon outline of almond shape: two arcs `[(3,12),(7,8),(12,7),(17,8),(21,12)]` and `[(3,12),(7,16),(12,17),(17,16),(21,12)]` plus a circle radius 2.5.
- C: an eye with three lashes on top.
Pick: B (more eye-like) for 24 px; A for 16 px.

### view.eye_off - MISSING
Meaning: hidden (state), the eye with a slash.
- A: the closed lid of `paint.rs`: `[(3,10),(7,14),(12,15.5),(17,14),(21,10)]` plus lashes `[(7,14),(5.5,17)]`, `[(12,15.5),(12,19)]`, `[(17,14),(18.5,17)]`.
- B: view.eye_on B with the slash `[(4,20),(20,4)]` (rule 1.4).
- C: an eye drawn only by its lower arc and a slash.
Pick: A for the tree (the lids), B for the command button (`hide`, with the AH of 2).

### view.light / view.dark - MISSING
Meaning: the light and the dark theme as separate choices (settings drop-down values).
- light: A: a sun: circle radius 4 at (12,12) and eight rays `[(12,2),(12,5)]`, `[(12,19),(12,22)]`, `[(2,12),(5,12)]`, `[(19,12),(22,12)]`, `[(5,5),(7,7)]`, `[(17,17),(19,19)]`, `[(17,7),(19,5)]`, `[(5,19),(7,17)]`. B: a lit window. C: a bulb.
- dark: A: a crescent: two arcs `[(16,4),(11,5),(7,9),(7,15),(11,19),(16,20)]` and `[(16,4),(13,8),(13,16),(16,20)]`. B: a small moon with two stars (two plus marks). C: a night window.
Pick: sun and crescent.

### view.perspective - MISSING (future)
Meaning: switch between parallel and perspective projection.
- A: a box whose edges converge: front square smaller with lines to a larger one `[(4,4),(8,8)]` etc.
- B: two rails converging to a point `[(3,21),(12,5)]`, `[(21,21),(12,5)]`, cross ties.
- C: a K with a vanishing point node.
Pick: B.

### view.up_axis - MISSING (`up axis y|z`)
Meaning: which axis points up (settings).
- A: three axes with the vertical one carrying an AH and a node.
- B: a small K standing on a base line with an arrow up.
- C: an arrow up with a short horizontal bar at its foot.
Pick: A.

### 3h. Lists and panels

These are small controls. Draw them on the same 24 box, but plain: 1 to 4 strokes.

### ui.dropdown - MISSING (the "v" button of a row)
Meaning: open the list of a value.
- A: a closed triangle pointing down `[(7,9),(17,9),(12,15)] closed`.
- B: a chevron `[(6,9),(12,15),(18,9)]`.
- C: a box with a chevron: `[(3,6),(21,6),(21,18),(3,18)] closed` and the chevron inside.
Pick: A.

### list.last - MISSING (tab "Last")
Meaning: the values last accepted.
- A: a clock: a 12-gon circle radius 8 and hands `[(12,12),(12,6)]`, `[(12,12),(16,12)]`.
- B: a back arrow with a dot: the undo arc with a node at its tail.
- C: a list of three lines with the first one drawn double.
Pick: A.

### list.standard - MISSING (tab "Standard")
Meaning: the built-in values.
- A: a book `[(4,5),(12,7),(20,5),(20,19),(12,21),(4,19)] closed` and the spine `[(12,7),(12,21)]`.
- B: a diamond `[(12,3),(20,12),(12,21),(4,12)] closed`.
- C: a seal: a circle radius 7 inside a circle radius 9.
Pick: A.

### list.most_used - MISSING (tab "Most used")
Meaning: values ordered by how often they were accepted.
- A: a ranking: three bars of decreasing length `[(3,6),(21,6)]`, `[(3,12),(15,12)]`, `[(3,18),(9,18)]`.
- B: a podium: `[(4,15),(9,15),(9,21),(4,21)] closed`, `[(9,9),(15,9),(15,21),(9,21)] closed`, `[(15,13),(20,13),(20,21),(15,21)] closed`.
- C: a flame.
Pick: B.

### list.custom / list.mine - MISSING (tabs "Custom", "Mine")
Meaning: the person's own values (right click removes one).
- A: a pencil (the `sketch` pencil at 0.9 scale) with the plus badge.
- B: an empty slot: a square (4,4)-(20,20) with a plus in it.
- C: a folder with a pencil.
Pick: A.

### ui.preset - MISSING (the "Preset" row)
Meaning: choose a stored set of values for the flange.
- A: three horizontal lines `[(4,6),(20,6)]`, `[(4,12),(20,12)]`, `[(4,18),(20,18)]` with a node on the middle one.
- B: a card: PAGE (4,3)-(20,21) with three lines inside.
- C: a drawer: a rectangle with a handle `[(9,12),(15,12)]`.
Pick: A.

### ui.preset_save - MISSING ("Save as preset")
Meaning: store the values of the panel as a preset.
- A: a list with the floppy badge.
- B: PAGE with a plus.
- C: a bookmark `[(7,3),(17,3),(17,21),(12,16),(7,21)] closed`.
Pick: C.

### ui.row_add / ui.row_remove / ui.value_plus / ui.value_minus - MISSING
Meaning: add a row, remove a row, step a value up or down (the `+` and `-` of the panel).
- A: plus `[(12,5),(12,19)]`, `[(5,12),(19,12)]`; minus `[(5,12),(19,12)]`. For value steppers the same at 8 units.
- B: plus and minus inside a square (4,4)-(20,20).
- C: row add = a line with a plus at the right end; row remove = a line with a minus.
Pick: A.

### ui.ok - MISSING (OK, Enter)
Meaning: accept.
- A: a check `[(5,12),(10,17),(19,6)]`.
- B: a check inside a circle radius 9.
- C: a check with an underline `[(4,20),(20,20)]`.
Pick: A.

### ui.cancel - EXISTS(clear, WEAK) (Cancel, Esc)
Meaning: leave without changing.
- A: the existing X `[(5,5),(19,19)]`, `[(19,5),(5,19)]`.
- B: an X inside a circle radius 9.
- C: a back arrow `[(19,12),(5,12)]` with AH at (5,12).
Pick: A.

### ui.level_longest / ui.level_shortest - MISSING (`level longest`, `level shortest`)
Meaning: the listed sides get the height of the longest / shortest of them.
- A: two bars (as sheet.level A); longest: the dashed line at the top of the TALL bar and an AH up on the short bar; shortest: the dashed line at the top of the SHORT bar and an AH down on the tall bar.
- B: two bars and an equals sign at their tops.
- C: a ladder of two rungs with an arrow to the highest / lowest.
Pick: A (the dashed line moves; the arrow turns).

### ui.tab_l / ui.tab_z - MISSING (the tabs L | Z under the title)
Meaning: choose the flange kind.
- A: the profiles of sheet.flange_l A and sheet.flange_z A at 0.8 scale.
- B: the letters as strokes: L = `[(8,4),(8,20),(17,20)]`; Z = `[(7,4),(17,4),(7,20),(17,20)]`.
- C: a small 3-D hint: SS with a wall / SS with a wall and rim.
Pick: A (keeps the pictures of the ribbon and the panel the same).

### ui.close / ui.search / ui.reset / ui.check_on / ui.check_off / ui.move_up / ui.move_down - MISSING
Meaning: close a window, search, reset to default, check box states, reorder rows (ribbon editor).
- close: A: X small `[(7,7),(17,17)]`, `[(17,7),(7,17)]`. B: X in a square. C: a bar and X.
- search: A: magnifier `circle r5 at (10,10)` and `[(14,14),(20,20)]`. B: the pointer plus a circle. C: a binocular.
- reset: A: circular arrow of 300 degrees with a node at the center. B: undo arrow with a small zero (a circle r2). C: a counter-clockwise arrow around a dot.
- check_on: A: square (4,4)-(20,20) with a check. B: filled look: two squares nested. C: a circle with a check.
- check_off: A: the square alone. B: a circle alone. C: a dashed square.
- move_up / move_down: A: closed triangles `[(12,6),(5,17),(19,17)] closed` / pointing down. B: chevrons. C: arrows with a bar.
Pick: the A of each.

### 3i. Add-ons, system, messages, settings pages

### sys.addon - MISSING
Meaning: an add-on (for example sheet) with its tab.
- A: a puzzle piece: `[(5,8),(10,8),(10,5),(14,5),(14,8),(19,8),(19,19),(5,19)] closed`.
- B: a plug: two prongs `[(9,3),(9,9)]`, `[(15,3),(15,9)]`, a body `[(6,9),(18,9),(18,15),(6,15)] closed` and a cable `[(12,15),(12,21)]`.
- C: a K with a socket notch on its side that a small K plugs into.
Pick: B; the puzzle piece is also tree.assembly E.

### sys.macro - MISSING (`macro`)
Meaning: a recorded sequence of commands (file in the folder macros).
- A: three lines `[(3,6),(13,6)]`, `[(3,12),(13,12)]`, `[(3,18),(13,18)]` and a play triangle `[(15,8),(15,18),(21,13)] closed`.
- B: a film strip: a rectangle with perforation ticks along both long sides.
- C: a gear with a small play triangle in it.
Pick: A.

### sys.script - MISSING (`--run`, scripts)
Meaning: a text script run from the command line.
- A: braces `{ }` drawn as strokes: `[(9,3),(6,5),(6,10),(4,12),(6,14),(6,19),(9,21)]` and its mirror.
- B: PAGE with a `>` inside `[(7,12),(10,15),(7,18)]`.
- C: a scroll `[(4,5),(20,5),(20,17),(4,17)]` with a rolled end.
Pick: A.

### sys.command - MISSING (the command line, `cad_command`)
Meaning: the text command line.
- A: a terminal: `[(3,5),(21,5),(21,19),(3,19)] closed`, `[(6,9),(9,12),(6,15)]`, `[(11,15),(16,15)]`.
- B: just the prompt `>_` large: `[(5,7),(12,12),(5,17)]`, `[(14,18),(20,18)]`.
- C: a speech bubble with a `>` inside.
Pick: A.

### sys.mcp - MISSING (MCP server, tools for a program)
Meaning: the interface through which another program or an LLM drives CADaster.
- A: a hub: a center node (12,12) joined to three nodes `[(12,12),(12,4)]`, `[(12,12),(5,18)]`, `[(12,12),(19,18)]`, with a node square at each end.
- B: a plug with a chip: the plug of sys.addon B with a small square on its body.
- C: an antenna with two arcs.
Pick: A.

### sys.llm - MISSING (the language model assistant)
Meaning: ask the assistant (an LLM) for a command or a macro.
- A: a speech bubble `[(3,5),(21,5),(21,15),(12,15),(7,19),(8,15),(3,15)] closed` with the asterisk badge inside (three strokes at (12,10)).
- B: a robot head: rectangle `[(5,8),(19,18)]` closed, two node eyes, antenna `[(12,8),(12,4)]`.
- C: a bubble with a pencil.
Pick: A (pair rule: propose = bubble + 2 lines, LLM = bubble + star).

### sys.voice - MISSING (voice input)
Meaning: speak a command.
- A: a microphone: capsule `[(9,4),(15,4),(15,12),(9,12)] closed`, arc `[(6,11),(7,15),(12,17),(17,15),(18,11)]`, stand `[(12,17),(12,21)]`, `[(8,21),(16,21)]`.
- B: three sound arcs of growing radius.
- C: a speaker `[(4,9),(8,9),(13,5),(13,19),(8,15),(4,15)] closed` plus an arc.
Pick: A.

### sys.help - MISSING
Meaning: help.
- A: a question mark: `[(8,8),(9,5),(12,4),(15,5),(16,8),(15,11),(12,13),(12,15)]` and a dot `[(12,18),(12,19)]`.
- B: a book with a ring bookmark.
- C: a lifebuoy: circles radius 9 and 4 and four short bars.
Pick: A.

### sys.info - MISSING
Meaning: a note for the person.
- A: a circle radius 9 with `[(12,11),(12,17)]` and a dot `[(12,7),(12,8)]`.
- B: a speech bracket with an i.
- C: a flag with a line.
Pick: A.

### sys.warning - MISSING
Meaning: something may be wrong (a note starting with `!` in some places).
- A: a triangle `[(12,3),(22,20),(2,20)] closed` with a bar `[(12,9),(12,14)]` and a dot `[(12,17),(12,18)]`.
- B: a circle with an exclamation mark.
- C: a diamond (road sign) with an exclamation mark.
Pick: A.

### sys.error - MISSING
Meaning: an error; the command failed.
- A: a circle radius 9 with an X inside `[(8,8),(16,16)]`, `[(16,8),(8,16)]`.
- B: an octagon (stop sign) with a bar.
- C: a broken-line zigzag across a rectangle.
Pick: A.

### sys.refusal - MISSING (the answer starting with `!`: the command changed nothing)
Meaning: the command was refused and nothing was changed.
- A: a circle radius 9 with a diagonal slash `[(5.5,18.5),(18.5,5.5)]`.
- B: a hand: a flat palm (rounded rectangle `[(6,10),(18,10),(18,19),(6,19)]`) with four finger strokes upward.
- C: a bar across a path: `[(3,12),(21,12)]` with a short vertical bar `[(14,6),(14,18)]` in front.
Pick: A.

### sys.broken_change - MISSING (a change broke something: the model no longer builds)
Meaning: the last change made a part invalid; shown with the row.
- A: a broken chain link: two half links apart `[(3,9),(9,9),(9,15),(3,15)]` and `[(21,9),(15,9),(15,15),(21,15)]` with a spark `[(12,6),(12,18)]` between.
- B: a K with a lightning crack.
- C: an undo arrow with a lightning.
Pick: A.

### sys.id - MISSING (the id of a row or face)
Meaning: the stable id (number) of a thing, as opposed to its name.
- A: a hash `[(9,4),(7,20)]`, `[(16,4),(14,20)]`, `[(4,9),(20,9)]`, `[(3,15),(19,15)]`.
- B: a card with a small circle and two lines (an ID card).
- C: a key with a tag.
Pick: A.

### sys.label - MISSING (the name/label of a thing)
Meaning: the name given to a row or face.
- A: a tag `[(4,8),(15,8),(20,12),(15,16),(4,16)] closed` with a hole circle radius 1.5 at (7,12).
- B: a flag on a pole.
- C: a quotation: two small quote marks `[(5,8),(8,8),(8,12),(5,12)]`.
Pick: A.

### sys.log - MISSING (the log of the project: `project.cadaster`)
Meaning: every command of the project, one per line.
- A: PAGE with three lines inside `[(7,11),(13,11)]`, `[(7,14),(13,14)]`, `[(7,17),(13,17)]`.
- B: a scroll of lines with a clock.
- C: a ledger: a book with lines.
Pick: A.

### sys.history - MISSING
Meaning: step back or forward in the log.
- A: a clock with a counter-clockwise arrow at its left.
- B: a row of three dots with an arrow back.
- C: two arrows left and right under a line.
Pick: A.

### sys.run / sys.stop / sys.refresh - MISSING
Meaning: run a macro, stop it, reload.
- run: A: a triangle `[(8,5),(8,19),(19,12)] closed`. B: a triangle in a circle. C: a triangle with a line.
- stop: A: a square `[(6,6),(18,6),(18,18),(6,18)] closed`. B: a hexagon. C: a bar pair.
- refresh: A: two arcs with heads forming a ring. B: one arc with a head and a dot. C: a circle with an arrow at the top.
Pick: the A of each.

### settings pages - MISSING (the page list of the settings window and the ribbon editor)
Meaning: one picture for each page of `settings_window`.
- settings.materials: A: model.material A. B: a lattice. C: ingot.
- settings.thicknesses: A: SS with a dimension at its edge. B: two DL strips of different gap. C: a ruler.
- settings.threads: A: model.thread A. B: sawtooth. C: a screw.
- settings.fasteners: A: std.bolt A. B: a bolt and nut. C: a washer stack.
- settings.sheet_table: A: std.size_table A with an SS at its corner. B: a table with a bend. C: a table with a K.
- settings.keys: A: a keyboard `[(3,7),(21,7),(21,17),(3,17)] closed` with three rows of ticks. B: one key `[(7,6),(17,6),(17,18),(7,18)] closed`. C: a key cap with a letter stroke.
- settings.colors: A: model.color palette. B: three squares of different hatch. C: a drop.
- settings.mouse: A: a mouse `[(8,3),(16,3),(19,8),(19,17),(16,21),(8,21),(5,17),(5,8)] closed`, `[(12,3),(12,10)]`, `[(5,10),(19,10)]`. B: a pointer and a wheel. C: a mouse with two arrows.
- settings.ribbon: A: a strip `[(3,5),(21,5),(21,11),(3,11)] closed` with three small squares below it. B: two rows of buttons. C: a tab shape.
- settings.detail: A: the hole section profile. B: SL with a small hole. C: a magnifier over a hole.
- settings.export: A: file.export A. B: PAGE with an arrow. C: K with an arrow.
- settings.windows: A: two overlapped rectangles. B: a rectangle with a title bar `[(3,9),(21,9)]`. C: a window with a resize corner.
- settings.model: A: K with a gear badge. B: K with a small slider. C: K with a check.
Pick: the A of each.

### 3j. Future things named in the project's notes

Draw these only after the rest; the ideas are here so that nobody has to think again.

### future.drawing_sheet - FUTURE
Meaning: a drawing sheet (a paper with a frame and a title block).
- A: PAGE-like landscape `[(3,5),(21,5),(21,19),(3,19)] closed`, an inner frame `[(5,7),(19,7),(19,17),(5,17)] closed`, a title block `[(13,13),(19,13),(19,17),(13,17)] closed`.
- B: a sheet with a small K and a dimension line.
- C: a sheet with a folded corner and a triangle (a view mark).
Pick: A.

### future.drawing_view - FUTURE
Meaning: a view of a part on a drawing (front, top, side).
- A: three squares in an L layout: front `[(3,12),(12,12),(12,21),(3,21)] closed`, top above it `[(3,3),(12,3),(12,10),(3,10)] closed`, side at its right `[(14,12),(21,12),(21,21),(14,21)] closed`.
- B: a K with a view frame brackets around its front face.
- C: a square with an AH and a letter-like mark (two strokes).
Pick: A.

### future.bom - FUTURE (bill of materials)
Meaning: the parts list of an assembly.
- A: a table: a rectangle with three rows and a short bar in each row, and a small K at the left of the first row.
- B: a list of three small K and three lines.
- C: a clipboard `[(5,5),(19,5),(19,21),(5,21)] closed`, clip `[(9,3),(15,3),(15,7),(9,7)] closed`, three lines.
Pick: B.

### future.weld_seam - FUTURE
Meaning: a weld seam between two parts.
- A: two plates at a right angle (profile L of two bars) with a small triangle in the corner `[(12,12),(16,12),(12,16)] closed`.
- B: two bars joined by a zigzag line `[(4,12),(7,9),(10,15),(13,9),(16,15),(19,12)]`.
- C: a flame (the torch) over a seam.
Pick: A.

### future.status_in_work / future.status_checked / future.status_released - FUTURE
Meaning: the state of a part: in work, checked, released.
- A: in work: a pencil on a PAGE; checked: PAGE with a check; released: PAGE with a lock badge.
- B: a three-step ladder: one, two, three nodes filled (a node with a diagonal) in a row.
- C: in work = a hammer-like pencil; checked = an eye with a check; released = a flag.
Pick: A.

### future.version - FUTURE
Meaning: a version of a part or project.
- A: two PAGE sheets stacked with a small arrow between them.
- B: a branch: a stem `[(8,3),(8,21)]` with a side branch `[(8,12),(16,8)]` and nodes.
- C: a stack of three thin SS.
Pick: B.

### future.database - FUTURE
Meaning: the library or part database.
- A: the usual disk stack: a closed ellipse (rx 7, ry 2.5) at y = 6, lower half ellipses at y = 12 and y = 18, and sides `[(5,6),(5,18)]`, `[(19,6),(19,18)]`.
- B: a shelf with three K.
- C: a drawer with a K inside.
Pick: A.

### future.note / future.tolerance / future.balloon / future.title_block - FUTURE
Meaning: a text note on a drawing, a tolerance mark, an item-number balloon, the title block.
- note: A: a speech bubble with two lines. B: a flag with lines. C: a sticky square with a folded corner.
- tolerance: A: a small square with a plus-minus: `[(8,9),(16,9)]`, `[(12,5),(12,13)]`, `[(8,17),(16,17)]`. B: two parallel lines with a gap and AHs. C: a dimension line with two limits.
- balloon: A: a circle radius 6 with a leader `[(16,16),(21,21)]`. B: a circle with a small flag. C: a circle joined to a K.
- title_block: A: a rectangle `[(3,13),(21,13),(21,19),(3,19)] closed` with two dividers `[(9,13),(9,19)]`, `[(15,13),(15,19)]`. B: PAGE with a rectangle at its bottom. C: a table with a merged cell.
Pick: the A of each.

### future.print / future.pdf / future.render - FUTURE
Meaning: print (the owner has a black-and-white printer), PDF export, picture of the model.
- print: A: a printer `[(5,8),(19,8),(19,16),(5,16)] closed` with a paper `[(8,3),(16,3),(16,8)]`, `[(8,16),(16,16),(16,21),(8,21)] closed`. B: PAGE with an arrow down. C: PAGE with lines and a small circle.
- pdf: A: PAGE with a small hash of three strokes. B: PAGE with an acrobat-like loop. C: PAGE with the corner fold only.
- render: A: K with three hatch strokes on the right face and a spark. B: a camera `[(3,8),(8,8),(10,5),(14,5),(16,8),(21,8),(21,19),(3,19)] closed` with a circle radius 3. C: a sun over a K.
Pick: the A of each.

## 4. Summary table of picks

One row per entry. Status as in the entry; pick = idea letter and its short reason.

| id | status | pick |
|---|---|---|
| `tree.assembly` | EXISTS(assembly) | A; the owner already knows it and it shows "several bodies together... |
| `tree.part` | EXISTS(cube, WEAK) | A; it must be the neutral solid that every other solid icon is buil... |
| `tree.part_sheet` | MISSING | B; it is 3-D like the part K but visibly thin, so tree rows show pa... |
| `tree.part_standard` | MISSING | A; the bolt is what most people mean by "standard part", and the he... |
| `tree.sketch_free` | EXISTS(sketch, WEAK) | A; flat + nodes is the rule for "sketch" (1.7). |
| `tree.sketch_in_part` | MISSING | C; one look says "a body whose face is a sketch". |
| `tree.plane` | MISSING | A; the quietest, and it cannot be confused with a sketch (no nodes)... |
| `tree.instance` | MISSING | B for the tree (survives 16 px), A for the ribbon button `model.ins... |
| `tree.copy` | MISSING | A; copy = two plain K, instance = K with a link or dashes. |
| `tree.hidden` | MISSING | A at 16 px (the closed lid has fewer strokes crossing); use B in me... |
| `tree.active` | MISSING | A; the standard "current item" mark. |
| `tree.selected` | MISSING | A; clear at 16 px and not mistaken for "done" (the check). |
| `tree.fixed` | MISSING | A; "pinned there" matches the meaning, a padlock suggests "read only". |
| `tree.joined` | MISSING | A for the tree; C for the ribbon button (it shows the "axis through... |
| `tree.negative` | MISSING | B; a hole is almost always a cylinder and the minus says "removes". |
| `tree.hidden_body` | MISSING | A; the slash is the family way of "off". |
| `tree.tool_part` | MISSING | B. |
| `tree.flat_blank` | MISSING | B; the cross is the universal picture of "unfolded". |
| `tree.new_target` | MISSING | A. |
| `tree.sketch_target` | MISSING | C; it is the quiet one and a pencil is the "edit" badge elsewhere. |
| `tree.expand / tree.collapse` | MISSING | A; the usual and cheapest at 16 px. |
| `tree.mirrored` | MISSING | B (flat triangles read at once, and the same picture works for sket... |
| `tree.error_row` | MISSING | B. |
| `tree.root` | MISSING | A. |
| `file.new` | EXISTS(clear, WEAK) | A; the page is "a document", the star is "new" everywhere. |
| `file.open` | EXISTS(sketch, WEAK) | A. |
| `file.save` | EXISTS(save) | A; everyone knows the floppy. |
| `file.save_as` | EXISTS(save, WEAK) | A. |
| `file.save_part` | EXISTS(save, WEAK) | A. |
| `file.insert_part` | EXISTS(cube, WEAK) | A; save_part and insert_part then are a pair (floppy+K and arrow+K). |
| `file.save_step` | EXISTS(save, WEAK) | A. |
| `file.save_stl` | EXISTS(save, WEAK) | A; same file shape as STEP, only the triangles differ (pair rule). |
| `file.export` | MISSING | A. |
| `file.import` | MISSING | A (the mirror of export). |
| `file.examples` | MISSING | A; the book is kept for list.standard. |
| `look.settings` | EXISTS(hex, WEAK) | A; plain and the nodes are family (sketch nodes). |
| `look.theme` | EXISTS(grid, WEAK) | A; two halves = two themes, and it works in print. |
| `edit.undo` | EXISTS(undo) | A. |
| `edit.redo` | MISSING | A. |
| `sketch.new` | EXISTS(sketch) | B; it is already the word "sketch" for the owner. |
| `sketch.select` | EXISTS(select) | A. |
| `sketch.line` | EXISTS(line) | A. |
| `sketch.chain` | MISSING | A. |
| `sketch.rect` | EXISTS(rect) | B; it says "two clicks". |
| `sketch.circle` | EXISTS(circle) | C; the two nodes are the two clicks. |
| `sketch.arc` | MISSING | A. |
| `sketch.polygon` | EXISTS(hex, WEAK) | A; keep the hexagon because the tool's default is 6 sides, the radi... |
| `sketch.ngon_sides` | MISSING | A (in menus only). |
| `sketch.point` | MISSING | A. |
| `sketch.mark` | MISSING | A; the cross is where the bolt goes, the flag is the name. |
| `sketch.aux` | MISSING | A. |
| `helper.parallel` | EXISTS(parallel) | B; helper lines are dashed (the family rule for "helper"). |
| `helper.square` | EXISTS(perp) | B. |
| `helper.angle` | EXISTS(angle) | B. |
| `sketch.length` | MISSING | A. |
| `sketch.diameter` | MISSING | C; horizontal is easiest to read at 16 px. |
| `sketch.radius` | MISSING | A. |
| `sketch.trim` | MISSING | A. |
| `sketch.extend` | MISSING | A. |
| `sketch.offset` | MISSING | A. |
| `sketch.mirror` | MISSING | A (same as tree.mirrored B on purpose). |
| `sketch.fillet` | MISSING | A. |
| `sketch.chamfer_corner` | MISSING | A; the sketch chamfer is flat (no depth), the solid `model.edge_cha... |
| `sketch.dimension` | EXISTS(measure, WEAK) | B; the object above the dimension line tells "a sketch element is m... |
| `sketch.move` | MISSING | A. |
| `sketch.clear` | EXISTS(clear) | B; an X means "close", an eraser means "wipe the sketch". |
| `sketch.edit` | MISSING | A. |
| `sketch.on_face` | MISSING | C; the same "highlighted face" mark as in plane.xy A. |
| `sketch.add_on / sketch.cut_on` | MISSING | A (badges are the family rule); C for 24 px menus. |
| `sketch.make` | MISSING | A. |
| `constraint.horizontal` | MISSING | A. |
| `constraint.vertical` | MISSING | A. |
| `constraint.coincident` | MISSING | A. |
| `constraint.tangent` | MISSING | A. |
| `constraint.equal` | MISSING | A. |
| `constraint.concentric` | MISSING | A. |
| `constraint.midpoint` | MISSING | A. |
| `aids.grid` | EXISTS(grid) | A; keep, and give `look.theme` its own picture. |
| `aids.snap` | EXISTS(snap) | A. |
| `plane.xy / plane.yz / plane.xz` | EXISTS(front, section, grid; all WEAK) | A; the cube gives the reader the orientation, so the three icons re... |
| `sketch.look_at / view.at_sketch` | EXISTS(front, WEAK) | A. |
| `model.extrude` | EXISTS(extrude) | A; direct and similar to what the owner has seen. |
| `model.extrude_cut` | MISSING | A; same slab and arrow as extrude, only the arrow's direction and t... |
| `model.extrude_angle` | MISSING | A. |
| `model.extrude_twist` | MISSING | A; readable at 16 px, and "rotate layers" is the idea. |
| `model.extrude_both` | MISSING | B. |
| `model.revolve` | EXISTS(revolve) | A. |
| `model.helix` | MISSING | A. |
| `model.edge_chamfer` | MISSING | A. |
| `model.edge_fillet` | MISSING | A (pair with edge_chamfer: bevel strip versus strip with a tangent ... |
| `model.chamfer` | EXISTS(chamfer, WEAK) (the round chamfer: a circle on a face, a cone cut around it) | B. |
| `model.hole` | EXISTS(hex, WEAK for detail.holes) / MISSING as a tool (`hole`) | A (the family hole icon; countersink and counterbore are variants o... |
| `model.countersink` | MISSING | A. |
| `model.counterbore` | MISSING | A. |
| `model.thread` | MISSING | A (no head: a bolt has a head, so std.bolt and thread differ). |
| `model.shell` | MISSING | B for 16 px, A for 24 px. |
| `combine.cut` | EXISTS(chamfer, WEAK) | A. |
| `combine.fuse` | EXISTS(assembly, WEAK) | A. |
| `combine.common` | EXISTS(cube, WEAK) | C (a lens is the common picture) with D as the family-rule alternat... |
| `combine.combine` | MISSING | A. |
| `combine.mirror` | EXISTS(perp, WEAK) | A in the ribbon (solid world), B in the tree (tree.mirrored). |
| `combine.mirror_copy` | MISSING | B. |
| `model.copy` | MISSING | A. |
| `model.instance` | MISSING | A. |
| `model.pattern_row` | MISSING | A. |
| `model.pattern_circle` | MISSING | A. |
| `model.move` | EXISTS(move) | A. |
| `model.turn` | MISSING | A. |
| `model.place` | MISSING | A. |
| `model.fix / model.join` | MISSING | A for both (pin = fix, link = join). |
| `new.plane` | MISSING | A. |
| `inspect.section / view.section / sketch.section` | EXISTS(section) | A. |
| `inspect.measure` | EXISTS(measure) | A. |
| `model.material` | EXISTS(grid, WEAK) | A; and it no longer shares a picture with `aids.grid`. |
| `model.color` | MISSING | A. |
| `detail.holes / detail.sinks / detail.chamfers` | EXISTS(hex, chamfer, chamfer; WEAK) | A (reuses model.hole, countersink, counterbore; only the chamfer is... |
| `sheet.sheet` | EXISTS(rect, WEAK) | A; the thin slab is the one body that only sheet metal uses, so it ... |
| `sheet.plate` | MISSING | A. |
| `sheet.profile` | MISSING | A. |
| `sheet.tray` | MISSING | D; two strokes, readable at 16 px, and the leaning walls are what `... |
| `sheet.box` | EXISTS(cube, WEAK) ("From block") | A. |
| `sheet.flange_l` | EXISTS(angle, WEAK) ("Flange L") | A. |
| `sheet.flange_z` | EXISTS(angle, WEAK) ("Flange Z") | A. |
| `sheet.flange_in` | MISSING | A (pair rule: the rim points left, Z points right). |
| `sheet.rim` | MISSING | B. |
| `sheet.inset` | MISSING | A. |
| `sheet.slit` | MISSING | A. |
| `sheet.wall_ends` | MISSING | A. |
| `sheet.level` | MISSING | A. |
| `sheet.gap` | MISSING | B. |
| `sheet.flat` | EXISTS(sheet, WEAK) ("Flat") | A on the button, B on the tree. |
| `sheet.fold_back` | MISSING | A (pair rule: the arrow always goes from the thing you have to the ... |
| `sheet.clashes` | MISSING | B. |
| `sheet.trim` | MISSING | A. |
| `sheet.bend_line` | MISSING | A. |
| `sheet.relief` | MISSING | B. |
| `sheet.remove_flange` | MISSING | A. |
| `sheet.angle / sheet.height / sheet.length / sheet.thickness / sheet.radius / sheet.k_factor` | MISSING | the A of each. |
| `sheet.lid_side / sheet.lid_split / sheet.lid_none` | MISSING | A. |
| `sheet.open_face / sheet.base_face` | MISSING | A. |
| `sheet.propose` | MISSING | A. |
| `sheet.select_sides` | MISSING | A. |
| `sheet.material` | EXISTS(grid, WEAK) | B (it says "sheet material"). |
| `std.library` | EXISTS(hex, WEAK) (`new.standard`, the Standard button) | B. |
| `std.bolt` | MISSING | A. |
| `std.nut` | MISSING | A. |
| `std.washer` | MISSING | A. |
| `std.washer_thick` | MISSING | A (pair rule: the height of the wall). |
| `std.countersunk` | MISSING | A. |
| `std.capscrew` | MISSING | A (head is a rectangle with a socket cut; the hexagon-head bolt has... |
| `std.stud` | MISSING | A. |
| `std.threadform` | MISSING | B. |
| `std.size_table` | MISSING | A. |
| `std.mark_standard` | MISSING | A. |
| `view.at_front` | EXISTS(front) | A. |
| `view.top` | MISSING | A. |
| `view.side` | MISSING | A. |
| `view.corner` | EXISTS(cube, WEAK) | B; the Y is the simplest picture of "three faces seen". |
| `view.fit` | EXISTS(rect, WEAK) | A. |
| `view.zoom` | MISSING | A. |
| `view.rotate` | MISSING | A. |
| `view.pan` | MISSING | A. |
| `view.wire / view.shaded` | MISSING | A; this is the ONE place where hidden edges are drawn on purpose. |
| `view.eye_on` | MISSING | B (more eye-like) for 24 px; A for 16 px. |
| `view.eye_off` | MISSING | A for the tree (the lids), B for the command button (`hide`, with t... |
| `view.light / view.dark` | MISSING | sun and crescent. |
| `view.perspective` | MISSING | B. |
| `view.up_axis` | MISSING | A. |
| `ui.dropdown` | MISSING | A. |
| `list.last` | MISSING | A. |
| `list.standard` | MISSING | A. |
| `list.most_used` | MISSING | B. |
| `list.custom / list.mine` | MISSING | A. |
| `ui.preset` | MISSING | A. |
| `ui.preset_save` | MISSING | C. |
| `ui.row_add / ui.row_remove / ui.value_plus / ui.value_minus` | MISSING | A. |
| `ui.ok` | MISSING | A. |
| `ui.cancel` | EXISTS(clear, WEAK) (Cancel, Esc) | A. |
| `ui.level_longest / ui.level_shortest` | MISSING | A (the dashed line moves; the arrow turns). |
| `ui.tab_l / ui.tab_z` | MISSING | A (keeps the pictures of the ribbon and the panel the same). |
| `ui.close / ui.search / ui.reset / ui.check_on / ui.check_off / ui.move_up / ui.move_down` | MISSING | the A of each. |
| `sys.addon` | MISSING | B; the puzzle piece is also tree.assembly E. |
| `sys.macro` | MISSING | A. |
| `sys.script` | MISSING | A. |
| `sys.command` | MISSING | A. |
| `sys.mcp` | MISSING | A. |
| `sys.llm` | MISSING | A (pair rule: propose = bubble + 2 lines, LLM = bubble + star). |
| `sys.voice` | MISSING | A. |
| `sys.help` | MISSING | A. |
| `sys.info` | MISSING | A. |
| `sys.warning` | MISSING | A. |
| `sys.error` | MISSING | A. |
| `sys.refusal` | MISSING | A. |
| `sys.broken_change` | MISSING | A. |
| `sys.id` | MISSING | A. |
| `sys.label` | MISSING | A. |
| `sys.log` | MISSING | A. |
| `sys.history` | MISSING | A. |
| `sys.run / sys.stop / sys.refresh` | MISSING | the A of each. |
| `future.drawing_sheet` | FUTURE | A. |
| `future.drawing_view` | FUTURE | A. |
| `future.bom` | FUTURE | B. |
| `future.weld_seam` | FUTURE | A. |
| `future.status_in_work / future.status_checked / future.status_released` | FUTURE | A. |
| `future.version` | FUTURE | B. |
| `future.database` | FUTURE | A. |
| `future.note / future.tolerance / future.balloon / future.title_block` | FUTURE | the A of each. |
| `future.print / future.pdf / future.render` | FUTURE | the A of each. |

STATUS: complete
