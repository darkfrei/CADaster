# Map: tool panels

A tool panel is the box at the right edge with OK, Cancel, Help (Extrude, Move, Fillet, Chamfer, Standard parts, Profiles,
Flange, From block). At most one is open. `crates/app/src/panels.rs` holds it and hands everything on to it.

## To add a tool panel
1. **One new file** (pattern: `fillet_panel.rs`; an add-on: a file in its folder), or, for a sibling of a tool that has one,
   its file (`fillet_panel.rs` holds Fillet and Chamfer, a `static` for each), with
   - a struct with the state while it is open;
   - `pub(crate) static PANEL: Panel = Panel { name: "..", .., ..Panel::NONE };` The comments at `struct Panel`
     say what each function is for. Usual: `opens` (its key), `open`, `title`, `tall`, `accept`, `cancel`, `key`,
     `press`, `paint`; an add-on also `owner`;
   - a function that opens it: first `panels::leave(self)` (another panel may show a preview), then what can
     refuse, then `panels::open(self, &PANEL, State { .. })`;
   - access to the state: `self.panel.get::<State>()` and `get_mut`; closing it: `self.panel.shut()`.
2. **One line** in `PANELS` (panels.rs).
3. **Its button**: `r.add(Action::new(id, label, icon, KEY, tip))` in `ribbon_core.rs` or in the add-on's `ribbon.rs`.

Nothing in `App::key`, `press`, `moved`, `wheel`, `frame`. OK, Enter and the middle click call `accept`; Cancel and
Esc call `cancel`; Help and F1 come from `title`; "is the mouse over it" from `tall`. All panels have the same place
and width (`panels::corner`, `panels::WIDE`); draw the ground with `panel_box`, the header with `head_paint`, every field with `field` (plates.rs).

## A tool that only fills in a command: no new file
`forms.rs` is ONE panel for all of them, `forms_core.rs` holds the table `TOOLS`: a tool > its modes (tabs) > its fields. A field
has the word of the command, a label and a kind (`Num`, `Need`, `Pick`, `Flag`, `Text`, `Row`, `Edge`, `Face`, `Space` ...); the panel
writes `<line of the mode> <word> <value> ...` and sends it. An empty field is left out, `Need` must be filled; fields with the same word one after the
other are one value (`center X Y Z`). A click in the view or the tree fills the active field if its kind can take it. A new command, or a new
word of one: a line in the table, plus `r.place(..)` or a line in `default_menu` (ribbon_core.rs) for a new tool.
`window_tests.rs` (`every_mode_of_every_tool...`) runs every mode and fails when the command does not know a word.

Tabs: `forms::mode_tabs`, `tab_at`, `tabs_paint`, used by all panels with modes (Hole, Array, the drawing tools in `drawing.rs`).
Tests of clicks: `App::script`; see `window_tests.rs` for `button`, `tab`, `fill`, `at`.

## Rules
- `cancel` and `leave` write nothing into the log; `accept` sends ONE text command through `App::run`.
- `leave` is called when another panel opens, at an undo and when the add-on is switched off. Without one of its
  own the state is just dropped: a panel with a preview must take the preview back there.
- `key`: return false for Enter and Esc unless they mean something special; false also for keys that belong to
  the program (`x h f` change the view).
- Exceptions: Move is a tool, its state is `App::mv` (`now` asks `move_open`). The libraries share one panel, a new
  library needs no `PANEL`; numbers typed beside it belong to the sketch (`busy`). In Profiles typed digits are the length,
  but not while an outline is drawn (`busy` too); `addons/profiles/panel.rs` is the pattern for an add-on.

## The list of what a pull takes
Under the numbers of Extrude and Sheet (`app_regions.rs`: `take_rows`, `take_press`, `take_paint`): outlines as drawn, runs,
cells, each with a tick. The choice itself lies in the sketch (`doc_regions.rs`, `Doc::choose`), the open run in `App::pui`.

## The lean of single sides
The block between the numbers of Extrude and the list of what is taken (`app_lean.rs`: `lean_tall`, `lean_block_press`, `lean_block_paint`).
`App::pull_fields` are the numbers of the panel itself (their count places the buttons), `pull_fields_all` those and the two of the
chosen side: Tab, typing and Enter go by the second. What is tried lives in `App::pui.lean`; `pull_try` hands it to the sketch
(`Doc::choose_leans`), `Project::preview` on to the part. The model side is `doc_lean.rs`.

## To test it without a window
`cadaster --run "size 1300 800; rect from 0 0 to 40 30; extrude height 20; ui model.fillet; click 1080 205; key 3; key enter; log; shot f.ppm"`
(`key tab`, `key esc`, `key f1`, `key u+e007`; `type` writes a NAME, digits go in with `key`.) `panels_tests.rs` takes the panels from
the registry: every ordered pair, undo, header and double click are tested for a new panel by themselves; what it
needs to show work (a chosen side, a ticked edge) goes into `work` there. A panel that opens in none of the three
`SCENES` needs a scene.
