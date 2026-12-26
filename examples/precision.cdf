# The precision of zero: two places nearer together than it are one place. 0.00001 mm when nothing is said.
# Two boxes with a gap of 0.000005 mm between them become one box of 20 mm.
sketch xy
poly points 0 0 10 0 10 10 0 10
extrude height 10
sketch xy
poly points 10.000005 0 20.000005 0 20.000005 10 10.000005 10
extrude height 10
fuse row Part.1 with Part.2
# These two stand 0.00005 mm apart: at 0.00001 mm that is a gap. With a precision of 0.0001 mm of their own they are one.
precision new 0.0001
sketch xy
poly points 0 30 10 30 10 40 0 40
extrude height 10
sketch xy
poly points 10.00005 30 20.00005 30 20.00005 40 10.00005 40
extrude height 10
fuse row Part.3 with Part.4
hide row Part.2
hide row Part.4
