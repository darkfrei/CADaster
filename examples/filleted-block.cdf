# A block 60 x 40 x 20 with a round boss and a blind hole, and fillets on its edges.
# A fillet is a step of the part like an extrude: it can be changed or removed later, for
# example   fillet change step 4 radius 3   or   fillet remove step 4
# The faces are named by the step that made them: 1 top is the top of the block, 1 side 0
# the wall over the first line of its sketch, 2 circle 0 the wall of the boss.
rect from 0 0 to 60 40
extrude height 20
sketch add on 1 face top
circle at 22 20 radius 10
extrude height 12 add
sketch cut on 1 face top
circle at 47 20 radius 5
extrude height 12 cut
# step 4: two long edges of the top
fillet radius 6 between 1 top 1 side 0 between 1 top 1 side 2
# step 5: the rim of the boss, step 6: its foot (an inner edge: material is added)
fillet radius 3 between 2 top 2 circle 0
fillet radius 2 between 1 top 2 circle 0
# step 7: the mouth of the hole
fillet radius 1 between 1 top 3 circle 0
rename row "Part.1" to "Filleted block"
