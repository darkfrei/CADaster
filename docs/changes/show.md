## Changes

- `size <w> <h>` sizes the real window (the drawn area, without the title bar) at once and is kept for the next start
  (window.width, window.height). A size equal to the screen fills it without title bar. Without a window it sizes the picture, as before.
- Several commands in one line of the command line, separated by `;`. Each answer is shown; the first refused one stops the rest.
- Ctrl+V pastes into the command line and into fields; pasted lines run as several commands. Ctrl+C copies the marked field, the
  answer or the help box. Windows: system clipboard. Linux: needs wl-paste, xclip or xsel.
- A `.cdc` that uses `ui` is a show: it plays the window (File > Open, drop, `--open`). Space pauses, Esc stops. It plays on a
  stage of its own: your project and settings are untouched, and what it saves goes into `<name>-show` beside the file.
- Commands that name a thing instead of its pixels: `where`, `hover`, `click`, `rclick`, `dclick`, `mouse_down`, `mouse_up`.
- A lesson: examples/code/shows/plate-with-four-holes.cdc (about one minute).
- A show and the wheel's animation have one clock: what `ui:wheel` or a wheel command starts moves in the show's time,
  stands while the show is paused and follows `ui:pace`.
- The lesson draws its plate with the first corner at the origin (before, around it): the lower edge and the first click
  were hidden behind the box that shows the running line.

## Guide

- Size the window: press F4 and type `size 1920 1080` (before the lesson; a playing show does not let the size change).
- Start the lesson: File > Open (or drop onto the window) `examples/code/shows/plate-with-four-holes.cdc`, or `cadaster --open <that file>`.
- Stop it: Esc (your project and settings come back). Space pauses and goes on.
- Slower: change `ui:pace(1)` in the file to `ui:pace(0.5)` (0.25 to 8). There is no step-by-step key yet; Space at any moment is what there is.
- If a step fails the lesson ends there, your own project comes back, and the message line says the file, the line and why.

### A show

Open a `.cdc` that uses `ui` and watch. A drawn cursor glides to the buttons, presses them, types the values; the line of the
script that runs stands at the lower left. Space pauses, Esc stops. The mouse does nothing while it plays. To record it, give
the window the size of the video first: `size 1920 1080`. Without a window: `cadaster --run "theatre lesson.cdc"`, with
pictures: `theatre lesson.cdc every 2 into pictures` (PPM files).

A show may use `ui`, the spaces `window`, `ribbon` and `script`, `setting:set`, `project:undo`, `file:open` and `mesh:open`,
and builds as every script. It does not run other scripts.

### For workers

Name the thing; do not guess pixels. The three most useful lines:

    click button "Modeling | Draw | Rectangle"; click at -30 -20; click at 30 20
    click button "Modeling | Model | Remove > Hole"; click point 0 0 12; where field "From edge 1"
    mouse_down middle screen 900 500; move 700 600; shot turning.ppm; mouse_up middle

`where <name>` answers `x y` in pixels and changes nothing; it refuses what is not there or not shown. `click <name>` opens the
tab first when it has to. The forms with two numbers are as before. To move to a name use `hover` (`move row A to B` is the
command of the tree).

## Commands

Names: `button "tab | group | label"` (as `ribbon list` writes it; tab and group may be left out; `"... > line"` is a line of
the corner menu), `tab "name"`, `line "text"` (of the open list), `field "label"` (of the hole panel and the panels of tools),
`row "name"` (of the tree), `at u v` (of the open sketch), `point x y z`.

- `where <name>` (script:where): the place in pixels.
- `hover <name>` (script:hover): the mouse goes there.
- `click|rclick|dclick <name>` (script:click_on for a left click in the table form).
- `mouse_down [left|middle|right] <x y | screen x y | name>`, `mouse_up [button] [place]` (script:mouse_down, script:mouse_up).
- `theatre <file.cdc> [every <seconds> into <folder>]` (script:theatre).

Calls of a show (`ui:`):

- `tab("View")`: opens a tab.
- `press("Modeling | Draw | Rectangle")`, `press{button=, tab=, group=, line=, mouse=}`: presses a button or a line of its menu.
- `move{button=|field=|row=|line=|at={u,v}|point={x,y,z}|screen={x,y}|view=true}`: the cursor goes there.
- `click{<place>, mouse=, double=}`: presses there (no place: where the cursor is).
- `hold{<place>, mouse=}`, `release{<place>}`: a button of the mouse stays down, and goes up.
- `drag{from={<place>}, to={<place>}, mouse=}`: both in one.
- `wheel(3)`, `wheel{turns=-3, <place>}`: turns the wheel.
- `type("120")`: types letter by letter.
- `key("enter")`: enter, tab, esc, back, delete, f1, left, right, up, down, or a key of the settings.
- `wait(1.5)`: seconds.
- `say("text")`, `say{text=, at="cursor"|"top"|"bottom", seconds=, wait=false}`: a line in a box.
- `pace(1.5)`: faster or slower, 0.25 to 8.
- `code("line"|"panel"|"off")`: how much of the script is seen.
