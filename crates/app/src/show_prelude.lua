-- The Lua side of a show (code_show.rs): a command and a call of `ui` hand out to the window and wait for its answer.
-- `here` gives the line of the script. Each function of the program gives true and its answer, or false and the words of a refusal.
local here = ...
local yield = coroutine.yield
local pack, unpack = table.pack, table.unpack
local setmetatable, tostring, error = setmetatable, tostring, error
-- (the script itself has no coroutines, as every script)
coroutine = nil

local function raw(space, verb, a, b)
  return yield("command", space, verb, a, b, here())
end

local function open(path, env)
  if type(path) ~= "string" then return false, 'run: a file is named in quotes: run("part.cdf")' end
  return yield("run", path, env, here())
end

local made = {}
local ui = {}
setmetatable(ui, {
  __metatable = "commands",
  __index = function(_, name)
    local f = made[name]
    if f then return f end
    f = function(a, b)
      if a == ui then a = b end
      local r = pack(yield("ui", tostring(name), a, here()))
      if not r[1] then error(r[2], 2) end
      return unpack(r, 2, r.n)
    end
    made[name] = f
    return f
  end,
  __newindex = function() error("ui is the space of the calls ui:...; it cannot be changed", 2) end,
})

return raw, open, ui
