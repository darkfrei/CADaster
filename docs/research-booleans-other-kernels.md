# How other solid modelling kernels make booleans fast

For the CADaster lead. Researched 2026-12-25.

## How to read this

- **[Sn]** = read in source n (list at the end). Pages were read through a fetch tool that returns a
  summary of the page, not the raw text. Check the page itself before relying on a fine detail.
- **[C]** = my own conclusion, estimate or textbook knowledge from memory. Not from a source.
- No source code was read. Method descriptions are in my own words.

Words used once explained: **kernel** = the geometry library under a CAD program. **B-rep** = a body
stored as its faces, edges and vertices with exact surfaces. **Boolean** = union, subtraction, common
part. **Broad phase** = the cheap first pass that discards pairs which cannot touch. **Bounding box** =
the smallest axis-aligned box round a shape. **BVH** = a tree of boxes inside boxes, so whole groups are
rejected at once. **Tolerance** = how far apart two things may be and still count as touching.

## Short answer to the owner

1. In your measurement the cut is 0.14 s of about 1.85 s (0.14 + 0.22 + 0.86 + 0.63) **[C, from your numbers]**.
   The time goes into preparing, proving and repeating, not into intersecting surfaces.
2. "Find all intersections analytically": for many pairs yes, not for all (question 3). It would not
   help much here, because the whole cut is already small **[C]**.
3. "Unite all the negative bodies first, subtract once": subtract once, yes. Uniting first, no. Give the
   kernel the list of tools in one operation; a union beforehand is an extra boolean **[C, see question 4]**.
4. I found no published proof that any kernel does such a cut in 0.1 s on a named machine (question 6).

## 1. Stages of a boolean

| Kernel | Stages | Data kept | Reused |
|---|---|---|---|
| Open CASCADE (OCCT) | Intersect (vertex/vertex, vertex/edge, edge/edge, vertex/face, edge/face, face/face), then build [S1] | One shared table of shapes and contacts [S1] | Intersection result serves several operators [S2] |
| Parasolid | Not found | Not found (tolerances: see question 5) | Not found |
| ACIS | Not found | Not found | Not found |
| CGAL corefinement (triangle meshes) | Cut both meshes along the crossing lines, then select parts [S8] | Meshes plus optional exact points [S8] | One corefinement serves several booleans [S8] |
| CGAL Nef | Stages not described on the page [S9] | A local "sphere picture" per vertex plus global edges, faces, volumes [S9] | Not stated |
| Manifold (meshes) | Broad phase, intersect, triangulate, remove slivers [S10] | Triangle meshes, BVH [S10] | Records operations, computes on demand, shared results once [S11] |
| truck (Rust, B-rep) | Not documented [S17, S18] | Not found | Not found |

**Open CASCADE in more detail** [S1]. A "pave" is a point marking a split position on an edge; a "pave
block" is the piece of edge between two of them; a "common block" groups pieces that coincide.

1. Fill the table; find candidate pairs by bounding boxes.
2. Vertex/vertex: merge clusters into one vertex.
3. Vertex/edge: add split points, split the edges.
4. Edge/edge: new vertices or coinciding pieces.
5. Vertex/face, then edge/face; record per face what lies inside it, on it, or comes from crossings.
6. Make the split edges.
7. Face/face: intersection curves and points.
8. Make the new edges on the faces, and their curves in the face's own (u,v) coordinates.
9. Handle degenerate edges (for example the pole of a sphere).
10. Building part: split vertices, edges, wires, faces, shells, solids; then pick by operator; then
    correct tolerances. It records which input shape became which output shape.

Within one run it caches point projectors and inside/outside classifiers per shape [S1].

**[C]** Lesson: lower-dimensional contacts are settled first, so face/face work starts with known shared
points. Nothing I read says that OCCT keeps boxes or meshes from one operation to the next.

## 2. How candidate faces are found

| Kernel | Method | Meshes first? |
|---|---|---|
| OCCT | Box per sub-shape [S2]; BVH queried against itself [S5]; tighter rotated boxes optional, off by default [S2] | None among the listed stages [S1], so not as a general step **[C]**; a face polyhedron is used in some intersection code [S6] |
| Manifold | Parallel BVH over triangle boxes [S10] | Input is already a mesh |
| QuickCSG (meshes) | One k-d tree (space cut by planes) over all solids, skipping regions that cannot reach the result [S12] | Input is already a mesh |
| CGAL | Not stated on the pages read [S8] | Input is already a mesh |
| Parasolid, ACIS | Not found | Not found |
| truck | Not documented | From memory it meshes first **[C, unverified]** |

- The rotated boxes help only when the plain boxes overlap but the rotated ones do not; otherwise they
  are pure extra cost (a third party's reading of OCCT) [S5].
- **[C]** A kernel with exact surfaces does not need a mesh to bound a face. A box from the surface type
  and the face's (u,v) range is enough. It must be conservative: a curved face bulges beyond its edges,
  so a box of the edges alone can miss pairs.

## 3. Surface-surface intersection

### Pairs of plane (P), cylinder (Cy), cone (Co), sphere (S), torus (T)

Rows without a source tag are textbook geometry from memory **[C]**; test them before use. "Quartic" =
a degree-4 space curve with no description as lines and conics.

| Pair | Closed-form special cases | General case | Source |
|---|---|---|---|
| P-P | line; none; same plane | line | [C] |
| P-Cy | circle (plane square to axis); 0, 1 or 2 lines (plane parallel to axis) | ellipse | [C] |
| P-Co | circle, ellipse, parabola, hyperbola; through apex: point or 1-2 lines | a conic, always | [C] |
| P-S | point; none | circle | [C] |
| P-T | 2 circles if plane square to axis, or containing it, or touching twice (Villarceau circles); spiric curves if parallel to axis | plane quartic | [S22] |
| Cy-Cy | parallel axes: 0-2 lines; crossing axes, equal radii: 2 ellipses | quartic | [S14] |
| Cy-Co | same axis: circles; some tangent layouts: ellipse(s), or ellipse and line | quartic | [S14] |
| Cy-S | centre on axis: 0-2 circles; some layouts touch at one point | quartic | [S14] |
| Cy-T | same axis: circles | degree 8 | [C], degree [S23] |
| Co-Co | same axis: circles; parallel axes and equal half-angle: conic; shared tangent line: ellipse and line | quartic | [S14] |
| Co-S | centre on axis: up to 2 circles | quartic | [S14] |
| Co-T | same axis: circles | degree 8 | [C], degree [S23] |
| S-S | point; none; same sphere | circle | [C] |
| S-T | sphere centre on torus axis: circles | degree 8 | [C], degree [S23] |
| T-T | same axis: circles; other circle pairs can be detected | degree 8 (6 or 4 left after circles) | [S23, S24] |

- Miller and Goldman find the conic cases of the natural quadrics (plane, sphere, cylinder, cone) with
  geometric tests (distances, angles), solving nothing above degree 2. Their table of examples says it is
  not complete [S14].
- Every conic lying on a torus is a circle, of three known families, so torus-torus circles can be found
  with line and circle tests [S23, S24].

### General quadric pair (quadric = any surface given by a degree-2 equation)

| Method | What it gives | Weakness or note | Source |
|---|---|---|---|
| Levin 1976/79 | Finds a ruled surface in the family spanned by the two quadrics and parameterises the curve on it | Trouble with singular curves; floating point can give the wrong topology | [S15] |
| Wang, Joe, Goldman 2002; Wang, Goldman, Tu 2003 | Reduce to plane cubics; improve Levin to tell apart singular and multi-part cases | Read only as summarised by others | [S15] |
| Dupont, Lazard, Lazard, Petitjean | Exact parameterisation by case type with nearly the fewest square roots | For rational input quadrics; worked example traces show 10 ms | [S15, S16] |
| Projection and lifting (2019) | Projects the curve to a plane quartic, then recovers height | Maple prototype, about 0.14 to 6.5 s per example, so not a speed model | [S15] |

**[C]** For CADaster: conic special cases by geometric tests first; the general quartic as a
parameterised curve from the simpler surface's ruling lines (cylinder, cone). No pair here needs a mesh.

### Marching and missed loops

"Marching" = follow the curve in small steps from a start point.

- Marching needs a start point on every branch, so a small closed loop with none is missed [S19].
- Cure 1: find "collinear normal points" (where both surface normals lie on one line), which lie inside
  loops, and split the patches there so every branch crosses a border [S19].
- Cure 2: determine the whole topology of the curve before tracing (Grandine and Klein); other tests rule
  loops out [S19].
- A related method subdivides until no sub-patch pair can contain a loop. It finds all curves if there
  are no singular points; with singular points it promises at least one of them [S20].
- **[C]** For torus pairs, the same idea is practical: find the points where the curve turns (critical
  points) in one torus parameter, then trace between them.

## 4. Many tools at once

| Kernel | Takes a list of tools? | What is said about cost | Source |
|---|---|---|---|
| OCCT | Yes: a list of objects and a list of tools, any number [S2, S4] | All go into one table and are intersected together; no official comparison with one-by-one found | [S1, S2] |
| OCCT "cells builder" | Splits everything once, then you choose which cells to keep | Several results from one split | [S3] |
| Manifold | Yes; a chain of unions is flattened into one | Smaller meshes first; bodies with separate boxes are joined by copying, with no intersection | [S11] |
| QuickCSG | Any boolean expression over N solids in one pass | One pass beat tree and sequential order in the paper | [S12] |
| Parasolid, ACIS, CGAL | Not established from what I read | Not found | |

QuickCSG, 4 threads on an i5 750 at 2.7 GHz, meshes [S12]:

| Case | One pass | Pairwise as a tree | One after another |
|---|---|---|---|
| T1 | 0.125 s | 0.363 s | 0.619 s |
| H | 0.524 s, 0 errors | 2.396 s, 9147 errors | 2.244 s, 50258 errors |

- Manifold, parallel case: finished parts wait in a queue ordered by vertex count; the smallest pair is
  combined next [S11].
- **[C]** One operation with N tools pays once for splitting a much-cut face, for assembly and for the
  check. One-by-one pays N times, on a body that grows each time, which is roughly quadratic.
- **[C]** Tools that do not overlap each other need no union at all: they are simply a list.

## 5. Checking the result

| Kernel | What is checked | When | Source |
|---|---|---|---|
| OCCT input | Arguments must be valid for the shape checker (BRepCheck); solids tested for being inside-out | The inside-out test is on by default; skipping it saves up to 10% with many solids | [S2, S3] |
| OCCT result | Tolerances are corrected so that the result passes BRepCheck; passing is necessary, not sufficient | Part of the build | [S2, S3] |
| OCCT deeper checks | `bopargcheck`: small edges, self-intersection, mergeable vertices and edges, curve-on-surface; `bopcheck`: self-interference, levels 0-9 | Separate commands, on request | [S7] |
| ACIS as used in BricsCAD | Levels 0-70; default 10 = basic geometry and topology; face/face intersection only at 70 | Audit and solid-edit commands | [S25] |
| Autodesk Inventor | Seven levels, default 3; face/face intersection only at 7 | On request through the API | [S26] |
| Parasolid | Not opened (see "could not find") | | |

- **Tolerant modelling** (I believe this paper comes from the Parasolid developers **[C]**): each vertex has a tolerance ball and each loose edge a
  tolerance tube. Things touch if closer than the sum of their tolerances; a vertex tolerance is at least
  that of its edges. On conflict, tolerances grow and redundant topology is removed [S13].
- OCCT grows tolerances the same way: a merged vertex gets the ball enclosing the old balls [S2].
- **[C]** I read no statement that any of them meshes the whole result and searches for gaps after each
  boolean. Validity rests on construction plus cheap tests; expensive ones are asked for.

## 6. Published timings

**No honest published number for "N holes in one body" or "100-1000 tools" with version and machine in a
commercial B-rep kernel was found.** What there is:

| What | Numbers | Version, machine | Source |
|---|---|---|---|
| OCCT, 193 solids, 1,155 faces, mostly freeform (B-spline) | 12.0-13.7 s before, 9.3-10.2 s after a pull request | Windows 11, 24 cores, 192 GB; author's own run | [S6] |
| OCCT, 2,863 solids, 17,175 faces, 8 threads | 334-342 s before, 271-286 s after; memory 75 GB to 7.6 GB | same | [S6] |
| OCCT, 7,306 bricks and a former, 43,836 faces | 966 s before, 565 s after | same, 24 threads | [S6] |
| OCCT "fuzzy" (extra tolerance) on one overlapping-edge case | about 45 times faster | i5-3450, 3.10 GHz | [S3] |
| OCCT "glue" (promise that faces coincide) | about 70% better; 64 spline boxes | not stated | [S3] |
| Onshape, tyre tread | 14 booleans 19 s; 28 simpler ones 9 s; 12 booleans 5 s | not stated | [S27] |
| SolidWorks pattern, "Geometry Pattern" off/on | 0.50/0.23 s and 0.81/0.26 s | not stated | [S28] |
| OpenSCAD meshes, old exact engine vs faster one | e.g. spheres grid 188 s to 1.1 s | not stated | [S21] |
| truck example | 13 s on M1 MacBook Air; another user: 10.3 s debug, 1.3 s release | M1 Air for the first only | [S18] |

In the truck report, about half the time of the point-finding routine was memory allocation, as one user
estimated [S18].

## 7. Parallelism

| Who | Threaded | Source |
|---|---|---|
| OCCT | A switch, off by default; some steps grouped by face, per-face caches freed after each group; per-thread caches can cost much memory | [S2, S6] |
| CGM (Spatial's other kernel) | Face/face intersections of the boolean, in several processes | [S29] |
| ACIS | Thread-safe on separate data; faceting one body about 2 times on 6 threads, many bodies 6-7 times. Booleans not mentioned | [S30] |
| Manifold | Broad phase and parts of the boolean; triangulation and sliver removal not yet (that page); parallel only above a size threshold | [S10, S11] |
| Parasolid | Rendering may run beside other functions; nothing on booleans | [S31] |

**[C]** Naturally independent: face/face pairs, splitting each face, meshing each face, checking each face.

## 8. Patterns: the same tool at many places

| Who | What is said | Source |
|---|---|---|
| Onshape | "Face pattern" copies faces and edges without recomputing the feature. A feature pattern now does this itself when all copies have identical topology; otherwise per copy | [S27] |
| SolidWorks | "Geometry Pattern" copies the exact geometry instead of rebuilding each copy from its rules | [S28] |
| Manifold | Moving a computed body is far cheaper than recomputing it; cache and transform | [S11] |
| OCCT, Parasolid, ACIS kernel level | No reuse of one intersection for many placements found | |

**[C]** This reuse is in the feature layer. It is valid only when the surroundings of each copy are the
same: the target surfaces map onto themselves under the copy's move (holes shifted within one flat face,
or turned round a shared axis), and the copy stays clear of other edges and copies.

## What this means for CADaster

Ranked by gain against risk. Gains are estimates from your one measurement **[C]**; nothing was run.

| # | Change | Expected gain | Risk and guard |
|---|---|---|---|
| 1 | Stop proving the whole result in the interactive path. Check only new and changed edges and faces: each edge used twice in opposite directions, loops closed, new curves lie on both surfaces within tolerance, points on the right side. Run the full proof in the background, on export and in tests | Most of 0.86 s; the local check is likely some hundredths | Misses a fault far from the cut, or a face crossing that topology tests cannot see. Guard: background proof flags the step; compare both in tests |
| 2 | Never repeat an old cut: keep each history step's result, keyed by the content of its inputs and settings | Up to 0.63 s | Stale result if the key misses an input; memory. Guard: hash everything, limit the cache |
| 3 | Find face pairs from conservative boxes computed from the exact surfaces, in a tree; no mesh | Most of 0.22 s | A box that is too small silently drops a contact. Guard: test against the mesh method on many models before switching |
| 4 | Store per face its box, display mesh and check status with the body; carry them through for untouched faces | Makes later operations scale with what changed, not with 800 faces | Wrong invalidation. Guard: a face with any changed edge is dirty |
| 5 | Take all tools in one operation; group by box overlap; never union first | N tools: one assembly and one check instead of N. Large for 100+ | One bad tool fails the batch; overlapping tools are harder. Guard: fall back to one by one |
| 6 | Run face pairs, face splitting, meshing and checking in threads | Maybe 2 to 6 times on those stages (compare [S30]); not on serial assembly | Result order must stay fixed; memory per thread [S6] |
| 7 | Patterns: intersect one copy, move the curves to the others, under the conditions in question 8 | Intersection cost of N copies close to 1; assembly still grows with N | Wrong where a copy differs. Guard: test the conditions, else compute normally |
| 8 | Complete the closed-form table; use critical points for start points on torus and general quadric pairs | Little speed now; better robustness | Maths effort; tolerance behaviour near tangency |

Reading of items 1-3: if the four measured times simply add up, they remove about 1.71 of 1.85 s and leave
the 0.14 s cut plus the new local check and box building **[C]**. Verify what else the 0.86 s mesh is used
for: if the display needs it anyway, item 4 (mesh only changed faces) is what saves that part.

## Could not find, or could not open

- Parasolid: boolean stages, broad phase, local checking, tool lists, boolean threading. The brief's
  "local checking" is therefore **not verified here**. Search results offered third-party copies of the
  Parasolid manuals (q-solid.com) and old ACIS manuals (a university server). I did not open them for
  content, because their publishing rights are unclear for a clean-room project. That is your call.
- ACIS: stages and checker levels from Spatial itself (levels above are from products that use it or its
  relative; that Inventor's kernel descends from ACIS is from memory **[C]**).
- `dev.opencascade.org` is closed by this session's network settings; it redirects to `occt3d.com`, which
  I did not use after a fetch there stalled. So: reference manual (including which pairs OCCT solves
  analytically), forum threads on many-tool cuts, release notes. The documentation was read from the
  project's GitHub copy and a mirror, and only partly: the pages are long and cut off.
- HAL papers (full Dupont et al. parts, implementation timings): the site's bot protection refused.
- Two GitHub pages with promising timings, refused by the fetch service's rate limit, unread:
  github.com/tangency-labs/solidcraft/pull/30548 (pattern of hundreds of pockets) and
  github.com/AlexPl292/cadai/issues/144 (one boolean for a whole pattern).
- One Onshape forum thread on hundreds of holes: the site disallows automated reading.
- CGAL: how it finds face pairs, and any timings. truck: any description of its boolean method.
- Any official statement comparing one N-tool boolean with N single ones in a B-rep kernel.

## Sources

- [S1] OCCT Boolean Operations guide, mirrored PDF:
  https://hxf0223.github.io/assets/pdf/occt7_official/user_guides/occt_boolean_operations.pdf
- [S2] OCCT boolean specification (sections on data, tolerances, options), project repository:
  https://raw.githubusercontent.com/Open-Cascade-SAS/OCCT/master/dox/specification/boolean_operations/boolean_operations.md
- [S3] Same file, later part (advanced options, cells builder, performance figures; same address).
- [S4] Same as S1, later part (multiple arguments, parallel switch; same address as S1).
- [S5] Third-party note on OCCT's pair iterator: https://cnblogs.com/opencascade/p/BOPDS_Iterator.html
- [S6] OCCT pull request 1750, speed and memory on many faces:
  https://github.com/Open-Cascade-SAS/OCCT/pull/1750
- [S7] OCCT test harness manual:
  https://raw.githubusercontent.com/Open-Cascade-SAS/OCCT/master/dox/user_guides/draw_test_harness/draw_test_harness.md
- [S8] CGAL, boolean operations on meshes: https://doc.cgal.org/latest/PMP_Boolean_operations/index.html
- [S9] CGAL, 3D Nef polyhedra: https://doc.cgal.org/latest/Nef_3/index.html
- [S10] Manifold library wiki: https://github.com/elalish/manifold/wiki/Manifold-Library
- [S11] Manifold performance considerations: https://github.com/elalish/manifold/wiki/Performance-Considerations
- [S12] QuickCSG, booleans of N solids: https://arxiv.org/pdf/1706.01558
- [S13] Jackson, local tolerances (1995): https://ftp1.cs.wisc.edu/pub/users/prem/jackson-SM-95.pdf
- [S14] Miller and Goldman, conic sections of natural quadrics:
  https://people.eecs.ku.edu/~jrmiller/Papers/GeomAppNPQSIC.pdf
- [S15] Intersection of two quadrics through projection and lifting (with a survey):
  https://arxiv.org/pdf/1903.06983
- [S16] Dupont, Lazard, Lazard, Petitjean, part III, singular cases: https://core.ac.uk/download/50453502.pdf
- [S17] truck-shapeops documentation: https://docs.rs/truck-shapeops/0.4.0/truck_shapeops/fn.and.html
- [S18] truck issue 68, slow booleans: https://github.com/ricosjp/truck/issues/68
- [S19] Patrikalakis, Maekawa, Cho, online book, loops:
  https://web.mit.edu/hyperbook/Patrikalakis-Maekawa-Cho/node109.html
- [S20] Berkeley thesis report, robust surface intersection (1992):
  https://www2.eecs.berkeley.edu/Pubs/TechRpts/1992/6140.html
- [S21] OpenSCAD fast-csg micro benchmarks: https://gist.github.com/ochafik/2db96400e3c1f73558fcede990b8a355
- [S22] Toric section (also Villarceau and spiric cases): https://en.wikipedia.org/wiki/Toric_section
- [S23] Kim et al., conics in torus-torus intersection (2000):
  https://koreascience.or.kr/article/JAKO200011920959088.pdf
- [S24] Circles in torus-torus intersections, abstract:
  https://research.knu.ac.kr/en/publications/circles-in-torus-torus-intersections/
- [S25] BricsCAD SPACHECKLEVEL:
  https://help.bricsys.com/en-us/document/system-variable-reference/s/spachecklevel-system-variable
- [S26] Inventor IsEntityValid:
  https://help.autodesk.com/cloudhelp/2025/ENU/Inventor-API/files/SurfaceBody_IsEntityValid.htm
- [S27] Onshape tech tip, faster patterns:
  https://www.onshape.com/en/resource-center/tech-tips/tech-tip-how-to-create-faster-patterns-in-onshape
- [S28] SolidWorks blog, Geometry Pattern:
  https://blogs.solidworks.com/solidworksblog/2013/09/solidworks-geometry-pattern-a-simple-option-to-make-patterns-regenerate-faster.html
- [S29] Spatial, multiprocessing in ACIS and CGM:
  https://blog.spatial.com/3d-modeling/3d-acis/cgm/multi-processing-acis-and-cgm
- [S30] Spatial, thread-safe ACIS: https://blog.spatial.com/3d-acis/seven-years-thread-safe-3d-acis-modeler
- [S31] Siemens, Parasolid v33.0 highlights:
  https://blogs.sw.siemens.com/plm-components/parasolid-v33-0-release-highlights/
