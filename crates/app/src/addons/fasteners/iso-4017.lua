--[[
  CADaster library: the executions of hexagon bolts (ISO 4017) that can be had.
  Format: LuaML (Lua syntax as data, nothing is run): https://github.com/darkfrei/LuaML

  One table per execution. It holds for every size: no table of size against strength is kept.
    strength   the strength class, as it is marked on the part
    material   the group of material
    coating    plain: as made, oiled at most
    density    g/cm3, for the mass of the part
  A row the firm does not buy is switched off: off = true, as its first field (or in the settings
  window). In a command the first row that fits is taken: with strength 8.8 alone the first 8.8 below.
  The rows are the usual ones, entered from memory, NOT checked against the standard or a
  catalogue: take them as starting values.

  In the program:  fasteners.bolt size M8 length 30 strength 8.8 coating zinc
]]

iso4017 = {
  { strength = "8.8", material = "steel", coating = "zinc plated", density = 7.85 },
  { strength = "8.8", material = "steel", coating = "plain", density = 7.85 },
  { strength = "8.8", material = "steel", coating = "hot-dip galvanized", density = 7.85 },
  { strength = "10.9", material = "steel", coating = "zinc flake", density = 7.85 },
  { strength = "10.9", material = "steel", coating = "plain", density = 7.85 },
  { strength = "12.9", material = "steel", coating = "plain", density = 7.85 },
  { strength = "A2-70", material = "stainless", coating = "plain", density = 7.9 },
  { strength = "A4-70", material = "stainless", coating = "plain", density = 8.0 },
  { strength = "A4-80", material = "stainless", coating = "plain", density = 8.0 },
}
