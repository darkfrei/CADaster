--[[
  CADaster library profiles: square bars, hot rolled, EN 10059.
  Sources: TU Dortmund, table of semi-finished products, lkp.mb.tu-dortmund.de (b-tabelle-halbzeuge.pdf);
  the older ArcelorMittal catalogue at home.agh.edu.pl/~blajer (tablice.pdf) (masses).
  Square 26: the first source prints the area 5.31 (that of round 26), a misprint: 6.76 is 2.6 x 2.6.
  Format: LuaML (Lua syntax as data, nothing is run): https://github.com/darkfrei/LuaML

  One table per size, lengths in mm:
    size      the designation
    a      the numbers of the shape, see library.lua
    area      cm2, as printed in the source; it checks the row, nothing is built from it
    mass      kg/m, the same
    sources   2: two independent sources agree; 1: only one source was opened for this row
]]

sizes = {
  { size = "Square 8", a = 8, area = 0.64, sources = 1 },
  { size = "Square 10", a = 10, area = 1, sources = 1 },
  { size = "Square 12", a = 12, area = 1.44, sources = 1 },
  { size = "Square 13", a = 13, area = 1.69, sources = 1 },
  { size = "Square 14", a = 14, area = 1.96, sources = 1 },
  { size = "Square 15", a = 15, area = 2.25, sources = 1 },
  { size = "Square 16", a = 16, area = 2.56, sources = 1 },
  { size = "Square 18", a = 18, area = 3.24, sources = 1 },
  { size = "Square 20", a = 20, area = 4, sources = 1 },
  { size = "Square 22", a = 22, area = 4.84, sources = 1 },
  { size = "Square 24", a = 24, area = 5.76, sources = 1 },
  { size = "Square 25", a = 25, area = 6.25, sources = 1 },
  { size = "Square 26", a = 26, area = 6.76, sources = 1 },
  { size = "Square 28", a = 28, area = 7.84, sources = 1 },
  { size = "Square 30", a = 30, area = 9, mass = 7.07, sources = 2 },
  { size = "Square 32", a = 32, area = 10.2, sources = 1 },
  { size = "Square 35", a = 35, area = 12.3, mass = 9.62, sources = 2 },
  { size = "Square 40", a = 40, area = 16, sources = 1 },
  { size = "Square 45", a = 45, area = 20.3, mass = 15.9, sources = 2 },
  { size = "Square 50", a = 50, area = 25, mass = 19.6, sources = 2 },
  { size = "Square 55", a = 55, area = 30.3, mass = 23.7, sources = 2 },
  { size = "Square 60", a = 60, area = 36, mass = 28.3, sources = 2 },
  { size = "Square 65", a = 65, area = 42.3, sources = 1 },
  { size = "Square 70", a = 70, area = 49, sources = 1 },
  { size = "Square 75", a = 75, area = 56.3, sources = 1 },
  { size = "Square 80", a = 80, area = 64, mass = 50.2, sources = 2 },
  { size = "Square 90", a = 90, area = 81, mass = 63.6, sources = 2 },
  { size = "Square 100", a = 100, area = 100, mass = 78.5, sources = 2 },
  { size = "Square 110", a = 110, area = 121, sources = 1 },
  { size = "Square 120", a = 120, area = 144, sources = 1 },
  { size = "Square 130", a = 130, area = 169, sources = 1 },
  { size = "Square 140", a = 140, area = 196, sources = 1 },
  { size = "Square 150", a = 150, area = 225, sources = 1 },
}
