# Making a vase

*CADaster 0.0.89. All sizes are in millimetres (mm). Русская версия: [vase.ru.md](vase.ru.md).*

You will make a twisted vase 180 high from a few numbers. It takes about 10 minutes.

![The finished vase](vase/01-result.png)

**Before you start:** an empty project (tab **File**, **New project**).

A vase is an ordinary **part** (a solid body) that keeps its numbers: a **section** (the shape you see if you cut it
level), a height, and a table that says how wide and how far turned the section is at each height. Change a number
later and the vase is made again.

## Make it

**1. Click the tab Structure (1), then the button Vase (2)** in the group **New**. A panel opens and shows a vase at once.

![Tab Structure, button Vase](vase/02-button.png)

**2. Type `180`.** The field **Height** is already active. **Press Enter.** The preview is made again, and the heights
in the table grow with it.

![The panel: section (1), height (2), table (3), wall (4)](vase/03-panel.png)

**3. Look at the other fields** (change them if you like; **Tab** goes to the next one):

| Field | What it does |
|---|---|
| **Section** | The shape of the cross-section: `lobes` (waves outwards), `star`, `polygon`, `circle`, or `sketch` (the closed outline of the open sketch, around its zero point). The number beside it: how many waves, points or sides. |
| **Depth** | How deep a wave is, in mm. A star has `inner` (the radius of its inner corners) and `round` instead, a polygon has `round`. |
| **Height** | The whole height of the vase. |
| **smooth / straight** | How the wall runs from one row of the table to the next: as one smooth curve, or in straight pieces with a ring at each row. A smooth curve swings a little past its points; the lines under the table say the true smallest and largest radius. |
| **Table: Height, Radius, Twist** | One row = "at this height the section has this radius and is turned by this angle". The radius is the LARGEST distance from the axis (the tips of the waves); the valleys are `Depth` less. A dash in Twist means "no point here": the angle changes evenly between the rows that have one. |
| **+ a height**, **-** | Add a row, take a row away. |
| **Wall** | Empty: the vase is SOLID. That is what the vase mode of a slicer wants. A number: hollow and open above, with a wall of that thickness (measured level, as a printer lays it) and a floor. |
| **The three lines below** | Volume, smallest and largest radius, the largest lean of the wall and the height where it is. |

![The list of sections, opened by a click on the field Section](vase/04-sections.png)

**4. Press Enter once more.** The vase is made: `Vase.1` appears in the tree. **Esc** instead makes nothing.

![The vase is in the tree](vase/05-made.png)

**5. To change it later, right-click `Vase.1` in the tree and choose Change vase.** The same panel opens with its numbers.

![Change vase](vase/07-change.png)

## Three sections

![Six lobes with a twist, a star that turns and comes back, a pentagon in straight pieces](vase/10-three-sections.png)

These three were made with the commands at the end of this page.

## Solid or hollow

Leave **Wall** empty for the vase mode of a slicer ("spiral vase"; a **slicer** is the program that prepares a model for a
3D printer). The slicer makes the wall itself from ONE line that climbs round the outside of the solid body.

For ordinary printing, **click the field Wall in the panel, type `2`, press Enter** (and Enter again to make the vase).
The vase is hollow and open above, with a floor of 2 (the field **Floor**).

![A hollow vase: wall 2, floor 2](vase/06-hollow.png)

**No holes through the wall of a vase.** The program can cut them, but do not: with a hole the outer line of a layer is
no longer closed, and the spiral of the vase mode breaks there.

## Will it print: the lean of the wall

The **lean** is how far the wall is from the vertical. A wall that leans too far is hard to print. The command
`view.lean on` colours the wall (also in the panel **Vase: more**, the small arrow beside **Vase**): grey blue = upright,
warm = 45 degrees, red = more. `measure lean` says the largest lean and its height; the picture is a round vase whose
foot opens too fast: 55 degrees at the bottom. `view.lean off` ends the colours.

![A wall that leans too far is warm and red](vase/09-lean.png)

## The second panel

![Vase: more](vase/08-more.png)

**Radius**: the whole vase wider or slimmer. **From sketch**: the side outline is read from a drawn sketch (a chain of
lines: x is the radius, y the height). **Tolerance**: how exactly the curved walls are made. **Lean**: the colours above.
**List**: every vase with its numbers.

## Saving for printing

Select the vase in the tree, click the tab **File**, then **Save STL**. It stands upright in the file. See
[Open, save, export](open-save-export.md). A hollow vase gives a large file: 21 MB for a vase 150 high with a wall of
2. That page shows how to make it smaller (here: 6 MB with `chord_mm = 0.05`).

## If something goes wrong

- `! extrude: no sketch is open: ...` after you typed a number: the Vase panel was not open any more. Click **Vase** again.
- You clicked **Vase** and the panel went away: the button also closes it. Click it once more.

## The same as commands

For people who drive the program by a language model.

```
vase.make section lobes 6 height 180 radius_at 0 34 60 46 130 26 180 36 twist 120
vase.make section star 9 inner 30 round 2 height 150 radius_at 0 30 50 42 110 24 150 34 twist_at 0 0 75 40 150 0
vase.make section polygon 5 round 4 height 140 radius_at 0 32 140 40 between straight twist 72
vase.make section circle height 80 radius_at 0 20 25 50 80 30
view.lean on
measure lean
```

`radius_at` takes pairs "height radius"; `twist` is one even twist from foot to top, `twist_at` pairs "height angle".

## Known limits (0.0.89)

- The radius of the wall at a given height cannot be asked yet; read it from the three lines of the panel or from `vase.list`.
- The side profile is typed as numbers or drawn as a sketch of lines; an editor of the profile curve in the panel
  (points dragged with the mouse, each smooth or a corner) is planned.
- `measure lean` names the outside of the wall only.

## Next

- [Open, save, export](open-save-export.md)
