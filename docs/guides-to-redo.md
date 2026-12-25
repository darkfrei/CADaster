# Guides to redo for 0.0.91

The guides under guides/ show 0.0.89 and were not edited. All pictures are 0.0.89; those listed here now show something untrue.

## All guides
- A right click on a part or a face opens the menu of TOOLS (buttons with icons). The old words stand under "More ...".
- The status lines wrap, the height text is now "size a x b x c mm", and no Rectangle panel is open unasked.
- A tool that has cut (negative body, `cut` tool) is hidden.

## first-steps.md
- Step 8 and picture 09-menu.png: the right click shows Scissors, Move / Place, Hide, Properties, More; if something else is
  selected, the tools are for that.

## first-part.md
- Pictures after an Extrude: the sketch is closed (it no longer says `open` in the tree).

## change-a-part.md
- "Do not skip step 2" and the troubleshooting line "you skipped step 2. The number extruded the old sketch" are untrue:
  click a flat face, type 5, Enter moves the face.

## select.md
- Ctrl+click in the view adds a face one by one, like Shift (say so in step 5). Ctrl+click on an empty place keeps the selection.
- A right click keeps the selection and offers tools for it.

## several-parts.md
- Step 2, picture 02-instance.png: right click Part.1 > More ... > Instance.
- Step 8: Make own is a button of the menu (part selected in the tree) or under More (a face selected).
- Troubleshooting `! the height is 0 ... Add and Take away can set the typed height back`: fixed, remove.

## fasteners.md
- Step 2 ("Do not skip this: the plate is still selected") and the troubleshooting line `Move: Part.1`: a new bolt or nut is
  selected by itself.
- Pictures 03 to 07: the selection differs.

## open-save-export.md
- Whole section "A smaller STL", its table and the line about `word of scripts`: the settings are now
  `stl.deviation_mm` and `stl.angle_deg`, in File > Settings > page STL and in the command line of the window
  (`set stl.deviation_mm 0.3`). Sizes must be measured again.
- Save STL answers with the size of the file.

## vase.md, vase.ru.md
- Step 5: "Change vase" is a button of the right click menu.
- The STL size (6 MB with chord_mm 0.05) and the settings named: see above; a hollow twisted vase 160 high is now 3.7 to 4.4 MB
  by default.
- "Known limits (0.0.89)": check again (the inner lean is now named; a cut that opens the wall warns).

## sheet-metal.md
- No step found that became untrue; pictures not compared one by one.
