# First steps: the window, the mouse, the keys

*CADaster 0.0.89. All sizes are in millimetres (mm).*

You will make a simple box and learn to select it, turn it, zoom, delete it and undo. It takes about 10 minutes.

![The window with a box in it](first-steps/01-result.png)

**Before you start:** double-click the program file to start CADaster. There is nothing to install.

## The window

![Ribbon, tree, view, panel](first-steps/02-window.png)

1. **Ribbon**: the tabs at the top (File, Sketch, Model, ...) and their buttons. Rest the mouse on a button to read what it does.
2. **Tree**: the list of everything in your project: sketches and parts.
3. **View**: the 3D space where you see and click your model.
4. **Panel**: appears when a tool needs numbers. The green tick accepts, the red cross cancels, `?` is help.

![Status line, hints, command line](first-steps/03-lines.png)

5. **Status line**: what is open, what is selected, and what the program just did. A text that starts with `!` says why
   something did not work.
6. **Hints**: what you can do with the mouse right now.
7. **Command line**: for typing commands. You do not need it in these guides.

A **sketch** is a flat drawing. A **part** is a solid body. To **extrude** is to pull a sketch up into a part.

## Make something to practise on

**1. Press R** (the Rectangle tool). **Click where the red and green axes meet, move the mouse up and right, type `80`,
press Tab, type `50`, press Enter. Press Esc.** A rectangle is drawn.

**2. Press E** (Extrude), **type `10`, press Enter.** You have a box, `Part.1`.

## Select

**3. Click the top of the box.** The face turns blue and the status line says `a flat face of Part.1`. A **face** is one
surface of a body.

![A face is selected](first-steps/04-face.png)

**4. Click `Part.1` in the tree.** Now the whole part is selected, with orange edges and arrows.

![The whole part is selected from the tree](first-steps/05-tree.png)

More about this: [Selecting](select.md).

## Look around

**5. Hold the middle mouse button (the wheel) and move the mouse.** The view turns.

![The view turned](first-steps/06-turn.png)

**6. Hold the right mouse button and move the mouse.** The view slides. **Roll the wheel** to zoom in and out, toward the
place under the mouse.

![Zoomed in](first-steps/07-zoom.png)

**7. To get back, click the tab View (1), then Corner (2), then Fit (3).** *Corner* looks from the front, right and above.
*Fit* brings the active part into the window. (The **active** part is the one the tools work on; it has the word `active`
in the tree.)

![View, Corner, Fit](first-steps/08-corner.png)

## The menu, Delete and Undo

**8. Right-click `Part.1` in the tree.** A menu opens with what you can do to this part. **Press Esc** to close it.

![The menu of a part](first-steps/09-menu.png)

**9. Click `Part.1` in the tree, then press Delete.** The part is gone. The sketch stays.

![The part is deleted](first-steps/10-deleted.png)

**10. Press Z** (or Ctrl+Z). This is **undo**: it takes back the last step. The part is back. Press it again to go further back.

![Undone](first-steps/11-undone.png)

## Keys

| Key | What it does |
|---|---|
| R, C | draw a rectangle, a circle |
| V | the Select tool |
| E | Extrude |
| Enter | accept what you typed, finish a tool |
| Tab | go to the next number field |
| Esc | cancel, put the tool away |
| Delete | delete what is selected |
| Z or Ctrl+Z | undo |

## Where your files go

All folders are beside the program file.

- **Save as** (tab File) writes your project into the folder `projects`.
- STEP and STL files (for other programs and for 3D printing) go into the folder `exports`.

On Windows the usual Windows file window asks where to save (from the documentation, not tried here). See [Open, save, export](open-save-export.md).

## If something goes wrong

- `! the height is 0: drag the arrow or type a height first (Esc closes the panel)` - type a number before Enter in Extrude.
- A panel you do not want is open: press **Esc**.
- You cannot find your part: click the tab **View**, then **Fit**.

## The same as commands

For people who drive the program by a language model. These lines were run.

```
rect from 0 0 to 80 50
extrude height 10
delete row "Part.1"
undo
```

## Next

- [Your first part](first-part.md)
