--[[
  CADaster library: hexagon geometry by the width across flats.
  Format: LuaML (Lua syntax as data, nothing is run): https://github.com/darkfrei/LuaML

  One row per standard width across flats (the widths that ISO 272 gives to the threads
  M1.6 to M64, normal series, as ISO 4014 / 4017 bolts and ISO 4032 nuts use them), mm.
    across_flats                 s, the wrench size (nominal = maximum)
    across_corners               the sharp hexagon: COMPUTED, across_flats / cos 30 degrees
                                 = across_flats * 2 / sqrt(3), rounded to 0.001 mm
    across_corners_min_grade_a   e min of a real head or nut of product grade A, looked up
    across_corners_min_grade_b   e min of product grade B, looked up
  A real hexagon has rounded corners, so e min is smaller than across_corners. Grade A
  exists only for the small sizes (bolts to M24, nuts to M16), so the rows above 36 have no
  grade A number. Which thread has which width stands in fasteners-metric.lua
  (across_flats), not here; note that DIN 931 / 933 use 17, 19, 22, 32 where ISO has 16, 18,
  21, 34, and those four DIN widths are not rows of this file.

  Verified with two sources: every e min of both grades (two supplier tables of ISO 4014 /
  ISO 4017, and for the nut the table of ISO 4032, whose e min equals grade A to M16 and
  grade B above). One of the tables prints 8.87 for grade A at 8 across flats; the other
  two print 8.79, which is taken.
  Membership in ISO 272 itself is confirmed by a second source only for 3.2 to 36 without
  6, and for 70 to 90; the widths 6, 41, 50, 60, 95 are taken from the product standards.
  Sources and details: research-library-a.md.
]]

hexagons = {
  { across_flats = 3.2, across_corners = 3.695, across_corners_min_grade_a = 3.41, across_corners_min_grade_b = 3.28 },
  { across_flats = 4, across_corners = 4.619, across_corners_min_grade_a = 4.32, across_corners_min_grade_b = 4.18 },
  { across_flats = 5, across_corners = 5.774, across_corners_min_grade_a = 5.45, across_corners_min_grade_b = 5.31 },
  { across_flats = 5.5, across_corners = 6.351, across_corners_min_grade_a = 6.01, across_corners_min_grade_b = 5.88 },
  { across_flats = 6, across_corners = 6.928, across_corners_min_grade_a = 6.58, across_corners_min_grade_b = 6.44 },
  { across_flats = 7, across_corners = 8.083, across_corners_min_grade_a = 7.66, across_corners_min_grade_b = 7.5 },
  { across_flats = 8, across_corners = 9.238, across_corners_min_grade_a = 8.79, across_corners_min_grade_b = 8.63 },
  { across_flats = 10, across_corners = 11.547, across_corners_min_grade_a = 11.05, across_corners_min_grade_b = 10.89 },
  { across_flats = 13, across_corners = 15.011, across_corners_min_grade_a = 14.38, across_corners_min_grade_b = 14.2 },
  { across_flats = 16, across_corners = 18.475, across_corners_min_grade_a = 17.77, across_corners_min_grade_b = 17.59 },
  { across_flats = 18, across_corners = 20.785, across_corners_min_grade_a = 20.03, across_corners_min_grade_b = 19.85 },
  { across_flats = 21, across_corners = 24.249, across_corners_min_grade_a = 23.36, across_corners_min_grade_b = 22.78 },
  { across_flats = 24, across_corners = 27.713, across_corners_min_grade_a = 26.75, across_corners_min_grade_b = 26.17 },
  { across_flats = 27, across_corners = 31.177, across_corners_min_grade_a = 30.14, across_corners_min_grade_b = 29.56 },
  { across_flats = 30, across_corners = 34.641, across_corners_min_grade_a = 33.53, across_corners_min_grade_b = 32.95 },
  { across_flats = 34, across_corners = 39.26, across_corners_min_grade_a = 37.72, across_corners_min_grade_b = 37.29 },
  { across_flats = 36, across_corners = 41.569, across_corners_min_grade_a = 39.98, across_corners_min_grade_b = 39.55 },
  { across_flats = 41, across_corners = 47.343, across_corners_min_grade_b = 45.2 },
  { across_flats = 46, across_corners = 53.116, across_corners_min_grade_b = 50.85 },
  { across_flats = 50, across_corners = 57.735, across_corners_min_grade_b = 55.37 },
  { across_flats = 55, across_corners = 63.509, across_corners_min_grade_b = 60.79 },
  { across_flats = 60, across_corners = 69.282, across_corners_min_grade_b = 66.44 },
  { across_flats = 65, across_corners = 75.056, across_corners_min_grade_b = 71.3 },
  { across_flats = 70, across_corners = 80.829, across_corners_min_grade_b = 76.95 },
  { across_flats = 75, across_corners = 86.603, across_corners_min_grade_b = 82.6 },
  { across_flats = 80, across_corners = 92.376, across_corners_min_grade_b = 88.25 },
  { across_flats = 85, across_corners = 98.15, across_corners_min_grade_b = 93.56 },
  { across_flats = 90, across_corners = 103.923, across_corners_min_grade_b = 99.21 },
  { across_flats = 95, across_corners = 109.697, across_corners_min_grade_b = 104.86 },
}
