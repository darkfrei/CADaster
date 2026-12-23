# Nest 60-120: 2 sheets of 4 mm lying on each other through the bend(s); inside radii [10, 14]
# two bends, 60 and 120 deg, same direction
# expected volumes: 112604.4361, 117630.9844
part name "Nest 60-120 1"
chain points 0 0 90 0 145 95.2627944162882 55 95.2627944162883
sheet.profile thickness 4 radius 10 k 0.4 length 100 flip
part name "Nest 60-120 2"
chain points 0 -4 92.3094010767585 -4 151.928203230275 99.2627944162882 55 99.2627944162883
sheet.profile thickness 4 radius 14 k 0.4 length 100 flip
