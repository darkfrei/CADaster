<p align="center"><img src="art/logo.svg" width="260" alt="CADaster"></p>

# CADaster

A light CAD for Windows, early days. One small program, its own geometry kernel, its own
sketch solver, drawn by the video card. License: MIT or Apache-2.0.

What works now (0.0.6):

- sketches drawn with the mouse on a plane: lines, rectangles, circles, sizes typed in
- extrude into a body; an outline inside another one becomes a hole
- a click on a flat face of a body puts a new plane and a new part on that face
- helper lines in a sketch: parallel, square or at an angle to a line, through a point
- a tree of assemblies, parts and planes: rename, drag and drop, hide, save
- STEP export of every part (checked with OpenCascade as an outside judge)
- one settings file, `cadaster-settings.txt`, with every key, color and number

Not yet: cutting and joining bodies, arcs and fillets, drawings, STEP import, one STEP
file for a whole assembly.

## Layout

| folder | what |
|---|---|
| `crates/kernel` | the geometry kernel, written in a clean room from `docs/spec-kernel-prism.md`; no dependencies |
| `crates/sketch` | the sketch solver; no dependencies |
| `crates/app` | the program: window, ribbon, tree, drawing (winit, wgpu, softbuffer) |
| `tools` | the judge (`check_step.py`, OpenCascade as a black box) and the solver comparison |

## Build

```
cd crates/app
cargo build --release
```

Tests: `cargo test --release` in `crates/kernel` and `crates/sketch`. A session can be played
without a window: `cadaster --run "rect 0 0 60 40; circle 30 20 8; extrude 10; step out.step"`.
