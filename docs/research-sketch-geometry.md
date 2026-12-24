# CADaster sketch geometry: how lines, segments, arcs, circles and tangents are given

[RAN] = I ran it in frozen 0.0.76. [READ] = I read it in the source or the documentation. Everything else is a proposal.
Prototype: `apollonius.py` (standard Python only), its full output: `apollonius-output.txt`.

## 0. Facts about today that change the plan

- **There IS a constraint solver** (a program that moves points until stated rules hold). It is `crates/sketch`: rules Level, Plumb, Dist, Radius, Angle, OnCircle, Touch (tangent) and others, solved by Newton's method (repeated small corrections) [READ `eq.rs`, `lib.rs`]. The application uses only Fix, Level, Plumb, Dist and Radius: a level or upright side stays so, `len` and `dia` set sizes [READ `doc.rs`]. No command reaches Touch. The brief says there is no solver; that is not right.
- Lines drawn by separate commands share no points. `line` (0,0)-(10,0), `line` (10,0)-(10,10), then `len line 0 length 20`: the second line stays where it was [RAN].
- Lines and circles are numbered 0, 1, 2 in drawing order. Helper lines are renumbered when one is removed: after `aux helper 0 off` the old line 1 is line 0 [RAN]. A reference by such a number is not safe.
- The new form `sketch:circle { ... }` is not built yet; 0.0.76 refuses it [RAN].

## 1. The ways of giving each thing

Words used here. A **line** is endless. A **segment** is the piece between two ends. A circle or line **touches** another (is **tangent** to it) when they meet at one point without crossing. A **condition** is one demand that removes one degree of freedom (one number that was free).

A point value, accepted wherever a point is wanted:

| Form | Meaning |
|---|---|
| `{30, 20}` | numbers |
| `"Segment.1.start"` (`.end`, `.middle`), `"Circle.1.center"`, `"Arc.1.middle"`, `"A"` | a point of a thing, or a named point |
| `{cross = {"Line.1", "Circle.1"}, along = "first"}` | a crossing (section 4) |
| `{at = "Rect.1.bottom.start", by = {10, 5}}` | a step from another point |

### 1.1 Circle: three conditions, never more, never fewer

A circle has three numbers (centre x, centre y, radius). So every way gives exactly three: `center` counts two; `radius` (or `diameter`) one; each point in `through` one; each entry of `touch` one. This rule is the whole list, and no two entries of the list mean the same.

| Given | Answers at most |
|---|---|
| `center` + `radius` or `diameter` | 1 |
| `center` + one point in `through` | 1 |
| `center` + one `touch` (line or circle) | line 1, circle 2 |
| `radius` + two of `through`/`touch` | point/point 2, point/line 2, line/line 4, point/circle 4, line/circle 8, circle/circle 8 |
| three of `through`/`touch` | the ten problems of Apollonius (the ancient task "a circle touching three given things"): PPP 1, PPL 2, PPC 2, PLL 2, PLC 4, PCC 4, LLL 4, LLC 8, LCC 8, CCC 8 (P point, L line, C circle) |

`through` holds points. `touch` holds lines and circles only. A point is never written in `touch`, so there is one way to say "goes through".

`diameter` is kept beside `radius` on purpose: drawings give holes by diameter. It is not a second word for the same number.

### 1.2 Line: a place and a direction

| Way | Names |
|---|---|
| through two points | `through = {p, q}` |
| through a point at an angle | `through = {p}`, `angle` (counterclockwise from the X axis, or from `angle_from`) |
| through a point, parallel / square to a line | the same with `angle = 0` / `angle = 90`, `angle_from = "Line.1"` |
| parallel to a line at a distance | `distance`, `angle_from`, `side` |
| bisector (the line halfway between two lines) | `between = {{thing, side}, {thing, side}}` |
| tangent to a circle through a point | `through = {p}`, `touch = {{thing, side}}` |
| tangent to a circle in a direction | `touch = {one}`, `angle` |
| tangent to two circles | `touch = {two}` |

There are no names `parallel` or `perpendicular`: they would say again what `angle` with `angle_from` says.

### 1.3 Segment: a line with two ends

| Way | Names |
|---|---|
| two points | `from`, `to` |
| point, direction, length | `from`, `angle` (optionally `angle_from`), `length` |
| from a point to where it touches a circle | `from`, `touch = {one}` |
| between the two touch points of two circles | `touch = {two}` |
| a piece of a line between two things it meets | `from`, `to` as crossing points. No separate way |

### 1.4 Arc: a piece of a circle

**Turn**: `left` = counterclockwise, `right` = clockwise (as today's arcs [READ]).

| Way | Names | Answers |
|---|---|---|
| centre, start, end | `center`, `from`, `to`, `turn` | 1. `to` must lie on the circle, else refused |
| centre, start, included angle | `center`, `from`, `sweep` (signed, + counterclockwise) | 1 |
| on an existing circle | `on = "Circle.1"`, `from`, `to`, `turn` | 1 |
| three points | `from`, `through = {m}`, `to` | 1 |
| start, end, radius | `from`, `to`, `radius`, `turn`, `long` (true = more than half a circle) | 4 |
| start, end, included angle | `from`, `to`, `sweep` | 1 |
| start, direction at start, end | `from`, `angle`, `to` | 1 |
| continuing the piece before, smoothly | `after = "Segment.1"`, `to` | 1. It starts at that piece's end, in its direction |
| continuing, by radius and angle | `after`, `radius`, `sweep` | 1 |
| fillet (rounded corner) between two things | the command `sketch:fillet` | 4 to 8, fixed by `side` and `turn` |

No `bulge` name: the bulge (the number DXF files use) is tan(sweep/4), a second way to say `sweep`.

### 1.5 The rest a designer needs

| Thing | When | Why |
|---|---|---|
| named point | now | today's `mark`; `fix` and `join` need it |
| rectangle (corners; centre and size; corner and size; tilted) | now | the commonest outline |
| regular polygon | now | exists |
| slot (two end centres and width) | now | common in real parts, tedious by hand |
| fillet between two sketch things | now | the commonest tangent arc |
| chain/outline with arcs | now | exists as `poly`/`chain` |
| mirror in the sketch | later | useful; needs ids and the rebuild first |
| offset of a single segment or circle | now, no new command | parallel line at a distance; circle with the same centre |
| offset of a whole outline | later | needs rules for corners and for pieces that vanish |
| pattern in the sketch (repeats) | later | arrays of bodies already cover most cases |
| trim, extend | never as commands | the window gesture writes a segment or arc with crossing points as ends, or `sketch:change` |
| ellipse, spline | later, as outline pieces only | no role in tangency; an ellipse is not a circle for any method below |
| conic sections, general "curve tangent to curve" | never | a light CAD |

## 2. Choosing one answer of several

### 2.1 The candidates, compared

| Method | What it is | Verdict |
|---|---|---|
| `near = {x, y}` | the answer whose centre is nearest to a point | **Fails.** In the example below all 8 answers jump to another circle when one radius changes moderately. |
| `number = 3` | place in a fixed order (say by radius) | **Fails.** The order changes, and answers vanish. |
| side words alone | how the new thing lies against each touched thing | Stable, but **not enough**: often two answers have the same words (always for "two points and a line"). |
| side words + `turn` | the above, plus the sense in which the touch points go round | **Unique in every case tried.** My choice. |

[computed] Three circles (0,0) R10, (40,0) R8, (18,30) R6. Click on the answer at about (19.0, 6.1) (all three inside the new circle). When the third radius grows from 6 to 9.8, "nearest to (19.0, 6.1)" is suddenly the small circle that touches all three from outside. Sorted by radius, answer no. 2 at R3 = 6 is "outside, outside, around"; at R3 = 12 it is "outside, around, outside". At R3 = 30 only 4 of the 8 are left.

### 2.2 The rule, exactly

**Directions.** Every straight thing has a direction, taken from how it was given, never from the screen: a segment `from` to `to`; a line from its first point to its second, or along its `angle`; a tangent line from the first named thing to the second (point to circle, or first circle to second). The sides of a `rect` or polygon run counterclockwise whatever order the corners were typed, so "left" of a rectangle side is always inside.

**`side`** of a touched thing:

- between a straight thing and a circle: `left` or `right` = on which side of the straight thing (going along it) the circle lies. It is the same sentence whether the line or the circle is the new one.
- between two circles (new circle S, radius r; old circle G, radius R): `outside` = they lie apart (distance of centres = R + r); `inside` = S lies inside G (R - r); `around` = S encloses G (r - R).
- a point (in `through`) has no side.

A segment counts as its whole line and an arc as its whole circle. Only `sketch:fillet` demands that the touch point lies on the drawn piece.

**`turn`**: take the touch points in the order written (`through` points first, then `touch`). `left` = going round the new circle counterclockwise you meet them in that order; `right` = in the opposite order. When a radius is given there are only two touch points: the third mark is then the new centre (`left` = the centre is left of the way from the first touch point to the second).

Why it cannot flip: three points can only change their turning sense by passing through a state where two of them coincide or all lie on one straight line. Touch points on a circle are never on one line, and they coincide only where two answers merge or vanish.

[computed] 16 families (the 10 above and the 6 "radius + two"), 4000 random inputs each: side words + turn were **never** shared by two answers; side words alone very often were (PPL 2654, PLL 3999 inputs). 684135 small steps of 300 random moving triples of circles: a (words, turn) pair never jumped to another answer (measured by the movement of the touch points).

Lines never need `turn`: their side words are unique [computed for two circles and for the worked cases; argued for the rest].

### 2.3 What the writer must give, and what the program writes

- The window and the log always carry all words.
- A writer may leave out `side` or `turn` when the answer is already single. If two or more remain, the command is refused and lists them: words, centre, radius. A language model picks one from that list without seeing the screen.
- `turn` is omitted where touch points coincide (a point lying on a touched circle; two given circles that touch).

### 2.4 When the chosen answer stops existing

After a change there is no answer with these words: the whole change is refused and nothing moves ("better nothing than a wrong part"). The message names the thing, the reason and what is left:
`! Circle.4: no circle outside Circle.1, around Circle.3 (turn left): Circle.3 has grown too large. Left: 4 answers: ...`
Never fall back to the nearest one.

One honest limit: `inside` turns into `around` when the radius of the old circle passes the radius of the new one; in a generic drawing this cannot happen smoothly, but a typed jump of a number can do it. The command is then refused, which is correct: a ring round a pin is not a disc in a hole.

### 2.5 Worked cases

**(a) Three circles** `Circle.1` (0,0) R10, `Circle.2` (40,0) R8, `Circle.3` (18,30) R6. All 8 [computed, miss below 1e-14 mm], all `turn = "left"` here:

| Against 1 / 2 / 3 | centre | radius |
|---|---|---|
| outside, outside, outside | (21.1322, 10.6066) | 13.6447 |
| outside, outside, around | (21.3572, 18.3292) | 18.1441 |
| outside, around, outside | (29.5652, 6.4283) | 20.2560 |
| around, outside, outside | (10.8227, 3.5629) | 21.3941 |
| around, outside, around | (8.9608, 12.6860) | 25.5316 |
| outside, around, around | (32.0849, 16.0053) | 25.8554 |
| around, around, outside | (18.9584, -5.8184) | 29.8312 |
| around, around, around | (18.9543, 6.1056) | 29.9134 |

```
sketch:circle { touch = {{thing="Circle.1", side="outside"}, {thing="Circle.2", side="outside"}, {thing="Circle.3", side="around"}}, turn = "left" }
```

**(b) Two lines and a circle.** `Line.1` = x axis (towards +x), `Line.2` = y axis (towards +y), `Circle.1` (30,20) R8. The first quadrant is "left of Line.1, right of Line.2". There are 4 answers (centre = (r, r)); the other three quadrants have none, because the circle lies wholly in the first.

| words (Line.1, Line.2, Circle.1) | turn | radius |
|---|---|---|
| left, right, outside | right | 11.8697 |
| left, right, around | right | 19.0217 |
| left, right, around | left | 64.9783 |
| left, right, outside | left | 104.1303 |

Here the side words leave pairs and `turn` separates them.

**(c) Through (20,10) and (20,40), touching the x axis** (directed to +x). Two answers, both "left", both radius 25, centres (0,25) and (40,25). Neither side words nor "smaller/larger" can tell them apart. `turn` can: `left` = (0,25), `right` = (40,25).

```
sketch:circle { through = {{20, 10}, {20, 40}}, touch = {{thing="Line.1", side="left"}}, turn = "right" }
```

**(d) Tangent lines of two circles** (0,0) R10 and (40,0) R5, line running from the first to the second; side = where each circle lies.

| sides | kind | touch point 1 | touch point 2 |
|---|---|---|---|
| left, left | outer | (1.2500, -9.9216) | (40.6250, -4.9608) |
| right, right | outer | (1.2500, 9.9216) | (40.6250, 4.9608) |
| left, right | crossing | (3.7500, -9.2702) | (38.1250, 4.6351) |
| right, left | crossing | (3.7500, 9.2702) | (38.1250, -4.6351) |

"Outer" = both circles on the same side; "crossing" = the line passes between them. With the second circle moved to x = 12 the circles overlap: the two crossing lines vanish and their commands are refused.

## 3. Given once, or kept?

**Construction** = the numbers are computed once from other things, and the result is a plain circle. **Constraint** = a relation that is stored and solved again whenever something moves, in any direction.

**Proposal: kept construction.** Each thing stores its own command, references included. `sketch:change` alters the numbers of one thing; then every later thing is computed again in creation order, like a replay of the log. A thing may refer only to earlier things, so there are no loops and no solver. If any later thing fails, the whole change is refused and nothing moves. `sketch:delete` of a thing that others use is refused and names them. Parts already made keep their frozen copy of the outline, as today [READ].

**Enough for:** a fillet that follows its sides; a hole circle that stays tangent to two edges when the plate is resized; a belt line between two pulleys when a pulley grows; holes placed from a corner; a closed chain whose arcs continue smoothly.

**Not enough, first example:** three equal circles inside a triangle, each touching two sides and the other two circles. Each needs the others first, so no order exists. The everyday example: a segment and a smooth arc after it are drawn, and then the arc's end must lie on x = 100 by changing the segment's angle. The demand runs backwards (a later thing decides an earlier one). That needs the solver.

**Later step:** explicit relations (`sketch:tie`, say) handed to the existing solver, which already has Touch and OnCircle. A thing moved by the solver keeps its side words; after solving, check them and refuse if one has changed (the solver starts from the old position, but nothing today proves it stays on the same answer). Today's silent Level/Plumb rules should not apply to the new commands: a `rect` stays a rectangle because it is defined as one.

## 4. References inside a sketch

- Every thing gets a **name that is never given twice**: `Segment.1`, `Line.1`, `Circle.1`, `Arc.1`, `Point.1`, `Rect.1`, `Polygon.1`, `Slot.1`, `Chain.1`, `Fillet.1`. A writer may give his own (`name = "bore"`). **The program writes `name` into the log line**, so deleting or adding an earlier command never renumbers anything.
- Parts of things: `.start`, `.end`, `.middle`, `.center`. Outline sides: `Rect.1.bottom` (`.right`, `.top`, `.left`, named before any tilt), `Polygon.1.3`, `Chain.1.2`, `Slot.1.start` (the end cap at `from`), `.end`, `.left`, `.right`. A corner is the end of a side: `Rect.1.bottom.end`.
- **Crossings** have two answers at most:
  - line or segment with anything round: `along = "first"` or `"last"`, in the direction of the straight thing named first in `cross`;
  - circle with circle: `side = "left"` or `"right"` of the way from the first centre to the second;
  - two straight things: one answer, no word.
  A crossing that stops existing refuses the change. One crossing left where there were two (they merged): both words give it.
- Weak spot: sides of a chain and a polygon are numbered. Editing the point list of an existing chain can move a number. `sketch:change` of a chain should therefore refuse a changed count of points while something refers to a later side.

## 5. The numbers

### 5.1 One method or ten

**Lie sphere geometry** treats points, lines and circles alike as vectors, and "touches" becomes a simple product being zero ([Wikipedia](https://en.wikipedia.org/wiki/Problem_of_Apollonius)). The owner has such an implementation for all ten classic cases (from stored memory; I have not seen the code). Its useful core for a kernel, as used in the prototype: take the unknowns cx, cy, r and w = cx² + cy² - r². Then every condition is a **linear** equation:

- circle (g, R), s = +1 outside, -1 inside or around: `w - 2 g·c - 2 s R r + |g|² - R² = 0`
- point: the same with R = 0
- line with unit left normal n, n·x = d: `n·c - s r - d = 0`
- given radius: `r = R`

Three linear equations leave a straight line of solutions; `w = cx² + cy² - r²` is one quadratic on it.

| | one method | a formula per case |
|---|---|---|
| code | one routine for 16 families | 16 routines, each with its own traps |
| side words | they ARE the signs s | must be matched to each formula |
| degenerate input | one test: fewer than 3 independent equations | per case |
| digits | needs care (below) | some cases can be a little better |

**I would take the one method**, plus a mandatory check of every answer. A kernel that must refuse rather than guess needs one place where the check happens. Tangent lines of two circles stay a separate short formula (direct, no roots to choose), and line commands with an angle are plain vector arithmetic.

### 5.2 Keeping digits

1. Move the data so its middle is (0,0) and scale its size to 1. Circles at 1e6 mm from the origin: miss 5.6e-11 mm [computed].
2. Solve the 3 equations with full pivoting (always divide by the largest number left).
3. Solve the quadratic with the form that does not subtract two nearly equal numbers. A nearly double root (discriminant below 1e-9 relative) is taken as one root: computed as two, each holds only half the digits (seen in the prototype as two copies 1e-5 mm apart).
4. Polish with Newton's method on the real distances.
5. **Verify**: each distance must equal what the words say within the tolerance. Else there is no answer.

**Tolerance for "touches":** 1e-6 mm, times size/1000 for sketches over 1 m: the same number the region code uses for "one point" [READ `regions.rs`].

[computed] All worked cases miss by less than 1e-14 mm (asked: 1e-9). Over random inputs the worst was 1.2e-7 mm, only on circles with radii of many metres or kilometres; per metre of radius it was at most 4.7e-11 mm. A separate Newton search from random starts found 1088 solutions of 200 circle triples; none was missing from the method.

A radius huge against the givens is badly determined (at r = 1e6 mm the centre is uncertain by about 0.01 mm [computed]). Refuse r above 1000 times the size of the givens: "that is nearly a straight line". The limit is a setting.

### 5.3 Degenerate inputs

| Input | Result |
|---|---|
| three points on one line | no circle: refuse [computed] |
| two parallel lines + point between | 2 answers, told apart by `turn` [computed] |
| three parallel lines; concentric circles (same centre) with a third thing that allows none | refuse [computed] |
| concentric circles with solutions (ring between them plus a third thing) | works through the same equations; if they leave a whole family (infinitely many), refuse: "not determined" |
| equal radii | nothing special, 8 answers [computed] |
| point lying on a touched circle | 1 answer, no `turn` [computed] |
| two given circles that touch | 6 answers, two of them without `turn` [computed] |
| an answer equal to a given circle, or r = 0 | dropped |
| identical givens | refuse: not determined |

## 6. The window

Common behaviour of every tangent tool: after the last click but one, all answers that exist are drawn faint; the one whose circumference is nearest to the mouse is drawn strong, with its words beside it ("outside, outside, around, left"). Moving picks, **Tab** goes to the next, **click** or Enter takes it, Esc goes one click back. The mouse only chooses: the command written contains the words, never the mouse position.

| Tool (key today) | Mode tab | Clicks |
|---|---|---|
| Line | Two points | point, point |
| | Angle | point, then direction (or type it) |
| | Parallel | a straight thing, then drag to the side (or type the distance) |
| | Square | a straight thing, a point |
| | Bisector | two straight things; hover picks the wedge |
| | Tangent | circle then point, or circle then circle; faint answers |
| Segment (L) | Two points | point, point, ... (a chain until Esc) |
| | Length and angle | point, type both |
| | Tangent | point then circle, or circle then circle |
| Circle (C) | Centre | centre, then rim (or type radius/diameter; or click a line or circle: tangent) |
| | Three | any three of points and things; preview from the third hover |
| | Two + radius | two things, type the radius, pick |
| Arc | Three points | start, a middle point, end |
| | Centre | centre, start, end; the mouse's way round sets `turn` |
| | Radius | start, end, type radius, pick of 4 |
| | Smooth | click the end of a piece, then the new end |
| Fillet | | two things (or their corner), type the radius, pick |
| Rectangle (R) | Corners / Centre / Tilted | 2 / 2 / 3 |
| Polygon (Y) | | centre, corner or type the flat width |
| Slot | | end centre, end centre, width |
| Point | | one click |
| Trim | | click the piece to keep: writes a segment or arc and makes the original auxiliary |

What a click means: near an end, middle, centre or crossing the window writes the reference, not the numbers (as `"Segment.1.end"`), so the things follow each other. Elsewhere it writes numbers.

## 7. The commands

All have the space `sketch:`. Optional everywhere: `name`, and `kind = "real"|"aux"|"centre"` (auxiliary = drawn dashed, never part of an outline; a `line` is always aux or centre).

| Command | Names | Example |
|---|---|---|
| `sketch:new` | `plane`, or `origin`, `normal`, `x_axis`, `y_axis`, `name` | `sketch:new { plane = "xy", name = "Base" }` |
| `sketch:point` | `at` | `sketch:point { at = {15, 20}, name = "A" }` |
| `sketch:line` | `through`, `angle`, `angle_from`, `distance`, `side`, `between`, `touch` | `sketch:line { distance = 10, angle_from = "Segment.1", side = "left" }` |
| `sketch:segment` | `from`, `to`, `angle`, `angle_from`, `length`, `touch` | `sketch:segment { touch = {{thing="Circle.1", side="left"}, {thing="Circle.2", side="left"}} }` |
| `sketch:circle` | `center`, `radius`, `diameter`, `through`, `touch`, `turn` | `sketch:circle { radius = 5, touch = {{thing="Line.1", side="left"}, {thing="Line.2", side="right"}} }` |
| `sketch:arc` | `center`, `on`, `from`, `to`, `through`, `after`, `angle`, `sweep`, `radius`, `turn`, `long` | `sketch:arc { from = {0, 0}, to = {10, 0}, radius = 8, turn = "right", long = false }` |
| `sketch:fillet` | `between`, `radius`, `turn` | `sketch:fillet { between = {"Rect.1.bottom", "Rect.1.right"}, radius = 3 }` |
| `sketch:rect` | `from`, `to` / `center`, `width`, `height` / `from`, `width`, `height`; `angle` | `sketch:rect { center = {0, 0}, width = 80, height = 50 }` |
| `sketch:polygon` | `center`, `sides`, `across` or `through`, `angle` | `sketch:polygon { center = {0, 0}, sides = 6, across = 30, angle = 30 }` |
| `sketch:slot` | `from`, `to`, `width` | `sketch:slot { from = {0, 0}, to = {40, 0}, width = 8 }` |
| `sketch:chain` | `points`, `closed` | `sketch:chain { points = {{0,0}, {20,0}, {to={20,10}, center={20,5}, turn="left"}, {0,10}}, closed = true }` |
| `sketch:change` | `thing` + any names of that thing | `sketch:change { thing = "Circle.1", radius = 8 }` |
| `sketch:move` | `thing`, `by` | `sketch:move { thing = "Rect.1", by = {5, 0} }` |
| `sketch:delete` | `thing` (one or a list) | `sketch:delete { thing = "Line.1" }` |
| `sketch:clear` | | `sketch:clear {}` |
| `sketch:regions` | (a question, not logged) | `sketch:regions {}` |
| `sketch:mirror` (later) | `thing`, `about` | `sketch:mirror { thing = {"Circle.1"}, about = "Line.1" }` |

A fillet between pieces that share an end needs no `side`. Otherwise the entries of `between` are `{thing, side}`; a plain name is allowed only when the side is forced.

One name, one meaning: `angle` = a direction (a tilt); `sweep` = how much an arc goes round; `turn` = which way round (`left`/`right`); `center` = the middle of a round or symmetric thing; `at` = the place of a point; `side` = as in 2.2 (and, in `cross`, the side of the centre line); `long` = the longer arc; `thing` = the name of a drawn thing.

### Today's sketch commands [READ/RAN] and what they become

| Today | Becomes |
|---|---|
| `rect from to`, `rect x y width height` | `sketch:rect` (`x y` becomes `from`) |
| `poly points/point ... arc around left` | `sketch:chain { closed = true }` |
| `chain points` | `sketch:chain { closed = false }` |
| `line from to` | `sketch:segment` |
| `aux at dir` | `sketch:line { through, angle }` |
| `aux helper n off` | `sketch:delete` |
| `aux line n`, `aux circle n` `[off\|centre]` | `sketch:change { thing, kind }` |
| `aux mode on\|off` | stays a switch of the program, not logged |
| `ngon at sides across turn` | `sketch:polygon` (`at` to `center`, `turn` to `angle`) |
| `circle at radius\|diameter` | `sketch:circle` (`at` to `center`) |
| `len line n length`, `dia circle n diameter` | `sketch:change { thing, length \| diameter }` |
| `moveline`, `movecircle` | `sketch:move` |
| `clear` | `sketch:clear` |
| `mark name at` / `off` | `sketch:point` / `sketch:delete` |
| `sketch xy\|xz\|yz`, `sketch origin ...`, `newsketch` | `sketch:new` |
| `sketch add\|cut on n face` | `sketch:new { step = n, face = "top", use = "cut" }` (to be fixed with the rest of the core) |
| `regions` | `sketch:regions` |
| `edit sketch n` | not a sketch command (it chooses a history step of a part) |

## 8. What others do

- **AutoCAD**, circle "tangent, tangent, radius": of several circles it draws the one whose touch points are [closest to the picked points](https://help.autodesk.com/cloudhelp/2018/ENU/AutoCAD-LT/files/GUID-C60B6D5D-AAEB-420F-917F-6E6B47E92F48.htm). A choice by clicking, computed once.
- **OpenCASCADE** (an open geometry kernel): the caller qualifies each given curve as [Enclosing, Enclosed, Outside or Unqualified](https://dev.opencascade.org/doc/occt-7.8.0/refman/html/classGccEnt.html); "inside" of a curve is its left-hand side. These are our side words. All matching solutions are returned.
- **build123d** (CAD written as Python): the same qualifiers, then a selector function; its tutorial warns that [picking by index is fragile and that reversing an input edge changes which answers count](https://build123d.readthedocs.io/en/latest/tutorial_constraints.html).
- **Bouma and others, a geometric constraint solver (1995)**: chooses the answer by rules taken from the drawn sketch, admits that no automatic rule always finds the intent, and shows [a rounding arc that goes wrong when an angle changes from 45 to 30 degrees](https://www.cs.purdue.edu/cgvlab/www/resources/papers/Bouman-Computer_aided_Design-1995-Geometric_Constraint_Solver.pdf).
- **Fusion 360** users report [lines and arcs flipping to the other side of a tangent when a parameter changes](https://forums.autodesk.com/t5/fusion-design-validate-document/constrains-direction-flipping-with-change-of-parameter/m-p/9251011); the advice given is to add more dimensions or helper geometry.

The pattern: where the choice is stored as "what was nearest" or left to a solver's start position, it breaks. The FreeCAD wiki blocked my reader, so FreeCAD is not covered. I found no system that stores a turning sense as I propose; treat it as my idea, checked numerically, not as established practice.

## 9. Steps, open points, decisions

### Steps (each for one worker)

1. Reader: `space:verb { ... }` (decided already; needed first).
2. Stable names in the sketch, written into the log; references `.start/.end/.middle/.center` and point forms.
3. Each thing keeps its command; rebuild in order; `sketch:change`, `sketch:delete` with the dependants check.
4. Endless lines and segments (all ways without `touch`), crossings, `sketch:point`.
5. Kernel file for the circle method (from the specification in section 5), with the tests of the prototype: worked cases, degenerate table, random survey.
6. `touch` in circle, line, segment; refusal that lists candidates.
7. Arcs (all ways) and `sketch:fillet`; slot; rect and polygon under new names.
8. Window: references on click (snap), then tool tabs, then the faint answers with Tab.
9. Cold test: a small model writes 12 sketch tasks from a one-page card, as was done for the command form.
10. Later: mirror, outline offset, relations through the existing solver.

### What I am unsure of

- Uniqueness of side words + turn is shown by numbers, not proven. The kernel should still check: two answers with the same words = refuse.
- Whether a language model predicts `turn` well. It does not have to (it can read the refusal's list), but the cold test should measure it.
- Numbered chain sides (section 4).
- The limit for huge radii (1000 times the givens) is a guess.
- How `sketch:change` on a sketch interacts with `fix`/`join` rows on named points; I did not try it.

### Decisions for the owner

1. **How an answer is chosen.** (a, mine) side words plus `turn`; (b) a stored click point `near`: shorter, but silently gives another circle after a change.
2. **Kept or once.** (a, mine) every thing keeps what it was built from and is rebuilt; no solver yet; (b) compute once: simpler, but a changed size leaves tangencies broken; (c) full constraints now, on the existing solver: most powerful, answer choice unsafe until checked.
3. **Words.** (a, mine) `line` = endless, `segment` = piece, so today's `line` is renamed; (b) `line` stays the piece and the endless one gets another word.
