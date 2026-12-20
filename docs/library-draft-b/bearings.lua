--[[
  CADaster library: deep groove ball bearings, single row, boundary dimensions (ISO 15).
  Format: LuaML (Lua syntax as data, nothing is run): https://github.com/darkfrei/LuaML

  One row per bearing, lengths in mm:
    name           the basic designation (6204; 61804 = series 618, 618/5 below 10 mm bore)
    series         dimension series 618, 619, 60, 62 or 63
    bore, outside, width
    corner_radius  the smallest chamfer dimension of the rings (r min); the fillet of the
                   shaft or housing shoulder must not be larger

  Usual seats (for a normal steel shaft and housing, bearing of normal tolerance):
    shaft,   inner ring turns relative to the load:   j6 (small or lightly loaded), k6 / k5
    shaft,   inner ring stands relative to the load:  g6 or h6
    housing, outer ring stands relative to the load:  H7 (J7 when it must not slide)
    housing, outer ring turns relative to the load:   M7, N7
  Two sources agree on j6 / k6 for the shaft and H7 for the housing; the other classes are
  from one bearing supplier's table (SBN).

  Where the numbers come from: research-library-b.md (2026-12-20). ISO 15 itself was not
  read. Bores 10 to 100: a manufacturer's tables (CCTY) checked against Timken, NSK and SKF
  data. Where Timken's catalogue gives a larger radius (61814 to 61817, 61914 to 61918) the
  value of CCTY and NSK is written.

  NOT verified, or one source only:
    - corner_radius of 633, 638, 618/5 and 619/4 to 619/9: one source.
    - 603 has no corner_radius: two sources differ (0.15 and 0.2).
  Left out: 618/3, 618/4, 618/6 to 618/9, 619/3, 637, 639 (one source, or sources differ).
]]

bearings = {
  { name = "603", series = "60", bore = 3, outside = 9, width = 3 },
  { name = "623", series = "62", bore = 3, outside = 10, width = 4, corner_radius = 0.15 },
  { name = "633", series = "63", bore = 3, outside = 13, width = 5, corner_radius = 0.2 },
  { name = "619/4", series = "619", bore = 4, outside = 11, width = 4, corner_radius = 0.15 },
  { name = "604", series = "60", bore = 4, outside = 12, width = 4, corner_radius = 0.2 },
  { name = "624", series = "62", bore = 4, outside = 13, width = 5, corner_radius = 0.2 },
  { name = "634", series = "63", bore = 4, outside = 16, width = 5, corner_radius = 0.3 },
  { name = "618/5", series = "618", bore = 5, outside = 11, width = 3, corner_radius = 0.15 },
  { name = "619/5", series = "619", bore = 5, outside = 13, width = 4, corner_radius = 0.2 },
  { name = "605", series = "60", bore = 5, outside = 14, width = 5, corner_radius = 0.2 },
  { name = "625", series = "62", bore = 5, outside = 16, width = 5, corner_radius = 0.3 },
  { name = "635", series = "63", bore = 5, outside = 19, width = 6, corner_radius = 0.3 },
  { name = "619/6", series = "619", bore = 6, outside = 15, width = 5, corner_radius = 0.2 },
  { name = "606", series = "60", bore = 6, outside = 17, width = 6, corner_radius = 0.3 },
  { name = "626", series = "62", bore = 6, outside = 19, width = 6, corner_radius = 0.3 },
  { name = "636", series = "63", bore = 6, outside = 22, width = 7, corner_radius = 0.3 },
  { name = "619/7", series = "619", bore = 7, outside = 17, width = 5, corner_radius = 0.3 },
  { name = "607", series = "60", bore = 7, outside = 19, width = 6, corner_radius = 0.3 },
  { name = "627", series = "62", bore = 7, outside = 22, width = 7, corner_radius = 0.3 },
  { name = "619/8", series = "619", bore = 8, outside = 19, width = 6, corner_radius = 0.3 },
  { name = "608", series = "60", bore = 8, outside = 22, width = 7, corner_radius = 0.3 },
  { name = "628", series = "62", bore = 8, outside = 24, width = 8, corner_radius = 0.3 },
  { name = "638", series = "63", bore = 8, outside = 28, width = 9, corner_radius = 0.3 },
  { name = "619/9", series = "619", bore = 9, outside = 20, width = 6, corner_radius = 0.3 },
  { name = "609", series = "60", bore = 9, outside = 24, width = 7, corner_radius = 0.3 },
  { name = "629", series = "62", bore = 9, outside = 26, width = 8, corner_radius = 0.3 },
  { name = "61800", series = "618", bore = 10, outside = 19, width = 5, corner_radius = 0.3 },
  { name = "61900", series = "619", bore = 10, outside = 22, width = 6, corner_radius = 0.3 },
  { name = "6000", series = "60", bore = 10, outside = 26, width = 8, corner_radius = 0.3 },
  { name = "6200", series = "62", bore = 10, outside = 30, width = 9, corner_radius = 0.6 },
  { name = "6300", series = "63", bore = 10, outside = 35, width = 11, corner_radius = 0.6 },
  { name = "61801", series = "618", bore = 12, outside = 21, width = 5, corner_radius = 0.3 },
  { name = "61901", series = "619", bore = 12, outside = 24, width = 6, corner_radius = 0.3 },
  { name = "6001", series = "60", bore = 12, outside = 28, width = 8, corner_radius = 0.3 },
  { name = "6201", series = "62", bore = 12, outside = 32, width = 10, corner_radius = 0.6 },
  { name = "6301", series = "63", bore = 12, outside = 37, width = 12, corner_radius = 1 },
  { name = "61802", series = "618", bore = 15, outside = 24, width = 5, corner_radius = 0.3 },
  { name = "61902", series = "619", bore = 15, outside = 28, width = 7, corner_radius = 0.3 },
  { name = "6002", series = "60", bore = 15, outside = 32, width = 9, corner_radius = 0.3 },
  { name = "6202", series = "62", bore = 15, outside = 35, width = 11, corner_radius = 0.6 },
  { name = "6302", series = "63", bore = 15, outside = 42, width = 13, corner_radius = 1 },
  { name = "61803", series = "618", bore = 17, outside = 26, width = 5, corner_radius = 0.3 },
  { name = "61903", series = "619", bore = 17, outside = 30, width = 7, corner_radius = 0.3 },
  { name = "6003", series = "60", bore = 17, outside = 35, width = 10, corner_radius = 0.3 },
  { name = "6203", series = "62", bore = 17, outside = 40, width = 12, corner_radius = 0.6 },
  { name = "6303", series = "63", bore = 17, outside = 47, width = 14, corner_radius = 1 },
  { name = "61804", series = "618", bore = 20, outside = 32, width = 7, corner_radius = 0.3 },
  { name = "61904", series = "619", bore = 20, outside = 37, width = 9, corner_radius = 0.3 },
  { name = "6004", series = "60", bore = 20, outside = 42, width = 12, corner_radius = 0.6 },
  { name = "6204", series = "62", bore = 20, outside = 47, width = 14, corner_radius = 1 },
  { name = "6304", series = "63", bore = 20, outside = 52, width = 15, corner_radius = 1.1 },
  { name = "61805", series = "618", bore = 25, outside = 37, width = 7, corner_radius = 0.3 },
  { name = "61905", series = "619", bore = 25, outside = 42, width = 9, corner_radius = 0.3 },
  { name = "6005", series = "60", bore = 25, outside = 47, width = 12, corner_radius = 0.6 },
  { name = "6205", series = "62", bore = 25, outside = 52, width = 15, corner_radius = 1 },
  { name = "6305", series = "63", bore = 25, outside = 62, width = 17, corner_radius = 1.1 },
  { name = "61806", series = "618", bore = 30, outside = 42, width = 7, corner_radius = 0.3 },
  { name = "61906", series = "619", bore = 30, outside = 47, width = 9, corner_radius = 0.3 },
  { name = "6006", series = "60", bore = 30, outside = 55, width = 13, corner_radius = 1 },
  { name = "6206", series = "62", bore = 30, outside = 62, width = 16, corner_radius = 1 },
  { name = "6306", series = "63", bore = 30, outside = 72, width = 19, corner_radius = 1.1 },
  { name = "61807", series = "618", bore = 35, outside = 47, width = 7, corner_radius = 0.3 },
  { name = "61907", series = "619", bore = 35, outside = 55, width = 10, corner_radius = 0.6 },
  { name = "6007", series = "60", bore = 35, outside = 62, width = 14, corner_radius = 1 },
  { name = "6207", series = "62", bore = 35, outside = 72, width = 17, corner_radius = 1.1 },
  { name = "6307", series = "63", bore = 35, outside = 80, width = 21, corner_radius = 1.5 },
  { name = "61808", series = "618", bore = 40, outside = 52, width = 7, corner_radius = 0.3 },
  { name = "61908", series = "619", bore = 40, outside = 62, width = 12, corner_radius = 0.6 },
  { name = "6008", series = "60", bore = 40, outside = 68, width = 15, corner_radius = 1 },
  { name = "6208", series = "62", bore = 40, outside = 80, width = 18, corner_radius = 1.1 },
  { name = "6308", series = "63", bore = 40, outside = 90, width = 23, corner_radius = 1.5 },
  { name = "61809", series = "618", bore = 45, outside = 58, width = 7, corner_radius = 0.3 },
  { name = "61909", series = "619", bore = 45, outside = 68, width = 12, corner_radius = 0.6 },
  { name = "6009", series = "60", bore = 45, outside = 75, width = 16, corner_radius = 1 },
  { name = "6209", series = "62", bore = 45, outside = 85, width = 19, corner_radius = 1.1 },
  { name = "6309", series = "63", bore = 45, outside = 100, width = 25, corner_radius = 1.5 },
  { name = "61810", series = "618", bore = 50, outside = 65, width = 7, corner_radius = 0.3 },
  { name = "61910", series = "619", bore = 50, outside = 72, width = 12, corner_radius = 0.6 },
  { name = "6010", series = "60", bore = 50, outside = 80, width = 16, corner_radius = 1 },
  { name = "6210", series = "62", bore = 50, outside = 90, width = 20, corner_radius = 1.1 },
  { name = "6310", series = "63", bore = 50, outside = 110, width = 27, corner_radius = 2 },
  { name = "61811", series = "618", bore = 55, outside = 72, width = 9, corner_radius = 0.3 },
  { name = "61911", series = "619", bore = 55, outside = 80, width = 13, corner_radius = 1 },
  { name = "6011", series = "60", bore = 55, outside = 90, width = 18, corner_radius = 1.1 },
  { name = "6211", series = "62", bore = 55, outside = 100, width = 21, corner_radius = 1.5 },
  { name = "6311", series = "63", bore = 55, outside = 120, width = 29, corner_radius = 2 },
  { name = "61812", series = "618", bore = 60, outside = 78, width = 10, corner_radius = 0.3 },
  { name = "61912", series = "619", bore = 60, outside = 85, width = 13, corner_radius = 1 },
  { name = "6012", series = "60", bore = 60, outside = 95, width = 18, corner_radius = 1.1 },
  { name = "6212", series = "62", bore = 60, outside = 110, width = 22, corner_radius = 1.5 },
  { name = "6312", series = "63", bore = 60, outside = 130, width = 31, corner_radius = 2.1 },
  { name = "61813", series = "618", bore = 65, outside = 85, width = 10, corner_radius = 0.6 },
  { name = "61913", series = "619", bore = 65, outside = 90, width = 13, corner_radius = 1 },
  { name = "6013", series = "60", bore = 65, outside = 100, width = 18, corner_radius = 1.1 },
  { name = "6213", series = "62", bore = 65, outside = 120, width = 23, corner_radius = 1.5 },
  { name = "6313", series = "63", bore = 65, outside = 140, width = 33, corner_radius = 2.1 },
  { name = "61814", series = "618", bore = 70, outside = 90, width = 10, corner_radius = 0.6 },
  { name = "61914", series = "619", bore = 70, outside = 100, width = 16, corner_radius = 1 },
  { name = "6014", series = "60", bore = 70, outside = 110, width = 20, corner_radius = 1.1 },
  { name = "6214", series = "62", bore = 70, outside = 125, width = 24, corner_radius = 1.5 },
  { name = "6314", series = "63", bore = 70, outside = 150, width = 35, corner_radius = 2.1 },
  { name = "61815", series = "618", bore = 75, outside = 95, width = 10, corner_radius = 0.6 },
  { name = "61915", series = "619", bore = 75, outside = 105, width = 16, corner_radius = 1 },
  { name = "6015", series = "60", bore = 75, outside = 115, width = 20, corner_radius = 1.1 },
  { name = "6215", series = "62", bore = 75, outside = 130, width = 25, corner_radius = 1.5 },
  { name = "6315", series = "63", bore = 75, outside = 160, width = 37, corner_radius = 2.1 },
  { name = "61816", series = "618", bore = 80, outside = 100, width = 10, corner_radius = 0.6 },
  { name = "61916", series = "619", bore = 80, outside = 110, width = 16, corner_radius = 1 },
  { name = "6016", series = "60", bore = 80, outside = 125, width = 22, corner_radius = 1.1 },
  { name = "6216", series = "62", bore = 80, outside = 140, width = 26, corner_radius = 2 },
  { name = "6316", series = "63", bore = 80, outside = 170, width = 39, corner_radius = 2.1 },
  { name = "61817", series = "618", bore = 85, outside = 110, width = 13, corner_radius = 1 },
  { name = "61917", series = "619", bore = 85, outside = 120, width = 18, corner_radius = 1.1 },
  { name = "6017", series = "60", bore = 85, outside = 130, width = 22, corner_radius = 1.1 },
  { name = "6217", series = "62", bore = 85, outside = 150, width = 28, corner_radius = 2 },
  { name = "6317", series = "63", bore = 85, outside = 180, width = 41, corner_radius = 3 },
  { name = "61818", series = "618", bore = 90, outside = 115, width = 13, corner_radius = 1 },
  { name = "61918", series = "619", bore = 90, outside = 125, width = 18, corner_radius = 1.1 },
  { name = "6018", series = "60", bore = 90, outside = 140, width = 24, corner_radius = 1.5 },
  { name = "6218", series = "62", bore = 90, outside = 160, width = 30, corner_radius = 2 },
  { name = "6318", series = "63", bore = 90, outside = 190, width = 43, corner_radius = 3 },
  { name = "61819", series = "618", bore = 95, outside = 120, width = 13, corner_radius = 1 },
  { name = "61919", series = "619", bore = 95, outside = 130, width = 18, corner_radius = 1.1 },
  { name = "6019", series = "60", bore = 95, outside = 145, width = 24, corner_radius = 1.5 },
  { name = "6219", series = "62", bore = 95, outside = 170, width = 32, corner_radius = 2.1 },
  { name = "6319", series = "63", bore = 95, outside = 200, width = 45, corner_radius = 3 },
  { name = "61820", series = "618", bore = 100, outside = 125, width = 13, corner_radius = 1 },
  { name = "61920", series = "619", bore = 100, outside = 140, width = 20, corner_radius = 1.1 },
  { name = "6020", series = "60", bore = 100, outside = 150, width = 24, corner_radius = 1.5 },
  { name = "6220", series = "62", bore = 100, outside = 180, width = 34, corner_radius = 2.1 },
  { name = "6320", series = "63", bore = 100, outside = 215, width = 47, corner_radius = 3 },
}
