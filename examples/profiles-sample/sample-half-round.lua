--[[
  A table of sizes for a PARAMETRIC shape. One table per size:
    size      the designation: unique in this file; it is what the user types and reads
    d         the columns of the shape (here one), mm
    area      cm2, may be left out; the program compares it with the area it computes and warns
              when they differ by more than 1 %
    mass      kg/m, may be left out; the same
    article   your order number, may be left out
]]

sizes = {
  { size = "Half round 10", d = 10, area = 0.393, mass = 0.308 },
  { size = "Half round 16", d = 16, area = 1.005, mass = 0.789 },
  { size = "Half round 20", d = 20, area = 1.571, mass = 1.233, article = "HR-20" },
}
