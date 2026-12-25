# Curves in sketches: spline, ellipse, parabola, conic. Every one of them is exact in the body and in the STEP file.
# A knob turned from a SPLINE, with dimples cut by a true PARABOLOID (one tool, 20 places, one step), and a plate whose outline
# runs from a line into a spline and an arc without a corner, with an elliptic boss and an elliptic pocket.
up axis z
# --- the tool: y = x^2 / 12, turned round its axis: a paraboloid (2 faces, volume pi 12 40 40 / 2 = 30159.289)
part name "Paraboloid.1" exact_name
sketch xz name "Tool profile"
poly points 0 0 parabola 21.908902300 40 apex 10.954451150 0 points 0 40
revolve
# --- the knob: a spline from the foot to the top, upright where it begins
part name "Knob"
sketch xz name "Knob profile"
poly points 0 0 30 0 spline 34 14 27 34 20 46 0 54 start_angle 90 end_angle 180
revolve
cut row "Knob" by "Paraboloid.1" at 28.000000 0.000000 20.000000 normal 0.912763940 0.000000000 0.408487441 at 24.248711 14.000000 20.000000 normal 0.790476760 0.456381970 0.408487441 at 14.000000 24.248711 20.000000 normal 0.456381970 0.790476760 0.408487441 at 0.000000 28.000000 20.000000 normal 0.000000000 0.912763940 0.408487441 at -14.000000 24.248711 20.000000 normal -0.456381970 0.790476760 0.408487441 at -24.248711 14.000000 20.000000 normal -0.790476760 0.456381970 0.408487441 at -28.000000 0.000000 20.000000 normal -0.912763940 0.000000000 0.408487441 at -24.248711 -14.000000 20.000000 normal -0.790476760 -0.456381970 0.408487441 at -14.000000 -24.248711 20.000000 normal -0.456381970 -0.790476760 0.408487441 at -0.000000 -28.000000 20.000000 normal -0.000000000 -0.912763940 0.408487441 at 14.000000 -24.248711 20.000000 normal 0.456381970 -0.790476760 0.408487441 at 24.248711 -14.000000 20.000000 normal 0.790476760 -0.456381970 0.408487441 at 15.705952 6.505618 42.000000 normal 0.629752099 0.260851860 0.731688869 at 6.505618 15.705952 42.000000 normal 0.260851860 0.629752099 0.731688869 at -6.505618 15.705952 42.000000 normal -0.260851860 0.629752099 0.731688869 at -15.705952 6.505618 42.000000 normal -0.629752099 0.260851860 0.731688869 at -15.705952 -6.505618 42.000000 normal -0.629752099 -0.260851860 0.731688869 at -6.505618 -15.705952 42.000000 normal -0.260851860 -0.629752099 0.731688869 at 6.505618 -15.705952 42.000000 normal 0.260851860 -0.629752099 0.731688869 at 15.705952 -6.505618 42.000000 normal 0.629752099 -0.260851860 0.731688869 apply
delete row "Paraboloid.1"
# --- the plate beside it
part name "Plate"
sketch xy name "Plate outline"
poly points 60 -20 100 -20 spline 124 -8 110 10 120 26 smooth start points 80 26 arc 60 6 around 80 6 left
extrude height 8
sketch add on 1 face top
ellipse at 82 4 radii 14 8 angle 25
extrude height 6 add
sketch cut on 2 face top
ellipse at 82 4 radii 9 4 angle 25
extrude height 5 cut
fillet radius 1.5 near 124 -8 8
