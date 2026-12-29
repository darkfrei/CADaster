# The form of a code's parameters, second round (work "gen2")

## Changes
- A description under a field takes as many lines as it needs, three at most, broken between words; only what is longer ends in "..." and
  the tip has the whole. Rows have their own heights; wheel, scroll bar, Tab, click and tip follow them.
- A file name that does not fit the title stands whole in lines of its own under the title "Parameters".
- While the form is open the message after a run no longer lists the parameters. Panel Code, `--run`, `cad_code` and the line printed for
  `--open` list them as before.
- "code" instead of "script" where a person reads about a `.cdc`.
- The question after work by hand says the truth also without a project file (`--open`): it is lost. One function for form, command and
  panel Code (`hand_work_goes`).
- The two lines of words over the view end before the panel Code too (before, the panel hid their end, here the part that says where the
  work goes); with that panel open the message may take six lines instead of four.
- docs/spec-cdc.md section 5 rewritten.
- (7) The button Parameters of the ribbon (`ui tool.parameters`) shows the form whenever the project was made by a code with parameters; the
  plain table of names and values otherwise. Panel Code has a button "Parameters" too, when the form is not shown. Closing panel Code leaves
  the form as it is.
- (8) A refused value holds nothing: the reason stands under the form, the field shows the model's value, the next click or Tab works.
  The message speaks of the value, not of the file.
- (9) While the question after work by hand stands, nothing in the form moves (the place of the longer note is kept).
- (10) A message of the form goes with Esc or with the next thing done in the form that succeeds. A run started from the form (or "Run
  again") never turns, shifts or zooms the view; only the first run of a file fits it.

## Guide
A long comment of a parameter is shown in up to three lines; rest the mouse on the row to read all of it.

## Commands
Where the button Parameters is: button set "default": tab Structure, group Rows, the arrow of "Properties" -> Parameters; button set
"direct": tab Structure, group Part & Assembly, the list "More" -> Parameters.

No new commands. Settings: none new (`code.open_shows` is on the page Program of the settings window, group `code`; kept over a restart).

## Messages (old -> new)
- `p = 16 (in the script 12)` -> `p = 16 (in the code 12)`
- `! the script has no parameter X` -> `! the code has no parameter X`
- `. Nothing of the script is kept` -> `. Nothing of the code is kept`
- `... that one is kept as project-old.cadaster` -> `... in the place of the project; what was done by hand is not in it
  (project-old.cadaster keeps it).` or `..., and no project file is written in this run: it is lost.`
- code.rs: "a script ..." -> "a code ...", "the scripts run each other in a circle" -> "the codes ...", "N scripts within each other" -> "N codes ...",
  "beside the script" -> "beside the code"
- code_answers.rs: "A script selects nothing" -> "A code selects nothing"; code_show.rs: "a show does not run other scripts" -> "... codes"
- settings texts `code.*` and `files.commands`; numbers of the window `theatre ... of the script` (2) -> "of the show"
- ribbon tips of "Code (.cdc)" and "Run the code again"; code_card.txt (4 places); `project:log` "a question, in scripts" -> "in codes"
- a refused value of the form: `! tracks.cdc was not opened, the open project is as it was: X` -> `! pitch = 5 is not taken, the model is
  as before: X`
- a later run that fails: the same old words -> `! tracks.cdc did not run to its end, the project is as before: X`
- after a later run the message no longer ends in the sentence about the working project / "the project is an ordinary one". That sentence
  tells a person, at the first opening, that the result is an ordinary project that is saved without the code; it stays there.
- new: `not run: the project stays as it is` (Esc on the question); a button label "Parameters" in panel Code

Left on purpose: the space `script:` and words about `--run` scripts and macros (they are scripts), pairs.rs `mode` refusal ("`run` of the
program or a script": the `--run` sense), `__metatable = "script"`, names of functions and comments in the source, the word "script" inside
files (built_with.rs), docs/commands.md (the lead's), section 7 of spec-cdc.md (speaks of shows as "not built": stale, not in the brief).

## Choices made
- A third line that is cut may end inside a word (the existing `lines_most`, no second helper).
- A name without blanks wider than the panel is broken wherever the line is full.
- "While the form is open" is asked when the message is made; `cad_code` closes the form (as before this work), so its message has the list.
- `param:set` sent over MCP `cad_command` while the form is open in the window answers without the list (it is the message of the window).

## Seen and not changed
- Not done (ribbon lists were another worker's): a line "Parameters" in the arrow list of the button Open, beside "Code (.cdc)", would be the
  easiest place to find it.
- After a restart of the program the reopened project.cadaster knows nothing of the code, so there is no form.
- Work by hand outside the form (the eye of a row in the tree) leaves a refusal under the form until Esc or the next good act in the form.
- A third button "Parameters" of panel Code is there only where the panel is at least 380 pixels wide.
- Words of the view beside the panel Code that would get less than 240 pixels of width are covered by the panel, as before this work.
- The scroll bar of the form only shows the place; it cannot be dragged or clicked (as before; wheel and Tab move).
- `cad_code` closes an open form of parameters.

## Proof
Tests: params_form_tests.rs (rows_of_different_heights, the_descriptions_of_the_tracks_stand_whole, the_title_of_a_long_file_name,
the_message_does_not_repeat_the_form, run_again_says_truly_where_the_work_by_hand_goes, what_a_code_shows_is_kept_over_a_restart),
settings_window.rs (what_a_code_shows_is_set_on_the_page_program); points 7-10: the_form_is_not_lost, a_refused_value_leaves_the_form_free,
the_question_moves_nothing_and_a_run_keeps_the_view. Real window under Xvfb at 1200x800 and 1400x1080: pictures/.
