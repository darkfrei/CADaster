# Toy bricks that print without supports

Russian version: [README.ru.md](README.ru.md).

Two generators of toy bricks for a toy brick system of pitch 16 mm: plates, tiles and bricks. They differ in the
underside, the side that grips the studs of the brick below.

**Printed by the owner (told on 2026-12-31): all three flat parts (tiles) and the parts with studs; they work very well.** Not told yet: the tall bricks, and which form and which `overlap` he printed. On another printer and another plastic print the gauge first: every size was worked out by geometry.

## The two forms

**Star**, [bricks-star.cdc](bricks-star.cdc). In every block of 2 x 2 studs the gripping wall is a four-pointed
star with a square post in its middle, turned by 45 degrees and tied to the star corner to corner. A plain square
shell is the outside. A level cut is one piece. A stud sits in a triangle and is touched by three straight walls.

![a brick 2 x 4 of the form "star" from below](star-below.png)

![a level cut of it, with the studs of the brick below](star-level.png)

**Folded**, [bricks-folded.cdc](bricks-folded.cdc). The gripping wall is one closed folded line, a plain square
shell stands round it with air between them, and hollow posts stand between the studs. With `tie = 1` short necks
join them all.

![a brick 2 x 4 of the form "folded" from below](folded-below.png)

![a level cut of a plate 2 x 2, with the studs of the brick below](folded-level.png)

## The rules behind them

- A wall is two lines of a 0.4 mm nozzle: 0.8 mm.
- Nothing bridges and nothing needs support: every roof rises at 45 degrees.
- Flat parts (tiles) are printed flat side down.
- No radius in a level cut is under 0.2 mm.
- As few closed lines per layer as can be, so that the nozzle does not lift off.
- Straight walls grip a stud at 120 degrees, standing 0.1 mm into it. This holds for every stud of the form
  "star"; in the form "folded" a stud in the middle of a larger part is touched by four posts, at 90 degrees.
- In the form "star" there is a square post at 45 degrees in each block of 2 x 2, tied corner to corner.
- The outline stays a square.

## How to open a generator

In CADaster: File > Open, pick the `.cdc` file, or drop the file on the window. Its form appears (the panel
Parameters). Pick or type a value, press Enter, and the part is built again. A small part takes a few seconds; a
4 x 4 plate of either form takes about three minutes on a slow, busy two-core machine.

From the command line:

```
cadaster --open bricks-star.cdc --param "what=brick 2x4" --run "stlall file brick.stl"
cadaster --open bricks-folded.cdc --param "what=tile 2x2" --param tie=1 --run "stepall file tile.step"
```

## The parameters

| Parameter | Default | Values | What it is |
|---|---|---|---|
| `what` | plate 2x2 | plate 2x2, 2x4, 4x4; tile 2x2, 2x4, 4x4; brick 2x2, 2x4 | the part; a tile is a low part without studs |
| `gauge` | no | no; base and three tiles | the fit gauge, see below |
| `overlap` | 0.1 | 0.05, 0.10, 0.15 | how far a face that grips stands into a stud: more is tighter |
| `wall` | 0.8 | form "star": 0.8, 0.9, 1.0 | thickness of the walls |
| `side_gap` | 0.1 | form "star": 0.05 to 0.2 in steps of 0.05 | taken off every side of a part |
| `marks` | 0 | 0 to 3 | notches in the lower edge of the front wall, to tell parts apart |
| `tie` | 0 | 0, 1 | form "folded" only: 1 joins posts, folded wall and shell |

In the form "folded" `wall` and `side_gap` have no limits: its folds leave little room, and for example a wall of
1.0 or a side gap of 0.2 is refused with a message. The other numbers in the form have no limits and were not
tried at other values: `pitch` (16), `brick_h` (19.2),
`plate_h` (9.6), `stud_d` (9.4), `stud_h` (4.7), and the small chamfers and rounds. Each has its comment in the
file. A part with another pitch, height or stud does not go together with parts made with the defaults.

## The gauge

![the gauge of the form "star": the base and three tiles](gauge.png)

Printers differ, so the overlap that fits has to be found by trying.

1. Set `gauge` to "base and three tiles". You get four separate parts side by side: a plate 2 x 2 (the base) and
   three tiles 2 x 2 with overlap 0.05, 0.10 and 0.15, marked with 1, 2 and 3 notches. `what`, `overlap` and
   `marks` are not used then.
2. Save them: File > Save STL. They lie flat side down, ready to print: the base with its studs up, the tiles with
   the smooth face on the bed.
3. Push each tile onto the base and pull it off again. Take the one that holds as you like it.
4. Set `overlap` to its value and set `gauge` back to "no".

If even 0.15 is loose or 0.05 is too tight, the gauge has no answer: the form goes no further.

## Printing

No supports. Plates and bricks: studs up. Tiles: turned over, the smooth face on the bed. A file saved from the
form with `what` set to a tile holds it as built, with the smooth face up: turn it over in the slicer. The tiles of
the gauge are turned already.

One exception to "nothing bridges": with `marks` above 0 on a part printed studs up, the top of each notch is a
flat ceiling of 1.8 x 0.4 mm. On the turned tiles of the gauge the notches are open upward.
