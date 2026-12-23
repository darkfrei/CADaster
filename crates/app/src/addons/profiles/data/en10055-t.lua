--[[
  CADaster library profiles: equal flange tees with rounded edges, EN 10055 (before: DIN 1024).
  Sources: the older ArcelorMittal catalogue at home.agh.edu.pl/~blajer (tablice.pdf), T 30 to T 80;
  europanels.pl, tees after PN-EN 10055 (T 100 to T 140, and the radii); Kloeckner, Lieferprogramm Gesamt, kloeckner.de (masses).
  T 50: r3 is 1.5 in the second source and 2 in the first one (0.1 % of the area).
  Flange and web taper by 2 %. WHERE t is measured stands in no source that was opened: taken as
  b/4 from the tip of the flange and half the height of the web, which gives the printed areas best.
  Format: LuaML (Lua syntax as data, nothing is run): https://github.com/darkfrei/LuaML

  One table per size, lengths in mm:
    size      the designation
    h, b, t, r1, r2, r3      the numbers of the shape, see library.lua
    area      cm2, as printed in the source; it checks the row, nothing is built from it
    mass      kg/m, the same
    sources   2: two independent sources agree; 1: only one source was opened for this row
]]

sizes = {
  { size = "T 30", h = 30, b = 30, t = 4, r1 = 4, r2 = 2, r3 = 1, area = 2.26, mass = 1.77, sources = 2 },
  { size = "T 35", h = 35, b = 35, t = 4.5, r1 = 4.5, r2 = 2.5, r3 = 1, area = 2.97, mass = 2.33, sources = 2 },
  { size = "T 40", h = 40, b = 40, t = 5, r1 = 5, r2 = 2.5, r3 = 1, area = 3.77, mass = 2.96, sources = 2 },
  { size = "T 50", h = 50, b = 50, t = 6, r1 = 6, r2 = 3, r3 = 1.5, area = 5.66, mass = 4.44, sources = 2 },
  { size = "T 60", h = 60, b = 60, t = 7, r1 = 7, r2 = 3.5, r3 = 2, area = 7.94, mass = 6.23, sources = 2 },
  { size = "T 70", h = 70, b = 70, t = 8, r1 = 8, r2 = 4, r3 = 2, area = 10.6, mass = 8.32, sources = 2 },
  { size = "T 80", h = 80, b = 80, t = 9, r1 = 9, r2 = 4.5, r3 = 2, area = 13.6, mass = 10.7, sources = 2 },
  { size = "T 100", h = 100, b = 100, t = 11, r1 = 11, r2 = 5.5, r3 = 3, mass = 16.4, sources = 2 },
  { size = "T 120", h = 120, b = 120, t = 13, r1 = 13, r2 = 6.5, r3 = 3, mass = 23.2, sources = 2 },
  { size = "T 140", h = 140, b = 140, t = 15, r1 = 15, r2 = 7.5, r3 = 4, mass = 31.3, sources = 2 },
}
