--[[
  CADaster library: ISO 286 limits and fits, nominal sizes up to 500 mm.
  Format: LuaML (Lua syntax as data, nothing is run): https://github.com/darkfrei/LuaML

  UNIT: every tolerance and deviation in this file is in MICROMETRES (0.001 mm), as the
  standard prints them; only "over" and "up_to" (the nominal size range) are in mm.
  A range is "over" < size <= "up_to"; the first range starts at 0 and includes sizes up to 3.

  tolerance_grades     the standard tolerance (width of the tolerance zone) IT4 to IT13
    over, up_to, it4 ... it13
    (IT4 is included beyond IT5 to IT13 because the hole rule below needs it for grade 5.)

  shaft_deviations     the fundamental deviation of the shaft letters
    over, up_to; the ranges are the 13 main ranges with 30-50 ... 400-500 split in two or
    three, as the standard splits them for c, r and s (the other letters repeat in the parts)
    c, d, e, f, g   the UPPER deviation es (negative: the shaft is smaller than nominal);
                    the lower one is es - IT
    k, m, n, p, r, s   the LOWER deviation ei (positive); the upper one is ei + IT
    k   holds for the grades IT4 to IT7 only; for the other grades of k, ei = 0
        (k = 0 in the first row is a real value of the standard, not a missing one)
    h   is not a column: es = 0 for every size.  js is not a column: +IT/2 and -IT/2.
    A letter that is missing in a row is not verified there (see below), not zero.

  hole_letters         how a hole letter follows from the shaft table (nothing is stored twice)
    letter, shaft (the shaft column it is taken from), rule, grade_max, above
    rule "mirror":        EI = -es of the shaft letter (lower deviation of the hole, positive)
    rule "zero":          EI = 0 (H)
    rule "symmetric":     +IT/2 and -IT/2 (JS)
    rule "mirror_delta":  for grades up to grade_max and sizes over 3 mm the UPPER deviation
                          is ES = -ei + delta, delta = IT(grade) - IT(grade - 1) of the same
                          size range; for sizes up to 3 mm delta = 0. For K the shaft column
                          k is used as it stands (its IT4 to IT7 values).
                          above = "mirror": for grades above grade_max, ES = -ei (P8, P9).
                          K, M, N above grade 8 are NOT covered by this file (not verified).
    Examples, 18-30 mm: H7 = 0 / +21;  F8 = +20 / +53;  K7: ES = -2 + (21 - 13) = +6, EI = +6 - 21
    = -15;  N7: ES = -15 + 8 = -7;  P7: ES = -22 + 8 = -14;  M6: ES = -8 + (13 - 9) = -4.

  hole_exceptions      where the standard departs from the rule
    letter, grade, over, up_to, upper (ES in micrometres)

  fits                 recommended hole-basis fits
    name, hole, shaft, kind ("clearance" | "transition" | "interference"), use (ours)
    kind is the name the standards give the fit. Computed from the tables, H7/p6 has
    interference only above 18 mm: 3 to 18 mm it reaches exactly zero and up to 3 mm it can
    have 4 micrometres of clearance. H7/u6 (force fit) belongs to the usual list but is left
    out because the letter u is not in shaft_deviations.

  Nothing is computed in the tables. Verified with two independent sources: all of
  tolerance_grades; c, d, e, f, g, k, n, p in every range; m and r in every range (for the
  range up to 3 mm and for 400-500 the two sources are tables of the same Japanese standard
  from different publishers); s up to 250 mm in every range except those listed next.
  ONE source only: s 280-315 (+170), 355-400 (+208), 450-500 (+252).
  LEFT OUT because no source was found: s for 250-280, 315-355, 400-450.
  The hole rule was tested against published limits of F7, F8, G7, K6, K7, K8, M6, M7, M8,
  N6, N7, N8, P6, P7, P8, R7 from 3 to 500 mm (two sources to 400 mm); for sizes up to 3 mm
  only one source (K7, N7, P7) was found.
  Sources and details: research-library-a.md.
]]

tolerance_grades = {
  { over = 0, up_to = 3, it4 = 3, it5 = 4, it6 = 6, it7 = 10, it8 = 14, it9 = 25, it10 = 40, it11 = 60, it12 = 100, it13 = 140 },
  { over = 3, up_to = 6, it4 = 4, it5 = 5, it6 = 8, it7 = 12, it8 = 18, it9 = 30, it10 = 48, it11 = 75, it12 = 120, it13 = 180 },
  { over = 6, up_to = 10, it4 = 4, it5 = 6, it6 = 9, it7 = 15, it8 = 22, it9 = 36, it10 = 58, it11 = 90, it12 = 150, it13 = 220 },
  { over = 10, up_to = 18, it4 = 5, it5 = 8, it6 = 11, it7 = 18, it8 = 27, it9 = 43, it10 = 70, it11 = 110, it12 = 180, it13 = 270 },
  { over = 18, up_to = 30, it4 = 6, it5 = 9, it6 = 13, it7 = 21, it8 = 33, it9 = 52, it10 = 84, it11 = 130, it12 = 210, it13 = 330 },
  { over = 30, up_to = 50, it4 = 7, it5 = 11, it6 = 16, it7 = 25, it8 = 39, it9 = 62, it10 = 100, it11 = 160, it12 = 250, it13 = 390 },
  { over = 50, up_to = 80, it4 = 8, it5 = 13, it6 = 19, it7 = 30, it8 = 46, it9 = 74, it10 = 120, it11 = 190, it12 = 300, it13 = 460 },
  { over = 80, up_to = 120, it4 = 10, it5 = 15, it6 = 22, it7 = 35, it8 = 54, it9 = 87, it10 = 140, it11 = 220, it12 = 350, it13 = 540 },
  { over = 120, up_to = 180, it4 = 12, it5 = 18, it6 = 25, it7 = 40, it8 = 63, it9 = 100, it10 = 160, it11 = 250, it12 = 400, it13 = 630 },
  { over = 180, up_to = 250, it4 = 14, it5 = 20, it6 = 29, it7 = 46, it8 = 72, it9 = 115, it10 = 185, it11 = 290, it12 = 460, it13 = 720 },
  { over = 250, up_to = 315, it4 = 16, it5 = 23, it6 = 32, it7 = 52, it8 = 81, it9 = 130, it10 = 210, it11 = 320, it12 = 520, it13 = 810 },
  { over = 315, up_to = 400, it4 = 18, it5 = 25, it6 = 36, it7 = 57, it8 = 89, it9 = 140, it10 = 230, it11 = 360, it12 = 570, it13 = 890 },
  { over = 400, up_to = 500, it4 = 20, it5 = 27, it6 = 40, it7 = 63, it8 = 97, it9 = 155, it10 = 250, it11 = 400, it12 = 630, it13 = 970 },
}

shaft_deviations = {
  { over = 0, up_to = 3, c = -60, d = -20, e = -14, f = -6, g = -2, k = 0, m = 2, n = 4, p = 6, r = 10, s = 14 },
  { over = 3, up_to = 6, c = -70, d = -30, e = -20, f = -10, g = -4, k = 1, m = 4, n = 8, p = 12, r = 15, s = 19 },
  { over = 6, up_to = 10, c = -80, d = -40, e = -25, f = -13, g = -5, k = 1, m = 6, n = 10, p = 15, r = 19, s = 23 },
  { over = 10, up_to = 18, c = -95, d = -50, e = -32, f = -16, g = -6, k = 1, m = 7, n = 12, p = 18, r = 23, s = 28 },
  { over = 18, up_to = 30, c = -110, d = -65, e = -40, f = -20, g = -7, k = 2, m = 8, n = 15, p = 22, r = 28, s = 35 },
  { over = 30, up_to = 40, c = -120, d = -80, e = -50, f = -25, g = -9, k = 2, m = 9, n = 17, p = 26, r = 34, s = 43 },
  { over = 40, up_to = 50, c = -130, d = -80, e = -50, f = -25, g = -9, k = 2, m = 9, n = 17, p = 26, r = 34, s = 43 },
  { over = 50, up_to = 65, c = -140, d = -100, e = -60, f = -30, g = -10, k = 2, m = 11, n = 20, p = 32, r = 41, s = 53 },
  { over = 65, up_to = 80, c = -150, d = -100, e = -60, f = -30, g = -10, k = 2, m = 11, n = 20, p = 32, r = 43, s = 59 },
  { over = 80, up_to = 100, c = -170, d = -120, e = -72, f = -36, g = -12, k = 3, m = 13, n = 23, p = 37, r = 51, s = 71 },
  { over = 100, up_to = 120, c = -180, d = -120, e = -72, f = -36, g = -12, k = 3, m = 13, n = 23, p = 37, r = 54, s = 79 },
  { over = 120, up_to = 140, c = -200, d = -145, e = -85, f = -43, g = -14, k = 3, m = 15, n = 27, p = 43, r = 63, s = 92 },
  { over = 140, up_to = 160, c = -210, d = -145, e = -85, f = -43, g = -14, k = 3, m = 15, n = 27, p = 43, r = 65, s = 100 },
  { over = 160, up_to = 180, c = -230, d = -145, e = -85, f = -43, g = -14, k = 3, m = 15, n = 27, p = 43, r = 68, s = 108 },
  { over = 180, up_to = 200, c = -240, d = -170, e = -100, f = -50, g = -15, k = 4, m = 17, n = 31, p = 50, r = 77, s = 122 },
  { over = 200, up_to = 225, c = -260, d = -170, e = -100, f = -50, g = -15, k = 4, m = 17, n = 31, p = 50, r = 80, s = 130 },
  { over = 225, up_to = 250, c = -280, d = -170, e = -100, f = -50, g = -15, k = 4, m = 17, n = 31, p = 50, r = 84, s = 140 },
  { over = 250, up_to = 280, c = -300, d = -190, e = -110, f = -56, g = -17, k = 4, m = 20, n = 34, p = 56, r = 94 },
  { over = 280, up_to = 315, c = -330, d = -190, e = -110, f = -56, g = -17, k = 4, m = 20, n = 34, p = 56, r = 98, s = 170 },
  { over = 315, up_to = 355, c = -360, d = -210, e = -125, f = -62, g = -18, k = 4, m = 21, n = 37, p = 62, r = 108 },
  { over = 355, up_to = 400, c = -400, d = -210, e = -125, f = -62, g = -18, k = 4, m = 21, n = 37, p = 62, r = 114, s = 208 },
  { over = 400, up_to = 450, c = -440, d = -230, e = -135, f = -68, g = -20, k = 5, m = 23, n = 40, p = 68, r = 126 },
  { over = 450, up_to = 500, c = -480, d = -230, e = -135, f = -68, g = -20, k = 5, m = 23, n = 40, p = 68, r = 132, s = 252 },
}

hole_letters = {
  { letter = "C", shaft = "c", rule = "mirror" },
  { letter = "D", shaft = "d", rule = "mirror" },
  { letter = "E", shaft = "e", rule = "mirror" },
  { letter = "F", shaft = "f", rule = "mirror" },
  { letter = "G", shaft = "g", rule = "mirror" },
  { letter = "H", rule = "zero" },
  { letter = "JS", rule = "symmetric" },
  { letter = "K", shaft = "k", rule = "mirror_delta", grade_max = 8 },
  { letter = "M", shaft = "m", rule = "mirror_delta", grade_max = 8 },
  { letter = "N", shaft = "n", rule = "mirror_delta", grade_max = 8 },
  { letter = "P", shaft = "p", rule = "mirror_delta", grade_max = 7, above = "mirror" },
}

hole_exceptions = {
  { letter = "M", grade = 6, over = 250, up_to = 315, upper = -9 },
}

fits = {
  { name = "H11/c11", hole = "H11", shaft = "c11", kind = "clearance", use = "loose running: wide clearance, parts that need little accuracy" },
  { name = "H9/d9", hole = "H9", shaft = "d9", kind = "clearance", use = "free running: large clearance, high speed or large temperature changes" },
  { name = "H8/f7", hole = "H8", shaft = "f7", kind = "clearance", use = "close running: small clearance, accurate running at moderate speed" },
  { name = "H7/g6", hole = "H7", shaft = "g6", kind = "clearance", use = "sliding: parts move and turn freely and locate accurately, not for running" },
  { name = "H7/h6", hole = "H7", shaft = "h6", kind = "clearance", use = "locational clearance: snug, assembled by hand, clearance can be zero" },
  { name = "H7/k6", hole = "H7", shaft = "k6", kind = "transition", use = "locational transition: accurate location, light tapping to assemble" },
  { name = "H7/n6", hole = "H7", shaft = "n6", kind = "transition", use = "locational transition with more interference: pressed lightly" },
  { name = "H7/p6", hole = "H7", shaft = "p6", kind = "interference", use = "locational interference: pressed, located rigidly" },
  { name = "H7/s6", hole = "H7", shaft = "s6", kind = "interference", use = "medium drive: pressed with force or shrunk on, permanent" },
}
