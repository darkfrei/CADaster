# CADaster project, format 2
# A block 2000 x 400 x 250 made into a sheet-metal box: the bottom (the cap on the sketch
# plane) is the plate, the top stays open, the four sides become walls bent up 90 degrees;
# the four corners are seams where the walls butt 0.2 mm apart. The block
# stays as it is; it is hidden here with a command of its own (nothing hides by itself).
rect from 0 0 to 2000 400
extrude height 250
sheet.box part "Part.1" base bottom open top thickness 4 radius 10 k 0.33
# the same block closed: the lid is a rim bent inward on the long wall side 0
sheet.box part "Part.1" base bottom thickness 4 radius 10 k 0.33
# an L-shaped block, turned and moved in space: the sheet stands where the block stands.
# Faces are named as the block was made, so the turn changes nothing in the command. A
# lid is made for rectangular outlines only: the top of the L stays open.
hide row "Part.1"
part name "L"
poly points 0 0 600 0 600 200 200 200 200 500 0 500
extrude height 300
turn row L axis x angle 30
turn row L axis z angle 20
place row L dx 3000 dy 100 dz 50
sheet.box part L base bottom open top thickness 4 radius 10 k 0.33
hide row L
