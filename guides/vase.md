# Making a vase

*CADaster 0.0.89. Русская версия: [vase.ru.md](vase.ru.md).*

A vase is an ordinary part that keeps its numbers: a section, a height, and a table that says how wide and how far
turned the section is at each height. Change a number later and the vase is made again, with its place and its colour.

## Where the tool is

Tab **Structure**, group **New**, button **Vase**. The small arrow beside it opens a second panel, "Vase: more".

![The ribbon, tab Structure](vase/ribbon.png)

## The panel

![The Vase panel with the vase it shows](vase/panel.png)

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

Keys: **Tab** goes to the next field. **Enter** takes a number and shows the vase; **Enter once more** makes it.
**Esc** makes nothing. Later: right click the vase, **Change vase**: the same panel with its numbers.

![The list of sections](vase/sections.png)

## Three sections

![Six lobes with a twist, a star that turns and comes back, a pentagon in straight pieces](vase/three-sections.png)

The same three as commands (every button writes such a line into the project; a language model writes them directly):

```
vase.make section lobes 6 height 180 radius_at 0 34 60 46 130 26 180 36 twist 120
vase.make section star 9 inner 30 round 2 height 150 radius_at 0 30 50 42 110 24 150 34 twist_at 0 0 75 40 150 0
vase.make section polygon 5 round 4 height 140 radius_at 0 32 140 40 between straight twist 72
```

`radius_at` takes pairs "height radius"; `twist` is one even twist from foot to top, `twist_at` pairs "height angle".

## Solid or hollow

![A hollow vase: wall 1.6, floor 2](vase/hollow.png)

Leave **Wall** empty for the vase mode of a slicer ("spiral vase"): the slicer makes the wall itself from ONE line that
climbs round the outside of the solid body. With a wall and a floor the vase is hollow, for ordinary printing:

```
vase.make section lobes 8 depth 6 height 160 radius_at 0 30 53 45 110 24 160 32 twist 90
vase.change row "Vase.1" wall 1.6 floor 2
```

**No holes through the wall of a vase.** The program can cut them, but do not: with a hole the outer contour of a
layer is no longer one closed line, and the spiral of the vase mode breaks there.

## Will it print: the lean of the wall

![A wall that leans too far is shown warm and red](vase/lean.png)

**Vase: more > Lean** (command `view.lean on`) colours the wall by how far it leans from the vertical: grey blue =
upright, warm = 45 degrees, red = more (the limit is the setting `vase.lean_limit_deg`). `measure lean` says the
largest lean and its height. The picture is a round vase whose foot opens too fast: 51 degrees at the bottom.

## The second panel

![Vase: more](vase/more.png)

**Radius**: the whole vase wider or slimmer. **From sketch**: the side profile is read from a drawn sketch (a chain
of lines: x is the radius, y the height). **Tolerance**: how exactly free-form walls are made. **Lean**: the colours
above. **List**: every vase with its numbers and the line that makes it.

## Saving for printing

Select the vase, **File > Save STL**: it stands upright in the file. For a hollow vase set the net coarser first
(`set stl.edge_mm 2`, or Settings > STL): with the default a hollow vase of 160 mm gives a file of about 70 MB
(known fault of 0.0.89, to be fixed).

## Known limits (0.0.89)

- The radius of the wall at a given height cannot be asked yet; read it from the three lines of the panel or from `vase.list`.
- The side profile is typed as numbers or drawn as a sketch of lines; an editor of the profile curve in the panel
  (points dragged with the mouse, each smooth or a corner) is planned.
- `measure lean` names the outside of the wall only.
