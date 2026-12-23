# two plates joined by marks: the mark of the lower plate lies 15 mm from its left
# edge, the mark of the cover 15 mm from its right edge. The cover is moved so that
# the marks lie on one axis, the countersunk screw sits on the mark of the cover.
# Move either plate (place 30 10 0 "Lower plate"): cover, screw and holes follow.
rect from 0 0 to 80 50
mark name A at 15 25
extrude height 8
rename row "Part.1" to "Lower plate"
part name "Cover"
rect from 0 0 to 60 50
mark name B at 45 25
extrude height 6
place dx 0 dy 0 dz 8 row "Cover"
join row "Cover" mark B to "Lower plate" to_mark A
fasteners.countersunk size M6 length 20 name Screw
turn row "Screw" axis x angle 180 center 0 0 0
place dx 15 dy 25 dz 14 row "Screw"
