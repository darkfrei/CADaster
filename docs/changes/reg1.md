# reg1: regions of a sketch are chosen in the picture

## Changes
### Changed
- **BREAKING (mouse only):** in the panels Extrude (Pull), Revolve (Turned) and Sheet plate a plain click inside a region now takes THAT REGION ALONE (before: it added it or left it out). Ctrl (or Shift) + click adds or drops it. Typed commands and files are as before.
- A double click inside a region takes all regions inside the smallest closed outline round the mouse, alone; with Ctrl it adds them.
- Lessons: `ui:click{ at = {x, y} }` (with `ctrl = true`, `double = true`) and the typed `click at x y`, `dclick at x y` work while such a panel is open. A point a body hides is refused.
### Fixed
- A click inside a region of a sketch that a part was already made of picks that region, and the sketch stays open.

## Guide
Regions (in place of the lines "Click a region to take it alone ..." of Pulling)
  With nothing picked a pull begins with every outline taken (an outline inside another one is a hole).
  In the panel (Extrude, Revolve, Sheet plate):
    click inside a region           that region alone
    Ctrl + click                    adds it, or drops it
    double click                    the whole outline round the mouse, however many regions lines cut it into
    Ctrl + double click             adds that whole outline
    click on a line                 its outline, as before
  The region under the mouse is filled before the click, taken regions have the colour of what is done.
  The double click takes everything inside the outline, holes too: a rectangle with a circle in it becomes a full
  rectangle. Before the tool, with Select: click a region (Ctrl adds), then Extrude.
  A region that lies under a body (seen from here) is not picked through it: the click takes the face. Turn the view.
  The list in the panel is still there and can still be clicked.

## Commands
- Show words: `ui:click{ at = {x, y} }`, also with `ctrl = true`, `double = true`, is now good while a panel that
  takes regions is open (before: "no sketch is open"). Refused when a body hides the point: "the point (x, y, z) is
  hidden behind a body in this view". No new command words, settings or keys.
