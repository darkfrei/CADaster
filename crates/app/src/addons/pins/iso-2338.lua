--[[
  CADaster library: the executions of parallel pins (ISO 2338) that can be had.
  Format: LuaML (Lua syntax as data, nothing is run): https://github.com/darkfrei/LuaML

  One table per execution. It holds for every size: no table of size against strength is kept.
    strength   unhardened (hardened pins follow another norm: ISO 8734) or the group of the stainless steel
    material   the group of material
    coating    plain: as made, oiled at most
    density    g/cm3, for the mass of the part
  A row the firm does not buy is switched off: off = true, as its first field (or in the settings
  window). In a command the first row that fits is taken: with strength 8.8 alone the first 8.8 below.
  The rows are the usual ones, entered from memory, NOT checked against the standard or a
  catalogue: take them as starting values.

  In the program:  pins.pin diameter 6 length 20 material steel
]]

iso2338 = {
  { strength = "unhardened", material = "steel", coating = "plain", density = 7.85 },
  { strength = "unhardened", material = "steel", coating = "zinc plated", density = 7.85 },
  { strength = "A1", material = "stainless", coating = "plain", density = 7.9 },
  { strength = "A4", material = "stainless", coating = "plain", density = 8.0 },
}
