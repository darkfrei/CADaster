# Bolts, nuts and a bolt circle

*CADaster 0.0.89.*

You will put an M8 bolt and nut through a plate and then make a circle of four. The bolt cuts its own hole. It takes
about 10 minutes.

![Four bolts and nuts in a plate](fasteners/01-result.png)

**Before you start:** make a plate 80 x 50 x 10 with one corner on the zero point, as in steps 1 to 6 of
[Your first part](first-part.md).

A **standard part** is a part you would buy, such as a bolt. The program makes it from a table. You do not draw it.

## One bolt

**1. Click the tab Structure (1), then Standard (2), then Bolt (3).** The size is M8 and the length is 30 (the length of
the screw under its head). Then close the small panel with its green tick.

![The panel Standard part](fasteners/02-standard.png)

**2. Click the new row `Bolt M8x30.1` in the tree (1).** Do not skip this: the plate is still selected.

![The bolt at the zero point](fasteners/03-bolt-new.png)

**3. Click Move (1). Type `20`, press Tab, type `25` (2).** The numbers are millimetres along X and Y.

![The panel Move](fasteners/04-move-bolt.png)

**4. Press Enter twice.** The first Enter applies the number, the second closes Move. The head is now under the plate,
and the bolt has made its hole.

![The bolt in the plate](fasteners/05-bolt-in.png)

## The nut

**5. Click Standard, then Nut, and close the panel. Click the row `Nut M8.1` (1). Click Move and type `20`, Tab, `25`,
Tab, `10` (2). Press Enter twice.** 10 is the thickness of the plate, so the nut lies on top.

![Moving the nut](fasteners/06-move-nut.png)

![The nut on the plate](fasteners/07-nut-on.png)

## The bolt circle

An **array** is a row of copies. Here the copies stand on a circle. A **bolt circle** is such a ring of bolts.

**6. Click the row `Bolt M8x30.1`, then Array (1). Choose Around (2). Type Count `4`; press Tab twice; type `40`, Tab,
`25` (3).** 40 and 25 are the middle of the plate. The first bolt is 20 from the middle, so the circle has a radius of 20.

![The panel Array](fasteners/08-array.png)

**7. Press Enter.** Then click the row `Nut M8.1` and do steps 6 and 7 again for the nut.

The tree now groups equal parts: `Bolt M8x30  4 x` and `Nut M8  4 x`. The plate has four holes.

![The finished bolt circle](fasteners/09-circle.png)

## If something goes wrong

- The panel Move says `Move: Part.1`: the plate is selected. Press Esc and click the bolt's row in the tree.
- A bolt stands there but cuts no hole: its hole must lie inside a flat face, clear of the edges and of other holes.
  In the command line, `list` says so when a hole could not be cut (from the documentation, not met here).

## The same as commands

For people who drive the program with a language model. These lines were run with `--run`.

```
rect from 0 0 to 80 50
extrude height 10
fasteners.bolt size M8 length 30
place dx 20 dy 25 row "Bolt M8x30.1"
fasteners.nut size M8
place dx 20 dy 25 dz 10 row "Nut M8.1"
array row "Bolt M8x30.1" around at 40 25 0 count 4
array row "Nut M8.1" around at 40 25 0 count 4
```

## Next

- [Open, save, export](open-save-export.md)
