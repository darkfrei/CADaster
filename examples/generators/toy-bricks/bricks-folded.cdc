-- Toy building bricks for a toy brick system of pitch 16 mm, form "folded": the wall that grips is one closed
-- folded line, round it stands a plain square shell, between them air. Between the studs stand hollow posts.
-- With tie = 1 short necks join post, folded wall and shell, so that a level cut is one piece.
-- No supports, no bridges. Built studs up. Tiles (low parts without studs) are printed turned over, the smooth
-- face on the bed.
-- Nothing here has been printed yet: the sizes are proposals; print the gauge first. All sizes are millimetres.

params.what         = choose { "plate 2x2", "plate 2x4", "plate 4x4", "tile 2x2", "tile 2x4", "tile 4x4", "brick 2x2", "brick 2x4" }  -- the part; a tile is a low part without studs
params.gauge        = choose { "no", "base and three tiles" }  -- the fit gauge in one run; `what`, `overlap` and `marks` are then not used
params.tie          = choose { 0, 1 }  -- 1: necks join the posts, the folded wall and the shell
params.wall         = 0.8      -- two printed lines of 0.4: shell, folded wall, posts, studs
params.gap          = 0.4      -- air between the shell and the outermost faces of the folded wall
params.overlap      = number { 0.1, min = 0.05, max = 0.15, step = 0.05 }  -- how far a face that grips stands into a stud
params.pitch        = 16
params.brick_h      = 19.2
params.plate_h      = 9.6
params.stud_d       = 9.4
params.stud_h       = 4.7
params.facet        = 7        -- length of the flat of a fold that faces its side squarely
params.facet_corner = 5.8      -- of a fold at a corner stud, turned by 15 degrees: longer leaves no room for its short flank
params.ramp         = 65       -- angle of the flanks of a fold from the side, degrees
params.post_gap     = 0.85     -- between neighbouring posts
params.top_thick    = 1.2
params.top_cover    = 0.8      -- over the hollow of a post
params.marks        = number { 0, min = 0, max = 3, whole = true }  -- notches in the lower edge of the front wall
params.side_gap     = 0.1      -- taken off every side of the part
params.small_r      = 0.2
params.bed_chamfer  = 0.2
params.lead         = 0.3      -- centring chamfer at the rim of every face a stud touches
params.roof_chamfer = 0.15     -- tiles: corner under the top
params.top_chamfer  = 0.4
params.tile_chamfer = 0.8
params.foot_r       = 0.2
params.stud_chamfer = 0.4

local p = params
local marks = p.marks
local P, T, t, g, gr = p.pitch, p.stud_h, p.wall, p.side_gap, p.small_r
local R = p.stud_d / 2
local Rb = R - t
local Rg = R - p.overlap                       -- from the axis of a stud to the face that grips it
local w, lf = t, t
local inner = g + t                            -- inner face of the shell, from the grid line
local gl = inner + p.gap                       -- outer face of the lobes of the folded wall
local lead, rc = p.lead, p.roof_chamfer
local S2 = math.sqrt(2)
local function set_overlap(v) Rg = R - v end
local function need(ok, why) if not ok then error(why, 0) end end
need(p.tie == 0 or p.tie == 1, "tie: 0 or 1")

local function arc(x, y, cx, cy, turn) return {"arc", to = {x, y}, center = {cx, cy}, turn = turn} end
-- a closed polygon given counter-clockwise, every corner with its own radius (0: left sharp)
local function rounded(pts, radii)
  local n, path = #pts, {}
  local tl = {}                                       -- tangent length at every corner: two of them must fit an edge
  for i = 1, n do
    local a, v, b = pts[(i - 2) % n + 1], pts[i], pts[i % n + 1]
    local ix, iy, ox, oy = v[1] - a[1], v[2] - a[2], b[1] - v[1], b[2] - v[2]
    local li, lo = math.sqrt(ix * ix + iy * iy), math.sqrt(ox * ox + oy * oy)
    tl[i] = (radii[i] or 0) * math.abs(ix * oy - iy * ox) / (li * lo + ix * ox + iy * oy)
  end
  for i = 1, n do
    local a, b = pts[i], pts[i % n + 1]
    if tl[i] + tl[i % n + 1] > math.sqrt((b[1] - a[1]) ^ 2 + (b[2] - a[2]) ^ 2) + 1e-6 then
      error("an edge is too short for the radii at its ends (facet_corner, ramp, gap or overlap)", 0)
    end
  end
  for i = 1, n do
    local a, v, b = pts[(i - 2) % n + 1], pts[i], pts[i % n + 1]
    local ix, iy, ox, oy = v[1] - a[1], v[2] - a[2], b[1] - v[1], b[2] - v[2]
    local li, lo = math.sqrt(ix * ix + iy * iy), math.sqrt(ox * ox + oy * oy)
    ix, iy, ox, oy = ix / li, iy / li, ox / lo, oy / lo
    local cross, dot = ix * oy - iy * ox, ix * ox + iy * oy
    local r = radii[i] or 0
    if r <= 0 or math.abs(cross) < 1e-6 then
      path[#path + 1] = {v[1], v[2]}
    else
      local t = r * math.abs(cross) / (1 + dot)       -- tangent length
      local x1, y1 = v[1] - ix * t, v[2] - iy * t
      local x2, y2 = v[1] + ox * t, v[2] + oy * t
      local s = cross > 0 and 1 or -1
      path[#path + 1] = {x1, y1}
      path[#path + 1] = arc(x2, y2, x1 - iy * r * s, y1 + ix * r * s, cross > 0 and "left" or "right")
    end
  end
  return path
end
-- a wall of thickness t inside a closed polygon given counter-clockwise: its outer and its inner outline, with
-- every bend round: radius gr on the inside of the bend, gr + t on its outside
local function wall_of(pts, t)
  local n, inner, ro, ri = #pts, {}, {}, {}
  local function left(a, b)
    local dx, dy = b[1] - a[1], b[2] - a[2]
    local l = math.sqrt(dx * dx + dy * dy)
    return {-dy / l, dx / l}, {dx / l, dy / l}
  end
  for i = 1, n do
    local a, v, b = pts[(i - 2) % n + 1], pts[i], pts[i % n + 1]
    local n1, d1 = left(a, v)
    local n2, d2 = left(v, b)
    local k = t / (1 + n1[1] * n2[1] + n1[2] * n2[2])
    inner[i] = {v[1] + k * (n1[1] + n2[1]), v[2] + k * (n1[2] + n2[2])}
    local convex = d1[1] * d2[2] - d1[2] * d2[1] > 0
    ro[i], ri[i] = convex and gr + t or gr, convex and gr or gr + t
  end
  return rounded(pts, ro), rounded(inner, ri)
end
-- the middle of the first straight piece of a path: a point that names an edge
local function on_path(path)
  for i = 1, #path - 1 do
    local a, b = path[i].to or path[i], path[i + 1]
    if b[1] ~= "arc" then return (a[1] + b[1]) / 2, (a[2] + b[2]) / 2 end
  end
end

local function edge(fp, i)                       -- start, direction, length in studs, inward normal
  local a, b = fp[(i - 1) % #fp + 1], fp[i % #fp + 1]
  local dx, dy = b[1] - a[1], b[2] - a[2]
  local l = math.abs(dx) + math.abs(dy)
  dx, dy = dx / l, dy / l
  return a, {dx, dy}, l, {-dy, dx}
end
local function rect(n, m) return { {0, 0}, {n, 0}, {n, m}, {0, m} } end
local function key(i, j) return math.floor(i) .. "," .. math.floor(j) end

local SIDES = { {0, -1}, {1, 0}, {0, 1}, {-1, 0} }
local function walls_of(cells, posts, links, no_wall)
  local has, post = {}, {}
  for _, c in ipairs(cells) do has[key(c[1], c[2])] = true end
  for _, c in ipairs(posts) do post[key(c[1], c[2])] = true end
  local out = {}
  for _, c in ipairs(cells) do
    local i, j = c[1], c[2]
    local walls, list = {}, {}
    for _, s in ipairs(SIDES) do
      if not has[key(i + s[1], j + s[2])] and not (no_wall and no_wall(i, j, s)) then walls[#walls + 1] = s end
    end
    local open = {}                              -- the sides without a neighbour
    for _, s in ipairs(SIDES) do if not has[key(i + s[1], j + s[2])] then open[#open + 1] = s end end
    for _, s in ipairs(walls) do
      local ux, uy = s[1], s[2]
      local other, deg = nil, 0
      if #open == 2 and (open[1][1] + open[2][1] ~= 0 or open[1][2] + open[2][2] ~= 0) then
        other = (open[1] == s) and open[2] or open[1]
        -- a corner stud: with a post on its diagonal the three places are 120 degrees apart
        local px, py = i + 0.5 - (s[1] + other[1]) / 2, j + 0.5 - (s[2] + other[2]) / 2
        if post[key(px, py)] then deg = 15 end
      elseif #open == 3 then
        -- the end of a part one stud wide: end wall straight, the side walls turned by 30 (a small post
        -- beside such a stud stands back from it): three places, 120 degrees apart
        for _, o in ipairs(open) do
          local alone = true
          for _, q in ipairs(open) do if o[1] + q[1] == 0 and o[2] + q[2] == 0 then alone = false end end
          if alone and o ~= s then other, deg = o, 30 end
        end
      end
      if deg > 0 then
        local a = math.rad(deg)
        ux, uy = math.cos(a) * s[1] - math.sin(a) * other[1], math.cos(a) * s[2] - math.sin(a) * other[2]
      end
      list[#list + 1] = {side = s, u = {ux, uy}, len = deg == 15 and p.facet_corner or p.facet}
    end
    out[key(i, j)] = list
  end
  return out
end

-- the outer face of the folded wall of a footprint, as a polygon
local function folded(fp, walls)
  local pts, folds = {}, {}
  local tanr = math.tan(math.rad(p.ramp))
  for i = 1, #fp do
    local v, dr, l, n = edge(fp, i)
    local _, d0, _, n0 = edge(fp, i - 1)
    pts[#pts + 1] = {v[1] * P + gl * (n0[1] + n[1]), v[2] * P + gl * (n0[2] + n[2])}
    for m = 0, l - 1 do
      local cx, cy = v[1] * P + dr[1] * (m + 0.5) * P + n[1] * P / 2, v[2] * P + dr[2] * (m + 0.5) * P + n[2] * P / 2
      for _, wl in ipairs(walls[key(cx / P - 0.5 + 0.25, cy / P - 0.5 + 0.25)] or {}) do
        if wl.side[1] == -n[1] and wl.side[2] == -n[2] then
          -- in the frame of this side: s along it, t from the grid line into the part
          local us, ut = wl.u[1] * dr[1] + wl.u[2] * dr[2], wl.u[1] * n[1] + wl.u[2] * n[2]
          local D, sc = Rg + w, (m + 0.5) * P
          local Fs, Ft = sc + D * us, P / 2 + D * ut
          local ds, dt, h = -ut, us, wl.len / 2
          local As, At, Bs, Bt = Fs - h * ds, Ft - h * dt, Fs + h * ds, Ft + h * dt
          need(At > gl + 0.5 and Bt > gl + 0.5, "facet: too long for the turned fold of a corner stud; make it shorter")
          local function xy(s, t) return {v[1] * P + dr[1] * s + n[1] * t, v[2] * P + dr[2] * s + n[2] * t} end
          pts[#pts + 1] = xy(As - (At - gl) / tanr, gl)
          pts[#pts + 1] = xy(As, At)
          pts[#pts + 1] = xy(Bs, Bt)
          pts[#pts + 1] = xy(Bs + (Bt - gl) / tanr, gl)
          -- the pocket behind this fold, between it and the contour: for its roof
          local u0 = inner - 0.3
          folds[#folds + 1] = {
            poly = { xy(As - (At - u0) / tanr - 0.3, u0), xy(Bs + (Bt - u0) / tanr + 0.3, u0), xy(Bs + 0.3, Bt + 0.3), xy(As - 0.3, At + 0.3) },
            faces = { {xy(0, inner), xy(1, inner)}, {xy(As, At), xy(Bs, Bt)}, {xy(As - (At - gl) / tanr, gl), xy(As, At)},
                      {xy(Bs, Bt), xy(Bs + (Bt - gl) / tanr, gl)} },
            mid = xy((As + Bs) / 2, (inner + (At + Bt) / 2) / 2) }
        end
      end
    end
  end
  return pts, folds
end

-- A post is what is left of a plane by straight sides, each given by its outward normal n and its distance h
-- from the post's middle (x, y), in the order of the normals.
local function sides_polygon(x, y, sides, t)
  local pts = {}
  for i, a in ipairs(sides) do
    local b = sides[i % #sides + 1]
    local det = a[1] * b[2] - a[2] * b[1]
    local ha, hb = a[3] - t, b[3] - t
    pts[i] = {x + (ha * b[2] - a[2] * hb) / det, y + (a[1] * hb - ha * b[1]) / det}
  end
  return pts
end
local function ring_of(x, y, sides)              -- outline and bore of a post
  table.sort(sides, function(a, b) return math.atan(a[2], a[1]) < math.atan(b[2], b[1]) end)
  -- a short side that the two long sides beside it cut away altogether is left out
  local again = true
  while again do
    again = false
    local pts = sides_polygon(x, y, sides, lf)
    for i, a in ipairs(sides) do
      local q, r = pts[(i - 2) % #sides + 1], pts[i]
      if (r[1] - q[1]) * -a[2] + (r[2] - q[2]) * a[1] < 0.6 then table.remove(sides, i); again = true; break end
    end
  end
  local ro, ri = {}, {}
  for i = 1, #sides do ro[i], ri[i] = gr + lf, gr end
  return rounded(sides_polygon(x, y, sides, 0), ro), rounded(sides_polygon(x, y, sides, lf), ri)
end
-- the post between four studs: the sides that face a stud are turned as that stud needs, the four short sides
-- face the gaps between the studs
local function post_at(c, walls)
  local x, y = c[1] * P, c[2] * P
  local b = (P - p.post_gap) / 2
  need(p.post_gap >= 2 * 0.4 - 1e-9, "post_gap: at least two lines, or the posts of neighbouring cells run together")
  local sides = { {1, 0, b}, {0, 1, b}, {-1, 0, b}, {0, -1, b} }
  local touch = {}
  for _, s in ipairs { {-1, -1}, {1, -1}, {1, 1}, {-1, 1} } do         -- the four studs, from the post
    local cell = walls[key(c[1] + (s[1] - 1) / 2, c[2] + (s[2] - 1) / 2)]
    local ux, uy = -s[1] / S2, -s[2] / S2                             -- from that stud to the post
    if cell and #cell == 1 then                                       -- an edge stud: 120 degrees from its wall
      local wu = cell[1].u
      local a = math.rad(120)
      for _, sg in ipairs { 1, -1 } do
        local vx = math.cos(a) * wu[1] - sg * math.sin(a) * wu[2]
        local vy = sg * math.sin(a) * wu[1] + math.cos(a) * wu[2]
        if vx * ux + vy * uy > 0.9 then ux, uy = vx, vy; break end
      end
    end
    local cx, cy = x + s[1] * P / 2, y + s[2] * P / 2
    local h = -(cx - x) * -ux - (cy - y) * -uy                         -- (post - stud) . u
    h = (x - cx) * ux + (y - cy) * uy - Rg
    sides[#sides + 1] = {-ux, -uy, h}
    touch[#touch + 1] = {cx + Rg * ux, cy + Rg * uy}
  end
  local outer, inner = ring_of(x, y, sides)
  return {outer = outer, inner = inner, touch = touch, x = x, y = y, half = b}
end

local function prism(paths, h, shift)
  sketch:new { on = "xy" }
  if paths.many then for _, q in ipairs(paths.many) do sketch:outline { path = q } end
  else sketch:outline { path = paths } end
  return body:extrude { height = h, shift = shift or 0 }
end
local function side_prism(plane, path, from, to)
  sketch:new { on = plane }
  sketch:outline { path = path }
  local back = plane == "xz"
  return body:extrude { height = back and -(to - from) or (to - from), shift = back and -from or from }
end
local function cylinder(x, y, r, a, b)
  sketch:new { on = "xy" }
  sketch:circle { at = {x, y}, radius = r }
  return body:extrude { height = b - a, shift = a }
end
local function revolve(path)
  sketch:new { on = "xz" }
  sketch:outline { path = path }
  return body:revolve {}
end
local function cut(b, tool) body:cut { row = b, tool = tool, apply = true } end
local function fuse(b, tool) body:fuse { row = b, tool = tool, apply = true } end
local function common(b, tool) body:common { row = b, tool = tool, apply = true } end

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


-- the bore of a post: closed by two crossing 45 degree ridges, apex at za; in a tile flat under the top
local function bore(b, post, za, flat)
  if flat then
    local tool = prism(post.inner, flat + 1, -1)
    local x, y = on_path(post.inner)
    body:chamfer { row = tool, size = rc, near = {x, y, flat} }
    cut(b, tool)
    return
  end
  local hw = P / 2
  for _, plane in ipairs { "xz", "yz" } do
    local u = plane == "xz" and post.x or post.y
    local v = plane == "xz" and post.y or post.x
    local tool = prism(post.inner, za + 1, -1)
    common(tool, side_prism(plane, { {u - hw, -1.5}, {u + hw, -1.5}, {u + hw, za - hw}, {u, za}, {u - hw, za - hw} },
      v - hw, v + hw))
    cut(b, tool)
  end
end

-- the roof over the slot and the pockets: a 45 degree roof over every convex piece of them, all joined
local function slot_roof(n, m, folds, H, z)
  local all
  local function piece(poly, faces, mid)
    local tool = prism(poly, H + 2, -1)
    for _, f in ipairs(faces) do
      local a, b = f[1], f[2]
      local nx, ny = -(b[2] - a[2]), b[1] - a[1]
      if (mid[1] - a[1]) * nx + (mid[2] - a[2]) * ny < 0 then nx, ny = -nx, -ny end
      common(tool, wedge(a[1], a[2], math.deg(math.atan(ny, nx)), z))
    end
    if all then fuse(all, tool) else all = tool end
  end
  local W, M = n * P, m * P
  local lo, hi = inner - 0.3, gl + 0.45
  local c = 0.4
  -- in an order in which each one touches what is there already
  piece({ {c, lo}, {W - c, lo}, {W - c, hi}, {c, hi} }, { {{0, inner}, {1, inner}}, {{0, gl}, {1, gl}} }, {W / 2, (inner + gl) / 2})
  piece({ {lo, c}, {hi, c}, {hi, M - c}, {lo, M - c} }, { {{inner, 0}, {inner, 1}}, {{gl, 0}, {gl, 1}} }, {(inner + gl) / 2, M / 2})
  piece({ {W - hi, c}, {W - lo, c}, {W - lo, M - c}, {W - hi, M - c} },
    { {{W - inner, 0}, {W - inner, 1}}, {{W - gl, 0}, {W - gl, 1}} }, {W - (inner + gl) / 2, M / 2})
  piece({ {c, M - hi}, {W - c, M - hi}, {W - c, M - lo}, {c, M - lo} },
    { {{0, M - inner}, {1, M - inner}}, {{0, M - gl}, {1, M - gl}} }, {W / 2, M - (inner + gl) / 2})
  for _, f in ipairs(folds) do piece(f.poly, f.faces, f.mid) end
  return all
end

-- a neck of the wall's width from the straight face at a to the straight face at b (a, b: points on the two faces,
-- straight across from each other), with radius gr where it meets them
local function neck(b, ax, ay, bx, by, h)
  local len = math.sqrt((bx - ax) ^ 2 + (by - ay) ^ 2)
  local ux, uy = (bx - ax) / len, (by - ay) / len
  local function q(s, v) return {ax + ux * s - uy * v, ay + uy * s + ux * v} end
  local function bend(to, c, dir) return arc(to[1], to[2], c[1], c[2], dir) end
  local k, r, o = t / 2, gr, 0.3
  local path
  if len >= 2 * r - 1e-9 then
    path = { q(-o, -k - r), q(0, -k - r), bend(q(r, -k), q(r, -k - r), "right") }
    if len > 2 * r + 1e-9 then path[#path + 1] = q(len - r, -k) end
    path[#path + 1] = bend(q(len, -k - r), q(len - r, -k - r), "right")
    path[#path + 1] = q(len + o, -k - r)
    path[#path + 1] = q(len + o, k + r)
    path[#path + 1] = q(len, k + r)
    path[#path + 1] = bend(q(len - r, k), q(len - r, k + r), "right")
    if len > 2 * r + 1e-9 then path[#path + 1] = q(r, k) end
    path[#path + 1] = bend(q(0, k + r), q(r, k + r), "right")
    path[#path + 1] = q(-o, k + r)
  end
  local tool = prism(path, h, 0)
  fuse(b, tool)
end

local function cells_of(n, m)
  local c = {}
  for i = 0, n - 1 do for j = 0, m - 1 do c[#c + 1] = {i, j} end end
  return c
end

local function part(n, m, H, tile)
  local W, M = n * P, m * P
  local fp = { {0, 0}, {n, 0}, {n, m}, {0, m} }
  local grid = {}
  for i = 1, n - 1 do for j = 1, m - 1 do grid[#grid + 1] = {i, j} end end
  local walls = walls_of(cells_of(n, m), grid, {})
  local pts, folds = folded(fp, walls)
  local fold_out, fold_in = wall_of(pts, w)
  local posts = {}
  for _, c in ipairs(grid) do posts[#posts + 1] = post_at(c, walls) end
  local flat = tile and H - p.top_thick or nil

  local shell = rounded({ {g, g}, {W - g, g}, {W - g, M - g}, {g, M - g} }, { gr + t, gr + t, gr + t, gr + t })
  local shell_in = rounded({ {inner, inner}, {W - inner, inner}, {W - inner, M - inner}, {inner, M - inner} }, { gr, gr, gr, gr })
  local b = prism(shell, H)
  body:chamfer { row = b, size = p.bed_chamfer, near = {W / 2, g, 0} }
  body:chamfer { row = b, size = tile and p.tile_chamfer or p.top_chamfer, near = {W / 2, g, H} }

  -- the slot between the shell and the folded wall
  local air = prism({ many = {shell_in, fold_out} }, flat and flat + 1 or H + 2, -1)
  if flat then
    for _, q in ipairs { shell_in, fold_out } do
      local x, y = on_path(q)
      body:chamfer { row = air, size = rc, near = {x, y, flat} }
    end
  else
    common(air, slot_roof(n, m, folds, H, H - p.top_thick - 1.3))
  end
  cut(b, air)

  -- inside the folded wall, round the posts
  local paths = {fold_in}
  for _, q in ipairs(posts) do paths[#paths + 1] = q.outer end
  air = prism({ many = paths }, flat and flat + 1 or H + 2, -1)
  if flat then
    for _, q in ipairs(paths) do
      local x, y = on_path(q)
      body:chamfer { row = air, size = rc, near = {x, y, flat} }
    end
  else
    -- a 45 degree cone under every stud, the bore open above it
    local top = H - p.top_thick
    local cones
    for i = 0, n - 1 do
      for j = 0, m - 1 do
        local c = revolve { {0, -1}, {Rb + top + 1, -1}, {Rb, top}, {Rb, H + 1}, {0, H + 1} }
        row:place { row = c, by = {(i + 0.5) * P, (j + 0.5) * P, 0} }
        if cones then fuse(cones, c) else cones = c end
      end
    end
    common(air, cones)
  end
  cut(b, air)
  for _, q in ipairs(paths) do
    local x, y = on_path(q)
    body:chamfer { row = b, size = lead, near = {x, y, 0} }
  end
  for _, q in ipairs(posts) do bore(b, q, H - p.top_cover, flat) end

  if p.tie == 1 then
    local h = H - p.top_thick
    local half = (P - p.post_gap) / 2
    local far = gl + w                                        -- the inner face of the folded wall at a lobe
    neck(b, P, inner, P, gl, h)                               -- shell to folded wall: one, front, between two studs
    -- folded wall to the posts, at lobes between two studs, onto the straight face of a post that looks at no stud:
    -- each post of the first and of the last row from the front and from the back; in the rows between, the outer
    -- posts from the sides, the ones further in from their neighbour
    for i = 1, n - 1 do neck(b, i * P, far, i * P, P - half, h) end
    for j = 2, m - 1 do
      local y = j * P
      if j == m - 1 then
        for i = 1, n - 1 do neck(b, i * P, M - far, i * P, y + half, h) end
      else
        neck(b, far, y, P - half, y, h)
        for i = 2, n - 2 do neck(b, (i - 1) * P + half, y, i * P - half, y, h) end
        if n > 2 then neck(b, W - far, y, (n - 1) * P + half, y, h) end
      end
    end
  end

  if not tile then
    for i = 0, n - 1 do
      for j = 0, m - 1 do
        fuse(b, stud((i + 0.5) * P, (j + 0.5) * P, H))
      end
    end
  end
  for i = 1, marks do
    local x = W / 2 + (i - (marks + 1) / 2) * 3.5
    sketch:new { on = "xy" }
    sketch:rect { from = {x - 0.9, g - 1}, to = {x + 0.9, g + 0.4} }
    cut(b, body:extrude { height = 4, shift = -1 })
  end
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
