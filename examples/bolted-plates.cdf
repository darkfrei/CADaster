# two plates held by two M8 bolts; the holes in the plates come from the bolts:
# move a bolt (Move, or: place 5 0 0 "Left bolt") and its holes move along
rect from -40 -25 to 40 25
extrude height 8
rename row "Part.1" to "Lower plate"
part name "Upper plate"
rect from -40 -25 to 40 25
extrude height 6
place dx 0 dy 0 dz 8 row "Upper plate"
fasteners.bolt size M8 length 30 name Left bolt
place dx -25 dy 0 dz 0 row "Left bolt"
fasteners.washer size M8 name Left washer
place dx -25 dy 0 dz 14 row "Left washer"
fasteners.nut size M8 name Left nut
place dx -25 dy 0 dz 15.6 row "Left nut"
fasteners.bolt size M8 length 30 name Right bolt
place dx 25 dy 0 dz 0 row "Right bolt"
fasteners.washer size M8 name Right washer
place dx 25 dy 0 dz 14 row "Right washer"
fasteners.nut size M8 name Right nut
place dx 25 dy 0 dz 15.6 row "Right nut"
