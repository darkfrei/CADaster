# Parameters decided in the tool panel, and settings of the panel itself

Owner's decision of 2026-12-22. Not built yet.

## 1. The user decides, in the panel of the tool

A question of the kind "which of two reasonable behaviours" is not decided in the code.
It becomes a parameter in the panel of the tool it belongs to, with a default. This is
the general answer; the first cases come from `research-bend-practice.md`:

| panel | parameter | values (default first) |
|---|---|---|
| hole / cut on a folded sheet | outline for the flat pattern | largest opening, middle layer, inner face, outer face |
| same | folded model shows | the hole as it will be cut, the ideal drilled hole ("drill after bending": no hole in the flat pattern) |
| hole on a sheet | keeps its place when radius or K changes | distance to the edge of its piece (on a bend: to the middle line of the bend), place in the whole flat sheet |
| sheet settings | warning distance hole to bend | 2 x thickness (a number), only a warning |
| sheet settings | mass from | flat pattern, folded body |

Every such parameter is a name-value pair of the command, like all others, so a script
and the panel say the same thing.

## 2. Settings of the parameter panel

Each tool panel has a small settings window (a gear in the panel header): a list of the
panel's parameters with a check box "shown".

- A hidden parameter keeps working with its value (the default, or what was set last).
- If a hidden parameter is NOT at its default, the panel says so in one line
  ("2 hidden parameters are changed") with a click that shows them. Nothing may change a
  result invisibly.
- The order of the parameters can be changed in the same window.
- Stored in a data file per panel (`settings\panels\<tool>.lua`; an add-on's panels in
  its own folder), on the levels of `spec-levels-and-tool-groups.md`: what a team fixed
  is the same for all, the rest is the user's.
- "Reset" brings back the built-in layout.

Needs the panel layouts as data (planned already) before it can be built.
