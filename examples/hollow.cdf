# HOLLOW: a box and its lid.
# - the box: a block with round upright edges, made hollow (shell), its top left open; the rounds go along on the inside
# - the lid: its four top edges are rounded together, the corners are mitred
# - the mark on the lid: lines, and their outline as strokes 2.4 wide with round ends (offset .. side around), pulled 1.5
part name Box.1 exact_name
rect from 0 0 to 60 34
extrude height 22
fillet radius 5 chain on near 0 0 5 near 60 0 5 near 0 34 5 near 60 34 5
shell row "Box.1" thickness 2 open near 30 17 22 side in
part name Lid.1 exact_name
sketch origin 0 0 30 x_axis 1 0 0 y_axis 0 1 0 normal 0 0 1 name "Lid outline.1" exact_name
rect from 0 0 to 60 34
extrude height 5
fillet radius 2.5 chain on near 30 0 35 near 60 17 35 near 30 34 35 near 0 17 35
sketch add origin 0 0 35 x_axis 1 0 0 y_axis 0 1 0 normal 0 0 1 name Mark.1 exact_name
chain points 16 9 16 25
chain points 16 25 24 9 32 25
line from 32 25 to 32 9
offset distance 1.2 side around corners round source aux line 0 line 1 line 2 line 3 as curves 1 14.8 25 1 14.8 9 2 17.2 9 1.000000000000 1 17.2 19.916718 1 22.926687 8.463344 2 25.073313 8.463344 0.618033988750 1 30.8 19.916718 1 30.8 9 2 33.2 9 1.000000000000 1 33.2 25 2 30.926687 25.536656 0.791418319246 1 24 11.683282 1 17.073313 25.536656 2 14.8 25 0.791418319246
extrude height 1.5
