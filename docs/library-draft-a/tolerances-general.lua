--[[
  CADaster library: general tolerances, ISO 2768-1 (linear, angular) and ISO 2768-2 (geometry).
  Format: LuaML (Lua syntax as data, nothing is run): https://github.com/darkfrei/LuaML

  They apply to dimensions without an individual tolerance when the drawing says for
  example "ISO 2768-mK". Lengths in mm. A range is "over" < size <= "up_to"; a row without
  up_to has no upper end. A class that the standard leaves empty for a range is left out
  (v up to 3 mm, f above 2000 mm).

  ISO 2768-1, classes f (fine), m (medium), c (coarse), v (very coarse):
  linear               permissible deviation, plus and minus, of a linear dimension
    over, up_to, f, m, c, v      the first range is 0.5 up to 3 and INCLUDES 0.5; below
                                 0.5 mm the deviation has to be written at the dimension
  broken_edges         plus and minus, for external radii and chamfer heights
    over, up_to, f, m, c, v      (the standard gives one value for f and m, one for c and v)
  angular              plus and minus, in MINUTES OF ARC (60 = 1 degree), by the length in mm
    over, up_to, f, m, c, v      of the shorter leg of the angle (one value for f and m)

  ISO 2768-2, classes H, K, L (written h, k, l as field names):
  straightness_flatness   by the nominal length (flatness: the longer side of the face)
  perpendicularity        by the nominal length of the shorter side
  symmetry                by the nominal length
  circular_run_out        one row, any size
    over, up_to, h, k, l         tolerance value in mm

  Nothing is computed. Verified: every number stands the same in three web tables (a
  prototyping company's data sheet, an engineering article, a metal supplier's page), with
  one exception: the data sheet prints 0.8 for perpendicularity K over 1000 to 3000, the other
  two print 1, which is taken. The previews of the standards themselves show no table, so
  no value could be read from the standard directly.
  Status (one source, not re-checked): ISO 2768-2:1989 was withdrawn in 2021 in favour of
  ISO 22081; drawings still use the H, K, L classes widely. ISO 2768-1 is still current.
  Sources and details: research-library-a.md.
]]

linear = {
  { over = 0.5, up_to = 3, f = 0.05, m = 0.1, c = 0.2 },
  { over = 3, up_to = 6, f = 0.05, m = 0.1, c = 0.3, v = 0.5 },
  { over = 6, up_to = 30, f = 0.1, m = 0.2, c = 0.5, v = 1 },
  { over = 30, up_to = 120, f = 0.15, m = 0.3, c = 0.8, v = 1.5 },
  { over = 120, up_to = 400, f = 0.2, m = 0.5, c = 1.2, v = 2.5 },
  { over = 400, up_to = 1000, f = 0.3, m = 0.8, c = 2, v = 4 },
  { over = 1000, up_to = 2000, f = 0.5, m = 1.2, c = 3, v = 6 },
  { over = 2000, up_to = 4000, m = 2, c = 4, v = 8 },
}

broken_edges = {
  { over = 0.5, up_to = 3, f = 0.2, m = 0.2, c = 0.4, v = 0.4 },
  { over = 3, up_to = 6, f = 0.5, m = 0.5, c = 1, v = 1 },
  { over = 6, f = 1, m = 1, c = 2, v = 2 },
}

angular = {
  { over = 0, up_to = 10, f = 60, m = 60, c = 90, v = 180 },
  { over = 10, up_to = 50, f = 30, m = 30, c = 60, v = 120 },
  { over = 50, up_to = 120, f = 20, m = 20, c = 30, v = 60 },
  { over = 120, up_to = 400, f = 10, m = 10, c = 15, v = 30 },
  { over = 400, f = 5, m = 5, c = 10, v = 20 },
}

straightness_flatness = {
  { over = 0, up_to = 10, h = 0.02, k = 0.05, l = 0.1 },
  { over = 10, up_to = 30, h = 0.05, k = 0.1, l = 0.2 },
  { over = 30, up_to = 100, h = 0.1, k = 0.2, l = 0.4 },
  { over = 100, up_to = 300, h = 0.2, k = 0.4, l = 0.8 },
  { over = 300, up_to = 1000, h = 0.3, k = 0.6, l = 1.2 },
  { over = 1000, up_to = 3000, h = 0.4, k = 0.8, l = 1.6 },
}

perpendicularity = {
  { over = 0, up_to = 100, h = 0.2, k = 0.4, l = 0.6 },
  { over = 100, up_to = 300, h = 0.3, k = 0.6, l = 1 },
  { over = 300, up_to = 1000, h = 0.4, k = 0.8, l = 1.5 },
  { over = 1000, up_to = 3000, h = 0.5, k = 1, l = 2 },
}

symmetry = {
  { over = 0, up_to = 100, h = 0.5, k = 0.6, l = 0.6 },
  { over = 100, up_to = 300, h = 0.5, k = 0.6, l = 1 },
  { over = 300, up_to = 1000, h = 0.5, k = 0.8, l = 1.5 },
  { over = 1000, up_to = 3000, h = 0.5, k = 1, l = 2 },
}

circular_run_out = {
  { h = 0.1, k = 0.2, l = 0.5 },
}
