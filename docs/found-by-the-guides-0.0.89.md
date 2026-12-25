# Found while writing the guides (CADaster 0.0.89, run with --run, Linux, off-screen)

(entries are added while the work goes on)

## Faults of the program that a first-time user hits
1. A sketch stays "open" after Extrude, also when hidden. Click a face, type 5, Enter: the number EXTRUDES that sketch instead of moving the face. Line `height of the body: 5_`, then `! refused: the bodies touch only along a line or at a point near (30.0000, 25.0000, 10.0000) ... (step 4 of the part)`. Expected (status of the selected face has an arrow): the face moves 5. Works only after clicking the arrow first.
2. After a face was moved up (top of a plate, +5), `sketch add on 1 face top` still means the OLD level: `extrude height 7 add` -> `! the outline does not lie on a flat face of this part (step 8 of the part)`. (Double click on the face in the window works.)
3. Extrude panel, free sketch: typed height goes back to 0 after a click on Take away / Add. Then Enter: `! the height is 0` or `! at Part.1: refused: the cut takes nothing away: the outline around 50 13 of the sketch lies beside the material` (same parts where a drag of the arrow cuts fine).
4. A second rectangle drawn after an Extrude goes into the SAME sketch; the next Extrude makes parts for all outlines again (a duplicate of the first box lies exactly on it). Nothing warns.
5. After one Extrude of two outlines, a left click in empty space says `nothing selected` but the top line keeps `selected: 2 parts` and both stay orange. Esc clears.
6. View: Ctrl+click on a second face gives `nothing selected` (same part) or replaces the selection (other part); Shift+click adds. GUIDE.txt (0.0.83): "Ctrl + click adds one". Checked only with the script word `ctrl on`; please try with a real keyboard.
7. Hover text of a hole after the plate got thicker still says `cut, depth 10` beside `length 15`.
8. The tool panel (Rectangle, Circle) covers the end of the status line (`selected: ...` is cut off).
9. Long messages in the status line are cut at the right window edge / by the panel (refusals lose their end).

## Documentation
10. docs/commands.md, script words: `shift on|off` and `ctrl on|off` are missing. `key <char>` sends internal codes, not the keyboard letter (`key d` = Revolve, although D is the Chamfer key in settings; Delete is `key u+7f`, `key delete` does something else). Arrow keys by script did not turn the view.
11. `type <text>` does nothing in the number boxes that stand at the mouse while drawing (`key 8; key 0` works).

## Found in the guides open-save-export, vase, fasteners, sheet-metal

12. MOST IMPORTANT. The STL settings cannot be changed in the window. The Settings window has no STL page (the Program
    page lacks the group `stl`, the Vases page has no stl keys). The command line answers `! set stl.chord_mm <value> is a
    word of scripts (--run) only; here the settings window changes it (set stl.chord_mm alone says its value)`. Expected:
    a page in Settings. Only way: edit `settings\settings-modeling.lua`. The older advice in vase.md and vase.ru.md
    (`set stl.edge_mm 2` or Settings > STL) did not work; both are changed.
13. A hollow vase (150 high, wall 2, floor 2) gives 21,418,384 bytes of STL (428366 triangles). `set stl.edge_mm 2` had no
    effect; mesh and vase_mesh "faces" gave 7.1 MB; `chord_mm 0.05` gave 5.8 MB. Expected: far smaller by default.
14. After Standard > Bolt (or Nut) the new part is active but the earlier selection stays. Move and Array then work on the
    OLD selection (`Move: Part.1`). Expected: the new part is selected.
15. After Array the tree regroups the rows; a click where a row stood a moment ago selects `every row on model 2`.
16. Move panel: Enter must be pressed twice (the first applies the number, the second accepts). Esc takes the move back.
17. Open STEP by the button only lists files of the folder import-step: `! no STEP files in the folder import-step beside
    the program: put them there, or drag a file onto the window`. (Linux, typed dialog. Windows dialog not checked.)
18. Extrude cut refusals met: `! at Part.1: refused: the part would fall into separate pieces`; `! at Part.1: refused: near
    (...) a wall of no thickness would be left ...`.
19. With the Vase panel closed, typed digits answer `! extrude: no sketch is open...`; the button Vase closes an open panel.
20. In `--run`, `step file x.step row Part.1` writes the file but prints no answer line (`stl file` does).

## Where the window was not enough, or the guides used a command or a file

- STL settings: a text file (item 12).
- vase.md: the lean colouring (`view.lean`) and `measure lean` were run as command lines; the Lean button was not tried by
  click. "Vase: more" was opened with `ui tool.vase`, not by a click on the small arrow. Some vase pictures (three
  sections, lean) come from command lines.
- open-save-export.md: the STL sizes of the solid vase were measured with script `set` words.
- To save files and change settings inside the work folder, a copy of the 0.0.89 program was run from scratch/app and
  scratch/app2 with the word `files`.

## Not checked

- Windows file dialogs; Ctrl+click and arrow keys on a real keyboard; dragging a STEP file onto the window.
