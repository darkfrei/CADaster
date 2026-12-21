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
