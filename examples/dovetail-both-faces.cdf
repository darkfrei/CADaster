# A joint of two printed parts that shows the same dovetail in front and behind. The parts do not slide straight back: Yellow
# leaves back AND up at once, 0.6 mm up for every mm back (31 degrees). It is locked in every other direction.
# Blue is a block and FOUR pulls. In each of them every side of the outline leans by its own angle: the ramp (reach_line: this
# side has gone 20 mm sideways at the full height, exactly to the opposite one, so the pull ends in a line and not in a flat top),
# two sides upright, and the wall of the tail 18.1 degrees outwards (lean_line).
# Yellow is the whole block less a third body, "Gap": the same shape as Blue with every ramp and wall 0.2 mm further out (measured
# square to the face; a side that leans by a moves 0.2 / cos a in the sketch). The floor has no gap: it is the seat.
#
# Volumes: Blue 14 x 40 x 40 + 2 x 1280 + 2 x 960 = 26880 mm3. Yellow 36824.957 mm3; cut by Blue itself (gap 0) it is 37120,
# and the two together the whole block, 64000. To print: Yellow turned over, thin layers on the ramps, no supports.
# To see them apart: place row Yellow dy 20 dz 12
part name Blue
rect from -20 -20 to 20 20
extrude height 14
sketch add on 1 face top
poly points 8 0 20 0 20 20 12 20
extrude height 12 add reach_line 0 20 lean_line 3 -18.100509558
sketch add on 1 face top
poly points -8 0 -20 0 -20 20 -12 20
extrude height 12 add reach_line 0 20 lean_line 3 -18.100509558
sketch add on 1 face top
poly points 12 -20 20 -20 20 0 16 0
extrude height 12 add reach_line 2 20 lean_line 3 -18.100509558
sketch add on 1 face top
poly points -12 -20 -20 -20 -20 0 -16 0
extrude height 12 add reach_line 2 20 lean_line 3 -18.100509558
# what is taken out of Yellow: larger by the gap, and past the block on all sides
activate root
part name Gap
sketch xy
rect from -25 -25 to 25 25
extrude height 14
sketch add on 1 face top
poly points 7.707674 -0.38873 21 -0.38873 21 21 11.98542 21
extrude height 13 add lean_line 0 59.036243468 3 -18.100509558
sketch add on 1 face top
poly points -7.707674 -0.38873 -21 -0.38873 -21 21 -11.98542 21
extrude height 13 add lean_line 0 59.036243468 3 -18.100509558
sketch add on 1 face top
poly points 11.58542 -21 21 -21 21 0.38873 15.863166 0.38873
extrude height 13 add lean_line 2 59.036243468 3 -18.100509558
sketch add on 1 face top
poly points -11.58542 -21 -21 -21 -21 0.38873 -15.863166 0.38873
extrude height 13 add lean_line 2 59.036243468 3 -18.100509558
activate root
part name Yellow
sketch xy
rect from -20 -20 to 20 20
extrude height 40
negative row Gap of Yellow
hide row Gap
