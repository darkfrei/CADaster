# Two decisions of the owner (2026-12-21), not built yet

STATE: written down by me from his words; to be built after 0.0.44 (the add-on list and its
on/off switch come with 0.0.44 and both tasks stand on it).

## 1. Languages
The program will have many languages; which ones is not said and is not to be checked. The
rule from now on: build so that a locale file can be ADDED later, "as in Factorio".
What that means for the code:
- No text the user reads is written where it is used: every label, tip, status line, refusal
  and panel text has a KEY, and the English text lives in a locale file.
- Layout as in Factorio: a folder per language with plain text files, sections and
  key=value lines, numbered places for inserted values:
    locale\en\core.cfg
      [ribbon]
      extrude=Extrude
      [refusal]
      no-set=there is no set __1__; the sets: __2__
- A new language = a new folder with the same files. A key missing in a language falls back to
  English; a key missing in English shows the key itself, so the gap is seen.
- An add-on carries its own locale folder (addons\sheet\locale\en\sheet.cfg).
- Open, to be decided by the owner: do the COMMAND words (extrude, sheet.flange, height ...)
  and the project log stay English in every language? Proposed: yes, a project must open on
  any machine; only what is shown is translated.
- Widths: nothing in the layout may assume the length of an English word.

## 2. Standard parts become an add-on of their own
Bolts, nuts, washers, thread tables and the library folder leave the core and become a second
add-on beside sheet metal: own folder, own ribbon tab, own settings, own locale, on/off like
any add-on, commands with the add-on's name in front (as `sheet.*`). Every combination of
add-ons on/off is tested (rule of the same day): with two add-ons that is four.
Open: the name of the add-on (it becomes the first word of its commands).
