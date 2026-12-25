# A hull of eight slabs that stand on each other, each with walls of its own lean. Between two slabs a narrow ledge is left (0.3 and 0.05 mm
# wide): a strip round the hull. The last line deletes all seven ledges in one step: the walls above and below each of them grow on their own
# planes until they meet in a new edge. In the window: click the strip (Ctrl adds more, a frame takes many), then the key Delete or the
# Scissors of the right click. The volume by hand from the sections of the eight walls: 277783.171136 mm3 (34 faces).
rect from -60.0 -18.0 to 60.0 18.0
extrude height 5 angle -34
sketch add on 1 face top
rect from -63.072543 -21.072543 to 63.072543 21.072543
extrude height 5 add angle -28
sketch add on 2 face top
rect from -65.43109 -23.43109 to 65.43109 23.43109
extrude height 5 add angle -22
sketch add on 3 face top
rect from -67.151221 -25.151221 to 67.151221 25.151221
extrude height 5 add angle -17
sketch add on 4 face top
rect from -68.629874 -26.629874 to 68.629874 26.629874
extrude height 5 add angle -12
sketch add on 5 face top
rect from -69.642657 -27.642657 to 69.642657 27.642657
extrude height 5 add angle -8
sketch add on 6 face top
rect from -70.295361 -28.295361 to 70.295361 28.295361
extrude height 5 add angle -4
sketch add on 7 face top
rect from -70.594995 -28.594995 to 70.594995 28.594995
extrude height 5 add angle -1
delete face near 0 -21.2225 5 near 0 -23.5811 10 near 0 -25.3012 15 near 0 -26.6549 20 near 0 -27.6677 25 near 0 -28.3204 30 near 0 -28.62 35
rename row "Part.1" to "Hull"
delete row Sketch.1
delete row Sketch.2
delete row Sketch.3
delete row Sketch.4
delete row Sketch.5
delete row Sketch.6
delete row Sketch.7
delete row Sketch.8
