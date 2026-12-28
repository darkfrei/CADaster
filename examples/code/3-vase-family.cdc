-- A family of vases from one function: each one is slimmer, higher and more twisted than the last.

params.count  = 4
params.height = 120
params.radius = 32
params.twist  = 60

local gap = 12

-- a vase with a belly; `k` goes from 0 to 1. It gives the vase and its largest radius.
-- (it is not called "vase": that is the name of the commands vase:...)
local function one_vase(k, name)
  local h = params.height * (1 + 0.5 * k)
  local r = params.radius * (1 - 0.25 * k)
  local profile = {}
  for i = 0, 4 do
    local t = i / 4
    profile[#profile + 1] = {h * t, r * (0.75 + 0.25 * math.sin(math.pi * (t * 1.2 + 0.1)))}
  end
  local made = vase:make { section = {"lobes", count = 5 + math.floor(3 * k + 0.5), depth = 3},
                           radius_at = profile, twist = params.twist * (0.5 + k), wall = 0, name = name }
  return made, r
end

-- they stand in a row, each beside the one before
local x = 0
for i = 1, params.count do
  local k = params.count == 1 and 0 or (i - 1) / (params.count - 1)
  local one, r = one_vase(k, "Vase")
  if i > 1 then
    x = x + r + gap
    row:place { row = one, by = {x, 0, 0} }
  end
  x = x + r
  print(one.name, string.format("%.0f mm high, leans at most %.1f degrees", measure:size { row = one }[3], measure:lean { row = one }))
end
