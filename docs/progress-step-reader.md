# STEP reading in the kernel: progress

Worker notes of the STEP reader (crates/kernel). Rules and the meaning of the ids:
crates/kernel/PASSPORT-step-read.md. Corpus: 171 owner files (read only) in
/mnt/user-data/uploads/CADaster/import-step/, classes in /home/claude/work/step-corpus/cls.json.

Rerun the measurement:

    cd crates/kernel
    cargo build --release --example step_roundtrip
    python3 -I tools/check_corpus.py STAGE "/mnt/user-data/uploads/CADaster/import-step" \
        /home/claude/work/step-corpus/cls.json /tmp/step-check

It prints one summary line and one FAIL line per failing file; per-file details go to
results.jsonl in the output folder. Every kernel and OpenCascade run has a time limit
(300 s). Class -> stage: 1->1, 2->2, 3->3, 4 (ELLIPSE)->4, 4 (B_SPLINE_CURVE...)->5,
5->6, 6 (and the three large unclassified files)->7.

## Stage 1: planes only (done 2026-12-21)

- Part 21 text: 171 of 171 files read without error (1 585 282 data entities; the count
  equals a regex count of `#n=` in every file; largest file 381 334 entities, 0.7 s).
- Class "1 planes only": 5 of 5 pass. Each: kernel reads it, `Body::check` and the
  geometric check pass, written back with `write_step`, OpenCascade reads the written file:
  valid, same number of solids, volume within 4e-15 relative, bounding box corners within
  2e-13 mm of the original.
  | file | solids | faces | rel. volume diff | bbox diff mm |
  |---|---|---|---|---|
  | measurer v1.step | 2 | 31 | 3.3e-15 | 5.7e-14 |
  | q-pyramide-4.stp (assembly of 2 parts with offsets, one solid with 2 hollows) | 2 | 404 | 6.6e-16 | 1.1e-13 |
  | radiusmeter-40.step | 1 | 35 | 4.2e-16 | 2.5e-14 |
  | radiusmeter-50.step | 1 | 35 | 3.7e-16 | 1.4e-14 |
  | ribophone.step | 1 | 71 | 7.9e-16 | 5.0e-14 |
- Later classes: 166 of 166 refused cleanly with the entity kind and #number named
  (first unsupported entity in file order). No crash, no time-out; the slowest read 0.7 s.
- Largest vertex distance from its plane or line seen: 1.8e-7 mm (Fusion states 0.01 mm,
  Creo 1e-6 mm).
- Refusals by the kind named: CYLINDRICAL_SURFACE 36, CIRCLE 22, TOROIDAL_SURFACE 22,
  CONICAL_SURFACE 20, ELLIPSE 19, B_SPLINE_SURFACE_WITH_KNOTS 15 (+10 rational),
  B_SPLINE_CURVE_WITH_KNOTS 9 (+9 rational), SPHERICAL_SURFACE 4.
- Kernel tests: tests/step_read.rs (20 tests, hand-written texts). Full suite
  (`cargo test --release --no-fail-fast`): 241 passed, 1 failed. The failure is OLD and not
  ours: tests/folded_clash.rs `against_opencascade` calls the hard-coded script
  /home/claude/work/kernel-b13/tests/occ_dist.py, which does not exist in this working copy.
  Note: without --no-fail-fast cargo stops at that binary and skips the rest.

Added: src/p21.rs, src/step_read.rs, src/step_place.rs, src/step_check.rs,
src/step_many.rs, tests/step_read.rs, examples/step_roundtrip.rs, tools/check_corpus.py,
PASSPORT-step-read.md. Public: `parse_step`, `read_step`, `write_step`, `StepModel`,
`StepSolid`, `StepRefusal`. step.rs: `Writer`, its fields and `add/point/placement`,
`Body::step_edge/step_face`, `header` made pub(crate) (no change of behaviour).

## Stage 2: + cylinder, edges lines and circles (done 2026-12-21)

Also in this stage (coordinator's answers after stage 1): the structured reading
(`read_step_tree`: parts once + tree of placements), unit conversion (SI prefixes, inch and
other conversion-based lengths, plane-angle unit read), refusal only by what the solids reach
(unused entities counted), colours of solids and faces.

- Part 21 text: 171 of 171 (unchanged).
- Classes 1 and 2: 15 of 15 pass (read, `Body::check` and the geometric check, structured
  reading flattened = flat reading, written back, OpenCascade: valid, same solids, volume and
  bounding box):
  | file | solids | parts | nodes | rel. volume diff | bbox diff mm | seams joined | reader's own volume vs OCC |
  |---|---|---|---|---|---|---|---|
  | blackpill.step | 1 | 1 | 1 | 0 | 1.0e-7 | 40 | 1.4e-15 |
  | charger.step | 1 | 1 | 1 | -6.3e-13 | 1.0e-7 | 6 | -7.1e-13 |
  | dislay-TFT-2-inch.step (assembly) | 14 | 3 | 15 | -3.0e-15 | 1.0e-7 | 18 | -2.5e-16 |
  | jacob-ladder.step | 26 | 26 | 1 | -1.7e-16 | 1.3e-15 | 108 | -1.7e-15 |
  | measurer v1.step | 2 | 2 | 1 | 3.3e-15 | 5.7e-14 | 0 | 4.6e-15 |
  | mosfet.step | 1 | 1 | 1 | 0 | 1.0e-7 | 8 | -4.0e-16 |
  | q-pyramide-4.stp (assembly) | 2 | 2 | 3 | 6.6e-16 | 1.1e-13 | 0 | 3.9e-16 |
  | radiusmeter-40.step | 1 | 1 | 1 | 4.2e-16 | 2.5e-14 | 0 | 4.2e-16 |
  | radiusmeter-50.step | 1 | 1 | 1 | 3.7e-16 | 1.4e-14 | 0 | 5.5e-16 |
  | ribophone.step | 1 | 1 | 1 | 7.9e-16 | 5.0e-14 | 0 | 6.3e-16 |
  | rinne-20 v3.step | 1 | 1 | 1 | 5.2e-10 | 7.5e-8 | 0 | -2.0e-9 |
  | rinne-20 v5.step | 1 | 1 | 1 | -3.4e-8 | 0 | 0 | -3.7e-8 |
  | rinne-20 v6.step | 4 | 4 | 1 | -7.1e-13 | 2.3e-14 | 0 | 2.2e-12 |
  | scheibe-40.step | 1 | 1 | 1 | 0 | 1.0e-7 | 1 | -1.4e-16 |
  | step-up.step | 1 | 1 | 1 | 0 | 1.0e-7 | 5 | 0 |
  Notes: the bounding boxes of files with joined seams differ by 1.0e-7 mm (inside the
  1e-6 limit; OpenCascade's box of a seamless round face). rinne-20 v5: OpenCascade's volume
  of the ORIGINAL differs by 3.4e-8 from its volume of our file; the reader's exact volume
  and the kernel's `Body::volume` agree with our file (OpenCascade integrates numerically).
  Seams kept (pieces that did not close): 0 faces. Colours: every part has one; dislay-TFT 5
  face colours, q-pyramide 220. Unused unsupported entities: none in these files.
- Later classes: 156 of 156 refused cleanly, naming CONICAL_SURFACE 55, ELLIPSE 26,
  TOROIDAL_SURFACE 24, B_SPLINE_SURFACE_WITH_KNOTS 15 (+12 rational),
  B_SPLINE_CURVE_WITH_KNOTS 11 (+9 rational), SPHERICAL_SURFACE 4. No crash, no time-out.
- The hand-written cylinder texts of tests/step_read_round.rs were also measured by
  OpenCascade (CADASTER_STEP_DUMP=<folder> writes them): valid, volumes pi r^2 h exact.
- Kernel tests: tests/step_read.rs 25, tests/step_read_round.rs 7. Full suite
  (`cargo test --release --no-fail-fast`): 254 passed, 0 failed.

Added in stage 2: src/step_build.rs, src/step_units.rs, src/step_colour.rs (new);
step_read.rs, step_place.rs, step_check.rs rewritten in parts; public `read_step_tree`,
`StepTree`, `StepPart`, `StepNode`. Behaviour change asked for: an unsupported entity no
solid uses no longer refuses (stage-1 tests changed to make the entity used).

## Stage 3: + cone (done 2026-12-21)

Model: no change. The kernel already holds cones (`Surface::Cone`, block 3: tapers,
countersinks, chamfers) and cone tips (a cone face closed by one circle loop, no tip vertex);
STEP's CONICAL_SURFACE maps onto it one to one (same direction of growth, same normal).

- Part 21 text: 171 of 171 (unchanged).
- Classes 1 to 3: 34 of 35 pass (all 15 of classes 1-2 again, 19 of 20 of class 3).
  Failing: crane.step, refused naming `#13 B_SPLINE_CURVE_WITH_KNOTS+RATIONAL_B_SPLINE_CURVE`:
  14 of its edges are rational quadratic splines with a middle weight 1.083, i.e. HYPERBOLA
  arcs (a plane parallel to a cone axis) that Fusion writes as splines. Not a stage-3 entity.
  | file (class 3) | solids | parts | nodes | rel. volume diff | bbox diff mm | seams joined | reader vs OCC original |
  |---|---|---|---|---|---|---|---|
  | BG-dislay-TFT-2-inch-v10a | 1 | 1 | 1 | 5.9e-13 | 1.0e-7 | 15 | 1.1e-12 |
  | BG-dislay-TFT-2-inch-v7 | 1 | 1 | 1 | -4.2e-15 | 1.0e-7 | 15 | -5.7e-13 |
  | BG-dislay-TFT-2-inch-v8a | 1 | 1 | 1 | -4.9e-15 | 1.0e-7 | 8 | -4.8e-16 |
  | BG-dislay-TFT-2-inch | 1 | 1 | 1 | 5.9e-13 | 1.0e-7 | 15 | 1.1e-12 |
  | Namen | 9 | 9 | 1 | 5.0e-7 | 1.8e-13 | 0 | 5.2e-7 |
  | Scheibe-D120 | 1 | 1 | 1 | 0 | 1.0e-7 | 42 | 1.8e-16 |
  | encoder-display | 1 | 1 | 1 | 0 | 1.0e-7 | 16 | 2.2e-16 |
  | haken-34 | 1 | 1 | 1 | 1.5e-16 | 1.0e-7 | 28 | 9.4e-15 |
  | holder-11-17 | 1 | 1 | 1 | 4.0e-16 | 1.0e-7 | 6 | 4.0e-16 |
  | hwd-0 v2 | 2 | 2 | 1 | 8.9e-14 | 3.6e-14 | 0 | 6.1e-14 |
  | liftarm-thick v1 | 1 | 1 | 1 | 3.2e-16 | 1.0e-7 | 15 | 7.9e-16 |
  | pencil-holder (a cone tip) | 1 | 1 | 1 | -3.8e-16 | 1.0e-7 | 5 | 0 |
  | screen-deck v1 | 2 | 2 | 1 | 2.5e-14 | 1.0e-7 | 8 | -1.6e-13 |
  | screen-deck v1a | 1 | 1 | 1 | 4.2e-14 | 1.0e-7 | 7 | -2.3e-13 |
  | sil-g-container v8 | 1 | 1 | 1 | 0 | 1.0e-7 | 7 | 2.3e-14 |
  | skadis-1-test | 1 | 1 | 1 | 6.2e-14 | 1.2e-14 | 0 | -3.9e-16 |
  | skadis-1-test26 | 1 | 1 | 1 | 8.3e-14 | 4.9e-15 | 0 | -1.2e-15 |
  | skadis-200x200x5 | 1 | 1 | 1 | 1.1e-15 | 6.2e-15 | 0 | 5.5e-15 |
  | wall-hook v4 | 1 | 1 | 1 | 1.1e-13 | 1.0e-7 | 8 | 1.7e-13 |
- Volumes that differ by more than 1e-9 (the check now prints which agree):
  Namen: reader = kernel 616656.203595; OpenCascade original 616655.881736, written
  616656.190463 (all three apart). rinne-20 v3 and v5: reader = kernel; OpenCascade original
  and written apart (v3: original = written). OpenCascade with an adaptive error of 1e-10
  gives the same numbers, so it is not its integration step: these files have vertices off
  their surfaces (Namen 2.3e-3 mm, rinne v5 5.6e-7 mm, v3 2.1e-7 mm; within the files'
  stated 0.01 mm), so the solid itself is only defined to that size and each program closes
  the gaps its own way. Files with gaps below 1e-9 mm agree to 1e-12 or better.
- Later classes: 136 of 136 refused cleanly (TOROIDAL_SURFACE 40, ELLIPSE 29,
  B_SPLINE_CURVE_WITH_KNOTS 22 (+9 rational), B_SPLINE_SURFACE_WITH_KNOTS 16 (+16 rational),
  SPHERICAL_SURFACE 4); plus crane.step above.
- Hand-written cone texts (frustum in radians and degrees, tip as seam end, tip as
  VERTEX_LOOP, block with a countersunk hole) measured by OpenCascade: valid, exact volumes.
- Kernel tests: tests/step_read.rs 25, tests/step_read_round.rs 12, unit test
  step_build::tests (a seam whose pieces do not close stays). Full suite
  (`cargo test --release --no-fail-fast`): 260 passed, 0 failed.

## Stage 4: + ellipse edges, and conics written as splines (done 2026-12-21)

Model: `Edge::Ellipse`, `Edge::EllipseArc`, `Edge::Hyperbola` existed. ADDED (append-only)
`Edge::Parabola { from, to, apex, axis, refdir, focal }`, with arms in every match of the
kernel: edge_ends, plan views (as its chord, like the hyperbola), placed, mirrored, exact
vector area (measure.rs), mesh sampling, STEP writer (PARABOLA), round.rs / round_measure.rs
(refused / not measured there, like the hyperbola). mesh.rs: a closed ellipse is sampled from
its vertex's parameter (0 for the kernel's own ellipses: unchanged for them).
New file src/step_conic.rs (conics from ELLIPSE / HYPERBOLA / PARABOLA and from quadratic
splines); step_build.rs, step_check.rs extended; READ_STAGE = 4.

- Part 21 text: 171 of 171 (unchanged).
- Classes 1-3 and class 4 (ELLIPSE), with crane.step: 47 of 47 pass (measured as before).
  | file | solids | ellipse edges | rel. volume diff | bbox diff mm | seams joined | conics from splines | kernel mesh ok | vertex gap mm |
  |---|---|---|---|---|---|---|---|---|
  | Imbus-12-v1.stp | 1 | 6 | -1.4e-15 | 1.6e-14 | 0 | | NO | 5.8e-14 |
  | SH1106-1_3-r1.step | 1 | 26 | 1.2e-15 | 3.6e-14 | 0 | | NO | 5.8e-08 |
  | Screen-1-3 v1.step | 1 | 48 | 9.6e-15 | 1.4e-14 | 0 | | NO | 1.1e-13 |
  | blackpill-r1 v1.step | 1 | 28 | 2.5e-15 | 1.9e-14 | 0 | | yes | 7.6e-14 |
  | blackpill-r1 v2.step | 1 | 26 | 2.7e-15 | 5.0e-14 | 0 | | NO | 5.8e-08 |
  | blackpill-r1 v5.step | 1 | 26 | 2.9e-15 | 5.0e-14 | 0 | | NO | 5.8e-08 |
  | crane.step | 2 | 0 | -8.6e-10 | 1.0e-07 | 10 | hyperbola 14 | NO | 2.9e-14 |
  | holder-20-35.step | 1 | 24 | 1.0e-15 | 3.6e-14 | 0 | | NO | 5.8e-08 |
  | rinne-20-spring-2.step | 1 | 32 | -4.1e-10 | 2.1e-14 | 0 | | yes | 2.3e-08 |
  | rinne-20-spring-3.step | 4 | 32 | -4.1e-10 | 1.4e-14 | 0 | | NO | 2.3e-08 |
  | rinne-20-spring.step | 1 | 16 | -4.1e-10 | 2.1e-14 | 0 | | yes | 2.3e-08 |
  | sink-stopper-d36.step | 1 | 13 | -2.6e-16 | 1.0e-07 | 1 | | yes | 2.0e-13 |
  | wedge-5-6mm.step | 1 | 4 | -5.7e-10 | 0 | 0 | | yes | 9.2e-08 |
- Volumes apart by more than 1e-9 (VOLUMES lines): Namen, rinne-20 v3/v5 as in stage 3;
  sink-stopper-d36: reader = kernel 3503.61423349, OpenCascade original = written 3503.61123247
  (8.6e-7 apart, vertex gaps 2e-13). Third opinion, the kernel's mesh at chords 0.01 / 0.001 /
  0.0001: 3502.4307 / 3503.4962 / 3503.6031, errors falling ten-fold with the chord towards
  3503.6142 = the reader's value; so OpenCascade is the one that is off here.
  wedge-5-6mm: reader = OpenCascade (both files), the KERNEL's `Body::volume` is 20 % low
  (see below).
- Conics from splines recognised in these files: 14 hyperbola arcs (crane.step), no ellipse,
  no parabola. Census of ALL 171 files by the weights of their one-piece quadratic splines
  (whether they are cuts of their faces is only checked when a file is read): 391 parabola arcs
  (311 plain quadratic splines in 6 files, 80 rational with middle weight 1 in 6 files), 290
  hyperbola arcs (18 files), 3 ellipse arcs (3 files); no quadratic spline of several pieces.
- Later classes: 124 of 124 refused cleanly (TOROIDAL_SURFACE 41, B_SPLINE_CURVE_WITH_KNOTS 28
  (+1 rational), B_SPLINE_SURFACE_WITH_KNOTS 24 (+22 rational), SPHERICAL_SURFACE 8).
- Hand-written texts (tests/step_read_round.rs): bar with a slanted top (closed ELLIPSE with
  its vertex off the major axis; and two half walls with rational spline arcs of two pieces
  each), frustum cut along its axis (HYPERBOLA, and as a one-piece rational spline), frustum
  cut along a generator (two PARABOLA arcs; as plain and as rational splines), two refusals.
  Expected volumes from pi r^2 h and from Gauss-Legendre integration of the cut discs, equal
  to 1e-9 or better. OpenCascade on them: valid; on the spline originals its volumes are off
  (slanted bar with spline arcs: 62.8628 instead of 62.8319, 5e-4) because it makes its own
  approximate curves on the faces; on the files we write back (ELLIPSE etc.) it gives
  62.83185307179587 = 20 pi.

What the kernel cannot yet do with what it reads (measured):
- `Body::volume`: wrong for wedge-5-6mm (-20 %, four cylinder faces with an elliptic arc get
  0, silently). Right for the other 46.
- `Body::mesh`: open or wrong (more than 0.2 % in volume at chord 0.01) for 24 of the 47
  files, 5 of them class 2. With the seam kept 3 of those mesh well (blackpill, step-up,
  dislay-TFT-2-inch), the others fail either way. A general mesher for plane, cylinder and cone
  faces with any loops is needed before the app can SHOW read parts.
- Booleans on read bodies: not tried; round.rs refuses hyperbola and parabola edges.
- Kernel tests: tests/step_read.rs 25, tests/step_read_round.rs 17, unit test in step_build.
  Full suite (`cargo test --release --no-fail-fast`): 265 passed, 0 failed.
- New tool examples/step_mesh_volume.rs: mesh volume of every part at a chord beside the
  exact one, and with a third word `faces` the faces where `Body::volume` and the mesh differ.

## Stage 4b: checked measures, the general mesher, booleans tried (done 2026-12-21)

Added: src/measure_checked.rs (`volume_checked`, `area_checked`, `face_terms_checked`,
`cyl_turn_integral`), src/mesh_any.rs (`mesh_checked`), src/chart.rs, src/cdt.rs (with
unit tests; `CDT_REPLAY=<file>` replays a face dumped with `CADASTER_DUMP_FACE=<file>` when
`CADASTER_TRACE` is set), examples/step_mesh_check.rs, examples/step_boolean_try.rs.
Changed: measure.rs (no `map_or(0.0)` for faces: checked measure, else NaN), mesh.rs
(`sample_edge` pub(crate)). tools/check_corpus.py also checks the general mesh from stage 4 on.

- Corpus (47 stage-4 files): every file still passes the reading check; the general mesh is
  closed for all 47 (0 refused); within 0.2 % of the exact volume at the app's default chord
  for 45 (hwd-0 v2 0.30 %, jacob-ladder 0.46 %: large chord against small round features; the
  old mesher 0.68 % and 0.63 % there); converges ten-fold per ten-fold smaller chord for all;
  209 086 triangles; slowest 114 ms; shape: 99th percentile median 79, worst 377 (single worst
  triangles up to 1.1e6 in flat faces that are that thin themselves). The three files the seam
  joining had hurt mesh closed with seams joined. The old mesher: 24 of 47 closed and within
  0.2 %. `check_corpus.py 4`: 45 of 47 "pass" (the two above fail only the 0.2 % rule).
- `Body::volume` on wedge-5-6mm: now 12897.8406162 (was 10316.79, -20 %).
- Booleans (a box cut out of a corner): planes only (radiusmeter-40) and whole cylinders
  (scheibe-40) work and equal OpenCascade's cut; blackpill and hwd-0 v2 (read cylinder walls)
  and holder-11-17, liftarm-thick v1 (cones) are refused cleanly (Unsupported). No wrong
  result seen. Not fixed.
- Fallback values searched in the whole kernel: list in PASSPORT-step-read.md (fixed: 4 in
  measure.rs; not fixed: the old mesher's dispatch and one arc range in mesh.rs; harmless: 7;
  to look at with booleans: 2).
- Tests: tests/step_read_round.rs +3 (every hand-made body meshed closed and converging, the
  kernel's own prism with a hole, a face the measure does not know gives Err / NaN), cdt unit
  tests 2 (+1 replay test that runs only with CDT_REPLAY). Full suite
  (`cargo test --release --no-fail-fast`): 271 passed, 0 failed.

## Stage 5: spline edges; chord relative to the radius (done 2026-12-21)

New: src/spline.rs. Extended: model.rs (`Edge::Spline`) and every match on edges, step_build.rs,
step_check.rs, step_many.rs, measure_checked.rs, chart.rs, cdt.rs, mesh_any.rs. READ_STAGE = 5.
Rules and limits: PASSPORT-step-read.md, "Stage 5".

- Corpus up to class 4: 56 of 56 pass, the mesh rule included. Later classes: 115 of 115 refused
  by name (TOROIDAL_SURFACE 51, B_SPLINE_SURFACE_WITH_KNOTS 29 (+26 rational),
  SPHERICAL_SURFACE 9). Part 21: 171 of 171.
- 78 spline edges in the 9 new files, all with an exact rule beside them:
  | file | splines | largest gap mm | reader vs OCC original | closing bound (relative) | mesh volume at default |
  |---|---|---|---|---|---|
  | 18650-holder | 16 | 7.0e-4 | 7.6e-7 | 9e-5 | -2.3e-4 |
  | bird-feeder v2 (23 solids) | 17 | 9.2e-4 | 5.2e-8 | 2e-5 | -1.6e-3 |
  | ikea-lillabo-40-f-f | 8 | 4.0e-8 | -3.5e-11 | 3e-10 | 3.5e-4 |
  | ikea-lillabo-40 | 8 | 1.8e-7 | -2.4e-10 | 8e-10 | 4.9e-5 |
  | nikita | 1 | 6.3e-5 | 1.7e-9 | 3e-7 | -1.8e-4 |
  | old-brio-40 | 8 | 2.3e-7 | -3.2e-10 | 1e-9 | 7.1e-5 |
  | shelf-100degrees | 4 | 1.6e-3 | -4.3e-6 | 1e-5 | 1.6e-3 |
  | spool-holder v1, v2 | 8 each | 3.1e-4 | 2.2e-8 | 8e-7 | 3.0e-4 |
- The JUDGE was changed: check_corpus.py now asks OpenCascade for its adaptive integration
  (1e-8), solid by solid. With the default one bird-feeder failed (1.7e-5): OpenCascade's total
  for the original differed from the sum of its own solids. Adaptive, original and written file
  agree to 5e-9. The old number is kept as `vol_default` in results.jsonl.
- rel, measured over the 56 files (within 0.2 % / triangles): none 52 / 84664, 0.0025 55 / 177594,
  0.002 55 / 188984, 0.0015 56 / 201556, 0.001 56 / 216088. Chosen 0.0015.
- The 47 files of stage 4b: before 45 within 0.2 %, 209086 triangles, 385 ms, slowest 114 ms; now
  47, 158362 triangles, 250 ms, slowest 56 ms. Price: longer triangles, 99th percentile of the
  shape number median 145 (was 79), largest 5929 (was 377).
- The convergence rule now shrinks rel together with the chord (else rel hides the chord).
- Full suite (`cargo test --release --no-fail-fast`): 277 passed, 0 failed. New: 2 unit tests in
  spline.rs, 4 in tests/step_read_round.rs (cylinder out of a cylinder in four spellings against
  the volume from an integral, a spline off its faces and broken knots refused, face and edge of
  every mesh piece, a small hole in a large part).

## Stage 6: spheres and tori (done 2026-12-22)

New: src/sphere_torus.rs, src/mesh_curved.rs, tests/step_read_ball.rs. Extended: model.rs
(`Surface::Sphere`, `Surface::Torus`) and every match on surfaces, chart.rs, cdt.rs, mesh_any.rs,
mesh.rs, bore.rs, measure_checked.rs, spline.rs, step.rs, step_many.rs, step_read.rs, step_build.rs,
step_check.rs. READ_STAGE = 6. Rules and limits: PASSPORT-step-read.md, "Stage 6".

- Corpus up to class 5: 85 of 85 pass (`check_corpus.py 6`, which now also prints triangles and mesh
  times). Later classes: 86 of 86 refused by name (B_SPLINE_SURFACE_WITH_KNOTS 57 (+29 rational)).
  Part 21: 171 of 171.
- All 85: written against original at most 2.8e-7 of the volume (the 29 new: 1.8e-9), box at most
  1.0e-7 mm; meshes closed, at most 1.58e-3 off at the default chord, at most 3.7e-5 at a hundredth;
  slowest reading 0.38 s.
- Triangles: the 56 older files 204 078, 347 ms (201 556 in stage 5: files over 0.2 % are now remeshed);
  the 29 new ones 431 802, 1258 ms, slowest 142 ms (razor-holder, meshed twice).
- 412 spline edges in the 29 files, all with an exact rule; no seam kept; closing over 1e-6 of the volume:
  13 of the 29, 4 of the 56.
- The 29 new files:
  | file | solids | written vs original | reader vs OCC original | closing bound | mesh volume at default | triangles | ms |
  |---|---|---|---|---|---|---|---|
  | BG-dislay-TFT-2-inch-v10.step | 3 | 2.2e-12 | -4.5e-13 | 3.6e-11 | 7.3e-05 | 9194 | 20 |
  | BG-dislay-TFT-2-inch-v4.step | 3 | 4.4e-12 | 1.9e-12 | 3.5e-11 | 8.2e-05 | 9382 | 17 |
  | BG-dislay-TFT-2-inch-v6.step | 3 | 4.2e-12 | 1.9e-12 | 3.5e-11 | 8.2e-05 | 9378 | 17 |
  | backplate-v25.step | 2 | 4.0e-11 | -6.1e-06 | 7.7e-05 | 1.8e-04 | 22776 | 64 |
  | button-095.step | 1 | 6.4e-15 | 6.0e-14 | 4.7e-16 | -1.6e-03 | 2948 | 9 |
  | button-100.step | 1 | 6.8e-15 | 6.0e-14 | 3.9e-16 | -1.5e-03 | 2952 | 11 |
  | button-105.step | 1 | 6.3e-15 | 6.0e-14 | 3.9e-16 | -1.5e-03 | 2954 | 9 |
  | cockpit-cp10-R.step | 1 | 4.7e-13 | 8.0e-11 | 1.1e-13 | -7.3e-04 | 5098 | 12 |
  | cockpit-cp10.step | 1 | 5.3e-13 | 8.0e-11 | 1.0e-13 | -7.3e-04 | 5012 | 11 |
  | cover-ikea.step | 1 | 1.2e-09 | -8.7e-09 | 2.9e-08 | -1.1e-03 | 26828 | 90 |
  | display-button-only.step | 1 | 2.0e-10 | -1.5e-11 | 1.1e-15 | -1.5e-03 | 8622 | 25 |
  | display-cover-back.step | 3 | 6.8e-12 | 1.0e-12 | 3.8e-15 | -2.1e-05 | 5486 | 17 |
  | display-cover-button.step | 1 | 2.6e-10 | -1.5e-11 | 1.5e-15 | -1.4e-03 | 8622 | 28 |
  | display-cover-only-v14.step | 1 | 7.0e-11 | -1.1e-05 | 7.3e-05 | 3.4e-04 | 17986 | 47 |
  | display-cover-only.step | 1 | 6.6e-11 | -1.0e-05 | 7.7e-05 | 3.3e-04 | 18040 | 48 |
  | display-cover-v12.step | 3 | 5.8e-11 | -1.1e-05 | 7.2e-05 | 3.1e-04 | 22168 | 58 |
  | display-cover-v14.step | 3 | 5.9e-11 | -1.1e-05 | 7.3e-05 | 3.1e-04 | 22168 | 58 |
  | display-cover-v15.step | 3 | 5.8e-11 | -1.1e-05 | 7.3e-05 | 3.2e-04 | 22150 | 59 |
  | display-cover-v16.step | 3 | 6.2e-11 | -1.1e-05 | 7.7e-05 | 3.0e-04 | 25644 | 94 |
  | display-cover.step | 3 | 5.5e-11 | -9.9e-06 | 7.7e-05 | 3.0e-04 | 22222 | 59 |
  | hand-prosthesis v9.step | 1 | 2.1e-11 | 8.3e-10 | 1.8e-09 | 4.2e-04 | 16882 | 38 |
  | holder-12-holes.step | 1 | 8.2e-12 | 8.2e-12 | 4.9e-16 | 2.3e-04 | 18692 | 48 |
  | hook-8mm.step | 1 | 3.4e-14 | -1.0e-07 | 1.1e-10 | -8.0e-04 | 22244 | 58 |
  | ikea-weiche-1.step | 1 | 1.7e-09 | 3.7e-06 | 2.7e-06 | 1.1e-03 | 16818 | 48 |
  | ikea-weiche-v2.step | 2 | 1.3e-09 | 4.5e-06 | 1.7e-05 | 1.0e-03 | 21098 | 65 |
  | kabel-haken.step | 1 | 3.5e-12 | 2.5e-06 | 6.6e-05 | -8.5e-05 | 9306 | 27 |
  | razor-holder-21.6.step | 1 | 3.6e-13 | 4.2e-13 | 7.4e-15 | 1.5e-03 | 37096 | 142 |
  | solder-spool.step | 1 | 2.2e-16 | 1.8e-07 | 1.2e-05 | -9.6e-04 | 6932 | 17 |
  | tor-fussball.step | 1 | 4.6e-10 | 5.4e-06 | 8.0e-06 | -7.1e-04 | 13104 | 64 |
- Reader and OpenCascade apart, third opinion by the kernel's mesh carried on to chord 0:
  - hook-8mm: 1.0e-7 apart though the file is sharp (closing 1e-10). The mesh gives the reader's value (within
    1e-8). OpenCascade's integration is off on spheres cut askew to their axis (a hand-made ball with a
    closed form shows up to 5.5e-5).
  - the display covers, backplate: about 1e-5 apart, closing bound 7e-5: the splines lie up to 4.4e-4 mm off
    their faces. Here the mesh lies nearer to OpenCascade (8e-6 from the reader). The reader's number
    leaves out the strips between the faces and the splines; adding them (stage 7 or later) would make
    it the volume the meshes tend to.
  - ikea-weiche-1: 3.7e-6 apart, bound 2.7e-6; the mesh is 7e-7 from the reader.
- Hand-written texts (tests/step_read_ball.rs, 30 bodies): ball in four spellings, ball cut flat (straight
  and askew, down to a pinhole-sized cut), ball with a hole through, ring torus in four spellings,
  elbow, rounded bar, post with a fillet, half of it, apple and lemon (whole, and as the end of a bar), an eighth
  of a ball, ball and ring drilled beside the axis (spline edges, also across the seam). Volumes equal the
  closed forms to 1e-11 (splines: within the closing bound). OpenCascade on what we write: valid, volumes
  to 1e-13, but for the three askew cuts (its own error) and the spline ones (2e-10, 3e-10).
- One digit or sense changed at random in these texts, 9000 times: no panic, no hang, 2115 read,
  6876 refused; every meshed one closed and within 5 % of its measured volume at a coarse chord (0.03 mm); 6 read
  but refused by the mesher (seams that no longer end in the poles). The suite runs 12 rounds per text,
  `CADASTER_ROUNDS=300` the 9000.
- Booleans on 12 read bodies with torus or sphere faces (a box cut out of a corner): all refused cleanly
  (Unsupported), none wrong. A drilled hole clear of the rounding works, through it is refused.
- Full suite (`cargo test --release --no-fail-fast`): 287 passed, 0 failed (277 before + 10 in
  tests/step_read_ball.rs). Two tests of tests/step_read.rs that used SPHERICAL_SURFACE as the refused
  entity now use B_SPLINE_SURFACE_WITH_KNOTS.
- examples/step_boolean_try.rs takes the size from the mesh (round parts have all vertices in a plane).

## Facts for stage 7 (spline surfaces), measured before any code

- 86 files; 3767 of their 30519 faces are spline surfaces. Degrees: 3 x 3 plain 3216, 2 x 1 plain 155,
  2 x 2 rational 132, 3 x 3 rational 116, 5 x 1 rational 68, others 80 (up to 6 x 6). Control points median 25,
  largest 1936; knot patches median 4, largest 608.
- 3764 faces have one loop, 15 a seam (closed surface), 221 a side whose control points fall together (a pole
  or a corner). 1693 are trimmed (a vertex that is not a corner of the patch), in 64 files.
- Edges on them: spline curves 7851 (517 rational), CIRCLE 2401, ELLIPSE 1939, LINE 570, SURFACE_CURVE 181.
  Neighbours: cylinder 4665, plane 3029, spline 2664, cone 2188, torus 342, sphere 54.
- Distance of the edges from their spline surface (OpenCascade's projection, up to 40 faces a file, 83 files
  below 3 MB): largest per file median 1.1e-3 mm, at most 9.5e-3; always under the stated 0.01 mm.
- No other surface kind occurs (no offset, extrusion, revolution surface, no degenerate torus).
- Scripts: /home/claude/work/step6-scratch/census7.py, census7b.py, tol.py.
