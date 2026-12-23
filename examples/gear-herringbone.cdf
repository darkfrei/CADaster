# A herringbone gear: two halves with opposite slant, so it does not push along its axis. A hub and a pocket were made later: they
# stay when the teeth change.
# Try afterwards:
#   gears.change row "Arrow gear.1" teeth 36              (more teeth, hub and pocket stay)
#   gears.change row "Arrow gear.1" herringbone off       (one slant: a helical gear)
#   gears.change row "Arrow gear.1" teeth off             (the blank with hub and pocket)
up axis z
gears.make teeth 30 module 2 width 16 helix 30 herringbone bore 10 backlash 0.1 endchamfer 0.5 endangle 45 name "Arrow gear"
sketch add on 1 face top
circle at 0 0 radius 10
circle at 0 0 radius 5
extrude height 6 regions 1
sketch cut on 1 face top
circle at 20 0 radius 4
extrude height 5
