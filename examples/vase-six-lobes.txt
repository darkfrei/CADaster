# A vase of six lobes with a belly and a neck, turned by 120 degrees over 180 mm; wall 1.2, floor 2, open above. The section is
# drawn in a sketch (smooth waves of tangent arcs); radius_at says how large it is at each height, in mm.
# Try afterwards (or right click on the vase: Change vase):
#   vase.change row "Lobed vase" wall 0                 (solid: what the vase mode of a slicer wants, 619560.427 mm3)
#   vase.change row "Lobed vase" twist 60               (half the twist)
#   vase.change row "Lobed vase" height 240             (higher, belly and neck go along)
#   view.lean on                                        (its walls coloured by their lean)
#
# Volume 53982.746 mm3 (the vase): the formula of docs/research-spiral-vase.md, A int k^2 dz less the hollow
up axis z
sketch xy
poly points 39.617017661 -10.604202591 arc 39.617017661 10.604202591 around 34 0 left arc 28.992017661 29.007242421 around 48.978713764 28.277873576 right arc 10.625 39.611445012 around 17 29.444863729 left arc -10.625 39.611445012 around 0 56.555747152 right arc -28.992017661 29.007242421 around -17 29.444863729 left arc -39.617017661 10.604202591 around -48.978713764 28.277873576 right arc -39.617017661 -10.604202591 around -34 0 left arc -28.992017661 -29.007242421 around -48.978713764 -28.277873576 right arc -10.625 -39.611445012 around -17 -29.444863729 left arc 10.625 -39.611445012 around 0 -56.555747152 right arc 28.992017661 -29.007242421 around 17 -29.444863729 left arc 39.617017661 -10.604202591 around 48.978713764 -28.277873576 right
vase.make section sketch radius_at 0 34 60 46 130 26 180 36 twist 120 wall 1.2 floor 2 name "Lobed vase"
hide row "Sketch.1"
