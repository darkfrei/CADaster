# A vase with holes through its wall: one hole as a negative body, repeated 8 times around the axis. The wall is free-form, so
# every cut is made by the general boolean of the kernel (some seconds).
# Try afterwards:
#   array row Holes count 12                      (more holes)
#   place row "Hole D6" dz 10                     (all of them higher)
#   place row "Vase with holes" dx 100            (the holes go along)
up axis z
vase.make section circle radius_at 0 26 45 34 90 20 120 28 wall 2 floor 2 name "Vase with holes"
negative hole diameter 6 depth 14 at 42 0 45 normal 1 0 0 of "Vase with holes"
array row "Hole D6" around axis z at 0 0 0 count 8
rename row "Array.1" to Holes
activate row "Vase with holes"
