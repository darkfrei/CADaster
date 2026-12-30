# The menu "More ..." is a real context menu (work "menu2")

## The table of lines (written before the code)

"Face", "Part", "Empty" = shown under More (or, for empty space, in the menu itself) for that thing. "Button" = a button of the
menu of tools above already does it, so the line is not repeated. An edge is neither: see under the table.

| line of the old menu | stood in the menu of | goes to |
|---|---|---|
| Change step N | face, part | Face and Part: inside the ONE line "History"; on a face the step that made it is first and marked |
| Change vase | face, part | Button "Change vase" (whole part); on a face: inside "History" |
| Change gear | face, part | inside "History" (Face and Part) |
| Add (material here) | face | Button "Sketch on it"; Face when that button is absent |
| Cut (material here) | face | Face |
| Cone cut (only where cones are built) | face | Face |
| New part (on this face) | face | Face |
| Hole | face | Face |
| Thread / No thread | face | Face |
| Axis section | face | Face |
| Flange (on a side) | face, part | Face and Part (it speaks of a side of the sheet, and of the sheet) |
| Flat pattern | face, part | Part |
| Move | face, part, sketch, ... | Button "Move / Place" (part); not on a face (it moves the whole part) |
| Copy (all its kinds) | face, part | Part |
| Make own | face, instance | Button "Make own" |
| Instance | face, part | Part |
| Activate | face, part | Part |
| Hide | face, part | Button "Hide" |
| Show (a hidden row) | part | Part (the button only hides) |
| Array ..., Array again, Change array, Apart, Skip | face, part, array | Part |
| Make negative of, End negative | face, part | Part |
| Apply cuts | face, part | Button "Apply cuts"; Part where the button is absent |
| Fix, Fix off, Join, Join off | face, part | Part |
| Save STL, STL as it stands | face, part | Part: inside the ONE line "Export" |
| Save STEP (of this part) | face, part | Part: inside "Export" |
| Delete face(s) | face | Button "Cut" |
| Delete (part, assembly, instance) | face, part | Button "Cut" (whole part); not on a face |
| Delete (the first one stays) | array | Part (it is not what the button does) |
| Rename | part | Part |
| New part here, New assembly here, Copy (instances / own parts) | assembly | Part |
| Make a part | mesh | Button "Make a part" |
| Section (mesh) | mesh | Part |
| New sketch XY / XZ / YZ, New part, New assembly | the row "Project" | Empty (and the row "Project") |
| Save STEP / Save STL of the whole project | the row "Project" | Empty: inside "Export" |

Not under More (they have no tools menu and stay menus of their own, now with pictures): the menu of a sketch row (Open, Move
out, Section here / off, Flip section, Move, Copy, Rename, Hide, Delete), of pieces of the open sketch, of a folder line of the
tree (Hide / Show, Fold, Remove).

A row of the tree gives the lines of the part, also while a face of that part is selected (the selection stays as it is, so the
buttons above are still the ones for the face).

An edge: none of the old lines acts on an edge. Its More holds only "History" (of its part).

A right click on empty space in the view opened no menu before; it now opens the lines of "Empty".

## Changes
### Changed
- "More ..." of the right click is a context menu: only the lines that fit what was clicked, a picture on every line, rows as
  high as the buttons above. The steps of the history are one line "History" (each step says what it is, the one that made the
  clicked face is first and marked); the ways of saving are one line "Export".
- No menu of a right click leaves the window: it opens downward, else upward; one higher than the window scrolls by the wheel
  and shows an arrow where there is more. A list beside opens to the right, else to the left. This holds with
  `view.right_menu list` too.
- A right click on empty space opens what belongs to the project.
- A row of the tree gives the lines of the part under More, also while a face of that part is selected.

## Guide
**The right click.** The buttons are the tools for what is selected; "More ..." holds the other lines for the same thing. On a
face: History, Cut, Cone cut, New part, Hole (and what else speaks of this face). On a part (its row in the tree, or the part
selected as a whole): History, Activate, Copy, Instance, Array, Rename, Export ... On empty space: a sketch on XY, XZ or YZ, a
new part or assembly, Export. A click on "History" or "Export" opens its lines beside the menu.

## Commands
No new command, setting, key or number of the window.
