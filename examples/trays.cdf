# boxes folded from ONE sheet of 4 mm with inside bend radius 10: the floor rectangle
# 200 x 120 (the sharp corner lines of its lower face), the four walls bent up by
# 90, 80, 70 and 60 degrees, 50 mm long; the last one has its rim bent outward again.
# Neighbouring walls meet at the corners, also on the rounded bend.
sheet.tray width 200 depth 120 thickness 4 radius 10 k 0.4 bend 90 50
rename row "Part.1" to "Tray 90"
part name "Tray 80"
sheet.tray width 200 depth 120 thickness 4 radius 10 k 0.4 bend 80 50
place dx 260 dy 0 dz 0 row "Tray 80"
part name "Tray 70"
sheet.tray width 200 depth 120 thickness 4 radius 10 k 0.4 bend 70 50
place dx 0 dy 200 dz 0 row "Tray 70"
part name "Tray 60"
sheet.tray width 200 depth 120 thickness 4 radius 10 k 0.4 bend 60 50
place dx 280 dy 200 dz 0 row "Tray 60"
part name "Tray 80 with rim"
sheet.tray width 200 depth 120 thickness 4 radius 10 k 0.4 bend 80 50 bend 80 20
place dx 0 dy 420 dz 0 row "Tray 80 with rim"
