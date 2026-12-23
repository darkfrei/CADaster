# two plates from ONE sketch: two outlines that cross, each taken whole as it was drawn.
# The overlap (20 x 20 mm) belongs to both plates; the circle is a hole only in the first.
rect from 0 0 to 40 30
rect from 20 10 to 70 50
circle at 10 15 radius 4
make height 10 outline 1 outline 2
# the second plate is lifted by the thickness of the first one and lies on it
place dx 0 dy 0 dz 10 row "Part.2"
