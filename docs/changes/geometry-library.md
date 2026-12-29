# The shared geometry library of the kernel, first part (debts 23, 24)

## Changes
- Two public modules in `cadaster-kernel`: `plane` (`[f64; 2]`) and `space` (`[f64; 3]`).
- The kernel's exact copies of these helpers are gone; the files use the library under their old local names.
- `geom.rs` is now only re-exports (and `TOL`): every old name and path stays.
- `tools/work/RULES.md`: rule 11 names the two modules (it overrides the `geom.rs` mention in rule 6).
- No result changes: every removed function was compared token for token with its replacement (variables renamed).

## Guide
Nothing for the user of the program.

## Commands
None.

## Interface
Plain functions, `#[inline]` for the small ones; each has a doc line, the degenerate case and a tested example.


### `plane`

| signature | returns |
|---|---|
| `fn add(a: [f64; 2], b: [f64; 2]) -> [f64; 2]` | The sum a + b. Nothing is degenerate. |
| `fn sub(a: [f64; 2], b: [f64; 2]) -> [f64; 2]` | The difference a - b: the direction from b to a. Zero when the points are equal. |
| `fn scale(a: [f64; 2], s: f64) -> [f64; 2]` | The direction a times the number s. Zero for s = 0, turned round for s < 0. |
| `fn dot(a: [f64; 2], b: [f64; 2]) -> f64` | The scalar product of two directions. Zero when they are square to each other or one of them is zero. |
| `fn cross(a: [f64; 2], b: [f64; 2]) -> f64` | The vector product's one number: positive when b lies to the left of a. Zero when they are parallel or one is zero. |
| `fn len(a: [f64; 2]) -> f64` | The length of a direction, by `hypot` (no overflow on the way). Zero for the zero direction. |
| `fn dist(a: [f64; 2], b: [f64; 2]) -> f64` | The distance of two points, as the root of the sum of the squares. Zero when they are equal. |
| `fn unit(a: [f64; 2]) -> [f64; 2]` | The direction of a with length one. For a zero length both numbers are NaN (no guard): ask before. |
| `fn left(d: [f64; 2]) -> [f64; 2]` | The direction turned a quarter to the left (counter-clockwise), of the same length. Zero stays zero. |
| `fn along(p: [f64; 2], d: [f64; 2], t: f64) -> [f64; 2]` | The point p moved t times the direction d (a length along d when d has length one). p when d is zero. |
| `fn mix(a: [f64; 2], b: [f64; 2], t: f64) -> [f64; 2]` | The point at share t of the way from a to b (0 gives a, 1 gives b, outside that it goes on). a when a = b. |
| `fn orient(a: [f64; 2], b: [f64; 2], c: [f64; 2]) -> f64` | Twice the signed area of the triangle a b c: positive when c lies left of the line a -> b, zero when the three lie on one line (or two are equal). Plain rounding, no tolerance. |
| `fn seg_point_dist(a: [f64; 2], b: [f64; 2], p: [f64; 2]) -> f64` | The distance of the point p from the stretch a-b. The distance from a when the stretch has no length. |
| `fn seg_seg_dist(a: [f64; 2], b: [f64; 2], c: [f64; 2], d: [f64; 2]) -> f64` | The distance of the stretches a-b and c-d: zero when they cross or touch. A stretch of no length is a point. |
| `fn signed_area(p: &[[f64; 2]]) -> f64` | The area of the closed outline p: positive counter-clockwise, negative clockwise. Zero for fewer than three points. |
| `fn point_in_poly(p: &[[f64; 2]], q: [f64; 2]) -> bool` | Is q inside the closed outline p (even-odd rule). False for an empty outline; a point ON the outline may answer either way: ask the distance first where that matters. |
| `fn crosses_ray(a: [f64; 2], b: [f64; 2], q: [f64; 2]) -> bool` | Does the stretch a-b cross the ray from q to +x (half open rule). False for a stretch parallel to x. |
| `fn circle_seg_gap(c: [f64; 2], r: f64, a: [f64; 2], b: [f64; 2]) -> f64` | The gap between the circle line (c, r) and the stretch a-b: zero when they cross or touch. A stretch of no length is a point. |
| `fn circle_circle_gap(c1: [f64; 2], r1: f64, c2: [f64; 2], r2: f64) -> f64` | The gap between the circle lines (c1, r1) and (c2, r2): zero when they cross or touch; also for equal circles. |

### `space`

| signature | returns |
|---|---|
| `fn add(a: [f64; 3], b: [f64; 3]) -> [f64; 3]` | The sum a + b. Nothing is degenerate. |
| `fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3]` | The difference a - b: the direction from b to a. Zero when the points are equal. |
| `fn scale(a: [f64; 3], s: f64) -> [f64; 3]` | The direction a times the number s. Zero for s = 0, turned round for s < 0. |
| `fn dot(a: [f64; 3], b: [f64; 3]) -> f64` | The scalar product of two directions. Zero when they are square to each other or one of them is zero. |
| `fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3]` | The vector product a x b: square to both, by the right hand. Zero when they are parallel or one is zero. |
| `fn len(a: [f64; 3]) -> f64` | The length of a direction. Zero for the zero direction. |
| `fn dist(a: [f64; 3], b: [f64; 3]) -> f64` | The distance of two points. Zero when they are equal. |
| `fn unit(a: [f64; 3]) -> [f64; 3]` | The direction of a with length one. For a zero length all numbers are NaN (no guard): ask before. |
| `fn along(p: [f64; 3], d: [f64; 3], t: f64) -> [f64; 3]` | The point p moved t times the direction d (a length along d when d has length one). p when d is zero. |
| `fn mix(a: [f64; 3], b: [f64; 3], t: f64) -> [f64; 3]` | The point at share t of the way from a to b (0 gives a, 1 gives b, outside that it goes on). a when a = b. |
| `fn tri_normal(a: [f64; 3], b: [f64; 3], c: [f64; 3]) -> [f64; 3]` | The normal of the triangle a b c, NOT of length one: (b - a) x (c - a), as long as twice the area, towards the side from which the corners run counter-clockwise. Zero when the three lie on one line. |

## Names found in the kernel and the one chosen
| idea | names found (number of copies) | chosen |
|---|---|---|
| scalar product | `dot` (9), `dot3` (geom) | `dot` |
| vector product | `cross` (9), `cross2` (2, plane), `cross3` (geom) | `cross` |
| difference | `sub` (9), `sub3` (geom) | `sub` |
| sum | `add` (3), `add3` (2) | `add` |
| scaling | `scale3` (2), `mul` (2) | `scale` (a tie; `mul` does not say what is multiplied) |
| length | `len` (space 13, plane 4), `len3`, `norm3`, `len2` (1 each) | `len` |
| distance | `dist` (geom, mesh_any), `away` (vase_mesh) | `dist` |
| unit direction | `unit` (6) | `unit` |
| point plus t directions | `along` (2), `add` with three arguments (fillet_ring) | `along` |
| point between two | `mix` (loft), `mixed` (boxes, four numbers) | `mix` |
| side of a stretch | `orient` (geom private, triangulate) | `orient` |
| normal of a triangle | no function copy (only written inside functions) | `tri_normal` (not of length one, hence not `normal`) |
| quarter turn left | no function copy | `left` |

## Two things to know before using it
- `plane::len` is `hypot`, `plane::dist` is squares and root (both as the copies had it). `dist(a, b)` and
  `len(sub(a, b))` can differ in the last bit; do not swap one for the other in existing code without meaning to.
- `unit` has no guard (zero gives NaN). Guarded forms stay where they were, see below. `plane::unit`, `plane::add`,
  `plane::scale`, `plane::left`, `plane::mix`, `space::tri_normal` had no function copy: they are there for symmetry
  and for the inline pieces; nothing in the kernel calls them yet.

## Copies removed
| file | old name | now |
|---|---|---|
| boolean_pool.rs | `add3` | `space::add` |
| boolean_pool.rs | `scale3` | `space::scale` |
| boolean_pool.rs | `len3` | `space::len` |
| drill.rs | `add3` | `space::add` |
| drill.rs | `scale3` | `space::scale` |
| drill.rs | `norm3` | `space::len` |
| folded.rs | `add` | `space::add` |
| folded.rs | `sub` | `space::sub` |
| folded.rs | `mul` | `space::scale` |
| folded.rs | `dot` | `space::dot` |
| folded.rs | `cross` | `space::cross` |
| folded.rs | `len` | `space::len` |
| mirror.rs | `add` | `space::add` |
| step_conic.rs | `len` | `space::len` |
| step_conic.rs | `add` | `space::add` |
| step_conic.rs | `mul` | `space::scale` |
| step_conic.rs | `unit` | `drill::unit3` |
| net.rs | `sub` | `space::sub` |
| net.rs | `cross` | `space::cross` |
| net.rs | `dot` | `space::dot` |
| net_tree.rs | `sub` | `space::sub` |
| net_tree.rs | `cross` | `space::cross` |
| net_tree.rs | `dot` | `space::dot` |
| loft.rs | `len` | `space::len` |
| loft.rs | `mix` | `space::mix` |
| measure_closed.rs | `len` | `space::len` |
| patch_mesh.rs | `len` | `space::len` |
| recognise.rs | `len` | `space::len` |
| regular_mesh.rs | `len` | `space::len` |
| sphere_torus.rs | `unit` | `space::unit` |
| sphere_torus.rs | `len` | `space::len` |
| spline_face.rs | `len` | `space::len` |
| spline_surface.rs | `len` | `space::len` |
| step_check.rs | `len` | `space::len` |
| step_swept.rs | `len` | `space::len` |
| sweep_path.rs | `len` | `space::len` |
| sweep_path.rs | `along` | `space::along` |
| mesh_any.rs | `dist` | `space::dist` |
| vase_mesh.rs | `away` | `space::dist` |
| chart.rs | `unit` | `space::unit` |
| chart.rs | `frame` | `sphere_torus::frame` |
| measure_checked.rs | `unit` | `space::unit` |
| round_measure.rs | `unit` | `space::unit` |
| step.rs | `unit` | `space::unit` |
| tray_edge.rs | `unit` | `space::unit` |
| fillet_ring.rs | `add` | `plane::along` |
| fillet_ring.rs | `sub` | `plane::sub` |
| fillet_ring.rs | `dot` | `plane::dot` |
| fillet_ring.rs | `cross` | `plane::cross` |
| lean.rs | `dot` | `plane::dot` |
| lean.rs | `cross` | `plane::cross` |
| lean.rs | `sub` | `plane::sub` |
| lean.rs | `along` | `plane::along` |
| outline_offset.rs | `sub` | `plane::sub` |
| outline_offset.rs | `dot` | `plane::dot` |
| outline_offset.rs | `cross` | `plane::cross` |
| outline_offset.rs | `len` | `plane::len` |
| ridge.rs | `sub` | `plane::sub` |
| ridge.rs | `len` | `plane::len` |
| ridge.rs | `cross` | `plane::cross` |
| ridge.rs | `dot` | `plane::dot` |
| span.rs | `sub` | `plane::sub` |
| span.rs | `len` | `plane::len` |
| span.rs | `cross` | `plane::cross` |
| span.rs | `dot` | `plane::dot` |
| stroke_net.rs | `sub` | `plane::sub` |
| stroke_net.rs | `len` | `plane::len` |
| stroke_net.rs | `dot` | `plane::dot` |
| stroke_net.rs | `cross` | `plane::cross` |
| boolean_arr.rs | `cross2` | `plane::cross` |
| round_arr.rs | `half` | `boolean_arr::half` |
| round_arr.rs | `cross2` | `plane::cross` |
| teeth.rs | `len2` | `plane::len` |
| triangulate.rs | `orient` | `plane::orient` |
| boolean_asm.rs | `in_poly` | `boolean_arr::in_poly` |
| mesh_curved.rs | `area` | `spline_face::shoelace` |

Also `geom.rs`: its twelve functions moved into the library (`seg_point_dist`, `seg_seg_dist`, `signed_area`,
`point_in_poly`, `crosses_ray`, `circle_seg_gap`, `circle_circle_gap`, `dist`, `dot3` = `space::dot`, `cross3`,
`sub3`, and the private `orient`, `cross_properly`).

Where the two copies were not helpers for points or directions of the library (`in_poly`, `half`, `frame`,
`shoelace`, the second unit direction), one stays inside the crate and the other uses it: no new public name for them.
`boolean_arr::in_poly` and `boolean_arr::half` became `pub(crate)` for that.

## Near copies, not touched
| file, function | what differs from the library |
|---|---|
| folded `unit` | zero stays zero |
| boolean_pool `unit3` | `Option`: none unless the length is finite and above 0; multiplies by 1/length |
| drill `unit3` (step_conic uses it) | multiplies by 1/length instead of dividing: the last bit can differ |
| normals `unit` | `Option` above `guard.direction.solids` |
| step_read `unit3` | `Option`, above the guard and finite |
| sweep_path `unit` | length raised to `guard.division.solids_at` |
| loft_match `unit2` | plane, `hypot`, length raised to the same guard |
| chamfer `dot3_` | one argument by reference (square of the length) |
| teeth `angle_of` | not a copy (listed by the renaming counter only) |
| regular_mesh `far` | `len(sub3(a, b))`: same arithmetic as `dist`, other tokens |
| net_tree `on`, outline_offset `on` | `a + b * k`, the factors the other way round from `along` |
| boxes `mixed` | `mix` for four numbers (`[f64; 4]`) |
| step_build `scale` | leaves the point as it is when k = 1 |
| mirror `neg` | no library function (one copy) |
| mesh_curved `inside`, mesh_any `inside`, vase_mesh `within`, regular_mesh `inside`, `boolean_arr::in_poly` | point inside an outline written otherwise than `point_in_poly` (other order or shape of the test) |
| boolean_arr `area2`, spline_face `shoelace` (mesh_curved uses it) | area summed otherwise than `signed_area` |
| boolean_arr `dist2seg`, boolean_pool `seg_dist` | own forms of the distance from a stretch (`seg_dist` also returns t, in space) |
| cdt `orient` | exact fallback near zero |
| chart and sphere_torus `frame`, step_check `frame`, mesh `plane_basis`, boolean_pool `frame` | first two are one now; the others differ |
| boolean_any `boxes_apart`, boxes `apart` | same body, other parameter types (two boxes as pairs of references / as `Box3`) |
| boolean_pool `mid3`, recognise `mid`, vase_mesh `between3` | three ways to write the middle of two points |

Exact copies left that are not helpers for points (they have no place in this library): the union-find `root`/`find`
(boolean_any, boolean_asm x2, boolean_touch, folded_build, mesh), `root` (boolean_any, boolean_touch),
`between`/`angle` (boolean_any_trim, fillet_general_path: the angle between two directions, a candidate for the
next part), `loops_of` (boolean_many, defeature, regular_mesh), `loop_dist` (chamfer, locate), `round`
(defeature_move, offset_body), `plane_face` (feature, prism, taper, twist), `insert_use` (fillet,
fillet_general_lay), `up` (lean, ridge, stroke_roof), `spans_of` (loft, sweep), `real` (step, step_many).

## Library functions written out inside functions (not replaced)
Found by patterns over the token rows (`file line,line`); lines of the tree as handed in here; test modules left out.
A pattern finds only the plain form: the list is a lower bound.

- `space::dot` (5): chamfer.rs 315; fastener.rs 429,432; ridge.rs 236; stroke_roof.rs 407
- `plane::dot` (63): arcs.rs 144,144,144,171; bent.rs 164,256; boolean_any_trim.rs 444; boolean_arr.rs 61,62,145,233,233,234; boolean_touch.rs 263,263,1557,1557; chamfer.rs 311; chart.rs 164; curved.rs 142; even_fill.rs 179,179; folded_flat.rs 54,205,205,207; folded_tabs.rs 18,18; loft_match.rs 246; mesh_any.rs 57,57,140,1052; prism.rs 76; revolve.rs 43,138; round_arr.rs 396,458,458,463; screw.rs 90,109,110; section_curve.rs 244,249; taper.rs 75,157; teeth.rs 203,203,211,708; tray.rs 108; triangulate.rs 34,34,36; twist.rs 562,682,811,1518,1542; two_spirals.rs 144,214; vase_mesh.rs 73
- `plane::cross` (39): bent.rs 164; boolean_any_trim.rs 444; boolean_touch.rs 257,1551; curved.rs 142,315,544; drill.rs 40; even_fill.rs 179; fastener.rs 428; fillet.rs 542; folded_flat.rs 206; loft_match.rs 246; mesh_any.rs 58; patch_mesh.rs 475,498,498; revolve.rs 42,137; round_geo.rs 612; screw.rs 109; section_curve.rs 92,247; spline_face.rs 166; sweep.rs 822; teeth.rs 218; tray.rs 108; triangulate.rs 35; twist.rs 562,572,608,626,635,635,811,1408,1518,1542; two_spirals.rs 144
- `space::cross` (1): fastener.rs 428
- `space::len` (58): boxes.rs 368,436; chart.rs 117,121,202,261; even_fill.rs 32,52,57; lean.rs 542; loft_match.rs 385; measure.rs 238; measure_checked.rs 413,424,477,517; mesh.rs 217,237,483,529; mesh_any.rs 170; mesh_curved.rs 62; mesh_spline.rs 35; mirror.rs 43; net.rs 61; net_tree.rs 166,173,316; normals.rs 58,80,95; round_measure.rs 72,72; screw.rs 97; spline.rs 298,405,417; step.rs 163,214,214,222,222,261,272; step_build.rs 188,203,373,503; step_many.rs 45; step_read.rs 359; step_spline.rs 110; taper.rs 166; teeth.rs 949; twist.rs 1197,1470; vase_mesh.rs 391,893,1130
- `plane::len` (61): boolean_any.rs 77,77,78; boolean_any_trim.rs 442; boolean_saddle.rs 90; boolean_touch.rs 282; boxes.rs 103; chart.rs 56,217,217; curved.rs 141,141,269,269,522,544,544; even_fill.rs 184,344; fillet_ring.rs 72,205,238,254; loft_match.rs 75,81; mesh_any.rs 99; mesh_spline.rs 136; normals.rs 139; regular_mesh.rs 211,1131; regular_soup.rs 71,125; revolve.rs 43,43,138,138; screw.rs 61,61,62,258; section_curve.rs 91,213; step.rs 356,357,359; sweep.rs 352,633; teeth.rs 563,567,567,607,607; tray.rs 107,107; twist.rs 63,627,754,973,1153,1582; two_spirals.rs 90
- `space::along` (14): lean.rs 538; measure.rs 164,176; mesh_curved.rs 107; regular_mesh.rs 865,1471; regular_soup.rs 41,106; sphere_torus.rs 156; step_build.rs 615,620; step_many.rs 84,93,118
- `space::mix` (8): boxes.rs 311; chamfer_edges.rs 721; clear.rs 171; fillet_ring.rs 356; lean.rs 485; screw.rs 39; twist.rs 994; vase_mesh.rs 563
- `space::tri_normal` (56): boolean_any.rs 175,1272,1477; boolean_behind.rs 61; boolean_proof.rs 134,211,293; defeature.rs 1371,1571,1581; defeature_move.rs 452; even_fill.rs 46; folded_clash_cv.rs 32,191; lean.rs 251; local.rs 337,352; local_out.rs 502; loft.rs 833,978; measure_closed.rs 162; mesh.rs 327,363,479; mesh_any.rs 169,1203; net.rs 61; net_tree.rs 123,129,165,241,316; normals.rs 79; outline_offset.rs 380; patch_mesh.rs 198,372; recognise.rs 347,545,1188,1234; regular_mesh.rs 720,1446,1526,1599,1632,1699; regular_soup.rs 23,117,165; round_measure.rs 193; sweep.rs 808; sweep_path.rs 476,516; tray_edge.rs 164; twist.rs 1469; vase_mesh.rs 391
- `plane::point_in_poly / crosses_ray (the != form)` (6): boolean_arr.rs 136; boolean_pool.rs 183; defeature_move.rs 547; mesh_any.rs 72; two_spirals.rs 210; vase_mesh.rs 724


## For the next part: what the app writes again (same tokens as a library function; not touched)

- `plane::cross` (1): app/src/mesh_outline.rs:51 cross
- `plane::dot` (1): app/src/mesh_outline.rs:54 dot
- `plane::len` (2): app/src/curves.rs:11 len, app/src/mesh_outline.rs:48 len
- `plane::sub` (2): app/src/curves.rs:8 sub, app/src/mesh_outline.rs:45 sub
- `space::add` (3): app/src/addons/sheet/flange.rs:63 add, app/src/addons/sheet/panel.rs:297 add, app/src/addons/sheet/trim.rs:64 add
- `space::cross` (12): app/src/addons/sheet/boxwrap.rs:298 cross3, app/src/addons/sheet/flange.rs:75 cross, app/src/addons/sheet/trim.rs:76 cross, app/src/fillet.rs:127 cross, app/src/handle.rs:52 cross, app/src/hole_panel.rs:160 cross, app/src/measure.rs:38 cross, app/src/model.rs:100 cross2, app/src/moving.rs:91 cross, app/src/picture.rs:57 cross, app/src/pointing.rs:21 cross, app/src/repeats.rs:77 cross
- `space::dot` (17): app/src/addons/gears/body.rs:29 dot, app/src/addons/sheet/flange.rs:72 dot, app/src/addons/sheet/trim.rs:73 dot, app/src/addons/sheet/unfold.rs:43 dot, app/src/deleting.rs:62 dot, app/src/doc_face.rs:18 dot, app/src/fillet.rs:121 dot, app/src/handle.rs:49 dot, app/src/hole_panel.rs:154 dot, app/src/measure.rs:32 dot, app/src/model.rs:591 dot, app/src/moving.rs:85 dot, app/src/picture.rs:53 dot, app/src/pointing.rs:18 dot, app/src/repeats.rs:68 dot, app/src/section.rs:33 dot, app/src/stepin.rs:324 dot
- `space::len` (7): app/src/addons/sheet/trim.rs:79 norm, app/src/deleting.rs:68 len, app/src/doc_face.rs:24 len, app/src/fillet.rs:130 len, app/src/measure.rs:41 len, app/src/moving.rs:97 len, app/src/repeats.rs:80 len
- `space::scale` (3): app/src/addons/sheet/flange.rs:69 mul, app/src/addons/sheet/panel.rs:301 mul, app/src/addons/sheet/trim.rs:70 mul
- `space::sub` (9): app/src/addons/sheet/flange.rs:66 sub, app/src/addons/sheet/trim.rs:67 sub, app/src/addons/sheet/unfold.rs:46 sub, app/src/doc_face.rs:21 sub, app/src/fillet.rs:124 sub, app/src/hole_panel.rs:151 sub, app/src/measure.rs:35 sub, app/src/picture.rs:61 sub, app/src/repeats.rs:71 sub

`crates/sketch` and `crates/thumbs`: no such function.

## The counter (tools/work/dups.py, program code, exact bodies of 8 tokens and more, as in debt 23)
| | groups | functions too many | lines |
|---|---|---|---|
| crates/kernel before | 31 | 79 | 318 |
| crates/kernel after | 13 | 21 | 124 |
| all crates before | 69 | 201 | 751 |
| all crates after | 60 | 143 | 557 |

## Tests

`crates/kernel`, all tests (`cargo test --profile work`, ignored ones not run): 68 `test result` groups before and
after. Before, on `../geo1.base`: 618 passed, 0 failed, 20 ignored. After: 648 passed, 0 failed, 20 ignored. The 30
more are the examples of the two new modules; every other group has the same numbers. The 7 warning lines of the
build are the same before and after.

`crates/app`: `cargo check --profile work` passes, also with `pub use geom::{cross3, dot3, sub3};` added at the end of
lib.rs for that run (the line the other work added in the main tree). The line is not in this copy.

One file of test data changed: `tests/bare_numbers.allow` lost the line `kernel/chart.rs 0.9`, because chart.rs no
longer has its own `frame` (it uses the one of sphere_torus, whose entry stays). The test itself asks for this.

## For the merge
- lib.rs: only `pub mod plane;` and `pub mod space;` (with one comment line) after `pub mod zero;`.
- geom.rs holds the re-exports itself (`pub use crate::space::{cross as cross3, dot as dot3, sub as sub3};`), so
  `pub use geom::{cross3, dot3, sub3};` in lib.rs works unchanged. If another work edited geom.rs, its additions have
  to go into plane.rs / space.rs.
- tools/work/RULES.md has the new rule 11; `tools/work/changed.sh` does not list it (it leaves out every RULES.md).

# Second part: the rest inside the kernel (work "geo2")

No result of the kernel changes. Nothing outside `crates/kernel` changed (except these notes).

## New names
| name | what it is | replaces |
|---|---|---|
| `space::angle(a, b)` | the angle between two directions | boolean_any_trim `between` (still passes it on under that name), fillet_general_path `angle` |
| `space::lift(p, z)` | a point of the plane at a height | lean, ridge, stroke_roof `up` |
| `space::boxes_apart(a, b, m)` | more than m between two boxes, corners by reference | boolean_any `boxes_apart` (passes it on); boxes `apart` (`Box3`) is now a one-line adapter to it |
| `space::mix` | now `mix<const N: usize>`: any count of numbers | boxes `mixed` (four numbers) |
| `union_find::root_halving` | root in a parent list, shortens the way (crate only, new file) | 6 copies: boolean_any, boolean_asm x2, boolean_touch, folded_build, mesh |
| `union_find::root_walk` | the same, list left as it is (crate only) | 2 copies: boolean_any, boolean_touch |
| `model::loops_of(f)` | outer loop, then inner loops of a face (crate only) | boolean_many `loops`, defeature (passes it on), regular_mesh |
| `model::plane_face(origin, normal)` | an empty plane face turned outwards (crate only) | feature, prism, taper (passes it on), twist |
| `Around::faces_at(v)` (fillet_chain.rs) | the faces at a vertex | the method `round` of defeature_move and offset_body |
| `loft_match::spans_of(p)` | a side of an outline as spans (beside `sweep_of`) | loft, sweep |

Choices:
- `boxes_apart` / `apart`: ONE body in `space`; `apart` stays as the adapter because its callers hold `Box3`.
- `mixed` / `mix`: one generic form, plainly simpler.
- Homes of the rest: union-find belongs to no one file (boolean engine, sheets, mesh), so a small file of its own;
  loops and plane face are about `Face`, so model.rs; faces at a vertex is a question to `Around`.
- Existing homes that stayed: `locate::loop_dist` (chamfer's `loop_dist_xy` is gone), `step::real` (step_many uses
  it), `fillet::insert_use` (fillet_general_lay uses it).
- boolean_arr `in_poly` became the same as `plane::point_in_poly` after point 3 and now passes that on.

## The guarded forms of `unit` (left: no two are the same)
| file, function | zero length gives | threshold | arithmetic |
|---|---|---|---|
| folded `unit` | the vector itself | not `l > 0` | times 1/l |
| boolean_pool `unit3` | `None` | not (finite and `l > 0`) | times 1/l |
| normals `unit` | `None` | not `l > guard.direction.solids` (finiteness not asked) | divides by l |
| step_read `unit3` | `None` | not `l > guard.direction.solids`, or not finite | divides by l |
| sweep_path `unit` | zero (length raised to the guard) | `guard.division.solids_at` | divides |
| loft_match `unit2` (plane) | zero (length raised to the guard) | `guard.division.solids_at` | `hypot`, divides |
| drill `unit3` (also listed) | NaN | none | times 1/l |

Each has a comment line saying how it differs from `space::unit` / `plane::unit`.

## Inline pieces replaced (368)
Same operations in the same order. Checked: the compiler for the types; for all but the three `crosses_ray` a
script wrote every new call out by the library's formula and compared it with the old text (the only differences:
the closure's variable name in two `from_fn`, and its own misreading of `.sqrt()` in the 16 pieces under a root).

| now | count | files (times) |
|---|---|---|
| plane::along | 12 | arcs 2, bent 2, boolean_arr, chamfer, curved, twist 5 |
| plane::cross | 43 | bent, boolean_any_trim, boolean_asm, boolean_touch 4, chamfer, curved 4, even_fill, fillet, folded_flat, loft_match, mesh_any 3, patch_mesh 3, revolve 2, round_geo, section_curve 2, spline_face, sweep, teeth, tray, triangulate, twist 10, two_spirals |
| plane::crosses_ray | 3 | boolean_arr, boolean_pool, mesh_any |
| plane::dist | 8 | boolean_arr, drill, mesh_any 2, round_measure 4 |
| plane::dot | 58 | arcs 5, bent 3, boolean_any_trim, boolean_arr 3, boolean_touch 4, chamfer, curved, even_fill 2, folded_flat 2, folded_tabs 2, loft_match, mesh_any 6, revolve 2, round_arr, round_measure, section_curve 3, spline_surface, stroke_roof, taper, teeth 4, tray, triangulate, twist 6, two_spirals 3, vase_mesh 2 |
| plane::dot (under a `sqrt`) | 16 | bent, boolean_arr 4, chamfer, chart, folded_flat 2, prism, round_arr 3, taper, triangulate 2 |
| plane::len | 64 | boolean_any 2, boolean_any_trim, boolean_saddle, boolean_touch 2, cdt 2, chart 3, curved 7, defeature_move 2, even_fill 3, fillet_ring 4, loft_match 2, mesh_any 3, mesh_spline, regular_mesh 2, revolve 4, screw, section_curve 2, step, sweep 2, tray 2, twist 8, two_spirals 4, vase_mesh 5 |
| plane::mix | 5 | boolean_touch 2, loft_match, round_arr, sweep |
| plane::orient | 10 | boolean_any, boolean_proof, defeature_move, folded_clear, local_out, mesh_any, recognise, round_measure 3 |
| space::along | 20 | lean, local_out, measure 5, measure_closed, mesh_curved 2, regular_mesh 2, regular_soup 2, sphere_torus, step_build 2, step_many 3 |
| space::cross | 1 | fastener |
| space::dot | 3 | chamfer, fastener 2 |
| space::len | 2 | ridge, stroke_roof |
| space::len (from `dot(x, x).sqrt()`) | 57 | boxes 2, chart 4, even_fill 3, lean 4, loft_match, measure, measure_checked 8, mesh 6, mesh_any, mesh_curved, mesh_spline, mirror, net, net_tree 3, round_measure 2, screw, spline 4, step 7, step_build 4, step_many, step_read |
| space::mix | 10 | chamfer_edges 2, clear, defeature_way, fillet_ring, lean, ridge, screw, twist, vase_mesh |
| space::tri_normal | 56 | boolean_any 3, boolean_behind, boolean_proof 3, defeature 3, defeature_move, even_fill, folded_clash_cv 2, local 2, local_out, loft 2, measure, measure_closed, mesh 3, mesh_any 2, net, net_tree 5, patch_mesh 2, recognise 6, regular_mesh 6, regular_soup 3, round_measure, step_many, step_swept, sweep, sweep_path 2, tray_edge |

## Inline pieces left, and why
- 3D or 4-number vectors of which only x, y (or a pair) are used: the plane function takes `[f64; 2]`, and building
  one would be new code. boolean_any.rs 79 (also the `from - to` form on that line), boxes.rs 105, drill.rs 42,
  normals.rs 140, regular_soup.rs 72, 126, 133, screw.rs 62, 91, 110, 111, 259, 309, section_curve.rs 280,
  step.rs 357, 358, teeth.rs 564, 568, 608, 1037, twist.rs 970, 1150, 1198, 1579, two_spirals.rs 91.
- A number added BEFORE the sum (`1.0 + a0*b0 + a1*b1` adds in another order than `1.0 + dot`): taper.rs 77,
  twist.rs 679.
- Point inside an outline with the division first (`/ dy * dx`, `plane::crosses_ray` multiplies first):
  defeature_move, two_spirals, vase_mesh.
- Factors or terms in another order than the library (same value by commutation in places, but not sign for sign):
  net_tree `on` and outline_offset `on` (`a + b * k`), regular_soup `p + (q - p) * x`, section_curve
  `d[1]*t[0] - d[0]*t[1]`, vase_mesh `way[1]*up[0] - way[0]*up[1]`, mesh.rs `(b - a) * k / cuts`, `from_fn` with
  `v[i] - h * z[i]` (a minus, not `along`) or with two or more directions added.
- `add`, `sub`, `scale` written out as arrays: not on the lists of part one, not looked for systematically, not replaced.
- Line numbers above are those of the finished tree. The search finds plain forms only: a lower bound.

## The other two lists as they are now
Near copies, still there: the guarded `unit` forms above; chamfer `dot3_` (now calls `space::dot`); teeth
`angle_of`; regular_mesh `far`; net_tree / outline_offset `on`; step_build `scale`; mirror `neg`; the point-inside
tests of mesh_curved, mesh_any, vase_mesh, regular_mesh; `area2` / `shoelace`; `dist2seg` / `seg_dist`; cdt
`orient`; the `frame` / `plane_basis` family; `mid3` / `mid` / `between3`; round_pair `boxes_apart` (of two faces);
curved `up` (height 0); the HashMap union-finds of boolean_arr and round_arr (the one pair levels.py still reports;
same once names are put aside, not exact) and the one of step_place; the closure `root` in measure.rs.
Not touched as the brief says: the large copies of the booleans, of the STEP check and of the STEP reader.

Exact groups left (dups.py, 8 tokens): none in crates/kernel.

## The counters
`tools/work/dups.py`, program code, exact bodies, threshold 8 tokens:
| | groups | functions too many | lines |
|---|---|---|---|
| crates/kernel before | 13 | 21 | 124 |
| crates/kernel after | 0 | 0 | 0 |
| all crates before | 60 | 143 | 557 |
| all crates after | 48 | 123 | 436 |

`tools/work/levels.py crates/kernel`:
| | before | after |
|---|---|---|
| exact copies (>= 12 tokens), extra functions | 21 | 0 |
| copies once names are put aside, extra functions | 21 | 1 |
| pieces of 28+ tokens in 4+ functions: functions | 555 | 523 |
| tokens in them | 36468 of 766897 (4.8%) | 31998 of 762470 (4.2%) |

## For the app part: what the app writes again (not touched)
Besides the list of part one:
- `space::angle`: app/src/measure.rs
- `union_find::root_halving` (crate only now): app/src/regions.rs (`top`)
- `space::boxes_apart` with margin 0: app/src/combining.rs
- `space::lift` written inline: app/src/handle.rs, app/src/addons/sheet/panel.rs
- `loops_of` written inline: app/src/seams.rs, model.rs, fillet.rs, doc_lean.rs, doc_regions.rs, deleting.rs,
  addons/gears/body.rs
These are searched by pattern and by equal token rows: a lower bound. crates/sketch and crates/thumbs: none found.
`union_find`, `loops_of`, `plane_face` would have to become public for the app to use them.

## Tests
`crates/kernel`, all tests (`--profile work`, ignored ones not run): 68 groups. Before: 648 passed, 0 failed, 20
ignored. After: 650 passed, 1 failed (bare_numbers: round_arr's 0.371 now stands once, inside `plane::mix`; its
entry in `tests/bare_numbers.allow` was shortened from `0.371*2` to `0.371`), 20 ignored; that test run again
afterwards: 2 passed. The 3 more are the examples of the new functions.

## For the merge
- crates/kernel/src: the changed files (tools/work/changed.sh) and the new union_find.rs (`mod union_find;` in lib.rs).
- crates/kernel/tests/bare_numbers.allow: one entry shortened.
- docs/changes/geometry-library.md.

`crates/app`: `cargo check --profile work` passes (24 warnings; not compared with a check of the untouched tree).
Kernel warnings of the test build are those of the start (unused imports that the replacements left were removed).
