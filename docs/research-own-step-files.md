# What the owner's own STEP files contain (measured 2026-12-21)

STATE: measured by me with OpenCascade (python OCP) and a text count of the entity names.
171 of 177 STEP files from `import-step` were read (not read: 6 files of 13-31 MB, too slow
to bring over). 93 of them have an STL of the same name in `import-stl`.

## Where the files come from
- 161 files: Autodesk Fusion ("Autodesk Translation Framework" v13-v15), schema AP214.
- 10 files: PTC Creo Elements/Direct Modeling 19 (the .stp files).
- 22 files are assemblies (NEXT_ASSEMBLY_USAGE_OCCURRENCE), 49 files hold more than one solid
  (up to 62).

## Are they sound
- 170 of 171 are valid for OpenCascade. Not valid: `sil-g-container v10.step`.
- Every file holds closed solids (MANIFOLD_SOLID_BREP); one has a hollow (BREP_WITH_VOIDS).
- STEP against STL of the same name, 93 pairs: 92 have the same bounding box (within 0.05 mm)
  and the same volume (within 0.5 %, the STL is a little smaller or larger because round faces
  are cut into flats). The one that differs, `soldering-stone-holder`, has the same volume but
  its two solids lie differently in the STL (moved apart for printing).

## What a reader must know (all 171 files together)
| entity | files | count |
|---|---|---|
| PLANE | 171 | 25703 |
| CYLINDRICAL_SURFACE | 163 | 7687 |
| CONICAL_SURFACE | 131 | 2331 |
| TOROIDAL_SURFACE | 80 | 744 |
| SPHERICAL_SURFACE | 34 | 411 |
| B_SPLINE_SURFACE_WITH_KNOTS (incl. rational) | 86 | about 3800 |
| LINE | 171 | 81132 |
| CIRCLE | 164 | 17029 |
| B_SPLINE_CURVE_WITH_KNOTS | 103 | 9012 |
| ELLIPSE | 73 | 3735 |
| SURFACE_CURVE | 8 (Creo only) | 693 |

Never met: SURFACE_OF_REVOLUTION, SURFACE_OF_LINEAR_EXTRUSION, OFFSET_SURFACE, PCURVE,
SEAM_CURVE, TRIMMED_CURVE, SHELL_BASED_SURFACE_MODEL, DEGENERATE_TOROIDAL_SURFACE.

- No face and no edge carries a name (0 of 171 files). Colours: every file (COLOUR_RGB).
- A full round face comes both ways: 1562 faces go the whole turn as ONE face (with a seam
  edge), 12676 are parts of a turn. So "one cylinder = two halves" is not something we may
  expect from other programs; the reader must take a whole-turn face with a seam.

## How far each step of the kernel gets us (171 files)
| what the kernel must know | files that open completely | running total |
|---|---|---|
| planes only | 5 | 5 (3 %) |
| + cylinder, edges line/circle | 10 | 15 (9 %) |
| + cone, edges line/circle | 20 | 35 (20 %) |
| + ELLIPSE edges (plane cuts a cylinder or cone at a slant) | 12 | 47 (27 %) |
| + spline edges on these surfaces (cylinder meets cylinder) | 9 | 56 (33 %) |
| + sphere and torus | 29 | 85 (50 %) |
| + spline surfaces | 86 | 171 (100 %) |

- Small files are simple, large are not: among the 42 smallest (8-62 KB) 19 need only planes,
  cylinders and cones; among the 42 largest only 4.
- In the files with spline surfaces these are often few: in 17 of 83 they are at most 5 % of the
  faces, the median is 14 %. In all files together spline faces are 10 % of the faces.

## What follows
1. Half of the owner's own parts cannot be opened as exact geometry until the kernel has spline
   surfaces. That is far away. So the reader needs a second way from the start: a face the
   kernel does not know is kept as it stands in the file (shown, measured, exported back
   unchanged) and only refuses to be cut or changed. Then every file opens, and the exact part
   grows with the kernel.
2. The order ellipse -> sphere/torus from research-kernel-roadmap.md is confirmed by these
   numbers: ellipse gives +12 files, spline edges +9, sphere and torus +29.
3. Ids cannot come from the file: there are no names. They must be given on reading.
