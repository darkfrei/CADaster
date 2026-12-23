# Two gears that run in each other: 20 and 35 teeth of the size (module) 2, so their axes stand 2 x (20 + 35) / 2 = 55 mm apart.
# The program turns the pair through one tooth pitch before it makes it, and says the smallest gap. backlash 0.1: the play.
# Try afterwards:
#   gears.change row "Gear.1" teeth off                 (the plain blank; teeth on brings the teeth back)
#   gears.change row "Gear.2" endchamfer 0              (no chamfer on the ends of the teeth)
up axis z
gears.pair teeth 20 35 module 2 width 10 bore 8 12 backlash 0.1 endchamfer 0.5 endangle 45
