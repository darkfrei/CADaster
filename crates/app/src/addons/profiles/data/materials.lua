--[[
  CADaster add-on "profiles": the materials offered for profiles.
  Format: LuaML (Lua syntax as data, nothing is run): https://github.com/darkfrei/LuaML

    name      the short name: in commands, in paths of the settings, in the list of parts
    material  its name in the library of materials of the program: density and colour come from
              there and are not repeated here
    also      other names a person may type; the command writes `name`
    title     a few words for the list

  Whether a size exists in a material is a setting (profiles.on, profiles.off).
]]

materials = {
  { name = "S235", material = "Steel S235", also = { "S235JR", "St37" }, title = "structural steel" },
  { name = "S355", material = "Steel S355", also = { "S355J2", "St52" }, title = "structural steel, stronger" },
  { name = "1.4301", material = "Stainless 1.4301 (304)", also = { "A2", "V2A", "304" }, title = "stainless" },
  { name = "1.4404", material = "Stainless 1.4404 (316L)", also = { "A4", "V4A", "316L" }, title = "stainless, resists chlorides better" },
  { name = "EN AW-6060", material = "Aluminium EN AW-6060", also = { "6060" }, title = "aluminium, extruded" },
}
