-- What a script of CADaster (.cdc) finds: the spaces of the commands, params, run, print, and the safe part of Lua (code.rs).
-- `raw` and the others are functions of the program; each gives true and its answer, or false and the words of a refusal.
local raw, told, open_file, close_file, param, name_of, place, spaces, verbs_of, taken, rows_of = ...
local error, pcall, type, select, tostring, next, pairs, rawget, rawset, setmetatable, getmetatable = error, pcall, type, select, tostring, next, pairs, rawget, rawset, setmetatable, getmetatable
local pack, unpack, sort, concat = table.pack, table.unpack, table.sort, table.concat

-- (level 0: the words have their place already)
local function good(ok, ...)
  if ok then return ... end
  error((...), 0)
end

-- a thing a command made. It holds the number of its row, which stays when it gets another name
local handle = { __name = "handle", __metatable = "handle" }
handle.__index = function(h, k)
  if k == "name" then return good(name_of(h)) end
  if k == "row" or k == "step" then return nil end
  error("a handle has a name (plate.name) and nothing called " .. tostring(k) .. "; what a part measures is asked: measure:volume { row = plate }", 2)
end
handle.__tostring = function(h) return good(name_of(h)) end
handle.__eq = function(a, b) return rawget(a, "row") == rawget(b, "row") and rawget(a, "step") == rawget(b, "step") end
handle.__newindex = function() error("a handle holds nothing of its own; keep it in a table: { part = plate, height = 5 }", 2) end

local function space(name)
  local verbs, made = verbs_of(name), {}
  local t = {}
  return setmetatable(t, {
    __metatable = "commands",
    __index = function(_, verb)
      if made[verb] then return made[verb] end
      local f = function(a, b, c)
        if a == t then a, b = b, c end
        return good(raw(name, tostring(verb), a, b))
      end
      made[verb] = f
      return f
    end,
    __newindex = function() error(name .. " is the space of the commands " .. name .. ":...; it cannot be changed", 2) end,
    __pairs = function() return next, verbs, nil end,
  }), verbs
end

-- the safe part of Lua
local base = {}
for _, k in pairs { "assert", "error", "getmetatable", "ipairs", "next", "pairs", "pcall", "rawequal", "rawget", "rawlen", "rawset", "select", "setmetatable", "tonumber", "tostring", "type", "xpcall", "_VERSION", "string", "math", "utf8", "table" } do base[k] = _G[k] end
string.dump = nil
math.randomseed(1)

local commands = {}
for _, n in pairs(spaces) do
  local s, verbs = space(n)
  if base[n] then
    -- (table is a library of Lua and a space: both)
    setmetatable(base[n], { __index = function(_, k) if verbs[k] then return s[k] end end })
  else
    commands[n] = s
  end
end

-- `choose { ... }` and `number { ... }` only pack what they are given: the program reads it where the parameter is declared
-- (code_values.rs). Anywhere else the pack is refused
local packed = { __name = "param_spec", __metatable = "param_spec" }
local function alone() error("choose { ... } and number { ... } stand only behind params.name =", 2) end
for _, m in pairs { "__index", "__newindex", "__add", "__sub", "__mul", "__div", "__mod", "__pow", "__unm", "__lt", "__le", "__concat", "__len", "__call", "__tostring" } do packed[m] = alone end
base.choose = function(list, more) return setmetatable({ "choose", list, more }, packed) end
base.number = function(t) return setmetatable({ "number", t }, packed) end

-- the rows of a table of an add-on, or of a file beside the code
base.rows_of = function(name, table) return good(rows_of(name, table)) end

local SHOWN = 12   -- so many values a refusal names (code_values.rs has the same)

local function word_of(v)
  if type(v) == "number" then return ("%.14g"):format(v) end
  return tostring(v)
end

local function short_list(all)
  local out = {}
  for i = 1, math.min(#all, SHOWN) do out[i] = word_of(all[i]) end
  local more = #all > SHOWN and " ... (" .. #all .. " in all)" or ""
  return concat(out, ", ") .. more
end

-- the values of one field, in the order of the rows; or the words of why there are none
local function values_of(whose, rows, field, how)
  if type(rows) ~= "table" or type(field) ~= "string" then return nil, whose .. " takes a list of rows and the name of a field: " .. how end
  local out, at, names, seen = {}, {}, {}, {}
  for i = 1, #rows do
    local r = rows[i]
    if type(r) ~= "table" then return nil, whose .. ": row " .. i .. " is not a table { ... }" end
    if r[field] ~= nil then
      out[#out + 1] = r[field]
      at[#out] = r
    end
    for k in pairs(r) do
      if type(k) == "string" and not seen[k] then
        seen[k] = true
        names[#names + 1] = k
      end
    end
  end
  if #rows == 0 then return nil, whose .. ": the table has no rows" end
  if #out == 0 then
    sort(names)
    return nil, whose .. ": no row has a field " .. field .. "; the fields are: " .. concat(names, ", ")
  end
  return out, at
end

base.column = function(rows, field)
  local out, why = values_of("column", rows, field, 'column(rows, "size")')
  if not out then error(why, 2) end
  return out
end

local function close_to(a, b) return math.abs(a - b) <= 1e-9 * math.max(1, math.abs(a), math.abs(b)) end

base.lookup = function(rows, field, value, way)
  local all, at = values_of("lookup", rows, field, 'lookup(rows, "size", "M8")')
  if not all then error(at, 2) end
  if way == nil then
    for i, x in ipairs(all) do
      if x == value or (type(x) == "number" and type(value) == "number" and close_to(x, value)) then return at[i] end
    end
    local kinds, once, list = {}, {}, {}
    for _, x in ipairs(all) do
      kinds[type(x)] = true
      if not once[x] then
        once[x] = true
        list[#list + 1] = x
      end
    end
    local hint = (type(value) == "string" and kinds.number and not kinds.string and tonumber(value)) and " (a text; the field holds numbers: write it without quotes)" or ""
    error("lookup: no row with " .. field .. " = " .. word_of(value) .. hint .. "; there are " .. short_list(list), 2)
  end
  if way ~= "nearest" and way ~= "at least" and way ~= "at most" then
    error('lookup: "' .. tostring(way) .. '" is no way to look: "nearest", "at least" or "at most"', 2)
  end
  if type(value) ~= "number" then error('lookup: "' .. way .. '" is for numbers, and ' .. word_of(value) .. " is none", 2) end
  local best, low, high
  for i, x in ipairs(all) do
    if type(x) == "number" then
      low, high = math.min(x, low or x), math.max(x, high or x)
      local fits = way == "nearest" or close_to(x, value) or (way == "at least" and x > value) or (way == "at most" and x < value)
      if fits then
        local b = best and all[best]
        local better
        if not b then better = true
        elseif way == "at least" then better = x < b
        elseif way == "at most" then better = x > b
        else
          -- as near on both sides: the larger one
          local d, e = math.abs(x - value), math.abs(b - value)
          better = close_to(d, e) and x > b or (not close_to(d, e) and d < e)
        end
        if better then best = i end
      end
    end
  end
  if not best then
    if not low then error('lookup: "' .. way .. '" is for numbers, and ' .. field .. " holds none", 2) end
    local edge = way == "at least" and "the largest is " .. word_of(high) or "the smallest is " .. word_of(low)
    error("lookup: no row with " .. field .. " " .. way .. " " .. word_of(value) .. "; " .. edge, 2)
  end
  return at[best]
end

base.print = function(...)
  local t = pack(...)
  for i = 1, t.n do t[i] = tostring(t[i]) end
  good(told(concat(t, "\t")))
end

-- one script, with names and parameters of its own. `given`: what its parameters are set to from outside
local function script(given)
  local env, params, store, order, own = {}, {}, {}, {}, {}
  for k, s in pairs(commands) do own[k] = s end
  setmetatable(params, {
    __metatable = "params",
    __index = function(_, k)
      if store[k] ~= nil then return store[k] end
      error((good(taken(k, order))), 2)
    end,
    __newindex = function(_, k, v)
      if type(k) ~= "string" then error("a parameter has a name: params.wall = 2", 2) end
      if store[k] ~= nil then error("the parameter " .. k .. " is declared already; what changes is a variable: local " .. k .. " = params." .. k, 2) end
      local ok, x = param(k, v, given[k])
      if not ok then error(x, 2) end
      store[k] = x
      order[#order + 1] = k
    end,
    __pairs = function() return next, store, nil end,
  })
  own.params = params
  own.run = base.run
  setmetatable(env, {
    __metatable = "script",
    __index = function(_, k)
      local v = own[k]
      if v ~= nil then return v end
      return base[k]
    end,
    __newindex = function(t, k, v)
      if k == "params" and type(v) == "table" then
        local names = {}
        for n in pairs(v) do names[#names + 1] = tostring(n) end
        sort(names)
        for _, n in pairs(names) do params[n] = v[n] end
      elseif own[k] ~= nil then
        error(k .. " is the name of " .. (commands[k] and "the commands " .. k .. ":..." or "a part of the program") .. "; call yours something else, for example my_" .. k, 2)
      else
        rawset(t, k, v)
      end
    end,
  })
  rawset(env, "_G", env)
  -- what was given and is no parameter
  local function rest()
    local more = {}
    for k in pairs(given) do if store[k] == nil then more[#more + 1] = k end end
    sort(more)
    if more[1] then return good(taken(more[1], order)) end
  end
  return env, rest
end

-- runs the text the program opened (its frame is on top); what it returned
local function go(compiled, env, rest)
  local r = pack(pcall(compiled))
  if r[1] then
    local more = rest()
    if more then r = { false, more } end
  end
  close_file()
  if not r[1] then error(r[2], 0) end
  return r
end

base.run = function(path, given, more)
  if more ~= nil or (given ~= nil and type(given) ~= "table") then error('run takes a file and a table of parameters: run("leg.cdc", { length = 80 })', 2) end
  local own = {}
  for k, v in pairs(given or {}) do own[k] = v end
  local env, rest = script(own)
  local at = place()
  local kind, x, before = good(open_file(path, env, given ~= nil))
  if kind ~= "code" then return x end
  local ok, r = pcall(go, x, env, rest)
  if not ok then
    if type(r) == "string" then r = r .. " (run from " .. at .. ")" end
    error(r, 0)
  end
  if r.n > 1 then return unpack(r, 2, r.n) end
  return good(name_of(before))
end

-- the script itself
local function main(compile, given)
  local env, rest = script(given)
  local r = go(good(compile(env)), env, rest)
end

return main, handle
