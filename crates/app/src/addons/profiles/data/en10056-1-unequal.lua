--[[
  CADaster library profiles: angles with unequal legs, EN 10056-1.
  Sources: TU Dortmund, table of semi-finished products, lkp.mb.tu-dortmund.de (b-tabelle-halbzeuge.pdf) (dimensions and area, the sizes of the standard of 1998);
  ArcelorMittal Europe, Sections and Merchant Bars (FR/EN/RU), constructalia.arcelormittal.com
  (heading "EN 10056-1:2017"); the older ArcelorMittal catalogue at home.agh.edu.pl/~blajer (tablice.pdf); Kloeckner, Lieferprogramm Gesamt, kloeckner.de (masses).
  r1 is the root radius; the toe radius is r1/2 (both catalogues compute with it).
  Rows with sources = 1 are in one catalogue only: whether they stand in the standard is not confirmed.
  Format: LuaML (Lua syntax as data, nothing is run): https://github.com/darkfrei/LuaML

  One table per size, lengths in mm:
    size      the designation
    a, b, t, r1      the numbers of the shape, see library.lua
    area      cm2, as printed in the source; it checks the row, nothing is built from it
    mass      kg/m, the same
    sources   2: two independent sources agree; 1: only one source was opened for this row
]]

sizes = {
  { size = "L 30x20x3", a = 30, b = 20, t = 3, r1 = 4, area = 1.43, mass = 1.12, sources = 2 },
  { size = "L 30x20x4", a = 30, b = 20, t = 4, r1 = 4, area = 1.86, sources = 1 },
  { size = "L 40x20x4", a = 40, b = 20, t = 4, r1 = 4, area = 2.26, mass = 1.77, sources = 2 },
  { size = "L 40x25x4", a = 40, b = 25, t = 4, r1 = 4, area = 2.46, sources = 1 },
  { size = "L 45x30x4", a = 45, b = 30, t = 4, r1 = 4.5, area = 2.87, mass = 2.25, sources = 2 },
  { size = "L 50x30x5", a = 50, b = 30, t = 5, r1 = 5, area = 3.78, mass = 2.96, sources = 2 },
  { size = "L 60x30x5", a = 60, b = 30, t = 5, r1 = 5, area = 4.28, mass = 3.36, sources = 2 },
  { size = "L 60x40x5", a = 60, b = 40, t = 5, r1 = 6, area = 4.79, mass = 3.76, sources = 2 },
  { size = "L 60x40x6", a = 60, b = 40, t = 6, r1 = 6, area = 5.68, mass = 4.46, sources = 2 },
  { size = "L 65x50x5", a = 65, b = 50, t = 5, r1 = 6, area = 5.54, mass = 4.35, sources = 2 },
  { size = "L 70x50x6", a = 70, b = 50, t = 6, r1 = 7, area = 6.89, mass = 5.41, sources = 2 },
  { size = "L 75x50x6", a = 75, b = 50, t = 6, r1 = 7, area = 7.19, sources = 1 },
  { size = "L 75x50x8", a = 75, b = 50, t = 8, r1 = 7, area = 9.41, sources = 1 },
  { size = "L 80x40x6", a = 80, b = 40, t = 6, r1 = 7, area = 6.89, mass = 5.41, sources = 2 },
  { size = "L 80x40x8", a = 80, b = 40, t = 8, r1 = 7, area = 9.01, mass = 7.07, sources = 2 },
  { size = "L 80x60x7", a = 80, b = 60, t = 7, r1 = 8, area = 9.38, mass = 7.36, sources = 2 },
  { size = "L 100x50x6", a = 100, b = 50, t = 6, r1 = 8, area = 8.71, mass = 6.84, sources = 2 },
  { size = "L 100x50x8", a = 100, b = 50, t = 8, r1 = 8, area = 11.4, mass = 8.97, sources = 2 },
  { size = "L 100x65x7", a = 100, b = 65, t = 7, r1 = 10, area = 11.2, mass = 8.77, sources = 2 },
  { size = "L 100x65x8", a = 100, b = 65, t = 8, r1 = 10, area = 12.7, mass = 9.94, sources = 2 },
  { size = "L 100x65x10", a = 100, b = 65, t = 10, r1 = 10, area = 15.6, mass = 12.3, sources = 2 },
  { size = "L 100x75x8", a = 100, b = 75, t = 8, r1 = 10, area = 13.5, sources = 1 },
  { size = "L 100x75x10", a = 100, b = 75, t = 10, r1 = 10, area = 16.6, sources = 1 },
  { size = "L 100x75x12", a = 100, b = 75, t = 12, r1 = 10, area = 19.7, sources = 1 },
  { size = "L 120x80x8", a = 120, b = 80, t = 8, r1 = 11, area = 15.5, mass = 12.2, sources = 2 },
  { size = "L 120x80x10", a = 120, b = 80, t = 10, r1 = 11, area = 19.1, mass = 15, sources = 2 },
  { size = "L 120x80x12", a = 120, b = 80, t = 12, r1 = 11, area = 22.7, mass = 17.8, sources = 2 },
  { size = "L 125x75x8", a = 125, b = 75, t = 8, r1 = 11, area = 15.5, mass = 12.2, sources = 2 },
  { size = "L 125x75x10", a = 125, b = 75, t = 10, r1 = 11, area = 19.1, mass = 15, sources = 2 },
  { size = "L 125x75x12", a = 125, b = 75, t = 12, r1 = 11, area = 22.7, mass = 17.8, sources = 2 },
  { size = "L 135x65x8", a = 135, b = 65, t = 8, r1 = 11, area = 15.5, sources = 1 },
  { size = "L 135x65x10", a = 135, b = 65, t = 10, r1 = 11, area = 19.1, sources = 1 },
  { size = "L 150x75x9", a = 150, b = 75, t = 9, r1 = 12, area = 19.6, mass = 15.4, sources = 2 },
  { size = "L 150x75x10", a = 150, b = 75, t = 10, r1 = 12, area = 21.7, mass = 17, sources = 2 },
  { size = "L 150x75x12", a = 150, b = 75, t = 12, r1 = 12, area = 25.7, mass = 20.2, sources = 2 },
  { size = "L 150x75x15", a = 150, b = 75, t = 15, r1 = 12, area = 31.7, sources = 1 },
  { size = "L 150x90x10", a = 150, b = 90, t = 10, r1 = 12, area = 23.2, mass = 18.2, sources = 2 },
  { size = "L 150x90x12", a = 150, b = 90, t = 12, r1 = 12, area = 27.5, mass = 21.6, sources = 2 },
  { size = "L 150x90x15", a = 150, b = 90, t = 15, r1 = 12, area = 33.9, sources = 1 },
  { size = "L 150x100x10", a = 150, b = 100, t = 10, r1 = 12, area = 24.2, mass = 19, sources = 2 },
  { size = "L 150x100x12", a = 150, b = 100, t = 12, r1 = 12, area = 28.7, mass = 22.5, sources = 2 },
  { size = "L 200x100x10", a = 200, b = 100, t = 10, r1 = 15, area = 29.2, mass = 23, sources = 2 },
  { size = "L 200x100x12", a = 200, b = 100, t = 12, r1 = 15, area = 34.8, mass = 27.3, sources = 2 },
  { size = "L 200x100x14", a = 200, b = 100, t = 14, r1 = 15, area = 40.3, mass = 31.6, sources = 1 },
  { size = "L 200x100x15", a = 200, b = 100, t = 15, r1 = 15, area = 43, mass = 33.7, sources = 2 },
  { size = "L 200x100x16", a = 200, b = 100, t = 16, r1 = 15, area = 45.7, mass = 35.9, sources = 1 },
  { size = "L 200x150x12", a = 200, b = 150, t = 12, r1 = 15, area = 40.8, sources = 1 },
  { size = "L 200x150x15", a = 200, b = 150, t = 15, r1 = 15, area = 50.5, sources = 1 },
  { size = "L 250x90x12", a = 250, b = 90, t = 12, r1 = 18, area = 39.7, mass = 31.2, sources = 1 },
  { size = "L 250x90x14", a = 250, b = 90, t = 14, r1 = 18, area = 46, mass = 36.1, sources = 1 },
  { size = "L 250x90x16", a = 250, b = 90, t = 16, r1 = 18, area = 52.1, mass = 40.9, sources = 1 },
}
