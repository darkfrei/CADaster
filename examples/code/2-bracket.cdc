-- An angle bracket: one outline, pulled; ribs and holes follow the sizes.

params.width  = 60      -- along the bend
params.foot   = 50      -- the flat leg
params.back   = 40      -- the upright leg
params.wall   = 5
params.screw  = 5.5     -- diameter of the screw holes
params.ribs   = 2

local w, wall = params.width, params.wall
assert(params.foot > 4 * wall and params.back > 4 * wall, "the legs are too short for this wall")

-- the section lies in the plane XZ and is pulled along the width
sketch:new { on = {"plane", origin = {0, 0, 0}, x_axis = {0, 1, 0}, y_axis = {0, 0, 1}, normal = {1, 0, 0}} }
sketch:outline { path = {{0, 0}, {params.foot, 0}, {params.foot, wall}, {wall, wall}, {wall, params.back}, {0, params.back}} }
local bracket = body:extrude { height = w, name = "Bracket" }

-- a rib: a triangle in the corner, `x` is its middle
local function rib(x, thick)
  local reach = math.min(params.foot, params.back) * 0.6
  sketch:new { on = {"plane", origin = {x - thick / 2, 0, 0}, x_axis = {0, 1, 0}, y_axis = {0, 0, 1}, normal = {1, 0, 0}} }
  sketch:outline { path = {{wall / 2, wall / 2}, {reach, wall / 2}, {wall / 2, reach}} }
  body:extrude { height = thick, mode = "add", anywhere = true, row = bracket }
end
for i = 1, params.ribs do
  rib(w * i / (params.ribs + 1), wall * 0.8)
end

-- a screw between two ribs, in both legs
for i = 0, params.ribs do
  local x = w * (i + 0.5) / (params.ribs + 1)
  negative:hole { row = bracket, diameter = params.screw, through = true, at = {x, params.foot * 0.75, wall}, normal = {0, 0, 1} }
  negative:hole { row = bracket, diameter = params.screw, through = true, at = {x, wall, params.back * 0.75}, normal = {0, 1, 0} }
end

local size = measure:size { row = bracket }
print("size", size[1], size[2], size[3])
print("mass in PETG", string.format("%.1f g", measure:volume { row = bracket } * 1.27 / 1000))
