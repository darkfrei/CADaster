# Nest 120: 3 sheets of 4 mm lying on each other through the bend(s); inside radii [10, 14, 18]
# one bend of 120 deg
# expected volumes: 84196.6900, 87547.7222, 90898.7544
part name "Nest 120 1"
chain points 0 0 120 0 70 86.6025403784439
sheet.profile thickness 4 radius 10 k 0.4 length 100 flip
part name "Nest 120 2"
chain points 0 -4 126.928203230276 -4 73.4641016151378 88.6025403784439
sheet.profile thickness 4 radius 14 k 0.4 length 100 flip
part name "Nest 120 3"
chain points 0 -8 133.856406460551 -8 76.9282032302755 90.6025403784439
sheet.profile thickness 4 radius 18 k 0.4 length 100 flip
