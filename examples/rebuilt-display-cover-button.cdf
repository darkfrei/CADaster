# Rebuilt from the owner's STEP file "display-cover-button.step" (not in this repository):
# the same round button of a display case with a lower foot (1.5 mm): 6.5 mm
# across, a pointed top (a flat cone), a hollow of radius 0.5 where the stem meets the foot.
# One outline (radius, height) with an arc, turned a full turn. Read from the file: the radii and
# heights of its 6 faces (2 flat, 2 cylinders, 1 cone, 1 torus).
# Checked in OpenCascade against the file: 6 faces both, same sizes, volume and area equal
# to 5e-14 (101.770840 mm3, 131.125365 mm2). The file stands on Z, this part on Y (up).
sketch xy
poly points 0 4.7 3.25 4.7 3.25 6.2 3 6.2 arc 2.5 6.7 around 3 6.7 points 2.5 8.5 0 9.4099255856655
revolve
rename row "Part.1" to "Cover button"
