# mcp1: a language model alone can play a lesson in the open window and see why it stopped

## Changes
### Added
- MCP: four tools for the window: `cad_window` (a picture of the whole window and its numbers), `cad_show` (a lesson: start, status, wait, pause, go, stop), `cad_key` (one key), `cad_log` (the end of the log of this run or of one of the nine before). The commands `lesson ...` and `runlog ...` say the same as `cad_show` and `cad_log`.
- The log explains a show: a line for every step (number, line of the file, what it does, where it pressed on the screen and in the sketch, what lay there, the commands it made, the answer, what is selected after it) and the stop with its message. The same lines are written to `outputs/<lesson>-log.txt` beside the lesson.
- The log says at the start, and when the window has another size, screen scale or ribbon set: window size, work area, screen, scale, ribbon set, what draws it.
- Setting `app.free_file` (on): on Windows the program file can be replaced while the program, or `cadaster --mcp`, runs.
### Changed
- The logs of the last ten runs are kept: `cadaster-log.txt` (this run), `cadaster-log-1.txt` ... `-9.txt`. An old `cadaster-log-old.txt` becomes `-1`.
- MCP: every tool answers in every state of the window. While a show plays or its last picture stands, or a project is built, a tool that changes something says so and does nothing (before: no answer until Esc). A call the window has not begun within 4 s (a long command, a file window of the system) is answered that the window is busy, and is never done later. Several callers are served beside each other.
- On the stage of a show the built-in settings `mouse.frame`, `mouse.frame_rule`, `mouse.click_pixels`, `mouse.edge_pixels` and `mouse.no_snap_while_held` count, not the person's; the log says which differ. The person's own settings are not touched.
### Fixed
- A lesson that frames lines by a plain drag took nothing when the person had set `mouse.frame` to ctrl, shift or off, and stopped later at a step that had nothing to do with it (lesson 2.8, step 146).
- The first line of the log said "drawn by: processor" also with a video card: it was written before the card was chosen.
- `cad_view` typed "x" into the command line when that was open.
- A mouse button let go over a show that had just begun was taken as held until the next click.

## Guide
In place of the paragraph "Log:" (New in 0.0.8), last sentence: The logs of the nine runs before are kept beside it: cadaster-log-1.txt (the run before) to cadaster-log-9.txt.

MCP: the window of the person
  A language model that is connected to the open window needs nobody at the computer:
    cad_window    a picture of the whole window as it is now, with its size, work area, screen, scale, ribbon set,
                  version and what is open.   Example: { "region": [1300, 100, 500, 400], "scale": 2 }: the panel, larger
    cad_show      plays a lesson.
                  { "do": "start", "file": "shows/1_plate-with-four-holes.cdc" }   answers at once
                  { "do": "status" }   "PLAYING at step 25, line 84 of 379" or "STOPPED at step 146, line ...: why",
                                       with the last 10 steps
                  { "do": "wait", "seconds": 50 }   answers when it has ended, or after 50 s (at most 100)
                  pause, go, stop (stop is Esc: back to your project)
    cad_key       one key, as you press it.   Example: { "key": "escape" }, { "key": "ctrl+s" }, { "key": "f4" }
    cad_log       the end of the log.   Example: { "lines": 40 }; { "lines": 200, "run": 1 }: the run before
  While a lesson plays or its last picture stands, cad_state, cad_measure and cad_view speak of the stage of the lesson,
  and what would change something is refused with the state and what to do.
  When a lesson stops: cad_show status, then cad_window, then cad_log. The same lines are in outputs\<lesson>-log.txt.
  A new version while an assistant is connected: Windows locks the file of a running program. So a running CADaster
  moves its own file into work\running and puts an equal copy in its place; cadaster.exe can be written over at any time.
  The program that runs stays the old version until it is started anew (the assistant too: its server cadaster --mcp).
  Old files in work\running are deleted at the next start. Setting app.free_file off: it is not done.
Lessons and your settings
  A lesson plays with the built-in ways of the mouse (mouse.frame and the four beside it), whatever yours are: its drag draws
  a frame although yours needs Ctrl. After the lesson everything is as you have set it.

## Commands
| command | what it does |
|---|---|
| `lesson start file "<lesson.cdc>"`, `lesson status`, `lesson pause`, `lesson go`, `lesson stop` | a show in the window: `script:lesson { what = "start", file = "..." }` |
| `runlog [lines <n>] [run <k>]` | the end of the log: `script:runlog { lines = 20, run = 1 }` |

New setting: `app.free_file` on/off. New numbers: `time.log_window`, `time.mcp_look`, `show.steps_said`, `window.log_lines`.
New files of the program: `logs\cadaster-log-1.txt` ... `-9.txt`, `work\running\`, `<lesson folder>\outputs\<lesson>-log.txt`.
