# CADaster Code (.cdc)

State: built (0.0.99). The owner's decision: a `.cdf` stays the list of commands of a project; a `.cdc` is code. The table of the commands and their names is that of [spec-luaml-commands.md](spec-luaml-commands.md), which is the base of this file.

## 1. The three files

| File | What it is | Who writes it |
|---|---|---|
| `.cdf` | the commands of a project, one per line | the program |
| `.cdg` | the same with the finished bodies and a picture | the program |
| `.cdc` | a program in Lua 5.4 that builds a project | a person, a language model |

Running a `.cdc` gives an ordinary project. Its log holds ordinary commands with numbers and labels; nothing of the code is in it. It is saved as `.cdf` or `.cdg` and opens without the code. The program never writes a `.cdc`.

## 2. The language

Lua 5.4 itself (built in from its source, through the crate mlua), without `os`, `io`, `debug`, `package`, `require`, `load`, `dofile`, `loadfile`, `collectgarbage`, `coroutine` and `string.dump`. `math.random` begins with the same number at every run, so a code gives the same project each time. Names set without `local` are global to the file; a file that `run` starts has names of its own.

- **Commands.** Each space is a table, each command a function that takes one table: `body:extrude { height = 5 }` (`body.extrude { ... }` too). It is checked against the one table of the commands (`verbs_table.rs`). The names of the spaces cannot be assigned; a `local` of the same name hides the commands, and the error says so.
- **Handles.** A command that makes something returns a handle: the number of the row, not its label. It stays good when the row is renamed. `plate.name` is the label. Several things: a list. A command that adds a step to a part returns the step, which stands for its part where a row is asked for. A handle of something deleted is refused.
- **Questions** return numbers, lists and tables ([commands.md](commands.md), "CADaster Code"), exact where the program has the exact number, and the words of the answer behind them.
- **Parameters.** `params.wall = 2` declares one with its default: a number, a text, true or false. It is declared once and before it is used. A value from outside (`--param wall=3`, the panel Parameters, the second value of `run`) counts instead and must be of the same kind; one for a parameter that is not declared is an error. Formulas are Lua: `params.depth = params.wall * 4` is a parameter with a calculated default.
- **A list to choose from.** `params.what = choose { "track", "link", "wheel" }  -- what is made`. The first value is the default; `default = "link"` names another. A list holds texts, numbers, true or false; a value said twice counts once. `choose(list, { default = ..., other = true })` takes a list that was built, for example `choose(column(rows, "size"))`. With `other = true` the list is offered and any other TEXT is taken too: the code judges it (`choose { "all", "cart", other = true }`). Else a value that is not in the list, from wherever it comes, is refused at the declaration: `what = "wheels": it is one of: track, link, wheel` (more than 12 values are shortened to `... (40 in all)`).
- **Limits of a number.** `params.pitch = number { 12, min = 11, max = 40, step = 1 }`: the default, then `min`, `max`, `step` (each may be left out) and `whole = true` for a count. Both ends belong to the range. The steps are counted from `min`, without one from the default. A default or a limit may be a formula of earlier parameters (`number { params.wall * 4, max = params.width / 2 }`). Refused at the declaration, the default too: `pitch = 5: from 11 to 40, step 1`, `teeth = 4: a whole number, at least 5`, `roof = 0.5: at least 0.8`. What a limit cannot say ("above 0", "a multiple of the width") stays an `assert` or `error` of the code.
- `choose` and `number` stand only behind `params.name =` (anything else done with them is refused). A code's own variable or function of one of these names, or of `lookup`, `column`, `rows_of`, wins.
- **Rows of a table.** A table is a list of records, `{ { size = "M6", d = 6 }, { size = "M8", d = 8 } }`. `lookup(rows, "size", "M8")` gives the row (the first that fits) or refuses with what there is: `lookup: no row with size = M7; there are M6, M8`. For numbers: `lookup(rows, "d", 7.3, "nearest")` (as near on both sides: the larger), `"at least"` (the smallest that is not smaller), `"at most"`. `column(rows, "size")` gives the values of a field in the order of the rows; rows without it are left out.
- **`rows_of(name)`** gives the rows of a table of an add-on: the names of `table:tables` whose rows lie in a file (`thickness`, `fasteners`, `threads`, `bearings60`, `bearings62`, `bearings63`, `pins`), the files of executions (`iso4762` ...), the table of a library of your own (its name), `add-on/table` when two use one name. The fields are those of the file (`addons\pins\pins-parallel.lua`: `diameter`, `chamfer`), not the columns of the list window. The profiles have a table per norm: `rows_of("profiles", "EN 10365 IPE")`, fields `size`, the numbers of the shape, `area`, `mass`. Rows that are switched off are left out; an add-on that is off offers none. The file is read as the command `table` reads it: from the folder of the program, in a run without files (`--run`, tests) the built-in rows; the profiles also as the program has loaded them. A name ending in `.lua` is a LuaML file beside the code: `return { {...}, ... }` or `sizes = { {...}, ... }`, several tables named by a second value: `rows_of("sizes.lua", "large")`. A name that is not there is refused with those that are.
- **`run(file [, params])`**, the path from the folder of the code. `.cdf`, `.cdg`: added as one step, labels that are taken get the next number; a line of it that is refused is an error. `.cdc`: run in the same project; it returns what the file returns, or else what it made. `.step`, `.stl`: opened. A circle of files and a missing file are errors with the place. New things go into the assembly that was open before `run`, whatever the file opened.
- **`print`** goes to the output, the panel, the answer of the tool.

## 3. Errors

`plate.cdc: line 12, column 9: body:extrude: hight is not a name of body:extrude; is it height? Names ... Example: ...` With `(called in line 30)` when it happened in a function, `(run from table.cdc: line 13)` when in another file. `pcall` catches a refusal; the refused command has changed nothing. An error nobody catches ends the run, and nothing of it is kept: the open project stays as it was (`code.keep_on_error on`: what was made before it stays). Files that the code had written before the error stay written.

A name whose value is nil is an error when the command needs it, or when the variable is set nowhere in the file (`height = hieght`); Lua alone would leave it out silently.

## 4. Limits

`code.steps` (100 million), `code.seconds` (300, commands included), `code.memory_mb` (256). They cannot be caught. One command that is running is not broken off, and neither is one call of `string.find` with a pattern that never ends. In the window Esc stops a code like any project that is built. A command that writes a file (`file:step`, `file:stl`, `file:save`, `picture:row`) writes beside the code or below it. Refused in a code: `file:open`, `file:open_step`, `mesh:open` (use `run`), `file:associate`, `file:thumbnails`, `setting:set`, `project:undo`, changes of the tables, and the spaces `window`, `ribbon`, `script`.

## 5. In the program

**Opening.** `cadaster --open x.cdc [--param a=1]... [--run "commands"]`; exit code 1 after an error. In the window: File > Open and dropping the file. The code is run beside the window. The result takes the place of the open project, and the project that was there is kept as `project-old.cadaster`. With `--open` no project file is read or written, so nothing is kept. When the code runs again, the project it made before is not kept there, so the person's own stays.

**The panels.** A code with parameters shows the form of its parameters (the panel Parameters) beside the model; a code without parameters, or one that ended with an error, shows the panel Code (the text, the line of an error, what it printed, "Run again"). The setting `code.open_shows parameters|code|both` chooses; it is on the page Program of the settings window, group `code`, and is kept over a restart. A script of `--run` opens no form.

**The form and the lists.** A parameter with a list is a list to pick from, the same list as in the other panels; a pick runs the code. With `other = true` the field takes a text and the button beside it opens the list. A number with limits says them under its field (`11 to 40, step 1`); a value outside is refused in the form with the words above and the field shows the value of the model. A switch stays a switch. A list is no field for Tab.

**The form.** Its title is "Parameters: x.cdc"; a file name that does not fit there stands in lines of its own under "Parameters". One row per parameter: the name, a field (a tick box for true or false) and under it the formula of a calculated default and the comment on the line that declares it, broken between words into three lines at most; the tip has the whole. A value that is not that of the code is marked and has a button that puts it back; "All values as in the code" puts all back. Enter and Tab enter what was typed. Rows that do not fit scroll with the wheel. Below stands what the code printed last, or why the last run failed. The commands are `param:set { name = value }` and `param:reset { parameter = "name" }` (without a name: all).

**Running again.** As long as nothing was done by hand since the run, the code runs again when a parameter is set, when "Run again" is pressed and, with `code.reload on`, when its file is written while the panel Code or the form is open. After work by hand it does not run by itself: the button and a new value ask first, and the same once more runs it. The message of the question says where the work by hand goes: `project-old.cadaster` keeps it, or, when the run has no project file (`--open`), it is lost. A `param:set` of a `--run` script after work by hand is refused.

**The message after a run** names the file, the commands, the time and what was made. It lists the parameters too, except in the window while the form is open. The answer of `cad_code` and the line printed for `--open` always list them.

**For language models:** `cad_code { code, params, add }`; `cad_help` with the topic `code` gives the card. For parameters with a list or limits the answer of `cad_code` ends with a line each: `what = "track"   one of: "track", "link", "wheel"`, `pitch = 12   11 to 40, step 1`.

## 6. How it is built

`code.rs` the engine; `code_prelude.lua` the part in Lua (spaces, parameters, `run`); `code_answers.rs` one command and its answer; `code_files.rs` opening, running again, watching the file; `code_panel.rs` the panel; `code_card.txt` the card; `code_values.rs` lists, limits and tables. A code goes the way of a project text (`as_text` puts its path in front), so opening, building beside the window, keeping and undoing are those of every file.

## 7. Later: codes that drive the window (tutorials)

The owner's word of 2026-12-28, which goes before what follows: a show is a THEATRE. The program draws a mouse with three
buttons (the middle one with the two arrows of the wheel); it only moves and points. A press is shown (the button of the
drawn mouse lights up, the button of the window is drawn pressed) and the code itself does what the button does; no click
is sent. A show may use everything of the window, also File, Settings and the editing of ribbon sets: lessons on saving
and on setting up the menus are wanted. So the sentence below, "the refusal of `window`, `ribbon`, `script` stays for
codes that build", holds ONLY for codes that build; a show gets these spaces, and `setting`, `file:open`, `project:undo`
too. Proposed by the lead, not yet confirmed: a show plays on a stage (a project of its own, settings put back at its end,
files into a folder of the show).

`ui:tab("Modeling")`, `ui:press("Rectangle")`, a cursor that is drawn, pauses. Not built. How it fits:

- A space `ui` beside those of the table, with functions of its own; the refusal of `window`, `ribbon`, `script` stays for codes that build.
- A clock: such a code runs in a thread or as a coroutine of Lua, and every `ui` call and `ui:wait(0.5)` hands over to the window, which does one step per picture. The engine keeps nothing borrowed between two commands, and `Watch` in `building.rs` already stands between them, so both ways are open. A coroutine is the smaller one: `coroutine` stays hidden from the code, the program resumes it.
- It works on the open project, so its commands go through `App::run` with undo, not into a project beside.

## 8. Which program a lesson was made for (`ui:made_for`)

The shows of section 7 are built. A lesson clicks places of the view, so a program that shows the work another way can stop an old
lesson ("the point is not seen"). A lesson therefore says which program it was made with, as its first call:

```lua
ui:made_for("0.0.154")
```

- It is read from the TEXT of the lesson before the stage is built (comments left out), so it counts for the whole lesson wherever
  it stands; the call itself does nothing. Three numbers in quotes; anything else refuses the lesson.
- A lesson that says NOTHING, or a version below 0.0.149, plays with the ways of then, on its stage only: Fit and Fit all show the
  ball round the bodies in `view.fit_part_of_window` of the smaller side of the whole window, also in a sketch (with no body:
  the frame of the sketch plane), and a fitted view is not fitted again when a panel opens, the tree or the ribbon changes or the window gets another size.
- The person's program and settings are not touched. The log of the show says in its third line which ways are used.
- A NEW lesson must have the line: without it it is played as an old one.
- A change of the program that can stop a lesson goes behind the same switch (`old_lesson.rs`).
