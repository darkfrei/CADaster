# The raised look (work "look99")

## Changes
### Added
- The window has smooth letters of true width (the font Inter, SIL Open Font License, see `THIRD-PARTY.md`): Latin, Cyrillic, Greek
  and the signs of drawings. A text is measured by its letters, so buttons and tabs are narrower and more of the ribbon fits.
  The labels in the 3D view keep letters of one width.
- What can be pressed looks as if it can be pressed, also without the mouse on it: tabs, tools of the ribbon, buttons, lists,
  arrows, tick boxes. What is typed into lies in. The tool that is on is a blue plate. Tabs and rows light up under the mouse.
- Panels, menus, lists, tool tips and the Settings window have a frame, round corners and a shadow, panels a title strip.
- The status line and the answer of the program stand in boxes over the view; the hints have a strip of their own at the bottom.
- The chosen row of the tree is a blue bar over the whole width; `Project` has a head line with the plate `+ new`.
- The title bar of the window is asked to be dark or light like the theme.
- The look can be changed: colours `colors.ribbon`, `colors.captions`, `colors.tree`, `colors.chosen`, `colors.strip`, `colors.frame`,
  `colors.text_on` beside the older ones; radii, edges, fall of brightness and shadow in `numbers.gui.look.*`; the largest pictures of
  the ribbon in `layout.icon_large_most` and `layout.icon_small_most`.
### Changed
- The starting colours of both themes. A settings file that still holds the starting colours of before gets the new ones; a colour
  you chose yourself stays.
- The ribbon is a little higher (`layout.tabs_height` 27, `layout.ribbon_height` 114, the set direct 124), its pictures smaller.
- The - and + beside a number are now two small arrows at the right end of its field.
- The window that is drawn by the processor paints faster, and small pictures have smooth edges there too.
### Removed
- `numbers.gui.ribbon.caption` (now `ribbon.names`), `ribbon.lit_mix`, `ribbon.over_mix`, `ribbon.edge_mix` (now `look.*`).

## Guide
**The look of the window.** Everything that can be pressed stands out of its ground, everything you type into lies in. The field that
takes the next number has an amber frame. Blue is what is on.

To change the look, use Settings, page Look (theme, tint, accent), or set a colour by hand: `set colors.chosen #3a5a30`. How strongly
things stand out are numbers: `set numbers.gui.look.plate_radius 2` (rounder or squarer corners), `look.light_edge` and
`look.dark_edge` (the edges), `look.fall` (how much a plate goes from light to dark), `look.rest` (how much a tool of the ribbon
that is not on stands out), `look.shadow` (0 = no shadows). The names that begin with `day_` are for the light theme. They all stand
on the page Interface numbers of Settings.

## Commands
No new command. New names for `set`: `colors.ribbon|captions|tree|chosen|strip|frame|text_on`, `layout.icon_large_most`,
`layout.icon_small_most`, `numbers.gui.look.*`, `numbers.gui.window.hints`, `numbers.gui.ribbon.names`.

## For workers
- Draw with the helpers of `plates.rs`, never with colours of your own: `panel_box` + `head_paint` (a tool panel), `window_box`,
  `plate` (a button with its word), `chooser` (opens a list), `field`, `stepper`, `tick`, `row_bar`, `scroll_bar`, `groove`,
  `tip_box`, `said_paint` (paint.rs: words over the view).
- Texts of the window: `Canvas::letters`, `letters_bold`, `letters_mid`, `letters_end`; measure with `letters::wide`, cut with
  `fit`, `fit_dots`, `tail`, break with `lines`. Never count letters. `Canvas::text` (letters 8 wide on a dark box) is for labels in
  the 3D view only.
- Both painters read one atlas (letters.rs): `Canvas::mask` says where a corner of `Canvas::over` lies in it. Quads that use it must
  stand on whole pixels.
- Another size or another cut of the font: `python3 tools/letters/bake.py [folder] [size]` writes `letters.bin`; the base line and
  the line height (16) are in letters.rs.
- A changed starting value never reaches a settings file that was written before: see `old_default` in settings.rs and `GONE` in
  gui_numbers.rs.
