# How the pictures of the tools are drawn

The rules were read from a drawing of the menu of a face that the owner made on 2026-12-29 ("let us make the
pictures of the tools more readable"). Pictures drawn after that day follow them; the others are redrawn by and by.

## What makes a picture readable
1. One idea per picture: what the tool does, nothing else.
2. The body is blue (outline and light fill): a plain cube for Fillet and Chamfer; for Pull a face on the ground with a block on it; for Sketch on it a flat slab.
3. What the tool makes or acts on is orange and filled: the round corner, the cut corner, the arrow, the dimension line.
4. Taking away is red and solid: the scissors.
5. Big, simple shapes that use the whole box (about 1 to 23 of 24). No hairlines for the thing that matters.
6. Few colours: blue, orange, red, and the neutral ink for a tool that only helps (the pencil and the marks under it are white, not orange).


## Where the pictures differ from the drawing, on purpose
- Arrows: the drawing's Move has open chevron heads; ours are solid triangles (they hold at 16 px and in black and white).
- The orange of the corners is the full ink (`a#`), the drawing has a muted fill with a bright rim. Full ink prints black, so Fillet and Chamfer differ on a black and white printer.
- The lines of the drawing are about 1.7 px at menu size; the program draws every line 1 px up to 41 px (`line_width` in icons_paint.rs). Outlines of bodies stay 1 px.

## Rules for part 2
- Box 24 x 24. Use it: leave 1 unit of margin at most.
- A line that must be bold (arrow shaft, blade, dimension line) is a narrow closed quad with the mark `#` (width 1.2 to 1.5 units gives about 2 px at 22).
- Body: `b+` for the sides, `b^` for the top face. Result or action: `a#`. A surface that only shows where the action goes: `a+` (the top of the block in Pull). Removing: `r#`. Helper tool: `l`.
- The program fills all shapes first and draws ALL outlines afterwards. So no edge may run under a shape that lies on top: cut the face round it (see the top face of sketch.on_face).
- A cube for edge tools: front face 2,7 to 17,22, depth 5 up and to the right. Fillet: radius 10. Chamfer: from 8,7 to 17,16. Keep the same cube so that only the corner differs.
- Look at 16, 20, 22, 24, 32 px, dark, light, black and white, before handing in.
- A changed thing may recolour its variants (`<id>.a` ...), which take the token of each stroke that equals one of the thing. Give such a variant a line of its own in icons-roles.txt.
- The same tool has the same picture everywhere (ribbon, menu, corner list).

## Added with the thirty of part 1b (a proposal until the owner has seen them)
- Two cubes, each with one job: the oblique cube above for edge tools; an isometric cube where the picture says "which face" (planes XY, XZ, YZ, shell).
- A plane is that cube with one face filled violet. Violet also marks an axis (revolve).
- Sketch geometry that already exists stays green, as in the rest of the program.
- Two bodies (boolean, copy, instance): the source blue, the made or acting one orange.
- Kept as one source: tools/icons/g_menu.py and tools/icons/g_next.py (thick filled shapes); they lie over the older groups.
