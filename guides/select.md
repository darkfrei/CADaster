# Selecting faces and parts

*CADaster 0.0.89.*

You will make two boxes and learn every way to select them. It takes about 10 minutes.

![A part and four faces selected by a frame](select/01-result.png)

**Before you start:** an empty project (tab **File**, **New project**).

A **part** is a solid body. A **face** is one surface of it. What is **selected** is drawn with an orange outline; the
next action (move, delete) works on it.

## Make two boxes

**1. Press R. Click where the red and green axes meet, type `30`, press Tab, type `30`, press Enter.**

**2. Click a second point to the right of the first square, along the red axis. Move the mouse a little, type `30`,
Tab, `30`, Enter. Press Esc.** Both squares are in one sketch (one flat drawing).

**3. Press E** (Extrude: pull the sketch up into solids), **type `10`, press Enter.** You have two boxes, `Part.1` and
`Part.2`. Click the eye beside `Sketch.1` in the tree (the list on the left) to hide the sketch. Press **Esc** so that
nothing is selected. Hold the right mouse button and drag to bring both boxes to the middle.

![Two boxes](select/02-two-boxes.png)

## In the view

**4. Click a face.** That face is selected.

![One face](select/03-face.png)

**5. Hold Shift and click the top of the other box.** Now two faces are selected, of two parts. The status line at the
top counts them.

![Two faces with Shift](select/04-two-faces.png)

**6. Press Esc.** Nothing is selected.

## In the tree

**7. Click `Part.1` in the tree.** The whole part is selected.

![A part selected in the tree](select/05-tree.png)

**8. Hold Ctrl and click `Part.2` in the tree.** Both are selected. **Ctrl** adds or removes one row. **Shift** selects
all rows from the one you clicked last up to this one.

![Two parts selected in the tree](select/06-tree-two.png)

## With a frame

Press Esc first. A **frame** is a rectangle that you drag with the left button, starting beside the parts.

**9. Drag from the upper left to the lower right**, around the first box and part of the second. From left to right, the
frame takes only what is completely inside: here one part.

![Frame from left to right](select/07-frame-left-right.png)

**10. Press Esc. Drag from the upper right to the lower left** in the same way. From right to left, the frame also takes
the faces it touches: here the first part and four faces of the second.

![Frame from right to left](select/08-frame-right-left.png)

Holding Shift or Ctrl while you drag a frame adds to what is selected.

## Active and selected

**11. Press Esc, click `Part.1` in the tree, then double-click `Part.2` in the tree.** Now `Part.2` is **active** (the
tools that change a part work on it; the tree writes `active` after its name) and `Part.1` is **selected** (commands
such as delete or move work on it). They can be different. The active part has a green outline.

![Active Part.2, selected Part.1](select/09-active.png)

## If something goes wrong

- A click in empty space did not clear the selection: press **Esc**.
- You selected too much: press **Esc** and start again. **Z** (undo) does not undo a selection.
- A drag moved a part and you only wanted a frame: you started the drag on something selected. Press **Z**, press Esc,
  and start the drag in empty space.

## The same as commands

For people who drive the program by a language model. These lines were run.

```
rect from 0 0 to 30 30
rect from 45 0 to 75 30
extrude height 10
select row "Part.1" "Part.2"
select off
activate row "Part.2"
```

## Next

- [Several parts](several-parts.md)
