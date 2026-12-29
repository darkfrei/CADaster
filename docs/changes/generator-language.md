# The language of generators: choose, number, lookup, column, rows_of (work "gen3")

## Changes
- `params.x = choose { ... }` (list; `default =`, `other = true`) and `params.x = number { d, min =, max =, step =, whole = }`; refused
  at the declaration with words of the program.
- `lookup(rows, field, value [, "nearest"|"at least"|"at most"])`, `column(rows, field)`, `rows_of(name [, table])`.
- The form of the parameters: a list to pick from (with `other` a field with a button), limits under the field, a value outside is
  refused without running the code.
- The answer of `cad_code` lists the values the parameters take; its tool description and the card say so.
- examples/generators: tracks.cdc uses the new words, same volumes (bricks is rebuilt by another work: left as it was).

## Done and proven, point by point (brief)
1. `choose`: done; tests a_list_gives_its_first_value_or_the_default_and_takes_only_its_own, a_list_that_is_written_wrong.
2. `number`: done; tests the_limits_of_a_number, limits_that_are_written_wrong.
3. Form: done; test the_form_shows_lists_and_limits; tried in the real window (pictures/gen3-*.png).
4. `lookup`, `column`, `rows_of`: done; tests a_lookup_in_rows_and_the_column_of_a_field,
   the_rows_of_the_tables_of_the_add_ons_and_of_a_file_beside. rows_of not tried in the real window.
5. tracks only (lead change): done; test the_tracks_declare_their_list_and_limits; volumes of four sets of values unchanged.
6. spec, card, cad_code: done; test a_language_model_is_told_the_values.

All app tests with the ignored ones: 1152 passed (1143 + 9). tools/exloop.sh: equal to tools/work/examples-kept.txt.

## Guide
A parameter with a list: click the field (or the arrow beside it, when another text may be typed) and pick. Small words under a number
field ("11 to 40, step 1") are its limits.

## Commands
No new command words, settings keys of the program or keys. The list keeps its place under `windows.param_pick` (as every list).

## Choices made
- "One of these or another text": `other = true` in the list (the brief's example). Only a TEXT is "another"; a number that is not in the
  list is refused.
- Name of the function for tables: `rows_of(name)` (reads `local rows = rows_of("pins")`; `rows` stays free for the variable, `table`
  is a space and a library of Lua).
- `step` is enforced, not a hint (a shown limit that does not hold would mislead a model). Counted from min, else from the default.
- min and max belong to the range; "above 0" stays an assert of the code.
- tracks: pitch and width got only `min` (there is no upper limit today, and any value from 11 was taken), no step (12.5 worked).
- The form checks the limits itself (same words) and does not run the code; `param:set` as a command runs the code and is refused at
  the declaration, behind "... is not taken, the model is as before: file: line N:".
- A list of more than 12 values is shortened in a refusal; a model gets the whole list in the answer of a run that succeeded.
- Lists keep their place like the other lists of panels (popup_open).

## Open / not done
- Nothing tried on Windows. Profiles not tried in the real window. A test must type letters with App::text (as the window
  does): App::key with a letter runs the button of that letter.
- A table file read by rows_of is not watched: a change of it alone does not run the code again.
- The comment of a parameter written over several lines is taken from the line of its name only.

## For the bricks generator
Ready to paste; tried by hand on a scratch copy of the old bricks.cdc OUTSIDE examples/ (scratch/bricks-words/bricks.cdc): it ran
(`--open --run "list"` for four sets of values: volumes the same as before; in the real window the list was opened and `brick 1x3`
typed into the field). The list takes the fixed values and, with `other = true`, any other size as typed ("brick 2x4", "plate 1x6").

    params.what = choose {   -- what to make: "all", "cart", or one kind with its size, also one that is not listed: "plate 1x6"
      "all", "cart",
      "brick 1x1", "brick 1x2", "brick 1x4", "brick 2x2", "brick 2x4", "brick 2x6", "plate 1x2", "plate 2x2", "plate 2x4", "plate 4x4",
      "tile 2x2", "slope 2x2", "slope 2x3", "round 1x1", "round 2x2", "arch 1x4", "corner", "beam 1x4", "axle", "wheel",
      other = true }
    params.hole_top = choose { "flat", "round" }   -- level holes and the arch: "flat" prints without supports, "round" is a true circle

- A generator with fewer fixed values just shortens the list; another default than the first: `default = "brick 2x4"` in the braces.
- The comment of a parameter stands on the line of its name (that is the line the form reads).
- The code still judges a typed size itself (`error(...)`); the old `need(p.hole_top == ...)` is not needed.
- Limits as tried there: `number { 1.2, min = params.nozzle / 2 }` (corner_r, inner_r, foot_r), `number { 3.2, min = 0.8 }` (roof),
  `number { 0.4, min = 0.05 }` (bed and top chamfer), `number { 0, min = 0 }` (trap_width). "Above 0" and "less than X" stay checks
  of the code.
