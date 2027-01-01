# CADaster commands

Version 0.0.35 (every command is written as name value pairs, see "How a command is written"). Every action of the mouse is a text command. The same commands are written to `project.cadaster`, can be run with `cadaster --run "cmd; cmd"` (from a script, from a file with `--open file.txt`) and are the tools of the MCP server (`cad_command`, `cad_help`).

Every example below was run with the release binary (`cadaster --run "..."` in an empty folder) and answered without `!`. A command that fails changes nothing and says why (the answer starts with `!`).

## Basics

- A project is a tree of rows. A row is one of three kinds of OBJECTS: an assembly, a part, a sketch (or an instance of a part). They are independent: each is moved, hidden and deleted by itself, and nothing is hidden by the program, only by you. Every row has a NAME. In a command a name with spaces goes in double quotes: `activate row "Bolt M8x30.1"`.
- One sketch is OPEN: drawing commands go into it (none is open: drawing starts a new sketch on XY). A sketch IS its plane; there are no rows for planes. Units: mm and degrees. Sketch coordinates are `x y` in the plane of the sketch.
- One part is ACTIVE: the commands that change a part go to it. A PULL (`extrude`, `make`, `revolve`, `helix`, `conecut`, `sheet.plate`, `sheet.profile`) turns the open sketch into a part or changes one; which one: see "Which part a pull goes into". The part keeps a frozen copy of the outline as its history. The sketch stays as it is and stays shown: editing, moving or deleting it later never changes the part.
- A new project is empty.
- The name and the numbers of a row are two things. `Part.3` is the name `Part` and the number 3. A COPY is an object of its own and takes the next free number: a copy of `Leg.1` is `Leg.2`. The SECOND number says which instance of that part it is: the instances of `Leg.1` are `Leg.1.1`, `Leg.1.2`. The flat pattern of `Leg.2` is `Leg flat.2` when that is free, else the next free number. A standard part gets a number at once: `bolt size M8 length 30` makes `Bolt M8x30.1`. Use `list` to see the exact names.
- A name you give (`part name`, `assembly name`, `sketch ... name`, `rename ... to`, `step.open ... name`, the `name` of a standard part) also gets a number (since 0.0.51): `part name "Wall hook"` makes `Wall hook.1`, the next one is `Wall hook.2`. A name that ends in a dot and a number (`Bracket.7`) stays as it is when it is free; when it is taken it gets the next free number (`Bracket.8`). The setting `names.number` decides: `always` (default), or `on_clash`: the name stays as you gave it and a number is added only when it is taken. Command: `set names.number on_clash`. The rows below the first one of an opened STEP assembly keep the names of the file.
- The number may be left out in a command: `row "Wall hook"` is `Wall hook.1` when no other row is called `Wall hook.<number>`. When several are (a copy `Wall hook.2` or an instance `Wall hook.1.1` counts too), the command is refused and lists them. The members of an array do not count: `row Pin` is the first one, which the array repeats.
- The log keeps the name a row got: `part name "Wall hook.1" exact_name`. The word `exact_name` means: this name and no other, whatever the setting says; so a project gives the same names on every computer. Typed, it gives one row a name without a number: `part name Base exact_name`.
- A name cannot have a double quote in it: `rename row "Part.1" to say "hi"` is refused and the refusal shows the right form.
- A typical start (run): `part name Plate; rect from 0 0 to 60 40; circle at 30 20 radius 5; extrude height 10; sketch cut on 1 face top; circle at 10 10 radius 3; extrude height 4 cut`

## How a command is written

The FIRST word is the operation; everything after it is NAME VALUE pairs in any order: `extrude height 250 angle 5` is the same as `extrude angle 5 height 250`; `name=value` (no space) is the same as `name value`: `extrude height=250`. Points are written as a name and two values: `rect from 0 -200 to 2000 200`. A few names are flags without a value (`cut`, `add`, `flip`, `thick`, `pt`, `off`, `propose`).

EVERY name is optional: what is not given takes the standard value for that case, taking the given names into account (`extrude` alone pulls the default height of the settings; `sheet.plate thickness 4` takes the radius and k of the sheet table for 4 mm). The answer of the command says which values it filled in: `(by default: height 40)`. The project log keeps the command with every value written out, so a replay does not depend on settings. Only where no sensible value can exist (the points of a rectangle) the command is refused and names what is missing. A name given twice, a name the command does not know, or a missing value is refused in plain words with the list of the names of that command and an example.

The old form with bare numbers (`rect 0 0 10 10`, `extrude 250`) is NOT accepted any more; the refusal shows the new form of the same line (`It is: rect from 0 0 to 10 10`).

Commands of an add-on carry its name: `sheet.plate`, `sheet.box`. A bare `sheet`, or an unknown `sheet.xyz`, does nothing and lists the operations of the add-on. Core commands (`rect`, `extrude`, `bolt`, ...) have no prefix.

A command that only MEASURES and changes nothing starts with `measure`: `measure angle`, `measure distance`, `measure edgefaces` (see "Measuring"). So a bare word such as `angle` stays free for what changes the model. Listings (`list`, `edges`, `regions`, `profiles.cutlist`, `sheet.clashes`) keep their names.

ACTIVE and SELECTED are two different things. The ACTIVE part is the one that is worked on (shown in the tree by its mark; the open sketch has a mark too). The SELECTED rows are what the person picked in the tree (click, Shift+click for several) or in the picture. `select row "A" "B"` and `select off` do the same in a script; `activate row <row>` makes a part active.

- Commands that act ON existing rows (`hide`, `show`, `rename`, `delete`, `copy`, `instance`, `move`, `cut`, `fuse`, `common`, `combine`, `mirror`, `lay`, `material`, `color`, `standard`, `threadform`, `fix`, `join`, `place`, `turn`, `sheet.flat`, `sheet.box` (its `part`), `step`, `stl`) take the row by `row <name>`. Left out, they act on the SELECTED rows, all of them, and the answer says so (`(by default: the selected rows "A", "B")`). A line over several rows is ONE step of the log (`hide row "A" "B"`), so one undo gives all of them back. Nothing selected and no row named: the command is refused (`! hide: nothing is selected ...`); the active part is never a default for these. `rename`, `step`, `stl`, `sheet.flat` and `sheet.box` work on exactly one row (several selected: refused). `cut`, `fuse` and `common` change the first selected row; the tool is named by `by` or `with`. `delete` with a selection deletes it; `undo` brings it back.
- The sketch words and the pulls (`extrude`, `make`, `revolve`, `helix`, `conecut`, `sheet.plate`, `sheet.profile`) work on the OPEN sketch; the commands that change a part (`thread`, `hole`, `edit`, `sheet.flange`, ...) on the ACTIVE part, whatever is selected.

A row name with a space is written in double quotes, or without quotes when it is the last words of the name (`show row Wall hook`); several rows: quote each (`row "Leg 1" "Leg 2"`).

The same rule for the second and third names: `rename row A to B`, `move row A to Frame` (or `to root`), `cut row A by B`, `fuse row A with B`, `join row A mark M to B to_mark N`, `fix row Bolt on Plate mark M`. In the log a name is quoted only when it has a space.

In a form, `<x>` is a value you give, `[x]` is optional, `a|b` is one of the words.

## Magic numbers (since 0.0.96)
- `set numbers.geometry.<class>.<meaning>.<place> <value>` puts another value into the table of the magic numbers of the geometry (thresholds: equal, zero, parallel, when an iteration stops, guards), for example `set numbers.geometry.length.contact.boolean_close 2e-5`. Without a value the command says the value, its unit, the starting value, what it is for and where it is read. All names are on the page Numbers of the settings window and in `settings/settings-numbers-geometry.lua`. Since 0.0.97 the table also holds sample, step and retry counts and inner mesh chords; a count of 0 or a very large one can refuse sound bodies or make a command run very long. One tolerance of a joint is often several entries, one for each stage that reads it. A value is a number of 0 or more. Typed in the window it is written into the file; a script (`--run`, a macro of a test) keeps it for its run only. It counts for what is made after it.

## The precision of zero, and the numbers a model was built with (since 0.0.99)
- `precision <mm> [row <part> ...]` gives models their precision of zero (the selected rows when none is named) and builds them again with it. Two places nearer together than it are ONE place for `cut`, `fuse`, `common` and for pulls that add or cut; what is farther apart stays apart. 0.00001 when nothing is said; from 0.000001 to 0.001. Finer is refused: edges on round and free-form walls lie up to 0.000001 mm off them.
- `precision new <mm>`: models made from now on. `precision between coarser|finer|part`: which one counts where two models with different precisions meet (coarser). `precision` alone: what every model has, and how many gaps were closed in it. Settings for new projects: `model.precision_zero`, `boolean.zero_between`.
- The answer says what was closed: `4 places up to 5.0e-6 mm apart were taken as one (precision of zero 0.00001 mm)`. Two bodies that stand a hair apart and are not joined are refused with their distance.
- Entries of the geometry table that follow from it say so (`from the precision of zero x 1`). Such an entry can still be set by hand; then it no longer follows.
- **A project remembers its numbers.** Each just before the first command that was run with it: `precision new 0.0001`, `set numbers.geometry.length.same_point.geom_tol 2e-7` (`... default`: the starting value again). In a project file these lines count for its models only; the numbers of the program and other projects do not change. A project file without them is built with the starting values, also when the program has others. The head of the file says the precision of every model as notes. Opening says how many numbers a file brings and which. A name that this version does not know is left out, and said; its line stays in the file.
- What cannot be joined at any precision: bodies that would hang together only along a line or at a point; walls that run nearly in each other over a stretch; bodies with round walls that overlap in a flat strip of 1.1 to 2 times the precision (as before); a twisted vase with its mirror image when an arc of the outline is split exactly at the peak of a lobe or has its middle on the axis.

Example (run): `precision new 0.0001; rect from 0 0 to 10 10; extrude height 10; sketch xy; rect from 10.00005 0 to 20 10; extrude height 10; fuse row Part.1 with Part.2; precision`

## Numbers of the interface (since 0.0.98)
- `set numbers.gui.<area>.<name> <value>` puts another number into the table of the interface (waiting times, pick distances, sizes of panels, rows, menus, ribbon and drag arrows), for example `set numbers.gui.panel.width 320` or `set numbers.gui.handle.held_colour 0xff8800`. Without a value the command says the value, its unit, the starting value and what it does. A value outside the range of the number is refused. Page Interface numbers of the settings window; file `settings/settings-numbers-gui.lua`. As with the other numbers, a script keeps it for its run only.

## Project and files

The project is written to `project.cadaster` next to the program after every command (one command per line). Files, the settings window and the ribbon are used with the mouse; the commands of this group work on the whole project.

| Form | What it does |
|---|---|
| `undo` | takes back the last command of the project (several times: one more step back each time; no words after it); `! nothing to undo` at the start. When the project cannot be made again without its last line, the undo is refused and nothing is changed |
| `refused` | lists the lines of the project file that were refused when it was opened, and why (since 0.0.60; see below) |
| `save file <name>.cdf\|.cdg` | writes the project as a file (since 0.0.72; interface, not logged). The kind follows the ending: `.cdf` the formula (the text of `project.cadaster`), `.cdg` the full file: formula, bodies, picture ([spec-file-formats.md](spec-file-formats.md)); `.cadaster` for older programs. No ending: the setting `files.default_kind` (`cdf`). A name without a folder goes into the folder `projects` beside the program. A file of that name is written over. A preview of an open panel is closed first |
| `open file <name>` | opens `.cdf`, `.cdg`, `.cadaster`, `.txt`. An empty project is replaced; to one that holds something the file is ADDED (since 0.0.81; setting `files.open_into`): one entry `file.add` of the log with the lines of the file behind it, each after `\| ` (written by the program, not typed; [spec-file-formats.md](spec-file-formats.md)), one `undo` takes it away. With `replace` it takes the place of the open project, which is kept as `project-old.cadaster`. A name without a folder is looked for in `projects`, `examples`, then where the program was started; the ending may be left out |
| `files associate on\|off` | Windows: a double click on `.cdf` and `.cdg` opens THIS program file, for the user who is logged in (`HKEY_CURRENT_USER\Software\Classes`). `off` takes away what `on` wrote, and gives an ending back to the program that had it before. The same as the first line of the page Program of the settings window. On other systems it only says that it is for Windows |
| `picture file <x.png> [row A B ...] [size 1024] [view corner\|front\|back\|left\|right\|top\|bottom]` | one PNG picture of the named rows, else of the selected ones, else of all shown parts: white ground, grey shading, no interface (not a picture of the window: that is `shot`). One part stands as its STL would (`stl.pose`), several at their places; the up axis of the project is up. A name with blanks in quotes, `.png` is added. Not a step of the project. Settings `picture.*` |
| `picture atlas file <x.png> [rows A B ...] [columns 12] [names on\|off] [scale one\|each] [size 430] [view ...]` | many parts in a grid, in the order given or of the tree (instances only when named or selected), all at one scale (`each`: every part fills its cell), the name under each. `size` is the height of one cell; its width is 250/430 of that. An assembly stands for the parts in it, a cell each |
| `files.thumbnails on\|off\|state\|check` | Windows: the explorer shows the pictures of `.cdg` files. `on` registers `cadaster_thumbs.dll`, which must lie beside the program, for the user who is logged in (`HKEY_CURRENT_USER\Software\Classes`); `off` takes away what `on` wrote; `check` says every key and whether the module is there. Each writes a line into `work\start.log`. The same as the second line of the page Program of the settings window. Not tried on Windows ([thumbnails-test.md](thumbnails-test.md)) |
| `list` | the tree as text: names, kinds, volumes, the history of every part |
| `detail [holes on\|off] [sinks on\|off] [chamfer <mm>]` | switches of the program (not steps of the project), any of the three in any order (`detail holes=off sinks=off`): `holes`: negative bodies cut their holes or not; `sinks`: the same for countersinks and counterbores; `chamfer`: a chamfer of this width on every hole edge, 0 to 10. Without a name it only says the state |

| `step.open file "<path>" [as part\|assembly] [name <text>]` | opens a STEP file (since 0.0.47). `as`: `part` when the file holds one solid, else `assembly` (`as part` with several solids is refused); `name`: the name of the file. The log keeps `file "imports/<checksum>-<name>"`, the project's own copy, so a replay does not depend on the original. A path that is not absolute is looked for in the current folder, beside the program and in `import-step`. Always quote a path. A file that cannot be read exactly is refused whole and changes nothing |

**A mesh to model over** (since 0.0.97). `stl.open` shows an STL file as a REFERENCE: a row of its own that is no part. It cannot be cut, joined, repeated, exported or worked on; hide, move, turn, rename, copy, delete work.

| Form | What it does |
|---|---|
| `stl.open file "<path>" [name <text>] [scale <factor>]` | binary or text STL, in mm; `scale 25.4`: a file in inches. The project keeps the PATH only, neither the file nor its triangles. Setting `mesh.path`: `relative` (default) keeps it as seen from the folder of the project file when the mesh lies there or below, else the whole path; `full` always the whole path; `name` only the name of the file. The file is looked for by the kept path, then beside the project file, then in the folder `import-stl` beside the program. When a project is opened and the file is not there, the row stands without triangles (`list` says so) and all else is as it was |
| `mesh.section [row <mesh>]` | where the plane of the open sketch cuts the mesh, drawn into the sketch as closed outlines (`row` left out: the only mesh that is shown) |
| `... fit arcs\|lines\|spline` | `arcs` (default): lines, arcs and circles; `lines`: lines only; `spline`: curves between the sharp corners. Setting `mesh.fit` |
| `... within <mm>` | how far an element may pass the points of the section (default 0.02, setting `mesh.within_mm`). The answer says the largest distance there is |
| `... least <mm>`, `... near <x> <y>`, `... aux` | leaves out outlines smaller than this; only the outline nearest to a point of the sketch; drawn as auxiliary lines |

The corners of an STL file lie on the surface it was made from, its flat pieces beside it: a round hole comes back as a circle with its own radius. The log keeps the elements that were found in the line itself, behind `as`, with the mesh, `fit` and `within` they came from: the line runs again without the file. A plane that lies in a flat face of the mesh gives the border of that face. Outlines that do not close (the mesh has gaps) are drawn open and the answer says so.

**A closed mesh becomes a part** (since 0.0.99 pre 1). `mesh.recognise` makes a real part of a closed STL mesh: every flat region of it, however many triangles it has, is ONE flat face with as many sides as it has and with its holes; the edges are the straight lines where two regions meet. Faces can be selected, cuts, fillets, STEP work as on any part. A round wall stays facetted for now: a cylinder of 64 sides has 64 narrow faces.

| Form | What it does |
|---|---|
| `mesh.recognise [row <mesh>]` | a mesh that is shown (`stl.open`) becomes a new part in the same place; left out: the selected mesh, else the only one that is shown. The mesh row stays as the reference and is hidden (`show row` brings it back) |
| `mesh.recognise file "<path>" [scale <factor>]` | straight from a file, without a row for the mesh; looked for as `stl.open` does |
| `... kinds flat` | what is looked for. Only `flat` for now; setting `recognise.kinds` |
| `... angle <deg>`, `... within <mm>` | triangles are one face when their directions differ by no more than the angle (0.1, setting `recognise.angle_deg`) and their corners lie no farther than this from the plane (0.001, setting `recognise.within_mm`). A file with few digits needs a larger `within`. Regions of a finely curved wall that would not fit together are taken again more strictly |
| `... shell <n>\|all` | a mesh with several separate bodies: this one (1 is the largest), or a part of each. Left out: refused, the answer says how many there are; setting `recognise.several` `refuse` (default) or `all` |
| `... name <text>` | the name of the part; else that of the mesh or the file with the next number |
| `mesh.holes [row <mesh> \| file "<path>"]` | a question: what keeps a mesh from becoming a part, one line for each place: `hole 1: 14 sides, size 20 10 0, at 3 4 5`, sides that more than two triangles use, triangles that run the wrong way round, triangles without area, places where the mesh runs through itself |

**What is refused**, with the place: a mesh that is not closed, a side of more than two triangles, neighbours that run opposite ways round, triangles without area that no neighbour takes up, a mesh that runs through itself or touches itself, a hollow outside the body. Such a mesh must be put right first. Corners closer than the digits of the file can tell are one point; triangles without a height go into their neighbours; a mesh that is inside out is turned, and the answer says so. The finished body is proved before it is taken: closed, no face through another one, the volume of the mesh.

**The STL file is not needed again.** The log keeps the body itself in the line, behind `as`, with the mesh, `kinds`, `angle` and `within` it came from; a project or a part in a file of its own can be passed on alone. A body of 20 faces takes about 500 letters, one of 100000 faces about 5 MB. The line keeps only the name of the file, not its folder. Example `recognised.cdf`.

**A file with lines that are refused** (since 0.0.60). Opening goes on after a refused line. The line stays in the project at its place, marked: `# refused: fillet radius 50 edge 3 ## <why> ## then ...`. It is not run, and `undo` never takes it away. What was built on it waits too and is marked as well: later steps of the same part, lines that name a row that is not there. The part itself stands as it was before the refused line; its place, colour and name still change. Other parts are read as always and keep their names and numbers (the words after `then` hold the numbers free). The message at opening says WHAT IS SHOWN IS UNFINISHED, how many lines were refused and the first one with its reason; `refused` lists them. `cadaster --open file --run ...` says it on the error output and ends with exit code 1 (since 0.0.99). To try a line again, take the mark, and everything from the first `##` on, away in the file with a text editor. For the working project the file as it was is kept as `project.cadaster.unreadable-1` (the next free number).

**A `.cdg` file opens without building** (since 0.0.72). Its bodies are left aside and the project is built from the formula in it when the file is cut off or damaged, when its bodies belong to another formula, when a version before 0.0.76 or another fork of the program wrote it, or when the settings `model.chord_...`, `detail...`, `model.fillet_tolerance` are not those it was made with; the note then says `built anew from the formula in it: <why>`. A file whose formula is damaged is refused, the open project stays. **Since 0.0.87** the version of the program does not count: files of 0.0.76 and later are read with the bodies they hold (the note names the version that made them), files with gears too.

**While a project is built** (since 0.0.87; a `.cdf`, a full file whose bodies do not serve, the working project without its copy) the window is there: the status line says `building cover.cdf: command 31 of 73, helix, 6 s`, finished parts appear, the view can be turned, moved and zoomed. **Esc** stops it: the project that was open before is there again. Everything else waits until it is over; commands of a language model are answered then. A file that is ADDED to an open project is still read while the window stands.

**A file that is no project** (another format, no text, not one line that can be run) is not opened and the open project stays as it was. At the start of the program such a `project.cadaster` is not written over: it gets the name `project.cadaster.unreadable-1`.

Why `step.open`: `step` writes a STEP file, `step.open` reads one, so the two stand together; a bare `open` or `import` would not say which kind of file. It is the only core word with a dot (all others belong to an add-on). In a script without `files` no copy is written: the file stays in memory for this run (undo works), and a log taken from such a run names a copy that does not exist.

A part that was read has no outline of its own: with no sketch open `extrude`, `revolve` ... are refused. A sketch on a face of it (`sketch add origin ... normal ...`, or a double click on a flat face) changes it; that is step 2 of its history. `conecut` is refused on read parts.

Example (run, in a folder with `plate.step`): `step.open file "plate.step" name Plate; list; mirror plane yz row Plate; step file out.step row Plate`

Example (run): `part name A; rect from 0 0 to 10 10; extrude height 5; list; detail holes off; detail sinks off chamfer 0.5; detail; undo`

## CADaster Code (.cdc) (0.0.99)

A `.cdc` is a program in Lua 5.4 that builds a project. Its commands are those of this file in another writing: `space:verb { name = value, ... }`, a call with ONE table of names. The language on one page: `cadaster --commands card`; all commands: `cadaster --commands`; one space or one command with all its names: `cadaster --commands body`, `cadaster --commands body:extrude`; which command stands for which line of this file: `cadaster --commands table`. The full description: [spec-cdc.md](spec-cdc.md).

| Word | What it does |
|---|---|
| `cadaster --open plate.cdc [--param name=value]... [--run "commands"]` | runs the code; `print` goes to the output; the exit code is 1 after an error. `--param` as often as wanted |
| `open file plate.cdc` | the same in the program: the result takes the place of the open project |
| `ui code.panel`, `ui code.again` | the panel Code; the file is read and run again |
| `param:set { name = value }` | another value for a parameter of the code that made the open project: it runs again |
| `params.name = 5` (in the code) | declares a parameter with its value; numbers, texts, true and false |
| `run("part.cdf")`, `run("leg.cdc", { length = 80 })`, `run("motor.step")`, `run("boat.stl")` (in the code) | another file, from the folder of the code; gives a handle or a list of them, of a `.cdc` what it returns |
| `measure volume [row <name>]...` | the volume of parts, mm3 (new; `measure:volume` in a code) |

What comes back: a command that makes something returns a handle (`plate`, used as `row = plate`; `plate.name` is its label), a list of handles for several; a step of a part is a handle too and stands for its part where a row is asked for. A question returns numbers: `measure:volume`, `distance`, `angle`, `lean`, `compare` one number; `size` a list of three; `box` `{min, max, size, middle}`; `radius` `{outside, inside}`; `body:edges` a list of `{id, kind, side, length, from, to, center, radius, between}`; every other command the words of its answer. Behind the first value always the words: `local d, words = measure:distance { ... }`.

Settings: `code.keep_on_error` off, `code.steps` 100 (million), `code.seconds` 300, `code.memory_mb` 256, `code.write_anywhere` off, `code.reload` on.

Example (run): [examples/code/1-plate-with-holes.cdc](../examples/code/1-plate-with-holes.cdc) with `--param holes=7 --param length=140`.

## Tree and rows

| Form | What it does |
|---|---|
| `part [name <text>]` | a new EMPTY part (`Part.<n>` when `name` is left out). It is the active one, and the next body pulled from a sketch goes into it. Not needed for a pull: that makes a part by itself |
| `assembly [name <text>]` | a new assembly; new parts go into it (`Assembly.<n>` when left out) |
| `activate row <row>` | a part: makes it ACTIVE (the commands that change a part act on it) and closes the open sketch; a sketch: OPENS it (the active part stays active); an assembly: new parts go into it |
| `activate row <instance>` | (since 0.0.85) the instance itself is the active row: what is done is done to its model and shows on all instances; a sketch on its face, and a sketch that is pulled into it, is taken where it stands. The log adds the word `as_instance`; a line of an older file lacks it and means the part of the instance |
| `activate root` | new parts go to the top level (`root` is a flag) |
| `select row <row> [<row> ...]` | SELECTS rows, as a click in the tree does (several: quote each name); `select off` empties the selection. Not a step of the model: not logged, not undone. The commands on existing rows act on the selection |
| `rename [row <row>] to <new name>` | changes the name (a number is added, see `names.number` above); `to` has no default |
| `delete row <row>` | (what an array repeats: see "Arrays and negative bodies") deletes the row, with all that lies in it (an assembly: its rows; a part: the sketches in its folder); instances of a deleted part go with it. A sketch that a part was made of can be deleted, the part stays; the other way round too |
| `hide [row <row>]` / `show [row <row>]` | hides or shows a row (and what lies in it) |
| `eye sketches on\|off [row <row>]` | the folder "Sketches" of a part or an assembly: hides or shows all sketches in it; each sketch keeps its own eye (`hide`, `show`) |
| `move [row <row>] to <assembly>` / `move [row <row>] to root` | puts a row into an assembly or to the top level; `to` has no default. The row, and all that lies in it, stays where it is in space, also when the assembly was moved or turned: only the place it has inside the assembly is worked out anew. From then on it moves and turns with the assembly |
| `move [row <sketch>] to <part>` | a sketch goes into a part too. In a part and in an assembly sketches stand in a folder "Sketches", which is there while a sketch is in it. The sketch stays where it is in space, and from then on it moves and turns with what holds it; it is still a sketch of its own, the part does not change with it |
| `copy [row <row>] [sketches]` | a part (or a sketch) of its own; no tie to the first; it is not made active (it is the newest row). It takes the next free number: `Leg.1` gives `Leg.2`. Sketches in the folder of a part are copied with it only with the word `sketches` (into the folder of the copy, as sketches of their own: `Sketch.1` gives `Sketch.2`) |
| `copy [row <assembly>] [parts instances\|copies] [sketches]` | an assembly with all that lies in it: a new assembly with the same tree (`Frame.1` gives `Frame.2`). `parts instances` (when left out): every part in it is an instance of the part it was copied from. `parts copies`: every part is an own copy; an instance stays an instance, of the copied part when its part lies in the assembly, else of the part it had. `sketches`: the sketches in it come along (those in a part only when the part is an own copy, an instance holds no sketches) |
| `copy [row <assembly>] [parts instances] own "<row>" ["<row>" ...] [sketches]` | the rows after `own` become own copies, everything else instances. An assembly there means everything in it; an instance that is named there becomes a part of its own. A row that does not lie in the copied assembly is refused |
| `instance [row <row>]` | the same part once more; it follows every change of the part (`Leg.1` gives `Leg.1.1`). A sketch has no instances: copy it. An assembly has none for now: the nearest thing is `copy row <assembly> parts instances` (a changed part shows in both, a row added later does not) |
| `own [row <row> ...] [sketches] [name <text>]` | (since 0.0.85) an instance becomes a part of its own: a copy of the model with its whole history, in the same place, no tie to the others any more. Material, density, strength, coating, article and colour stay; the parts list counts it apart. Its name: the next free number (`Plate.1.1` gives `Plate.2`), or `name` (one row only); a row that was renamed keeps its name. `sketches`: the sketches in the folder of the part are copied into it. An assembly: every instance in it. Several rows: each a part of its own. A tool that cuts the part (`cut`, `negative`) gets an instance at the new part, so the cut stays; a tool that is an array is refused. A bolt becomes an ordinary part. A member of an array is refused (`array ... apart`) |
| `place [row <row> ...] [dx <mm>] [dy <mm>] [dz <mm>]` | moves rows by a step in space (at least one of dx, dy, dz; 0 for those left out; the selected rows when `row` is left out) |
| `turn [row <row> ...] [axis x\|y\|z] angle <deg> [center <x> <y> <z>]` | turns rows around an axis of space through the center (axis z, center 0 0 0 and the selected rows when left out) |

A new copy or instance lies exactly on the original until it is placed. In a copied assembly `fix`, `join`, `cut`, `fuse` and `common` between rows of the assembly hold between their copies; `fix` and `join` to a row outside are left out, so that the copy can be moved.

Example (run) of `own` and of a pull through instances: `part name Plate; rect from -100 -100 to 100 100; extrude height 10; sketch cut on 1 face top; circle at 0 0 radius 25; instance row Plate.1; place dx 20 row Plate.1.1; select row "Plate.1" "Plate.1.1"; extrude height 10 cut; own row Plate.1.1; list`

Example (run) of `move` and `copy`: `part name Leg; rect from 0 0 to 10 10; extrude height 50; move row Sketch.1 to Leg; assembly name Frame; place row Frame dx 100; turn row Frame axis z angle 30; move row Leg to Frame; instance row Leg; copy row Leg.1 sketches; copy row Frame; place row Frame.2 dy 200; copy row Frame.1 parts copies sketches; copy row Frame.1 parts instances own "Leg.1"; list`

Example (run): `assembly name Frame; part name Leg; rect from 0 0 to 10 10; extrude height 50; copy row Leg; instance row Leg.1; place dx 20 dy 0 dz 0 row Leg.2; turn row Leg.1.1 axis z angle 90 center 0 0 0; hide row Leg.1; show row Leg.1; move row Leg.1 to root; move row Leg.1 to Frame; activate root; activate row Leg.1; select row Leg.1; rename to Post; delete row Post; list`

Example (run) of `select` and of the default rows: `part name A; rect from 0 0 to 10 10; extrude height 5; part name B; rect from 20 0 to 30 10; extrude height 5; select row "A" "B"; hide; show; select row A; copy; select off; hide row B; show row B`

Example (run) of the base sketches and a plane of its own: `sketch xz name Front; rect from 0 0 to 20 20; extrude height 3; sketch yz; circle at 0 0 radius 4; extrude height 6; sketch origin 0 0 10 normal 0 0 1 name Top; rect from 0 0 to 20 20; extrude height 3; list`

## Sketch

| Form | What it does |
|---|---|
| `rect from <x> <y> to <x> <y>` | a rectangle (closed outline) by two opposite corners |
| `rect x <x> y <y> width <w> height <h>` | the same by the corner and the size (width and height may be negative) |
| `poly points <x> <y> <x> <y> ...` | a closed outline through these points |
| `poly point <x> <y> point <x> <y> ...` | the same, one `point` per corner |
| `poly points <x> <y> ... arc <x> <y> around <x> <y> [left\|right] points ...` | an outline with ARCS: `arc` goes on from the last point to the new one, on the circle `around` the center. `left`: the arc turns left (counter-clockwise), `right`: clockwise; left out: the shorter way (half a circle needs the word). Arcs and points may alternate; an arc that ends in the first point closes the outline. See "Arcs" |
| `ngon [at <x> <y>] [sides <n>] across <mm> [turn <deg>]` | a regular polygon; `ngon at 0 0 sides 6 across 30 turn 30` is a hexagon 30 across flats. Left out: at 0 0, sides 6, turn 0 |
| `circle [at <x> <y>] radius <mm>` | a circle; at 0 0 when left out |
| `circle [at <x> <y>] diameter <mm>` | the same by the diameter |
| `spline points <x> <y> <x> <y> ... [start_angle <deg>\|start_along line <n>] [end_angle <deg>\|end_along line <n>] [closed] [spacing chord\|centripetal]` | a smooth curve THROUGH the points (3 or more; 2 with a direction at an end). `spline control <x> <y> ...`: 4, 7, 10 ... control points of cubic pieces |
| `ellipse [at <x> <y>] radii <a> <b> [angle <deg>] [from_angle <deg> to_angle <deg>]` | an ellipse; with both angles an arc of it, counter-clockwise. The two are directions from the center, counted from the first radius |
| `parabola vertex <x> <y> focus <x> <y> height <mm> [half both\|right\|left]` | a parabola up to a height above its vertex; or `from <mm> to <mm>`: two distances from the axis (right above 0). Or by three points: `parabola through <x> <y> <x> <y> <x> <y> [angle 90]`, angle = the direction its axis opens to |
| `conic from <x> <y> to <x> <y> apex <x> <y> [rho 0.5]` | a conic arc: apex = where the tangents of both ends meet; rho 0.5 a parabola, below an ellipse, above a hyperbola |
| `chain points <x> <y> <x> <y> ...` | an OPEN chain of lines: the profile of a bent sheet |
| `line from <x> <y> to <x> <y>` | one straight line (an open chain of two points) |
| `aux at <x> <y> dir <dx> <dy>` | a helper line through a point in a direction: endless, not part of the body, drawn dash-dot. Helper lines are numbered from 0 in the order they were made (`list` shows them) |
| `aux helper <n> off` | takes helper line n away; the later ones are numbered one lower |
| `aux line <n> [off]`, `aux lines <n>,<n>-<n> [off]` | makes drawn lines AUXILIARY (`off`: real again); see "Auxiliary things" |
| `aux circle <n> [off\|center]`, `aux circles <n>,<n> [off\|center]` | the same for circles; `aux line <n> center` makes a center line |
| `aux mode on\|off` | the DRAWING MODE: what the next drawn things are. A switch of the program like `select`: not logged, not undone. In the mode `rect`, `line`, `poly`, `ngon`, `circle`, `chain`, `spline`, `ellipse`, `parabola`, `conic` get the flag `aux` (the log keeps it) |
| `len line <n> length <mm>` | OLD PROJECTS ONLY (since 0.0.103 nothing in the window leads to it: a drawn line is changed by shifts, `movepiece`). Sets the length of a line (lines count from 0 in drawing order) |
| `dia circle <n> diameter <mm>` | sets the diameter of a circle (circles count from 0) |
| `moveline line <n> by <dx> <dy>` | moves a line with its whole outline |
| `moveline line <n> [dx <mm>] [dy <mm>]` | the same by the two shifts (0 for the one left out) |
| `movecircle circle <n> by <dx> <dy>` | moves a circle |
| `movecircle circle <n> [dx <mm>] [dy <mm>]` | the same by the two shifts |
| `clear` | empties the open sketch (it has no names); refused when none is open |
| `edit sketch <n>` | chooses step n of the history of the active part (from 1). With no sketch open, a pull then changes the numbers of that step (`activate row A; edit sketch 1; extrude height 20`); `sketch` has no default |
| `sketch xy\|xz\|yz [name <text>]` | a new sketch on a plane at the origin; it is a row of the tree at the top level and the open one (`Sketch.<n>` when `name` is left out; xy when the plane is left out). `newsketch [name <text>]` is the same as `sketch xy` |
| `sketch origin <x> <y> <z> [x_axis <x> <y> <z>] [y_axis <x> <y> <z>] [normal <x> <y> <z>] [name <text>]` | a new sketch on a plane of its own; axes left out are worked out (see "Axes of a plane" below) |
| `sketch [add] on <n> [face top] [name <text>]` | a new sketch on a face of the ACTIVE part: the top of what step n of its history made. What is pulled from it is added to that part (add and top when left out) |
| `sketch cut on <n> [face top\|floor\|bottom] [name <text>]` | the same, and a pull cuts into that part: `top` (end of an added pull), `floor` (bottom of a cut), `bottom` (under the first body) |
| `sketch add\|cut origin <x> <y> <z> [x_axis ...] [y_axis ...] [normal ...] [name <text>]` | the same on a plane given in the coordinates of the active part |
| `mark name <name> at <x> <y>` | a named point in the open sketch; `mark name <name> off` removes it (see "Marks, fix, join") |

**Axes of a plane** (since 0.0.74). x cross y is always the normal; lengths do not count. What is left out is worked out by one rule: the normal is x cross y (with one axis alone: Z of the world without its part along that axis, or Y when the axis is Z; with nothing: Z); x is y cross normal (with the normal alone: X of the world laid into the plane, or Y when the normal is X); y is normal cross x. So `normal 0 -1 0` gives x `1 0 0`, y `0 0 1`. The answer and the log say the axes. Axes that are given are squared up when they are less than 0.0001 (a cosine, 0.006 degrees) off, else refused with the angle between them; a left-handed set is refused.

**A pull on a face does what its words say, or is refused** (since 0.0.74). Every outline or region of `extrude ... cut` must take material away, every one of `add` must add some; else the line is refused with the place of the outline and nothing changes. An outline may touch the edge of the face or reach over it (setting `sketch.over_edge`); the plane of the sketch must hold a flat face of the part that looks the same way.

**Auxiliary things.** `rect`, `line`, `poly`, `ngon`, `circle`, `chain`, `spline`, `ellipse`, `parabola`, `conic` take the flag word `aux` at the end (`line from 0 0 to 10 0 aux`): everything they draw is auxiliary. The flag belongs to the line or circle (kept with it, replayed from the log, so undo keeps it). An auxiliary thing is drawn with SHORT DASHES (setting `sketch.aux_pattern`, default `6 4`, in screen pixels, the same at every zoom; colour `helper_line`, thin; the endless helper lines too). ISO 128 has no line type for construction geometry; its dash-dot line is the center line, so a second state exists: `aux line 3 center`, the word `center` after a drawing command (`line from 20 -5 to 20 25 center`), drawn dash-dot (`sketch.center_pattern`, default `12 3 2 3`). A center line is like an auxiliary line never part of an outline; `aux line 3 on` turns it auxiliary, `aux line 3 off` real. `revolve` still turns around the fixed line x = 0 (the axis from a center line is NOT built yet) and can be snapped to, dimensioned (`len`, `dia`) and moved like a real one, but it is NEVER part of an outline: no body, no hole, no sheet side, no revolve or helix profile. A closed chain with one auxiliary line is no outline any more (the extrude is refused: `line 2 is auxiliary`); an auxiliary circle makes no hole; an auxiliary diagonal inside a rectangle changes nothing; of an open chain (sheet.profile) the first run of real lines is taken. Numbers never shift: lines and circles are numbered from 0 in the order they were drawn, auxiliary ones included, and turning the flag on or off changes no number (`len line 3`, `moveline line 3`, the sides of `sheet.flange side N`, which count the sides of the outline). Turning a side of the outline auxiliary does not change a part that was made of it before; the next pull is refused with the reason. `list` names the auxiliary lines and circles and the helper lines of the open sketch.

In the window: the Auxiliary button of the Sketch tab (key `keys.auxiliary`, X): with lines or circles selected (click; Shift+click adds or takes out) it makes them auxiliary, or real again when all of them are already auxiliary; with nothing selected it switches the drawing mode (the button is lit while the mode is on).

**Arcs.** An arc is a side of a `poly` outline like a line: it has a number among the lines (`moveline`, `aux line`), the window writes its radius (`R2`), and `revolve`, `extrude`, `make`, `sheet.plate` and the regions take the outline. It is kept as its two ends and its ANGLE: when a changed size moves an end, the arc keeps the angle and its radius follows; `len` on an arc is refused. Both ends must be equally far from the center (to 2e-6 mm: write six decimals or more), else the command is refused and says both distances. The log always holds `left` or `right`. An arc has no command of its own because only a closed outline uses it: `chain` and `line` stay straight. The other way to arcs, whole circles cut by lines, is under "Regions".

Example (run) of arcs: `part name Slot; poly points 0 0 20 0 arc 20 10 around 20 5 left points 0 10 arc 0 0 around 0 5 left; extrude height 3; len line 0 length 30`

**Curves** (since 0.0.92). A spline, ellipse, parabola or conic is a line of the sketch like an arc: it has numbers among the lines (one for every piece), its ends meet other lines, and `extrude`, `revolve`, `make`, `regions`, fillets and chamfers take it. It is kept as it is, not as a chain of short lines: a parabola turned round its axis is a true paraboloid, also in the STEP file. As sides of one outline:

| side of `poly`, behind `points ...` | |
|---|---|
| `spline <x> <y> ... [smooth start\|end\|both] [start_angle <deg>] [end_angle <deg>] [spacing ..]` | from the last point through these. `smooth`: without a corner out of the side before (start), into the side after it (end) |
| `parabola <x> <y> apex <x> <y>` | a parabola to that point |
| `conic <x> <y> apex <x> <y> rho <r>` | a conic arc to that point |
| `ellipse <x> <y> around <x> <y> radii <a> <b> [angle <deg>] [left\|right]` | an arc of the ellipse with that center; `left` = counter-clockwise; needed only for half an ellipse. The end must lie on the ellipse to 2e-6 mm (else the answer names the nearest point) |

A tangent join: `smooth` in a poly, `start_along line <n>` or `start_angle <deg>` for a spline drawn alone. The spline is of degree 3 with even curvature in its points; without a direction its ends are free. `spacing chord` (default) counts the way between two points by its length, `centripetal` by the root of it: calmer where points lie very unevenly.

A curve drawn alone that closes an area together with other lines: `regions` lists the areas, the pull names them. In the window: Sketch tab, group Draw, Spline (click the points, Enter ends, a click on the first point closes); the arrow of the group opens the panel Curves with ellipse, arc, parabola and conic by numbers.

Not (refused, with the reason): a wall over a curve cannot lean or twist, nor lie on a helix; `len` on a curve; a spline that makes a loop; a pull whose wall runs exactly along a curved wall of the body. The wall over a whole ellipse or a closed spline is two faces.

Example (run) of curves: `part name A; sketch xz; poly points 0 0 parabola 21.9089023 40 apex 10.95445115 0 points 0 40; revolve; part name B; sketch xy; poly points 60 -20 100 -20 spline 124 -8 110 10 120 26 smooth start points 60 26; extrude height 8; list`

An outline inside a larger one becomes a hole when extruded. The origin and axes of a sketch made with `on` are those of the outline of step n. On the `bottom` of a body the second sketch number runs the other way: a hole 10 mm from the near edge is `circle at 10 -10 radius 3`. A sketch on a face is free like every other: it can be moved away or deleted, the part stays.

Example (run) of `aux`: `part name A; rect from 0 0 to 40 20; line from 0 0 to 40 20 aux; circle at 20 10 radius 4 aux; aux line 2; aux line 2 off; aux at 0 0 dir 1 1; aux helper 0 off; extrude height 10; list`

Example (run): `rect from 0 0 to 50 30; len line 0 length 60; moveline line 0 by 5 5; aux at 0 0 dir 1 1; circle at 10 10 radius 2; dia circle 0 diameter 6; movecircle circle 0 by 1 1; poly points 5 5 8 5 8 8; ngon at 40 15 sides 6 across 8 turn 0; chain points 0 0 0 20 30 20; clear`

Example (run) of `sketch`, `move`, `eye`: `rect from 0 0 to 40 40; extrude height 10; sketch add on 1 face top; rect from 5 5 to 15 15; extrude height 5 add; sketch cut on 1 face top; circle at 30 20 radius 4; extrude height 3 cut; move row Sketch.1 to Part; move row Sketch.2 to Part; eye sketches off row Part; eye sketches on row Part; hide row Sketch.1; sketch cut on 1 face bottom; circle at 10 -10 radius 3; extrude height 5 cut`

## Extrude, revolve, helix

| Form | What it does |
|---|---|
| `extrude [height <mm>] [add\|cut] [angle <deg>] [twist <deg>]` | pulls the open sketch straight (the default height of the settings when left out); for a sketch that lies on no face a height below 0 goes to the other side. `add` or `cut` for a sketch on a face: add material or cut that deep. `angle`: a draft angle, the walls lean inward. `twist`: not on a face, the outline turns evenly by that angle while it is pulled (a helical gear); not together with `angle` |
| `extrude ... add\|cut row <row> ["<row>" ...]`, also `revolve add\|cut` and `conecut` | (since 0.0.85) through which rows the open sketch is pulled: each gets the step where it lies. An instance: its MODEL gets the step at that place, so every instance shows it. Two instances of one model: two steps, one undo. All or nothing. Left out: the selected rows (an assembly: the parts in it; an array is refused), else the active row when it is another place of the part the sketch lies on or the sketch lies on no part, else the part the sketch lies on. Rows at which it would be the same place of the model once more are left out, and the answer says so. The log writes the rows out |
| `extrude ... lean_line <line> <deg> [<line> <deg> ...]` | (since 0.0.78) single sides lean by an angle of their own: pairs of the number of a line (as `regions` and `list` count them, from 0) and its degrees, + inwards like `angle`, - outwards. A line that is not named has the lean of `angle` (0 when left out). For a new body, `add` and `cut`, with `outline`, `run` and `regions` |
| `extrude ... reach_line <line> <mm> [<line> <mm> ...]` | the same, said by how far the side has gone inwards at the FULL height (below 0: outwards). For what degrees cannot hit: a side that reaches exactly the opposite one closes the body to a line |
| `extrude ... lean_circle <circle> <deg> ...`, `reach_circle <circle> <mm> ...` | the same for circles, whole or a piece of one between lines |
| `revolve` | a sketch that lies on no face: the closed outline is turned a full turn around the vertical line x = 0 of the sketch. A line gives a flat face, a cylinder or a cone, an arc a torus, or a piece of a ball when its center lies on that line; a circle beside the line gives a ring |
| `helix pitch <mm> turns <n>` | a sketch that lies on no face: the closed outline, to the right of the line x = 0, goes round that line and climbs the pitch per turn (a thread ridge, a spring); pitch below 0: left hand; the outline must be lower than the pitch |
| `revolve cut\|add [regions\|outline\|hole\|run ...]` | the open free sketch turned around its line x = 0 is cut out of the ACTIVE part, or joined to it (a groove in a shaft, a collar); the axis is that of the sketch, wherever the part stands (since 0.0.77) |
| `conecut [angle <deg>]` | the cone cut (until 0.0.65 this was `chamfer` without edges, the round chamfer): sketch on a face with ONE circle: everything outside the cone through that circle is cut away (30 degrees when left out: bolt heads and nuts) |

A cut as deep as the material, or deeper, goes right through (since 0.0.77; before it was refused): the button Through in the Extrude panel, or a height that is large enough. A sketch on a SIDE face of a part may be pulled too, add or cut (since 0.0.77).

### Loft (a body through sketches)

`loft` makes ONE solid through the closed outlines of two or more sketches, each on its own plane: a boat's hull through its stations, a hood from a rectangle to a circle.

| command | what it does |
|---|---|
| `loft through <sketch> <sketch> ...` | a new part (or the empty active part gets its body). The order is the one in which the body goes through the sketches. Without `through`: the selected sketches, in the order of the selection |
| `... smooth\|ruled` | what lies between: `smooth` (default) = even walls through all sections, one wall from the first to the last; `ruled` = straight from each section to the next, with edges at every section. Setting `loft.between` |
| `... match corners\|length` | which point goes to which: `corners` (default) = a corner goes to the corner of the next section that lies alike; `length` = one pair, and from there the length round the outline. Setting `loft.match` |
| `... tie <x> <y> <x> <y> ...` | these points belong together: one point on each sketch, in the numbers of that sketch, in the order of `through`. Any number of ties |
| `loft row <part> add through ...`, `loft row <part> cut through ...` | the same body joined to a part or cut out of it: a step of the part (`row` left out: the active part) |

**The sections** need one closed outline each, of lines, arcs, splines and conics, with any number of sides; the planes need not be parallel. A corner without a partner in the next section goes to the place that lies between its neighbours in the same proportion; where two corners are equally near to one (a flat keel that runs out into a sharp one) none of them is taken, so that a symmetric body stays symmetric. Every corner of every section gives an edge along the body. Where a line runs smoothly into an arc or a curve there is no edge.

**How exact.** Where every section has one line, arc or curve in a wall, the wall holds it exactly. Where lines, arcs and curves face each other the wall follows them within 0.00000001 mm; the answer says how many walls that are. Flat walls are planes; with straight walls between circles about one axis cylinders and cones. What lies BETWEEN the sections of a smooth loft is the choice of the program (a curve with even curvature): more sections say more.

The body is free of its sketches: after a change of a sketch, undo the loft and make it again. It stands in the project where the sketches are; its own coordinates are those of the place new parts go to, not those of the first sketch. A hole in it: `sketch origin ...` and a pull with `cut anywhere`, or a second loft with `cut`.

In the window: the arrow of the button Extrude (tabs Sketch and Model; in the button set `direct`: Pull), "Loft through sketches": a panel with the modes Selected, New part, Add, Cut. Select the sketches in the tree one after the other (Ctrl+click), then the mode Selected and OK. Ties by the command only.

Refused, with the sketch and the reason: an outline with a hole in it, several outlines in one sketch; a section whose plane runs along the way to the next one; sections in an order that runs back; walls that would run through each other (sections too close together, turned too far, or a wrong pair of corners: `tie` them, or `ruled`). Not built: ending in a point, guide curves, a direction at the ends, a loft closed in itself.

Example (run) of loft: `sketch xy name A; rect from -20 -20 to 20 20; sketch origin 0 0 30 name B; circle radius 8; loft through A B; list`

### Sweep (an outline carried along a path)

`sweep` carries the closed outline of one sketch (holes in it: a pipe) along a path: a lip round a hull, a frame round a window, a rail, a bent tube.

| command | what it does |
|---|---|
| `sweep profile <sketch> along <sketch>` | the path: the lines, arcs, curves and circles of the second sketch that are no helpers, in any order; they must make one line from end to end, open or closed. A new part (or the empty active part gets its body) |
| `... along edge <n> [<n> ...] of <part>` | along edges of a part, by the numbers that `edges` lists |
| `... along near <x> <y> <z> [near ...] of <part>` | along the edge nearest to a point, in the coordinates of the part |
| `... along face <n> [hole <k>] of <part>`, `... along face near <x> <y> <z> [hole <k>] of <part>` | along the outer outline of a face, or of its k-th hole |
| `... chain on\|off` | `on` (default): an edge takes those along that it runs on into smoothly |
| `... seat drawn\|zero` | `drawn` (default): the profile stands where it was drawn, on a plane that the path goes through squarely. `zero`: the zero point of its sketch runs along the path, its X to the right of the path, its Y up. Setting `sweep.seat` |
| `... keep square\|upright` | `square` (default): square to the path. `upright`: the profile stays upright while the path climbs. Setting `sweep.keep` |
| `... up <x> <y> <z>` | which way is up (left out: the up axis of the project); for a flat path only which of its two sides |
| `... round <mm>` | the corners between two lines of the path are made round first (a bent pipe) |
| `sweep row <part> add\|cut profile ...` | the same body joined to a part or cut out of it: a step of the part (`row` left out: the active part) |

**Which way.** A closed path runs counter-clockwise seen from above, whatever way it was drawn: the right side of the path, the X of `seat zero`, is OUTSIDE. An open path runs as its first line was drawn.

**Flat paths** keep the profile square to them. Along lines and arcs the walls are exact planes, cylinders, cones and tori. Sharp corners are joined as a mitre: both walls end where they meet, also between a line and a curve.

**Paths in space.** `square` turns the profile as little as it can and needs a path without sharp corners. `upright` takes sharp corners too: the section stands upright, square to the path as it is seen from above. That is the way for a lip round a deck that climbs to the bow.

Walls along curves follow the true ones within 0.00000002 mm; the answer says how many. The body is free of its sketches and edges: after a change undo the sweep and make it again.

In the window: the arrow of the button Extrude (tabs Sketch and Model; in the button set `direct`: Pull), "Sweep along a path": a panel with the modes Along a sketch, Along edges, Round a face.

Refused, with the place and the reason: a path that branches or does not hang together; a bend whose radius is smaller than the profile reaches on its inside; a piece of the path between two corners shorter than the profile is wide; a path that turns back on itself; a sharp corner of a path in space with `square`; a path that climbs nearly straight up with `upright`; a closed path for a profile with a hole; a body that would run through itself; screw lines (the edge of a thread) as a path.

Example (run) of sweep: `sketch xy name Path; poly points 0 0 60 0 arc 60 40 around 60 20 left points 0 40; sketch xy name Bar; rect from -2 -1 to 2 1; sweep profile Bar along Path seat zero; list`

### Which part a pull goes into

1. The sketch was made on a face of a part (`sketch add|cut ...`, a double click on a face): the pull changes THAT part, whichever part is active.
2. Else, when the active part is still empty (made with `part`): the body goes into it.
3. Else a NEW part is made, in the active assembly or at the top level: for a straight `extrude` (and `make`) one part for every separate outline, for all others one part.

The part that was made or changed is the active one after that (of several, the last). The sketch stays open. What is SELECTED plays no role. With no sketch open a pull changes the numbers of the step of the active part that was made last (or chosen with `edit sketch <n>`).

Example (run) of `extrude`: `part name A; rect from 0 0 to 20 20; extrude height 10 angle 5`

### Sides that lean each by their own angle (since 0.0.78)

A line of the outline carries a flat wall, an arc or a circle a cone (upright: a cylinder). At every height the outline is where NEIGHBOURING sides meet. Where a side has no length left it is gone, and its neighbours go on together. Where nothing is left the body ends, in a ridge or a point, and the answer says so: `the sides meet at height 10, below the 25 asked for`. Such a pull has no flat top to sketch on. A hole gets wider where the material gets narrower, as with `angle`; the walls on the border of a face stand upright unless their line is named. Two leans for one side are refused.

The step keeps the numbers. To change one: `activate row A; edit sketch 2; extrude height 12 add reach_line 0 18 lean_line 3 -18.1`. The line says ALL of the pull again, as it does for `angle`; a lean it does not say any more is gone, and the answer names it. In the window: see "Lean of single sides" in GUIDE.txt.

Refused, with the line, the height and the place: a wall of 89 degrees or more; two lines in one straight line, or a line that touches an arc, with different leans (they would come apart; a round corner needs the lean of its two lines); a line and an arc that do not reach each other any more; an arc whose radius is used up; sides that run into each other though they are no neighbours, as when a notch cuts through the plate (the outline would fall into two: not built); a lean for a line that this pull does not take. Not together with `twist`. `make` has no such words: `extrude` makes one part of one outline with them.

Example (run) of a gable roof: `rect from 0 0 to 40 20; extrude height 10 lean_line 0 45 2 45` (4000 mm3, 5 faces)

Example (run) of the dovetail boss: `poly points 8 0 20 0 20 20 12 20; extrude height 12 reach_line 0 20 lean_line 3 -18.100509558` (1280 mm3, its top is a line). `examples/dovetail-both-faces.cdf` is the whole joint: a block and four such pulls, and the matching part with a gap.

Example (run) of a line and an arc: `circle at 0 0 radius 10; chain points 8 -20 8 20; extrude height 3 regions at -1 0 lean_line 0 10 lean_circle 0 35`

Example (run) of `extrude` with `twist`: `part name A; rect from -10 -10 to 10 10; extrude height 20 twist 30`

Example (run) of a negative height: `part name A; rect from 0 0 to 20 20; extrude height -10`

Example (run) of `revolve`: `part name A; poly points 5 0 8 0 8 3 5 3; revolve`

Example (run) of `revolve` with an arc (a button with a rounded edge): `part name Button; poly points 0 0 5 0 5 4 arc 3 6 around 3 4 points 0 6; revolve`

Refused by `revolve`, in words: an outline or an arc that reaches over the line x = 0 (the round face would cut itself); an outline that touches that line other than with one straight side on it; an arc that runs out along it.

Example (run) of `helix`: `part name A; poly points 5 0 6 0 6 1 5 1; helix pitch 3 turns 4`

Example (run) of `conecut`: `part name A; rect from 0 0 to 40 40; extrude height 10; sketch cut on 1 face top; circle at 20 20 radius 18; conecut angle 30`


## Deleting faces

Takes faces out of the ACTIVE part (since 0.0.83). It is a step of the part like a fillet and works on every body, also one read from a STEP file. The faces round the gap grow, each on its own surface, until they close it. Only the named faces go; one thing goes with them: a narrower hole in a floor that is deleted.

| command | what it does |
|---|---|
| `delete face <id> [<id> ...]` | deletes these faces. The numbers are those of the body the steps of the part make (as `edges` shows them). Groups that do not touch each other are done in one step |
| `delete face near <x> <y> <z>` | the face nearest to a point in the coordinates of the part; `near` may stand several times |
| `delete face edge <id>` | the fillet or chamfer that this edge borders. A sharp edge between two faces is refused: it is no thing of its own |

The hole of a counterbore: the counterbore stays as a pocket. The hole of a countersink: the cone closes in its tip; refused when the tip would come out on the other side. A floor: its walls go on to the next floor, or right through. Refused, and the part stays as it was: the faces round the gap do not meet (one side of a box, one wall of a pocket), something is in the way (the answer names the place), the body would fall into pieces, a free-form face or edge would have to grow.

A ledge, the strip between two bodies that stand on each other (since 0.0.94): the walls above and below it grow on their own surfaces until they meet in a new edge; flat walls and cones, strips down to 0.005 mm, any number of them in one line, in any order. The command takes exactly the faces it names. In the window, with `set delete.takes_whole_band on` (the default), Delete and Scissors take all pieces of the same ledge round the body, name them all in the line of the log and say so; `off`: only what is selected. Refused: walls with the same lean (`... do not meet when they grow: their surfaces run beside each other, 0.498 apart`) and walls that would meet only past the end of one of them (`... are 0.5 apart at (0, -15.625, 10), and they would meet only 14.2 mm from there, but ... ends after 10.07`). Where something larger can go, a refusal ends with it: `What can be deleted: faces 6 to 10 together (a pocket of 5 faces)`; it was tried before it is named.

Example: `rect from 0 0 to 40 30; extrude height 10; fillet radius 3 edge 7; delete face near 0.9 15 9.1`

Example (run) of a ledge of 0.5 mm between two slabs: `rect from -20 -15 to 20 15; extrude height 10 angle 5; sketch add on 1 face top; rect from -18.625 -13.625 to 18.625 13.625; extrude height 10 add angle 20; delete face near 0 -13.8 10`. `examples/hull-without-ledges.cdf`: eight slabs, seven ledges in one line.

## Moving faces (since 0.0.88)

Moves faces of a part; the faces round them grow or shrink, each on its own surface, until they meet again. A step of the part like `delete face`, on every body, also one read from a STEP file.

| command | what it does |
|---|---|
| `move face <id> [<id> ...] by <dx> <dy> <dz>` | moves these faces by a way in mm, in the coordinates of the part. The names of the faces are those of `delete face`: numbers, `near <x> <y> <z>`, `edge <id>` |
| `... row "<part>"` | whose faces: an instance stands for its model. Left out: the selected row, else the active part; the log always has it. Which part is active stays as it was |
| `... with_before` | written by the window when one drag moved parts and faces: `undo` takes the line before it back too |

What a move means: a FLAT face is an offset by the part of the way along its normal (within its own plane nothing would change: refused); the wall of a HOLE or PIN goes to another place, its radius stays (along its own axis nothing would change: refused); a FILLET, ball or ring travels as it is; all faces of a pocket, rib or pin together: the whole thing travels. Refused, and the part stays as it was: a face beside it would be used up or turned over, an outline would run over another one, the hole would leave its face, the face would run into another part of the body, a face runs smoothly into one that does not go along (the answer names it: move both), free-form and screw faces, all faces of the body (move the part).

Example (run): `rect from 0 0 to 60 40; circle at 20 20 radius 4; extrude height 10; move face near 30 30 10 by 0 0 5; move face near 24 20 5 by 10 0 0`

## Pulls that lie anywhere (since 0.0.88)

`extrude height <mm> add|cut anywhere [row "<part>" ...]`: the piece stands where the open sketch lies, whatever is there; the height counts along the normal of the sketch, minus is against it. Without the word a sketch must lie on a flat face, `add` grows out of it and `cut` goes into it. The window writes it when that is not enough. An outline beside the material does nothing; refused when none of them does anything. Not for the first body of a part.

Example (run): `rect from 0 0 to 60 40; extrude height 10; sketch origin 0 0 -5 normal 0 0 1; circle at 20 20 radius 3; circle at 40 20 radius 3; extrude height 30 cut anywhere row "Part.1"`

## By points and directions (since 0.0.99 pre 1)

| Form | What it does |
|---|---|
| `sketch [add\|cut] at <x> <y> <z> direction <x> <y> <z> [name <text>]` | a new sketch square to a direction through a point; `towards <x> <y> <z>` instead of `direction`: looking to that point. The log keeps it as `sketch origin ... x_axis ... y_axis ... normal ...`. The axis of the project that lies nearest to the plane is laid into it: X or Y of the sketch is horizontal, vertical or frontal, Y points up. Setting `sketch.direction_axes horizontal`: X is always horizontal |
| `cylinder from <x> <y> <z> to <x> <y> <z> diameter <mm> [inner <mm>] [name <text>]` | a rod, with `inner` a tube, as a new part (`Cylinder.1`, `Tube.1`). It makes a sketch at the first point and a pull to the second, ordinary rows after that |
| `negative hole diameter <mm> [depth <mm>\|through] at <x> <y> <z> direction\|towards <x> <y> <z> ... [of <part>]` | the hole of "Arrays and negative bodies", said by the way it goes instead of the normal of its mouth. With `towards` and no depth it is as deep as it is to that point. It begins square to its direction: on a slanted face let it begin a little outside |

Example (run): `rect from 0 0 to 40 30; extrude height 20; negative hole diameter 4 at 0 15 10 towards 40 15 10 of Part.1; cylinder from 0 50 0 to 30 50 40 diameter 10 inner 6 name Rail; sketch at 10 0 60 direction 1 0 1; circle at 0 0 radius 3; extrude height 5`

## Fillets (since 0.0.58)

A fillet rounds edges of the ACTIVE part. It is a step of the part with numbers of its own: which edges, and the radius. The body under it stays what it was; the fillet can be changed or taken away later, and the steps after it are made again.

| Form | What it does |
|---|---|
| `fillet radius <mm> edge <id> [<id> ...] [edge <id> ...]` | rounds these edges with one radius. An outer edge loses material, an inner one gains it |
| `fillet radius <mm> between <face> <face>` | every edge between the two faces. A face is `<step> top`, `<step> floor` (of a cut), `<step> bottom`, `<step> side <line>` (the wall over that line of the sketch of the step), `<step> circle <circle>` (the round wall over that circle), or `face <id>` as `edges` shows it. Steps count from 1 and are 1 when left out, lines and circles from 0 |
| `fillet radius <mm> near <x> <y> <z>` | the nearest edge that can take a fillet, to a point in the coordinates of the part (as `edges` shows them). The answer says when the point is not on the edge |
| (corners, since 0.0.98) | edges that meet in a corner can be named together (the four on top of a block): the round is mitred there. With `chain on` a chain is followed over corners up to 10 degrees, and edges too short for the radius are gone over. The answer says so. Outer edges, straight or arcs, with one common face; the same for `chamfer size` with one size |
| `... chain on\|off` | `on` (when left out): an edge that runs on smoothly into others (a line into its arc: the rim of a slot, the outline of a plate with round corners) takes them all along; the answer names them. `off`: only the edges that are named, and all of a chain must be named, else the fillet is refused. The word is always written into the project line |
| `... tolerance <mm>` | the largest distance of a free-form round face from the true one (above 0, up to 0.01). Left out: the setting `model.fillet_tolerance` (0.000001). Faces that are cylinders and tori are exact. Written into the project line when it is not 0.000001 |
| `fillet change step <n> [radius <mm>] [edge ...\|between ...\|near ...] [chain on\|off] [tolerance <mm>]` | another radius or other edges for the fillet of step n; what is not named stays (`chain` is `on` again when edges are named without it). Numbers of edges are those of the body before that step (`edges step <n>`) |
| `fillet remove step <n>` | takes the fillet away. The step keeps its place and the other steps their numbers; `fillet change step <n> radius <mm>` puts it back |
| `edges [near <x> <y> <z>] [step <n>]` | the edges of the active part: number, kind, length, the two faces, outer or inner (or `smooth: nothing to round`), ends, and the edges that go together with it. `near`: the 10 nearest to a point. `step`: of the body before that step. A question: not written into the project |

The three ways can be mixed in one line. `edge`, `between` and `near` may stand several times.

What takes a fillet (since 0.0.62): any edge (line, arc, circle, ellipse, spline) between any two faces that meet in a corner (flat, cylinder, cone, ball, torus, free form), outer or inner; its ends may lie in round faces. Not: smooth edges (the faces run into each other, there is nothing to round), edges on screw faces (a thread, a twisted pull), and edges that meet in a corner without running on smoothly: a rounded corner, where three fillets meet, comes later. Two steps often do it: first the upright edges, then the rim over them, which then is one smooth chain.

In the panel every edge has its row (`7: 40` a line of 40 mm, `D8` a circle, `arc R5`, `ellipse 12.6`, `spline 30`); smooth edges are left out. `7 +3:` means that three more edges go together with edge 7: a tick on one ticks them all. The command then names one of them.

Which name to take: `edge` is for the moment and for a program that has just read `edges`; `between` is the one that lives longest, it is looked up anew every time the part is made; `near` is for a person with coordinates at hand and is settled once. When an earlier step changes, an `edge` or `near` fillet stays on its edge as long as the part has the same edges in the same order, or the edge has not moved. Else the change is refused and says which step stands in the way. It is never laid on another edge in silence.

A fillet never spoils what it lies on: the part is always made from its steps (a part read from STEP: from the copy of its file), so a removed fillet gives the very same body as before, with the same numbers of faces and edges, and a changed radius the same as a fresh fillet. Later steps (a hole, another fillet) stay.

A step after the fillet that stood on the face, sketch or edge a change takes away is not repaired: the change is refused, nothing is changed, and the message names the step. Edges made by OTHER parts (`cut`, `fuse`, the holes of bolts) are not listed and take no fillet or chamfer: those come after all steps of the part. A cut made with a sketch on a face is a step, its edges can be rounded.

What works on a part with fillets (each tried; a refusal changes nothing and says why):

| Command | On a part with fillets |
|---|---|
| `sketch add`, `sketch cut` on a flat face, `extrude` | works; of an outline that reaches over the round face a cut takes what lies in the material (since 0.0.74) |
| `cut`, `fuse`, `common` with another part | work, also across the round face of a straight edge. Refused where a flat face of the other part lies in the plane of a face beside the fillet or exactly 2 radii under it (the kernel counts a fillet as its whole circle: move it by 0.01 mm), and across the round face of a filleted rim or hole mouth |
| holes of bolts, `hole` | work through flat faces, also beside or behind a fillet. A hole that meets the round face is not cut, the list says NOT cut |
| `fasteners.thread` | works |
| another `fillet`, a `chamfer` on edges | work, also on edges that end in the round face of a fillet or run on over it |
| `conecut` | refused after a fillet or a chamfer: make it first, or take `chamfer size ...` on the edge |
| `copy`, `instance`, `mirror`, `place`, `turn`, sections, STEP, STL | work |

Speed: straight edges cost almost nothing. Many round rims in one step are slow for now: 5 rims 0.8 s, 10 rims 3 s, 20 rims 18 s; one step for each rim is faster (20 rims 5 s). It is paid again each time an earlier step changes and when the project is opened. Holes of bolts in a part with many round faces cost about half a second each time a bolt is moved.

Example (run): `rect from 0 0 to 40 30; extrude height 20; edges; fillet radius 5 between 1 top 1 side 0; fillet change step 2 radius 4; fillet remove step 2`

Example (run) of a chain: `rect from 0 0 to 60 40; extrude height 20; sketch cut on 1 face top; poly points 20 10 40 10 arc 40 20 around 40 15 left points 20 20 arc 20 10 around 20 15 left; extrude height 8 cut; fillet radius 1 between 1 top 2 side 0`. A whole model with every kind of fillet: `examples/bearing-block.cdf`.

Example (run) of a rim: `rect from 0 0 to 40 30; extrude height 20; sketch add on 1 face top; circle at 20 15 radius 8; extrude height 10; fillet radius 2 between 2 top 2 circle 0`

## Chamfers on edges (since 0.0.65)

A chamfer cuts edges of the ACTIVE part off flat. It is a step of the part like a fillet and follows the same rules: how edges are named (`edge`, `between`, `near`), smooth runs taken along (`chain`), `tolerance`, the list `edges`, change, removal, later steps: see "Fillets". A `chamfer` needs a size and edges and goes to the active part, whatever sketch is open. The cone through the circle of a sketch is another command: `conecut` (see above).

| Form | What it does |
|---|---|
| `chamfer size <mm> edge ...\|between ...\|near ...` | the same distance along both faces, measured from the edge |
| `chamfer size <mm> size2 <mm> edge ...` | two distances: `size` along the first face, `size2` along the second one |
| `chamfer size <mm> angle <deg> edge ...` | a distance along the first face, and the angle between that face and the chamfer (45 at a square corner is the same as two equal distances) |
| `... flip on\|off` | `on`: the two faces change places |
| `... chain on\|off`, `... tolerance <mm>` | as for a fillet; `chain` is always written into a line that names edges, the tolerance when it is not 0.000001 |
| `chamfer change step <n> [size <mm> [size2 <mm>\|angle <deg>]] [flip on\|off] [edge ...\|between ...\|near ...] [chain on\|off] [tolerance <mm>]` | other numbers or edges for the chamfer of step n. The sizes are one thing: `size 3` alone makes two equal distances again. What is not named stays |
| `chamfer remove step <n>` | takes the chamfer away: exactly the body of before. The step keeps its place, `chamfer change step <n> size <mm>` puts it back |

Which face is the first: with `between` the one named first (`chamfer size 3 size2 1 between 1 top 1 side 0`: 3 mm on the top), else the one the row of the edge names first. The answer says which face got what. On a smooth run the edge named first decides, the others follow on the same side.

Distances are measured along the face: on a round face along its bend. Straight edges between flat faces give a flat face, the rims of round holes and bosses a cone, both exact; the rest a free-form face within the tolerance.

Not (each is refused in words, nothing changes): a size that does not fit (the answer names one that does); edges that meet in a corner (round the upright edges with `fillet` first, then chamfer the rim over them: one smooth run); the border of a fillet and other smooth edges; screw faces; for now a run whose wall changes while the edge leans, such as the rim of a slanted roof over a round corner (a fillet can do that).

A fillet and a chamfer can stand on one part in any order, also where one ends in the other or runs over it. In the ribbon: Model > Chamfer (key D); the cone cut (`conecut`) is in its corner menu and in the menu of a flat face.

Example (run): `rect from 0 0 to 40 30; extrude height 20; chamfer size 2 between 1 top 1 side 0; chamfer change step 2 size 5 angle 30; chamfer change step 2 flip on; chamfer remove step 2`

Example (run) of a rim over round corners: `rect from 0 0 to 40 30; extrude height 20; fillet radius 5 between 1 side 0 1 side 1; chamfer size 2 between 1 top 1 side 0`. A whole part: `examples/chamfered-plate.cdf`.

## Hollow parts and offsets (since 0.0.98)

| Form | What it does |
|---|---|
| `shell [row <part>] thickness <mm> [open near <x> <y> <z>\|open face <n>]... [side in\|out]` | the part becomes hollow. `open`: this face gets no wall (repeat it for more); none: closed all round. `side in` (default, setting `shell.side`): the outside stays; `out`: the inside stays. Corners are as sharp on the other side of the wall; a round or narrow chamfer that is too small for the thickness vanishes there. The wall is measured before it is taken: nowhere thinner than asked. Refused with the place: free-form or twisted walls, a round between an open face and the wall, no room for the thickness |
| `offset distance <mm> [side around\|out\|in\|left\|right] [corners round\|sharp] [line <n>]... [circle <n>]... [source keep\|aux]` | in the open sketch: the line beside drawn ones. `around` (default when a chain is open): both sides with round ends, what crosses or touches is one outline; `out`, `in` (default `out` when all are closed): beside every closed outline; `left`, `right`: seen along the line as it was drawn. `line 3`: only what hangs together with line 3. `corners sharp`: the two sides of an outer corner go on until they meet (up to 4 times the distance). `source aux`: what it was made from becomes auxiliary (default with `around`). Settings `offset.corners` |

Beside a segment runs a segment, beside an arc an arc about the same center; an arc too small for the distance on its inner side has no line there and its neighbours meet. Splines and ellipses are refused. The log keeps what was found behind `as`, and before it what it came from.

Example (run): `rect from 0 0 to 40 20; extrude height 15; shell thickness 2 open near 20 10 15; sketch origin 0 0 30; chain points 0 0 10 12 20 0; line from 4 5 to 16 5; offset distance 1; extrude new height 2`

## Text in a sketch (since 0.0.99 pre 1)

| Form | What it does |
|---|---|
| `text "<text>" [at <x> <y>] [height <mm>] [stroke <mm>] [spacing <mm>] [align left\|center\|right] [angle <deg>] [form outline\|lines]` | writes a text into the open sketch (none open: a new one on XY). `height` (10): of a capital letter, from middle line to middle line of its strokes; `stroke`: how wide they are (setting `text.stroke`, 0.125 of the height); `spacing`: between the outlines of two letters (setting `text.spacing`, 0.15 of the height); `at` (0 0): where the first line of the text stands, its left end, middle or right end by `align`; `\n` in the text begins a new line, 1.7 heights lower. `form lines`: only the middle lines, open |

The font is the program's own and has strokes of lines and arcs, no polygons: Latin and Cyrillic letters, ÄÖÜäöüß, digits, signs. A letter it does not have is refused by name. The log keeps the text and its sizes, and behind `as` the elements that were drawn; they are ordinary after that.

On a face the letters are pulled with `add` or `cut`, straight or with `angle`; as a new body every separate piece becomes a part of its own (the dot of an i too). Where the two walls of a stroke meet below the height the pull ends in a ridge (`the sides meet at height ...`).

Example (run): `rect from 0 0 to 60 20; extrude height 4; sketch add on 1 face top; text "Rg8 Жю" at 30 6 height 9 stroke 1.4 align center; extrude height 1 add angle 20`

## Measuring (since 0.0.64, under the word `measure` since 0.0.66)

`measure` is a question: nothing changes, it is not logged and not undone. The tools Angle (key I) and Measure (key M) send the same lines. The view draws what was measured last: an angle until the model changes, a distance until Esc.

The words of 0.0.64 (`angle ...`, `angle edgefaces`, `angle off`) are refused, and the answer shows the line of now.

| Form | What it does |
|---|---|
| `measure angle edge <id> [at <x> <y> <z>]` | an edge of the active part between its two faces: through the material (box 90, inner corner 270) and from outside, outer or inner. A curved edge: at its middle, or at the place nearest to the point (in space); when the angle varies, also the smallest and largest |
| `measure angle face <face> face <face>` | two flat faces: through the material at their common edge, else as seen from the line where their planes meet; and between the normals (the directions out of the faces). A face is its number or a word of `fillet`: `1 top`, `1 side 0`, `1 circle 0` |
| `measure angle face <id>` | a cone alone: half and full angle |
| `measure angle face <id> face <id>` (round faces) | between the axes (0 to 90); round and flat: between the axis and the plane |
| `measure angle edge <id> edge <id>` | two straight edges, seen from where they meet (0 to 180), the other way, and with a sign as the view shows it when they lie in one plane |
| `measure angle edge <id> face <id>` | between line and plane (0 to 90) |
| `measure angle line <n> line <n>` | two lines of the open sketch, the sign about its normal |
| `measure angle point <x> <y> <z> point <x> <y> <z> point <x> <y> <z>` | three points of space, the second is the vertex |
| `... <id> "<row>"`, `row "<row>"` | things of other rows, as the parts stand: `measure angle face 3 "A.1" face 5 "B.1"` |
| `measure edgefaces [row "<row>"] [thickness <mm>]` | the faces across the thickness of a sheet with their angle to the main surface, slanted ones first; square is 90 within `sheet.square_tolerance_deg` (1e-9 degrees; 0 = only exactly 90), the answer names the tolerance. `thickness`: for a body that was not made as a sheet |
| `measure distance edge <id> face <face>` | from the middle of the edge (the center of a circle) square to a flat face, in mm, rounded to 3 decimals |
| `measure distance <thing> <thing>` | (since 0.0.97) the SMALLEST distance and its two places. A thing: `point <x> <y> <z>`, `edge <id> ["<row>"]`, `face <face> ["<row>"]`, `row "<part or mesh>"`. One `edge` and one `face` need the word `nearest` (else the line above is meant). To a flat face also the distance square to its plane; between parallel flat faces from plane to plane. 0: they touch or run through each other |
| `measure box [row <name>]... [all]` | (since 0.0.97) the box round a part or a mesh along x, y, z: from, to, size, middle; several rows or `all` that is shown: one box |
| `measure compare row <a> with <b> [within <mm>] [points <n>]` | (since 0.0.97) how far the surfaces of two parts or meshes lie off each other where they stand, both ways: the farthest place outside and inside, the mean, how much of the area is farther off than `within` (default 0.1). Looked at in `points` places spread over the area (20000) and in every corner of the triangles |
| `measure lean [row <part>] [up x\|y\|z]` | the largest lean of the walls from the vertical, and where: see "Vases" |
| `measure face <face> ["<row>"]` | what a face is, in one line: what MADE it and the numbers that step holds (`fillet, radius 3 (step 2)`, `chamfer, size 1 (step 2)`, `hole, diameter 6 (step 1: pull, height 10)`, `... thread M8 x 1.25`, `vase "Tulip.1" ...`, `bend, radius 10 ...`, `cut, depth 4, lean 5 deg (step 2)`), then what it is as a surface: flat (area, normal), cylinder (D, R, length), cone (half angle, radii, length), ball, torus (main radius, minor radius), screw face (pitch, radii), free-form (box size). A face of a body read from STEP has no maker. The same words stand beside the mouse: setting `view.hover_info` off\|short\|full; full adds area and axis |
| `measure edge <id> ["<row>"]` | line (length), circle, arc (radius, angle, length), other (length); an edge of a STEP file by its number there |
| `about` | version, fork, whole days since the first start of this installation (`unknown` in a `--run` without `files`) |
| `measure radius at <height> [row <part>]` | (since 0.0.91) of a vase: how far the wall lies from the axis at this height, outside (and inside, when hollow): smallest to largest |
| `measure size [row <part>]` | (since 0.0.91) the size of the part along x, y and z of the project; `row` left out: the active part |
| `measure off` | takes the drawing away |

Smallest distances and boxes are worked out on the exact surfaces and curves (triangles only say where to begin); where a surface cannot be followed the answer says within how much it holds. A mesh is measured as its triangles; in `measure compare` a body is triangles within `measure.compare_chord_mm` (0.002) of its surface.

Example (run): `rect from 0 0 to 40 20; extrude height 10; sketch xy; circle at 60 10 radius 8; extrude new height 30; measure distance row "Part.1" row "Part.2"; measure distance point 43 10 14 face 1 top "Part.1"; measure box all`

The numbers of faces and edges are those of the body as it is shown. `edges` gives the same numbers as long as no other part or bolt cuts it. Flat faces, cylinders, cones, balls and tori: computed from the numbers of the surface (exact but for rounding). Free-form faces: measured at a point, and the answer says so. Along a curved edge the smallest and largest are looked for at about 130 places.

Example (run): `rect from 0 0 to 40 30; extrude height 20; measure angle edge 8; measure angle face 1 top face 1 side 0; measure edgefaces thickness 20; measure distance edge 8 face 1 side 1; measure off`

## Regions (what a pull takes: cells, whole outlines, runs)

`extrude`, `make`, `revolve` and `sheet.plate` take every closed outline of the sketch when nothing is said; an outline inside another is a hole. Since 0.0.42 cells can be chosen, since 0.0.70 also whole outlines and runs of lines. There are three ways to say what is taken; they can stand in one line and are then joined:

1. **Cells** (`regions 1,3`). All real lines and circles cut the plane, as if every crossing was a corner. Good for a piece that lies BETWEEN outlines.
2. **Outlines, whole, as they were drawn** (`outline 1`). What crosses them does not matter. Good for a sketch that holds the contours of several parts.
3. **Runs** (`run 0 5 6`). A closed way along lines that share END POINTS, also through several drawn outlines. Where two lines only cross, a run goes straight on: a crossing is no corner.

| Form | What it does |
|---|---|
| `regions` | the list, in two parts: the outlines as they were drawn (number, lines, closed or not, area) and the cells (id, a point inside, area, the lines and circles around it, holes, which ones are taken when nothing is said). A question: not a step of the log |
| `extrude ... regions <ids>` / `region <id>` | only these cells (their holes stay holes); cells that share a line melt into one piece. `regions 1,3` |
| `extrude ... regions at <x> <y> [at <x> <y> ...]` | the same, each cell named by a point inside it. This is what the log keeps. On replay the cell under the point is taken; a point in none is refused (`no closed region at 500 500 (any more)`) |
| `extrude ... outline <n>` | outline n of the list, whole. `outline 1 outline 2` or `outline 1,2`: both, joined to one body (their overlap counts once). Also `outline line 4` (the outline line 4 belongs to) and `outline circle 0`: this is what the log keeps |
| `extrude ... run <line> <line> ...` | the closed way along these lines, in their order. Where there is only one way the lines between may be left out, also those that close it: `run 0` is a whole rectangle when nothing else begins at its corners. The log keeps all lines of the run |
| `... hole <n>` | takes outline n away from the outlines and runs, also when it crosses them. `hole line 4`, `hole circle 0` |
| `... inner holes\|ignore` | an outline that lies wholly inside a picked outline or run (it touches it nowhere) is a hole in it: `holes`; or only those named after `hole` are: `ignore`. Left out: the setting `sketch.inner_outlines` (default `holes`). The log always says it |
| `make ... regions\|outline\|run ...` | a part of every outline and every run named, and of every separate piece of the cells (one sketch only): `make height 10 outline 1 outline 2` gives two parts, the overlap is in both |
| `sheet.plate ... regions\|outline\|run ...` | a flat sheet of it (one piece) |
| `revolve regions\|outline\|run ...` | turns it (one outline without holes) |

`helix`, `conecut` and `sheet.profile` take no such words. The window writes them only when the choice differs from what is taken anyway.

**What the log keeps, and why.** An outline is kept by its first line (or its circle) and a run by the numbers of its lines, not by points: a number is given once, in the order of drawing, and stays when a line is moved or gets another length; a point on a line is off it after the smallest change. Cells have no such numbers, so they are kept by a point inside. A part keeps a frozen copy of what it was made from: a later change of the sketch does not change it.

**The rest of the face.** For a sketch on a face of a part the border of that face (its outside and its holes) bounds cells too. What lies on the face but in no closed cell of the drawing is the cell `rest` (in several pieces `rest.1`, `rest.2`, from left to right): "everything except the circles". `extrude height 3 cut regions rest` cuts away all around the outlines, `add` builds it up. The holes of the face are no cells. A drawn outline that reaches over the edge of the face is cut there: the part on the face is a cell of its own; whole (`outline 1`) it cuts a notch. The border is read again when the part changes, also when an earlier step of its history is edited after the pull. It bounds nothing when it has an edge that is no line or circle, or more than 400 edges; the list says so.

**A cut that leans around an outline.** `angle` makes the taken region narrower on its way from the sketch, so an outline that is a HOLE in it gets wider: `extrude height 3 angle 60 cut regions rest` around a circle leaves a cone, as `conecut angle 30` does (30 degrees to the face are 60 to the pull). Only walls over drawn lines lean, those on the border of the face stand upright. When the cone reaches the border before the height, the height does not matter; else a step is left. Refused in words: a wall partly on the border and partly on the drawing, and a circle that touches the border.

**With the mouse** (Extrude or Sheet is open): the region under the mouse lights up; a click takes exactly that region, Ctrl + click adds one or drops it (since 0.0.102; a region may also be picked with Select before the tool). A click on a LINE takes more: a run starts there and goes along by itself, at both ends, as long as there is only one way. At a corner where several lines go on they light up with their numbers, and the next click says which one it is. When the run closes it is taken (as the outline, when it was drawn with just these lines). Backspace takes the last piece back, Esc drops the run and leaves the panel open. Enter or a click on the first line closes it when only one of the ways leads back. A click on a circle takes its outline. A run may not cross itself, neither at a corner it went through nor where two of its lines cross: refused with the place. The first outline or run starts a choice of its own (nothing else is taken); the panel lists outlines, runs and cells with their areas, a click on a row sets or takes its tick, the wheel scrolls a long list.

Exactness: ends nearer than 1e-6 mm (more for sketches over 1 m) are one point; a tangent is a touch, not a crossing; a line of no length and a line given twice count once; loose ends and lines that bound nothing are left out (the listing names them). Helper lines (`aux`) never bound a region. Circles and arcs stay exact.

Region ids (only for reading and typing): a cell keeps the id of the one before a change that had the same lines and circles around its outside (when several had, the one whose old inner point lies in it); a cell without such a match that lies over one old cell that lost its match takes that id, several such cells (it was cut) take its id with sub-numbers from left to right: `3.1`, `3.2`; any other cell gets the next new number. Numbers are never given twice. An id of a cell that was cut names all its pieces (`regions 3` = `3.1` and `3.2`). A body made of cells follows them through later changes of its own sketch by these ids; a change that takes such a cell away is refused.

What works with arcs in the boundary (lens, crescent, slot, a rectangle with a bite): `extrude` (also `twist`, also add and cut on a face), `make`, `revolve`, `sheet.plate` without flanges. A draft `angle` works with arcs too since 0.0.99 pre 1. Refused in words: a draft over a spline or an ellipse, flanges on a plate with arcs. The first body of a part is one piece: regions that do not touch along a line are refused there (use `make`).

Example (run): `rect from 0 0 to 100 60; circle at 50 30 radius 10; regions; extrude height 10 regions 2` (the disc only; the log keeps `extrude height 10 regions at 50 30.0025`)

Example (run): `circle at 0 0 radius 10; circle at 10 0 radius 10; regions; extrude height 5 regions 1.2` (the lens)

Example (run): `rect from 0 0 to 40 30; rect from 20 10 to 70 50; regions; make height 10 outline 1 outline 2` (two crossing contours, one part of each: 12000 and 20000 mm3; `examples/two-plates-from-one-sketch.cdf`)

Example (run): `rect from 0 0 to 40 30; chain points 40 0 70 0 70 30 40 30; extrude height 1 run 0 4` (a rectangle and a bracket that share two corners: the run goes round both, 2100 mm2)

Example (run): `circle at 0 0 radius 20; extrude height 9; sketch cut on 1; circle at 0 0 radius 18; extrude height 3 cut regions rest` (a shaft with a step)

## Direct modeling (make)

| Form | What it does |
|---|---|
| `make [height <mm>] [angle <deg>] [sketches "<sketch>" ...]` | every separate outline of the open sketch (or of the sketches named) becomes a part of its own (the first one fills the active part when that is empty), pulled to the height (default height of the settings; below 0: the other side); holes inside an outline stay holes (with `angle` only outlines without holes are accepted). The sketch stays and is free of the parts. A straight `extrude` of a sketch that lies on no face does the same |

Example (run): `sketch xy name Base; rect from 0 0 to 30 20; circle at 15 10 radius 4; make height 12; sketch xy name S2; circle at 50 10 radius 5; make height 8 angle 5; list`

## Planes (lay, up)

| Form | What it does |
|---|---|
| `lay plane xy\|xz\|yz [row <row>]` | puts a sketch onto that plane of the world (or a part, with all of its history, as if its first outline had been drawn there); the lines keep their numbers (the selected rows when `row` is left out; `plane` has no default) |
| `up axis y\|z` | which axis points up: for the export and for the planes XZ and YZ of new sketches; what is already drawn stays where it is |

The three base sketches are `sketch xy`, `sketch xz`, `sketch yz` (three buttons in the Sketch tab). The command `plane` is gone since 0.0.52: a plane is a sketch, `sketch origin ...`.

Example (run): `up axis z; part name A; rect from 0 0 to 30 20; extrude height 10; lay plane xz row A; lay plane yz row A; lay plane xy row A`

## Sheet metal (the add-on `sheet`: sheet.plate, sheet.profile, sheet.tray, sheet.box, sheet.flat, sheet.clashes, sheet.flange)

The add-on can be switched off (`set addons.sheet off`, since 0.0.44): then every command of this section is refused when typed, clicked or run by `--run`; a project file that holds them still opens.

| Form | What it does |
|---|---|
| `sheet.plate [thickness <mm>] [radius <mm>] [k <k>] [flip]` | a sketch that lies on no face: a CLOSED outline becomes a flat sheet of the thickness. Thickness, radius and k are those of the Sheet button when left out; with `thickness` alone the radius and k of the sheet table for that thickness and the material. `k`: where the fibre that keeps its length lies, from the inside, as part of the thickness (0.33 is usual for radius = thickness) |
| `sheet.profile [thickness <mm>] [radius <mm>] [k <k>] [length <mm>] [flip]` | a sketch that lies on no face: an OPEN chain of lines becomes the profile of a bent sheet pulled to the length: every corner is a bend with the inside radius; the drawn lines are one surface, the material lies on their left (`flip`: right) |
| `sheet.tray width <mm> depth <mm> [thickness <mm>] [radius <mm>] [k <k>] [bend <angle> <length>] ...` | a box folded from one sheet: the floor rectangle, then the same bends on all four sides: up by the angle (90 = upright, less = leaning outward), a straight piece of that length; each further `bend` bends the rim back outward (`bend 90 50` when left out). First body of a part only |
| `sheet` | does nothing: there are many ways to make a sheet, each has its own operation. Typed alone (or `sheet.xyz`) it lists the operations of the add-on and changes nothing |
| `sheet.flange sides <list> [angle <deg>] [height <mm> \| length <mm>] [ends <l> <r>] [rim <mm> [in]] [inset <l> <r>] [slit <mm>] [gap <mm>] [level [shortest\|longest]]` | the command of the flange of the sheet-metal add-on. The first word is the operation (it carries the add-on's name); everything after it is name-value pairs in any order, every one optional; `name=value` is the same as `name value` (`angle=60 height=250`). `side 3` and `sides 0,3` (comma, no spaces) name the sides (they count from 0 along the outline): they are the only thing without a standard, `sheet.flange` without them is refused. A side with no flange yet takes what is not said from the standard (angle and height of the settings, `sheet.flange_angle_deg` / `sheet.flange_height_mm`, or what the L tab of the panel last accepted) and the answer names the values it filled in; a side that has a flange keeps every number that is not named, so a wall of 70 and one of 90 can get `rim 50` and stay at their angles |
| `sheet.flange … angle <deg>` / `height <mm>` / `length <mm>` | the angle of the wall; `height` is measured over the lower face of the plate, `length` is the length of the flat wall |
| `sheet.flange … ends <left> <right>` | the wall is shorter than its side: it starts `left` mm from the left corner and stops `right` mm before the right one (seen from outside, looking at the wall); the ends are cut square |
| `sheet.flange … rim <mm> inset <left> <right>` | the rim is shorter than the top of its wall by these lengths at its left and right end; wall 800, `inset 50 100`: rim 650. `rim 0` takes the rim away |
| `sheet.flange … inset <left> <right> slit <mm>` | beside a short rim the wall goes on straight up to the height of the rim (a tab); a slit of this width parts it from the bend. Without `slit`: as wide as the sheet is thick; `slit 0`: no tab |
| `sheet.flange … level [shortest\|longest]` | the listed sides get ONE common height: the one after `height`, else the LONGEST height the listed sides have (`level` alone = `level longest`) or, with `level shortest`, the shortest; an explicit `height` wins; with equal heights their rims are mitred and stand `gap` apart (one common flange around the corner). It is what the flange panel writes when several sides are selected (Shift+click adds a side). Example: `sheet.flange sides 3,0 rim 50 height 250 level` |
| `sheet.flange sides <list> off` | `off` is a flag: the sides are flat again (it stands alone) |
| `sheet.flange gap <mm>` | the distance of neighbouring flanges at the corners (default 0.2); the only form that needs no sides |
| `sheet.flange … rim <mm> in` | the rim is bent on INWARD over the plate (a C shape, a lid) instead of back level outward; `height` is then the highest point of the outside of that bend |
| `sheet.flat [row <row>] [gap <mm>]` | the flat pattern as a new part beside it: of a bent sheet (open chain), of a tray, or of a flat sheet with flanges (the selected rows when `row` is left out). `gap`: for a tray, the distance between neighbouring walls at the corners when folded |
| `sheet.box [part "<part>"] base <face> [open <face> ...] [thickness <t> radius <r> k <k>] [lid side <N>\|split\|none\|auto] [gap <mm>] [propose]` | a NEW part `<part> sheet` at the place of the block `<part>` (the selected row when `part` is left out), in any pose (any sketch plane, `lay`, `turn`, `place`, a turned assembly): a flat sheet with flanges whose folded body has the outer shape of the block; the block stays as it is and is shown (`hide row <block>`). The block must be ONE closed outline of straight lines (any number of sides, also an L) extruded straight, nothing added, cut, combined, mirrored, tapered or twisted. Faces are named the way the block was made: `bottom` (the cap on the sketch plane), `top` (the other cap), `side N` (the wall over side N of the outline, numbered as `sheet.flange side N`); `open` may be given more than once (`open top open side 2` or `open top side 2`). The base becomes the plate, every closed face next to it a wall bent up 90 degrees. A closed face opposite the base: for a rectangular outline a lid, a rim bent INWARD on the longest wall (`lid side N`: on that wall, `lid split`: half on each long wall, `lid none`: left open); for other outlines it stays open (`lid none` is the default there, a lid is refused). A side face as the base only for a rectangular outline. All other edges are seams that butt with the gap (default 0.2). Without `thickness radius k` the sheet of the Sheet button is taken. The answer lists walls, lid, bends, seams and the box reached in the world. `propose` only gives the proposal in words. World-axis words (`+x -z`) are refused |
| `sheet.clashes [distance <mm>]` | on a flat sheet with flanges: lists every pair of plates, walls, rims and bends that is nearer than the distance (0.5 by default), nearest first, with the place |

The sides of a plate count from 0 in the order the lines were drawn (a rectangle from corner to corner: 0 is the side at the lower Y, then around). The wall goes up (angle 0 to 180); the rim, if any, comes back level with the plate. In the answer of `sheet.clashes` the words `RUN INTO EACH OTHER` mark a pair that overlaps.

Example (run) of `sheet`, `flat`: `part name A; chain points 0 0 0 30 40 30 40 0; sheet.profile thickness 2 radius 2 k 0.33 length 50; sheet.flat row A`

Example (run) of `sheet` with `flip`: `part name A; chain points 0 0 0 30 40 30 40 0; sheet.profile thickness 2 radius 2 k 0.33 length 50 flip`

Example (run) of a flat sheet: `part name A; rect from 0 0 to 100 60; sheet.plate thickness 2 radius 2 k 0.33`

Example (run) of `tray` and its blank: `sheet.tray width 200 depth 120 thickness 4 radius 10 k 0.4 bend 90 50; sheet.flat row Part.1 gap 0.2`

Example (run) of a tray with a rim: `sheet.tray width 200 depth 120 thickness 4 radius 10 k 0.4 bend 80 50 bend 80 20`

Example (run) of `sheet.flange`: `part name Plate; rect from 0 0 to 100 60; sheet.plate thickness 2 radius 2 k 0.33; sheet.flange side 0 angle 90 height 30; sheet.flange side 1 angle 90 length 20 rim 10 gap 0.5; sheet.flange gap 0.3; sheet.flange side 0 off; sheet.flat row Plate`

Example (run) of `sheet.box` (a block made into a sheet-metal box, top open; then the closed one with the lid on the long wall side 0; then an L-shaped block turned in space): `rect from 0 0 to 2000 400; extrude height 250; sheet.box part "Part.1" base bottom open top thickness 4 radius 10 k 0.33; sheet.clashes distance 0.5; sheet.box part "Part.1" base bottom thickness 4 radius 10 k 0.33 propose; show row "Part.1"; part name L; poly points 0 0 600 0 600 200 200 200 200 500 0 500; extrude height 300; turn row L axis x angle 30; sheet.box part L base bottom open top thickness 4 radius 10 k 0.33`

Example (run) of `sheet.clashes`: `part name Plate; rect from 0 0 to 100 60; sheet.plate thickness 2 radius 2 k 0.33; sheet.flange side 0 angle 90 height 30; sheet.flange side 1 angle 90 height 30; sheet.clashes distance 0.5` (answers two pairs: the two walls 0.2 mm apart, the two bends 0.2828 mm apart)

## Standard parts

The sizes come from `library/fasteners-metric.lua` (M3, M4, M5, M6, M8, M10, M12, M14, M16, M20, M24, M30 in the built-in table; a size that is switched off in the settings is refused). The answer of the program says where the origin of the part lies.

| Form | What it does |
|---|---|
| `bolt [size M8] [length 30] [name <text>]` | a hexagon bolt: thread size and length (the size and length of the settings when left out). Its origin lies under the head, the shank runs along +Z. Instead of `size` all the numbers can be given by name: `diameter pitch length across_flats head_height hole` |
| `nut [size M8] [name <text>]` | a hexagon nut; its origin lies in the middle of its lower face |
| `washer [size M8] [thick] [name <text>]` | a plain washer, lying on z = 0; `thick`: a thick washer (DIN 7349) |
| `countersunk [size M6] [length 20] [name <text>]` | a countersunk screw with a hexagon socket: the top of its head is z = 0 |
| `capscrew [size M6] [length 16] [name <text>]` | a socket head cap screw: origin under the head |
| `stud [size M12] [length 30] [pt] [name <text>]` | a weld stud: its weld face is z = 0, it stands along +Z; no hole. `pt` is the tip ignition type (M3 to M8) |
| `hole diameter <mm> [from <mm>] to <mm> [countersink_diameter <mm> countersink_angle <deg> \| counterbore_diameter <mm> counterbore_depth <mm>]` | gives the ACTIVE part a negative body of its own: a hole around its axis (the normal of the outline of its first step through its origin), from..to mm along it (`from` 0 when left out), with a countersink or a counterbore at its start; `hole off` removes it |
| `threadform [angle <deg>] [row <row>]` | the threaded standard part is printed (STL) with this angle between the flanks, 20 to 120: 60 is metric (the default), 90 prints without supports |
| `standard name <text> [row <row>]` | marks the part (the selected rows when `row` is left out) as a standard part (it is then not cut by negative bodies and is protected); `standard off [row <row>]` |
| `thread [circle <n>] diameter <mm> pitch <mm> [length <mm>]` | a thread TAG on the cylinder or hole made by a circle of the open sketch (circle 0 when left out); the body stays smooth. `thread [circle <n>] off` removes it |

A bolt, a countersunk screw and a cap screw carry a hidden NEGATIVE BODY: a cylinder as wide as the clearance hole and as long as the shank (with a countersink or a counterbore for the last two). Wherever the part stands, that hole is cut out of every other part it reaches (not out of standard parts); move the screw and the hole moves. `list` shows "cut by negative bodies" or why a hole could not be cut (for example: the hole touches an edge of the face). Each time the hole goes into or out of the material it must lie inside one flat face, clear of edges, round faces and other holes. Instead of a size every number can be given by its name, for example `bolt diameter 8 pitch 1.25 length 30 across_flats 13 head_height 5.3 hole 9`.

Example (run) of the whole group: `part name Plate; rect from 0 0 to 60 40; extrude height 10; bolt size M8 length 30; place dx 30 dy 20 dz -20 row "Bolt M8x30.1"; nut size M8; washer size M8; washer size M8 thick; countersunk size M6 length 20; capscrew size M6 length 16; stud size M12 length 30; stud size M6 length 20 pt; bolt size M8 length 30 name Mybolt; threadform angle 90 row "Bolt M8x30.1"; list`

Example (run) of `hole`, `standard`: `part name A; circle at 0 0 radius 10; extrude height 20; hole diameter 6 from 0 to 20 countersink_diameter 10 countersink_angle 90; hole off; hole diameter 6 from 0 to 20 counterbore_diameter 10 counterbore_depth 4; standard name Washer row A; standard off row A`

Example (run) of `thread`: `part name A; circle at 0 0 radius 10; extrude height 20; thread circle 0 diameter 20 pitch 2.5; thread circle 0 off; thread circle 0 diameter 20 pitch 2.5 length 15`

### Protected and stock parts (0.0.54)

A part made by a library command says what it is. A PROTECTED part (bolts, nuts, washers, studs, pins, bearings; also a part marked with `fasteners.standard name`) is bought as it is: the project refuses what would change it and names the way out, `copy`. A STOCK part (a library with `kind = "stock"`: profiles, bars) is changed like any part. Sheet parts are not protected.

| Refused on a protected part | Allowed |
|---|---|
| `sketch add`, `sketch cut` on its face; `fillet`; a pull that changes it (`extrude`, `revolve`, `helix`, `conecut`, `sheet.plate`, `sheet.profile`); `edit sketch`, `history` | `place`, `turn`, `lay`, `move`, `fix`, `join`, `mark` |
| `cut`, `fuse`, `common` with it as the row that is changed | being the tool: `cut row Plate by "Bolt M8x30.1"` |
| `mirror plane`; `hole`; `fasteners.thread`; `sheet.flange` | `mirror off`, `combine off` (they take back a change an old project holds) |
| | `material`, `color`, `part set`, `replace` (since 0.0.75: they change the part, not its model), `fasteners.threadform` (only the printed thread; that bolt gets a body of its own) |
| `fasteners.standard` on a library part | `fasteners.standard off` on a part marked by hand |
| | `rename`, `hide`, `show`, `select`, `copy`, `instance`, `delete`, `step`, `stl` |

`copy` of a protected part gives an ordinary part: palette color, no mark, not counted in the tables of sizes, free to change, and drilled by negative bodies like any other (when it carries none itself). The project line then ends in `own_part`; a line of an older project lacks the word and its copy keeps the mark. This also holds for `parts copies` and `own`. `instance` keeps everything; a copy of a stock part is stock.

The color: `color hex` of the part, else `color` of its library, else the settings `colors.standard_part` and `colors.stock_part`, before the color of a material. STEP files get the same.

### Bearings (0.0.57)

The add-on `bearings` (switch: `set addons.bearings off`). Deep groove ball bearings, single row, ISO 15 / DIN 625-1: series 60, 62 and 63, bore 10 to 100 mm, 21 sizes each.

| Form | What it does |
|---|---|
| `bearings.ball [designation 6204] [suffix open\|2Z\|2RS] [detail full\|simple] [name <text>]` | the bearing of this designation (`designation 6204-2Z` works too). It lies on z = 0 like a nut or a washer: its axis is +Z through the origin, the width B runs from 0 up. What is left out comes from the settings `bearings.designation`, `bearings.suffix`, `bearings.detail` |
| `bearings.ball d 20 series 62 ...` | the same by bore and series |
| all numbers by name | `designation d outside width corner_radius ball_diameter balls`: this is how the project line keeps it, with `from 6204`; a project never needs the table |
| `table bearings60`, `table bearings62`, `table bearings63` | the sizes with preferred and used, with `list`, `open`, `add`, `edit`, `remove` as for `fasteners` |

- `suffix` changes only the look and the name: `2Z` (shields) and `2RS` (seals) put a flat ring between the rings on both sides; a shield leaves a slit at the inner ring, a seal touches it.
- `detail full` is rings and balls, `detail simple` is one ring d, D, B with rounded corners, for big assemblies. The word is written into the project line, so a project opens the same whatever the setting says; a change of the setting counts for new bearings only.
- ONLY d, D, B and the corner radius are from the standard. THE INSIDE IS A LIKENESS by rules of thumb, not for calculations: ball diameter Dw = 0.3 (D - d), rounded to 0.01; pitch circle P = (D + d) / 2; number of balls = the whole number below pi P / (1.55 Dw); grooves of radius 0.52 Dw that touch the ball at the deepest point; shoulders 0.3 Dw from the pitch circle. There is no cage. The volume (mass) of the full bearing follows from this likeness.
- A bearing is ONE row, one part of several bodies (6204: 2 rings and 8 balls; `list` says `10 bodies`) and one part with several solids in STEP. It is a protected standard part. It cuts no hole. With `detail full` it cannot be the tool of `cut`, `fuse`, `common` yet and is refused; with `detail simple` it can (refused when its face lies in one plane with a face of the other part: move it a little).
- Placing: `place`, `turn`, or on a mark of a sketch with `fix`, as a bolt.

The tables: `addons/bearings/deep-groove-60.lua`, `-62`, `-63`; their headers name the sources, `sources` in a row says how many agree.

Example (run): `bearings.ball designation 6204 suffix 2Z; bearings.ball d 10 series 60 detail simple name Small; place dx 60 row Small; table bearings62 list; list`

Example (run) of a bearing on a mark: `part name Plate; rect from 0 0 to 60 60; mark name A at 30 30; extrude height 10; bearings.ball designation 6204; fix row "Ball bearing 6204.1" on Plate mark A`

## Combine (cut, fuse, common, mirror)

| Form | What it does |
|---|---|
| `cut [row <part>] by <tool>` | the tool part is cut out of the part where it stands (the first selected row when `row` is left out; `by` has no default) |
| `fuse [row <part>] with <tool>` | the tool is joined on |
| `common [row <part>] with <tool>` | keeps what both hold |
| `combine [row <part>]` | takes back every cut, fuse and common of the part |
| `mirror plane xy\|xz\|yz [row <row>]` | the part becomes its mirror image in that plane of the world; `mirror off [row <row>]` takes it back (`plane` has no default) |

The tool stays a part and, since 0.0.91, is hidden once it has cut (the log line ends in `hide_tool`; `set model.keep_tool on`: it stays shown): move it and the part follows. Flat bodies, and bodies with cylinders and cones (a pin through a block, coaxial tubes and shafts, a cylinder cut by a flat body at any angle, cylinders with parallel axes) are cut by the older way of the kernel, which is fast; what it refuses goes to the general one (since 0.0.71): cylinders that cross, slanted cones, twisted and free-form walls. Two bodies that stand on each other with one whole flat face of the same outline (the halves of an arrow gear) are fused too. Refused with a message that names the faces: walls that touch without crossing, an edge that runs through an edge or a corner (move one a little), a result in several pieces.

A line that does nothing is refused, and the part stays as it is (since 0.0.71): `! nothing is cut: there is no material of Part.1 where Part.2 stands. Part.1 stays as it is`; `! nothing is joined: ... lies wholly inside ...`. When a LATER line moves a tool away until it does not touch its part any more, the part says so in `list` (`NOT cut: Part.2 cuts nothing out of it`). `common` with a body that holds the whole part is no fault: the answer says "the whole of it". A body that is the tool of a `cut` (or `negative`) is never drilled by bolts and pins, `list` says so; the part it cuts gets every one of these holes itself. A pin across a split leaves a hole and no peg; for two halves that both need it, cut each with a tool of its own. For a left and a right part: `copy` the part first, then mirror the copy. A thread or helix mirrors only in planes along or square to its axis.

**Applied cuts (since 0.0.90).** With `apply` at its end a cut, fuse or common is not a tie to the tool but a step of the part: it keeps the finished body of the tool and where it stood. The tool is free afterwards and hidden: move, change or delete it, the part stays. Without `apply` the command is live, as described above.

| command | what it does |
|---|---|
| `cut row <part> by <tool> [<tool> ...] apply [drop_tools]` | an applied cut; `drop_tools` deletes the tools. Also `fuse row <part> with ...` and `common row <part> with ...` |
| `cut row <part> by <tool> at <x> <y> <z> [normal <x> <y> <z>] [turn <deg>] [at ...] apply` | one tool at any number of places, one step, one undo. `at`: where the origin of the tool goes; `normal`: where its Z axis goes (default 0 0 1); `turn`: its turn about that axis |
| `... at members of <array> apply` | at the places of the members of an array |
| `... at points of <sketch> apply` | at the points of a sketch, Z along the normal of the sketch |
| `apply row <part> [tools <tool> ...] [drop_tools]` | what is live (cuts, fuses, commons, negative bodies) becomes steps; all when `tools` is left out |
| `prove [row <part> ...]` | the whole proof of these bodies, now; says what is not sound and where. Nothing is changed |

The log holds the places as numbers and the body of the tool as one word, so a project opens without the tool: 500 places are about 40 KB, the tool 3 KB. A place that reaches nothing is named. All instances of a model get the step. Refused: an applied step on a part that has a live fuse or common (apply these first), some of the tools only when their order counts, a tool or part of several bodies. Faces of an applied cut can be deleted (`delete face`, the key Delete): all faces of a hole or dimple together; one ring out of the middle of a dimple is refused.

Example (run): `part name Plate; rect from 0 0 to 60 40; extrude height 10; part name Pin; circle at 0 0 radius 3; extrude height 30; cut row Plate by Pin at 10 10 -5 at 30 20 -5 at 50 30 -5 normal 0.2 0 1 apply drop_tools`

Example (run): `part name Plate; rect from 0 0 to 60 40; extrude height 10; part name Tool; rect from 10 10 to 20 20; extrude height 20; cut row Plate by Tool; combine row Plate; fuse row Plate with Tool; combine row Plate; common row Plate with Tool`

Example (run) with a round tool: `part name Pin; circle at 20 20 radius 5; extrude height 30; part name Block; rect from 0 0 to 40 40; extrude height 10; cut row Block by Pin`

Example (run) of `mirror`: `part name A; rect from 0 0 to 30 20; extrude height 10; copy row A; mirror plane xy row A.2; mirror off row A.2`

## Arrays and negative bodies (since 0.0.68)

Since 0.0.91 a tool is hidden once it has cut (setting `model.keep_tool`), and when several tools or members reach nothing all are named, with the line that is taken (`... skip 4 5 6`). A cut that opens the wall of a hollow vase is made and the answer warns.

One thing in many places. An ARRAY is one row of the tree: it holds the row it repeats (the first one, member 1) and the members, and says how they stand. The members are INSTANCES: a change of the first one shows in all of them. Count and steps are numbers that can be changed later; the row stays the same and so do the names of the members that stay. The log keeps the line `array ...` and nothing about single members.

A NEGATIVE BODY is an ordinary part that takes material away from another part and stays a row that can be moved, changed, hidden and repeated. When what is repeated cuts a part (`negative`, `cut`, a bolt with its hole, a part with `hole`), every member cuts too.

| Form | What it does |
|---|---|
| `array [row <row>] line [dx <mm>] [dy <mm>] [dz <mm>] count <n>` | in a line, this step from one to the next; `count` counts the first one. The row: a part, an instance, an assembly, an array |
| `array [row <row>] line to <x> <y> <z> count <n>` | spread: the last one stands this far from the first; another count keeps the length |
| `... line ... count <n> line2 [dx <mm>] [dy <mm>] [dz <mm>] count2 <m>` | a grid: n along the first way, m along the second. (An array of an array is a grid too) |
| `array [row <row>] around [axis x\|y\|z] [at <x> <y> <z>] count <n> [angle <deg> \| step <deg>]` | around an axis: a full circle when neither is said; `angle` is all together (the last one stands there), `step` from one to the next. Axis z through 0 0 0 when left out |
| `array [row <row>] helix [axis x\|y\|z] [at <x> <y> <z>] count <n> step <deg> rise <mm>` | around and up at once |
| `array [row <row>] along edge <id> [of <part>] count <n> [from <0..1>] [to <0..1>] [orient normal\|keep] [face <face>]` | at equal distances along an edge of a part (`edges` lists them); edges that run on smoothly into each other are one curve. See below |
| `array [row <array>] count 12`, `... step 20`, `... dx 5 count2 3`, `... at 0 0 5` | other numbers of an array that is there. Its kind stays |
| `array [row <array>] skip 3 5` / `skip off` | these members are switched off (all others are on). The numbers count along the first way, then the second; member 1 is the row that is repeated and cannot be skipped. May stand in the line that makes the array |
| `array [row <array>] apart` | ordinary rows: every member is a copy of its own and cuts what it cut. A protected standard part (a bolt) stays an instance |
| `negative [row <tool> ...] [of <part>]` | the tool is a negative body of the part (the active part when `of` is left out). The tool: a part, an instance, an array (all its members cut), an assembly (every part in it) |
| (moving) | a part that is moved or turned, by whatever, takes its negative bodies along (since 0.0.71; setting `negative.follow` on or off). The log line then ends in `with_negatives`; the lines of older projects do what they did. An array goes as a whole. A negative body that cuts another part as well stays, and one tied to another row too: the answer says so. While the mouse holds an arrow or a ball of the Move tool, the cuts wait and are made once when the button is let go (since 0.0.74; setting `move.cut`: `release`, the default, or `live`, which cuts at every step) |
| `negative [row <tool> ...] off` | it cuts nothing any more and stays a part |
| `negative hole diameter <mm> depth <mm>\|through [mouth fillet <mm> \| mouth chamfer <mm> \| countersink_diameter <mm> countersink_angle <deg> \| counterbore_diameter <mm> counterbore_depth <mm>] [bottom flat \| bottom cone <deg>] [at <x> <y> <z>] [normal <x> <y> <z>] [of <part>]` | makes a negative body from numbers: a hole with a plain, rounded or chamfered mouth, or with a countersink or counterbore (since 0.0.77). `through` (since 0.0.77): right through the part; the depth is worked out from the body as it is when the line runs. `at`: the mouth point, the middle of the mouth; `normal`: the way OUT of the hole (0 0 1 when left out). `depth` counts from `at` inwards, against `normal`; the tool reaches 1 mm outwards past `at`, so that it starts clear of the face. `at` may lie a little outside a curved wall: the depth then counts from there, so add that gap to it. Without `at`: the last mark (else the last circle) of the open sketch, and its plane. The part is called `Hole D6.1` |

The numbers `at`, `dx` ... of a new array are those of space. When the row of the array is moved or turned, all of it moves, and its numbers count from its own zero point.

**`negative` and `cut`.** `negative row Pin of Plate` is the same boolean and the same relation as `cut row Plate by Pin`: the part keeps the name of the tool and is cut again whenever the tool or its array changes. The differences: it is no material (bolts do not drill it; `list` says "less the negative body"), it is said from the side of the tool, takes several tools, an array or an assembly at once, refuses a tool that would cut nothing, and `negative row Pin off` ends this one cut, while `combine row Plate` ends all of them.

**Along an edge.** The first one goes to the edge with its own zero point. `orient normal` (when left out): its Z points out of the face beside the edge, its X runs along the edge; `keep`: only its place changes. Two faces lie at an edge: the first one is taken, `face 1 top`, `face 1 side 0` (as `edges` names them) or `face 5` chooses. `place` of the first one moves all members the same way, each in its own direction: 1 mm into the wall is 1 mm into the wall everywhere. The members follow when the part changes; the edge is found again as a fillet finds it. On a twisted pull the edges that climb work too. Moving the row of such an array is refused: it hangs on the part.

**Editing.** `place` and `turn` of a member, `delete` of a member and `move` out of the array are refused with words that say what to do. `hide` of a member or of the array: it still cuts (hide it to see the cut). `delete` of the array takes the members and their cuts away; the first one stays. `delete` of the first one (or of the part whose edge is used) is refused, or with the word `apart` the array is taken apart first; setting `model.delete_repeated` (`refuse` or `apart`). `copy` of an array: a new array with a first one of its own; a copy cuts nothing until `negative` says so (bolts drill always). `copy` or `instance` of the first one stands beside the array.

**What is refused.** A line that would leave a cut unmade is refused whole and changes nothing, and the answer names the member: one that would cut nothing, one whose cut the kernel cannot make. Twisted and free-form walls are cut like others (since 0.0.71); a tool that only grazes one, or runs through a corner of it, is refused with the reason. A rounded mouth must lie on a flat face, square to the hole, with room for the rounding. A bolt that reaches no part is no fault. When a LATER line (a moved part) makes a cut impossible, the part is shown without that cut and `list` says NOT cut, as with `cut`; an export warns of it (see `stl`, `step`).

**Time.** Members that stand clear of each other are cut in one go: 200 round holes are one boolean and not 200. Bolts and `hole` drill one by one. In free-form walls a cut takes seconds (a vase of 180 mm: about 10 s for a hole, not much more for an array of 8), and it is made again when the tool or the part is changed, not when both are moved together.

Example (run): `vase.make section circle radius 40 height 100 wall 2 floor 2 name Vase; negative hole diameter 5 depth 12 at 48 0 50 normal 1 0 0 of Vase; array row "Hole D5" around axis z count 8; place row Vase dx 100; list`

Example (run): `part name Plate; circle at 0 0 radius 50; extrude height 10; sketch xy; circle at 35 0 radius 4; extrude height 14; rename row Part.1 to Pin; place row Pin dz -2; negative row Pin of Plate; array row Pin around axis z count 6; array row Array.1 count 8; array row Array.1 skip 3; place row Pin dx -5; list; array row Array.1 apart`

Example (run) of a grid: `part name Plate; rect from 0 0 to 100 80; extrude height 10; sketch xy; rect from 5 5 to 15 11; extrude height 8; place row Part.1 dz 7; negative row Part.1 of Plate; array row Part.1 line dx 20 count 4 line2 dy 20 count2 3; array row Array.1 count2 2`

Example (run) of holes with a rounded mouth: `part name Plate; circle at 0 0 radius 50; extrude height 10; negative hole diameter 6 depth 12 mouth fillet 2 at 35 0 10; array row "Hole D6.1" around count 8`

Example (run) of pegs on the ridge of a twisted prism: `part name Vase; ngon at 0 0 sides 6 across 60; extrude height 120 twist 90; edges; sketch xy; circle at 0 0 radius 2; extrude height 4; rename row Part.1 to Peg; array row Peg along edge 12 of Vase count 20; array row Array.1 count 40 from 0.1 to 0.9`

## Vases (the add-on `vase`: vase.make, vase.change, vase.list, view.lean, measure lean; since 0.0.69)

A vase is a section (lobes, a star, a polygon, a circle, or any closed outline you draw) that is pulled up while it turns and grows or shrinks: belly, neck, lip. Every level cut through it is the section, scaled and turned. It is one solid with a flat foot and a flat top, an ORDINARY part: move, colour, copy, repeat it like any other. It keeps the numbers it was made from, so they can be changed later. Switch: `set addons.vase off`.

**A vase by commands** (a hollow, twisted vase 160 mm high, from nothing to the printer file). One command per line in a `.cdf` text file, or one after another with `;` after `--run`:

```
vase.make section lobes 8 depth 4 height 160 radius_at 0 35 60 50 120 28 160 36 wall 1.6 floor 2 twist 90 name Vase
measure radius at 60 row Vase.1
measure lean
stl file vase.stl row Vase.1
step file vase.step row Vase.1
vase.change row Vase.1 wall 2
```

`radius_at 0 35 60 50 ...` reads "at the height 0 the radius is 35, at the height 60 it is 50". The answers name the volume, the largest lean of the wall and the size of each file (about 5 MB of STL here). For the vase mode of a slicer leave out `wall` and `floor`: the vase is then solid.

| Form | What it does |
|---|---|
| `vase.make section lobes <n> [depth <mm>] ...` | `n` smooth waves outwards. Left out: 6 lobes, a depth of 0.2 of the radius |
| `vase.make section star <n> [inner <mm>] [round <mm>] ...` | a star of `n` points; `inner`: the radius of its inner corners (0.8 of the radius when left out); `round` rounds all corners |
| `vase.make section polygon <n> [round <mm>] ...` | a regular polygon, its corners on the radius |
| `vase.make section circle ...` | a round vase |
| `vase.make section sketch ...` | the ONE closed outline of the open sketch, as `extrude` takes it, also with splines, ellipses and other curves. Its middle is the zero point of the sketch, the vase stands on the plane of the sketch. The outline is kept: the sketch may be changed or deleted afterwards |
| `... height <mm>` | the height. Left out: that of the last point of `radius_at`, else the setting |
| `... radius <mm>` | the largest distance of the section from the axis, the same at every height (for a sketch left out: as drawn) |
| `... radius_at <z> <r> <z> <r> ...` | the LARGEST radius of the section at these heights (the tips of the lobes or points, the corners of a polygon; not the smallest and not a mean), in mm: `radius_at 0 34 60 46 130 26 180 36`. Also written with commas (`0 34, 60 46`) or with the word once for each pair. The first height is 0, the last one is the height of the vase |
| `... radius <mm> radius_at ...` | both: `depth`, `inner` and `round` are meant at that `radius`; how large the vase is says `radius_at` |
| `... radius_from <sketch>` | the profile is read from a drawn sketch: a chain of lines, x is the radius, y the height (or the outline of a turned body: its axis and level lines are left out). The log keeps the points as `radius_at` |
| `... twist <deg>` | an even twist from foot to top, + counter-clockwise seen from above |
| `... twist_at <z> <deg> ...` | the angle at these heights: `twist_at 0 0 90 60 180 0` turns and comes back |
| `... counter <deg>` | (since 0.0.99) a SECOND SPIRAL: the same section and profile turned the OTHER way by this angle, and the two united into one vase. See "Two spirals" below |
| `... counter ratio <r>` | the same by the ratio of the two angles: `twist 60 counter ratio golden` turns the second one by 60 / 1.618.. = 37.08 degrees. A number, a fraction `3/2`, `golden`, or a name of the setting `vase.counter_ratios`; `ratio 1`: the mirrored pair. Without a number: the setting `vase.counter_ratio`. The second spiral follows the first when its twist changes, also a `twist_at` |
| `... counter_at <z> <deg> ...` | the angle of the second spiral at these heights, + the other way than `twist` |
| `... counter off` | one spiral |
| `... if_refused pair\|refuse` | what is done when the two do not unite: a pair of bodies, or nothing (left out: the setting `vase.counter_refused`) |
| `... between smooth\|straight` | from point to point as a smooth curve (left out), or in straight pieces with a ring at each point. A smooth curve swings a little past its points; the answer says the true smallest and largest radius |
| `... wall <mm> [floor <mm>]` | hollow and open above. The wall is measured level, as a printer lays it, and is the same at every height; `floor 0`: a tube. Without `wall` the vase is SOLID: that is what the vase mode of a slicer wants |
| `... tolerance <mm>` | how exactly free-form walls are made, 0.000001 when left out |
| `... name <text>` | its name; `Vase` when left out |
| `vase.change [row <part>] ...` | the same words with other numbers. What is not named stays; so do place, name, colour, material, and later steps and cuts are made again. Another `height` takes the points of both lists along; `radius` alone makes the whole vase wider or slimmer; `wall 0`: solid; `twist 0`: no twist. A change that a later step does not fit is refused, nothing changes |
| `vase.list [row <part>]` | volume, sizes and lean of the vases, and the line that makes each (not logged) |
| `measure lean [row <part>] [up x\|y\|z]` | the largest lean of the walls from the vertical and where it is: a vase by the formula (one of two spirals: see "Two spirals"), any other part by its triangles (outwards and inwards, and flat ceilings). `up`: which axis of the part points up in the printer, z when left out |
| `view.lean on\|off [up x\|y\|z]` | the active part is coloured by its lean, corner by corner of its triangles: grey blue = upright, warm = as much as the limit, red = more. For this run only, not logged |

**Ways.** Structure > Vase (set direct: Applications > Vases) opens a panel: section, height, a table height / radius / twist with rows to add and take away, wall, floor. Enter or Tab takes a number and shows the vase as it would be, with volume and lean; Enter once more makes it. An emptied place of the table: no point there. Right click on a vase: Change vase.

**Two spirals** (since 0.0.99). `vase.make section lobes 5 depth 6 height 100 radius_at 0 30 50 40 100 28 twist 60 counter ratio golden` is ONE part and one row; `vase.change` changes every number of it. With a wall it is hollow all through: the united outside less the united hollows, no wall of the one stands in the hollow of the other. A change makes the union anew: 2 to 8 seconds for 3 to 8 lobes, a minute for 24, twice that with a wall.
- *The two do not unite* (rare: a drawn section with arcs about its zero point; two sections that nearly fall together just at the rim): the answer says NOT UNITED and why, and the vase is a PAIR: two bodies in one model that run through each other. STEP and STL write both into one file; `list` and the tree say it; a pair takes no steps, holes or cuts. A few degrees more or less often unite it. `set vase.counter_refused refuse`: then nothing is made.
- *The panel*: the row Counter: none, an angle, or a ready ratio. The two spirals are shown at once as coarse nets, one through the other, which from outside is the look of the union. The exact union is made meanwhile; when it is there the panel says volume, lean and that it is one body, or why not. Another number drops what is being made. OK before it is ready: the vase is made as soon as it is.
- *Lean*: `measure lean` answers for the outside of the united body: by the formulas of the two spirals when the steepest place lies outside, else by the triangles; the answer says which.
- *STL*: closed; every wall a regular net of its own, not one net of rings (about 2 MB for 100 mm). Solid, it has one closed outline at every height: the vase mode of a slicer can follow it. The creases where the spirals cross are sharp.
- A circle about the axis has no second spiral, and without any twist there is none: refused.

**Printing.** The answer names the largest lean of the wall; more than the limit (45 degrees) prints with overhang, and the answer warns. The STL of the PART ALONE always stands upright (its Z is up), whatever the settings: select it and File > Save STL. In the STL of the whole PROJECT it stands as it stands in the project. With Z up (`up axis z`) that is upright. With Y up (what a new project starts with) a vase on XY lies in the view: `turn row "Vase.1" axis x angle -90` stands it up, or draw its section on XZ; then `export.up_axis z` is right as well.

**What it takes afterwards.** Its flat top is `1 top`, its foot `1 bottom`: `sketch cut on 1 face top`, `sketch add on 1 face top`, holes in the floor, bodies on the rim, arrays along its ridges (`array ... along edge`). Cuts THROUGH the free-form wall are made like any other cut (since 0.0.71; see "Arrays and negative bodies"); a tool that only grazes the wall is refused with the reason. A hole through the wall of a hollow vase is technically allowed but not done in vases: the vase mode of a slicer breaks there, and since 0.0.91 the answer warns ("the wall of Vase.1 is open here"). Fillets on rim and foot work on smooth sections (lobes; a sketch of tangent arcs) and take from 17 seconds to more than a minute.

**What is refused** says the height and what to change: points that do not rise from 0 to the height; a radius that falls to 0 (also between two points of a smooth curve); a twist too fast; a wall too thick (the answer names the thickest that fits); a sharp corner between an arc and its neighbour under a wall while the size changes; round corners that do not fit.

| Setting | Start | |
|---|---|---|
| `vase.section`, `vase.height_mm`, `vase.radius_mm`, `vase.between` | lobes 6, 150, 40, smooth | what a command takes that does not say it; the panel starts with them too |
| `vase.wall_mm`, `vase.floor_mm` | 0, 2 | wall of a new vase (0: solid), and the floor when a wall is given without one |
| `vase.counter` | off | a second spiral for a vase whose command and panel say nothing of it: off, an angle, or `ratio golden` |
| `vase.counter_ratio` | golden | the ratio when a command says `counter ratio` and no number |
| `vase.counter_ratios` | golden, 2, 3/2, 1 | the ready ratios of the panel; `steep=2.5` gives a number a name |
| `vase.counter_refused` | pair | two spirals that do not unite: `pair` or `refuse` |
| `vase.counter_exact` | on | the panel makes the exact union in the background; off: only when the vase is made |
| `vase.counter_coarse_mm` | 0.5 | how far the coarse nets of the panel may lie from the wall |
| `vase.lean_limit_deg` | 45 | from this lean on the answers warn and the view is red. Thinner layers and wider lines allow more |
| `vase.lean_color_calm`, `vase.lean_color_limit`, `vase.lean_color_over` | #8fa8c0, #ffb020, #e01010 | the colours of `view.lean` |

Examples: `vase-six-lobes.cdf`, `vase-star-turn-back.cdf`, `vase-ribs.cdf`, `vase-ornament.cdf`, `two-spirals.cdf`.

Example (run) of two spirals: `vase.make section polygon 5 round 3 height 60 radius_at 0 20 25 26 60 20 twist 40 counter ratio golden; vase.change row "Vase.1" counter 15; measure lean; vase.change row "Vase.1" counter off`

Example (run): `vase.make section lobes 6 depth 8 height 60 radius_at 0 20 25 30 60 22 twist 40; vase.change row "Vase.1" wall 1.2 floor 2; measure lean; view.lean on; vase.list; view.lean off`

## Gears (the add-on `gears`: gears.make, gears.pair, gears.change, gears.list; since 0.0.73)

A gear is an ordinary part that keeps its numbers, like a vase: it is made anew from them, and its teeth are one of these numbers. It stands on z = 0, its axis is +Z through the origin, a tooth points to +X. The outline is computed from the tool that would cut it (a toothed bar with round corners that rolls on the pitch circle), with the hollow foot of small gears; no cutting in small steps.

| Form | What it does |
|---|---|
| `gears.make teeth <n> module <mm> width <mm>` | a gear. The pitch circle (on it two gears roll on each other) has the diameter module x teeth |
| `... profile involute [angle <deg>]` | the usual teeth; `angle`: how much the sides of the tool lean (20) |
| `... profile cycloid [roll <modules>]` | teeth as in clocks; `roll`: radius of the rolling circle (3). Gears of a pair need the same |
| `... shift <modules>` | the tool stands this much further out (involute only): stronger feet for few teeth |
| `... helix <deg> [herringbone]` | slanted teeth, + like a right-hand screw; `herringbone`: two halves with opposite slant (25 degrees when none is said). Module, angle and heights are then meant square to the tooth: the pitch circle grows by 1 / cos(helix) |
| `... inner [rim <mm>]` | a ring with teeth inside; `rim`: material behind their feet |
| `... bore <mm>` | diameter of the hole in the middle |
| `... backlash <mm>` | the play between two gears made with it, along the pitch circle: each has teeth thinner by half of it |
| `... endchamfer <mm> [endangle <deg>]` | a cone takes the corners of the teeth off at both ends: so much at the tip, at this angle to the end face. `endchamfer 0`: none |
| `... addendum <m> dedendum <m> round <m>` | height of the teeth above and below the pitch circle and the round corner of the tool, in modules |
| `... tolerance <mm>` | the largest distance of the arcs from the true curve |
| `... name <text>` | its name; `Gear` when left out |
| `gears.pair teeth <n1> <n2> ...` | two gears that run in each other: the first at the origin, the second beside it on X with a gap where the first has a tooth. `shift`, `bore`, `addendum` take one or two numbers. `inner`: the second is a ring around the first. They are free of each other afterwards. One undo takes both back |
| `gears.change [row <gear>] ...` | the same words (not `inner`). What is not named stays; so do place, name, colour, material and later steps |
| `gears.change ... teeth off` / `teeth on` | the blank (a disc of the tip diameter; of a ring: with a hole of the tip diameter), and the teeth again. A number of teeth brings them back too |
| `gears.change ... misfit refuse\|resize\|cut` | what happens when bore or later holes and the teeth are in each other's way; else the setting `gears.misfit` decides |
| `gears.list [row <gear>]` | the numbers, with the line that makes the gear (not logged) |

**The pair is checked** before it is made: turned through one tooth pitch in `gears.mesh_positions` positions. The answer names the smallest gap, and how many teeth are in contact on average (involute). Teeth that would foul are refused. Without `addendum` the teeth of a ring get lower by themselves when full ones would come too near to the feet of the wheel.

**What it takes afterwards.** Everything that stays inside the feet of the teeth (of a ring: outside) is done to the plain blank under them: pockets, hubs, fillets in the bore, holes of other parts, also with slanted teeth. What reaches into straight teeth goes as far as the kernel can; into slanted teeth it is refused.

**What is refused:** pointed teeth; feet hollowed out too far (`gears.undercut_most_percent`); teeth of a ring that reach inside the base circle (where the involute ends); a rolling circle that does not fit; a bore that leaves too little material (`gears.wall_least_modules`; `gears.misfit` resize makes it smaller, cut leaves it; one that would cut the gear apart is always refused); an end chamfer larger than the teeth. The answer says what to change. Teeth on a cone (bevel gears) and worms do not exist yet.

**Bore, holes and teeth in each other's way** (`gears.misfit`): `refuse` (start): nothing is changed; `resize`: the bore gets the largest size that fits (a hole made later is never resized, that is refused); `cut`: a thin wall is taken as it is, later holes may cut into the teeth. The panel asks and keeps the answer as the setting.

| Setting | Start | |
|---|---|---|
| `gears.teeth`, `gears.module_mm`, `gears.width_mm`, `gears.profile` | 20, 2, 10, involute | what a command takes that does not say it; the panel starts with them too |
| `gears.angle_deg`, `gears.roll_modules`, `gears.helix_deg` | 20, 3, 25 | pressure angle; rolling circle; slant of a herringbone gear |
| `gears.backlash_mm`, `gears.rim_modules` | 0.1, 2.5 | |
| `gears.addendum_modules`, `gears.dedendum_modules`, `gears.round_modules` | 1, 1.25, 0.38 | |
| `gears.endchamfer_modules`, `gears.endangle_deg` | 0.25, 45 | never more than a fifth of the width by itself; 0: none |
| `gears.tolerance_mm` | 0.001 | |
| `gears.undercut_most_percent`, `gears.tip_least_modules`, `gears.wall_least_modules` | 30, 0.04, 1 | limits: necks thinner by this much, tips narrower than this, less than this under the teeth |
| `gears.misfit`, `gears.mesh_positions` | refuse, 24 | |

Examples: `gear-pair.cdf`, `gear-herringbone.cdf`, `gear-ring.cdf`.

Example (run): `gears.make teeth 24 module 2 width 10 bore 8 helix 20; sketch cut on 1 face top; circle at 14 0 radius 3; extrude height 4; gears.change row "Gear.1" teeth 30; gears.change row "Gear.1" teeth off; gears.change row "Gear.1" teeth on; gears.list; gears.pair teeth 18 60 module 1 width 6 inner`

## Body, part, instance: the parts list (0.0.75)

A BODY is the shape, a PART is what is bought or made (a body, its material, density, strength, coating, article number, colour), an INSTANCE is a row of the tree. Rows of a library with the same numbers share one body; rows with the same body and the same words are one part. The words belong to the part, whatever row they are given to.

| Form | What it does |
|---|---|
| `parts [all\|shown]` | the parts list, a line per part: number, count, designation, norm, words, mass of one and of all, article number or `not entered`, model, key, rows. `shown`: hidden rows are not counted (setting `parts.count`). A question: not logged. Tools of other parts (the body of a cut, a fuse, a common, a negative) are left out; a bolt never is |
| `fasteners.<part>`, `pins.<part>`, `bearings.ball` `... [strength <s>] [material <m>] [coating <c>] [density <g/cm3>]` | the execution. It is looked up in the file of the norm (`addons/fasteners/iso-4017.lua` ...): the first row that is on and fits gives the words left out; `zinc` finds `zinc plated`. No such row: refused with the list; switched off: refused. None of the words: nothing is said (setting `<library>.execution`). With all numbers typed the words are taken as they are |
| `part set [row <rows>] <word> <value\|off> ...` | other words for the part of these rows (the selected ones when `row` is left out): `material`, `density`, `strength`, `coating`, `article`, `color`. When the part stands elsewhere too, the named rows get a part of their own on the same body, and the answer says so. An array gives its first one, a single member of an array is refused |
| `part set row <row> all ...`, `part set part <n> ...` | every instance of that part. The log names a row, never the number: numbers are given anew |
| `replace [row <rows>] [all] [except <rows>] with part <n>` | the rows become that part; they stay where they are |
| `replace ... with row <name>` | the same, the part named by one of its rows (the form of the log) |
| `replace ... with fasteners.bolt size M10 ...` | a part of a library, made when it is not there. Another size: another body, the holes are made anew, a row named after its part is called after the new one. The same model: no geometry is touched. `length` left out: that of the row it replaces |
| `replace part <n> [except <rows>] with ...` | every instance of a part, or all but some |

`material` and `color` (below) given to SOME instances of a part are written as `part set row ...` into the log and split them off (setting `parts.on_one` = `split`; `all`: every instance changes, as before 0.0.75). In an older project the line means what it meant: the row and its instances.

The key: 16 hex digits (FNV-1a) of norm, model with all numbers, material, strength, coating; of an own part its shape (corners rounded to 1e-6 mm, faces, volume) instead of norm and model. Article number and colour are not in it. Two own parts with one key are exact copies: `parts` says so and links nothing.

When the row that carries a body is deleted or replaced, the body goes to the next row that shares it. Not when that body is cut by, fused or crossed with other parts where it stands: then the line is refused and says how to go on.

| Setting | Start | |
|---|---|---|
| `parts.on_one` | split | `split` or `all` |
| `parts.count` | all | `all` or `shown` |
| `parts.shades` | on | parts on one model that would look alike are drawn darker and lighter by turns; STEP gets the same colours |
| `tree.group` | part | folders of the tree by `part`, by `body`, or `off` |
| `tree.fold_from` | 10 | a folder with this many rows or more starts folded |
| `tree.bodies` | on | the body lies inside its part in the tree |
| `fasteners.execution`, `pins.execution`, `bearings.execution` | empty | the execution of a command or button that names none: `strength 8.8 coating zinc` |

Example (run): `rect from 0 0 to 60 40; extrude height 10; fasteners.bolt size M8 length 30 strength 8.8; place dx 20 dy 20 dz 10 row "Bolt M8x30.1"; fasteners.bolt size M8 length 30 strength A2-70; place dx 40 dy 20 dz 10 row "Bolt M8x30.2"; parts; part set row "Bolt M8x30.2" article 4711; replace row "Bolt M8x30.1" with part 3; replace row "Bolt M8x30.1" with fasteners.bolt size M10 length 30 strength 8.8; parts`

## Materials and colour

| Form | What it does |
|---|---|
| `material name <name> [row <row>]` | the material of the part (the selected rows when `row` is left out) from `library/materials.lua` (colour and mass); `material off [row <row>]` |
| `color hex #rrggbb [row <row>]` | a colour of its own for the part (wins over the material); `color off [row <row>]` |

Example (run): `part name A; rect from 0 0 to 10 10; extrude height 5; select row A; material name "Steel S235"; color hex #c04020; color off; material off`

## Marks, fix, join

| Form | What it does |
|---|---|
| `fix [row <row>] on <part> mark <mark> [flip]` | the row (a bolt) is put with its origin on the mark and its Z along the normal of that sketch (`flip`: the other way); it follows the part from then on. `fix [row <row>] off` frees it |
| `join [row <part>] mark <mark> to <other> to_mark <mark>` | the part is moved (not turned) so that its mark lies on the axis through the mark of the other part, and follows that part; along the axis it keeps its place. A second join of the same part is only checked. `join [row <part>] off` |

Typical: a mark 15 mm from the left edge in the sketch of one plate, a mark 15 mm from the right edge in the other, join them, fix the bolt on one mark: move either plate and the bolt and both holes stay right.

Example (run): `part name Plate; rect from 0 0 to 60 40; mark name A at 15 20; extrude height 10; part name Cover; rect from 0 0 to 60 40; mark name B at 45 20; extrude height 5; bolt size M8 length 30; fix row "Bolt M8x30.1" on Plate mark A; join row Cover mark B to Plate to_mark A; fix row "Bolt M8x30.1" off; join row Cover off`

## Export

Since 0.0.91 `step file` and `stepall` answer with the file, its size and what is in it; `stl file` names the size too. In the window the STL settings are on the page STL of the settings window.

STEP and STL are written by the ribbon (File > Save STEP, Save STL) and by the MCP tools `cad_save_step` and `cad_save_stl`. In a script the words are:

| Form | What it does |
|---|---|
| `step file <path> [row <row>]` | the row as a STEP file (the selected row when `row` is left out; exactly one) |
| `stepall file <path>` | the whole project as one STEP file, every part at its place |
| `stl file <path> [row <row>] [pose own\|project]` | the row as STL (threaded standard parts with their real thread; the selected row when `row` is left out; exactly one). `pose` (since 0.0.77) for ONE part: `own` = in its own coordinates, upright as it was built; `project` = as it stands in the project, moved and turned; left out: the setting `stl.pose` (`own`) |
| `stlall file <path>` | the whole project as STL |

`file` has no default: a line without it is refused (`! step: file is missing`). A path with spaces needs no quotes (it is the rest of the line up to the next name).

**Triangles in STL of any body** (since 0.0.82). `stl.mesh` = `regular` (default): every curved face is a net along its own directions with nearly square cells, flat faces are filled evenly, an edge is one row of points for both faces, the net is fine only where something is small. The answer says `regular nets, sides at most about 2.067 mm`; when the volume asked for a finer chord, that too. A body with a face that cannot be laid out is written with the triangles of its faces, and the answer says so. `stl.mesh` = `faces`: as before 0.0.82.

| Setting | Values | What it does |
|---|---|---|
| `stl.mesh` | `regular` (default), `faces` | regular nets on every body, or the triangles that the faces need (long and thin, small files) |
| `stl.grade` | 2 (default), 1.2 to 3 | how many times longer a side may be than the one beside it |
| `stl.deviation_mm` | 0.1 (default) | (since 0.0.91) the largest distance of a triangle from the true surface |
| `stl.angle_deg` | 20 (default) | (since 0.0.91) the largest angle between neighbouring triangles along a curved direction; 0: only the distance counts |
| `stl.warn_mb` | 30 (default) | (since 0.0.91) the answer of `stl file` warns when the file is larger |
| `stl.edge_mm` | 0 (default) or mm | the longest side; 0: a thirtieth of the size of the body (flat faces a tenth). Vases: below |
| `view.mesh_lines` | `off` (default), `stl`, `screen` | draws the triangles over the bodies: those an STL file gets now, or those of the picture; the button Mesh in View > Show goes through the three |

**Triangles in the STL of a vase** (since 0.0.77). `stl.deviation_mm` (0.1) is the largest distance from the true surface and `stl.angle_deg` (20) the largest angle between neighbouring triangles; the regular net goes before meeting the two numbers exactly. `stl.chord_mm` is the old name of `stl.deviation_mm`; its old starting value 0.01 counts as not set. A vase is written as a regular net made from its numbers: rings with the same number of points each, ridges kept as lines of the net, foot and top filled evenly; the answer says `a regular net, 148 rings of 174 points, spacing at most 1.56 mm`. Holes, dimples and other cuts are joined into it (`joined to 48 cuts`). A cut that reaches the foot or the rim, or cuts that form a ring around the vase, get regular nets on the faces instead (since 0.0.82); the answer says `not as one net of rings:` and why.

| Setting | Values | What it does |
|---|---|---|
| `stl.vase_mesh` | `regular` (default), `faces` | the regular net, or the triangles of the faces as before |
| `stl.edge_mm` | 0 (default) or mm | the longest spacing of the net at the widest place; 0: an eightieth of the height or width, with a wall at most 3 times its thickness (coarser with a deviation above 0.1). The deviation makes it finer where it must |
| `stl.flat_faces` | `even` (default), `plain` | with `stl.mesh faces`: the flat faces of every body with well shaped triangles and points inside, or with as few triangles as possible |
Setting `stl.pose` = `own` \| `project`: how the STL of one part is written when the line says nothing (since 0.0.77; the button Print > As placed).

Setting `export.up_axis` = "same" \| "y" \| "z" turns the export so that this axis points up (slicers want "z").

**Bodies that only take material away** (since 0.0.74) are left out by `stepall`, `stlall`, the export of an assembly and the MCP tools without a part: negative bodies, and tools of `cut` that have no material, come from no library, add-on or STEP file and are not cut, joined or drilled by another body. The answer names them: `saved all.step; left out, because they only take material away: "Hole D5.1"`. `set export.tools on` writes them like parts (default `off`); `step file a.step row "Hole D5.1"` writes one in either case.

**A path with blanks** stands in double quotes in every command that takes a file: `shot`, `step`, `stepall`, `stl`, `stlall`, `save`, `open`, `step.open`, `icons dump`, `icons sheet`. A `;` in quotes does not end a command.

**A part that is not cut as it should be** (since 0.0.71; `list` says NOT cut and why) is written by `step`, `stepall`, `stl`, `stlall`, the buttons and the MCP tools with a warning that names the part, in the answer and in the status line. With the setting `export.failed_cut refuse` (default `warn`) no file is written; the word `anyway` at the end of the line writes it nevertheless (`stl file half.stl row House anyway`; MCP: `anyway: true`).

Example (run): `part name A; rect from 0 0 to 20 20; extrude height 5; step file a.step row A; stepall file all.step; stl file a.stl row A; stlall file all.stl`

## Script words (for tests, `--run` only)

These words drive the window without a screen and are not part of a project (they are not written to `project.cadaster`). Words are separated by `;`.

| Form | What it does |
|---|---|
| `size <w> <h>` | the size of the window in pixels |
| `move <x> <y>` | the mouse moves to the point (two bare numbers; the tree command is `move row <row> to <assembly>`) |
| `click <x> <y>`, `rclick <x> <y>`, `dclick <x> <y>` | left click, right click, double click |
| `drag <x1> <y1> <x2> <y2>`, `rdrag ...`, `mdrag ...` | drag with the left, right, middle button. They press that button: with the default `view.mouse middle_turns` `mdrag` turns the view and `rdrag` moves it; with `right_turns` the other way round. A way of 5 pixels or less (`mouse.click_pixels`) is a click: middle accepts, right opens the menu |
| `wheel <n>` | the wheel |
| `type <text>` | typed text |
| `key <k>` | one key: `enter`, `tab`, `esc`, `back`, a character, or `u+e004` for a key by its number (the buttons without a letter) |
| `log` | prints every command of the project so far, one per line |
| `shot <file.ppm>` | a picture of the window (`shot "my part.ppm"`: blanks need quotes, without them the line is refused) |
| `set <key>` | says the value of the setting now, its starting value and what it does (since 0.0.60; also typed, in macros and over MCP) |
| `shift on\|off`, `ctrl on\|off` | the key is held (or let go) for the clicks that follow |
| `set <key> <value>` | a setting; in a script for this run only (written to its file with `files`), typed in the window it is kept. Since 0.0.91 every setting can be set from the command line of the window, and the answer says `key: old -> new`. The keys of the look are checked: `view.theme dark\|light`, `view.tint_hue 0..360`, `view.tint_strength 0..100`, `view.accent #rrggbb`, `view.background theme \| #c1 \| #c1 #c2 \| #c1 #c2 #c3`, `view.background_middle 0..100`, `view.background_angle 0..360`; a wrong text is refused and the old value stays. For the mouse: `view.mouse middle_turns\|right_turns` (which button turns the view when dragged, the other one moves it), `move.turn_step_px 4` (the tool Move: the step of a turn, 15, 5, 1, 0.5 or 0.1 degrees, is the finest that is this many pixels of way or more at the distance of the mouse from the pivot), `move.shift_step_px 8` (the step of a shift, 100 to 0.01 mm, is the finest that is this many pixels or more at the zoom of the moment), `layout.tree_width 250` (pixels, 80 up to half of the window) |
| `files` | the run reads and writes the settings and library files beside the program (copy the program to an empty folder first); without it a run uses built-in texts and writes nothing |
| `list` | see "Project and files" |

Example (run): `size 1000 700; part name A; rect from 0 0 to 20 20; extrude height 5; move 500 300; click 500 300; key esc; drag 400 300 450 320; wheel 1; shot a.ppm; set sketch.show_grid 0; files; log`

**Answers and the exit code** (since 0.0.99 pre 1). Every line prints `<line> -> <answer>`; one that has nothing to say answers `done`. When a line was refused `--run` goes on, prints the refused lines at the end and ends with the exit code 1 (2: the words of the program were wrong).

| | |
|---|---|
| `cadaster --run "..." --refused ignore`, or `set run.refused ignore` in the script | the exit code stays 0, as before 0.0.99 pre 1 |
| `cadaster --run-strict "..."`, `--refused stop`, or `set run.refused stop` | nothing is run after the first refused line |
| `set` | lists all settings with their values |

## Differences from the older version of this file

- The standard part names carry a number: `"Bolt M8x30.1"`, not `"Bolt M8x30"`.
- `cut`, `fuse` and `common` are no longer limited to flat bodies (0.0.29).
- On the `bottom` of a body the second number of a sketch point runs the other way (see "Sketch").

## Interface commands and macros (since 0.0.30; not written to the project log)

| Command | What it does | Example |
|---|---|---|
| `ui` | lists every action of the interface with its id | `ui` |
| `ui <id>` | does what the button of that action does | `ui model.extrude` |
| `macro` | lists the macros in the folder macros | `macro` |
| `macro <name>` | runs macros\<name>.txt: one command per line, `#` starts a comment; stops at the first refusal and names the line; `{selected}` and `{last}` stand for the selected row and the newest row | `macro mirror-copy` |
| `ribbon` | lists the ribbon sets (every file of settings\ribbons) and marks the one shown (since 0.0.43) | `ribbon` |
| `ribbon set <name>` | shows that set and keeps its name in the setting `view.ribbon`; an unknown name is refused with the list of the names | `ribbon set direct` |
| `ribbon next` | shows the next set of the list (round) | `ribbon next` |
| `ribbon tab [<name>]` | (since 0.0.91) says which tab is open and the tabs there are; with a name, opens it | `ribbon tab Model` |
| `ribbon less on\|off\|switch` | the ribbon shows only its main tools: full-height buttons and rows with `level = "main"` (the button Less of the set direct; setting `view.ribbon_less`; since 0.0.45) | `ribbon less on` |
| `ribbon fold on\|off\|switch` | folds the ribbon away: only the tabs stay, a click on a tab shows its buttons over the view until a tool is chosen (the button at the right end of the tabs; setting `view.ribbon_folded`; since 0.0.45) | `ribbon fold switch` |
| `ribbon reset <set>` | writes the built-in layout of a built-in set into its file and keeps the file before as `ribbons\<set>.old.lua` (since 0.0.45). A `direct.lua` you never changed is replaced at the start anyway; a changed one is kept and a status line names this command | `ribbon reset direct` |
| `view front\|back\|left\|right\|top\|bottom` | the view from that side; the up axis of the project (`up`) stays up in the views from the sides (since 0.0.45) | `view top` |
| `view corner`, `view fit`, `view flip`, `view last` | the view from the corner, with the up axis of the project up; everything into the window; from behind (turned half round the upright of the screen); back to the view before the last view command or key | `view flip` |
| `view tree on\|off\|switch` | hides or shows the tree at the left (setting `view.tree_hidden`) | `view tree off` |
| `view full on\|off\|switch` | full screen: the ribbon folded and the tree hidden, or both back | `view full on` |
| `table` | the tables of the lists; a table of an add-on that is off is marked and refused | `table` |
| `table <name> [list]` | the rows with preferred and used (names: `thickness`, `fasteners`, `flange_presets`); the filter of the list applies | `table thickness list` |
| `table <name> fields` | the fields of a row, for `add` and `edit` | `table fasteners fields` |
| `table <name> prefer row <key> on\|off` | the mark preferred | `table fasteners prefer row M3 off` |
| `table <name> add <field> <value> ...` | a new row in the table's file | `table thickness add thickness 7 inside_radius 9 k_factor auto` |
| `table <name> edit row <key> <field> <value> ...` | changes fields of a row | `table thickness edit row 7 inside_radius 10` |
| `table <name> remove row <key>` | deletes a row; refused while the project uses it, with the names of the parts | `table thickness remove row 7` |
| `table <name> filter preferred on\|off` | the switch "only preferred" of the list | `table thickness filter preferred on` |
| `table <name> pin on\|off` | the list stays open after a choice | `table fasteners pin on` |
| `table <name> open` | opens the list window | `table thickness open` |
| `table <name> apply row <key>` | gives the row to the open panel, as a click does | `table thickness apply row 3` |
| `fasteners.bolt [size M8] [length 30] [name <text>]` | as `bolt` before. All numbers by name: `diameter pitch length across_flats head_height hole` |
| `fasteners.nut [size M8] [name <text>]` | as `nut` before |
| `fasteners.washer [size M8] [thick] [name <text>]` | as `washer` before |
| `fasteners.countersunk [size M6] [length 20] [name <text>]` | as `countersunk` before |
| `fasteners.capscrew [size M6] [length 16] [name <text>]` | as `capscrew` before |
| `fasteners.stud [size M12] [length 30] [pt] [name <text>]` | as `stud` before |
| `fasteners.threadform [angle <deg>] [row <row>]` | as `threadform` before |
| `fasteners.standard name <text> [row <row>]` | as `standard` before; `fasteners.standard off [row <row>]` |
| `fasteners.thread [circle <n>] diameter <mm> pitch <mm> [length <mm>]` | as `thread` before; `fasteners.thread [circle <n>] off` |
| `fasteners` | does nothing; lists the operations of the add-on |
| `pins.pin [diameter 6] [length 20] [name <text>]` | a parallel pin with a chamfer at both ends, on z = 0 along +Z; the chamfer from `addons/pins/pins-parallel.lua`; or all numbers: `diameter length chamfer` |
| `pins.dowel [diameter 6] [length 20] [name <text>]` | the same pin with a negative body of its own diameter: it cuts its hole into the parts it reaches |
| `profiles.bar [type <t>] [norm <n>] size "IPE 200" [length 1500] [material S235] [origin centroid\|box_corner\|box_center] [name <text>]` | a bar of a standard profile, standing on z = 0 along +Z. The size is enough when one norm has it, else the answer names the norms: `norm "EN 10219-2"`. Material left out: that of the norm; length and origin: the settings `profiles.length_mm`, `profiles.origin`. The project keeps the section written out (`outline "poly ..."`), so it needs no table |
| `profiles.list [type <t>] [norm <n>]` | the norms; with `norm` its sizes with their numbers, kg/m, materials and what is off. Not logged |
| `profiles.switch [type <t>] [norm <n>] [size <s>] [material <m>] on\|off` | switches the material when one is named, else the size, the norm, the type: `profiles.switch size "UPN 100" material A2 on`. Kept in the settings `profiles.off` and `profiles.on`; not logged |
| `profiles.cutlist` | the bars of the project, equal ones together: size, norm, material, length, count, metres, kg, as they are now. Length: the box of the piece along the axis of the bar. As a table: `table cutlist open` |
| `table profiles list` | the sizes of the norm the panel shows (only read; so is `table cutlist`) |
| `sheet.unfold_view [on\|off] [row <row>]` | shows a sheet part flat or folded; without on/off it switches. Interface, not model: not logged, not undone. Row: the active part when left out (when that has no bends: the selected one) |
| `sheet.bend_anim [row <row>]` | plays the unfolding and the folding once; nothing stays changed |
| `anim window on\|off` | only in `--run` scripts: animations start as in a window |
| `anim at <0..1>` | only in `--run`: the animation stands at this part of its time (starts the opening of the active part when nothing plays) |
| `anim end`, `anim bench [n]` | only in `--run`: ends it; measures n pictures |
| `sheet.unfold_animation` | on | off: the end state appears at once, no moving picture is made |
| `sheet.unfold_seconds` | 1.2 | time of one way, 0.1 to 10 s; Bend Anim takes 2.25 times this |
| `sheet.unfold_order` | together | one_by_one: by priority, equal numbers together |
| `sheet.edge_colors` | on | the edge faces (cuts across the thickness) of sheet parts have their own colors in the view, since 0.0.67; off: the color of the part |
| `sheet.edge_lighten` | 0.25 | how much white the square ones get, 0 to 1 |
| `sheet.square_tolerance_deg` | 1e-9 | so near to 90 degrees is square, 0 to 45; 0 = only exactly 90. For the colors, the top line of the view and `measure edgefaces` |
| `sheet.slanted_start`, `sheet.slanted_full_deg` | 0.45, 45 | how much of `colors.sheet_slanted` a face has that is just not square, and at how many degrees from square it has all of it; even between |
| `section [row <sketch>] on\|off\|switch\|flip` | shows the bodies cut open by the plane of any sketch (since 0.0.53; `row` left out: the open sketch, without one the plane XY; for `off` and `flip` the section that is on). `flip` takes away the other half, which then stays the same half when the view turns. One section at a time. The cut face is closed (since 0.0.54; color `colors.section_face`). Only the picture: not logged, not undone; `section` alone says what is on. F3 is `section switch` | `section row Sketch.1 on` |
| `set sketch.through off\|on` | `off` (default): a sketch is hidden by the bodies in front of it; `on`: drawn on top of them (since 0.0.53) | `set sketch.through on` |
| `set sketch.circle_typed diameter\|radius` | what a number means that is typed while a circle is drawn (since 0.0.77; `diameter`) | `set sketch.circle_typed radius` |
| `set sketch.typed_angle axis\|last` | the typed angle of a line counts from the X of the sketch, or from the line before it (since 0.0.77; `axis`) | `set sketch.typed_angle last` |
| `set stl.pose own\|project` | the STL of one part: as it was built, or as it stands in the project (since 0.0.77; `own`) | `set stl.pose project` |
| `set section.side towards_viewer\|normal\|against` | the half a new section takes away: the one nearer to you (default; it follows the view), the one the normal of the sketch points to, or the other one | `set section.side normal` |
| `set boolean.way many\|one` | (since 0.0.89) how the tools of a part (`cut`, `negative`) are cut out of it. `many` (default): tools that follow each other in one pass, also those that go through each other: from four tools on, and any number where the part or a tool has free-form or twisted walls or edges; what that way refuses goes one by one. `one`: one after the other, as before |
| `set boolean.proof near\|whole` | (since 0.0.89) what is proved after a cut before it is taken. `near` (default): the faces that the cut made, their edges, where they join the rest, and lines through the place. `whole`: the whole body after every cut. `step`, `stepall`, `stl` and `stlall` prove the whole body of every part that was cut in the general way once in either case and write nothing when it fails (`anyway` writes it nevertheless) |
| `set boolean.proof_behind on\|off` | (since 0.0.90) the window proves the whole body of a part that was cut in a thread, while the work goes on (default `on`). A fault marks the part in the tree and names the step and the place; nothing is undone. A newer change of the part starts it anew. An export takes the finished answer, or proves and waits. `--run` has no such thread: use `prove` |
| `set cut.keeps applied\|live` | (since 0.0.90) what the buttons Cut, Fuse and Common and their panel do. `applied` (default): the part keeps the cut, the tool is free. `live`: the part follows the tool. Commands say it themselves with `apply` |
| `set sketch.over_edge cut\|refuse` | an outline on a face that touches the edge of the face or reaches over it: `cut` (default): a cut takes what lies in the material, an add adds the whole outline; `refuse`: the pull is refused. Asked for new lines only, never for the lines of a file (since 0.0.74) | `set sketch.over_edge refuse` |
| `set export.tools off\|on` | `off` (default): negative bodies and cutting tools are left out of the STEP or STL file of an assembly or the project (since 0.0.74) | `set export.tools on` |
| `set sketch.inner_outlines holes\|ignore` | an outline inside a picked one (`outline 1`, `run ...`) is a hole in it (default), or only those named after `hole` are. The log line says `inner holes` or `inner ignore` | `set sketch.inner_outlines ignore` |
| `set model.delete_repeated refuse\|apart` | deleting what an array repeats (or the part an array hangs on): `refuse` (default) or `apart`: the array is taken apart first. The log line then ends in the word `apart` | `set model.delete_repeated apart` |
| `set model.keep_tool on\|off` | `off` (default since 0.0.91): a tool that has cut (`cut`, `negative`, their arrays) and the other part of `fuse`, `common`, `sheet.box` is hidden; `on`: it stays shown. A hidden row is not exported. A settings file of an older version holds `on` | `set model.keep_tool on` |
| `set view.right_menu tools\|list` | (since 0.0.91) the right click on what is selected: a menu of tools (buttons: Cut, Move, ...), or the menu of words | `set view.right_menu list` |
| `set sketch.after_pull close\|stay`, `set sketch.tool_at_start none\|rect` | (since 0.0.91) a pull of the window closes its sketch (`close`); no drawing tool is on unless chosen (`none`) | `set sketch.after_pull stay` |
| `set view.active_edge_pixels`, `view.selected_edge_pixels` | (since 0.0.91) width of the edges of the active part and of what is selected; 0: one pixel more than other edges | `set view.active_edge_pixels 1.5` |
| `set view.active_edge_brightness`, `view.selected_edge_brightness` | (since 0.0.91) 0 to 1: how much of the mark colour the edges inside the outline carry (1) | `set view.active_edge_brightness 0.3` |
| `set colors.selected_last`, `view.selected_last_opacity` | (since 0.0.93) the face or part selected last: its colour (#ffd800) and how much of it lies over its faces (0.05); all other selected ones have `colors.selected` and `view.selected_opacity` | `set colors.selected_last #ffd800` |
| `set view.selected_outline_pixels` | (since 0.0.93) width of the outline round every selected face, 1 to 20 (3) | `set view.selected_outline_pixels 4` |
| `set files.open_into add\|replace\|ask` | a file opened into a project that is not empty is added (default), takes its place, or a list asks; a typed line is never asked: added (since 0.0.81) | `set files.open_into ask` |
| `set app.one_window on\|off` | a start with a file hands it to the window that is open (since 0.0.81; `on`) | `set app.one_window off` |
| `set app.start_slow_s <seconds>` | when the start of the window took longer than this (`3`), the status line says how long and the two slowest things; `0`: never. Every start is written to `work\start.log` (since 0.0.84) | `set app.start_slow_s 10` |
| `set view.mesh_adaptive on\|off` | the triangles of the screen follow the size of every part on the screen (since 0.0.81; `on`) | `set view.mesh_adaptive off` |
| `set view.mesh_pixels <0.05..20>` | how far they may lie off the true surface, in pixels (`0.5`) | `set view.mesh_pixels 0.25` |
| `set view.mesh_most <n>` | no part gets more triangles for the screen than this by zooming in (`200000`) | `set view.mesh_most 100000` |
| `set view.mesh_unseen wait\|make` | hidden parts and parts outside the window get theirs when they are seen (default), or at once | `set view.mesh_unseen make` |
| `set files.dialog system\|typed` | how Open, Open STEP, Insert, Save as, Save part, Save STEP and Save STL ask for a file: `system` (default on Windows) = the file window of Windows; `typed` (default elsewhere) = a typed name, a list of files, the folder exports. Scripts, macros and MCP never open a window. Kept with the interface settings, never in the project log (since 0.0.55) | `set files.dialog typed` |
| `set names.number always\|on_clash` | how a name you give is numbered: `always` (default) or only when it is taken (setting `names.number`; kept with the interface settings, never in the project log; rows that are there keep their names) | `set names.number on_clash` |
| `set view.seams on\|off\|switch` | shows or hides the seam edges of round faces (setting `view.seams`, default `off`; kept with the interface settings, never in the project log; since 0.0.48). Hidden seam edges are not drawn, lit, picked or snapped to | `set view.seams on` |
| `icons reload` | reads `icons\icons-set.txt` and `icons\icons-roles.txt` again, so an edited drawing is seen at once; says how many lines were skipped. Needs a run that uses files (in a script: after `files`) | `icons reload` |
| `set addons.<name> on\|off` | switches an add-on (since 0.0.44; today one: `sheet`). Off: no tab, button or corner-menu line of it in any set; its commands typed or clicked (`sheet.plate`, `ui sheet.flat`, the old words `tray`, `box`, `flat`, `clashes`, `flange`) are refused with `! the add-on sheet (sheet metal) is off; switch it on with: set addons.sheet on ...`. Reading a project file is not refused: a project with sheet commands still opens. A `--run` script types its commands, so its `sheet.*` lines are refused while the add-on is off | `set addons.sheet off` |

The ribbon is a SET file settings\ribbons\<name>.lua (since 0.0.43; before it was
settings\ribbon.lua, which is moved to ribbons\default.lua once): one row per button, with tab,
group, label, icon, tip and `run` (a command line; several commands separated by `;`), and
optionally `height = "full"|"third"`, `show_label = true|false` (since 0.0.44; the older
`size = "large"|"row"|"icon"` is still read), `soon = true` (not built yet: dimmed, a click only
says so, no `run` needed) and `menu = { { label = ..., icon = ..., run = ... }, ... }` (a corner
menu: the arrow at the bottom right of the button opens the list of these lines; a row with a
menu and no `run` is a row "More": a click anywhere opens the list) and `level = "main"` (the
row stays with `ribbon less on`; since 0.0.45). The rows of
an add-on are not in the set file: the add-on keeps them in addons\<name>\ribbon-<set>.lua and
puts its tab into the shown set while it is on. Beside the rows a set may say `captions = "plain"|"strip"|"none"`,
`height = <pixels>`, `group_corners = true` (a box at the right end of every group name lists all
tools of the group; since 0.0.45) and `groups = { { tab = "Modeling", group = "Draw", menu = {...} },
{ group = "Utilities", corner = false } }` (extra lines of the list of a corner, or no corner). Built-in sets: `default`, `direct`. File > Settings > Ribbon edits the set
that is shown. Files no longer lie beside the program: settings\, library\, macros\, work\ (the
working project), projects\, parts\, logs\, exports\.

## The look of the window (0.0.100)
No new command. New names for `set`: `colors.ribbon|captions|tree|chosen|strip|frame|text_on`, `layout.icon_large_most`,
`layout.icon_small_most`, `numbers.gui.look.*`, `numbers.gui.window.hints`, `numbers.gui.ribbon.names`.

## Added in 0.0.101
| Heading | Command | What it does | Example |
|---|---|---|---|
| Sketch | `delete line <n> [<n>...] [circle <n>...]` | removes lines, arcs and circles of the open sketch; an outline that loses one stays as open chains; the others KEEP their numbers (since 0.0.102); a size on a removed piece goes with it; in a sketch a body is made of, the body is made again without the piece or nothing changes | `delete line 0 2` |
| Sketch | `delete circle <n> [<n>...]` | the same for circles alone | `delete circle 0` |
| Interface commands and macros | `ribbon list [<set>]` | every button of a set (the one shown): tab, group, label, what it sends, state (built, not built, grey and why) | `ribbon list direct` |

New names for `set`: `view.show_axes`, `view.show_sizes`, `view.show_sketches`, `view.show_aux` (on|off), `mouse.tab_wheel normal|inverted`.

## Added in 0.0.102 (sketches)

| Group | Command | What it does | Example |
|---|---|---|---|
| Sketch | `chain points <u> <v> ... arc <u> <v> around <u> <v> [left\|right] points ...` | an open chain of lines and arcs | `chain points 0 0 40 0 arc 40 20 around 40 10 left points 10 20` |
| Sketch | `sketch ... origin_lines on\|off` | with every form of `sketch`: two endless helper lines along U and V through the origin of the sketch; none when the pair is left out. One command, one undo. The window always writes the pair, as the setting `sketch.origin_lines` says | `sketch xy origin_lines on` |
| Sketch | `delete size line <n> [circle <n>]` | takes set sizes away; the pieces stay | `delete size line 3` |
| Sketch | `movepiece line <n> [<n>...] [circle <n>] [start <n>] [end <n>] by <u> <v>` | moves single pieces, or one end of a line; what hangs on them stretches | `movepiece line 1 by 5 0` |

New names for `set`: `sketch.origin_lines on|off`, `sketch.tangent_hold_degrees` (20), `keys.line_arc` (Space), `keys.close_chain` (F5), `keys.take_back_piece` (Backspace), `colors.helper_axis`, `colors.region`, `colors.region_over`, `numbers.gui.display.region_lift`.

Changed: Enter, a middle click and Esc end a chain OPEN (the outline closes by a click on its first point or by the key of `keys.close_chain`). The sign of a typed height is its way: minus is against the normal of the sketch, so a cut into a face is `-5`. In scripts the names of keys are lower case: `key enter`, `key esc`, `key tab`, `key back`.

## Changed in 0.0.103

No new command. In the window: the fields beside the mouse while a line or an arc is drawn are, from the top, the place of the point (X and Y in one row), Length and Angle (Radius and Turn), and the way from the point before in X and in Y. A number typed while a drawn line is picked no longer runs `len`. The words of the commands are unchanged (`chain points <x> <y> ...` always meant the place in the sketch).

## Added in 0.0.104 (the zoom of the wheel)

| Group | Command | What it does | Example |
|---|---|---|---|
| Interface commands and macros | `tick <seconds>` | the clock of a view that is on its way goes on by so many seconds; the answer says the zoom and its goal | `anim window on; wheel 3; tick 0.05` |

New name for `set`: `view.zoom_seconds` (0.2; 0 = the wheel zooms at once). `anim window on` lets the `wheel` of a script take its time (it moves only by `tick`); without it, and in `.cdc` scripts, `wheel` and `shot` show the goal at once.

## Added in 0.0.105 (a show, naming things, the command line)

Names: `button "tab | group | label"` (as `ribbon list` writes it; tab and group may be left out; `"... > line"` is a line of
the corner menu), `tab "name"`, `line "text"` (of the open list), `field "label"` (of the hole panel and the panels of tools),
`row "name"` (of the tree), `at u v` (of the open sketch), `point x y z`.

- `where <name>` (script:where): the place in pixels.
- `hover <name>` (script:hover): the mouse goes there.
- `click|rclick|dclick <name>` (script:click_on for a left click in the table form).
- `mouse_down [left|middle|right] <x y | screen x y | name>`, `mouse_up [button] [place]` (script:mouse_down, script:mouse_up).
- `theatre <file.cdc> [every <seconds> into <folder>]` (script:theatre).

Calls of a show (`ui:`):

- `tab("View")`: opens a tab.
- `press("Modeling | Draw | Rectangle")`, `press{button=, tab=, group=, line=, mouse=}`: presses a button or a line of its menu.
- `move{button=|field=|row=|line=|at={u,v}|point={x,y,z}|screen={x,y}|view=true}`: the cursor goes there.
- `click{<place>, mouse=, double=}`: presses there (no place: where the cursor is).
- `hold{<place>, mouse=}`, `release{<place>}`: a button of the mouse stays down, and goes up.
- `drag{from={<place>}, to={<place>}, mouse=}`: both in one.
- `wheel(3)`, `wheel{turns=-3, <place>}`: turns the wheel.
- `type("120")`: types letter by letter.
- `key("enter")`: enter, tab, esc, back, delete, f1, left, right, up, down, or a key of the settings.
- `wait(1.5)`: seconds.
- `say("text")`, `say{text=, at="cursor"|"top"|"bottom", seconds=, wait=false}`: a line in a box.
- `pace(1.5)`: faster or slower, 0.25 to 8.
- `code("line"|"panel"|"off")`: how much of the script is seen.

Changed: `size <w> <h>` sizes the real window and is kept (`window.width`, `window.height`); several commands in one typed line are separated by `;`; `key paste` and `key copy` do what Ctrl+V and Ctrl+C do.

## Added in 0.0.106 (sketch: move by two points, mirror, helper lines as pieces)

Under "Sketch":

| Command | What it does |
|---|---|
| `movepiece line <n> <n> circle <n> start <n> end <n> helper <n> from <x> <y> to <x> <y>` | shifts the pieces so that the first point arrives at the second |
| `movepiece ... helper <n> <n> by <x> <y>` | moves helper lines, each stays parallel to itself |
| `mirrorpiece line <n> <n> circle <n> helper <n> about line <n>\|helper <n>` | adds mirror images of these pieces; nothing ties them to the originals |
| `delete helper <n> <n>` | endless helper lines go (also together: `delete line 1 circle 0 helper 2`); the others keep their numbers |
| `aux helper <n> turn <degrees> about <x> <y>` | turns a helper line about a point, counter-clockwise |
| `aux helper <n> off` | as before, but the number is the lasting one; it is written down as `delete helper <n>` |

In the form space:verb: `sketch:mirror_pieces { lines = {1, 2}, about = {"helper", id = 1} }`, `sketch:delete_helpers`, `sketch:turn_helper`;
`from`, `to` and `helpers` in `sketch:move_pieces`; `helpers` in `sketch:delete_lines` and `sketch:delete_circles`.

Script: `key <name>`: enter, tab, esc, back, delete, f1, up, down, left, right; else one letter or digit, or `u+` and the number of a key.

Settings: `keys.smooth_end` (Space), `mouse.no_snap_while_held` (now shift), `colors.helper_over`, `colors.helper_selected`, `colors.point_over`, `colors.size_over` (both themes).

## Added in 0.0.107 (a pull off its sketch, to both sides; the view glides)

Under "Bodies":

| Command | What it does |
|---|---|
| `extrude shift <mm> height <mm> ...` | the pull begins so far off its sketch, along the normal (minus: against it); the sketch stays where it is |
| `extrude height <mm> back <mm> ...` | a second height, against the normal; the height may be 0 then |
| `extrude height <mm> symmetric ...` | the height is the whole thickness, half of it to each side |
| `extrude height <mm> each_side ...` | the height is that of each side: `height 7 each_side` is `height 14 symmetric` |

The same words in `make`. `extrude height 5 back 3` is `extrude shift -3 height 8`; `extrude height 14 symmetric` is `extrude shift -7 height 14`. On a part such a height counts along the normal of the sketch, as with the word `anywhere`: a cut downwards has a height below 0. Refused, with the reason: `symmetric` together with `each_side`; either of them with `back`; `back` below 0. In a code: `shift`, `back`, `symmetric = true`, `each_side = true` in `body:extrude` and `body:extrude_each`.

Settings: `view.glide_seconds` (0.3; 0: the view jumps). The program itself writes `pull.way` (along, against, two, whole, each), `pull.last_along_height`, `pull.last_against_height`, `pull.last_two_height`, `pull.last_two_back`, `pull.last_whole_height`, `pull.last_each_height`, `pull.last_shift`.

## Added in 0.0.109 (the ribbon: tab rows)

| Setting | Values | What it does |
|---|---|---|
| `view.ribbon_tab_rows` | `follow` (starting value), `fixed`, `one row` | tabs that do not fit in the width: several rows with the row of the open tab lowest; several rows that stay where they are; one row scrolled by two arrows |
| `layout.ribbon_height` | pixels, starting value 124 (was 114) | the height of the ribbon in every built-in set; a set file may still give its own |

No new command words and no new keys.

## Added in 0.0.111 (an array up a wall, many tools in one fuse, a mirrored copy)

| Form | What it does |
|---|---|
| `array [row <row>] along wall [of <turned part>] [piece <n>] count <n> [from <0..1>] [to <0..1>] [orient normal\|keep]` | up the wall line of a body made by `revolve`: the outline it was turned from without what lies on the axis. It runs up the axis (a floor or a rim: outwards). `piece`: the number of a line of that sketch; left out: the only line that is no floor and no rim (written into the log). Otherwise as along an edge. `array row <array> piece <n>`: another line |
| `cut`, `fuse`, `common ... <tool>` | the tool: a part, an instance, an array (all its members) or an assembly (every part in it). `common` with several bodies is what the part has in common with all of them together, which must hang together |
| `mirror plane xy\|xz\|yz [row <row>] copy` | the row stays, its mirror image stands beside it: a copy of its own that follows nothing. A part, an instance or an assembly. Refused: an array (mirror what it repeats), a part with a live cut by a tool outside (`apply` first) |
| `step file <path> row <row>`, `stl file <path> row <row>` | the row may be an array or an assembly |
| `view fit all` | everything that is shown |

Code form: `array:along { row = "Pair.1", wall = true, piece = 1, of = "Pot.1", count = 4, cover = {0.1, 0.8} }`, `array:change { row =
"Array.1", piece = 2 }`, `body:fuse { row = "Pot.1", tool = "Array.2" }`, `row:mirror { row = "Half.1", plane = "xz", copy = true }`,
`view:fit { all = true }`.

Example (run): `part name Pot; sketch xz; poly points 0 0 30 0 40 60 0 60; revolve; activate root; assembly name Pair; part name Half; sketch xy; poly points 1 0 9 0 4 3; extrude height 4; place row Half dz -1.5; mirror plane xz row Half copy; array row Pair along wall of Pot count 4 from 0.1 to 0.8; array row Array.1 around axis z count 8; fuse row Pot with Array.2; list`


## Added in 0.0.112 (the parameters of a code as a form)

| Form | What it does |
|---|---|
| `param reset [<name>]` | the value of the code counts again for one parameter of a code; without a name: for all. The code runs again |
| `param:set { name = value }` | after work by hand on a project that a code made: in the window the first time it asks, the same line once more runs the code; in a `--run` script it is refused as before |
| `set code.open_shows parameters\|code\|both` | which panel opens with a `.cdc`: the form of its parameters (default), the text of the code, or both |

Code form: `param:reset { parameter = "wall" }`, `param:reset {}`.

## Added in 0.0.113 (lines at an angle and lines that touch)

| Form | What it does |
|---|---|
| `line from <x> <y> angle <deg> length <mm>` | one line from a point at an angle, counter-clockwise from the x of the sketch |
| `line from <x> <y> angle <deg> to <x> <y>` | the same; it ends at the foot of that point on it |
| `line from <x> <y> angle <deg> onto line\|circle\|helper <n> [near <x> <y>]` | the same; it ends exactly where it meets that piece (an arc is a `line`): the first place, or the one nearest to `near` |
| `line touching circle\|line <n> angle <deg> length <mm> near <x> <y>` | touches the circle or the arc and begins there; `near` is a point beside the one of the two lines that is meant, on the side it runs to |
| `line touching circle\|line <n> parallel line\|helper <n> ...` | the same, parallel to a line instead of an angle |
| `... to <x> <y>`, `... onto line\|circle\|helper <n> [near <x> <y>]` | the other two ends, as above; `to` says the side as well |
| `line from <x> <y> touching circle\|line <n> [near <x> <y>]` | from a point to where it touches; `near`: which of the two places |
| `line touching circle\|line <n> circle\|line <n> [near <x> <y> <x> <y>]` | touches both, from the first to the second; `near`: a point for each |

All take `aux` or `center` at the end. `near` may be left out only when one line fits; else the refusal lists the places. Nothing ties the
line to what it touches.

Code form: `sketch:line { from = {0, 0}, angle = 30, length = 40 }`, `sketch:line { from = {0, 0}, angle = 30, onto = {"line", id = 3} }`,
`sketch:line { touching = {"circle", id = 2}, angle = 30, length = 40, near = {{50, 20}} }`,
`sketch:line { from = {0, 0}, touching = {"circle", id = 2}, near = {{20, 5}} }`,
`sketch:line { touching = {{"circle", id = 2}, {"circle", id = 5}}, near = {{10, 20}, {60, 25}} }`; `parallel = {"line", id = 3}` instead of `angle`.

Buttons: `ui sketch.line_angle`, `ui sketch.line_touch_angle`, `ui sketch.line_touch_point`, `ui sketch.line_touch_two`.

## Changed in 0.0.114 (the form of a code's parameters)

No new command. `ui tool.parameters` shows the form of the parameters whenever a code with parameters made the open project (the plain
table of names and values otherwise). Where the button is: the arrow at Open > Parameters; panel Code > Parameters; tab Structure, the
arrow of Properties > Parameters (set direct: tab Structure, the list More). Messages say "code" where they said "script":
`pitch = 16 (in the code 12)`, `! the code has no parameter X`. A value that the code refuses: `! pitch = 5 is not taken, the model is as
before: <the reason of the code>`.

## Changed in 0.0.115 (seven faults from building twenty parts)

| Command | New |
|---|---|
| `extrude height 16 cut anywhere [row ..]` | above 0: into the material. Has only the side against the normal any, the log gets `height -16`. Below 0: against the normal, as ever. With shift, back, symmetric or each_side: along the normal, as ever |
| `cut`, `fuse`, `common`, `apply row` | the part that was changed becomes the active one; the log gets the word `make_active` when another part was active; code: `make_active = true` |
| `delete row "Tool.1"` | refused while a live cut, fuse or common of a part that stays needs it, or one of its instances or members |
| `negative hole .. name <name>` | a name of its own; the log writes `name "Hole D9,6.1" exact_name` when the diameter has a fraction |
| `replace ..` | the log gets the word `comma_names` when the new names have a comma |
| `measure volume row <assembly>`, `measure box row <assembly>` | also arrays; says how many things |
| `picture file .. row <assembly>` | everything in it; "25 things" (was "20 parts"); one part: "1 thing" |

Lines of a `.cadaster-part` file that are new: `sketch origin .. x_axis .. y_axis .. normal ..` first, `precision <mm>`,
`cut by "Tool.1" apply at .. body ..` (fuse, common: with), `mirror at .. normal ..`, `mirror off`, `place at .. normal .. turn ..` last.

## Changed in 0.0.116 (the ways of Line)

| Command | New |
|---|---|
| `line ..`, `chain ..`, `poly ..` onto a line or an arc that is there (same ends, same kind) | refused: `this line is there already (line 3)` / `this arc is there already (arc 3)`; two pieces of one command on each other: `two of its pieces lie on each other: each line is written once`. A file that is opened is read as it is |
| `line touching arc <n> ..`, `.. onto arc <n>`, code `{"arc", id = n}` | an arc by its own word (its number as ever; `line <n>` is still taken); `there is no arc <n>` when <n> is no arc |
| the answer of a line with a typed angle | the angle as it was typed (250, not -110) |

Keys: a letter with Ctrl held does nothing but: Ctrl with the key of Undo (takes back), Ctrl+C, Ctrl+V; Ctrl+Y and Ctrl+Shift with the key
of Undo say "there is no redo yet".

## Changed in 0.0.161 (Mirror for several parts)

| Command | What it does |
|---|---|
| `mirror join\|replace row <part> <part> ... about <plane> [keep <x> <y> <z>] [others keep\|new]` | each part by itself about the same plane; one step of the log, one undo. A part that would not be one body with its image stays (`others keep`, left out) or its image becomes a new part (`others new`). Refused when nothing at all would be done |
| `mirror part row <part> <part> ... about <plane>` | a mirror image beside each part |

`face near` with several rows: the flat face nearest to the point on any of them. `apply_tools` is for those of the parts that have live cuts. A part named twice by its places (instances) is done once.
In code: `row:mirror_join { rows = {"A.1", "B.1"}, about = {"plane", plane = "yz"}, others = "new" }`; `row = {"A.1", "B.1"}` says the same, and it is how the program writes it back.
New setting: `mirror.others` (keep, new). No new command word, action or key.

## Changed in 0.0.160 (Mirror: join, replace half, new part; menu lines for all selected rows)

| Command | What it does |
|---|---|
| `mirror join [row <part>] about <plane>` | the part and its mirror image become one body: one step of its history. Refused when the two do not touch, or when the part is its own image already |
| `mirror replace [row <part>] about <plane> [keep <x> <y> <z>]` | what lies beyond the plane is cut away, the mirror image of the rest is joined. `keep`: a point on the side that stays; left out: behind a face (`face near`), else the side the normal points to |
| `mirror part [row <row>] about <plane>` | the mirror image as a row of its own: of a part, an instance, an assembly |

`<plane>` is `plane xy\|xz\|yz [at <mm>]`, `face near <x> <y> <z> [at <mm>]` (a flat face; `at` along its normal) or `through <x> <y> <z> normal <x> <y> <z>`, in the coordinates of the project. The line in the project holds the plane in numbers. `apply_tools` (written by the program): live cuts of the part become steps first.
In code: `row:mirror_join { about = {"plane", plane = "xz"} }`, `row:mirror_replace { about = {"face", point = {10, 0, 5}}, keep = {20, 0, 0} }`, `row:mirror_part { row = "Part.1", about = {"through", point = {0, 0, 0}, normal = {1, 1, 0}} }`.
New setting: `mirror.way` (join; replace, part). New action: `tool.mirror`. No new key.

## Changed in 0.0.159 (sketch colours, the sketch and the view stay, tab order)

- No new command and no new key.
- New settings: `sketch.hide_after_pull` (off), `view.fit_after_build` (off), `colors.drawing` (#4cdd2c, light #168a00), `start.tab` (Modeling).
- New defaults: `colors.sketch` #ffffff (light #1c2128), `colors.helper_axis` #c9d8ff (light #2a4178), `colors.point_over` #ff8cf0 (light #c0187c).

## Changed in 0.0.158 (the frame of a sketch)

- No command changed. New settings: `colors.sketch_front`, `colors.sketch_back`, `view.sketch_fill_opacity`, `sketch.name_pixels`.

## Changed in 0.0.157 (Pull opens without a false refusal)

- No command changed: `extrude` without regions means what it meant. Only the start choice of the panel changed.

## Changed in 0.0.156 (a new project begins with an empty sketch)

- No command changed. New setting `start.first_sketch on|off` (on).

## Changed in 0.0.155 (a lesson says which program it was made for)

- No command changed. Lessons: `ui:made_for("<version>")` as the first call; without it (or below 0.0.149) the lesson plays with the old Fit. See docs/spec-cdc.md, section 8.

## Changed in 0.0.154 (select the real lines of a sketch)

Under the sketch commands:
| `sketch select real` | every drawn line, arc and circle of the open sketch is selected; not a step of the model, not logged |
| `sketch select helper` | every helper line and auxiliary line of the open sketch is selected |
| `sketch select all` | everything of the open sketch is selected |
| `set sketch.select_kind all\|real\|helper` | what a frame and a click take from now on |
In a code file: `sketch:select { kind = "real" }`.

## Changed in 0.0.153 (gradient ground; helper lines end at the frame)

- No command changed. New settings: `colors.ground_top`, `colors.ground_middle`, `colors.ground_bottom`, `look.ground_gradient on|off`, `look.ground_middle_at 0..1`.

## Changed in 0.0.152 (MCP sees the window; the log of a lesson)

| command | what it does |
|---|---|
| `lesson start file "<lesson.cdc>"`, `lesson status`, `lesson pause`, `lesson go`, `lesson stop` | a show in the window: `script:lesson { what = "start", file = "..." }` |
| `runlog [lines <n>] [run <k>]` | the end of the log: `script:runlog { lines = 20, run = 1 }` |

New setting: `app.free_file` on/off. New numbers: `time.log_window`, `time.mcp_look`, `show.steps_said`, `window.log_lines`.
New files of the program: `logs\cadaster-log-1.txt` ... `-9.txt`, `work\running\`, `<lesson folder>\outputs\<lesson>-log.txt`.

## Changed in 0.0.151 (the fitted view follows the free area)

- New: `view sees at <x> <y>` / `view sees point <x> <y> <z>` (`view:sees { at = {x, y} }`, `{ point = {x, y, z} }`) - a question: would the point be seen; yes, or why not.
- `view fit` with a pull panel open takes the open sketch's drawing, the active part and the preview together.

## Changed in 0.0.150 (regions chosen in the picture)

- No command changed. In the window and in lessons: `click at x y` / `ui:click{ at = {x, y} }` inside a region takes it alone while Pull, Turned or Sheet plate is open; with `ctrl` it adds or drops; `dclick at` / `double = true` takes the outline round the point.

## Changed in 0.0.149 (Fit fills the free view)

- `view fit`, `view fit all`: the box of what is seen goes into the middle of the work area and fills `view.fit_fill` (0.8) of it in the tighter direction; in a sketch that is worked on: what is drawn in it.
- New: `view area` (`view.area`, `view:area {}`) - a question: the work area in pixels and, after a Fit, share_width and share_height of the fitted box.

## Changed in 0.0.148 (exact surfaces of a mesh)

- New: `mesh.surfaces [row <mesh> | file "<path>"] [scale <factor>] [within <mm>] [bend <deg>]` - a question: which planes, cylinders, cones, spheres and tori the triangles lie on; a mesh that is shown gets the colours. `mesh.surfaces off` takes them away and stops a search that still runs. In Lua: `mesh:surfaces { row = "Boat.1", within = 0.01 }`.

## Changed in 0.0.147 (a roof by angle alone)

- `extrude height <h> angle <a>` on an outline with sharp corners ends in a ridge or a point when the height is above the peak; the answer says the height and what the round corners did.

## Changed in 0.0.146 (Mirror about several lines)

- `mirrorpiece ... about <line> about <line>`: `about` may be repeated; one line is written as before. A copy that would be a double is not made.

## Changed in 0.0.145 (circles in a row; fillet by a face)

- No new command word: circles are recorded as `circle at <x> <y> radius <r>`, a fillet by a face as `fillet radius <r> chain on edge <a> edge <b> ...`.

## Changed in 0.0.144 (a leaning pull above round corners)

- `extrude height <h> angle <a>` and `... lean_line <n> <a> ...` on an outline with round corners go on above the height where a corner is used up; the answer says the height where the sides meet, also with only `angle`.

## Changed in 0.0.143 (the window "What is new")

- `ui help.whats_new` shows the window; setting `start.whats_new`.

## Changed in 0.0.142 (rounding a corner of a sketch)

- `roundcorner line <a> <b> radius <r>` (also `sketch:round_corner`): rounds the corner where the two lines meet with a true arc.

## Changed in 0.0.141 (Turned with a clicked region; Save as under a panel)

- `revolve regions at <x> <y>` is recorded whenever a region was clicked, also when it is the default one; the same for the other pulls.
- No new command.

## Changed in 0.0.140 (center)

- Command words, flag words and settings are written `center` (`line ... center`, `aux line 3 center`, `sketch.center_pattern`, `origin box_center`); the old spelling is read as before.
- Lessons: a `ui:` step whose state is there already is left out and named in one line.

## Changed in 0.0.139 (Parallel takes the line clicked last)

- No command changed: the tool Helper line > Parallel records the same lines as before. A lesson may press the tool once and click several reference lines.

## Changed in 0.0.138 (pull to a thing; a new part is active)

- No new command for the tie: a click on a face, edge or vertex while a pull is set writes its height as the plain number (`extrude height 10`, `make height 10`).
- `copy ... make_active`, `sheet.flat ... make_active`: the new part becomes the active one.
- A part that was just made is active and nothing is selected: a command that needs a selection needs `select` (or a click) first.
- Settings: `sketch.tie_click` (1), `sketch.show_grid` now starts at 0.

## Changed in 0.0.137 (a chain of links along a sketch)

- `hinge row <part> a <x> <y> <z> b <x> <y> <z>`: the two hinge points of a link, kept in the part.
- `array row <link> chain <sketch> [fit | count <n>] [other <link>] [adapter <link>] [start <mm>] [reverse] [over] [near <x> <y>]`:
  the chain along the line of the sketch; `other` gives the second link of a chain by turns, `adapter` the last link of an odd one.
- `array row <array> count <n>`, `array row <array> apart`: as for the other arrays.

## Changed in 0.0.136 (the scissors cut one chamfer or fillet out of a chain)

No new word. `delete face` cuts more and its refusals name the faces of the part on the screen. New entries of the number table: `defeature_forks`, `defeature_budget`.

## Changed in 0.0.135 (the menu "More ..." of a right click is a context menu)

No new command, setting or key. `view.right_menu list` keeps its words; its menu stays inside the window now.

## Changed in 0.0.134 (Fillet and Chamfer: the size by an arrow, and a typed number that waits)

No new command, setting or key. In a show: `ui:hold{ handle = "Radius" | "Size" | "Size 2" }` holds the arrow of the open panel
(the drag counts from where the arrow was taken: move well beyond its tip); `button = "Step 1" | "Step 0.5" | "Step 0.2" | "Step 0.1"`.

## Changed in 0.0.133 (edges are picked by the mouse; Fillet and Chamfer take what is picked)

No new command and no new setting. The typed `fillet` and `chamfer` are unchanged; the panel Fillet writes `chain off` when its
switch "follow smooth edges" is off, as the panel Chamfer did.
- `set mouse.edge_pixels <n>` (7): how near the mouse must be to an edge; it counts for picking now too.
- In a show `ui:click{ .. }`, `ui:move{ .. }` and `ui:drag{ .. }` take `shift = true` and `ctrl = true`: held for that call.
- A show picks an edge by a click on a point ON the edge, in the model's millimetres: `ui:click{ point = {60, 0, 7} }`. With Fillet
  or Chamfer open every such click adds or takes out; an edge behind the body takes the same line twice.
- Names of the panels Fillet and Chamfer: `field = "Radius" | "Size" | "Size 2" | "Angle"`, `tab = "Equal" | "Two legs" |
  "Leg, angle"`, `button = "Edges" | "Follow smooth edges" | "Flip" | "Remove"`, `line = "edge 12"` (an edge that is picked).

## Changed in 0.0.132 (the scissors measure what they cut)

No new word. `delete face ...` as before, with new answers:
- `... face 111 (cylinder) went with it: another piece of the same surface`: a wall the file holds in pieces is cut whole.
- `delete face: refused: ... the part would be 118 mm long in one direction where it is 20 now: the faces beside it (face 3 (cone),
  face 4 (cone)) would have to grow far outside of it. The part stays as it was`: what a cut made is measured before it is kept.
  Example: `circle at 0 0 radius 10; extrude height 100; chamfer size 1 edge 0; chamfer size 1 edge 1; delete face 2`.
- The limits are entries of the number table: `relative.result_check.defeature_longer` (1.5), `defeature_heavier` (1.3).

## Changed in 0.0.131 (a lesson plays right in every window)

In a show a thing is named, not counted in pixels. The same names work typed: `click`, `hover`, `where`.

| the lesson says | what it finds |
|---|---|
| `ui:click{ button = "Take away" }` | a button of the open panel, else of the ribbon, else a line of a button's corner menu (`ui:press("Polygon")`); `OK`, `Cancel`, `Help` are the head of every panel |
| `ui:click{ tab = "Center" }` | a tab of the open panel, else of the ribbon |
| `ui:click{ field = "Radius" }` | a field of the open panel by its label; in a generator's form by the name of the parameter |
| `ui:click{ line = "edge 12" }` | a line of the open list, else of the list in the panel |
| `ui:click{ row = "Part.1" }` | a row of the tree |
| `ui:click{ face = 3, part = "Part.1" }`, `edge = 12` | a face or an edge of a part where it is seen |
| `ui:click{ point = {x, y, z} }`, `at = {u, v}` | a point of the model, of the open sketch |
| `ui:hold{ handle = "Height" }` | an arrow of the panel Extrude (`Height`, `Back`, `Shift`) |
| `ui:drag{ frame = {"Part.1", "Part.2"} }` | a frame round these parts |
| `ui:turn{ straight = true }` | the view straight at the open sketch |
| `ui:window{ 1920, 1080 }` | at the head of a lesson that clicks `screen = {x, y}`: the window it was made for |
| `ui:expect_refusal()` | the next step must be refused |

A step that does not do what it says stops the lesson with the words "the lesson stopped at step N: ...".

## Changed in 0.0.130 (sizes by the mouse; a typed number counts only when confirmed)

No new command word. Settings:
- `set sketch.point_step_mm 1|0.5|0.2|0.1` (1): the step a free point of a drawing lands on; 1 is the grid that is drawn.
- `set model.drag_round_mm <mm>` (as before): the step of the drag arrows; now chosen in the panels of Extrude, Sheet and Shell.
- `set fields.apply confirm|each_key` (confirm): does a typed number count at once or when it is confirmed.

## Changed in 0.0.129 (part, under the mouse, clicked)

| command | meaning | example |
|---|---|---|
| `set colors.hover_face`, `view.hover_opacity` | the layer over the face or the part under the mouse: its colour (#ffe98a) and how much of it lies there (0.45) | `set view.hover_opacity 0.45` |
| `set colors.hover_edge` | the outline of the face under the mouse, an edge under the mouse, the note beside the mouse | `set colors.hover_edge #ffe066` |
| `set colors.selected`, `view.selected_opacity` | what is selected: its colour (#ff8a1a) and layer (0.4) | `set view.selected_opacity 0.4` |
| `set colors.selected_last`, `view.selected_last_opacity` | the one selected last; starts as the others (#ff8a1a, 0.4) | `set colors.selected_last #ff8a1a` |
| `set view.selected_last_outline_pixels` | width of the outline of the one selected last when more than one is selected (5) | `set view.selected_last_outline_pixels 5` |
| `set colors.draft` | a new vase or gear while its numbers are typed, a line a run can go on with (#4f7fb8, was colors.hover_face) | `set colors.draft #4f7fb8` |

These rows replace the row of `set colors.selected_last` of 0.0.93.

## Changed in 0.0.128 (drawing by construction)

- `middle of edge <n> ["<row>"]`, `center of edge <n> ["<row>"]`, `middle of line <n>`, `center of line <n>` (an arc),
  `center of circle <n>`, `middle of face <n> ["<row>"]`: where a point stands in `line rect circle ngon poly chain aux mark spline`.
  Without a row: the active part (edge, face), the open sketch (line, circle). The log keeps the numbers.
- `offset distance <mm> of face [face <n>] [side in|out] [corners round|sharp]`: the outer outline of the face the open sketch
  lies on; inwards when no side is given.
- `ngon [at <x> <y>] [sides <n>] across <mm> | corners <mm> | side <mm> [turn <deg>]`: across the flats, the diameter of the
  circle through the corners, or the length of a side.
- Setting `sketch.look_at_new on|off` (on): a new sketch turns the view to look straight at it.

## Changed in 0.0.127 (a vase of two spirals: only the level crease is rounded)

| What | New |
|---|---|
| `vase.change .. counter_round <mm>` | rounds only the level rings; the upright seams stay sharp. With no ring inside the vase it changes nothing and says so |
| `counter_round <mm> rings\|all`, `counter_where rings\|all` | `all` rounds the upright seams too (what 0.0.120 did). `seams` is refused |
| `counter_band <mm>` | the height of the band of a ring |
| `counter_left <z>`, `counter_left off` | the ring nearest to that height keeps its crease; `off`: none does. Written by Delete on the band of a ring |
| `delete face` on a vase with rounded rings | on a band: `the rounding of the ring at z <z> taken away, the crease is back`; elsewhere on that wall: one sentence that the rounding belongs to the vase and how it is taken away |
| in a code | `counter_where = "rings"`, `counter_band = 50`, `counter_left = {50}` |

## Changed in 0.0.126 (a start with an empty project, and Open shows what was open before)

No new command words or keys.

| What | New |
|---|---|
| setting `files.start_with` | `empty` (default): the program starts with a new project; `last`: with the working project of the last time. `set files.start_with last` |
| setting `files.recent_count` | 12, 0 to 100: how many cards File > Open shows. `set files.recent_count 20` |
| `ui file.open`, the key `[` | the list of cards (the files opened or saved lately) where the program keeps a working project |
| numbers of the window | `menu.card_width` 480, `menu.card_row` 84, `menu.card_picture` 72, `menu.card_big` 256 |

## Changed in 0.0.125 (toy bricks that print without supports, as generators with a form)

No new command words, settings or keys. Two generators in `examples/generators/toy-bricks/`:
`cadaster --open bricks-star.cdc --param what="plate 2x4" --param overlap=0.1 --run "stepall file plate.step"`,
`--param gauge="base and three tiles"` for the gauge.

## Changed in 0.0.124 (the pictures of the tools, easier to read)

No new command words, settings or keys. Thirty-eight built-in pictures are drawn anew (docs/icons-style.md); `icons dump`,
`icons sheet` and `icons reload` work as before, and a file `icons\icons-set.txt` that was changed by hand is never overwritten.

## Changed in 0.0.123 (a part that was cut or changed and then mirrored is right)

No new command words, settings or keys.

| What | New |
|---|---|
| `mirror ..` (in place, `copy`, `off`) on a part with an applied cut, fuse or common or with moved faces | the image is right: each such step remembers the mirror in which it was given |
| every mirror | the image is measured against the body before it (volume, area, faces, box, triangles); if they differ: `! <name> is not mirrored: the volume of the image is .. mm3, that of the body before the mirror ... That is a fault of the program, and a wrong body is not handed on. Nothing is changed` |
| `mirror copy` | also where the image stands: `! mirror copy: the image of X in xz cannot be made: that of Y would end N mm beside where the image ends (..)` |

## Changed in 0.0.122 (the theatre: one folder outputs, the last picture stays, the view turns by a word)

| What | New |
|---|---|
| `ui:turn{ right = <degrees>, up = <degrees> }` | turns the view, -360 to 360 each, one of them may be left out: `ui:turn{ right = 40, up = -55 }` |
| the place `empty` | `ui:click{ empty = true }`, `ui:move{ empty = true }`; typed: `click empty`, `hover empty`, `where empty`. A spot of the view with nothing there; refused when bodies and panels fill the view |
| what a show saves or exports | goes into the folder `outputs` beside the lesson file, flat, replacing without a question; the note is `saved: <file name>` |
| `file:open { file = .. }` in a show | reads from `outputs` first, then beside the lesson, then from `<name>-show\examples` |
| the end of a show in the window | the last picture stays until Esc; `theatre` without a window ends as before |
| setting `show.text_scale` | 1.4, 0.5 to 4: the size of the words of `ui:say` against the program's text. `set show.text_scale 1.8` |
| setting `show.end_seconds` | 4, 0 to 600: the time the standard words of the end stand. It takes the place of the number `numbers.gui.show.end_seconds` |
| Shell | a click on a face opens it whatever field is marked; faces selected when the tool opens are taken |

## Changed in 0.0.121 (no work is lost by New, and a save says little)

No new command words, settings or keys.

| What | New |
|---|---|
| `ui file.new`, pressed in the window | asks first when there is work that is in no file (save it first / do not save / stay); what is thrown away is kept and File > Open lists it first |
| a save by a button, by Ctrl+S or from a question | the note in the window is `saved: <file name>`; `save file ..`, `step file ..`, `stl file ..` typed or run answer with the whole path as before |
| `undo` in a new project that nothing was done in | `! nothing to undo` (it took the line `up axis` back) |
| a right click on a row of the tree | the menu of that row; a row that is not selected is selected alone first |

## Changed in 0.0.120 (a vase of two spirals without its creases)

| Command | New |
|---|---|
| `vase.make ... twist 90 counter 90 counter_round 3` | two spirals: the creases between them (level rings and upright seams) rounded; the radius of the sharpest seam; 0: they stay |
| `vase.change row "Vase.1" counter_round 3` | the same for a vase that is there |
| `vase:make { .., counter = 90, counter_round = 3 }` | in a code |
| the answer of `vase.make`, `vase.change`, `vase.list` for two spirals | says where they lie on each other: "at z = 100: a level crease all round; none up to a twist of 60 and 60; counter_round 3 rounds it" |
| `fillet`, `chamfer` on a smooth rim with one sharp corner | "edge 24 meets another of the named edges (or one taken along with them) in a corner .." instead of "the body of the part is not closed" |

## Changed in 0.0.119 (a generator says what its parameters may be)

No new command words and no new settings. New words of the language of generators (docs/spec-cdc.md, section 2):

| In a code | What it is |
|---|---|
| `params.what = choose { "lid", "box" }` | one of a list; the first is the default. `default = "box"` names another, `other = true` takes another TEXT too |
| `params.wall = number { 2, min = 1, max = 6, step = 0.5, whole = true }` | a number with limits; each limit may be left out; the default may be a formula |
| `rows_of("pins")`, `rows_of("profiles", "EN 10365 IPE")`, `rows_of("sizes.lua" [, "small"])` | the rows of a table of an add-on, or of a file beside the code |
| `lookup(rows, "diameter", 7.3 [, "nearest" \| "at least" \| "at most"])` | the row with that value of the field; without a way the value must be there exactly |
| `column(rows, "size")` | the values of one field of all rows, for example for `choose(column(rows, "size"))` |

A value that the list or the limits do not take is refused where the parameter is declared: `pitch = 5: at least 11`,
`what = "wheels": it is one of: track, link, wheel`; behind `--open x.cdc --param ..` and `param:set ..` the line begins
`x.cdc: line N:`.

## Changed in 0.0.118 (saving as a person expects it)

No new command words and no new settings.

| Command | New |
|---|---|
| `ui file.save` | the button Save: the project goes to its file; without a file it asks for a name |
| `key Ctrl+S` | the same as the button Save (the key S alone is Save STEP, as before) |
| `save file x.cdf`, `step file x.step`, `stepall file x.step` | no question, as before; the answer says "replaced the file that was there" when it was |
| `show row <sketch>` | also draws a sketch that a pull had used (such a sketch is not drawn among the bodies by itself) |

The title of the window: `CADaster <version> - <name> *`; the star stands for work that is in no file.

## Changed in 0.0.117 (holes and cuts that hold; Open opens)


| Command | New |
|---|---|
| `extrude cut through [angle ..] [regions ..] [row ..]` | a cut right through the part, as deep as the part is each time it is made; no height. With `anywhere`, `shift`, `back`, `symmetric`, `each_side` a height beside it says which way it goes: `extrude height -5 cut anywhere through`. Code: `through = true` |
| `negative hole .. through` | the word keeps its place; it means through for good now |
| `negative change row "Hole D6.1" diameter 7 [depth 5\|through] [mouth ..\|mouth plain\|countersink_.. \|counterbore_..] [bottom ..] [at ..] [normal ..] [name ..]` | other numbers for a hole that is there; what is not named stays. The log gets the new name when it followed the diameter. Code: `negative:change { tool = "Hole D6.1", diameter = 7 }` |
| `negative hole .. mouth plain` | said in words, the same as no mouth |
| `delete row "Hole D6.1"` | the answer says "whole again there: Part.1" |
| `open file x.cdf replace` | in place of the open project, without a question (it is kept as project-old.cadaster). Code: `replace = true` (that name was in the table before and did nothing) |
| `open file x.cdf` | as it was: added, or as `files.open_into` says; the answer begins "added to the project from x.cdf: 1 part ..." (was "added 1 part from x.cdf: ...") |

Settings: `files.open_into`: `add` is about the typed line and Insert now, the window opens in place and asks; `replace`: nothing asks; `ask`: Open asks
whether to add, as before. New: `colors.region_add`, `colors.region_cut`; `colors.region` is the colour of a region picked before a tool is open.

In the lines `apply ..`, `cut .. apply ..` the word `through` with a packed word stands behind `body ..` when the tool is a hole that goes through.
