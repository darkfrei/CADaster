# A ring with 60 teeth inside and a wheel with 18 teeth that runs in it. The teeth of the ring are a little lower than usual (0.9 modules
# above the pitch circle instead of 1): full ones would come too near to the feet of the wheel. A blind hole
# in the rim, made later, stays when the numbers of the ring change.
# Try afterwards:
#   gears.change row "Gear.2" rim 12                    (more material behind the teeth of the ring)
up axis z
gears.pair teeth 18 60 module 2 width 12 inner helix 15 bore 8 rim 10 backlash 0.1 addendum 1 0.9 endchamfer 0.4 endangle 45
sketch cut on 1 face top
circle at 69.5 0 radius 2
extrude height 6
