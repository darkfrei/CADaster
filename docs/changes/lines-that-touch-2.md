# The new ways of Line, as a person met them in the real window (work "sk5")

## Changes
### Fixed
- Touching at an angle: once a clicked line gives the angle, the field Angle shows it (as "-170.41 =") and the cursor stands in Length.
- At angle and Touching at an angle: Enter behind the angle alone goes on to Length and makes nothing.
- While a way waits for a circle or an arc, a circle or arc under the mouse wins over a straight line, or the end of one, that lies there too.
- The words over the view end before the panel of a drawing tool and break into lines; a refusal of a line way goes with the next step that succeeds;
  the note "Line, more: ..." of an arrow list goes when a line of the list is taken.
- A typed angle is answered as it was typed (250, not -110). An arc is called "arc 3" on the screen and in answers of lines that touch.
- A letter with Ctrl held no longer does what the plain letter does (Ctrl+Y started the Polygon).
### Changed
- A line or an arc that would lie exactly on one of the sketch is not made ("this line is there already (line 3)"), by click and by command.
- The names of the ways: At angle; Touching, angle; Touching, from point; Touching two (arrow list and tab). The panel's head says the way. In
  these ways only the button Back stands there.
- Ctrl+Y, and Ctrl+Shift with the key of Undo, say "there is no redo yet".

## Guide
**A line at an angle.** Press the small arrow at the button Line and take At angle (or the tab At angle). Click where the line begins and type the
angle (0 is to the right, 90 up). Enter or Tab goes on to the length: type it and press Enter, or click. Near another line, circle, arc or helper
line the line ends exactly there. Hold Shift and nothing is caught.

**A line that touches a circle.** Three ways. Touching, angle: click the circle, type the angle, or click a straight line the new one shall be
parallel to (then the cursor stands in Length). Touching, from point: click the point, then the circle near the place it shall touch. Touching two:
click each circle near that place.

A line that is there already (same ends, same kind) is not made a second time. With Ctrl held a letter does nothing, but Ctrl with the key of Undo
takes back and Ctrl+C, Ctrl+V copy and paste. There is no redo yet.

## Commands
- `line`, `chain`, `poly`: refused when one of the pieces lies exactly on a line or arc of the sketch of the same kind (real, auxiliary, centre):
  `this line is there already (line 3)` / `this arc is there already (arc 3)`; two pieces of one command on each other:
  `two of its pieces lie on each other: each line is written once`. The command makes nothing then. Files that are read and Undo take their lines as
  they stand.
- `line ... touching arc 3`, `line ... onto arc 3`, and `touching = {"arc", id = 3}`, `onto = {"arc", id = 3}`: the same as `line 3`; refused
  `there is no arc 3 (line 3 is not an arc)` when it is none.
- The answer of `line ... angle <deg>` says the angle as typed; the way back (a touching line runs to the side of `near`) 0 to 360 for a typed angle
  of 0 or more.

## Notes (for the lead, not for the merge)

### Why each fault was, and how it is proven
1. The field was "the first one" whatever was known. Now `touch_first_field` (touching.rs). Test `touch_window_a_clicked_line_gives_...`.
2. Enter took the shape as soon as anything was typed. Now `touch_to_length`. The panel says "Enter: length" in that state, "Enter: let go" else. A
   second Enter with the length still empty also stays (nothing made, the angle kept); Esc drops the angle, Esc again lets go.
3. Nothing looked. `line_twins.rs`: `Project::draw_once` (by command, all or nothing), `App::chain_twin` (the click of a chain is refused, the chain
   stays). CHOSEN: "the same" also means the same kind, so a real line over a centre or auxiliary line is allowed.
4. `round_under` asked only what `pick_sketch` picked. Now falls back to the nearest circle or arc within sketch.pick_pixels.
5. The room of the words was cut only for tool panels, not for the tabs of a drawing tool (`right_taken`, drawing.rs; it also counts for Rectangle
   and Circle). Script runs take the note away while a command runs, so the test for the stale red note moves the mouse by `App::moved`.
6. `said_angle`, `told` (doc_touching.rs). Titles and names: `touch_title`.
7. The window sent the plain letter whatever Ctrl said. `ctrl_keys.rs`; test over every key of the settings and A to Z.

### What a redo would need
Undo replays the log without its last entry (project.rs). A redo needs a stack of the entries taken off (with `hands.said` and the parameter sets
taken back with them), applied again as a reading does (`replaying`), emptied by every new command; the parameter Undo (`undo_params`) and code
projects need the same for their own steps; then the button Redo (ribbon_direct.rs, "soon") and a key `keys.redo`.

### Numbers beside lines and circles (question for the owner)
A switch of the sketch that writes "3" / "arc 3" / "0" at the middle of each piece (as the sizes are written). Small: one paint pass and one
setting; the work is keeping them clear of the sizes.

### Open
- A chain whose end command is refused is lost: only possible when the auxiliary mode is switched in the middle of a chain so that a piece then
  lies on an auxiliary line (the clicks check the mode of their moment).
- Selection words and the words at the mouse say "arc 3"; `delete`, measure and the face words still say `line 3` for an arc.
