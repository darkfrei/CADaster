# ONE model, three PARTS: a cover in aluminium, steel and stainless, side by side
# the cover is a sheet of 2 mm, 400 x 300, four flanges of 10 mm, bend radius 10 in all three; two ribs of the
# same sheet are fused in (the weld itself is not modelled: it is the matter of the contractor)
# the parts list: parts     (three lines, three masses, one model; the ribs are inside the cover)
# change the cover (edit sketch 1, a flange, the ribs) and all three change; each keeps its own material
up axis z
part name "Cover.1" exact_name
rect from 0 0 to 400 300
sheet.plate thickness 2 radius 10 k 0.4
sheet.flange sides 0,1,2,3 angle 90 length 10
sketch yz
rect from 20 2 to 280 12
sheet.plate thickness 2 radius 10 k 0.4
rename row "Part.1" to "Rib.1" exact_name
place row Rib.1 dx 132
copy row Rib.1
place row Rib.2 dx 134
fuse row Cover.1 with Rib.1
fuse row Cover.1 with Rib.2
hide row "Rib.1" "Rib.2"
hide row "Sketch.1" "Sketch.2"
instance row Cover.1
place row Cover.1.1 dx 450
instance row Cover.1
place row Cover.1.2 dx 900
part set row Cover.1 material "Aluminium EN AW-5754"
part set row Cover.1.1 material "Steel S235"
part set row Cover.1.2 material "Stainless 1.4301 (304)"
