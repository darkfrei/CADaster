# a plate 2000 x 400, sheet 4 mm, inside radius 10, lying on the floor XZ (Y up);
# three sides bent up, each with its own angle; the walls stand 0.2 mm apart at the corners
# sides of the rectangle: 0 front (+Z), 1 right, 2 back (-Z), 3 left (x = 0)
up axis y
sketch xz
rect from 0 -200 to 2000 200
sheet.plate thickness 4 radius 10 k 0.33
rename row "Part.1" to "Trough"
sheet.flange side 3 angle 60 height 250 rim 50
sheet.flange side 0 angle 70 height 250 rim 50
sheet.flange side 2 angle 90 height 250
sheet.flat row "Trough"
