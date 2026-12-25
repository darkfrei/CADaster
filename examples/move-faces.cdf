# Moving faces: another basic way to change any body, also one that was read from a STEP file. The faces that are named go by
# a way in mm (dx dy dz, in the coordinates of the part); the faces round them grow or shrink, each on its own surface, until
# they meet again. In the window: select faces (a click, Ctrl adds more, or a frame drawn with the left button), then drag one
# of them or the arrow that stands on it.
# A plate 60 x 40 x 10 with a hole, a pocket and a round boss.
rect from 0 0 to 60 40
extrude height 10
sketch cut on 1 face top
circle at 12 20 radius 4
extrude height 20 cut
sketch cut on 1 face top
rect from 24 10 to 36 30
extrude height 5 cut
sketch add on 1 face top
circle at 50 20 radius 5
extrude height 6 add
# step 5: the right side goes out by 10
move face near 60 5 5 by 10 0 0
# step 6: the hole goes to another place; its wall is one face
move face near 16 20 5 by 0 8 0
# step 7: the floor of the pocket goes up, step 8: one wall of it to the left
move face near 30 20 5 by 0 0 2
move face near 24 20 9 by -2 0 0
# step 9: the whole boss, wall and end
move face near 55 20 13 near 50 20 16 by 8 0 0
# what is left: 70 x 40 x 10 - pi x 16 x 10 - 14 x 20 x 3 + pi x 25 x 6 = 27128.584 mm3
rename row "Part.1" to "Plate"
delete row Sketch.1
delete row Sketch.2
delete row Sketch.3
delete row Sketch.4
