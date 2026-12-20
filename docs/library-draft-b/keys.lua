--[[
  CADaster library: parallel keys and keyways, DIN 6885-1 / ISO 773.
  Format: LuaML (Lua syntax as data, nothing is run): https://github.com/darkfrei/LuaML

  Table "keys": one row per key cross-section, lengths in mm:
    width, height               the key (b x h)
    shaft_over, shaft_up_to     the shaft diameters the key belongs to (over ... up to)
    shaft_keyway_depth          t1, measured from the shaft surface
    hub_keyway_depth            t2, measured from the bore surface (key with back clearance)
    keyway_radius_min, _max     the radius in the corners of the keyway bottom
    length_min, length_max      the range of key lengths of this cross-section
  Table "key_lengths": the standard key lengths.
  Usual keyway width tolerance: P9 (tight) or N9 / JS9 (normal); the key is h9.

  Where the numbers come from: research-library-b.md (2026-12-20). The standards themselves
  were not read. Cross-section, shaft range and both depths: two tables agree (one of
  DIN 6885-1, one of BS 4235-1 = ISO 773), up to 14 x 9 also the bd_warehouse library.

  NOT verified, or one source only:
    - keyway_radius_min / _max: one source.
    - length_min / length_max: one source (read from a weight table).
    - key_lengths: 8 to 180 are also in a supplier's stock list; 6 and 200 to 400 are from
      one source, and it gives 315 and 355 where 320 and 360 were expected.
    - the tolerance classes in this header are from one source (P9, N9, JS9) and memory (h9).
]]

keys = {
  { width = 2, height = 2, shaft_over = 6, shaft_up_to = 8, shaft_keyway_depth = 1.2, hub_keyway_depth = 1, keyway_radius_min = 0.08, keyway_radius_max = 0.16, length_min = 6, length_max = 20 },
  { width = 3, height = 3, shaft_over = 8, shaft_up_to = 10, shaft_keyway_depth = 1.8, hub_keyway_depth = 1.4, keyway_radius_min = 0.08, keyway_radius_max = 0.16, length_min = 6, length_max = 36 },
  { width = 4, height = 4, shaft_over = 10, shaft_up_to = 12, shaft_keyway_depth = 2.5, hub_keyway_depth = 1.8, keyway_radius_min = 0.08, keyway_radius_max = 0.16, length_min = 8, length_max = 45 },
  { width = 5, height = 5, shaft_over = 12, shaft_up_to = 17, shaft_keyway_depth = 3, hub_keyway_depth = 2.3, keyway_radius_min = 0.16, keyway_radius_max = 0.25, length_min = 10, length_max = 56 },
  { width = 6, height = 6, shaft_over = 17, shaft_up_to = 22, shaft_keyway_depth = 3.5, hub_keyway_depth = 2.8, keyway_radius_min = 0.16, keyway_radius_max = 0.25, length_min = 14, length_max = 70 },
  { width = 8, height = 7, shaft_over = 22, shaft_up_to = 30, shaft_keyway_depth = 4, hub_keyway_depth = 3.3, keyway_radius_min = 0.16, keyway_radius_max = 0.25, length_min = 18, length_max = 90 },
  { width = 10, height = 8, shaft_over = 30, shaft_up_to = 38, shaft_keyway_depth = 5, hub_keyway_depth = 3.3, keyway_radius_min = 0.25, keyway_radius_max = 0.4, length_min = 22, length_max = 110 },
  { width = 12, height = 8, shaft_over = 38, shaft_up_to = 44, shaft_keyway_depth = 5, hub_keyway_depth = 3.3, keyway_radius_min = 0.25, keyway_radius_max = 0.4, length_min = 28, length_max = 140 },
  { width = 14, height = 9, shaft_over = 44, shaft_up_to = 50, shaft_keyway_depth = 5.5, hub_keyway_depth = 3.8, keyway_radius_min = 0.25, keyway_radius_max = 0.4, length_min = 36, length_max = 160 },
  { width = 16, height = 10, shaft_over = 50, shaft_up_to = 58, shaft_keyway_depth = 6, hub_keyway_depth = 4.3, keyway_radius_min = 0.25, keyway_radius_max = 0.4, length_min = 45, length_max = 180 },
  { width = 18, height = 11, shaft_over = 58, shaft_up_to = 65, shaft_keyway_depth = 7, hub_keyway_depth = 4.4, keyway_radius_min = 0.25, keyway_radius_max = 0.4, length_min = 50, length_max = 200 },
  { width = 20, height = 12, shaft_over = 65, shaft_up_to = 75, shaft_keyway_depth = 7.5, hub_keyway_depth = 4.9, keyway_radius_min = 0.4, keyway_radius_max = 0.6, length_min = 63, length_max = 220 },
  { width = 22, height = 14, shaft_over = 75, shaft_up_to = 85, shaft_keyway_depth = 9, hub_keyway_depth = 5.4, keyway_radius_min = 0.4, keyway_radius_max = 0.6, length_min = 63, length_max = 250 },
  { width = 25, height = 14, shaft_over = 85, shaft_up_to = 95, shaft_keyway_depth = 9, hub_keyway_depth = 5.4, keyway_radius_min = 0.4, keyway_radius_max = 0.6, length_min = 70, length_max = 280 },
  { width = 28, height = 16, shaft_over = 95, shaft_up_to = 110, shaft_keyway_depth = 10, hub_keyway_depth = 6.4, keyway_radius_min = 0.4, keyway_radius_max = 0.6, length_min = 80, length_max = 315 },
  { width = 32, height = 18, shaft_over = 110, shaft_up_to = 130, shaft_keyway_depth = 11, hub_keyway_depth = 7.4, keyway_radius_min = 0.4, keyway_radius_max = 0.6, length_min = 90, length_max = 355 },
}

key_lengths = {
  6, 8, 10, 12, 14, 16, 18, 20, 22, 25, 28, 32, 36, 40, 45, 50, 56, 63, 70, 80, 90, 100, 110, 125, 140, 160, 180, 200, 220, 250, 280, 315, 355, 400
}
