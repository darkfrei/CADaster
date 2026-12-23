--[[
  CADaster library profiles: channels with parallel flanges UPE, EN 10365 (before: DIN 1026-2).
  Sources: ArcelorMittal Europe, Sections and Merchant Bars (FR/EN/RU), constructalia.arcelormittal.com;
  Kocaer Steel, channels-upe.pdf, kocaersteel.com (dimensions, area and mass up to UPE 270, no radii).
  Format: LuaML (Lua syntax as data, nothing is run): https://github.com/darkfrei/LuaML

  One table per size, lengths in mm:
    size      the designation
    h, b, tw, tf, r      the numbers of the shape, see library.lua
    area      cm2, as printed in the source; it checks the row, nothing is built from it
    mass      kg/m, the same
    sources   2: two independent sources agree; 1: only one source was opened for this row
]]

sizes = {
  { size = "UPE 80", h = 80, b = 50, tw = 4, tf = 7, r = 10, area = 10.1, mass = 7.9, sources = 2 },
  { size = "UPE 100", h = 100, b = 55, tw = 4.5, tf = 7.5, r = 10, area = 12.5, mass = 9.8, sources = 2 },
  { size = "UPE 120", h = 120, b = 60, tw = 5, tf = 8, r = 12, area = 15.4, mass = 12.1, sources = 2 },
  { size = "UPE 140", h = 140, b = 65, tw = 5, tf = 9, r = 12, area = 18.4, mass = 14.5, sources = 2 },
  { size = "UPE 160", h = 160, b = 70, tw = 5.5, tf = 9.5, r = 12, area = 21.7, mass = 17, sources = 2 },
  { size = "UPE 180", h = 180, b = 75, tw = 5.5, tf = 10.5, r = 12, area = 25.1, mass = 19.7, sources = 2 },
  { size = "UPE 200", h = 200, b = 80, tw = 6, tf = 11, r = 13, area = 29, mass = 22.8, sources = 2 },
  { size = "UPE 220", h = 220, b = 85, tw = 6.5, tf = 12, r = 13, area = 33.9, mass = 26.6, sources = 2 },
  { size = "UPE 240", h = 240, b = 90, tw = 7, tf = 12.5, r = 15, area = 38.5, mass = 30.2, sources = 2 },
  { size = "UPE 270", h = 270, b = 95, tw = 7.5, tf = 13.5, r = 15, area = 44.8, mass = 35.2, sources = 2 },
  { size = "UPE 300", h = 300, b = 100, tw = 9.5, tf = 15, r = 15, area = 56.6, mass = 44.4, sources = 1 },
  { size = "UPE 330", h = 330, b = 105, tw = 11, tf = 16, r = 18, area = 67.8, mass = 53.2, sources = 1 },
  { size = "UPE 360", h = 360, b = 110, tw = 12, tf = 17, r = 18, area = 77.9, mass = 61.2, sources = 1 },
  { size = "UPE 400", h = 400, b = 115, tw = 13.5, tf = 18, r = 18, area = 91.9, mass = 72.2, sources = 1 },
}
