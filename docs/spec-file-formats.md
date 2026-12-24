# The two file formats of a project: .cdf and .cdg (since 0.0.72)

| | `.cdf`, the formula | `.cdg`, the full file |
|---|---|---|
| holds | the commands that make the project | the same formula, the finished bodies, a picture |
| form | text, one command per line, `#` before a note | binary, in sections |
| opening | runs every command | reads the bodies, builds nothing |
| the truth | the formula | the formula in it |

`.cdf` is the text of the working project (`# CADaster project, format 2` in the first line). Older files `.cadaster` and `.txt`
are the same text and go on opening. The first bytes of a file say what it is, not its name.

## The head of the text (since 0.0.82)

After the line of the format stand comment lines, which every version skips. They are in a `.cdf`, in the section `formula` of a
`.cdg` and in the working project:

    # CADaster project, format 2
    # written by CADaster 0.0.82
    # fork main
    # days since first start 12
    # saved 2026-12-24

- `fork`: the inner name of this line of the program, the constant `FORK` in `crates/app/src/about.rs`. Who forks changes it.
- `days since first start`: whole days (UTC) since the date in `settings/first-start.txt` beside the program. That file is
  written at the first start of a version that records it, and never changed. `unknown`: the file cannot be read, the clock is
  earlier than the date, or the run uses no files (`--run` without `files`).
- Nothing names the person or the machine.
- Opening: a file of another fork, or of a newer version, opens; the note ends with `written by fork X, version Y`. A `.cdg` of
  another fork is built from its formula. Files without the lines open as before.

## The container .cdg

All numbers are little endian.

| from | bytes | what |
|---|---|---|
| 0 | 8 | `89 43 44 47 0D 0A 1A 0A` (a byte that is no text, `CDG`, line ends that a copy "as text" would spoil) |
| 8 | 4 | layout of the container: 1 |
| 12 | 4 | number of sections, 256 at most |
| 16 | 8 | length of the whole file |
| 24 | 48 each | the table: name (16, ASCII, filled with zeros), flags (8), start in the file (8), length (8), checksum (8) |
| then | 8 | checksum of everything before |
| then | | the sections |

- **Read in parts.** Head and table are enough to find one section; `fullfile::preview` reads the picture and nothing else.
- **Later versions.** A section with an unknown name is passed over. Flag 1 says that a program which does not know the section
  must not open the file (none has it yet). Another layout number is refused. Saving writes only the sections this program knows.
- **Checksum**: FNV-1a over 8 bytes at a time (the last ones filled with zeros), after each step `h ^= h >> 32`, at the end the length.
  It finds damage; it is no protection against a person who changes the file on purpose.

## The sections, in this order

| name | what |
|---|---|
| `info` | text lines: `program` (version), `form` (the number of the inner form, since 0.0.87), `fork`, `formula` (checksum of the section formula, hex), `settings` (those a body depends on), `rows` |
| `preview` | a PNG, setting `files.preview_size` (256 x 256), of all shown bodies as the view was turned; left out when nothing is shown or the setting is 0 |
| `formula` | exactly the text a `.cdf` would be |
| `state` | the rows, sketches and parts in the inner form |
| `bodies` | count (8), the lengths (8 each), then the pieces: bodies and meshes, each once; `state` names them by number |

Picture and formula stand first, so a file that is cut off often still has both.

## The inner form (crates/app/src/inner.rs)

Numbers as they are in memory (floats bit for bit), lists with their count, one line per type: `inner_fields!`, `inner_enum!`. Before every
struct stand 2 bytes made of the names of its fields, behind them one byte: how many fields were ADDED since, and these fields.

**The form has a number of its own** (since 0.0.87, `inner::FORM`, now 1); the version of the program does not count any more.

| what changes | in the source | the number | an older program |
|---|---|---|---|
| a new field of a struct | behind the plus, as the last one, with its value for files without it: `{ a, b } + { c = 0.0 }` | stays | sees more than it knows: builds from the formula |
| a new variant of an enum | the next free number | stays | the same |
| anything else (a field away, renamed, moved, of another type) | the line | rises | says `wrote its bodies in form 2 ...`, builds |

`crates/app/src/frozen_form.txt` holds the lines as they are in the files people have; a test compares.

| files written by | what this program does |
|---|---|
| 0.0.87 and later, same form | reads the bodies |
| 0.0.76 to 0.0.86 (no `form` in `info`: form 0) | reads the bodies; what they lack (deleted faces, sides that lean by themselves) did not exist then |
| 0.0.72 to 0.0.75 | builds from the formula: they have no parts list, and materials lay elsewhere |

The bodies are those the older version made: a fault of its kernel that was mended since is still in them. The note says it: `cover.cdg opened:
12 commands with the bodies version 0.0.80 made`. To have them made anew, save the project as `.cdf` and open that.

The blank under the teeth of a gear is not in the file; its numbers give it again in some milliseconds (before 0.0.87 a file with a gear was built).

Why not STEP text for the bodies: measured on the 108 bodies of the examples it is 5.8 MB against 1.5 MB, takes 2140 ms to read against
2 ms, and gave the very same body back in 8 of 108 cases (one was refused by the reader). The bytes gave back all 108.

Why the whole state and not only bodies: with the rows and sketches in it nothing has to be run again, and after opening the
project is the same as if it had been built; a change makes anew only the part it touches. Undo runs the formula, as always.

## When the bodies are left aside

The project is then built from the formula, and the note says `built anew from the formula in it: ` and why:

| why | `!` before the note |
|---|---|
| `it is cut off (<n> of <m> bytes are there)` | yes |
| `its section <name> is damaged`, `its bodies are damaged`, `its bodies cannot be read: ...` | yes |
| `its bodies belong to another formula` | yes |
| `version <a> kept its bodies in another way (...)` | no |
| `version <a> wrote its bodies in form <n>, and this program (<b>) reads the forms up to <m>` | no |
| `it was made with other settings (fineness of round faces, holes of fasteners, tolerance of fillets)` | no |
| `it holds no bodies` | no |
| `fork <a> wrote it and this is <b>` | no |

Refused, the open project stays as it was: no full file, a damaged table, another layout, an unknown section that is needed, no
formula or a damaged one.

A part from a STEP file is in the file with its body, so it is shown without the STEP file. Building from the formula and undo do
need the program's copy in the folder `imports`: it is not in the `.cdg`.

## The copy of the working project: project-bodies.cdg (since 0.0.87)

It lies beside `project.cadaster` and saves the next start the work of running the commands. A full file with these differences: no `preview`;
`answers`, the booleans, fillets and chamfers the program did last (`once.rs`: join, tool, result), so that the first change does not make every step again;
`source`, only when `project.cadaster` was not written by the program since it was read: that text, whose lines may be spelled in another way.

- **The truth is `project.cadaster`**, written after every command as ever. The copy may be deleted at any time.
- **Written** 3 s after the last change (not while a panel is open or the mouse drags; when making it took long, 50 times as long), and at the end of the program.
- **Taken** when its commands are the first commands of `project.cadaster`, line for line, and settings, fork, form and checksums are right. After a crash
  the commands that came later are run on it. Else it is not used, and the commands are run; `work/start.log` says why.
- None is written while a STEP file of the project is missing.

## A file that was added to another (0.0.81)

    file.add file "square.cdf" names "Vase.1" "Vase.2"
    | vase.make section polygon 4 ...
    | color hex #c04020 row "Vase.1"

One entry of the formula. The lines after `| ` are the whole formula of the added file, with ITS names; `names` lists old and new
names of the rows that were renamed here. Reading it: the lines are run in an empty project of their own, the rows are renamed, then
everything goes into the open project. So the text needs no other file and does not depend on settings. An added file may hold added
files (`| | `). A program before 0.0.81 refuses these lines.

## Windows: opened by a double click

`files associate on` writes below `HKEY_CURRENT_USER\Software\Classes` (the same for `.cdg`):

    .cdf                             (default) = CADaster.cdf
    .cdf\OpenWithProgids             CADaster.cdf = ""
    CADaster.cdf                     (default) = CADaster formula       Before = what .cdf belonged to, if anything
    CADaster.cdf\DefaultIcon         (default) = "<program>",0
    CADaster.cdf\shell\open\command  (default) = "<program>" "%1"

`off` clears these values, gives an ending back to the program named in `Before`, and deletes the keys that are empty then.
