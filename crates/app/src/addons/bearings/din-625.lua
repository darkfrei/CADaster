--[[
  CADaster library: the executions of deep groove ball bearings (DIN 625-1) that can be had.
  Format: LuaML (Lua syntax as data, nothing is run): https://github.com/darkfrei/LuaML

  One table per execution. It holds for every size: no table of size against strength is kept.
    strength   left out
    material   the group of material
    coating    plain: as made, oiled at most
    density    g/cm3, for the mass of the part
  A row the firm does not buy is switched off: off = true, as its first field (or in the settings
  window). In a command the first row that fits is taken: with strength 8.8 alone the first 8.8 below.
  The rows are the usual ones, entered from memory, NOT checked against the standard or a
  catalogue: take them as starting values.

  In the program:  bearings.ball designation 6204 material stainless
]]

din625 = {
  { material = "chrome steel 100Cr6", coating = "plain", density = 7.81 },
  { material = "stainless X105CrMo17", coating = "plain", density = 7.7 },
}
