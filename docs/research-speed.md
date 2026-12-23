# Speed of the kernel: what is local, what it costs now (2026-12-23)

The task: an operation on one edge of a body with ten thousand faces should cost about what it costs on a body of twenty faces, plus a search for the
neighbourhood. This file: 1 how it was measured, 2 before and after, 3 where the time went, 4 what is local now and why the proof still
holds, 5 what the app should call differently, 6 what was measured and left, next candidates.

## 1. How it was measured
- Harness: `KERNEL_SPEED=<out> cargo test --profile work --test speed speed -- --ignored --exact` (switches: head of crates/kernel/tests/speed.rs).
  Bodies: made ones, plates with 5 to 500 bosses, 24 bodies from the owner's STEP files, vases with spline walls. Edges and places are seeded.
- Numbers are PROCESSOR time of the thread, the smallest of three runs (over 2 s: one run), so other programs disturb them less. The machine (2
  cores) was busy: load 5 to 14 for "before", 1 to 11 for "after". Expect 10 to 40 % of noise; do not read factors under 1.5 as a gain or a loss.
- Where the time goes: callgrind (valgrind is installed, `perf` is not), and CADASTER_TIMES=1 for the stages of a fillet or chamfer.
- Same results: `KERNEL_SAME=<out>` runs both versions on the same seeded input and compares the bodies with `==`.

## 2. Before and after (milliseconds, mean over the samples)
STEP bodies, chord as in the app:

| body (faces) | read | mesh | volume | fillet | chamfer | second fillet | many at once | cut | drill |
|---|---|---|---|---|---|---|---|---|---|
| basket-d54 v6a (10 893) | 3504 / 1409 | 423 / 161 | 187 / 45 | 1482 / 22 | 1113 / 21 | 1235 / 22 | 1472 / 29 | 1396 / 361 | 788 / 17 |
| tor-fussball (1133) | 242 / 105 | 90 / 55 | 1.6 / 1.0 | 339 / 47 | 284 / 47 | 335 / 41 | 333 / 122 | 210 / 236 | 147 / 70 |
| tt-120 (789) | - | 1413 / 305 | 673 / 130 | none taken | none taken | - | - | 7062 / 540 | 2837 / 6 |
| skadis-200x200x5 (626) | 89 / 41 | 50 / 32 | 0.3 / 0.2 | 308 / 23 | 154 / 18 | 262 / 23 | 3026 / 169 | 335 / 156 | 55 / 1.4 |
| Adapter-PBA-B-v2 (404) | 164 / 66 | 570 / 171 | 166 / 32 | 2192 / 25 | 987 / 9 | 2063 / 25 | 5819 / 132 | 963 / 172 (refused) | 592 / 1.8 |
| a-tablet10-holder (372) | 166 / 63 | 335 / 82 | 145 / 29 | 2162 / 0.7 | 954 / 14 | 2129 / 0.8 | 2128 / 1.7 | 1441 / 93 | 621 / 0.8 |
| ball-joint v2, 2nd (69) | - | 256 / 61 | 155 / 48 | 754 / 165 | refused 600 / 235 | 757 / 153 | 5842 / 1139 | none | none |
| Luftduese-M19.6 (62) | 715 / 289 | 1307 / 591 | 356 / 116 | 4362 / 165 | 2703 / 18 (1) | 2571 / 15 (1) | 12 535 / 94 (1) | 7866 / 2842 | 1556 / 3 |

(1) measured before the last change (spline faces far off asked for their mesh, section 4), which adds up to 140 ms on this body.

All edges of a body (the app's list of edges):

| body (edges) | faces of all: one by one before | now one by one | `edge_faces_all` | chains of all: before | now one by one | `tangent_chains` |
|---|---|---|---|---|---|---|
| basket (35 614) | 140 878 | 39 419 | 75 | 459 370 | 96 450 | 189 |
| tt-120 | 572 | 139 | 74 (2) | 2693 | 717 | 200 (2) |
| a-tablet10-holder | 113 | 46 | 19 (2) | 357 | 131 | 41 (2) |

(2) measured with an earlier build of this work.

Growth: plates with n bosses, one filleted rim of 1 mm on a plate, and on one whose rims are all filleted already. The exponent is taken between
the smallest and the largest body measured:

| operation | faces: before | exponent | after | exponent |
|---|---|---|---|---|
| fillet, plain bosses | 16: 12.0, 46: 43, 206: 214 | 1.1 | 0.86, 0.88, 1.6; 1006: 1.8 | 0.2 |
| fillet, filleted rims | 21: 260, 66: 675, 306: 4709 | 1.1 | 0.67, 4.4, 17.7; 1506: 134 | 1.2 |
| chamfer, filleted rims | 21: 81, 66: 224, 306: 1610 | 1.1 | 2.2, 8.2, 28; 1506: 141 | 1.0 |
| 20 bosses in one step | 46: 14 519, 206: 15 897 | - | 19, 35; 1006: 25 | - |
| 100 and 500 in one step | not run: too long | - | 134 and 801 (1006 faces) | 1.1 in the edges |
| cut by a pin, bosses | 46: 35, 206: 167 | 1.0 | 34, 112; 1006: 542 | 0.9 |
| cut by a pin, filleted rims | 66: 590, 306: 3972 | 1.2 | 79, 365; 1506: 1092 | 0.8 |
| drill, bosses | 16: 0.62, 206: 13.8 | 1.2 | 0.01, 0.38; 1006: 2.4 | 1.3 |

The filleted rims still grow with n for an honest reason: the plate is ONE face with n holes, and it is a face of the rim. The face, not the body, is large.
"20 bosses in one step" was not a matter of n but of pairs: every triangle pair of every two rooms.

The two ladders (1 mm on every edge tried, 321 bodies, no time limit, processor time of the whole run with its own checks). "Identical" means: body by
body the same count of every kind of answer:

| ladder | before | after | answers |
|---|---|---|---|
| fillets, entry point | 30 min 16 s | 4 min 47 s | identical: 5014 taken of 15 841, WRONG 0, PANIC 0 |
| fillets, exact function | 4 min 53 s | 30 s | identical |
| chamfers | 21 min 18 s | 6 min 48 s | identical: 4078 taken of 15 841, WRONG 0, PANIC 0 |

(docs/fillet-ladder.md has 5009 of 15 793: there three bodies ran out of their 120 seconds. Both columns here ran without a limit.)

## 3. Where the time went, and what was done
Bodies compared with `==`; with the final code 3053 fillets and 3053 chamfers on every fifth of the files' bodies (62): no difference. 2040 seeded holes and 1224 seeded booleans on every third (102 bodies): no difference.
1. **Fillets and chamfers**: a check of the whole body per call and per chain, the fine mesh of the whole body for the room test, whole meshes at two
   chords, the search for the faces of an edge by scanning all faces. One edge of Duese-1 took 19 s, its local work under 0.05 s.
2. **Several rims in one step**: `rooms_free` measured every triangle pair of every two rooms. Boxes and a tree.
3. **Ends in a round wall** (`wall_free`): each of 256 pieces of each edge of the wall against each of 128 triangles, 97 % of a chamfer of 1.9 s. A tree.
4. **Spline surfaces**: evaluating them was 67 % of a cut. The same quotients were divided up to three times over. Now each once, for degrees 1 to 5
   compiled in: the same numbers to the last bit, 3 times faster. This alone made mesh, volume and reading 2 to 4 times faster.
5. **Seeds and edges on spline faces** worked out again for every point or measure: kept in the map of the body, noted while meshing.
6. **`bore`, `drill`, `walls`, pockets and bosses beside round faces**: a mesh of the whole body with volume and area to trust it. Now the faces near the hole.
7. **Booleans**: mesh of both bodies and the result, volume three times, lines through the result, 400 test points through all faces.
8. **Reading**: names, numbers and the table of entities. Half of the time on the 19 MB file.
Copies of the body per fillet: before 2 and one per chain, now 1 for the first chain and one for each further one.

## 4. Why a local proof is enough
A new body is proven to be as good as the old one: the old one was given as good, and what is new is proven anew.
- **Closed shell**: every edge of the WHOLE new body is looked at (`check_quick`, 6 ms for 35 614 edges): used once each way.
- **Closed mesh**: an edge is cut into the same pieces for both its faces. So the triangles of a face that did not change are those of the old mesh; the
  new mesh closes where the changed faces close among themselves and against the pieces of their border (`part_closes`). Two faces could also
  share a side inside both: `sharers` finds the faces for which that is possible and takes them in.
- **From outlines**: refining a filled face only splits triangles or turns sides that are not on the outline; if the outline fill closes, the fine one does.
- **Volume** is a sum over faces: unchanged ones cancel, exactly. Measured from a point near the change, so the digits are better than before.
- **Room free**: the box of a face is never smaller than the face. A face whose box is apart from every triangle of the room's skin by more than the
  test's margin and the room's width can neither touch it nor lie in it. A spline surface is covered by hulls that are halved where they are too coarse.
- **The ball and its own two faces**: for a plane, cylinder, cone, ball or ring the distance of the centre to the whole surface is known; no mesh needed.
- **A cut**: the lines that test it meet only faces in three beams through the place of the cut; these are meshed, the lines are the same kind of test. One
  skin: a place just under a face must be inside and one just over it outside (volume of all skins where there are several). Each new face must have
  the flux of its own triangles, which is sharper than the old 1 % of the whole volume.
- **How loosely a file is made** counts for the whole body in the first version (it allows joints as far apart as the loosest place). The near faces are
  asked first; only where they do not allow what is found is the whole body asked (`loosely`). Leaving that out refused 19 chains that were taken before.
- **Faults far away**: the first versions refuse when ANY face cannot be meshed. Of the bodies in the files (three per file) one has such a face, a spline face with
  eleven edges. So spline faces with a long outline are still meshed, all of them, by their outlines (`splines_mesh`); a cut still measures the whole result.
  Not asked any more: a fault in a far face of another kind, or in a spline patch of four edges or fewer. None is known; the result would be a body where
  there was a refusal, never the other way round.
- **Edges that lie in a plane with the triangle** they are tested against: `seg_tri_dist` hangs on rounding there and may answer 0 from afar. That refuses 19 chamfers
  of the ladder with `FilletBlocked`, wrongly as far as one can see. The fast version repeats that answer, on purpose: same results came first.
- **Borderline pairs of a cut**: where a finer mesh might tell otherwise whether two faces meet, the first version decides (the order of the pairs is the order of the loops).

## 5. For the app: what to call differently
None of this is done; the app was only read. In the order of gain:
1. `fillet.rs`, `rows`: one `let faces = kernel::edge_faces_all(body);` before the loop, `faces[k]` in place of `edge_faces_any(body, EdgeId(k))`. On the basket 141 s before, 0.08 s then.
2. `fillet.rs`, `chains` (and the loop near `known.extend(tangent_chain..)`): one `let all = kernel::tangent_chains(body)?;`, then `all.of_edge(EdgeId(k))`. The
   filter by directions is not needed any more. 459 s before, 0.19 s then.
   Both results are plain data without a borrow: keep them with the body as long as `own_body` gives the same one (panel and list ask again and again).
3. `stepin.rs`, `finish` and `part_of`: `let (mesh, volume, area) = body.mesh_and_measures(chord, kernel::MESH_REL)?` in place of `mesh_checked_rel`, `volume_measured`, `area_measured`.
   The same numbers; tt-120 719 ms to 427, basket 319 to 192 (the old three calls together: 610 and more for mesh and volume alone).
4. After a fillet, chamfer, hole or pocket: `new.mesh_again(&old, &old_mesh, chord, rel)` with the UNPLACED mesh of the body before. It meshes the changed faces
   only: basket 13 ms, tt-120 15 ms, Adapter 3 ms. It falls back to a whole mesh by itself. Not for the result of `combine`: that numbers anew. For the kept body per step
   (IMPROVEMENTS.md, 16) keep: body, mesh, `Chains`, the faces of the edges.
5. `stepin.rs`, `combined_well`: meshes the result, measures three bodies and makes a second boolean (`Common`) to test the first. `combine` proves its result; the second
   boolean at least can go. `hole_is_clear` meshes the whole body for every hole: `body.walls(..)` asks the same of the faces near by.
6. `model.rs`, `kernel_drill`: `body.clone().drill(.., from + hair, to - hair) == Ok(0)` is `body.walls(..) == Ok(vec![])` without the copy.
7. `model.rs`, `drill_along_z`: `body.mesh(0.05)` for every hole, only to find where the axis goes in and out. Trying `kernel_drill` first avoids it, but numbers the new faces
   otherwise: check that nothing refers to them.
8. `model.rs`, `build`: `body.mesh(1.0)` only for the box around the body. The fine mesh is made right after it; the box can come from the previous step's reach, or one mesh can go.
9. The fasteners' own files hold no kernel calls: their holes all go through `drill` and `kernel_bore` in model.rs. Bolts last or first no longer matters much for the drill itself.

## 6. Measured and left, next candidates
| what | now | idea | expected |
|---|---|---|---|
| cut of bodies with planes, cylinders and cones only (`combine_known`) | 1000 faces 0.5 s; bodies under 200 faces as before | load and split only near faces; must keep the numbering | 3 to 10 times |
| cut of a large face with many holes | 0.4 to 1 s | find a sample place without 32 columns through the whole face | 2 times |
| spline walls: chamfer of a vase rim | 1.2 to 2.1 s (5 to 9 before) | fewer sections, the section taken along the rim by interpolation | 3 times |
| volume of the room at round ends | up to half of a chain fillet on splines | interpolate the path at 16 places in place of 46 000 solutions | 2 times |
| fillet on one vase (roundwall) | 3.2 s (10.3 before) | same as above | 2 to 3 times |
| cut of Duese-1, Luftduese, tt-120 | 5.0, 2.8, 0.5 s | the near mesh is refined up to the whole spline face: refine only in the beams | 5 times |
| read of the 19 MB file | 1.4 s | values in one list in place of a list per entity; do not take the tree apart at the end | 1.5 times |
| planar bodies (`boolean.rs`) | untouched | boxes before the pair loop | small bodies: nothing |
| mesh of a whole body | 3 times faster by the evaluation only | faces on two threads | 2 times |
| the flat boolean's and `feature`'s checks on upright bodies | cheap | - | - |

## 7. A hole with an array on a ribbed vase (0.0.74, the program)
### How it was measured
Processor time of `cadaster --run` with growing prefixes of a script (a command's cost is the difference), 3 repeats, the smallest and the spread. The machine has 2 cores and was
never quiet (load 3 to 7). `perf` is not installed and callgrind is too slow here: a small SIGPROF sampler loaded with LD_PRELOAD gave the profile, gdb breakpoints the call counts,
`CADASTER_TIMES=1` the stages of a boolean.

### Before and after, processor seconds (spread in brackets)
| case, step | before | after |
|---|---|---|
| ribbed vase (67 faces): vase.make | 1.97 (+0.78) | 1.46 (+0.49) |
| negative hole through the wall | 4.04 | 1.66 |
| array of 8 | 5.90 | 1.37 |
| together | 11.91 (+0.55) | 4.49 (+0.31) |
| hole in the floor of that vase (the older `combine`): vase.make | 2.57 | 1.75 |
| the hole | 9.67 | 2.24 |
| array of 6 | 11.46 | 3.32 |
| together | 23.70 (+0.43) | 7.31 (+0.07) |
| example `vase-with-holes` (round walls, splines): together | 2.65 | 1.70 |
| round vase with cylinder walls, hole, array of 8: together | 0.92 | 0.85 |

The worker's 54 s were not reproduced: the same steps took 10 to 12 s here before any change.

### Growth with faces and holes (star section, round 2, twist 90, height 100)
| points, faces of the vase | holes | vase.make | first hole | array | together, before -> after |
|---|---|---|---|---|---|
| 6, 51 | 8 | 0.43 -> 0.24 | 0.84 -> 0.26 | 1.46 -> 0.68 | 2.73 -> 1.18 |
| 12, 99 | 4 | 0.95 -> 0.60 | 1.43 -> 0.45 | 2.88 -> 0.70 | 5.26 -> 1.75 |
| 12, 99 | 8 | 1.12 -> 0.78 | 1.90 -> 0.52 | 3.12 -> 0.98 | 6.14 -> 2.28 |
| 12, 99 | 16 | 1.11 -> 0.81 | 1.98 -> 0.60 | 7.29 -> 1.41 | 10.38 -> 2.82 |
| 24, 195 | 8 | 2.29 -> 1.65 | 4.53 -> 1.53 | 6.44 -> 1.92 | 13.26 -> 5.10 |

Every step still grows about in proportion to the faces of the vase: the picture, the check and the measures walk all faces. They only no longer work each one out anew.
(vase.make itself was not the target; part of its difference is the faster normals, part is the noise of the machine.)

### Where the time went (ribbed vase, 9.6 s sampled)
1. The spline faces of the whole body were followed (edges laid on the surface) and meshed again and again, although a hole changes few of them: meshing 6.4 s of 9.6 (67 %),
   following the edges 3.0 s (32 %, inside and outside the meshing), 1408 faces meshed and 2340 followed in one script.
2. Finishing each new body (picture, volume 1.0 s, area 0.5 s, normals 0.7 s).
3. Asking whether each tool of the array reaches the body meshed the bare vase once per tool: 1.5 s.
4. Not the cause, although suspected: the array is one `cut_many` (not 8 cuts); faces are box-tested against the tool first (pairs: milliseconds); the vase is not built again
   when a hole moves; the general way is taken first near free-form walls.

### What was done
- `kernel/src/face_kept.rs`: what was worked out about a spline face is kept, found again by comparing all of its geometry: the followed edges, the triangles for given edge
  points and chord, the integrals, the slits, the passed check. The old functions are unchanged but for calling the kept following; `tests/kept.rs` and `kept_note` compare to the bit.
  The store is per thread, at most about 100 MB (the process went from 205 to 230-265 MB on the ribbed vase).
- The app's normals by a counting sort (`normals_sorted`, same sums in the same order).
- Setting `move.cut release` (default): while a handle is dragged nothing is cut; one cut at the drop. A live step (mean of three) costs 0.4 s for one hole, 3.6 before, and 1.0 s with 8 holes, 3.4 before.
- Count tests in place of clocks: `combining_tests::a_cut_of_a_vase_and_of_its_array_does_no_work_twice`, `move_tests::a_drag_of_a_negative_body_cuts_once_at_the_drop`,
  `kept::only_changed_faces_are_worked_out_again`.
- Proof: the STEP files of all 38 example scripts and of the four cases are byte for byte those of the old program and OpenCascade finds them valid.

### Measured and left
- vase.make: about 1.5 s for 67 faces, more than half of it the first meshing. Nothing can be kept there; faces on two threads would be the way.
- A boolean meshes at chords of its own, so faces not yet seen at that chord are meshed once more (the followed edges are reused).
- The older way (holes not near a free-form wall): `local.rs`, `Side::near` meshes the faces near by at a chord that depends on the pair (34 % of what is left in the floor case), and
  `stepin.rs`, `combined_well` makes a second boolean as a check. Kept: it is a check.
- Volume and area of a face are integrated about the middle of the body's vertices; a cut that moves that point has them integrated anew for every face.
