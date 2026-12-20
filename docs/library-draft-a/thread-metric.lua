--[[
  CADaster library: ISO metric threads M1.6 to M64, coarse and fine pitches.
  Format: LuaML (Lua syntax as data, nothing is run): https://github.com/darkfrei/LuaML

  One row per thread (diameter and pitch together), all numbers in mm.
    name       the designation, for example "M20x2.5"; other files refer to a thread by
               this name (or by diameter for the coarse thread)
    diameter   nominal (major) diameter d = D
    pitch      P
    series     "coarse": the coarse pitch of ISO 261 / ISO 262 for this diameter.
               "fine": the fine pitch that ISO 262 selects for this diameter (the larger one
               when it selects two). "extra_fine": the second, smaller fine pitch of ISO 262.
               ISO itself only says "coarse pitch" and "fine pitch"; "extra_fine" is a label
               of this file for the second fine pitch, not a term of the standard.
    tap_drill  the usual tapping drill for a 6H thread: diameter - pitch. That is always a
               multiple of 0.05 mm and drill tables print it unchanged, except four values
               ending in .25 / .75 which they print as the 0.1 mm drill: M8x1.25 6.75 -> 6.8,
               M12x1.75 10.25 -> 10.2, M10x1.25 8.75 -> 8.8, M12x1.25 10.75 -> 10.8.
               (Some tables keep 6.75, 10.25, 8.75, 10.75; both are in use.)
    minor_diameter_internal  D1, basic minor diameter of the nut thread
    pitch_diameter           d2 = D2
    minor_diameter_external  d3, root of the bolt thread with the root radius R = H/6
                             (the design profile of DIN 13 / ISO 965-1, not the flat basic
                             profile, which would repeat D1)

  COMPUTED, not looked up (rounded to 0.001 mm), from the ISO 68-1 basic profile:
    H  = sqrt(3)/2 * P                         height of the fundamental triangle
    d2 = D2 = d - 2 * 3/8 * H  = d - 0.649519 * P
    D1 = d1 = d - 2 * 5/8 * H  = d - 1.082532 * P
    d3 =      d - 2 * 17/24 * H = d - 1.226869 * P   (DIN 13-1; 17/24 H = 5/8 H + H/12)

  Looked up: which diameters and pitches exist (ISO 261 / 262, first and second choice
  diameters; third-choice diameters and M2.2, M4.5 are left out), and the tap drills.
  Not verified against a second source (they all equal diameter - pitch and stand in one
  drill table): tap_drill of M1.6x0.2, M1.8x0.2, M8x0.75, M10x1, M42x3, M45x3, M48x3, M60x4,
  M64x4; for M12x1.25 one table prints 10.8 and one 10.75.
  Sources and details: research-library-a.md.
]]

threads = {
  { name = "M1.6x0.35", diameter = 1.6, pitch = 0.35, series = "coarse", tap_drill = 1.25, minor_diameter_internal = 1.221, pitch_diameter = 1.373, minor_diameter_external = 1.171 },
  { name = "M1.8x0.35", diameter = 1.8, pitch = 0.35, series = "coarse", tap_drill = 1.45, minor_diameter_internal = 1.421, pitch_diameter = 1.573, minor_diameter_external = 1.371 },
  { name = "M2x0.4", diameter = 2, pitch = 0.4, series = "coarse", tap_drill = 1.6, minor_diameter_internal = 1.567, pitch_diameter = 1.74, minor_diameter_external = 1.509 },
  { name = "M2.5x0.45", diameter = 2.5, pitch = 0.45, series = "coarse", tap_drill = 2.05, minor_diameter_internal = 2.013, pitch_diameter = 2.208, minor_diameter_external = 1.948 },
  { name = "M3x0.5", diameter = 3, pitch = 0.5, series = "coarse", tap_drill = 2.5, minor_diameter_internal = 2.459, pitch_diameter = 2.675, minor_diameter_external = 2.387 },
  { name = "M3.5x0.6", diameter = 3.5, pitch = 0.6, series = "coarse", tap_drill = 2.9, minor_diameter_internal = 2.85, pitch_diameter = 3.11, minor_diameter_external = 2.764 },
  { name = "M4x0.7", diameter = 4, pitch = 0.7, series = "coarse", tap_drill = 3.3, minor_diameter_internal = 3.242, pitch_diameter = 3.545, minor_diameter_external = 3.141 },
  { name = "M5x0.8", diameter = 5, pitch = 0.8, series = "coarse", tap_drill = 4.2, minor_diameter_internal = 4.134, pitch_diameter = 4.48, minor_diameter_external = 4.019 },
  { name = "M6x1", diameter = 6, pitch = 1, series = "coarse", tap_drill = 5, minor_diameter_internal = 4.917, pitch_diameter = 5.35, minor_diameter_external = 4.773 },
  { name = "M7x1", diameter = 7, pitch = 1, series = "coarse", tap_drill = 6, minor_diameter_internal = 5.917, pitch_diameter = 6.35, minor_diameter_external = 5.773 },
  { name = "M8x1.25", diameter = 8, pitch = 1.25, series = "coarse", tap_drill = 6.8, minor_diameter_internal = 6.647, pitch_diameter = 7.188, minor_diameter_external = 6.466 },
  { name = "M10x1.5", diameter = 10, pitch = 1.5, series = "coarse", tap_drill = 8.5, minor_diameter_internal = 8.376, pitch_diameter = 9.026, minor_diameter_external = 8.16 },
  { name = "M12x1.75", diameter = 12, pitch = 1.75, series = "coarse", tap_drill = 10.2, minor_diameter_internal = 10.106, pitch_diameter = 10.863, minor_diameter_external = 9.853 },
  { name = "M14x2", diameter = 14, pitch = 2, series = "coarse", tap_drill = 12, minor_diameter_internal = 11.835, pitch_diameter = 12.701, minor_diameter_external = 11.546 },
  { name = "M16x2", diameter = 16, pitch = 2, series = "coarse", tap_drill = 14, minor_diameter_internal = 13.835, pitch_diameter = 14.701, minor_diameter_external = 13.546 },
  { name = "M18x2.5", diameter = 18, pitch = 2.5, series = "coarse", tap_drill = 15.5, minor_diameter_internal = 15.294, pitch_diameter = 16.376, minor_diameter_external = 14.933 },
  { name = "M20x2.5", diameter = 20, pitch = 2.5, series = "coarse", tap_drill = 17.5, minor_diameter_internal = 17.294, pitch_diameter = 18.376, minor_diameter_external = 16.933 },
  { name = "M22x2.5", diameter = 22, pitch = 2.5, series = "coarse", tap_drill = 19.5, minor_diameter_internal = 19.294, pitch_diameter = 20.376, minor_diameter_external = 18.933 },
  { name = "M24x3", diameter = 24, pitch = 3, series = "coarse", tap_drill = 21, minor_diameter_internal = 20.752, pitch_diameter = 22.051, minor_diameter_external = 20.319 },
  { name = "M27x3", diameter = 27, pitch = 3, series = "coarse", tap_drill = 24, minor_diameter_internal = 23.752, pitch_diameter = 25.051, minor_diameter_external = 23.319 },
  { name = "M30x3.5", diameter = 30, pitch = 3.5, series = "coarse", tap_drill = 26.5, minor_diameter_internal = 26.211, pitch_diameter = 27.727, minor_diameter_external = 25.706 },
  { name = "M33x3.5", diameter = 33, pitch = 3.5, series = "coarse", tap_drill = 29.5, minor_diameter_internal = 29.211, pitch_diameter = 30.727, minor_diameter_external = 28.706 },
  { name = "M36x4", diameter = 36, pitch = 4, series = "coarse", tap_drill = 32, minor_diameter_internal = 31.67, pitch_diameter = 33.402, minor_diameter_external = 31.093 },
  { name = "M39x4", diameter = 39, pitch = 4, series = "coarse", tap_drill = 35, minor_diameter_internal = 34.67, pitch_diameter = 36.402, minor_diameter_external = 34.093 },
  { name = "M42x4.5", diameter = 42, pitch = 4.5, series = "coarse", tap_drill = 37.5, minor_diameter_internal = 37.129, pitch_diameter = 39.077, minor_diameter_external = 36.479 },
  { name = "M45x4.5", diameter = 45, pitch = 4.5, series = "coarse", tap_drill = 40.5, minor_diameter_internal = 40.129, pitch_diameter = 42.077, minor_diameter_external = 39.479 },
  { name = "M48x5", diameter = 48, pitch = 5, series = "coarse", tap_drill = 43, minor_diameter_internal = 42.587, pitch_diameter = 44.752, minor_diameter_external = 41.866 },
  { name = "M52x5", diameter = 52, pitch = 5, series = "coarse", tap_drill = 47, minor_diameter_internal = 46.587, pitch_diameter = 48.752, minor_diameter_external = 45.866 },
  { name = "M56x5.5", diameter = 56, pitch = 5.5, series = "coarse", tap_drill = 50.5, minor_diameter_internal = 50.046, pitch_diameter = 52.428, minor_diameter_external = 49.252 },
  { name = "M60x5.5", diameter = 60, pitch = 5.5, series = "coarse", tap_drill = 54.5, minor_diameter_internal = 54.046, pitch_diameter = 56.428, minor_diameter_external = 53.252 },
  { name = "M64x6", diameter = 64, pitch = 6, series = "coarse", tap_drill = 58, minor_diameter_internal = 57.505, pitch_diameter = 60.103, minor_diameter_external = 56.639 },
  { name = "M1.6x0.2", diameter = 1.6, pitch = 0.2, series = "fine", tap_drill = 1.4, minor_diameter_internal = 1.383, pitch_diameter = 1.47, minor_diameter_external = 1.355 },
  { name = "M1.8x0.2", diameter = 1.8, pitch = 0.2, series = "fine", tap_drill = 1.6, minor_diameter_internal = 1.583, pitch_diameter = 1.67, minor_diameter_external = 1.555 },
  { name = "M2x0.25", diameter = 2, pitch = 0.25, series = "fine", tap_drill = 1.75, minor_diameter_internal = 1.729, pitch_diameter = 1.838, minor_diameter_external = 1.693 },
  { name = "M2.5x0.35", diameter = 2.5, pitch = 0.35, series = "fine", tap_drill = 2.15, minor_diameter_internal = 2.121, pitch_diameter = 2.273, minor_diameter_external = 2.071 },
  { name = "M3x0.35", diameter = 3, pitch = 0.35, series = "fine", tap_drill = 2.65, minor_diameter_internal = 2.621, pitch_diameter = 2.773, minor_diameter_external = 2.571 },
  { name = "M3.5x0.35", diameter = 3.5, pitch = 0.35, series = "fine", tap_drill = 3.15, minor_diameter_internal = 3.121, pitch_diameter = 3.273, minor_diameter_external = 3.071 },
  { name = "M4x0.5", diameter = 4, pitch = 0.5, series = "fine", tap_drill = 3.5, minor_diameter_internal = 3.459, pitch_diameter = 3.675, minor_diameter_external = 3.387 },
  { name = "M5x0.5", diameter = 5, pitch = 0.5, series = "fine", tap_drill = 4.5, minor_diameter_internal = 4.459, pitch_diameter = 4.675, minor_diameter_external = 4.387 },
  { name = "M6x0.75", diameter = 6, pitch = 0.75, series = "fine", tap_drill = 5.25, minor_diameter_internal = 5.188, pitch_diameter = 5.513, minor_diameter_external = 5.08 },
  { name = "M7x0.75", diameter = 7, pitch = 0.75, series = "fine", tap_drill = 6.25, minor_diameter_internal = 6.188, pitch_diameter = 6.513, minor_diameter_external = 6.08 },
  { name = "M8x1", diameter = 8, pitch = 1, series = "fine", tap_drill = 7, minor_diameter_internal = 6.917, pitch_diameter = 7.35, minor_diameter_external = 6.773 },
  { name = "M10x1.25", diameter = 10, pitch = 1.25, series = "fine", tap_drill = 8.8, minor_diameter_internal = 8.647, pitch_diameter = 9.188, minor_diameter_external = 8.466 },
  { name = "M12x1.5", diameter = 12, pitch = 1.5, series = "fine", tap_drill = 10.5, minor_diameter_internal = 10.376, pitch_diameter = 11.026, minor_diameter_external = 10.16 },
  { name = "M14x1.5", diameter = 14, pitch = 1.5, series = "fine", tap_drill = 12.5, minor_diameter_internal = 12.376, pitch_diameter = 13.026, minor_diameter_external = 12.16 },
  { name = "M16x1.5", diameter = 16, pitch = 1.5, series = "fine", tap_drill = 14.5, minor_diameter_internal = 14.376, pitch_diameter = 15.026, minor_diameter_external = 14.16 },
  { name = "M18x2", diameter = 18, pitch = 2, series = "fine", tap_drill = 16, minor_diameter_internal = 15.835, pitch_diameter = 16.701, minor_diameter_external = 15.546 },
  { name = "M20x2", diameter = 20, pitch = 2, series = "fine", tap_drill = 18, minor_diameter_internal = 17.835, pitch_diameter = 18.701, minor_diameter_external = 17.546 },
  { name = "M22x2", diameter = 22, pitch = 2, series = "fine", tap_drill = 20, minor_diameter_internal = 19.835, pitch_diameter = 20.701, minor_diameter_external = 19.546 },
  { name = "M24x2", diameter = 24, pitch = 2, series = "fine", tap_drill = 22, minor_diameter_internal = 21.835, pitch_diameter = 22.701, minor_diameter_external = 21.546 },
  { name = "M27x2", diameter = 27, pitch = 2, series = "fine", tap_drill = 25, minor_diameter_internal = 24.835, pitch_diameter = 25.701, minor_diameter_external = 24.546 },
  { name = "M30x2", diameter = 30, pitch = 2, series = "fine", tap_drill = 28, minor_diameter_internal = 27.835, pitch_diameter = 28.701, minor_diameter_external = 27.546 },
  { name = "M33x2", diameter = 33, pitch = 2, series = "fine", tap_drill = 31, minor_diameter_internal = 30.835, pitch_diameter = 31.701, minor_diameter_external = 30.546 },
  { name = "M36x3", diameter = 36, pitch = 3, series = "fine", tap_drill = 33, minor_diameter_internal = 32.752, pitch_diameter = 34.051, minor_diameter_external = 32.319 },
  { name = "M39x3", diameter = 39, pitch = 3, series = "fine", tap_drill = 36, minor_diameter_internal = 35.752, pitch_diameter = 37.051, minor_diameter_external = 35.319 },
  { name = "M42x3", diameter = 42, pitch = 3, series = "fine", tap_drill = 39, minor_diameter_internal = 38.752, pitch_diameter = 40.051, minor_diameter_external = 38.319 },
  { name = "M45x3", diameter = 45, pitch = 3, series = "fine", tap_drill = 42, minor_diameter_internal = 41.752, pitch_diameter = 43.051, minor_diameter_external = 41.319 },
  { name = "M48x3", diameter = 48, pitch = 3, series = "fine", tap_drill = 45, minor_diameter_internal = 44.752, pitch_diameter = 46.051, minor_diameter_external = 44.319 },
  { name = "M52x4", diameter = 52, pitch = 4, series = "fine", tap_drill = 48, minor_diameter_internal = 47.67, pitch_diameter = 49.402, minor_diameter_external = 47.093 },
  { name = "M56x4", diameter = 56, pitch = 4, series = "fine", tap_drill = 52, minor_diameter_internal = 51.67, pitch_diameter = 53.402, minor_diameter_external = 51.093 },
  { name = "M60x4", diameter = 60, pitch = 4, series = "fine", tap_drill = 56, minor_diameter_internal = 55.67, pitch_diameter = 57.402, minor_diameter_external = 55.093 },
  { name = "M64x4", diameter = 64, pitch = 4, series = "fine", tap_drill = 60, minor_diameter_internal = 59.67, pitch_diameter = 61.402, minor_diameter_external = 59.093 },
  { name = "M8x0.75", diameter = 8, pitch = 0.75, series = "extra_fine", tap_drill = 7.25, minor_diameter_internal = 7.188, pitch_diameter = 7.513, minor_diameter_external = 7.08 },
  { name = "M10x1", diameter = 10, pitch = 1, series = "extra_fine", tap_drill = 9, minor_diameter_internal = 8.917, pitch_diameter = 9.35, minor_diameter_external = 8.773 },
  { name = "M12x1.25", diameter = 12, pitch = 1.25, series = "extra_fine", tap_drill = 10.8, minor_diameter_internal = 10.647, pitch_diameter = 11.188, minor_diameter_external = 10.466 },
  { name = "M18x1.5", diameter = 18, pitch = 1.5, series = "extra_fine", tap_drill = 16.5, minor_diameter_internal = 16.376, pitch_diameter = 17.026, minor_diameter_external = 16.16 },
  { name = "M20x1.5", diameter = 20, pitch = 1.5, series = "extra_fine", tap_drill = 18.5, minor_diameter_internal = 18.376, pitch_diameter = 19.026, minor_diameter_external = 18.16 },
  { name = "M22x1.5", diameter = 22, pitch = 1.5, series = "extra_fine", tap_drill = 20.5, minor_diameter_internal = 20.376, pitch_diameter = 21.026, minor_diameter_external = 20.16 },
}
