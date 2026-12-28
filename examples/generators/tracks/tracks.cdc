-- Tracks and their wheels: one link, one wheel, or two wheels with a closed track round them.
-- A link is a plate with a fork at one end and a tongue at the other; a pin through both joins two links. The
-- ears of the fork run on under the plate as side walls: the wheel is as wide as the tongue and runs between
-- them, so the track cannot slide off sideways. The teeth of a wheel are the same on both sides and meet the
-- round ends of the tongues. The pin holes are always the same, whatever the pitch and the width.
-- Everything prints without supports: a link with its plate down, a wheel with its hub up.

params.what     = "track"   -- "track": two wheels and the track; "link": one link; "wheel": one wheel
params.pitch    = 12        -- from pin to pin of a link, mm (12, 16, 20, or any from 11)
params.width    = 14        -- width of the track, mm (from 9)
params.teeth    = 8         -- teeth of the first wheel (from 5)
params.teeth2   = 0         -- teeth of the second wheel; 0: as the first
params.diameter = 0         -- instead of teeth: the wanted diameter over the pins of the first wheel, mm; the nearest wheel is made
params.links    = 0         -- links of the track; 0: as many as come nearest to `distance`
params.distance = 80        -- wanted distance between the two axles, mm (used when links = 0)
params.bore     = 5         -- hole for the axle, diameter
params.hub      = true      -- a hub that stands out past the track, towards the hull
params.hub_past = 1         -- by how much it stands out past the side of the track

-- the link, all measured from the line through its two pins (y = 0 there, the back of the plate is at y = BACK)
local BOSS, PLAY   = 2.8, 0.2           -- radius of the round ends, play everywhere
local SEAT         = BOSS + PLAY        -- the round bed of a boss in the wheel, and the room the plate leaves round a pin
local BACK, PLATE  = 4.2, 2.4           -- the back of the plate above the pin line; its thickness
local EAR          = 2.2                -- thickness of an ear of the fork and of a side wall
local END          = 0.476298           -- the plate ends this far before a pin
local LEAD         = 0.6                -- sloped rims, so that the track finds its middle by itself
local TIP, ROUND   = 1.5, 0.8           -- top of a tooth above the pin line (the plate is 1.8 above it); its corners

local P, W = params.pitch, params.width
assert(P >= 11, "pitch: from 11 mm (below that no tooth fits between two pins)")
assert(W >= 9, "width: from 9 mm (two ears of 2.2, two gaps of 0.2 and a tongue)")
local h = P / 2
local TONGUE = W - 2 * (EAR + PLAY)     -- width of the tongue = width of a wheel

local function plane(x, z) return {"plane", origin = {x, 0, z}, x_axis = {1, 0, 0}, y_axis = {0, 1, 0}, normal = {0, 0, 1}} end
local function arc(x, y, cx, cy, turn) return {"arc", to = {x, y}, center = {cx, cy}, turn = turn} end

-- the pin holes: round above, a roof of two 45 degree lines below (they print without support); never changed
local function hole(cx, r, flat)
  local s, f = r * math.sqrt(0.5), flat - r * math.sqrt(0.5)
  return {{cx - s, -s}, {cx - s + f, -flat}, {cx + s - f, -flat}, {cx + s, -s}, arc(cx - s, -s, cx, 0, "left")}
end

local function make_link()
  local half = h - END
  sketch:new { on = plane(0, 0) }
  sketch:rect { from = {-half, BACK - PLATE}, to = {half, BACK} }
  local link = body:extrude { height = W, name = "Link" }
  local r = math.min(2, W / 4)
  body:fillet { row = link, radius = r, near = {{half, BACK - PLATE / 2, 0}, {half, BACK - PLATE / 2, W}, {-half, BACK - PLATE / 2, 0}, {-half, BACK - PLATE / 2, W}} }
  -- room round both pins for the neighbours
  sketch:new { on = plane(0, 0) }
  sketch:circle { at = {h, 0}, radius = SEAT }
  sketch:circle { at = {-h, 0}, radius = SEAT }
  body:extrude { height = W, mode = "cut", row = link, anywhere = true }
  -- the fork: two ears, each running on under the plate as a side wall down to the level of the bosses
  local up = math.sqrt(SEAT ^ 2 - (BACK - PLATE) ^ 2)
  local wall = {
    {-h + up, BACK - PLATE}, arc(-h + SEAT, 0, -h, 0, "right"), {-h + SEAT, -BOSS + 0.5}, {-h + SEAT + 0.5, -BOSS}, {h, -BOSS},
    arc(h + 2.512151, 1.236567, h, 0, "left"), {h - 2.620666, BACK},
  }
  for _, z in ipairs { 0, W - EAR } do
    sketch:new { on = plane(0, z) }
    sketch:outline { path = wall }
    sketch:outline { path = hole(h, 0.9, 1.0) }
    body:extrude { height = EAR, mode = "add", row = link, anywhere = true }
  end
  -- the tongue: upright beside its boss, so that a tooth meets the round boss itself
  sketch:new { on = plane(0, EAR + PLAY) }
  sketch:outline { path = {{-h + BOSS, BACK - PLATE}, {-h + BOSS, 0}, arc(-h - 2.512151, 1.236567, -h, 0, "right"), {-h + 2.620666, BACK}} }
  sketch:outline { path = hole(-h, 1.0, 1.1) }
  body:extrude { height = TONGUE, mode = "add", row = link, anywhere = true }
  -- the lower inner rims of the walls are sloped: they meet the wheel first
  body:chamfer { row = link, size = LEAD, near = {{0, -BOSS, EAR}, {0, -BOSS, W - EAR}} }
  return link
end

local function pin_radius(n) return P / (2 * math.sin(math.pi / n)) end

-- a wheel of n teeth round (cx, 0); a pin lies at the angle `phase`
local function make_wheel(n, cx, phase, name)
  assert(n >= 5, "a wheel needs 5 teeth or more")
  local R = pin_radius(n); local a = R * math.cos(math.pi / n)
  local swing = P - SEAT                       -- a side of a tooth: the circle a boss swings on round the pin before it
  local qx = -h + math.sqrt((swing - ROUND) ^ 2 - (TIP - ROUND) ^ 2); local qy = TIP - ROUND
  local k = swing / (swing - ROUND); local ex, ey = -h + (qx + h) * k, qy * k
  local function put(i, x, y)                  -- a place of side i (x along it, y outwards from the pin line)
    local t = phase + (i + 0.5) * 2 * math.pi / n
    local ox, oy = math.cos(t), math.sin(t)
    return a * ox - x * oy + y * ox, a * oy + x * ox + y * oy
  end
  local path = {}
  local function point(i, x, y) local X, Y = put(i, x, y); path[#path + 1] = {X, Y} end
  local function round(i, x, y, mx, my, turn) local X, Y = put(i, x, y); local MX, MY = put(i, mx, my); path[#path + 1] = arc(X, Y, MX, MY, turn) end
  point(0, -(h - SEAT), 0)
  for i = 0, n - 1 do
    round(i, -ex, ey, h, 0, "left")            -- up the side
    round(i, -qx, TIP, -qx, qy, "left")
    point(i, qx, TIP)                          -- the flat top
    round(i, ex, ey, qx, qy, "left")
    round(i, h - SEAT, 0, -h, 0, "left")       -- down the other side
    local X, Y = put(i + 1, -(h - SEAT), 0); local MX, MY = put(i, h, 0)
    path[#path + 1] = arc(X, Y, MX, MY, "right")   -- the bed of a pin
  end
  local z0 = (W - TONGUE) / 2
  sketch:new { on = plane(cx, z0) }
  sketch:outline { path = path }
  sketch:circle { at = {0, 0}, radius = params.bore / 2 }
  local wheel = body:extrude { height = TONGUE, name = name }
  local tx, ty = put(0, 0, TIP)
  body:chamfer { row = wheel, size = LEAD, near = {{cx + tx, ty, z0}, {cx + tx, ty, z0 + TONGUE}} }
  if params.hub then
    local root = 0.5
    local rh = math.min(a - BOSS - 0.5, R - SEAT - LEAD - root - 0.3)
    assert(rh > params.bore / 2 + 1.5, "the hub leaves no wall round this bore: take more teeth or a smaller bore")
    local high = (W - TONGUE) / 2 + params.hub_past
    sketch:new { on = plane(cx, z0 + TONGUE) }
    sketch:circle { at = {0, 0}, radius = rh }
    sketch:circle { at = {0, 0}, radius = params.bore / 2 }
    body:extrude { height = high, mode = "add", row = wheel, anywhere = true }
    body:chamfer { row = wheel, size = 0.4, near = {{cx + rh, 0, z0 + TONGUE + high}} }
    body:chamfer { row = wheel, size = root, near = {{cx + rh, 0, z0 + TONGUE}} }
  end
  return wheel
end

local function teeth_for(diameter)             -- the wheel whose pins lie nearest to this diameter
  local best, miss
  for n = 5, 200 do
    local d = math.abs(2 * pin_radius(n) - diameter)
    if not miss or d < miss then best, miss = n, d end
  end
  return best
end

local n1 = params.diameter > 0 and teeth_for(params.diameter) or params.teeth
local n2 = params.teeth2 > 0 and params.teeth2 or n1

if params.what == "link" then
  local link = make_link()
  print(string.format("link: pitch %g, width %g, tongue and wheel %g wide", P, W, TONGUE))
  return link
end

if params.what == "wheel" then
  local wheel = make_wheel(n1, 0, 0, "Wheel " .. n1)
  print(string.format("wheel: %d teeth, pins on diameter %.3f, over the teeth %.2f, %g wide", n1, 2 * pin_radius(n1),
    2 * math.sqrt((pin_radius(n1) * math.cos(math.pi / n1) + TIP) ^ 2 + (h - SEAT) ^ 2), TONGUE))
  return wheel
end

assert(params.what == "track", 'what: "track", "link" or "wheel"')

-- the track round two wheels. Wheel 1 at 0, wheel 2 at the distance C on the x axis. n1w links lie on wheel 1 (its
-- far side), n2w on wheel 2, k in each straight run. The upper run goes from the pin at the angle a1 of wheel 1 to
-- the pin at the angle a2 of wheel 2; its length must be k pitches, which gives C.
local R1, R2 = pin_radius(n1), pin_radius(n2)
local function layout(n1w, n2w, k)
  local a1, a2 = math.pi - n1w * math.pi / n1, n2w * math.pi / n2
  local dy = R2 * math.sin(a2) - R1 * math.sin(a1)
  if math.abs(dy) >= k * P then return nil end
  local dx = math.sqrt((k * P) ^ 2 - dy ^ 2)
  local C = R1 * math.cos(a1) - R2 * math.cos(a2) + dx
  -- the track must bend towards the wheels at both ends of a run, and by no more than one tooth.
  -- Going clockwise, a link lying on a wheel at the mean angle t runs in the direction t - 90 degrees.
  local run = math.atan(dy, dx)
  local turn1 = (a1 + math.pi / n1 - math.pi / 2) - run        -- from the last link on wheel 1 into the run
  if turn1 < -1e-9 or turn1 > 2 * math.pi / n1 + 1e-9 then return nil end
  local turn2 = run - (a2 - math.pi / n2 - math.pi / 2)        -- from the run into the first link on wheel 2
  if turn2 < -1e-9 or turn2 > 2 * math.pi / n2 + 1e-9 then return nil end
  if C < (R1 + R2) + 2 * (BACK + 1) then return nil end        -- the two wheels with their links must not meet
  return {C = C, a1 = a1, a2 = a2, n1w = n1w, n2w = n2w, k = k, links = n1w + n2w + 2 * k}
end
local best
for n1w = 1, n1 - 1 do
  for n2w = 1, n2 - 1 do
    for k = 1, 400 do
      local l = layout(n1w, n2w, k)
      if l then
        if params.links > 0 then
          if l.links == params.links and (not best or l.C > best.C) then best = l end
        elseif not best or math.abs(l.C - params.distance) < math.abs(best.C - params.distance) then best = l end
      end
      if l and params.links == 0 and l.C > params.distance + 2 * P then break end
      if params.links > 0 and n1w + n2w + 2 * k > params.links then break end
    end
  end
end
assert(best, params.links > 0 and "no track of this many links closes round these two wheels: try one more or one less" or "no track fits this distance")
local C = best.C

-- the pins of the track, clockwise: the upper run, round wheel 2, the lower run, round wheel 1
local pins = {}
local function pin(x, y) pins[#pins + 1] = {x, y} end
local u1x, u1y = R1 * math.cos(best.a1), R1 * math.sin(best.a1)
local u2x, u2y = C + R2 * math.cos(best.a2), R2 * math.sin(best.a2)
for i = 0, best.k - 1 do pin(u1x + (u2x - u1x) * i / best.k, u1y + (u2y - u1y) * i / best.k) end
for i = 0, best.n2w - 1 do local t = best.a2 - i * 2 * math.pi / n2; pin(C + R2 * math.cos(t), R2 * math.sin(t)) end
for i = 0, best.k - 1 do pin(u2x + (u1x - u2x) * i / best.k, -(u2y + (u1y - u2y) * i / best.k)) end
for i = 0, best.n1w - 1 do local t = -best.a1 - i * 2 * math.pi / n1; pin(R1 * math.cos(t), R1 * math.sin(t)) end

local link = make_link()
local function seat(one, i)                    -- link i with its tongue on pin i and its fork on the next pin, the back outwards
  local a, b = pins[i], pins[i % #pins + 1]
  local t = math.atan(b[2] - a[2], b[1] - a[1])
  if math.abs(t) > 1e-12 then row:turn { row = one, axis = "z", angle = math.deg(t) } end
  row:place { row = one, by = {(a[1] + b[1]) / 2, (a[2] + b[2]) / 2, 0} }
end
local all = {link}
for i = 2, #pins do all[i] = row:instance { row = link } end
for i = #pins, 1, -1 do seat(all[i], i) end
row:color { row = link, color = "#8a94a3" }

local w1 = make_wheel(n1, 0, best.a1, "Wheel " .. n1)
local w2 = make_wheel(n2, C, best.a2, "Wheel " .. n2)
row:color { row = w1, color = "#e3c94a" }
row:color { row = w2, color = "#4fb3bf" }

print(string.format("track: pitch %g, width %g, %d links (%d on wheel 1, %d on wheel 2, %d in each run)", P, W, best.links, best.n1w, best.n2w, best.k))
print(string.format("wheels: %d and %d teeth, pins on diameters %.3f and %.3f, %g wide", n1, n2, 2 * R1, 2 * R2, TONGUE))
print(string.format("distance between the axles: %.3f mm", C))
return {link = link, wheels = {w1, w2}, distance = C, links = best.links}
