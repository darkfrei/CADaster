# A round flange 160 x 20 with a pipe hole D60, 8 holes D13.5 with a rounded mouth and 8 bolts M12 with their washers.
# The holes and the bolts are ARRAYS: one hole and one set (a bolt with its washer, an assembly) are made, the arrays repeat them
# around the axis. Other numbers later:
#   array row Holes count 12, array row Bolts count 12
#   array row Bolts skip 3 5            (the third and the fifth set are switched off)
#   place row "Hole D13.5.1" dx 2       (all holes 2 mm further out)
# The hole is one body made from numbers (negative hole): the hole and the rounding of its mouth in one tool.
#
# Volume 322501.021 mm3 (the flange): 20 pi (80^2 - 30^2) - 8 (20 pi 6.75^2 + the ring of the rounding, Pappus: 21.4951 mm3)
part name Flange
circle at 0 0 radius 80
circle at 0 0 radius 30
extrude height 20
hide row "Sketch.1"
assembly name Set
fasteners.washer size M12 name Washer
place row "Washer" dx 60 dy 0 dz 20
fasteners.bolt size M12 length 40 name Bolt
turn row "Bolt" axis x angle 180 center 0 0 0
place row "Bolt" dx 60 dy 0 dz 22.5
activate root
array row "Set" around axis z at 0 0 0 count 8 angle 360
rename row "Array.1" to Bolts
negative hole diameter 13.5 depth 21 mouth fillet 1.5 bottom flat at 60 0 20 normal 0 0 1 of "Flange"
array row "Hole D13.5.1" around axis z at 0 0 0 count 8 angle 360
rename row "Array.2" to Holes
hide row "Holes"
