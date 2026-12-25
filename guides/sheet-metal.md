# Sheet metal: a bent bracket and its flat pattern

*CADaster 0.0.89.*

You will bend two walls on a 2 mm steel plate and get the flat piece to cut. It takes about 10 minutes.

![A plate with two bent walls](sheet-metal/01-result.png)

**Before you start:** draw a rectangle 80 x 50 with one corner on the zero point, as in steps 1 to 4 of
[Your first part](first-part.md). Do not extrude it.

A **flange** is a wall bent up from a plate. The **flat pattern** (also "blank" or "unfolding") is the flat piece you
cut before you bend it.

## The plate

**1. Click the tab Sheet (1), then the button Sheet (2). The thickness is 2 mm (3). Press Enter.** The material in the
panel is Steel S235.

![The panel Sheet](sheet-metal/02-sheet.png)

## The walls

**2. Click Flange L (1). Point at the short right edge of the plate until it says `side 1: click to bend it`, and click
(2).**

![Choosing the side](sheet-metal/03-flange.png)

**3. In the panel click the number beside Height mm, type `20` (1), press Enter.** 20 is the height over the plate.

![The height of the wall](sheet-metal/04-height.png)

**4. Click the opposite short edge (`side 3`) (1). Press Enter, then Esc.** The height 20 is already there. Esc ends the
flange tool.

![The second wall](sheet-metal/05-second.png)

## The flat piece

**5. Click Flat.** A new part `Part flat.1` appears beside the bracket. It is the flat piece with 2 bend lines,
120.325 x 50 mm. The picture was taken after View, Fit.

![The flat part](sheet-metal/06-flat.png)

**6. To only look at the bracket unfolded, click `Part.1` in the tree if another part is active, then Unfold view (1).
Click it again to fold.** This changes the picture only: exports, mass and measures still use the folded part.

![Unfold view](sheet-metal/07-unfold.png)

To get the flat piece for a cutting shop, save `Part flat.1` as STEP: see [Open, save, export](open-save-export.md).

## If something goes wrong

- The status line says `nothing selected` after a click: you did not hit a side. Point at an edge until the yellow
  marking and the words `click to bend it` appear.
- A wrong wall: press **Z** (undo).

## The same as commands

For people who drive the program with a language model. These lines were run with `--run`.

```
rect from 0 0 to 80 50
sheet.plate thickness 2
sheet.flange sides 1,3 angle 90 height 20
sheet.flat row Part.1
```

## Next

- [Open, save, export](open-save-export.md)
