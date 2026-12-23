# Map: kinds of tree rows

A row is a `Node` (project.rs) with a `Kind`: Assembly, Part (a sketch is a Part with `free`), Instance, Array, Sharer (0.0.75). What a new kind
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

## Body, part, instance (0.0.75, parts.rs)

- The BODY is the `Doc`. It lies in ONE row, a `Kind::Part`; `Kind::Sharer(row)` is a row that is a part of its own (or the same bolt
  once more) whose body lies in that row; `Kind::Instance(row)` was made with `instance` and has no part of its own.
- `owner(i)`: the row with the Doc (never a Sharer). `leader(i)`: the row that says which part it is (an Instance: its row). `doc_at(i)`:
  the Doc of any row. `is_place(i)`: a row that stands for a part. Never write `Kind::Part(d) = &nodes[i].kind` to read the body of a
  row: a Sharer has none there. Only code that CHANGES bodies walks `Kind::Part` (settle, hand_tools, cut_negatives: once per body).
- The PART is an `Item` in `Project::items` (number, body number, `Words`: material, density, strength, coating, article, colour);
  `Node::item` is its number, 0 for rows without one. Read words with `words_of(i)`, never keep them in the Doc.
- `sync_items` (after every line) gives numbers, lays equal parts together, drops unused ones. A new row needs nothing; a row with words
  of its own: push the node, then `give_words(row, words)`. A copy of a Doc must get `body: None`.
- A row that goes away or changes its model: `hand_over` gives its body to the next Sharer; `stuck` says when that is not possible
  (`Doc::combined` stands in space where the carrier stands).
- Old lines: `loosen` gives a bolt a body of its own before a line of an older file changes it.

## What the tree shows (0.0.75, tree_view.rs)

`Project::tree` is the rows alone (`list`, tests). `App::rows` is what is DRAWN and clicked: `Line { depth, row, what }` with `What::Row`,
`Sketches`, `Folder(number of the part or body)`, `Body`. A folder is worked out every time, nothing is stored but whether it is folded
(`App::tree_open`, by name). Its rows: `folder_rows`; what a click on a line means: `rows_of_line`. Menu: `On::Rows`. A new kind of row
that shows a part needs `group_of` (which folder) and `stands` (how many it counts for).

## Where the next steps attach

- Pre-drawings, bend radius and K per material: `Words` is kept per part; what depends on the material goes beside it, not into the Doc.
- The execution in STEP by name: stepasm.rs, the one place that writes a product per part (`p.leader(c)`, the name after `step_text`).
- Recognition on import: `key_of` and `Doc::model` / `holder_of`: a read body that is a library model gets the model text and shares.
- The bolted joint as a ghost object: a new Kind; `places_of_item` is what the parts list counts, `tool_rows` what it leaves out.
- Length of a bolt chosen by itself: `App::long_as_before` (replace) and `library::window_defaults` are where a missing length is filled in.
- Assemblies in several materials: `part_row` (parts.rs) refuses an assembly today.
- Folders of the library by kind: `Norma` (library.rs) already ties an item to its norm and its file.
