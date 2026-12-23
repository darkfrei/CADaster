--[[
  CADaster library profiles: wide flange beams HE M, EN 10365 (before: DIN 1025, Euronorm 53).
  Sources: ArcelorMittal Europe, Sections and Merchant Bars (FR/EN/RU), constructalia.arcelormittal.com;
  TU Dortmund, table of semi-finished products, lkp.mb.tu-dortmund.de (b-tabelle-halbzeuge.pdf).
  Format: LuaML (Lua syntax as data, nothing is run): https://github.com/darkfrei/LuaML

  One table per size, lengths in mm:
    size      the designation
    h, b, tw, tf, r      the numbers of the shape, see library.lua
    area      cm2, as printed in the source; it checks the row, nothing is built from it
    mass      kg/m, the same
    sources   2: two independent sources agree; 1: only one source was opened for this row
]]

sizes = {
  { size = "HEM 100", h = 120, b = 106, tw = 12, tf = 20, r = 12, area = 53.2, mass = 41.8, sources = 2 },
  { size = "HEM 120", h = 140, b = 126, tw = 12.5, tf = 21, r = 12, area = 66.4, mass = 52.1, sources = 2 },
  { size = "HEM 140", h = 160, b = 146, tw = 13, tf = 22, r = 12, area = 80.6, mass = 63.2, sources = 2 },
  { size = "HEM 160", h = 180, b = 166, tw = 14, tf = 23, r = 15, area = 97.1, mass = 76.2, sources = 2 },
  { size = "HEM 180", h = 200, b = 186, tw = 14.5, tf = 24, r = 15, area = 113.3, mass = 88.9, sources = 2 },
  { size = "HEM 200", h = 220, b = 206, tw = 15, tf = 25, r = 18, area = 131.3, mass = 103, sources = 2 },
  { size = "HEM 220", h = 240, b = 226, tw = 15.5, tf = 26, r = 18, area = 149.4, mass = 117, sources = 2 },
  { size = "HEM 240", h = 270, b = 248, tw = 18, tf = 32, r = 21, area = 199.6, mass = 157, sources = 2 },
  { size = "HEM 260", h = 290, b = 268, tw = 18, tf = 32.5, r = 24, area = 219.6, mass = 172, sources = 2 },
  { size = "HEM 280", h = 310, b = 288, tw = 18.5, tf = 33, r = 24, area = 240.2, mass = 189, sources = 2 },
  { size = "HEM 300", h = 340, b = 310, tw = 21, tf = 39, r = 27, area = 303.1, mass = 238, sources = 2 },
  { size = "HEM 320", h = 359, b = 309, tw = 21, tf = 40, r = 27, area = 312, mass = 245, sources = 2 },
  { size = "HEM 340", h = 377, b = 309, tw = 21, tf = 40, r = 27, area = 315.8, mass = 248, sources = 2 },
  { size = "HEM 360", h = 395, b = 308, tw = 21, tf = 40, r = 27, area = 318.8, mass = 250, sources = 2 },
  { size = "HEM 400", h = 432, b = 307, tw = 21, tf = 40, r = 27, area = 325.8, mass = 256, sources = 2 },
  { size = "HEM 450", h = 478, b = 307, tw = 21, tf = 40, r = 27, area = 335.4, mass = 263, sources = 2 },
  { size = "HEM 500", h = 524, b = 306, tw = 21, tf = 40, r = 27, area = 344.3, mass = 270, sources = 2 },
  { size = "HEM 550", h = 572, b = 306, tw = 21, tf = 40, r = 27, area = 354.4, mass = 278, sources = 2 },
  { size = "HEM 600", h = 620, b = 305, tw = 21, tf = 40, r = 27, area = 363.7, mass = 285, sources = 2 },
  { size = "HEM 650", h = 668, b = 305, tw = 21, tf = 40, r = 27, area = 373.7, mass = 293, sources = 2 },
  { size = "HEM 700", h = 716, b = 304, tw = 21, tf = 40, r = 27, area = 383, mass = 301, sources = 2 },
  { size = "HEM 800", h = 814, b = 303, tw = 21, tf = 40, r = 30, area = 404.3, mass = 317, sources = 2 },
  { size = "HEM 900", h = 910, b = 302, tw = 21, tf = 40, r = 30, area = 423.6, mass = 333, sources = 2 },
  { size = "HEM 1000", h = 1008, b = 302, tw = 21, tf = 40, r = 30, area = 444.2, mass = 349, sources = 2 },
}
