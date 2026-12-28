-- A lesson: a plate with four holes, shown in the window.
-- Open this file (File > Open) and watch. Space pauses, Esc stops; your project comes back afterwards.
-- Without a window:  cadaster --run "theatre plate-with-four-holes.cdc"

ribbon:choose { set = "direct" }
ui:pace(1)
ui:say{ text = "A plate with four holes", at = "top", seconds = 2.5 }

ui:say{ "A new sketch on the XY plane", at = "top", wait = false, seconds = 2 }
ui:press("Modeling | New | XY")

ui:say{ "Rectangle: the first corner at the origin, then type the width and the height", at = "top", wait = false, seconds = 4 }
ui:press("Modeling | Draw | Rectangle")
ui:click{ at = { 0, 0 } }
ui:move{ at = { 65, 45 } }
ui:type("80")
ui:key("tab")
ui:type("50")
ui:key("enter")

ui:say{ "Pull: type the height, Enter accepts", at = "top", wait = false, seconds = 3 }
ui:press("Modeling | Model | Pull")
ui:type("12")
ui:key("enter")
ui:press("View | Viewing | Fit")

ui:say{ "Four holes: click the top face, type the two distances from its edges", at = "top", wait = false, seconds = 5 }
for _, hole in ipairs { { 10, 10 }, { 70, 10 }, { 70, 40 }, { 10, 40 } } do
  ui:press("Modeling | Model | Remove > Hole")
  ui:click{ point = { hole[1], hole[2], 12 } }
  ui:click{ field = "From edge 1" }
  ui:type("10")
  ui:click{ field = "From edge 2" }
  ui:type("10")
  ui:key("enter")
end

ui:say{ "Save it", at = "top", wait = false, seconds = 2 }
ui:press("File | Project | Save as")
ui:type("plate-four-holes")
ui:key("enter")

ui:say{ "Hold the middle button and move: the plate turns", at = "top", wait = false, seconds = 3 }
ui:hold{ point = { 95, 20, 12 }, mouse = "middle" }
ui:move{ point = { 70, -25, 12 } }
ui:release()
ui:say{ text = "That is all: a plate 80 x 50 x 12 with four holes", at = "top", seconds = 2.5 }
