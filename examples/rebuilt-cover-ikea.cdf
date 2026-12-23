# Rebuilt from the owner's STEP file "cover-ikea.step" (not in this repository):
# a round domed cover, 115 mm across and 36.6 mm high: a ball face of radius 200
# on top, a rounded rim of radius 2 and a hollow of radius 20 below it.
# One outline (radius, height) with arcs, turned a full turn. Read from the file: the radii and
# heights of its 7 faces (1 flat, 3 cones, 2 tori, 1 sphere).
# Checked in OpenCascade against the file: 7 faces both, same sizes, volume equal to 1.7e-9 and
# area to 1.4e-9 (311235.644864 mm3, 29149.682424 mm2). Closer is not possible: the ball of the
# file stands 2.2e-6 mm beside the axis and leaves a slit of up to 1.3e-6 mm to the rim, so the
# volume of the file itself is open by up to 3e-8. Here the ball stands on the axis and the
# faces meet. The file stands on Z, this part on Y (up).
sketch xy
poly points 0 0 52.5 0 53.5623782861552 0.998052578482886 54.3613431560626 13.7814904970021 arc 55.1223947257204 18.1339247738985 around 74.3223947257204 12.5339247738985 points 57.4430428731122 26.0904327078133 arc 56.0838816836629 28.5701878625082 around 55.5230428731122 26.6504327078133 arc 0 36.5946724829497 around 0 -163.40532975868
revolve
rename row "Part.1" to "Domed cover"
