# Magic numbers: the survey and the table (carried to 0.0.93)

Files: this text; `magic-numbers-entries.tsv` (every entry with its comment); `magic-numbers-places.tsv` (every place).
Run again from the root: `python3 -I tools-scratch/cand.py . > tools-scratch/cand.full.tsv; python3 tools-scratch/port.py; python3 tools-scratch/doc.py`.
The classification is by hand (tools-scratch/codes/), carried from 0.0.90 by tools-scratch/port.py: after the code moves, new or moved places must be classified anew.

## Totals

- Candidate literals outside tests: 3618. Not thresholds (true constants, fixed geometry loops, ray directions, quadrature nodes, layout): 968.
- Thresholds: **2644 places in 1111 entries**; unclassified: 6 places.
- **Sharp** entries (decide equal/zero/parallel, stop an iteration, guard): 224 entries, 1163 places. The rest are knobs (samples, steps, mesh, marching, result checks): 887 entries, 1481 places.
- Named constants among the entries: 131 (their further uses are counted in `uses`, not in `places`).
- Candidates in test code (out of scope, not listed): kernel 389, sketch 4, app 555.
- Form: `scaled` = the literal is multiplied by a size or another value, so it is relative although it looks absolute.
  This matters for tying entries to a model precision: a scaled and an absolute place of one entry do not mean the same.

| class | kernel | sketch | app | entries |
|---|---|---|---|---|
| length | 331 | 0 | 239 | 129 |
| relative | 336 | 9 | 45 | 180 |
| angle | 247 | 0 | 97 | 141 |
| mesh | 242 | 0 | 34 | 138 |
| guard | 113 | 3 | 70 | 20 |
| march | 128 | 0 | 37 | 113 |
| param | 121 | 0 | 25 | 50 |
| samples | 125 | 0 | 16 | 107 |
| steps | 93 | 3 | 10 | 80 |
| iterate | 83 | 1 | 20 | 37 |
| output | 7 | 0 | 76 | 38 |
| limit | 65 | 0 | 7 | 59 |
| area | 18 | 0 | 13 | 8 |
| square | 9 | 0 | 18 | 8 |
| volume | 3 | 0 | 0 | 3 |
| total | 1921 | 16 | 707 | 1111 |

The app column covers the geometry files of crates/app/src (list: APP_GEOM in tools-scratch/cand.py) and the add-ons; window layout, colours and timings were left out.

## Hierarchy

`numbers.<class>.<meaning>.<place>` (4 levels). Class and meaning say what is compared; place is the part of the program that
holds most of the places (boolean, round, fillet, mesh, model, ...), plus the name of the constant or, for knobs, of the function.
One entry = one meaning with one value (knobs: and one part), so an entry can be changed without changing what else is computed.

| class.meaning | unit | role | entries | places | what it compares; larger / smaller |
|---|---|---|---|---|---|
| angle.full_turn | rad | decides equal/not | 6 | 33 | A sweep is a full circle / an angle is zero. Larger: arcs with a small gap close. Smaller: full circles are read as arcs. |
| angle.limit | other | chooses a branch | 79 | 113 | A limit of angle, lean, turn or triangle shape that picks a branch or refuses. Its effect differs by place; see the functions. |
| angle.mesh_step | rad | effort/fineness | 4 | 4 | Angle of one slice of an approximation. |
| angle.parallel | sine | decides equal/not | 15 | 135 | Two directions are parallel (cross product, component or determinant of unit vectors). Larger: slightly tilted faces count as parallel. Smaller: computed parallels are seen as crossing. |
| angle.same_direction | 1-cosine | decides equal/not | 14 | 27 | Two unit directions point the same (or opposite) way: |dot| near 1. Larger: faces of different direction merge. Smaller: rounding splits one direction into two. |
| angle.sharp_edge | sine/cos | chooses a branch | 13 | 14 | From this angle an edge counts as sharp, convex or leaning rather than smooth. |
| angle.square | cosine | decides equal/not | 5 | 11 | Two directions are at right angles (dot product near 0). Larger: tilted counts as square. Smaller: square ones are not recognised. |
| angle.tangent | sine | chooses a branch | 5 | 7 | Faces or ways are tangent (no clean crossing). Larger: flat crossings are handled as tangent. Smaller: the tracer meets ill-conditioned crossings. |
| area.zero | mm2 | decides equal/not | 8 | 31 | An area (of a face, loop, triangle) is nothing. Larger: thin real faces are dropped. Smaller: slivers survive. Sign tests use it too. |
| guard.clamp | other | guard | 2 | 2 | Floor under an argument of a square root or an arc function. |
| guard.direction | mm|1 | guard | 6 | 35 | A vector shorter than this has no direction. Larger: short real directions are refused or replaced. Smaller: a noise direction is normalised. |
| guard.division | other | guard | 12 | 149 | Floor under a divisor or length before normalising, so that no NaN appears. It should never decide anything. |
| iterate.integral | rel|mm3 | stops an iteration | 16 | 28 | Accuracy asked of a numeric integral or a search by halves; values this small are zeroed in it. |
| iterate.param_still | 1 | stops an iteration | 5 | 21 | Newton / bisection / golden section stops when the parameter no longer moves. Larger: coarse answers. Smaller: runs to the step limit. |
| iterate.residual | mm | stops an iteration | 16 | 55 | An iteration is converged (distance left), or a result this far off is rejected. Larger: rough points accepted. Smaller: good points rejected, loops run full. |
| length.contact | mm | decides equal/not | 30 | 66 | Two things touch or a gap is zero (clearance, grazing, tangent contact). Larger: close bodies are refused or taken as touching. Smaller: touching ones are taken as apart and the result is broken. |
| length.lies_on | mm | decides equal/not | 20 | 131 | A point lies on a line, plane, surface or axis. Larger: near misses count as contact. Smaller: points computed to lie there are reported off it. |
| length.margin | mm | chooses a branch | 29 | 63 | Margin added round a box, sheet or interval before asking "inside / near". Larger: more candidates, slower. Smaller: a candidate on the rim is missed. |
| length.same_geometry | mm | decides equal/not | 16 | 89 | Two radii, offsets, centres or boxes are the same: faces and edges are treated as one geometry. Larger: distinct surfaces are merged. Smaller: equal surfaces stay two, the boolean refuses. |
| length.same_point | mm | decides equal/not | 14 | 95 | Two points (or ends) nearer than this are one point. Larger: separate vertices are glued, small features vanish. Smaller: one corner computed twice stays two, loops do not close. |
| length.smallest_size | mm | limit/refusal | 13 | 77 | A size (radius, height, width, thickness) below this is refused or not made. Larger: legal small parts are refused. Smaller: degenerate parts reach the builders. |
| length.zero_edge | mm | decides equal/not | 7 | 49 | An edge, segment or distance shorter than this counts as nothing. Larger: real short edges are dropped. Smaller: slivers with no direction get through. |
| limit.largest_size | mm | limit/refusal | 11 | 14 | A coordinate or size beyond this is refused or means "far". |
| limit.most | count | limit/refusal | 48 | 58 | Cap of depth, nodes, triangles or list length; beyond it the work stops or is refused. |
| march.derivative_step | mm | effort/fineness | 4 | 4 | Finite difference step on a surface patch. |
| march.nudge | mm | chooses a branch | 14 | 19 | A small shift off a degenerate place (point moved to test a side, shear to retry a triangulation). |
| march.reach | mm|factor | chooses a branch | 27 | 42 | How far a found point may be from the asked one and still be taken (loose match / search radius). |
| march.step | mm|factor | effort/fineness | 68 | 100 | Step length of a marcher or probe: the start, growth, shrink, smallest step, or a small offset tried. |
| mesh.chord | mm | effort/fineness | 54 | 117 | How far (mm, or a part of the size) a mesh may lie from the true surface where the kernel meshes for itself (checks, pictures, default when none is asked). |
| mesh.heuristic | factor | effort/fineness | 65 | 133 | Factor of a meshing or fitting rule (part of the chord, of the edge, shape quality). |
| mesh.segments | count | effort/fineness | 19 | 26 | Fewest / most straight pieces for a curve. |
| output.rounding | factor|mm | rounds output | 23 | 65 | Rounding of a number for a text, a key or a file; changes no geometry by itself (keys do affect matching). |
| output.screen | px | rounds output | 15 | 18 | Picking or drawing distance on the screen: not a threshold of the geometry; candidates to stay where they are. |
| param.difference_step | 1|mm | effort/fineness | 16 | 20 | Step of a finite difference or of a probe along a curve. Too large: wrong slope. Too small: rounding noise. |
| param.inside | 1 | chooses a branch | 27 | 51 | A parameter or barycentric weight is distinct from another / inside the range with this room. Larger: close cuts merge. Smaller: duplicates stay. |
| param.range_end | 1 | decides equal/not | 7 | 75 | A parameter or angle lies on the end of its range [t0,t1]. Larger: cuts near an end are taken as the end. Smaller: an end computed with rounding falls outside. |
| relative.conic_coefficient | 1 | chooses a branch | 4 | 10 | A coefficient of the plane-cone conic is zero: chooses circle / ellipse / parabola / hyperbola / lines. |
| relative.degenerate | 1 | guard | 14 | 41 | A determinant, pivot or sine relative to the sizes is zero: the system has no clean solution. Larger: skewed but solvable cases are given up. Smaller: noise is solved. |
| relative.factor_on_tolerance | factor | chooses a branch | 73 | 168 | A multiple (or part) of another tolerance. It must keep its ratio to that tolerance. |
| relative.grazing_ray | 1 | chooses a branch | 1 | 3 | A ray grazes a curved face (discriminant near 0): another ray direction is taken. |
| relative.result_check | rel | chooses a branch | 88 | 168 | A result (volume, area, length, uniformity) agrees with what was expected within this. Larger: wrong bodies pass. Smaller: sound bodies are refused. |
| samples.along | count | effort/fineness | 93 | 122 | Places sampled along a curve, face or list. More: finds smaller features, slower. |
| samples.grid | count | effort/fineness | 14 | 19 | Size of a search or ray grid, or a cell. |
| square.zero | mm2 | guard | 8 | 27 | A squared length that is zero (the segment is a point). Larger: short segments are treated as points. Smaller: division by almost nothing. |
| steps.bisection | count | stops an iteration | 22 | 25 | Most bisection, golden-section or walking steps. |
| steps.newton | count | stops an iteration | 26 | 39 | Most Newton (or secant, fixed point) steps. |
| steps.retries | count | limit/refusal | 32 | 42 | Most rounds, passes or retries of a repair or search. |
| volume.zero | rel | decides equal/not | 3 | 3 | A volume relative to the operands is nothing (no outer body, empty result). |

## Conflicts: one meaning, different values

Every value is kept as it is; the entries stand beside each other. `value x places`. Only the sharp meanings are listed: knobs differ by design.

| meaning | values x places |
|---|---|
| angle.full_turn (6 values) | 1e-12 x6, 1e-9 x19, 2e-9 x1, 1e-7 x1, 1e-6 x5, 0.0001 x1 |
| angle.parallel (14 values) | 1e-14 x3, 1e-12 x40, 1e-11 x2, 1e-10 x7, 1e-9 x59, 1e-8 x1, 1e-7 x3, 1e-6 x12, 1e-5 x1, 0.0001 x1, 0.001 x2, 0.02 x2, 0.999 x1, 0.9999 x1 |
| angle.same_direction (14 values) | 1e-12 x4, 1e-9 x2, 1e-8 x1, 0.00087 x1, pi/1800 x1, 0.3 x1, 0.8 x1, 0.9 x8, 0.9962 x1, 0.997 x1, 0.999 x2, 0.9999 x1, 0.99996 x1, 0.999999 x2 |
| angle.square (5 values) | 1e-10 x1, 1e-9 x5, 1e-6 x3, 0.0001 x1, 0.001 x1 |
| area.zero (8 values) | 1e-300 x1, 1e-18 x1, 1e-16 x1, 1e-14 x3, 1e-12 x13, 1e-10 x3, 1e-9 x8, 0.001 x1 |
| guard.direction (6 values) | 1e-300 x3, 1e-24 x1, 1e-14 x4, 1e-12 x16, 1e-9 x9, 0.001 x2 |
| guard.division (12 values) | 1e-300 x87, 1e-18 x2, 1e-15 x3, 1e-12 x16, 1e-9 x31, 4e-9 x1, 1e-6 x1, 0.001 x3, 0.05 x1, 0.25 x1, 0.75 x1, 1 x2 |
| iterate.param_still (5 values) | 1e-16 x5, 1e-15 x8, 1e-14 x2, 1e-13 x4, 1e-9 x2 |
| iterate.residual (13 values) | 1e-15 x2, 1e-14 x4, 1e-13 x10, 1e-12 x5, 1e-11 x5, 1e-10 x5, 1e-9 x11, 1e-8 x3, 3e-8 x1, 1e-7 x3, 1e-6 x3, 0.001 x2, 0.5 x1 |
| length.contact (17 values) | 1e-12 x1, 1e-9 x18, 1e-8 x1, 1e-7 x9, 4e-7 x1, 1e-6 x14, 1e-5 x7, 5e-5 x1, 0.0001 x3, 0.0002 x1, 0.001 x2, 0.0035 x1, 0.01 x1, 0.05 x2, 0.1 x2, 0.95 x1, 2 x1 |
| length.lies_on (18 values) | 1e-13 x1, 1e-12 x2, 1e-11 x5, 1e-10 x2, 1e-9 x25, 2e-9 x1, 1e-8 x2, 1e-7 x22, 2e-7 x1, 5e-7 x1, 1e-6 x40, 2e-6 x1, 1e-5 x16, 0.0001 x4, 0.001 x5, 0.0035 x1, 0.02 x1, 0.05 x1 |
| length.same_geometry (11 values) | 1e-13 x1, 1e-12 x23, 1e-11 x1, 1e-9 x28, 1e-7 x7, 1e-6 x20, 2e-6 x1, 1e-5 x5, 0.0001 x1, 0.001 x1, 0.002 x1 |
| length.same_point (6 values) | 1e-12 x3, 1e-9 x50, 1e-8 x2, 1e-7 x11, 1e-6 x28, 1e-5 x1 |
| length.smallest_size (9 values) | 1e-15 x1, 1e-12 x2, 1e-9 x25, 1e-8 x1, 1e-6 x23, 1e-5 x3, 0.0001 x2, 0.001 x18, 0.01 x2 |
| length.zero_edge (7 values) | 1e-14 x1, 1e-12 x15, 1e-9 x21, 1e-7 x1, 1e-6 x8, 2e-5 x1, 0.0001 x2 |
| param.range_end (7 values) | 1e-12 x22, 1e-10 x1, 1e-9 x32, 2e-9 x2, 1e-6 x16, 0.0001 x1, 0.001 x1 |
| relative.conic_coefficient (4 values) | 1e-11 x2, 1e-9 x3, 1e-7 x4, 1e-6 x1 |
| relative.degenerate (14 values) | 1e-24 x1, 1e-20 x1, 4.5e-16 x1, 1e-14 x6, 1e-12 x10, 1e-11 x1, 1e-10 x2, 1e-9 x7, 1e-8 x1, 1e-7 x2, 1e-6 x4, 0.0001 x2, 0.001 x2, 0.1 x1 |
| square.zero (8 values) | 1e-300 x5, 1e-30 x6, 1e-24 x1, 1e-20 x2, 1e-18 x2, 1e-12 x9, 1e-7 x1, 1e-6 x1 |
| volume.zero (3 values) | 1e-300 x1, 1e-12 x1, 1e-9 x1 |

## The ten most dangerous entries (or groups), and why

1. `length.same_point.boolean_snap` SNAP 1e-7 (boolean_pool; 50 further uses) with BAND 4e-7: decides which corners are one
   vertex. Elsewhere the same question has 1e-9 (43 places), 1e-8, 1e-6 and 1e-5: a point merged by one builder is two to the next.
2. `length.same_geometry.boolean_same` SAME 1e-6 and `length.contact.boolean_close` CLOSE 1e-5 (boolean_touch): between them the
   boolean refuses (NearlySame). This is the band of the owner's complaint; SAME is 10 x SNAP and 1000 x the 1e-9 builders.
3. `length.contact.boolean_near` NEAR 1e-5 (boolean_any; 48 further uses): "nothing is decided about points nearer than this",
   multiplied by 2, 10, 100 in many places (entries of relative.factor_on_tolerance).
4. `length.same_point.solids_tol` geom::TOL 1e-7 (129 further uses): the most used constant; 2d outlines, chamfer, revolve,
   teeth and vase all judge with it. Raising it changes all of them at once; it should be split before it is tied to a model.
5. `length.same_geometry` 1e-9 (radius, axis, centre equal; 25 places) against 1e-7 (round) and 1e-6 (repeats, fillet, app):
   a cylinder read from STEP with 1e-8 error is "the same" to one function and another surface to the next.
6. `angle.parallel` 1e-12 (38 places), 1e-9 (55), 1e-6 (12), 1e-10 (7): axes turned by rounding (1e-11 rad) are parallel for
   the boolean and skew for mirror or region. Over 100 mm a sine of 1e-9 is 1e-7 mm, the size of SNAP.
7. `length.lies_on` 1e-6 (40 places), 1e-7 (19), 1e-9 (24), 1e-5 (16): "point on the face" differs by 4 orders of magnitude;
   round::inside takes 1e-5 on the surface and 1e-4 round its box.
8. `param.range_end` 1e-12, 1e-9, 1e-6 on curve parameters: absolute on a unitless number, so the length it stands for grows
   with the edge: on a 1000 mm edge 1e-6 of [0,1] is 1e-3 mm, far above every same-point tolerance.
9. `iterate.residual.fillet_general_tolerance` 1e-6 and `lies_on.boolean_fit` / FIT 2e-7: the error that built edges are
   allowed to have. Any "same" tolerance set below them makes the kernel refuse its own results.
10. `relative.result_check` 1e-9 of a volume or area (boolean, bore, tray, gears, stepin) and 1e-6 (boolean_touch, proofs):
    a result that is sound but built with a coarser zero fails the check and is refused. A looser model precision must loosen
    these with it.

## The table: sharp entries

Comment of each: the row of its class.meaning above; `where` says the files. ratio = value / 1e-9 mm (lengths). sc = scaled places, uses = further uses of a named constant.

### angle.full_turn [rad]

| place | value | ratio | n | sc | uses | where |
|---|---|---|---|---|---|---|
| solids_on | 1e-12 |  | 6 | 0 |  | arcs 4, round_geo 1, +1 files |
| solids | 1e-9 |  | 19 | 0 |  | regions 4, round_measure 2, +9 files |
| solids_edge_box | 2e-9 |  | 1 | 0 |  | boxes 1 |
| model | 1e-7 |  | 1 | 0 |  | model 1 |
| boolean | 1e-6 |  | 5 | 0 |  | boolean_touch 2, curved 1, +2 files |
| addons | 0.0001 |  | 1 | 0 |  | vase 1 |
### angle.parallel [sine]

| place | value | ratio | n | sc | uses | where |
|---|---|---|---|---|---|---|
| step | 1e-14 |  | 3 | 0 |  | step_swept 1, turned_conic 1, +1 files |
| solids | 1e-12 |  | 40 | 12 |  | mirror 4, region 3, +20 files |
| solids_tooth_walls | 1e-11 |  | 2 | 1 |  | teeth 1, turned_conic 1 |
| round | 1e-10 |  | 7 | 2 |  | round_pair 2, fastener 1, +4 files |
| model | 1e-9 |  | 58 | 10 |  | fillet 4, round_pair 4, +33 files |
| solids_parallel | 1e-9 |  | 1 | 0 | 2 | drill 1 |
| round_intern | 1e-8 |  | 1 | 1 |  | round_geo 1 |
| fillet | 1e-7 |  | 3 | 1 |  | fillet_ring 1, round_arr 1, +1 files |
| boolean | 1e-6 |  | 12 | 3 |  | boolean_touch 2, step_read 2, +8 files |
| model_side_of_face | 1e-5 |  | 1 | 0 |  | doc_lean 1 |
| defeature_rings | 0.0001 |  | 1 | 0 |  | defeature 1 |
| solids_turned | 0.001 |  | 2 | 1 |  | curved 1, trim 1 |
| defeature | 0.02 |  | 2 | 0 |  | defeature_move 1, defeature_words 1 |
| window | 0.999 |  | 1 | 0 |  | hole_panel 1 |
| model_square_axes | 0.9999 |  | 1 | 0 |  | model 1 |
### angle.same_direction [1-cosine]

| place | value | ratio | n | sc | uses | where |
|---|---|---|---|---|---|---|
| boolean_stacked | 1e-12 |  | 4 | 0 |  | boolean_any 2, round 2 |
| boolean_stacked_2 | 1e-9 |  | 2 | 0 |  | boolean_any 1, vase 1 |
| fillet | 1e-8 |  | 1 | 0 |  | fillet_general_lay 1 |
| fillet_kink | 0.00087 |  | 1 | 0 | 0 | fillet_general_lay 1 |
| fillet_smooth | pi/1800 |  | 1 | 0 | 6 | fillet 1 |
| defeature | 0.3 |  | 1 | 1 |  | defeature_way 1 |
| local | 0.8 |  | 1 | 0 |  | local_trace 1 |
| boolean | 0.9 |  | 8 | 2 |  | boolean_touch 3, boolean_any_trim 1, +4 files |
| fillet_wide | 0.9962 |  | 1 | 0 | 0 | fillet_general_path 1 |
| defeature_free | 0.997 |  | 1 | 0 |  | defeature_way 1 |
| sheet_app | 0.999 |  | 2 | 0 |  | boxwrap 2 |
| model | 0.9999 |  | 1 | 0 |  | moving 1 |
| fillet_narrow | 0.99996 |  | 1 | 0 | 0 | fillet_general_path 1 |
| addons | 0.999999 |  | 2 | 0 |  | vase 2 |
### angle.square [cosine]

| place | value | ratio | n | sc | uses | where |
|---|---|---|---|---|---|---|
| solids_square | 1e-10 |  | 1 | 0 | 4 | drill 1 |
| round | 1e-9 |  | 5 | 1 |  | round_pair 2, boolean_touch 1, +2 files |
| round_edge_seg | 1e-6 |  | 3 | 2 |  | round 2, trim 1 |
| model_square | 0.0001 |  | 1 | 0 | 0 | model 1 |
| round_plane_cyl | 0.001 |  | 1 | 0 |  | round_pair 1 |
### area.zero [mm2]

| place | value | ratio | n | sc | uses | where |
|---|---|---|---|---|---|---|
| sheet_app_centroid | 1e-300 |  | 1 | 0 |  | trim 1 |
| mesh | 1e-18 |  | 1 | 1 |  | mesh_any 1 |
| mesh_mesh_face_curved | 1e-16 |  | 1 | 0 |  | mesh_curved 1 |
| sheet_app_subtract_loops | 1e-14 |  | 3 | 0 |  | trim 3 |
| boolean | 1e-12 |  | 13 | 4 |  | round_arr 4, boolean_any 1, +8 files |
| sheet_app_rebuild | 1e-10 |  | 3 | 0 |  | trim 3 |
| sheet_app | 1e-9 |  | 8 | 3 |  | trim 2, regular_mesh 1, +5 files |
| solids | 0.001 |  | 1 | 1 |  | normals 1 |
### guard.direction [mm|1]

| place | value | ratio | n | sc | uses | where |
|---|---|---|---|---|---|---|
| sheet_app | 1e-300 |  | 3 | 0 |  | measure 1, flange 1, +1 files |
| mesh | 1e-24 |  | 1 | 0 |  | mesh_curved 1 |
| model | 1e-14 |  | 4 | 0 |  | model 4 |
| solids | 1e-12 |  | 16 | 0 |  | boxes 2, eq 2, +11 files |
| boolean | 1e-9 |  | 9 | 1 |  | clear 2, boolean_any_trim 1, +6 files |
| window | 0.001 |  | 2 | 0 |  | handle 2 |
### guard.division [other]

| place | value | ratio | n | sc | uses | where |
|---|---|---|---|---|---|---|
| mesh | 1e-300 |  | 87 | 0 |  | regular_mesh 11, drill 8, +39 files |
| spline | 1e-18 |  | 2 | 0 |  | spline_surface 1, asked 1 |
| model | 1e-15 |  | 3 | 1 |  | pulling 2, boolean_any_trim 1 |
| window | 1e-12 |  | 16 | 1 |  | boolean_any_trim 2, lean 2, +10 files |
| mesh_bend | 1e-9 |  | 31 | 1 |  | app 5, regular_mesh 4, +17 files |
| solids | 4e-9 |  | 1 | 0 |  | teeth 1 |
| boolean | 1e-6 |  | 1 | 0 |  | boolean 1 |
| drawing | 0.001 |  | 3 | 0 |  | regions 2, boolean_touch 1 |
| fillet | 0.05 |  | 1 | 0 |  | fillet_general_room 1 |
| boolean_size_of_turn | 0.25 |  | 1 | 0 |  | boolean_any_trim 1 |
| mesh_aspect | 0.75 |  | 1 | 0 |  | even_fill 1 |
| mesh_even_flats | 1 |  | 2 | 0 |  | even_fill 1, deleting 1 |
### iterate.param_still [1]

| place | value | ratio | n | sc | uses | where |
|---|---|---|---|---|---|---|
| solids | 1e-16 |  | 5 | 0 |  | span 3, spline 1, +1 files |
| boolean | 1e-15 |  | 8 | 5 |  | boolean_touch 3, defeature_way 1, +4 files |
| boolean_locate | 1e-14 |  | 2 | 2 |  | boolean_any_trim 1, fillet_general_room 1 |
| boolean_through | 1e-13 |  | 4 | 2 |  | boolean_many 2, regular_mesh 2 |
| spline | 1e-9 |  | 2 | 0 |  | spline_surface 2 |
### iterate.residual [mm]

| place | value | ratio | n | sc | uses | where |
|---|---|---|---|---|---|---|
| chamfer_along | 1e-15 | 1e-06 | 2 | 2 |  | chamfer_edges 1, defeature_move 1 |
| boolean_pierces | 1e-14 | 1e-05 | 4 | 3 |  | boolean_any_trim 2, fillet_general_path 1, +1 files |
| fillet | 1e-13 | 0.0001 | 10 | 7 |  | fillet_general_room 3, boolean_any_trim 1, +6 files |
| boolean_edge_through | 1e-12 | 0.001 | 5 | 1 |  | boolean_touch 3, spline 1, +1 files |
| chamfer | 1e-11 | 0.01 | 5 | 5 |  | chamfer_edges 2, fillet_general_path 2, +1 files |
| boolean_meet | 1e-10 | 0.1 | 4 | 4 |  | boolean_any_trim 2, defeature_move 1, +1 files |
| solver_tol | 1e-10 | 0.1 | 1 | 0 | 0 | newton 1 |
| boolean | 1e-9 | 1 | 11 | 3 |  | boolean_any_trim 4, boolean_touch 2, +5 files |
| boolean_edge_through_2 | 1e-8 | 10 | 2 | 0 |  | boolean_touch 2 |
| solids_spline_target | 1e-8 | 10 | 1 | 0 | 0 | screw 1 |
| local_fit | 3e-8 | 30 | 1 | 0 | 0 | local_trace 1 |
| spline | 1e-7 | 100 | 3 | 0 |  | spline_face 2, chamfer_edges 1 |
| boolean_nearest | 1e-6 | 1000 | 2 | 1 |  | boolean_any_trim 1, boolean_many 1 |
| fillet_general_tolerance | 1e-6 | 1000 | 1 | 0 | 10 | fillet_general 1 |
| defeature | 0.001 | 1e+06 | 2 | 0 |  | defeature_move 1, fillet_general_room 1 |
| fillet_ray_to | 0.5 | 5e+08 | 1 | 1 |  | fillet_general_room 1 |
### length.contact [mm]

| place | value | ratio | n | sc | uses | where |
|---|---|---|---|---|---|---|
| sheet_app_both_lines | 1e-12 | 0.001 | 1 | 0 |  | trim 1 |
| folded_pen | 1e-9 | 1 | 1 | 0 | 2 | folded_clash_cv 1 |
| model_varies | 1e-9 | 1 | 1 | 0 | 0 | measure 1 |
| solids | 1e-9 | 1 | 16 | 0 |  | lean 5, teeth 3, +7 files |
| sheet_app_zones_of | 1e-8 | 10 | 1 | 0 |  | unfold 1 |
| lean_near | 1e-7 | 100 | 1 | 0 | 0 | lean 1 |
| sheet_app_eps | 1e-7 | 100 | 1 | 0 | 0 | unfold 1 |
| spline | 1e-7 | 100 | 7 | 0 |  | spline_face 2, twist 2, +2 files |
| boolean_band | 4e-7 | 400 | 1 | 0 | 10 | boolean_pool 1 |
| folded_clear | 1e-6 | 1000 | 1 | 0 | 7 | folded_clear 1 |
| model_meets | 1e-6 | 1000 | 1 | 0 | 0 | combining 1 |
| sheet_app | 1e-6 | 1000 | 12 | 1 |  | trim 3, lean 2, +5 files |
| boolean_close | 1e-5 | 10000 | 1 | 0 | 4 | boolean_touch 1 |
| boolean_near | 1e-5 | 10000 | 1 | 0 | 20 | boolean_any 1 |
| mesh | 1e-5 | 10000 | 4 | 0 |  | vase_mesh 3, defeature_way 1 |
| round_sag | 1e-5 | 10000 | 1 | 0 | 7 | round_geo 1 |
| round_amb | 5e-5 | 50000 | 1 | 0 | 2 | round_geo 1 |
| boolean_apart | 0.0001 | 100000 | 1 | 0 | 2 | boolean_any 1 |
| fillet | 0.0001 | 100000 | 1 | 0 |  | fillet 1 |
| local_flat | 0.0001 | 100000 | 1 | 0 | 0 | local_trace 1 |
| round_clear | 0.0002 | 200000 | 1 | 0 | 0 | round_arr 1 |
| fillet_gap | 0.001 | 1e+06 | 1 | 0 | 11 | fillet_clear 1 |
| sheet_app_zones_of_2 | 0.001 | 1e+06 | 1 | 1 |  | unfold 1 |
| fillet_over | 0.0035 | 3.5e+06 | 1 | 0 | 0 | fillet_general 1 |
| boolean | 0.01 | 1e+07 | 1 | 0 |  | boolean_any 1 |
| solids_margin | 0.05 | 5e+07 | 1 | 0 | 0 | fastener 1 |
| spline_far | 0.05 | 5e+07 | 1 | 0 | 4 | spline_face 1 |
| solids_nut_mesh | 0.1 | 1e+08 | 2 | 0 |  | fastener 1, mesh_curved 1 |
| boolean_side | 0.95 | 9.5e+08 | 1 | 1 |  | boolean_touch 1 |
| solids_screw_mesh | 2 | 2e+09 | 1 | 0 |  | fastener 1 |
### length.lies_on [mm]

| place | value | ratio | n | sc | uses | where |
|---|---|---|---|---|---|---|
| solids | 1e-13 | 0.0001 | 1 | 0 |  | twist 1 |
| folded | 1e-12 | 0.001 | 2 | 0 |  | folded_clash_cv 1, regular_soup 1 |
| boolean | 1e-11 | 0.01 | 5 | 5 |  | boolean_any_trim 2, lean 1, +2 files |
| model_draw_curves | 1e-10 | 0.1 | 2 | 0 |  | doc_curves 1, trim 1 |
| sheet_app | 1e-9 | 1 | 25 | 6 |  | trim 8, vase 4, +11 files |
| solids_curve | 2e-9 | 2 | 1 | 1 |  | curved 1 |
| boolean_edge_for | 1e-8 | 10 | 2 | 1 |  | boolean_any_trim 1, folded_build 1 |
| model_turn_round | 1e-7 | 100 | 21 | 2 |  | model 12, trim 3, +6 files |
| sheet_app_tol | 1e-7 | 100 | 1 | 0 | 0 | trim 1 |
| boolean_fit | 2e-7 | 200 | 1 | 0 | 8 | boolean_any 1 |
| sheet_app_on | 5e-7 | 500 | 1 | 0 | 0 | trim 1 |
| model | 1e-6 | 1000 | 39 | 6 |  | fillet 7, hole_panel 6, +17 files |
| model_on | 1e-6 | 1000 | 1 | 0 | 0 | model 1 |
| model_under | 2e-6 | 2000 | 1 | 0 |  | doc_lean 1 |
| model_side_along | 1e-5 | 10000 | 16 | 0 |  | stepin 4, round 3, +6 files |
| model_turn_round_2 | 0.0001 | 100000 | 4 | 1 |  | model 2, chamfer_edges 1, +1 files |
| chamfer | 0.001 | 1e+06 | 5 | 2 |  | chamfer_edges 1, defeature_move 1, +3 files |
| fillet_on | 0.0035 | 3.5e+06 | 1 | 0 | 0 | fillet_chain 1 |
| sheet_app_fill | 0.02 | 2e+07 | 1 | 1 |  | unfold 1 |
| model_own_faces | 0.05 | 5e+07 | 1 | 0 |  | deleting 1 |
### length.same_geometry [mm]

| place | value | ratio | n | sc | uses | where |
|---|---|---|---|---|---|---|
| solids_vase | 1e-13 | 0.0001 | 1 | 1 |  | twist 1 |
| solids_screw_mesh | 1e-12 | 0.001 | 23 | 3 |  | fastener 6, twist 5, +9 files |
| step | 1e-11 | 0.01 | 1 | 1 |  | step_swept 1 |
| solids | 1e-9 | 1 | 27 | 6 |  | teeth 6, model 4, +13 files |
| solids_rsnap | 1e-9 | 1 | 1 | 0 | 0 | bore 1 |
| round | 1e-7 | 100 | 6 | 1 |  | round_geo 4, bent 1, +1 files |
| solids_tol_z | 1e-7 | 100 | 1 | 0 | 0 | fastener 1 |
| boolean_same | 1e-6 | 1000 | 2 | 0 | 0 | boolean_any 1, boolean_touch 1 |
| model | 1e-6 | 1000 | 17 | 4 |  | repeats 4, round 2, +7 files |
| model_near | 1e-6 | 1000 | 1 | 0 | 0 | doc_face 1 |
| model_arc_fit | 2e-6 | 2000 | 1 | 0 | 1 | pairs 1 |
| model_same | 1e-5 | 10000 | 4 | 0 |  | doc_face 4 |
| sheet_app_sides | 1e-5 | 10000 | 1 | 0 | 0 | unfold 1 |
| model_ellipse_side | 0.0001 | 100000 | 1 | 1 |  | curve_words 1 |
| drawing | 0.001 | 1e+06 | 1 | 0 |  | regions 1 |
| model_axis_of | 0.002 | 2e+06 | 1 | 0 |  | moving 1 |
### length.same_point [mm]

| place | value | ratio | n | sc | uses | where |
|---|---|---|---|---|---|---|
| boolean | 1e-12 | 0.001 | 3 | 0 |  | boolean_any 2, twist 1 |
| folded_eps | 1e-9 | 1 | 1 | 0 | 0 | tray 1 |
| folded_snap | 1e-9 | 1 | 1 | 0 | 0 | folded 1 |
| model | 1e-9 | 1 | 47 | 4 |  | drawing 5, bent 3, +24 files |
| solids_joint | 1e-9 | 1 | 1 | 0 | 0 | curved 1 |
| folded_pool_tol | 1e-8 | 10 | 2 | 0 | 0 | folded_build 1, folded_flat 1 |
| boolean_snap | 1e-7 | 100 | 1 | 0 | 14 | boolean_pool 1 |
| folded_joint_tol | 1e-7 | 100 | 1 | 0 | 4 | folded 1 |
| local | 1e-7 | 100 | 7 | 0 |  | local_curve 4, teeth 1, +2 files |
| model_same | 1e-7 | 100 | 1 | 0 | 0 | cap 1 |
| solids_tol | 1e-7 | 100 | 1 | 0 | 36 | geom 1 |
| defeature_spot | 1e-6 | 1000 | 1 | 0 | 9 | defeature_way 1 |
| model_find | 1e-6 | 1000 | 27 | 0 |  | lean 6, deleting 4, +11 files |
| fillet | 1e-5 | 10000 | 1 | 0 |  | fillet_general 1 |
### length.smallest_size [mm]

| place | value | ratio | n | sc | uses | where |
|---|---|---|---|---|---|---|
| defeature | 1e-15 | 1e-06 | 1 | 0 |  | defeature_move 1 |
| solids_point_dist | 1e-12 | 0.001 | 2 | 0 |  | arcs 1, twist 1 |
| solids | 1e-9 | 1 | 25 | 1 |  | drawing 4, validate 3, +15 files |
| boolean_edge_for | 1e-8 | 10 | 1 | 0 |  | boolean_any_trim 1 |
| folded_min_cut | 1e-6 | 1000 | 1 | 0 | 3 | folded 1 |
| round | 1e-6 | 1000 | 22 | 0 |  | round_pair 5, app 2, +13 files |
| folded_min_thick | 1e-5 | 10000 | 1 | 0 | 0 | folded 1 |
| mesh | 1e-5 | 10000 | 2 | 2 |  | regular_mesh 1, vase_mesh 1 |
| folded_min_arc | 0.0001 | 100000 | 1 | 0 | 0 | folded 1 |
| solids_with_teeth | 0.0001 | 100000 | 1 | 0 |  | teeth 1 |
| round_min_bend | 0.001 | 1e+06 | 1 | 0 | 0 | round_arr 1 |
| sheet_app | 0.001 | 1e+06 | 17 | 0 |  | boxwrap 4, flange 4, +7 files |
| boolean | 0.01 | 1e+07 | 2 | 0 |  | boolean_touch 1, app 1 |
### length.zero_edge [mm]

| place | value | ratio | n | sc | uses | where |
|---|---|---|---|---|---|---|
| defeature_through | 1e-14 | 1e-05 | 1 | 0 |  | defeature 1 |
| solids_way | 1e-12 | 0.001 | 15 | 3 |  | span 3, trim 3, +7 files |
| solids | 1e-9 | 1 | 21 | 2 |  | trim 4, curved 2, +14 files |
| solids_toothed | 1e-7 | 100 | 1 | 0 |  | teeth 1 |
| boolean | 1e-6 | 1000 | 8 | 0 |  | boolean_any_trim 2, boolean_clip 1, +5 files |
| solids_crossings | 2e-5 | 20000 | 1 | 1 |  | span 1 |
| defeature | 0.0001 | 100000 | 2 | 0 |  | defeature 1, moving 1 |
### param.range_end [1]

| place | value | ratio | n | sc | uses | where |
|---|---|---|---|---|---|---|
| boolean | 1e-12 |  | 22 | 3 |  | boolean_many 8, trim 5, +6 files |
| spline | 1e-10 |  | 1 | 1 |  | spline 1 |
| solids | 1e-9 |  | 32 | 5 |  | round_pair 4, teeth 4, +14 files |
| folded | 2e-9 |  | 2 | 0 |  | folded_build 2 |
| sheet_app | 1e-6 |  | 16 | 0 |  | round 4, unfold 3, +6 files |
| fillet | 0.0001 |  | 1 | 0 |  | fillet_general_path 1 |
| mesh | 0.001 |  | 1 | 0 |  | vase_mesh 1 |
### relative.conic_coefficient [1]

| place | value | ratio | n | sc | uses | where |
|---|---|---|---|---|---|---|
| lean_conic | 1e-11 |  | 2 | 0 |  | lean 1, local 1 |
| local | 1e-9 |  | 3 | 0 |  | local 2, lean 1 |
| lean | 1e-7 |  | 4 | 0 |  | lean 2, local 2 |
| local_plane_cone | 1e-6 |  | 1 | 0 |  | local 1 |
### relative.degenerate [1]

| place | value | ratio | n | sc | uses | where |
|---|---|---|---|---|---|---|
| spline_foot | 1e-24 |  | 1 | 1 |  | spline_surface 1 |
| fillet | 1e-20 |  | 1 | 1 |  | fillet_general_path 1 |
| mesh_orient | 4.5e-16 |  | 1 | 1 |  | cdt 1 |
| boolean | 1e-14 |  | 6 | 6 |  | spline_surface 2, boolean_any 1, +3 files |
| round | 1e-12 |  | 10 | 6 |  | round_geo 3, drill 1, +6 files |
| solver_dead | 1e-11 |  | 1 | 0 | 0 | newton 1 |
| boolean_level | 1e-10 |  | 2 | 1 |  | boolean_any_trim 1, spline_face 1 |
| chamfer | 1e-9 |  | 7 | 4 |  | chamfer_edges 1, fillet_general_path 1, +5 files |
| spline_near | 1e-8 |  | 1 | 0 |  | spline 1 |
| boolean_fall | 1e-7 |  | 2 | 0 |  | boolean_any_trim 1, boolean_touch 1 |
| spline | 1e-6 |  | 4 | 4 |  | spline_surface 3, span 1 |
| boolean_edge_on_edge | 0.0001 |  | 2 | 1 |  | boolean_touch 1, newton 1 |
| mesh | 0.001 |  | 2 | 1 |  | regular_mesh 1, newton 1 |
| boolean_through | 0.1 |  | 1 | 1 |  | boolean_touch 1 |
### relative.grazing_ray [1]

| place | value | ratio | n | sc | uses | where |
|---|---|---|---|---|---|---|
| round | 1e-9 |  | 3 | 0 |  | round 2, round_pair 1 |
### square.zero [mm2]

| place | value | ratio | n | sc | uses | where |
|---|---|---|---|---|---|---|
| sheet_app_seg_seg | 1e-300 |  | 5 | 1 |  | trim 5 |
| folded | 1e-30 |  | 6 | 0 |  | folded_clash_cv 4, spline_surface 1, +1 files |
| step | 1e-24 |  | 1 | 0 |  | step_many 1 |
| spline | 1e-20 |  | 2 | 2 |  | spline_surface 2 |
| model | 1e-18 |  | 2 | 0 |  | applying 1, measure 1 |
| sheet_app | 1e-12 |  | 9 | 0 |  | trim 7, step 1, +1 files |
| sheet_app_clean | 1e-7 |  | 1 | 0 |  | trim 1 |
| window | 1e-6 |  | 1 | 0 |  | move_tool 1 |
### volume.zero [rel]

| place | value | ratio | n | sc | uses | where |
|---|---|---|---|---|---|---|
| round | 1e-300 |  | 1 | 0 |  | round 1 |
| round_combine_known | 1e-12 |  | 1 | 1 |  | round 1 |
| round_combine_known_2 | 1e-9 |  | 1 | 1 |  | round 1 |

## The knobs (summary; each entry with its comment is in magic-numbers-entries.tsv)

| class.meaning | entries | places | commonest values (x places) |
|---|---|---|---|
| angle.limit | 79 | 113 | 0.5 x9, 0.8 x6, 8 x6, 0.02 x5, 0.6 x5, 0.9 x5, 0.0523 x4, 1e-6 x3 ... |
| angle.mesh_step | 4 | 4 | pi/180 x1, 10 x1, 1e-6 x1, 0.08 x1 |
| angle.sharp_edge | 13 | 14 | 0.0001 x3, 1e-6 x2, 0.17 x1, 0.985 x1, 0.995 x1, 0.996 x1, 0.02 x1, 0.94 x1 ... |
| angle.tangent | 5 | 7 | 0.5 x3, 0.01 x1, 1e-9 x1, 1e-8 x1, 0.001 x1 |
| guard.clamp | 2 | 2 | 1e-6 x1, 1 x1 |
| iterate.integral | 16 | 28 | 1e-13 x10, 1e-6 x3, 1e-14 x2, 0.005 x2, 0.1 x2, 1e-15 x2, 1e-11 x2, 0.01 x1 ... |
| length.margin | 29 | 63 | 1e-9 x13, 1e-6 x10, 0.001 x9, 0.05 x6, 1e-5 x5, 0.1 x4, 0.01 x3, 0.0001 x3 ... |
| limit.largest_size | 11 | 14 | 1000000 x6, 1000000000 x5, 40 x1, 4 x1, 10000000 x1 |
| limit.most | 48 | 58 | 20000 x6, 64 x6, 8 x4, 100000 x4, 2000000 x3, 24 x3, 200 x2, 14 x2 ... |
| march.derivative_step | 4 | 4 | 0.001 x2, 0.0001 x1, 1 x1 |
| march.nudge | 14 | 19 | 1e-7 x7, 1e-9 x2, 0.0001 x2, 3.1e-6 x2, 10 x1, 0.5 x1, 0.25 x1, 0.01 x1 ... |
| march.reach | 27 | 42 | 0.001 x8, 0.02 x7, 0.01 x5, 1e-6 x5, 0.05 x4, 4 x4, 40 x3, 3 x1 ... |
| march.step | 68 | 100 | 0.001 x22, 0.05 x9, 0.002 x6, 0.02 x6, 0.2 x6, 0.01 x6, 0.25 x5, 1e-6 x4 ... |
| mesh.chord | 54 | 117 | 0.05 x43, 0.02 x13, 0.004 x10, 0.01 x10, 0.0005 x8, 0.002 x8, 0.0001 x6, 0.001 x4 ... |
| mesh.heuristic | 65 | 133 | 2 x11, 4 x10, 3 x9, 0.9 x8, 0.8 x7, 1.5 x5, 0.4 x5, 0.25 x5 ... |
| mesh.segments | 19 | 26 | 8 x5, 4 x3, 64 x2, 1 x2, 3 x2, 1e-9 x2, 0.5 x1, 0.7 x1 ... |
| output.rounding | 23 | 65 | 1000 x23, 1000000 x10, 1000000000 x8, 1e-6 x6, 0.0005 x5, 0.01 x3, 1e-7 x3, 10000 x2 ... |
| output.screen | 15 | 18 | 1 x4, 2 x3, 14 x2, 12 x1, 50000 x1, 0.05 x1, 3 x1, 0.78 x1 ... |
| param.difference_step | 16 | 20 | 0.001 x4, 0.01 x3, 0.0001 x3, 1e-9 x2, 0.002 x2, 1e-5 x2, 0.005 x2, 2 x1 ... |
| param.inside | 27 | 51 | 1e-6 x21, 0.001 x5, 1e-12 x4, 0.02 x3, 0.0001 x2, 0.9 x2, 1 x2, 0.1 x2 ... |
| relative.factor_on_tolerance | 73 | 168 | 2 x39, 10 x19, 4 x12, 1e-9 x12, 20 x11, 3 x8, 1.5 x7, 1e-7 x6 ... |
| relative.result_check | 88 | 168 | 1e-9 x46, 1e-6 x26, 1e-12 x13, 0.01 x9, 0.2 x7, 1 x6, 0.001 x5, 1e-7 x5 ... |
| samples.along | 93 | 122 | 32 x16, 8 x14, 24 x12, 64 x10, 16 x8, 400 x8, 12 x8, 200 x5 ... |
| samples.grid | 14 | 19 | 1000000 x3, 1e-6 x2, 24 x2, 10 x2, 12 x2, 32 x1, 4e-6 x1, 320 x1 ... |
| steps.bisection | 22 | 25 | 80 x9, 100 x4, 60 x4, 70 x2, 40 x2, 64 x1, 30 x1, 200 x1 ... |
| steps.newton | 26 | 39 | 30 x13, 40 x8, 12 x5, 60 x5, 20 x2, 50 x2, 100 x1, 80 x1 ... |
| steps.retries | 32 | 42 | 4 x7, 3 x5, 6 x5, 12 x5, 10000 x3, 48 x2, 40 x2, 24 x2 ... |

## Not classified

- crates/kernel/src/chart.rs:144 `1e-12` in at_tip: `matches!(self, Chart::Cone { .. }) && prm[1] <= (1e-12 * scale).max(1e-6)`
- crates/kernel/src/chart.rs:144 `1e-6` in at_tip: `matches!(self, Chart::Cone { .. }) && prm[1] <= (1e-12 * scale).max(1e-6)`
- crates/kernel/src/fillet_clear.rs:62 `1e-4` in bulge: `Edge::Circle { radius, .. } | Edge::Arc { radius, .. } => 1e-4 * radius,`
- crates/kernel/src/fillet_clear.rs:63 `1e-4` in bulge: `Edge::Ellipse { major, .. } | Edge::EllipseArc { major, .. } => 1e-4 * len3(*major),`
- crates/kernel/src/regular_soup.rs:101 `1e-9` in foot: `let mut n = self.n[t].map(|x| x * 1e-9);`
- crates/app/src/view.rs:114 `0.05` in on_plane: `if det.abs() < 0.05 {`

## For part B (found while reading; nothing done)

- 851 of the 1071 entries are knobs, and 665 entries have one place only. A struct of 1071 fields is possible but the tree in
  the Settings window will be hard to read. Choice for the lead: (a) as proposed, everything; (b) the knobs merged by
  meaning and value per crate (about 450 entries, names less telling, one change moves unrelated places); (c) the 220 sharp
  entries now, the knobs as a second step. The owner asked for all, so (a) or (b).
- `output.screen` (18 places, pixels) is not a threshold of the geometry; proposal: leave it out of the table.
- True constants next to a threshold (the 1.0 of `1.0 - 1e-9`, 360 degrees, PI/180) stay literals.
- Named constants used by other constants or `pub` across modules (SNAP, BAND, SAME, CLOSE, NEAR, TOL) cannot read a
  runtime value as `const`: they become functions and each use line changes (not only the declaration).
- Integer constants used as array sizes must stay constants; only the compiler will tell them all.
- Some literals reach messages ("more than what counts as the same (1e-6 mm)"): the constants are printed by name there.
- The test that forbids new bare literals cannot tell a knob from a constant by itself: it needs the rules of cand.py plus
  an allow-list per place (920 places are not thresholds).
- The classification is by one reading of the line and its function name, not of every whole function. Sharp entries are
  more reliable than knobs; before entries are tied to a model precision, the sharp ones want a second reading.
