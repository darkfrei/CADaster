# CADaster: architecture review (2026-12-22)

Read-only review. No project file was changed and cargo was not run. How to read the claims:
- RUN = I reproduced it with a copy of `target/release/cadaster` (built 09:32 today, before the
  add-on merge). I then checked that the code that causes it is still in the source of 11:50.
- READ = concluded from the source, not run.
- Counts come from three scripts in `/home/claude/work/arch-scratch/` (`callmap.py`, `report.py`,
  `levels.py`). How rough they are: section 2.1. Line numbers are of 11:50 and will drift;
  `paint.rs`, `unfold.rs` and `unfold_play.rs` were being edited while I read.

Size: app 1,697 functions, kernel 776, sketch 56 (production code, tests not counted).

## 1. Faults, ranked by cost
### A. Wrong results today (fix these before any cutting)

**A1. The log does not hold the angle and height a flange was made with. RUN.**
- Where: `App::run_quiet` (app.rs:748-755) puts two numbers from the SETTINGS into
  `Doc.flange_default`. `Doc::flange_words` (doc.rs:795-993) uses them. The log keeps the words
  as typed: `sheet.flange sides 1`.
- What goes wrong: with `sheet.flange_l_angle 45` the flange has 20329.202 mm3. Then `part`, then
  `undo`: Part.1 now has 18085.487 mm3. It became a 90 degree flange, silently, because of undoing
  something else. READ: opening the project with other settings also gives another part, since
  `App::load` reads the settings of that day.
- Fix: write the filled values into the line, as `window_defaults` does for `sheet.plate`. The
  parser already knows them (`filled`). Then delete `Doc.flange_default`.
- Cost small, risk low. Old projects keep the gap: on load, fill with 90 / 50 and say so.

**A2. The selection is a list of positions, and positions move. RUN.**
- Where: `App.picks`, `picked`, `face`, `hover` hold row indices. `Project::delete`
  (project.rs:830) renumbers all rows. Only the mouse path `App::delete` calls `forget()`.
  A typed, macro or MCP `delete` does not. Undo does not either.
- Example: rows A B C. `select row B; delete row A; delete` answers "C deleted (by default: the
  selected row "C")". The wrong part is gone.
- This is what spec-part-elements.md section 2 forbids: a value tied to a place in a list.
- Fix now: in `App::run_quiet`, remember the labels before the command and look the rows up again
  after it (small, low risk). Later: `Node` gets a number of its own that is never reused, and
  App holds that number (medium).

**A3. A chain of combined parts is not brought up to date. RUN.**
- Where: `Project::settle` (project.rs:191) calls `hand_tools()` exactly twice.
- Example: Part.1 common with Part.2, that with Part.3, that with Part.4. Change the height of
  Part.4 from 30 to 20. Part.1 stays at 12584 mm3. The next command, whatever it is, makes it
  7744. A STEP file written in between is wrong. Undo brings the stale value back.
- Fix: sort the parts by who needs whom and do one pass in that order; refuse circles there too
  (today only a circle of two is refused, project.rs, arm `cut`). About 40 lines.
- Cost small, risk low. It also saves one of the two passes.

**A4. `sheet.flat` places its blank from data that is stale during undo. RUN.**
- Where: project.rs, arm `flat`, reads `self.placed` (two places). WORKERS.md warns about
  exactly this, but nothing stops the code.
- Example: a plate at x = 200, `sheet.flat`, `part`, `undo`: the blank jumps by (-190, -30) mm.
- Fix: compute middle and reach from `d.part` and `pose_of`. Better: make `placed` private with a
  getter that is not reachable from `apply_line`. Cost small, risk low.

**A5. A refused command can leave half of its work in the model. RUN.**
- Where: `Project::apply_line` runs a line with several rows one row at a time and returns at the
  first error. `Project::run` takes no copy before (`Doc::run` does: `let before = self.clone()`).
- Example: `material name steel row "Part.1" "Assembly.1"` is refused, yet Part.1 is steel. It is
  not in the log. The next undo of anything takes the steel away again.
- MCP makes it worse: it tells the model "this command failed and changed nothing" (mcp.rs).
- Fix: on an error, rebuild the state from a copy taken before. Copying all nodes also copies
  meshes, so do it only for lines with several rows, `make`, `lay`, `cut`. Or check every row
  first, then act. Cost small, risk low.

**A6. A project that cannot be read to its end is overwritten through MCP. RUN.**
- Where: main.rs, the `--mcp` branch: `let _ = app.load(&text)`, then `app.home = Some(home)`.
  The window start keeps a `project-broken.cadaster`; this branch does not.
- Example: a 7 line file with one unknown word on line 4. After one `part` over MCP the file has
  4 lines. The rest is gone, without a word.
- The same file said `format 99`. Nobody noticed: `load_lines` skips every line that starts
  with `#`, so the format number in `FILE_HEAD` is written and never read.
- Fix: one function `open_home(app, dir)` for both branches; read the format number and refuse a
  newer one. Write project files to a temporary name and rename (today `std::fs::write` directly
  onto the only copy, after every command). Cost small, risk low.

**A7. The project file keeps the recipe only, never the result. READ.**
- The kernel is still changing. A file read by a newer kernel can give another body, or
  a refusal in the middle, and nothing compares.
- `detail holes off` changes bodies and exports but is neither in the log nor in the file.
- Fix: write a note line per part, `# check "Part.1" volume 12000.000 faces 6`, and the program
  version. Compare after loading, say what differs. Write `detail` as a note too.
  Cost small, risk none. It is also the cheapest regression test the project can have.

### B. Things that make every future change expensive
**B1. `App` is one bag of 67 fields, and 16 files add methods to it.**
- `project` is used in 19 files, `set` in 25, `size` in 17, `popup` in 9.
- 118 methods in app.rs, 91 in sheet/panel.rs, 37 in dropdown.rs, 30 in addons/library.rs ...
- Every method can touch every field, so a worker must know all of it. Groups that belong together:

| Proposed struct | Fields today | Used outside app.rs |
|---|---|---|
| `Input` | mouse, middle, click, far, ctrl, shift, hold, drag, typed | mostly `mouse`, `shift`, `typed` |
| `Choice` | picked, picks, sel, sel_more, face, hover, hover_edge, hover_sel | paint only |
| `Sketching` | tool, pending, aux_mode, base, grid, snapping, carry | paint, ribbon_core |
| `Pulling` | pull, pull_raw, pull_free, pull_rows, sheet_material | app_panels, app_regions |
| `Moving` | move_axis, move_drag, move_done, move_raw | paint |
| `Measuring` | measure_from, measured | paint |
| `TreeUi` | grab, menu, naming, tree_scroll | paint |
| `RibbonUi` | tab, tab_scroll, ribbon, ribbon_menu, ribbon_pop | ribbon_* |

- Fix: move the fields into these structs while the file is cut. Mechanical. Cost medium, risk low.

**B2. Seven places decide what a command word means.**
- `App::script` (137 lines), `App::run` + `run_quiet` (120), `macros::interface_command`,
  `addons::interface_command`, `Project::apply_line` (649 lines), `Doc::apply` (463),
  `mcp::call`. `pairs.rs` parses the same line first.
- What goes wrong: `step`, `stl`, `stepall`, `set`, `log`, `shot`, `files` exist only in
  `script`. Typed through `App::run` they do not exist, so the planned console would not know
  them. Export is written out four times (script, `save_all`, `save`, mcp). They have drifted:
  WORKERS.md says to use `step_paint::step_text` or colours are lost; `cad_save_step` with a part
  calls `Part::step_text` (READ).
- Fix: one table of words: word, class (model / interface / file / test), function. `App::run`
  walks it. `script` keeps only mouse, key and size words. Cost medium, risk medium.
  This must exist BEFORE the console window.

**B3. A key press is also the way actions are started.**
- `macros::ui` runs `app.key(a.key)`. Actions without a letter use private characters (25
  different ones in the code). `App::key` is 354 lines with 46 callees and asks the open windows first.
- What goes wrong: `ui <id>` while the settings window or a list is open is eaten by that window.
  MCP `cad_view` presses `h`, `f`, `x`, so it turns the person's own view, and lands in whatever
  panel is open.
- Fix: `Action` gets `run: fn(&mut App)`. A key looks up the action, not the other way round.
  Cost medium (registry in ribbon.rs, ribbon_core.rs and the add-ons), risk medium.

**B4. The core knows the sheet add-on by name.**
- Outside `addons/` the code names `addons::sheet` 41 times: doc.rs 17, app.rs 14, then project.rs, paint.rs,
  main.rs, model.rs, mcp.rs, places.rs. `App` has three sheet fields and `Step` two.
- `Addon` (addons/mod.rs) is a good table, but has no entries for: mouse press, move, release,
  wheel, frame, before/after a command, notes in the project file, timer. So those are direct calls.
- The next add-on with a panel must edit app.rs in about eight places.
- Fix: add those entries to `Addon`, and let `App` hold `addon_state: Vec<Box<dyn Any>>` or one
  enum. Cost medium, risk low. The GEOMETRY of flanges is really part of the model: move
  flange.rs, unfold.rs, boxwrap.rs under the model (section 3), do not hide it behind a table.

**B5. Bare pixels. The scale touches about 1,400 numbers in about 25 files (rough count).**
- Worst: paint.rs 182, settings_window.rs 132, table_list.rs 121, app_panels.rs 110,
  sheet/panel.rs 107, ribbon_page.rs 79, dropdown.rs 73.
- `size.0 - 262` stands 14 times in 6 files; the panel width 252 four times under three names.
- 89 lines compute with `CHAR_W`, a constant 8. The text width is always `len() * 8`.
- 8 of the sizes are settings already (`layout.*`): the only ones in one place.
- **The open question of spec-interface-scale.md has an answer: the font is a BITMAP**, 8 x 16,
  one size, 95 ASCII characters (view.rs, `font.bin`). At factor 1.25 its boxes fall between
  pixels: soft edges on the video card, uneven strokes on the processor.
  It also has no Russian and no German letters, so the LOCALE task is blocked by the same font.
- Fix: section 4, steps 8 to 10.

**B6. Texts and errors are the same thing.**
- `App.note` is the answer, the hint and the error. An error is a text that starts with `!`.
  About 15 places ask `starts_with('!')` to learn whether something worked.
- project.rs:928 decides by `e.contains("there is no row named")`. Change that sentence, or
  translate it, and deleting an assembly together with its part fails.
- 80 lines of the tests check `note.contains("english words")`.
- The kernel does it right: `Refusal` and `StepRefusal` are types; `model::why` turns them into
  words. But a `Refusal` carries no place and no number: "touches an edge" cannot say WHICH edge.
- Fix: `struct Said { ok: bool, key: &'static str, values: Vec<String> }` for new code; old texts
  move file by file with the locale. Cost large in total, small per file. Do it WITH the locale.

**B7. Texts in Rust.** About 3,600 string literals look like sentences (upper bound: it includes
command lines and help). pairs.rs 408, ribbon_direct_tabs.rs 330, app.rs 266, project.rs 203,
doc.rs 184, settings.rs 164. Ribbon labels are already data for add-on libraries; the built-in
sets are still Rust.

**B8. Three functions carry the model, and all three are too long to read.**
- `Project::apply_line` 649 lines, `Doc::apply` 463, `App::key` 354. 53 functions have 100 lines
  or more: together 9,700 lines. The median function has 8 lines.
- The problem is not "large files". It is a few giant `match` blocks. Cutting files without
  cutting these gains little: a worker must still read the whole arm list.
- project.rs belongs on the list of files to cut. It is missing there.

### C. Kernel
**C1. Two meshers, and the old one fails silently.**
- `Body::mesh` (mesh.rs, 523 lines, plus `mesh_cyl_general`, 359 lines, and tray_edge.rs) knows a
  list of special cylinder forms. `mesh_checked_rel` (mesh_any.rs, 720) is general and checked.
- Our own bodies are drawn with the old one, read bodies with the new one (model.rs:857,
  stepin.rs:679). `Body::mesh` answers a refusal with an EMPTY mesh (`unwrap_or_default`, mesh.rs:20).
- `drill_along_z` (model.rs:603) counts crossings of that mesh. Empty mesh = no crossing = the
  hole is not cut and nobody is told. Today read bodies take another road, so I have not seen it happen.
- 4 callers of the old one are left: `model::build`, `drill_along_z`, `clear::sure_mesh`,
  `round::mesh_closed`.
- Fix: send each to `mesh_checked_rel`, compare volume and triangle count on all examples, then
  make `Body::mesh` a thin wrapper. Cost medium, risk medium (speed must be measured; screw faces
  must be known to the new one first).

**C2. The app repairs the kernel from outside.** stepin.rs `changed` (100 lines), `sound`,
`combined_well`, `hole_is_clear` check the kernel's results, clean rounding noise out of
`Surface` values and refuse cases the kernel accepts wrongly. Every other user of the kernel would
need the same guards. Fix: move them into the kernel as `boss_checked`, `pocket_checked`,
`combine_checked`. Cost medium, risk low. Then the app would no longer match on `Surface` / `Edge`
(17 places in stepin.rs, 1 in model.rs).

**C3. No narrow door, but nearly.** The kernel is named in only 9 app files; most of it in model.rs
and stepin.rs. That is good. But `Body.vertices / edges / faces` are public fields, and face numbers are
positions in `faces`. The ids of spec-part-elements.md cannot come while others rely on
positions. Fix: getters now, fields private later (small, low risk).

**C4. The same vector mathematics many times.** `dot3`, `sub3`, `cross3` are in geom.rs, yet
`unit` is written 14 times and `dot` / `cross` / `sub` again in folded.rs, drill.rs,
boolean_pool.rs, step_conic.rs, trim.rs, flange.rs, unfold.rs, model.rs, stepin.rs. Real danger:
some `unit` return `Option`, others divide by zero. 109 times `1e-9`, 81 times `1e-12`, 60 times
`1e-6` stand bare. Fix: one `vec.rs`, exported; named tolerances. Small, low risk.

**C5. The public API has unused parts** (no use in the app): `parse_step`, `StepModel`,
`StepSolid`, `SplineCurve`, `Meet`, `Generator`, `Blank`, `ThreadForm::metric`, `spline_error`,
`placed_bodies`, `mesh_checked`, `area_checked`. And doubles: `through_hole` / `drill` / `bore`;
`volume` / `volume_checked` / `volume_measured`; `prism` + `boss` / `tapered` + `boss_tapered`.

**C6. No operation says what became of a face.** `combine`, `pocket`, `bore` return a body or a
face number, no table old -> new. `stepin::traced` guesses it from geometry for colours. Ids,
element editing, lasting colours all wait for this. It is the most important missing thing in the
kernel. research-entity-ids.md says the same. Cost large. Start with `bore` and `pocket`.

### D. Ids: the owner's rules and the code
| Rule (spec-part-elements.md) | Code today |
|---|---|
| a value is tied to an id | rows: index in App, NAME in `combined`, `fixed`, `joined` and in the log (rename rewrites them) |
| a bend has its own parameters | `Ask` in `Step.flanges`, addressed by `side` = number of the sketch line |
| `priority` | built in the source of today; the spec still says NOT built |
| short number + random mark | nothing |
| elements outlive the history | `Doc.steps` holds parameters, but only as construction |

Line numbers in a sketch are stable only because no command deletes ONE line. The day such a
command is written, `sheet.flange sides 3` in an old log means another side. Give sketch lines a
number of their own BEFORE writing "delete line".

### E. Speed (measured small, so ranked low)
- 320 simple commands run in 0.15 s. One undo in that project costs about 35 ms: undo replays
  the whole log. With STEP parts and booleans it grows with the cost of all operations.
  Later remedy: keep a copy of the project every 50 commands. Small.
- `settle` clones every part with its mesh after every command, moved or not. Clone only what changed.
- `App::frame` transforms every triangle on the processor for every picture and sends all of it
  again (view.rs `part`, gpu.rs `draw`). The unfolding part shows the better way: gpu_bones.rs keeps
  the mesh on the card. Do the same for all bodies once large STEP files feel slow. Medium.
- Painter duplication is small: soft.rs (58 lines) and gpu.rs draw one list, `Canvas`. Only
  gpu_bones.rs repeats the shading. Keep it so.

### F. Small things
- trim.rs is 2,317 lines, not wired to the window, with `#![allow(dead_code)]` hiding it. Wire it or
  move it out of the build.
- The version in the window title is typed by hand (main.rs); the log uses `CARGO_PKG_VERSION`.
- `Doc::run("undo")` is unreachable from the program and forgets material and read body. Remove it.
- 13 times `let _ = self.rebuild()`: a failure there leaves the OLD body on the screen.
- Settings: 203 reads by text key, 109 keys. A typing mistake gives 0, silently: add a test.
- Add-ons tested by name instead of the table: `panel_head.rs` (`sheet.flange`, `sheet.box`),
  `doc_regions.rs` and `project.rs` (`sheet.plate`), and B4.

### What is good and should stay a rule
1. The model changes only through text commands. Previews and drags write into it directly, but
   are taken back or end in a command. The leaks are A1 and `detail`, `quality`, `height`, which
   the window sets on the project directly.
2. Values are written into the line before it is logged (`canon`, `window_defaults`). A1 is the exception.
3. The kernel has no dependencies and knows nothing of the app. Refusals are types.
4. Kernel results are checked against an exact volume before they are given out (`bore`, `tray`,
   `combine`). Keep this for every new operation.
5. One drawing list for both painters. One module for paths (places.rs).
6. `--run` without a window. Nearly everything in this review could be tested because of it.
7. A new parts library is data, not Rust (addons/pins).

## 2. The hierarchy of functions
### 2.1 The measurement, and how rough it is

A script removes comments and texts, finds functions, and connects calls by name, module, type
and `use`. Known errors: names like `push`, `get`, `add`, `find`, `n` exist in the standard library
too; I resolve them only when the variable tells the type. 459 method calls stay open for other reasons. Calls through
tables (`Action`, `Addon`) are seen as references at best. So: real caller counts are a little HIGHER than
shown; single numbers may be off by about 10 %; the picture as a whole is reliable.

| | app | kernel | sketch |
|---|---|---|---|
| functions | 1,697 | 776 | 56 |
| calls (pairs of functions) | 4,464 | 1,954 | 67 |
| call no other project function | 515 (30 %) | 256 (33 %) | 29 |
| longest chain of calls | 41 | 17 | 8 |
| groups that call each other in a ring | 12 | 1 | 0 |
| have exactly one caller | 701 (41 %) | 382 (49 %) | 32 |
| have 10 callers or more | 54 | 19 | 0 |

The worst rings:
- **26 functions**: `App::run`, `App::key`, `run_macro`, `Popup` and panel functions
  (app, macros, sheet/panel, boxpanel, table_list, panel_head, app_panels, ribbon). Cause: B3, an
  action is started by pressing its key. This ring makes the depth of 41.
- 5 in look_page.rs; 3 in project.rs (`run`, `apply`, `apply_line`: a line with several rows).
- The rest are parsers (p21.rs, addons/data.rs) and walks through a tree. Those are correct.

Modules are worse than functions: **56 of the 73 app modules are in ONE ring**, with 56
pairs that call each other both ways (doc / doc_regions 15 and 28; app / sheet/panel 8 and 15;
app / dropdown; tables / table_list; settings / addons). In the kernel 19, 6, 5 and 2 of 62.

### 2.2 The most called functions ("an edit here touches N callers")
| N | Function | File | Files that call it | Level it should have |
|---|---|---|---|---|
| 129 | dot3 | kernel/geom.rs | 32 | 0 |
| 97 | sub3 | kernel/geom.rs | 27 | 0 |
| 67 | cross3 | kernel/geom.rs | 30 | 0 |
| 65 | Settings::n | settings.rs | 14 | 1 |
| 59 | Settings::s | settings.rs | 19 | 1 |
| 49 | short | doc.rs | 17 | 1 (it is in the wrong file) |
| 42 | Doc::step | doc.rs | 2 | 2 |
| 41 | App::bar_h | app.rs | 12 | 4 |
| 40 | App::folder | app.rs | 15 | 1 (belongs into places.rs) |
| 36 | App::run | app.rs | 12 | 3 |
| 35 | App::doc | app.rs | 7 | 3 |
| 33 | Body::pos | kernel/model.rs | 16 | 0 |
| 32 | Project::owner | project.rs | 11 | 2 |
| 30 | Out::new | pairs.rs | 4 | 2 |
| 29 | refuse | pairs.rs | 3 | 2 |
| 27 | Canvas::rect | view.rs | 15 | 1 |
| 26 | parse | pairs.rs | 2 | 2 |
| 26 | apply (turn a point) | project.rs | 9 | 1 (wrong file) |
| 24 | Out::put | pairs.rs | 1 | 2 |
| 23 | len3 | kernel/boolean_pool.rs | 7 | 0 (wrong file) |
| 22 | App::part_of | app.rs | 5 | 3 |
| 22 | say | settings_window.rs | 3 | 4 |
| 21 | View::at | view.rs | 6 | 1 |
| 21 | registry | ribbon.rs | 10 | 3 |
| 20 | Body::push_edge | kernel/model.rs | 13 | 0 |
| 20 | Body::push_face | kernel/model.rs | 14 | 0 |
| 19 | Canvas::letters | view.rs | 14 | 1 |
| 19 | App::col | paint.rs | 6 | 4 |
| 19 | Body::edge_ends | kernel/model.rs | 11 | 0 |
| 19 | trace | kernel/refusal.rs | 4 | 0 |

### 2.3 Does the rule fit? Honest answer: not for functions, yes for modules
**At function level: no.**
- "Uses at least two atomic ones": 562 functions call exactly ONE other. They would be illegal,
  and most are useful (`drill` = `bore` with a simple profile).
- A level per function is not a property you choose. It changes by itself when a function deep
  below gets a new helper. One edit would renumber hundreds of functions, up to level 41.
- "Atomic" and "important" are different things. 800 functions call nothing, but 372 of them
  have at most one caller: nobody relies on them. And `App::run` is not atomic, yet it is
  among the most critical. What counts is the number of callers, not the place at the bottom.
- Trees and parsers must call themselves.

**At module level: yes, and it is worth more than cutting the files.** With the five levels of
section 3, only 151 of 1,781 calls between app modules go the wrong way (8 %), in 46 pairs of
modules. In the kernel 50 of 1,109 (5 %). So the order the owner wants is almost there. It is
only not enforced. What has to change is the list in 3.4.

The rule I propose:
1. Every MODULE has a level. It calls only its own level and lower ones.
2. Two modules never call each other both ways.
3. Inside a module everything is free, recursion included.
4. A test enforces 1 and 2.

### 2.4 "Atomic functions may be added, not edited"
The aim is right: a change below must not surprise 129 callers. But "no edits" is the wrong lock.

- The kernel's "public API only grows" is the SAME rule, for about 48 exported names (and their methods) instead of 800. Right
  place: it protects what other crates see.
- It helps where the MEANING is the contract: `dot3`, `Body::pos`, `read` of a file format, and
  above all the COMMAND WORDS. Those live in saved projects; they are the true frozen interface.
- It hurts where the code is wrong. Three cases in this project:
  - `Body::mesh` returns an empty mesh instead of a refusal. Frozen, it keeps doing so, and every
    new caller must know to take `mesh_checked_rel`. The doubles of C5 are what append-only
    leaves behind.
  - `short` rounds to 3 digits. Right for people, wrong if used to write a command.
  - A better algorithm inside `Cdt` must be allowed: same promise, better result.
- So freeze the PROMISE, not the text: name, arguments, meaning, tests. Inside, edits are allowed
  if the tests of the function pass and all callers' tests run. The number of callers decides:

| Callers | Rule |
|---|---|
| 10 or more (73 functions) | needs a test of its own first; an edit is approved by the coordinator; all suites run |
| 2 to 9 | tests of the calling modules run |
| 1 | free |

How a mistake in a frozen function is corrected:
1. Can the promise stay? Then it is a bug: add a test that shows it, repair it in place.
2. Must the promise change? Add the new function. Mark the old one:
   `#[deprecated(note = "use mesh_checked_rel: this one hides a refusal")]`. The compiler then
   lists every caller, for free.
3. Move the callers, one file per worker.
4. No caller left: DELETE the old one. Without step 4 the rule only collects rubbish.
   "The public API only grows" has no step 4 today. Its only user is this app, so nothing forbids it.

## 3. Lists of callers in comments
### 3.1 Written by hand: no
Such a list is true on the day it is written. A worker who adds a call in file X does not open
file Y to write it down, and no tool complains. `dot3` would need 129 entries. After weeks the
list is wrong, and a wrong list is worse than none: it says "safe" where it is not. This project
shows it: spec-part-elements.md says `priority` is not built while the code has it. Two workers
who add a call each would also both edit the same comment, so every merge gets a conflict.

### 3.2 Generated: yes
- `tools/callmap.py` (my scratch scripts are a start: about 350 lines, seconds to run, no cargo).
- It writes `docs/callmap.md`: modules by level, functions by file with number of callers and the
  files they are in, rings, violations. A worker greps it; he does not read it.
- Comment lines ONLY for functions with 10 callers or more (73), as a warning where it matters:
  `// callers: 41 in 12 files [level 4] (generated by tools/callmap.py, do not edit)`
  Numbers, not names: names change daily and would make noise in every merge.
- The coordinator runs it at every merge, never the workers.
- The test, as a script beside the suite (`callmap.py --check`), fails when a module has no
  level, when a NEW violation appears, or when the generated text is old.
- Start with the present violations in a list of exceptions. The list may only get shorter.
- Before trusting it as a judge: use `use` lines and `crate::` paths for the level check. They are exact.
  Name matching is only good for the counts.

### 3.3 The levels
| Level | Name | Modules today |
|---|---|---|
| 0 | geometry | crates kernel and sketch |
| 1 | ground: no model, no window | luaml, places, settings, tint, look, backdrop, dash, view, soft, gpu, gpu_bones, regions, icons_set |
| 2 | model: works without a window | model, stepin, seams, doc, doc_regions, library, pairs, project, stepasm, step_paint, stl; from the add-ons: flange, unfold, trim, trim_check, boxwrap, fasteners/parts, data |
| 3 | program: state, commands, actions | app (struct and `run`), macros, ribbon, ribbon_core, _direct, _direct_tabs, _sets, _builtin, _addons, tables, library_edit, icons, addons (table), library, ops, presets |
| 4 | screen: draws, takes mouse and keys | paint, app_panels, app_regions, app_step, panel_head, table_list, dropdown, ribbon_layout, _strip, _more, settings_window (3), icons_paint, icons_sheet, sheet/panel, boxpanel, unfold_play; NEW: input files cut from app.rs |
| 5 | doors | main, mcp; later the console |

Inside the kernel: numbers (geom, arcs, cdt, triangulate, refusal, p21), body (model, spline, bent,
chart, sphere_torus), questions (measure, mesh, check, locate), makers (prism, bore, tray, folded),
combining (boolean, round), files (step_*).

### 3.4 Present violations (count of calls)
App, level 3 calls level 4: 106. The largest part is `App::key / press / moved / release` in app.rs:
- app -> unfold_play 11, settings_window 11, sheet/panel 8, dropdown 7, app_step 6, app_panels 4,
  panel_head 3, app_regions 3, boxpanel 3, table_list 2, ribbon_more 2, paint 1, ribbon_strip 1, icons_sheet 1.
  **Moving the input functions to level 4 removes most of these at one stroke.**
- icons -> icons_paint 9; ribbon_core -> ribbon_more 7; tables -> table_list 6;
  tables -> settings_window 5; library -> panel_head 3; six pairs with 2.

App, level 2 calls level 3: 29. pairs -> addons 6, library -> addons 4, addons/data -> ribbon 4,
  data -> library_edit 4, data -> ribbon_builtin 3, library -> library_edit 2, project -> addons/library 1.
  Remedy: the core gets the table of add-ons handed in at the start.

App, level 1 calls higher: 14. settings -> addons 5, places -> addons 3, icons_set -> icons_paint 2,
  view -> seams 1, places -> data 1, gpu -> app 1 (a wrong match of my script: ignore), icons_set -> ribbon_builtin 1
  (only the checksum `fnv`: move it to level 1).

Level 2 calls level 4: 2. seams -> ribbon_more (`seams_word` is a command, not model).

Kernel, 20 pairs: step_units -> step_read 7, region -> hole 6, measure -> tray_edge 5,
  outline -> bent 5, region -> clear 4, mesh -> tray_edge 3, sphere_torus -> round_measure 3 and
  measure 3; the rest 1 or 2. Cause: helpers live in the block that needed them first
  (`ellipse_arc_range` in tray_edge.rs, `loop_contains` in hole.rs). Move the helpers down.

## 4. Order of work
Two changes to the plan of the owner: the seven wrong results come first (they are small, and
the functions will move in the cut). And the FONT comes before the scale AND before the languages.

| # | Step | Files to touch | To read | Size |
|---|---|---|---|---|
| 1 | A1: flange values into the log; test: undo of something else keeps the volume | doc.rs `flange_words`, app.rs 745-760, sheet/ops.rs | 300 lines | small |
| 2 | A3, A4, A5: `settle` by dependency, `flat` without `placed`, a refused line changes nothing | project.rs 191-280, 640-720, 910-930, arm `flat` | 400 | small |
| 3 | A2, A6, A7: selection by label, one safe way to open the project, format number, check lines | app.rs 563-720, main.rs end, places.rs | 350 | small |
| 4 | Test for all of 1 to 3 in general: after EVERY command of every example, replay the log and compare volume, place, colour of all rows | new `replay_tests.rs` | 100 | small |
| 5 | callmap with levels and exceptions list | new tools/callmap.py, docs/callmap.md | none | small |
| 6 | Cut the files (table below), one worker per file, behaviour unchanged, `shot` before and after | see below | one file each | medium |
| 7 | Split WORKERS.md by area, after 6 so the paths are right | docs/workers/*.md | WORKERS.md | small |
| 8 | Font: outlines instead of a bitmap; Latin, German, Cyrillic; `text_width(text, size)`; `icons_paint.rs` already fills polygons | view.rs, new font.rs | 300 | medium |
| 9 | `Measures`: one struct per part of the window, all factors 1.0, pixel-identical; replace `262`, `252`, `CHAR_W`, `* 8` | new measures.rs, then ONE file per worker: paint_*, app_panels, table_list, dropdown, settings_window, sheet/panel, library | one file | medium, about 8 small jobs |
| 10 | The scale: settings, wheel, page; layout tests at 0.8, 1, 1.25, 2 | measures.rs, settings.rs, input, look_page.rs | 300 | small |
| 11 | One table of command words (B2); actions as functions, not keys (B3) | macros.rs, app/run.rs, app/script.rs, ribbon.rs, ribbon_core.rs, mcp.rs | 700 | medium |
| 12 | Console window: `Line { who, text, answer, ok }` kept by `run`; MCP is one more sender | new console.rs, main.rs, mcp.rs | 400 | medium |
| 13 | Locale: loader and one file first (ribbon labels), then file by file with `Said` (B6) | new locale.rs, then one file per worker | one file | large in total |
| 14 | Kernel, any time in parallel: C1 old mesher, C4 vectors, C2 guards; then C6 history of faces | kernel only | per block | medium / large |

Step 8 needs a decision of the owner: which free font (licence!), or an own one drawn with strokes.

Step 11 may go before 8. It must not go after 12.

How to cut (step 6). Rust allows `impl App` in many files, so this is moving, not rewriting:

| From | New file | What | Lines about |
|---|---|---|---|
| app.rs | app.rs stays | struct, `new`, small getters | 400 |
| | app/run.rs | `run`, `run_quiet`, `record`, `keep`, `load`, `asked` (563-830) | 270 |
| | app/lists.rs | `popup_row`, `popup_do`, `new_sketch` | 160 |
| | app/pick.rs | snapping and picking (831-1160) | 330 |
| | app/input_mouse.rs | `moved`, `press`, `release`, `double`, `wheel` (level 4) | 700 |
| | app/input_key.rs | `key`, `text`, `enter`; one function per mode (level 4) | 450 |
| | app/tree_ui.rs | rows, menu, rename, scroll | 220 |
| | app/pull_tool.rs | extrude panel logic (1845-2250) | 400 |
| | app/export.rs, app/script.rs | save; the script words | 80, 140 |
| doc.rs | doc_step.rs | `Step` and its drawing words (254-523) | 270 |
| | doc_apply.rs | `apply`: ONE FUNCTION PER WORD, the `match` only calls them | 480 |
| | doc_sheet.rs | flanges, tray, previews of both | 500 |
| | doc_ask.rs | the read-only questions (1042-1340) | 300 |
| project.rs | project_apply.rs | `apply_line`: one function per word | 650 |
| | project_settle.rs | settle, tools, ties, drills | 250 |
| paint.rs | paint_view.rs | `frame`, bodies, threads, planes, sketches | 500 |
| | paint_tree.rs, paint_ribbon.rs | tree and menu; ribbon and tips | 200, 300 |
| sheet/panel.rs | panel.rs, panel_paint.rs, panel_tests.rs | 712 of its 2,087 lines are tests | 700, 250, 700 |

Order inside step 6: app.rs first (all others wait on it), then project.rs, doc.rs, paint.rs,
sheet/panel.rs. Nobody else may work in the app during the cut of app.rs. Do not also regroup the
67 fields in the same step: first move, compare, merge; then the structs of B1, one per worker.

## 5. What a new worker should be told (written down nowhere, or only by accident)
1. A line goes: `App::run` -> add-on switch -> `macros::interface_command` (never logged) -> `run_quiet` (select, detail, defaults) -> `Project::run` (`pairs::normalize`, log) -> `Project::apply_line` -> `Doc::run` -> `Doc::apply`.
2. New interface word: macros.rs. New model word: a `Form` in pairs.rs and one arm. Export, `set`, `shot`: only in `App::script`.
3. Anything read from settings must be written INTO the line before the log. Else undo changes the part (A1).
4. Undo and load replay everything. In `apply_line` never read `placed`, `selection`, settings or files.
5. Return `Err` before the first change. Only `Doc::run` takes changes back; `Project::apply_line` does not.
6. Row indices die with every `delete` and undo. Keep labels.
7. A failure is a `note` that begins with `!`. `App::run` also returns false: use that.
8. Our bodies are meshed by `Body::mesh`, read ones by `mesh_checked_rel`. Never use an empty mesh as an answer.
9. The font is 8 x 16 pixels, ASCII only. Panels: 252 wide, 262 from the right edge.
10. To see a function's callers, grep docs/callmap.md (when step 5 is done). Do not read app.rs.
