# Map: kinds of tree rows

A row is a `Node` (project.rs) with a `Kind`: Assembly, Part (a sketch is a Part with `free`), Instance, Array. What a new kind
costs, counted on Array (0.0.68). The compiler finds the places with `match`; those marked (*) it does not.

1. `project.rs`: the variant in `Kind`; `inner` (tests), `list`, the arm `pick` (what `activate` does), `copy` (*: `let way`, the
   kind of the new row, the answer at the end), `instance` (*), `move` (*: what may hold rows), `delete` (*: what else goes).
2. The meaning itself in ONE file beside project.rs (arrays: `repeats.rs`): its struct, its command, what `apply` makes sure of
   after every line (`sync_arrays`), what `settle` puts in place (`place_members`).
3. A command of its own: `Form` and the canonical line (called from `pairs::normalize`), an arm in `apply_line`,
   `project_held.rs` (*: `waits` and `lose`: is the number of new rows known when the line is refused), `protect.rs` (*: does it change a part).
4. `paint.rs`: `tree_icon` and the text of the row. `icons_set.txt` and `icons_roles.txt`: the picture `tree.<kind>`.
5. `app.rs`: the right-click menu of the row (lines of up to 29 letters) and what its lines do; `save` (*: a row with rows in it).
6. `stepasm.rs` (export as an assembly), `filedialog.rs` (*: has it a body).
7. Labels: whoever keeps the NAME of a row must hear of `rename` (*: the arm `rename`; arrays: `arrays_renamed`).
8. A panel: see MAP-panels.md (one file, one line in PANELS, one button).

Nothing to do in: `tables.rs`, `stl.rs`, `cut_negatives`, picking, colours. They walk the rows and ask `owner`, `placed`, `pose_of`.
