# Map: gears (0.0.73)

- `crates/kernel/src/teeth.rs`: `toothed(&Teeth)` -> `Toothed` (outline of arcs by formula; tests/teeth.rs presses the tool in small steps against it);
  `with_teeth(blank, wall, ..)` replaces the round wall of ANY body by tooth walls (upright: cylinders; slanted: `Surface::Screw`; layers [height, degrees],
  so a herringbone is two layers) and lays the end cones; `running` / `axes_apart` (a pair); `mesh_with_screws` (the mesher for bodies with
  screw walls beside faces of any kind; `mesh_checked` refuses them).
- A screw wall under an end cone is NOT a whole screw: its rim is an `Edge::Spline` over the parameter of the generator. `Body::screw_part` measures it
  (measure.rs and measure_checked.rs ask it first). Other code that takes a `Screw` face for whole must look at the rims.
- `crates/app/src/addons/gears/`: mod.rs (forms, `Kept` = the numbers, `fill` = settings and limits, pair), body.rs, panel.rs, tests.rs.
- Later steps (body.rs `Core`): each step is laid on the BLANK when it stays clear of the teeth, then the teeth are put on again. Edge numbers belong to the
  whole gear; `on_blank` finds the edges on the blank by their place. Only straight teeth can be cut into (`stepin::raw_plain` on the whole body).
  `ReadPart.gear` holds the core; `stepin::build` and `stepin::raw` ask for it. When the general boolean takes screw walls, the refusal in `Core::lay` can go.
- Limits (undercut, bore, tips) are checked in `written`, that is for typed lines only; a complete line of a file is never refused by a setting.
- A new number of a gear: a row in `NUMBERS`, the field in `Kept`, `numbers()`, the three forms, a setting in `from_settings`, `written_pair`.
