-- A lesson: a toy brick, 2 x 2, of full height, shown in the window.
-- Open this file (File > Open) and watch. Space pauses, Esc stops; your project comes back afterwards.
-- Without a window:  cadaster --run "theatre 2_1_brick-2x2.cdc"
--
-- Body 32 x 32 x 19.2, four studs 9.6 across and 3.6 high, walls and ceiling 3.2,
-- a tube 13.0 outside and 9.6 inside from the ceiling to the bottom. One body.
-- The floor of this program is the plane XZ and Y points up: a point of the brick is
-- { x, height, -y of the floor sketch }.

local function note(text, seconds)
  ui:say{ text, at = "top", wait = false, seconds = seconds or 4 }
end

-- A click on the empty view: nothing stays picked, so no arrows and no coloured lines are on the brick.
local function let_go()
  ui:click{ empty = true }
end

ribbon:choose { set = "direct" }
ui:pace(1)
ui:code("off")          -- the lines of this file are not shown; "line" shows them
ui:say{ text = "A toy brick, 2 x 2, of full height", at = "top", seconds = 3 }

-- 1. the block
note("Start on the floor: a new sketch on the XZ plane", 4)
ui:press("Modeling | New | XZ")
ui:wait(1)
ui:wheel{ turns = 4, at = { 16, 16 } }
ui:wait(1)

note("A square 32 x 32: click the corner, type the width, Tab, the height", 6)
ui:press("Modeling | Draw | Rectangle")
ui:click{ at = { 0, 0 } }
ui:move{ at = { 25, 22 } }
ui:type("32")
ui:key("tab")
ui:type("32")
ui:key("enter")
ui:wait(1.5)

note("Pull the square up 19.2 mm: the full height of a brick", 5)
ui:press("Modeling | Model | Pull")
ui:type("19.2")
ui:wait(1)
ui:key("enter")
ui:wait(1)
ui:press("View | Viewing | View Dir > Corner")
ui:press("View | Viewing | Fit")
let_go()
ui:wait(2)

-- 2. hollow, from below (before the studs, so that they stay solid)
note("Hollow it before the studs go on, so that the studs stay solid", 4.5)
ui:press("View | Viewing | View Dir > Bottom")
ui:wait(3.5)
note("Shell: walls 3.2 thick, and the bottom face stays open", 6)
ui:press("Modeling | Model | Shell")
ui:click{ point = { 16, 0, -16 } }    -- the face that stays open
ui:type("3.2")                        -- the thickness of the walls
ui:wait(1.5)
ui:key("enter")
ui:wait(2.5)

-- 3. the four studs
note("Now the studs: back to the corner view", 3)
ui:press("View | Viewing | View Dir > Corner")
let_go()
ui:wait(2)
note("Double click the top face: a new sketch lies on it", 4)
ui:click{ point = { 16, 19.2, -16 }, double = true }
ui:wait(2.5)
note("Four circles of 9.6, centers 8 and 24 mm from the corner", 8)
ui:press("Modeling | Draw | Circle")
for _, stud in ipairs { { 8, 8 }, { 24, 8 }, { 24, 24 }, { 8, 24 } } do
  ui:click{ point = { stud[1], 19.2, -stud[2] } }
  ui:type("9.6")
  ui:key("enter")
end
ui:wait(1.5)
note("One pull of 3.6 raises all four studs at once", 5)
ui:press("Modeling | Model | Pull")
ui:type("3.6")
ui:wait(1)
ui:key("enter")
ui:wait(2)

-- 4. the tube inside
note("Below, a tube grips the studs of the brick underneath", 4.5)
ui:press("View | Viewing | View Dir > Bottom")
ui:wait(3.5)
note("Double click the ceiling inside: the tube starts there", 4)
ui:click{ point = { 8, 16, -8 }, double = true }
ui:wait(2.5)
note("Two circles about one center: 13 outside, 9.6 inside", 6)
ui:press("Modeling | Draw | Circle")
for _, across in ipairs { "13", "9.6" } do
  ui:click{ point = { 16, 16, -16 } }
  ui:type(across)
  ui:key("enter")
end
ui:wait(1.5)
note("Pull the ring 16 mm: from the ceiling down to the bottom", 5)
ui:press("Modeling | Model | Pull")
ui:type("16")
ui:wait(1)
ui:key("enter")
ui:wait(3)

-- 5. look at it
note("The finished brick from above", 3.5)
ui:press("View | Viewing | View Dir > Corner")
ui:press("View | Viewing | Fit")
let_go()
ui:wait(2.5)
note("Hold the middle button and move: the brick turns over", 5)
ui:turn{ up = 135 }
ui:wait(3)
note("Inside: thin walls, the ceiling and the tube in the middle", 4)
ui:wait(4)

-- 6. save
note("Save it under a name", 3)
ui:press("File | Project | Save as")
ui:type("brick-2x2")
ui:wait(1)
ui:key("enter")
ui:wait(1.5)
ui:press("View | Viewing | View Dir > Corner")
ui:press("View | Viewing | Fit")
ui:wheel{ turns = 1, point = { 16, 12, -16 } }
ui:move{ empty = true }
ui:wait(0.5)
ui:say{ text = "Done: a brick 32 x 32, 19.2 high, with four studs", at = "top", seconds = 6 }
