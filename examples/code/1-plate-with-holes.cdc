-- A plate with a row of holes: the holes are made by a loop.
-- Other values: cadaster --open 1-plate-with-holes.cdc --param holes=7 --param length=140

params.length    = 100
params.width     = 40
params.thickness = 6
params.holes     = 5
params.diameter  = 8

sketch:new { on = "xy" }
sketch:rect { from = {0, 0}, to = {params.length, params.width} }
local plate = body:extrude { height = params.thickness, name = "Plate" }

-- the holes stand at equal distances from each other and from the ends
local step = params.length / (params.holes + 1)
for i = 1, params.holes do
  negative:hole { row = plate, diameter = params.diameter, through = true,
                  at = {i * step, params.width / 2, params.thickness}, normal = {0, 0, 1} }
end

print("distance of the holes", step, "mm")
print("volume", string.format("%.1f", measure:volume { row = plate }), "mm3")
