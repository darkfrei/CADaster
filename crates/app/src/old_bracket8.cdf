# CADaster project, format 2
# written by CADaster 0.0.114
# fork main
# days since first start 0
# saved 2026-12-29
# precision of zero: 0.00001 mm (what lies nearer together is one place)
#   "Part.1" 0.00001 mm
#   "Hole D7.1" 0.00001 mm
#   "Hole D7.2" 0.00001 mm
up axis y
sketch xy origin_lines on
rect from 0 0 to 60 40
make height 6
activate row "Part.1"
activate row "Part.1"
sketch add on 1 face top origin_lines on
circle at 12 12 radius 3
circle at 48 12 radius 3
negative hole diameter 6 through at 12 12 6 normal 0 0 1 bottom flat of "Part.1" hide_tool
negative hole diameter 6 through at 48 12 6 normal 0 0 1 bottom flat of "Part.1" hide_tool
activate row "Part.1"
sketch add on 1 face top origin_lines on
rect from 0 34 to 60 40
extrude height 30 add
activate row "Part.1"
fillet radius 5 chain on edge 2
chamfer size 3 chain on edge 16 edge 11
activate row "Part.1"
sketch add origin 35 34 24.833333333333332 x_axis 1 0 0 y_axis 0 0 1 normal 0 -1 0 origin_lines on
rect from -11 -7.833 to 1 0.167
circle at -11 -3.833 radius 4
circle at 1 -3.833 radius 4
extrude height 6 cut regions at -5 -2.332 at -1 -3.832 at 3 -3.832 at -9 -3.832 at -13 -3.832
activate row "Part.1"
activate row "Part.1"
edit sketch 1
extrude height 8
activate row "Hole D6.1"
edit sketch 1
activate row "Part.1"
delete row "Hole D6.1"
delete row "Hole D6.2"
negative hole diameter 7 through at 12 12 8 normal 0 0 1 bottom flat of "Part.1" hide_tool
negative hole diameter 7 through at 48 12 8 normal 0 0 1 bottom flat of "Part.1" hide_tool
