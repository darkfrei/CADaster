## Changes
### Added
- Mirror in a sketch takes several mirror lines at once: button "Several lines" in its panel (or Ctrl on the first line), then Enter or OK. By command: `about` once for each line.
### Changed
- Mirror in a sketch never makes a double: an image that lies on a piece that is there already is left out, also with one line; the answer counts made and left out.

## Guide
MIRROR ABOUT SEVERAL LINES (sketch)
Pick the pieces, then Mirror, then click the mirror line: as before, one click makes the copies.
For more than one mirror line press "Several lines" in the panel (or hold Ctrl for the first line),
click the lines one after the other (a second click lets one go), then Enter or OK.
Two lines square to each other give four places: a quarter of a symmetric drawing becomes the whole.
Lines at 180/n degrees (n up to 12) through one point give all their places. Parallel lines and lines
at other angles give the images by the first, by the second and by both, and the answer says so.
No doubles: a copy that would lie on a line, arc, circle or helper line that is there already is not
made. The answer says how many were made and how many were left out.

## Commands
| Command | What it does |
|---|---|
| `mirrorpiece line <n> ... circle <n> ... helper <n> ... about line <n>\|helper <n> [about ...]` | mirror images of these pieces, nothing ties them; several `about`: all places of these mirrors (through one point at multiples of 180/n degrees, n up to 12; two other lines: by A, by B, by both; three or more others: refused); no image where the same piece already is |

In the form space:verb: `sketch:mirror_pieces { circles = {0}, about = {{"helper", id = 0}, {"helper", id = 1}} }`.
