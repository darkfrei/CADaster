# CADaster sheet metal test: 4 mm sheets, inside bend radius 10 mm, mating after bending

Tested only through the command language (`cadaster --run`), judged with OpenCascade (python `OCP`). Thickness 4, inside radius 10 (14 and 18 for the outer sheets of nested sets), k = 0.4, length 100 everywhere unless noted.

Files: `<example>.txt` command file (runs with `cadaster --open <file>` or `--run`), `<example>.step` assembly written with `stepall`, `logs/<example>.log` the answers of the program, `png/` pictures (`png/section_*.png` are cross-sections drawn from the STEP files, black and white). Scripts: `lib.py` (prediction, runner), `judge.py` (valid / volume / common volume / distance / contact area / sampled distance of bend faces), `sec1_single.py`, `sec2_nested.py`, `sec3_neighbours.py`, `sec5_limits.py`, `pictures.py`, `section_plot.py`, `make_report.py`. `run_all.sh` repeats everything.

## Summary

- Section 1 (single profiles): 22 of 22 examples correct (valid STEP, volume and flat length equal to the hand formula to 0.001).
- Section 2 (nested sets, radii 10 / 14 / 18): 7 sets, all with common volume 0, distance 0 and full contact on the bend radius (largest sampled distance on a bend face 4.7e-13 mm).
- Section 3 (neighbours): 8 assemblies, all valid, common volume 0, contact areas equal to the hand values.
- Section 4 (wrong radius): same radius 10 for both sheets leaves a gap of 4 x (1/cos(angle/2) - 1) on the radius: 0.14 / 0.62 / 1.66 / 4.00 / 6.45 mm at 30 / 60 / 90 / 120 / 135 deg; no overlap. A too large radius (18 instead of 14) gives a real overlap of 2747 mm3.
- Section 5: limits and refusals, see the list at the end.

**Important for reading the volume column.** The volume of the bent body is NOT thickness x length x flat length. The body is exact geometry: `V = t x L x (sum of straight parts + sum of angle x (r + t/2))`. The flat length uses the k factor: `sum of straight parts + sum of angle x (r + k t)`. With k = 0.4 the flat pattern therefore has a slightly smaller volume than the bent part (for one 90 deg bend: 251.3 mm3 = t x L x (pi/2) x (0.5 - 0.4) x t). Both formulas are met exactly; they agree with each other only for k = 0.5.

Which radius the drawn chain gets: the chain is one face of the sheet. If the material lies on the inside of a corner, the chain is the OUTSIDE face and is rounded with r + t = 14; if the material lies on the outside, the chain is the inside face and is rounded with r = 10. The straight part lost at a corner is (radius on the chain) x tan(angle/2). The names `_out` / `_in` below say which face the chain is.

## 1. Single profiles

| example | bends (deg, + = left turn) | STEP valid (bent, flat) | volume: program / OpenCascade / formula t L (straight + angle (r + t/2)) | flat length: program / formula | flat body volume: OpenCascade / t L flat | answer of `flat` (bend lines) | bend lines by hand |
|---|---|---|---|---|---|---|---|
| s1_bend_015_out | 15 | True, True | 87782.129 / 87782.129 / 87782.129 | 219.351 / 219.351 | 87740.241 / 87740.241 | bend lines at 119.68 (15 deg) | 119.68 |
| s1_bend_015_in | 15 | True, True | 88203.417 / 88203.417 / 88203.417 | 220.404 / 220.404 | 88161.529 / 88161.529 | bend lines at 120.20 (-15 deg) | 120.20 |
| s1_bend_030_out | 30 | True, True | 87512.243 / 87512.243 / 87512.243 | 218.571 / 218.571 | 87428.467 / 87428.467 | bend lines at 119.29 (30 deg) | 119.29 |
| s1_bend_030_in | 30 | True, True | 88369.680 / 88369.680 / 88369.681 | 220.715 / 220.715 | 88285.905 / 88285.905 | bend lines at 120.36 (-30 deg) | 120.36 |
| s1_bend_045_out | 45 | True, True | 87130.719 / 87130.719 / 87130.719 | 217.513 / 217.513 | 87005.056 / 87005.056 | bend lines at 118.76 (45 deg) | 118.76 |
| s1_bend_045_in | 45 | True, True | 88456.203 / 88456.203 / 88456.203 | 220.826 / 220.826 | 88330.539 / 88330.539 | bend lines at 120.41 (-45 deg) | 120.41 |
| s1_bend_060_out | 60 | True, True | 86560.225 / 86560.225 / 86560.225 | 215.982 / 215.982 | 86392.674 / 86392.674 | bend lines at 117.99 (60 deg) | 117.99 |
| s1_bend_060_in | 60 | True, True | 88407.746 / 88407.746 / 88407.746 | 220.600 / 220.600 | 88240.194 / 88240.194 | bend lines at 120.30 (-60 deg) | 120.30 |
| s1_bend_090_out | 90 | True, True | 84339.822 / 84339.822 / 84339.822 | 210.221 / 210.221 | 84088.495 / 84088.495 | bend lines at 115.11 (90 deg) | 115.11 |
| s1_bend_090_in | 90 | True, True | 87539.822 / 87539.822 / 87539.822 | 218.221 / 218.221 | 87288.495 / 87288.495 | bend lines at 119.11 (-90 deg) | 119.11 |
| s1_bend_120_out | 120 | True, True | 78654.127 / 78654.127 / 78654.127 | 195.798 / 195.798 | 78319.024 / 78319.024 | bend lines at 107.90 (120 deg) | 107.90 |
| s1_bend_120_in | 120 | True, True | 84196.690 / 84196.690 / 84196.690 | 209.654 / 209.654 | 83861.587 / 83861.587 | bend lines at 114.83 (-120 deg) | 114.83 |
| s1_bend_135_out | 135 | True, True | 72270.542 / 72270.542 / 72270.542 | 179.734 / 179.734 | 71893.551 / 71893.551 | bend lines at 99.87 (135 deg) | 99.87 |
| s1_bend_135_in | 135 | True, True | 79996.025 / 79996.025 / 79996.025 | 199.048 / 199.048 | 79619.034 / 79619.034 | bend lines at 109.52 (-135 deg) | 109.52 |
| s1_bend_150_out | 150 | True, True | 58767.402 / 58767.402 / 58767.402 | 145.871 / 145.871 | 58348.523 / 58348.523 | bend lines at 82.94 (150 deg) | 82.94 |
| s1_bend_150_in | 150 | True, True | 70709.964 / 70709.964 / 70709.964 | 175.728 / 175.728 | 70291.085 / 70291.085 | bend lines at 97.86 (-150 deg) | 97.86 |
| s1_z_90 | 90, -90 | True, True | 71879.645 / 71879.645 / 71879.645 | 178.442 / 178.442 | 71376.990 / 71376.990 | bend lines at 55.11 (90 deg), 119.33 (-90 deg) | 55.11, 119.33 |
| s1_z_45 | 45, -45 | True, True | 75586.922 / 75586.922 / 75586.922 | 188.339 / 188.339 | 75335.595 / 75335.595 | bend lines at 58.76 (45 deg), 127.93 (-45 deg) | 58.76, 127.93 |
| s1_u_90 | 90, 90 | True, True | 72679.645 / 72679.645 / 72679.645 | 180.442 / 180.442 | 72176.990 / 72176.990 | bend lines at 55.11 (90 deg), 125.33 (90 deg) | 55.11, 125.33 |
| s1_three_mixed | 90, 45, -60 | True, True | 103878.288 / 103878.288 / 103878.288 | 258.334 / 258.334 | 103333.745 / 103333.745 | bend lines at 55.11 (90 deg), 118.98 (45 deg), 198.03 (-60 deg) | 55.11, 118.98, 198.03 |
| s1_hat | 90, -90, -90, 90 | True, True | 115759.289 / 115759.289 / 115759.289 | 286.885 / 286.885 | 114753.980 / 114753.980 | bend lines at 45.11 (90 deg), 99.33 (-90 deg), 187.55 (-90 deg), 241.77 (90 deg) | 45.11, 99.33, 187.55, 241.77 |
| s1_asym4 | 30, -120, 60, 135 | True, True | 171427.579 / 171427.579 / 171427.579 | 426.160 / 426.160 | 170464.157 / 170464.157 | bend lines at 70.36 (-30 deg), 148.61 (120 deg), 246.81 (-60 deg), 356.64 (-135 deg) | 70.36, 148.61, 246.81, 356.64 |

Remarks: `flat` makes a new part `<name> flat`, a plain plate flat length x 100 x 4 (6 faces), lying beside the bent part (no overlap with it in these files: common 0, distance 22..90 mm). The bend lines are only in the text answer, not in the STEP body. Every command file starts with `part <name>`, so the empty default `Part 1` stays in the tree.

## 2. Nested mating sets (inside radii 10 / 14 / 18)

Sheet 1: the chain is its inside face (`flip`, material on the outside of the bend). Sheet n: the same chain moved 4 (n-1) mm outward with mitred corners (corner point moves 4/cos(angle/2) along the bisector), inside radius 10 + 4 (n-1). Then all bend arcs have one common centre. Coordinates are written with 15 digits. Solids 0, 1, 2 are sheets 1, 2, 3; the pair 0-2 is 4.000 mm apart everywhere and left out.

| example | what it shows | valid | volumes: OpenCascade (formula) | pair | common volume mm3 | distance mm | contact area flat / round mm2 (exact, boolean of faces) | bend faces: radius -> sampled distance to the other part, min .. max mm (169 points each) | remarks |
|---|---|---|---|---|---|---|---|---|---|
| s2_nest3_030 | Nest 30, bends [30.0] deg, inside radii [10, 14, 18] | True | 88369.681 (88369.681); 89207.439 (89207.439); 90045.197 (90045.197) | 0-1 | 0.000e+00 | 0.000e+00 | 21464.102 / 733.038 | R14: 8.9e-15 .. 2.21e-13; R14: 1.6e-14 .. 2.26e-13 |  |
|  |  |  |  | 1-2 | 0.000e+00 | 0.000e+00 | 21464.102 / 942.478 | R18: 7.1e-15 .. 2.3e-13; R18: 1.8e-14 .. 2.38e-13 |  |
| s2_nest3_060 | Nest 60, bends [60.0] deg, inside radii [10, 14, 18] | True | 88407.746 (88407.746); 90083.262 (90083.262); 91758.778 (91758.778) | 0-1 | 0.000e+00 | 0.000e+00 | 20845.299 / 1466.077 | R14: 2.7e-14 .. 4.02e-13; R14: 2.5e-14 .. 4.02e-13 |  |
|  |  |  |  | 1-2 | 0.000e+00 | 0.000e+00 | 20845.299 / 1884.956 | R18: 1.8e-14 .. 4.41e-13; R18: 1.8e-14 .. 4.66e-13 |  |
| s2_nest3_090 | Nest 90, bends [90.0] deg, inside radii [10, 14, 18] | True | 87539.822 (87539.822); 90053.096 (90053.096); 92566.371 (92566.371) | 0-1 | 0.000e+00 | 0.000e+00 | 20000.000 / 2199.115 | R14: 0.0e+00 .. 1.46e-14; R14: 0.0e+00 .. 1.46e-14 |  |
|  |  |  |  | 1-2 | 0.000e+00 | 0.000e+00 | 20000.000 / 2827.433 | R18: 0.0e+00 .. 1.59e-14; R18: 0.0e+00 .. 1.59e-14 |  |
| s2_nest3_120 | Nest 120, bends [120.0] deg, inside radii [10, 14, 18] | True | 84196.690 (84196.690); 87547.722 (87547.722); 90898.754 (90898.754) | 0-1 | 0.000e+00 | 0.000e+00 | 18535.898 / 2932.153 | R14: 3.7e-14 .. 3.86e-13; R14: 3.7e-14 .. 3.91e-13 |  |
|  |  |  |  | 1-2 | 0.000e+00 | 0.000e+00 | 18535.898 / 3769.911 | R18: 3.2e-14 .. 3.98e-13; R18: 3.2e-14 .. 4.01e-13 |  |
| s2_nest3_135 | Nest 135, bends [135.0] deg, inside radii [10, 14, 18] | True | 79996.025 (79996.025); 83765.936 (83765.936); 87535.847 (87535.847) | 0-1 | 0.000e+00 | 0.000e+00 | 17171.573 / 3298.672 | R14: 2.3e-14 .. 2.98e-13; R14: 2.1e-14 .. 2.99e-13 |  |
|  |  |  |  | 1-2 | 0.000e+00 | 0.000e+00 | 17171.573 / 4241.150 | R18: 2.8e-14 .. 4.02e-13; R18: 2.9e-14 .. 4.02e-13 |  |
| s2_nest3_u | Nest U, bends [90.0, 90.0] deg, inside radii [10, 14, 18] | True | 111079.645 (111079.645); 116106.193 (116106.193); 121132.741 (121132.741) | 0-1 | 0.000e+00 | 0.000e+00 | 24000.000 / 4398.230 | R14: 0.0e+00 .. 1.46e-14; R14: 0.0e+00 .. 0; R14: 0.0e+00 .. 0; R14: 0.0e+00 .. 1.46e-14 |  |
|  |  |  |  | 1-2 | 0.000e+00 | 0.000e+00 | 24000.000 / 5654.867 | R18: 0.0e+00 .. 1.59e-14; R18: 0.0e+00 .. 0; R18: 0.0e+00 .. 0; R18: 0.0e+00 .. 1.59e-14 |  |
| s2_nest2_60_120 | Nest 60-120, bends [60.0, 120.0] deg, inside radii [10, 14] | True | 112604.436 (112604.436); 117630.984 (117630.984) | 0-1 | 0.000e+00 | 0.000e+00 | 24381.198 / 4398.230 | R14: 3.6e-15 .. 3.04e-14; R14: 2.8e-14 .. 4.07e-13; R14: 2.8e-14 .. 4.14e-13; R14: 0.0e+00 .. 3.45e-14 |  |

The round contact area equals R x angle x 100 (e.g. 14 x pi/2 x 100 = 2199.11 at 90 deg, 18 x pi/2 x 100 = 2827.43).

## 3. Neighbouring parts that meet after bending

| example | what it shows | valid | volumes: OpenCascade (formula) | pair | common volume mm3 | distance mm | contact area flat / round mm2 (exact, boolean of faces) | bend faces: radius -> sampled distance to the other part, min .. max mm (169 points each) | remarks |
|---|---|---|---|---|---|---|---|---|---|
| s3_channel_cover | U channel 80 x 60 (outside) closed by a flat cover | True | 72679.645; 32000.000 | 0-1 | 0.000e+00 | 2.449e-16 | 800.000 / 0.000 | - | contact 2 x 4 x 100 = 800 mm2 on the leg ends, common 0 |
| s3_two_L_back | Two L brackets back to back | True | 52339.822; 52339.822 | 0-1 | 0.000e+00 | 0.000e+00 | 6600.000 / 0.000 | R14: 5.1e-02 .. 16.5; R14: 5.1e-02 .. 16.5 | contact (80 - 14) x 100 = 6600 mm2, common 0; the outside radii R14 leave the plane x = 0 |
| s3_channel_hat | Hat profile sitting with its flanges on the web of a channel | True | 96679.645; 75759.289 | 0-1 | 0.000e+00 | 0.000e+00 | 3400.000 / 0.000 | R14: 2.6e-02 .. 14.1; R14: 2.6e-02 .. 14.1; R14: 2.6e-02 .. 13.2; R14: 2.6e-02 .. 13.2 | contact 2 x 17 x 100 = 3400 mm2, common 0 |
| s3_channel_on_flanges | Channel standing with its leg ends on the flanges of a hat profile | True | 95759.289; 104679.645 | 0-1 | 0.000e+00 | 0.000e+00 | 800.000 / 0.000 | - | contact 2 x 4 x 100 = 800 mm2, common 0 |
| s3_butt_ends | Three Z profiles butting end to end along the length | True | 71879.645; 71879.645; 71879.645 | 0-1 | 0.000e+00 | 0.000e+00 | 718.796 / 0.000 | - | contact = cross-section = volume / 100 = 718.796 mm2 per joint, common 0 |
|  |  |  |  | 1-2 | 0.000e+00 | 0.000e+00 | 718.796 / 0.000 | - |  |
| s3_nest_turned | Nested pair 90 deg, both turned around Z by 37, around X by 25 and moved | True | 87539.822; 90053.096 | 0-1 | 0.000e+00 | 0.000e+00 | 20000.000 / 2199.115 | R14: 0.0e+00 .. 2.85e-14; R14: 0.0e+00 .. 2.85e-14 | as s2_nest3_090: contact flat 20000, round 2199.11, common 0 |
| s3_nest_by_place | Nested pair 90 deg: outer sheet drawn at the origin as its own L, then moved onto the inner one | True | 87539.822; 86853.096 | 0-1 | 0.000e+00 | 0.000e+00 | 19200.000 / 2199.115 | R14: 0.0e+00 .. 1.46e-14; R14: 0.0e+00 .. 1.46e-14 | contact on the radius R14 (2199.11 mm2) and on the flats; the outer sheet ends 4 mm before the inner one at both ends |
| s3_nest_bolted | Nested pair 90 deg held by a bolt M8 through the flat legs | True | 87285.353; 89798.627; 2265.133; 87288.495 | 0-1 | 0.000e+00 | 0.000e+00 | 19936.383 / 2199.115 | R14: 0.0e+00 .. 1.46e-14; R4.5: 1.5e-01 .. 3.85; R14: 0.0e+00 .. 1.46e-14; R4.5: 1.5e-01 .. 3.85 | each sheet loses pi*4.5^2*4 = 254.469 mm3; sheets: contact flat 20000 - 63.617 = 19936.383, round 2199.11; bolt head on the outer sheet, shank 0.5 mm clear; program messages with `!`: 1 (see log) |
|  |  |  |  | 0-2 | 0.000e+00 | 5.000e-01 | 0.000 / 0.000 | R4.5: 5.0e-01 .. 0.5; R4: 5.0e-01 .. 20 |  |
|  |  |  |  | 1-2 | 0.000e+00 | 0.000e+00 | 82.741 / 0.000 | R4.5: 1.5e-01 .. 0.5; R4: 5.0e-01 .. 23.9 |  |

Notes: `s3_nest_turned` shows that `turn` and `place` on several rows keep the contact (largest distance on the radius 2.8e-14). `s3_nest_bolted`: the M8 bolt cuts a D9 hole through both flat legs (each sheet loses 254.469 mm3 = pi x 4.5^2 x 4); the line with `!` in its log appears at the moment the bolt is created at the origin, where its hole would touch the sheet edge, and goes away after `place`. Solid 2 there is the bolt, solid 3 the flat pattern.

## 4. Wrong radius on a nested pair

The outer sheet is drawn in the right place (chain moved 4 mm outward) but with the wrong inside radius.

| example | what it shows | valid | volumes: OpenCascade (formula) | pair | common volume mm3 | distance mm | contact area flat / round mm2 (exact, boolean of faces) | bend faces: radius -> sampled distance to the other part, min .. max mm (169 points each) | remarks |
|---|---|---|---|---|---|---|---|---|---|
| s4_same_r_030 | Same r 30, bends [30.0] deg, inside radii [10, 10] | True | 88369.681 (88369.681); 89227.118 (89227.118) | 0-1 | 0.000e+00 | 0.000e+00 | 21464.102 / 0.000 | R14: 2.8e-03 .. 0.141; R10: 5.6e-02 .. 0.141 |  |
| s4_same_r_060 | Same r 60, bends [60.0] deg, inside radii [10, 10] | True | 88407.746 (88407.746); 90255.267 (90255.267) | 0-1 | 0.000e+00 | 0.000e+00 | 20845.299 / 0.000 | R14: 1.1e-02 .. 0.619; R10: 2.5e-01 .. 0.619 |  |
| s4_same_r_090 | Same r 90, bends [90.0] deg, inside radii [10, 10] | True | 87539.822 (87539.822); 90739.822 (90739.822) | 0-1 | 0.000e+00 | 0.000e+00 | 20000.000 / 0.000 | R14: 2.6e-02 .. 1.66; R10: 7.2e-01 .. 1.66 |  |
| s4_same_r_120 | Same r 120, bends [120.0] deg, inside radii [10, 10] | True | 84196.690 (84196.690); 89739.253 (89739.253) | 0-1 | 0.000e+00 | 0.000e+00 | 18535.898 / 0.000 | R14: 4.5e-02 .. 4; R10: 2.0e+00 .. 4 |  |
| s4_same_r_135 | Same r 135, bends [135.0] deg, inside radii [10, 10] | True | 79996.025 (79996.025); 87721.508 (87721.508) | 0-1 | 0.000e+00 | 0.000e+00 | 17171.573 / 0.000 | R14: 5.7e-02 .. 6.45 |  |
| s4_overlap_r18_090 | Too large r 90, bends [90.0] deg, inside radii [10, 18] | True | 87539.822 (87539.822); 89366.371 (89366.371) | 0-1 | 2.747e+03 | 0.000e+00 | overlap, not measured | R14: 0.0e+00 .. 0; R10: 2.3e+00 .. 3.28; R22: 2.3e+00 .. 3.96; R18: 0.0e+00 .. 0 |  |

| angle | gap on the bisector by hand 4 (1/cos(a/2) - 1) | largest sampled distance from the R14 face of the inner sheet to the outer sheet |
|---|---|---|
| 30 | 0.1411 | 0.1411 |
| 60 | 0.6188 | 0.6188 |
| 90 | 1.6569 | 1.6569 |
| 120 | 4.0000 | 4.0000 |
| 135 | 6.4525 | 6.4525 |

With the same radius the flats still touch (common volume 0, distance 0), the sheets only do not touch on the bend: the contact area on the round faces is 0. The flat of the outer sheet reaches 4 x tan(a/2) further into the corner than the flat of the inner one. `s4_overlap_r18_090` is the opposite mistake: the judge finds a common volume of 2746.9 mm3 (overlap depth on the bisector by hand 4 x (sqrt 2 - 1) = 1.657 mm). The program itself says nothing in either case: it has no check for parts that run into each other.

## 5. Limits, refusals, silent behaviour

### 5.1 A Z profile (bends in opposite directions) cannot be nested exactly

At the first bend sheet 2 lies on the outside of sheet 1 and needs inside radius 14; at the second bend it lies on the inside and needs 10 - 4 = 6. `sheet` takes ONE radius for all bends, so one of the two bends always stays open by 8 x (sqrt 2 - 1) = 3.314 mm. No overlap, the flats touch.

| example | what it shows | valid | volumes: OpenCascade (formula) | pair | common volume mm3 | distance mm | contact area flat / round mm2 (exact, boolean of faces) | bend faces: radius -> sampled distance to the other part, min .. max mm (169 points each) | remarks |
|---|---|---|---|---|---|---|---|---|---|
| s5_nest_z_r14 | Nest Z r14, bends [90.0, -90.0] deg, inside radii [10, 14] | True | 111879.645 (111879.645); 110506.193 (110506.193) | 0-1 | 0.000e+00 | 0.000e+00 | 22600.000 / 2199.115 | R14: 0.0e+00 .. 1.46e-14; R10: 1.9e+00 .. 3.31; R18: 3.3e-02 .. 3.31; R14: 0.0e+00 .. 1.46e-14 |  |
| s5_nest_z_r6 | Nest Z r6, bends [90.0, -90.0] deg, inside radii [10, 6] | True | 111879.645 (111879.645); 113253.096 (113253.096) | 0-1 | 0.000e+00 | 0.000e+00 | 24200.000 / 1570.796 | R14: 2.6e-02 .. 3.31; R10: 0.0e+00 .. 1.42e-14; R10: 0.0e+00 .. 1.42e-14; R6: 2.3e+00 .. 3.31 |  |

### 5.2 Probes

Each row is a command file `s5_*.txt` that holds the commands and the answers.

| file | what was tried | commands | answer of the program (lines with `!`) | judge |
|---|---|---|---|---|
| s5_short_leg | radius too large for a short leg (leg 10, needs more than 14) | `chain points 0 0 20 0 20 10; sheet.profile thickness 4 radius 10 k 0.4 length 100` | ! line 2 of the sheet profile is too short for the bends at its ends: it needs more than 14.00 mm | no body |
| s5_short_leg_exact | leg exactly as long as the bend needs (14): also refused | `chain points 0 0 20 0 20 14; sheet.profile thickness 4 radius 10 k 0.4 length 100` | ! line 2 of the sheet profile is too short for the bends at its ends: it needs more than 14.00 mm | no body |
| s5_short_middle | U whose web (20) is shorter than the two bends need (28) | `chain points 0 40 0 0 20 0 20 40; sheet.profile thickness 4 radius 10 k 0.4 length 100` | ! line 2 of the sheet profile is too short for the bends at its ends: it needs more than 28.00 mm | no body |
| s5_angle_170 | bend of 170 deg with legs of 100: the outside-face setback is 14*tan(85) = 160 | `chain points 0 0 100 0 1.5192246987791975 17.364817766693033; sheet.profile thickness 4 radius 10 k 0.4 length 100` | ! line 1 of the sheet profile is too short for the bends at its ends: it needs more than 160.02 mm | no body |
| s5_angle_159_ok | a sharp fold of 159.4 deg that does fit: accepted | `chain points 0 0 100 0 20 30; sheet.profile thickness 4 radius 10 k 0.4 length 100` | no complaint | solid 0 valid True volume 25769.280 |
| s5_angle_1_ok | a bend of 1 deg: accepted | `chain points 0 0 100 0 200 1.7455; sheet.profile thickness 4 radius 10 k 0.4 length 100; sheet.flat row "Part 1"` | no complaint | solid 0 valid True volume 79992.128; solid 1 valid True volume 79989.335 |
| s5_hem_180 | fold back onto itself (hem) | `chain points 0 0 100 0 0 0; sheet.profile thickness 4 radius 10 k 0.4 length 100` | ! a sheet profile cannot fold back onto itself (hems are not there yet) | no body |
| s5_collinear | two lines of the chain in one line | `chain points 0 0 50 0 100 0 100 50; sheet.profile thickness 4 radius 10 k 0.4 length 100` | ! two lines of the sheet profile lie in one line: draw them as one line | no body |
| s5_closed_chain | a closed chain (a tube 100 x 100) | `chain points 0 0 100 0 100 100 0 100 0 0; sheet.profile thickness 4 radius 10 k 0.4 length 100` | ! refused: an outline crosses or touches itself | no body |
| s5_closed_poly_length | a closed outline with length: the length is ignored without a word, the result is a flat plate 4 thick | `poly points 0 0 100 0 100 100 0 100; sheet.profile thickness 4 radius 10 k 0.4 length 100` | no complaint | solid 0 valid True volume 40000.000 |
| s5_self_overlap | a lip that runs into the bottom flange (chain does not cross, the material does) | `chain points 0 0 100 0 100 40 30 40 30 3; sheet.profile thickness 4 radius 10 k 0.4 length 100` | ! refused: an outline crosses or touches itself | no body |
| s5_lip_ok | the same C profile with a shorter lip: accepted | `chain points 0 0 100 0 100 40 30 40 30 10; sheet.profile thickness 4 radius 10 k 0.4 length 100` | no complaint | solid 0 valid True volume 85019.467 |
| s5_two_chains | two chains in one sketch: the second is ignored without a word (one body) | `chain points 0 0 50 0 50 40; chain points 100 0 150 0 150 40; sheet.profile thickness 4 radius 10 k 0.4 length 100` | no complaint | solid 0 valid True volume 32339.822 |
| s5_radius_0 | inside radius 0 (sharp bend) | `chain points 0 0 50 0 50 40; sheet.profile thickness 4 radius 0 k 0.4 length 100` | ! sheet: the thickness and the inside bend radius must be above 0 | no body |
| s5_k_out_of_range | k = 1.5 and k = -0.2 are accepted without a word | `chain points 0 0 50 0 50 40; sheet.profile thickness 4 radius 10 k 1.5 length 100; sheet.profile thickness 4 radius 10 k -0.2 length 100` | no complaint | solid 0 valid True volume 32339.822 |
| s5_no_length | sheet on a chain without length: 40 mm is taken without a word | `chain points 0 0 50 0 50 40; sheet.profile thickness 4 radius 10 k 0.4` | no complaint | solid 0 valid True volume 12935.929 |
| s5_length_negative | negative length | `chain points 0 0 50 0 50 40; sheet.profile thickness 4 radius 10 k 0.4 length -100` | ! refused: the height and every radius must be above 0 (only the first body of a part can be pulled to the other side: on a face choose Add or Cut) | no body |
| s5_second_flange | a second bent flange on the same part (bends that are not parallel / flanges on several edges) | `chain points 0 0 50 0 50 40; sheet.profile thickness 4 radius 10 k 0.4 length 100; sketch add on 1 face top; chain points 0 0 30 0 30 20; sheet.profile thickness 4 radius 10 k 0.4 length 50` | ! a sheet is the first body of a part for now | solid 0 valid True volume 32339.822 |
| s5_plate_flange | a plate from a rectangle, then a flange on one edge | `rect from 0 0 to 100 80; sheet.plate thickness 4 radius 10 k 0.4; sketch add on 1 face top; chain points 0 0 0 30; sheet.profile thickness 4 radius 10 k 0.4 length 80` | ! a sheet is the first body of a part for now | solid 0 valid True volume 32000.000 |
| s5_plate_wall | a plate, then a wall by a plain extrude along its edge | `rect from 0 0 to 100 80; sheet.plate thickness 4 radius 10 k 0.4; sketch add on 1 face top; rect from 0 0 to 4 80; extrude height 30 add` | ! refused: the outline touches an edge of the face | solid 0 valid True volume 32000.000 |
| s5_flat_of_plate | flat pattern of a sheet made from a closed outline | `rect from 0 0 to 100 80; sheet.plate thickness 4 radius 10 k 0.4; sheet.flat row "Part 1"` | ! only a bent sheet made from an open chain of lines has a flat pattern for now | solid 0 valid True volume 32000.000 |
| s5_hole_in_flange | a hole in a flange by a cut sketch: 'top' of a bent sheet is the end face of the profile, not a flange | `chain points 0 0 80 0 80 60; sheet.profile thickness 4 radius 10 k 0.4 length 100; sketch cut on 1 face top; circle at 40 50 radius 6; extrude height 4 cut` | ! the outline does not lie on a flat face of this part | solid 0 valid True volume 52339.822 |
| s5_bolt_on_radius | a bolt through the bend: the hole meets a round face | `part Inner; chain points 0 0 120 0 120 100; sheet.profile thickness 4 radius 10 k 0.4 length 100 flip; bolt size M8 length 30; turn row "Bolt M8x30" axis x angle -90 center 0 0 0; turn row "Bolt M8x30" axis z angle 45 center 0 0 0; place dx 121.5 dy -1.5 dz 50 row "Bolt M8x30"` | ! Inner: the hole of a fastener: refused: the outline touches an edge of the face<br>! Inner: the hole of a fastener meets a round face, an edge or another hole here, or ends in the middle of a slanted cut: not supported yet | solid 0 valid True volume 87539.822; solid 1 valid True volume 2265.133; solids 0 and 1 overlap: common 204.073 mm3 |
| s5_flats_overlap | flat patterns land on each other and inside other parts: flat twice, and a long part B beside A | `part A; chain points 0 0 50 0 50 40; sheet.profile thickness 4 radius 10 k 0.4 length 100; sheet.flat row A; sheet.flat row A; part B; chain points 100 0 350 0 350 40; sheet.profile thickness 4 radius 10 k 0.4 length 100` | no complaint | solid 0 valid True volume 32339.822; solid 1 valid True volume 32088.495; solid 2 valid True volume 32088.495; solid 3 valid True volume 112339.822; solids 1 and 2 overlap: common 32088.495 mm3; solids 1 and 3 overlap: common 1193.487 mm3; solids 2 and 3 overlap: common 1193.487 mm3 |
| s5_plane_side | a bent sheet on another plane (the only way to get bend lines that are not parallel: separate parts) | `plane origin 0 0 0 x_axis 1 0 0 y_axis 0 0 1 normal 0 -1 0 name Front; part Side; chain points 0 0 50 0 50 40; sheet.profile thickness 4 radius 10 k 0.4 length 100` | no complaint | solid 0 valid True volume 32339.822 |

### 5.3 Findings in words

Things the program cannot express (answers are in the table above):

1. **One radius per `sheet`.** Nesting works only when all bends of a profile turn the same way (L, U, 60+120). A Z, a hat or any profile with bends in both directions cannot lie exactly on a second sheet: files `s5_nest_z_r14.txt`, `s5_nest_z_r6.txt`, gap 3.314 mm on one bend.
2. **Bends that are not parallel, flanges on several edges of a plate.** `sheet` is "the first body of a part for now" (`s5_second_flange.txt`, `s5_plate_flange.txt`). A tray or a box corner can only be put together from separate parts on different planes (`s5_plane_side.txt` works).
3. **Holes in a flange.** `sketch cut on 1 face top` puts the sketch on the END face of the profile, not on a flange: `extrude height 4 cut -> ! the outline does not lie on a flat face of this part` (`s5_hole_in_flange.txt`). The only way to a hole in a flange is the negative body of a bolt (`s3_nest_bolted.txt`), and that one is refused on the bend radius (`s5_bolt_on_radius.txt`).
4. **Hems (180 deg), closed profiles (tubes), radius 0** are refused with clear messages.
5. **No offset command.** The outer sheet of a nested set has to be calculated by hand (corner moved 4/cos(angle/2) along the bisector, irrational numbers typed with 15 digits). The program took these numbers without loss: contact to 5e-13 mm.
6. **No check for parts running into each other.** `s4_overlap_r18_090.txt` has 2747 mm3 of common volume and the program says nothing.

Things the program does without a word (not refused, but a user would not expect them):

7. **The flat pattern has no holes.** In `s3_nest_bolted.txt` the bent `Inner` has its D9 hole (87285.353 mm3, 11 faces) but `sheet.flat row Inner`, made after the hole, is a full plate (87288.495 mm3, 6 faces).
8. **Flat patterns are put on top of each other and into other parts.** `s5_flats_overlap.txt`: `sheet.flat row A` twice gives two bodies in the same place (common 32088.495 mm3), and both stand inside part B (common 1193.487 mm3). `stepall` then writes an assembly with overlapping solids.
9. **Two chains in one sketch:** the second is ignored, no message (`s5_two_chains.txt`).
10. **`sheet ... length` on a closed outline:** the length is ignored, a flat plate comes out (`s5_closed_poly_length.txt`).
11. **`sheet` on a chain without `length`:** 40 mm is used (`s5_no_length.txt`). In the pictures the header line also says `(height 40 mm)` for parts whose sheet length is 100, e.g. `png/s3_channel_hat.png`.
12. **k outside 0..1** (1.5, -0.2) is accepted (`s5_k_out_of_range.txt`).
13. **A leg exactly as long as the bend needs** (straight part 0) is refused: "it needs more than 14.00 mm" for a leg of 14.00 (`s5_short_leg_exact.txt`). Consistent, but a profile made of arcs only is not possible.
14. The **sign of the bend angle** in the answer of `flat` is not the turn of the chain but the side of the material: + when the material lies on the inside of the corner (see `_out` / `_in` in section 1).
15. The self-overlap message speaks of "an outline crosses or touches itself" although the chain itself does not cross (the thick material does) - correct refusal, misleading words (`s5_self_overlap.txt`).
16. `tools/check_step.py` crashes with a segmentation fault when the STEP file does not exist (seen after a refused `sheet`, when `step` answered "there is no body").

Things that worked and were not obvious: bends from 1 to 159 deg, `len` on a chain line (the body follows), `copy` / `instance` / `turn` / `place` on sheets, a chain of one line as an unbent sheet, the bolt hole through two nested flat legs, cylinder faces in STEP are true cylinders (OpenCascade reads radius 10 / 14 / 18 exactly).
