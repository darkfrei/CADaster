# Nest 90: 3 sheets of 4 mm lying on each other through the bend(s); inside radii [10, 14, 18]
# one bend of 90 deg
# expected volumes: 87539.8224, 90053.0965, 92566.3706
part name "Nest 90 1"
chain points 0 0 120 0 120 100
sheet.profile thickness 4 radius 10 k 0.4 length 100 flip
part name "Nest 90 2"
chain points 0 -4 124 -4 124 100
sheet.profile thickness 4 radius 14 k 0.4 length 100 flip
part name "Nest 90 3"
chain points 0 -8 128 -8 128 100
sheet.profile thickness 4 radius 18 k 0.4 length 100 flip
