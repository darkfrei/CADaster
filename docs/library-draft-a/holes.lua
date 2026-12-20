--[[
  CADaster library: clearance holes for bolts and screws, ISO 273.
  Format: LuaML (Lua syntax as data, nothing is run): https://github.com/darkfrei/LuaML

  One row per thread size, numbers in mm.
    size     the nominal thread diameter (20 = M20); pitch and name come from thread-metric.lua
    fine     hole diameter of the fine series   (tolerance field H12)
    medium   hole diameter of the medium series (tolerance field H13); the usual choice
    coarse   hole diameter of the coarse series (tolerance field H14)
  ASME B18.2.8 calls the same three columns close, normal and loose.
  fasteners-metric.lua has the medium value once more as "hole"; that field can go.

  Nothing is computed. Verified with two or more sources: every row except the notes below.
  M7: the standard and its Indian twin print medium 7.6; two web tables print 7.8 (the
      standard is taken).
  M18: fine 19 and coarse 21 are read from text fragments of the standard whose column
      position is inferred, medium 20 from one supplier table: treat the row as one source.
  M22 and M27: the coarse values 26 and 32 stand only in the preview of the standard.
  M14: fine 15 and coarse 16.5 stand in one clean table (plus fragments of the standard).
  M1.8 and M3.5: one clean table plus fragments of the standard.
  Several web tables print other medium values (M2.5 2.8, M3 3.35, M6 6.5, M12 14, M16 18,
  M30 32); those are not ISO 273 and are not used.
  Sources and details: research-library-a.md.
]]

clearance_holes = {
  { size = 1.6, fine = 1.7, medium = 1.8, coarse = 2 },
  { size = 1.8, fine = 2, medium = 2.1, coarse = 2.2 },
  { size = 2, fine = 2.2, medium = 2.4, coarse = 2.6 },
  { size = 2.5, fine = 2.7, medium = 2.9, coarse = 3.1 },
  { size = 3, fine = 3.2, medium = 3.4, coarse = 3.6 },
  { size = 3.5, fine = 3.7, medium = 3.9, coarse = 4.2 },
  { size = 4, fine = 4.3, medium = 4.5, coarse = 4.8 },
  { size = 5, fine = 5.3, medium = 5.5, coarse = 5.8 },
  { size = 6, fine = 6.4, medium = 6.6, coarse = 7 },
  { size = 7, fine = 7.4, medium = 7.6, coarse = 8 },
  { size = 8, fine = 8.4, medium = 9, coarse = 10 },
  { size = 10, fine = 10.5, medium = 11, coarse = 12 },
  { size = 12, fine = 13, medium = 13.5, coarse = 14.5 },
  { size = 14, fine = 15, medium = 15.5, coarse = 16.5 },
  { size = 16, fine = 17, medium = 17.5, coarse = 18.5 },
  { size = 18, fine = 19, medium = 20, coarse = 21 },
  { size = 20, fine = 21, medium = 22, coarse = 24 },
  { size = 22, fine = 23, medium = 24, coarse = 26 },
  { size = 24, fine = 25, medium = 26, coarse = 28 },
  { size = 27, fine = 28, medium = 30, coarse = 32 },
  { size = 30, fine = 31, medium = 33, coarse = 35 },
  { size = 33, fine = 34, medium = 36, coarse = 38 },
  { size = 36, fine = 37, medium = 39, coarse = 42 },
  { size = 39, fine = 40, medium = 42, coarse = 45 },
  { size = 42, fine = 43, medium = 45, coarse = 48 },
  { size = 45, fine = 46, medium = 48, coarse = 52 },
  { size = 48, fine = 50, medium = 52, coarse = 56 },
  { size = 52, fine = 54, medium = 56, coarse = 62 },
  { size = 56, fine = 58, medium = 62, coarse = 66 },
  { size = 60, fine = 62, medium = 66, coarse = 70 },
  { size = 64, fine = 66, medium = 70, coarse = 74 },
}
