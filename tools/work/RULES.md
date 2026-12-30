# Rules for a work in a copy

The same for every work. The brief (BRIEF.md) holds only the task; this file holds everything else.

1. **Where.** You work in THIS copy only; nothing outside it is yours to change. `<copy>.base` beside it is the tree
   you started from: read it, never write it. The lead merges the copy and gives the version: do not touch the
   version, CHANGELOG.md, CHANGELOG.ru.md, GUIDE.txt, docs/commands.md. Write `docs/changes/<work>.md` instead, with
   `## Changes`, `## Guide`, `## Commands`.
2. **Building.** Always `bash tools/work/cargo.sh <words of cargo>` with `--profile work`: it waits for the other
   copy and for memory by itself, so there is nothing to watch. While working: `bash tools/work/tests.sh <words>`
   (only the tests whose names hold a word). ONCE at the end: `bash tools/work/tests.sh` (all, about 15 minutes) and
   `bash tools/exloop.sh <binary> <existing folder>` whose output must equal `tools/work/examples-kept.txt`.
3. **Progress.** After every step write `progress.txt` (done, running, next, and where the logs are). The server
   restarts several times a day; you are woken with nothing but that file. If the copy holds `ADDENDA.md`, read it
   at every step: the lead appends changes of the task there, numbered, and the newest says what it replaces.
4. **The program's own rules.** Every change of a model is a text command; a command is a word and name-value pairs;
   every new command word gets its entry in `crates/app/src/verbs_table.rs`. Whatever the program adds by itself
   belongs INTO the command that causes it, as a named parameter: no silent extra commands. Things are named by ids
   that last, not by names or counted places. ACTIVE is not SELECTED. A refusal says why and what to do.
5. **The window.** Draw with `plates.rs` and `letters.rs`; a number of the window is a `gn!` entry, a colour comes
   from the look table (both themes); a key is a named action `keys.<action>`, none is hard-wired; a tool works both
   ways round: tool first, or the thing picked first.
6. **Files.** A file over 2000 lines does not get longer: new code goes into a new file. Before you write a small
   helper, look whether it exists: the vector functions are public in `crates/kernel/src/geom.rs` (`dot3`, `cross3`,
   `sub3`, ...); a copy of an existing function is refused at the merge (`tools/work/dups.py` finds it). A used function is changed
   in place only when there is no other way; the report names each one.
7. **Tests.** Find things by NAME where the tree can (`ribbon list`, a button by tab, group and label), not by
   pixels; compare what was built (bodies, lists), not the letters of a file. Change no test of geometry to make it
   pass: report it.
8. **Pictures.** `shot` writes `.ppm`; put PNG copies into `pictures/` of the copy, named by what they show.
9. **Not allowed.** Anything of another program in the tree (texts, pictures, names, addresses); git; other agents;
   memory tools; going round a safety check that stopped a command (report it, the lead does not do it for you).
10. **The report.** Per point of the brief: done or not, the test names, one run with its answer. What you did NOT
    check, and what only the owner can judge on a real screen. `bash tools/work/changed.sh` (the files you changed)
    and which of them others also edit. New command words, settings, keys. And the two answers: what information
    would have made the work easier; what you did that was not needed.
11. **Geometry helpers.** Before you write a helper for points or directions, look into `cadaster_kernel::plane` and
    `cadaster_kernel::space` (the table at the top of each file); a missing one is added there (this replaces what rule 6
    says about `geom.rs`).
12. **Waiting and stops.** Several copies build on this machine; `cargo.sh` lets one in at a time, and the queue is
    the slowest thing here (a build is 6 to 8 minutes, a full test run 12 to 30, and five copies wait in turn). So:
    NO FULL TEST RUN OF YOUR OWN, not even at the end: test by words (`cargo.sh test --profile work <word> <word>`)
    everything you touched, build the binary and the tests in ONE cargo call where you can, and think before each
    build. The lead runs all tests once after the merge (`release.sh <logs> hold` takes the lock once for the whole
    check) and sends a failure back to you. Never copy a `target` folder, and look at `df -h` before any copy
    larger than 100 MB: the disk was filled once that way and every other worker's build failed. A worker can be stopped from outside at any
    moment: write into `progress.txt` what is proven so far (for example "examples equal", "full run started 23:10,
    not finished") BEFORE every long run, so that whoever takes over does not prove it twice.
13. **What a test may hold you to.** Some tests check the ORDER of the names of a command (new names go behind the
    old ones), and `crates/kernel/tests/bare_numbers.allow` counts bare numbers per file (moved code moves its line;
    never allow a new number). `tools/work/dups.py` reports at a threshold: the figures in the debts are at 8 tokens.
14. **The real window.** `--run` never writes settings and has no real keyboard. What must be proven in a real
    window (a setting remembered after a restart, a key) is driven under Xvfb with python-xlib XTest; give the
    window the input focus first. Say in the report what you drove that way and what you only tested.
15. **Facts that cost earlier workers a run each.** A file that draws the head of a panel must own a `static PANEL` (a test of the
    panels looks for it). There is no command `project:new`; opening a `.cdf` onto a project that is not empty ADDS it. `cargo test`
    takes ONE filter word before `--` (more words go after `--`). For the real window there is a ready driver:
    `tools/work/xdrive.py` (its head says how).
16. **The real window, what the first worker who used it learned.** It starts at 1200 x 800, not at the size you want: resize it or
    count with that. A new sketch stays in the tilted view until "Look at". `tools/work/xdrive.py` has the minus key and can hold Shift
    or Ctrl (`hold:Shift_L click:..`, `release:Shift_L`). Never start `cadaster --help` or `--commands` with DISPLAY set: without a
    display they print and end. The button Code of the ribbon is in the arrow list of Open.
