--[[
  CADaster library profiles: channels with tapered flanges UPN, DIN 1026-1 (also in EN 10365).
  Sources: ArcelorMittal Europe, Sections and Merchant Bars (FR/EN/RU), constructalia.arcelormittal.com;
  Kocaer Steel, channels-upn.pdf, kocaersteel.com (dimensions, area and mass up to UPN 300, no radii).
  slope     of the inner faces of the flanges: 8 % up to h = 300, 5 % above
  at        where tf is measured, from the tip of the flange: b/2 up to h = 300, (b - tw)/2 above
            (both from the section sheet "Fers U normaux europeens", slideshare.net/slideshow/euro-upn/8056906)
  Format: LuaML (Lua syntax as data, nothing is run): https://github.com/darkfrei/LuaML

  One table per size, lengths in mm:
    size      the designation
    h, b, tw, tf, r1, r2, slope, at      the numbers of the shape, see library.lua
    area      cm2, as printed in the source; it checks the row, nothing is built from it
    mass      kg/m, the same
    sources   2: two independent sources agree; 1: only one source was opened for this row
]]

sizes = {
  { size = "UPN 50", h = 50, b = 38, tw = 5, tf = 7, r1 = 7, r2 = 3.5, slope = 0.08, at = 19, area = 7.1, mass = 5.6, sources = 2 },
  { size = "UPN 65", h = 65, b = 42, tw = 5.5, tf = 7.5, r1 = 7.5, r2 = 4, slope = 0.08, at = 21, area = 9, mass = 7.1, sources = 2 },
  { size = "UPN 80", h = 80, b = 45, tw = 6, tf = 8, r1 = 8, r2 = 4, slope = 0.08, at = 22.5, area = 11, mass = 8.6, sources = 2 },
  { size = "UPN 100", h = 100, b = 50, tw = 6, tf = 8.5, r1 = 8.5, r2 = 4.5, slope = 0.08, at = 25, area = 13.5, mass = 10.6, sources = 2 },
  { size = "UPN 120", h = 120, b = 55, tw = 7, tf = 9, r1 = 9, r2 = 4.5, slope = 0.08, at = 27.5, area = 17, mass = 13.4, sources = 2 },
  { size = "UPN 140", h = 140, b = 60, tw = 7, tf = 10, r1 = 10, r2 = 5, slope = 0.08, at = 30, area = 20.4, mass = 16, sources = 2 },
  { size = "UPN 160", h = 160, b = 65, tw = 7.5, tf = 10.5, r1 = 10.5, r2 = 5.5, slope = 0.08, at = 32.5, area = 24, mass = 18.8, sources = 2 },
  { size = "UPN 180", h = 180, b = 70, tw = 8, tf = 11, r1 = 11, r2 = 5.5, slope = 0.08, at = 35, area = 28, mass = 22, sources = 2 },
  { size = "UPN 200", h = 200, b = 75, tw = 8.5, tf = 11.5, r1 = 11.5, r2 = 6, slope = 0.08, at = 37.5, area = 32.2, mass = 25.3, sources = 2 },
  { size = "UPN 220", h = 220, b = 80, tw = 9, tf = 12.5, r1 = 12.5, r2 = 6.5, slope = 0.08, at = 40, area = 37.4, mass = 29.4, sources = 2 },
  { size = "UPN 240", h = 240, b = 85, tw = 9.5, tf = 13, r1 = 13, r2 = 6.5, slope = 0.08, at = 42.5, area = 42.3, mass = 33.2, sources = 2 },
  { size = "UPN 260", h = 260, b = 90, tw = 10, tf = 14, r1 = 14, r2 = 7, slope = 0.08, at = 45, area = 48.3, mass = 37.9, sources = 2 },
  { size = "UPN 280", h = 280, b = 95, tw = 10, tf = 15, r1 = 15, r2 = 7.5, slope = 0.08, at = 47.5, area = 53.3, mass = 41.8, sources = 2 },
  { size = "UPN 300", h = 300, b = 100, tw = 10, tf = 16, r1 = 16, r2 = 8, slope = 0.08, at = 50, area = 58.8, mass = 46.2, sources = 2 },
  { size = "UPN 320", h = 320, b = 100, tw = 14, tf = 17.5, r1 = 17.5, r2 = 8.8, slope = 0.05, at = 43, area = 75.8, mass = 59.5, sources = 1 },
  { size = "UPN 350", h = 350, b = 100, tw = 14, tf = 16, r1 = 16, r2 = 8, slope = 0.05, at = 43, area = 77.3, mass = 60.6, sources = 1 },
  { size = "UPN 380", h = 380, b = 102, tw = 13.5, tf = 16, r1 = 16, r2 = 8, slope = 0.05, at = 44.25, area = 80.4, mass = 63.1, sources = 1 },
  { size = "UPN 400", h = 400, b = 110, tw = 14, tf = 18, r1 = 18, r2 = 9, slope = 0.05, at = 48, area = 91.5, mass = 71.8, sources = 1 },
}
