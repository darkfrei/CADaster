--[[
  CADaster library: parallel pins.
  Format: LuaML (Lua syntax as data, nothing is run): https://github.com/darkfrei/LuaML

  One table per diameter, numbers in mm:
    diameter    the nominal diameter of the pin (tolerance m6 or h8: not modelled)
    chamfer     the length of the chamfer at both ends, along the axis (15 degrees to the
                axis), after ISO 2338
  The numbers are typical table values entered from memory, NOT checked against the standard:
  take them as starting values.

  In the program:  pins.pin diameter 6 length 20    pins.dowel diameter 6 length 20
]]

pins = {
  { diameter = 1, chamfer = 0.2 },
  { diameter = 1.5, chamfer = 0.3 },
  { diameter = 2, chamfer = 0.35 },
  { diameter = 2.5, chamfer = 0.4 },
  { diameter = 3, chamfer = 0.5 },
  { diameter = 4, chamfer = 0.63 },
  { diameter = 5, chamfer = 0.8 },
  { diameter = 6, chamfer = 1.2 },
  { diameter = 8, chamfer = 1.6 },
  { diameter = 10, chamfer = 2 },
  { diameter = 12, chamfer = 2.5 },
  { diameter = 16, chamfer = 3 },
  { diameter = 20, chamfer = 3.5 },
}
