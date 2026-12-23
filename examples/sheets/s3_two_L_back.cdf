# Two L brackets back to back
# the second is a copy turned half a turn around the vertical line through the corner; they touch with the flat of the 80 mm leg
# expected: contact (80 - 14) x 100 = 6600 mm2, common 0; the outside radii R14 leave the plane x = 0
part name "L left.1" exact_name
chain points 0 80 0 0 60 0
sheet.profile thickness 4 radius 10 k 0.4 length 100
copy row "L left.1"
rename row "L left.2" to "L right.1" exact_name
turn row "L right" axis y angle 180 center 0 0 50
