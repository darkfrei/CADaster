# Several parts: instances, moving, cutting through

*CADaster 0.0.89. All sizes are in millimetres (mm).*

You will make a box, place a second one that follows it, drill both at once, set one free, and cut a groove through
both. It takes about 15 minutes.

![Two parts with holes and a groove](several-parts/01-result.png)

**Before you start:** an empty project (tab **File**, **New project**).

A **part** is a solid body. An **instance** is the same part a second time: it has its own place but the same shape.
A **sketch** is a flat drawing. To **extrude** is to pull a sketch into a solid, or through one.

## A box and its instance

**1. Press R, click where the red and green axes meet, type `40`, Tab, `30`, Enter, press Esc. Press E, type `10`,
Enter.** You have `Part.1`. Click the eye beside `Sketch.1` in the tree (the list on the left). Roll the mouse wheel back
a little to make room.

**2. Right-click `Part.1` in the tree and choose Instance.**

![The menu of a part: Instance](several-parts/02-instance.png)

**3. The instance `Part.1.1` lies exactly on the first box, and the panel Move is open. Type `60` (in Along X), press
Enter, and press Enter once more** to accept. (Esc would take the move back.)

![Move: 60 along X](several-parts/03-move.png)

**4. Hold the right mouse button and drag to see both.** The tree shows `Part.1.1 -> Part.1`: an instance of Part.1.

![Two boxes and the tree](several-parts/04-two.png)

Later you can move a part again: click it in the tree and drag one of its arrows, or click an arrow, type a distance and
press Enter.

## One hole, two boxes

**5. Press Esc. Double-click the top of the first box. Click the tab Sketch, then Circle. Click the middle of the top,
move a little, type `12`, Enter, Esc.**

**6. Press E. Click Take away (1), tick Through (2).** The hole shows on both boxes before you accept.

![Take away and Through](several-parts/05-take-away.png)

**7. Press Enter.** Both have the hole, because they share one shape.

![Both boxes have the hole](several-parts/06-both-holes.png)

## Set one free

**8. Right-click `Part.1.1` in the tree and choose Make own.** It becomes `Part.2`, a part of its own. What you do to one
now does not change the other.

![Make own](several-parts/07-make-own.png)

## One cut through two parts

**9. Click the tab Sketch, then XY** (a new sketch on the ground plane; you look from above). **Press R. Move the mouse
left of the first box, a little above the red axis, until the label reads `-10, 5`, and click.**

![New sketch on XY, first corner](several-parts/08-xy.png)

**10. Move to the upper right, type `120`, Tab, `4`, Enter, Esc.** A long thin rectangle crosses both boxes.

![The long rectangle](several-parts/09-slot.png)

**11. Click the tab View, then Corner. In the tree click `Part.1`, then hold Ctrl and click `Part.2`.**

![Both parts selected](several-parts/10-both-selected.png)

**12. Press E. Hold the left button on the arrow and drag it up a little, to about `6`. Press Enter.** The panel says
**Take away** and `out of 2 parts`. Both boxes get a groove.

![Drag the arrow: Take away from 2 parts](several-parts/11-drag.png)

**13. Hide the sketches** with their eyes in the tree.

## If something goes wrong

- `! at Part.1: refused: the part would fall into separate pieces` - the cut would split a box. Make it less deep or narrower.
- `! at Part.1: refused: near (...) a wall of no thickness would be left ...` - the cut only just touches the hole. Make
  it a little smaller or larger.
- `! the height is 0: ...` - in step 12 drag the arrow. In this version the buttons Add and Take away can set the typed
  height back to 0.

## The same as commands

For people who drive the program by a language model. These lines were run.

```
rect from 0 0 to 40 30
extrude height 10
instance row Part.1
place row Part.1.1 dx 60
sketch cut on 1 face top
circle at 20 15 radius 6
extrude height 10 cut
own row Part.1.1
sketch xy
rect from -10 3 to 110 7
extrude height 6 cut anywhere row "Part.1" "Part.2"
```

## Next

- [Open, save, export](open-save-export.md)
