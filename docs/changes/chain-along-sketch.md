# A chain of links along a sketch (work "chain1")

## Changes
### Added
- A chain: the links of a track or of a bicycle chain are laid along the lines and arcs of a sketch, an open line or a
  closed loop, hinge to hinge. Every link is an instance: change one, all change. The hinges step along chords on an arc.
- Three kinds: all links alike; two links by turns (an even count); by turns with one adapter as the last (an odd count).
  All links of a chain have one step; links with other hinge distances are refused.
- As many links as fit, or a given count. What is left of the line is said; no link is ever stretched.
- A link says its two hinge points once (two clicks on its pin holes, or typed) and keeps them.
- The button "Chain" in the ribbon beside Array, with the tabs Lay, Hinges, Change, and a preview.

## Guide
**A chain of links.** 1. Make the link, pin holes across it. 2. Button Chain, tab Hinges: click the rim (or the round wall)
of the first pin hole, then of the second one; OK. The axis is that of the hole; along it
the point is set to the middle of the part. 3. Draw the line of the chain in a sketch of its own: straight pieces and
arcs, open or closed; helper lines do not count. 4. Tab Lay: click the link, then the line. "By turns" takes a second
link, "Adapter" the last one. Count empty: all that fit. OK.
A closed loop is walked clockwise as seen from the front of its sketch, an open line towards the right of the sketch;
"Walk: the other way" turns that. "Links: turned over" turns every link over. "Start mm" moves the first hinge along the
line (to meet a tooth of a sprocket). Right click on the chain > Change array gives the tab Change.
The hinges of two neighbours meet; the bodies must leave room for each other (a fork and a tongue, outer and inner plates).

## Commands
- `hinge row <link> a <x> <y> <z> b <x> <y> <z> [axis <x> <y> <z>]` | `hinge row <link> off`. In a code:
  `part:hinges { row = "Link.1", first = {-8, 0, 0}, second = {8, 0, 0} }`, `part:no_hinges`.
- `array row <link A> chain <sketch> [other <link B> [adapter <link C>]] count <n> | fit [start <mm>] [reverse on|off]
  [over on|off] [near <x> <y> <z>]`. In a code: `array:chain { row = "Link.1", sketch = "Sketch.1", fit = true }`.
  Change: `array row Array.1 count 20`, `... fit`, `... other none`, `... adapter none`; `array row Array.1 apart`.
- No new setting and no new key.
