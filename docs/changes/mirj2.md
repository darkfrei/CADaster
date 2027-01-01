# mirj2: Mirror for several parts at once

## Changes
### Added
- Mirror takes several parts at once: select them (Ctrl + click) and press Mirror, or add and take out parts with Ctrl or Shift + click while the panel is open. The panel says "Parts: 3" and lists them; the ghost shows the images of all. Each part is mirrored about the same plane by itself, parts are never fused with each other. One line in the command log, one undo.
- Before OK the panel says of each part what Join and Replace half would do: one body; does not reach the plane (would be two bodies); on the side that goes (nothing would be left); its own image already (nothing changes); or why it cannot be done.
- Two buttons say what happens to those that would not be one body: "Only those that make one body" (first choice; they stay as they are and the answer names them) or "The others as new parts" (their images become new parts). Remembered (setting `mirror.others`).
- The answer of the command says per part what happened.
### As before
- Mirror of one part: the same lines and the same answers.

## Guide
Several parts: select them in the tree or in the view with Ctrl + click, press Mirror and click the plane. While the panel is open, Ctrl + click on a part takes it in or out; a plain click on a row of the tree takes that part alone. Under the choice the panel names which parts become one body and which do not.
"Only those that make one body" leaves the others as they are. "The others as new parts" gives each of them its mirror image as a part of its own. A part that is its own image already gets nothing either way. New part (the third way) makes an image beside every part.
A flat face that is selected already is taken as the plane only when one part is selected.

## Commands
| Command | What it does |
|---|---|
| `mirror join\|replace row <part> <part> ... about <plane> [keep <x> <y> <z>] [others keep\|new]` | each part by itself about the same plane; one step of the log, one undo. A part that would not be one body with its image stays (`others keep`, left out) or its image becomes a new part (`others new`). Refused when nothing at all would be done |
| `mirror part row <part> <part> ... about <plane>` | a mirror image beside each part |

`face near` with several rows: the flat face nearest to the point on any of them. `apply_tools` is for those of the parts that have live cuts. A part named twice by its places (instances) is done once.
In code: `row:mirror_join { rows = {"A.1", "B.1"}, about = {"plane", plane = "yz"}, others = "new" }`; `row = {"A.1", "B.1"}` says the same, and it is how the program writes it back.
New setting: `mirror.others` (keep, new). No new command word, action or key.
