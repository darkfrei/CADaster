# CADaster: is it sound? One page, 2026-12-23

I read the code of 0.0.58 and its history. I built and ran nothing. READ = seen in the code. MEASURED = counted,
or taken from a log. INFERRED = my conclusion. Numbers in brackets are entries of IMPROVEMENTS.md.

## Judgement
Yes, the base is sound. Every change is a text command, a project is the list of its commands, and the kernel
proves a body before it gives it out. The app doubled in a day and a half (0.0.41 to 0.0.58: 28,270 to 55,443
lines) and its largest file grew by only 165 lines, so the rule "new code into new files" works. The weak places
are few, and most of them are small to repair now and expensive later.

## Where it will break first
1. **When a project is opened or undone.** The list of commands does not hold the whole truth in a few places,
   and two paths can destroy the file. The seven faults of the last review are all still there: five as they
   were, one worse (A6), one half repaired (A7).
2. **When a part has many steps.** Every change builds the part again from its first step. The program's own
   documentation says it: 20 rounded rims take close to a minute, at every change of an earlier step.
3. **When several workers change it at once.** Not because files are large. Because lists are kept by hand and
   every new tool must be tied into the same few functions.

## The five changes I would make first

**1. The list of commands tells the whole truth, and is never lost (1, 2, 5, 6, 12).**
A project file is its commands. Opening and undo run them again, in two different ways (READ: app.rs:711,
project.rs:994). Some values are not in the list: the standard angle and height of a flange (READ:
doc.rs:981-1010), and which edge a fillet means beyond a bare number (READ: fillet_panel.rs:84). So the same
file can give another body. For flanges the last review showed it by a run. For edges it is INFERRED: today's
kernel still keeps the numbers. Worse, two paths lose work. The start with `--mcp` ignores that a file could not
be read, and the next command writes over it (READ: main.rs:415). An undo that fails leaves the list empty, and
the next command saves that (READ: project.rs:985 and 999; new). I am sure of both paths, not of how often they
are met. Change: safe opening and saving first, then one way to run the list, then a test that runs all examples
and compares. Check: put a wrong line into the list in a test, call undo, count the lines.

**2. A fast test run (3).**
One test takes 163 of the 165 seconds of the app tests (MEASURED in the speed review). It checks a file that no
other part of the program uses (READ: trim.rs, only trim_check.rs names it). Every worker waits for it, 3 to 10
minutes on the busy machine. Change: long tests get a mark, workers run the rest, the lead runs all before a
version. Very sure. How short the rest will be is INFERRED: under 40 seconds.

**3. Lists made by the program, help that is checked, and a map (4, 7, 8).**
I merged the real copies of three parallel workers again, pair by pair: 30 conflicts, 26 of them in lists typed
by hand, none in app.rs or project.rs (MEASURED). So cutting the large files is not the cure; the lists are. The
help for language models teaches things the program refuses (READ: mcp.rs:453, 460, 478), and the Russian
command list teaches words that ended with 0.0.48. A map "to add X, touch these places", kept true by a test, is
what makes a brief half a page. Sure of the counts; the minutes saved are an estimate.

**4. One place for the tool panel (9).**
Six panels have the same life, and each is tied into about 11 places in 3 shared files. These are the functions
that change most: `App::key` in 81 % of the last 16 versions (MEASURED). There is a fault too: the fillet panel
opens without closing the panel of standard parts or of the sheet tools, and then takes the clicks (READ:
fillet_panel.rs:48, app.rs:2454; please look at it on the screen). Change: one slot, so opening one panel closes
the other, and a new panel is one new file.

**5. Kinds of steps, and the body kept after every step (15, 16).**
A step is one structure of 27 fields for every purpose. A fillet has no sketch, so it pretends to be a pull of
height 0 (READ: doc.rs:1495). Chamfers and the second fillet tool would add two more pretenders. And a change
always builds from step one (READ: doc.rs:1549, model.rs:864); after a refused or cancelled try the old
body is built again, in 12 places.
Change: first real kinds of steps, then keep the body after each one. Do this before chamfers, or it is written
twice. Sure of the facts; the gain in seconds is not measured.

## What I would not do
Cut app.rs or project.rs for its own sake: they merge clean. Compare whole pictures in tests: they break with
every new button. Write lists of callers into comments: with five workers that makes conflicts; one generated
file does the same work.

## What I am not sure of
Nothing was run, so: the two panels on the screen, how often an undo fails, speeds and test times of today, the
memory that kept bodies need, and everything that needs a graphics card.

---
## The lead's check of this review, 2026-12-23

Checked by reading the named lines and, where possible, by running 0.0.59:

| Claim | Result |
|---|---|
| A failed undo leaves the log empty (project.rs: `std::mem::take(&mut self.log)`, then `?`) | TRUE, read. Also true for "nothing to undo" when the log holds only `activate` lines: the taken log is not put back. |
| `--mcp` ignores a file that could not be loaded (`let _ = app.load(&text)`) and the next command saves over it | TRUE, read. |
| The fillet panel opens over another panel | TRUE, run: `ui bearings.panel; ui model.fillet` draws both in the same place. |
| One test (`sheet::trim::case9_random`) takes most of the suite's time | TRUE in kind: it is the one test reported as running over 60 s in every run; the suite took 135 to 455 s on the busy machine. The exact share was not measured again. |
| A fillet step poses as a pull of height 0 (doc.rs, `shapes_to`) | TRUE, read. |
| Fillets are logged as a bare `edge 7` | TRUE for the panel; replay is deterministic today, so no wrong body follows from it yet. The risk is real once an earlier step can be changed. |
| 20 rims take close to a minute | Reported by the worker who built it; not measured by the lead. |
| `set view.mouse` typed is an unknown command | NOT confirmed: `set view.mouse right_turns` is accepted in a script. `set view.mouse` without a value gives a misleading message ("there is no part"). |
| Three pair merges gave 30 conflicts, 26 in typed lists | Fits the lead's own merges of 0.0.57 to 0.0.59 (conflicts in GUIDE, CHANGELOG, the MCP topic list, pinned counts in ribbon tests; none in app.rs or project.rs). Not recounted. |
| Help is wrong at mcp.rs:453, 460, 478 | Not checked yet. |

Order taken from it: 1. no lost work (undo, --mcp, safe save); 2. one panel slot; 3. a fast test tier;
4. computed lists and a map; 5. kinds of steps and a kept body per step, before chamfers.
