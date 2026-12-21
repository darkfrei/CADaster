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
