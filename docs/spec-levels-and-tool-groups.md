# Levels of settings, and what the groups of the "direct" ribbon mean

STATE: the owner's rules as he gave them on 2026-12-21, written down by me. Nothing of the
levels is built yet except the ribbon sets (0.0.43). The meaning of the groups is the target
for the tools behind the buttons; several of them are still dimmed ("not built yet").

## Levels
1. USER: who works.
2. The user's PREFERENCES: as many sets as he likes. He may want one set of parameters today
   and another tomorrow, even new program settings every day. Ribbon sets are the first case.
3. TEAM: what the team agreed on. It is the same for everybody and a user's set does not
   change it.

Open (not decided): which settings belong to the team level (standards, sheet tables, bend
rules, naming, templates are the likely ones), where the team file lives, and what the program
says when a user's set tries to change a team value.

## Tab Modeling of the set "direct"
- Draw: draws geometry on the ACTIVE sketch.
- Modify 2D: changes geometry of that same active sketch.
- Model: 2D geometry acts on 3D geometry: on the ACTIVE part, or on the SELECTED ones when
  something is selected.
- Modify 3D: edits the selected faces of the selected models.
- Engineering: parametric modifiers. They are applied to the model but stay quick to edit:
  - a chamfer is measured from the (imagined) edge it was put on, also after the edge itself
    is gone;
  - a blend (rounding) is always tangent to the faces at whose meeting it was put.
  So a modifier remembers the faces it sits between, not the edge that existed that day.

## Add-ons and sets
In the set "direct" the sheet-metal add-on is off: no tab and no button of it. (A real on/off
switch for add-ons is not built; today the set simply holds none of its rows.)
