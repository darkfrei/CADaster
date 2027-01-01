# Notes for workers on this code base (read before a task; keep it short and true)

Gathered from what earlier workers said had cost them time (2026-12-21).

## Map
- crates/kernel   the geometry kernel: clean room, no dependencies. One block = new files +
                  PASSPORT-*.md + tests/<block>.rs. Specs: docs/spec-kernel-*.md.
  - folded.rs (checked input `Tree`, frames `Geo`), folded_build.rs (the body),
    folded_clear.rs (coarse convex pieces, self-contact), folded_flat.rs (blank),
    folded_clash*.rs (near pairs). Parts are numbered: pieces first, then bends.
- crates/sketch   the 2D solver.
- crates/app/src  the window program:
  - app.rs      input and state (mouse, keys, panels, popups, the script runner at the end)
  - paint.rs    everything that is drawn (ribbon, tree, panels)
  - doc.rs      one part: its sketches and the commands that change it
  - project.rs  the tree of rows, project commands, the log (undo replays it)
  - model.rs    bodies from shapes; library.rs, settings.rs, luaml.rs: the text files
  - mcp.rs      the MCP server (also the text of cad_help); stl.rs, stepasm.rs: export;
                view.rs, gpu.rs, soft.rs, icons.rs: camera, drawing, icons
  - addons/     everything that is not core, one folder per add-on (sheet/ so far)
  - settings_window.rs, library_edit.rs: the settings window and editing library files

## Rules
- The list of text commands is docs/commands.md (version 0.0.35). Names of new standard
  parts carry a number: `Bolt M8x30.1`; use `list` to see the exact names.
- Every change of the model is a TEXT COMMAND through `App::run` (logged; undo replays).
- Previews: `Doc::preview*` + `cancel_preview`; nothing goes to the log before OK.
- A new key or click hook goes at the top of `key()`, `press()`, `moved()`; a modal window
  hooks press, release, moved, wheel, text, key, double and `typing_name()`.
- Panels sit at `size.0 - 262`, `bar_h() + 10`. Buttons without a letter use key chars
  from '\u{e001}' on. ASCII only (the font has no other letters). No panic on any input.
- New code into NEW files where possible; `pub(crate)` on what an add-on needs.

## Building and testing (the machine has 2 cores and is shared: everything is slow)
- A release build takes 1 to 5 minutes: start `cargo build --release` in the background and
  batch your edits. The full kernel suite takes about 8 minutes: run only your own test file
  while iterating.
- Headless: `cadaster --run "cmd; cmd"` (each command prints `cmd -> answer`; `!` starts a refusal). Words besides the model commands: size, move, click,
  rclick, dclick, drag, mdrag, wheel, type, key (enter tab esc back, a character, or
  `key u+e004` for a key by its number), shot f.ppm, stepall file f.step, stl file f, list,
  `log` (every command of the project so far), `set key value`, `files` (use the settings
  and library files beside the binary; without it a run uses built-in texts and writes
  nothing).
- In unit tests: `App::new(Settings::defaults())` + `script("size 1000 700; ...")`;
  `project.recipe().len()` counts the log.
- Judge of a STEP file: `python3 tools/check_step.py f.step | grep -a solids`.
  Distances between pieces: tools/gaps.py (OpenCascade, module OCP).
- Hand numbers in a spec can be wrong: check them against the geometry before building on
  them, and say so in the report.

## Tests: fast and all (0.0.60)
- FAST, while working and at the end of a task (in crates/app): `cargo test --profile work`
  450 tests, 22 s (measured on the busy machine, load 5).
- ALL, what the lead runs before a version: `cargo test --profile work -- --include-ignored`
  460 tests, 404 s on the busy machine (load 6); `sheet::trim case9_random` alone is 390 s of it.
- A test that takes more than about 5 s gets `#[ignore = "slow"]`. It is not off: ALL runs it. Touched
  the sheet add-on, the bearings, regions.rs, the add-on switches or project_held.rs? Run its slow tests
  too: `cargo test --profile work <words of the name> -- --include-ignored`.
- The other two ignored tests write pictures for a person to look at (dropdown.rs, sheet/panel.rs).
- Times of all tests: `RUSTC_BOOTSTRAP=1 target/work/deps/cadaster-<hash> -Z unstable-options --report-time`
  (the name of the binary: last line of `cargo test --profile work --no-run`).

## Nothing the person made is lost (0.0.60)
- Files of the person are written with `crate::keeping::write`, never `std::fs::write` (exports may).
  A file that cannot be read is never written over: `keeping::set_aside` / `copy_aside`; only
  `ErrorKind::NotFound` means "write the built-in one".
- A project takes the place of the open one through `App::open_text`, at a start `App::open_home`.
- A refused line changes nothing: in `Project::apply_line` change the rows after the last thing that can
  fail. safe_tests.rs feeds wrong lines to every example: a new command gets a wrong line there.
- project_held.rs: refused lines of a file stay in the log as `# refused: ...`. A new command that makes
  rows, or takes the active part or the open sketch in a new way, needs its word in `waits` and `lose`
  (a word that is not known there counts as a change of the active part).
- `App::load` is for tests and gives an error at a refused line; the program uses `read_project`.

## Kernel: round faces (block 11) and the two triangulations
- `combine` sends a pair with round faces to round.rs (`needs_round`); flat pairs stay on
  the old code. Old measure and mesh code knows only a few special forms of cylinder faces
  (plain wall, drilled wall, upright cylinder part, mitred part of a tray): a new kind of
  face needs its own arm, the old arms misread it silently.
- triangulate.rs has two entries: `triangulate` (takes points that lie in one line out and
  puts them back: right for FLAT faces) and `triangulate_core` (every point stays a corner:
  needed for the chart of a ROUND face, where points in one line of the chart lie on a
  curve in space). Mixing them up gives a closed mesh with a wrong volume.
- `CADASTER_TRACE=1` prints where a refusal was made.

## Sheet add-on (crates/app/src/addons/sheet)
- flange.rs: wishes per plate side -> pieces for `kernel::folded`, corner cuts with a gap.
  panel.rs: picking a side and the flange panel. trim.rs: cut any two flat pieces so that
  they stand a gap apart (`trim`, `distance`, `Cut`, `Trimmed`); not wired to the window yet.
- The app build is slow (minutes). For pure mathematics build and test in a small scratch
  crate that compiles your one file alone (pattern: the trim worker's trim-checks/dev).
- Bends are never cut: a cut that reaches a bend is refused, and so is a bend that still
  touches after a cut. A piece cut in its middle would need a window (a hole): outlines have
  no holes, so that is refused too; often cutting the OTHER piece works.
- Test geometry: square-ended walls on a rectangular plate collide only when they reach a
  few mm past the plate corner (about 4.5 mm for 90/90 with radius 2); much more and they
  pierce each other (window). A hem piece sits r1 + L + r2 above the plate.
- Independent checks: `kernel::folded_clashes` (the kernel's own list of near pairs) and
  OpenCascade (tools/gaps.py, or one piece alone = plate + its chain, cut by its outline prism).

## Ribbon, folders, macros (0.0.30)
- ribbon.rs: registry of actions (id, label, icon, key char, tip, lit); ribbon_core.rs: the
  core's actions; addons/<name>/ribbon.rs: an add-on's actions and its tab. paint.rs only
  draws the layout. A new button = one action in a registry (and it appears in
  settings/ribbon.lua by itself) or simply a row with `run = "..."` in that file.
- places.rs is the ONE module that builds paths: nothing lies beside the binary.
- macros.rs: `ui <id>` and `macro <name>`; they are interface, never in the project log.
- `copy` needs a row name and does not make the copy active (macros use {selected}, {last}).
- The script word `files` rewrites settings numbers in a normal form (0.40 -> 0.4).
- The real window can be started headless: `timeout 8 xvfb-run -a ./cadaster` in a folder.

## Kernel: tabs beside a bend (block 14)
- A parent piece may have material beyond the line of a side that carries a bend, as long as
  no EDGE of it crosses the strip of the bend (s within [from, to]); slits narrower than 1e-6
  are refused. The rule is in folded_tabs.rs and PASSPORT-folded.md.
- `folded_clashes` gives ONE entry per pair of parts (the nearest place), not one per contact:
  two tabs of one wall near the same bend are one entry.
- The random tests of block 13 use plates with a reflex corner: they catch mistakes at the ends
  of a bend that tidy rectangles never show.

## More that workers said they had missed (2026-12-21, second round)
- The binary is crates/app/target/release/cadaster (each crate has its own target folder).
- `App::run` takes ONE command; `script("a; b")` takes a list.
- The ribbon tests (ribbon/tests.rs) pin the count and the order of the buttons of the Sheet
  tab: a new button means new numbers there. A button missing in ribbon.lua is appended at
  the end of its group.
- Undo replays the log through `apply` without `settle`: `placed` is stale during a replay;
  read the pose from `d.part` and `pose_of`.
- `step file f.step` writes ONE row alone (the one named by `row`, else the selected one; refused when none or several are selected), in the coordinates of its sketch plane;
  `stepall` writes the rows that are shown, without the tools (setting export.tools, 0.0.74).
- Times on this machine when others work too: release build 2-5 min, test build up to 9 min,
  app tests 3-10 min, kernel suite 8-15 min.
- NEVER stop processes by pattern (pkill -f cargo ...): other workers run cargo too. Stop
  only what you started, by its process id.

## Commands as name value pairs (0.0.34)
- pairs.rs reads a command: the first word is the operation, the rest are `name value` / `name=value`, every name optional (defaults), the old bare-number form is refused with its new form. It returns `canon` (what the log keeps, every value written), `pos` (the positional text the arms of doc.rs / project.rs still read) and `defaults`. A new command = one `Form` and one function in pairs.rs, plus its arm.
- A word with a dot goes to the add-on: addons/mod.rs `normalize` -> addons/<name>/ops.rs (sheet.plate, sheet.profile, sheet.tray, sheet.box, sheet.flat, sheet.clashes; `sheet.flange` hands its words unchanged to the `flange` arm: `pos = "flange <words>"`).
- Values only the window knows (sheet table, size of a bolt) are written in by `App::window_defaults` before the command reaches the project.
- Internal callers (bolt bodies, flat blanks) use the same pair text through `Doc::run`.
- Round two (0.0.35): every command is in pair form now. Row commands (`hide`, `rename`, `copy`, `mirror`, `lay`, `cut`, `fix`, `join`, `material`, `color`, `standard`, `threadform`) take `row <name>` (default: the SELECTED rows, see below). In pairs.rs the new words are `FORM_*` + `two()` (table `ROUND_TWO`); `old_hint_two` writes the refusal line and `migrate_run` uses it for old ribbon rows. `material`/`color`/`standard`/`threadform` are applied to the row by project.rs (`without_row` hands the part its own line, so the history of a part never holds a row name). `detail` and `step/stepall/stl/stlall` are script-level words read by `pairs::detail_pairs` / `file_of` in app.rs. The tree command `move row A to B` and the mouse word `move 10 20` are told apart by the two bare numbers.
- Selected vs active (after 0.0.37): `Project.selection` (labels) is set by `App::run_quiet` from `picks` before every command; `pairs::Ctx.selected` carries it; `rows_sel` is the one place that turns `row` or the selection into rows (nothing selected: refused, never the active part; a part's own Doc has `inside`: no rows). Several rows are one canonical line (`hide row "A" "B"`), `Project::apply` runs `pairs::split_rows` and so one undo undoes all; `delete` skips rows that went with an earlier one. `select`/`activate` are words of the program: `select` is read in `run_quiet` (not logged), `activate` replaces `pick` (`pick` is refused with the new line). Builders (sketch words, extrude, make, ...) still use `Ctx.part` = the active part.

## Export writes what is shown (0.0.39)
- `stepall` / `stlall` and the export of an assembly write only rows that are SHOWN: the
  finished thing, not the tools (the owner's rule). `hide row ...` what you do not want in
  the file or in a measurement; a single part named by `step file .. row X` is written even
  when hidden.

## The look: tint, accent, background (tint.rs, backdrop.rs, look.rs, settings_window/look_page.rs)
- `Settings::color` derives the colors of tint.rs (hue, strength, accent, view.lines) from the theme table; the
  starting tint returns the table untouched (pixel-identical: compare `shot` before and after). Hand-set colors win.
  The derived set is cached in `Settings.derived` and cleared in `forget()`: a new place that writes `values` must call it.
- The background is `Backdrop` (backdrop.rs): `fill` makes the dithered picture for soft.rs AND for gpu.rs (texture), so both agree.
  There is no video card in the cloud: gpu.rs is only compile- and naga-checked (`the_shaders_are_valid_wgsl`), never run here.
- The keys of the look are checked in ONE place, `look::check` (used by `set` and the settings window). A new key of the
  look = a row in DEFAULTS, an arm there, and (if a preset should set it) a column in `look::KEYS`.
- Lists opened from the settings window (popups) are drawn after it and get mouse and keys first (app.rs hooks).

## Ribbon sets (0.0.43)
- The ribbon is a SET: settings/ribbons/<name>.lua (places::ribbon_set_file). ribbon_sets.rs lists
  (built-ins + every *.lua), switches (`ribbon`, `ribbon set <name>`, `ribbon next`: interface words in
  macros::interface_command, never logged) and writes missing built-in files. The setting view.ribbon
  keeps the name. settings/ribbon.lua (and the older ribbon.lua beside the program) move to
  ribbons/default.lua once (places::moves).
- Built-in sets: `default` = Registry::default_entries (ribbon_core.rs + add-ons), `direct` =
  ribbon_direct.rs (an add-on adds its rows there itself: addons/sheet/ribbon.rs `direct`).
  A new built-in set = an arm in ribbon_sets::builtin and a name in BUILT_IN.
- Only the set default gets "a ui action no row calls is appended" (read_with(.., append)).
- Entry has `size` (Large = the buttons of before, Row, Icon) and `soon` (dimmed, private key, a
  click writes "<label>: not built yet"). A set may carry `captions` (plain/strip/none) and `height`
  (State.look). App::bar_h() follows the set: never read layout.ribbon_height directly.
- Places of buttons: ribbon_layout.rs (pure; `place`, `hit`). paint.rs `ribbon_now`, `button_at`,
  `tab_spans` (a long tab name widens its tab), `set_box` (the list of sets at the right of the tabs;
  the version text is dropped when there is no room).
- Pixel check of the default set: shots of 0.0.42 and 0.0.43 differ only in the tab strip (the set
  list and the version number); compare with a copy of the old binary.
- Examples loop (every examples/*.cdf must run without a refusal):
  `for f in examples/*.cdf; do cmds=$(grep -v '^\s*#' "$f" | grep -v '^\s*$' | paste -sd';'); \
   crates/app/target/release/cadaster --run "$cmds" | grep -c -- "-> !"; done` (all 0).

## Coloured icons, button parameters, corner menus, add-ons on/off (0.0.44)
- Icons: icons_paint.rs (roles, palette, hull/ear-clipping fills, line width by size) draws;
  icons.rs `picture_of` / `draw_in(c, name, x, y, size, &Palette)` is the entry. The roles of the
  built-in things are icons_roles.txt (one line per thing: tokens per stroke, the last token
  repeats; variants take the token of an IDENTICAL stroke of their thing, else the first role
  without fill). tools/icons/gen.py does not know roles: a regenerated icons_set.txt keeps
  working, but check the stroke counts against icons_roles.txt (test
  every_built_in_thing_has_roles...). To see the stroke numbers of a thing: dump with
  `icons dump f.lua` and draw each stroke in its own colour with a few lines of Python (PIL).
- The software painter (soft.rs) has no antialiasing and no alpha: icons look jaggier in
  headless shots than in the window (wgpu, 4 samples). Points are snapped to whole pixels from
  20 px up, so level lines are crisp.
- Button size = two parameters: `Size::{Large, Tall, Row, Icon}` with `full()` and `label()`.
  Set files write `height = "third"` / `show_label = false` (`label` is the TEXT of the button,
  so the switch could not be called label); `size = ...` of 0.0.43 is only read.
- Layout (ribbon_layout.rs): `big_icon`, `small_icon`, `icon_box`, `arrow_box`, `arrow_hit`;
  LETTER_H 14 (the glyphs have ink in rows 1..13 only), CAPTION_H 15.
- Corner menus: `Entry.menu` (rows without tab/group of their own); paint.rs `Button.menu`,
  `App::on_arrow`; dropdown.rs `open_ribbon_menu` (Popup.icons; kind "ribbon_menu", no grips);
  `App::ribbon_menu` holds the open lines, `popup_do("ribbon_menu", item)` runs one through
  `ribbon::run_line`. Builders for built-in sets: ribbon_direct.rs `line`, `ui_line`,
  `soon_line`, `with_menu`; default set menus: ribbon_core.rs `default_menu`.
- ADD-ONS (rule for the next one): register the name in addons/mod.rs `ADDONS` and give it an
  arm in `owns_word`, `title`, `register`, `ribbon_place`, `ribbon_rows`, `sample`,
  `close_panels`, plus a row `addons.<name>` in settings.rs DEFAULTS. NEVER test for an add-on
  by its name anywhere else: ask `addons::is_on(app, name)` (or `on_in(&settings, name)`).
  The test addons/tests.rs loops over every on/off combination of ADDONS in every built-in
  set, so a new add-on is covered without a new test.
- What asks is_on: the ribbon (ribbon_addons.rs `merge`: tab, rows, menu lines), App::run
  (typed / clicked commands, `ui <id>` of its actions), App::key (keys of its actions),
  switching closes its panels. NOT gated yet: places::start still writes addons\sheet\ files
  at every start (it runs before the settings are read), and the Sheet panels of the settings
  window (library pages) are still shown.
- Replay is never refused: App::load and the undo use run_quiet / the log; only App::run
  refuses. A `--run` script goes through App::run, so with the add-on off the sheet examples
  refuse their sheet.* lines (that is by design: typing).
- The rows of an add-on live in addons\<name>\ribbon-<set>.lua; set files hold core rows only.
  `ribbon_addons::split` decides by the add-on's tab of that set or by its command line;
  `ribbon::change` writes both files (`ribbon_addons::write`). A 0.0.43 set file with the Sheet
  tab gives those rows to the add-on file once (`migrate`).
- CHANGELOG.md and CHANGELOG.ru.md (repository root): every new version gets a section at the top of BOTH files (same bullets; groups Added / Changed / Fixed / Removed / Docs; a change that breaks old commands, macros or projects is marked **BREAKING:**). Write what the user gets, with the exact command or setting name.
- The manual is GUIDE.txt (it was named READ-ME up to 0.0.43); GUIDE.ru.txt is its Russian copy (stale).

## Ribbon of 0.0.45 (group corners, More, usable, tab scroll, Less, fold, built-in updates)
- The set direct: ribbon_direct.rs (builders, look(), Utilities, the guessed tabs) and
  ribbon_direct_tabs.rs (Modeling, Structure, View). Builders: `ui`, `ui_as`, `ui_icon`, `run`,
  `soon`, `list_row` (a button that only opens its list), `more` (row "... More"), `main`
  (level = "main"), `with_menu`; icons through `ic(want, fallback)` = ribbon_more::icon_or,
  resolved when the rows are built: a new picture appears after a merge without a change here.
- SetLook is no longer Copy (it holds `groups`); `text_with(rows, &look)`. Look words:
  `group_corners`, `groups`. Layout: Item.corner, Span.corner, ribbon_layout::corner_box /
  corner_hit, Geo.compact (captions = strip: gap 6, arrow 7, tab width from the text, two-line
  labels of wide full buttons with a space). The set default is not compact: its pinned
  numbers (gap 14, tab width 96) stay.
- Ribbon clicks go through App::ribbon_press (ribbon_more.rs); the tab strip (tabs, scroll
  arrows, set list, version, fold button) is ribbon_strip.rs: tab_spans/set_box live there now.
- Heights: bar_h() = room the ribbon takes (only the tabs when folded) - use it for the view,
  tree and panels; full_bar_h() = the set's height (layout); ribbon_drawn_h() = what is drawn
  now (full while a folded tab is shown over the view) - use it for ribbon hit tests and tips.
- Action::usable(fn(&App) -> Result<(), &str>): dimmed + a click writes the reason; only where
  the answer is cheap and certain (ribbon_more.rs has the functions). Actions placed only by
  other sets than default (edit.delete, rows.*, ribbon.less, ribbon.fold, view.full,
  view.enhanced) have no Place: the set default does not get them appended.
- Built-in set files (not default) carry a mark line `-- built-in layout, untouched: <fnv>`;
  ribbon_builtin.rs replaces untouched old files and keeps changed ones (note + `ribbon reset`).
  The old direct.lua files of 0.0.43/0.0.44 (no mark yet) are in src/ribbon/old, their
  checksums in OLD_DIRECT. The mark is the checksum of the file's own text after the comment,
  so a later change of the writer does not spoil it.
- Tests: src/ribbon/direct_tests.rs (corners, More, usable, 16 tabs, Less, fold, view
  commands, icon fallback, every tab of both sets at 1600 and 1000 with the add-on on and off).
- REFERENCES ARE NEVER PUBLISHED (owner's rule, 2026-12-21): screenshots, manuals or files of other programs that the owner gives as a model stay in /home/claude/work/refs/ and never enter the repository, the delivery folder or any document: not as files, not embedded, not linked. A document may describe what a reference shows in our own words.

## Tool panels and table lists (after 0.0.44)
- A new tool panel: docs/MAP-panels.md (one file, one line in `PANELS`, nothing in `App::key`).
- The help box has no text of its own: lines of mcp.rs HELP and of `addons::help`, plus the refusal text of
  pairs.rs (it runs the command's parser with a word that does not exist).
- A new table = one `impl TableImpl` (tables.rs) in CORE or in the add-on's TABLES (addons::tables). The columns
  preferred and used, the filter, the editor, Delete, the pin and the command `table` come with it.
- `uses(doc)` reads a part as it is NOW, not the log: a deleted part or a changed thickness must not count. The
  history of a standard part is NOT its `bolt ...` line (it holds the sketch commands inside); read
  `Doc::standard`. While a panel previews, read `Doc::sheet_kept` / `flanges_kept`.
- dropdown.rs asks table_list.rs for the height of the two bars (`list_extra`); a test that clicks a row must add it.
- The panels of extrude, sheet and standard parts are drawn in app_panels.rs (a child module of app.rs).
- The app is built with the feature `cones` by default: Extrude has an Angle row.
- Keys order in `App::key`: settings window, overlays (row editor, delete question, help), ribbon keys, list, panels.

## Opening STEP files (0.0.47)
- stepin.rs: `Store` (the copies in imports\, checksum = FNV-1a 64), `Import` (one file: parts and
  rows), `ReadPart` (one solid = the BASE of a part), `Read` (hangs on `model::Part.read`: file
  numbers of faces and edges, colours, measures, uncertainty, `boxed`), `build` (base + sketches
  + mirror + tools + holes), the refusal table `plain_kind`. app_step.rs: list, drop, question.
  Project: `open_line` writes the log line, `open_step` makes the rows.
- `Doc.read` is the base; `steps[0]` of such a part is EMPTY and only holds the plane it stands on.
  Ask `Doc::on_file()` before touching the first sketch. Sketch numbers start at 2 there.
- `Part.read` is also set on a part of ours that was cut by a read one: then only `mesh_checked_rel`
  and `volume_measured` may be used. `Part.volume` can be NaN: use `Part::about()` for texts.
  `Part::step_text(name)` replaces `step()`; a read body is written with the uncertainty of its
  file (1e-7 would make our own reader refuse it).
- `Project.replaying` is on while a file is read or undo runs: only then does a missing copy leave
  a row without a body and let later lines wait (`again`). A typed command always fails plainly.
- Names from files go through `stepin::ascii`: the tree cuts texts by bytes and would panic.
- Changes of read bodies are checked by us (`changed`, `sound`, `combined_well`, `hole_is_clear`),
  because kernel::feature takes spline edges for straight lines, and drill, bore and round.rs look
  for free room with the OLD mesher. The volume alone proves nothing: a pocket that comes out of a
  sloped wall still removes exactly area x depth. When the kernel fixes this, the guards can go.
- The kernel refuses EVERY pocket in a body that has a part of a cylinder lying across it
  (`drill_walls_in_box`): 226 of 349 small cuts of the corpus test.
- Corpus test: `CADASTER_STEP_CORPUS=<folder> cargo test --release the_corpus_opens -- --nocapture`.
  Which files must open is read from the entity names in the text: when the kernel learns sphere
  and torus, raise the class limit there (`class <= 4`).
- After copying a worker's kernel folder into the main tree with tar, TOUCH the kernel sources (`find crates/kernel -name "*.rs" -exec touch {} +`): tar keeps the old file times, and cargo then keeps a stale kernel for the test profile (seen 2026-12-22: the app tests ran against the kernel of one stage before).
- BUILDS (owner's rule, 2026-12-22: one build instead of many). While working use `cargo check` to see whether the code compiles, and `cargo build --profile work` / `cargo test --profile work` when something must run (binary in target/work/). NEVER `--release` in a worker's copy: the release profile (lto, one code unit) is slow on purpose and is built once, by the coordinator, in the main tree, for delivery. Run only the tests of what you changed while working and the whole suite once at the end.
- What needs no build at all must not be in Rust: ribbon layouts, icons, tables, settings, help and (soon) locale texts, panel layouts and library add-ons are data files read at the start. Before adding a constant or a text to Rust code, ask whether it belongs in such a file.

## Seam edges, STEP colours, bold letters (for 0.0.48)
- seams.rs `seam_edges(&Body)` is the ONE place that says what a seam is (one face uses an edge
  twice); `Part::seams()` keeps it per line of `Part.edges`, `edge_left_out(e, shown)` is what
  drawing, picking and snapping ask. Code that makes new lines (cut_by) must hand the marks on.
- The kernel's reader joins the seams of whole-turn walls away: on 2026-12-22 none of the owner's
  files that open had one seam edge. A whole ball or ring keeps them (seams/tests.rs makes both
  from a hand-written text).
- STEP export: take `step_paint::step_text(doc, lib, name)`, not `Part::step_text`, or the colours
  are lost. It relies on one ADVANCED_FACE per face of the body, in the order of the faces.
- Bold is `Canvas::letters_bold`; never write a text twice 1 px apart (it fills the gaps of an m).
- `CADASTER_STEP_COLOURS=<folder> cargo test --release every_colour -- --nocapture` writes every
  coloured part of a folder again and compares the colours.
- Colours never go by the place in a list: a part's palette colour is `Doc::tint`, given when the
  part is made (Project::number_parts; a copy gets `None` and so a new one). Face colours of a
  changed part from a file: stepin::traced (same surface AND the new face lies on the old one's
  triangles). A face map of the kernel would take its place. colour_tests.rs pins both.
- A script resets `project.imports.dir` at every command: to open a logged project again in a
  test, hand the store over (`again.project.imports = a.project.imports.clone()`).

## Add-ons as one description, libraries of standard parts (after 0.0.47)
(replaces the list "ADD-ONS (rule for the next one)" and "NOT gated yet" under 0.0.44 above)
- An add-on is ONE `static ADDON: Addon = Addon { name: .., ..Addon::NONE }` in
  addons/<name>/mod.rs and one entry in `addons::ADDONS` (a library of parts: only data, see
  below). The struct holds everything: switch,
  settings, settings page, files of rows, old files / settings / words / `ui` ids, tables, help,
  menu lines, ribbon place and rows, close, sample, locale. NEVER test for an add-on by its
  name elsewhere: walk ADDONS and ask `is_on`.
- Off means: no file written or moved (places::start asks `on_disk`, Settings::load
  `may_write`, Library::load its `write`), no settings page, table, panel, ribbon row, menu
  line; typed lines, keys, `table <its table>`, `set <name>.<key>` get `off_line`. Its files
  are still READ, and reading a project (App::load, undo, File > Insert) never refuses.
- Settings of an add-on are named <name>.<key> and lie in addons\<name>\settings-<name>.lua by
  that name alone (settings.rs `files()`, `table()`); `windows.<list>` keys of its lists go into
  its `settings` too.
- library_edit.rs `Kind` is a pointer to a `FileTable` (label, fields, line of the settings
  window, reader), no enum any more. `Library.sizes(kind)` / `sizes_on(kind)` give the rows of
  a size table; `kind.place(&set)` is the path for messages.
- Ribbon: `Addon.place` with an empty `after` = the rows stand in tabs of the CORE, each at the
  end of its group (a new group goes before Utilities). The place INSIDE a group is not kept.
- `crate::pairs` knows no fastener word. Commands of an add-on that act on rows give their form
  in `Addon.row_form`; then `row "A" "B"`, the selection and undo work as for `hide`.
- An old word of the core that moves into an add-on goes into `old_words` + `old_line`: typed or
  in a project it is refused with the new form (the rule of 0.0.35), in ribbon rows it is
  rewritten (`migrate_run`).

### The next library add-on (bearings, steel sections, cylinders ...): DATA, not Rust
THE SAMPLE is crates/app/src/addons/pins/: two files, no Rust: `library.lua` (names, texts,
panel, parts as command lines with {formulas}, checks, ribbon rows; its header explains every
word) and the table of sizes. addons/data.rs reads them at the start and makes the same `Addon`
a Rust add-on writes by hand, so everything above (switch, pages, tables, tests) holds for it.
1. A library of the program: copy the folder, change both files, add one line to `BUILT_IN` in
   data.rs (include_str!). A person's own library: the same two files in a new folder
   addons\<name>\ beside the program, start again; no build at all.
2. Every number of a part is a field of the table row with the same name, except `length`
   (from the command). Formulas: + - * / ( ), sqrt, sin, cos, tan (degrees), min, max.
3. Impossible numbers are refused by `checks` (a formula that must be above 0, and the text).
4. A part that cuts its hole into others ends its lines with `hole diameter .. from .. to ..`.
5. Say in the header of the table where the numbers come from and whether they were checked.
The program line keeps every number plus `from <key>`: a project never needs the table.
Rust (as fasteners/) only for what data cannot say: a number from a second table (thread pitch),
flag words (thick, pt), the real thread for STL, old words of the core.
Traps: `ADDONS` is made once at its first use; `data::read_from` must run before (main.rs). A
script reads the folder only when it contains the word `files`; tests see the built-in ones only.
The loop in addons/tests.rs covers a new built-in library in every combination without a new
line; only the pinned button lists in ribbon/sets_tests.rs want its button.

The bearings (addons/bearings/, 0.0.57) are in Rust: a part of several bodies (`Item::bodies`, `Doc::set_pieces`,
`model::build_with`: one mesh, one volume, one STEP text with a solid per body; `Part.solid` holds all shells, only to
look faces and edges up), several size tables (`PartLibrary::series`), numbers written as words (`PartLibrary::choices`),
a second form of the command (`second`) and OK that makes the part (`ok`). Every library in Rust can use these.

## Unfolding animation, Unfold view, priority of bends (after 0.0.47)
- addons/sheet/unfold.rs is pure geometry: the triangles of the REAL folded body are written down once as places in
  the sheet (zone, along, across, height); `pose` puts them back with the bends opened. x = 0 is the body, x = 1 the
  part of `sheet.flat`; unfold_tests.rs checks both ends to 1e-6 mm and the volume at x = 1. The record comes from
  `Doc::bent_sheet`. A new kind of sheet part = an arm there and in `Unfolder::new`.
- unfold_play.rs: state `App.unfold`. `picture(app, row)` is asked by App::frame, `picked` by the two pick functions.
  `before` / `after` stand around every command in App::run. Rows shown flat are labels, saved as note lines
  `# view unfolded "..."` by `App::project_text` (the one place that makes the text of a project file).
- The only timer of the program: `Win::about_to_wait` in main.rs (`wake`); without an animation the loop waits.
  `App.unfold.live` is true only with a window; scripts use `anim window on`, `anim at 0.5`, `anim bench 60`.
- `Project::find` takes a name WITHOUT quotes, `pairs::tokens` keeps them.
- Face meshes are coarse: the middle of a chord of a bend can lie more than a gap (0.2 mm) inside of the true face.
  Never decide by the middle of a triangle which piece it belongs to when its corners can tell.
- `Ask.priority` (flange.rs) = order of bending; `next_priority`, `order_words`. The flange panel has ten rows now;
  the lists of values (LISTS, NAMES, BOFTEN, presets) still have nine: the row 9 (ORDER) has none.
- `Step::plate_base` (doc.rs) is the ONE outline to plan flanges on: a plate with `flip` is built on the mirrored
  outline, and left / right (ends, inset, slit) change sides with it. Planning on `outlines()` directly gave blanks
  that were wrong by up to the difference of the two numbers.
- gpu.rs CAN run in the cloud: `VK_ICD_FILENAMES=/opt/lavapipe/lvp_icd.json xvfb-run -a -s "-screen 0 1200x800x24" ...`
  (software Vulkan); `import -window root f.png` inside takes the picture. gpu_bones.rs draws the unfolding part.

## Lessons from the speed review (2026-12-22)

- A brief for a measuring task names the LAST run and says how its numbers were taken
  (wall or processor time, loaded machine or quiet). Numbers from an older run cost a re-run.
- Give a script that shows the slow case, not a guess where the slowness is. No example
  cuts a read part or cuts many pins; such scripts belong into `examples/`.
- Say which binaries exist. The work binary (`crates/app/target/work/cadaster`) is only
  there after a work build; a scratch copy of the tree needs `art/` beside `crates/`.
- Every test run of a worker gets a time limit from the start (`timeout 600 ...`), so
  nothing has to be found and stopped afterwards.
- Prototypes are collected and built in one rebuild, not one rebuild each.
- A research brief lists the notes we already have on the topic (`docs/research-*.md`), the
  sites known to be unreadable from here (SolidWorks help), and the 5 to 10 kernel functions
  to start from. An example in the brief is checked for making sense first (a 6 mm hole
  does not fit in a 4.4 mm bend zone).
- Sketches have no arc entity: only whole circles, lines (two point numbers) and `regions`;
  since 0.0.50 a side of `poly` may be an arc (`Step` in doc.rs, `arrange` in regions.rs).
- A target for a comparison with an owner's file is "1e-9, or the file's own gap": some
  files have slits of their own (cover-ikea: 1.3e-6 mm).
- A change of a DEFAULT needs the whole suite twice: once to find what breaks, once at the
  end. A brief for it lists the callers of the functions to change and says what happens
  to names that come from copies and from imported files.
- A brief that says "keep today's rule" names the rule in full, with what is ACTIVE and
  OPEN afterwards. "Nothing is hidden" must say whether it covers the other part of a
  cut or fuse. Say which ribbon tab has no spare width before asking for new buttons.
- Buttons differ per ribbon set (Copy exists only in `direct`): a brief names the set.
  Rows are also referred to by `{last}` in macros and by name in fix/join/cut: a brief
  that adds rows says so. Give stored reference volumes for the examples
  (/tmp or tools/) instead of having every worker rerun the old binary.
- Source sites cannot be read directly from the sandbox, only through a reader that
  paraphrases: tables then have to be retyped. For table work ask the owner for the
  catalogue files first. Do not change a design while a worker types data: a message
  cancels its calls in flight; collect the changes and send them once.
- A brief for work on the picture starts with a 10-line map: the painter's lists (faces
  write depth; `Canvas.lines` is tested against them; `over` stays on top), where a
  command enters, where a setting is checked, how a flag gets into the log line.
- Settings files and ribbon files store every default: a changed default or tip never
  reaches an existing user unless the key is renamed or the old value is replaced on
  reading. Say this in any brief that changes a default.
- Old projects replay their commands: a new refusal or a changed meaning of a command
  needs a flag word on new log lines so that old files still open.
- Facts for pictures: `view fit` fits only the active part; sketch mode darkens bodies;
  the tree icons `tree.part_standard`, `tree.part_sheet`, `tree.part_stock` exist.
- Before a brief: run the whole suite on the tree the worker gets and say the count;
  a tree that is not green costs the worker two full runs.
- A click in the window and an MCP call both arrive as the same `ui` command: what must
  happen only for a person at the window needs its own flag (0.0.55 has one for dialogs).

## After 0.0.56 (move tool, mouse, tree border)
- Points that touch the same code (mouse press and release) belong in the brief from the start; added later they make the worker re-open the same functions.
- Give the exact log form of the commands the tests will read (`turn row "Part.1" axis x angle 45`), not only their names.
- Say that the whole suite outlasts the default 120 s limit of the shell tool, and that the script word `drag` presses and releases in one go (a picture in the middle of a drag needs a test; `press`/`release` script words are missing).
- Do not state a cause as a fact when it is the owner's guess ("the panel did not open", "the step depends on the zoom at tool start"): say "find out whether".
- A number in the brief must be checked against the owner's wish first (6 to 8 pixels contradicted "half a degree" in his window).
- Decide the behaviour questions in the brief (a second typed number: total or one more step; does Cancel keep commands given in between).

## After 0.0.57 to 0.0.61 (bearings, fillets, profiles, safety, panel slot)
- A worker can be stopped from outside without a report. Its progress.txt and the diff against the base snapshot are then the only hand-over: keep both for every worker, and write the brief of the successor as "take over: read the diff and progress.txt".
- When two workers add buttons or add-ons at once, the merge conflicts are in typed lists (changelogs, GUIDE "New in", MCP topic lists, the add-on array, pinned counts in ribbon tests), not in app.rs. Expect them; resolve "both".
- A base snapshot must be made at the same moment as the working copy. A base that is newer than the copy makes the merge take the copy's older docs.
- A worker that builds a new shared mechanism (the panel slot) must be asked afterwards to merge what arrived meanwhile (the seventh panel): it does in 20 minutes what a cold worker needs an hour for.
- Tell a worker which fields and functions the OTHER running workers touch; "merges clean but does not compile" is the costly case.
- Say that automatic names (`Part.3`) are not in the log; say that `App::load` is used by many tests as a strict check.
- The fast tier (`cargo test --profile work`, about 20 s) is for workers; the lead runs `-- --include-ignored` before a version.
- Stale facts in briefs cost time again: "a built binary is there" was not true for a fresh copy.

## The owner's rule for files (2026-12-23): goes into every brief
- Group functions by meaning into one file. Add a new atomic function to the file where its meaning lives; do not open a new file for every task.
- Do not edit an atomic function that is in use: add a new one beside it (the kernel's append-only rule, for the whole program).
- Aim at files of 1000 to 2000 lines: say in the report which files you touched are outside that and how they should be split or joined by meaning.

## Research workers: what the experiment of 2026-12-23 showed (8 runs, one per cell: an observation, not statistics)
- Overview checked by program runs: ONE Sonnet at effort xhigh (about a quarter of the cost of Opus high, same finds as the others).
- Finding wrong results: ONE Opus at effort high with the task "build a real model to the end".
- Sonnet at max: cost like Opus high, twice the time, less new. Low effort (either model): an overview without checks.
- The brief gives: a FROZEN binary with its version (/home/claude/work/frozen/<version>/cadaster; never the one in target/, it
  is rebuilt during work), what the binary can NOT do yet although the sources can, the owner's printer / motor / wanted
  numbers when the task needs them. A wrong statement in the brief cost every one of the 8 workers time.

## Combining bodies in the program (0.0.71)
- crates/app/src/combining.rs says in which order the ways of the kernel are tried (`combined` for bodies, `drilled_any` for the holes
  of fasteners) and what a result must pass. `model::cut_by_others` is the only caller. Where a tool comes near a free-form wall: the general way FIRST, because the
  older one (`round::combine_round` -> `local::change`) needs half a minute on a ribbed vase to refuse.
- `Part.undrilled` is the body before the holes of fasteners: `hand_tools` hands THAT to another part as its tool (of fuse and common; the tool of a cut is never drilled, `Project::cutters`), when that part is drilled
  itself (P - (T - D) - D = P - T - D, without faces that lie on each other). `Part.tools_failed`: a cut by a body failed.
- A problem of a part lives in `Doc::drill_problem` (several are joined by " | "); `combining::new_problems` tells which a line brought.
  What cannot even be handed over (`Doc::tools_lost`) is part of it: `list` says NOT cut and `App::export_gate` warns or refuses (export.failed_cut).
- `Project::carry` (repeats.rs) moves negative bodies after their part; it compares places with `stood` (written by `settle`). Whoever puts
  ALL rows back at once must call `note_stood` before `settle` (`set_poses`, `put_back` do).
- `Project.ways`: a tool whose place in the part changed by less than 1e-10 keeps its old place, so the part is not cut again.

## A step that does nothing (0.0.74)
- `Part.notes` (combining.rs `Notes`): `idle` = steps whose outline changed nothing, `over` = steps whose outline touches or crosses the edge of
  its face. Written by the ways that pull on a face (model.rs `next_body`, `over_edge`; stepin.rs `raw_plain`; gears/body.rs `lay`). Building never
  refuses for them, so old files open; `Project::did_it` compares before and after a NEW line and refuses. A new way to pull must call `Notes::look`.
- `Project::tool_rows` says which rows only take material away; `App::left_out` gives the words. An export of several rows must use both.
- A plane from numbers goes through `model::square_axes` (the one rule for axes left out).
- The view of a project follows `Project.up`: `App::corner_follows` after every place that changes it. Tests that click at places of the screen in
  a project with Z up (the default of tests) call `corner_y`, or say `up axis y`.
- `cadaster --version` is no option: any start without `--run` makes the folders of the program beside it. Probe with `--run list`.
- Bodies that touch (0.0.76): the way 5, `touching` in combining.rs, asked by `in_general` and by `model::pull_piece` after the general way refused with
  Touching or Unsupported. Its own refusals `LineContact` and `NearlySame` are whole sentences: hand them on as they are. A new Refusal kind needs an arm in the two
  lists of crates/app/src/fillet.rs (the compiler asks).
- Test points in kernels that handle contact: a ray straight up or along a side goes through corners all the time once bodies are flush. `Skin::locate`
  and `together` have that weakness (harmless in the general boolean, which refuses contact); `within` and `bundled` (boolean_touch.rs) use slanted rays and votes.
- A minimum of |d(t)| finds a tangent place only to 1e-8 of the length; look for the place where the directions are parallel instead.
- The random test of tests/touch.rs is the quickest finder: 300 pairs on a coarse grid in 10 s; 1000 new seeds showed every fault that hand cases missed.

## Project files .cdf and .cdg (0.0.72)
- docs/spec-file-formats.md. fullfile.rs: container, saving, opening, picture; inner.rs: memory as bytes; associate.rs: the registry.
- A new field of the model: see "A new field of Doc, Step, Part, Node, Project" (0.0.87) at the end of this file.
- Between two builds with the same version number a .cdg made by the older kernel still opens with its old bodies: raise the version.
- Examples are read in two ways: typed (`--run`, `--open`) and as a project. A line must mean the same in both: write the form of the log.

## Merging several workers at once (2026-12-23, four merges in one evening)
- The base snapshot must be the tree the worker's copy was MADE FROM. A newer snapshot as base turns his untouched files
  into "changes back to the old state". Before merge3: `diff -rq <base>/crates/app/src <copy>/crates/app/src | wc -l` over
  the candidates; the right base differs only where the worker worked.
- merge3 never deletes: a file the worker removed or renamed stays. List them (in base, not in the copy) and remove them by
  hand; carry over what main changed in them since.
- pub(crate) functions are not protected by "API append-only": two workers gave one name to two functions
  (`face_flux_from`), another changed the arguments of `mesh_face_*` and `cut_by_others`. The compiler finds it; expect it.
- A new field of Doc, Step, Part, ReadPart, Project: the section of 0.0.87 at the end of this file. What a full file (.cdg)
  cannot hold must make `Doc::sound` false, so the file is built from its formula instead of opening half.
- Versions: a worker writes "## 0.0.N" for the number he was given; the number is fixed at the merge, in the order of
  arrival. Rename his headings then.

## Triangles for STL (0.0.77)
- kernel vase_mesh.rs: the net of a vase from its laws (`vase_mesh`), and the same opened round later cuts (`vase_mesh_cut`: it knows the
  faces of the vase by their surfaces, which a cut leaves as they are). even_fill.rs: `fill` (a flat region with even triangles, the border kept),
  `even_flats` (the flat faces of any mesh), `shape_of` (aspect, closed, volume). App: stl.rs `soup_even`, addons/vase `net`.
- Since 0.0.82 every body goes through stl.rs `soup_regular` -> kernel regular_mesh.rs (PASSPORT there); mesh_lines.rs draws the net. Vases as here.
- STL goes this way; the screen has its own net (0.0.81, below). Measure a file: `python3 tools/stl_shape.py a.stl`.

## Body, part, instance (0.0.75)
- parts.rs holds the three levels, tree_view.rs what the tree shows; docs/MAP-tree-rows.md says how to read a row (`owner`, `leader`,
  `doc_at`, `words_of`) and where the next steps attach.
- Material and colour are no fields of the Doc any more: `project.words_of(row)`. A new word of a part = a field of `Words`, its line in
  `Words::put`, `lines`, `item_words`, the list `WORDS`, `FORM_SET`, and the `inner_fields!` line.
- `App::rows` gives `tree_view::Line`, not tuples; a click test counts folder and body lines (`App::line_of(row)`).
- A file of executions = one `FileTable` with `..library::OFFER_FILE`, named in the item's `norms` and in the add-on's `files`.

## Sides that lean by themselves (0.0.78)
- Kernel: lean.rs (`leaning`) works level by level: `Stage` = the sides that are left and the corners between them, an event = sides
  whose length is used up. Every result is proved: `check`, and the volume against the summed sections. Sides are numbered as in the
  outline that came in. Not built: a stage that falls into two outlines (`LeanFault::Meet`, `Folds`), an arc past its tip (`Tip`).
- App: doc_lean.rs. `Shape.leans` holds EVERY line and circle of the sketch when one of them leans by itself; a side of an outline finds
  its line by lying on it (`under`), so outlines, runs, cells and holes need no numbers of their own. A pull on a face always goes as
  pieces then (`lean_pieces`), one way for bodies of ours and of files (`model::piece_noted`).
- Walls of arcs meet in conics: `doc::curved` sends such a part through `stepin::foreign` (the newer measure and mesh).
- `Notes.closed`: pulls that end in a ridge; `Doc::face(k, End)` is None for them.

## The screen, added files, one window (0.0.81)
- `Part.points/triangles/normals` = the mesh made with the body: picking, measures, `list`. What is DRAWN is `App::screen_part` (screen.rs): levels
  of half or twice the chord per body, kept in `Part.screen` (an Arc: copies at other places share it, `stand_on` gives a new one). Code that
  changes the points of a Part in place must reset `screen`. The window makes meshes in threads (`screen::wake`); a script and every picture for a file
  call `screen_now` first. Vases of equal numbers share their meshes over the memory `MADE`, also between tests: use numbers of your own there.
- `CADASTER_MESHES=1` with `shot`: triangles in the picture and the time. Kernel: `vase_skin` (uneven, chord only), `surface_normals`.
- Log entries may have several lines: `file.add` with its `| ` lines (project_added.rs). Read a project text with `project::entries`, never `lines()`.
- one_window.rs: port files in work\windows, the lock `starting`. Tests start "processes" as calls of `start`.
- Slow and not touched: `copy` of a heavy part (200 copies of a vase: 46 s), because `settle` clones every placed body after every line.

## Deleting faces (0.0.83)
- Kernel defeature.rs (search, new body, proof), defeature_way.rs (the curves along which faces grow), defeature_words.rs (what a group is called). App: deleting.rs
  (names of faces, the command, clicks, frame, key Delete), doc_delete.rs (the step). A word for another kind of step: `Step.gone` shows every hook (grep).
- Ledges (defeature_ledge.rs, a CHILD module of defeature.rs, so it sees the private `Gap`): a walk along two rows of faces, tried before the search. To see one, print `Path` before
  `finish`. The window widens the selection (`with_whole_bands`), the command does not: the log names every face. defeature_hint.rs: what can be deleted instead.
- `delete face ...` is `deface ...` inside (`Norm.pos`): `delete` alone stays the word for rows in every list that looks at the first word.
- `App.chosen.faces` counts only while its row is in `picks`; `App.face` is the face that was clicked last (menus, texts).
- Ladder: DF84_LADDER=<folder of STEP files> DF84_MOST=<faces per body> DF84_DUMP=<folder> cargo test --profile work --test defeature ladder -- --ignored: every face
  deleted by itself. `tools/exloop.sh` writes such a folder from the examples.


## Selection, dragging, the handle, the proposal of a pull (0.0.88)
- moving.rs: the frame (`frame_taken`), the hold (`Hold`: press on something selected; `hold_moved`, `hold_release`, `hold_key`, `hold_commit`). A part in `picks` without a face in `chosen.faces` is
  selected WHOLE. Hooks in App: press, moved, release, key, and `hold_picture` in the list of pictures of paint.rs.
- shifting.rs: `move face` is `shiftface` inside; `Step.shift` shows every hook. `with_before` joins a line to the one before for undo (`joined_from`).
- handle.rs: everything in pixels after the view. Canvas lists `model` (own depth) and `ghost` (only where hidden; before `model`, else it hides itself). gpu.rs has one more pipeline for it.
- pulling.rs: `pull_decided` settles Add / Cut / New for every pull of an open sketch, before anything is shown; `pull_reaches` asks the triangles of the bodies WITHOUT the preview (kept in `Room`,
  its key is sketch, rows, length of the log, regions). `Step.anywhere`: the height has a sign, `free_step` makes it.

## Delivering to the owner's computer: check the size (2026-12-24)

A file copied into the outputs folder and written to his disk seconds later can arrive as the OLD stored copy: the tool answers "written" all the same. It cost him an evening (0.0.83 stayed on his disk as 0.0.85, without the start log he was asked to read). After copying wait about a minute, and after writing list the file on his disk and compare its size with the one built here.
## A new field of Doc, Step, Part, Node, Project (0.0.87): full files of every version stay readable
The lines `inner_fields!` / `inner_enum!` are what lies in the files of people. They are FROZEN: `frozen_form.txt` holds them, the test
`the_form_of_the_files_is_the_frozen_one` fails when one changed. For a new field answer one question: is it worked out again from the rest?
- NO, it must be kept: behind a plus, as the LAST one, with its value for older files: `inner_fields!(Step { .. ; .. } + { my_field = None });`
  (the type needs `Inner`). The number `inner::FORM` stays. Then `CADASTER_FREEZE=1 cargo test --profile work the_form_of_the_files`.
- YES: after the `;`. It comes back as its default; who works it out must do so when it is empty.
- Written by hand, the compiler asks all the same because every field is named there: `Part` (inner.rs) and `Project` (`put_state`, `take_state`). A
  kept field goes behind the count: `w.added(n)` one higher, then the field; reading: `if r.added(n, ..)? >= n { take } else { default }`.
- A new variant of an enum: the next number. Never rename, move, retype or take out a field that is in a line: that needs FORM + 1.
- `fixtures/*.cdg` are files of old versions that must open without building (`files_of_older_versions_open_without_building`). When something
  was added, put a file of the version before it there (small, made by yourself: `set files.preview_size 0; open file ..; save file ..`).
- /home/claude/work/frozen/<version>/cadaster are the old programs: with them the .cdg files of 42 examples of 0.0.76 to 0.0.86 were compared.

## Applied cuts and the proof behind the window (0.0.90)
- applying.rs: the words (`ask`), the canonical line of the log (`Project::applied_form`: all places as numbers, the body of the tool as `form:checksum:base64url`),
  the run (`apply_tools`). doc_join.rs: the step `JoinStep` and `Doc::joining`. model.rs `lay_joined` lays it. The log line never asks for the tool: undo and opening work without it.
- An applied step comes before the live fuses and commons of the part, so with one of these it is refused: do not relax this without an order of all steps.
- behind.rs: `tick` (called by the window only) starts, stops and reads the proof; one per part. `settle` is what an export asks. A test calls `tick` by hand after every change.
- examples/spiky-amphora.cdf takes half a minute: the tests over all examples leave it out, `the_spiky_amphora` (ignored, slow) has it.

## Opening and starting (0.0.87)
- once.rs `combined_once`, `pulled_once`: call these, not `combining::combined`, `model::pull_piece`. The answers are per thread (`take`, `give`); tests that
  count work begin with `once::forget()`.
- home_copy.rs: `project-bodies.cdg`. `App::keep` marks a change. `App.replayed` counts commands of files that were run.
- building.rs: `App::builds_beside` (only the window sets it) sends what must be run into a thread. `App.building` is the guard: a new entry of the App through which a person or
  a program can change the project asks `building::busy` first. While it is set `App.project` is a picture, `home` is None.
- `CADASTER_TIMES=1 cadaster --run "open file x.cdf"`: seconds per command and per work; name a work with `times::of("name", || ..)`.
- Not cached: the mesh and the measures of every body between (`foreign`): 0.1 to 0.5 s per line on a threaded housing. It is the largest rest beside the booleans.

## 0.0.91 to 0.0.99 pre 3: what workers said they had missed (written 2026-12-27, the first weekly debts day)
Words first, because old notes above still use old ones:
- Commands are name value pairs and add-on commands carry the add-on's name. `bolt size M8` and `stl a.stl` are REFUSED now; it is
  `fasteners.bolt size M8 length 30` and `stl file a.stl row "Bolt M8x30.1"`. An export names a row or needs a selected one.
  docs/commands.md still lists some old words (a known fault of the docs): believe the program, not the text.
- `--run "a; b"` exits 1 when a line was refused (`--refused ignore` or `set run.refused ignore` to go on). A test that expects a refusal must say so.
- The version: Cargo says `0.0.99`; the title and GUIDE say `0.0.99 pre N`. Do not touch either: the lead sets them at the merge (packets, not a version per work).

The machine:
- 2 cores, 8 GB, shared with one other worker and the lead. ONE cargo at a time. Do not start a build with less than 2500 MB free (`free -m`);
  a compiler that is killed (signal 9) was out of memory: wait and start it again, it is not your fault.
- The server restarts several times a day. Keep `progress.txt` in your copy up to date after every step (done / next / facts found), so the work goes on from it.
- A full app test run takes 15 to 25 minutes. While you work, build and run ONLY your own tests: `cargo test --profile work <a word of your test names>`.
  Run everything once, at the end. Compare the examples once, at the end: `bash tools/exloop.sh <binary> <an existing folder>` from the root of the copy.
- `tools/check_step.py` (the judge with another kernel): its volume is a plain sum over triangles. Unions are off by about 2.5e-5, wavy spline vases by 2.5 to 7 %.
  That is the tool, not your body: compare with the STL volume when it matters.

Places every new tool must touch (debt 1, not yet mended: until then do exactly this, nothing more):
- a field of `Project`: the literal in project.rs names every field, add yours there with its default; kept fields follow "A new field of Doc ..." above.
- a setting: settings.rs (the list) and settings_window.rs (the page it shows on).
- a tool with a panel: `TOOLS: [FormTool; N]` in forms_core.rs: raise N by one. The key of a ribbon button is a private-use letter (U+E0xx):
  take the NEXT FREE one (search the highest in use). Two tools with one key open each other's panel: this reached the owner once.
- a geometry number: never bare in the code. `num!` / `int!` with an entry in numbers.rs (`tests/bare_numbers.rs` fails otherwise). A number of the window: `gn!`.
- also touched by nearly every work: section.rs, pairs.rs, app.rs, main.rs, mcp.rs, lib.rs. Add at the END of a list or match, never in the middle, and change
  no line beside your own: the lead merges several works and every moved line is a collision.
- "Used function edited in place": say it in the report, with the function and why. Better: add a new function beside it (the kernel API only grows).

Your texts (debt 2, in force from now on):
- Do NOT edit CHANGELOG.md, CHANGELOG.ru.md, GUIDE.txt, GUIDE.ru.txt or docs/commands.md. They collided at every merge.
- Write ONE file `docs/changes/<name of your work>.md` with three headings: `## Changes` (what a user notices, as the changelog would say it),
  `## Guide` (the paragraphs for the guide), `## Commands` (the table rows for commands.md, with the heading they belong under). The lead joins them.

What is not yours to decide or to publish:
- References are NOT published. Pictures and texts of other programs, the owner's own model files and anything rebuilt from them stay outside the copy
  (they lie under the private folders of the lead). No example, test, picture or sentence of yours may come from them or name them.
- A refusal of the program is a result: report the exact line and answer. Do not relax a check to get a body.
- When a safety check stops one of your commands, do not look for another way and do not ask the lead to run it: report it.

What the lead wants in the report (it saves a round of questions): files changed (new / changed), the commands and settings added with one run each
(the line and the answer), what was NOT checked, used functions edited in place, and the two answers: what information would have made the work easier,
and what you did that was not needed.

## After the `.cdc` work (2026-12-28)
- A worker cannot start other models and the `claude` program on the machine is not signed in. A test "does a small model manage with the card alone"
  is prepared by the worker as a KIT (a prompt, the tasks, a checker that judges by what was built: see tools/cold-cdc) and run by the lead.
  Give the checker absolute paths.
- Commands: there is ONE table of all commands now (verbs_table.rs: 224 entries). A new command word needs its entry there, or a `.cdc` cannot call it
  and `--commands` does not list it. Say every new word in your report.
- A code file (.cdc) is run by code.rs through the same door as typed commands; a refusal becomes an error with the line. Texts of refusals are read by
  language models too: say what to write instead (the cold test failed once on "the outline touches an edge of the face" without the word `anywhere`).

## After the look of the window (0.0.100)
- Draw with the helpers of `plates.rs`, never with colours of your own: `panel_box` + `head_paint` (a tool panel), `window_box`,
  `plate` (a button with its word), `chooser` (opens a list), `field`, `stepper`, `tick`, `row_bar`, `scroll_bar`, `groove`,
  `tip_box`, `said_paint` (paint.rs: words over the view).
- Texts of the window: `Canvas::letters`, `letters_bold`, `letters_mid`, `letters_end`; measure with `letters::wide`, cut with
  `fit`, `fit_dots`, `tail`, break with `lines`. Never count letters. `Canvas::text` (letters 8 wide on a dark box) is for labels in
  the 3D view only.
- Both painters read one atlas (letters.rs): `Canvas::mask` says where a corner of `Canvas::over` lies in it. Quads that use it must
  stand on whole pixels.
- Another size or another cut of the font: `python3 tools/letters/bake.py [folder] [size]` writes `letters.bin`; the base line and
  the line height (16) are in letters.rs.
- A changed starting value never reaches a settings file that was written before: see `old_default` in settings.rs and `GONE` in
  gui_numbers.rs.
- Settings files keep the starting values they were written with. A new starting colour or number reaches nobody without a migration (`old_default`, `GONE`): say in the brief of a work that changes starting values that it must write one.
- About 40 files drew boxes of their own before this work: draw through plates.rs only, so that the next change of the look is one file.
- A sketch after a pull: the command `extrude` in a script leaves its sketch open; the same pull in the window closes it. A test or a lesson that goes on drawing must say which sketch is open.
- Keys of the sketch tools: the key a person presses and the letter a test sends are not always the same (Parallel is K in the window, the tests send the inner 'q'). Look the key up in the ribbon's table before you press it under Xvfb.
- The tabs of the direct ribbon have a width limit: a new button there must be of the size of an icon.
- A script given by `--open` must end in `.cdf` or `.cdc`; faces light up under the mouse only in the model mode (click a face once, or leave the sketch).
- Number fields take their keys in several places: the pull (`pull_enter`, `pull_tab`), Move (`move_typed`), a drawing (`draw_typed`, `draw_put`), the forms (`form_command`), Hole and Array panels (the hooks `Panel::confirm` and `Panel::revert`), and the buffer of all of them is typed_entry.rs. Tests that want the picture at every key set `fields.apply each_key`.
- The check of a version holds the compiler for about an hour (tools/work/release.sh); the lead says when. A build that waits then is not broken. After a build that was cut off, a link can fail with undefined symbols: build once with `CARGO_INCREMENTAL=0`.
- A work that hands in and goes on in the same copy: the lead takes a copy of the source at the hand-in first. Without it the hand-in must be put together again from the worker's memory.
- A click sequence can be tried against a built program without building the tests: `cadaster --run "size 1600 1200; ...; click point x y z; where point x y z; list"` (finder: `click`, `hover`, `where` with names). Print what lies under the mouse before you guess a point in a test.
- What a right click does, and what a click on a point hidden behind a body does, differ by the tool that is open (Fillet and Chamfer take the edge behind by the second click): say the case in the brief when a work touches picking.
- cargo is run from crates/app (`cd crates/app && bash ../../tools/work/cargo.sh ...`); the program lands in crates/app/target/<profile>/cadaster.
- A lesson played headless needs `size 1600 1200` (or larger) before `theatre`: at the default size points lie under panels.
- A scene for a picture: since 0.0.126 the program starts empty (`files.start_with`); a copy older than that opens the last project again, so build the scene with a scratch settings folder there.

## Tools for a work (since 2026-12-28)

The owner: "writing code must be easy". What every worker ran into is gathered in docs/architecture-debts.md
(debts 10 to 22). What is there for you now, in `tools/work/`:

| File | What for |
|---|---|
| `RULES.md` | the standing rules, one text; a brief holds only the task |
| `cargo.sh` | use it instead of `cargo`: it waits for the other copy and for memory, and starts a killed compiler again |
| `tests.sh <words>` | only the tests whose names hold a word; with no word: all, once at the end |
| `changed.sh [-l]` | what your copy changed against its base (`<copy>.base`) |
| `copy.sh`, `merge.sh`, `release.sh` | the lead's: a new copy with its base, the three-way merge, the check before a version |
| `examples-kept.txt` | what `tools/exloop.sh` must print: 59 examples, none may change |

Still hard, and when it goes away: clicking by pixels (names come with the show work); the long shared files
app.rs, project.rs, doc.rs, pairs.rs that every work edits (the clean-up, step 6 of docs/sequence.md, right after
the owner's comments on 0.0.101); the 15 minutes of all tests (the split of the app into crates, after step 6).

- `--run` is never a real window and never reads the settings folder. To check a lesson as a person sees it: a copy of the program with a settings folder beside it, started in a window on a virtual screen with the lesson file as its argument (no --run), then read outputs/<lesson>-log.txt.
- EVERY RELEASE plays all published lessons at 1600 x 1200 AND 1800 x 1220, in the real window and headless: each to its end, each
  with its known part. A change that stops one goes behind the switch of old lessons (old_lesson.rs, spec-cdc.md section 8).
