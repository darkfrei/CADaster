# CADaster project, format 2
# A plate 800 x 400 lying on the floor (Y up). The front wall has a rim of 650 on a wall
# of 800: 50 mm free on the left, 100 mm free on the right. The back wall is shorter than
# its side: 100 mm from the left corner, 200 mm from the right one.
up axis y
sketch xz
rect from 0 -200 to 800 200
sheet.plate thickness 4 radius 10 k 0.33
sheet.flange side 0 angle 90 height 250 rim 50 inset 50 100
sheet.flange side 2 angle 90 height 150 ends 100 200 rim 30
sheet.flange side 3 angle 60 height 250 rim 50
