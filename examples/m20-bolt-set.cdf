# a bolt M20 x 60 with two washers and a nut, with the 30 degree chamfers and thread tags
# sizes: head and nut 30 across flats, head 12.5 high, nut 18 high,
# washers 37 outside, 21 inside, 3 thick
# rows are named; a sketch on a face says which step of the active part made the face ("on 1
# face top"); what is pulled from it goes into that part
ngon at 0 0 sides 6 across 30 turn 30
extrude height 12.5
sketch add on 1 face top
circle at 0 0 radius 10
extrude height 60 add
# the cone cut (chamfer) of the head (its free face is the bottom one) and of the shank end
sketch cut on 1 face bottom
circle at 0 0 radius 14
conecut angle 30
sketch cut on 2 face top
circle at 0 0 radius 8.5
conecut angle 45
# the thread is a tag on the shank (step 2, its circle 0): M20 x 2.5, 46 long
edit sketch 2
fasteners.thread circle 0 diameter 20 pitch 2.5 length 46
rename row "Part.1" to "Bolt M20x60"
assembly name "M20 set"
move row "Bolt M20x60" to "M20 set"
part name "Washer 1"
sketch origin 0 0 12.5 x_axis 1 0 0 y_axis 0 1 0 normal 0 0 1
circle at 0 0 radius 18.5
circle at 0 0 radius 10.5
extrude height 3
part name "Washer 2"
sketch origin 0 0 15.5 x_axis 1 0 0 y_axis 0 1 0 normal 0 0 1
circle at 0 0 radius 18.5
circle at 0 0 radius 10.5
extrude height 3
part name "Nut M20"
sketch origin 0 0 18.5 x_axis 1 0 0 y_axis 0 1 0 normal 0 0 1
ngon at 0 0 sides 6 across 30 turn 30
circle at 0 0 radius 10
extrude height 18
sketch cut on 1 face top
circle at 0 0 radius 14
conecut angle 30
sketch cut on 1 face bottom
circle at 0 0 radius 14
conecut angle 30
edit sketch 1
fasteners.thread circle 0 diameter 20 pitch 2.5
