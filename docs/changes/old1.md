# A lesson says which program it was made for; old lessons keep the old Fit (work "old1")

## Changes
### Fixed
- **Old lessons play again** (since 0.0.149 some stopped with "the point is not seen", for example the mirrored plate 4 x 4 in a
  window of 1800 x 1220): a lesson that says no version, or one below 0.0.149, plays with Fit as it was then, and a fitted view is
  not moved when a panel opens. Only inside the lesson: your own program and settings are as before.
### Added
- `ui:made_for("0.0.154")`, the first line of a lesson: the program it was made with. The log of a lesson says which ways it
  plays with.

## Guide
(for the part about lessons)

  Made for         The first line of a lesson says the program it was made with: ui:made_for("0.0.154"). A lesson without the
                   line, or made before 0.0.149, plays with the Fit of then (smaller, and it stays when a panel opens), so that
                   its clicks still find their places. Nothing of yours is changed. A lesson you write now needs the line.

## Commands
No new command words. In a lesson: `ui:made_for("0.0.154")`.
