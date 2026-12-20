--[[
  CADaster library: surface roughness Ra.
  Format: LuaML (Lua syntax as data, nothing is run): https://github.com/darkfrei/LuaML

  UNIT: every Ra in this file is in MICROMETRES (0.001 mm), as drawings state it.

  roughness_grades     the preferred Ra values; each is also an old roughness grade number
    grade   N1 to N12 (ISO 1302, now withdrawn; still found on older drawings)
    ra      the Ra of that grade. The twelve ra values of this table ARE the preferred
            series for drawings (each about twice the one before), so the series is not
            stored a second time. One handbook chart continues the series downward with
            0.012; that value has no N grade and is left out.

  process_roughness    the Ra a manufacturing process typically reaches
    process          name of the process
    ra_min, ra_max   the range of the "average application" of the well-known chart
                     "surface roughness produced by common production methods"
                     (ASME B46.1 / Machinery's Handbook); with special care or under
                     poor conditions a process reaches finer or rougher values
    sources          2: two sources give exactly this range.  1: ONE source only (the
                     second source lumps several processes into one wider range, or does
                     not list the process); use these rows as a guide.
  The one detailed source marks chart cells by their upper Ra value; ra_min here is the
  lower edge of the last marked cell (the next smaller value of the series). This reading
  reproduces the second source in every row marked sources = 2.

  Nothing is computed. Verified with three sources: all twelve grades. Process rows as
  marked. Left out: the wider "less frequent application" ranges (one source), electrical
  discharge machining (the source marks its range ambiguously), Rz values (no fixed
  conversion from Ra exists).
  Sources and details: research-library-a.md.
]]

roughness_grades = {
  { grade = "N1", ra = 0.025 },
  { grade = "N2", ra = 0.05 },
  { grade = "N3", ra = 0.1 },
  { grade = "N4", ra = 0.2 },
  { grade = "N5", ra = 0.4 },
  { grade = "N6", ra = 0.8 },
  { grade = "N7", ra = 1.6 },
  { grade = "N8", ra = 3.2 },
  { grade = "N9", ra = 6.3 },
  { grade = "N10", ra = 12.5 },
  { grade = "N11", ra = 25 },
  { grade = "N12", ra = 50 },
}

process_roughness = {
  { process = "flame_cutting", ra_min = 12.5, ra_max = 25, sources = 2 },
  { process = "sand_casting", ra_min = 12.5, ra_max = 25, sources = 2 },
  { process = "hot_rolling", ra_min = 12.5, ra_max = 25, sources = 2 },
  { process = "forging", ra_min = 3.2, ra_max = 12.5, sources = 2 },
  { process = "sawing", ra_min = 1.6, ra_max = 25, sources = 2 },
  { process = "planing_shaping", ra_min = 1.6, ra_max = 12.5, sources = 1 },
  { process = "drilling", ra_min = 1.6, ra_max = 6.3, sources = 1 },
  { process = "milling", ra_min = 0.8, ra_max = 6.3, sources = 2 },
  { process = "turning_boring", ra_min = 0.4, ra_max = 6.3, sources = 2 },
  { process = "broaching", ra_min = 0.8, ra_max = 3.2, sources = 1 },
  { process = "reaming", ra_min = 0.8, ra_max = 3.2, sources = 1 },
  { process = "laser_cutting", ra_min = 0.8, ra_max = 6.3, sources = 2 },
  { process = "electron_beam_cutting", ra_min = 0.8, ra_max = 6.3, sources = 2 },
  { process = "investment_casting", ra_min = 1.6, ra_max = 3.2, sources = 1 },
  { process = "die_casting", ra_min = 0.8, ra_max = 1.6, sources = 1 },
  { process = "extruding", ra_min = 0.8, ra_max = 3.2, sources = 1 },
  { process = "cold_rolling_drawing", ra_min = 0.4, ra_max = 1.6, sources = 1 },
  { process = "barrel_finishing", ra_min = 0.2, ra_max = 0.8, sources = 2 },
  { process = "grinding", ra_min = 0.1, ra_max = 1.6, sources = 2 },
  { process = "honing", ra_min = 0.1, ra_max = 0.8, sources = 1 },
  { process = "polishing", ra_min = 0.1, ra_max = 0.4, sources = 1 },
  { process = "lapping", ra_min = 0.1, ra_max = 0.4, sources = 1 },
  { process = "superfinishing", ra_min = 0.025, ra_max = 0.2, sources = 2 },
}
