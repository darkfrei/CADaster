--[[
  CADaster library profiles: I beams IPE, EN 10365 (before: DIN 1025, Euronorm 19 and 53).
  Sources: ArcelorMittal Europe, Sections and Merchant Bars (FR/EN/RU), constructalia.arcelormittal.com;
  TU Dortmund, table of semi-finished products, lkp.mb.tu-dortmund.de (b-tabelle-halbzeuge.pdf).
  IPE 750: Stad, technical data of sections IPE, stad.fr, and the older ArcelorMittal catalogue at home.agh.edu.pl/~blajer (tablice.pdf). The newer
  ArcelorMittal catalogue prints r = 20 for them, but its own areas fit only r = 17, which the two
  others print. IPE 750x220 is left out: no source with r = 17 was found for it.
  Format: LuaML (Lua syntax as data, nothing is run): https://github.com/darkfrei/LuaML

  One table per size, lengths in mm:
    size      the designation
    h, b, tw, tf, r      the numbers of the shape, see library.lua
    area      cm2, as printed in the source; it checks the row, nothing is built from it
    mass      kg/m, the same
    sources   2: two independent sources agree; 1: only one source was opened for this row
]]

sizes = {
  { size = "IPE 80", h = 80, b = 46, tw = 3.8, tf = 5.2, r = 5, area = 7.64, mass = 6, sources = 2 },
  { size = "IPE 100", h = 100, b = 55, tw = 4.1, tf = 5.7, r = 7, area = 10.3, mass = 8.1, sources = 2 },
  { size = "IPE 120", h = 120, b = 64, tw = 4.4, tf = 6.3, r = 7, area = 13.2, mass = 10.4, sources = 2 },
  { size = "IPE 140", h = 140, b = 73, tw = 4.7, tf = 6.9, r = 7, area = 16.4, mass = 12.9, sources = 2 },
  { size = "IPE 160", h = 160, b = 82, tw = 5, tf = 7.4, r = 9, area = 20.1, mass = 15.8, sources = 2 },
  { size = "IPE 180", h = 180, b = 91, tw = 5.3, tf = 8, r = 9, area = 23.9, mass = 18.8, sources = 2 },
  { size = "IPE 200", h = 200, b = 100, tw = 5.6, tf = 8.5, r = 12, area = 28.5, mass = 22.4, sources = 2 },
  { size = "IPE 220", h = 220, b = 110, tw = 5.9, tf = 9.2, r = 12, area = 33.4, mass = 26.2, sources = 2 },
  { size = "IPE 240", h = 240, b = 120, tw = 6.2, tf = 9.8, r = 15, area = 39.1, mass = 30.7, sources = 2 },
  { size = "IPE 270", h = 270, b = 135, tw = 6.6, tf = 10.2, r = 15, area = 45.9, mass = 36.1, sources = 2 },
  { size = "IPE 300", h = 300, b = 150, tw = 7.1, tf = 10.7, r = 15, area = 53.8, mass = 42.2, sources = 2 },
  { size = "IPE 330", h = 330, b = 160, tw = 7.5, tf = 11.5, r = 18, area = 62.6, mass = 49.1, sources = 2 },
  { size = "IPE 360", h = 360, b = 170, tw = 8, tf = 12.7, r = 18, area = 72.7, mass = 57.1, sources = 2 },
  { size = "IPE 400", h = 400, b = 180, tw = 8.6, tf = 13.5, r = 21, area = 84.5, mass = 66.3, sources = 2 },
  { size = "IPE 450", h = 450, b = 190, tw = 9.4, tf = 14.6, r = 21, area = 98.8, mass = 77.6, sources = 2 },
  { size = "IPE 500", h = 500, b = 200, tw = 10.2, tf = 16, r = 21, area = 115.5, mass = 90.7, sources = 2 },
  { size = "IPE 550", h = 550, b = 210, tw = 11.1, tf = 17.2, r = 24, area = 134.4, mass = 106, sources = 2 },
  { size = "IPE 600", h = 600, b = 220, tw = 12, tf = 19, r = 24, area = 156, mass = 122, sources = 2 },
  { size = "IPE 750x134", h = 750, b = 264, tw = 12, tf = 15.5, r = 17, area = 170.6, mass = 133.9, sources = 2 },
  { size = "IPE 750x137", h = 753, b = 263, tw = 11.5, tf = 17, r = 17, area = 174.59, mass = 137.1, sources = 2 },
  { size = "IPE 750x147", h = 753, b = 265, tw = 13.2, tf = 17, r = 17, area = 187.49, mass = 147.2, sources = 2 },
  { size = "IPE 750x173", h = 762, b = 267, tw = 14.4, tf = 21.6, r = 17, area = 221.33, mass = 173.7, sources = 2 },
  { size = "IPE 750x196", h = 770, b = 268, tw = 15.6, tf = 25.4, r = 17, area = 250.82, mass = 196.9, sources = 2 },
  { size = "IPE 750x210", h = 775, b = 268, tw = 16, tf = 28, r = 17, area = 267.6, mass = 210.1, sources = 1 },
}
