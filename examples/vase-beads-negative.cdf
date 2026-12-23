# A solid star vase whose beads are NEGATIVE bodies: 48 dimples along its six ridges, no pins on the rim, no drains.
# One closed body of 216574.189 mm3 (the plain vase has 217413.277); it prints in the vase mode of a slicer.
# Change the ornament afterwards: the beads are rows of their own (larger: change the sketch of "Bead"; fewer: the array).
up axis z
vase.make section star 6 radius 34 inner 26 radius_at 0 26 45 34 90 20 120 28 twist 90 name "Ornament vase"
sketch xy
poly points 0 -2.5 arc 0 2.5 around 0 0 left
revolve
rename row "Part.1" to Bead
array row "Bead" along edge 24 of "Ornament vase" count 8 from 0.05 to 0.95
rename row "Array.1" to String
array row "String" around axis z at 0 0 0 count 6
rename row "Array.2" to Beads
negative row "Beads" of "Ornament vase"
hide row "Sketch.1" "Beads" "Bead"
activate row "Ornament vase"
