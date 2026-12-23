# Rebuilt from the owner's STEP file "display-button-only.step" (not in this repository):
# a round button of a display case, 6.5 mm across, with a pointed top (a flat
# cone) and a hollow of radius 0.5 where its stem meets the foot.
# One outline (radius, height) with an arc, turned a full turn. Read from the file: the radii and
# heights of its 6 faces (2 flat, 2 cylinders, 1 cone, 1 torus).
# Checked in OpenCascade against the file: 6 faces both, same sizes, volume and area equal
# to 5e-14 (130.889477 mm3, 150.132001 mm2). The file stands on Z, this part on Y (up).
sketch xy
poly points 0 3.7 3.25 3.7 3.25 5.9 3 5.9 arc 2.5 6.4 around 3 6.4 points 2.5 8.5 0 9.4099255856655
revolve
rename row "Part.1" to "Display button"
