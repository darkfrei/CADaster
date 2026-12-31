## Changes

### Added
- `extrude ... angle` alone on an outline with sharp corners goes on above the height where its sides meet: the body ends in a ridge or a point, and the answer says at which height. It was refused ("the small end would vanish"). For a new body, `add` and `cut`.
- The answer of a leaning pull says what the round corners between two leaning sides do: how many lean with them (cones), how many stand upright.

## Guide

See out/GUIDE-section.txt.

## Commands

Under "Sides that lean each by their own angle":
- to add: `angle` and `lean_line` are two meanings at a round corner between two leaning sides. `angle` leans the corner with its sides (a cone that gets smaller on the way up). A side named with `lean_line` leans alone: a corner that nothing was said of stands upright and the slanted sides cut it. A corner beside a side that stands upright stands in both ways. To lean a corner by name, name its arc too.
- to add: a sharp outline with `angle` alone above its peak ends in a ridge or a point.
