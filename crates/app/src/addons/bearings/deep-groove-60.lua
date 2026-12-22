--[[
  CADaster library bearings: deep groove ball bearings, single row, dimension series 60,
  boundary dimensions of ISO 15 / DIN 625-1 (the standards themselves were not read).
  Sources: Koyo, Deep Groove Ball Bearings, pages 180 to 191 (aimsindustrial.com.au: all rows with r);
  MRC / SKF list, docs.rs-online.com/3dfa/0900766b8155d5af.pdf (all rows, no r); Miki Pulley, excerpt
  from JIS, mikipulley.co.jp (up to d = 75, with r); SKF values in github.com/gumyr/bd_warehouse
  (6000, 6200, 6300); NSK pages of 6020, 6200, 6220, 6320.
  The rows were typed first and compared by a script afterwards: no difference. (A table of igus
  gives 6314 as 140 x 33, the numbers of 6313: taken for a slip there.)
  Format: LuaML (Lua syntax as data, nothing is run): https://github.com/darkfrei/LuaML

  One table per bearing, lengths in mm:
    designation    the basic designation; the execution (open, 2Z, 2RS) is a word of the command
                   and changes only the look and the name
    d              the bore
    outside        the outside diameter D
    width          the width B
    corner_radius  the smallest chamfer dimension r_s min; the model rounds the two outer corners
                   of the outer ring and the two bore corners of the inner ring with it
    sources        2: two independent sources agree in all four numbers; 1: in d, D and B, the
                   corner radius is from one source only
    unsure = true  marks a row whose numbers are in doubt (none is)
  Balls and raceways are NOT in this table and in no standard: the program reckons them by rules
  of thumb (docs/commands.md, Bearings).

  In the program:  bearings.ball designation 6004    bearings.ball d 20 series 60 suffix 2RS

  type, norm, series and material below say where the table stands in the tree of the libraries
  to come (type -> norm -> series -> size). The program does not read them yet.
]]

type = "deep groove ball bearing, single row"
norm = "ISO 15 / DIN 625-1"
series = "60"
material = "bearing steel"

bearings60 = {
  { designation = 6000, d = 10, outside = 26, width = 8, corner_radius = 0.3, sources = 2 },
  { designation = 6001, d = 12, outside = 28, width = 8, corner_radius = 0.3, sources = 2 },
  { designation = 6002, d = 15, outside = 32, width = 9, corner_radius = 0.3, sources = 2 },
  { designation = 6003, d = 17, outside = 35, width = 10, corner_radius = 0.3, sources = 2 },
  { designation = 6004, d = 20, outside = 42, width = 12, corner_radius = 0.6, sources = 2 },
  { designation = 6005, d = 25, outside = 47, width = 12, corner_radius = 0.6, sources = 2 },
  { designation = 6006, d = 30, outside = 55, width = 13, corner_radius = 1, sources = 2 },
  { designation = 6007, d = 35, outside = 62, width = 14, corner_radius = 1, sources = 2 },
  { designation = 6008, d = 40, outside = 68, width = 15, corner_radius = 1, sources = 2 },
  { designation = 6009, d = 45, outside = 75, width = 16, corner_radius = 1, sources = 1 },
  { designation = 6010, d = 50, outside = 80, width = 16, corner_radius = 1, sources = 2 },
  { designation = 6011, d = 55, outside = 90, width = 18, corner_radius = 1.1, sources = 2 },
  { designation = 6012, d = 60, outside = 95, width = 18, corner_radius = 1.1, sources = 2 },
  { designation = 6013, d = 65, outside = 100, width = 18, corner_radius = 1.1, sources = 2 },
  { designation = 6014, d = 70, outside = 110, width = 20, corner_radius = 1.1, sources = 2 },
  { designation = 6015, d = 75, outside = 115, width = 20, corner_radius = 1.1, sources = 2 },
  { designation = 6016, d = 80, outside = 125, width = 22, corner_radius = 1.1, sources = 1 },
  { designation = 6017, d = 85, outside = 130, width = 22, corner_radius = 1.1, sources = 1 },
  { designation = 6018, d = 90, outside = 140, width = 24, corner_radius = 1.5, sources = 1 },
  { designation = 6019, d = 95, outside = 145, width = 24, corner_radius = 1.5, sources = 1 },
  { designation = 6020, d = 100, outside = 150, width = 24, corner_radius = 1.5, sources = 2 },
}
