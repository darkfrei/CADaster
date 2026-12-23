# Nest U: 3 sheets of 4 mm lying on each other through the bend(s); inside radii [10, 14, 18]
# two bends of 90 deg (U channel in U channel)
# expected volumes: 111079.6447, 116106.1930, 121132.7412
part name "Nest U 1"
chain points 0 0 80 0 80 120 1.4210854715202e-14 120
sheet.profile thickness 4 radius 10 k 0.4 length 100 flip
part name "Nest U 2"
chain points 0 -4 84 -4 84 124 1.49213974509621e-14 124
sheet.profile thickness 4 radius 14 k 0.4 length 100 flip
part name "Nest U 3"
chain points 0 -8 88 -8 88 128 1.56319401867222e-14 128
sheet.profile thickness 4 radius 18 k 0.4 length 100 flip
