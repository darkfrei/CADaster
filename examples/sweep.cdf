# SWEEP: an outline carried along a path. Three uses on one small boat:
# - a lip round the whole hull along its deck edge: the path is the outline of the deck, a closed path that climbs to the bow and has four sharp
#   corners; `keep upright` keeps the bead upright and joins the corners
# - a frame round a window with round corners in the wall of the deckhouse: the path is the edge of the opening
# - a rail over the house: a bent pipe along a line drawn in a sketch, its corners made round
up axis z
# --- the hull of hull.cdf: a loft through seven stations
sketch origin 0 0 0 x_axis 0 1 0 y_axis 0 0 1 name "Station 1"
poly points 2 1 spline 3.94912 1.48576 6.164008 2.84761 7.90002 4.69096 9 7 start_angle 4.159642 end_angle 78.690068 points -9 7 spline -7.90002 4.69096 -6.164008 2.84761 -3.94912 1.48576 -2 1 start_angle -78.690068 end_angle -4.159642 points 2 1
sketch origin 12 0 0 x_axis 0 1 0 y_axis 0 0 1 name "Station 2"
poly points 2.25 0.4 spline 4.65248 1.055776 7.42203 2.894274 9.61358 5.382796 11 8.5 start_angle 4.592741 end_angle 79.736657 points -11 8.5 spline -9.61358 5.382796 -7.42203 2.894274 -4.65248 1.055776 -2.25 0.4 start_angle -79.736657 end_angle -4.592741 points 2.25 0.4
sketch origin 24 0 0 x_axis 0 1 0 y_axis 0 0 1 name "Station 3"
poly points 2 0 spline 4.620224 0.72864 7.724077 2.771415 10.223404 5.53644 11.8 9 start_angle 4.756335 end_angle 80.08405 points -11.8 9 spline -10.223404 5.53644 -7.724077 2.771415 -4.620224 0.72864 -2 0 start_angle -80.08405 end_angle -4.756335 points 2 0
sketch origin 36 0 0 x_axis 0 1 0 y_axis 0 0 1 name "Station 4"
poly points 1.5 0.1 spline 3.98048 0.852928 6.990968 2.963796 9.45158 5.820988 11 9.4 start_angle 5.269562 end_angle 81.037919 points -11 9.4 spline -9.45158 5.820988 -6.990968 2.963796 -3.98048 0.852928 -1.5 0.1 start_angle -81.037919 end_angle -5.269562 points 1.5 0.1
sketch origin 46 0 0 x_axis 0 1 0 y_axis 0 0 1 name "Station 5"
poly points 0 0.5 spline 2.109184 1.26912 4.903074 3.425383 7.302064 6.34402 8.8 10 start_angle 6.716705 end_angle 82.959126 points -8.8 10 spline -7.302064 6.34402 -4.903074 3.425383 -2.109184 1.26912 -0 0.5 start_angle -82.959126 end_angle -6.716705
sketch origin 54 0 0 x_axis 0 1 0 y_axis 0 0 1 name "Station 6"
poly points 0 1.6 spline 1.342208 2.344832 3.120138 4.433002 4.646768 7.259472 5.6 10.8 start_angle 10.160723 end_angle 85.360077 points -5.6 10.8 spline -4.646768 7.259472 -3.120138 4.433002 -1.342208 2.344832 -0 1.6 start_angle -85.360077 end_angle -10.160723
sketch origin 60 0 0 x_axis 0 1 0 y_axis 0 0 1 name "Station 7"
poly points 0 3.4 spline 0.527296 4.063872 1.225769 5.925067 1.825516 8.444312 2.2 11.6 start_angle 22.127228 end_angle 87.951268 points -2.2 11.6 spline -1.825516 8.444312 -1.225769 5.925067 -0.527296 4.063872 -0 3.4 start_angle -87.951268 end_angle -22.127228
part name "Hull"
loft through "Station 1" "Station 2" "Station 3" "Station 4" "Station 5" "Station 6" "Station 7" smooth
# --- the lip: 1 mm out of the hull, 0.8 into it; X of the sketch is the way out, Y up
sketch xy name "Lip"
poly points -0.8 -1 0.4 -1 arc 0.4 0.8 around 0.4 -0.1 left points -0.8 0.8
sweep row "Hull" add profile "Lip" along face near 30 0 9.2 of "Hull" seat zero keep upright
# --- the deckhouse, a window through it and the frame round the window on its side wall
sketch origin 0 0 6 x_axis 1 0 0 normal 0 0 1 name "House plan"
rect from 6 -6 to 28 6
part name "House"
activate row "House plan"
extrude height 16
sketch origin 0 -6 0 x_axis 1 0 0 normal 0 -1 0 name "Window"
poly points 13 13 21 13 arc 23 15 around 21 15 left points 23 17 arc 21 19 around 21 17 left points 13 19 arc 11 17 around 13 17 left points 11 15 arc 13 13 around 13 15 left
part name "Opening.1" exact_name
activate row "Window"
extrude height -12
cut row "House" by "Opening.1" apply
delete row "Opening.1"
sketch origin 17 -6 13 x_axis 0 0 1 normal 1 0 0 name "Frame"
rect from -0.8 -0.4 to 0.4 0.7
sweep row "House" add profile "Frame" along near 17 -6 13 of "House"
# --- the rail: a pipe 1.2 mm thick over the roof
sketch origin 0 0 0 x_axis 1 0 0 normal 0 -1 0 name "Rail line"
chain points 8 21 8 27 26 27 26 21
sketch xy name "Rail pipe"
circle radius 0.6
sweep row "House" add profile "Rail pipe" along "Rail line" seat zero round 2.5
color hex #3060c0 row "Hull"
color hex #e0e0e0 row "House"
