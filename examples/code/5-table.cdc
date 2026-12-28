-- A small table: the legs come from another script, which takes its foot from a saved .cdf.

params.length = 200
params.width  = 120
params.height = 100     -- to the upper side of the top
params.edge   = 20      -- from the edge to the middle of a leg

local top_thick = 10
local leg_length = params.height - top_thick - 10     -- the foot is 10 high

for _, x in ipairs { params.edge, params.length - params.edge } do
  for _, y in ipairs { params.edge, params.width - params.edge } do
    local leg = run("parts/leg.cdc", { length = leg_length })
    row:place { row = leg, by = {x, y, 0} }
  end
end

sketch:new { on = {"plane", origin = {0, 0, params.height - top_thick}, x_axis = {1, 0, 0}, y_axis = {0, 1, 0}, normal = {0, 0, 1}} }
sketch:rect { from = {0, 0}, to = {params.length, params.width} }
local top = body:extrude { height = top_thick, name = "Top" }

-- the corners are rounded: the upright edges are found by what they are, not by their numbers
local upright = {}
for _, e in ipairs(body:edges { row = top }) do
  if e.kind == "line" and e.from[1] == e.to[1] and e.from[2] == e.to[2] then upright[#upright + 1] = e.id end
end
body:fillet { row = top, radius = params.edge / 2, edges = upright }

local b = measure:box { all = true }
print("the table is", b.size[1], b.size[2], b.size[3])
assert(math.abs(b.max[3] - params.height) < 1e-6, "the height is wrong")
