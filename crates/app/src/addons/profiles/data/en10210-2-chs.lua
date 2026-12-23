--[[
  CADaster library profiles: round hollow sections, hot finished, EN 10210-2.
  Source: Murray Steel Products, tables of section properties, murraysteelproducts.com.
  Format: LuaML (Lua syntax as data, nothing is run): https://github.com/darkfrei/LuaML

  One table per size, lengths in mm:
    size      the designation
    d, t      the numbers of the shape, see library.lua
    area      cm2, as printed in the source; it checks the row, nothing is built from it
    mass      kg/m, the same
    sources   2: two independent sources agree; 1: only one source was opened for this row
]]

sizes = {
  { size = "CHS 114.3x3.6", d = 114.3, t = 3.6, area = 12.5, mass = 9.83, sources = 1 },
  { size = "CHS 114.3x5", d = 114.3, t = 5, area = 17.2, mass = 13.5, sources = 1 },
  { size = "CHS 114.3x6.3", d = 114.3, t = 6.3, area = 21.4, mass = 16.8, sources = 1 },
  { size = "CHS 139.7x5", d = 139.7, t = 5, area = 21.2, mass = 16.6, sources = 1 },
  { size = "CHS 139.7x6.3", d = 139.7, t = 6.3, area = 26.4, mass = 20.7, sources = 1 },
  { size = "CHS 139.7x8", d = 139.7, t = 8, area = 33.1, mass = 26, sources = 1 },
  { size = "CHS 139.7x10", d = 139.7, t = 10, area = 40.7, mass = 32, sources = 1 },
  { size = "CHS 168.3x5", d = 168.3, t = 5, area = 25.7, mass = 20.1, sources = 1 },
  { size = "CHS 168.3x6.3", d = 168.3, t = 6.3, area = 32.1, mass = 25.2, sources = 1 },
  { size = "CHS 168.3x8", d = 168.3, t = 8, area = 40.3, mass = 31.6, sources = 1 },
  { size = "CHS 168.3x10", d = 168.3, t = 10, area = 49.7, mass = 39, sources = 1 },
  { size = "CHS 193.7x5", d = 193.7, t = 5, area = 29.6, mass = 23.3, sources = 1 },
  { size = "CHS 193.7x6.3", d = 193.7, t = 6.3, area = 37.1, mass = 29.1, sources = 1 },
  { size = "CHS 193.7x8", d = 193.7, t = 8, area = 46.7, mass = 36.6, sources = 1 },
  { size = "CHS 193.7x10", d = 193.7, t = 10, area = 57.7, mass = 45.3, sources = 1 },
  { size = "CHS 193.7x12.5", d = 193.7, t = 12.5, area = 71.2, mass = 55.9, sources = 1 },
  { size = "CHS 219.1x5", d = 219.1, t = 5, area = 33.6, mass = 26.4, sources = 1 },
  { size = "CHS 219.1x6.3", d = 219.1, t = 6.3, area = 42.1, mass = 33.1, sources = 1 },
  { size = "CHS 219.1x8", d = 219.1, t = 8, area = 53.1, mass = 41.6, sources = 1 },
  { size = "CHS 219.1x10", d = 219.1, t = 10, area = 65.7, mass = 51.6, sources = 1 },
  { size = "CHS 219.1x12.5", d = 219.1, t = 12.5, area = 81.1, mass = 63.7, sources = 1 },
  { size = "CHS 219.1x16", d = 219.1, t = 16, area = 102, mass = 80.1, sources = 1 },
  { size = "CHS 244.5x6.3", d = 244.5, t = 6.3, area = 47.1, mass = 37, sources = 1 },
  { size = "CHS 244.5x8", d = 244.5, t = 8, area = 59.4, mass = 46.7, sources = 1 },
  { size = "CHS 244.5x10", d = 244.5, t = 10, area = 73.7, mass = 57.8, sources = 1 },
  { size = "CHS 244.5x12.5", d = 244.5, t = 12.5, area = 91.1, mass = 71.5, sources = 1 },
  { size = "CHS 244.5x16", d = 244.5, t = 16, area = 115, mass = 90.2, sources = 1 },
  { size = "CHS 273x6.3", d = 273, t = 6.3, area = 52.8, mass = 41.4, sources = 1 },
  { size = "CHS 273x8", d = 273, t = 8, area = 66.6, mass = 52.3, sources = 1 },
  { size = "CHS 273x10", d = 273, t = 10, area = 82.6, mass = 64.9, sources = 1 },
  { size = "CHS 273x12.5", d = 273, t = 12.5, area = 102, mass = 80.3, sources = 1 },
  { size = "CHS 273x16", d = 273, t = 16, area = 129, mass = 101, sources = 1 },
  { size = "CHS 323.9x6.3", d = 323.9, t = 6.3, area = 62.9, mass = 49.3, sources = 1 },
  { size = "CHS 323.9x8", d = 323.9, t = 8, area = 79.4, mass = 62.3, sources = 1 },
  { size = "CHS 323.9x10", d = 323.9, t = 10, area = 98.6, mass = 77.4, sources = 1 },
  { size = "CHS 323.9x12.5", d = 323.9, t = 12.5, area = 122, mass = 96, sources = 1 },
  { size = "CHS 323.9x16", d = 323.9, t = 16, area = 155, mass = 121, sources = 1 },
  { size = "CHS 355.6x8", d = 355.6, t = 8, area = 87.4, mass = 68.6, sources = 1 },
  { size = "CHS 355.6x10", d = 355.6, t = 10, area = 109, mass = 85.2, sources = 1 },
  { size = "CHS 355.6x12.5", d = 355.6, t = 12.5, area = 135, mass = 106, sources = 1 },
  { size = "CHS 355.6x16", d = 355.6, t = 16, area = 171, mass = 134, sources = 1 },
  { size = "CHS 406.4x8", d = 406.4, t = 8, area = 100, mass = 78.6, sources = 1 },
  { size = "CHS 406.4x10", d = 406.4, t = 10, area = 125, mass = 97.8, sources = 1 },
  { size = "CHS 406.4x12.5", d = 406.4, t = 12.5, area = 155, mass = 121, sources = 1 },
  { size = "CHS 406.4x16", d = 406.4, t = 16, area = 196, mass = 154, sources = 1 },
  { size = "CHS 457x8", d = 457, t = 8, area = 113, mass = 88.6, sources = 1 },
  { size = "CHS 457x10", d = 457, t = 10, area = 140, mass = 110, sources = 1 },
  { size = "CHS 457x12.5", d = 457, t = 12.5, area = 175, mass = 137, sources = 1 },
  { size = "CHS 457x16", d = 457, t = 16, area = 222, mass = 174, sources = 1 },
  { size = "CHS 508x8", d = 508, t = 8, area = 126, mass = 98.6, sources = 1 },
  { size = "CHS 508x10", d = 508, t = 10, area = 156, mass = 123, sources = 1 },
  { size = "CHS 508x12.5", d = 508, t = 12.5, area = 195, mass = 153, sources = 1 },
  { size = "CHS 508x16", d = 508, t = 16, area = 247, mass = 194, sources = 1 },
}
