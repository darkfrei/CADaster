# CADaster

A light CAD for direct modeling. Version 0.0.29. Early: it works, but it is far from finished.

- Direct modeling: you draw a sketch, pull it into a body, push and pull faces, cut one body by another. There is no long feature tree to repair.
- Its own geometry kernel, written clean-room, in Rust, with no dependencies. Bodies are exact (flat faces, cylinders, cones, helical surfaces), not only triangles.
- Every action has a text command under it. The mouse sends the same commands that a script, a file or an AI assistant can send. The project is a plain text file: one command per line.
- STEP and STL export. STL of screws and nuts has a real thread.
- Sheet metal is the first add-on: bent profiles, trays folded from one sheet, flanges on single sides, flat patterns.
- An MCP server (`cadaster --mcp`) lets an AI assistant drive the program.

Source: https://github.com/darkfrei/CADaster

## Start

Double click `cadaster.exe`. There is no installation. Everything the program needs or writes lies beside it:

- `project.cadaster` - the working project, written after every command
- `settings-interface.lua`, `settings-modeling.lua` - the settings (the look: `view.theme`, `view.tint_hue`, `view.tint_strength`, `view.accent`, `view.background`, `view.background_middle`, `view.background_angle`; your own looks in `settings\look-presets.lua`; File > Settings > Look)
- `library\` - materials, threads, fasteners (tables you can edit or switch off in File > Settings)
- `addons\sheet\` - the sheet-metal add-on: `settings-sheet.lua` (every `sheet.*` setting), `sheet-steel.lua` (sheet thicknesses), `flange-presets.lua` (presets of the flange panel); files of 0.0.33 are moved here at the first start
- `projects\`, `parts\`, `examples\` - saved projects, single parts, example projects

Other ways to start:

```
cadaster.exe --open file.txt     run the commands of a text file, then show the window
cadaster.exe --run "cmd; cmd"    run commands without a window and print the answers
cadaster.exe --mcp               MCP server for an AI assistant
```

## First part in two minutes

Save these lines as `first.txt` beside the program and start `cadaster.exe --open first.txt`:

```
part name Plate
rect from 0 0 to 60 40
extrude height 10
sketch cut on 1 face top
circle at 10 10 radius 3
extrude height 4 cut
material name "Steel S235"
bolt size M8 length 30
place dx 30 dy 20 dz -20 row "Bolt M8x30.1"
```

This makes a plate 60 x 40 x 10 mm, a blind hole of 6 mm diameter and 4 mm depth on its top, and an M8 bolt standing through the middle of the plate. The bolt cuts its own through hole into the plate. Move the bolt and the hole moves with it. Then choose File > Save STEP, or run `stepall file first.step`.

The same by mouse: Sketch tab > Rectangle, two clicks; Extrude (E), drag the arrow or type 10, Enter. Double click the top face to start a new sketch on it. The commands are listed in `docs/commands.md`.

To check what a command answers without a window:

```
cadaster.exe --run "part name A; rect from 0 0 to 10 10; extrude height 5; list"
```

## Repository

```
crates/kernel   the geometry kernel: exact bodies, boolean operations, sheet metal, STEP, meshes
crates/sketch   the 2D solver: sizes of sketches
crates/app      the window program, the text commands, the MCP server, the add-ons (addons/sheet)
docs            commands.md (all text commands), WORKERS.md (map of the code),
                spec-kernel-*.md (the task texts of the kernel blocks), research-*.md (notes)
examples        example projects as command files
tools           small helper scripts (checking STEP files, distances)
art             icon and logo
GUIDE.txt     what is new in every version, mouse and keys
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

Early. Version 0.0.29. Things that work: sketches, extrude, revolve, helix, draft and twist, direct modeling, cut / fuse / common of bodies with flat faces, cylinders and cones, mirror, planes, assemblies and instances, standard parts with holes that follow them, marks and joins, sheet metal (bent profile, tray, flanges, flat pattern, clash check), STEP and STL export, settings window, MCP server.

What is not there yet (taken from the notes in `GUIDE.txt`):

- Booleans refuse: two cylinders that cross, a cone cut at a slant, threads, bodies that only touch.
- Sheet metal: one inside radius for all bends of a sheet; flanges only on straight sides of a flat plate, no holes in the plate before bending; the rim always comes back level with the plate; no corner reliefs in trays; different bends per side of a tray; the flat pattern of a bent profile loses bolt holes; no sketch on a flange.
- Threads are a tag on a smooth cylinder in the model and in STEP; real threads are only in the STL of standard parts. No real threads cut into holes.
- A cut right through the material by `extrude height ... cut` is refused for now.
- A sketch by point and direction or through three points; one sketch cutting several selected parts; file dialogs of Windows.
- The numbers in the material, sheet and thread tables are typical values typed in by hand: check them before you rely on them. The fastener table was compared with supplier catalogues, not with the standards themselves.
- The MCP server was tested with a test client, not yet with a real assistant.

Bugs and wishes are welcome as GitHub issues.

## Licence

Up to and including version 0.0.99: open source, MIT or Apache-2.0, as you choose (see `LICENSE-MIT` and `LICENSE-APACHE`). These versions stay so for ever.

From version 0.0.100: the source code stays open and private use stays free; commercial use needs a paid licence from the author (12 euro per year for each person), and forks stay open under the same terms. The text is published now, so that nobody is surprised later: `LICENSE-from-0.0.100.md`.
