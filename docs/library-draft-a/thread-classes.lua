--[[
  CADaster library: tolerance classes of ISO metric threads (ISO 965-1).
  Format: LuaML (Lua syntax as data, nothing is run): https://github.com/darkfrei/LuaML

  A class is a grade number (the size of the tolerance; larger = wider) and a position
  letter (where the tolerance lies against the basic profile): 6H, 6g. Capital letters are
  nut (internal) threads, small letters bolt (external) threads. Two parts, as in 5g6g,
  mean: first the class of the pitch diameter, then the class of the crest diameter
  (major diameter of a bolt, minor diameter of a nut); one part, as in 6g, means both.

  thread_tolerance_positions   the position letters
    letter, thread ("internal" | "external"), deviation ("zero" | "positive" | "negative"),
    use: plain words, ours
    (ISO 965-1:2013 also lists a, b, c, d for external threads; they are left out, see below.)

  thread_tolerance_grades      which grade numbers exist for which diameter
    diameter, symbol, grades

  thread_fundamental_deviations  one row per pitch, mm
    pitch
    g_internal   EI of position G (lower deviation of the nut thread, positive)
    e, f, g      es of the positions e, f, g (upper deviation of the bolt thread, negative)
    A position that does not exist for a pitch is left out (e below 0.5, f below 0.35).
    Positions H and h have the deviation 0 for every pitch, so 6H needs no number from this
    table and 6g needs only the column g. The standard prints these numbers in micrometres;
    here they are in mm like every length of the library.

  thread_classes               the classes the standard recommends
    name, thread, qualities: in which tolerance quality (fine, medium, coarse) the class
    appears; grade 6 is the medium quality at a normal length of engagement, lower grades
    serve the fine quality or a short engagement, higher grades the coarse quality or a
    long engagement. use: plain words, ours, only where a source says it.

  Verified with two sources: all 24 rows of the fundamental deviations (G, e, f, g); the
  position letters; the grades; 6H / 6g as the default.
  One publisher only (two catalogue pages of the same maker): the list of recommended
  classes and their qualities. One source only: the use notes of 6G, 6e, 6f, 6h.
  LEFT OUT because not verified: which class belongs to which length of engagement (S, N, L)
  and which classes are first choice; the tolerance tables TD1, TD2, Td, Td2 (the widths of
  the grades), without which limits of size cannot be computed; the positions a, b, c, d.
  Sources and details: research-library-a.md.
]]

thread_tolerance_positions = {
  { letter = "G", thread = "internal", deviation = "positive", use = "allowance above the basic profile, for example for a thick coating" },
  { letter = "H", thread = "internal", deviation = "zero", use = "no allowance; the usual nut thread" },
  { letter = "e", thread = "external", deviation = "negative", use = "large allowance below the basic profile, for a coating" },
  { letter = "f", thread = "external", deviation = "negative", use = "medium allowance, for a coating" },
  { letter = "g", thread = "external", deviation = "negative", use = "small allowance; the usual bolt thread" },
  { letter = "h", thread = "external", deviation = "zero", use = "no allowance; also the limit a coated thread must not exceed" },
}

thread_tolerance_grades = {
  { diameter = "minor_diameter_internal", symbol = "D1", grades = { 4, 5, 6, 7, 8 } },
  { diameter = "pitch_diameter_internal", symbol = "D2", grades = { 4, 5, 6, 7, 8 } },
  { diameter = "major_diameter_external", symbol = "d", grades = { 4, 6, 8 } },
  { diameter = "pitch_diameter_external", symbol = "d2", grades = { 3, 4, 5, 6, 7, 8, 9 } },
}

thread_fundamental_deviations = {
  { pitch = 0.2, g_internal = 0.017, g = -0.017 },
  { pitch = 0.25, g_internal = 0.018, g = -0.018 },
  { pitch = 0.3, g_internal = 0.018, g = -0.018 },
  { pitch = 0.35, g_internal = 0.019, f = -0.034, g = -0.019 },
  { pitch = 0.4, g_internal = 0.019, f = -0.034, g = -0.019 },
  { pitch = 0.45, g_internal = 0.02, f = -0.035, g = -0.02 },
  { pitch = 0.5, g_internal = 0.02, e = -0.05, f = -0.036, g = -0.02 },
  { pitch = 0.6, g_internal = 0.021, e = -0.053, f = -0.036, g = -0.021 },
  { pitch = 0.7, g_internal = 0.022, e = -0.056, f = -0.038, g = -0.022 },
  { pitch = 0.75, g_internal = 0.022, e = -0.056, f = -0.038, g = -0.022 },
  { pitch = 0.8, g_internal = 0.024, e = -0.06, f = -0.038, g = -0.024 },
  { pitch = 1, g_internal = 0.026, e = -0.06, f = -0.04, g = -0.026 },
  { pitch = 1.25, g_internal = 0.028, e = -0.063, f = -0.042, g = -0.028 },
  { pitch = 1.5, g_internal = 0.032, e = -0.067, f = -0.045, g = -0.032 },
  { pitch = 1.75, g_internal = 0.034, e = -0.071, f = -0.048, g = -0.034 },
  { pitch = 2, g_internal = 0.038, e = -0.071, f = -0.052, g = -0.038 },
  { pitch = 2.5, g_internal = 0.042, e = -0.08, f = -0.058, g = -0.042 },
  { pitch = 3, g_internal = 0.048, e = -0.085, f = -0.063, g = -0.048 },
  { pitch = 3.5, g_internal = 0.053, e = -0.09, f = -0.07, g = -0.053 },
  { pitch = 4, g_internal = 0.06, e = -0.095, f = -0.075, g = -0.06 },
  { pitch = 4.5, g_internal = 0.063, e = -0.1, f = -0.08, g = -0.063 },
  { pitch = 5, g_internal = 0.071, e = -0.106, f = -0.085, g = -0.071 },
  { pitch = 5.5, g_internal = 0.075, e = -0.112, f = -0.09, g = -0.075 },
  { pitch = 6, g_internal = 0.08, e = -0.118, f = -0.095, g = -0.08 },
}

thread_classes = {
  { name = "4H", thread = "internal", qualities = { "fine" } },
  { name = "5H", thread = "internal", qualities = { "fine", "medium" } },
  { name = "6H", thread = "internal", qualities = { "fine", "medium" }, use = "the default nut thread: medium quality, normal length of engagement; applies when a drawing states no class" },
  { name = "7H", thread = "internal", qualities = { "medium", "coarse" } },
  { name = "8H", thread = "internal", qualities = { "coarse" } },
  { name = "5G", thread = "internal", qualities = { "medium" } },
  { name = "6G", thread = "internal", qualities = { "medium" }, use = "nut thread with allowance for a thicker coating" },
  { name = "7G", thread = "internal", qualities = { "medium", "coarse" } },
  { name = "8G", thread = "internal", qualities = { "coarse" } },
  { name = "3h4h", thread = "external", qualities = { "fine" } },
  { name = "4h", thread = "external", qualities = { "fine" } },
  { name = "5h4h", thread = "external", qualities = { "fine" } },
  { name = "4g", thread = "external", qualities = { "fine" } },
  { name = "5g4g", thread = "external", qualities = { "fine" } },
  { name = "5h6h", thread = "external", qualities = { "medium" } },
  { name = "6h", thread = "external", qualities = { "medium" }, use = "bolt thread without allowance" },
  { name = "7h6h", thread = "external", qualities = { "medium" } },
  { name = "5g6g", thread = "external", qualities = { "medium" } },
  { name = "6g", thread = "external", qualities = { "medium" }, use = "the default bolt thread: medium quality, normal length of engagement; applies when a drawing states no class" },
  { name = "7g6g", thread = "external", qualities = { "medium" } },
  { name = "6f", thread = "external", qualities = { "medium" }, use = "bolt thread with allowance for a coating" },
  { name = "6e", thread = "external", qualities = { "medium" }, use = "bolt thread with a larger allowance for a coating" },
  { name = "7e6e", thread = "external", qualities = { "medium" } },
  { name = "8g", thread = "external", qualities = { "coarse" } },
  { name = "9g8g", thread = "external", qualities = { "coarse" } },
  { name = "8e", thread = "external", qualities = { "coarse" } },
  { name = "9e8e", thread = "external", qualities = { "coarse" } },
}
