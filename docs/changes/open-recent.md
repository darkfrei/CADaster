# A start without the project of the last time, and Open that shows what was open before (work "open2")

## Changes
- The program starts with a new, empty project (setting `files.start_with = empty`). Work of the last session that is in no
  file is moved to `work/unsaved/` and is the first line of File > Open, with its time, name, kind and picture. A project that
  is in its file becomes `work/project-old.cadaster`. A file given at the start opens as before. A restart after an update and
  `--mcp` without a window go on with the working project.
- When that line goes away: the person opens it (it is the working project again, with its name, file and star; left unsaved,
  it is a line again at the next start), or takes it out with its cross or a right click (the file stays, ending `.removed`).
  It never goes by itself and no newer work replaces it: every session with unsaved work has its own line.
- File > Open (the arrow list of the button, and the button where files.dialog = typed) is a list of cards: the files opened or
  saved lately, the newest first, each with the picture of its kind, a small picture of its contents, its name, kind, folder and
  how long ago; under the mouse the picture stands larger beside the list. Below: `Other file ...` (the file window, or the plain
  list of all projects), the other lines of the menu of Open (Code, Parameters, Run the code again), the examples.
- A click opens by the rules of Open (the question for unsaved work); a STEP file is read, a saved part is inserted. A file that
  is gone is pale, a click says so and takes the line out.

## Guide
- CADaster starts empty. What you did not save is the first line of File > Open.
- File > Open shows what you had open: click a picture. The small cross or a right click takes a line out; the file stays.
- To start where you stopped, as before: `set files.start_with last`.

## Commands
- `set files.start_with empty|last` (default empty). Example: `set files.start_with last`
- `set files.recent_count <0..100>` (default 12). Example: `set files.recent_count 20`
- Numbers of the window: `menu.card_width` 480, `menu.card_row` 84, `menu.card_picture` 72, `menu.card_big` 256.
- No new command words or keys. The pictures follow `files.preview_size` (0: none, the kind alone is shown).
- Kept by the program in `work`: `recent.txt`, `recent/*.png`, `unsaved/`, `project-look.png`, `project-look.txt`.

## Why it was as it was
- Every start read `work/project.cadaster`, whatever it held, so a lesson ended in the project of another day.
- Open listed the folders projects and examples by name; nothing remembered what had been used or what it looked like.

## Choices made
- The pictures are made by the picture renderer (a .cdg gives its own). A sketch alone is drawn as dark lines on white.
- Times are said as "5 min ago": the program knows no time zone.
- The stage of a show and runs that keep nothing (`--run`, `--open`) neither add to the list nor show it: there the button shows
  the plain list of files, as before. A show file that is played is not listed. STL files and exported pictures are not listed.
- "the project before the last New or Open" is a line of the list like the others, at the time it was written.
- The first start of this version has an empty list but for the file the last project was saved in; older files are under
  `Other file ...`.

## Proven / open
Proven:
- `recent::` tests, 6 of 6 (`crates/app/src/recent_tests.rs`).
- Tests picked by words (recent, opening, saving, keeping, safe_tests, home_copy, filedialog, start, building, show, part_file,
  settings, gui_numbers, formats, picture, dropdown, right_menu, deleting, fullfile, cards): 222 of 222. Run before the last
  change (redrawing the list under a moving mouse), after which `recent::` was run again.
- The examples give the same as `tools/work/examples-kept.txt`.
- Real window, Xvfb 1920x1080, processor painter: `pictures/open2-1` to `open2-8` (empty start; the list with seven cards of six
  kinds; a gone file; the larger picture under the mouse; a click that opens; the work of an earlier session opened, with its
  star; the arrow list with the Code and Parameters lines; a right click that removed a line).

Open, not checked:
- No full test run of this work.
- Windows (also the system's file window behind the button with `files.dialog = system`), the graphics card painter.
- A real show played in the window; two windows with `app.one_window = off` (a second start moves the working file of the first).
- How long the pictures take for a large project; `files.preview_look = view`.
- In the real window an opened file kept the camera of before, so a part was partly outside the view. Not looked into.
