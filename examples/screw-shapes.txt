# three screw shapes: a twisted hexagon with a hole (the blank of a helical gear),
# the ridge of an M20 x 2.5 thread, and a spring of square wire
part name "Twisted hexagon"
ngon at 0 0 sides 6 across 30 turn 0
circle at 0 0 radius 5
extrude height 23 twist 35
part name "Thread ridge"
poly points 8.647 0 10 1.09375 8.647 2.1875
helix pitch 2.5 turns 7.3
place dx 50 dy 0 dz 0 row "Thread ridge"
part name "Spring"
poly points 9 0 11 0 11 2 9 2
helix pitch 6 turns 4.25
place dx -50 dy 0 dz 0 row "Spring"
