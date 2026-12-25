# Your first part: a plate with a hole and round corners

*CADaster 0.0.89. All sizes are in millimetres (mm).*

You will make a plate 80 x 50 x 10 with a hole of 20 and four round corners. It takes about 10 minutes.

![The finished plate](first-part/01-result.png)

**Before you start:** start CADaster with an empty project (tab **File**, button **New project**).

Two words first. A **sketch** is a flat drawing. To **extrude** is to pull a sketch up into a solid body.
The finished body is called a **part**.

## Draw the outline

**1. Click the tab Sketch, then the button Rectangle.** (A new, empty project often starts with this tool already on.)

![Tab Sketch, button Rectangle](first-part/02-rectangle.png)

**2. Click where the red and the green axis meet.** This is the first corner of the rectangle. The small label beside the
mouse reads `0, 0`.

![The first corner at the zero point](first-part/03-origin.png)

**3. Move the mouse up and to the right. Type `80`, press Tab, type `50`, press Enter.** A small box at the mouse shows
the width and the height while you type. The rectangle appears and `Sketch.1` appears in the list on the left (the **tree**).

![Width and height typed at the mouse](first-part/04-size.png)

**4. Press Esc.** This puts the Rectangle tool away.

## Pull it up

**5. Click Extrude** (tab **Sketch**, group **Make**).

![The button Extrude](first-part/05-extrude.png)

**6. Type `10` and press Enter.** The panel on the right shows the height in the field **Height mm**. `Part.1` appears in the tree.

![Height 10 in the Extrude panel](first-part/06-height.png)

**7. Click the tab View, then the button Fit.** The whole part is now in the window.

## Cut the hole

**8. Double-click the top face of the plate.** A new sketch `Sketch.2` starts on that face. The Rectangle tool is on again.

![Double-click the top face](first-part/07-face.png)

**9. Click the tab Sketch, then Circle. Move the mouse over the plate until the label beside it reads `40, 25`, and
click.** This is the middle of the plate.

![Tab Sketch, button Circle, then the centre at 40, 25](first-part/08-centre.png)

**10. Move the mouse a little, type `20`, press Enter, then press Esc.** `20` is the diameter of the hole.

![The diameter typed at the mouse](first-part/09-diameter.png)

**11. Click Extrude. In the panel click Take away (1), then tick Through (2), then press Enter.** *Take away* removes
material. *Through* cuts as deep as the material goes.

![Take away and Through](first-part/10-take-away.png)

## Round the corners

A **fillet** is a rounded edge.

**12. Click the tab Model (1), then the button Fillet (2).**

![Tab Model, button Fillet](first-part/11-fillet.png)

**13. In the panel tick the four lines that start with `10:`, `11:`, `12:` and `13:`, each of which shows the length `10`.
Then type `5` and press Enter.** These are the four upright edges. The ticked edges turn orange in the view.

![Four edges ticked, radius 5](first-part/12-edges.png)

**14. Hide the two sketches: click the eye beside `Sketch.1` and the eye beside `Sketch.2` in the tree.** Hiding a sketch
does not change the part.

![The eyes of the two sketches](first-part/13-eyes.png)

## Save

**15. Click the tab File (1), then Save as (2). Type `plate` and press Enter.** The project is written as `plate.cdf`
into the folder `projects` beside the program.

![Save as, with the name typed](first-part/14-save.png)

On Windows the usual Windows "save" window opens in place of the typed name. These pictures were made without it.

## If something goes wrong

Read the line at the top of the view. The program says there what it did, or why it did nothing (the text then starts with `!`).

- `! no sketch is open: draw one first (Sketch tab), or double click one in the tree` - you clicked **Extrude** with nothing drawn.
- `! the height is 0: drag the arrow or type a height first (Esc closes the panel)` - type a height before Enter.
- `! fillet: ... radius 30 is too large ... 24.96 mm still works, make the radius that small` - type a smaller radius.
- A step went wrong: press **Z** (or Ctrl+Z). It takes back one step. Press it again for one more.

## The same as commands

For people who drive the program by a language model. These lines were run and give the same plate.

```
rect from 0 0 to 80 50
extrude height 10
sketch add on 1 face top
circle at 40 25 radius 10
extrude height 10 cut
fillet radius 5 edge 10 edge 11 edge 12 edge 13
hide row "Sketch.1" "Sketch.2"
```

## Next

- [Change a part](change-a-part.md)
- [Open, save, export](open-save-export.md)
