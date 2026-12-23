# A plate 140 x 80 x 8 with a round boss D40 x 40 and an ornament that is changed by one number: 8 slanted grooves (an array
# in a line) and 18 round dimples that climb around the boss (an array on a helix). Each ornament is ONE body that takes
# material away (negative) and an array of it. Try afterwards:
#   array row Dimples step 20 rise 0.75 count 36      (a tighter helix)
#   array row Grooves count 5                         (fewer grooves)
#   turn row Groove axis z angle 20 center -88 0 8    (all grooves lean less)
#   array row Dimples skip 4 5 6                      (a gap)
#
# Volume 137796.315 mm3 (the plate): 140 80 8 + pi 20^2 40 - 8 (3 30 1.5) - 18 (one dimple D6, 2 mm deep in a round wall: 54.9537 mm3)
part name "Ornament plate"
rect from -100 -40 to 40 40
extrude height 8
sketch add on 1 face top
circle at 0 0 radius 20
extrude height 40 add
hide row "Sketch.1" "Sketch.2"
sketch xy
rect from -1.5 -15 to 1.5 15
extrude height 3
rename row "Part.1" to Groove
turn row "Groove" axis z angle -25 center 0 0 0
place row "Groove" dx -88 dy 0 dz 6.5
negative row "Groove" of "Ornament plate"
array row "Groove" line dx 8 dy 0 dz 0 count 8
rename row "Array.1" to Grooves
sketch xy
circle at 0 0 radius 3
extrude height 6
rename row "Part.2" to Dimple
turn row "Dimple" axis y angle 90 center 0 0 0
place row "Dimple" dx 18 dy 0 dz 14
negative row "Dimple" of "Ornament plate"
array row "Dimple" helix axis z at 0 0 0 count 18 step 40 rise 1.5
rename row "Array.2" to Dimples
hide row "Sketch.3" "Sketch.4" "Grooves" "Dimples"
