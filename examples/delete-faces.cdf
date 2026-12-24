# Deleting faces: the basic way to change any body, also one that was read from a STEP file. Only the faces that are named
# go; the faces round them grow, each on its own surface, until they close the gap. In the window: click a face (Ctrl adds
# more, Ctrl and a drag draws a frame round them), then the key Delete.
# A plate 60 x 40 x 12 with a counterbored hole, a pocket, a round boss and a fillet.
rect from 0 0 to 60 40
extrude height 12
sketch cut on 1 face top
circle at 15 20 radius 6
extrude height 4 cut
sketch cut on 2 face top
circle at 15 20 radius 3
extrude height 20 cut
sketch cut on 1 face top
rect from 28 10 to 40 30
extrude height 5 cut
sketch add on 1 face top
circle at 50 20 radius 5
extrude height 6 add
fillet radius 2 between 1 top 1 side 0
# step 7: the wall of the narrow hole goes; the counterbore stays as a pocket of diameter 12, depth 4
delete face near 18 20 3
# step 8: the pin and the fillet, in one go
delete face near 55 20 15 near 50 20 18 near 30 0.6 11.4
# step 9: the floor of the pocket goes: its walls grow on through the plate
delete face near 34 20 7
# what is left: 60 x 40 x 12 - 12 x 20 x 12 - pi x 36 x 4 = 25467.611 mm3
rename row "Part.1" to "Plate"
delete row Sketch.1
delete row Sketch.2
delete row Sketch.3
delete row Sketch.4
delete row Sketch.5
