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
