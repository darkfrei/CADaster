# CADaster: the living list of improvements

Written 2026-12-23 from the tree at 0.0.58 (it became 0.0.59 while I read). Line numbers drift: search for the
quoted word. Nothing was built or run for this review.

How to keep it: an entry keeps its number for ever. The lead changes only the word in the column "state": open,
in work, done 0.0.x, rejected (because ...). New entries go to the end of their group.

How sure: MEASURED = counted by a script (`arch2/scripts`) or read from a log of a run. READ = seen in the code,
not run. INFERRED = my conclusion. Size: small = one worker under an hour, medium = one worker session, large =
several.

## Overview

| no | name | size | prio | state |
|---|---|---|---|---|
| | **Before the next add-on** | | | |
| 1 | Opening, saving and undo must not lose work | small | 1 | done in 0.0.60 |
| 2 | The log line says which edge is meant, not only its number | small | 1 | open |
| 3 | A fast test tier | small | 1 | done in 0.0.60 (app) |
| 4 | Lists computed, not typed | small | 1 | open |
| 5 | One way to run the log, and a test that it tells the truth | small to medium | 1 | partly |
| 6 | Reference numbers for the examples | small | 1 | open |
| 7 | Wrong help and docs corrected, then checked by a test | small | 1 | open |
| 8 | A map of the app that a script keeps true | small | 1 | open |
| 9 | One slot for the tool panel | medium | 1 | open |
| 10 | The hooks that `Addon` still lacks | medium | 1 | open |
| 11 | A base value for structs that are written out in full | small | 2 | open |
| | **Before parametric steps** | | | |
| 12 | A refused line changes nothing | small | 1 | done in 0.0.60 |
| 13 | The selection follows its row | small, then medium | 1 | open |
| 14 | Cuts of cuts in the right order | small | 1 | open |
| 15 | Kinds of steps | medium | 1 | open |
| 16 | The body after every step is kept | medium | 1 | open |
| 17 | Faces and edges with an identity | large | 1 | open |
| 18 | One function for a step on a face | medium | 2 | open |
| 19 | A refused line does not end the reading of a file | small to medium | 2 | done in 0.0.60 |
| 20 | Every refusal has its words and its place | small | 2 | open |
| | **Can wait** | | | |
| 21 | One declaration per command | large, in small steps | 2 | open |
| 22 | A setting says everything about itself in its row | medium | 2 | open |
| 23 | Buttons call functions, not key characters | medium | 2 | open |
| 24 | Menu lines by id | small to medium | 2 | open |
| 25 | One function per word in the two long matches | medium | 2 | open |
| 26 | Export in one place | small | 2 | open |
| 27 | Small wrong things | small | 3 | open |
| 28 | Disk and dependencies of worker copies | small | 2 | open |
| 29 | The rule for add-on combinations | small | 2 | open |
| 30 | Lists of callers | small | 3 | open |
| 31 | Old mesher and old guards of the kernel | medium | 3 | open |
| 32 | Painter by rows, bodies kept on the graphics card | medium | 3 | open |

---

## Before the next add-on

### 1. Opening, saving and undo must not lose work
**State: done in 0.0.60** (keeping.rs; undo in project.rs), but for the `#` notes with the volume of every part and the version of the program in the head of the file.
**Problem.** Four places can destroy a project.
- `--mcp` start, main.rs:413-417: `let _ = app.load(&text); app.home = Some(home);`. The answer of `load` is
  thrown away. If the file is refused or stops at a line, the next command writes the short log over the whole
  file (`keep`, app.rs:667 and 682). The window does it right: main.rs:449-455 copies the file to
  project-broken.cadaster first. READ. Old fault A6, worse since 0.0.52: now every format 1 file is refused
  (app.rs:693).
- Undo, project.rs:985: `let mut log = std::mem::take(&mut self.log);`. The replay leaves with `?` at
  project.rs:999. Then the log is empty while the model is still on the screen. The next good command writes a
  project file that holds only itself. READ, sure of the path. **New, not in the old review.** How often:
  INFERRED rare. It needs a line that worked once and fails when it is run again; the faults A1 and A5 make such
  lines. No test has an undo that fails.
- `keep` writes straight onto the only copy (app.rs:682-688). A crash or a full disk in the middle leaves half a
  file. READ.
- Only the exact text "format 1" is refused (app.rs:693). A file of a later format is read as if it were known,
  and no file says which program wrote it. READ. Old fault A7.

**Change.** One function that opens the working project, used by both starts. Undo replays a copy and swaps only
when all lines went well. Write to a second name, then rename. The head carries the format number and the
program version; a higher number is refused in plain words. One `#` note per part with volume, faces and edges,
compared after opening: "made with 0.0.58, Part.3 has another volume now".
**Saves.** Lost work. Not counted in minutes.
**Cost, risk.** Small, low. The notes must warn, not refuse.
**Check it.** Unit test: push a wrong line into `log`, run `undo`, look at `recipe().len()`.
**Depends on.** Nothing.

### 2. The log line says which edge is meant, not only its number
**Problem.** The panel writes `fillet radius 2 edge 7` (fillet_panel.rs:84) and the log keeps it so
(pairs.rs:758). What edge 7 was is remembered in a `Mark` (fillet.rs:39), but only in memory: doc.rs:1540. When
a file is opened, any edge with that number is taken (fillet.rs:266). The rule behind it stands in
fillet.rs:7-8: "the same lines always make the same body with the same numbers". That holds for one version of
the kernel. No test and no line of PASSPORT.md holds it between versions. READ. Today it still holds: I compared
the fillet code of 0.0.58 and 0.0.59, and the worker kept the number of a rounded rim on purpose. Kernel sources
changed in 25 of 131 commits in four days (MEASURED), so the promise is under steady pressure. A later kernel
could lay the fillet on another edge and say nothing.
**Change.** The program already has the pattern: regions given by ids are logged as points inside them
(`regions_at_form`, doc_regions.rs:364). Do the same: `edge 7` typed or ticked is logged as `near x y z` (the
middle of a straight edge, a point of the rim), a form that exists. Opening then finds the edge by its place.
**Saves.** Every project saved with a bare number is one that needs care later. So soon is cheap.
**Cost, risk.** Small, low. One test pins the present form (fillet_tests.rs:431).
**Depends on.** Nothing. Fillet rows and chamfers inherit it.

### 3. A fast test tier
**State: done in 0.0.60 for the app** (six tests are marked `#[ignore = "slow"]`, see WORKERS.md). Open: the kernel tests, and the decision on trim.rs.
**Problem.** One test takes nearly all the time of the app suite: `case9_random` (addons/sheet/trim.rs:2174) 163
s of 165 s on a quiet machine (perf-review section 4). It runs 300 random cases and then a second pass "for
information" that nothing checks. trim.rs (2,317 lines) is used by nothing but its own checks. Under load the
suite took 323 s for 435 tests (/tmp/fa58-suite.log); WORKERS.md:108 says 3 to 10 minutes. The next slow ones:
`random_arrangements` 15 s, two unfold tests 12 s and 10 s. MEASURED by others.
**Change.** Mark these four `#[ignore = "long"]`, as two kernel tests already are (fillet_touch.rs:113). Workers
run the fast tier; the lead runs `-- --include-ignored` once before a version. Then decide on trim.rs: wire it
in, or take it out of the build. For the kernel: a worker runs his own test files; the long ones (boolean_round
about 140 s, bore_stress 95 s, mirror 55 to 105 s) get the same mark.
**Saves.** About 160 s of processor time per run; on the loaded machine 3 to 5 minutes (INFERRED from the 323 s in
all). A worker runs the suite one to three times. What is left should take under 40 s on a quiet machine (INFERRED: measure it).
**Cost, risk.** Small. Risk: long tests that nobody runs. So they belong into the lead's shipping script.
**Depends on.** Nothing.

### 4. Lists computed, not typed
**Problem.** I merged the real copies of three workers that ran in parallel (bearings, fillets, profiles), pair by
pair, with `git merge-file`: 9, 8 and 13 conflicts, 30 in all. MEASURED (scripts/conflicts.py). 26 of them sit in
lists typed by hand:
- 12: the tops of CHANGELOG and GUIDE, both languages;
- 9: the list of help topics, typed three times in mcp.rs (376, 393, 502);
- 4: the pinned list of ribbon buttons, ribbon/sets_tests.rs:183-199;
- 1: the list of tables, tables.rs:351.

The big files app.rs, project.rs and commands.md merged clean. The version number is typed in main.rs:183 and
ribbon_strip.rs:42, so both change in every version, though `env!("CARGO_PKG_VERSION")` is used in mcp.rs:692.
README.md:3 still says 0.0.29 and commands.md:3 says 0.0.35.
**Change.** Topics: from the headings in the help text and `Addon.topics`. Tables: from `Addon.tables`. Version:
from Cargo. The ribbon test checks the structure (each row has a known function, ids are used once, the core
rows keep their order), not the full list. Each worker writes one file `changes/<task>.md` with an English and a
Russian part; the shipping script joins them at the top of CHANGELOG and GUIDE. Add to the ribbon test: no key
character is used by two different functions (ribbon/tests.rs:62 checks ids only; today there is no clash,
scripts/keys.py).
**Saves.** 26 of 30 conflicts in the three pair merges I replayed.
**Cost, risk.** Small, low. The ribbon test loses its exact picture of the set `default`; keep that one picture
for the core rows only.
**Depends on.** Nothing.

### 5. One way to run the log, and a test that it tells the truth
**State: partly in 0.0.60**: the test safe_tests.rs `whatever_line_is_refused...` reads the log of every example again and compares. Open: opening and undo still run the log in two ways, values of the settings are not all in the log (A1), `flat` asks `placed` (A4).
**Problem.** The rule "a project is its log" has two different engines.
- Opening: `load_lines` (app.rs:711) sends each line through `run_quiet`, with the settings of today, and
  settles all parts after every line.
- Undo: project.rs:994-1003 calls `apply` alone, without settling, with built-in defaults.

Two old faults come from it. A1: the flange defaults come from the settings (app.rs:847-852), are filled in
inside the document (doc.rs:981, 998, 1001, 1010), and the log does not get them; another machine or an undo
builds other flanges. A4: `flat` asks `self.placed` (project.rs:1754, 1779), which is empty during an undo, so
the flat part lands elsewhere. READ, both ran in the old review. A test that replay equals the live model exists
for one script (objects_tests.rs:194).
**Change.** Values from settings are written into the line before it is logged, as `window_defaults` does for
other commands (app.rs:878). One function replays lines, for opening and for undo. `flat` takes the size from
the body of the part, not from `placed`. A test runs every example, and after each command compares rows,
places, volumes, face and edge counts of the live project with a fresh replay of its log.
**Saves.** Catches this class of fault for every new command without a word in the brief. The old review found
seven faults by hand; this test would have shown A1 (run once with changed settings) and A4, and A5 when it also
gives one refused line with several rows.
**Cost, risk.** Small to medium. It will find more at first: plan time for that.
**Depends on.** Best right after 1.

### 6. Reference numbers for the examples
**Problem.** seams/tests.rs:12 runs all examples but only asks that nothing is refused. A kernel change that
alters a volume or the numbers of edges passes unseen. WORKERS.md asks for it itself: "Give stored reference
volumes for the examples (/tmp or tools/) instead of having every worker rerun the old binary." READ.
**Change.** One text table: example, part, volume, faces, edges, and a short sum over the middles of the edges
in order (it changes when the numbering changes). A test compares; a switch writes the table anew, and the diff
of the table then shows in the merge what a change did.
**Saves.** An answer in seconds instead of a comparison with an old binary; protects entry 2 for old files.
**Cost, risk.** Small. The examples are quick: the slowest command took 10 ms (perf-review 3.6).
**Depends on.** Nothing. Shares its runner with 5.

### 7. Wrong help and docs corrected, then checked by a test
**Problem.** The help is what a language model reads first, and it says things that are refused:
- mcp.rs:453 "A face is +x -x +y -y +z -z". The program refuses world axes since 0.0.37 (`HOW_FACES`,
  addons/sheet/boxwrap.rs:75). GUIDE.txt:639-642 still shows such commands in its older part.
- mcp.rs:478 `stepall` writes "hidden ones too". stepasm.rs:127 writes only what is shown. WORKERS.md:106
  repeats the mistake and contradicts its own later section.
- mcp.rs:460 cut, fuse, common: "Bodies with flat faces only for now". Wrong since 0.0.29.
- GUIDE.txt:52 "set view.mouse right_turns". Only four families of settings are taken by a command (macros.rs
  `interface_command`); this line ends as "unknown command" (doc.rs:577). READ, not run.
- commands.ru.md:270-293 teaches `bolt`, `nut`, `washer` and others, which are refused since 0.0.48 (now
  `fasteners.*`). The Russian file has 176 table rows, the English one 229.

**Change.** Correct them now. Then a test: every command word of the forms (71) stands in both commands files
and in the help; every example line in the help and in commands.md is run and must not be refused.
scripts/docdrift.py shows the first half and lists the gaps of today.
**Saves.** Refused commands of the owner's assistant and of workers who copy an example. Not counted.
**Cost, risk.** Small, none.
**Depends on.** Nothing. Entry 21 later generates the tables instead of checking them.

### 8. A map of the app that a script keeps true
**Problem.** A worker finds his place by reading. The six hub files (app, project, doc, pairs, paint, model) are
662 KB, about 190,000 tokens (my estimate: 3.5 bytes per token). WORKERS.md is 420 lines, about 10,000 tokens,
sorted mostly by the version a lesson came from. It has a map section, but the whole text names only 63 of 89
source files; missing are for example fillet.rs, move_tool.rs, doc_regions.rs, boxwrap.rs. MEASURED. The raw
material is there: 113 of 116 app files start with a comment that says what they are for.
**Change.** `crates/app/PASSPORT.md`, as the kernel has one. Part 1, written by a script: one line per file from
its first comment, with the names of its entry functions. Part 2, by hand, half a page each: "to add a command /
setting / panel / button / add-on / table touch these places", with file and function. A test checks that every
file is listed and every place named still exists. WORKERS.md keeps only rules, sorted by area; the history
moves to a second file that no brief asks to read.
**Saves.** This is what makes a brief short: "add a command, see PASSPORT recipe 1". My estimate: 5 to 10
minutes of search per worker who touches the core (not measured; ask the next three workers).
**Cost, risk.** Small. The risk is a map that is wrong: hence the test.
**Depends on.** Nothing. The recipes get shorter with 4, 9, 10, 21.

### 9. One slot for the tool panel
**Problem.** Six panels have the same life (open, make a command, OK, press, key, wheel, paint): `pull`, `fast`,
`flange`, `boxing`, `rounding`, `mv`. Each has a field of its own in `App` (app.rs:128-191) and hooks in `new`,
`moved`, `press`, `wheel`, `key`, `frame`, the text line (paint.rs:759) and `panel_now` (panel_head.rs:173). A
new panel is about 11 places in 3 shared files. The profiles add-on adds the seventh in the same way right now.
The hooks sit in the hottest functions: in the last 16 versions `App::key` changed in 81 %, struct `App` in 75
%, `App::press` in 62 %, `App::new` in 62 %, `frame` in 56 %. MEASURED. A fault comes with it: the fillet button
is asked before the other panels (`fillet_key` before `box_key` and `flange_key` in `App::key`), and
`fillet_open` (fillet_panel.rs:48) closes only `pull`. So it opens beside another open panel, at the same spot.
Beside the panel of standard parts the picture shows that one on top (paint.rs:1079-1083), but the clicks go to
the fillet panel under it (app.rs:2454). Beside "Flange" or "From block" the help box speaks of the wrong panel
(`panel_now` asks those first). READ, not run.
**Change.** One field `panel: Option<Box<dyn Panel>>` and one trait with those functions. Opening one closes the
one before. One hook in each of the shared functions. The panel is taken out of `App` while it works and put
back after, so it can use `&mut App`.
**Saves.** A new panel is one file. Takes the hottest functions out of the way of parallel workers.
**Cost, risk.** Medium. Move one panel first (fillet), then the others one by one, each with its tests. The move
tool keeps commands while open; do it last.
**Depends on.** After profiles is merged.
State: done 0.0.61. The slot is `App::panel` (panels.rs): a `static PANEL` of functions per panel, like `Addon`,
and its state behind it. All seven are moved (Profiles too); Move keeps its state in `App::mv` because it is a tool. Tied places in
shared files: fillet 11 -> 1, standard parts (bearings) 13 -> 1. How to add one: docs/MAP-panels.md.

### 10. The hooks that `Addon` still lacks
**Problem.** A library that is only data costs 2 files and one line (`pins`). An add-on in Rust still edits the
core: bearings 28 files outside its folder, 16 of them shared code; profiles (in work) 16 shared code files. The
profiles copy shows what is missing: an arm `Some("profiles.bar")` in project.rs, a field `Doc.bar`, two arms in
`check_value`, its name in data.rs, three places in paint.rs, five new fields in `Addon`. The core already names
the sheet add-on in 17 lines of app.rs and 17 of doc.rs; even the project file does (`unfold_play::notes`,
app.rs:678 and 702). READ and MEASURED.
**Change.** Add to `struct Addon` (addons/mod.rs:46): a word that changes the model (so no arm in project.rs), a
box of data on a part that the add-on owns (so no field in `Doc`), the allowed values of its settings, one call
after all places and ties are settled, its notes in the project file, its rows in the tree. Kinematics needs the
model word, the call after the ties (its spec asks for it in section 7: "one general hook after `hold_ties`")
and the rows in the tree.
**Saves.** Shared code files per add-on from 16 to 2 or 3 (INFERRED from the list above).
**Cost, risk.** Medium. Risk: hooks for needs that never come. So only those that sheet, fasteners, bearings and
profiles use already, plus what kinematics asks for.
**Depends on.** Merge profiles first; its five new fields are the first draft.

### 11. A base value for structs that are written out in full
**Problem.** `Doc::new` is one line of 561 characters with every field (doc.rs:593); `Part` is written out in
full in model.rs:954, model.rs:1073 and unfold.rs:407; `Item` and `PartLibrary` (addons/library.rs:29, 151) have
no base, so one new field gave `bodies: None` in 7 places. A new field is a conflict or a merge that is clean
and does not compile. `Addon::NONE` shows the cure.
**Change.** `NONE` or `Default` for `Item`, `PartLibrary`, `Doc`, `Step`, `Part`, one field per line.
**Saves.** One conflict of the 30 in entry 4, and the compile error after a clean merge.
**Cost, risk.** Small, none. **Depends on.** Nothing.

---

## Before parametric steps

### 12. A refused line changes nothing
**State: done in 0.0.60**: rows are looked up before the first one changes, and `apply_line` puts the rows back. safe_tests.rs feeds about 80 wrong lines to every example.
**Problem.** A line with several rows runs row by row and returns at the first error (project.rs:1282-1312).
Only names and counters are put back. The first rows stay changed, the log has no line for it, and MCP answers
"this command failed and changed nothing" (mcp.rs:554). READ, ran in the old review: fault A5. It also feeds
entry 1.
**Change.** `Project::run` keeps the state before the line and puts it back on a refusal, as `Doc::run` does
with `before` (doc.rs:1817). To keep it cheap: only for lines with several rows.
**Cost, risk.** Small. A copy of a large project per line costs time: measure with bird-feeder.
**Depends on.** Nothing. The test of entry 5 watches it.

### 13. The selection follows its row
**Problem.** `picked`, `picks` and `face` are row numbers. A command that removes or moves rows shifts them. The
buttons and keys of the window clear them after their own command (`forget`, 9 calls, such as app.rs:1974 delete
and 3082 undo). The same command typed, in a macro or over MCP does not. The next command without `row` then
acts on another part. Old fault A2. Three features have each built their own way to follow a row: section.rs:82,
unfold_play.rs:499, move_tool.rs:88. READ.
**Change.** First, small: after every command that worked, `App::run` looks the selected labels up again and
drops what is gone. Then, medium: every row gets a number that is never used again ("ids, not names"), and
selection, section, unfold and panels keep that.
**Saves.** A silent change of the wrong part. **Depends on.** Nothing.

### 14. Cuts of cuts in the right order
**Problem.** `settle` hands the tools on exactly twice (project.rs:293-294). A chain A cuts B cuts C cuts D
needs three rounds and is then one step behind. Old fault A3. READ, ran in the old review.
**Change.** Walk the parts in the order of who cuts whom; refuse a ring in words.
**Cost, risk.** Small, low. **Depends on.** Nothing.

### 15. Kinds of steps
**Problem.** `Step` in doc.rs is one struct of 27 fields for everything: pull, turn, sheet, chamfer, flanges,
and now `fillet: Option<FilletStep>`. A fillet has no sketch and no height, so `shapes_to` gives it a false one:
`s.height.or(s.fillet..map(|_| 0.0))` (doc.rs:1495). Next come chamfers on edges, fillets with many radii, and a
history that is cleared while its geometry stays. Each would add an `Option` that every reader must remember to
ask. `How::` stands in 134 places in 14 files, `Op::` in 52 places in 6 files. MEASURED.
**Change.** `Step { frame, on, kind }` with `kind`: sketch only, pull, turn, sheet, fillet, chamfer, kept body.
Then the compiler lists every place that has not thought of a new kind. First keep the old questions
(`height()`, `how()`) as functions, so the change is one struct and not 134 places. `Shape` in model.rs the same
way.
**Saves.** The second fillet tool and chamfers become a new kind plus its file.
**Cost, risk.** Medium. The 435 tests cover it well. **Depends on.** Before chamfers and before many radii.

### 16. The body after every step is kept
**Problem.** Every change builds the part from step 1 (doc.rs:1549 to model.rs:864). commands.md:213 says it
itself: "10 rims take several seconds, 20 close to a minute, again each time an earlier step changes and when
the project is opened". The old body is thrown away before the new one stands: 8 places in doc.rs
build it again after a refused try, 4 more after a cancelled preview (`let _ = self.rebuild()`). fillet.rs:347-363 already keeps 32 whole bodies on the side and
compares bodies to find one. Undo runs the whole log: 3.6 s after 24 cuts (perf-review). READ and MEASURED by
others.
**Change.** `Doc` keeps the body after each step; a change of step k starts from the body after k-1. A refused
try puts the kept one back. Undo takes the kept state of the last lines instead of a replay (the replay stays
the truth: the test of entry 5 compares both). The side store in fillet.rs goes.
**Saves.** An edit costs the steps after the changed one, not all of them; a refused try costs one build, not
two. The owner's rule: whatever takes over a second is looked into.
**Cost, risk.** Medium. Risk: a kept body that is out of date. One place may decide what is still valid. Memory
is not measured. **Depends on.** 15 (else it is written twice).

### 17. Faces and edges with an identity
**Problem.** The app names a face or an edge in five ways: triangle number, `(step, role)`, `FaceWord`, `Spot`,
`Mark`. The kernel can already say what became of each face and edge (`change`, `became`, local.rs:44-120;
`Names`, names.rs:24). The app uses none of it (0 uses). Colours, labels, joints and "a later step names this
edge" need one identity that survives an edit. Kinematics (its spec, section 7) lists it as missing; the owner
wants a third number that survives (spec-part-elements 5).
**Change.** The kept bodies of 16 carry `Names`; each step passes them on through `change`; commands and marks
refer to the name; the log line keeps a place or a face word beside it for people. docs/research-entity-ids.md
has the design (a record of what became of what).
**Cost, risk.** Large. Start with fillets and chamfers only. **Depends on.** 15, 16.

### 18. One function for a step on a face
**Problem.** The same act has two codes with different limits. `next_body` (model.rs:885) refuses any face that
is not parallel to the first sketch. `changed` (stepin.rs:738) turns the body and takes any flat face, but
refuses a widening draft and the round chamfer. So a block read from STEP can be cut on its side and our own
block cannot. READ.
**Change.** One function with the turning of stepin.rs for both, proof of the result as there.
**Saves.** A wish of the owner for free, and one place for the next kind of step.
**Cost, risk.** Medium; numbers of faces may change for own bodies: 2 and 6 first. **Depends on.** 2, 6.

### 19. A refused line does not end the reading of a file
**State: done in 0.0.60** (project_held.rs): the line stays in the log with a mark `# refused: `, what is built on it waits, the other rows are read and keep their names. Open: the tree does not show which part is not complete, and a marked line is tried again only when the person takes the mark out of the file.
**Problem.** `load_lines` stops at the first refused line (app.rs:711-719); all later parts are missing. With a
kernel and commands that change daily, old files will meet that. For a missing STEP copy there is already a
better way: the line waits and stays in the log (`again`, project.rs:1084). READ.
**Change.** The same for any refused line: its row is marked, the line stays, lines that name this row wait too.
**Cost, risk.** Small to medium. Risk: a later line that names no row acts on the wrong part. So those wait
until the active part is certain. **Depends on.** 1, 5.

### 20. Every refusal has its words and its place
**Problem.** `model::why` ends with `_ => "the kernel refused this shape"`: 19 of the 34 kinds have no words
there (scripts/refusals.py). `fillet::refusal` ends with a `_` too. Tonight the kernel got two new kinds
(`EdgeSmooth`, `EdgeLoose`); the compiler said nothing, and their words came in by hand between two of my
readings. A refusal does not say where: fillet.rs:390-416 finds the guilty edge by trying up to 40 edges alone,
and the largest radius by trying for up to 1.5 s.
**Change.** No `_` arm in the two functions, so that a new kind does not compile without words. In the kernel a
second function beside `fillet_edges` (the API only grows) that returns the edge with the refusal.
**Cost, risk.** Small, none. **Depends on.** Nothing.

---

## Can wait

### 21. One declaration per command
**Problem.** A command is parsed twice: pairs.rs turns pairs into positional text, doc.rs and project.rs parse
that again. Its word is typed by hand in many places: `fillet` 8 lines in 4 files, `chamfer` 15 in 7, `extrude`
20 in 8 (scripts/words.py). The new command `fillet` changed 25 files and added 5. The add-ons already declare
their commands in one place.
**Change.** A table row per command: form, help line, class (model, question, interface), acts on (active part,
rows), function. Lists first (pairs.rs:1584, doc.rs:1811, app.rs:664, project.rs:1072, protect.rs:67 read the
class), then parse once: `fillet` shows how (`FilletAsk`, pairs.rs:716). Last the tables of commands.md from the
rows, with a translation file for Russian.
**Saves.** 4 or 5 of the 17 shared code files of a new command, and a word that is forgotten in one of the lists
(INFERRED).
**Cost, risk.** Large as a whole, safe in steps: one word at a time, the tests of 5 and 6 behind it. **Depends
on.** 5, 6.

### 22. A setting says everything about itself in its row
**Problem.** The facts of one setting live in five places: `DEFAULTS` (settings.rs), the list `MODELING`
(settings.rs:304), the match in `check_value` (settings_window.rs:318), what follows from a change, and whether
a command may set it. `DEFAULTS` changed in 75 % of the last 16 versions, `check_value` in 38 %. In a script
`set` takes any value unchecked (`put_quiet`, app.rs:3328). All keys the code asks for exist today
(scripts/settings_keys.py), but no test holds that.
**Change.** The row gets its allowed values (one of, number from to, colour, file, text) and what follows. `set
<key> <value>` works for every key, also over MCP. Levels of settings (the planned team level) then have one
place.
**Cost, risk.** Medium, low. **Depends on.** Best before the team level is built.

### 23. Buttons call functions, not key characters
**Problem.** A button is carried out as a key press: `app.key(a.key)` (macros.rs, `ui`). Functions without a
letter have a private character chosen by hand (30 in use). Two workers can choose the same one: the merge is
clean and one button does the work of the other.
**Change.** `Action` gets a function; the key stays only as a shortcut. **Saves.** An arm in `App::key` per
button.
**Cost, risk.** Medium. The test in entry 4 removes the danger until then. **Depends on.** 9.
State: part done 0.0.61. OK, Cancel, Help, Enter, Esc and the middle click of the tool panels call `accept`,
`cancel` and `help_toggle` of the slot; no panel closes another by sending Esc. Open: the buttons of the ribbon
(`Action`) still send their key character; those of the panels end in `Panel::opens` / `open`.

### 24. Menu lines by id
**Problem.** Lines of the right-click menus are recognised by their English sentence (app.rs:1776-1958,
`Addon.menu`, protect.rs). A corrected word breaks a function, and a translation is impossible.
**Change.** Id and text apart. **Cost, risk.** Small to medium. **Depends on.** Do it with the locale.

### 25. One function per word in the two long matches
**Problem.** `Project::apply_line` is 724 lines (649 a day before), `Doc::apply` 456, `App::key` 357. They merge
clean, but a worker must read them whole to be sure. **Change.** Each arm becomes a function in the file of its
feature; the match is a list of words.
**Cost, risk.** Medium, low, dull work. **Depends on.** Comes for free with 21; not worth a task of its own
before.

### 26. Export in one place
**Problem.** STEP text is made in five places (app.rs:3171, 3182, 3209, 3331, 3354) and in mcp.rs:605. The one
for MCP uses `Part::step_text` and so loses the colours that step_paint.rs:28 adds. READ.
**Change.** One function `export(row or all, format)`. **Cost, risk.** Small, low.

### 27. Small wrong things
- paint.rs:56 chooses the icon of a flat blank by the words " flat" in the row's name. Against "ids, not names";
  rename the row and the icon changes. Use a mark of the part.
- `cad_view` presses keys (mcp.rs:578): a picture for the assistant turns the view of the person.
- README ×2 and GUIDE.ru.txt say 0.0.29; commands ×2 say 0.0.35 (falls away with 4).
- The panel width 262 is typed 19 times in 8 files (falls away with 9).

### 28. Disk and dependencies of worker copies
**Problem.** One app worker's target folder was 5.6 GB, with 12 GB free on the disk. MEASURED. A first test
build took 5 min 19 s under load. **Change.** Copy a ready target folder with the built dependencies into each
new copy, and delete it at the merge. Whether this is done already I did not find out. **Cost, risk.** Small.
File times decide what cargo builds again (see WORKERS.md on tar).

### 29. The rule for add-on combinations
**Problem.** The test runs all combinations on and off, times two ribbon sets (addons/tests.rs). It doubles with
each add-on: 4 now, 5 with profiles, kinematics next. The owner's rule: all combinations while that stays quick,
then he decides. A proposal stands at the end of spec-locale-and-standard-parts.md.
**Change.** Ask him when the test passes 20 s. Not before.

### 30. Lists of callers
**Problem.** Planned: a script writes the callers of a function into its comment. In a tree where five workers
merge, such comments change in files the worker never touched: clean merges become conflicts. INFERRED.
**Change.** Keep the rule, write the list into one generated file at shipping (scripts/callmap.py makes it in
seconds). The number of callers is what a brief needs.

### 31. Old mesher and old guards of the kernel
The old review's C1 and C2. `Body::mesh` falls back to the checked mesher when the old one leaves holes, and
returns an EMPTY mesh when that refuses (mesh.rs:17-28): a body without a picture instead of a message. Replace
it when somebody works there anyway.

### 32. Painter by rows, bodies kept on the graphics card
perf-review 3.4 and its change 7: frames 1.1 to 3.5 times faster without a card. With a card all triangles are
sent anew for every frame. Do it when a large assembly is slow for the owner, not before.

---

## The seven old faults today
All seven are still there. Checked in the code, not run again (the old review ran them).

| fault | today | entry |
|---|---|---|
| A1 flange defaults not in the log | still: app.rs:851, doc.rs:981-1010 | 5 |
| A2 selection by row number | still: window buttons clear it, typed and MCP commands do not | 13 |
| A3 tools handed on twice only | still: project.rs:293-294 | 14 |
| A4 `flat` differs after undo | still: project.rs:1754, 1779 | 5 |
| A5 a refused line leaves half its work | still: project.rs:1282-1312; `make` alone got better | 12 |
| A6 `--mcp` writes over a file it could not read | **worse**: every format 1 file is refused now | 1 |
| A7 format number, one copy, no check | half: format 1 is refused; newer ones are not, writing is not safe | 1 |

New beside them: an undo that fails empties the log (entry 1); two panels open at once (entry 9).

## The candidates for the work with subagents, weighed

| candidate | worth it here | why, cost, what breaks |
|---|---|---|
| Map file per crate, kept true by a test | **yes, now** (8) | Small. The texts exist in 113 of 116 file heads. Breaks nothing |
| Fast test tier | **yes, now** (3) | Small. One test is 99 % of the time. Breaks nothing if the lead runs the long tier |
| Registries instead of long matches | **yes, in steps** (9, 10, 21, 22) | They work already where they exist: a data library is 2 files. First panels and add-on hooks, commands later |
| Generated docs | **check now, generate later** (7, 21) | A check costs an hour and finds the errors of today. Generating needs the table of commands first |
| Splitting app.rs and project.rs | **no, not for its own sake** (25) | They merge clean; app.rs grew by 165 lines while the app doubled. The gain is reading, and the map gives most of it |
| A script word for every mouse action | **small gain** | click, drag, wheel, key, shift exist. Missing: press and release apart (a picture in the middle of a drag). Tests in Rust call `press` and `release` already. Ten lines, when somebody needs them |
| Golden pictures | **no** | They break with every colour, letter or button, and files with buttons changed in 13 of the last 20 versions. The tests that ask one pixel at one point of the model (selection_tests.rs) say what is wrong and last |

## What is good and must be kept
- Every change is a text line, and the values are written into it (`exact_name`, `hide_tool`, `window_defaults`,
  regions as points). A1 and the edge numbers are the exceptions, not the rule.
- The kernel: no dependencies, typed refusals, results proved before they are given out. Its public interface is
  72 functions; only 3 are not named by a test. MEASURED.
- One block of the kernel = own files + a chapter in PASSPORT.md + own test file. That is why kernel workers do
  not collide.
- New code goes into new files. app.rs had 3,203 lines at 0.0.41 and has 3,368 now, while the app went from
  28,270 to 55,443 lines.
- The `Addon` table and the libraries as data (`pins`: two files, no Rust).
- The loop over all add-on combinations. It proves that an add-on can be left out.
- Refusals that show the right form of the command; the help box that is made from the form.
- `--run` scripts without a window; the painter without a graphics card; one `Canvas` for both painters.
- The comment at the head of every file. DECISIONS.md. The question to each worker what would have helped him.
- The fillet as a step that can be changed and removed, with names for faces (`between 1 top 1 side 0`).

## What I could not judge without running the program
- Two panels at once (9) and `set view.mouse` typed (7): read in the code, not seen.
- How often an undo fails in real work (1).
- The seven old faults: the code is unchanged where it matters; I did not repeat the runs.
- Speeds of today, and time per test on a quiet machine: numbers are from perf-review and from logs.
- Whether files that merge clean also compile.
- The path with a graphics card. gpu.rs runs in no ordinary test.
- Memory of kept bodies (16).

---

## Measures behind the list

**Size.** Rust 97,430 lines. Kernel 76 files, 26,445 lines, tests 13,104. App 116 files, 55,443 lines with its
tests. Sketch 1,365. Tests: app 446, kernel 344, sketch 8.

**Largest files (lines).** app.rs 3368, doc.rs 2412, pairs.rs 2358, addons/sheet/trim.rs 2317, project.rs 2279,
addons/sheet/panel.rs 2101, model.rs 1478, ribbon.rs 1281, kernel tests/folded.rs 1122, tests/step_read_round.rs
1115, paint.rs 1103, kernel mesh_any.rs 1027, regions.rs 1009, addons/sheet/unfold.rs 998, settings_window.rs
980, stepin.rs 962, addons/sheet/boxwrap.rs 909, stepin/tests.rs 855, addons/library.rs 808, kernel fastener.rs
793, cdt.rs 791, round_geo.rs 774, round_pair.rs 766, step_read.rs 756, ribbon_page.rs 746, dropdown.rs 742,
step_build.rs 731, tests/folded_clash.rs 727, mcp.rs 719, local.rs 712.

**Longest functions (lines).** Project::apply_line 724, Doc::apply 456, kernel mesh_cyl_general 359, App::key
357, kernel mesh_face_any 326, flange::plan 295, trim::subtract_loops 280, regions::arrange_arcs 270,
ribbon_core::register 253, App::press 221, Doc::flange_words 198, pairs::two 179, App::frame 172.

**Dependencies in the app.** 65 of 86 modules are in one ring (56 of 73 in the old review); 64 pairs of modules
use each other. Used by most: app (32 modules), settings (30), doc (28), view (24), project (22). So yes: there
is a core that everything edits. `App` has 72 fields (67 before).

**Hot spots.** 130 commits, 53 of them versions.

| file | in versions | in all commits | why |
|---|---|---|---|
| main.rs, Cargo.toml, Cargo.lock | 100 % | 42 % | the version number (main.rs also: new `mod` lines) |
| paint.rs | 94 % | 38 % | hooks of panels, `frame` |
| app.rs | 87 % | 35 % | `key`, `press`, `new`, struct |
| doc.rs | 70 % | 30 % | struct, `Doc::new`, `apply` |
| settings.rs | 64 % | 26 % | `DEFAULTS` |
| project.rs | 60 % | 25 % | `apply_line` |
| commands.md | 57 % | 25 % | tables |

ribbon_strip.rs is in 87 % of the last 15 versions, only for the version number. A version touched 8 to 92
files, typically about 30.

**What a feature costs today**

| feature, example | files | which |
|---|---|---|
| Command: `fillet`, 0.0.58 | 30 (25 changed, 5 new) | Code, 17 shared: app, doc, model, pairs, project, protect, mcp, paint, panel_head, main, stepin, ribbon_core, ribbon_direct, ribbon_direct_tabs, ribbon/sets_tests, ribbon_strip, sheet/unfold. Cargo ×2, docs ×6. New: fillet, doc_fillet, fillet_panel, fillet_tests, an example |
| Add-on in Rust: `bearings`, 0.0.57 | 36 (8 in its folder) | 16 shared code files: addons/data, addons/mod, addons/library, fasteners/mod, fasteners/parts (only six times `bodies: None`), app, doc, main, mcp, model, project, ribbon/sets_tests, ribbon_strip, settings, step_paint, tables. 2 icon lists, an icon script, Cargo ×2, docs ×7 |
| Add-on in Rust with its own panel: `profiles`, in work | 56 | 16 shared code files: app, app_panels, data, doc, library, mcp, addons/mod, paint, panel_head, project, protect, settings, settings_window, sheet/panel, table_list, tables |
| Add-on as data: `pins` | 3, and the lists typed by hand | library.lua, the sizes, one line in `BUILT_IN` (addons/data.rs:27); then tables.rs:351, the pinned ribbon list, docs |
| Setting: `view.mouse`, 0.0.56 | 10 to 13 | settings.rs (row), settings_window.rs (allowed values), app.rs (use), paint.rs (hint), ribbon_direct_tabs.rs (tip), a test, GUIDE ×2, commands ×2, CHANGELOG ×2 |
| Panel: the one of `fillet` | 3 shared, 1 new | app.rs (field, `new`, `moved`, `press`, `wheel`, `key`, `run`, `new_project`), paint.rs (`frame`, text line), panel_head.rs (`panel_now`) |
| Button | 4 to 6 | its action with a free character, its place, a row in the set `direct`, the pinned list and count in sets_tests.rs, an arm in `App::key` |
