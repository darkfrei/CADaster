# What the real window showed about saving, opening and the tree menu (work "fix4")

## Changes
- New project (button, key F2, a button of a ribbon file) with unsaved work asks as Open does, by the same function: save first
  / do not save / stay. A line of a script (`--run`) or of a language model (`ui file.new`) is not asked, as `open file` is not.
- Unsaved work that New or Open throws away is, besides project-old.cadaster, a file of the folder projects:
  `the project before the last New or Open.cadaster`; File > Open lists it first. Opened, it has no name and counts as unsaved.
- "Save the open project first" is Save: a project without a file is asked for its name (the dialog of Ctrl+S) and only when the
  file is written is the other one opened or the new project begun. Esc at the name (or a click elsewhere): nothing happens, the
  status line says so. No Project.cdf / Project-2.cdf by itself any more.
- The question is modal: Enter takes the marked line (first: save), the arrows and the mouse mark, Esc and a click elsewhere
  are "stay"; other keys do nothing. The list is as wide as its longest line, in the middle, below the status line.
- A letter with Ctrl held is never typed into a field.
- Undo in a new project whose only line is the `up axis` of the settings says "nothing to undo".
- Save STEP proposes the project name for the only part with a body also when it has holes or cuts (their tools are not counted).
- After a save the window names the file alone: `saved: brick-2x2.cdf` (Save, Save as, Ctrl+S, Save STEP, Save STL, Save part,
  "save first"), never the path, without the tail about the kind of file; every Ctrl+S / Save says it. Kept: "replaced the file
  that was there", the warnings, the words about a thread, the remarks of a part file. Dropped from the window: the size, the
  triangle count, the pose of an STL, the list of tools left out of a STEP or STL. A typed command (`save file`, `step file`,
  `stl`, ...) answers with the whole path as before. In a show also a command of the script shows names alone. No tip with the
  path was added. The box "Replace ...?" stands below the status line.
- A right click and the selection, the same in the tree and in the view: on something selected the selection stays; on anything
  else that alone is selected. The menu is that of the row (or body) clicked.

Ctrl and a letter:

| key | outside a field | in a field (command line, name, form, settings) |
|---|---|---|
| Ctrl+S | save | save (without a file: asks the name); the typed text stays |
| Ctrl+Z | undo | nothing |
| Ctrl+Y, Ctrl+Shift+Z | says "there is no redo yet" | nothing |
| Ctrl+C | copies what is marked, else nothing | copies what is marked, else nothing |
| Ctrl+V | paste | paste into the field |
| Ctrl+N, O, A and every other | nothing | nothing |

## Guide
- New project and Open ask before unsaved work is lost: Enter saves first, Esc stays.
- Work that was not saved is in File > Open as "the project before the last New or Open".
- Right click: the menu of the thing under the mouse; a selection of several is kept when the click is on one of them.

## Commands
No new command words, settings or keys. One number of the window: `menu.question_under` (120 px). Answers that changed:
- Ctrl+S, `ui file.save`, and every save made by a button or its dialog: `saved <path> (...)` -> `saved: <file name>`.
- Save STEP by the button: `saved X.step in <folder>` -> `saved: X.step`. Typed commands: unchanged.
- `ui file.new`: with unsaved work, run by the window, it asks; after unsaved work was thrown away the answer ends in
  `; File > Open lists it: the project before the last New or Open.cadaster`.
- `undo` in an untouched new project (up axis y): it took the axis back -> `! nothing to undo`.

## Why each fault was there
1. New never looked whether there was work.
2. "Save first" had a function of its own that made a free name, not Save.
3. The question was an ordinary list: no keys, the width of any menu, under the mouse; its note was never taken back.
4. main.rs handed the letter of the key event on whatever modifiers were held.
5. The `up axis` line of a new project is an ordinary line of the log.
6. The hole's tool is a part row with a body and was counted as a second part.
7. The note of a second save was the same words as the first.
8. The tools opened for the selection before the clicked row was looked at.

## Choices made
- A right click in the view on a selected part keeps the selected faces (the tools are for them). With view.right_menu = list
  the face under the mouse is taken, as before.
- There is no command line `new`; the only one is `ui file.new`. "Never asked" = in a script of `--run` or from a language model. In the command line (F4) `ui <id>` types the letter of its key into the line instead of
  doing it: so in 0.0.118 already, not changed here.
- The file of thrown away work is written only when that work was unsaved, so a later New from a saved or empty project leaves it.
- While "save first" waits for a name, a click elsewhere gives it up and does nothing else.

## Proven / open
- Tests: `saving2_tests.rs`, 11 tests, all pass; keys go through `App::window_key`, letters through `App::typed_letters`.
- Full app run with the final program code: 1185 ok, 1 failed; the failure was a wrong expectation in the new test of the
  short note. After correcting that test only `saving2_tests` was run again (11 of 11), not the whole set.
- Examples: equal to `tools/work/examples-kept.txt`. `bare_numbers`: passes. `dups.py`: no new group of equal bodies.
- Real window (Xvfb 1920 x 1080, `pictures/fix4-*.png`): the eight points and the short note after Save and Ctrl+S.
- Changed tests, because the behaviour asked for changed: `opening_tests` (save first asks a name), `saving_tests` and
  `filedialog/tests` (the words of a save), `params_form_tests` (`ui file.new` by script instead of the key letter).
- Changed in place: `App::key` and `App::press` are now `key_inner` and `press_inner` behind wrappers; `new_project`,
  `open_asking` (now `ask_first`), `save_project`, `replace_answer`, `replace_boxes`, `keep_old`, `opened_in_place`,
  the tree and view branches of the right click, the undo chain.
- Open: not tried on Windows (its file window) or with the GPU painter; a show was not played in the real window; STEP,
  STL and Save part notes are proven by test only; Save picture keeps its old note; New keeps the zoom of before.
