# The commands of CADaster: `space:verb { name = value, ... }`

> State (0.0.9x): the owner decided that a `.cdf` keeps its lines of name value pairs and that code gets a file of its own, `.cdc` ([spec-cdc.md](spec-cdc.md)). This table of the commands is the base of it, and all commands of 8.2 and 8.3 are in the table now (`cadaster --commands table`). The form `space:verb { }` is READ everywhere and written with the setting `files.commands luaml`; chapters 9 (handles) and 10 (parameters) are built for such texts, but their home is the `.cdc`, where they are Lua. Chapters that speak of converting the examples are not carried out.

Specification, version 0.0.99 (stage 1). Decided by the owner: docs/DECISIONS.md, the rows on LuaML, Polish notation, "no hidden state", "what a thing IS and what it is CALLED". What those rows left open and is decided here is marked **[open]** and gathered at the end.

State: chapters 1 to 7 and the table 8.1 are BUILT (sketch, pulls, booleans, fillets and chamfers, rows, vases, exports, settings). The tables 8.2 and 8.3, and the chapters Handles and Parameters, are proposals. The truth about what is built is the table in the program (`crates/app/src/verbs_table.rs`); `cadaster --commands [space[:verb]]` prints it, table 8.1 is printed by `cadaster --commands table`.

## 1. Grammar

```
text      = [ "#" rest of the first line ] { command | ";" | comment }
command   = space ":" verb table                  no blank around the colon
table     = "{" [ field { ("," | ";") field } [ "," | ";" ] ] "}"
field     = name "=" value  |  '["' name '"]' "=" value  |  value
value     = number | string | "true" | "false" | table
space, verb, name = a letter or _, then letters, digits, _
number    = [ "-" ] digits [ "." digits ] [ "e" [ "+" | "-" ] digits ]
string    = "..." | '...' | [[...]] | [=[...]=]        with \n \t \r \\ \" \' in the first two
comment   = "--" to the end of the line | "--[[ ... ]]"
```

- It is Lua syntax used as data. Nothing is run.
- The closing brace ends a command. Any number of commands stand in a text, on one line or over many; `;` between them is allowed and never needed.
- A text is read WHOLE before its first command is run. One fault of the writing and nothing of it is run.
- Commands, names and the words of a choice do not know large from small letters. Names of rows and texts are taken as they are written.
- A number keeps the letters it was written with (`10.0`, `1e-3`). No unit: lengths are mm, angles degrees.
- A comment on a line of its own is kept by the converter; the log of the program has no place for it (as before).

## 2. Values

| kind | written | |
|---|---|---|
| number, whole number | `12.5`, `4` | |
| yes or no | `true`, `false` | `sketches = true`; false is the same as leaving it out, unless the table says otherwise (`chain`) |
| text, name | `"Back Wall"` | always in quotes; no double quote inside a name |
| word of a choice | `"cut"` | one of a fixed list |
| point, way, direction | `{0, 0}`, `{0, 0, 10}` | |
| list | `{{0, 30}, {70, 42}}` | where several things may stand, one alone may be written without the outer braces: `edges = 7`, `row = "A"`, `near = {20, 0, 20}` |
| choice with values of its own | `{"star", count = 8}` | the first value is the kind, the others have names; a kind without values may stand as the word alone: `"circle"` is `{"circle"}`. A name that does not belong to the kind is refused |
| formula | `{"mul", "wall", 2}` | only where a number is expected, see 4 |
| row | `"Part.2"` | see 5 |

FACE (`body:fillet`, later arrays and measuring): `{"top", step = 1}`, `{"floor", step = 2}`, `{"bottom", step = 1}`, `{"side", step = 1, line = 0}`, `{"round", step = 1, circle = 0}`, `{"face", id = 5}`. Steps count from 1 and are 1 when left out; lines, circles from 0.

OUTLINE: the number `sketch:regions {}` gives, or `{"line", id = 4}`, `{"circle", id = 0}` (the outline that line or circle belongs to).

PATH (`sketch:outline`): points and sides in their order. `{"arc", to, center, turn?}`, `{"spline", through, start_angle?, end_angle?, smooth?, spacing?}`, `{"parabola", to, apex}`, `{"conic", to, apex, rho}`, `{"ellipse", to, center, radii, angle?, turn?}`. A side goes on from the point before it.

Where a sketch lies (`sketch:new`, name `on`): `"xy"`, `"xz"`, `"yz"`, a face `{"top" | "floor" | "bottom", step = n}`, `{"plane", origin?, x_axis?, y_axis?, normal?}`, `{"aimed", at, direction | towards}`.

## 3. Names

- Every value has a name; a value without one is refused (inside a table the kind and the parts of a point or list have none).
- Any order. A name twice is refused.
- One name means one thing in all commands:

| name | meaning | instead of the old |
|---|---|---|
| `row` | the row or rows a command changes | `row`, `part` |
| `tool` | the part it is changed with | `by`, `with` |
| `sketch` | the sketch that is drawn in or pulled | (was: the open one) |
| `name` | what something will be called | `name`, `to` |
| `at`, `by`, `center`, `direction` | a point, a way, a middle, a direction | `at`, `dx dy dz`, `around`, `dir` |
| `angle` | a turn, degrees | `turn`, `angle` |
| `lean`, `slope` | how far a wall leans; the slope of a cone or chamfer | `angle` |
| `count` | how many | `sides`, `lobes 6`, `count` |
| `step` | a step in the history of a part, from 1 | `on`, `step`, `sketch` |
| `mode` | new, add, cut | the bare words |
| `style` | drawn, aux, center | `aux`, `centre`, `off` |

- American spelling: `center`, `color`.
- "Off" is a verb of its own (`remove_mark`, `unmirror`), not a value; so a name never has two meanings, and `off` can be the name of a thing.
- Three names belong to every command and are written by the program: `hide_tool`, `with_negatives`, `with_before`.

### How words with two meanings split

| old | new |
|---|---|
| `section lobes 8 depth 4` (a kind and a count; `depth` beside it) | `section = {"lobes", count = 8, depth = 4}` |
| `inner 26 round 2` | `inner_radius`, `corner_radius` inside the section |
| `counter 20`, `counter ratio golden`, `counter off` | `counter = 20`, `counter_ratio = "golden"`, `counter = "none"` |
| `angle`: a draft, a slope, a turn, a flank | `lean`, `slope`, `angle`, `flank_angle` |
| `turn 30` of a polygon, `turn left` of an arc, the command `turn` | `angle = 30`, `turn = "left"`, `row:turn` |
| `from`, `to`: points, distances, a range, a target | `from`, `to` are points of a line only; `reach = {-5, 9}`, `arc = {0, 90}`, `span = {0, 20}`, `into = "Frame.1"`, `name = ...` |
| `sketch` (a new one), `edit sketch 2` (a step) | `sketch:new`, `body:edit_step { step = 2 }` |
| `delete row`, `delete face`; `move row`, `move face`, `move 10 20` (the mouse) | `row:delete`, `body:delete_faces`; `row:move`, `body:move_faces`, `script:mouse` |
| `cut` (a boolean, a word of a pull, of a sketch) | `body:cut`, `mode = "cut"` |
| `outline line 4` | `outlines = {{"line", id = 4}}` |
| `cylinder`, `hole`, `negative hole` | `body:rod`, `body:hole`, `negative:hole` |

## 4. Formulas (decided, not built)

A table where a number is expected is a formula in Polish notation: the operation, then the operands; each operand is a number, the name of a parameter as a string, or a formula.

`{"mul", {"add", "wall", "gap"}, 2}` is (wall + gap) x 2.

| operands | operations |
|---|---|
| two or more | `add`, `mul`, `min`, `max` |
| two | `sub`, `div`, `pow`, `mod`, `atan2` |
| one | `neg`, `abs`, `sqrt`, `floor`, `ceil`, `round`, `sin`, `cos`, `tan`, `asin`, `acos`, `atan` |
| none | `pi` |

Angles in degrees everywhere (`{"sin", 30}` is 0.5). A division by zero, a root of a negative number and every result that is no finite number are refused with the place of the formula. A formula and a choice look alike and are told apart by the place alone: no name of any command takes both. Today a formula is recognised and refused: "this is a formula, and it is written right; formulas are not worked out yet: write the number".

## 5. References

- A row is named by its text, as today (`"Part.2"`; the number may be left out when only one row fits).
- Where a command changes a part or draws in a sketch, it can name it: `row = "Plate.1"`, `sketch = "Sketch.2"`. Left out: the selected rows, or the active part and the open sketch, as today. The window and the converter leave it out where today's log leaves it out.
- **Where the identity goes.** Every reference is a value of the kind `row` (also `tool`, `sketch`, `into`, `at_members`, `radius_from`). Whatever form the identity takes, it is one more way to write a value of that kind; no command and no name changes. The proposal is the chapter Handles. Until then `{id = ...}` in such a place is refused with "not built yet".

## 6. Files

- `.cdf`, `.cdg` (its formula), `project.cadaster`: the first line is `# CADaster project, format 3`; the first line only may begin with `#` (Lua passes over it too). Notes are `-- ...`. An older program reads the 3 and says that a newer one made the file.
- A file is of ONE form: the head tells it, else its first command. A text without a head can be written by hand or by a model.
- The program writes one command per line. Setting `files.commands`: `luaml` (default) or `old`.
- A line that has no command yet is carried unchanged: `old:line { text = "array row \"Pin.1\" line dx 20 count 4" }`. It runs as it always did. This is also a way to use every old command in a new text. It goes away with stage 2.
- A command of a file that says something wrong is refused alone, kept and marked (`-- refused: body:fillet { ... } ## why`), and the reading goes on, as before. A text that is not whole is not opened at all.
- Numbers a model was built with stand before the command that was built with them: `project:precision_new { value = 0.0001 }`, `setting:set { name = "numbers.geometry....", value = 2e-7 }`.
- A file that was saved and opened again may hold the tool of a live `cut`, `fuse` or `common` in quotes inside where it had none; it means the same.
- `cadaster --convert old.cdf new.cdf` (also from a `.cdg`): nothing is run, notes and empty lines stay, every line that is carried is listed. A file that is there is not written over. Commands quoted inside NOTES are not converted.

## 7. What is refused, and how

Every refusal says line, column, what stands there, what is right, and an example of that command.

| written | the answer |
|---|---|
| `for`, `while`, `repeat` | `line 2, column 1: for: a loop cannot stand here: commands are data, nothing in them is run` |
| `function`, `if`, `local`, `return` | the same, with `a function`, `a condition`, `a variable`, `a statement of a program` |
| `r = 5` | `r = ... is a variable, and there are none` |
| `radius = r` | `r stands here like a variable, and there are none: a text goes in quotes: "r"` |
| `radius = 2 * 5` | `* makes an expression of it ... A formula is a table with the operation first: {"mul", 2, 3}` |
| `radius = max(1, 2)` | `max(...) is the call of a function` |
| no closing brace | `this { is not closed with }: the command is not whole and is not run` (the place of the open brace) |
| `radus = 5` | `radus is not a name of sketch:circle; is it radius? Names of sketch:circle: ...` |
| `angle = 5` in a pull | `angle is not a name of body:extrude; it is called lean here` |
| `body:extrud`, `sketch:extrude` | `there is no command body:extrud; is it body:extrude?` |
| `at = 5` | `here stands the number 5, and it must be a point {x, y}` |
| `radius = "5"` | `a number stands without quotes: 5` |
| a name that must be there is missing, or two that exclude each other | `one of radius, diameter is missing`; `only one of radius, diameter can be given` |
| `vase.make { }`, an old line | a colon, not a dot; one text, one form, and the converter is named |

## 8. The table: old command, new command

`!`: must be given. N number, n whole number, ROW one row, ROWS one or several, bool true or false, raw: written by the program. In brackets the old word.

### 8.1 Built (printed from the program)

| old | command | names: kind (old word) |
|---|---|---|
| `sketch` | `sketch:new` | on: "xy" \| "xz" \| "yz" \| {"top", step = n} \| {"floor", step = n} \| {"bottom", step = n} \| {"plane", origin? = a point {x, y, z}, x_axis? = a direction {x, y, z}, y_axis? = a direction {x, y, z}, normal? = a direction {x, y, z}} \| {"aimed", at = a point {x, y, z}, direction? = a direction {x, y, z}, towards? = a point {x, y, z}} (words of its own); mode: "add" \| "cut" (the bare word); name: text (`name`); exact: bool (`exact_name`); row: ROW (new: what was active) |
| `rect` | `sketch:rect` | from!: {x, y} (`from`); to: {x, y} (`to`); size: {width, height} (`width height`); style: "drawn" \| "aux" \| "center" (the bare word); sketch: ROW (new: what was active) |
| `circle` | `sketch:circle` | at: {x, y} (`at`); radius: N (`radius`); diameter: N (`diameter`); style: "drawn" \| "aux" \| "center" (the bare word); sketch: ROW (new: what was active) |
| `ngon` | `sketch:polygon` | at: {x, y} (`at`); count: n (`sides`); across!: N (`across`); angle: N (`turn`); style: "drawn" \| "aux" \| "center" (the bare word); sketch: ROW (new: what was active) |
| `poly` | `sketch:outline` | path!: PATH (words of its own); style: "drawn" \| "aux" \| "center" (the bare word); sketch: ROW (new: what was active) |
| `chain` | `sketch:chain` | path!: {{x, y}, ...} (words of its own); style: "drawn" \| "aux" \| "center" (the bare word); sketch: ROW (new: what was active) |
| `line` | `sketch:line` | from!: {x, y} (`from`); to!: {x, y} (`to`); style: "drawn" \| "aux" \| "center" (the bare word); sketch: ROW (new: what was active) |
| `spline` | `sketch:spline` | through: {{x, y}, ...} (`points`); control: {{x, y}, ...} (`control`); start_angle: N (`start_angle`); start_along: n (`start_along line`); end_angle: N (`end_angle`); end_along: n (`end_along line`); closed: bool (`closed`); spacing: "chord" \| "centripetal" (`spacing`); style: "drawn" \| "aux" \| "center" (the bare word); sketch: ROW (new: what was active) |
| `ellipse` | `sketch:ellipse` | at: {x, y} (`at`); radii!: {a, b} (`radii`); angle: N (`angle`); arc: {from, to} (`from_angle to_angle`); style: "drawn" \| "aux" \| "center" (the bare word); sketch: ROW (new: what was active) |
| `parabola` | `sketch:parabola` | vertex: {x, y} (`vertex`); focus: {x, y} (`focus`); height: N (`height`); half: "both" \| "right" \| "left" (`half`); reach: {from, to} (`from to`); through: {{x, y}, ...} (`through`); angle: N (`angle`); style: "drawn" \| "aux" \| "center" (the bare word); sketch: ROW (new: what was active) |
| `conic` | `sketch:conic` | from!: {x, y} (`from`); to!: {x, y} (`to`); apex!: {x, y} (`apex`); rho: N (`rho`); style: "drawn" \| "aux" \| "center" (the bare word); sketch: ROW (new: what was active) |
| `text $text` | `sketch:text` | text!: text (behind the word); at: {x, y} (`at`); height: N (`height`); stroke: N (`stroke`); spacing: N (`spacing`); align: "left" \| "center" \| "right" (`align`); angle: N (`angle`); form: "outline" \| "lines" (`form`); made: raw (`as`); sketch: ROW (new: what was active) |
| `offset` | `sketch:offset` | distance!: N (`distance`); side: "around" \| "out" \| "in" \| "left" \| "right" (`side`); corners: "round" \| "sharp" (`corners`); source: "keep" \| "aux" (`source`); lines: n or a list of them (`line`); circles: n or a list of them (`circle`); made: raw (`as`); sketch: ROW (new: what was active) |
| `aux` | `sketch:helper` | at!: {x, y} (`at`); direction!: {dx, dy} (`dir`); sketch: ROW (new: what was active) |
| `aux ... off` | `sketch:remove_helper` | helper!: n (`helper`); sketch: ROW (new: what was active) |
| `aux` | `sketch:style` | lines: {n, ...} (`lines`); circles: {n, ...} (`circles`); style!: "drawn" \| "aux" \| "center" (the bare word); sketch: ROW (new: what was active) |
| `aux mode $style` | `sketch:draw_style` | style!: "drawn" \| "aux" (behind the word) |
| `len` | `sketch:set_line` | line!: n (`line`); length!: N (`length`); sketch: ROW (new: what was active) |
| `dia` | `sketch:set_circle` | circle!: n (`circle`); diameter!: N (`diameter`); sketch: ROW (new: what was active) |
| `moveline` | `sketch:move_line` | line!: n (`line`); by!: {dx, dy} (`by`); sketch: ROW (new: what was active) |
| `movecircle` | `sketch:move_circle` | circle!: n (`circle`); by!: {dx, dy} (`by`); sketch: ROW (new: what was active) |
| `mark` | `sketch:mark` | name!: text (`name`); at!: {x, y} (`at`); sketch: ROW (new: what was active) |
| `mark ... off` | `sketch:remove_mark` | name!: text (`name`); sketch: ROW (new: what was active) |
| `clear` | `sketch:clear` | sketch: ROW (new: what was active) |
| `regions` | `sketch:regions` | sketch: ROW (new: what was active) |
| `extrude` | `body:extrude` | height: N (`height`); mode: "new" \| "add" \| "cut" (the bare word); lean: N (`angle`); twist: N (`twist`); lean_lines: {{line, degrees}, ...} (`lean_line`); reach_lines: {{line, mm}, ...} (`reach_line`); lean_circles: {{circle, degrees}, ...} (`lean_circle`); reach_circles: {{circle, mm}, ...} (`reach_circle`); regions: {{x, y}, ...} / {n, ...} / "rest" (`regions`); outlines: OUTLINE or a list of them (`outline`); runs: {n, ...} or a list of them (`run`); holes: OUTLINE or a list of them (`hole`); inner_outlines: "holes" \| "ignore" (`inner`); anywhere: bool (`anywhere`); row: ROWS (`row`); sketch: ROW (new: what was active) |
| `make` | `body:extrude_each` | height: N (`height`); lean: N (`angle`); regions: {{x, y}, ...} / {n, ...} / "rest" (`regions`); outlines: OUTLINE or a list of them (`outline`); runs: {n, ...} or a list of them (`run`); holes: OUTLINE or a list of them (`hole`); inner_outlines: "holes" \| "ignore" (`inner`); sketches: ROWS (`sketches`) |
| `revolve` | `body:revolve` | mode: "add" \| "cut" (the bare word); regions: {{x, y}, ...} / {n, ...} / "rest" (`regions`); outlines: OUTLINE or a list of them (`outline`); runs: {n, ...} or a list of them (`run`); holes: OUTLINE or a list of them (`hole`); inner_outlines: "holes" \| "ignore" (`inner`); row: ROWS (`row`); sketch: ROW (new: what was active) |
| `helix` | `body:helix` | pitch!: N (`pitch`); turns!: N (`turns`); sketch: ROW (new: what was active) |
| `conecut` | `body:cone_cut` | slope: N (`angle`); row: ROWS (`row`); sketch: ROW (new: what was active) |
| `cut` | `body:cut` | row: ROW (`row`); tool!: text (`by`); apply: bool (`apply`); drop_tools: bool (`drop_tools`); at_members: text (`at members of`); at_points: text (`at points of`); places: {at = a point {x, y, z}, normal? = a direction {x, y, z}, turn? = N} (words of its own); loose: N (`loose`); tool_body: raw (`body`) |
| `fuse` | `body:fuse` | row: ROW (`row`); tool!: text (`with`); apply: bool (`apply`); drop_tools: bool (`drop_tools`); at_members: text (`at members of`); at_points: text (`at points of`); places: {at = a point {x, y, z}, normal? = a direction {x, y, z}, turn? = N} (words of its own); loose: N (`loose`); tool_body: raw (`body`) |
| `common` | `body:common` | row: ROW (`row`); tool!: text (`with`); apply: bool (`apply`); drop_tools: bool (`drop_tools`); at_members: text (`at members of`); at_points: text (`at points of`); places: {at = a point {x, y, z}, normal? = a direction {x, y, z}, turn? = N} (words of its own); loose: N (`loose`); tool_body: raw (`body`) |
| `combine` | `body:uncombine` | row: ROWS (`row`) |
| `apply` | `body:apply` | row: ROW (`row`); tools: ROWS (`tools`); drop_tools: bool (`drop_tools`); made: raw (`step`) |
| `fillet` | `body:fillet` | radius!: N (`radius`); edges: {n, ...} (`edge`); between: {FACE, FACE} or a list of them (`between`); near: {x, y, z} or a list of them (`near`); chain: bool (`chain`); tolerance: N (`tolerance`); row: ROW (new: what was active) |
| `fillet ... change` | `body:change_fillet` | step!: n (`step`); radius: N (`radius`); edges: {n, ...} (`edge`); between: {FACE, FACE} or a list of them (`between`); near: {x, y, z} or a list of them (`near`); chain: bool (`chain`); tolerance: N (`tolerance`); row: ROW (new: what was active) |
| `fillet ... remove` | `body:remove_fillet` | step!: n (`step`); row: ROW (new: what was active) |
| `chamfer` | `body:chamfer` | size!: N (`size`); second_size: N (`size2`); slope: N (`angle`); flip: bool (`flip`); edges: {n, ...} (`edge`); between: {FACE, FACE} or a list of them (`between`); near: {x, y, z} or a list of them (`near`); chain: bool (`chain`); tolerance: N (`tolerance`); row: ROW (new: what was active) |
| `chamfer ... change` | `body:change_chamfer` | step!: n (`step`); size: N (`size`); second_size: N (`size2`); slope: N (`angle`); flip: bool (`flip`); edges: {n, ...} (`edge`); between: {FACE, FACE} or a list of them (`between`); near: {x, y, z} or a list of them (`near`); chain: bool (`chain`); tolerance: N (`tolerance`); row: ROW (new: what was active) |
| `chamfer ... remove` | `body:remove_chamfer` | step!: n (`step`); row: ROW (new: what was active) |
| `edges` | `body:edges` | near: {x, y, z} (`near`); step: n (`step`); row: ROW (new: what was active) |
| `edit` | `body:edit_step` | step!: n (`sketch`) |
| `activate` | `row:activate` | row!: ROW (`row`); as_instance: bool (`as_instance`) |
| `activate ... root` | `row:activate_top` | none |
| `select` | `row:select` | row!: ROWS (`row`) |
| `select ... off` | `row:select_none` | none |
| `rename` | `row:rename` | row: ROW (`row`); name!: text (`to`); exact: bool (`exact_name`) |
| `delete` | `row:delete` | row: ROWS (`row`); apart: bool (`apart`) |
| `hide` | `row:hide` | row: ROWS (`row`) |
| `show` | `row:show` | row: ROWS (`row`) |
| `eye ... sketches ... on` | `row:show_sketches` | row: ROWS (`row`) |
| `eye ... sketches ... off` | `row:hide_sketches` | row: ROWS (`row`) |
| `move` | `row:move` | row: ROWS (`row`); into!: text (`to`) |
| `copy` | `row:copy` | row: ROWS (`row`); parts: "instances" \| "copies" (`parts`); own: text or a list of them (`own`); sketches: bool (`sketches`); own_part: bool (`own_part`) |
| `instance` | `row:instance` | row: ROWS (`row`) |
| `own` | `row:make_own` | row: ROWS (`row`); sketches: bool (`sketches`); name: text (`name`); exact: bool (`exact_name`) |
| `place` | `row:place` | row: ROWS (`row`); by!: {dx, dy, dz} (`dx dy dz`) |
| `turn` | `row:turn` | row: ROWS (`row`); axis: "x" \| "y" \| "z" (`axis`); angle!: N (`angle`); center: {x, y, z} (`center`) |
| `lay` | `row:lay` | plane!: "xy" \| "xz" \| "yz" (`plane`); row: ROWS (`row`) |
| `mirror` | `row:mirror` | plane!: "xy" \| "xz" \| "yz" (`plane`); row: ROWS (`row`) |
| `mirror ... off` | `row:unmirror` | row: ROWS (`row`) |
| `color` | `row:color` | color!: text (`hex`); row: ROWS (`row`) |
| `color ... off` | `row:remove_color` | row: ROWS (`row`) |
| `material` | `row:material` | material!: text (`name`); row: ROWS (`row`) |
| `material ... off` | `row:remove_material` | row: ROWS (`row`) |
| `part` | `part:new` | name: text (`name`); exact: bool (`exact_name`) |
| `assembly` | `assembly:new` | name: text (`name`); exact: bool (`exact_name`) |
| `vase.make` | `vase:make` | name: text (`name`); section: {"lobes", count? = n, depth? = N} \| {"star", count? = n, inner_radius? = N, corner_radius? = N} \| {"polygon", count? = n, corner_radius? = N} \| "circle" \| "sketch" (words of its own); height: N (`height`); radius: N (`radius`); radius_at: {{height, radius}, ...} (`radius_at`); radius_from: text (`radius_from`); twist: N (`twist`); twist_at: {{height, angle}, ...} (`twist_at`); counter_ratio: N / "default" / raw (`counter ratio`); counter: N / "none" (`counter`); counter_at: {{height, angle}, ...} (`counter_at`); if_not_united: "pair" \| "refuse" (`if_refused`); between: "smooth" \| "straight" (`between`); wall: N (`wall`); floor: N (`floor`); tolerance: N (`tolerance`); exact: bool (`exact_name`); sketch: ROW (new: what was active) |
| `vase.change` | `vase:change` | row: ROWS (`row`); section: {"lobes", count? = n, depth? = N} \| {"star", count? = n, inner_radius? = N, corner_radius? = N} \| {"polygon", count? = n, corner_radius? = N} \| "circle" \| "sketch" \| {depth? = N, inner_radius? = N, corner_radius? = N} (words of its own); height: N (`height`); radius: N (`radius`); radius_at: {{height, radius}, ...} (`radius_at`); radius_from: text (`radius_from`); twist: N (`twist`); twist_at: {{height, angle}, ...} (`twist_at`); counter_ratio: N / "default" / raw (`counter ratio`); counter: N / "none" (`counter`); counter_at: {{height, angle}, ...} (`counter_at`); if_not_united: "pair" \| "refuse" (`if_refused`); between: "smooth" \| "straight" (`between`); wall: N (`wall`); floor: N (`floor`); tolerance: N (`tolerance`); sketch: ROW (new: what was active) |
| `vase.list` | `vase:list` | row: ROWS (`row`) |
| `undo` | `project:undo` | none |
| `list` | `project:list` | none |
| `log` | `project:log` | none |
| `refused` | `project:refused` | none |
| `up` | `project:up` | axis!: "y" \| "z" (`axis`) |
| `precision new $value` | `project:precision_new` | value!: N (behind the word) |
| `precision between $which` | `project:precision_between` | which!: "coarser" \| "finer" \| "part" (behind the word) |
| `precision $value` | `project:precision` | value!: N (behind the word); row: ROWS (`row`) |
| `precision` | `project:precisions` | none |
| `set $name $value` | `setting:set` | name!: text (behind the word); value!: raw (behind the word) |
| `set $name` | `setting:get` | name!: text (behind the word) |
| `save` | `file:save` | file!: text (`file`) |
| `step` | `file:step` | file!: text (`file`); anyway: bool (`anyway`); row: ROW (`row`) |
| `stepall` | `file:step_all` | file!: text (`file`); anyway: bool (`anyway`) |
| `stl` | `file:stl` | file!: text (`file`); anyway: bool (`anyway`); pose: "own" \| "project" (`pose`); row: ROW (`row`) |
| `stlall` | `file:stl_all` | file!: text (`file`); anyway: bool (`anyway`) |

### 8.2 The other commands of the model (stage 2, proposed)

| old | command | names |
|---|---|---|
| `delete face <n>`, `near`, `edge <n>` | `body:delete_faces` | faces: {n, ...} / near: {x, y, z} or a list / edge: n; row |
| `move face ... by` | `body:move_faces` | faces / near / edge as above; by!: {dx, dy, dz}; row |
| `loft through ...` | `body:loft` | through: ROWS; between: "smooth" \| "ruled" (bare word); match: "corners" \| "length"; ties: {{{x, y}, {x, y}}, ...} (`tie`); mode: "add" \| "cut"; row; made: raw (`as`) |
| `sweep profile A along ...` | `body:sweep` | profile!: ROW; along!: {"sketch", row!} \| {"edges", ids!, row!} \| {"near", points!, row!} \| {"face", id or near, hole?, row!}; chain: bool; seat: "drawn" \| "zero"; keep: "square" \| "upright"; up: {x, y, z}; corner_radius: N (`round`); mode; row; made: raw |
| `shell thickness` | `body:shell` | thickness!: N; open: {{"near", at!} \| {"face", id!}, ...}; side: "in" \| "out"; row; made: raw |
| `cylinder from to` | `body:rod` | from!: {x, y, z}; to!: {x, y, z}; diameter!: N; inner_diameter: N (`inner`); name; exact |
| `hole ...`, `hole off` | `body:hole`, `body:remove_hole` | diameter!: N; span!: {from, to} (`from`, `to`); mouth: {"countersink", diameter!, angle!} \| {"counterbore", diameter!, depth!}; row |
| `prove` | `body:prove` | row: ROWS |
| `detail holes off ...` | `project:detail` | holes: bool; sinks: bool; chamfer: N |
| `fix ... on ... mark`, `fix off` | `row:fix`, `row:unfix` | row; on!: ROW; mark!: text; flip: bool |
| `join ... mark ... to ... to_mark`, `join off` | `row:join`, `row:unjoin` | row; mark!: text; to_row!: ROW (`to`); to_mark!: text |
| `part set ...` | `part:set` | row / number: n (`part`); all: bool; material, strength, coating, article, color: text; density: N; "none" takes a word away (`off`) |
| `parts [all\|shown]` | `part:list` | count: "all" \| "shown" |
| `replace ... with ...` | `part:replace` | row / number: n; all: bool; except: ROWS; with!: {"number", id!} \| {"row", row!} \| {"new", part!: "fasteners:bolt", the names of that command} |
| `array ... line` | `array:line` | row; by: {dx, dy, dz} or total: {x, y, z} (`to`); count!: n; second: {by!, count!} (`line2`, `count2`); skip: {n, ...} |
| `array ... around`, `helix` | `array:around`, `array:helix` | row; axis; center: {x, y, z} (`at`); count!: n; angle: N or angle_step: N (`step`); rise!: N (helix); skip |
| `array ... along edge` | `array:along` | row; edge!: n; of: ROW; count!: n; cover: {0, 1} (`from`, `to`); orient: "normal" \| "keep"; face: FACE; skip |
| `array row A count 12`, `skip off`, `apart` | `array:change`, `array:apart` | the names of the kind; skip: {} (`off`) |
| `negative row T of P`, `negative off` | `negative:make`, `negative:remove` | tool!: ROWS (`row`); row: ROW (`of`) |
| `negative hole ...` | `negative:hole` | row (`of`); diameter!: N; depth: N or through: bool; at: {x, y, z}; normal / direction / towards: {x, y, z}; mouth: {"fillet", radius!} \| {"chamfer", size!} \| {"countersink", diameter!, angle!} \| {"counterbore", diameter!, depth!}; bottom: "flat" \| {"cone", angle!} |
| `gears.make` | `gears:make` | teeth: n; module, width, bore, backlash, tolerance: N; profile: {"involute", angle?, shift?} \| {"cycloid", roll?}; helix: N; herringbone: bool; ring: {rim?} (`inner`, `rim`); end_chamfer: {size!, slope?}; tooth: {addendum?, dedendum?, corner_radius?}; name; exact |
| `gears.pair` | `gears:pair` | teeth!, shift, bore, addendum: {first, second}; the rest as make |
| `gears.change`, `gears.list` | `gears:change`, `gears:list` | row; the names of make; blank: bool (`teeth off`); misfit: "refuse" \| "resize" \| "cut" |
| `sheet.plate`, `sheet.profile` | the same with a colon | thickness, bend_radius (`radius`), k_factor (`k`), length: N; flip: bool; regions, outlines, runs, holes, inner_outlines; sketch |
| `sheet.tray` | `sheet:tray` | width!, depth!, thickness, bend_radius, k_factor: N; bends: {{angle, length}, ...} |
| `sheet.flange` | `sheet:flange`, `sheet:remove_flange`, `sheet:corner_gap` | sides!: {n, ...}; angle, height, length, slit, gap: N; ends: {left, right}; rim: {width!, turn: "in" \| "out", inset: {left, right}}; level: "shortest" \| "longest"; row |
| `sheet.flat`, `sheet.clashes` | the same with a colon | row; gap: N; distance: N |
| `sheet.box` | `sheet:box` | row (`part`); base!: SIDE; open: {SIDE, ...}; lid: "split" \| "none" \| "auto" \| SIDE; thickness, bend_radius, k_factor, gap: N; propose: bool; SIDE: "top" \| "bottom" \| {"side", line!} |
| `fasteners.bolt nut washer countersunk capscrew stud` (also without `fasteners.`) | `fasteners:bolt` ... | size: text; length: N; thick: bool; tip_ignition: bool (`pt`); norm, strength, material, coating: text; density: N; every measure by its old name (`hole` is hole_diameter, `from` is source); name; exact |
| `fasteners.thread`, `off` | `fasteners:thread`, `fasteners:remove_thread` | circle: n; diameter!, pitch!, length: N; row |
| `fasteners.threadform`, `fasteners.standard`, `off` | `fasteners:thread_form`, `fasteners:standard`, `fasteners:no_standard` | row; flank_angle: N; standard!: text (`name`) |
| `bearings.ball` | `bearings:ball` | designation, suffix, series: text; bore (`d`), outer_diameter, width, corner_radius, ball_diameter: N; ball_count: n; detail: "full" \| "simple"; source: text; name; exact |
| `pins.pin`, `pins.dowel` | `pins:pin`, `pins:dowel` | diameter, length, chamfer: N; name; exact |
| `profiles.bar` | `profiles:bar` | type, norm, size!, material, article: text; length: N; reference: "centroid" \| "box_corner" \| "box_center" (`origin`); made: raw (`outline`); name; exact |
| `profiles.list`, `profiles.switch`, `profiles.cutlist` | the same with a colon | type, norm, size, material: text; on!: bool (switch) |
| `step.open` | `file:open_step` | file!: text; as: "part" \| "assembly"; name; exact |
| `stl.open` | `mesh:open` | file!: text; scale: N; name; exact |
| `mesh.section` | `mesh:section` | row; fit: "arcs" \| "lines" \| "spline"; within, least: N; near: {x, y}; style; made: raw |
| `mesh.recognise`, `mesh.holes` | `mesh:recognize`, `mesh:holes` | row / file: text; scale, angle, within: N; kinds: {"flat"}; shell: n \| "all"; name; exact; made: raw |
| `file.add` (written by the program) | `file:add` | file!: text; names: {{old, new}, ...}; commands!: text, the commands of the added file. With handles the list of names is not needed |

### 8.3 Questions, files, window, scripts (stage 2, proposed)

| old | command | names |
|---|---|---|
| `measure angle A B` | `measure:angle` | of!: a list of one, two or three THINGs. THING: {"edge", id!, row?, at?} \| {"face", ...FACE, row?} \| {"line", id!} \| {"point", at!} \| {"row", row!} |
| `measure distance`, `... nearest` | `measure:distance` | between!: {THING, THING}; nearest: bool |
| `measure face`, `measure edge` | `measure:face`, `measure:edge` | face!: FACE / edge!: n; row |
| `measure edgefaces`, `box`, `size`, `lean`, `radius` | `measure:edge_faces`, `measure:box`, `measure:size`, `measure:lean`, `measure:radius` | row; thickness: N; all: bool; up: "x" \| "y" \| "z"; height!: N (`at`, radius) |
| `measure compare A with B` | `measure:compare` | row!: ROW; with!: ROW; within: N; points: n |
| `measure off` | `measure:clear` | none |
| `open`, `files associate`, `files.thumbnails` | `file:open`, `file:associate`, `file:thumbnails` | file!: text; replace: bool; on: bool; ask: "state" \| "check" |
| `picture`, `picture atlas` | `picture:row`, `picture:atlas` | file!: text; row: ROWS; size, columns: n; view: text; names: bool; scale: "one" \| "each" |
| `about` | `project:about` | none |
| `set` (alone) | `setting:list` | none |
| `view front ...`, `corner fit flip last`, `tree`, `full` | `view:from`, `view:fit` ..., `view:tree`, `view:full` | side!: "front" ...; state!: "on" \| "off" \| "switch" |
| `view.lean`, `section` | `view:lean`, `view:section` | state!: "on" \| "off" \| "switch" \| "flip"; up; row |
| `sheet.unfold_view`, `sheet.bend_anim` | `view:unfolded`, `view:bend` | state; row |
| `ui <id>`, `macro <name>`, `icons reload` | `window:press`, `window:macro`, `window:reload_icons` | action!: text; name!: text; without a name: `window:actions`, `window:macros` |
| `ribbon set next tab less fold reset` | `ribbon:choose next tab less fold reset` | set, tab: text; state |
| `table <t> list fields add edit remove prefer filter pin open apply` | `table:list` ... the same verbs | table!: text; entry: text (`row`); fields: a table with the names of the fields; state |
| `size move click rclick dclick drag rdrag mdrag wheel type key shot files shift ctrl anim icons` | `script:size mouse click drag wheel type key shot files hold animation icons` | at: {x, y}; from, to: {x, y}; button: "left" \| "right" \| "middle"; times: n; text, key, file: text |
| `sheet`, `fasteners` (an add-on alone) | `cadaster --commands sheet`, `cad_help` | |
| words that are gone (`pick`, `plane`, `angle`, `tray`, `box`, `flat`, `flange`, `clashes`, `newsketch`, `bolt` ...) | none: the converter knows them, the new form never had them | |

## 9. Handles (proposal; nothing of it is built)

The owner: "Can a part be named right when it is made? Say `nut = solid:new {}` makes a part which is then convenient to call so along the script."

```lua
plate = body:extrude { height = 10, name = "Plate" }
pin   = body:rod { from = {20, 20, -5}, to = {20, 20, 15}, diameter = 6 }
body:cut { row = plate, tool = pin }
row:rename { row = plate, name = "Back Wall" }     -- plate is still plate
body:fillet { row = plate, radius = 1, between = {{"top"}, {"side", line = 0}} }
```

(His `solid:new` is `part:new` in the table of this specification: it makes the empty part that the next pull fills. The pull itself can bind the part it makes.)

**It answers the open question of the identity.** The handle is the written form of what a thing IS; the label (`name = "Back Wall"`, in the tree `Back Wall.1`) is what it is CALLED. A reference by handle survives every rename; two rows may carry one label. `{id = ...}` is then not needed.

**It stays data.** Grammar: `command = [ word { "," word } "=" ] space ":" verb table`; a bare word is a value only where a ROW is expected. A handle is bound once, by a command that makes something, is never bound again, takes part in no expression. A reader that never runs anything can check all of it. It is valid Lua. The refusal of variables stays: `r = 5`, `radius = r` are refused as today.

| question | proposal |
|---|---|
| What can be bound | what a command MAKES: a part, a sketch, an assembly, an instance, a copy, an array, a mesh. The table of the commands says it for every command (`makes`: none, one, several). `x = row:hide {}` is refused: "row:hide makes nothing that could be called x" |
| A command that makes several things | `pinion, wheel = gears:pair { ... }`: as many handles as things, else refused with both numbers. One handle for all of them is a LIST and stands wherever several rows may stand: `letters = body:extrude_each { ... }`, `row:color { row = letters, ... }`. One out of a list: `{"item", of = letters, id = 3}`, from 1, in the order they were made. Which pieces a text has is known only when it is run, so a wrong number there is a refusal of that command, not of the text |
| The label | separate: `nut = part:new { name = "Nut" }`. Without `name` the label is what it is today (`Part.3`), never the handle: nobody should have to care for the label, and changing a handle must not change the tree **[open]** |
| Large and small letters | `Nut` and `nut` are the same handle (as names of commands are); writing both is no fault. No word of Lua, no `params`, `true`, `false` |
| Faces and steps | the faces keep their words and get an owner where the command has no `row`: `{"top", of = nut, step = 1}`. A pull that changes a part can bind its STEP: `pocket = body:extrude { mode = "cut", ... }`, then `on = {"floor", of = pocket}` and `body:change_fillet { step = rounding }`. That removes the numbers of steps, which are the most fragile thing in a script today. Numbers of edges (`edges = {7}`) stay numbers of the body as it is at that line; `between` and `near` are the durable way |
| Instances | `second = row:instance { row = nut }` binds the PLACE; the model is one. What is done through `second` is done to the model and shows on both; `{"top", of = second}` is that face where this instance stands (as `as_instance` today). `row:make_own { row = second }` keeps the handle `second` |
| A thing that is deleted | the handle stays bound to nothing: "nut was deleted by the command in line 12" |
| Used before it is bound | refused with the place, before anything is run: "nut is not bound before line 4; it is bound in line 9" or "...; is it nut1?" |
| Bound twice | refused before anything is run: "nut is bound already in line 3" |
| Bound and never used | no refusal: a model writes handles in advance, the window too. The answer of a file may count them |
| Scope | the open project, which is one log. So a model can bind in one MCP call and use the handle in the next. An undo that takes the command away takes its handle too. An added file keeps its handles to itself: this removes the renaming of rows that `file.add` does today |

**What the window writes.** A thing gets a number when it is made; the number is kept in the project, is never given twice (as the counters of names today) and does not change by undo, renaming or moving lines. The handle of a thing made by mouse is its kind and that number: `part_7`, `sketch_3`. It is not made from the label: labels change, repeat, and may be Russian. It is written only when a later command refers to the thing, so a file is not full of words nobody uses; it is the same word every time the file is written **[open]**. Handles that a person or a model wrote are kept as they are. When lines are re-ordered the word moves with its command; what then stands before its binding is refused as above.

**Side by side with names.** `row = "Part.2"` (quotes) is the label as it is at that moment, `row = nut` (bare) the thing. Both stay allowed, also in one file, because a person at the command line reads labels in the tree. The converter leaves labels. The program writes handles as soon as it can.

**What it costs.** Three pieces:
1. Reading: the grammar, `makes` in the table, the checks before running, faces with `of`. About 300 lines, no change inside. The handle becomes the label of that moment in the inner line. Alone it is a trap: a file with handles that is opened and SAVED would come back with labels.
2. **The log keeps every command as it was written, beside the inner line.** Today the log is the inner line only. This is the one deep change (undo, replay, added files, refused lines, the copy of the working project, `.cdg`). Parameters need exactly the same.
3. A number that stays for every row, and the window's handles from it.

**Recommendation: take it.** It is shorter than any identity in a table, a language model writes it by itself, and it needs no new idea in the reader. Nothing in stage 1. In stage 2 the grammar and the checks (1) together with (2), before the other commands are described, because every command gets its `makes` then. (3) with the work on identities. Until then `nut = ...` is refused as a variable.

## 10. Parameters (proposal; nothing of it is built)

The owner: "Could `params['x'] = 5` be added too? Then we can set the parameters and run a script, for example one put together by an LLM entirely without the program."

```lua
params.wall  = 2                              -- the same as params["wall"] = 2
params.width = 80                             -- mm
params.inner = {"sub", "width", {"mul", 2, "wall"}}
sketch:rect { from = {0, 0}, to = {"width", 50} }
body:extrude { height = {"mul", "wall", 3} }
```

### How a file declares them

| form | valid Lua | data only | remarks |
|---|---|---|---|
| `params['x'] = 5` | yes, when `params` is a table | yes, when the right side is data | the owner's. A model that knows Lua writes it without a card; quotes are easy to forget |
| `params.x = 5` | the same thing in Lua | yes | shorter, one per line, room for a comment, easy to compare and to change |
| `params { x = 5, wall = 2 }` | yes, a call | yes | a third kind of statement beside commands, without a gain over the next one |
| `param:set { x = 5 }` | yes | yes | like every command; but its names are free, where every other command refuses a name it does not know |

Which of them a small model gets right most often was NOT tested; the cold test of 2026-12-24 (12 tasks, two runs) can be repeated with parameters before this is fixed.

**Recommendation.** `params.x = 5` and `params["x"] = 5` are read as the same thing and DECLARE a parameter with its starting value; the program writes the short one. `param:set { x = 7 }` CHANGES declared ones; it is a command like others, a step of the log, one undo. So a typing error in a change is found (`param:set { wal = 3 }`: "there is no parameter wal; is it wall?"), and a declaration needs no command. `params { }` is not taken. `params` is the only word that may stand before `=` like this: `r = 5` stays refused, with the hint "a parameter is declared so: params.r = 5".

- A parameter is declared once, before the first command that uses it. Twice: refused with both places.
- Letters, digits, `_`; large and small letters are the same. The names of the operations (`add`, `mul`, `pi` ...) are refused: `{"mul", "add", 2}` could not be read by a person.

### Values and use

- A value is a number, `true` or `false`, a text, or a formula over parameters declared BEFORE it. So a circle cannot be written in declarations. `param:set` can make one: it is refused and the circle is named (`wall -> gap -> wall`).
- Where a number is expected: a string is the NAME of a parameter, a table is a formula (decided). A parameter that holds a text there is refused.
- Where a text or a word is expected a string is that text, so a parameter needs a form of its own: `size = {"param", "size"}`; the same form is allowed for numbers **[open]**. `params.plate = "wall"` is the text `wall`; the value of another parameter is `{"param", "wall"}`.
- A model will also write `height = params.wall`. It is a reference and no expression, and valid Lua: I would read it as `"wall"` and write it so **[open]**. `params.wall * 2` stays refused, and the refusal shows `{"mul", "wall", 2}`.
- Not declared: refused before anything is run, with the place, the nearest name and the declared ones. A whole number (`count`) must come out whole; `{"round", ...}` helps.
- No units: mm and degrees, as everywhere. What a number means stands in the comment behind it. A range (`least`, `most`) and a description for the table of the window can be added later as a command, `param:describe { wall = {least = 0.8, most = 5} }`.

### Changing them for a run

- `cadaster --open f.cdf --param wall=3 --param width=100 --run 'file:step_all { file = "out.step" }'`: the value takes the place of the declared one before the first command. A name the file does not declare is an error (exit code 1), nothing is run. The file is not changed.
- MCP: `param:set { wall = 3 }` through `cad_command`; the parameters and their values in `cad_state`.
- Window: a table of the parameters (name, value or formula, result, comment); an entry is a `param:set`.
- A changed parameter builds the model again from the first command that depends on it. Simplest first: from the beginning, as `undo` does today. **All or nothing**: when a command refuses with the new value, the model stays as it was and the answer names the command and its place.

### What a file remembers

The rule: a script remembers the settings of its build. The declaration stays as written, it is the starting value; the value the model was built with stands behind the declarations as a command: `param:set { wall = 3 }`. So the file opens as it was saved, and the starting value is still to be seen. `--param` is remembered in the same way, but only in a file that is saved from that run.

### With handles

Two sorts of names that cannot be mixed up: a handle is a bare word and stands where a ROW is expected; a parameter is a string and stands where a NUMBER is expected. `row = "wall"` is the label `wall`, `height = wall` is refused: "wall is a parameter: write it in quotes". One word may be both, the program does not mind.

### What does not follow a parameter

The log of today writes things out as numbers: a region by a point inside it, the finished body of an applied cut, the sides of a loft, the outlines of a text, numbers of edges. With parameters a command must keep what was SAID and work these out again. Where a reference is only a place (`regions = {{12, 30}}`, `near = ...`, `edges = {7}`) another value can miss it or meet another thing; the first is refused, the second cannot be noticed. The guide should say: with parameters use `between`, `outlines`, `runs`.

### The smallest first step, and what it adds to stage 2

1. **Numbers and names, for a run.** Declarations with plain numbers, names in number places, `--param`, refusals. The value takes the place of the name when the command is translated; nothing changes inside. About 200 lines. This already is the owner's case: a script written without the program, run with other values, exported. What it cannot do: a project that is SAVED holds the numbers and has lost the names. The program must say so when it saves, or refuse.
2. **Formulas**: one function over the table of operations, about 150 lines. The syntax is read today.
3. **The log keeps the command as written** (piece 2 of the handles). From then on names and formulas survive saving, `param:set` works in an open project, and the window can have its table.

Recommendation: 1 and 2 at the beginning of stage 2, 3 once for handles and parameters together, the table in the window after it.

## 11. What is decided here and was left open

| question | taken here |
|---|---|
| What carries what has no command yet | `old:line { text = ... }`, so a file is of one form from the first day |
| Pulls and booleans: a space `part` or `body` | `body`: they change the geometry; `part:` is what is bought or made (new, set, replace), `row:` its place in the tree |
| A value that is off | a verb of its own (`remove_...`, `un...`), not `off` |
| One thing where a list is expected | allowed without the outer braces |
| A fault of the writing in a file | the whole text is refused, nothing is run; a wrong name or value refuses only that command |
| The head of a file | `# CADaster project, format 3`, so that older programs say what is wrong |
| `row` / `sketch` on commands that act on the active thing | optional; inside it becomes an `activate` before the command, which closes or opens a sketch as `activate` does |
| Spelling | American (`center`, `color`, `recognize`) |
| Names of regions that two outlines share (1.2) | in quotes, because 1.10 and 1.1 are one number |
| The first version of the program that writes this form | the next one; `files.commands old` goes back |

## 12. The card for a language model

```
CADaster commands. One command: space:verb { name = value, name = value }   Lua data only: no loops, functions, variables, sums.
Every value has a name, any order. Texts and words in quotes "cut", "Part.1"; numbers without unit (mm, degrees); true / false;
point {x, y} or {x, y, z}; list {a, b}; a choice with values: {"star", count = 8}. The closing brace ends the command. Notes: -- text
sketch:new { on = "xy" | "xz" | "yz" | {"top", step = 1} | {"plane", origin = {0, 0, 10}, normal = {0, 0, 1}}, mode = "add" | "cut", name = "Base" }
sketch:rect { from = {0, 0}, to = {80, 50} }   sketch:circle { at = {30, 20}, radius = 5 }   sketch:polygon { at = {0, 0}, count = 6, across = 30 }
sketch:outline { path = {{0, 0}, {20, 0}, {"arc", to = {20, 10}, center = {20, 5}, turn = "left"}, {0, 10}} }
body:extrude { height = 10, mode = "new" | "add" | "cut", lean = 5, twist = 30 }   body:revolve {}   (the open sketch, round its line x = 0)
FACE: {"top", step = 1} {"floor", step = 2} {"bottom", step = 1} {"side", step = 1, line = 0} (the wall over line 0 of that sketch)
body:fillet { row = "Part.1", radius = 3, between = {FACE, FACE} }   body:chamfer { size = 2, edges = {7, 2} }   body:edges {} lists them
body:cut { row = "Plate.1", tool = "Pin.1" }   also body:fuse, body:common
vase:make { section = {"lobes", count = 8, depth = 4}, radius_at = {{0, 35}, {60, 50}, {160, 36}}, twist = 90, wall = 1.6, floor = 2, name = "V" }
row:place { row = "Part.2", by = {20, 0, 0} }   row:turn { row = "Part.2", axis = "z", angle = 90 }   row:rename { row = "Part.2", name = "Lid" }
A new row gets a number: name = "Lid" makes "Lid.1". project:list {} shows the names, project:undo {} takes one step back.
file:step_all { file = "all.step" }   file:stl { file = "v.stl", row = "V.1" }   Any old command: old:line { text = "..." }
```
