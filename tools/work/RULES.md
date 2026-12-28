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
