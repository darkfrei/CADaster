# Lines at an angle and lines that touch (work "sk4")

## Changes
### Added
- The tool Line has four more ways, each draws one line that stands alone (tabs of its panel; lines in the corner list of its button, each with a
  picture of its own; buttons of the set direct too):
  - **At angle**: a point, then the angle. It ends at a typed length, at the foot of a click, or exactly on the piece the mouse is near:
    "ends on line 3" stands beside the mouse. By command: `line from 0 0 angle 30 length 40`, `line from 0 0 angle 30 onto line 3`.
  - **Touch, angle**: a line that touches a circle or an arc, at a typed angle or parallel to a line that is clicked, on the side of the mouse.
    By command: `line touching circle 2 angle 30 length 40 near 50 20`.
  - **Touch, from point**: from a point to where it touches a circle or an arc. By command: `line from 0 0 touching circle 2 near 20 5`.
  - **Touch two**: touches two circles or arcs, from the one to the other. By command: `line touching circle 2 circle 5 near 10 20 60 25`.
- A typed angle is exact and stays so whatever says where the line ends. An arc is touched on the arc itself, never on the rest of its circle.

## Guide
**A line at an angle.** Press the small arrow at the button Line and take Line at an angle (or the tab At angle in the panel). Click where the
line begins, type the angle (0 is to the right, 90 up). Then press Tab and type the length and Enter, or click: the angle stays, the line ends beside
the click. When the mouse is near another line, a circle, an arc or a helper line which the line meets, it ends exactly there and the word beside
the mouse says on what. Hold Shift and nothing is caught.

**A line that touches a circle.** Three ways. At an angle: click the circle, type the angle, or click a straight line the new one shall be parallel
to; the line lies on the side of the mouse and runs to where the mouse is; it ends as above. From a point: click the point, then the circle near
the place it shall touch. Two circles: click each near the place it shall touch. A circle, an arc or a line that was picked before is taken at once.
The line is an ordinary line afterwards: when the circle is moved, the line stays where it is.

After a line the way stays on, the next click begins a new one. Enter or Esc lets go of a line that is begun, L goes back to Line.

(The paragraph "A line that touches a circle" of the guide of 0.0.102, with a helper line and a parallel, is not needed any more.)

## Commands
Under "Sketch":

| Command | What it does |
|---|---|
| `line from <x> <y> angle <deg> length <mm>` | one line from a point at an angle, counter-clockwise from the x of the sketch |
| `line from <x> <y> angle <deg> to <x> <y>` | the same; it ends at the foot of that point on it |
| `line from <x> <y> angle <deg> onto line\|circle\|helper <n> [near <x> <y>]` | the same; it ends exactly where it meets that piece (an arc is a `line`): the first place, or the one nearest to `near` |
| `line touching circle\|line <n> angle <deg> length <mm> near <x> <y>` | touches the circle or the arc and begins there; `near` is a point beside the one of the two lines that is meant, on the side it runs to |
| `line touching circle\|line <n> parallel line\|helper <n> ...` | the same, parallel to a line instead of an angle |
| `... to <x> <y>`, `... onto line\|circle\|helper <n> [near <x> <y>]` | the other two ends, as above; `to` says the side as well |
| `line from <x> <y> touching circle\|line <n> [near <x> <y>]` | from a point to where it touches; `near`: which of the two places |
| `line touching circle\|line <n> circle\|line <n> [near <x> <y> <x> <y>]` | touches both, from the first to the second; `near`: a point for each |

All take `aux` or `center` at the end. `near` may be left out only when one line fits; else the refusal lists the places. Nothing ties the line to
what it touches.

In the form space:verb: `sketch:line { from = {0, 0}, angle = 30, length = 40 }`, `sketch:line { from = {0, 0}, angle = 30, onto = {"line", id = 3} }`,
`sketch:line { touching = {"circle", id = 2}, angle = 30, length = 40, near = {{50, 20}} }`,
`sketch:line { from = {0, 0}, touching = {"circle", id = 2}, near = {{20, 5}} }`,
`sketch:line { touching = {{"circle", id = 2}, {"circle", id = 5}}, near = {{10, 20}, {60, 25}} }`; `parallel = {"line", id = 3}` instead of `angle`.

Buttons: `ui sketch.line_angle`, `ui sketch.line_touch_angle`, `ui sketch.line_touch_point`, `ui sketch.line_touch_two`. No new setting, no new key.

## Notes (for the lead, not for the merge)
- One word, `line`, and no new verb: these are lines, and the owner wanted ONE Line tool. `touching` stands for the thing that is touched, `onto` for the piece
  a line ends on, `parallel` for the line that gives the angle, `near` as elsewhere (edges near, faces near). An arc is `line <n>`: that is its number everywhere.
- The inner line is `touchline ...` (doc.rs); the log keeps `line ...` with what was asked, not the worked-out ends. The answer says the ends.
- What the window shows is `App::touch_now`: the words and the line they mean, from the same function the command uses.
- `near` is needed for a line that touches at an angle with a length (two lines, two ways each).
- Angle is the first field that takes a number in these ways (Length second by Tab); on the screen the rows stand in the usual order.
- "ends on helper 1", not "helper line 1": the words "helper line" shall not stand beside the mouse.
- Of an arc, when the nearer touching place lies beside the arc and the other one on it, the other one is made and the answer says so; when none lies on it: refused.
- A set of buttons the person has CHANGED keeps its own lists; the new lines come there with `ribbon reset <set>` (as every new line of a list; an unchanged file is renewed by itself).
- Proven: tests `touch_*` (touching_tests.rs), two rows in verbs_tests.rs, all app tests (1108 pass; the known one about Fit / Fit all is settled in the main tree), the examples
  equal, by hand through --run, pictures in pictures/. Open: nothing of the brief; not driven in a real window under Xvfb.
- verbs_table.rs has a small table UNLESS: names that must be there unless another one is (`to` of sketch:line, unless length, onto or touching).
