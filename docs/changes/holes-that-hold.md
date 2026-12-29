# Holes and cuts that hold when a person changes his mind (work fix2)

## Changes

- **Through stays through.** A hole made "through" and a cut made with the switch Through go right through the part whatever it becomes: a first step
  that gets thicker, a moved face, material added under the hole or over its mouth, a hole that was applied. Before they kept the length that was
  enough when they were made, and a thicker plate closed them without a word. A countersink, a counterbore, a rounded or chamfered mouth stays on its face.
- **A deleted hole leaves nothing behind.** The part is whole again there; no "NOT cut as it should be" and no "UNFINISHED" any more, and files that
  were saved in that state open clean.
- **The numbers of a hole can be changed**: right click the hole > More > Step 1 opens the panel Hole with its diameter, depth or Through, mouth and its two
  distances. The hole stays where it is and its name follows the diameter (Hole D6.1 becomes Hole D7.1). Command `negative change`.
- **Shapes that overlap are pulled whole**: a slot drawn as a rectangle and two circles is one slot. What a pull takes is filled in the colour of what it does
  (green: adds, red: takes away), what it does not take has no fill, and a click on a region takes it or leaves it out.
- **File > Open opens the file in place of the open project**, and asks first when that has work that is in no file (save it first, go on without, stay). So do a
  file dropped on the window and a double click on a file while the window is open. **Insert** adds to the project: saved parts, and now project files too.

## Guide

- Extrude > Take away > Through: the cut goes through the part for good. Typing a height makes it a cut of that depth again.
- Hole > Through: the same. In a part that gets thinner or thicker the mouth of a countersunk hole goes with its face.
- To change a hole: right click its row (Hole D6.1) > More > Step 1; type the new diameter, Enter. Tab goes to the distances from the two edges. A click on another place
  of the same part moves it there.
- To take a hole away: click its row, Delete.
- Extrude with shapes that cross each other takes all that lies in any of them. A shape that lies wholly inside another one is a hole, as ever. Click a
  region to leave it out or to take it.
- Open replaces the open project (it asks when work is not saved); Insert adds a part or a project file to it.

## Commands

| Command | New |
|---|---|
| `extrude cut through [angle ..] [regions ..] [row ..]` | a cut right through the part, as deep as the part is each time it is made; no height. With `anywhere`, `shift`, `back`, `symmetric`, `each_side` a height beside it says which way it goes: `extrude height -5 cut anywhere through`. Code: `through = true` |
| `negative hole .. through` | the word keeps its place; it means through for good now |
| `negative change row "Hole D6.1" diameter 7 [depth 5\|through] [mouth ..\|mouth plain\|countersink_.. \|counterbore_..] [bottom ..] [at ..] [normal ..] [name ..]` | other numbers for a hole that is there; what is not named stays. The log gets the new name when it followed the diameter. Code: `negative:change { tool = "Hole D6.1", diameter = 7 }` |
| `negative hole .. mouth plain` | said in words, the same as no mouth |
| `delete row "Hole D6.1"` | the answer says "whole again there: Part.1" |
| `open file x.cdf replace` | in place of the open project, without a question (it is kept as project-old.cadaster). Code: `replace = true` (that name was in the table before and did nothing) |
| `open file x.cdf` | as it was: added, or as `files.open_into` says; the answer begins "added to the project from x.cdf: 1 part ..." (was "added 1 part from x.cdf: ...") |

Settings: `files.open_into`: `add` is about the typed line and Insert now, the window opens in place and asks; `replace`: nothing asks; `ask`: Open asks
whether to add, as before. New: `colors.region_add`, `colors.region_cut`; `colors.region` is the colour of a region picked before a tool is open.

In the lines `apply ..`, `cut .. apply ..` the word `through` with a packed word stands behind `body ..` when the tool is a hole that goes through.

## Notes for the lead

### 1. Through
What was: Through in the window measured how deep the part is and wrote `extrude height 6 cut`. `negative hole .. through` had the word in the log, but its body was made
once, `far + 1` mm deep, and never again.

What is: `extrude cut through` keeps no length (Step::through, Shape::through); the cut is measured against the body the steps before it made
(pulling.rs right_through), each time the part is made. A hole keeps its numbers (`Bore` in holes.rs, Doc::bore of its row); where the part is cut the body it
has before its tools is measured (Tools::grown), and a hole that is too short, or whose mouth is buried, is made longer there. One that is long enough
is not touched: same numbers to the last digit.

| Way to change the part | hole, live (before / now) | hole, applied (before / now) | cut by a sketch (before / now) |
|---|---|---|---|
| height of an earlier step (More > Step 1, `edit sketch`, a parameter) | closed / through | closed / through | closed / through |
| face moved by its arrow or `move face` | closed / through | through (the kernel lengthens the wall) | through (the same) |
| material added under it (a later pull) | blind / through | blind / blind: a later step, as in the history | blind / blind: the same |
| material added over its mouth (a later pull) | closed / through, the mouth goes out to the new skin | closed / closed: a later step | closed / closed: the same |
| a live fuse that comes after the hole | closed / closed: the order of the live tools counts | - | closed / closed |
| moved, turned, mirrored part; array of the hole; an instance | as the part / through | as the part / through | as the part / through |
| the same hole in a second part | as long as it happened to be / through | same | - |
| Save part and Insert | a length / through | a length / through | a length / through |

Files of before: `extrude height 6 cut` means 6 for ever. `negative hole .. through` had the word already: a file of before whose hole was closed by a later
change opens with the hole OPEN now, and one in which a countersunk plate got thinner has the countersink on the face. That is a change of what such a file
gives; I took the word at its word, because the skin is the fault, and a second word for "through as it was meant" would have left every file of today
with holes that close at the next change. `apply` lines of before have no numbers of the hole in them and stay as they were.

A cut with Through and walls whose lean is said in mm (`reach_line`) or that leans and goes to both sides is refused, with what to do.

### 2. Delete
Why: `delete` took the row away and left its name in the list of the part (Doc::combined, letter n); each time the part was made the name was looked for and
"is gone" was the alarm. Now `Project::delete` takes the claims of negative bodies along (`holes_lost`), also when a file is read, so bracket8.cdf is clean by
reading it; a .cdg with such a claim in its bodies is cleaned when it is read. The refusal of fix1 stays for tools of cut, fuse and common: they are bodies
a person made, a hole is nothing without its part.

### 3. What a hole IS
A row of its own: a revolved body, hidden, taken away from its part (negative). It was nothing but that, so its step was "Revolve". It is that still, and it knows its
numbers now: `Doc::bore`. The step of such a row is called "hole D6 through" and opens the panel Hole. A change makes the body anew from the numbers. If a person changes
the BODY of the row by hand (its sketch, a pull) it is an ordinary body from there on, and the answer says so. Holes in a .cdg of before 0.0.116 have no numbers (the bodies are
taken as they are): there the step is still Revolve; saved as .cdf and opened they have them.

### 4. What picks at the start
Step::default_regions: inside an ODD number of closed outlines. That gave the ticks and the fill of the window: what lies in two of them (the two inner half discs of the slot) was not
ticked. The line then named no region, and a line without `regions` takes on a face every outline by itself, one after the other: the whole slot was cut although the
window showed two pieces missing. Both rules stay as they are for lines without `regions` (files, typed lines, code). The window begins with doc_overlap.rs:
outlines that cross each other are one shape, and what lies in an odd number of shapes is taken; it writes
`regions at ..` when that differs from the old rule. What several shapes only enclose between them (the window of a frame of four crossing bars) is not taken: it lies in none of them.
A click on a region was "this one alone", Ctrl + click added; now a click ticks or unticks. Revolve turns one outline: there a click still takes it alone.

### 5. Open
`opening.rs`. What is in a file is known by the commands of the project when it was last written or opened (App::saved_as); `activate row` and `edit sketch` are no work. After a
start of the program it is not known whether the project that came back is in a file: then it asks. Save in the question goes to the file the project came from, else (a new one, an example,
a code) to a free name in projects: Project.cdf, Project-2.cdf. It is one call, `save_open_one` -> `save_project_to`.
A code (.cdc) opened over unsaved work asks too; the same code run once more does not, and the panel Code is as it was.
A start of the program WITH a file (no window open) takes the place of the project of the last time without a question, as before; that one is project-old.cadaster.

### Open
- **A hole with a DEPTH in a plate that gets thicker on the side of its mouth** stays where it was made and ends up as a closed hollow inside, without a word. It is what files of before
  mean (a length), so it is left; `Bore::grown` could keep its mouth on the face with one line, for new lines only if they said so with a word of their own.
- A sketch cut Through, or an applied hole, that is covered by a LATER step (a boss over it) is covered: the order of the steps counts. A live hole goes through that too.
- The hidden row of a hole shows, when it is made visible, the body it was made with; where the part needs it longer the longer one is made in the part only.
- A plain hole whose mouth is covered only in part (a wall grown over its rim, not over its axis) is not lengthened outwards.
- The question before Open knows nothing of the last run of the program: the project that came back counts as not saved.
