# The parameters of a code as a form (work gen1, fault 32)

## Changes
- Opening or dropping a `.cdc` that declares parameters shows the panel Parameters as a form beside the model; the panel Code stays
  closed. New setting `code.open_shows parameters|code|both` (default parameters). A code without parameters, and a code that ends with
  an error, show the panel Code as before. `--run` scripts and `cad_code` are as before.
- One row per parameter: name, field, under it the comment of its line (cut to the width, whole in the tip). A calculated default shows
  its formula. `true`/`false` is a switch: one click changes it and runs the code.
- A value that is not that of the code has a bar at the left, a bold name and a button that puts it back; one button for all.
- After work by hand the form still lists the parameters and says what a new value does; the change asks once (the same once more runs it).
- The title names the file; the last lines show what the code printed last (three lines at most), or why the last run failed.
- A run that fails no longer leaves its values in the table of the panel: the table shows the project that is there.
- The file of a code is watched while the panel Code OR the form is open (before: the panel Code only).

## Guide
Parameters of a code: open the `.cdc`; type a number or a text into its field and press Enter (Tab enters and goes to the next field);
click a switch; the round arrow of a row puts the value of the code back, "All values as in the code" all of them. The button Code
of the ribbon shows the text.

## Commands
- `param:reset { parameter = "wall" }` : the value of the code counts again for one parameter; `param:reset {}` : for all.
- `param:set` after work by hand on a project that a code made: refused the first time with the question, the same line once more runs
  the code (not in `--run`: there it is refused as before).
- setting `code.open_shows parameters|code|both`.

## Choices made
- The panel Code is closed, not made small: it has no small state, it is 620 px of text beside the model, and the ribbon button Code
  brings it back. Setting `code.open_shows`.
- Description only from the comment on the line of the parameter, never from comment lines above it (they describe the file or a group).
- A calculated default: the field shows the number, the line under it `= params.wall * 4; comment`. Putting back removes the value given
  from outside, so the formula counts again (it does not pin the number).
- The mark: a bar in the highlight colour at the left, the name bold, the round-arrow button the other panels use (`recall`). The settings
  window marks nothing, so there was no mark to copy.
- The switch is the tick box with yes/no, as the flags of the other panels.
- Enter, OK, the middle click, Tab and a click on another field or switch enter what was typed. A click into the view
  leaves it in the field (as in the other panels).
- The question after work by hand: the same change once more (second click, second Enter, the same line again). More work by hand in
  between asks again. A file > New, or another file in place of the project, takes the form away.
- A `param:set` of a `--run` script after hand work is refused as before (no question): scripts are not to change.
- The title is "Parameters: file.cdc"; when that does not fit the 252 px of a panel (from about 12 letters of the name) it is the file
  name alone, so that the name is read.
- The plain Name/Value panel stays for the parameters of a project (`.cdf`); it is untouched.

## Proposal (not built): choices and limits
None of these changes what a `.cdc` of today means.

A. A fixed form at the end of the comment.
   `params.what = "track"  -- what is made [one of: track, link, wheel]`
   `params.pitch = 12      -- from pin to pin of a link, mm [from 11 to 40 step 1]`
   Cost: the language is not touched and old versions run the file. But a comment becomes something that counts: a typo in it is silently
   no limit, an old comment that happens to end like this becomes one, and a value from outside (`--param pitch=5`) is only checked if the
   program reads comments before it runs. The code's own `assert` stays necessary.

B. A second table beside `params`.
   `params.what = "track"`   `choices.what = { "track", "link", "wheel" }`
   `params.pitch = 12`       `limits.pitch = { min = 11, max = 40, step = 1 }`
   Cost: two new names (a code that has a variable `choices` or `limits` must keep winning, so the tables count only while the code never
   sets the name itself). The name of the parameter is written twice. Version 0.0.x of today refuses such a new file.

C. A call that returns the default (recommended).
   `params.what = choose { "track", "link", "wheel" }            -- the first is the default`
   `params.pitch = number { 12, min = 11, max = 40, step = 1 }   -- from pin to pin of a link, mm`
   Cost: two new names of functions (a code's own `choose`/`number` still wins); version of today refuses such a new file. Gain: one line
   per parameter, a value from `--param`, the panel or a language model is refused at the declaration with words the program writes, the
   comment stays free. Formulas go in as before: `number { params.wall * 4, min = 2 }`.

## Log
- settings added: `code.open_shows`; numbers of the window: `panel.param_name_width`, `panel.param_tip_width`.
- commands added: `param:reset` (inner line `param reset [name]`).
