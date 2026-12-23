# What can be put on a vase today: 6 drain holes in its floor (an array of a negative body), a string of beads up a spiral
# ridge (an array along the edge) repeated on all 6 ridges (an array of that array), and 6 pins on the tips of the rim (an array
# around the axis). Beads and pins are parts of their own that stand on the vase; the holes are cut into it.
# Cutting into the free-form wall itself works since 0.0.71: see vase-with-holes.txt.
# Try afterwards:
#   vase.change row "Ornament vase" twist 45      (the beads follow the ridges, the holes stay)
#   array row String count 12                     (more beads on every ridge)
#   array row Drains count 4                      (fewer holes)
#   place row "Bead" dz -0.6                      (all beads sit deeper in the ridge)
#
# Volume 60945.193 mm3 (the vase): 61246.786 less 6 holes D4 through the floor of 4 mm (6 pi 4 4 = 301.593)
up axis z
vase.make section star 6 radius 34 inner 26 radius_at 0 26 45 34 90 20 120 28 twist 90 wall 3 floor 4 name "Ornament vase"
sketch xy
circle at 9 0 radius 2
extrude height 10
rename row "Part.1" to Drain
place row "Drain" dx 0 dy 0 dz -3
array row "Drain" around axis z at 0 0 0 count 6
rename row "Array.1" to Drains
negative row "Drains" of "Ornament vase"
sketch xy
circle at 0 25.2 radius 1.2
extrude height 5
rename row "Part.2" to Pin
place row "Pin" dx 0 dy 0 dz 119.5
array row "Pin" around axis z at 0 0 0 count 6
rename row "Array.2" to Pins
sketch xy
poly points 0 -1.6 arc 0 1.6 around 0 0 left
revolve
rename row "Part.3" to Bead
array row "Bead" along edge 24 of "Ornament vase" count 8 from 0.05 to 0.95
rename row "Array.3" to String
array row "String" around axis z at 0 0 0 count 6
rename row "Array.4" to Beads
hide row "Sketch.1" "Sketch.2" "Sketch.3"
activate row "Ornament vase"
