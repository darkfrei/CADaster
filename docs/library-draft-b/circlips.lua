--[[
  CADaster library: retaining rings DIN 471 (shafts) and DIN 472 (bores), normal type.
  Format: LuaML (Lua syntax as data, nothing is run): https://github.com/darkfrei/LuaML

  One row per nominal size, lengths in mm:
    standard           471 = ring for a shaft, 472 = ring for a bore
    size               the shaft or bore diameter (d1)
    ring_thickness     s
    groove_diameter    d2 (smaller than the shaft for 471, larger than the bore for 472)
    groove_width       m (tolerance H13)
    edge_distance_min  n, the smallest distance from the groove to the end of the shaft or bore

  Where the numbers come from: research-library-b.md (2026-12-20). The standards themselves
  were not read. Three tables: fasten.it, a supplier's data sheet (Westfield) and the
  FreeCAD Fasteners workbench. DIN 472: thickness and groove diameter in three, width and
  edge distance in two. DIN 471: each value in two.
  Where one of three differs the value of the other two is written: DIN 472 size 28 groove
  diameter, sizes 31 and 32 thickness, size 100 groove diameter.
  Left out: DIN 471 sizes 52 and 90 (the two sources for the groove diameter differ:
  49 / 49.5 and 85.5 / 86.5) and 92 (one source).
]]

circlips = {
  -- DIN 471, for shafts (external ring)
  { standard = 471, size = 8, ring_thickness = 0.8, groove_diameter = 7.6, groove_width = 0.9, edge_distance_min = 0.6 },
  { standard = 471, size = 9, ring_thickness = 1, groove_diameter = 8.6, groove_width = 1.1, edge_distance_min = 0.6 },
  { standard = 471, size = 10, ring_thickness = 1, groove_diameter = 9.6, groove_width = 1.1, edge_distance_min = 0.6 },
  { standard = 471, size = 11, ring_thickness = 1, groove_diameter = 10.5, groove_width = 1.1, edge_distance_min = 0.8 },
  { standard = 471, size = 12, ring_thickness = 1, groove_diameter = 11.5, groove_width = 1.1, edge_distance_min = 0.8 },
  { standard = 471, size = 13, ring_thickness = 1, groove_diameter = 12.4, groove_width = 1.1, edge_distance_min = 0.9 },
  { standard = 471, size = 14, ring_thickness = 1, groove_diameter = 13.4, groove_width = 1.1, edge_distance_min = 0.9 },
  { standard = 471, size = 15, ring_thickness = 1, groove_diameter = 14.3, groove_width = 1.1, edge_distance_min = 1.1 },
  { standard = 471, size = 16, ring_thickness = 1, groove_diameter = 15.2, groove_width = 1.1, edge_distance_min = 1.2 },
  { standard = 471, size = 17, ring_thickness = 1, groove_diameter = 16.2, groove_width = 1.1, edge_distance_min = 1.2 },
  { standard = 471, size = 18, ring_thickness = 1.2, groove_diameter = 17, groove_width = 1.3, edge_distance_min = 1.5 },
  { standard = 471, size = 19, ring_thickness = 1.2, groove_diameter = 18, groove_width = 1.3, edge_distance_min = 1.5 },
  { standard = 471, size = 20, ring_thickness = 1.2, groove_diameter = 19, groove_width = 1.3, edge_distance_min = 1.5 },
  { standard = 471, size = 21, ring_thickness = 1.2, groove_diameter = 20, groove_width = 1.3, edge_distance_min = 1.5 },
  { standard = 471, size = 22, ring_thickness = 1.2, groove_diameter = 21, groove_width = 1.3, edge_distance_min = 1.5 },
  { standard = 471, size = 24, ring_thickness = 1.2, groove_diameter = 22.9, groove_width = 1.3, edge_distance_min = 1.7 },
  { standard = 471, size = 25, ring_thickness = 1.2, groove_diameter = 23.9, groove_width = 1.3, edge_distance_min = 1.7 },
  { standard = 471, size = 26, ring_thickness = 1.2, groove_diameter = 24.9, groove_width = 1.3, edge_distance_min = 1.7 },
  { standard = 471, size = 28, ring_thickness = 1.5, groove_diameter = 26.6, groove_width = 1.6, edge_distance_min = 2.1 },
  { standard = 471, size = 29, ring_thickness = 1.5, groove_diameter = 27.6, groove_width = 1.6, edge_distance_min = 2.1 },
  { standard = 471, size = 30, ring_thickness = 1.5, groove_diameter = 28.6, groove_width = 1.6, edge_distance_min = 2.1 },
  { standard = 471, size = 32, ring_thickness = 1.5, groove_diameter = 30.3, groove_width = 1.6, edge_distance_min = 2.6 },
  { standard = 471, size = 34, ring_thickness = 1.5, groove_diameter = 32.3, groove_width = 1.6, edge_distance_min = 2.6 },
  { standard = 471, size = 35, ring_thickness = 1.5, groove_diameter = 33, groove_width = 1.6, edge_distance_min = 3 },
  { standard = 471, size = 36, ring_thickness = 1.75, groove_diameter = 34, groove_width = 1.85, edge_distance_min = 3 },
  { standard = 471, size = 38, ring_thickness = 1.75, groove_diameter = 36, groove_width = 1.85, edge_distance_min = 3 },
  { standard = 471, size = 40, ring_thickness = 1.75, groove_diameter = 37.5, groove_width = 1.85, edge_distance_min = 3.8 },
  { standard = 471, size = 42, ring_thickness = 1.75, groove_diameter = 39.5, groove_width = 1.85, edge_distance_min = 3.8 },
  { standard = 471, size = 45, ring_thickness = 1.75, groove_diameter = 42.5, groove_width = 1.85, edge_distance_min = 3.8 },
  { standard = 471, size = 48, ring_thickness = 1.75, groove_diameter = 45.5, groove_width = 1.85, edge_distance_min = 3.8 },
  { standard = 471, size = 50, ring_thickness = 2, groove_diameter = 47, groove_width = 2.15, edge_distance_min = 4.5 },
  { standard = 471, size = 55, ring_thickness = 2, groove_diameter = 52, groove_width = 2.15, edge_distance_min = 4.5 },
  { standard = 471, size = 56, ring_thickness = 2, groove_diameter = 53, groove_width = 2.15, edge_distance_min = 4.5 },
  { standard = 471, size = 58, ring_thickness = 2, groove_diameter = 55, groove_width = 2.15, edge_distance_min = 4.5 },
  { standard = 471, size = 60, ring_thickness = 2, groove_diameter = 57, groove_width = 2.15, edge_distance_min = 4.5 },
  { standard = 471, size = 62, ring_thickness = 2, groove_diameter = 59, groove_width = 2.15, edge_distance_min = 4.5 },
  { standard = 471, size = 63, ring_thickness = 2, groove_diameter = 60, groove_width = 2.15, edge_distance_min = 4.5 },
  { standard = 471, size = 65, ring_thickness = 2.5, groove_diameter = 62, groove_width = 2.65, edge_distance_min = 4.5 },
  { standard = 471, size = 68, ring_thickness = 2.5, groove_diameter = 65, groove_width = 2.65, edge_distance_min = 4.5 },
  { standard = 471, size = 70, ring_thickness = 2.5, groove_diameter = 67, groove_width = 2.65, edge_distance_min = 4.5 },
  { standard = 471, size = 72, ring_thickness = 2.5, groove_diameter = 69, groove_width = 2.65, edge_distance_min = 4.5 },
  { standard = 471, size = 75, ring_thickness = 2.5, groove_diameter = 72, groove_width = 2.65, edge_distance_min = 4.5 },
  { standard = 471, size = 78, ring_thickness = 2.5, groove_diameter = 75, groove_width = 2.65, edge_distance_min = 4.5 },
  { standard = 471, size = 80, ring_thickness = 2.5, groove_diameter = 76.5, groove_width = 2.65, edge_distance_min = 5.3 },
  { standard = 471, size = 82, ring_thickness = 2.5, groove_diameter = 78.5, groove_width = 2.65, edge_distance_min = 5.3 },
  { standard = 471, size = 85, ring_thickness = 3, groove_diameter = 81.5, groove_width = 3.15, edge_distance_min = 5.3 },
  { standard = 471, size = 88, ring_thickness = 3, groove_diameter = 84.5, groove_width = 3.15, edge_distance_min = 5.3 },
  { standard = 471, size = 95, ring_thickness = 3, groove_diameter = 91.5, groove_width = 3.15, edge_distance_min = 5.3 },
  { standard = 471, size = 100, ring_thickness = 3, groove_diameter = 96.5, groove_width = 3.15, edge_distance_min = 5.3 },
  -- DIN 472, for bores (internal ring)
  { standard = 472, size = 8, ring_thickness = 0.8, groove_diameter = 8.4, groove_width = 0.9, edge_distance_min = 0.6 },
  { standard = 472, size = 9, ring_thickness = 0.8, groove_diameter = 9.4, groove_width = 0.9, edge_distance_min = 0.6 },
  { standard = 472, size = 10, ring_thickness = 1, groove_diameter = 10.4, groove_width = 1.1, edge_distance_min = 0.6 },
  { standard = 472, size = 11, ring_thickness = 1, groove_diameter = 11.4, groove_width = 1.1, edge_distance_min = 0.6 },
  { standard = 472, size = 12, ring_thickness = 1, groove_diameter = 12.5, groove_width = 1.1, edge_distance_min = 0.8 },
  { standard = 472, size = 13, ring_thickness = 1, groove_diameter = 13.6, groove_width = 1.1, edge_distance_min = 0.9 },
  { standard = 472, size = 14, ring_thickness = 1, groove_diameter = 14.6, groove_width = 1.1, edge_distance_min = 0.9 },
  { standard = 472, size = 15, ring_thickness = 1, groove_diameter = 15.7, groove_width = 1.1, edge_distance_min = 1.1 },
  { standard = 472, size = 16, ring_thickness = 1, groove_diameter = 16.8, groove_width = 1.1, edge_distance_min = 1.2 },
  { standard = 472, size = 17, ring_thickness = 1, groove_diameter = 17.8, groove_width = 1.1, edge_distance_min = 1.2 },
  { standard = 472, size = 18, ring_thickness = 1, groove_diameter = 19, groove_width = 1.1, edge_distance_min = 1.5 },
  { standard = 472, size = 19, ring_thickness = 1, groove_diameter = 20, groove_width = 1.1, edge_distance_min = 1.5 },
  { standard = 472, size = 20, ring_thickness = 1, groove_diameter = 21, groove_width = 1.1, edge_distance_min = 1.5 },
  { standard = 472, size = 21, ring_thickness = 1, groove_diameter = 22, groove_width = 1.1, edge_distance_min = 1.5 },
  { standard = 472, size = 22, ring_thickness = 1, groove_diameter = 23, groove_width = 1.1, edge_distance_min = 1.5 },
  { standard = 472, size = 24, ring_thickness = 1.2, groove_diameter = 25.2, groove_width = 1.3, edge_distance_min = 1.8 },
  { standard = 472, size = 25, ring_thickness = 1.2, groove_diameter = 26.2, groove_width = 1.3, edge_distance_min = 1.8 },
  { standard = 472, size = 26, ring_thickness = 1.2, groove_diameter = 27.2, groove_width = 1.3, edge_distance_min = 1.8 },
  { standard = 472, size = 28, ring_thickness = 1.2, groove_diameter = 29.4, groove_width = 1.3, edge_distance_min = 2.1 },
  { standard = 472, size = 30, ring_thickness = 1.2, groove_diameter = 31.4, groove_width = 1.3, edge_distance_min = 2.1 },
  { standard = 472, size = 31, ring_thickness = 1.2, groove_diameter = 32.7, groove_width = 1.3, edge_distance_min = 2.6 },
  { standard = 472, size = 32, ring_thickness = 1.2, groove_diameter = 33.7, groove_width = 1.3, edge_distance_min = 2.6 },
  { standard = 472, size = 34, ring_thickness = 1.5, groove_diameter = 35.7, groove_width = 1.6, edge_distance_min = 2.6 },
  { standard = 472, size = 35, ring_thickness = 1.5, groove_diameter = 37, groove_width = 1.6, edge_distance_min = 3 },
  { standard = 472, size = 36, ring_thickness = 1.5, groove_diameter = 38, groove_width = 1.6, edge_distance_min = 3 },
  { standard = 472, size = 37, ring_thickness = 1.5, groove_diameter = 39, groove_width = 1.6, edge_distance_min = 3 },
  { standard = 472, size = 38, ring_thickness = 1.5, groove_diameter = 40, groove_width = 1.6, edge_distance_min = 3 },
  { standard = 472, size = 40, ring_thickness = 1.75, groove_diameter = 42.5, groove_width = 1.85, edge_distance_min = 3.8 },
  { standard = 472, size = 42, ring_thickness = 1.75, groove_diameter = 44.5, groove_width = 1.85, edge_distance_min = 3.8 },
  { standard = 472, size = 45, ring_thickness = 1.75, groove_diameter = 47.5, groove_width = 1.85, edge_distance_min = 3.8 },
  { standard = 472, size = 47, ring_thickness = 1.75, groove_diameter = 49.5, groove_width = 1.85, edge_distance_min = 3.8 },
  { standard = 472, size = 48, ring_thickness = 1.75, groove_diameter = 50.5, groove_width = 1.85, edge_distance_min = 3.8 },
  { standard = 472, size = 50, ring_thickness = 2, groove_diameter = 53, groove_width = 2.15, edge_distance_min = 4.5 },
  { standard = 472, size = 52, ring_thickness = 2, groove_diameter = 55, groove_width = 2.15, edge_distance_min = 4.5 },
  { standard = 472, size = 55, ring_thickness = 2, groove_diameter = 58, groove_width = 2.15, edge_distance_min = 4.5 },
  { standard = 472, size = 56, ring_thickness = 2, groove_diameter = 59, groove_width = 2.15, edge_distance_min = 4.5 },
  { standard = 472, size = 58, ring_thickness = 2, groove_diameter = 61, groove_width = 2.15, edge_distance_min = 4.5 },
  { standard = 472, size = 60, ring_thickness = 2, groove_diameter = 63, groove_width = 2.15, edge_distance_min = 4.5 },
  { standard = 472, size = 62, ring_thickness = 2, groove_diameter = 65, groove_width = 2.15, edge_distance_min = 4.5 },
  { standard = 472, size = 63, ring_thickness = 2, groove_diameter = 66, groove_width = 2.15, edge_distance_min = 4.5 },
  { standard = 472, size = 65, ring_thickness = 2.5, groove_diameter = 68, groove_width = 2.65, edge_distance_min = 4.5 },
  { standard = 472, size = 68, ring_thickness = 2.5, groove_diameter = 71, groove_width = 2.65, edge_distance_min = 4.5 },
  { standard = 472, size = 70, ring_thickness = 2.5, groove_diameter = 73, groove_width = 2.65, edge_distance_min = 4.5 },
  { standard = 472, size = 72, ring_thickness = 2.5, groove_diameter = 75, groove_width = 2.65, edge_distance_min = 4.5 },
  { standard = 472, size = 75, ring_thickness = 2.5, groove_diameter = 78, groove_width = 2.65, edge_distance_min = 4.5 },
  { standard = 472, size = 78, ring_thickness = 2.5, groove_diameter = 81, groove_width = 2.65, edge_distance_min = 4.5 },
  { standard = 472, size = 80, ring_thickness = 2.5, groove_diameter = 83.5, groove_width = 2.65, edge_distance_min = 5.3 },
  { standard = 472, size = 82, ring_thickness = 2.5, groove_diameter = 85.5, groove_width = 2.65, edge_distance_min = 5.3 },
  { standard = 472, size = 85, ring_thickness = 3, groove_diameter = 88.5, groove_width = 3.15, edge_distance_min = 5.3 },
  { standard = 472, size = 88, ring_thickness = 3, groove_diameter = 91.5, groove_width = 3.15, edge_distance_min = 5.3 },
  { standard = 472, size = 90, ring_thickness = 3, groove_diameter = 93.5, groove_width = 3.15, edge_distance_min = 5.3 },
  { standard = 472, size = 92, ring_thickness = 3, groove_diameter = 95.5, groove_width = 3.15, edge_distance_min = 5.3 },
  { standard = 472, size = 95, ring_thickness = 3, groove_diameter = 98.5, groove_width = 3.15, edge_distance_min = 5.3 },
  { standard = 472, size = 98, ring_thickness = 3, groove_diameter = 101.5, groove_width = 3.15, edge_distance_min = 5.3 },
  { standard = 472, size = 100, ring_thickness = 3, groove_diameter = 103.5, groove_width = 3.15, edge_distance_min = 5.3 },
}
