# A star of 12 points that turns by 60 degrees and comes back: no sketch, only numbers. radius 45 and inner 38 say the shape
# of the star, radius_at says how large it is at each height. Solid, as the vase mode of a slicer wants it.
# Try afterwards:
#   vase.change row "Star vase" twist_at 0 0 60 60 120 0 180 60       (to and fro)
#   vase.change row "Star vase" section star 8 inner 30               (8 deeper points)
#   vase.change row "Star vase" between straight                      (straight pieces with a ring at each height)
#   vase.change row "Star vase" wall 1.2 floor 2                      (hollow and open above: 63486.928 mm3)
#
# Volume 767006.648 mm3 (the vase)
up axis z
vase.make section star 12 radius 45 inner 38 radius_at 0 33 70 45 180 30 twist_at 0 0 90 60 180 0 name "Star vase"
