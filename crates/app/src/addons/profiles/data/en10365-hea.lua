--[[
  CADaster library profiles: wide flange beams HE A, EN 10365 (before: DIN 1025, Euronorm 53).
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
  { size = "HEA 100", h = 96, b = 100, tw = 5, tf = 8, r = 12, area = 21.2, mass = 16.7, sources = 2 },
  { size = "HEA 120", h = 114, b = 120, tw = 5, tf = 8, r = 12, area = 25.3, mass = 19.9, sources = 2 },
  { size = "HEA 140", h = 133, b = 140, tw = 5.5, tf = 8.5, r = 12, area = 31.4, mass = 24.7, sources = 2 },
  { size = "HEA 160", h = 152, b = 160, tw = 6, tf = 9, r = 15, area = 38.8, mass = 30.4, sources = 2 },
  { size = "HEA 180", h = 171, b = 180, tw = 6, tf = 9.5, r = 15, area = 45.3, mass = 35.5, sources = 2 },
  { size = "HEA 200", h = 190, b = 200, tw = 6.5, tf = 10, r = 18, area = 53.8, mass = 42.3, sources = 2 },
  { size = "HEA 220", h = 210, b = 220, tw = 7, tf = 11, r = 18, area = 64.3, mass = 50.5, sources = 2 },
  { size = "HEA 240", h = 230, b = 240, tw = 7.5, tf = 12, r = 21, area = 76.8, mass = 60.3, sources = 2 },
  { size = "HEA 260", h = 250, b = 260, tw = 7.5, tf = 12.5, r = 24, area = 86.8, mass = 68.2, sources = 2 },
  { size = "HEA 280", h = 270, b = 280, tw = 8, tf = 13, r = 24, area = 97.3, mass = 76.4, sources = 2 },
  { size = "HEA 300", h = 290, b = 300, tw = 8.5, tf = 14, r = 27, area = 112.5, mass = 88.3, sources = 2 },
  { size = "HEA 320", h = 310, b = 300, tw = 9, tf = 15.5, r = 27, area = 124.4, mass = 97.6, sources = 2 },
  { size = "HEA 340", h = 330, b = 300, tw = 9.5, tf = 16.5, r = 27, area = 133.5, mass = 105, sources = 2 },
  { size = "HEA 360", h = 350, b = 300, tw = 10, tf = 17.5, r = 27, area = 142.8, mass = 112, sources = 2 },
  { size = "HEA 400", h = 390, b = 300, tw = 11, tf = 19, r = 27, area = 159, mass = 125, sources = 2 },
  { size = "HEA 450", h = 440, b = 300, tw = 11.5, tf = 21, r = 27, area = 178, mass = 140, sources = 2 },
  { size = "HEA 500", h = 490, b = 300, tw = 12, tf = 23, r = 27, area = 197.5, mass = 155, sources = 2 },
  { size = "HEA 550", h = 540, b = 300, tw = 12.5, tf = 24, r = 27, area = 211.8, mass = 166, sources = 2 },
  { size = "HEA 600", h = 590, b = 300, tw = 13, tf = 25, r = 27, area = 226.5, mass = 178, sources = 2 },
  { size = "HEA 650", h = 640, b = 300, tw = 13.5, tf = 26, r = 27, area = 241.6, mass = 190, sources = 2 },
  { size = "HEA 700", h = 690, b = 300, tw = 14.5, tf = 27, r = 27, area = 260.5, mass = 204, sources = 2 },
  { size = "HEA 800", h = 790, b = 300, tw = 15, tf = 28, r = 30, area = 285.8, mass = 224, sources = 2 },
  { size = "HEA 900", h = 890, b = 300, tw = 16, tf = 30, r = 30, area = 320.5, mass = 252, sources = 2 },
  { size = "HEA 1000", h = 990, b = 300, tw = 16.5, tf = 31, r = 30, area = 346.8, mass = 272, sources = 2 },
}
