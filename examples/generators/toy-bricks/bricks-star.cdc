-- Toy building bricks for a toy brick system of pitch 16 mm, form "star". The underside of every block of
-- 2 x 2 studs: a gripping wall as a four-pointed star, a square post in its middle, a plain square shell outside.
-- Every wall is two printed lines thick. A stud of the brick below sits in an equilateral triangle, one corner
-- toward the corner of its block, and is touched by three straight faces at 120 degrees. No supports, no bridges.
-- Built studs up. Tiles (low parts without studs) are printed turned over, the smooth face on the bed.
-- Nothing here has been printed yet: the sizes are proposals; print the gauge first. All sizes are millimetres.

params.what         = choose { "plate 2x2", "plate 2x4", "plate 4x4", "tile 2x2", "tile 2x4", "tile 4x4", "brick 2x2", "brick 2x4" }  -- the part; a tile is a low part without studs
params.gauge        = choose { "no", "base and three tiles" }  -- the fit gauge in one run; `what`, `overlap` and `marks` are then not used
params.wall         = number { 0.8, min = 0.8, max = 1.0, step = 0.1 }  -- walls; 0.8 is two lines of a 0.4 mm nozzle
params.overlap      = number { 0.1, min = 0.05, max = 0.15, step = 0.05 }  -- how far a face that grips stands into a stud
params.pitch        = 16
params.brick_h      = 19.2
params.plate_h      = 9.6
params.stud_d       = 9.4
params.stud_h       = 4.7
params.clearance    = 0.3      -- above the stud of the brick below, before any cavity begins to close
params.top_thick    = 1.2      -- material left above a closed cavity; the smooth top of a tile
params.top_cover    = 0.8      -- least material above the peak of a post's or an end cell's hollow (low plates:
                              -- their roof begins lower, the post wall is thicker on its hollow side there)
params.marks        = number { 0, min = 0, max = 3, whole = true }  -- notches in the lower edge of the front wall
params.side_gap     = number { 0.1, min = 0.05, max = 0.2, step = 0.05 }  -- taken off every side of the part
params.small_r      = 0.2      -- radius of every corner in a level cut
params.bed_chamfer  = 0.2
params.lead         = 0.3      -- centring chamfer at the mouth of the stud cavities
params.roof_chamfer = 0.15    -- tiles: corner under the top
params.top_chamfer  = 0.4
params.tile_chamfer = 0.8
params.foot_r       = 0.2      -- round at the root of a stud
params.stud_chamfer = 0.4     -- on top of a stud; more would leave less than one line there
params.seam_trap    = false    -- a shallow groove for the layer seam on a back face and on every stud

local p = params
local marks = p.marks
local P, T, t, g, gr = p.pitch, p.stud_h, p.wall, p.side_gap, p.small_r
local R = p.stud_d / 2
local Rb = R - t                       -- bore of a stud: stud_d - 2 * wall
local rc = R - p.overlap               -- inradius of the triangle round a stud
local S3 = math.sqrt(3)
local z0 = T + p.clearance
local inner = g + t                    -- inner face of the shell, from the grid line

local function set_overlap(v) rc = R - v end
local function need(ok, why) if not ok then error(why, 0) end end
need(t >= 0.6 and t <= 1.2, "wall: from 0.6 to 1.2")
need(rc > Rb + 0.3, "stud and wall: the triangle does not clear the bore")

local function arc(x, y, cx, cy, turn) return {"arc", to = {x, y}, center = {cx, cy}, turn = turn} end
-- a polygon given counter-clockwise, every corner round; rre: the radius of the corners that turn right (for a
-- cavity those where the wall bulges into it: it must be over the mouth chamfer, or the chamfer has no room)
local function rounded(pts, r0, rre)
  local n, path = #pts, {}
  for i = 1, n do
    local a, v, b = pts[(i - 2) % n + 1], pts[i], pts[i % n + 1]
    local ix, iy, ox, oy = v[1] - a[1], v[2] - a[2], b[1] - v[1], b[2] - v[2]
    local li, lo = math.sqrt(ix * ix + iy * iy), math.sqrt(ox * ox + oy * oy)
    ix, iy, ox, oy = ix / li, iy / li, ox / lo, oy / lo
    local cross, dot = ix * oy - iy * ox, ix * ox + iy * oy
    local r = cross < 0 and rre or r0
    local d = r * math.abs(cross) / (1 + dot)
    local x1, y1 = v[1] - ix * d, v[2] - iy * d
    local x2, y2 = v[1] + ox * d, v[2] + oy * d
    local s = cross > 0 and 1 or -1
    path[#path + 1] = {x1, y1}
    path[#path + 1] = arc(x2, y2, x1 - iy * r * s, y1 + ix * r * s, cross > 0 and "left" or "right")
  end
  return path
end

local function prism(path, h, shift)
  sketch:new { on = "xy" }
  sketch:outline { path = path }
  return body:extrude { height = h, shift = shift or 0 }
end
local function cylinder(x, y, r, a, b)
  sketch:new { on = "xy" }
  sketch:circle { at = {x, y}, radius = r }
  return body:extrude { height = b - a, shift = a }
end
local function cut(b, tool) body:cut { row = b, tool = tool, apply = true } end
local function fuse(b, tool) body:fuse { row = b, tool = tool, apply = true } end

-- everything under a plane that rises 45 degrees from the line through (x, y) at height z, going into the
-- direction deg (the inward normal of a face of a cavity)
local function wedge(x, y, deg, z)
  sketch:new { on = "xz" }
  sketch:outline { path = { {-3, -3}, {100, -3}, {100, z + 100}, {-3, z - 3} } }   -- further in than any cell is long
  local w = body:extrude { height = 600, shift = -300 }        -- long enough for any part
  row:turn { row = w, axis = "z", angle = deg }
  row:place { row = w, by = {x, y, 0} }
  return w
end

-- take one cavity out of b. faces: {x, y, deg} of the walls its roof rises from; close: how far above the
-- start of the roof it has closed. flat: a tile, whose cavities end flat under the top (printed upside down).
local function cavity(b, pts, faces, close, H, flat, closed)
  local path = rounded(pts, gr, math.max(gr, p.lead + 0.1))
  local tool
  if flat then
    tool = prism(path, flat + 1, -1)
    local q = path[2]                                        -- the straight piece after the first round
    local n = path[3]
    body:chamfer { row = tool, size = p.roof_chamfer, near = {(q.to[1] + n[1]) / 2, (q.to[2] + n[2]) / 2, flat} }
    cut(b, tool)
    return
  end
  local zr = math.max(z0, H - p.top_thick - close)
  if closed then zr = math.min(zr, H - p.top_cover - close) end     -- no opening in the top
  tool = prism(path, H + 2, -1)
  for _, f in ipairs(faces) do
    body:common { row = tool, tool = wedge(f[1], f[2], f[3], zr), apply = true }
  end
  cut(b, tool)
  return zr
end

local function stud(cx, cy, H)
  local e, f = p.stud_chamfer, p.foot_r
  sketch:new { on = "xz" }
  sketch:outline { path = {
    {Rb, H + T}, {R - e, H + T}, {R, H + T - e}, {R, H + f},
    arc(R + f, H, R + f, H + f, "left"), {R + f, H - 0.3}, {Rb, H - 0.3},
  } }
  local s = body:revolve {}
  row:place { row = s, by = {cx, cy, 0} }
  return s
end

local c15, s15 = math.cos(math.rad(15)), math.sin(math.rad(15))
local function at_angle(deg) return math.cos(math.rad(deg)), math.sin(math.rad(deg)) end

local function part(n, m, H, tile)
  local W, M = n * P, m * P
  local b = prism(rounded({ {g, g}, {W - g, g}, {W - g, M - g}, {g, M - g} }, gr + t), H)
  body:chamfer { row = b, size = p.bed_chamfer, near = {W / 2, g, 0} }
  body:chamfer { row = b, size = tile and p.tile_chamfer or p.top_chamfer, near = {W / 2, g, H} }
  local flat = tile and H - p.top_thick or nil
  local nbx, nby = n // 2, m // 2
  local half = P / 2                                        -- stud axes at +-half from the center of a block
  local rim, zr_stud = {}, nil
  local edge = P - inner                                    -- inner face of the shell from the center of a block
  local cout = half * (c15 - s15) + rc + t                  -- outer face of the gripping wall: n . p = cout
  local x0 = cout / c15                                     -- where it crosses the axis of the block
  local function U(v) return (cout + s15 * v) / c15 end     -- the outer face of the gripping wall, v off the axis
  -- how far the knot reaches from the grid crossing: so far that each corner of a gripping wall goes into it at
  -- least one wall wide (the two faces of the corner are then a wall apart)
  local hg0 = P - U(P)                                      -- half the gap between two walls, at the grid line
  local reach = (t / math.sqrt(2) + hg0) / (1 - s15 / c15)
  local vk = P - reach

  for bi = 0, nbx - 1 do
    for bj = 0, nby - 1 do
      local Bx, By = (2 * bi + 1) * P, (2 * bj + 1) * P

      -- the four stud cavities: the triangle round the stud, kept t / 2 away from the axes of the block
      local V = half + math.sqrt(2) * rc                    -- its corner toward the corner of the block
      local mid = (half * (c15 - s15) + rc) / c15           -- where the gripping face crosses an axis
      local sum = 2 * half - math.sqrt(2) * rc              -- the post face: x + y = sum
      local k = t / 2
      local quad = { {sum - k, k}, {mid + k * s15 / c15, k}, {V, V}, {k, mid + k * s15 / c15}, {k, sum - k} }
      for _, q in ipairs { {1, 1}, {-1, 1}, {-1, -1}, {1, -1} } do
        local sx, sy = q[1], q[2]
        local pts = {}
        for i, v in ipairs(quad) do
          pts[sx * sy > 0 and i or #quad + 1 - i] = {Bx + sx * v[1], By + sy * v[2]}
        end
        local cx, cy = Bx + sx * half, By + sy * half
        local faces = {}
        for _, a in ipairs { 345, 105, 225 } do             -- contact directions of the stud at (+, +)
          local ca, sa = at_angle(a)
          ca, sa = ca * sx, sa * sy
          faces[#faces + 1] = {cx + rc * ca, cy + rc * sa, math.deg(math.atan(-sa, -ca))}
        end
        local zr = cavity(b, pts, faces, rc, H, flat)
        zr_stud = zr or zr_stud
        local ca, sa = at_angle(225)
        rim[#rim + 1] = {cx + rc * ca * sx, cy + rc * sa * sy}
      end

      -- the hollow of the square post
      local ri = math.sqrt(2) * half - rc - t
      local d = ri * math.sqrt(2)
      local faces = {}
      for _, a in ipairs { 45, 135, 225, 315 } do
        local ca, sa = at_angle(a)
        faces[#faces + 1] = {Bx + ri * ca, By + ri * sa, a + 180}
      end
      cavity(b, { {Bx + d, By}, {Bx, By + d}, {Bx - d, By}, {Bx, By - d} }, faces, ri, H, flat, true)

      -- local frames of the four sides: u outward, v along the side
      local function side(theta)
        local c, s = at_angle(theta)
        return function(u, v) return {Bx + u * c - v * s, By + u * s + v * c} end,
               function(u, v, deg) return {Bx + u * c - v * s, By + u * s + v * c, deg + theta} end
      end

      -- the cells against the shell
      local ye = (edge * c15 - cout) / s15
      local depth = edge - x0
      local r_cell = depth * ye / (ye + math.sqrt(ye * ye + depth * depth))
      local at_edge = { [0] = bi == nbx - 1, [90] = bj == nby - 1, [180] = bi == 0, [270] = bj == 0 }
      for _, theta in ipairs { 0, 90, 180, 270 } do
        if at_edge[theta] then
          local pt, face = side(theta)
          cavity(b, { pt(x0, 0), pt(edge, -ye), pt(edge, ye) },
            { face(edge, 0, 180), face(x0, 0, 345), face(x0, 0, 15) }, r_cell, H, flat, true)
        end
      end

      -- the cell shared with the next block in +x and in +y: a lens. It ends flat short of the grid crossing on
      -- both sides; what is left there is a knot that joins the corners of the gripping walls (of two blocks and
      -- the shell, or of four blocks), so that no cell runs into another one
      local next_to = {}
      if bi + 1 < nbx then next_to[#next_to + 1] = 0 end
      if bj + 1 < nby then next_to[#next_to + 1] = 90 end
      for _, theta in ipairs(next_to) do
        local pt, face = side(theta)
        local far = 2 * P
        cavity(b, { pt(x0, 0), pt(U(vk), -vk), pt(far - U(vk), -vk), pt(far - x0, 0), pt(far - U(vk), vk), pt(U(vk), vk) },
          { face(x0, 0, 345), face(x0, 0, 15), face(far - x0, 0, 195), face(far - x0, 0, 165),
            face(P, -vk, 90), face(P, vk, 270) }, P * c15 - cout, H, flat, true)
      end
    end
  end

  -- the centring chamfer round the mouth of every stud cavity
  for _, q in ipairs(rim) do body:chamfer { row = b, size = p.lead, near = {q[1], q[2], 0} } end

  if not tile then
    for i = 0, n - 1 do
      for j = 0, m - 1 do
        local cx, cy = (i + 0.5) * P, (j + 0.5) * P
        fuse(b, stud(cx, cy, H))
        cut(b, cylinder(cx, cy, Rb, zr_stud - 0.1, H + T + 1))
        if p.seam_trap then cut(b, cylinder(cx + R + 0.15, cy, 0.4, H, H + T + 1)) end
      end
    end
  end
  -- the marks of the gauge: shallow notches, half the wall deep, open to the rim (printed turned over: open upward)
  for i = 1, marks do
    local x = W / 2 + (i - (marks + 1) / 2) * 3.5
    sketch:new { on = "xy" }
    sketch:rect { from = {x - 0.9, g - 1}, to = {x + 0.9, g + 0.4} }
    cut(b, body:extrude { height = 4, shift = -1 })                     -- 3 mm up from the rim
  end
  if p.seam_trap then cut(b, cylinder(P / 4, M - g + 0.15, 0.4, -1, H + 1)) end
  return b
end


local function build(what)
  local kind, a, c = what:lower():match("^%s*(%a+)%s+(%d+)%s*x%s*(%d+)%s*$")
  a, c = tonumber(a), tonumber(c)
  local n, m = math.max(a, c), math.min(a, c)
  local h = part(n, m, kind == "brick" and p.brick_h or p.plate_h, kind == "tile")
  return h, kind:sub(1, 1):upper() .. kind:sub(2) .. " " .. a .. "x" .. c
end

local function finish(h, name, color)
  row:rename { row = h, name = name }
  row:color { row = h, color = color }
  print(string.format("%s: volume %.3f mm3", name, measure:volume { row = h }))
end

if p.gauge == "no" then
  local h, name = build(p.what)
  finish(h, name, "#c0392b")
else
  -- the gauge: a plate 2 x 2 (the base) and three tiles 2 x 2 side by side, every one flat side down.
  -- `what`, `overlap` and `marks` are not used: the base is made with overlap 0.1 and no notches.
  set_overlap(0.1)
  marks = 0
  local base = build("plate 2x2")
  finish(base, "Gauge base", "#2a6fbb")
  local colors = { "#c0392b", "#e0b000", "#2e8b57" }
  for i, v in ipairs { 0.05, 0.10, 0.15 } do
    set_overlap(v)
    marks = i
    local h = build("tile 2x2")
    row:turn { row = h, axis = "y", angle = 180 }          -- turned over: the smooth face on the bed
    row:place { row = h, by = {i * (2 * p.pitch + 8) + 2 * p.pitch, 0, p.plate_h} }
    finish(h, string.format("Gauge tile %.2f, %d notch%s", v, i, i > 1 and "es" or ""), colors[i])
  end
end
