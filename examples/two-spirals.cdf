# A vase of two spirals: one section of 5 lobes pulled up twice, turned to the left by 60 degrees and to the right by 60 / 1.618.. = 37.08 degrees (the
# golden ratio of the two angles), and both united into one solid: one row, one command. Some seconds.
# Volume 369405.655 mm3 (the two sections united at every height, integrated apart from the program: 369404.9).
# Try afterwards (or right click on the vase: Change vase, field Counter):
#   vase.change row "Spirals" counter ratio 1           (the mirrored pair: 371126.293 mm3)
#   vase.change row "Spirals" counter 20                (an angle of its own)
#   vase.change row "Spirals" wall 1.6 floor 2          (hollow and open above, for ordinary printing)
#   vase.change row "Spirals" counter off               (one spiral: 339656.752 mm3)
#   measure lean row "Spirals"
up axis z
vase.make section lobes 5 depth 6 height 100 radius_at 0 30 50 40 100 28 twist 60 counter ratio golden name "Spirals"
