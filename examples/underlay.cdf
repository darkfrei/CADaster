# UNDERLAY: a part drawn over a mesh. examples/underlay-mesh.stl is a flange with a boss that is only triangles, as another program saves it.
# stl.open shows it as a reference: a row that is no part. Only its path is kept here; without the file the model comes out the same.
# mesh.section draws where the plane of the open sketch cuts the mesh: lines, arcs, circles. What was found stands in the line behind `as`.
# To look at then:  hide row "Flange.1"   and   show row "Flange.1"
#                   measure compare row "Flange.1" with "Old flange.1" within 0.02     (they differ at the edge that was rounded)
stl.open file "examples/underlay-mesh.stl" name "Old flange.1" exact_name
part name Boss.1 exact_name
sketch origin 0 0 14 x_axis 1 0 0 y_axis 0 1 0 normal 0 0 1 name Top.1 exact_name
mesh.section row "Old flange.1" fit arcs within 0.02 as circle 0 0 11 circle 0 0 6
extrude height -9
part name Flange.1 exact_name
sketch xy name Plate.1 exact_name
mesh.section row "Old flange.1" fit arcs within 0.02 as curves 1 24 -16 2 30 -10 0.414213585134 1 30 10 2 24 16 0.414213585134 1 -24 16 2 -30 10 0.414213585134 1 -30 -10 2 -24 -16 0.414213585134 1 24 -16 circle 22 9 2.25 circle -22 9 2.25 circle 22 -9 2.25 circle -22 -9 2.25 circle 0 0 6
extrude height 5
fuse row "Flange.1" with "Boss.1" apply at 0 0 0 body 1:7bd0b828a0411dce:AgAAAAAAAAAEAAAAAAAAAOkCAAAAAAAAAAAAAAQAAAAAAAAAAAAAAAAAJkAAAAAAAAAAAAAAAAAAACxAAAAAAAAAJkAAAAAAAAAAAAAAAAAAABRAAAAAAAAAGEAAAAAAAAAAAAAAAAAAACxAAAAAAAAAGEAAAAAAAAAAAAAAAAAAABRABAAAAAAAAAABAAAAAAAAAAAAAAAAAAAAAAAAAAAAACxAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAPC_AAAAAAAAJkAAAAAAAQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAUQAAAAAAAAAAAAAAAAAAAAAAAAAAAAADwvwAAAAAAACZAAQAAAAEAAAAAAAAAAAAAAAAAAAAAAAAAAAAALEAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA8L8AAAAAAAAYQAIAAAABAAAAAAAAAAAAAAAAAAAAAAAAAAAAABRAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAPC_AAAAAAAAGEADAAAABAAAAAAAAAAdugAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAFEAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA8L8BAQAAAAAAAAABAAAAAAEAAAAAAAAAAQAAAAAAAAADAAAAAQAdugAAAAAAAAAAAAAAAAAAAAAAAAAAAAAALEAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA8D8BAQAAAAAAAAAAAAAAAQEAAAAAAAAAAQAAAAAAAAACAAAAAAAdugEAAAAAAAAAAAAAAAAAAAAAAAAAAAAALEAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA8L8AAAAAAAAmQAEBAAAAAAAAAAEAAAABAQAAAAAAAAABAAAAAAAAAAAAAAAAAB26AQAAAAAAAAAAAAAAAAAAAAAAAAAAAAAsQAAAAAAAAAAAAAAAAAAAAAAAAAAAAADwvwAAAAAAABhAAAEAAAAAAAAAAwAAAAABAAAAAAAAAAEAAAAAAAAAAgAAAAEAAQAAAAAAAAAAAAAAAQAAAAA
delete row "Boss.1"
fillet radius 1 chain on near 11 0 14
