# CADaster

A light CAD for direct modeling. Version 0.0.76. Early: it works, and it is far from finished.

- **Direct modeling.** Draw a sketch, pull it into a body, push and pull faces, cut one body by another. No long feature tree to repair.
- **Its own geometry kernel**, written clean-room in Rust, with no dependencies. Bodies are exact: planes, cylinders, cones, spheres, tori, screw surfaces and splines, not only triangles.
- **Every action is a text command.** The mouse sends the same commands that a script, a file or an AI assistant sends. A project is a plain text file, one command per line.
- **Better nothing than a wrong part.** A step that cannot do what its words say is refused, with the reason; the model stays as it was.
- **Add-ons**: sheet metal, fasteners, pins, bearings, rolled profiles, vases, gears.
- **Files**: its own `.cdf` (the formula: the commands) and `.cdg` (formula, bodies and a preview: opens without building); STEP in and out; STL out, screws and nuts with a real thread.
- **MCP server** (`cadaster --mcp`): an AI assistant drives the program.

Source: https://github.com/darkfrei/CADaster

## What it can do today

| Field | What is there |
|---|---|
| Sketches | lines, arcs, circles, rectangles, polygons, auxiliary lines; sizes solved; regions, whole outlines, runs of lines, "the rest of a face" |
| Pulls | extrude (height, draft angle, twist, cut / add, through regions), revolve, helix, cone cut |
| Edges | fillets and chamfers on any edge and on smooth chains of edges; they stay numbers of the part and can be changed or taken away |
| Bodies | cut, fuse, common, also through free-form walls; negative bodies that go on cutting when they are moved; arrays in a line, around an axis, on a helix, along an edge |
| Assemblies | parts, instances, copies, mirror, the Move tool, marks, fixing and joining |
| Measuring | angles, distances, the faces of an edge, the lean of a wall |
| Sheet metal | bent profiles, plates with flanges, trays folded from one sheet, flat patterns |
| Standard parts | bolts, nuts, washers, pins, deep-groove ball bearings, rolled steel profiles; each cuts its own hole |
| Vases | a section pulled up with a radius and a twist that change by height; solid for the vase mode of a slicer, or with a wall |
| Gears | spur, helical, herringbone, internal rings; involute or cycloid; pairs at the right distance; tooth form and "teeth on / off" stay changeable |
| Files | `.cdf`, `.cdg`, STEP in and out, STL out; opening by drop or double click |

The full list with every word of every command: `docs/commands.md`. What is new in each version: `GUIDE.txt` and `CHANGELOG.md`. What the owner decided and why: `docs/DECISIONS.md`.

## Start

Double click `cadaster.exe`. There is no installation. Everything the program needs or writes lies beside it:

- `project.cadaster` - the working project, written after every command
- `settings-interface.lua`, `settings-modeling.lua` - the settings
- `library\` - materials, threads, fasteners (tables you can edit or switch off in File > Settings)
- `addons\` - the add-ons with their tables and settings
- `projects\`, `parts\`, `examples\` - saved projects, single parts, example projects

Other ways to start:

```
cadaster.exe file.cdf                              open a project or an example (also: drop the file on the program or on its window)
cadaster.exe --run "cmd; cmd"                      run commands without a window and print the answers
cadaster.exe --open file.cdf --run "cmd; cmd"      open a file and run commands on it, without a window
cadaster.exe --mcp                                 MCP server for an AI assistant
```

`.cdf` and `.cdg` can be tied to the program for the current Windows user: File > Settings > Program, or `files associate on`.

## First part in two minutes

Save these lines as `first.cdf` and drop the file on `cadaster.exe`:

```
part name Plate
rect from 0 0 to 60 40
extrude height 10
sketch cut on 1 face top
circle at 10 10 radius 3
extrude height 4 cut
material row Plate name "Steel S235"
fasteners.bolt size M8 length 30
place row "Bolt M8x30.1" dx 30 dy 20 dz -10
```

A plate 60 x 40 x 10 mm, a blind hole of 6 mm diameter and 4 mm depth on its top, and an M8 bolt through the middle. The bolt cuts its own hole into the plate; move the bolt and the hole goes along.

Two more, one line each:

```
vase.make section lobes 6 radius 34 radius_at 0 34 60 46 130 26 180 36 twist 120
gears.pair teeth 20 35 module 2 width 10 bore 8 12
```

The same by mouse: Sketch tab > Rectangle, two clicks; Extrude (E), drag the arrow or type 10, Enter. Double click the top face to start a new sketch on it.

To see what a command answers without a window:

```
cadaster.exe --run "part name A; rect from 0 0 to 10 10; extrude height 5; list"
```

## Repository

```
crates/kernel   the geometry kernel: exact bodies, booleans, fillets, chamfers, vases, teeth, sheet metal, STEP, meshes
crates/sketch   the 2D solver: sizes of sketches
crates/app      the window program, the text commands, the MCP server, the add-ons (addons/*)
docs            commands.md (all commands), DECISIONS.md (the owner's decisions), WORKERS.md (map of the code and the
                rules of work), spec-*.md (what is to be built), research-*.md (measured notes)
examples        example projects (.cdf); examples/generators: codes that build a model from a few numbers, with pictures
tools           small helper scripts (checking STEP files from outside, running all examples)
art             icon and logo
GUIDE.txt       what is new in every version, mouse and keys
```

## Build

You need Rust (stable).

```
cd crates/app
cargo build --release
```

The program is `crates/app/target/release/cadaster`. A release build takes 1 to 5 minutes. The kernel and the sketch solver are separate crates with their own tests (`cargo test --release` in `crates/kernel`; the full kernel suite takes several minutes).

The Windows program is cross-built on Linux with cargo-zigbuild:

```
cd crates/app
cargo zigbuild --release --target x86_64-pc-windows-gnu
```

## State of the project

Early. Version 0.0.76. It is checked by 642 tests of the program and the tests of the kernel; the examples are compared by volume with OpenCascade after every change. Eighteen of the owner's own simplest STEP models were rebuilt by commands: 16 fully.

What is not there yet, honestly:

- **The window does not reach everything.** Of 111 commands 59 are fully in the window, 33 partly, 17 only as a typed command. No typed sizes while drawing; holes, arrays and negative bodies have no proper controls yet.
- **Booleans** refuse bodies that only touch or lie flush against each other (in work), and results in several pieces.
- **No named parameters and formulas**, no symmetric pull, no sweep along a path, no revolve that cuts into an existing part.
- **No drawings.** No clash check between parts.
- **Body, part and instance** are kept apart since 0.0.76 (one model, several parts by strength, material, coating; the parts list `parts`; `replace`); still missing: the bolted joint as one object, automatic bolt length, executions written into STEP, welded assemblies in several materials.
- **Threads** are a mark on a smooth cylinder in the model and in STEP; real threads only in the STL of standard parts.
- **Tables** of materials, sheets, threads and standard parts are typed in by hand and compared with supplier catalogues, not with the standards themselves: check before you rely on them.
- **Never run by the authors on a real Windows screen with a real mouse**: it is built and tested without a window, by commands and pictures.
- The Russian GUIDE is far behind the English one.

Bugs and wishes are welcome as GitHub issues.

## Licence

Up to and including version 0.0.99: open source, MIT or Apache-2.0, as you choose (see `LICENSE-MIT` and `LICENSE-APACHE`). These versions stay so for ever.

From version 1.0.0 (every version before it stays open source under MIT or Apache 2.0): the source code stays open and private use stays free; commercial use needs a paid licence from the author (12 euro per year for each person), and forks stay open under the same terms and are called "CADaster: <own name>" (for example "CADaster: Spanline"). The text is published now, so that nobody is surprised later: `LICENSE-from-1.0.0.md`.
