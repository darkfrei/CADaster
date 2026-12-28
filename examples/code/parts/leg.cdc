-- A leg with its foot. It is run by 5-table.cdc, and can be opened alone.

params.length = 80
params.radius = 5

local foot = run("foot.cdf")          -- a saved project
sketch:new { on = {"plane", origin = {0, 0, 10}, x_axis = {1, 0, 0}, y_axis = {0, 1, 0}, normal = {0, 0, 1}} }
sketch:circle { radius = params.radius }
local leg = body:extrude { height = params.length, name = "Leg" }

-- both as one group, so whoever runs this moves one thing
local group = assembly:new { name = "Leg with foot" }
row:move { row = {foot, leg}, into = group }
return group
