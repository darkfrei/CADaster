# Rebuilt from the owner's STEP file "button-095.step" (not in this repository):
# a round push button, 9.5 mm across the foot and 5.2 mm high, its upper edge
# rounded with radius 2.
# One outline (radius, height) with an arc, turned a full turn. Read from the file: the radii and
# heights of its 6 faces (2 flat, 1 cylinder, 2 cones, 1 torus).
# Checked in OpenCascade against the file: 6 faces both, same sizes, volume and area equal
# to 5e-16 (255.776503 mm3, 244.315375 mm2). The file stands on Z, this part on Y (up).
sketch xy
poly points 0 4.8 4.75 4.8 4 5.55 4 9 3.5857864376269 9.4142135623731 arc 2.17157287525381 10 around 2.17157287525381 8 points 0 10
revolve
rename row "Part.1" to "Button 95"
