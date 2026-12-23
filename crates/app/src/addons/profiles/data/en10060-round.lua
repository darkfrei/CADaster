--[[
  CADaster library profiles: round bars, hot rolled, EN 10060.
  Source: TU Dortmund, table of semi-finished products, lkp.mb.tu-dortmund.de (b-tabelle-halbzeuge.pdf) (preferred sizes).
  Format: LuaML (Lua syntax as data, nothing is run): https://github.com/darkfrei/LuaML

  One table per size, lengths in mm:
    size      the designation
    d      the numbers of the shape, see library.lua
    area      cm2, as printed in the source; it checks the row, nothing is built from it
    mass      kg/m, the same
    sources   2: two independent sources agree; 1: only one source was opened for this row
]]

sizes = {
  { size = "Round 10", d = 10, area = 0.785, sources = 1 },
  { size = "Round 12", d = 12, area = 1.13, sources = 1 },
  { size = "Round 13", d = 13, area = 1.33, sources = 1 },
  { size = "Round 14", d = 14, area = 1.54, sources = 1 },
  { size = "Round 15", d = 15, area = 1.77, sources = 1 },
  { size = "Round 16", d = 16, area = 2.01, sources = 1 },
  { size = "Round 18", d = 18, area = 2.54, sources = 1 },
  { size = "Round 19", d = 19, area = 2.84, sources = 1 },
  { size = "Round 20", d = 20, area = 3.14, sources = 1 },
  { size = "Round 22", d = 22, area = 3.8, sources = 1 },
  { size = "Round 24", d = 24, area = 4.52, sources = 1 },
  { size = "Round 25", d = 25, area = 4.91, sources = 1 },
  { size = "Round 26", d = 26, area = 5.31, sources = 1 },
  { size = "Round 27", d = 27, area = 5.73, sources = 1 },
  { size = "Round 28", d = 28, area = 6.16, sources = 1 },
  { size = "Round 30", d = 30, area = 7.07, sources = 1 },
  { size = "Round 32", d = 32, area = 8.04, sources = 1 },
  { size = "Round 35", d = 35, area = 9.62, sources = 1 },
  { size = "Round 36", d = 36, area = 10.2, sources = 1 },
  { size = "Round 38", d = 38, area = 11.3, sources = 1 },
  { size = "Round 40", d = 40, area = 12.6, sources = 1 },
  { size = "Round 42", d = 42, area = 13.9, sources = 1 },
  { size = "Round 45", d = 45, area = 15.9, sources = 1 },
  { size = "Round 48", d = 48, area = 18.1, sources = 1 },
  { size = "Round 50", d = 50, area = 19.6, sources = 1 },
  { size = "Round 52", d = 52, area = 21.2, sources = 1 },
  { size = "Round 55", d = 55, area = 23.8, sources = 1 },
  { size = "Round 60", d = 60, area = 28.3, sources = 1 },
  { size = "Round 63", d = 63, area = 31.2, sources = 1 },
  { size = "Round 65", d = 65, area = 33.2, sources = 1 },
  { size = "Round 70", d = 70, area = 38.5, sources = 1 },
  { size = "Round 75", d = 75, area = 44.2, sources = 1 },
  { size = "Round 80", d = 80, area = 50.3, sources = 1 },
  { size = "Round 85", d = 85, area = 56.7, sources = 1 },
  { size = "Round 90", d = 90, area = 63.6, sources = 1 },
  { size = "Round 95", d = 95, area = 70.9, sources = 1 },
  { size = "Round 100", d = 100, area = 78.5, sources = 1 },
  { size = "Round 105", d = 105, area = 86.6, sources = 1 },
  { size = "Round 110", d = 110, area = 95, sources = 1 },
  { size = "Round 115", d = 115, area = 104, sources = 1 },
  { size = "Round 120", d = 120, area = 113, sources = 1 },
  { size = "Round 125", d = 125, area = 123, sources = 1 },
  { size = "Round 130", d = 130, area = 133, sources = 1 },
  { size = "Round 135", d = 135, area = 143, sources = 1 },
  { size = "Round 140", d = 140, area = 154, sources = 1 },
  { size = "Round 145", d = 145, area = 165, sources = 1 },
  { size = "Round 150", d = 150, area = 177, sources = 1 },
  { size = "Round 155", d = 155, area = 189, sources = 1 },
  { size = "Round 160", d = 160, area = 201, sources = 1 },
  { size = "Round 165", d = 165, area = 214, sources = 1 },
  { size = "Round 170", d = 170, area = 227, sources = 1 },
  { size = "Round 175", d = 175, area = 241, sources = 1 },
  { size = "Round 180", d = 180, area = 254, sources = 1 },
  { size = "Round 190", d = 190, area = 284, sources = 1 },
  { size = "Round 200", d = 200, area = 314, sources = 1 },
  { size = "Round 220", d = 220, area = 380, sources = 1 },
  { size = "Round 250", d = 250, area = 491, sources = 1 },
}
