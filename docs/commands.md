# CADaster commands

The text the program gives through `cad_help` (MCP). The same commands are written by the mouse, stand in `project.cadaster` and run with `cadaster --run "cmd; cmd"`.

```
# basics
A project is a tree of rows: assemblies, parts, planes. Every row has a NAME that is used once; in commands a name with spaces goes in double quotes.
One part is ACTIVE: sketch and body commands go to it. A part is made of sketches in order: the first makes the body, later ones lie on a flat face and add to or cut from it.
One sketch of the active part is OPEN: drawing commands go into it. Units: mm, degrees. Sketch coordinates are x y in the plane of the sketch.
Typical: part Plate / rect 0 0 60 40 / circle 30 20 5 / extrude 10 / sketch cut on 1 top / circle 10 10 3 / extrude 4 cut
Check with cad_state and cad_measure. A command that fails changes nothing and says why.
Topics for cad_help: sketch, extrude, tree, place, sheet, direct, standard, marks, thread, files.

# sketch
rect x1 y1 x2 y2                      a rectangle (closed outline) by two opposite corners
poly x1 y1 x2 y2 x3 y3 ...            a closed outline through these points
ngon cx cy sides across_flats turn    a regular polygon: ngon 0 0 6 30 30 is a hexagon 30 across flats
circle cx cy radius                   a circle (radius, not diameter)
chain x1 y1 x2 y2 ...                 an OPEN chain of lines: the profile of a bent sheet
An outline inside a larger one becomes a hole when extruded.
len <line> <mm>   dia <circle> <mm>   set the length of a line or the diameter of a circle (numbers from 0, in drawing order)
moveline <line> dx dy   movecircle <circle> dx dy   move an outline or a circle
aux x y dx dy                         a helper line through a point in a direction (not part of the body)
clear                                 empty the open sketch
edit <n>                              open sketch n of the active part (from 1): later commands change it, the body follows
sketch add on <n> top                 a new sketch on the top of what sketch n made; it will add material
sketch cut on <n> top|floor|bottom    a new sketch that will cut: top (end of an added pull), floor (bottom of a cut), bottom (under the first body)
A sketch made with "on" follows that sketch when its height changes; its origin and axes are those of sketch n.

# extrude
extrude <mm>                          pull the open sketch straight; for the first sketch of a part a height below 0 goes to the other side
extrude <mm> add|cut                  for a sketch on a face: add material or cut that deep
extrude <mm> [add|cut] angle <deg>    with a draft angle: the walls lean inward
extrude <mm> twist <deg>              first sketch only: the outline turns evenly by that angle while it is pulled (a helical gear); below 0 turns the other way
helix <pitch mm> <turns>              first sketch only: the closed outline of lines, to the right of the vertical line x = 0, goes round that line and climbs the pitch per turn (a thread ridge, a spring); pitch below 0: left hand; the outline must be lower than the pitch
revolve                               first sketch only: the closed outline of lines is turned a full turn around the vertical line x = 0 of the sketch
chamfer <deg>                         sketch on a face with ONE circle: everything outside the cone through that circle is cut away (30 for bolt heads and nuts)

# tree
part [name]                           a new part (it becomes active, its first sketch is open) on the current plane
assembly [name]                       a new assembly; new parts go into it
plane ox oy oz ux uy uz vx vy vz nx ny nz [name]   a new plane: origin, x axis, y axis, normal; new parts are sketched on it
pick <row>                            make a part active, or choose the assembly or plane for new parts; pick root: new parts go to the top level
rename <row> <new name>               delete <row>      hide <row>      show <row>
move <row> <assembly>|root            put a row into an assembly or to the top level
copy <row>                            a part of its own with the same sketches
instance <row>                        the same part once more (it follows every change of the part)
list                                  the tree as text

# place
place dx dy dz <row> [row ...]        move rows by a step in space
turn x|y|z <deg> cx cy cz <row> [row ...]   turn rows around an axis of space through the point cx cy cz
A new copy or instance lies exactly on the original until it is placed.

# sheet
sheet <thickness> <inside_radius> <k> [length <mm>] [flip]
  first sketch only. A closed outline becomes a flat sheet of the thickness. An open chain becomes the profile of a bent sheet pulled to the length: every corner is a bend with the inside radius; the drawn lines are one surface, the material lies on their left (flip: right). k: where the fibre that keeps its length lies, from the inside, as part of the thickness (0.33 is usual for radius = thickness).
flat <row>                            the flat pattern of a bent sheet as a new part beside it

tray <width> <depth> <t> <r> <k> <angle> <length> [<angle> <length> ...]   a box folded from one sheet: the floor rectangle, then the same bends on all four sides: up by the angle (90 = upright, less = leaning outward), a straight piece of that length; further pairs bend the rim back outward. The walls meet at the corners. Example: tray 200 120 4 10 0.4 90 50. First body of a part only. flat "<tray>" [gap <mm>] makes its flat blank as a new part: gap is the distance between neighbouring walls at the corners when folded

# direct
newsketch [name]                      a sketch of its own (a row [S]) on the current plane; draw into it with the sketch commands
make <mm> [angle <deg>] ["<sketch>" ...]   DIRECT modeling: every separate outline of the active sketch (or of the sketches named) becomes a new part of its own, pulled to the height (below 0: the other side); holes inside an outline stay holes. The sketch stays and is free of the parts
cut "<part>" by "<tool>"          the tool part is cut out of the part where it stands; fuse "<part>" with "<tool>" joins it on; common "<part>" with "<tool>" keeps what both hold. The tool is hidden and stays a part: move it and the part follows. combine "<part>" off takes all of it back. Bodies with flat faces only for now
material <name> | material off        the material of the active part (a name of library/materials.lua): color and mass
color #rrggbb | color off             a color of its own for the active part (wins over the material)
eye <sketch number> on|off            show or hide a sketch of the active part among the bodies

# standard
bolt M8 30 [name]                     a hexagon bolt from library/fasteners-metric.lua: thread size and length. Its origin lies under the head, the shank runs along +Z. Place it with: place dx dy dz "Bolt M8x30"
nut M8 [name]                         a hexagon nut; its origin lies in the middle of its lower face
washer M8 [name]                      a plain washer, lying on z = 0
A bolt carries a hidden NEGATIVE BODY: a cylinder as wide as the clearance hole and as long as the shank. Wherever the bolt stands, that hole is cut out of every other part it reaches (not out of standard parts); move the bolt and the hole moves. list shows "cut by negative bodies" or why a hole could not be cut. The bolt may stand in any direction, but each time its hole goes into or out of the material it must lie inside one flat face, clear of edges, round faces and other holes; a hole that cannot be cut is left out.
countersunk M6 20 [name]              a countersunk screw with a hexagon socket: the top of its head is z = 0; it cuts its hole and its countersink
capscrew M6 16 [name]                 a socket head cap screw: origin under the head; its negative body has a counterbore, cut where the head is sunk into material
washer M8 thick                       a thick washer (DIN 7349)
stud M12 30 [name]                    a weld stud: its weld face is z = 0, it stands along +Z; no hole
hole <diameter> <from> <to> [cone <diameter> <angle> | step <diameter> <depth>]   gives the ACTIVE part a negative body of its own: a hole around its axis (the normal of its first sketch through its origin), from..to mm along it, with a countersink or a counterbore at its start; hole off removes it
threadform <angle>                    the active threaded standard part is printed (STL) with this angle between the flanks: 60 metric, 90 prints without supports
detail holes on|off, detail sinks on|off, detail chamfer <mm>   switches of the program (not steps of the project): whether negative bodies cut holes, whether with countersinks and counterbores, and a chamfer on the hole edges
standard <text> | standard off        marks the active part as a standard part (it is then not cut by negative bodies)

# marks
mark <x> <y> <name>                   a named point in the open sketch (mark <name> off removes it). Marks say where bolts go
fix "<row>" on "<part>" <mark> [flip]   the row (a bolt) is put with its origin on the mark and its Z along the normal of that sketch (flip: the other way); it follows the part from then on. fix "<row>" off frees it
join "<part>" <mark> to "<other>" <mark>   the part is moved (not turned) so that its mark lies on the axis through the mark of the other part, and follows that part; along the axis it keeps its place. A second join of the same part is only checked. join "<part>" off
Typical: a mark 15 mm from the left edge in the sketch of one plate, a mark 15 mm from the right edge in the other, join them, fix the bolt on one mark: move either plate and the bolt and both holes stay right.

# thread
thread <circle> <diameter> <pitch> [length]   a thread TAG on the cylinder or hole made by a circle of the open sketch (thread 0 20 2.5 is M20). The body stays smooth; the tag is a note that is shown and listed.
thread <circle> off                   removes the tag

# files
The project is kept in project.cadaster next to the program after every command (the list of commands that made it).
cad_save_step writes STEP files, cad_save_stl STL files (threaded standard parts with their real thread). undo takes back the last command.
```
