## Changes

### Added
- A leaning pull (`extrude ... angle`, `lean_line`, `lean_circle`) of an outline with round corners goes on above the height where the radius of a corner is used up: the corner is sharp from there on. It was refused ("the radius of line 5 is used up at height 0.2").
- Sides that lean and sides that stand may have a round corner between them. A corner whose own lean was not given takes that of the side beside it where the outline would open otherwise, and the answer names it.
- `lean_circle` ends in a point when the circle is used up.
- A pull with the one word `angle` says too at which height the sides meet.

### Fixed
- `extrude height 5 angle 45` of a wide outline with small round corners gave a wrong body without a word (20 x 20 with corners 0.2: 3.134 mm3 instead of 1166.664): only its rim was built.

## Guide

New: a leaning pull of an outline with round corners goes on above the corners
  What    Round the corners of a sketch (0.2 mm) and pull it with an angle of 45 as high as you like.
          A round corner gets smaller on the way up; where its radius is used up it is a sharp corner
          from there on. A corner that turns inwards gets larger. Where all sides meet, the body ends
          in a ridge or a point, and the answer says at which height.
  Words   extrude height 5 angle 45
          extrude height 7 angle 45 lean_line 0 0 6 0      two sides stand upright
  Corners Between a side that leans and one that stands a round corner stands too (the slanted side
          cuts it); the answer names such corners. A corner that you gave a lean by name keeps it.
  Not     A round corner told by name to lean more than the side beside it (the outline would open);
          sides that run into each other though they are no neighbours.

## Commands

Under "Sides that lean each by their own angle":
- to add: An arc whose radius is used up is gone there, and its two neighbours meet in a sharp corner. A line that leans more than the round corner it touches cuts into it (a concave corner: that leans less). An arc without a lean of its own has that of `angle`; where it would come apart from a line it touches it takes the lean of this line, and the answer says so.
- in "Refused": instead of "a line that touches an arc, with different leans (they would come apart; a round corner needs the lean of its two lines)" now "an arc given a larger lean by name than a line it touches (a concave one: a smaller lean), for they would come apart"; and "an arc whose radius is used up" goes out.
