# A bearing block on a piece of channel: a ball bearing 6204, its shaft and cover, bolts, washers and
# nuts from the libraries, and fillets and chamfers on every kind of edge that such a part has.
# Z points up. The axis of the bearing runs along Y, 46 mm over the channel; the open side of the bore looks to -Y.
#
# Volumes (mm3):
#   Block 308453.109 mm3, Shaft 31355.189, Cover 14752.722, Frame 402081.792 (with its 4 holes), Bearing 13940.750,
#   one bolt 2265.133, one washer 233.031, one nut 735.204, one cover screw 89.309; all 23 parts together 784627.778.
#   In STEP: 34 solids (the bearing alone is 12: rings, shields and balls).
#
# What the program refused while this was built (0.0.62; chamfers since 0.0.65), and what stands here instead:
# - a bore across the first pull (base plate drawn on XY, the bore cut into the side of the upright): "for now
#   material can be added or cut only on faces parallel to the first sketch of the part". So base and upright are one
#   outline on the plane of the bore, and the base is as deep as the upright (50 mm).
# - a base plate deeper than the upright (rect from -75 0 to 75 12 pulled on the front face): "refused: the outline
#   touches an edge of the face". The same reason.
# - the way through for the shaft as a step (circle radius 19 on the floor of the bore, extrude height 38 cut):
#   "refused: the cut is as deep as the material there or deeper". So a part of its own cuts it (Shaft hole, hidden).
#   Edges that another part makes take no fillet and no chamfer (they are not in the list `edges`): the rims of this
#   hole and of the bolt holes stay sharp. (For holes of bolts the switch   detail chamfer 0.5   breaks them all.)
up axis z

# ---- the bolts first: they cut their holes into whatever stands there later. (Opening the file is
# several times faster so than with the bolts at the end: every change of a bolt drills the block anew)
fasteners.bolt size M8 length 30 name "Bolt 1"
turn row "Bolt 1" axis x angle 180
place row "Bolt 1" dx -57 dy -14 dz 13.6
fasteners.washer size M8 name "Washer 1"
place row "Washer 1" dx -57 dy -14 dz 12
fasteners.washer size M8 name "Lower washer 1"
place row "Lower washer 1" dx -57 dy -14 dz -7.6
fasteners.nut size M8 name "Nut 1"
place row "Nut 1" dx -57 dy -14 dz -14.4
fasteners.bolt size M8 length 30 name "Bolt 2"
turn row "Bolt 2" axis x angle 180
place row "Bolt 2" dx -57 dy 14 dz 13.6
fasteners.washer size M8 name "Washer 2"
place row "Washer 2" dx -57 dy 14 dz 12
fasteners.washer size M8 name "Lower washer 2"
place row "Lower washer 2" dx -57 dy 14 dz -7.6
fasteners.nut size M8 name "Nut 2"
place row "Nut 2" dx -57 dy 14 dz -14.4
fasteners.bolt size M8 length 30 name "Bolt 3"
turn row "Bolt 3" axis x angle 180
place row "Bolt 3" dx 57 dy -14 dz 13.6
fasteners.washer size M8 name "Washer 3"
place row "Washer 3" dx 57 dy -14 dz 12
fasteners.washer size M8 name "Lower washer 3"
place row "Lower washer 3" dx 57 dy -14 dz -7.6
fasteners.nut size M8 name "Nut 3"
place row "Nut 3" dx 57 dy -14 dz -14.4
fasteners.bolt size M8 length 30 name "Bolt 4"
turn row "Bolt 4" axis x angle 180
place row "Bolt 4" dx 57 dy 14 dz 13.6
fasteners.washer size M8 name "Washer 4"
place row "Washer 4" dx 57 dy 14 dz 12
fasteners.washer size M8 name "Lower washer 4"
place row "Lower washer 4" dx 57 dy 14 dz -7.6
fasteners.nut size M8 name "Nut 4"
place row "Nut 4" dx 57 dy 14 dz -14.4
# two countersunk screws hold the cover: their negative bodies make the countersinks in it
fasteners.countersunk size M3 length 10 name "Cover screw 1"
turn row "Cover screw 1" axis x angle -90
place row "Cover screw 1" dx -28.5 dy -34 dz 46
fasteners.countersunk size M3 length 10 name "Cover screw 2"
turn row "Cover screw 2" axis x angle -90
place row "Cover screw 2" dx 28.5 dy -34 dz 46

# ---- the frame: 300 mm of channel, its web on top, the flanges down
profiles.bar size "UPN 100" length 300 origin box_corner name "Frame"
turn row "Frame" axis y angle 90
place row "Frame" dx -150 dy -50

# ---- the block: base plate and upright are one outline, pulled along the axis of the bore
part name "Block"
sketch origin 0 25 0 x_axis 1 0 0 y_axis 0 0 1 normal 0 -1 0
poly points -75 0 75 0 75 12 38 12 38 86 -38 86 -38 12 -75 12
extrude height 50
# step 2: a round boss, step 3: the bore for the bearing (its floor is the shoulder)
sketch add on 1 face top
circle at 0 46 radius 34
extrude height 4 add
sketch cut on 2 face top
circle at 0 46 radius 23.5
extrude height 16 cut
# step 4: the upper corners of the upright; step 5: the inner corners between base and upright
fillet radius 12 between 1 side 3 1 side 4 between 1 side 4 1 side 5
fillet radius 6 between 1 side 2 1 side 3 between 1 side 5 1 side 6
# steps 6 and 7: the outer edges of the upright, in front and behind. One edge is named; it runs on over the round
# corners, so the whole rim comes along: from one end of the base over the top to the other
fillet radius 2 between 1 top 1 side 3
fillet radius 2 between 1 bottom 1 side 3
# step 8: the foot of the boss (an inner edge); step 9: the rim of the bore, a chamfer that leads the bearing in: 1 mm
# on the face, 2 mm down the bore; step 10: the lower corners of the base
fillet radius 1.5 between 1 top 2 circle 0
chamfer size 1 size2 2 between 2 top 3 circle 0
fillet radius 4 between 1 side 0 1 side 1 between 1 side 7 1 side 0
# step 11: the inner corner at the floor of the bore, smaller than the corner of the bearing (1 mm)
fillet radius 0.6 between 3 floor 3 circle 0
# step 12: both ends of the base, all the way round: straight pieces and the arcs the other fillets left there
fillet radius 1 between 1 side 1 1 side 2 between 1 side 6 1 side 7
# the way through for the shaft, smaller than the bore: what is left is the shoulder
part name "Shaft hole"
sketch xz
circle at 0 46 radius 19
extrude height 80
place row "Shaft hole" dy 40
cut row "Block" by "Shaft hole"
hide row "Shaft hole"

# ---- the bearing stands with its outer ring on the shoulder
bearings.ball designation 6204 suffix 2Z detail full name "Bearing"
turn row "Bearing" axis x angle 90
place row "Bearing" dy -13 dz 46

# ---- the shaft, 20 mm, both ends with a chamfer of 1 mm: one step for the two edges
part name "Shaft"
sketch xz
circle at 0 0 radius 10
extrude height 100
chamfer size 1 between 1 top 1 circle 0 between 1 bottom 1 circle 0
place row "Shaft" dy 50 dz 46

# ---- the cover in front of the bearing
part name "Cover"
sketch xz
circle at 0 46 radius 34
circle at 0 46 radius 14
extrude height 5
# the outer rim rounded, the hole for the shaft chamfered on both sides
fillet radius 1.5 between 1 top 1 circle 0
chamfer size 1 between 1 top 1 circle 1 between 1 bottom 1 circle 1
place row "Cover" dy -29

# the sketches have done their work
hide row "Sketch.1" row "Sketch.2" row "Sketch.3" row "Sketch.4" row "Sketch.5" row "Sketch.6"
