--[[
  CADaster library: aluminium T-slot construction profiles, generic slot geometry.
  Format: LuaML (Lua syntax as data, nothing is run): https://github.com/darkfrei/LuaML

  Meant to hold, per slot series and profile size: slot_width, slot_depth, inner_width
  (the T-slot behind the opening), core_hole, corner_radius, in mm.

  The table is EMPTY on purpose. The rule for this file was: only numbers found in the
  drawings of at least two manufacturers. In this session (2026-12-20) no number could be
  read from two manufacturers' drawings: the drawings are pictures or PDF sheets whose
  dimensions do not come out as text, and the manufacturers do not share one geometry
  (a "slot 8, 40 mm" profile of one maker is a "10 mm slot, 40 mm" profile of another).
  What was found, one source each, is listed in research-library-b.md and not here.
]]

t_slot_profiles = {

}
