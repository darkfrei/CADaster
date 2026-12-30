# Generators

Russian version: [README.ru.md](README.ru.md).

A generator is a CADaster Code file (`.cdc`): a short program that builds a whole project from a few numbers.
You do not need to read the code to use one.

- **In the window:** File > Open, pick the `.cdc` file. The panel Parameters lists its numbers. Click a line,
  type another value, press Enter: the model is built again.
- **From the command line:** `cadaster --open tracks.cdc --param pitch=16 --param teeth=10 --run "stepall file track.step"`
- **What comes out** is an ordinary project: save it, export STEP or STL, go on working on it by hand.

## Tracks and wheels

[tracks/](tracks/README.md): links of a crawler track with any pitch and width, toothed wheels for them, and a
closed track round two wheels. Prints without supports.

![a track round two wheels](tracks/track.png)

## Toy bricks that print without supports

[toy-bricks/](toy-bricks/README.md): plates, tiles and bricks of a toy brick system of pitch 16 mm, in two forms of
the underside ("star" and "folded"), made for a 0.4 mm nozzle: walls of two lines, roofs at 45 degrees, nothing that
bridges. One run makes a gauge of a base and three tiles to find the fit. Nothing of it has been printed yet: print
the gauge first.

![a brick 2 x 4 of the form star from below](toy-bricks/star-below.png)

## Smaller ones

They lie in [../code/](../code/) and are good first reading for writing a generator of your own.

| | Generator | Its numbers |
|---|---|---|
| ![](pictures/1-plate-with-holes.png) | [1-plate-with-holes.cdc](../code/1-plate-with-holes.cdc): a plate with a row of holes | length, width, thickness, number and diameter of the holes |
| ![](pictures/2-bracket.png) | [2-bracket.cdc](../code/2-bracket.cdc): an angle bracket with ribs and screw holes | both legs, wall, width, screw, number of ribs |
| ![](pictures/3-vase-family.png) | [3-vase-family.cdc](../code/3-vase-family.cdc): a family of vases, each slimmer, higher and more twisted | how many, height, radius, twist |
| ![](pictures/4-gear-stack.png) | [4-gear-stack.cdc](../code/4-gear-stack.cdc): gears of falling size on one shaft | module, teeth, stages, width |
| ![](pictures/5-table.png) | [5-table.cdc](../code/5-table.cdc): a table whose legs come from another file | sizes of the top, height, legs |

## Writing your own

A number becomes a parameter by one line at the top of the file: `params.pitch = 12`. It can be a list to pick from, `params.what = choose { "lid", "box" }`, or a number with limits,
`params.wall = number { 2, min = 1, max = 6 }`. Everything else is commands,
the same ones the window writes. The language on one page: `cadaster --commands card`. Every command with its
names: `cadaster --commands body:extrude`. The pictures on this page were made by the program itself:
`picture file track.png view corner`.
