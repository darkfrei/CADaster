# Nested pair 90 deg held by a bolt M8 through the flat legs
# the bolt stands along +Y at x 60, z 50, head under the outer sheet; its negative body cuts a D9 hole in both sheets
# the flat pattern made afterwards has NO hole (see REPORT)
# expected: each sheet loses pi*4.5^2*4 = 254.469 mm3; sheets: contact flat 20000 - 63.617 = 19936.383, round 2199.11; bolt head on the outer sheet, shank 0.5 mm clear
part name "Inner"
chain points 0 0 120 0 120 100
sheet.profile thickness 4 radius 10 k 0.4 length 100 flip
part name "Outer"
chain points 0 -4 124 -4 124 100
sheet.profile thickness 4 radius 14 k 0.4 length 100 flip
fasteners.bolt size M8 length 30
turn row "Bolt M8x30.1" axis x angle -90 center 0 0 0
place dx 60 dy -8 dz 50 row "Bolt M8x30.1"
sheet.flat row Inner
place dx 0 dy 150 dz 0 row "Inner flat.1"
