# Add-on "profiles": standard structural profiles

STATE: built in 0.0.59 (`crates/app/src/addons/profiles/`); the built-in library is compiled in
from its folder `data/`, the folder to copy is `examples/profiles-sample/`. Built otherwise than
written below:
- the command is `profiles.bar` (with `origin`), not `profiles.make`; the origin is the centroid
  when nothing else is said;
- two lists of settings, not four: `profiles.off` and `profiles.on`, materials in them with `@`;
  the command is `profiles.switch`. The team's file is not there yet (`Switches::of` asks a list
  of sources, it is one more);
- the colour is `colors.stock_part` of the settings, not one of the library;
- a folder that repeats something BUILT IN loses it, the built-in one stays.
Not built: the page with a check box per node, `sources` shown, `version` and the direction in the
mark of a part (the axis is Z of the part), the check of a printed mass, `profiles.check`.
## Files
    addons\profiles\library.lua     types, norms, shapes; materials.lua; one table per norm
    addons\profiles-<maker>\        library.lua + tables, `adds_to = "profiles"`
The headers of `profiles\library.lua` and `profiles-sample\library.lua` explain every field.
Compared with a library of today: a tree instead of one table; the size is a TEXT ("IPE 200");
named helper formulas (`values`); shape rules shared by several norms; `outline` and `holes` in a
row; `kind`, `color`; and the program adds `extrude height <length>` itself.

## Tree: type -> norm or series -> size
A node has a path: `channel/DIN 1026-1 UPN/UPN 100`. A name holds no `/`, `@`, `*` or `"`.
Folders are found at the start: `addons\profiles\`, then every `addons\profiles-*\`, by name.
- A folder may add types, shapes and norms, and refer to those of `profiles` (not to another maker's).
- A series of a maker stands where a norm stands, under a built-in type or his own; `by` says who
  published it, `series = true` that it is no norm. The user sees one tree.
- Two folders define the same type, shape or norm (same type and name): NEITHER is used, and what
  needs it is off (a folder with an error is left out whole). Note: `! profiles: slot/Series 5 is in addons/profiles-a/library.lua and in
  addons/profiles-b/library.lua: neither is used, rename one`.

## On, off, available: settings, never the tables
    profiles.off         = { "channel/EN 10365 UPE", "beam/EN 10365 HEM/HEM 1000", "tee" }
    profiles.on          = { "slot/Series 5" }         -- against `on = false` of a library
    profiles.available   = { "angle/EN 10056-1 equal@1.4301" }
    profiles.unavailable = { "angle/EN 10056-1 equal/L 200x200x24@1.4301" }
- A node that is off hides all below it; what is below keeps its own state for when it is on again.
- `<path>@<material>`: the path may be a type, a norm or a size; the longest path that fits wins.
- Without an entry a size is available in the base material of its norm and in no other.
- Same lists in the team's file and in the user's settings. The user's are read after the team's;
  whether he may switch on what the team switched off: open (spec-levels-and-tool-groups.md).
- A path that no folder defines any more stays in the list and does nothing.
- Commands: `profiles.set path "channel/EN 10365 UPE" off`, `profiles.set path "angle/EN 10056-1
  equal" material 1.4301 on`.

## Settings page and panel
- Settings > Profiles: the tree with a check box on every node (half filled: some below are off),
  a filter line, and columns for the materials. The page also names folder, `by` and `sources`.
- Panel: Type, Norm, Size, Material, Length, then Make. Each list shows only what is on; Material
  shows only what the size is available in. A list with one entry is not asked.

## Command
    profiles.make size "IPE 200" length 1500
    profiles.make size "RHS 100x50x5" norm "EN 10219-2" material S355 length 1500
- `size` is enough when one switched-on norm has it (180 of the 1122 designations stand in two:
  the tubes, hot and cold). Else: `! RHS 100x50x5 is in EN 10210-2 and EN 10219-2: add norm "..."`.
  `type` is needed only when type and norm are both ambiguous.
- `material` left out: the base material of the norm. `length` left out: the setting.
- The log gets everything written out, also the numbers of the row and, for a fixed shape, the
  outline: a project never depends on a table or on what is switched on.
- Refusals: `! UPN 100 in 1.4301 is switched off (settings, Profiles)`; `! EN 10365 UPE is
  switched off`; `! no profile UPN 105; near: UPN 100, UPN 120`.
- Position: middle of the bounding box of the section at the origin, y up, web upright, length
  along the extrusion. Part name: `IPE 200 x 1500`.

## A profile is STOCK, not a protected part
    kind = "protected"   bolts, pins: only instances, no editing; a copy becomes an ordinary part
    kind = "stock"       profiles: an ordinary part of the user; saw, drill, mitre it as you like
    color = "#7fa3b8"    the colour of such parts; not that of the fasteners. Own tree icon too
                         (`std.profile` does not exist yet)
The part keeps a MARK: folder and `version`, path (type, norm, size), material, article, length as
made, direction of the length in the part. Cutting, drilling and copying keep the mark (each half
of a sawn part has it); only the command that removes it, or changing the section on purpose, ends it.
The cut list reads it: one row per size, material and length. In the execution list of
`spec-standard-parts-executions.md` norm, size and material (and, for stock, the length) are the key
while the part is uncut; a cut part is counted by its mark as raw material, not as an execution.

## Data of others: trust and checks
A maker's folder is only data (LuaML): nothing in it is run, formulas know only + - * / and eight
functions, and lines may hold only `poly`, `rect` and `circle`. So a folder can add shapes and
nothing else; it cannot write files, call commands or change settings. It can still be wrong:
- at the start: names unique, columns there and above zero, shape, type, material and file known;
- when a size is made: `checks`; the outline closed and not crossing itself; arcs that fit their
  circle; openings inside, not touching each other (0.0.52 refuses all of these in words); the area
  compared with `area`, the mass with `mass`: over 1 % off a warning, over 5 % a refusal;
- answer: `! profiles-acme: Series 5/P40: area 7.31 cm2, the table says 8.31: not made`. One bad
  size does not switch off the others. A command `profiles.check folder <name>` does all sizes.
