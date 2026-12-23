--[[
  CADaster library profiles: wide flange beams HE B, EN 10365 (before: DIN 1025, Euronorm 53).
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
  { size = "HEB 100", h = 100, b = 100, tw = 6, tf = 10, r = 12, area = 26, mass = 20.4, sources = 2 },
  { size = "HEB 120", h = 120, b = 120, tw = 6.5, tf = 11, r = 12, area = 34, mass = 26.7, sources = 2 },
  { size = "HEB 140", h = 140, b = 140, tw = 7, tf = 12, r = 12, area = 43, mass = 33.7, sources = 2 },
  { size = "HEB 160", h = 160, b = 160, tw = 8, tf = 13, r = 15, area = 54.3, mass = 42.6, sources = 2 },
  { size = "HEB 180", h = 180, b = 180, tw = 8.5, tf = 14, r = 15, area = 65.3, mass = 51.2, sources = 2 },
  { size = "HEB 200", h = 200, b = 200, tw = 9, tf = 15, r = 18, area = 78.1, mass = 61.3, sources = 2 },
  { size = "HEB 220", h = 220, b = 220, tw = 9.5, tf = 16, r = 18, area = 91, mass = 71.5, sources = 2 },
  { size = "HEB 240", h = 240, b = 240, tw = 10, tf = 17, r = 21, area = 106, mass = 83.2, sources = 2 },
  { size = "HEB 260", h = 260, b = 260, tw = 10, tf = 17.5, r = 24, area = 118.4, mass = 93, sources = 2 },
  { size = "HEB 280", h = 280, b = 280, tw = 10.5, tf = 18, r = 24, area = 131.4, mass = 103, sources = 2 },
  { size = "HEB 300", h = 300, b = 300, tw = 11, tf = 19, r = 27, area = 149.1, mass = 117, sources = 2 },
  { size = "HEB 320", h = 320, b = 300, tw = 11.5, tf = 20.5, r = 27, area = 161.3, mass = 127, sources = 2 },
  { size = "HEB 340", h = 340, b = 300, tw = 12, tf = 21.5, r = 27, area = 170.9, mass = 134, sources = 2 },
  { size = "HEB 360", h = 360, b = 300, tw = 12.5, tf = 22.5, r = 27, area = 180.6, mass = 142, sources = 2 },
  { size = "HEB 400", h = 400, b = 300, tw = 13.5, tf = 24, r = 27, area = 197.8, mass = 155, sources = 2 },
  { size = "HEB 450", h = 450, b = 300, tw = 14, tf = 26, r = 27, area = 218, mass = 171, sources = 2 },
  { size = "HEB 500", h = 500, b = 300, tw = 14.5, tf = 28, r = 27, area = 238.6, mass = 187, sources = 2 },
  { size = "HEB 550", h = 550, b = 300, tw = 15, tf = 29, r = 27, area = 254.1, mass = 199, sources = 2 },
  { size = "HEB 600", h = 600, b = 300, tw = 15.5, tf = 30, r = 27, area = 270, mass = 212, sources = 2 },
  { size = "HEB 650", h = 650, b = 300, tw = 16, tf = 31, r = 27, area = 286.3, mass = 225, sources = 2 },
  { size = "HEB 700", h = 700, b = 300, tw = 17, tf = 32, r = 27, area = 306.4, mass = 241, sources = 2 },
  { size = "HEB 800", h = 800, b = 300, tw = 17.5, tf = 33, r = 30, area = 334.2, mass = 262, sources = 2 },
  { size = "HEB 900", h = 900, b = 300, tw = 18.5, tf = 35, r = 30, area = 371.3, mass = 291, sources = 2 },
  { size = "HEB 1000", h = 1000, b = 300, tw = 19, tf = 36, r = 30, area = 400, mass = 314, sources = 2 },
}
