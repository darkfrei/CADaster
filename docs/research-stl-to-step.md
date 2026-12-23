# From an STL back to the exact STEP body: what can be had, measured on the owner's own 93 pairs

2026-12-23. Everything marked [RAN] was measured by the scripts in this folder; [MATH] is reasoning anyone can check;
[WEB n] is a source listed at the end; [GUESS] is a guess. Recovery used ONLY the STL. The STEP was opened afterwards, to judge.

## 1. The answer

The owner is right: the pairs are a Rosetta stone, and for his files the way back is mostly exact, not an approximation.

| Result over the 93 pairs [RAN] | models |
|---|---|
| exact closed body: OpenCascade calls it valid, volume within 2e-6 of the STEP (relative), box within 0.00001 mm | **39** |
| closed valid body, but a few faces are only approximate (listed in section 5) | 10 |
| closed body, volume right, but OpenCascade does not call it valid | 2 |
| surfaces found, no closed body because some triangles are still unexplained | 41 |
| not reached (strobe-box-v4, 131,224 triangles: stopped after 7 minutes) | 1 |

One of the 39, `soldering-stone-holder`, lies differently in its STEP (known before), so only its volume could be compared.
Of the 10, `nikita` has no approximate face at all: its STEP is simply another version of the model than its STL.

Face by face, over 92 models: the STEP files hold 12,789 plane, cylinder, cone, sphere and torus faces; **12,006 (94 %)**
were found with the right kind and within 0.001 mm, 5,192 of them equal to the STEP to 0.00000003 mm. That count includes
two models whose STEP cannot be laid over the STL (`soldering-stone-holder`, and 98 faces of `nikita`).

By kind (found within 0.001 mm of the STEP's surface, over the whole face):

| kind | in the STEP | found | of these equal after rounding |
|---|---|---|---|
| plane | 7887 | 7724 | 3447 |
| cylinder | 3307 | 2957 | 1392 |
| cone | 1119 | 1033 | 293 |
| sphere | 157 | 77 | 10 |
| torus | 319 | 215 | 50 |

"Equal after rounding" is low because it asks for EVERY number of the surface, and many true numbers are not round (section 2).

## 2. What the pairs show

**The corners of the triangles lie ON the true surface.** Not inside, not averaged: the typical distance is 0.000001 mm,
which is just the rounding of the 4-byte numbers an STL holds. This is why exact recovery works. [RAN]

**One exception.** Where two round faces cross, the edge in the file is a spline (a smooth curve through points, not a circle),
and Fusion's own spline misses the faces by up to 0.005 mm. Corners on such edges carry that error. [RAN]

**Fusion writes the STL face after face, in the same order as the STEP.** In 66 of 92 models every STEP face is
exactly one unbroken run of triangles. The method below does not need this, so it also works on shuffled files, but it is a
free second proof: 93 % of the correctly recovered surfaces are one unbroken run in the file. [RAN]

**How round faces are cut into flats** (3,231 cylinder faces, 91 models) [RAN]

| radius mm | usual step angle | usual bulge (how far the true arc stands off the flat) |
|---|---|---|
| up to 1 | 15 deg | 0.005 mm |
| 1 to 2 | 12 deg | 0.009 mm |
| 2 to 5 | 10 deg | 0.012 mm |
| 5 to 10 | 8 deg | 0.015 mm |
| 10 to 50 | 3.5 deg | 0.009 to 0.013 mm |
| over 50 | 1.8 deg | 0.010 mm |

- 15 degrees is the coarsest step in 95 % of the faces of every radius class; the bulge is under 0.031 mm in 95 % of the faces of every radius class.
- 77 % of the cylinder faces have equal steps. 59 % have corners only at the two ends: a regular strip.
- On cones the two end circles may have different numbers of steps, so the strip is made of single triangles, not of pairs.

**Eighteen pairs side by side** (corner error: largest distance of a face's corners from its true surface; median over the
faces of that kind) [RAN]

| model | triangles | STEP faces | cylinders | radii mm | step deg | bulge mm | corner error mm: plane / cyl / cone / sphere / torus | worst face |
|---|---|---|---|---|---|---|---|---|
| charger | 928 | 24 | 10 | 0.5 to 1.5 | 15.0 | 0.0043 | 3.0e-08 / 3.9e-07 / - / - / - | 4.6e-07 |
| blackpill | 4552 | 82 | 48 | 0.5 to 1.5 | 15.0 | 0.0043 | 4.8e-08 / 4.8e-07 / - / - / - | 9.5e-07 |
| mosfet | 884 | 19 | 8 | 0.5 to 1.27 | 15.0 | 0.0053 | 0.0e+00 / 5.0e-07 / - / - / - | 8.4e-07 |
| wedge-5-6mm | 252 | 10 | 4 | 8 to 8 | 6.0 | 0.0110 | 0.0e+00 / 1.2e-06 / - / - / - | 1.6e-06 |
| 18650-holder | 1884 | 65 | 34 | 1 to 5 | 11.5 | 0.0114 | 0.0e+00 / 1.6e-06 / - / - / - | 6.8e-04 |
| cockpit-cp10 | 3372 | 59 | 20 | 1 to 78.12 | 4.1 | 0.0098 | 0.0e+00 / 6.7e-07 / 7.5e-07 / - / 5.4e-07 | 9.7e-07 |
| wall-hook v4 | 1648 | 10 | 3 | 2.2 to 25 | 3.6 | 0.0111 | 4.8e-08 / 9.4e-07 / 6.7e-07 / - / - | 1.0e-06 |
| cover-ikea | 5896 | 7 | 0 | - | - | - | 1.2e-17 / - / 1.6e-06 / 2.2e-06 / 2.5e-06 | 2.5e-06 |
| hook-8mm | 5664 | 14 | 4 | 1.5 to 2 | 9.0 | 0.0054 | 6.0e-12 / 1.2e-07 / - / 3.6e-07 / 5.0e-07 | 6.0e-07 |
| hand-prosthesis v9 | 16890 | 268 | 171 | 0.4 to 23 | 14.8 | 0.0038 | 7.1e-07 / 7.5e-07 / 8.4e-07 / - / 1.4e-06 | 2.0e-06 |
| bird-feeder v2 | 22350 | 408 | 312 | 2 to 60 | 8.6 | 0.0168 | 3.4e-08 / 1.0e-06 / 2.8e-05 / - / - | 8.4e-04 |
| skadis-200x200x5 | 10820 | 626 | 104 | 2.5 to 5 | 15.0 | 0.0214 | 7.4e-16 / 3.0e-06 / 3.3e-06 / - / - | 5.4e-06 |
| tor-fussball | 8708 | 1133 | 16 | 3 to 3.5 | 15.0 | 0.0299 | 1.9e-08 / 3.1e-06 / - / 3.9e-06 / - | 8.8e-04 |
| jacob-ladder | 28776 | 568 | 328 | 1.5 to 22 | 9.0 | 0.0091 | 0.0e+00 / 2.6e-06 / - / - / - | 7.5e-06 |
| snes-kontroller | 18088 | 179 | 51 | 0.5 to 300 | 15.0 | 0.0150 | 2.4e-15 / 1.4e-06 / - / - / 1.2e-06 | 4.6e-03 |
| kabel-haken | 5628 | 16 | 2 | 15 to 15 | 3.2 | 0.0059 | 6.8e-18 / 8.9e-07 / - / - / 1.6e-03 | 1.6e-03 |
| Adapter-PBA-B | 15318 | 364 | 133 | 1 to 30.88 | 15.0 | 0.0086 | 5.0e-16 / 1.1e-06 / 5.9e-07 / 1.3e-06 / 2.2e-06 | 3.6e-03 |
| siren-screamer v4 | 15932 | 206 | 94 | 1 to 91.56 | 4.1 | 0.0088 | 2.8e-07 / 1.5e-06 / 2.4e-06 / - / 1.8e-06 | 1.6e-05 |

**Are the numbers round?** The owner's guess, tested on the STEP values (a number counts as round when it lies on the grid
to 0.0000002) [RAN]

| value | on 0.1 mm or coarser | 0.05 to 0.001 | not on any grid down to 0.001 |
|---|---|---|---|
| cylinder diameter | **91 %** | 2 % | 7 % |
| sphere diameter | 98 % | 0 % | 2 % |
| torus tube radius (fillet) | 99 % | 1 % | 0 % |
| torus ring radius | 67 % | 1 % | 32 % |
| cylinder centre coordinate | **63 %** | 6 % | 31 % |
| axis-parallel plane, position | 64 % | 9 % | 27 % |
| cone half angle | 43 % on whole degrees | | 57 % |
| slanted plane, distance from the origin | 5 % | | 95 % |

So: diameters yes, positions two times out of three. The rest is computed (tangent points, patterns round a circle, turned
parts) and must stay as measured. 83 % of cylinders and 96 % of cones stand parallel to x, y or z.

## 3. The method

Words: a *region* is a connected group of triangles on one surface; a *corner* is a triangle corner; *noise* is the largest
error the 4-byte number can cause at that corner (computed for each corner, not guessed).

1. **Join** equal corners; find each triangle's neighbours. Where two bodies touch along a line (4 triangles at an edge),
   pair the triangles that hold material between them. All 93 meshes are closed. [RAN]
2. **Flat patches.** Join neighbours lying in one plane. A patch with 5 or more corners that are not on two lines is a real plane.
   Others may be the flats of something round.
3. **Which flats may belong together?** Two flats of widths w1, w2 meeting at angle a would bulge w^2 * a / (4 (w1 + w2)) if
   round [MATH]. Above 0.045 mm they do not belong to one surface. Inside one face 99 % of neighbours stay under 0.031 mm;
   between two faces the median is 0.073 mm [RAN]. This separates a flat wall from the fillet it runs into.
4. **Guess, grow, refit.** From a few neighbouring flats guess a cylinder, cone, sphere and torus; take every connected triangle
   whose corners lie within the noise and whose normal agrees; fit again with all of them; repeat. For cones and tori the axis
   comes from the fact that every normal of a turned surface meets the axis; x, y, z are tried as well.
5. **Take the simplest kind that explains all corners.** Needed: a band between two circles lies on a cone, but always on a sphere
   and on tori too [MATH]. Without this rule cones came out as spheres. [RAN]
6. **Large surfaces take back** triangles a smaller one had claimed. Then a second look at the leftovers with 0.0015 mm
   tolerance for faces whose corners all lie on spline edges; the exact corners among them (lines, circles) then set
   the numbers. Where that fails the surface is marked APPROXIMATE.
7. **Round** (section 4).
8. **Edges are computed, never copied.** The points between two regions are moved onto both surfaces; the result is written
   as line or circle if it is one, else as a spline through dense points. (Ellipses are written as splines so far.)
   A corner is moved onto all its surfaces; if they nearly touch, the mesh corner itself is used, because it is exact.
9. **Proof of closure.** Every mesh edge has two owners, so every curve is used by exactly two faces, in opposite directions.
   Then OpenCascade judges validity, and volume and box are compared.

## 4. Rounding: which grid, when, when not

Every fit also gives the uncertainty of each number, from the noise and from how much of the surface is seen.

- Candidates from coarse to fine: 1, 0.5, 0.1, 0.05, 0.01, 0.005, 0.001 mm (diameters, not radii; for fillets the tube radius);
  angles 45, 15, 5, 1, 0.5 degrees. The first one inside 5 times the uncertainty wins.
- **A grid is allowed only if hitting it by accident is unlikely:** window / grid step under 5 % [MATH]. A full 10 mm hole is
  known to about 0.000001 mm, so even 0.001 mm is safe. A sliver of an arc known to 0.02 mm may not be rounded at all.
- Two near candidates (6.35 or 6.4) are never a problem when the uncertainty is right: they are 50,000 uncertainties apart. If both fit,
  the face says too little: do not round, show it.
- Order: axis direction, then size, then position, refitting the rest each time. If a rounded value makes the fit worse
  than noise allows, it is taken back.
- For a face of only two or three flats a round size is itself evidence that the surface is real.

Result for diameters and tube radii [RAN]: 3,167 were rounded. 3,095 equal the STEP. 55 differ by less than 0.00001 mm, because
the STEP itself says 12.00000597 where we say 12 (`jacob-ladder`, `hand-prosthesis`): our number is likely the intended one.
**17 are wrong**, all the same feature in `guided-gear-joint` (6.5 instead of 6.4984), in the 0.0015 mm second look.
Of those left unrounded, 182 are truly not round and 124 are round in the STEP but seen too poorly.

## 5. What is reached, what comes next

The ten bodies with approximate faces: 18650-holder, three display covers, guided-gear-joint, kabel-haken, spool-holder v2,
shelf-100degrees, hand-prosthesis (no approximate face, but 11 small flat faces swallowed by neighbours: volume off by 1.4e-5),
nikita. Eight of them are within 1e-4 in volume and 0.00001 mm in the box. The other two: nikita (volume 2.4e-4, other version) and
**shelf-100degrees, whose box is off by 0.04 mm: not good enough**. Not valid: BG-dislay-TFT-2-inch-v10a (volume right to 1.4e-8;
two small faces complain, cause not found) and ikea-weiche-1 (box off 0.015 mm).

| step | models with an exact body, running total |
|---|---|
| today | 39 [RAN] |
| + repair the leftovers in models WITHOUT spline faces (Namen: 12 tiny flats, tor-fussball: 6 spheres, solder-spool and ikea: large tori with inexact corners, bird-feeder, the covers) | up to 55 [GUESS]: 53 pairs measured have no spline face in the STEP, plus the two soldering holders already done |
| + mixed body for the other 38 (exact where sure, triangles or a fitted patch elsewhere) | 93 open, 38 of them mixed [GUESS] |

Of the 41 without a body, the unexplained area is under 0.2 % of the surface in 14 and under 2 % in 30. [RAN]

**What cannot be had from a mesh, in principle**
- The original spline surface. Many splines pass through the same corners [MATH]. One can fit a new patch within the bulge, not
  recover the old one.
- A face seen as one or two flats: 4 corners do not fix a cylinder (5 unknowns) [MATH]. Example: in `wall-hook v3` a cylinder
  face 0.0001 mm away from flat.
- Whether two halves of a cylinder were one face or two, sketches, history, names. A 24-sided prism and a cylinder in 24 steps are
  the same mesh.
- Numbers that never were round: they come back to about 0.000001 mm, not exactly.

**A false friend.** On true spline faces the prototype also reports surfaces: mostly 1-2 flat triangles (558) or
strips that a cylinder or torus fits within the noise (about 810 of 3 triangles and more), besides 2,099 regions
that were marked approximate from the start [RAN].
They are close to the mesh, but they are not the owner's surfaces. The program must show them apart.

**A mixed body in the kernel.** The kernel already holds all five kinds, spline faces and spline edges, and a flat triangle is an ordinary
plane face. The problem is the border: a triangle's straight edge stands off the round neighbour by the bulge, up to 0.03 mm,
more than the 0.01 mm these files state. So either (a) the border edge is the true curve and the triangle next to it becomes a small
ruled or spline patch, or (b) the round neighbour stays mesh as well. (a) is right for few leftovers, (b) is simple and good as a
first step. Neither was built or tried here. [GUESS]

**Other STL files** (7 models, own test) [RAN]: triangles shuffled: identical result. Numbers cut to 4 decimals: 6 of the 7
models complete, the seventh has 4 surfaces of the wrong kind; 3 decimals: 5 of 7 have the
right number of surfaces. Body turned askew: 6 of 7 still find every true surface, but with extra splinters in 5 models, because all numbers use the full
4 bytes and x, y, z no longer help. The tolerance for cut decimals was set by hand; the program would have to measure it.
Scans and sculpted meshes are outside this method.

**Time** [RAN]: half the models need under 5 seconds, the hard ones hit the limit I set (about 15 s + 8 s), 33 models did. This is
Python on a busy machine; so some of the misses are lack of time, not lack of method.

## 6. What others do

- The classic method draws a few random points, guesses a plane, sphere, cylinder, cone or torus and keeps the guess most points
  support. CGAL offers it for exactly these five kinds and warns that small shapes may be missed and that runs differ; its growing
  method is repeatable, but in that version finds planes only [WEB 1]. *For us:* our mesh knows its neighbours, so growing is better;
  no randomness needed.
- Beniere and others work directly on CAD meshes: curvature at each corner, grouping, then plane, sphere, cylinder, cone. Tori and
  the edges between surfaces were left for later, and coarse meshes were the weak spot [WEB 2]. *For us:* curvature fails on
  2 flats per fillet; testing corners against exact surfaces does not. Their idea to get edges by intersecting neighbours is step 8 here.
- Langbein and others look for special numbers and regularities in rebuilt models: rank them, add one at a time, drop what
  contradicts. Their warnings: too much love for round numbers picks wrong ones, and it took hours [WEB 3]. *For us:* their data were
  scans. Ours carry only number noise, so the uncertainty can decide instead of taste.
- Fusion itself has "prismatic" conversion, which merges face groups into single faces [WEB 4]. The pages read do not say which kinds it finds or
  whether it rounds.
- A FreeCAD add-on finds planes and cylinders, no cones or spheres; its author stresses that a valid solid proves neither accuracy nor
  that the holes became real cylinders [WEB 5]. *For us:* hence the three separate proofs in section 3.
- `stl2step` makes planes, cylinders and spheres exact, fits patches elsewhere, and keeps facets where a patch misses its tolerance, so the
  solid stays closed [WEB 6]. *For us:* the same fallback as the mixed body.

Not read: FreeCAD's wiki page on its own mesh conversion and one more paper of the Beniere group (both sites refused automatic reading).

## 7. How it enters the program

The command follows `step.open` (operation first, then name-value pairs):

    stl.open file "<path>" [as mesh|exact] [round on|off] [grid 0.05] [loose 0.0015] [name <text>]
    stl.exact row A [apply yes]

`stl.exact` without `apply yes` changes nothing. It shows:

    charger.stl   928 triangles, closed, 1 body
    kind       count   triangles   largest error   rounded
    plane         14   ...         0.0000004 mm    ...
    cylinder      10   ...         0.0000005 mm    10 of 10 diameters
    not explained  0   0           -
    A list row per surface:  cylinder  d 3.0000002 -> 3   at -6.5, 4   error 0.0000004   [exact]
    States: exact | measured (no round number) | approximate | mesh stays
    Volume: mesh ..., exact body ...

(the layout is an example; error numbers for the charger as measured). The part is coloured by state; a click on a row marks its triangles;
each rounding can be switched off. The mesh stays as a hidden body, so nothing is lost.

First three steps, each for one worker:

1. **Read and look.** STL reader (binary and text), joined corners, closed check, flat patches and planes, the list. Proof:
   `radiusmeter-40`, `radiusmeter-50`, `ribophone`, `measurer v1` become exact bodies; saved STEP against the owner's STEP:
   same volume to 1e-6, same number of solids.
2. **Cylinders and cones with rounding, edges as line, circle or spline, closed body.** Proof: the owner opens `charger.stl`, sees 24 surfaces and
   10 round diameters, saves STEP, lays it over his own: no difference. Also `blackpill`, `mosfet`, `step-up`,
   `Scheibe-D120`, `wall-hook v4`, `skadis-200x200x5` (626 faces). Test list: the exact ones in `models.csv` with only these kinds.
3. **Spheres, tori, the second look, and "mesh stays".** Proof: `hook-8mm`, `cover-ikea`, `cockpit-cp10` exact; `SW38` opens with
   its splines honestly shown as not explained, nothing replaced without a yes.

Keep `models.csv` as the scoreboard: no later change may lose an "exact body".

## 8. Files here

`models.csv` one line per model (verdict, counts per kind, sizes, volume, box, reason of failure). `recover.py` (steps 1-6),
`snap.py` (7), `body.py` (8-9), `evaluate.py` and `run_bodies.py` (comparison), `models_table.py`; `truth.py`, `mapping.py` read the STEP,
for judging only; `a_*.py` the measurements of sections 2, 4 and 5; `step/` the written bodies (the owner's models: do not
publish); `cache/` recognised surfaces. Order: evaluate.py, run_bodies.py, models_table.py. The scripts need the two upload folders.

## Sources
1. https://doc.cgal.org/4.14/Point_set_shape_detection_3/index.html
2. https://www.lirmm.fr/~subsol/WWW/SPIE.0111.Beniere.1.pdf
3. https://orca.cardiff.ac.uk/14812/1/GMP2002.pdf
4. https://help.autodesk.com/cloudhelp/ENU/Fusion-Mesh/files/MESH-CONVERT-TO-SOLID.htm and https://www.autodesk.com/products/fusion-360/blog/convert-mesh-to-solid-surface-body-fusion-360/
5. https://dev.to/hram/stl-to-brep-a-freecad-tool-for-ai-agents-2nik
6. https://dev.to/open-madscience/stl2step-37e3
