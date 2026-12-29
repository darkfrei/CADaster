# CADaster project, format 2
# written by CADaster 0.0.111
# fork main
# days since first start unknown
# saved 2026-12-29
# precision of zero: 0.00001 mm (what lies nearer together is one place)
#   "Part.1" 0.00001 mm
#   "Part.2" 0.00001 mm
#   "Hole D9.6.1" 0.00001 mm
#   "Weld stud M8x12.5.1" 0.00001 mm
sketch xy
rect from 0 0 to 32 32
extrude height 19.2
sketch xz
circle at 16 0 radius 10
extrude height -16 cut anywhere row "Part.1"
sketch xy
circle at 8 26 radius 4.8
make height 3.6 shift 19.2
fuse row "Part.1" with "Part.2" apply at 0 0 0 body 1:0adbacf756f08ee8:AgAAAAAAAAAEAAAAAAAAAMYBAAAAAAAAAAAAAAIAAAAAAAAAmpmZmZmZKUAAAAAAAAA6QDMzMzMzMzNAmpmZmZmZKUAAAAAAAAA6QM3MzMzMzDZAAgAAAAAAAAABAAAAAAAAIEAAAAAAAAA6QDMzMzMzMzNAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAPA_MzMzMzMzE0AAAAAAAQAAAAAAACBAAAAAAAAAOkDNzMzMzMw2QAAAAAAAAAAAAAAAAAAAAAAAAAAAAADwPzMzMzMzMxNAAQAAAAMAAAAAAAAAHboAAAAAAAAAAAAAAAAAAAAAAM3MzMzMzDZAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAPA_AQEAAAAAAAAAAQAAAAAAAAAAAAAAAAAdugAAAAAAAAAAAAAAAAAAAAAAMzMzMzMzM0AAAAAAAAAAAAAAAAAAAAAAAAAAAAAA8L8BAQAAAAAAAAAAAAAAAQAAAAAAAAAAAB26AQAAAAAAACBAAAAAAAAAOkAzMzMzMzMzQAAAAAAAAAAAAAAAAAAAAAAAAAAAAADwPzMzMzMzMxNAAQEAAAAAAAAAAQAAAAEBAAAAAAAAAAEAAAAAAAAAAAAAAAAAAQAAAAAAAAAAAAAAAQAAAAA
chamfer size 0.5 chain on edge 0
negative hole diameter 9.6 depth 4 at 23 25 19.2 normal 0 0 1 bottom flat of "Part.1" hide_tool
place row "Hole D9.6.1" dx 0.5 dy 0 dz 0
fasteners.stud diameter 8 pitch 1.25 length 12.5 collar_diameter 10 collar_height 3.5 thread_from 9 from M8 name Weld stud M8x12.5
place row "Weld stud M8x12.5.1" dx 60 dy 0 dz 0
activate row "Part.1"
sketch xy
circle at 26 8 radius 3
make height 25
cut row "Part.1" by Part.3 hide_tool
delete row "Part.3"
