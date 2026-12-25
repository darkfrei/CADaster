# Where the time of a boolean goes, function by function, and what was done about it (0.0.89)

The owner asked: why is our way so slow when other programs subtract a body in 0.1 s; measure EVERY function that is called; can we not find all
intersections by formulas; and is it not simpler to unite all negative bodies into one and subtract once?

The short answers:

- **The cut is not what was slow.** Finding the curves and building the new faces takes 10 to 60 ms, also in a body of 960 faces. The rest was spent on looking at the whole body again
  after every cut: meshing it, measuring it, and even making a SECOND boolean (what the two have in common) only to compare volumes.
- **All of that was done for every tool.** A hundred tools were a hundred looks at a body that grew all the time.
- **Formulas are not the bottleneck.** Finding the curves, by steps where it must be, is 3 to 8 % of the time. The table of pairs is below.
- **"Subtract only once" is right**, but the tools need not be united first: the body and all tools are put side by side, all curves are found once, and only
  the pieces that lie outside all other tools are kept. A union would cut the tools where they lie outside of the body, for nothing.

| case | before (0.0.88) | now | |
|---|---|---|---|
| amphora, 20 tools | 8.9 to 9.4 s | 0.63 s | 14 times |
| amphora, 50 tools | 50 to 54 s | 2.3 s | 22 times |
| amphora, 100 tools | 143 to 160 s | 9.1 to 9.2 s | 16 times |
| amphora, 500 tools | 2539 s (0.0.87) | 48 to 50 s, 30 s of it the cuts | 50 times |
| one more tool out of a body of 960 faces from a STEP file | 2.7 to 5.3 s | 1.2 to 1.8 s, 0.26 to 0.4 s of it the cut | 2 to 3 times |
| a plate, 60 holes made by 60 lines | 37.7 s | 1.3 s | 30 times |
| housing with two threads | 2.8 to 3.0 s | 2.5 to 3.1 s | about the same |
| vase-with-holes | 1.13 to 1.24 s | 1.04 to 1.08 s | about the same |
| bearing-block | 0.84 to 0.89 s | 0.84 to 0.87 s | the same: plain bodies go the old way |

The 500 tools give the same body in both ways: 734034.400 mm3, 57660.309 mm2, 2323 faces; OpenCascade measures the two STEP files 734034.5537 and
734034.5542 and calls both valid.

## How it was measured

Machine: 2 cores, shared with other jobs; every case twice, the spread is given. Build: `--profile work` (optimized, without lto).

- **Seconds**: a sampler of 30 lines of C put in front of the program with `LD_PRELOAD` (no change of the program): every 4 ms of processor time it notes the
  whole stack of calls. "Total" = the function or anything it calls was running, "own" = the function itself. It costs about 1 % (housing: 2.82 to 2.86 s with it, 2.80 to 2.82 without). `perf` is not on this machine.
- **Calls**: `valgrind --tool=callgrind` on the same program. It counts every call, and is about 30 times slower, so only the counts and the shares of
  instructions are taken from it. Small functions that the compiler put into their callers do not show up: their time is in the caller.
- In the program itself `CADASTER_TIMES=1` with `open file` prints the stages of every command, as before; the new way prints its stages with `many:`.

Cases: `vase-with-holes`, `bearing-block` (examples); "housing": a turned housing with a bore, an inner and an outer thread, six pins, a cross hole and a slot (made
for this, 24 commands of geometry); "amphora": a cylinder of 57 x 180 mm, blunt tools (a paraboloid of seven cones and a cap, 11 faces) from all sides, whose cuts meet in sharp ridges.

## Before: every function on the way

A function stands in the table when it took more than 0.4 % of the instructions. Totals contain what is called below, so they do not add up.

### vase-with-holes (8 holes in a free-form wall, 1.2 s)
| function | total, s | own, s | calls | share of all instructions |
|---|---|---|---|---|
| `<project::Project>::hand_tools` | 1.074 ±0.006 | 0.000 | 16 | 90.3 % |
| `cut_by_others` | 0.804 ±0.004 | 0.000 | 3 | 67.5 % |
| `once::combined_once` | 0.804 ±0.004 | 0.000 | 2 | 67.5 % |
| `combining::combined` | 0.804 ±0.004 | 0.000 | 2 | 67.5 % |
| `combining::in_general` | 0.772 ±0.004 | 0.000 | 2 | 65.0 % |
| `boolean_any::attempt` | 0.696 ±0.000 | 0.000 | 2 | 58.3 % |
| `Body>::mesh_with` | 0.640 ±0.004 | 0.000 | 52 | 50.9 % |
| `boolean_any::prove` | 0.524 ±0.000 | 0.002 | 2 | 44.6 % |
| `Body>::mesh_face_spline` | 0.528 ±0.004 | 0.000 | 22 | 43.4 % |
| `boolean_any::cut_many` | 0.464 ±0.004 | 0.000 | 1 | 39.3 % |
| `Body>::fill_once` | 0.422 ±0.010 | 0.022 | 247 | 34.2 % |
| `Body>::mesh_checked` | 0.416 ±0.004 | 0.000 | 49 | 32.4 % |
| `spline_face::Trimmed>::terms` | 0.322 ±0.002 | 0.000 | 32 | 30.4 % |
| `stepin::finish` | 0.328 ±0.004 | 0.000 | 3 | 26.9 % |
| `boolean_any::combine_any` | 0.234 ±0.002 | 0.000 | 1 | 19.2 % |
| `Body>::mesh_checked_rel` | 0.230 ±0.002 | 0.000 | 3 | 19.1 % |
| `step_check::check_read` | 0.116 ±0.000 | 0.000 | 3 | 11.6 % |
| `Body>::face_terms` | 0.026 ±0.006 | 0.000 | 197 | 7.8 % |
| `Body>::volume_noted` | 0.090 ±0.002 | 0.000 | 13 | 7.8 % |
| `Body>::volume_measured` | 0.084 ±0.000 | 0.000 | 10 | 7.2 % |
| `Body>::area_measured` | 0.076 ±0.004 | 0.000 | 3 | 6.7 % |
| `combining::proved` | 0.074 ±0.002 | 0.000 | 2 | 6.6 % |
| `<boolean_any::Solid>::new` | 0.084 ±0.000 | 0.000 | 4 | 6.3 % |
| `<spline::SplineCurve>::quick` | 0.046 ±0.010 | 0.004 | 848634 | 4.0 % |
| `<boolean_any::Engine>::curves` | 0.040 ±0.000 | 0.000 | 2 | 3.3 % |
| `<project::Project>::fault` | 0.030 ±0.002 | 0.000 | 3 | 2.3 % |
| `combining::meet` | 0.030 ±0.002 | 0.000 | 9 | 2.3 % |
| `boolean_any::near_places` | 0.020 ±0.000 | 0.002 | 135 | 2.1 % |
| `boolean_any_trim::edge_for` | 0.014 ±0.002 | 0.000 | 22 | 1.2 % |
| `Body>::mesh_face_any` | 0.020 ±0.004 | 0.002 | 225 | 1.2 % |

### bearing-block (plain bodies, fillets, bolts, 0.87 s)
| function | total, s | own, s | calls | share of all instructions |
|---|---|---|---|---|
| `local::change_by` | 0.368 ±0.008 | 0.000 | 25 | 43.9 % |
| `local::attempt` | 0.368 ±0.008 | 0.000 | 25 | 43.9 % |
| `Body>::fill_once` | 0.398 ±0.010 | 0.036 | 2282 | 42.9 % |
| `cut_by_others` | 0.324 ±0.004 | 0.000 | 54 | 35.5 % |
| `Body>::mesh_face_curved` | 0.288 ±0.008 | 0.000 | 331 | 27.7 % |
| `local_out::finish` | 0.226 ±0.006 | 0.002 | 25 | 26.0 % |
| `Body>::mesh_face_any` | 0.158 ±0.006 | 0.012 | 1967 | 21.9 % |
| `<project::Project>::hand_tools` | 0.208 ±0.000 | 0.000 | 244 | 21.7 % |
| `once::combined_once` | 0.184 ±0.000 | 0.000 | 1 | 19.1 % |
| `combining::combined` | 0.184 ±0.000 | 0.000 | 1 | 19.1 % |
| `boolean::combine_by` | 0.184 ±0.000 | 0.000 | 1 | 19.1 % |
| `round::combine_round` | 0.184 ±0.000 | 0.000 | 1 | 19.1 % |
| `<cdt::Cdt>::insert` | 0.092 ±0.008 | 0.000 | 116765 | 13.5 % |
| `local_out::lines_agree` | 0.072 ±0.012 | 0.000 | 25 | 8.6 % |
| `Body>::mesh_with` | 0.074 ±0.002 | 0.000 | 41 | 7.7 % |
| `<local::Side>::near` | 0.062 ±0.002 | 0.000 | 50 | 7.2 % |
| `Body>::mesh_checked` | 0.070 ±0.002 | 0.000 | 35 | 6.9 % |
| `fillet_clear::point_in_body` | 0.064 ±0.004 | 0.000 | 94 | 6.7 % |
| `local::load_face` | 0.020 ±0.000 | 0.000 | 108 | 3.7 % |
| `<local::Side>::inside` | 0.034 ±0.002 | 0.000 | 192 | 3.5 % |
| `round_arr::arrange` | 0.020 ±0.004 | 0.002 | 33 | 2.7 % |
| `<spline::SplineCurve>::quick` | 0.016 ±0.008 | 0.002 | 412094 | 2.2 % |
| `Body>::face_terms` | 0.016 ±0.008 | 0.000 | 1569 | 1.9 % |
| `Body>::mesh_checked_rel` | 0.010 ±0.002 | 0.000 | 6 | 1.6 % |
| `Body>::volume_noted` | 0.012 ±0.000 | 0.000 | 31 | 1.6 % |
| `Body>::sample_edge` | 0.002 ±0.002 | 0.000 | 9008 | 0.9 % |

### housing with threads (2.8 s)
| function | total, s | own, s | calls | share of all instructions |
|---|---|---|---|---|
| `<project::Project>::hand_tools` | 2.786 ±0.014 | 0.000 | 108 | 99.0 % |
| `cut_by_others` | 2.118 ±0.014 | 0.000 | 13 | 76.2 % |
| `once::combined_once` | 2.118 ±0.014 | 0.000 | 21 | 76.2 % |
| `combining::combined` | 2.118 ±0.014 | 0.000 | 6 | 76.2 % |
| `combining::in_general` | 0.922 ±0.010 | 0.000 | 2 | 36.5 % |
| `boolean_any::combine_any` | 0.816 ±0.008 | 0.000 | 2 | 32.6 % |
| `boolean_any::attempt` | 0.754 ±0.006 | 0.000 | 2 | 30.3 % |
| `boolean::combine_by` | 0.814 ±0.018 | 0.000 | 9 | 28.2 % |
| `round::combine_round` | 0.814 ±0.018 | 0.000 | 9 | 28.2 % |
| `local::change_by` | 0.738 ±0.010 | 0.000 | 8 | 24.9 % |
| `spline_face::Trimmed>::terms` | 0.648 ±0.008 | 0.000 | 44 | 24.8 % |
| `local::attempt` | 0.734 ±0.010 | 0.000 | 6 | 24.8 % |
| `<spline::SplineCurve>::quick` | 0.766 ±0.022 | 0.018 | 12620170 | 22.9 % |
| `stepin::finish` | 0.662 ±0.002 | 0.000 | 5 | 22.6 % |
| `Body>::volume_noted` | 0.706 ±0.006 | 0.000 | 39 | 22.2 % |
| `boolean_any::prove` | 0.424 ±0.004 | 0.004 | 2 | 20.3 % |
| `stepin::combined_well` | 0.566 ±0.006 | 0.000 | 3 | 17.5 % |
| `Body>::mesh_with` | 0.452 ±0.000 | 0.000 | 32 | 16.5 % |
| `step_check::check_read` | 0.224 ±0.004 | 0.000 | 2 | 13.2 % |
| `Body>::face_terms` | 0.392 ±0.008 | 0.000 | 893 | 13.1 % |
| `Body>::volume_checked` | 0.398 ±0.006 | 0.000 | 20 | 12.4 % |
| `Body>::mesh_checked_rel` | 0.354 ±0.002 | 0.000 | 8 | 12.2 % |
| `Body>::area_measured` | 0.354 ±0.002 | 0.000 | 5 | 12.2 % |
| `local_out::finish` | 0.322 ±0.002 | 0.000 | 6 | 11.1 % |
| `Body>::sample_edge` | 0.190 ±0.006 | 0.000 | 2709 | 8.6 % |
| `Body>::mesh_face_any` | 0.258 ±0.006 | 0.014 | 697 | 8.5 % |
| `Body>::mesh_checked` | 0.226 ±0.002 | 0.000 | 23 | 8.0 % |
| `Body>::fill_once` | 0.244 ±0.020 | 0.008 | 719 | 7.9 % |
| `Body>::mesh_face_spline` | 0.188 ±0.008 | 0.000 | 24 | 6.7 % |
| `Body>::slits_into` | 0.228 ±0.004 | 0.022 | 822 | 6.7 % |
| `<boolean_any::Engine>::curves` | 0.220 ±0.000 | 0.000 | 2 | 6.6 % |
| `Body>::volume_measured` | 0.180 ±0.000 | 0.000 | 11 | 6.1 % |
| `Body>::loop_vector_area` | 0.190 ±0.010 | 0.000 | 1990 | 5.3 % |
| `<cdt::Cdt>::insert` | 0.162 ±0.002 | 0.000 | 172806 | 5.2 % |
| `local::load_face` | 0.170 ±0.002 | 0.000 | 88 | 4.9 % |
| `combining::proved` | 0.106 ±0.002 | 0.000 | 2 | 3.9 % |

### amphora, 20 tools (9.1 s)
| function | total, s | own, s | calls | share of all instructions |
|---|---|---|---|---|
| `<project::Project>::hand_tools` | 8.380 ±0.184 | 0.000 | 310 | 91.7 % |
| `cut_by_others` | 8.226 ±0.182 | 0.000 | 3 | 90.0 % |
| `once::combined_once` | 8.226 ±0.182 | 0.000 | 20 | 90.0 % |
| `combining::combined` | 8.222 ±0.178 | 0.000 | 20 | 90.0 % |
| `local::change_by` | 6.452 ±0.120 | 0.000 | 49 | 70.6 % |
| `local::attempt` | 6.428 ±0.124 | 0.002 | 53 | 70.4 % |
| `boolean::combine_by` | 6.082 ±0.130 | 0.000 | 47 | 66.7 % |
| `round::combine_round` | 6.082 ±0.130 | 0.000 | 47 | 66.7 % |
| `<spline::SplineCurve>::quick` | 2.634 ±0.062 | 0.074 | 65741701 | 30.4 % |
| `Body>::volume_noted` | 2.574 ±0.054 | 0.000 | 153 | 28.5 % |
| `stepin::combined_well` | 2.658 ±0.122 | 0.000 | 7 | 28.5 % |
| `Body>::mesh_checked_rel` | 2.204 ±0.056 | 0.000 | 61 | 24.2 % |
| `Body>::mesh_face_any` | 2.094 ±0.062 | 0.194 | 8271 | 23.1 % |
| `local_out::finish` | 1.902 ±0.030 | 0.006 | 43 | 20.1 % |
| `Body>::fill_once` | 1.694 ±0.010 | 0.112 | 9341 | 16.9 % |
| `combining::in_general` | 1.498 ±0.018 | 0.000 | 4 | 16.4 % |
| `Body>::slits_into` | 1.306 ±0.038 | 0.076 | 10194 | 16.0 % |
| `Body>::mesh_with` | 1.438 ±0.042 | 0.002 | 88 | 15.9 % |
| `Body>::face_terms` | 1.596 ±0.036 | 0.010 | 11324 | 15.9 % |
| `Body>::volume_checked` | 1.276 ±0.032 | 0.000 | 79 | 14.3 % |
| `boolean_any::combine_any` | 1.278 ±0.014 | 0.000 | 4 | 13.9 % |
| `boolean_any::attempt` | 1.264 ±0.016 | 0.000 | 4 | 13.8 % |
| `Body>::loop_vector_area` | 1.300 ±0.072 | 0.018 | 14658 | 13.3 % |
| `<local::Side>::near` | 1.060 ±0.032 | 0.000 | 106 | 12.3 % |
| `<cdt::Cdt>::insert` | 1.004 ±0.000 | 0.014 | 1101156 | 9.7 % |
| `<project::Project>::fault` | 0.706 ±0.030 | 0.000 | 21 | 7.8 % |
| `Body>::sample_edge` | 0.486 ±0.010 | 0.002 | 46950 | 6.8 % |
| `local::load_face` | 0.548 ±0.004 | 0.006 | 942 | 6.1 % |
| `round_arr::arrange` | 0.390 ±0.006 | 0.000 | 358 | 5.5 % |
| `stepin::sound` | 0.432 ±0.012 | 0.000 | 7 | 4.8 % |
| `boolean_any::prove` | 0.406 ±0.002 | 0.000 | 4 | 4.4 % |
| `round_pair::section` | 0.376 ±0.024 | 0.000 | 471 | 3.9 % |
| `<local::Side>::inside` | 0.358 ±0.022 | 0.000 | 1454 | 3.5 % |
| `local_out::lines_agree` | 0.416 ±0.020 | 0.004 | 39 | 3.2 % |
| `Body>::mesh_checked` | 0.278 ±0.006 | 0.000 | 26 | 3.1 % |
| `<boolean_any::Engine>::curves` | 0.250 ±0.010 | 0.000 | 4 | 3.0 % |
| `Body>::mesh_face_curved` | 0.274 ±0.014 | 0.000 | 1070 | 3.0 % |
| `Body>::volume_measured` | 0.258 ±0.002 | 0.000 | 13 | 2.9 % |
| `combining::proved` | 0.220 ±0.004 | 0.000 | 4 | 2.5 % |
| `fillet_clear::point_in_body` | 0.178 ±0.022 | 0.000 | 387 | 2.4 % |
| `<boolean_any_trim::Skin>::locate` | 0.174 ±0.010 | 0.098 | 2753 | 2.4 % |
| `stepin::finish` | 0.154 ±0.002 | 0.000 | 1 | 1.7 % |
| `<boolean_any::Solid>::new` | 0.116 ±0.004 | 0.000 | 8 | 1.3 % |
| `step_check::check_read` | 0.112 ±0.000 | 0.006 | 4 | 1.2 % |

### How it grows

Amphora with 20, 50 and 100 tools; the body has 144, 287 and 520 faces at the end. "Exponent, tools": the time goes with the number of tools to this power
(2 = twice the tools, four times the time). "Exponent of one cut, faces": how the time of ONE cut goes with the faces that the body has already (0 = it does not
matter how large the body is, 1 = twice the faces, twice the time).

| function | total 20 / 50 / 100 tools (s) | own at 100 (s) | calls at 20 | exponent, tools (50 to 100) | exponent of one cut, faces |
|---|---|---|---|---|---|
| `model::cut_by_others` | 8.23 / 49.4 / 146.1 (±5 %) | 0.00 | 3 | 1.6 | 0.9 |
| `stepin::combined_well` | 2.66 / 22.1 / 74.2 (±6 %) | 0.00 | 7 | 1.7 | 1.2 |
| `boolean::combine_by` | 6.08 / 34.0 / 100.8 (±5 %) | 0.00 | 47 | 1.6 | 0.9 |
| `local::change_by` | 6.45 / 36.1 / 102.9 (±5 %) | 0.00 | 49 | 1.5 | 0.8 |
| `<local::Side>::near` | 1.06 / 5.4 / 15.2 (±6 %) | 0.00 | 106 | 1.5 | 0.8 |
| `local_out::finish` | 1.90 / 10.6 / 34.1 (±6 %) | 0.04 | 43 | 1.7 | 0.9 |
| `local_out::lines_agree` | 0.42 / 2.1 / 6.4 (±4 %) | 0.02 | 39 | 1.6 | 0.8 |
| `<local::Side>::inside` | 0.36 / 1.8 / 5.9 (±4 %) | 0.00 | 1454 | 1.7 | 0.9 |
| `local::load_face` | 0.55 / 2.5 / 4.7 (±6 %) | 0.02 | 942 | 0.9 | 0.3 |
| `round_pair::section` | 0.38 / 1.7 / 3.2 (±3 %) | 0.00 | 471 | 0.9 | 0.3 |
| `round_arr::arrange` | 0.39 / 1.9 / 3.2 (±8 %) | 0.01 | 358 | 0.8 | 0.2 |
| `combining::in_general` | 1.50 / 5.9 / 8.2 (±7 %) | 0.00 | 4 | 0.5 | -0.3 |
| `boolean_any::combine_any` | 1.28 / 5.0 / 6.6 (±6 %) | 0.00 | 4 | 0.4 | -0.4 |
| `<project::Project>::fault` | 0.71 / 2.1 / 3.6 (±18 %) | 0.00 | 21 | 0.8 | -0.1 |
| `<model::Body>::volume_noted` | 2.57 / 19.2 / 64.0 (±6 %) | 0.01 | 153 | 1.7 | 1.1 |
| `<model::Body>::volume_checked` | 1.28 / 10.0 / 35.0 (±6 %) | 0.00 | 79 | 1.8 | 1.2 |
| `<model::Body>::slits_into` | 1.31 / 9.9 / 32.8 (±6 %) | 1.73 | 10194 | 1.7 | 1.1 |
| `<model::Body>::loop_vector_area` | 1.30 / 9.3 / 31.2 (±5 %) | 0.59 | 14658 | 1.7 | 1.1 |
| `<model::Body>::mesh_checked_rel` | 2.20 / 16.8 / 54.9 (±6 %) | 0.00 | 61 | 1.7 | 1.1 |
| `<model::Body>::mesh_part_rel::{closure#0}` | 1.26 / 5.8 / 15.9 (±6 %) | 0.00 | 134 | 1.5 | 0.7 |
| `<model::Body>::fill_once` | 1.69 / 9.1 / 27.0 (±5 %) | 2.17 | 9341 | 1.6 | 0.8 |
| `<cdt::Cdt>::insert` | 1.00 / 5.3 / 15.5 (±5 %) | 0.07 | 1101156 | 1.6 | 0.8 |
| `<spline::SplineCurve>::quick` | 2.63 / 16.7 / 50.2 (±6 %) | 1.68 | 65741701 | 1.6 | 0.9 |
| `drill::point_in_mesh` | 0.18 / 1.4 / 5.1 (±3 %) | 5.07 | 640 | 1.9 | 1.2 |
| `<model::Body>::closed_part::{closure#3}` | 0.18 / 1.3 / 4.8 (±2 %) | 4.81 | 23558472 | 1.9 | 1.2 |

Reading it: what works at the place of the cut (`load_face`, `section`, `arrange`, `boolean_any`) has the exponent 0 to 0.3: it is local already. All that has 0.8 to
1.2 walks over the whole body, once per cut. That makes the square.

## The ten most expensive functions

Seconds: amphora with 100 tools, 151 s in all. They contain each other.

| function | s | what it does | why it costs that | done only round the cut | since 0.0.89 |
|---|---|---|---|---|---|
| `local::change_by` | 103 | the boolean of planes, cylinders and cones: faces that meet, curves, new faces, its own tests | asked 2.4 times per tool: for the cut, for the control volume, and again inside the general way | 0.03 to 0.1 s per cut | one pass for all tools |
| `stepin::combined_well` | 74 | the control of a result: closed? mesh? volumes of the body before, of the tool, of the result, and what the two have in common | a second boolean and a mesh of the whole body, only to compare volumes | not needed: the lines and the volume of the new faces say the same | only with `boolean.proof whole` |
| `Body::volume_noted` | 64 | the volume from all faces | every edge of every face integrated, 2 to 6 times per tool, for faces that did not change | the changed faces: 1 to 5 ms | changed faces only |
| `Body::mesh_checked_rel` | 55 | the whole body as triangles, and its volume to hold the mesh to it | the whole body for every tool | the new faces: 1 to 10 ms | new faces only |
| `SplineCurve::quick` | 50 | one point of a spline | 66 million calls for 20 tools: every free edge is walked by volume, slits and mesh of the whole | goes with the callers | goes with the callers |
| `Body::slits_into` | 33 | how far edges lie off their faces | all edges of the body, for the error of the volume | the edges of the new faces | the same |
| `local_out::finish` | 34 | puts the result together and tests it | the tests (`sound_near`) still measure the whole volume and look into the whole body along three beams | 5 to 10 ms | once per pass |
| `Body::loop_vector_area` | 31 | the area vector of an outline | part of the volume of all faces | the new faces | the same |
| `Body::fill_once` | 27 | fills a flattened face with triangles | large faces with many outlines are filled again for every tool | the new faces | once per pass |
| `local::Side::near` | 15 | meshes the faces near the cut | the "beams" along the axes hit a large part of a body with many cuts | the faces whose boxes meet the tool | trees of boxes and triangles |

In the general way (free-form walls) the order is the same: the proof is 43 % of `vase-with-holes`, the curves 3 %.

## Which pairs of surfaces answer by a formula, and which by steps (the code of today)

"Formula": line, circle, ellipse, parabola or hyperbola written down from the numbers of the two surfaces. "Steps": the curve is followed point by point, each brought
onto both surfaces by Newton steps (to about 1e-10 mm), and written as a spline that stays within 2e-7 mm (3e-8 in the older way). "Mesh": triangles only say WHERE to look
(which faces come near, where a closed curve might be); no point of a result comes from a triangle.

| pair | the older way (`local`, `round`) | the general way (`boolean_any`, `cut_all`) |
|---|---|---|
| plane, plane | formula: line | followed, then known as a line |
| plane, cylinder | formula: circle, ellipse, two lines | followed, then known as circle, ellipse or line |
| plane, cone | formula: circle, ellipse, parabola, hyperbola, two lines | circle known; slanted: STEPS, though there is a formula |
| cylinder, cylinder, axes parallel | formula: two lines | steps; a straight spline |
| cylinder or cone, the same axis | formula: circles | followed, then known as a circle |
| cylinder or cone, axes crossing or skew | steps (a curve of the 4th degree: there is a formula with roots for cylinders and cones, not used) | steps |
| ball with plane, ball with ball, ball on the axis of a round body | not taken | followed, then known as a circle |
| ring (torus) square to its axis, or with the same axis | not taken | followed, then known as a circle |
| ball or ring in any other position | not taken | steps |
| free-form with anything | not taken | steps |
| edge through a face | line and circle by formula, free edges by steps | always steps (false position to 1e-14) |

So to the owner's question: planes, cylinders and cones in the usual positions ARE found by formulas in the older way. In the general way the curve is followed first and then
recognized. That costs about 2 ms per curve (40 ms for the 22 curves of vase-with-holes); formulas first would save most of that (an estimate, not measured), and slanted cuts of cones would be exact instead of within 2e-7 mm. It is the next thing to do for exactness,
not for speed. A free-form surface has no formula in any program.

## What was changed

1. **Never twice.** The general way asked the older one about the same two bodies again, in vain, up to three times (`combine_any_after`).
2. **The proof looks at what the cut made** (`boolean_proof.rs`, setting `boolean.proof near`).
3. **Which faces meet** comes from trees over boxes and over triangles, not from meshes of both bodies; only faces near a tool are meshed.
4. **Many tools in one pass** (`boolean_many.rs`, `cut_all`, setting `boolean.way many`): 500 tools are 3 passes. A tool that cannot go together with another one (a
   corner of one nearly on the skin of the other) waits for the next pass; a heap that is refused as a whole goes in halves; what is left goes one by one the ways of before.
   One more tool at the end of the list goes on from the answer before.

The union of tools by pairs in rounds is NOT built: in the passes there was no case left for it. Tools that a pass cannot take are nearly always those that lie flush with a face of
the body, and a union does not change that.

Every stage of one pass (amphora, 100 tools): side by side 0.004 s, which faces meet 1.7, laid flat 0.03, curves 2.0, joined 1.2 to 2.5, proof 1.2 s (1.0 of it along lines).

### What the near proof asks, and what it does not

It asks: every edge of the whole body used once each way, no two parts hanging together by a point; every new face on its surface with its corners and edges and its outlines the right way round;
the triangles of the new faces closed, also against the faces that stayed; each new face holding what its triangles hold; one skin, or no more than one that holds material; along
at least 32 x 32 lines in three directions through every place of a cut the body that the tools leave; the volume that went by the faces equal to that along the lines (3 %).

It does NOT ask, and the whole proof does: whether the faces that the cut did not touch were sound BEFORE it (an edge off its face, a face that cannot be meshed). They were proved when they were
made, or came from a file. Neither proof sees two walls nearer to each other than about three chords of the mesh (0.0015 to 0.06 mm, by the size of the smallest body).

Is it as strict as the whole one? What it took was given to the whole proof every time, and never refused: 1560 heaps of 2 to 7 random tools
(block, tube, ball, twisted vase; 13 of them with one tool left over, most because it would cut the body in two), 252 of 260 cuts of the 52 bodies that the kernel tests the general way with, the amphoras, all examples. Results spoilt on purpose (a face gone or turned over, a hole gone, a corner moved by
0.001 mm, a tool left out, 0.1 mm larger, smaller or beside) were all refused. So `near` is the default. At the export the whole proof is asked once.

### Where the time goes now

- Amphora, 500 tools, 48 s: 25 s the passes, 5 s the ONE tool that they leave (it goes the older way: a curve of it runs almost along an edge), 1.5 s the picture, and about 16 s the 1500 commands that
  place the tools: after every line all rows are laid out anew (`settle`, `placed` clones every part).
- One cut in a body of 960 faces, 1.35 s: 0.26 s the cut, 0.78 s picture, volume and area of the whole body (`stepin::finish`), 0.28 s the old body meshed again to find the colours of its faces.

Next, by what it would bring: the picture and the numbers from what changed only (`mesh_again` is there for fillets); placing many rows without laying out all of them; the coplanar case in `cut_all` (a tool flush with a face still goes one
by one: 60 such holes 2.2 s, as before); holes of bolts in a free-form body in one pass; fuse and common in the near way (they are as before).
