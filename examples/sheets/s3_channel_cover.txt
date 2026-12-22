# U channel 80 x 60 (outside) closed by a flat cover
# channel: chain = outside face; cover: a flat sheet from a rectangle, turned up and put on the leg ends
# expected: contact 2 x 4 x 100 = 800 mm2 on the leg ends, common 0
part name "Channel"
chain points 0 60 0 0 80 0 80 60
sheet.profile thickness 4 radius 10 k 0.4 length 100
part name "Cover"
rect from 0 0 to 80 100
sheet.plate thickness 4 radius 10 k 0.4
turn row Cover axis x angle 90 center 0 0 0
place dx 0 dy 64 dz 0 row Cover
