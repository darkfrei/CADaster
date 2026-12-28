-- A stack of gears on one shaft: every gear is smaller than the one below it.

params.module = 2
params.teeth  = 40      -- of the lowest gear
params.stages = 3
params.width  = 8
params.shaft  = 8       -- diameter

local gears_made, z = {}, 0
for i = 1, params.stages do
  local teeth = params.teeth - (i - 1) * 8
  if teeth < 12 then
    print("stage " .. i .. " is left out: " .. teeth .. " teeth are too few")
    break
  end
  local gear = gears:make { teeth = teeth, module = params.module, width = params.width, bore = params.shaft, name = "Gear" }
  -- a gear lies where it was made: what it measures says how far up it goes
  local b = measure:box { row = gear }
  row:place { row = gear, by = {0, 0, z - b.min[3]} }
  z = z + b.size[3] + 1
  gears_made[#gears_made + 1] = gear
end

-- the shaft goes through all of them, 5 mm out at both ends
sketch:new { on = {"plane", origin = {0, 0, -5}, x_axis = {1, 0, 0}, y_axis = {0, 1, 0}, normal = {0, 0, 1}} }
sketch:circle { radius = params.shaft / 2 - 0.1 }
local shaft = body:extrude { height = z + 9, name = "Shaft" }
body:chamfer { row = shaft, size = 0.8, between = {{"top", of = shaft}, {"round", of = shaft, circle = 0}} }

for _, gear in ipairs(gears_made) do
  print(gear, "play on the shaft", string.format("%.3f", (measure:distance { between = {{"row", row = gear}, {"row", row = shaft}} })))
end
