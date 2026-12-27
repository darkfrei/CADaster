# Architecture debts: what makes the work of subagents harder (check of 2026-12-27)

The owner: "Once a week the debts of the architecture should be closed." This is the first list. Sources: the answers of
every worker of the last four days to "what information would have made the work easier", the lead's own merges, and
the numbers below. Sizes: kernel 134 files, 69 400 lines; sketch 7 files, 1 500 lines; app 248 files, 112 000 lines.

| # | Debt | How it shows | Mend | Size |
|---|---|---|---|---|
| 1 | CENTRAL LISTS that every new tool must touch: the fields of `Project` written out in project.rs, the name lists of settings.rs, settings_window.rs and section.rs, the fixed array `TOOLS: [FormTool; 27]` with hand-given keys in forms_core.rs, pairs.rs, the dispatch in app.rs and main.rs, mcp.rs, kernel lib.rs and numbers.rs | In the last 60 commits main.rs changed 13 times, settings.rs, settings_window.rs, project.rs, app.rs 10 times each. Every merge of two workers collides there and is joined by hand by the lead. Two tools got the same key: the button Text opened the panel of another tool | One place per FEATURE: a tool declares its settings, its panel, its commands, its key in its own file; the lists are gathered by the program (a registry). `Project` and the like are built with defaults so that a new field touches one line | L |
| 2 | GUIDE.txt, CHANGELOG.md, CHANGELOG.ru.md are one text each | They collide in EVERY merge (13 of 60 commits) | One small note file per work (`changes/<work>.md`); the lead puts them together for a release | S |
| 3 | The note for workers, docs/WORKERS.md, ends at 0.0.90 | It knows nothing of the table of numbers (`num!`), the precision of zero, `ReadPart::made` (the door for finished bodies), `entries()` (the one funnel for reading files), the order in which the booleans are asked (`combine_any`, then `combine_touching`, then `combine_crossing`), which tests look into the text of files. Every worker found these out again and said so in his report | The lead folds all the answers in now, and from now on at every merge | S |
| 4 | Four files far over the rule of 1000 to 2000 lines: app.rs 3841, project.rs 3131, doc.rs 2752, pairs.rs 2633 (four more just over) | They are the same files everybody must edit (debt 1), so the damage doubles | Split by meaning after debt 1 has emptied them | M |
| 5 | The app is ONE crate of 112 000 lines | A build takes 5 to 25 minutes on the shared machine, the whole suite 15 to 25; a new copy starts with a full build. Workers lose most of their time waiting; four compilers at once are killed for lack of memory | Several crates (the add-ons, the window, the project and its commands), so that a change in one add-on does not build the rest; a built `target` handed over with every copy; the STL worker's script that compiles ONE file with its tests in 20 s made a tool for all | L |
| 6 | A refusal names only the FIRST reason | The real reason was hidden twice in the mirrored vases (the text came from `combine_any`, the refusal that mattered from `combine_touching`): the lead explained the cause wrongly to the owner, two workers lost hours | A refusal carries every way that was tried and why each gave up; the short text shows the last, the long one all | M |
| 7 | Tests look into the TEXT of files and logs | 24 tests failed when the written form changed although nothing was wrong | Tests compare what was built (bodies, trees), not letters; the few that must read text say so | M |
| 8 | No command lists the window: every button with its tool and state | The check of the ribbons had to press every button by a throw-away test | `ribbon list` (and `--commands`, which the syntax work already added, for commands) | S |
| 9 | The file rule (a used function is not edited in place) is broken in every work | Every report has a list "edited in place": mostly the hooks of debt 1 | Disappears with debt 1; what remains is then a real breach and is refused at the merge | - |

Proposed order: 3 and 2 at once (small, by the lead); 8 with the next work on the window; 1, then 4 and 5 as ONE work of an
Opus (nothing else can be merged while it runs: it touches everything); 6 and 7 with the next work on the booleans.

## Closed

| Day | Debt | What was done |
|---|---|---|
| 2026-12-27 | 3 | docs/WORKERS.md has a section "0.0.91 to 0.0.99 pre 3": the new command words, the machine, the places every new tool must touch, what is not published, what a report holds. The planner's two answers are folded in (pages saved as text beforehand; a list of commands and buttons; do not fire 30 fetches at once). |
| 2026-12-27 | 2 | In force for every work started from now on: a worker writes one file `docs/changes/<work>.md` (Changes, Guide, Commands) and does not edit CHANGELOG, GUIDE or commands.md; the lead joins them. The works already running (`.cdc`) still come the old way. |
