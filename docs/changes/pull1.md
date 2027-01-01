## Changes

### Changed
- Pull (Extrude) on a sketch a part was already made of opens with NOTHING taken. The panel says "click inside a region (Ctrl + click: more, double click: the whole outline)" and OK is dim until a region is taken. The same when the start choice would be refused (separate pieces for one body). A sketch nothing was made of, and regions picked before Pull, are taken as before. Typed `extrude` without `regions` is unchanged. Lessons made before 0.0.149 keep the old start.
- While nothing is taken, a click on a face with a region of the sketch behind it takes the region (an edge or a corner still gives "to a thing").
- When Pull opens, the status line (and the log of a lesson) begins with what it took.

### Fixed
- Pull no longer shows a red refusal of a choice nobody made.
- Chamfer and Fillet: "no preview: Enter says why" stood while a smaller size was typed and waiting, although Enter would make it. The line now says "N typed: Enter takes it" (or "old preview; Enter takes N"), and "no preview: the size is too large" / "edges meet in a corner" where that is the reason.

## Guide

Pull: with nothing picked, a sketch nothing was made of yet is taken whole (an outline inside another one is a hole).
A sketch a part was already made of begins with nothing taken: click inside a region (Ctrl + click: more, double
click: the whole outline), then set the height. OK lights up with the first region.
Chamfer and Fillet: the preview shows the confirmed size. A size you type counts with Enter or Tab; until then the
line in the panel says that it waits.

(GUIDE.txt line 111, "With nothing picked a pull begins with every outline taken", needs the words "of a sketch
nothing was made of yet".)

## Commands

No new command words, settings or keys.
