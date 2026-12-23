# A plate 80 x 50 x 10 with round corners: the rim on top is chamfered, the rim below is rounded, and the hole in the
# middle has a chamfered mouth. A chamfer is a step of the part like a fillet: it can be changed or removed later, for
# example   chamfer change step 2 size 3   or   chamfer change step 2 size 3 angle 30   or   chamfer remove step 2
# One edge of a rim is named; it runs on smoothly round the corners, so the whole rim is taken along.
#
# Volume 37686.968 mm3
poly points 8 0 72 0 arc 80 8 around 72 8 left points 80 42 arc 72 50 around 72 42 left points 8 50 arc 0 42 around 8 42 left points 0 8 arc 8 0 around 8 8 left
circle at 40 25 radius 6
extrude height 10
# step 2: the rim on top, 2 mm along both faces
chamfer size 2 between 1 top 1 side 0
# step 3: the rim below
fillet radius 1.5 between 1 bottom 1 side 0
# step 4: the mouth of the hole on top, 1.5 mm along the top and 1 mm down the wall (the face named first gets size)
chamfer size 1.5 size2 1 between 1 top 1 circle 0
rename row "Part.1" to "Chamfered plate"
hide row "Sketch.1"
