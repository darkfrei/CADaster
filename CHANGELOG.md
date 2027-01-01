# Changelog

All notable changes to CADaster, newest version first. Russian version: [CHANGELOG.ru.md](CHANGELOG.ru.md).

## 0.0.161 (2027-01-01)

Mirror takes several parts at once and says for each, before OK, whether one body comes out.

### Added
- **Mirror for several parts**: select them (or Ctrl + click while the panel is open); the panel says "Parts: 3", lists
  them and shows the images of all. Each part is mirrored by itself about the same plane; parts are never fused with each
  other. One command line, one undo.
- **The check before OK, for each part**: "one body", "does not reach the plane (would be two bodies)", "on the side that
  goes (nothing would be left)", "its own image already".
- **What happens to the others**, remembered (`mirror.others`): "Only those that make one body" (default; the others stay
  as they are) or "The others as new parts". The answer says per part what happened.
- Command: `mirror join|replace|part row A.1 B.1 "C 2.1" about <plane> [keep ...] [others new]`.

### Known
- A protected part among several makes OK refuse the whole line; the panel does not say so beforehand.

## 0.0.160 (2027-01-01)

Mirror is one tool with three ways: join the image to the part, replace the other half, or make a new part. Hide, Show and Delete work on all selected rows.

### Added
- **Mirror** (Modeling > Model; in the set default: Model > Combine > Mirror body). **Join**: the part and its mirror image
  become one body, one line in its history, one undo, no second row. **Replace half**: what lies beyond the plane goes and
  the image of the other half takes its place (Flip side keeps the other half). **New part**: the image as a part of its own.
  The way used last is remembered (`mirror.way`).
- **The plane is clicked**: a flat face at any angle, a plane of the origin, a sketch, a straight edge or a sketch line; or
  XY, XZ, YZ. Distance moves it. The image is shown as a pale ghost with the volume and faces of the result.
- A part can be mirrored again and again: a quarter becomes a half becomes the whole. Faces that go on over the plane are one face.
- Commands `mirror join`, `mirror replace`, `mirror part`; in code `row:mirror_join`, `row:mirror_replace`, `row:mirror_part`.

### Changed
- **Hide, Show and Delete in the menu of a selected row act on every selected row**, with one undo. Before, only the
  clicked row was taken. Open, Rename and Section here stay for the clicked row.
- Imprint (not built yet) stands under More in Modeling > Model, to make room for Mirror.

### Limits
- Holes of bolts are not mirrored. Parts of several bodies are refused for Join and Replace half (use New part).
- A part with live cuts: Mirror makes them steps of the part first.

## 0.0.159 (2027-01-01)

A sketch looks clearer and stays where it is: white lines, a green line while drawing, the sketch and the view stay after a pull; tabs in a new order.

### Changed
- **New sketch shows what you choose from**: the planes XY, XZ, YZ carry their names lying in the plane, the axes X, Y, Z
  go through the origin with their letters, the plane under the mouse gets a faint fill.
- **Colours of a sketch**: drawn lines are white (light theme: near black) instead of orange, the line being drawn is
  green (`colors.drawing`). The two axis lines of a sketch are lighter and dash-dot (`colors.helper_axis`); other helper
  lines stay dashed. A corner under the mouse is pink. A settings file with the old dark values gets the new ones.
- **A solid line covers a helper line under it**: no dashes show through it or beside it.
- **A sketch stays shown after a pull** (`sketch.hide_after_pull`, off). In 3D a click on a face or an edge of a body
  takes the body, not a used sketch lying under it.
- **The view is not fitted or moved by itself after a body is made or changed** (`view.fit_after_build`, off). Opening
  a file fits as before.
- **The name on a sketch frame is not drawn when it does not fit into the frame.**
- **The name CADaster in What is new** and enlarged words of a show are drawn from the shapes of the letters: sharp.
- **Tabs**: File, Sheet Metal, Modeling, Structure, Feature, 3D Geometry, Analysis, View, Applications, Fasteners last.
  The ribbon opens on Modeling (`start.tab`). An edited ribbon file gets the new places of the add-on tabs too.
- Lessons made before 0.0.159 hide the used sketch and fit the view after a build, as they did.

### Fixed
- A click exactly on the diagonal of a flat face could go through the body.

## 0.0.158 (2027-01-01)

The frame of a sketch says its name in the plane, the open sketch has a faint fill, and the frame can be clicked.

### Changed
- **The label of a sketch frame is the name alone** ("Sketch.1"), lying in the plane of the sketch; from behind it reads
  mirrored, which tells the side. No size, no "on XY". Its height stays the same on the screen (`sketch.name_pixels`).
- **The open sketch has a faint fill**: green from the front, blue from the back (`colors.sketch_front`,
  `colors.sketch_back`, strength `view.sketch_fill_opacity`, 0 = none). Other sketches have none.

### Added
- **The frame is a handle**: with Select, a click on the frame line or on the name selects the sketch, Ctrl + click adds,
  a right click opens its menu (Open, Move, Copy, Rename, Hide, Delete, Section here), a double click opens it. The fill
  is no handle; a line of a drawing or an edge of a body on the frame wins; with a drawing tool in hand or a panel open the
  frame is not a handle.

## 0.0.157 (2027-01-01)

The Pull panel no longer opens with a red refusal for a choice nobody made.

### Changed
- **Pull on a sketch a part was already made of opens with nothing taken** and says what to do: "click inside a region
  (Ctrl + click: more, double click: the whole outline)". OK is dim until something is taken. Before, it took every
  outline and showed in red "... make 3 separate pieces, but a part is one body" before the first click. On a sketch
  nothing was made of yet, every outline is taken as before. A refusal of a choice you made stays red.
- While nothing is taken, a click on a face with a region of the sketch behind it takes the region.
- **Chamfer and Fillet say why there is no preview**: "0.15 typed: Enter takes it", "the size is too large", "edges meet
  in a corner". Before: "no preview: Enter says why", also where Enter then made the chamfer.
- The status line says what Pull took when it opened.
- Lessons made before 0.0.149 keep the old start of Pull while they play.

## 0.0.156 (2027-01-01)

A new project begins with a real, empty sketch instead of a frame that was no row.

### Changed
- **A new project holds the empty sketch "Sketch.1" on XY**, open, shown in the tree. Delete it and the project is truly
  empty: no frame in the view; Ctrl+Z brings it back. Before, an empty project showed a frame "XY 110 x 110 mm" though the
  tree was empty. While the starting sketch is untouched it is not written into a file, is not unsaved work, and the first
  sketch a command file, a lesson or an assistant makes is still Sketch.1. Setting `start.first_sketch off`: no row at the start.
- In an empty project the frame of XY and the dashed axes are shown only while a drawing tool is in hand.

## 0.0.155 (2027-01-01)

Old lessons play again in every window size: a lesson says which program it was made for.

### Fixed
- **Lessons made before 0.0.149 stopped in some window sizes** ("the point is not seen") since Fit shows the work larger:
  the lesson of the 4x4 plate at 1800 x 1220, the brick for printing at 1600 x 1200. A lesson that does not say which
  program it was made for is taken as an old one and plays with the Fit of that time (and the view is not fitted again when
  a panel opens). Your own settings are untouched; the log of the lesson says which ways it plays with.

### Added
- `ui:made_for("0.0.155")` as the first call of a lesson: the program it was made for. Lessons made from now on carry it.
  (A program older than this one does not know the call.)

## 0.0.154 (2027-01-01)

In a sketch a selection can take only the real lines, or only the helper lines.

### Added
- **What a selection takes**: with Select on in a sketch, a small box at the right: All, Real lines, Helper lines. It rules
  the frame, a click, Ctrl + click, a double click and what Mirror and Move then get. With Real lines a frame may begin on a
  helper line: it is a frame, the line does not move. The choice is remembered (setting `sketch.select_kind`), and while it
  is not All the line under the view says "selects: real lines".
- **Select real lines**: one press takes every drawn line, arc and circle of the open sketch, without a frame. Also in the
  right click menu, and as commands `sketch select real | helper | all`.
- A lesson starts with All, whatever you have chosen; your choice is as before when it ends.

### Fixed
- In a lesson a frame that began beside every line and ended at a point of the sketch stopped with "no sketch is open".

## 0.0.153 (2026-12-31)

The ground of the view runs from dark slate blue to nearly black, and helper lines end at the frame of the sketch.

### Changed
- **The ground of the 3D view is a vertical gradient**: `colors.ground_top` #1e293b, `colors.ground_middle` #13222c,
  `colors.ground_bottom` #0b1117 (the light theme has three light ones); the middle at half the height
  (`look.ground_middle_at`). `look.ground_gradient off`: one colour, `colors.background`, as before. Pictures written by
  `picture` keep their white ground. If you had set `colors.background` yourself, you see the gradient until you switch it off.
- **Helper lines and the dashed axes of a sketch are drawn only inside the frame of the sketch.** They are still endless:
  clicks, snapping, crossings and drawing outside the frame work as before. The frame is the drawing plus the margin; a
  level or upright helper line stretches it, a line at an angle is only cut. The frame does not get smaller while a tool is in use.

## 0.0.152 (2026-12-31)

An assistant connected by MCP now sees the window, plays a lesson, presses a key and reads the log. And a lesson plays
whatever your mouse settings are.

### Fixed
- **A lesson stopped for people whose frame needs Ctrl** (`mouse.frame = ctrl`): the lesson's plain drag drew no frame,
  nothing was picked, Mirror made nothing, and the lesson stopped much later. While a lesson plays, the mouse works the
  built-in way (`mouse.frame` and four settings beside it); your settings are as before when it ends, and the log names
  those that differ.
- MCP answered nothing while a lesson played or stood stopped. Now every tool answers at once in every state; what cannot
  be done then says the state and what to do.
- The log said "drawn by: processor" though a video card was used (it was written too early).

### Added
- MCP tools: `cad_window` (a picture of the whole window with its size, work area, screen scale), `cad_show` (start,
  status with the last 10 steps, wait, pause, go, stop), `cad_key` (one key, as a person presses it), `cad_log` (the end
  of the log). The commands `lesson ...` and `runlog ...` do the same.
- **The log explains a lesson**: one line for every step: what was pressed or clicked, where (in the model and on the
  screen), what lay under the mouse, the commands it made, the answer, the selection; and the stop with its message. The
  window's size, work area and screen scale at the start and after a resize. A lesson also writes `outputs/<lesson>-log.txt`.
- The last 10 runs are kept (cadaster-log.txt, cadaster-log-1.txt ... -9.txt).
- **The program file is no longer locked while it runs** (Windows): a running CADaster moves its own file into
  work\running and puts an equal copy in its place, so a new version can be written over cadaster.exe while the window or
  an assistant's server runs. Setting `app.free_file off` switches it off. Not yet tried on Windows.

## 0.0.151 (2026-12-31)

The picture stays whole: a view that Fit made moves aside when a panel opens over it.

### Changed
- **A fitted view follows the free part of the window**: after Fit, as long as nobody turned, moved or zoomed the view, it is
  fitted again (with the usual glide) when a panel opens or closes at the right, or the tree or the ribbon is shown or hidden.
  A view you moved yourself stays as it is.
- **Fit with Extrude open** shows the sketch that is pulled together with the body and the preview. Before, it took the body
  alone and the regions to click could lie under the panel.
- The Fit button of the set "direct" has the list "Fit / Fit all" (the set "default" had it).

### Added
- `view sees at x y` (a point of the open sketch) and `view sees point x y z`: yes, or why not: outside the view, under the
  tree, the ribbon, a panel (which), the status lines, or behind a body (which). For lessons and scripts.

## 0.0.150 (2026-12-31)

Regions of a sketch are chosen in the picture: a click inside takes this region alone.

### Changed
- **A click inside a region takes that region alone** in Pull, Turned and Sheet plate; Ctrl (or Shift) + click adds or drops
  it; a double click takes the whole outline round the mouse (holes inside it are filled); Ctrl + double click adds it.
  Before, a click inside only added or dropped one region of the many that were taken. Clicks on lines and the list in the
  panel work as before. The region under the mouse is lit before the click.
- In a lesson `ui:click{ at = ... }` (also with `ctrl`, `double`) works while such a panel is open.
- In an open sketch a click inside a region picks the region also where it lies on a face; a double click there no longer
  starts a new sketch on that face.

### Fixed
- In a sketch that a part was already made of, a click inside a region picked nothing: the sketch closed and Pull took every
  region. Now the region is picked and the sketch stays open.

## 0.0.149 (2026-12-31)

Fit shows the work large: what is drawn in a sketch, or the part, fills 8 tenths of the free part of the window.

### Changed
- **Fit fills the free view**: Fit (the button, the key, `view fit`, `view fit all`, after a file is opened) puts what is to
  be seen into the middle of the work area: the window without the tree, the ribbon, the status lines, the hints and a panel
  at the right. It fills 0.8 of it in the tighter direction (setting `view.fit_fill`, 0.1 to 1). The view is not turned.
  Before, a sketch took about a fifth of the width. Lessons and click scripts that count pixels after Fit see another zoom.
- **In a sketch Fit shows what is drawn in it**, not the frame of its plane and not the body beside it. An empty sketch is
  shown as before, with room to draw.
- A view that Fit made and nobody moved is fitted again when the window gets another size.

### Added
- `view area`: the work area in pixels and how much of its width and height the last Fit fills.

## 0.0.148 (2026-12-31)

The program says which exact surfaces a mesh is made of: planes, cylinders, cones, spheres and rings, each with its numbers.
It is the first step of turning a mesh into an exact part; nothing is built yet.

### Added
- **Exact surfaces of a mesh**: right click the row of a shown mesh > "Exact surfaces of it (colours)", or the tool Part from
  a mesh, tab Surfaces; typed `mesh.surfaces [row <mesh> | file "<path>"] [scale] [within <mm>] [bend <deg>]`, `mesh.surfaces off`.
  The mesh gets one colour for each kind, a list says how many patches of each kind and their part of the area, the mouse over
  a patch names it ("cylinder, radius 10"). The project does not change.
- **The tolerance is measured**: the program finds the step the numbers of the file were rounded to and takes 0.9 of it; the
  answer says where the tolerance comes from. `within` sets one of your own.
- **Careful by rule**: a curved kind is named only when the triangles really show it (enough rows of corners, the radius known
  to 5 %, an end at a border, no simpler kind fits). In doubt the simpler kind, or "free".
- Colours `colors.surface_plane|cylinder|cone|sphere|torus|free`.

### Known limits
- Tried on 14 bodies built in the program (three roundings, three kinds of net): every face got its right kind. A wall of
  free form stays "free": the program has no spline surface yet.
- A round with fewer than 4 rows of corners stays flat or free; a regular shape with 10 sides or more counts as a cylinder
  (smaller `bend` keeps it flat).
- A large mesh takes long (about a minute and a half for 190 000 triangles on two processors); the window goes on working
  and the colours come when the search is done.

## 0.0.147 (2026-12-31)

A sketch with sharp corners and Angle alone can be pulled higher than its peak: it ends in a ridge or a point. And the program
says what the round corners did in a leaning pull.

### Added
- **A roof by Angle alone**: `rect from 0 0 to 20 10; extrude height 9 angle 45` ends at height 5 in a ridge (416.667 mm3)
  and says so. Also as Add and Take away, with shift, to both sides, and for an L (its ridge has a bend).
- **The answer of a leaning pull names its round corners**: "4 round corners between leaning sides lean with them (cones)" or
  "... stand upright (`angle` would lean them too)".

### Changed
- The rule is written down: Angle leans every side and the round corners with them (cones); sides named one by one lean
  alone, and a corner nothing was said of stands upright. These are two meanings and stay two bodies; tests hold both.
- The refusal of sides that run into each other names the two sides and the height.

### Not covered
- An outline with a narrow waist (it would fall into two bodies) is still refused; so is a cut "through" that would close to
  a point inside the part.
- Not checked in a real window.

## 0.0.146 (2026-12-31)

Mirror in a sketch about several lines at once, without doubles: a quarter of a symmetric drawing becomes the whole in one go.

### Added
- **Mirror about several lines**: press "Several lines" in the Mirror panel (or hold Ctrl for the first line), click the lines,
  Enter or OK. Two lines square to each other give four places; lines at 180/n degrees through one point give all their places.
  Four circles of one quarter and two lines make a field of nine.
- **No doubles**: a copy that would lie on a line, arc, circle or helper line that is there already is not made, with one
  mirror line too. The answer says how many were made and how many were left out.
- The command repeats `about`: `mirrorpiece circle 0 1 2 3 about helper 0 about helper 1`.

### Not covered
- Parallel lines and lines at other angles give only the images by the first, by the second and by both; three or more lines
  that would repeat for ever are refused.
- One mirror line works as before, by one click. A second line cannot be a plain second click.
- Checked by tests and a played lesson step (a plate with 9 holes); not in a real window. Curves mirrored about two lines have
  no test of their own.

## 0.0.145 (2026-12-31)

Many circles of one size by clicks, and a fillet or chamfer of all edges of a face by one click.

### Added
- **Circle, many in a row**: type the size, Enter; from then on every click sets a circle of that size at the caught point,
  until Esc or another tool. The size hangs on the mouse.
- **Fillet and Chamfer by a face**: with the panel open, a click on a face takes all its edges, the outline and the rims of what
  stands on it or is sunk into it. A second face adds its edges; a click on a face whose edges are all in lets them go.

### Changed
- **In Pull, Add is lit only when the pull joins a part** (BREAKING for the eye: before it was lit for a pull that made a new
  part too). One click on Add joins the pull to the active part and unticks New part.

### Not covered
- A size typed AFTER the center was clicked makes that one circle only, as before.
- A second pull of a sketch still starts with New part ticked (Add is dark now, so the panel tells the truth).
- A face whose edges meet in sharp corners that go inwards: the edges are taken, but Enter refuses and names the edge; take
  those out with their crosses.
- Not checked in a real window; a click on a curved face and a face picked before the tool are not built.

## 0.0.144 (2026-12-31)

A sketch with rounded corners can be pulled with a lean as high as you like: a roof at 45 degrees in one pull.

### Added
- **A leaning pull goes on above the height where a round corner is used up**: the corner shrinks on the way up and is a sharp
  corner from there on; a corner that turns inwards grows. Single sides may lean while others stand. Where all sides meet,
  the body ends in a ridge or a point, and the answer says at which height. Kernel: `leaning_on`.

### Fixed
- **A wrong body, made without a word**: `extrude height 5 angle 45` on a 20 x 20 outline with corners of 0.2 built only a rim
  of 3.134 mm3 instead of 1166.664 mm3. Now it builds the right body.
- A false refusal "sides run into each other" that came from rounding noise.

### Not covered
- Still refused: a round corner told by name to lean more than the side beside it; sides that meet though they are no
  neighbours (the outline would fall into two).
- A sharp outline with only `angle`, pulled higher than its peak, is still refused; naming one side's lean gets round it.
- Checked by tests and by one hollow of the toy brick (168.124 mm3 both ways); not in a real window.

## 0.0.143 (2026-12-31)

A window "What is new": at the first start of a new version the program says what was added, changed and fixed.

### Added
- **The window "What is new"**: the sign of the program, the version and its date, and the heads of what the version added,
  changed and fixed; the versions that were skipped too, newest first, at most ten, in a list that scrolls. OK, Enter, Esc or a
  click beside it closes it; the second start of the same version shows nothing.
- **File > Help > What is new** shows it at any time.
- Setting `start.whats_new` (1; 0 = never at the start).

### Changed
- The heads of the versions in this file carry their dates.

### Not covered
- The words are those of this file, written for the people who build the program; older sections quote the owner.
- There is no button that opens the whole list of changes.
- Not shown with `--run`, `--mcp`, `--open`, nor over a lesson. Checked in a real window on Linux; not on Windows by hand.

## 0.0.142 (2026-12-31)

Rounding a corner of a sketch by buttons, and menu lines that start a tool in the way they name. Found by the lesson of the
brick for printing: the corners of a sketch could not be rounded by buttons, so a body with leaning roofs kept sharp corners.

### Added
- **Round a corner of a sketch**: Modeling > Draw > Fillet (set "default": the small arrow of Sketch > Edit > Mirror, line
  "Round corner"). Type the radius, Enter, then every click on a corner rounds it with that radius, until Esc. The arc is a true
  arc of the outline; the pulled body gets a round wall. Command `roundcorner line <a> <b> radius <r>`. Refused in words: a
  radius too large for the shorter side, lines that do not meet, an arc or curve, a third line in the corner.

### Fixed
- **Menu lines that name a way now choose it**: Rectangle "Two corners" and "Center and corner"; Circle "Center and radius",
  "Two points (diameter)", "Three points"; "Line", "Chain of lines"; Arc "Three points". Before they only started the tool.

### Changed
- The lines of an outline are listed in the order they run, not by number; Mirror closes a half outline whatever the numbers.

### Not covered
- "Arc > Tangent" and "Arc (tabs at the right)" still do not choose their way; the button Arc still starts on Line.
- Mirror by the origin lines of a sketch was reported as not working; it works (lessons 2.5 and 2.6 do it), and a test now
  holds it. Where the report came from is not found.
- Not checked in a real window; the preview arc under the mouse was not seen in a picture.

## 0.0.141 (2026-12-31)

Two faults found by lessons. Turned makes what its preview shows, and Save as works with a tool panel open.

### Fixed
- **Pull > Turned with a region clicked in the window**: the preview was right, but Enter refused and OK made nothing. The
  command left out the clicked region when it equalled the default one; then it took the drawn lines instead. The same rule
  is repaired for the other pulls.
- **Save as with a tool panel open saved nothing and said nothing**: the button was delivered as its key, and the panel took
  it (Pull, and every form panel with a text field, Chain among them). Now Save as and Save part ask for the name with the
  panel left open under the question; Open, Insert and the exports close the panel first.
- **A lesson did not stop on a refused OK**: the player looked for a refusal only after a key or a mouse release, and OK acts
  when the button goes down.
- The panel Chain closes after OK, like Array, Hole and Fillet.
- Leaving the field of a file name without Enter now says that nothing was saved.

### Changed
- The example of the toy bricks says what the owner printed: all three flat parts and the parts with studs, and they work
  very well.

### Not covered
- With two outlines and nothing clicked yet, Turned shows no preview and Enter still refuses with "choose one with regions".
- With the Pull panel open, buttons that are not for files (Undo, for example) still do nothing and say nothing.
- Not checked in a real window, nor with the Windows file dialog.

## 0.0.140 (2026-12-30)

"Center", and a lesson that does not press what is already on. The owner: "write center correctly", "use a plain x, not the
special sign", and, watching a lesson: "it changes the view too often, though the view it switches to is the one that is on;
the same with the button Center: it is on, and it tries to switch it on".

### Changed
- **The program writes Center, center, centered** in buttons, menus, hints, answers, refusals, the guide and the docs. The old
  spelling is still read everywhere it could be typed or stored: command words, the setting `sketch.centre_pattern` (now
  `sketch.center_pattern`), `origin box_centre` (now `box_center`), names of buttons in lessons, projects of earlier versions.
- **A lesson leaves out a step whose state is there already**: no mouse travel, no click, no pause. That is a tab that is open,
  a chosen way of a panel, a drawing tool that is on with nothing begun, a panel that is open, and a view that is so already.
  The lesson says each such step in one line. Switches that a second press turns off, and buttons that do something each time,
  are pressed as written.
- A plain x instead of the multiplication sign in the docs.

### Not covered
- Some buttons have no known "is on" state yet and are still pressed: list lines, X/Y/Z of the Array panel, the buttons of the
  Move panel, Measure, Mirror. A relative turn of the view always turns.
- The menu line "Center and corner" under Rectangle only starts the rectangle tool: it does not choose the way Center (seen in
  the code, not fixed here).
- Lessons 2_1, 2_5, 2_6, 2_8 were played before and after (same parts); the others not. Not checked in a real window.

## 0.0.139 (2026-12-30)

Helper line > Parallel takes the line that was clicked last. Found while a lesson was remade the owner's way (distances laid
from the centre lines both ways, circles on the crossings): the first clicked line stayed the reference until the tool was
left, and a click on another line silently added one more parallel of the first.

### Fixed
- **A click on another line takes that line**, as often as wanted, without leaving the tool, and adds nothing. The line the
  parallels refer to is lit and named beside the mouse; another line under the mouse lights up with "click: parallels of ...".
- Esc once lets the line go and the tool stays open; Esc again ends the tool.

### Changed
- The end of a line, a corner, a centre, a crossing and the origin count as points (a parallel goes through them), also where a
  line runs through them. The middle of a line counts as the line: a parallel through the middle of another line needs
  Ctrl+Shift.
- With a distance typed, a click only says the side, also when it lands on a line.

### Not covered
- Checked by tests, a played lesson step and screenshots; not with a real mouse in a real window, and not on Windows by hand.

## 0.0.138 (2026-12-30)

Pull to a thing; a new part is active, not selected; no grid in a sketch. The owner, after watching a lesson: "you pull by
16 mm, and it was enough to click any of the three: the lower face, the lower edge, the lower vertex: all three, without Shift,
tie the target height to their own; with Shift held there is no tie", "after a part is made it must become ACTIVE, not
selected: these are different things", and "the grid is not needed in sketches".

### Added
- **Pull to a thing.** While a pull is being set, a click on a face, an edge or a vertex of any body puts its height into the
  field; the thing lights up and the words beside the mouse say what the click would do ("to the lower edge: -10 mm"). Enter
  or OK confirms as before. Shift or Ctrl held: no tie, the click selects. What is recorded is the plain number. Setting
  `sketch.tie_click` (1; 0 switches it off).
- `copy` and `sheet.flat` take the word `make_active`.

### Changed
- **A part that was just made is the active part, and nothing is selected** (first pull, New part, generators, Revolve, Copy,
  flat pattern). Commands that need a selection need a click on the part first; Move right after Copy still takes the copy.
- **An open sketch shows no grid** (`sketch.show_grid` starts at 0): the frame and the two lines through the origin stay, points
  land on the step as before; the key G or the button Grid shows the grid.
- With the Pull panel open, a click on a face of a body ties the height instead of selecting the part; with a pulled face
  waiting for its number, a click on another face ties (Esc first, then choose another face).

### Not covered
- Not tied: the pull of a round face, the length of a sheet profile, drags of the arrow. A face that is not parallel and an edge
  that is askew take nothing and say why.
- Checked in a real window on Linux only; not on Windows by hand.

## 0.0.137 (2026-12-30)

A chain of links along a sketch. The owner: "laying the links out in the assembly along a sketch: placing them by hand is boring.
Add an array of links along a sketch, with the turning counted", "both ways: rope and chain; the rope later, now only the chain",
and: "look how a bicycle chain is made: the links are outer, then inner, by turns, the step is one."

### Added
- **A link keeps its two hinge points** (Structure > Chain > tab Hinges: click the rims of the two pin holes; `hinge row Link
  a -8 0 0 b 8 0 0`). The distance between them is the step of the link.
- **A chain along a line of a sketch** (tab Lay; `array row Link chain Sketch.1 fit`): straight pieces and arcs, an open line
  or a closed loop. Every link is an instance, joined hinge to hinge and turned with the line; on an arc the hinges step along
  chords. As many as fit, or a count.
- **Three kinds**: all links alike; two links by turns (an even count); by turns with one adapter as the last (an odd count).
  All links of a chain have one step: links with different hinge distances are refused with both numbers.
- What is left of the line is said and nothing is stretched: "the loop closes exactly with 18 links", "the loop is 0.328 mm
  longer than 18 links".

### Known
- Where the first hinge sits (`start`) decides whether a loop closes: hinges that straddle the joins of arcs and straights take
  another length.
- The program does not check the links for collision with each other or with wheels: the link must leave the room itself.
- A link of a chain is not moved by hand: change the line, the hinges or the chain, or take it apart.
- Not here yet: the rope (the step along the line), skipping links, a hint which distance of the wheels would close a loop, a
  line of splines. Tried with one link shape only; the three kinds with really different bodies by tests of copies.
- Checked with the parts of lessons 2.8 and 2.10: 18 links round two sprockets, no overlap between any two bodies, 0.2 mm
  between neighbours.

## 0.0.136 (2026-12-30)

The scissors cut one chamfer or fillet out of a chain (the second part of the work on `delete face`).

### Mended
- **One chamfer or one fillet out of a chain is cut** where the faces beside it close the gap; also the ball between three equal
  fillets, the cone at a chamfered round corner, pieces of rings. Of 300 cuts of the survey that were refused although the gap
  closes, 83 cut now (2 before).
- **A refusal named the wrong faces**: "face 3 would grow into face 4" gave the numbers of the unfinished new body. The numbers are
  those of the part on the screen now.
- No inner word in a refusal: each names the face, nearly always the place, and what can be deleted instead.

### Known
- All 3491 right cuts of the survey give the volume they gave; all 88 runaways stay refused.
- Of the 217 that stay refused: 72 could only close by also taking faces the person did not choose (refused by the rule); 7 would
  run away; 35 could close by the neighbours alone and are work left (some ball corners, notches in flat walls, holes whose floor
  is left hanging); 103 were not looked at one by one.
- A refusal takes longer, because more is searched: at most 5.2 s in the sample (0.3 s before).

## 0.0.135 (2026-12-30)

The menu "More ..." of a right click is a context menu. The owner, with a picture: "it does not look like a context menu (not all the
tools, only those that fit the context), it has no pictures, it does not fit on the screen."

### Changed
- **"More ..." holds only what fits what was clicked**: a face, a part (a row of the tree), an edge, or empty space; a line that a
  button of the menu above already gives is not repeated; "More ..." is hidden when it would be empty.
- **The steps of the history are one line "History"**, the ways of saving one line "Export": a click opens the list beside the menu.
  A step says what it is ("Step 2: extrude 12 add"); the step that made the clicked face stands first and is marked.
- **A picture on every line.**
- **No menu leaves the window**: downward, else upward, else as high as the window and turned by the wheel; a list beside opens to
  the right, else to the left. This holds for `view.right_menu list` too.
- A right click on empty space opens the lines of the project (Sketch XY, XZ, YZ, New part, New assembly, Export); it opened nothing.

### Known
- On a face "Cut" is both the button of the scissors and, under More, the cut by a sketch: the names are not changed yet.
- Activate, Rename, Export, History and Make own borrow pictures of other tools.
- A lesson cannot name the lines of these menus yet. Tried in a real window at 1600 x 1000; 800 x 600 and the wheel by tests only.

## 0.0.134 (2026-12-30)

Fillet and Chamfer: the size by an arrow, and a typed number that waits (what 0.0.130 and 0.0.133 left to each other).

### Changed
- **A typed number waits in Fillet and Chamfer too**: only the field changes while it is typed. Tab, or a click in the panel or on
  an edge, confirms; Enter confirms and makes; Esc takes the typing back, a second Esc leaves; a text that is no number gets a red
  frame and changes nothing. `set fields.apply each_key` gives the old way.

### Added
- **An arrow for the radius and the size**: at the middle of the edge picked last, pointing out of the body between its two faces.
  Dragging it sets the value in the step of the row "Step mm 1 | 0.5 | 0.2 | 0.1" at the foot of the panel; the preview follows.
  With "Two legs" a second arrow stands at three quarters of the same edge. A click near an edge still takes the edge, except on
  the head of an arrow.
- A lesson can hold the arrows: `ui:hold{ handle = "Radius" }`, `"Size"`, `"Size 2"`; the step boxes are buttons "Step 1" to
  "Step 0.1".

### Known
- In the view from a corner the arrow of a front upright edge points almost at the viewer and looks short. Where the arrow points
  left its "x mm" covers part of its head. With two legs on a short edge the two arrows stand close.
- Not tried: the arrow on round edges, inner edges, mirrored and repeated parts, parts read from STEP, and while a step that is
  there already is changed.

## 0.0.133 (2026-12-30)

Edges are picked by the mouse; Fillet and Chamfer take what is picked. The owner on 0.0.120: "I click on an edge, a face gets
selected: it must not be so. Why a table of all the edges of the assembly? I thought one could COMPOSE a list of edges by clicking
them with Shift (after the first click with Shift, Shift need not be held)", and: "Why do a left click on a face and a right click
select it alike and both offer Pull? Only the left button offers to pull; the right one simply gets the context."

### Changed
- **A click near an edge takes the edge**, not the face behind it (`mouse.edge_pixels`, 7). A second click on the same place takes
  what lies behind, a third the next, and round. A face that is narrow on the screen keeps its middle.
- **Shift+click starts collecting**: from then on every click adds or takes out, until Esc, a click on nothing or a tool. Ctrl+click
  adds or takes out once. Faces, edges and whole parts are collected among their own kind.
- **The panels Fillet and Chamfer no longer list every edge of the part.** They take the edges selected before the tool; in the panel
  every click on an edge adds or takes out; the picked ones stand in one line ("4 edges", the arrow opens the names, each with a
  cross); a switch "follow smooth edges"; the body is shown as it would become. An edge behind the body is named beside the mouse
  ("edge 21, behind (click twice)") and drawn lit through the body.
- **A right click only selects and opens the menu**: no arrow of Pull and no move handle, and a drag after it pulls nothing. A right
  click on something that is not selected selects that; on a selected thing the whole selection stays.
- A lesson stopped at a point "hidden behind a body" (0.0.131); with Fillet or Chamfer open such a point is allowed, because the
  second click there takes the edge behind.

### Added
- The menu of a face offers "Fillet its edges" and "Chamfer its edges"; the menu of an edge offers Fillet, Chamfer, Measure, More.
- A show can hold Shift and Ctrl: `ui:click`, `ui:move` and `ui:drag` take `shift = true`, `ctrl = true`.
- The names a lesson can say in Fillet and Chamfer: the fields Radius, Size, Size 2, Angle, the tabs of a chamfer, the buttons
  Edges, Follow smooth edges, Flip, Remove, and a line "edge 12" for an edge that is picked.

### Known
- Delete with edges selected is refused with a word. The typed `fillet` and `chamfer` commands are unchanged.
- The four inner uprights of a hollow brick are rounded from one view, each by two clicks; uprights together with the rim of the
  ceiling in one fillet are refused (the edges meet in a corner): round the rim first, then the uprights.
- The number of a fillet still acts with every key; the arrow for it and the confirmation of 0.0.130 are not in Fillet and Chamfer yet.
- A face too thin to click that was selected by a frame gets the scissors by Delete, no more by the right click beside it.
- Seen in a real window at 1920 x 1080: a right and a left click on a face, four uprights picked through the body, the loop of a
  chamfer, the hidden corners of a brick. Whether 7 pixels feel right is for the owner's hand. Not tried by hand: unfolded sheet
  parts, instances, large parts read from STEP.

## 0.0.132 (2026-12-30)

The scissors measure what they cut. The owner: "check on all STEP parts that every face can be cut with the scissors": the survey
of 0.0.121 (9075 faces on 351 parts) found 44 cuts that were accepted but wrong and 27 faces whose cut made the body run away.

### Mended
- **`delete face` on one piece of a wall that a file holds in several pieces cuts the whole wall** (the halves of a hole, of a
  countersink, of a chamfer, pieces of a tooth flank). Before, the other pieces grew back over the gap, the shape stayed as it was
  and the answer said "deleted". The answer names what went with it: "face 111 (cylinder) went with it: another piece of the same
  surface".
- A flank of a groove whose other flank would have no width left: the other flank goes too, and the answer says so.
- `measure box` of a body with a cone up to its tip could be hundreds of times too large; it is right now.

### Added
- **What a cut made is measured before it is kept.** The place of the deleted faces must be free; where material was, the part must
  not get bigger, and the other way round; the faces that do not touch the place stay what they were; and no side of the part may
  get half as long again while the part also gets a third heavier. When it is not so the line is refused with what was measured and
  nothing is changed: "the part would be 118 mm long in one direction where it is 20 now: the faces beside it would have to grow far
  outside of it. The part stays as it was".

### Known
- All 3626 cuts that the survey saw accepted were run again: of the 3491 right ones none is refused (2 cut the whole countersink
  now where one half was cut, and say so); all 88 runaways are refused; of the 47 wrong ones 41 cut right and 6 are refused.
- "Only the chosen faces go" has two exceptions now, both named in the answer: the other pieces of the same surface, and a face
  that would be left without width.
- A blunt cone whose tip lies far away is refused as a runaway although its shape closes.
- A project of an older version with a `delete face` line that ran away, or that took nothing, refuses that line or cuts now.
- NOT in this version: the cuts that are refused although the gap closes (one chamfer or one fillet out of a chain is the
  commonest); that is the second part of this work. `move face` has no such measure.

## 0.0.131 (2026-12-30)

A lesson plays right in every window. The owner on lesson 2.42: "it played wrongly! I think my window is 1600 by 1200", and: "why
does the theatre try to set the orthographic view so often?"

### Added
- **A lesson names what it clicks**: `ui:click{ button = "Take away" }`, `{ tab = "Centre" }`, `{ field = "Radius" }`,
  `{ line = "edge 12" }`, `{ row = "Part.1" }`, `{ face = 3, part = "Part.1" }`, `{ edge = 12 }`, `{ point = {x, y, z} }`,
  `{ at = {u, v} }`, `ui:hold{ handle = "Height" }`, `ui:drag{ frame = {"Part.1", "Part.2"} }`. The same names work typed:
  `click`, `hover`, `where`. A wrong name is refused with what is open.
- `ui:window{ W, H }` at the head of a lesson that clicks pixels: the window it was made for.
- `ui:expect_refusal()` before a step that is meant to be refused.
- `ui:turn{ straight = true }`: the view straight at the open sketch.

### Changed
- **A lesson that clicks pixels is played in the window it was made for** (1920 x 1080 when it does not say): the window takes
  that size and gets its old size back after Esc. On a screen that cannot give the size the lesson is not started and says why.
  Before, such a lesson clicked beside its buttons in another window and went on.
- **A step that does not do what it says stops the lesson**: "the lesson stopped at step N: ..." stays over the picture until
  Esc; `theatre` ends with exit code 1. Before, the lesson went on and saved another part.
- On a stage a new sketch does not turn the view (`sketch.look_at_new` off).

### Known
- The 62 lessons of course 2 (handed to the owner, not in this repository) were rewritten with names: all of them give the
  same parts as before in a window of 1600 x 1200 and of 1920 x 1080. 47 ask for no window of one size; 15 still click pixels
  where nothing has a name yet and take a window of 1920 x 1080 for themselves (a screen smaller than that does not play
  them). At 1280 x 800 about 19 of the 47 stop with "the point is not seen": the panels have a fixed width and the model
  becomes small; none saves another part.
- Three lessons were wrong all along and nobody saw it: 2.30 (a double click behind a stud), 2.52 (its refusal on purpose,
  now with `ui:expect_refusal()`), 2.50 and 2.51 (a pixel that never hit its button). Two more (2.54, 2.62) drew in a view
  that a new sketch used to turn: they say `ui:turn{ straight = true }` now. All repaired in the rewritten set.
- No names yet: the other boxes of the add-on panels, the arrows of Move and of sketch pieces, the settings window, the
  lists of tables, the Code panel, the small steppers.
- Not seen in a real window: the window growing on a large screen and its old size after Esc, the words of a stop.

## 0.0.130 (2026-12-30)

Sizes by the mouse, and a typed number counts only when it is confirmed. The owner: "yes, all three: graphic input is simply
pleasant. But wait for the confirmation of the input: if I type 123, not first 1, then 12, and only then 123. Not confirmed: does
not count."

### Changed
- **A typed number counts when it is confirmed**: Enter, Tab, or a click into another field or on a button of the panel. Until
  then only the field changes. Esc takes the typing back (a second Esc does what Esc did). A text that is no number changes
  nothing and the field gets a red frame. In: Extrude and Sheet, Move, the sizes beside the mouse in a sketch, a held face,
  profiles, the flange, the forms (Shell and the others), Hole, Array. `set fields.apply each_key` gives the old way back.

### Added
- **The step of the arrow is chosen in the panel**: Extrude, Sheet with a profile and Shell show "Step mm 1 | 0.5 | 0.2 | 0.1"
  (`model.drag_round_mm`).
- **The step of a drawn point is chosen in the panel** of Line, Rectangle, Circle and Polygon: 1 | 0.5 | 0.2 | 0.1
  (`sketch.point_step_mm`, starts at 1: the grid that is drawn). Below 1 the free points and the radius of a dragged circle land
  on that step; what is caught still wins.
- **Shell has an arrow**: drag it for the thickness, the hollow body follows.

### Known
- Blend and Chamfer are not in this version: their panels are being rebuilt (edges picked by the mouse) and get the arrow and
  the confirmation with that work.
- Move and the arrow of a held face have no choice of the step: their step follows the zoom already.
- The settings window and the editor of a table row write on Enter or OK as before.
- The step row stands at the foot of the panel; whether that is near enough to the number is for the owner's eye.
- Seen in a real window: 1, 2, 3 typed and the body stands still, Tab changes it once; a drag with the step 0.2 gives 19.4; the
  step is kept over a restart; a circle dragged to D9.6; a Shell dragged to 6.8. Not tested one by one: Esc and a wrong text in
  Move, the held face, profiles, the flange, gears and the vase.

## 0.0.129 (2026-12-30)

Part, under the mouse, clicked. The owner, with a drawing of the three: "the selection in blue is against intuition. Let it be so:
the part, pointed at, clicked (selected)."

### Changed
- **The face under the mouse gets a pale yellow layer and a yellow outline** round that face alone; it was painted blue. The layer
  lies over the face's own shaded colour, so a face in shadow stays darker than a lit one. Nothing else of the part changes.
- **What is selected is orange**: an orange layer (0.4) and an orange outline. All selected things have the same orange; the one
  selected last (tools act on it) has a wider outline when more than one is selected. It is no longer yellow: yellow means "under
  the mouse" now.
- A clicked face with the mouse on it stays orange and gets the yellow outline.
- The blue of a vase or a gear that is offered and not made yet, and of a line a run can go on with, is a setting of its own
  (`colors.draft`): these would have turned yellow with the layer under the mouse.

### Added
- A whole part gets the pale yellow layer when the mouse is on its row in the tree, and while a field of a tool asks for a part.
- Settings `view.hover_opacity` (0.45), `view.selected_last_outline_pixels` (5), `colors.draft`.

### Known
- A settings file written by an older version gets the new starting colours; a colour you set yourself stays. One who had typed
  exactly an old starting value by hand gets the new one too.
- The active part keeps its green edges; on it the face under the mouse and the clicked face look as on any part.
- Light theme: the dark gold outline of a clicked face under the mouse is weaker than in the dark theme.
- The outline of a cylinder under the mouse is its two circles, without lines down its sides. Selected lines of a sketch are
  orange too.
- Seen in a real window with the processor's painter, both themes. Not seen: the painter of the video card, a face with a thread,
  the section view, the rows of an assembly.
- Seen and not changed here: an edge hidden behind another face still lights up under the mouse.

## 0.0.128 (2026-12-30)

Drawing by construction. The owner: "try not to type coordinates: only geometric construction: a line parallel to an edge, offsets,
the middle of an edge or a circle (caught at the middle of what the mouse is over with Ctrl+Shift held). If a face is selected and I
press any tool of the sketch, the sketch is made on that face without clicks between", and: "the regular polygon has three ways to
give its size, and the number of vertices."

### Added
- **A tool of the sketch pressed with one flat face selected begins the sketch on that face** and draws in it; one Undo takes the
  sketch back. A round face, several faces, a whole part, or an open sketch: as before.
- **Ctrl+Shift takes the middle** while a tool asks for a point: the middle of a straight edge or line, the centre of a round edge,
  a circle or an arc, the middle of a flat face. The word beside the mouse says which.
- Points of the drawing commands may be written by a thing: `middle of edge 7`, `centre of edge 12`, `middle of line 3`,
  `centre of circle 2`, `middle of face 2`, with a row for another part. The log keeps the numbers.
- **Parallel, Square and At angle take a straight edge of a body.** A parallel to an edge is dragged in whole millimetres
  ("4 mm from edge 4") or typed.
- Offset takes the outer outline of the face the sketch lies on: the tab Face outline, `offset distance <mm> of face [side in|out]`.
- **Polygon is a tool of both ribbons** with three ways of its size: Flats, Corners, Side; the fields are size, turn and vertices.
  `ngon sides <n> across <mm> | corners <mm> | side <mm>`.
- Setting `sketch.look_at_new on|off`: does a new sketch turn the view to look straight at it (starts at on, as before).

### Changed
- In the way Flats the mouse holds the middle of a side of the polygon, not a corner. The field "Sides" is called "Vertices".
- An edge of a body wins over a line of the origin that lies along it.
- While Ctrl+Shift is held the X/Y readout beside the mouse is hidden (the word stood over it).

### Known
- Crossings of two lines, arcs, circles or helper lines of the open sketch were caught before this version already; edges of
  bodies and other sketches give no crossings.
- The tool Parallel keeps its edge: for the next edge press Esc and Parallel again.
- On some Windows settings Ctrl+Shift changes the keyboard layout. Not seen in a Windows window by us: say if it does.
- Seen in a real window: a tool on a face, a parallel by clicks, the middle of a face, a polygon by fields. Not seen there: the
  outline of a face, a typed or dragged distance of a parallel, Square and At angle on an edge.

## 0.0.127 (2026-12-30)

A vase of two spirals: only the level crease is rounded, and the scissors take a rounding away. The owner on 0.0.120: "I asked to take
only the horizontal seam of vase 61 away; I like the others", and: "I thought the scissors should take this away?"

### Changed
- **`counter_round <mm>` rounds only the level rings**; the upright seams stay sharp outside the band of a ring. `counter_round 3 all`
  (the button rings | all in the panel) rounds the seams too, as 0.0.120 did. The panel says "Crease radius".
- A project saved by 0.0.120 gives what it gave (a line without the new word means all). A code that is run anew with
  `counter_round = 3` gives rings.

### Added
- **The rounded band of a ring is a face of its own, and Delete (the scissors) on it gives that one crease back**: "the rounding of the
  ring at z 100 taken away, the crease is back". It is a number of the vase (`counter_left 100`), so undo and both file forms hold it.
- `counter_band <mm>`: how high the band of a ring is. `counter_left off`: all rings rounded again.
- Kernel (API, appended): `vase_ringed`, the field `bands` of `VaseBlended`.

### Known
- `counter_round 3 seams` is refused: only the upright seams rounded is not built.
- On vase 61 with 3: the largest jump of the slope along 72 meridians falls from 0.3406 to 0.0140 (the vase's own bend is 0.0132);
  the seam angles at z 60 and z 130 stay (126.52 and 118.4 degrees). One valid solid of 20 faces; the command takes about 3 s.

## 0.0.126 (2026-12-30)

A start with an empty project, and Open shows what was open before. The owner: "I want CADaster to start without the project of the
last time. But the menu Open can show the projects, assemblies, parts and sketches opened before, with an icon and a preview."

### Changed
- **The program starts with a new, empty project** (`files.start_with = empty`; `last` is the old way). Work of the last session that is
  in no file is the first line of File > Open and stays there until it is opened or taken out; every such session has its own line.
- **File > Open is a list of cards**: the files opened or saved lately, newest first, with the picture of the kind, a picture of the
  contents, name, folder and age; a larger picture under the mouse. A cross or a right click takes a line out; a file that is gone
  is pale. Below stand "Other file ...", the other lines of Open and the examples.

### Added
- Settings `files.start_with` (empty | last) and `files.recent_count` (12).
- The kind of a file is read from its contents: project, assembly, part, sketch, code, STEP.

### Known
- Not tried on Windows with the system's file window, nor with two windows of the program at once.

## 0.0.125 (2026-12-30)

Toy bricks that print without supports, as generators with a form. The owner: "You can add my bricks, the ones optimised for printing
and for the least overhang."

### Added
- **`examples/generators/toy-bricks/`**: `bricks-star.cdc` and `bricks-folded.cdc`, plates, tiles and bricks of a toy brick system of
  pitch 16 mm in two forms of the underside, for a 0.4 mm nozzle (walls of two lines, roofs at 45 degrees, nothing that bridges).
  Their parameters are a form: `what`, `overlap` (0.05 to 0.15), `marks`, `tie`, `gauge`.
- `gauge = "base and three tiles"`: a base and three tiles of overlap 0.05, 0.10 and 0.15 with 1, 2 and 3 notches in one run.
- README in English and Russian. All 8 parts at three overlaps in both forms (72 runs) are one valid solid each, checked by another
  geometry kernel.

### Known
- **Nothing of it has been printed yet.** The sizes are proposals; print the gauge first.
- A plate 4 x 4 takes about three minutes on a slow machine.

## 0.0.124 (2026-12-30)

The pictures of the tools, easier to read. The owner drew how the menu of a face should look; the pictures follow his rules.

### Changed
- **Thirty-eight pictures are drawn anew**: one idea per picture, the body a blue cube with a light fill, what the tool makes or acts
  on orange and filled, taking away red. The eight of the menu of a face (Cut, Move, Pull, Sketch on it, Fillet, Chamfer, Measure,
  More) and thirty of the ribbon and its menus (the planes, Shell, Revolve, Section, Fuse, Common, copies in a ring, Instance,
  Unshare, the measures and others). In black and white Fillet and Chamfer differ by shape.
- `docs/icons-style.md` holds the rules of drawing; `tools/icons/README.txt` says how the set is rebuilt without losing pictures.

### Known
- The other pictures (about 200) are as they were. The ribbon button Blend still shows its old picture in one of the two sets.

## 0.0.123 (2026-12-30)

A part that was cut or changed and then mirrored is right, and the mirror measures itself.

### Fixed
- **A wrong body without a word.** A part with an applied cut, fuse or common, or with moved faces, that was mirrored afterwards came
  out wrong: the places of such a step were turned back with the mirror the part has NOW, also for steps given before there was a
  mirror, so in the image the tool stood on the wrong side. A box 30 x 20 x 10 with its top moved up by 5 and then mirrored in XY had
  3000 mm3 instead of 9000. Each such step remembers the mirror in which it was given; later mirrors, `mirror off` and copies are right.

### Added
- **The mirror measures its image**: volume, area, number of faces, box and what its triangles enclose, against the body before the
  mirror; for a mirrored copy also where the image stands. If something differs the part is put back and the line is refused with
  both numbers ("... That is a fault of the program, and a wrong body is not handed on"). It costs about 70 ms for a small free-form
  body and about 3 ms for a plate with holes.

### Changed
- A `.cdf` or a code that mirrors after an applied step or after moved faces gives another body than before: the right one. A full
  file (`.cdg`) saved by an older version with a wrong image keeps it; make the project anew from its `.cdf`.

## 0.0.122 (2026-12-30)

The theatre: one folder for what lessons save, the last picture stays, the view turns by a word.

### Changed
- **What a lesson saves goes into ONE folder `outputs` beside the lesson, flat** (`shows\outputs\brick-2x2.cdf`, not
  `shows\2_1_brick-2x2-show\projects\brick-2x2.cdf`). Nothing is asked, a file of the same name is replaced, the note is
  `saved: brick-2x2.cdf`. What else a stage needs lies in the system's temporary folder and goes with the show.
- **When a lesson ends in the window its last picture stays**, with nothing written over it, until Esc; then your project is back
  as it was. Before, the stage went and the project of before appeared. The title of the window says how to leave.
- Lessons lie in `shows/` beside the program (before: `examples/code/shows/`), named `<course>_<lesson>_<name>.cdc`.
- A show begins with the person's grid as it is (it showed the grid the settings named). Snap begins on.
- The words of a lesson are larger (`show.text_scale`, 1.4), stand below the message lines and clear of an open panel; no tip of a
  button pops up while a show plays.

### Added
- `ui:turn{ right = .., up = .. }` turns the view in degrees; the place `empty` (`ui:click{ empty = true }`) is a spot of the view with
  nothing there. Both are the same at every size of the window.
- A second lesson: `shows/2_1_brick-2x2.cdc`, a toy brick 2 x 2 of full height.
- Setting `show.end_seconds` (4): how long the standard words of the end stand.

### Fixed
- A show played a second time stopped at "Replace the file?".
- Shell: a click on a face did not count until the field "Open face" was clicked. A click on a face opens it whatever field is
  marked; faces selected when the tool opens are taken.

### Known
- Lessons made before this version that click screen places need a window of 1920 x 1080 (`size 1920 1080`). In another window they
  play wrongly and do not stop. Names instead of screen places are the next work of the theatre.

## 0.0.121 (2026-12-29)

No work is lost by New, and a save says little. Found by a person's hands in the real window of 0.0.118.

### Fixed
- **File > New project threw unsaved work away without a word.** It asks first, as Open asks (save it first / do not save / stay), and
  what is thrown away is kept and listed first in File > Open as "the project before the last New or Open".
- "Save first" on a project without a file wrote a file `Project.cdf` silently. It asks for the name; Esc there opens nothing and loses
  nothing.
- The question of Open stayed in the status line after Esc, Enter did nothing, and its lines were cut off. It is one box: Enter takes the
  marked line, Esc or a click beside it means stay.
- A right click on a row of the tree opened the menu of the SELECTED row, so "Hide" hid the wrong part. It opens the menu of the row under
  the mouse; in the view the same rule holds.
- With text in the command line or in a field, Ctrl+Z, Ctrl+N, Ctrl+A typed their letters. A letter with Ctrl is never typed.
- Ctrl+Z in a new project took the up axis back and turned the view. It says "nothing to undo".
- Save STEP proposed "Part_1" instead of the name of the project when the one part had a hole.
- A second Ctrl+S gave no sign. Every save says so.

### Changed
- After a save the window says "saved: bracket.cdf", not the whole path with its remarks. Typed commands (`save file`, `step file`,
  `stl file`) answer with the whole path as before.

## 0.0.120 (2026-12-29)

A vase of two spirals without its creases.

### Added
- `counter_round <mm>` for a vase of two spirals (`vase.make`, `vase.change`, `vase:make { counter_round = 3 }`, in the panel "Round
  creases, radius"): the creases between the two spirals, the level rings and the upright seams, are rounded in one step while the vase
  is made; the wall is one smooth face. The radius is that of the sharpest seam. On a vase of 3 lobes with twist 90 and counter 90 the
  jump of the slope at the waist goes from 0.34 to 0.01 with radius 3.
- The vase tool says at which heights two spirals lie on each other (a level crease all round) and up to which twists there is none.

### Fixed
- A round or a chamfer along a smooth rim with one sharp corner answered "the body of the part is not closed", which was false. It says
  that the round would meet itself in that corner.

### Known
- Two vases that were made apart and fused take no `counter_round`: make them as one vase with `twist` and `counter`.
- The rounding adds material in the creases (1.5 mm at radius 3 on that vase); the answer says how much.
- A round along the rim of a vase with a corner is not built.

## 0.0.119 (2026-12-29)

A generator says what its parameters may be.

### Added
- `params.what = choose { "track", "link", "wheel" }`: one of a list, the first is the default (`default = ..` names another,
  `other = true` lets another text be typed). In the form of the parameters it is a list to pick from.
- `params.pitch = number { 12, min = 11, max = 40, step = 1, whole = true }`: a number with limits, each of them optional. The form
  shows the limits under the field.
- `rows_of("pins")`, `rows_of("profiles", "EN 10365 IPE")`, `rows_of("sizes.lua")`: the rows of a table of an add-on or of a file
  beside the code. `lookup(rows, "diameter", 8 [, "nearest" | "at least" | "at most"])` finds a row, `column(rows, "size")` gives one
  column, for example as the list of `choose`.
- The answer of a code that a language model ran (`cad_code`) lists the values its parameters take.

### Changed
- A value outside a list or outside the limits is refused where the parameter is declared, in the words of the program
  ("pitch = 5: at least 11", "what = \"wheels\": it is one of: track, link, wheel"), from the form, `--param`, `param:set` and a
  model alike; from the form the code is not run and the model stays as it is.
- The track generator of the examples uses the new words; what it builds is the same.
- Tab in the form steps over a list that takes no typed text, as it steps over a switch.

### Known
- An open list covers its own field; a table file read by `rows_of` is not watched for changes.

## 0.0.118 (2026-12-29)

Saving as a person expects it.

### Fixed
- **Ctrl+S did not save the project** (Ctrl was not looked at: it was the key S, Save STEP). Ctrl+S saves the project to its file at once;
  a project that has no file is asked for a name.
- Save as began with an empty field each time and replaced a file without a word. The field holds the name of the project, marked, and a
  file that is there is replaced only after a question that names it (Replace / Cancel). Save STEP asks for a name and asks the same.
- Nothing showed whether there was work that is in no file. The title of the window is "CADaster 0.0.118 - name *" and the head of the
  tree says the same; the star is right after a restart too, and Open asks its question exactly when the star is there.
- Arrow keys turned the view only with the next move of the mouse. They draw the picture at once.
- What Measure drew stayed after the tool was left; the mark under the mouse stayed on a model that a command had changed.
- A sketch that a part was pulled from was drawn over the body for ever. It is drawn while it is selected or drawn in; `show row` brings
  it back.
- A sketch begun on a side face left the view where it was. The view turns straight to the face, the zoom as it was.

### Added
- The button Save in the tab File, before Save as (`ui file.save`).

### Changed
- A file from the folder examples, or a code, is never what Save writes to: Save asks for a name, with its name proposed.
- `save file`, `step file`, `stepall file` ask nothing, as before; the answer says when a file was replaced.
- Save part and Save STL still replace without a question.

## 0.0.117 (2026-12-29)

Holes and cuts that hold when a person changes his mind; Open opens.

### Fixed
- **A plate with through holes made thicker closed the holes without a word.** A hole made "through" and a cut made with the switch
  Through now go right through the part whatever it becomes (an earlier step made thicker or thinner, a moved face, material added under
  the hole or over its mouth, an applied hole). A countersink, a counterbore, a rounded or chamfered mouth stays on its face.
- Deleting the row of a hole left a false alarm for ever ("NOT cut as it should be" on Save STEP, "UNFINISHED" on every open). The part is
  whole again there, and files saved in that state open clean.
- The numbers of a hole could not be changed (its step opened a Revolve panel). Right click the hole > More > Step 1 opens the panel Hole
  with its numbers; the hole stays where it is and its name follows the diameter.
- A pull of shapes that cross each other left pieces out, and the view did not show which. Crossing outlines are one shape; what a pull
  takes is filled in the colour of what it does, and a click on a region takes it or leaves it out.
- File > Open on a project that is not empty added the file as a second copy on top. It opens in place of the project and asks first when
  there is work that is in no file. The same for a dropped file and for a second start while the window is open.

### Added
- `extrude cut through`: a cut right through the part, measured each time the part is made; no height is kept.
- `negative change row "Hole D6.1" diameter 7 [depth ..|through] [mouth ..] [at ..]`: other numbers for a hole that is there.
- `open file x.cdf replace`: in place of the open project, without a question.
- Insert takes project files as well as saved parts.
- Settings `colors.region_add`, `colors.region_cut`.

### Changed
- An older file whose through hole had been closed by a later change opens with the hole open; an older file whose countersunk plate got
  thinner has the countersink on the face. Cuts with a height and applied steps of older files give what they gave.
- The answer of `open file x.cdf` begins "added to the project from x.cdf: ..."; the history of a hole says "hole D6 through".
- Not solved: a hole with a depth in a plate that gets thicker on its mouth side still ends as a closed hollow inside the part.

## 0.0.116 (2026-12-29)

The new ways of Line, as a person met them in the real window.

### Fixed
- Touching at an angle: once a clicked line gives the angle, the field Angle shows it and the cursor stands in Length (before: a typed
  length went into Angle and a line at that angle was made).
- At angle and Touching at an angle: Enter behind the angle alone goes on to Length and makes nothing (before: a line as long as the mouse
  happened to be).
- While a way waits for a circle or an arc, a circle or an arc under the mouse wins over a straight line that lies there too.
- The words over the view end before the panel of a drawing tool and break into lines; a refusal of a way of Line goes with the next step
  that succeeds; the note of an arrow list goes when a line of the list is taken.
- A typed angle is answered as it was typed (250, not -110). An arc is called "arc 3" on the screen and in the answers of lines that touch.
- A letter with Ctrl held no longer does what the plain letter does (Ctrl+Y started the Polygon).

### Changed
- A line or an arc that would lie exactly on one of the sketch (same ends, same kind) is not made a second time, by click and by command:
  "this line is there already (line 3)". Two pieces of one command that lie on each other are refused too. Files that are opened are read
  as they are.
- The names of the ways: At angle; Touching, angle; Touching, from point; Touching two (arrow list and tab). The head of the panel says the
  way; in these ways only the button Back stands there. Commands take `touching arc 3` and `onto arc 3` beside `line 3`.
- Ctrl+Y, and Ctrl+Shift with the key of Undo, say "there is no redo yet". Ctrl+S does nothing in this version (before, it did what the
  plain key S does and wrote STEP).

## 0.0.115 (2026-12-29)

Seven faults found by building twenty parts and an assembly with the program.

### Fixed
- **Save part lost steps without a word.** The file of a part now holds shells, applied cuts, fuses and commons, lofts and sweeps that
  cut or join, a mirror, the plane the part was begun on (a part drawn on XZ came back lying on XY), its precision and its place. Live
  cuts, fuses, commons and holes are written as applied steps, because no other row is in the file; the answer says so. Before anything
  is written the lines are run in an empty project and compared with the part: other volume, faces or box: no file, and the answer says
  why and what to do. A part that begins as a vase, a gear, a loft, a sweep, a mesh or a STEP file, and a bearing with its balls, are
  refused with what to do instead.
- A picture of an assembly or an array left out its instances (20 of 25 things): it draws everything in it, from the list STEP and STL
  use; the answer counts things.
- `measure volume` and `measure box` of an assembly or an array answered "has no body": the sum and the common box of everything in it.
- After Cut, Fuse, Common and Apply the hidden helper stayed the active part: the part that was changed is the active one.
- A made name with a fraction read as two numbers ("Hole D9.6.1"): it has a comma inside its numbers ("Hole D9,6.1"). The old spelling
  still finds the row.

### Changed
- A cut with `anywhere` and a height above 0 goes into the material, as the form without the word does (before: along the normal of the
  sketch, and the same number was refused). Below 0 goes against the normal, as ever. Lines of older files act as before.
- `delete row` of a tool that a live cut, fuse or common of another part still needs is refused and names the part and the step
  (before: the row was deleted and the part silently went back). Deleting the part and its tool in one line is allowed.
- Version 0.0.111 and older cannot read part files written from now on.

## 0.0.114 (2026-12-29)

The form of a code's parameters: what a worker met in the real window.

### Changed
- A description under a field takes as many lines as it needs, three at most, broken between words (before: one line, cut); the tip has
  the whole of what is longer. A file name that does not fit the title stands whole under the title "Parameters".
- While the form is open the message after a run no longer lists the parameters. "code" instead of "script" wherever a person reads about
  a `.cdc`.
- A run started from the form (or "Run again") never turns, shifts or zooms the view; only the first run of a file fits it.
- The words over the view end before the panel Code and may take six lines there.

### Added
- Ways back to the form: a line "Parameters" in the list of the button Open, a button "Parameters" in the panel Code, and the button
  Parameters of the ribbon shows the form whenever a code with parameters made the project. Closing the panel Code leaves the form.
- `code.open_shows` on the page Program of the settings window; it is kept over a restart.

### Fixed
- The form was lost after the panel Code was shown and closed, or after its own X, and nothing brought it back.
- A value the code refused held the whole form until Esc, and the field kept the refused number. Now the reason stands under the form,
  the field shows the value of the model, and the next click or Tab works. The message speaks of the value, not of the file.
- The question after work by hand moved the rows between the first and the second click.
- "Run again" after work by hand said the old project "is kept as project-old.cadaster" also when no project file exists (`--open`):
  it says what is true in each case.
- Old refusals stayed under the form after later good runs.

## 0.0.113 (2026-12-29)

Lines at an angle and lines that touch.

### Added
- The tool Line has four more ways, each makes one ordinary line that stands alone (tabs of its panel, lines in the corner list of its
  button with a picture each, in both button sets):
  - **At angle**: a point, then the angle. It ends at a typed length, at the foot of a click, or exactly on the piece the mouse is near
    ("ends on line 3" stands beside the mouse). `line from 0 0 angle 30 length 40`, `line from 0 0 angle 30 onto line 3`.
  - **Touch, angle**: touches a circle or an arc at a typed angle, or parallel to a line that is clicked, on the side of the mouse.
    `line touching circle 2 angle 30 length 40 near 50 20`.
  - **Touch, from point**: from a point to where it touches a circle or an arc. `line from 0 0 touching circle 2 near 20 5`.
  - **Touch two**: touches two circles or arcs, from the one to the other. `line touching circle 2 circle 5 near 10 20 60 25`.
- A typed angle is exact and stays so whatever says where the line ends. An arc is touched on the arc itself, never on the rest of its
  circle. What cannot be (a point inside the circle, one circle inside the other) is refused with the reason and makes nothing.
- Nothing ties the line to what it touches: it is an ordinary line afterwards.

### Changed
- A set of buttons that a person has changed keeps its own lists: the new lines come there with `ribbon reset <set>`.

## 0.0.112 (2026-12-29)

The parameters of a code as a form.

### Added
- Opening or dropping a `.cdc` that declares parameters shows the panel Parameters as a form beside the model: one row per parameter
  with its name, a field and, under it, the comment of its line in the code (cut to the width, whole in the tip). A calculated default
  shows its formula. `true` / `false` is a switch: one click changes it and runs the code.
- A value that is not the one of the code is marked (a bar at the left, a bold name) and has a button that puts the value of the code
  back; one button below for all. By command: `param:reset { parameter = "wall" }`, `param:reset {}`.
- Under the rows: what the code printed last (three lines at most), or why the last run failed. The title names the file.
- Setting `code.open_shows parameters|code|both` (default `parameters`): which panel opens with a code.

### Changed
- After work by hand on a project that a code made, the form still lists the parameters. A new value asks once; the same once more runs
  the code. `param:set` in the window behaves the same; in a `--run` script it is refused as before.
- A run that fails no longer leaves its values in the table of the panel.
- The file of a code is watched while the panel Code or the form is open (before: the panel Code only).
- A code without parameters, and a code that ends with an error, show the panel Code as before.

## 0.0.111 (2026-12-29)

A relief from elements: what stood in the way of the owner's way to it.

### Added
- An array up the wall of a turned body: `array row Drop along wall of Pot count 5` stands the members on the wall of a body made by
  `revolve`; no edge and no helper part is needed. Lines and arcs of the outline that run on smoothly are one line; where it has corners,
  `piece <n>` says which (the refusal lists them).
- `fuse`, `cut` and `common` take an array or an assembly as the tool: every body in it with all its repeats, in one step and one undo.
  The answer and `list` say how many bodies it were. A body that hangs in the air, adds nothing or cannot be joined refuses the whole line
  and is named.
- A mirrored copy in one word: `mirror plane xz row A copy`. The original stays; for a part, an instance and an assembly. It is a copy of
  its own: later changes of the original do not reach it.
- `view fit all`: everything that is shown into the window, whichever part is active. Also in the list beside the button Fit.

### Changed
- A fuse with a part that an array repeats says so: "fused with Pin.1 and its 5 repeats" (it always took them along).
- Elements that lie flush with each other (a half and its mirror image) are joined with each other first where the wall would refuse them
  one after the other.
- `stepall` (and `step file` of an assembly) counts things and shapes: "23 things (4 different shapes)".
- "Save STEP" of an assembly that was moved writes it where it stands now (as STL did), not where it stood before the move.
- With `export.tools off` the members of an array of arrays that cut are left out of `stepall` and `stlall`, like those of one array.

### Fixed
- `step file` and `stl file` refused a row that is an array or an assembly ("the row has no body"): they write all its bodies, instances
  too, where they stand in the project.

## 0.0.110 (2026-12-29)

Inside only: the shared geometry library of the kernel, second part.

### Changed
- The exact copies the first part had left in the kernel have one home each: `space::angle`, `space::lift`, `space::boxes_apart`, a `space::mix`
  for any count of numbers; a union-find of the crate; the loops of a face and an empty plane face in the model. Exact copies of
  functions in the kernel: 13 groups before, none after.
- 368 places in the kernel where such a helper was written out by hand now call it, each only where the operations stand in the same order.
- The variants of `unit` that guard a zero length differently stay as they are; each now says in a comment how it differs.

## 0.0.109 (2026-12-29)

The ribbon, first part of the owner's comments on it.

### Changed
- The ribbon has one height in every built-in set (124; the set direct no longer has a height of its own), so switching sets does not move
  the view. A settings file that still holds the old starting value 114 follows.
- Tabs that do not fit stand in several rows, every tab whole, each row filled to the full width. The row of the open tab is the lowest; a
  click on a tab of an upper row brings its row down. The version text is left out while there are several rows.
- A tool that means the same in the sets default and direct has the same picture in both.

### Added
- Setting `view.ribbon_tab_rows`: `follow` (the starting value), `fixed` (the rows stay, the open tab is only marked), `one row` (one row
  scrolled by two arrows, as before). In the settings window: page Ribbon, "Tabs that do not fit".
- Every line of a corner list has a picture of its own way (38 new pictures).

## 0.0.108 (2026-12-29)

Inside only: the shared geometry library of the kernel, first part.

### Changed
- The kernel has two public modules, `plane` (points and directions in a plane) and `space` (in space), with the small helpers every file
  used to write again for itself: sum, difference, scaling, scalar and vector product, length, distance, unit direction, a point along a
  stretch, the normal of a triangle, the distance to a stretch, the area of an outline, a point inside an outline. 76 copies inside the
  kernel are replaced by them; each was compared with its replacement token for token. No result changes. Examples for developers stand
  in the doc of every function and are run as tests.

## 0.0.107 (2026-12-29)

The sketch side of the owner's comments, second part.

### Added
- Extrude: the sketch can be shifted for one pull. The field Shift, a small handle on the outline, or, with that field marked, a click on a
  flat face parallel to the sketch: the pull begins at that distance, the outline is shown there as a ghost. The sketch itself never moves.
  So one sketch makes a whole part, each region at its own height. By command: `extrude shift 11.8 height 2.2`.
- Extrude goes five ways, by a row of buttons: Along, Against, Two (a second height, Back), Whole (both sides, the number is the whole
  thickness), Each (both sides, the number is the height of each side). By command: `extrude height 5 back 3`,
  `extrude height 14 symmetric`, `extrude height 7 each_side`; the last two make the same body.
- The panel Extrude opens on the way that was used last, also after the program was closed, and every way keeps its own last numbers.
- A small button beside Height, Back and Shift puts the number used last time into the field; the tip says which one.
- A click on a number field of the panel Extrude (Revolve, Cone cut, Sheet) marks it, as Tab does.
- The view glides to where the program puts it (a sketch that is looked at, a side view, the corner, Fit) in 0.3 seconds. Setting
  `view.glide_seconds`, 0: it jumps. A show glides on its own clock.
- The button New (sketch) asks how and where: on a plane of the origin, a sketch or a flat face; at a typed distance from one; by a point
  and a direction; through three points; by numbers; through the axis of a cylinder.

### Changed
- Mirror: an open chain that begins and ends on the mirror line is one closed outline with its image, so a plain Extrude takes it. The
  lines of such an image are numbered in the opposite order than in 0.0.106.
- A sketch without a closed outline whose lines enclose something: the refusal of a plain pull names the regions.

### Fixed
- "Sketch on ..." with the numbers left out made a sketch on XY without a word. Now it names the number that is missing and makes nothing.

## 0.0.106 (2026-12-28)

The sketch side of the owner's comments, first part.

### Added
- Move from point to point. Move with pieces of a sketch picked has the button "2 points: from, to": click the point to start from, then the
  point it arrives at (ends, centres, middles, helper lines are caught). A line shows the way. Also in the menu of a right click.
  By command: `movepiece line 2 from 40 30 to 80 50`.
- Mirror in a sketch, without a link. Pick lines, arcs, circles, helper lines, press Mirror, click a straight line or a helper line: mirrored
  copies are made and picked. The originals stay, nothing ties a copy to its original. Half an outline and its mirror image are one outline.
  By command: `mirrorpiece line 1 2 circle 0 about helper 1`.
- A parallel helper line at a typed distance: Parallel, click the line, type the distance, Enter. It goes to the side the mouse is on.
- A line that is picked before Parallel, Square or At angle is the line the helper line refers to.
- Endless helper lines, and so the two lines through the origin of a sketch, are handled like any other piece: a click, a frame from right to
  left or Ctrl + click picks them, Delete and the menu of a right click delete them, a drag moves them sideways (they catch ends and centres on
  their way), Move moves them, a typed number and Enter shifts the picked one sideways by that much.
- A helper line is turned about a clicked point: right click > Turn about a point; then a click, a drag, or typed degrees.
### Changed
- Helper lines keep their numbers for good, as lines and circles do: a deleted one leaves its number empty. Older files open as they were.
- What lights up shows what it is: a helper, auxiliary or centre line keeps its dashes and has colours of its own, under the mouse and when
  picked; a real line and a real circle light up solid; a corner is a hollow square (filled when picked), a set size gets a frame.
- A typed number pulls only while a pull is on (Extrude, Revolve, Sheet ...) or while the arrow of a face was taken. With Select, a drawing tool
  or a helper tool on, a number that no field takes is not collected; the line at the bottom says what takes numbers. So a number typed on a
  clicked face moves it no more: click its arrow first, or right click the face and take Pull.
- Shift held while drawing: nothing is caught, held or rounded, the point is where the mouse is (it was Ctrl; setting
  `mouse.no_snap_while_held`, an older settings file follows). The tool Spline takes a smooth end by the key Space instead of Shift + click
  (setting `keys.smooth_end`).
- As soon as a number is typed for the piece that is drawn, the numbers count as they are typed and the rest follows the mouse without catching,
  holds or steps, until the piece is taken or the numbers are cleared.
- In a script `key <name>` with an unknown name is refused, with the names there are; before, its first letter was typed.
### Fixed
- A number typed while Parallel, Square, At angle or Turn waits for a click no longer goes to the pull ("height of the body"): the line at the
  bottom says what to click first.
- At angle takes a minus sign.
- A crossing of lines, arcs, circles and helper lines is a point that is caught, and it wins over the level, upright and tangent holds, over
  the step of whole millimetres and over the corners of bodies; of several points the nearest to the mouse is taken. The word beside the mouse
  names what crosses. A held way that runs over a line is caught exactly there.
- The rim of a circle that catches a point goes through it; before, the radius was rounded to its step.

Not in this version yet: the ways of "New sketch", the glide of the view to a sketch, the pull from a shifted sketch.

## 0.0.105 (2026-12-28)

A show: a code file plays the window, for lessons and videos.

- A `.cdc` file that uses the space `ui` is a show. A drawn cursor goes to the buttons, presses them and types the values; the line of the script that runs is shown. Space pauses, Esc stops. It plays on a stage of its own: the project and the settings of the person are untouched, and what it saves goes into `<name>-show` beside the file.
- A first lesson: `examples/code/shows/plate-with-four-holes.cdc` (a plate with four holes, about one minute).
- Things are named instead of aimed at by pixels: `where`, `hover`, `click`, `rclick`, `dclick`, `mouse_down`, `mouse_up` take `button "tab | group | label"`, `field "label"`, `row "name"`, `at u v`, `point x y z`.
- `size <w> <h>` sizes the real window at once and is kept for the next start; a size equal to the screen fills it without a title bar.
- Several commands in one line of the command line, separated by `;`.
- Ctrl+V pastes into the command line and into fields; Ctrl+C copies the marked field or the answer.
- A show and the animation of the wheel have one clock.
- `theatre <file.cdc> [every <seconds> into <folder>]` plays a show without a window and writes pictures.

Not tried on a real screen before the release: Space and Esc during a show, the clipboard on Windows, `size` on a real window. Only the fields of the Hole panel and of the form tools can be named so far.

## 0.0.104 (2026-12-28)

- The wheel of the mouse zooms within 0.2 seconds instead of at once: quick at first, with a soft landing. The place under the mouse stays under it all the way; notches that come on the way add up. A press of a mouse button or of a key ends it at its goal. Setting `view.zoom_seconds` (0 = at once, as before).
- Script command `tick <seconds>` moves the clock of a view that is on its way.

Not tried on a real screen before the release: how the zoom feels, and a touchpad.

## 0.0.103 (2026-12-28)

Small things the owner asked for while trying 0.0.102.

- The fields beside the mouse while a line or an arc is drawn: a row on top with the place of the point in the sketch (X and Y), then Length and Angle (Radius and Turn), then the way from the point before in X and in Y. All can be typed; Tab walks through them.
- The two directions of a sketch are written X and Y in fields, hints and at the arrows of Move (U and V in 0.0.102).
- The words "helper line", "level" and "upright" no longer stand beside the mouse while drawing. The point is caught as before.
- A drawn line takes no typed length any more: with a line picked a typed number changes nothing and the bottom line says how to change it (drag, or Move with a typed way). The command `len` stays for old projects. A circle still takes a typed diameter.
- Set direct: Line/Arc, Rectangle and Circle show the pictures of the set default.

## 0.0.102 (2026-12-28)

Sketches made right: drawing lines and arcs, picking, moving and deleting pieces, what a pull takes.

- Nothing closes by itself. Enter, a middle click and Esc end a chain of lines open; the outline closes by a click on its first point (a ring marks it), by the button Close or by F5.
- Line / Arc in one go: Space changes from line to arc and back while drawing, an arc goes on without a corner, the line behind an arc keeps to the tangent while the mouse is near it. Arc by 3 points. Fields for length and angle (radius and turn for an arc) beside the mouse.
- The word beside the mouse says what the next point catches. Middles of lines, the lines themselves, circles and the last point of a chain are caught now; before, only corners.
- Another tool, a pull or Undo while a chain is drawn no longer throws it away.
- Picking in a sketch: a click, Ctrl + click adds, a frame picks several, a double click picks the whole outline, a right click shows the menu of the piece. Corners can be picked.
- Delete removes what is picked (lines, arcs, circles, set sizes). The other pieces keep their numbers. Fixed: Delete with one line picked in a new sketch removed the whole sketch.
- Dragging a line or a corner stretches what hangs on it and leaves the rest. Move works on picked pieces (`movepiece`).
- Regions: a click takes exactly the region under the mouse, Ctrl + click adds or drops one; a region can be picked before Extrude. Taken regions have a plain fill, no hatching.
- The arrow of a pull has one head, along the normal of the sketch. The sign of a height is its way: minus goes against the normal (a cut into a face is typed as -5).
- A new sketch has two endless helper lines through its own origin, along U and V; an empty project shows them on XY at once. It is a pair of the command (`sketch xy origin_lines on`), so one Undo removes the sketch; setting `sketch.origin_lines`.
- The switches of View > Show count for the mouse too: what is not drawn is not caught or picked.
- Fields and messages of a sketch say U and V.

Not yet: a helper line cannot be picked with Select, dragged or turned; it lights up like a drawn line; moving pieces has no turning. A `.cdf` project written by this version is refused by older versions (the word `origin_lines`); `.cdg` opens.

## 0.0.101 (2026-12-28)

The faults of the window the owner ran into himself.

- The list of ribbon sets opens directly under its button and may be moved anywhere inside the window.
- A middle click while the line tool is drawing ends the chain as it is (an open chain stays open); it no longer closes the outline. Enter does what it did: it closes an outline of three points or more.
- Every new line starts on the way Line. While there is no piece yet, the tab Arc on is grey and says why when pressed.
- Move: a click on a line or circle of a sketch in the view picks that sketch, as a click on its row does.
- View > Show: Axes, Sizes, Sketches, Auxiliary lines can be switched off (settings `view.show_axes`, `view.show_sizes`, `view.show_sketches`, `view.show_aux`; all on by default, kept between starts).
- Set direct: the group New has the button Sketch (a new sketch: the list of all ways to make one), beside Part and Assembly.
- `stl` and `step` say first what became of the thread of a threaded standard part; the window shows the same in a box until the next click or key.
- Delete (the key, the scissors, the command `delete line <n>`) removes lines, arcs and circles of the open sketch. The outline stays as open pieces, a size on a removed piece goes with it, the pieces behind are numbered anew.
- `ribbon list [<set>]` lists every button of a set.
- The wheel over the ribbon tabs changes the tab (wheel down: the next one to the right); `set mouse.tab_wheel inverted` turns only this.

## 0.0.100 (2026-12-28)

The look of the window, as the owner showed it.

### Added
- The window has smooth letters of true width (the font Inter, SIL Open Font License, see `THIRD-PARTY.md`): Latin, Cyrillic, Greek
  and the signs of drawings. A text is measured by its letters, so buttons and tabs are narrower and more of the ribbon fits.
  The labels in the 3D view keep letters of one width.
- What can be pressed looks as if it can be pressed, also without the mouse on it: tabs, tools of the ribbon, buttons, lists,
  arrows, tick boxes. What is typed into lies in. The tool that is on is a blue plate. Tabs and rows light up under the mouse.
- Panels, menus, lists, tool tips and the Settings window have a frame, round corners and a shadow, panels a title strip.
- The status line and the answer of the program stand in boxes over the view; the hints have a strip of their own at the bottom.
- The chosen row of the tree is a blue bar over the whole width; `Project` has a head line with the plate `+ new`.
- The title bar of the window is asked to be dark or light like the theme.
- The look can be changed: colours `colors.ribbon`, `colors.captions`, `colors.tree`, `colors.chosen`, `colors.strip`, `colors.frame`,
  `colors.text_on` beside the older ones; radii, edges, fall of brightness and shadow in `numbers.gui.look.*`; the largest pictures of
  the ribbon in `layout.icon_large_most` and `layout.icon_small_most`.
### Changed
- The starting colours of both themes. A settings file that still holds the starting colours of before gets the new ones; a colour
  you chose yourself stays.
- The ribbon is a little higher (`layout.tabs_height` 27, `layout.ribbon_height` 114, the set direct 124), its pictures smaller.
- The - and + beside a number are now two small arrows at the right end of its field.
- The window that is drawn by the processor paints faster, and small pictures have smooth edges there too.
### Removed
- `numbers.gui.ribbon.caption` (now `ribbon.names`), `ribbon.lit_mix`, `ribbon.over_mix`, `ribbon.edge_mix` (now `look.*`).
- `THIRD-PARTY.md`: the licence of the font Inter, whose letters are baked into the program. It goes with every copy of the program.

## 0.0.99 (2026-12-26)

- THE LICENCE GATE MOVES: the licence with paid commercial use starts with version 1.0.0, not with 0.0.100. The file is `LICENSE-from-1.0.0.md` now. Every version before 1.0.0 stays open source (MIT or Apache 2.0). Versions are counted on as before: 0.0.99, 0.0.100, 0.0.101, one for every finished work.
- The guide: the section on the vase of two spirals stood in the middle of the list "I want to"; it is back in its place.

### Added
- **CADaster Code (`.cdc`)**: a project written as a program in Lua 5.4, with parameters, loops, functions and questions whose answers the code goes on with. Every command of the program is a call `space:verb { name = value }`; the result is an ordinary project. `--open x.cdc`, `--param name=value`, File > Open, the panel Code (runs again when an editor writes the file), the tool `cad_code` for language models, `run()` for saved projects and other codes. Examples in `examples/code`.
- `cadaster --commands [card | space | space:verb]`: the reference of all commands, from the table the program checks them by.
- `measure volume`.
- Commands may be written `space:verb { ... }` wherever a line is typed or read; `--convert old.cdf new.cdf`. Files are written as before (setting `files.commands`).

### Fixed
- `--open` of a file that cannot be read as a whole said nothing and ended with 0: it says why and ends with 1.

## 0.0.99 pre 3

### Added
- **A vase of two spirals**: `vase.make ... twist 60 counter 37`, or by the ratio of the two angles `counter ratio golden` (also a number, `3/2`; `ratio 1`: the mirrored pair), or by heights `counter_at`. The same section and profile pulled up the one way and the other way, united into one body: one row, one command, `vase.change` changes it, `counter off` takes the second spiral away. With a wall it is hollow all through.
- The panel Vase: the row Counter with ready ratios. Both spirals are shown at once as coarse nets; the exact union is made in the background, another number drops it, OK before it is ready takes it when it is.
- Two spirals that do not unite are delivered as a pair (two bodies in one model, written to one STEP and one STL), and the answer, the panel, the tree and `list` say so and why. `if_refused pair|refuse`.
- `measure lean` of such a vase answers for the outside of the united body and says how it was found.
- Settings `vase.counter`, `vase.counter_ratio`, `vase.counter_ratios`, `vase.counter_refused`, `vase.counter_exact`, `vase.counter_coarse_mm`.
- Example `two-spirals.cdf`.

### Fixed
- `fuse` and `common` of twisted bodies: a curve that begins at a corner where the two walls are nearly tangent is now followed back to that corner. Stars twisted against each other were refused ("a curve that starts at a corner was not found").

### Limits
- Not united: a drawn section with arcs about its zero point, and two spirals whose sections nearly fall together just at the rim. A pair takes no steps, holes or cuts.

## 0.0.99 pre 2

### Fixed
- The button **Text** opened the panel "Part from a mesh"; **Part from a mesh > Of a file** opened "Point to point" (two tools had the same private key).
- Ribbon set `direct`: entries that were grey although their tool is built run it now: Command line, Colour, Measure size (Volume, Mass), Arc (Three points, Tangent), Chain of lines, Line at an angle, the level and upright helper lines, Move a face, Offset a face, Remove faces, Copies in a row / in a ring, Hole (Feature tab), Picture to a file.

## 0.0.99 pre 1

### Added
- **Text in sketches**: `text "Hello" height 10 [at x y] [stroke] [spacing] [align] [angle] [form lines]`, in a stroke font of the program's own (Latin, Cyrillic, German letters, digits, signs), drawn from nothing. Outlines of lines and arcs. Settings `text.stroke`, `text.spacing`. Window: Sketch > Spline > Text.
- **A draft over arcs and holes**: `extrude ... angle` for outlines with arcs and for bodies with inner outlines; strokes whose walls meet end in a ridge, a circle in a point.
- **A plane by a point and a direction**: `sketch at x y z direction|towards x y z`; the axes turn to the nearest axis of the project. Setting `sketch.direction_axes nearest|horizontal`.
- **Rods, tubes, holes from point to point**: `cylinder from ... to ... diameter 10 [inner 6]`, `negative hole ... at ... direction|towards ...`.
- `cadaster --run-strict "..."` stops at the first refused line; `--refused fail|ignore|stop`; setting `run.refused`. `set` alone lists the settings.
- The window draws names and answers with Cyrillic letters and umlauts.
- Examples `text.cdf`, `rods.cdf`.

### Changed
- **`cadaster --run` ends with the exit code 1 when a line was refused** (before: 0). `--refused ignore` or `set run.refused ignore`: as before.
- Every line of a script has an answer of its own; unknown words answer `unknown command` whether there is a part or not.
- In a sketch on a face an outline that lies whole inside another one is a hole of it when nothing else is said (before: the pull was refused).

### Fixed
- `offset ... side around`: where an arc leaves a stroke along its tangent, slivers could become a whole circle or an outline of no size.

### Limits
- The mouth of a hole along a direction is square to it. At a few odd sizes and steep drafts a letter is refused.
- **A closed STL mesh becomes a part**: `mesh.recognise [row <mesh> | file "x.stl"]`. Every flat region becomes one flat face with its holes; collinear pieces of an edge are one edge. The part can be cut, rounded and exported as STEP. The body is kept in the line, so a project does not need the STL file. In the window: right click on a mesh row > Make a part, and Part from a closed mesh behind the arrow of Open STEP.
- `mesh.holes`: every hole, crossing and other fault of a mesh with its size and place.
- Settings `recognise.kinds` (`flat`), `recognise.angle_deg`, `recognise.within_mm`, `recognise.several refuse|all`.
- Example `recognised.cdf`.

### Limits
- Round walls stay facetted: only flat faces are recognised for now.
- A mesh that is not closed or runs through itself is refused, with the places. Nothing is repaired but triangles without a height and corners that differ in the last digits.

### Added
- **The precision of zero of a model**: one length, 0.00001 mm unless you say otherwise. Two places nearer together than it are one place for `cut`, `fuse` and `common`; what is farther apart stays apart, and nothing between the two is refused any more (distances of 0.000001 to 0.00001 mm were). `precision 0.0001 row "Part.1"`, `precision new 0.0001` (models made from now on), `precision` (what every model has); in the window Properties, Precision. Setting `model.precision_zero` for new projects.
- The answer of a boolean says when it closed gaps (how many places, the largest one), and how far apart two bodies stand that nearly touch and are not joined.
- Two models with different precisions: the coarser one counts where they meet. Setting `boolean.zero_between coarser|finer|part`, in an open project `precision between ...`.
- **A project remembers the numbers it was built with**: the precision of zero, and the numbers of the geometry table that were not at their starting values, stand in the file (`.cdf`; in a `.cdg` too) as ordinary lines and count again when it is opened, for its models only. The numbers of the program are not changed by it. Opening says how many a file brings and which. A name this version does not know is left out, and said.
- A STEP file states the precision of zero of the model as its uncertainty.
- Example `precision.cdf`.

### Changed
- Ten starting values of the geometry table follow from the precision of zero (0.00001 mm) and are larger than before: `boolean_snap` 1e-7, `boolean_band` 4e-7, `boolean_touch_same` 1e-6 are all 1e-5 now, `samples.grid.boolean_cell` 4e-6 is 2e-5. A settings file that still holds the old starting values gets the new ones.
- `fuse` and `cut` name what really stopped them (the last way that was tried), not the first reason.

### Fixed
- A project with a refused step opened as if nothing were missing. The message says now WHAT IS SHOWN IS UNFINISHED with the step and the reason, and `cadaster --open file --run ...` ends with exit code 1.

### Limits
- 0.000001 mm is the finest precision (edges on round and free-form walls lie up to that far off them), 0.001 mm the coarsest.
- Bodies that would hang together only along a line or at a point stay refused at any precision.
- Bodies with round walls that overlap by 1.1 to 2 times the precision of zero in a flat strip stay refused, as before.
- A twisted vase and its mirror image: refused when an arc of the outline is split exactly at the peak of a lobe (draw it as one arc), and when an arc has its middle on the axis (the walls then lie in each other).

## 0.0.98 (2026-12-26)

### Fixed
- **A body and its mirror image**: a vase twisted to the left united with the same vase twisted to the right (exactly the same size) was refused ("a face goes through a corner, or two edges meet"). `fuse` and `common` now make one valid solid of them; so do two pipes of one radius whose axes cross. The walls of such bodies are tangent to each other in single places and cross there all the same; these places are now found first and the curves begin and end there. Example `mirrored-vase.cdf`.

### Limits
- `cut` of one mirrored vase out of the other leaves separate slivers, or slivers that touch in a point, and is refused as such, as every cut that does not leave one solid.
### Added
- A table of the numbers of the interface (waiting times, pick distances, sizes of panels, rows, menus, ribbon, drag arrows), each with a range and a description: `settings/settings-numbers-gui.lua`, settings page Interface numbers, `set numbers.gui.<area>.<name> <value>`. Starting values are unchanged.

### Added
- **Shell**: `shell thickness 2 open near x y z ... side in|out`: a part becomes hollow, faces chosen stay open. Setting `shell.side`.
- **Offset in sketches**: `offset distance 2 side around|out|in|left|right corners round|sharp`: the outline of strokes, or a line beside an outline. The elements and what they came from are kept in the line. Setting `offset.corners`.
- **Fillets and chamfers over corners**: edges that meet in a corner are rounded together with mitred corners; chains with small corners (up to 10 degrees) are followed; short edges are gone over.
- Setting `mesh.path relative|full|name`: how a saved project keeps the path of a mesh. A mesh is also looked for beside the project file.
- Example `hollow.cdf`.

### Limits
- No shell of free-form or twisted walls, none with a round between an open face and the wall. Splines and ellipses have no offset.
- Corners are mitred for outer edges with one common face and one angle between the faces; a round over a corner beside an arc is refused (a chamfer works).

## 0.0.97 (2026-12-26)

### Added
- The table of magic numbers now also holds sample counts, step and retry counts, march steps and inner mesh chords. Starting values are unchanged.
- A test that fails on a new bare tolerance literal in the kernel or sketch sources (`crates/kernel/tests/bare_numbers.rs`, allow-list beside it).

### Fixed
- Five entries of 0.0.96 that nothing read are removed (setting them did nothing); an old settings file that names them is read without complaint.

### Added
- **A mesh to model over**: `stl.open file "boat.stl"` shows an STL file as a reference row. It is no part and is never exported; only its path is kept in the project.
- **Section of a mesh**: `mesh.section` draws where the plane of the open sketch cuts the mesh into the sketch: lines, arcs and circles, or curves (`fit`, `within`, `least`, `near`). The elements are kept in the line, so a project does not need the file.
- **Smallest distances**: `measure distance` between any two of point, edge, face, part and mesh, on the exact surfaces.
- `measure box`: the exact box round parts and meshes. `measure compare`: how far two parts, or a part and a mesh, lie off each other, both ways.
- In the window: Mesh for reference behind the arrow of Open STEP (or drag the file onto the window), Distances, box, compare behind the arrow of Measure.
- Settings `mesh.fit`, `mesh.within_mm`, `measure.compare_within_mm`, `measure.compare_chord_mm`; colour `colors.mesh_reference`. Example `underlay.cdf`.

### Limits
- Lines and arcs that are found meet in points of the mesh and are not made tangent; nothing is aligned before a comparison.

## 0.0.96 (2026-12-26)

### Added
- **Pictures of parts**: File > Save picture, `picture file x.png`: white ground, grey shading, smooth round walls and sharp edges, no interface.
- **Atlases**: `picture atlas file x.png columns 12`: many parts in a grid at one scale, the name under each.
- Settings `picture.*` (view, outline, colour, ground, sizes).
- A thumbnail module for the Windows explorer (`cadaster_thumbs.dll`) and `files.thumbnails on|off|state|check`; also a switch in the settings window. **Not tried on Windows yet** (docs/thumbnails-test.md).
- A file without a picture shows a sign and its name in the list of File > Open (files.dialog typed).

### Changed
- The preview kept in a `.cdg` is made by the picture renderer (setting `files.preview_look view`: as before). Older files keep their preview until saved again.

### Added
- **The magic numbers of the geometry are a setting**: the thresholds that decide equal / zero / parallel, stop an iteration or guard a division are a table grouped as class, meaning and place, each with a comment. File `settings/settings-numbers-geometry.lua`, page Numbers of the settings window, command `set numbers.geometry.<class>.<meaning>.<place> <value>`. The values are the ones the program had, so nothing is computed differently.

### Added
- **Sweep**: `sweep profile <sketch> along <sketch>`, `along edge ...|near ...|face ... of <part>`: a closed outline carried along a path, open or closed; a new part, or `row <part> add|cut`. Flat paths: exact walls along lines and arcs, sharp corners joined, also beside curves. Paths in space: square to the path, or `keep upright` with corners (a lip round the deck of a hull). `round <mm>` for bent pipes, holes in the profile for tubes.
- In the window: the panel Sweep behind the arrow of Extrude. Settings `sweep.seat drawn|zero`, `sweep.keep square|upright`.
- **Vases on curves**: `vase.make section sketch` takes outlines with splines, ellipses, parabolas and conics: radius and twist by height, wall and floor, the lean, the regular STL net, STEP.
- Example `sweep.cdf`.

### Not yet
- A sweep does not change with its sketches; screw lines are no path; a closed path takes no profile with a hole.
- A vase wall beside a sharp corner with a curve, when the radius changes with the height.

## 0.0.95

### Added
- **Loft**: `loft through <sketch> <sketch> ...` makes a solid through the outlines of two or more sketches on any planes; `smooth` or `ruled` between them. The sections may have different numbers and kinds of sides (lines, arcs, splines, conics). `tie` says which points belong together. `loft row <part> add|cut ...` joins it to a part or cuts it out.
- In the window: the panel Loft behind the arrow of Extrude, also for the selected sketches.
- Settings `loft.between smooth|ruled` and `loft.match corners|length`.
- Example `hull.cdf`: a boat's hull through seven stations.

### Changed
- STL of a part by the angle: the tightest bend of a sketch curve is searched for, not only looked at in nine places.

### Not yet
- A loft cannot end in a point or follow guide curves, and it does not change with its sketches.

## 0.0.94 (2026-12-25)

### Added
- **Delete takes away the ledge between two bodies that stand on each other**: the walls above and below it grow until they meet in a new edge. Flat walls and cones, strips from 0.5 to 0.005 mm, all ledges of a hull in one step.
- Setting `delete.takes_whole_band` (`on`): a piece of a ledge takes the other pieces round the body with it; the answer says so.
- A refused Delete names what can be deleted instead; it is tried before it is named.
- Example `hull-without-ledges.cdf`.

### Changed
- Faces that do not meet: the answer names the two and says how far apart they are, or where they would meet and what ends before.

### Fixed
- Deleting a ring of a dimple above a ball-shaped bottom could leave the whole ball as a hollow in the open air: refused now.
- After some of several groups were deleted, a refusal named the faces of the rest by wrong numbers.
## 0.0.93 (2026-12-25)

### Changed
- **Which face is selected is seen at once**: every selected face has its own outline and a 5 % layer of orange, the one selected last outline and layer of yellow. With whole parts the last part is yellow. A selected face no longer lights the edges of its whole part.
- The tool of the right-click menu is named **Cut** (it was Scissors); its picture has the blades up.

### Added
- Settings `colors.selected_last` (#ffd800), `view.selected_last_opacity` (0.05), `view.selected_outline_pixels` (3).
## 0.0.92 (2026-12-25)

### Added
- **Curves in sketches**: `spline` through points (directions at its ends, closed), `ellipse` and its arc, `parabola` (vertex and focus, or three points and the axis), `conic`. Each is also a side of `poly`; `smooth` joins a spline to its neighbours without a corner. Exact in the body and in the STEP file: a turned parabola is a true paraboloid.
- In the window: Spline in Sketch > Draw, the panel Curves behind the arrow of the group.
- STEP: SURFACE_OF_REVOLUTION and SURFACE_OF_LINEAR_EXTRUSION over B-splines and conics are written and read.
- A plane cuts a paraboloid or an ellipsoid of revolution in a true circle, ellipse or parabola.
- Example `curves.cdf`.

### Fixed
- **STEP: a face turned from an arc whose circle reaches over the axis (DEGENERATE_TOROIDAL_SURFACE, the inner sheet) had the wrong sense.** OpenCascade read a negative volume. The writer and the reader now follow the standard; files written by versions before 0.0.92 are still read as they were meant.
- Fillets and chamfers all round a curved rim were refused as too large.

### Not yet
- A wall over a curve cannot lean or twist. A true paraboloid at 500 places takes 2 minutes, the same tool of cones half a minute.
## 0.0.91 (2026-12-25)

### Added
- **A right click on what is selected opens a menu of tools** (buttons with icons): Scissors, Move, Pull, Sketch on it, Fillet, Chamfer, Measure; for parts Scissors, Move / Place, Hide, Make own, Apply cuts, Change vase, Properties; the rest under More. Setting `view.right_menu tools|list`.
- STL settings `stl.deviation_mm` (0.1), `stl.angle_deg` (20), `stl.warn_mb` (30), a page STL in the settings window.
- `view.active_edge_pixels`, `view.active_edge_brightness`, `view.selected_edge_pixels`, `view.selected_edge_brightness`.
- `measure radius at <height>`, `measure size`, the lean of the inner wall of a vase, `ribbon tab [<name>]`.
- A warning when a cut opens the wall of a vase.
- Settings `sketch.after_pull`, `sketch.tool_at_start`.

### Changed
- **BREAKING** A tool that has cut is hidden (`model.keep_tool` is `off`); hidden rows are not exported.
- **BREAKING** The right click shows tools, and they work on what is selected, not on what is under the mouse.
- **BREAKING** STL files are much coarser by default (a hollow vase 160 high: 4.4 MB instead of 39 MB). `stl.chord_mm` is now the old name of `stl.deviation_mm`; the value 0.01 counts as not set.
- **BREAKING** `set` answers `key: old -> new`, refuses an unknown key, and works from the command line of the window.
- After a pull of the window the sketch is closed.
- `step file` and `stepall` answer what they wrote.
- All tools or members that reach nothing are named at once, with the line that is taken.

### Fixed
- A number typed on a clicked face pulled an old sketch; a second rectangle went into the old sketch.
- Add / Take away set the typed height to 0.
- A new bolt or nut did not take over the selection; Ctrl+click did not add in the view; an empty click left "selected" standing.
- Long status messages were cut off; a Rectangle panel was open unasked; "height 40 mm" for a part 180 high.

## 0.0.90 (2026-12-25)

### Added
- **Cuts can be applied.** `cut|fuse|common ... apply` is a step of the part that keeps the finished body of the tool and where it stood; the tool is free afterwards (hidden, or deleted with `drop_tools`). Move, change or delete it: the part stays.
- **One tool at many places is one step**: `at <x> <y> <z> [normal ..] [turn ..]`, any number of times, `at members of <array>`, `at points of <sketch>`. All places go in one pass.
- `apply row <part> [tools ..] [drop_tools]`: live cuts, fuses, commons and negative bodies become steps. In the window: right click on the part, "Apply cuts".
- Setting `cut.keeps applied|live` (applied) and a switch in the panel Combine: what the buttons Cut, Fuse and Common do. Commands without `apply` stay live.
- **The whole proof runs behind the window.** After a cut only the place is proved at once; the whole body is proved in a thread. A fault marks the part in the tree and names the step and the place. Setting `boolean.proof_behind on|off` (on), command `prove [row <part>]`.
- Delete on the faces of an applied cut takes a hole or a dimple out again.
- Example `spiky-amphora.cdf`: one tool at 500 places, 2323 faces; the file is 41 KB.
- Kernel: `fuse_all`, `common_all`, `proved_whole_unless`.

### Changed
- The buttons Cut, Fuse and Common of the window apply; before they were live (`set cut.keeps live`).
- Fuse and common with several tools go in one pass: 60 slanted pins fused to a plate 0.3 s instead of 1.7 s.

### Not yet
- On a part with a live fuse or common an applied step is refused until these are applied too.
- Tools that end exactly in a face of the part and the holes of fasteners go one by one, as before.

## 0.0.89 (2026-12-25)

### Added
- **Many tools are cut out in one pass.** All negative bodies and cutting tools of a part that follow each other are taken out of it at once, also when they go through each other. A cylinder with 500 blunt tools: 50 s instead of 42 minutes, with the same volume, area and 2323 faces; 100 tools 9 s instead of 150 s; 60 holes made by 60 lines in a plate 1.3 s instead of 38 s. One more tool goes on from the body before.
- Setting `boolean.way many|one` (many): `one` cuts the tools one after the other as before.
- Setting `boolean.proof near|whole` (near): after a cut only what it made, and where it joins the rest, is proved. `whole` proves the whole body after every cut.
- STEP and STL: the whole body of a part that was cut in the general way is proved once before it is written; if that fails nothing is written and the answer says why (`anyway` writes it).
- Kernel: `cut_all`, `CutAll`, `Proof`, `proved_whole`, `combine_any_after`.
- `docs/speed-booleans.md`: where the time of a boolean goes, function by function, with calls and how it grows; which pairs of surfaces answer by a formula and which by steps.

### Changed
- A cut out of a large body with free-form walls takes about half the time: the older way is not asked a second time, only faces near the tool are meshed, and no second boolean is made to check the volume.
- The bodies of some cuts in free-form walls differ from those of 0.0.88 in the last digits (3 parts in ten billion of the volume in the examples).

### Not yet
- Tools that end exactly in a face of the part, fuse, common and the holes of fasteners go one by one, as before.
- After a cut the picture, the volume and the area are still made of the whole body: in large bodies this takes longer than the cut now.

## 0.0.88 (2026-12-25)

### Added
- **The frame takes parts and faces of everything that is shown.** A part wholly in it is selected as a part, of the others the faces wholly in it (left to right) or touched by it (right to left). Ctrl or Shift adds. The status line counts: `selected: 2 parts, 5 faces of Plate.1`.
- **What is selected is dragged with the mouse.** Faces change the geometry of their part (the faces round them follow), parts selected whole only change their place, both in one drag and one undo step. A number typed meanwhile gives the exact way, Esc puts all back. When a face cannot go nothing goes, with the reason. The body is shown while it is dragged.
- Command `move face <id> ... by <dx> <dy> <dz> [row "<part>"]`: a step of the part, also on bodies from STEP files. Example `move-faces`.
- Kernel: `move_faces`: faces go by a vector, their neighbours follow on their own surfaces, the result is proved or refused with the place.
- **The arrows look like a model**: disc, round shaft, cone, with the light of the bodies, one size on the screen at every zoom, lighter under the mouse, yellow while held, dimmed where a body hides them. One handle for pulls, dragged faces and parts and the tool Move. Colours `colors.handle`, `colors.handle_add`, `colors.handle_cut`.
- **Extrude proposes to add or to take away**: any material of the selected parts (else of the active one) in the way, however little, and it takes away; else it adds. It asks again at every height, on both sides of the sketch. One click changes it and holds until another sketch is pulled. A cut through several selected parts leaves out those it does not reach.
- `extrude ... anywhere`: a pull whose sketch lies on no face, or that goes to the other side of it.

### Changed
- The left mouse button never turns the view, in no tool and with no setting; `mouse.left_rotates_in_3d` is gone.
- The panel of Extrude: two actions, Add and Take away; under them the switches New part and Through, and a line that says what is changed. The block "not used now" is gone from it.
- A sketch on no part that meets the active part proposes to cut it; before it always made a new part.
- Delete with several whole parts selected in the view deletes all of them.

### Fixed
- Kernel: `delete_faces` could refuse a face far from the origin of the part because of the rounding of its own check.

### Not yet
- No arrow for a thing that may go one way only is shown anywhere (the handle can do it).
- No ring for turning on the selection: the tool Move has it.

## 0.0.87 (2026-12-25)

### Added
- **A start does not compute the working project again.** Beside `work\project.cadaster` lies `project-bodies.cdg`: the same project with its finished bodies, written 3 s after the last change and when the program is closed. The commands stay the truth: the copy is used only when its commands are the first ones of the project, line for line; after a crash the later commands are run on it, else all are. A turned housing with threads of 76 commands: first picture after 0.2 s instead of 18 to 23 s.
- **The window comes first.** A project whose commands must be run (`.cdf`, a full file that does not serve, the working project without its copy) is built beside the window: the status line says `building cover.cdf: command 31 of 73, helix, 6 s`, finished parts appear, the view can be turned, moved and zoomed. Esc stops it and brings back what was open. Everything else waits until it is over.
- `CADASTER_TIMES=1` with `--run "open file ..."` writes the seconds of every command and what they went into.

### Changed
- **A full file (`.cdg`) opens without computing whatever version wrote it**, as long as its inner form is known: all files since 0.0.76, also those with gears. The form has a number of its own now, and fields can be added to it without making old files unreadable. The note names the version whose bodies these are; to compute them anew save the project as `.cdf` and open that. Files of 0.0.72 to 0.0.75 are built from their formula as before.
- Booleans, pulls, fillets and chamfers that were done are remembered: a part that is cut by seven tools in seven lines is no longer cut 28 times. The housing is computed in 12 s instead of 18 to 22 s, and an undo does no boolean again.

### Fixed
- After a file was opened in the window, sheet parts did not show their unfolding animation any more.

### Not yet
- A file that is added to an open project, `--open` and the command line compute without a progress line.
- After a `.cdg` was opened, the first change of a part computes all steps of that part once.

## 0.0.86 (2026-12-24)

### Added
- STL files with well shaped triangles for EVERY body, not only for vases: cylinders and cones as rings and rows, balls, rings (rounds), threads, twisted and free-form walls each as a net along their own directions with nearly square cells, flat faces filled evenly. The edge between two faces is one row of points for both. Fine only where something is small, with a slow change around it. Settings `stl.mesh` regular|faces (regular), `stl.grade` (2: how many times longer a side may be than the one beside it); `stl.edge_mm` counts for every body now. The answer of `stl file` says what was written.
- Standard bolts and nuts with their real thread get the same care: no fans on the end faces, no needles on head and shank.
- See the triangles in the program: `set view.mesh_lines off|stl|screen`, button Mesh in View > Show. stl: the net an STL file gets with the settings of now; screen: the net of the picture, which changes with the size on the screen. The status line gives triangles, the worst shape and the most triangles at one corner of the active part.
- Kernel: `Body::mesh_regular`, `mesh_regular_but`, `middles_off`, `RegularAsk`, `RegularMade`, `mesh_evened`, `mesh_tidied`.

### Changed
- Rounds (fillets) have as many sides across as the chord asks for and no more: the 1 mm round of the test part has 6400 triangles instead of 23300, the 0.5 mm one 1900 instead of 12500.
- A vase whose cut reaches the rim gets regular nets on its faces (before: long slivers). The walls of cuts in a vase are nets too.
- STL files of simple bodies get larger (a plain block: some hundred triangles instead of 12). As before: `set stl.mesh faces`.

### Not yet
- The picture keeps its own quicker triangles: the regular net takes up to some seconds per part.
## 0.0.85 (2026-12-24)

### Added
- **An instance can be made a part of its own.** Right click it (in the tree or in the view): "Make own". Or the panel Copy (tab Structure), its tab "Make own", with the row, its sketches yes or no, and the name it will get, shown before OK. It keeps the model with the whole history, its place, material, strength, coating and article, and has no tie to the others any more: `Plate.1.1` becomes `Plate.2` and is counted apart in the parts list. Command `own [row <rows>] [sketches] [name <text>]`; an assembly: every instance in it. One undo takes it back. In the ribbon set `direct` the button Unshare does the same for the selected rows.
- **A pull goes through what is selected, each where it lies.** An instance and its part are one model. With an instance selected the sketch is taken in ITS position: the hole lies under the sketch at that instance, and at the same place of the part everywhere else. Several selected: one step for each, in one undo. Parts of different models: each gets the step where it lies. Holds for Extrude, Revolve add/cut and Cone cut. The log says it: `extrude height 10 cut row "Plate.1" "Plate.1.1"`.
- Before OK the outline of what will be cut or added is drawn on every instance that will change. Rows selected while the panel is open are followed.
- Extrude with a sketch that lies on no part: the buttons Add and Cut work when a part or instance is selected or active. The sketch must lie in the plane of a flat face of it.

### Changed
- Selecting in the tree: a click selects that row alone, Ctrl + click adds a row or takes it out, Shift + click selects all rows from the one clicked last to this one, Ctrl + Shift + click adds that range. (Before, Shift added one row, Ctrl did nothing, and with two or more selected every click added.)
- An instance can be the ACTIVE row itself (before: its part became active). What is done is done to the model and shows on all instances; a sketch on its face lies where it stands. The log says `activate row "Plate.1.1" as_instance`; the line without that word, in older files, means what it meant.
- With nothing selected and another instance of the same model active, a pull goes through the active one.
- Fillet, chamfer and `delete face` work on the selected part when it is not the active one (it becomes active); with parts of two models selected they are refused. Edges can be clicked on any instance.
- A pull that makes a new part while a part is selected says that the selected one is not changed.
- An empty field Row of a panel shows the selected rows by name.

### Fixed
- `extrude ... cut` with a sketch on no face was refused with a reason that did not fit ("this sketch lies on no face") although a part was active.

### Not yet
- A step made through another place than the one its sketch was drawn on keeps numbers, not the tie to the face: it does not follow when the face moves later. The Hole panel works at the instance that is clicked, one hole at a time. Sheet flanges, thread tags and cut / fuse with another part do not follow a selection of several instances.
## 0.0.84

### Added
- **A log of every start: `work\start.log`.** One line per step with the seconds since the program began and the seconds of the step: settings, the one-window check, the project (every command that took more than 0.2 s, by its number and first word), icons, window, video adapter and shaders, the first frame. Written line by line, so a start that hangs shows where; after 5 s in one step a line `still ...` is added. The last 10 starts are kept. No paths and no names of persons: file names and the video card only.
- After a slow start the status line says once how long it took and what was slowest (setting `app.start_slow_s`, 3 seconds; 0 = never). `about` says it for the running window.

### Changed
- A project file opened by a double click or dropped on the program file no longer replays the last project first: the last one goes to `project-old.cadaster` as it is, and the start is shorter by the whole time of that replay.
- A start with a file is handed to an open window before icons and tables are read.

### Fixed
- A start with a file waited 1.5 s for every window that had been ended by force (Task Manager, shutdown) on a system that does not refuse the connection at once; now 0.3 s.

## 0.0.83 (2026-12-24)

### Added
- **Any face can be deleted, on any body, also one read from a STEP file.** Click a face, press Delete: it goes, and the faces round it grow, each on its own surface, until they close the gap. A hole, a pocket, a notch, a rib, a pin, a groove, a step of a shaft, a fillet or a chain of them, a chamfer, a cut thread. It is a new step of the part (`delete 1 face (the hole of diameter 6)`): nothing before it is touched, Undo takes it back.
- Only what is selected goes. The wall of a counterbored hole: the narrow hole disappears, the counterbore stays as a pocket with a flat floor; of a countersunk hole: the cone stays and closes in its tip. The FLOOR of a counterbore or pocket: its walls go on through the material, and a narrower hole in that floor goes with it.
- What cannot be closed is refused with the reason, and with the place where something is in the way; the part stays as it was.
- Selecting: Ctrl or Shift and a click adds a face or takes it out. Ctrl and a drag with the left button draws a frame round faces of the active part, front and back: from left to right the faces wholly inside, from right to left also those it touches. Settings `mouse.frame` ctrl|shift|left|off, `mouse.frame_rule` direction|inside. The menu of a face has "Delete face(s)".
- Command `delete face <id> [<id> ...]`, `delete face near <x> <y> <z>`, `delete face edge <id>` (the fillet or chamfer which that edge borders). Example `delete-faces`.
- Kernel: `delete_faces`, `face_of_edge`, `Deleted`, `DeletedGroup`.

### Changed
- Delete on a clicked face deletes that face. Before, it deleted the whole part. Delete on a part that was clicked in the tree does what it did.
- A click on another face of a selected part selects that face; the part stays selected. A second click on the same face takes the part out of the selection.

### Fixed
- A click on a fillet of a part that was selected already, then Delete, did nothing: the click took the part out of the selection.

### Not yet
- Free-form faces do not grow (a free-form body can still lose a hole that lies wholly inside a face). An edge cannot be selected with a click: use `delete face edge`.
## 0.0.82 (2026-12-24)

### Added
- The mouse over a face says in one line what made it (fillet, chamfer, hole, thread, pull with its lean, bend, vase, gear; the numbers the step holds) and what it is: flat, cylinder, cone, ball, torus (main and minor radius), screw face, free-form. Edges: line, circle, arc with radius and angle. Setting `view.hover_info` off|short|full (short).
- `measure face <face>` and `measure edge <id>`: the same words from a command; `about`.
- Saved files (`.cdf`, `.cdg`, the working project) start with comment lines: version, fork, days since the first start, date of saving. A file of another fork or a newer version opens and says who wrote it.
- The title strip shows the fork beside the version.
- Kernel: `Body::area_of_face`.

## 0.0.81 (2026-12-24)

### Added
- A file opened while the project holds something is ADDED: its parts and sketches come in as rows of their own, names that are taken get the next number with everything that refers to them, one undo takes the whole file away. A `.cdg` is added without building its bodies. Setting `files.open_into` add|replace|ask (add). An empty project is replaced as before.
- One window: a double click on a file (or a file dropped on the program) hands it to the window that is open. Files opened together come into one window too. Setting `app.one_window` on|off (on). A start without a file is a new window, as before.
- The triangles on the screen follow the size of EVERY part on the screen: finer when it is near, coarser when it is small, chosen when the mouse rests, made beside the window. Nothing is made for a part that is hidden or outside the window. Settings `view.mesh_adaptive` on|off, `view.mesh_pixels` (0.5), `view.mesh_most` (200000 triangles per part), `view.mesh_unseen` wait|make. STL, STEP, volumes and picking do not change.
- Kernel: `vase_skin`, `VaseSkin`, `surface_normals`, `bends_both_ways`.

### Changed
- **BREAKING:** `open file ...` (typed, in a script, from a language model) adds to a project that is not empty. As before: `set files.open_into replace`.

### Fixed
- Streaks on twisted walls: vases are drawn with a net made from their numbers and with the true direction of the wall; other free-form walls, screw walls, balls and rings take the direction from their surface.
- The two close lines at a small rounded ridge (they are the two edges of the rounding) are drawn as one line until there is room for both.
- An undo moved the flat pattern of a sheet part to another place.
- Bodies outside the window are not drawn, and the mouse asks only bodies it can be over: large projects are quicker.

## 0.0.80 (2026-12-24)

### Added
- Bodies that touch can be combined. `fuse`, `cut` and `common` take faces that lie on each other or in each other (flat, cylinder, cone, ball, ring), a tool whose wall lies in a wall of the part, edges and corners that lie in a face. A hook swept in five pieces becomes one body; a slot whose side is the side of the part leaves no sliver, so the "0.0001 mm further out" is not needed any more. Extrude on or into a body uses it too.
- After a fuse, faces of the two bodies that go on in one surface are ONE face, in every way the kernel combines bodies; the edges beside them are one edge.
- Two clear refusals: bodies that touch only along a line or at a point (a cylinder lying on a plate) are not joined, and a cut that would leave a wall of no thickness is not made; faces that are nearly but not quite flush (between 0.000001 and 0.00001 mm apart) are named with the distance.

### Changed
- Two bodies that share a face only in part (a hexagon turned on a hexagon with twisted walls) are fused now; before, this was refused.

### Not yet
- Two crossed cylinders of the same radius are still refused by all ways, and so are free-form walls that lie in each other without being the same surface.

## 0.0.79

### Added
- Sides that lean each by their own angle in ONE pull: `extrude height 12 reach_line 0 20 lean_line 3 -18.1`. `lean_line`: pairs of a line and its degrees (+ inwards, - outwards); `reach_line`: pairs of a line and how many mm it has gone inwards at the full height, for shapes that degrees cannot hit; `lean_circle`, `reach_circle`: the same for circles. For a new body, `add` and `cut`, whole outlines, runs and regions; lines and arcs. Where sides meet before the height the body ends in a ridge or a point (a roof, a pyramid), and the answer says at which height.
- Panel Extrude: the block "Lean of single sides". A click on a wall of the preview, or on a line of a single outline, opens the lean and the reach of that side; with several outlines the button says that clicks on lines mean sides. Sides with a lean of their own are drawn thick with their number.
- Example `dovetail-both-faces`: a joint that shows the same dovetail in front and behind, made of a block and four such pulls, and the matching part with a gap of 0.2 mm.
- Kernel: `leaning`, `Lean`, `Leaned`, `LeanRefusal`, `LeanFault`.

### Changed
- `.cdg` files of 0.0.77 and before are built from their formula once.

## 0.0.78

### Added
- Typed sizes and positions while drawing: length and angle of a line, width and height of a rectangle, diameter of a circle, size of a polygon, X and Y of every point. Settings `sketch.circle_typed` (`diameter`, `radius`), `sketch.typed_angle` (`axis`, `last`).
- Ways of the drawing tools as tabs: arcs in the Line tool (going on from the last line, or through three points), a rectangle from its centre, a circle through two or three points.
- Model > Hole and the line Hole in the menu of a face: diameter, depth or right through, countersink, counterbore, rounded or chamfered mouth, distances from two edges; or the hole a part cuts into others.
- `negative hole ... through`, and `countersink_diameter`, `countersink_angle`, `counterbore_diameter`, `counterbore_depth` in it.
- `revolve cut` and `revolve add`: a turned outline changes the active part. The Revolve panel has the list of outlines and regions, New / Add / Cut, and typed pitch and turns.
- The button Through in the Extrude panel; an outline of its list can be taken as a hole.
- Seventeen tools as panels with tabs and fields: Measure, Properties, Replace, Place, Copy, Combine, Sketch on ..., Helper lines, Edges by place, Open STEP, Lists, Thread tag, Sheet by numbers, Profiles, Vase: more, Gear: more, Program. A click in the view or the tree fills a field.
- The ribbon tab Print: up axis, lean colours on and off, largest lean, STL of one part, STL of everything, As placed.
- Buttons and row menu lines for Array, Negative, End negative, Fix, Join, Mark, Copy, Replace.
- Array: tabs Line, Grid, Around, Helix, Along an edge; the whole way or the step; an array of an array.
- `stl file ... pose own|project` and the setting `stl.pose`.
- A command line at the bottom of the window (F4), with history.

### Changed
- A cut as deep as the material or deeper goes right through; before it was refused.
- A sketch on a side face of a part can be pulled, add and cut.
- A new ribbon tab and more buttons in the set `default`; the tab Sketch has small ones, so that it fits a window of 1200.

### Fixed
- A click on a ribbon button hid the button's own answer and dropped a picked face.
- Helix: the first press on Pitch + was refused.
- A number typed while a circle waits for its rim extruded the sketch.
- After Revolve in the window the body of the preview stayed in the sketch, drawn on top of the part.
- A button with `stl file ...` or `stlall file ...` as its command works.
## 0.0.77

### Added
- The STL of a vase is a regular net: rings at heights and columns around, made from the numbers of the vase, every corner on the true wall, ridges of a star or polygon stay sharp. The triangles are nearly equal sided (36 test vases: longest side to height at most 2.8, before up to 178), no slivers and no fans; foot and top are filled evenly too. The answer names the net: `a regular net, 205 rings of 180 points, spacing at most 1.673 mm`.
- A vase with holes, dimples or other cuts keeps the net: it is opened round each cut and joined to its border point by point. Where that cannot be (a cut that reaches the foot or the rim, cuts in a ring all around) the triangles of the faces are written as before, and the answer says so and why.
- Settings `stl.vase_mesh` (`regular`, `faces` = as before), `stl.edge_mm` (the spacing of the net at its widest; 0 = a hundredth of the size of the vase), `stl.flat_faces` (`even`, `plain` = as before).
- `tools/stl_shape.py`: measures the triangles of STL files and draws them.

### Changed
- Flat faces of all bodies are written to STL with well shaped triangles and some points inside instead of fans and slivers. The body is the same; the files get larger. The picture on the screen and STEP do not change.
## 0.0.76 - 2026-12-23

### Added
- Body, part and instance are kept apart, for own parts too. A part is a body with its material, density, strength, coating, article number and colour. Bolts, nuts, washers, studs, pins and bearings with the same numbers share one body: a second M8x30 is not built again.
- `strength`, `material`, `coating` on the commands of the libraries: `fasteners.bolt size M8 length 30 strength 8.8 coating zinc`. One file per norm lists the executions it offers (`addons/fasteners/iso-4017.lua` ...); rows are switched off in the settings window. Settings `fasteners.execution`, `pins.execution`, `bearings.execution` for commands that name none. A library that is data names its file with `norm` and `offers`.
- `parts`: the parts list with count, mass, article number and a key that is the same in every project.
- `part set row <rows> material|density|strength|coating|article|color <value>`, `part set part <n> ...`: on some instances only they get a part of their own on the same model.
- `replace row <rows> with <part <n> or a library command>`, `replace part <n> [except <rows>] with ...`: the rows stay where they are; another size makes the holes anew.
- Folders in the tree: the instances of one part (setting `tree.group`: `part`, `body`, `off`) lie together and fold; an array is one row in them; the body lies inside its part. Settings `tree.fold_from`, `tree.bodies`.
- `list` shows part, strength, coating, article number and mass of a row.
- Settings `parts.on_one`, `parts.count`, `parts.shades`.
- Example `cover-three-materials`: one welded cover in aluminium, steel and stainless.

### Changed
- **BREAKING:** `material` and `color` given to some instances of a part give them a part of their own; before, every instance changed (setting `parts.on_one` = `all` keeps that). Lines in older projects mean what they meant.
- A standard part may get another material: it is another part on the same model.
- Two parts on one model that would look alike are drawn, and written into STEP, in shades of their colour.
- STEP of an assembly holds one product per part: equal bolts are one product used several times.
- `.cdg` files of 0.0.73 are built from their formula once.

## 0.0.75 - 2026-12-23

### Added
- Setting `export.tools` (`off`, `on`): with `off`, the default, `stepall`, `stlall` and the export of an assembly leave out bodies that only take material away: negative bodies, and the tools of `cut` that carry no sign of a part (no material, from no library or STEP file, not cut, joined or drilled by another body). The answer names them. `step file a.step row "Hole D5.1"` writes one on purpose.
- Setting `sketch.over_edge` (`cut`, `refuse`): what happens with an outline that touches the edge of its face or reaches over it.
- `cadaster --open cover.cdf --run "stepall file cover.step"`: both together, in either order; the commands run on the opened file, without a window.

### Changed
- **BREAKING:** a pull on a face (`extrude ... cut` or `add`, by default, `outline`, `regions`, `run`) that changes nothing, or one of whose outlines changes nothing, is refused and the model stays as it was. Before it answered success. Lines like that in older projects still open.
- An outline at the edge of a face has one behaviour, named or not: a cut takes what lies in the material, an add adds the whole outline. Before it was refused with two different texts, except with `outline 1`. The same on parts from STEP files and on gears.
- **BREAKING:** `sketch origin ...` with axes that are not square to each other or to the normal, or left-handed, is refused with the numbers. A project that holds such a plane opens with that line refused.
- `shot a b.ppm` without quotes is refused; an unknown word after `--open` or `--run` too.
- A project with Z up starts in a corner view with Z up; `up axis` turns the corner view along.

### Fixed
- `sketch origin 0 0 0 normal 0 -1 0` made a skewed body on the screen and another one in the STEP file. Axes that are left out are worked out square to the normal.
- `view corner` ignored the up axis of the project.
- `shot "a b.ppm"` wrote a file `a`; quoted paths work in every command that takes a file, also with a `;` in them.
- An edge under the mouse stayed drawn when its part was hidden.
## 0.0.74 - 2026-12-23

### Added
- Setting `move.cut` (`release` or `live`). With `release`, the default, dragging an arrow or a ball of the Move tool with something that cuts (a negative body, or a part that takes one along) moves the picture at once and makes the cuts once, when the button is let go. `live` makes them again at every step of the drag, as before.

### Changed
- Holes, arrays of holes and other cuts in bodies with free-form walls (vases) are made two to five times faster: what was worked out about a wall that a cut does not change is kept and used again. The bodies are the same, to the last bit of the STEP file.
- The program keeps up to about 100 MB of what it worked out about such walls.

### Docs
- `docs/research-speed.md`, section 7: where the seconds went in a hole with an array on a ribbed vase, what was done, what is left.

## 0.0.73 - 2026-12-23

### Added
- Gears, a new add-on: `gears.make teeth 24 module 2 width 10 bore 8`; straight, helical (`helix 20`) and herringbone teeth, rings with teeth inside (`inner`), involute or cycloid teeth.
- The tooth form stays a number of the part: `gears.change row "Gear.1" teeth 30`, `... profile cycloid`, `... teeth off` (the plain blank), `... teeth on`, or right click > Change gear. A bore, hubs, pockets and holes made later stay.
- `gears.pair teeth 20 35 module 2` makes two gears at the right distance, tooth in gap, after turning them through one tooth pitch: teeth that would foul are refused. The answer names the smallest gap.
- `backlash`, `shift`, and a chamfer on the ends of the teeth by a cone (`endchamfer 0.5 endangle 45`, 0 = none).
- The setting `gears.misfit` (refuse, resize, cut) for a bore or later holes and teeth in each other's way; the panel asks and keeps the answer.
- The panel Gear (tab Structure) with a preview; a settings page Gears.
- Three examples: `gear-pair`, `gear-herringbone`, `gear-ring`.

## 0.0.72 - 2026-12-23

### Added
- Two kinds of project files. `.cdf` is the formula: the commands that make the project, readable text, what `.cadaster` was. `.cdg` is the full file: the formula, the finished bodies and a small picture in one file; it opens without building anything. The formula in it counts: when the bodies do not fit it, the program builds from the formula and says why.
- `save file Cover.cdg` and `open file Cover.cdg`; Save as offers both kinds. Settings: `files.default_kind` (`cdf` or `cdg`, for a name without an ending) and `files.preview_size` (the picture in pixels, 0 = none).
- A double click on a `.cdf` or `.cdg` file can open the program: Settings > Program, first line, or `files associate on`. For the current Windows user only, never without this click or command; `files associate off` takes it away again.
- The program's own list of projects (`files.dialog` = `typed`) shows the picture of a `.cdg` file under the mouse.

### Changed
- Save as writes `.cdf` instead of `.cadaster`. Old `.cadaster` and `.txt` files go on opening. The working project keeps its name `project.cadaster`.
- The examples are `.cdf` files; `--open examples\<name>.txt` in an old `.bat` file still finds them.
- A project file saved by the Windows editor with a byte mark at its start opens.

### Docs
- `docs/spec-file-formats.md`: the layout of `.cdg`.

## 0.0.71 - 2026-12-23

### Added
- Cuts through any wall: `cut`, `fuse`, `common`, `negative`, arrays of negative bodies and the holes of bolts and pins ask the general boolean of the kernel when the older one refuses. A hole through the wall of a vase (`negative hole diameter 5 depth 12 at 48 0 50 normal 1 0 0 of Vase`), its array round the vase, a hole through a twisted body, cylinders that cross.
- `fuse` joins two bodies that stand on each other with one whole flat face of the same outline: the two halves of an arrow gear.
- Moved twisted bodies can be the tool of `cut`, `fuse` and `common`.
- A part that is moved or turned takes its negative bodies along (setting `negative.follow`, on). The line in the project then ends in `with_negatives`; older projects open as they were.
- STEP and STL of a part with a cut or a hole that could not be made: the answer and the status line name the part. Setting `export.failed_cut`: `warn` (default, the file is written) or `refuse`; then the word `anyway` at the end of the line writes the file nevertheless (MCP: `anyway`).
- Example `vase-with-holes`.

### Changed
- **BREAKING:** a `cut` that reaches nothing and a `fuse` with a body that lies wholly inside are refused; before they said "is cut" and changed nothing. Lines like that in older projects still open.
- **BREAKING:** a body that is the tool of a `cut` is not drilled by bolts and pins any more (a negative body never was); `list` says so.
- A refusal of a cut names what stopped it. Several problems of one part are all listed, not only the last one.

### Fixed
- A pin across a split left a peg on one half instead of a hole. The part gets the hole itself, the tool of the cut has none.
- The hole of a negative body was gone when its part was moved.
- `common` gave the whole volume of a part when the other body could not be moved into place.
- A part whose tool was deleted, was moved away so that it does not touch it any more, or is itself not cut as it should be, says NOT cut in `list`.

## 0.0.70 - 2026-12-23

### Added
- Outlines are picked whole, as they were drawn, whatever crosses them: `extrude height 10 outline 1`, several joined (`outline 1 outline 2`), and `make height 10 outline 1 outline 2` makes a part of each. `hole 3` takes an outline away; outlines inside a picked one are holes, or not (`inner holes|ignore`, setting `sketch.inner_outlines`).
- Runs: a closed way along lines that share end points, also through several drawn outlines (`run 0 5 6`). A place where two lines only cross is no corner. With the mouse: click a line, at a corner with several ways click the one it goes on with; Backspace, Esc, Enter.
- The rest of a face: for a sketch on a face the border of the face bounds a region too, `extrude height 3 cut regions rest` cuts away everything except the outlines drawn.
- With `angle` such a cut leaves a cone around a circle: `extrude height 3 angle 60 cut regions rest` gives the same body as `conecut angle 30`, on a shaft and on a hexagon head.
- The panels Extrude and Sheet list outlines, runs and cells with their areas and a tick each.
- Regions with a hole, and regions at the edge of a face, can be added and cut on a face (refused before).
- An example: `two-plates-from-one-sketch`.

### Changed
- `regions` lists the outlines as drawn first, then the cells.
- The refusal of several outlines that cross says how to take one of them.
- A project (.cadaster) or an example (.txt) dropped on the window, or on cadaster.exe itself, opens and is built; before, only STEP files were taken on the window and a file dropped on the program was ignored.

## 0.0.69 - 2026-12-23

### Added
- Vases, a new add-on: a section is pulled up while it turns and changes its size (`vase.make section lobes 6 height 180 radius_at 0 34 60 46 130 26 180 36 twist 120`). Sections: lobes, star, polygon, circle, or any closed outline you draw (`section sketch`).
- `radius_at` and `twist_at`: the largest radius and the angle at the heights you name, joined by a smooth curve or by straight pieces (`between`); `radius_from` reads the profile from a drawn chain of lines.
- `wall 1.2 floor 2` makes the vase hollow and open above; without it it is solid, which the vase mode of slicers wants.
- A vase is an ordinary part that keeps its numbers: `vase.change row "Vase.1" height 200`, or right click > Change vase. Place, name, colour and later steps stay. `vase.list` shows the numbers.
- The panel Vase (tab Structure): section, height, a table of heights with radius and twist, wall, floor. The vase is shown before it is made, with its volume and its largest lean.
- For printing: `measure lean` says how far the walls of any part lean from the vertical and where; `view.lean on` colours the active part by it (warm at the limit, red beyond). `vase.make` warns above the setting `vase.lean_limit_deg` (45).
- Four examples: `vase-six-lobes`, `vase-star-turn-back`, `vase-ribs` and `vase-ornament` (beads along the ridges, holes in the floor, pins on the rim).

## 0.0.68 - 2026-12-23

### Added
- Arrays: a part, an assembly or another array repeated in a line, in a grid, around an axis, on a helix (`array row Pin around axis z count 8`). An array is one row of the tree; its members are instances and follow the first one. Count and steps are changed later by one number (`array row Array.1 count 12`), single members are switched off (`skip 3 5`), `apart` makes ordinary parts of them.
- Members along an edge of a part (`array row Peg along edge 12 of Vase count 20`), also round a rim and up the spiral edge of a twisted pull; each stands square to the wall.
- Negative bodies: any part, array or assembly takes material away from a part and stays a row that can be moved, changed and hidden (`negative row Pin of Plate`, `... off`). Every member of an array cuts; bolts take their holes along.
- `negative hole diameter 6 depth 12 mouth fillet 2 at 35 0 10`: a hole with a rounded or chamfered mouth as one body, made from numbers; its array gives n such holes.
- The panel Array (Structure and Modeling, the corner menu of Copy; the menu of a row: Change array, Take apart): kind, numbers, ticks for single members, and the places as thin outlines while you type.
- The setting `model.delete_repeated`: deleting what an array repeats is refused (default), or the array is taken apart.
- Two examples: `flange-with-bolt-circle` and `ornament-plate`.

## 0.0.67 - 2026-12-23

### Added
- The edge faces of sheet metal (the cuts across the thickness) have their own colors in the view: a square one is lighter than the part, one that is not square is red, the redder the more it leans. In the folded part, the flat picture, a section and in pictures of the window. STEP and STL files stay as they were.
- Settings: `sheet.edge_colors` on or off, `sheet.edge_lighten` (0.25), `colors.sheet_slanted`, `sheet.slanted_start` (0.45: so much red just above the tolerance), `sheet.slanted_full_deg` (45: full red from there on).
- `sheet.square_tolerance_deg` (0.000000001, written 1e-9): so near to 90 degrees counts as square; 0 = only exactly 90.
- The top line of the view says how many edge faces of the active sheet part are not square.

### Changed
- `measure edgefaces` uses this tolerance and says so. Square cuts on bent parts that are off by the rounding of the computer (89.99999999999994) are no longer listed as slanted; their digits are still shown.

## 0.0.66 - 2026-12-23

### Changed
- A command that only measures and changes nothing starts with `measure`. `angle ...` is `measure angle ...`, `angle edgefaces` is `measure edgefaces`, `angle off` is `measure off`. The bare word `angle` is free; typed, it answers with the new line.
- `measure distance edge 8 face 3`: the distance of the tool Measure as text (from the middle of an edge, or the center of a circle, square to a flat face). The clicks of the tool send this command. One measurement is drawn at a time.
- `chamfer` means chamfers on edges only. The round chamfer, the cone through the circle of a sketch (bolt heads, nuts), is `conecut [angle 30]`; its panel, the lines in the menus and the history say Cone cut. `chamfer angle 30` answers with the new line. Project files with the old line open without that step and list it (`refused`).
- Rows in stored ribbon files that run the old words or the old button are carried over when they are read.
- MCP: `cad_measure` takes the words after `measure` in `of` (`angle edge 8`, `distance edge 8 face 3`, `edgefaces`); the tool `cad_angle` is gone.

## 0.0.65 - 2026-12-23

### Added
- Chamfers on edges: `chamfer size 2 edge 7` (the same distance along both faces), `chamfer size 3 size2 1 between 1 top 1 side 0` (two distances, the face named first gets `size`), `chamfer size 3 angle 30 ...` (a distance and an angle); `flip on` changes the faces over. The answer says which face got what.
- A chamfer is a step of the part like a fillet: `chamfer change step <n> ...`, `chamfer remove step <n>` (exactly the body of before), also on parts read from STEP. A smooth run of straight and curved edges is taken along as a whole.
- The panel Chamfer (Model > Chamfer, key D): equal, two legs, or leg and angle, the button Flip, the switch Chain, the same list of edges as in the panel Fillet. "Change step n (chamfer ...)" in the menu of a part opens it again.
- A size that is too large is refused with one that fits. Every reason has its own words.
- Example `examples/chamfered-plate.txt`; chamfers on the shaft, the bore and the cover of `examples/bearing-block.txt`.
- MCP: the help topic `chamfer`.

### Changed
- The button Chamfer is for edges now. The round chamfer (the cone through a circle, for bolt heads) is in its corner menu and, as before, in the menu of a flat face; its command `chamfer angle 30` and old projects work as before.

## 0.0.64 - 2026-12-23

### Added
- The tool Angle (key I, beside Measure) measures angles: click an edge (the angle between its two faces), or two things (faces, edges, lines of the open sketch, also of two parts), or three corners with the vertex second. The view shows the legs, an arc and the number.
- The command `angle` gives the same as text: `angle edge 8`, `angle face 1 top face 1 side 0`, `angle edge 8 edge 5`, `angle line 0 line 1`, `angle point ...`; a cone alone (half and full angle) and the axes of two round faces. It is a question: not logged, not undone.
- `angle edgefaces` lists the faces across the thickness of a sheet with their angle to the main surface and marks those that are not exactly 90 degrees (no tolerance, all digits).
- Settings `measure.angle_digits` (3) and `measure.angle_unit` (deg, deg_min_sec, rad), `keys.measure_angle` (I).
- MCP: the tool `cad_angle` and the help topic `measure`.

## 0.0.63 - 2026-12-23

### Added
- The active part is outlined in green in the view, with green edges and a green layer of 5 % over its faces, also when nothing is selected. Not while a sketch is open for drawing, and not when `view.lines` gives all lines one color (the Print preset). Settings `colors.active`, `view.active_opacity` (0.05) and `view.active_outline` (`on`, `off`).
- `view.active_and_selected`: how a part looks that is active and selected. `both` (the start): orange with a green rim round the outline; `selected`: orange only; `active`: green only.

### Changed
- What is selected is orange instead of green (`colors.selected`: `#ff6a00`, in the light theme `#f04a00`), and the layer over its faces is 5 % instead of 10 % (`view.selected_opacity`). Selected sketch lines and the ticked edges of the Fillet panel are orange too.
- A settings file of an earlier version that holds the old starting values of these two settings gets the new ones, once. Values of your own stay.

## 0.0.62 - 2026-12-23

### Added
- Fillets on any edge between two faces that meet in a corner: lines, arcs, circles, ellipses and free forms, between flat faces, cylinders, cones, balls, tori and free-form faces. The ends of an edge may run into round faces, another fillet too.
- An edge that runs on smoothly into others takes them all along (the rim of a slot, the outline of a plate with round corners); the answer names them. `chain off` rounds only the edges that are named. The word is written into the project line.
- `fillet ... tolerance <mm>` and the setting `model.fillet_tolerance`: how far a free-form round face may lie from the true one (0.000001 mm).
- The list `edges` and the Fillet panel show all edges with their kind. Smooth edges are marked in the list and left out of the panel. Edges that go together are ticked together.
- Example `examples/bearing-block.txt`: a bearing block on a channel, with a ball bearing, bolts, washers, nuts, a shaft, a cover and ten fillet steps.
- `tools/fillet_examples.py` tries a fillet on every edge of every example.

### Changed
- A refused fillet names the edge it failed at, and every reason has its own words.
- `between <face> <face>` finds the walls over arcs of a sketch one by one (two arcs of one circle were taken for one wall) and the wall of a circle pulled with a draft.

### Fixed
- A fillet whose edge had moved to another number could not be found again when two circles in one plane had the same centre (the rim of a ring and of its hole).

## 0.0.61 - 2026-12-23

### Fixed
- An `undo` that cannot be done changes nothing. Before, the list of commands was empty after it, and the next command saved that over the project.
- A refused command with several rows (`hide`, `show`, `copy`, `instance`, `mirror`, `lay`, `color`, `material` ... with one wrong row) changes nothing. Before, the rows in front of the wrong one were changed already. `delete` with a row that does not exist is refused too.
- Started with `--mcp`, a project file that cannot be opened is not written over any more, and the first answer says what happened. A project that a window saved since then is read again before the first change.
- Opening a file that is no project leaves the open project as it was. A file that cannot be read as text is not written over at the start either.
- Projects, saved parts, settings, ribbon sets, tables, presets, icons and STEP copies are written to a new file first, which then takes the name: a crash or a full disk leaves the old file whole. The message says when a file was not written.
- A settings file that is not understood is kept as `<name>.unreadable-1` before it is written again; one that cannot be read is left alone. The same for the presets.
- `set <key>` without a value says the value of the setting (before: "there is no part: set needs a part").
- `undo 3` is refused (before, it took a line out of the active part). `sketch origin ... normal 0 0 0` is refused.
- An opened project keeps its own up axis when the setting `model.up_axis` is `y`.
- Two tool panels could stand over each other (standard parts under extrude, fillet or From block; flange under fillet) and share clicks and keys.
- A double click on a tool panel no longer starts a sketch on the face behind the panel.
- `undo` while an extrude, sheet, flange or From block panel is open cancels the panel first; before, it stayed open for a body that was gone.
- A number typed in the extrude panel is gone after Esc. Before, the next Enter made a body of that height.

### Changed
- A refused line does not end the opening of a project. It stays in the file, marked `# refused: ...`, with the lines that were built on it; everything else is opened. The new command `refused` lists these lines.
- A file that cannot be opened is kept as `project.cadaster.unreadable-1` (the next free number) and no longer as `project-broken.cadaster`, which each new failure wrote over.
- A project file of a newer format than the program knows is refused.
- All tool panels (extrude, revolve, chamfer, sheet, Move, Fillet, standard parts, Profiles, flanges, From block) go through one place, `panels.rs`; `docs/MAP-panels.md` says how to add one.
- The button or key of another panel closes the open one, as its Cancel does, and opens its own. Beside an open extrude, revolve, chamfer or sheet panel most of these buttons did nothing before. What Move has moved stays moved.

### Added
- Fillet panel, opened for a fillet that is there already (right click on the part: Step 2): the button Remove takes the fillet away.


## 0.0.60 - 2026-12-23

### Added
- Add-on `profiles`: standard steel profiles as bars of any length, 1302 sizes of 19 norms: I beams (IPE, HE A, B, M), channels (UPE, UPN), angles, T sections, square, rectangular and round tubes (hot and cold formed, stainless ISO 1127), flat, square and round bars. The sections are drawn with their roundings and slopes. Command `profiles.bar size "IPE 200" length 1500`.
- Button Profiles (Structure, New; in the set direct: Applications) with a panel: type, norm, size, material, origin, length.
- A bar is stock: it is sawn, drilled and cut like any part, and keeps what it was made from.
- Cut list of the project: size, norm, material, length, count, metres, mass (`profiles.cutlist`, or as a table: `table cutlist open`).
- Every type, norm, size and material can be switched off: `profiles.switch`. At first only the material of the norm is on.
- Own profiles and those of a maker: a folder `addons\profiles-<name>`; the sample to copy is `examples\profiles-sample`.
- `profiles.list` gives the norms and sizes as text, for scripts and MCP.

### Fixed
- The first line above the view ran under an open panel; it ends before it now.

## 0.0.59 - 2026-12-23

### Added
- Fillets on full circles between any two faces turned about the same axis: flat end, cylinder, cone, ball, torus (a countersink, a chamfered shaft end, a cone on a cylinder). The round face is a torus.
- The refusal of a fillet says when an edge is smooth already (its two faces run into each other: nothing to round) and when a read file puts a corner off its face.

### Fixed
- After a fillet, a cut whose tool face lay in the plane of a face beside the fillet, or exactly two radii under it, was refused as "only touch" although nothing touched there.

## 0.0.58 - 2026-12-23

### Added
- Fillets: `fillet radius <mm>` rounds edges of the active part: straight edges between flat faces, and full circles between a flat face and a cylinder. The edges are named by number (`edge 7`), by their two faces (`between 1 top 1 side 0`) or by a point (`near 20 0 20`).
- A fillet is a step of the part: `fillet change step <n>` gives it another radius or other edges, `fillet remove step <n>` takes it away. The steps after it are made again; when one of them does not fit any more, nothing is changed and the message names it.
- `edges` lists the edges of the active part: number, length, the two faces, outer or inner, ends.
- Button Fillet in the tab Model: a panel with the radius and the edges to tick; the ticked ones are shown in the view. A click on an edge in the view ticks it too.
- When a radius is too large, the message gives one that works.
- Example `examples/filleted-block.txt`.

### Changed
- When a cut by another part is refused at a fillet, the message says why and what to try.

## 0.0.57 - 2026-12-22

### Added
- The add-on `bearings`: deep groove ball bearings of the series 60, 62 and 63, bore 10 to 100 mm (63 sizes), by `bearings.ball designation 6204` or `bearings.ball d 20 series 62`, open, with shields (2Z) or seals (2RS). d, D, B and the corner radius are from the standard; the balls and grooves are a likeness, without a cage.
- A panel for it with series, size, suffix and detail; OK makes the bearing.
- Setting `bearings.detail`: `full` (rings and balls) or `simple` (one ring, for big assemblies).
- A library part can have several bodies: one row in the tree, one part with several solids in STEP. Such a part cannot take part in `cut`, `fuse` or `common` yet.

### Changed
- The panel of a library without lengths no longer shows the line Length.

## 0.0.56 - 2026-12-22

### Added
- The tool Move has a panel with OK, Cancel and Help: the ways along X, Y, Z and the turns around them show what the drags have done and take typed numbers; below them the pivot, the two steps and a switch for snapping.
- While a turn ball is dragged, a line shows the lever, and beside the mouse stand the angle and the step.
- The border between the tree and the view can be dragged: 80 pixels up to half of the window. A double click on it puts back the default. The width is kept in `layout.tree_width`.
- Settings `move.turn_step_px` (4), `move.shift_step_px` (8) and `view.mouse`.

### Changed
- A drag with the middle button turns the view, one with the right button moves it. `view.mouse right_turns` gives the way of before. A click on one spot stays what it was: middle accepts, right opens the menu. `view.mouse` takes the place of `mouse.rotate` and `mouse.pan`; values set there are not taken over.
- The step of a turn in Move depends on how far the mouse is from the pivot: 15, 5, 1, 0.5 or 0.1 degrees, finer farther out. `move.turn_step_px` takes the place of `model.turn_round_deg`.
- The step of a shift in Move depends on the zoom of the moment, also while dragging: 100 to 0.01 mm. Before, it was always 1 mm (`model.drag_round_mm`, which now is only for the pull arrow).
- A number typed in Move is what the field shows afterwards, counted from when the tool was opened; before, every number was one more step.
- Esc, Cancel or a right click in the view ends Move and takes back all its movements; before, Esc left them.

### Fixed
- A middle click did not end the tool Move; it only asked for a number.
- Esc while an arrow was held left the parts at a place that was not written down.
- A middle click that closed a list or a menu also accepted the panel under it. In a table list it now takes the selected row.
- A middle click now accepts the row editor of a table list and a value typed in the settings window. On the question whether to delete a row it does nothing; before, it could press the button.
- Enter and Esc close the panel of the standard parts, as its help says.
- A double click on a handle or the panel of Move started a sketch on the face behind it.

## 0.0.55 - 2026-12-22

### Added
- On Windows, Save as, Save part, Save STEP and Save STL open the ordinary "Save as" window, and Open, Open STEP and Insert the ordinary "Open" window. A name and a folder are suggested; any folder will do. The window asks before a file is replaced; Cancel changes nothing.
- Setting `files.dialog` (`system`, the default on Windows, or `typed`, the default elsewhere) and the command `set files.dialog system|typed`: `typed` is the way of before. Scripts, macros and MCP never open a window.

### Changed
- When the program itself asks for a name, the text is typed in a framed field with a cursor, and the line says what Enter and Esc do.
- Save STEP through the window of Windows writes only the file you name; the text file with the commands is written beside it only the way of before.

### Fixed
- A name typed for Save as, Save part or a flange preset did not arrive: in the window the letters and digits were lost, only scripts could type it.

## 0.0.54 - 2026-12-22

### Changed
- What is selected keeps its own color: a green outline (edges, and the silhouette of round bodies) and a green layer of 10 % over its faces. For parts, instances, all parts in a selected assembly, the clicked face (one layer more, a wider border), and sketch lines. Settings `colors.selected` and `view.selected_opacity`; `colors.selected` takes the place of `colors.edge_selected` and `colors.sketch_selected` (a color you had set for the edges is kept).
- Drawing into an open sketch that is hidden shows it again; the answer says so. Hiding does not close it.
- The tip of a ribbon button lies below the message lines and no longer covers them. It goes away with a click or a key and comes back when the mouse enters the button again.
- Standard parts are protected: a command that would change the body or the material is refused and names the way out, a copy. Placing, hiding, renaming, coloring, copying, exporting and cutting other parts with them work as before. Older projects open as they were.
- A copy of a standard part is an ordinary part: no mark, ordinary color and picture, not counted in the table of sizes, free to change. The project line ends in `own_part`. An instance stays a standard part.
- The STL file of a threaded part that was changed has the body as it is drawn, without the real thread.

### Fixed
- A section shows a closed cut face, with holes where the body is hollow (color `colors.section_face`). Before, one looked through the cut at the inside of the far half. A click on the cut face selects the part, not a face behind it.
- A body that only touches the plane of the section from the half that is taken away leaves nothing in the picture.
- A hidden open sketch left a yellow line on the bodies (the outline its plane cuts out of them) and the marks of its regions.
- The tip of Save part told of sketches in a part, also in a ribbon file of an older version; the tips of Save STEP and Save STL name the folder exports.
- Two libraries whose tables of sizes had the same file name shared one table.

### Added
- Standard parts have a color of their own: settings `colors.standard_part` (bolts, pins) and `colors.stock_part` (stock such as profiles), each with a value for the dark and the light theme. A color given to the part wins. STEP files get the same colors.
- New pictures in the tree for a standard part, a stock part and a sheet-metal part (`tree.part_standard`, `tree.part_stock`, `tree.part_sheet` in `icons\icons-set.txt`). An instance shows the picture of its part with the mark of an instance (`tree.instance_mark`).
- A library says what its parts are: `kind = "protected"` (when left out) or `kind = "stock"` in library.lua, and `color = "#rrggbb"` for a color of its own.

## 0.0.53 - 2026-12-22

### Added
- `copy row <part> sketches`: the sketches in the folder of the part are copied with it, as sketches of their own. Without the word they are not copied, as before; the answer says how many there are. The right click menu of a part with sketches has a line for it.
- An assembly can be copied: `copy row "Frame"` makes a new assembly with the same tree (`Frame.1` gives `Frame.2`) that lies on the first until it is moved. `parts instances` (the default): its parts are instances of the same parts. `parts copies`: its parts are own copies. `own "Leg" "Rail"`: these rows are own copies, all others instances. `sketches` copies the sketches too. In the right click menu and in the ribbon set direct (Structure > Copy): the first two ways; the list is a command only.
- Any sketch can be the plane of the section, not only the open one: right click the sketch (its row, or one of its lines in the view), "Section here" and "Flip section". Commands `section [row <sketch>] on|off|switch|flip`. The switch at the right edge of the row and F3 do the same; the switch does not open the sketch any more. A section is a matter of the view: not logged, not undone.
- Setting `section.side` (`towards_viewer`, `normal`, `against`): the half a new section takes away.
- Setting `sketch.through` (`off`, `on`): `on` draws sketches on top of the bodies.
- Setting `model.keep_tool` (`on`, `off`): `off` hides the other part after `cut`, `fuse`, `common` and `sheet.box`. The log line then ends in `hide_tool`, so a project does not depend on the setting.

### Changed
- `move` never moves anything in space: a part, an instance or an assembly with all that lies in it stays where it is when it goes into an assembly that was moved or turned, or out of one. Before, only sketches did that and the others jumped.
- `instance` of an assembly is still refused; the refusal names `copy row <assembly> parts instances` as the nearest thing.
- A sketch is hidden by the bodies in front of it: lines, points, sizes, grid. A line on a face is seen. Marks of the mouse and the thing being drawn stay on top.
- A sketch line that a body hides is not taken by a click, and in a section the half that is taken away is not taken either.

### Fixed
- A long sketch name ran into the section switch at the right edge of the tree.

## 0.0.52 - 2026-12-22

### Added
- Three buttons for the base sketches at the origin, XY, XZ, YZ, in both ribbons; commands `sketch xy|xz|yz [name <text>]` and `sketch origin ... [normal ...] [name <text>]`. `newsketch` is the short word for `sketch xy`.
- `move row <sketch> to <part>`: a sketch goes into a part as well as into an assembly. A folder "Sketches" appears there; its eye (`eye sketches on|off row <row>`) hides or shows all of them, each sketch keeps its own eye. The sketch stays where it is in space and from then on moves and turns with what holds it.
- The right click menu of a part has a line for every step of its history ("Step 1"): it opens the panel with the numbers of that step.
- `history <line>`: one line of the history of the active part. Insert (a saved part) uses it, so a part comes in without sketches.

### Changed
- Assembly, part and sketch are independent objects: each is moved, hidden and deleted by itself. A pull (`extrude`, `make`, `revolve`, `helix`, `chamfer`, `sheet.plate`, `sheet.profile`) takes a frozen copy of the outline: editing, moving or deleting the sketch afterwards never changes the part. A part draws and lists no sketch any more; `list` shows its history.
- Which part a pull goes into: a sketch on a face changes the part of that face; else an empty active part takes the body; else a new part is made (a straight extrude: one for every separate outline).
- Nothing is hidden by the program: a sketch stays shown after a pull, and `cut`, `fuse`, `common` and `sheet.box` leave the other part shown.
- A new project is empty: no `Part.1` and no plane. Drawing with no sketch open starts a sketch on XY.
- A copy takes the next free number (`Leg.1` gives `Leg.2`); the second number belongs to instances (`Leg.1.1`, `Leg.1.2`). The flat pattern of `Leg.2` is `Leg flat.2` when that is free. A name with a number that is taken (`Bracket.7`) gives the next free one (`Bracket.8`).
- Projects from before 0.0.52 do not open (the program says so and keeps the file as project-broken.cadaster). The examples are rewritten; their solids are the same.

### Removed
- The rows for planes and the command `plane`: a sketch is its own plane (the refusal shows the new line). `eye sketch <n>`: a part has no sketches of its own to hide.

## 0.0.51 - 2026-12-22

### Added
- Setting `names.number` (`always` or `on_clash`) and the command `set names.number always|on_clash`: whether a name you give to a row always gets a number.
- The number of a row may be left out in a command: `row "Spring"` is `Spring.1` when it is the only row of that name. Several: the command is refused and lists them.
- The word `exact_name` after a name: this row gets exactly this name (`part name Base exact_name`). The project file uses it, so a project gives the same names on every computer.

### Changed
- New names get a number by default: `part name "Wall hook"` makes `Wall hook.1`, the next one `Wall hook.2`; `rename row "Part.1" to "Base"` gives `Base.1`. A name that ends in a number already (`Bracket.7`) stays as it is. The old behaviour (a number only when the name is taken) comes back with `set names.number on_clash`. Names in existing projects do not change.
- Because of this a copy of a part you named is called `Leg.1.1`, not `Leg.1`: scripts that name a copy need the longer name.

### Fixed
- A double quote inside a name was dropped without a word (`rename row "Part.1" to say "hi"`). It is refused now, with the right form.

## 0.0.50 - 2026-12-22

### Added
- `revolve` and `revolve regions` take outlines with arcs: an arc gives a torus, or a piece of a ball when its centre lies on the axis; a circle beside the axis gives a ring. Written to STEP as real torus and sphere faces.
- `poly` draws arcs: `poly points 0 0 5 0 5 4 arc 3 6 around 3 4 points 0 6` (then `left` or `right` when the way is not the shorter one). `extrude`, `make`, `sheet.plate` and the regions take such outlines too.
- Six more parts rebuilt by commands from STEP files, in `examples` (`rebuilt-button-100.txt` and others).

### Fixed
- STEP writer: a barrel-shaped band (a torus whose centre lies beyond the axis) is written with its seam; other programs took the rest of the torus for it.

## 0.0.49 - 2026-12-22

### Added
- STEP files with free-form (spline) faces open: all 171 files of the test set are read now, 85 before. A part with such faces can be shown, hidden, moved, turned, copied, coloured, measured and saved; a cut or a boss on it is refused in plain words, never guessed.
- Cuts and bosses on read parts are done by a new local cutting in the kernel: many that were refused before are made now, checked against an independent volume.
- `LICENSE-from-0.0.100.md`: the licence that will apply from version 0.0.100 (source stays open, private use free, commercial use paid, forks open under the same terms). Versions up to 0.0.99 stay MIT or Apache-2.0 for ever.
- `docs/DECISIONS.md`: the owner's decisions by version.
- Specifications and research, not built yet: standard parts as models, executions and instances; hash of parts; front, top, right and zero of a part; true and working coordinates; one bend as a map with cuts and holes in the bend zone; parameters decided in the tool panel.

### Changed
- Faster: a cut on a large read part (3.3 s -> 0.3 s on one of the test files), drawing in a sketch on a large part (3.6 s -> at once), many cuts in one plate, opening of files with many round faces.

### Fixed
- The 14th plain hole in a plate was refused ("cannot be combined in this position yet").
- STEP writer: a cone with its tip.

## 0.0.48 - 2026-12-22

### Added
- Add-on `fasteners`: bolts, nuts, washers, countersunk and cap screws, weld studs and metric threads as a library of standard parts of its own, with the folder `addons\fasteners`, a settings page, and a tab Fasteners in the ribbon set `direct`.
- Add-on `pins`, a small sample library: `pins.pin diameter 6 length 20`, `pins.dowel diameter 6 length 20` (a dowel cuts its own hole). The chamfer values are not checked against ISO 2338.
- Your own libraries of standard parts without programming: a folder `addons\<name>` with `library.lua` and a table of sizes is read at the start. `addons\pins` is the sample.
- Settings window, page Add-ons: a check box switches each add-on.
- `table threads` and `table pins`: list windows with preferred and used rows.
- A standard part remembers the table row it was made from: shown by `list`, counted in the column "used", kept in the project line as `from M8`.
- Unfolding is animated: `sheet.flat` in the window shows the folded shape opening on its way to the new flat part. A click or a key jumps to the end. Settings `sheet.unfold_animation` (on, off), `sheet.unfold_seconds` (1.2; 0.1 to 10), `sheet.unfold_order` (together, one_by_one).
- Button Unfold view and command `sheet.unfold_view [on|off] [row <row>]`: the active sheet part is shown flat or folded in its place. Picture only: no step of the model; export, mass and measures use the folded body. The project file keeps it as a note line that older versions ignore.
- Button Bend Anim (it was dimmed in the set `direct`) and command `sheet.bend_anim [row <row>]`: unfolds and folds the active sheet part once without changing the model.
- Every flange has a priority, the order of bending: `sheet.flange ... priority <n>` (whole number from 1, several flanges may share one) and the row Priority in the flange panel. Without the word it is the order the flanges were made in; old projects open with that. The answers of `sheet.flange` and `sheet.flat` list the order. `sheet.unfold_order one_by_one` follows it.
- Setting `view.seams` (`off` by default, `on`): seam edges of round faces are hidden or shown. Command `set view.seams on|off`, a switch on the Look page of the settings, the button Seams in View > Show of the ribbon set `direct`. **The default changes what is seen:** seam edges that were drawn before are now hidden.
- The built-in icons are read from `icons\icons-set.txt` and `icons\icons-roles.txt` in the folder of the program; they are written when missing and can be edited without a rebuild.
- Command `icons reload`: reads the two files again without a restart.

### Changed
- **BREAKING:** the commands of standard parts carry the name of their add-on: `bolt` -> `fasteners.bolt`, `nut` -> `fasteners.nut`, `washer` -> `fasteners.washer`, `countersunk` -> `fasteners.countersunk`, `capscrew` -> `fasteners.capscrew`, `stud` -> `fasteners.stud`, `thread` -> `fasteners.thread`, `threadform` -> `fasteners.threadform`, `standard` -> `fasteners.standard`. The old words are refused and the answer shows the new line.
- **BREAKING:** a project or part file with the old words stops at the first of them and shows the new form. Old ribbon rows are rewritten, your own macros are not. The button id `new.standard` is `fasteners.panel`.
- **BREAKING:** settings `standard.size_mm` -> `fasteners.size_mm`, `standard.bolt_length_mm` -> `fasteners.length_mm`; your values are carried over.
- An add-on that is off writes no files at the start and shows none of its settings pages, tables, panels, ribbon rows or menu lines. Its files stay, and projects that hold its commands still open.
- `fasteners-metric.lua` and `thread-metric.lua` move once from `library\` to `addons\fasteners\`; your edits are kept.
- A row with a missing number in the fastener table is left out with a message; before, the whole built-in table was used instead of yours.
- The settings pages Fasteners and Threads are called "Fastener sizes" and "Threads"; the page "Fasteners" holds the settings of the library.
- `cad_help`: `hole` and `detail` are in the new topic `holes`; new topic `pins`.
- A button of an add-on that was "not built yet" in your ribbon file and works now is replaced by the working one.
- The first 24 pictures are part of the same text as all others, so they can be edited too; they look as before.
- What the files report at the start stays in the status line after the project has been read.

### Fixed
- Kernel: a pocket or a stud that leaves the material through a sloped or round face, or runs into material, is refused instead of giving a wrong body (7 such results in 2121 trial operations on parts read from STEP; none now). Distance tests no longer take curved edges as straight lines.
- File > Insert reads a saved part also when an add-on it uses is off.
- Refusals of a table list said "! !" at the start.
- Messages about the sheet thicknesses named the folder `library` instead of `addons/sheet`.
- **Wrong flat pattern:** `sheet.flat` of a plate made with `flip` (Side: below the plane) exchanged left and right of every flange: a wall with unequal `ends` or a rim with unequal `inset` (with its slits) was cut at the wrong end, off by the difference of the two numbers (`ends 10 30`: 20 mm). Folded bodies were right. Affected: parts with `sheet.plate ... flip` AND a `sheet.flange` whose two `ends` or two `inset` numbers differ (Wall left/right, Rim left/right in the panel). Make the blanks, STEP and STL files of such parts again; a project is right as soon as it is opened with this version. Everything else (no `flip`, equal numbers, profiles, trays, From block) was right.
- `sheet.clashes` exchanged left and right for the same parts, so it could miss a near pair or name one that is not there; its points for a plate below its plane are now those of the sketch (z below 0).
- STEP export (`step file`, `stepall file`, Save part) writes the colours of bodies and of single faces; they were lost before.
- Bold text in the tree no longer fills in narrow letters: "hook-8mm" was shown with two filled squares in place of "mm".
- Deleting a part no longer changes the colours of the parts made after it. The square in the tree and the part in the view now always have the same colour. An instance has the colour of its part (it had one of its own).
- On a part read from STEP, faces keep their own colours and their numbers of the file through cuts and additions, also when several faces lie in one plane or on one cylinder, and when the part is mirrored and then changed.

## 0.0.47 - 2026-12-22

### Added
- The program opens STEP files: File > Open STEP (both ribbon sets) lists the files of the folder `import-step` beside the program; a `.step` or `.stp` file can also be dragged onto the window. Command: `step.open file "<path>" [as part|assembly] [name <row name>]`. Undo takes the import back, a saved project opens again.
- What can be read: solids of flat faces, cylinders, cones, spheres and tori (rounded edges) with straight, round, elliptic and free-form edges: 85 of the owner's 171 test files. A file with free-form faces is refused whole, in one line that names and counts them: `B_SPLINE_SURFACE_WITH_KNOTS: 12 faces: free-form faces are not read yet`. The project stays as it was.
- Kernel: STEP reading stage 5 (spline edges kept as written, with the rule of the two meeting surfaces) and stage 6 (sphere and torus, also the lemon and apple forms); the mesh takes its fineness from the radius of each round face; measures return the value, its error and the gap by which the file's faces miss each other.
- One solid becomes a part; several become an assembly with the tree and the names of the file. A solid used several times is one part and its instances. Colours of solids and of single faces are shown (a colour or material you give the part wins; `color off` brings them back).
- Every opened file is copied to `imports\<checksum>-<name>` and the project uses that copy, so later changes of the original do not matter. When the copy is missing, its row says so, the other steps of the project still open, and nothing is lost: put the file back and open the project again.
- A read part can be hidden, renamed, deleted, copied, instanced, moved, turned, laid, placed, mirrored, coloured, measured, cut and fused, and saved as STEP and STL. A double click on a flat face starts a sketch that adds or cuts material. What the kernel cannot do is refused and leaves the part as it was.
- The face or edge of a read part under the mouse is named with its number in the file, above the hints at the bottom: `face #850 (cylinder r 15.5) of spool-holder v1`.
- Volume and area of read parts, with a note when the faces of the file do not meet exactly.
- Setting `import.ask_over_mb` (10): a larger file is opened in the window only after a question.

### Fixed
- STEP files of an assembly or of the whole project had a broken line for the name of every part (a missing quote); strict readers refused them. Export them again if another program could not open them.

## 0.0.46 - 2026-12-21

### Added
- Every tool panel has the same header: its name and three round buttons OK, Cancel, Help (keys Enter, Esc, F1). Help shows the command of the tool, its words and an example.
- The field that takes the next typed number is framed (not yet in Revolve / Helix, which have one field); Tab and Shift+Tab move the frame. In Extrude you can now type the angle and the twist too, in Sheet the thickness of a profile.
- The lists of sheet thicknesses, fastener sizes and flange presets show the columns "preferred" (your mark) and "used" (how often the open project uses the row), a switch "only preferred" and a line saying what the filter hides.
- Edit, Insert and Delete for the rows of these tables right in the list. A row that the project uses cannot be deleted.
- A pin keeps a table list open after a choice; Apply takes the selected row; a right click selects a row without taking it.
- Command `table`: `table <name> list | fields | prefer | add | edit | remove | filter | pin | open | apply` for the tables `thickness`, `fasteners`, `flange_presets`. It is not written to the project log.
- Settings `windows.only_preferred` and `windows.pinned` (written by the program).

### Changed
- The buttons OK and Cancel moved from the bottom of the panels to the header; the button Close of the panel Standard part is gone.
- Fields that make no sense at the moment are shown dimmed under the live ones instead of being hidden (rim rows of a Flange L) or standing between them (Add, Cut, New body, length of a flat sheet).
- Table lists open beside the tool panel, not under the mouse, until you move them.
- With an open Extrude or Sheet panel, Tab moves to the next field.

## 0.0.45 - 2026-12-21

### Added
- The ribbon set `direct`: the tabs Modeling, Structure and View rebuilt from the reference pictures (groups, order, sizes, corner menus); tools that are not built yet are dimmed with a tip saying what they will do. Every tab but File and View ends with the group Utilities; View ends with Show.
- Group corners: a small box at the right end of a group name opens the list of all tools of the group. Set file words `group_corners = true` and `groups = { { tab = ..., group = ..., menu = { ... } }, { group = ..., corner = false } }`.
- Rows "More": a row with a menu and no `run` opens its list wherever it is clicked.
- Buttons that make no sense now are dimmed and a click says why (Pull without a part, Boolean without two selected parts, Delete / Copy / Hide / Show with nothing selected).
- Tabs as wide as their names in the set `direct`; arrows at the ends of the tab strip (and the wheel) scroll the tabs when they do not fit; the shown tab is scrolled into view.
- Less: the button Less (tab Modeling, group UI), the command `ribbon less on|off|switch` and the setting `view.ribbon_less` show only the main tools (full-height buttons and rows with `level = "main"`).
- Fold the ribbon: the button at the right end of the tabs, the command `ribbon fold on|off|switch` and the setting `view.ribbon_folded`; a click on a tab then shows its buttons over the view until a tool is chosen.
- Interface commands `view front|back|left|right|top|bottom|corner|fit|flip|last`, `view tree on|off|switch` (setting `view.tree_hidden`) and `view full on|off|switch` (full screen).
- `ribbon reset <set>` writes the built-in layout of a set and keeps the old file as `<set>.old.lua`.
- Icons: 148 new pictures for the tools of the set `direct` and 96 redrawn ones (sheet metal is now a filled steel band with a visible bend); every new picture has a second idea as `<id>.a`.
- Kernel, reading STEP: stage 3 (cones and cone tips) and stage 4 (ellipse edges; hyperbola and parabola arcs that other programs write as splines are read as exact curves). 47 of the owner's 171 files now read and write back unchanged; the rest are refused with the entity named.
- Kernel: checked measures `volume_checked`, `area_checked`, `mesh_checked`: an exact value or a refusal, never a silent wrong number; a general mesher for plane, cylinder and cone faces with any outline. Not yet reachable from the program window.

### Changed
- A `settings\ribbons\direct.lua` you never changed is replaced by the new built-in layout at the start; a changed one is kept and one status line points to `ribbon reset direct`.
- Buttons of the set `direct` ask for the new icon names and show a picture of today until the new one is drawn.
- The set `default` is unchanged.

### Docs
- GUIDE.txt "New in 0.0.45", docs/commands.md (ribbon less, ribbon fold, ribbon reset, view), docs/spec-ribbon-direct.md state columns.

## 0.0.44 - 2026-12-21

### Added
- Coloured vector icons: a stroke or a filled shape of an icon carries a colour role (line, body, sketch, plane, accent, remove, ok, metal, dim); every role has a colour for the dark and for the light theme, changed in `settings\icons.lua` (`colors = { body = "#dark #light" }`).
- Icons fill the room of their button and are drawn sharp at any size; the text of the ribbon has smaller paddings.
- Two switches per button in a ribbon set file: `height = "full" | "third"` and `show_label = true | false`.
- Corner menu: a button with `menu = { ... }` shows a small arrow; a click on it opens a list with the same tool in other forms or similar tools.
- Add-ons can be switched off: `set addons.sheet off` (or File > Settings > Ribbon > Add-ons). An add-on that is off has no tab, no button and no menu line, and its commands answer with one line saying how to switch it on. A saved project that holds its commands still opens.
- The sheet-metal add-on brings its own tab: "Sheet" in the set `default`, "Sheet Metal" right after File in the set `direct`.
- Kernel: reading of STEP files, stage 1 and 2: planes and cylinders with straight and circular edges, several solids, hollows, assemblies with their structure, colours, units converted to mm. Other files are refused with the entity named. Not yet reachable from the program window.

### Changed
- **BREAKING:** the manual `READ-ME.txt` is now `GUIDE.txt`.
- The rows of an add-on moved out of the set files into `addons\sheet\ribbon-<set>.lua` (done once at the start, your changes are kept).
- The old word `size = "large" | "row" | "icon"` of a set file is still read; files are written with the new words.
- A script run with `--run` counts as typing: with the sheet add-on off its `sheet.*` lines are refused.

### Docs
- `CHANGELOG.md` and `CHANGELOG.ru.md`; notes on locale files and on standard parts as library add-ons; progress of the STEP reader.

## 0.0.43 - 2026-12-21

### Added
- Ribbon sets: the ribbon is read from one of several set files `settings\ribbons\<name>.lua`; copy one under a new name to make a set of your own.
- Two built-in sets: `default` (the ribbon as before) and `direct` (laid out like a direct-modeling CAD: File, Modeling, Structure, Feature, 3D Geometry, Analysis, View, Applications; the sheet-metal add-on is off in it).
- A list at the right end of the tabs shows and switches the set; commands `ribbon`, `ribbon set direct` and `ribbon next` do the same, and the setting `view.ribbon` keeps the name.
- Three button sizes in a set file: `size = "large"` (big icon, label under it), `"row"` (small icon and label) and `"icon"` (small icon alone).
- Set-wide options `captions = "strip"` (group names in a strip of their own) or `"none"`, and `height = 116` (ribbon height in pixels).
- Buttons with `soon = true` stand for functions that are not built yet (Blend, Taper, Trim, Imprint in `direct`); they are dimmed and a click says "not built yet".

### Changed
- `settings\ribbon.lua` becomes `settings\ribbons\default.lua` at the first start, with all your changes.
- File > Settings > Ribbon edits the shown set; "Other set" switches, "Size" changes the selected button, "Reset" brings back the built-in rows of the set.

### Docs
- Notes on levels and tool groups.

## 0.0.42 - 2026-12-21

### Added
- Regions: the lines and circles of a sketch cut the plane into regions (a line through a rectangle gives two, two crossing circles give a lens and two crescents).
- While Extrude, Sheet (a plate) or a pull of a free sketch (`make`) is open, the region under the mouse lights up and a click takes it or drops it; taken regions are hatched and the preview follows.
- Command `regions` lists the regions of the open sketch; `extrude height 10 regions 1,3` takes only the named ones.
- A region keeps its id when the sketch changes elsewhere; a region cut in two becomes 3.1 and 3.2; a change that would take away a region a body is made of is refused.
- Regions bounded by arcs (lens, crescent, slot) are pulled exactly.

### Changed
- The project file keeps a point inside every region (`regions 12.5 30`), not its number.
- Loose ends and lines that bound nothing are left out of regions.

### Docs
- Research note on how other geometry kernels grew and in which order to build; one specification marked to be revised.
- Notes on what the owner's own STEP files contain (171 files measured).

## 0.0.41 - 2026-12-21

### Added
- Settings `view.tint_hue` (0..360) and `view.tint_strength` (0..100) change the colors of panels, ribbon, tree, lists, buttons, frames and text in both themes; text is kept readable.
- Setting `view.accent` (`#rrggbb`) is the highlight color: active-part mark, lit tool, selected row and the face under the mouse follow it.
- Setting `view.background` for the 3D view: one color, two colors (top to bottom), three colors, or `theme`; plus `view.background_middle` and `view.background_angle`; the gradient shows no bands.
- File > Settings > Look page with a list of named looks (Dark, Light, Graphite, Blue steel, Warm paper, Forest, Dusk, High contrast, Print (white)) and your own in `settings\look-presets.lua`, saved with "Save as preset".
- Auxiliary lines and circles in a sketch (key X): short dashes, snapped to and dimensioned like real ones, never part of an outline; a second state, the centre line, is dash-dot.
- Commands `aux line 3`, `aux lines 1,2,5`, `aux circle 0`, `aux mode on|off`, `aux helper 2 off`, or the word `aux` after a drawing command; the pattern is the setting `sketch.aux_pattern`.
- Command `set view.tint_hue 30` and the like; a wrong value is refused in plain words and the old one stays.

### Docs
- Research note on the identity of faces and edges in existing kernels and STEP; the part-file draft marked for rewrite.

## 0.0.40 - 2026-12-21

### Added
- Rows of the tree show a small picture (assembly, part, sheet-metal part, standard part, sketch, plane, flat blank, instance) instead of `[A] [P] [S] [=]`.
- Every ribbon button has a picture of its own: 261 things drawn in 844 variants.
- File `settings\icons.lua` replaces or adds a picture without rebuilding the program; a row of `settings\ribbon.lua` picks a variant with `icon = "tree.part.c"`.

### Docs
- Icon sheets (`docs\icon-sheets`, `icons-bw.pdf`) and the icon catalog `docs\icons-catalog.md`.
- Research notes on sketch and command practice and on open icon sets.

## 0.0.39 - 2026-12-21

### Changed
- Saving the project or an assembly as STEP or STL writes only what is shown; hidden blocks and hidden parts are left out.

### Docs
- Icon catalog (208 things, ideas and style rules) and the full list of surfaces and what the kernel has.

## 0.0.38 - 2026-12-21

### Changed
- **BREAKING:** row commands act on the selected rows, not on the active part. Selected is what you clicked in the tree or the picture; active is where new geometry goes.
- **BREAKING:** `pick` is now `activate row "A"`; new commands `select row "A" "B"` and `select off` do in a script what a click does.
- **BREAKING:** `hide`, `show`, `rename`, `delete`, `copy`, `instance`, `move`, `cut`, `fuse`, `common`, `combine`, `mirror`, `lay`, `material`, `color`, `standard`, `threadform`, `fix`, `join`, `place`, `turn`, `sheet.flat`, `sheet.box`, `step` and `stl` take the selected rows when no row is named; with nothing selected and no row named they are refused.
- `delete` now works on the selection; several rows are one log line, so one undo brings all of them back.
- An old ribbon row `box "P" base -z open +z` becomes `sheet.box part "P" base bottom open top`; faces that cannot be said (`+x`, `-y`) are dropped and the button tip says so.

## 0.0.37 - 2026-12-21

### Added
- `sheet.box` works on a block in any pose and with any straight outline (an L, a hexagon); the sheet stands exactly where the block stands.
- Faces are named as the block was made: `sheet.box base bottom open top open side 2` (`bottom`, `top`, `side N`).

### Changed
- **BREAKING:** the face words `+x -y ...` of `sheet.box` are gone; use `bottom`, `top`, `side N`.
- Limits: a lid and a side face as the base only for rectangles; an L-shaped box cannot be cut from one sheet and the answer says so.

### Docs
- Part-file draft: ids for everything (bodies, faces, edges, vertices, sketch things, changes) instead of names; a face owns patches.

## 0.0.36 - 2026-12-21

### Changed
- **BREAKING:** the rest of the commands follow "operation, then name value pairs": `hide row "Part.1"`, `rename row "Part.1" to Base`, `cut row Block by Pin`, `mirror plane xy row "Part.1"`, `material name S235`, `step file part.step`.
- **BREAKING:** your own macro files in `macros\` are not rewritten; an old line there stops and shows the new form.
- An older `settings\ribbon.lua` is rewritten into the new words when it is read.
- A row that is not named is the selected row.
- The command list `docs\commands.md` is rewritten (Russian: `commands.ru.md`).

## 0.0.35 - 2026-12-21

### Added
- Commands take name-value pairs in any order (`name=value` works too); what you leave out takes the standard value and the answer says what was filled in: `rect from 0 -200 to 2000 200`, `extrude height 250`, `bolt size M8 length 30`.
- Commands of the sheet add-on carry its name: `sheet.plate`, `sheet.profile`, `sheet.tray`, `sheet.box`, `sheet.flange`, `sheet.flat`, `sheet.clashes`; `sheet` alone lists them.
- Level for a common rim: `longest`, `shortest` or `off` (the Level row).
- Tables in lists: column names on top, a click on a row fills all its fields, a click on a column name sorts; used for flange presets (tabs Mine and Standard), sheet thickness (thickness, radius, K) and bolt size (button "Mx v").

### Changed
- **BREAKING:** every command has only the name-value form; the old forms with bare numbers or bare names are gone and the program answers such a line with the new form ("It is: ...").
- **BREAKING:** a project saved by an older version may not open; old macros are refused with the new line and old ribbon rows are rewritten.
- Rows are named by `row`: `hide row "Part.1"`, `rename row "Part.1" to "Base"`, `cut row Block by Pin`, `material name S235`; with `row` left out it is the selected row.
- Files: `step file a.step`, `stepall file all.step`.

## 0.0.34 - 2026-12-21

### Added
- Several sides at once in the flange panel: Shift+click adds or removes a side, a number you change goes to all of them, differing rows show "mixed", OK writes one command and one undo takes it all back.
- Level tick box: the selected sides get one common height so their rims join into one flange around the corner: `sheet.flange sides 0,3 height 250 rim 50 level`.
- L | Z tabs at the top of the flange panel; each remembers its own last values.
- One list per number with four tabs: Last, Standard, Most used, Custom (`+ add` stores a value, right click removes one).

### Changed
- **BREAKING:** new form of `sheet.flange`: after the sides only the words you want to change (`angle`, `height | length`, `ends`, `rim`, `inset`, `slit`, `gap`, `level`).
- The files of the sheet add-on move to `addons\sheet\` (`sheet-steel.lua`, `flange-presets.lua`, `settings-sheet.lua` with every `sheet.*` setting); old files and values move at the first start.

### Docs
- Draft of the part file (STEP + changes + meta + negative and hidden bodies).

## 0.0.33 - 2026-12-21

### Added
- Row "Preset" in the flange panel: a named row fills several fields at once; "Save as preset" keeps the panel values in `addons\sheet\flange-presets.lua`.
- Setting `sheet.slit`: `t` (the start value), `0.5t`, `2t` or a number in mm.

### Changed
- The lists of the flange rows are the same list as the material chooser: wheel scrolls it, the upper-left grip moves it, the lower-right grip sizes it; place and size are kept per list.
- The From block panel is as tall as its text and has a legend of the edge colors.

## 0.0.32 - 2026-12-21

### Added
- From block: a block becomes a sheet-metal box of the same outer size (Sheet tab, button "From block"; click the base face, click the faces that stay open, Enter); the block is hidden and the new part works with Flange L, Flange Z, Flat and clashes.
- Command `sheet.box part "Part.1" base -z open +z thickness 4 radius 10 k 0.33`, with `lid split` (lid in two halves) and `propose` (only says what it would do).
- A closed face opposite the base becomes a rim bent inward on the longest wall: `sheet.flange ... rim 380 in`.
- Flange L (a plain wall) and Flange Z (a wall with a rim) with new rows: Wall left / Wall right, Rim left / Rim right, Slit; numbers can be typed (Tab: next row).
- Value lists: a click on a number opens the last accepted values and often used ones (settings `sheet.flange_often_<row>`).

## 0.0.31 - 2026-12-21

### Added
- Slit beside a short rim: the wall goes on straight up as a tab and a slit parts it from the bend: `sheet.flange side 0 angle 90 height 250 rim 50 inset 50 100`.
- Word `slit` sets the slit width (`slit 2`); the start width is the sheet thickness; `slit 0` gives the old form.

## 0.0.30 - 2026-12-21

### Added
- Short rim: a rim shorter than its wall (`sheet.flange side 0 angle 90 height 250 rim 50 inset 50 100`) and a wall shorter than its side (`sheet.flange side 2 angle 90 height 150 ends 100 200 rim 30`); example `examples\short-rim.txt`.
- Every file has its own folder: `settings\`, `library\`, `addons\sheet\`, `macros\`, `work\`, `projects\`, `parts\`, `examples\`, `logs\`, `exports\`, `docs\`; only `cadaster.exe` stays in the program folder.
- The ribbon is a file `settings\ribbon.lua`: switch rows off, move them, change label, icon, tip, group and command, add your own buttons and tabs, Reset; changes are written and shown at once.
- Command `ui <id>` does what a button does (`ui sketch.line`, `ui model.extrude`); `ui` alone lists the ids.
- Command `macro <name>` runs the commands of `macros\<name>.txt` (`{selected}`, `{last}`, nested macros to depth 8); default macros `new-assembly`, `clear-sketch`, `mirror-copy`; new button Model > Combine > Mirror copy.

### Changed
- Files of the old layout beside the program are moved to their folders once; the program says which.

## 0.0.29 - 2026-12-21

### Added
- Mirror: Model tab > Combine > Mirror turns the selected part into its mirror image in the plane XY, XZ or YZ: `mirror plane xy row "Part.2"`; `mirror off` takes it back; flanged sheets mirror too.
- Fuse, Cut and Common now also take bodies with cylinders and cones: a round pin through a block, coaxial tubes and shafts, a cylinder cut by a flat body at any angle, cylinders with parallel axes.
- Command `sheet.clashes distance 0.5` lists every pair of walls, rims and bends nearer than 0.5 mm, with the place.
- Sheet add-on: trim any two flat pieces to a gap (First, Second, Both).

### Changed
- Still refused with a message: two cylinders that cross, a cone cut at a slant, threads, bodies that only touch.

### Docs
- README for the front page, commands list checked against 0.0.29, Russian copies of the main texts and 13 research notes, research note on unfolding in open-source CAD.

## 0.0.28 - 2026-12-21

### Added
- Settings window (File > Settings): pages at the left, rows at the right; Materials, Sheet thicknesses, Threads, Fasteners show the library files and a check box switches a row off or on (off rows are not offered but stay in the file, `off = true`).
- "Add row" form with one line per field; a wrong or duplicate row is refused; a new row is usable at once and has a Remove button.
- Page Program edits the values of `settings-modeling.lua` and `settings-interface.lua` (a click, type, Enter); `window.*`, `gpu.*` and `mcp.*` are taken at the next start.
- Script word `files` makes a script run read and write the settings and library files beside the program.
- Flange panel: Sheet tab > Flange (or right click a flat sheet) picks a side with the mouse, shows it thick with a preview, and opens a panel with Angle, Height / Length, Rim, Gap, OK, Cancel and Remove flange.
- OK writes one command, for example `sheet.flange side 3 angle 60 height 250 rim 50`; Remove flange writes `sheet.flange sides N off`; the command takes `gap <mm>` at its end.
- Settings `sheet.flange_angle_deg` (90), `sheet.flange_height_mm` (50), `sheet.flange_rim_mm` (0) give the start values.
- Script words `log` and key `u+hex`.

### Changed
- Settings window and flange panel: a refusal of the kernel is said in the note line and the panel stays open with the last good body.

## 0.0.27 - 2026-12-20

### Added
- Flanges on single sides of a sheet: Sheet tab > Flange, type `side angle height [rim]` ("3 60 250 50"; "3 off" makes the side flat again); sides count from 0 in drawing order; each side has its own angle and height.
- Where two flanged sides meet, walls and rims are cut obliquely to stand 0.2 mm apart (`sheet.flange gap 0.5`).
- Flat (Sheet tab) makes the flat blank with its bend lines; example `examples\flanged-plate.txt`.
- Sketch tab > Plane: To XY, To YZ, To XZ put a sketch (or its part) onto a plane with one click.
- Command `lay xy|xz|yz`.
- Add-ons folder: the sheet-metal code starts to move into its own folder (flanges only so far).
- Kernel: folded and flat forms of a sheet with flanges, corner cuts with a gap.
- Kernel: `folded_clashes` finds which parts of a folded sheet come near or run into each other, and where; command `clashes`.

### Changed
- A new project starts on Plane XY again.
- Limits: the wall goes up (0 to 180 degrees), the rim always comes back level with the plate, one inside radius for all bends, straight sides only.

### Docs
- Research note on Creo Elements/Direct; specification of kernel block 12 (flanges per side).

## 0.0.26 - 2026-12-20

### Added
- Setting `model.up_axis = "y"`: the floor is Plane XZ, its normal is +Y.
- Setting `export.up_axis` (`same`, `y`, `z`): STEP and STL of an assembly or the project are turned so that this axis points up.
- Coordinates of the next point and the distance from the previous one are written beside the mouse in a sketch.
- Preview of the body while a free sketch is pulled.

### Changed
- Extrude arrows can be grabbed anywhere along their length, also both arrows at height 0 (before only the small square).
- An empty active part takes the body itself; only a sketch row makes new parts when pulled.

### Fixed
- The icons of Sheet and Flat were swapped.

## 0.0.25 - 2026-12-20

### Added
- Natural sorting in the tree: Bolt M8 comes before Bolt M10.
- Names and numbers are kept apart: `Part.3` is the name "Part" and the number 3; a copy of `Part.3` is `Part.3.1`; numbers are never used twice.
- Middle click on one spot confirms what is open (a panel, a typed number, a name), like Enter.
- Open outline: Line, click the points, Esc keeps the chain open; it is the profile of a bent sheet.
- Drawing into an empty scene makes a sketch.

### Changed
- Sketches stand first in the tree, then planes, then assemblies and parts sorted by name.
- A sketch holds only its lines; Extrude, Revolve and Sheet on a sketch make new parts and leave the sketch.
- The sketches a part was made of are kept inside the part and are no longer rows of the tree.
- Rename changes only the name; old files that say "Part 2" still find `Part.2`.

### Docs
- Specification of kernel block 12 (flanges per side).

## 0.0.24 - 2026-12-20

### Added
- Direct modeling: sketches are things of their own (Sketch > New: plane XY, XZ, YZ, on the selected face, through the axis of a cylinder); a click on a line or circle takes it, a click on a body takes the body.
- Extrude of a free sketch makes a new part of every separate outline: `make height 20` or `make height 20 sketches "Sketch 1" "Sketch 2"`.
- Combine on two selected parts: Fuse, Cut, Common (`fuse row "A" with "B"`, `cut row "A" by "B"`, `common row "A" with "B"`, `combine row "A"`); only bodies with flat faces for now.
- Materials: `library\materials.lua` with 43 materials; Model > Material gives selected parts a material with its color and mass; `color hex #c04020` and `color off`.
- Light theme (File > Theme); New project, Open, Save as, Save part, Insert, Save STEP, Save STL in the File tab.
- Eyes in the tree show or hide every row; a section switch on sketch rows; a small square shows the part color.
- Scrollable lists with a movable grip and a sizing grip; place and size kept (`windows.*`).
- Sheet panel chooses material and thickness from lists.
- Short context menu words.
- The scene may be empty.
- New settings are written into existing settings files at the start.

### Changed
- Tabs: File, Sketch, Model, Sheet, Structure, View; the tab only chooses the tools, sketch and bodies are worked on side by side; "edit sketch" is gone.
- Project, part and example files are text, one command per line.

## 0.0.23 - 2026-12-20

### Added
- Tray: a box folded from one sheet, `sheet.tray width 200 depth 120 thickness 4 radius 10 k 0.4 bend 90 50`; more `bend` pairs bend the rim back outward; walls meet at the corners in diagonal planes; example `examples\trays.txt`.
- Flat blank of a tray: `sheet.flat row "Tray 90"` or with `gap 0.2`.
- View > Detail: buttons Holes, Sinks, Chamfers.
- Kernel: cut, common and fuse of flat bodies, elliptic arc edges.

### Changed
- The thread mesh for STL was reworked: a regular grid, run-out, no slivers.

### Docs
- Sheet test report and examples; range of the K factor.

## 0.0.22 - 2026-12-20

### Added
- More standard parts: `countersunk size M6 length 20` (ISO 10642), `capscrew size M8 length 25` (ISO 4762), `washer size M12 thick` (DIN 7349), `stud size M12 length 30` (weld stud ISO 13918 PD), `stud size M6 length 20 pt` (tip ignition, M3 to M8 only); sizes M3 to M30.
- A countersunk screw cuts its hole and 90 degree countersink (DIN 74 F); a cap screw its counterbore (DIN 974-1); any direction through flat faces.
- Detail switches: `detail holes on|off`, `detail sinks on|off`, `detail chamfer 0.5`.
- STL for printing: File > Save STL; commands `stl file <path>`, `stlall file <path>`; MCP tool `cad_save_stl`; bolts and nuts get a real watertight thread with a run-out.
- `threadform angle 90` prints a standard part with 90 degree flanks instead of 60; settings `stl.chord`, `stl.clearance`, `stl.fastener_threads`.
- Marks: `mark name A at 15 25`; `fix row "Bolt" on Plate mark A` keeps a bolt on a mark and with the plate; `join row Cover mark B to Plate to_mark A` moves a cover so its mark lies on the axis through A.
- Kernel: holes with a profile (countersink, counterbore, chamfer), fastener meshes with real thread, cut, common and fuse of flat bodies (not used by the program yet).
- 45 bent-sheet examples of 4 mm sheet with inside radius 10 (`examples\sheets`).

### Changed
- If you have an older `fasteners-metric.lua`, delete it: the program writes the new one.

### Docs
- Research notes on fasteners and on the boolean method; the fastener table checked against supplier catalogues.
- Sheet test report `docs/test-sheets-4mm-r10.md`.

## 0.0.21 - 2026-12-20

### Added
- Kernel block 6 (drill): a round hole in any direction through flat faces, with ellipse edges.
- Bolts cut their holes in any direction (through the legs of an angle, flanges of a bent sheet, tilted); a hole that cannot be cut is left out and the note line says why.

## 0.0.20 - 2026-12-20

### Added
- Standard parts from a library (LuaML files, Lua syntax used as data): New > Standard panel with thread size M3 to M24 and bolt length; commands `bolt size M8 length 30`, `nut size M8`, `washer size M8`.
- Negative bodies: every bolt carries a hidden cylinder as wide as the clearance hole and as long as the shank, and cuts that hole out of every part it reaches; through hole or blind hole; move the bolt and the holes move.
- Any part can carry such a body: `hole diameter <mm> from <mm> to <mm>`, `hole off`; `standard name <text>` marks a part that must not be cut.
- Example `examples\bolted-plates.txt`.

### Docs
- Specification of kernel block 6 (drill).

## 0.0.19 - 2026-12-20

### Added
- MCP server (a way for an AI assistant to drive the program): register `cadaster.exe --mcp`; tools `cad_help`, `cad_command`, `cad_state`, `cad_measure`, `cad_view`, `cad_undo`, `cad_save_step`; the window listens on this computer only (setting `mcp.port`, 47800).
- Thread color: the threaded length and lead-in chamfer of a tagged cylinder or hole are drawn in `colors.thread` and `colors.thread_line`.
- Twisted extrude: row "Twist deg" in the Extrude panel, command `extrude height 20 twist 15`.
- Helix: rows "Pitch mm" and "Turns" in the Revolve panel, command `helix pitch 2.5 turns 7.3`; screw surfaces in STEP are B-splines within 0.00001 mm.
- Sketch plane size follows the geometry (10 mm wider on every side); the sketch name stands in its lower left corner; settings `sketch.plane_*`.
- Key G switches the grid; `sketch.show_grid = 0` starts without it.

### Changed
- The sketch plane follows the geometry.
- Limits: twisted bodies and helices are bodies of their own, nothing can be added to or cut from them yet.

## 0.0.18 - 2026-12-20

### Added
- Section (F3): bodies are shown cut open by the plane of the open sketch; the cut is drawn as yellow lines; only the picture is cut.
- In every sketch the outline that its plane cuts out of the bodies is drawn as thin yellow lines and the mouse snaps to it.
- Right click a cylinder or hole: "Section and sketch through the axis" makes a plane through the axis so Revolve turns an outline around it.

## 0.0.17 - 2026-12-20

### Added
- Rows have names that are used once; commands name rows by it, in quotes when it has spaces: `activate row "Bolt M20x60"`, `move row "Bolt M20x60" to "M20 set"`; the project file is written with names.
- Command `list` prints the tree as text (names, kinds, volumes, sketches).
- A sketch made on a face is tied to the sketch that made the face; change the height of the lower sketch and everything sketched on its top moves along.
- Thread tag: right click a cylinder or hole, "Thread tag (metric, from the library)"; a thin screw line is drawn and a click says "thread M20 x 2.5, outside, length 46 mm"; command `thread circle <n> diameter <mm> pitch <mm> [length <mm>]`.

### Changed
- Old files with row numbers still read.

### Docs
- Specification for screw shapes.

## 0.0.16 - 2026-12-20

### Changed
- The settings of 0.0.14 are carried over into the LuaML files.

## 0.0.15 - 2026-12-20

### Added
- Revolve (T) and Chamfer (D) are tools of their own, each with a small panel.
- Settings and library are LuaML files (`settings-interface.lua`, `settings-modeling.lua`, `addons\sheet\sheet-steel.lua`, `addons\sheet\settings-sheet.lua`); the old `cadaster-settings.txt` is read once and kept as `cadaster-settings-old.txt`.
- Update at start: a file `cadaster-update.exe` beside `cadaster.exe` takes its place at the next start.

### Changed
- Extrude (E) is the straight pull only and starts at 0; it goes both ways; on a face, pulling out adds material and pulling in cuts; buttons Add and Cut show which.
- Cones are shaded along the cone.

## 0.0.14 - 2026-12-20

### Added
- Sheet metal: Sheet (Q) opens the sheet panel for the first sketch of the active part: Thickness, Length, Side, bend radius and K.
- A closed outline gives a flat sheet (inner outlines are holes); an open chain of lines gives a bent sheet.
- Flat pattern: right click a bent part, "Flat pattern", gives a flat sheet of the developed size with a helper line on every bend.
- Sheet library with thickness, inside radius, K, die width, smallest flange; K `auto` is the rule of DIN 6935.
- Kernel block 4 (outlines with arcs).
- Settings in two files.

### Changed
- Limits: one thickness and one radius for all bends, no flanges on a finished sheet, no hems.

## 0.0.13 - 2026-12-20

### Added
- Icon in `cadaster.exe`.
- In a sketch the line or circle under the mouse lights up and its length (a circle: diameter and the way around) is written beside the mouse; edges of bodies answer too.
- An empty project opens in the sketch with the rectangle tool.

### Fixed
- STEP file of an assembly: the first transformation item of a component is written as it should be.

### Docs
- Research reports and notes on what matters in them.

## 0.0.12 - 2026-12-20

### Added
- Select several: Shift+click adds a part; once two are selected a plain click adds too; a click on a selected part takes it out; Esc empties the selection; works in the picture and in the tree.
- Turn: three balls on quarter circles beside the move arrows turn selected parts around that axis in steps of 5 degrees (exact with Ctrl held), or type the degrees.
- One STEP file for an assembly or the whole project: every part once, every use with its place; an instance stays an instance.

## 0.0.11 - 2026-12-20

### Added
- Move (W): three arrows in the middle of the selection; drag the tip (rounded to 1 mm, exact with Ctrl) or click the tip, type the way in mm and press Enter.
- Copy (right click menu): a part of its own with the same sketches.
- Instance (right click menu): the same part again at another place; change the part and every instance changes.

## 0.0.10 - 2026-12-20

### Added
- Project file `project.cadaster`: written after every command and read at the start, plain text, one command per line; "New project" (F2) starts empty and keeps the old file as `project-old.cadaster`.
- Tree scrolling with the wheel (Shift for sideways); a part clicked in the picture is selected in the tree.

## 0.0.9 - 2026-12-20

### Added
- Round chamfer on a flat face (right click, "Round chamfer on this face (cone)") with an angle you can type.
- Row "Angle deg" in Extrude: walls lean inward (a cone from a circle, a pyramid stump from a path).
- Revolve (T): a closed outline of lines is turned a full turn around the vertical line through the sketch origin.
- Kernel block 3: cones (revolve, draft angle, round chamfer with hyperbola edges).
- `open-m20-example.bat` builds the set with chamfers.

### Changed
- Limits: the chamfer circle must lie inside the face; revolve and chamfer on faces of other directions are refused.

## 0.0.8 - 2026-12-20

### Added
- Delete (right click, or the Delete key) for a part, assembly or plane.
- Undo (Z) takes back the last command of the whole project.
- Under every part its sketches are listed in the tree; double click a sketch row to edit it.
- In a sketch, drag a line (its whole outline goes with it) or a circle with Select (V); with snap on the way is rounded to the grid.
- Log file `cadaster-log.txt` of every click, key, menu line and command; the run before is kept as `cadaster-log-old.txt`.
- Logo: the isometric C as vector, window icon, ico file.

### Changed
- The program starts empty (no cube).
- Cone tools prepared behind the feature `cones`.

## 0.0.7 - 2026-12-20

### Added
- Add and cut on faces; Extrude panel with an arrow.
- Measure (M).
- Hover highlight and tooltips on ribbon buttons.
- M20 bolt example `examples\m20-bolt-set.txt`.

### Docs
- Specification of kernel boss and pocket.

## 0.0.6 - 2026-12-20

### Added
- Helper lines: parallel, square or at an angle to a line through a point.
- Switches for the grid and the snap; a held key suspends the snap.

### Docs
- Three research reports on common practice in other CAD programs.

## 0.0.5 - 2026-12-20

### Added
- First version of the kernel, the sketch solver and the program: sketches on planes, extrude, a new part on a selected flat face, a tree of assemblies, parts and planes, a ribbon, STEP export, one settings file.

### Docs
- License: the CADaster authors.
