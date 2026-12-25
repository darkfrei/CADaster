# Change a part

*CADaster 0.0.89. All sizes are in millimetres (mm).*

You will change a finished plate by grabbing its faces: make it thicker, move the hole, remove a round corner and a
hole, and add a boss (a short round post). It takes about 10 minutes.

![The changed plate](change-a-part/01-result.png)

**Before you start:** make the plate of [Your first part](first-part.md) (80 x 50 x 10, hole 20, four fillets of 5,
sketches hidden). Stop before saving, or open your saved `plate`.

A **face** is one surface of a body. A **fillet** is a rounded edge. A **sketch** is a flat drawing.

![The plate you start with](change-a-part/02-start.png)

## Make it thicker

**1. Click the top face.** It turns blue and an orange arrow stands on it.

![Click the top face; the arrow](change-a-part/03-face.png)

**2. Click the arrow.** The status line says `type the way along this arrow in mm and press Enter`.

**3. Type `5` and press Enter.** The number shows beside the arrow while you type. The plate is now 15 thick, and the
hole and the round corners follow. (You can also drag the arrow with the left button.)

![The number typed beside the arrow](change-a-part/04-type.png)
![The thicker plate](change-a-part/05-thicker.png)

**Do not skip step 2.** While a sketch is open (the word `open` in the tree, even if the sketch is hidden), a number typed
without clicking the arrow goes to Extrude of that sketch, not to your face.

## Move the hole

**4. Click in an empty place, then click the round wall inside the hole.**

![Click the wall of the hole](change-a-part/06-hole.png)

**5. Hold the left button on the wall and drag it to the right.** The hole goes with the mouse. The status line says how
far it went, for example `moved 1 face by 16 0 0`. Esc while dragging puts it back.

![The hole has moved](change-a-part/07-moved.png)

## Remove a round corner and the hole

**6. Click in an empty place, then click a round corner.**

![Click a round corner](change-a-part/08-corner.png)

**7. Press Delete.** The corner is sharp again.

![The corner is sharp](change-a-part/09-sharp.png)

**8. Click the wall of the hole and press Delete.** The hole is closed.

![The hole is gone](change-a-part/10-no-hole.png)

**9. Press Z.** Z is **undo**: it takes back the last step. The hole is back.

## Add a boss with a sketch

To **extrude** is to pull a sketch into a solid, or through one.

**10. Click in an empty place, then double-click the top face.** A new sketch starts on it.

**11. Click the tab Sketch, then Circle. Click on the top face, left of the middle. Move the mouse a little, type `16`,
press Enter, then Esc.** `16` is the diameter.

![A circle of 16 on the top face](change-a-part/11-circle.png)

**12. Press E. Hold the left button on the arrow and drag it up, then press Enter.** The panel chose **Add** by itself,
because nothing is in the way above the face.

![Drag up: Add](change-a-part/12-add.png)

**13. To cut a pocket instead:** press **Z** to take the boss away, press **E**, and drag the arrow **down**. The panel
now says **Take away**. Press Enter, or Esc to keep nothing. You can always click the other button yourself.

![Drag down: Take away](change-a-part/13-take-away.png)

**14. Click the eye beside `Sketch.3` in the tree** to hide the sketch.

## If something goes wrong

- `! delete face: refused: face 0 (flat) cannot be deleted: the faces round it do not meet when they grow ...` - you
  tried to delete the top of the plate. Nothing changed. Delete a hole, a fillet or a pocket, not a main side.
- `! move face: refused: ... runs smoothly into face ..., which does not go along` - a round face beside it must move
  too: hold Ctrl and click it, then drag.
- You typed a number and got `! refused: the bodies touch only along a line or at a point ...` - you skipped step 2.
  The number extruded the old sketch. Nothing changed: click the arrow and type again.

## The same as commands

For people who drive the program by a language model. These lines were run on the plate of the first guide.

```
move face near 15 10 10 by 0 0 5
move face near 30 25 7 by 16 0 0
delete face near 80 2 7
```

## Next

- [Selecting](select.md)
- [Several parts](several-parts.md)
