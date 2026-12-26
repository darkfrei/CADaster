# A vase twisted to the left, made one with the SAME vase twisted to the right: exactly the same size. Its walls cross in the mirror
# planes of the lobes and, 60 mm up, where the two turns are one lobe apart, all the way round.
# One closed body of 371126.293 mm3 (one vase alone has 339656.752); some seconds.
# Try afterwards:
#   undo, then: common row Left with Right        (what both have: 308187.211 mm3)
#   in both lines of vase.make: twist 30 and -30, lobes 8, or: wall 2 floor 2 (hollow: 79425.958 mm3)
up axis z
vase.make section lobes 5 depth 6 height 100 radius_at 0 30 50 40 100 28 twist 60 name Left
vase.make section lobes 5 depth 6 height 100 radius_at 0 30 50 40 100 28 twist -60 name Right
fuse row Left with Right
