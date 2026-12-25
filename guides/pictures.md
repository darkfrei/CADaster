# Pictures of parts

*CADaster 0.0.96.*

You will save a picture of one part and an atlas of several. It takes about 5 minutes. The two pictures on this page were
made by the program itself, with the commands shown.

**Before you start:** make any part, or open an example (File > Open, then `examples: vase-with-holes.cdf`).

## A picture of one part

**1. Click the part in the tree. Then click the tab File and Save picture.** A panel opens at the right.

**2. Leave "What" at `one`. Click a box to change the size or the view. Click OK (the green tick).** On Windows the usual
file window asks for the name (not tried for this page).

![One vase: white ground, grey shading](pictures/01-one.png)

The picture shows the part only, with no buttons, grid or lines of the window. As a command:

    picture file vase.png row "Vase with holes" size 480

## An atlas of several parts

**1. Click the empty ground, so that nothing is selected: then every shown part is taken.** (Or select the ones you want.)

**2. Open Save picture again and click the box of "What" until it says `atlas`. Set the columns. Click OK.**

![Four vases at one scale with their names](pictures/02-atlas.png)

All parts have **one scale**: the last vase is smaller because it is smaller. Set "Scale" to `each` and every part fills
its cell. As a command:

    picture atlas file vases.png rows "Lobed vase" "Ribbed vase" "Star vase" "Vase with holes" columns 4 size 360

(These four are the examples `vase-six-lobes`, `vase-ribs`, `vase-star-turn-back` and `vase-with-holes`, opened one after
the other.)

## Previews of your files

A project saved as `.cdg` keeps a small picture of this kind. To see it in the Windows explorer: File > Settings >
Program, tick "show previews of .cdg in the explorer". This has not been tried on Windows yet; see
`docs/thumbnails-test.md`.
