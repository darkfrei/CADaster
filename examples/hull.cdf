# LOFT: a body through sketches. A boat's hull through seven stations that stand across it, one behind the other. Each is a deck line and two
# topsides (splines); the first four have a flat of the keel between them, the last three come together in a corner: sections with
# different numbers of sides. The hull is six walls and two ends, not a stack of slabs.
# Then a well cut out of it (loft ... cut) and a deckhouse that goes from a rectangle to an ellipse (loft ... add).
up axis z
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
# --- the well in the fore deck: from the deck down, narrower at the bottom, round in front
sketch origin 0 0 14 x_axis 1 0 0 normal 0 0 1 name "Well above"
poly points 32 -7.5 44 -6 arc 44 6 around 44 0 left points 32 7.5
sketch origin 0 0 4 x_axis 1 0 0 normal 0 0 1 name "Well floor"
poly points 33 -5 43 -4 arc 43 4 around 43 0 left points 33 5
loft row "Hull" cut through "Well above" "Well floor" ruled
# --- the deckhouse
sketch origin 0 0 7 x_axis 1 0 0 normal 0 0 1 name "House foot"
rect from 6 -6 to 28 6
sketch origin 0 0 18 x_axis 1 0 0 normal 0 0 1 name "House middle"
poly points 9 -5 24 -5 arc 26 -3 around 24 -3 left points 26 3 arc 24 5 around 24 3 left points 9 5 arc 7 3 around 9 3 left points 7 -3 arc 9 -5 around 9 -3 left
sketch origin 0 0 26 x_axis 1 0 0 normal 0 0 1 name "House top"
ellipse at 16 0 radii 7 4
loft row "Hull" add through "House foot" "House middle" "House top" smooth
color hex #3060c0 row "Hull"
