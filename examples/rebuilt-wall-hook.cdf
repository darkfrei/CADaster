# Rebuilt from the owner's STEP file "wall-hook v4.step" (not in this repository):
# a round wall plate, 50 mm across and 7.1 mm high, with a countersunk screw hole.
# One outline (radius, height), turned a full turn. Read from the file: the radii and
# heights of its 10 faces (2 flat, 3 cylinders, 5 cones).
# Checked in OpenCascade against the file: 10 faces both, same sizes, volume and area equal
# to 1e-13 (9883.713335 mm3, 5019.408956 mm2). The file stands on Z, this part on Y (up).
sketch xy
poly points 2.2 0 24 0 23 1 23 3 25 5 25 6.6 24.5 7.1 24 7.1 3.2 3 2.2 2
revolve
rename row "Part.1" to "Wall hook"
