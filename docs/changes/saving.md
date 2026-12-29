# Saving as a person expects it; the view after arrow keys; marks that stay (work "fix3")

## Changes
- Ctrl+S saves the PROJECT: to its file at once; a project that has no file asks for a name (the dialog of Save as).
  One function, `App::save_by_key`, called in one line of keys_window.rs (`App::window_key`); main.rs lets Ctrl+S pass
  while text is typed.
  Before, Ctrl was not looked at and Ctrl+S was the plain key S (Save STEP). The key S alone stays Save STEP.
- New button "Save" in the tab File, before "Save as", both button sets (picture `file.save`, which was drawn but unused).
  A ribbon file written by an earlier start gets it at the END of the group, after "Save as" (the rule of ribbon files).
- Save as holds the name of the project, marked: the first typed letter takes its place, Backspace takes one letter.
  A file that is there is replaced only after a question that names it (buttons Replace (Enter) / Cancel (Esc));
  Cancel goes back to the name. The answer ends in "replaced the file that was there".
- Save STEP (button, key S, menu of the tree) asks for a name before it writes. Proposed: the name of the project when
  the row is the only part with a body (or the whole project), else the name of the row. Same question before a replace.
- `save file`, `step file`, `stepall file`, `cad_save_step`: no question, as before; the answer says when a file was replaced.
- The title of the window is "CADaster <version> - <name> *" (star: unsaved work; "new project *" without a name), and
  the head of the tree says the name and the star beside "Project".
- What the project is saved as (name, file, unsaved or not) is there after a restart: `work/project-saved.txt`, taken
  only while `project.cadaster` is byte for byte the one written with it.
- A file from the folder examples, or code, is never what Save writes to: Save asks, with its name proposed.
- Arrow keys draw the picture anew (main.rs asked for a redraw only for keys that had an action).
- What Measure drew goes when the tool is left or its panel is closed. The mark and label under the mouse go when a
  command changes the model, until the mouse moves.
- A sketch that a part was pulled from is not drawn among the bodies, unless it is drawn in, pulled or selected in the
  tree; `show row <sketch>` draws it again; a copy of the sketch is drawn. `view.show_sketches off` hides all, as before.
- A sketch begun on a flat face (double click, key O, menu of the face, tool New sketch) turns the view straight to the
  face, the face in the middle, the zoom as it was; it glides by view.glide_seconds.

## Guide
- Ctrl+S or File > Save. File > Save as for another name.
- A star in the title and at the head of the tree: there is work that is in no file yet.
- Save STEP asks for the name.

## Commands
No new command words and no new settings. `ui file.save` is the button.
`show row <sketch>` also draws a sketch that a pull had used.

## Why each fault was there
1. Keys are read by their place, Ctrl was looked at for Ctrl+C and Ctrl+V only: Ctrl+S was S.
2. The field was opened empty each time; files were written without a look whether they were there.
3. Nothing kept what had been saved.
4. main.rs turned the view and asked for a new picture only when the key also had an action; arrows have none.
5. `measured` was cleared only by `forget`; the hover mark only by a move of the mouse; the pull keeps a copy of the
   outline, so nothing knew that a sketch had been used.
6. Only the new-sketch ways with a plane turned the view (`sketch_faced`); `step_on_face` and `sketch_on_face` did not.

## Choices made
- "Used" is kept in the eye of the folder "Sketches" of the SKETCH row (`Node::folder`), which a sketch row had no use
  for: no new field, so the form of full files stays (inner.rs), and undo and a replay get it right.
  A full file written before this work has no mark: its sketches are drawn until it is built from its commands.
- Only a pull marks a sketch (extrude, make, revolve, helix, sheet, cone cut); loft and sweep do not.
- Save part and Save STL still replace without a question (not asked for).

## Proven / open
- Tests in saving_tests.rs (12); all app tests 1146 passed, 0 failed (run before a last change of two sentences of the
  replace question); bare_numbers 2 passed; examples equal to tools/work/examples-kept.txt.
- Old tests changed, because the asked behaviour differs: objects_tests (sketch drawn after a pull: now `show row`
  first, or `!drawn`), ribbon/tests.rs (11 -> 12 buttons), ribbon/sets_tests.rs ("Save" in the pinned list).
- Real window (Xvfb, 1920x1080, soft painter): pictures/after-*.png.
- Open: the GPU painter was not run; the eye of a used sketch in the tree still looks "shown" (two clicks draw it);
  Save part and Save STL replace without a question.
